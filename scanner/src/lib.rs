use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub stage: &'static str,
    pub rule_id: &'static str,
    pub severity: &'static str,
    pub file: String,
    pub line: usize,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct AuditReport {
    pub root: String,
    pub scanned_files: usize,
    pub findings: Vec<Finding>,
}

impl AuditReport {
    pub fn passed(&self) -> bool {
        self.findings.is_empty()
    }

    pub fn to_json(&self) -> String {
        let mut items = Vec::with_capacity(self.findings.len());
        for f in &self.findings {
            items.push(format!(
                "{{\"stage\":\"{}\",\"rule_id\":\"{}\",\"severity\":\"{}\",\"file\":\"{}\",\"line\":{},\"detail\":\"{}\"}}",
                json_escape(f.stage),
                json_escape(f.rule_id),
                json_escape(f.severity),
                json_escape(&f.file),
                f.line,
                json_escape(&f.detail)
            ));
        }
        format!(
            "{{\"passed\":{},\"scanned_files\":{},\"findings_count\":{},\"findings\":[{}]}}",
            self.passed(),
            self.scanned_files,
            self.findings.len(),
            items.join(",")
        )
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Stage 6 MCP Path Traversal Sandbox: canonicalizes target and enforces allowed_root prefix.
pub fn resolve_sandboxed_path(allowed_root: &Path, candidate: &Path) -> Result<PathBuf, String> {
    let canon_root = fs::canonicalize(allowed_root)
        .map_err(|e| format!("Invalid sandbox root: {}", e))?;
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        canon_root.join(candidate)
    };
    let canon_target = fs::canonicalize(&joined)
        .map_err(|e| format!("Target path cannot be resolved: {}", e))?;
    if !canon_target.starts_with(&canon_root) {
        return Err("SANDBOX_ESCAPE_BLOCKED: candidate path escapes workspace root".to_string());
    }
    Ok(canon_target)
}

pub fn ensure_standard_gitignore(root: &Path) -> Result<bool, String> {
    let gi_path = root.join(".gitignore");
    let required = [
        ".env",
        ".env.*",
        "!.env.example",
        "*.db",
        "*.sqlite",
        "*.sqlite3",
        "*-wal",
        "*-shm",
        "*.pem",
        "*.key",
        "*.map",
        "_secret/",
        "_Old/",
        "target/",
    ];
    if !gi_path.exists() {
        let body = format!("# Pioneer Stage-1 Mandatory Security Ignore\n{}\n", required.join("\n"));
        fs::write(&gi_path, body).map_err(|e| e.to_string())?;
        return Ok(true);
    }
    let existing = fs::read_to_string(&gi_path).map_err(|e| e.to_string())?;
    let mut missing = Vec::new();
    for item in required {
        if !existing.lines().any(|l| l.trim() == item) {
            missing.push(item);
        }
    }
    if missing.is_empty() {
        return Ok(false);
    }
    let mut updated = existing;
    if !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str("# Added by pioneer-sec-audit\n");
    for m in missing {
        updated.push_str(m);
        updated.push('\n');
    }
    fs::write(&gi_path, updated).map_err(|e| e.to_string())?;
    Ok(true)
}

fn strip_data_uris(line: &str) -> String {
    let Some(start) = line.find("data:image/") else {
        return line.to_string();
    };
    let mut result = String::with_capacity(line.len().min(512));
    let mut rest = line;
    while let Some(idx) = rest.find("data:image/") {
        result.push_str(&rest[..idx]);
        result.push_str("<DATA_URI>");
        let after = &rest[idx..];
        if let Some(end_idx) = after.find(|c: char| c == '"' || c == '\'' || c == ')' || c.is_whitespace()) {
            rest = &after[end_idx..];
        } else {
            rest = "";
            break;
        }
    }
    result.push_str(rest);
    if start == usize::MAX { line.to_string() } else { result }
}

fn has_prefixed_token(line: &str, prefix: &str, min_tail_len: usize) -> bool {
    let mut search = line;
    while let Some(idx) = search.find(prefix) {
        let after = &search[idx + prefix.len()..];
        let tail_len = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .count();
        if tail_len >= min_tail_len {
            return true;
        }
        search = after;
    }
    false
}

fn detect_os_user_path(line: &str, active_user: Option<&str>) -> Option<&'static str> {
    let lower = line.to_ascii_lowercase();
    for marker in ["c:\\users\\", "c:/users/", "/users/", "/home/"] {
        let mut search_slice = lower.as_str();
        while let Some(idx) = search_slice.find(marker) {
            let after = &search_slice[idx + marker.len()..];
            search_slice = after;
            // Ignore generic template placeholders and regex definitions such as <user>, [a-z], %userprofile%, public
            if after.starts_with('<')
                || after.starts_with('{')
                || after.starts_with('[')
                || after.starts_with('(')
                || after.starts_with('%')
                || after.starts_with('$')
                || after.starts_with("public")
            {
                continue;
            }
            let seg: String = after
                .chars()
                .take_while(|c| *c != '\\' && *c != '/' && *c != '"' && *c != '\'' && !c.is_whitespace())
                .collect();
            if seg.len() >= 2 {
                return Some("Hardcoded OS user directory path detected");
            }
        }
    }
    if let Some(u) = active_user {
        if u.len() >= 4 {
            let needle_win = format!("\\{}\\", u.to_ascii_lowercase());
            let needle_posix = format!("/{}/", u.to_ascii_lowercase());
            if lower.contains(&needle_win) || lower.contains(&needle_posix) {
                return Some("Active OS account name embedded in path");
            }
        }
    }
    None
}

