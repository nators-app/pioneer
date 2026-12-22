use pioneer_sec_audit::{
    ensure_standard_gitignore, json_escape, resolve_sandboxed_path, scan_directory,
};
use std::env;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process;

fn print_usage() {
    eprintln!(
        "pioneer-sec-audit (Pure Rust 9-Stage Security Scanner & stdio MCP Server)\n\
         Usage:\n\
           pioneer-sec-audit scan <dir> [--git-history] [--ensure-gitignore] [--json]\n\
           pioneer-sec-audit mcp --stdio --root <allowed_workspace_dir>"
    );
}

fn extract_json_string_field(line: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let pos = line.find(&pattern)?;
    let after_key = &line[pos + pattern.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for ch in after_colon[1..].chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_id(line: &str) -> String {
    if let Some(pos) = line.find("\"id\"") {
        let after = line[pos + 4..].trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            let rest = rest.trim_start();
            if rest.starts_with('"') {
                if let Some(s) = extract_json_string_field(line, "id") {
                    return format!("\"{}\"", json_escape(&s));
                }
            } else {
                let num: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                if !num.is_empty() {
                    return num;
                }
            }
        }
    }
    "null".to_string()
}

fn run_mcp_stdio(allowed_root: PathBuf) -> i32 {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let method = extract_json_string_field(trimmed, "method").unwrap_or_default();
        if method.starts_with("notifications/") || !trimmed.contains("\"id\"") {
            continue;
        }
        let id_raw = extract_json_id(trimmed);

        let response = match method.as_str() {
            "initialize" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"pioneer-sec-audit\",\"version\":\"0.2.0\"}}}}}}",
                id_raw
            ),
            "ping" => format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{}}}}", id_raw),
            "tools/list" => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{{\"name\":\"pioneer_audit_directory\",\"description\":\"Read-only Pure Rust adversarial security scan across Stage 1-8 gates within the sandboxed workspace\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"subpath\":{{\"type\":\"string\",\"description\":\"Relative path inside workspace root (default: .)\"}}}}}}}}]}}}}",
                id_raw
            ),
            "tools/call" => {
                let sub = extract_json_string_field(trimmed, "subpath").unwrap_or_else(|| ".".to_string());
                match resolve_sandboxed_path(&allowed_root, &PathBuf::from(sub)) {
                    Ok(valid_target) => match scan_directory(&valid_target, false) {
                        Ok(rep) => {
                            let payload = json_escape(&rep.to_json());
                            format!(
                                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"[UNTRUSTED_DATA_START]{}[UNTRUSTED_DATA_END]\"}}],\"isError\":false}}}}",
                                id_raw, payload
                            )
                        }
                        Err(e) => format!(
                            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":true}}}}",
                            id_raw,
                            json_escape(&e)
                        ),
                    },
                    Err(e) => format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":true}}}}",
                        id_raw,
                        json_escape(&e)
                    ),
                }
            }
            _ => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}",
                id_raw
            ),
        };

        let _ = writeln!(stdout, "{}", response);
        let _ = stdout.flush();
    }
    0
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        process::exit(2);
    }

    match args[0].as_str() {
        "scan" => {
            if args.len() < 2 {
                print_usage();
                process::exit(2);
            }
            let target = PathBuf::from(&args[1]);
            let git_hist = args.iter().any(|a| a == "--git-history");
            let ensure_gi = args.iter().any(|a| a == "--ensure-gitignore");
            let as_json = args.iter().any(|a| a == "--json");

            if ensure_gi {
                if let Err(e) = ensure_standard_gitignore(&target) {
                    eprintln!("Failed to enforce .gitignore: {}", e);
                    process::exit(2);
                }
            }

            match scan_directory(&target, git_hist) {
                Ok(report) => {
                    if as_json {
                        println!("{}", report.to_json());
                    } else if report.passed() {
                        println!(
                            "[PASS] pioneer-sec-audit: {} files scanned, 0 security findings.",
                            report.scanned_files
                        );
                    } else {
                        println!(
                            "[FAIL] pioneer-sec-audit: {} findings across {} scanned files:",
                            report.findings.len(),
                            report.scanned_files
                        );
                        for f in &report.findings {
                            println!(
                                "  - [{}][{}][{}] {}:{} -> {}",
                                f.severity, f.stage, f.rule_id, f.file, f.line, f.detail
                            );
                        }
                    }
                    process::exit(if report.passed() { 0 } else { 1 });
                }
                Err(e) => {
                    eprintln!("Audit error: {}", e);
                    process::exit(2);
                }
            }
        }
        "mcp" => {
            let mut root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            for i in 1..args.len() {
                if args[i] == "--root" && i + 1 < args.len() {
                    root = PathBuf::from(&args[i + 1]);
                }
            }
            process::exit(run_mcp_stdio(root));
        }
        _ => {
            print_usage();
            process::exit(2);
        }
    }
}