pub fn scan_text_content(
    rel_path: &str,
    ext: &str,
    content: &str,
    active_user: Option<&str>,
    findings: &mut Vec<Finding>,
) {
    // Only red-team test fixtures intentionally contain attack payloads
    let is_redteam_fixture = rel_path.contains("redteam_security.rs")
        || rel_path.ends_with("gitleaks.toml");

    let pem_1 = concat!("-----BEGIN ", "PRIVATE KEY-----");
    let pem_2 = concat!("-----BEGIN RSA ", "PRIVATE KEY-----");
    let pem_3 = concat!("-----BEGIN OPENSSH ", "PRIVATE KEY-----");
    let ftp_proto = concat!("ftp", "://");
    let wild_bind = concat!("0.0.0.0", ":");
    let sql_1 = concat!("format!(\"", "SELECT ");
    let sql_2 = concat!("format!(\"", "INSERT ");
    let sql_3 = concat!("format!(\"", "UPDATE ");
    let sql_4 = concat!("format!(\"", "DELETE ");
    let sql_5 = concat!("format!(\"", "select ");

    for (i, raw_line) in content.lines().enumerate() {
        let line_no = i + 1;
        let line = strip_data_uris(raw_line);

        if !is_redteam_fixture {
            let secret_prefixes: &[(&str, usize, &str)] = &[
                ("ghp_", 20, "GitHub Personal Access Token"),
                ("gho_", 20, "GitHub OAuth Token"),
                ("github_pat_", 20, "GitHub Fine-Grained PAT"),
                ("sk-proj-", 20, "OpenAI Project Secret Key"),
                ("sk-ant-", 20, "Anthropic Secret Key"),
                ("AIzaSy", 25, "Google/Gemini API Key"),
                ("AKIA", 16, "AWS Access Key ID"),
                ("xoxb-", 18, "Slack Bot Token"),
                ("gbk_", 16, "Internal Gatekeeper Secret Token"),
            ];
            for (pfx, min_len, label) in secret_prefixes {
                if has_prefixed_token(&line, pfx, *min_len) {
                    findings.push(Finding {
                        stage: "1st-personal",
                        rule_id: "SEC-KEY-001",
                        severity: "CRITICAL",
                        file: rel_path.to_string(),
                        line: line_no,
                        detail: format!("Potential {} leaked in plaintext", label),
                    });
                }
            }

            if line.contains(pem_1) || line.contains(pem_2) || line.contains(pem_3) {
                findings.push(Finding {
                    stage: "1st-personal",
                    rule_id: "SEC-KEY-002",
                    severity: "CRITICAL",
                    file: rel_path.to_string(),
                    line: line_no,
                    detail: "PEM/SSH private key block found in file".to_string(),
                });
            }

            if let Some(msg) = detect_os_user_path(&line, active_user) {
                findings.push(Finding {
                    stage: "1st-personal",
                    rule_id: "SEC-PATH-001",
                    severity: "HIGH",
                    file: rel_path.to_string(),
                    line: line_no,
                    detail: msg.to_string(),
                });
            }

            if line.to_ascii_lowercase().contains(ftp_proto) {
                findings.push(Finding {
                    stage: "1st-personal",
                    rule_id: "SEC-HOST-001",
                    severity: "HIGH",
                    file: rel_path.to_string(),
                    line: line_no,
                    detail: "Plaintext FTP protocol endpoint is prohibited".to_string(),
                });
            }
        }

        if ext == "rs" && !is_redteam_fixture {
            let trimmed = line.trim();
            if !trimmed.starts_with("//") {
                for sql_kw in [sql_1, sql_2, sql_3, sql_4, sql_5] {
                    if line.contains(sql_kw) {
                        findings.push(Finding {
                            stage: "2nd-database",
                            rule_id: "SEC-SQL-001",
                            severity: "CRITICAL",
                            file: rel_path.to_string(),
                            line: line_no,
                            detail: "Dynamic SQL string formatting detected; use parameterized query bindings".to_string(),
                        });
                    }
                }

                if line.contains(wild_bind) {
                    findings.push(Finding {
                        stage: "6th-mcp",
                        rule_id: "SEC-MCP-001",
                        severity: "HIGH",
                        file: rel_path.to_string(),
                        line: line_no,
                        detail: "Wildcard 0.0.0.0 network binding detected; bind local MCP/tools strictly to 127.0.0.1".to_string(),
                    });
                }
            }
        }
    }
}

pub fn scan_directory(root: &Path, check_git_history: bool) -> Result<AuditReport, String> {
    if !root.exists() {
        return Err(format!("Target path does not exist: {}", root.display()));
    }
    let active_user = env::var("USERNAME")
        .or_else(|_| env::var("USER"))
        .ok()
        .filter(|s| !s.trim().is_empty());

    let mut findings = Vec::new();
    let mut scanned_files = 0usize;

    // Stage 1: Verify .gitignore presence if root is a git repo or project root
    if (root.join(".git").exists() || root.join("Cargo.toml").exists())
        && !root.join(".gitignore").exists()
    {
        findings.push(Finding {
            stage: "1st-personal",
            rule_id: "SEC-GIT-001",
            severity: "HIGH",
            file: ".gitignore".to_string(),
            line: 0,
            detail: "Missing .gitignore at project root".to_string(),
        });
    }

    walk_dir(root, root, active_user.as_deref(), &mut scanned_files, &mut findings)?;

    if check_git_history && root.join(".git").exists() {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .arg("log")
            .arg("-p")
            .arg("--all")
            .output()
            .map_err(|e| format!("Failed to execute git log audit: {}", e))?;
        if output.status.success() {
            let hist = String::from_utf8_lossy(&output.stdout);
            let mut cur_file = String::from("git-history");
            let mut cur_ext = String::new();
            let mut buf = String::new();
            for line in hist.lines() {
                if let Some(stripped) = line.strip_prefix("+++ b/") {
                    if !buf.is_empty() {
                        scan_text_content(&format!("git:{}", cur_file), &cur_ext, &buf, active_user.as_deref(), &mut findings);
                        buf.clear();
                    }
                    cur_file = stripped.trim().to_string();
                    cur_ext = Path::new(&cur_file)
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                } else if line.starts_with('+') && !line.starts_with("+++") {
                    buf.push_str(&line[1..]);
                    buf.push('\n');
                }
            }
            if !buf.is_empty() {
                scan_text_content(&format!("git:{}", cur_file), &cur_ext, &buf, active_user.as_deref(), &mut findings);
            }
        }
    }

    Ok(AuditReport {
        root: root.file_name().and_then(|n| n.to_str()).unwrap_or("workspace").to_string(),
        scanned_files,
        findings,
    })
}

fn walk_dir(
    root: &Path,
    current: &Path,
    active_user: Option<&str>,
    scanned_files: &mut usize,
    findings: &mut Vec<Finding>,
) -> Result<(), String> {
    let entries = fs::read_dir(current).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if path.is_dir() {
            if matches!(name.as_str(), ".git" | "target" | "node_modules" | "_Old" | "_Trash" | "90_Trash") {
                continue;
            }
            walk_dir(root, &path, active_user, scanned_files, findings)?;
            continue;
        }

        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");

        // Stage 1: Block raw .env or database files inside static/public web directories
        let lower_name = name.to_ascii_lowercase();
        if (lower_name == ".env" || (lower_name.starts_with(".env.") && lower_name != ".env.example"))
            && root.join(".git").exists()
        {
            // Check if git tracks this .env
            if let Ok(out) = Command::new("git").arg("-C").arg(root).arg("ls-files").arg(&rel).output() {
                if !String::from_utf8_lossy(&out.stdout).trim().is_empty() {
                    findings.push(Finding {
                        stage: "1st-personal",
                        rule_id: "SEC-ENV-001",
                        severity: "CRITICAL",
                        file: rel.clone(),
                        line: 0,
                        detail: "Live .env file is tracked by git".to_string(),
                    });
                }
            }
        }

        let in_public_static = rel.starts_with("public/") || rel.starts_with("static/") || rel.contains("/public/");
        if in_public_static
            && (lower_name.ends_with(".db")
                || lower_name.ends_with(".sqlite")
                || lower_name.ends_with(".sqlite3")
                || lower_name.ends_with(".map")
                || lower_name.ends_with(".env"))
        {
            findings.push(Finding {
                stage: "1st-personal",
                rule_id: "SEC-BULK-001",
                severity: "CRITICAL",
                file: rel.clone(),
                line: 0,
                detail: "Raw database, sourcemap, or .env placed in static public directory (bulk download risk)".to_string(),
            });
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        let text_exts = [
            "rs", "toml", "ron", "godot", "gdextension", "tscn", "gd", "md", "html", "css",
            "js", "ts", "json", "jsonl", "yaml", "yml", "ps1", "sh", "sql", "gdshader", "svg", "txt",
        ];
        if text_exts.contains(&ext.as_str()) || lower_name == ".gitignore" || lower_name == ".env.example" {
            if let Ok(bytes) = fs::read(&path) {
                if bytes.len() <= 12 * 1024 * 1024 {
                    *scanned_files += 1;
                    match std::str::from_utf8(&bytes) {
                        Ok(content) => {
                            scan_text_content(&rel, &ext, content, active_user, findings);
                        }
                        Err(_) => {
                            findings.push(Finding {
                                stage: "1st-personal",
                                rule_id: "SEC-UTF8-001",
                                severity: "MEDIUM",
                                file: rel.clone(),
                                line: 1,
                                detail: "Non-UTF-8 byte sequence in text/source file (must not be silently skipped)".to_string(),
                            });
                        }
                    }
                } else {
                    findings.push(Finding {
                        stage: "1st-personal",
                        rule_id: "SEC-SIZE-001",
                        severity: "MEDIUM",
                        file: rel.clone(),
                        line: 1,
                        detail: "Text file exceeds 12MB scanner threshold; split or exclude large artifact explicitly".to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}
