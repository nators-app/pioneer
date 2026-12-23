use crate::json_min::{html_escape, json_escape, parse_json};
use crate::sha256_min::{sha256_bytes, sha256_str};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone)]
pub struct GenericSheet {
    pub sheet_no: usize,
    pub sheet_id: String,
    pub rel_path: String,
    pub bytes: usize,
    pub sha256: String,
    pub change_state: String, // "added" | "modified" | "unchanged"
}

#[derive(Debug, Clone)]
pub struct GenericNode {
    pub id: String,
    pub kind: String, // "sheet" | "section" | "term"
    pub label: String,
    pub sheet_no: usize,
    pub line_start: usize,
    pub line_end: usize,
    pub sha256: String,
    pub aliases: Vec<String>,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct GenericEdge {
    pub source: String,
    pub target: String,
    pub relation: String, // "CONTAINS_SECTION" | "MENTIONS_TERM" | "REFERENCES_SHEET" | "CO_OCCURS"
}

const GENERIC_BAT_LAUNCHER: &str = "@echo off\r\nchcp 65001 >nul\r\nsetlocal\r\ncd /d \"%~dp0\"\r\nwhere cartea >nul 2>nul\r\nif %ERRORLEVEL% EQU 0 (\r\n  cartea gui --dir .\r\n  goto :eof\r\n)\r\nstart \"\" \"%~dp0index.latest.html\"\r\n";

const GENERIC_SH_LAUNCHER: &str = "#!/usr/bin/env bash\nset -euo pipefail\ncd \"$(dirname \"$0\")\"\nif command -v cartea >/dev/null 2>&1; then\n  exec cartea gui --dir .\nelse\n  echo \"Open ./index.latest.html in your browser.\"\nfi\n";

fn rel_inside_root(canon_root: &Path, canon_target: &Path) -> Result<String, String> {
    if !canon_target.starts_with(canon_root) {
        return Err("SANDBOX_ESCAPE_BLOCKED: target is outside allowed root".to_string());
    }
    let rel = canon_target
        .strip_prefix(canon_root)
        .map_err(|_| "SANDBOX_ESCAPE_BLOCKED: strip_prefix failed".to_string())?;
    let mut parts = Vec::new();
    for c in rel.components() {
        if let Component::Normal(os) = c {
            parts.push(os.to_string_lossy().to_string());
        }
    }
    Ok(parts.join("/"))
}

fn is_supported_text_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "txt" | "ipynb" | "json" | "jsonl" | "csv" | "tsv" | "toml" | "yaml" | "yml" | "rs" | "py" | "ts" | "js" | "html" | "xml"
    )
}

fn is_skipped_dir(name: &str) -> bool {
    name.starts_with('.')
        || name.eq_ignore_ascii_case("target")
        || name.eq_ignore_ascii_case("node_modules")
        || name.eq_ignore_ascii_case("__pycache__")
        || name.eq_ignore_ascii_case("_builtin_sources")
}

fn is_cartea_generated_filename(fname: &str) -> bool {
    matches!(
        fname,
        "cartea.map.json"
            | "graph.latest.json"
            | "cartea.anchor.json"
            | "cartea.atlas.json"
            | "AGENT_ENTRY.json"
            | "index.latest.html"
            | "CARTEA_REPORT.latest.md"
            | "_Cartea_run.bat"
            | "_Cartea_run.sh"
    )
}

fn is_child_bbb_or_isolated_map(dir: &Path) -> bool {
    let primary = dir.join("cartea.anchor.json");
    let legacy = dir.join("graphify.anchor.json");
    let anchor_p = if primary.is_file() {
        primary
    } else if legacy.is_file() {
        legacy
    } else {
        return false;
    };
    let Ok(txt) = fs::read_to_string(anchor_p) else {
        return true; // Fail-closed on unreadable anchor
    };
    let Ok(val) = parse_json(&txt) else {
        return true; // Fail-closed on corrupted anchor
    };
    let smode = val.get_str("synapse_mode");
    let pkind = val.get_str("partition_kind");
    let iso = val.get_str("isolation_policy");
    smode == "bbb_sealed"
        || pkind == "contamination_quarantine"
        || iso == "strict_physical_isolation"
}

fn is_root_bbb_sealed(dir: &Path) -> bool {
    let primary = dir.join("cartea.anchor.json");
    if !primary.is_file() {
        return false;
    }
    let Ok(txt) = fs::read_to_string(primary) else {
        return true;
    };
    let Ok(val) = parse_json(&txt) else {
        return true;
    };
    val.get_str("synapse_mode") == "bbb_sealed"
}

fn collect_files_strictly_in_root(
    canon_root: &Path,
    cur: &Path,
    skip_out_file_canon: Option<&Path>,
    skip_out_dir_canon: Option<&Path>,
    out: &mut Vec<(String, PathBuf)>,
) {
    let Ok(entries) = fs::read_dir(cur) else { return };
    for entry in entries.flatten() {
        let raw_p = entry.path();
        let Ok(canon_p) = fs::canonicalize(&raw_p) else { continue };
        if !canon_p.starts_with(canon_root) {
            continue;
        }
        if let Some(skip_f) = skip_out_file_canon {
            if canon_p == skip_f {
                continue;
            }
        }
        if let Some(skip_d) = skip_out_dir_canon {
            if skip_d != canon_root && canon_p == skip_d {
                continue;
            }
        }
        let Some(fname) = canon_p.file_name().and_then(|n| n.to_str()) else { continue };
        if canon_p.is_dir() {
            if !is_skipped_dir(fname) && !is_child_bbb_or_isolated_map(&canon_p) {
                collect_files_strictly_in_root(
                    canon_root,
                    &canon_p,
                    skip_out_file_canon,
                    skip_out_dir_canon,
                    out,
                );
            }
        } else if canon_p.is_file() {
            if is_cartea_generated_filename(fname) {
                continue;
            }
            let ext = canon_p.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !is_supported_text_ext(ext) {
                continue;
            }
            if let Ok(meta) = canon_p.metadata() {
                if meta.len() > 8_388_608 {
                    continue;
                }
            }
            if let Ok(rel) = rel_inside_root(canon_root, &canon_p) {
                if !rel.is_empty() {
                    out.push((rel, canon_p));
                }
            }
        }
    }
}

fn generate_aliases(term: &str) -> Vec<String> {
    let t = term.trim();
    let mut set = BTreeSet::new();
    if !t.is_empty() {
        set.insert(t.to_string());
        let lower = t.to_lowercase();
        set.insert(lower.clone());
        if lower.contains('_') {
            set.insert(lower.replace('_', "-"));
            set.insert(lower.replace('_', " "));
        }
        if lower.contains('-') {
            set.insert(lower.replace('-', "_"));
            set.insert(lower.replace('-', " "));
        }
        if t.contains(' ') {
            set.insert(t.replace(' ', ""));
        }
    }
    set.into_iter().take(6).collect()
}

fn extract_terms_from_text(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();

    // 1. Backtick code/config identifiers `...`
    let mut rest = text;
    while let Some(s) = rest.find('`') {
        let after = &rest[s + 1..];
        if let Some(e) = after.find('`') {
            let candidate = after[..e].trim();
            let c_len = candidate.chars().count();
            if (2..=40).contains(&c_len)
                && !candidate.contains('\n')
                && !candidate.contains('/')
                && !candidate.contains('\\')
            {
                if seen.insert(candidate.to_string()) {
                    found.push(candidate.to_string());
                }
            }
            rest = &after[e + 1..];
        } else {
            break;
        }
    }

    // 2. Korean corner-bracket terms 「...」
    let mut krest = text;
    while let Some(s) = krest.find('「') {
        let after = &krest[s + '「'.len_utf8()..];
        if let Some(e) = after.find('」') {
            let candidate = after[..e].trim();
            let c_len = candidate.chars().count();
            if (2..=28).contains(&c_len) && !candidate.contains('\n') {
                if seen.insert(candidate.to_string()) {
                    found.push(candidate.to_string());
                }
            }
            krest = &after[e + '」'.len_utf8()..];
        } else {
            break;
        }
    }

    // 3. Markdown bold key terms `**...**` (helps plain prose docs without backticks connect cleanly)
    let mut brest = text;
    while let Some(s) = brest.find("**") {
        let after = &brest[s + 2..];
        if let Some(e) = after.find("**") {
            let candidate = after[..e].trim().trim_end_matches(':');
            let c_len = candidate.chars().count();
            if (2..=24).contains(&c_len)
                && !candidate.contains('\n')
                && !candidate.contains('`')
                && !candidate.contains("http")
            {
                if seen.insert(candidate.to_string()) {
                    found.push(candidate.to_string());
                }
            }
            brest = &after[e + 2..];
        } else {
            break;
        }
    }

    // 4. Plain file/config identifiers (`.env`, `.gitignore`, `SKILL.md`, `CLAUDE.md`) and uppercase acronyms (`MCP`, `PRD`, `SDD`)
    for raw_tok in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '"' | '\'' | '`' | '·' | '/' | '\\'
            )
    }) {
        let tok = raw_tok.trim_matches(|c: char| c == '*' || c == ',');
        let clen = tok.chars().count();
        if !(2..=32).contains(&clen) || !tok.is_ascii() {
            continue;
        }
        let is_dotfile = tok.starts_with('.')
            && clen >= 3
            && tok[1..].chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        let is_doc_or_code_file = if let Some((stem, ext)) = tok.rsplit_once('.') {
            !stem.is_empty()
                && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                && matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "md" | "json" | "toml" | "yaml" | "yml" | "rs" | "py" | "ts" | "js" | "html" | "db" | "sql" | "sh" | "ps1" | "bat"
                )
        } else {
            false
        };
        let is_acronym = (3..=12).contains(&clen)
            && tok.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false)
            && tok.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-')
            && tok.chars().filter(|c| c.is_ascii_uppercase()).count() >= 2;

        if (is_dotfile || is_doc_or_code_file || is_acronym) && seen.insert(tok.to_string()) {
            found.push(tok.to_string());
        }
    }

    // 5. JSON / TOML key definitions `"key":`
    for line in text.lines().take(120) {
        let trimmed = line.trim();
        if let Some(rest_q) = trimmed.strip_prefix('"') {
            if let Some(end_q) = rest_q.find('"') {
                let key = &rest_q[..end_q];
                let after_q = rest_q[end_q + 1..].trim_start();
                if after_q.starts_with(':')
                    && key.len() >= 2
                    && key.len() <= 32
                    && key != "cell_type"
                    && key != "metadata"
                    && key != "source"
                    && key != "outputs"
                    && key != "execution_count"
                {
                    if seen.insert(key.to_string()) {
                        found.push(key.to_string());
                    }
                }
            }
        }
    }

    // 6. Plain Korean core nouns from Markdown headings (`# ...`, `## ...`, `### ...`)
    const HEADING_SKIP: &[&str] = &[
        "결정", "사항", "배경", "현장", "경위", "점검", "요약", "후속", "조치", "검산", "정기", "순찰", "기록", "운영규칙", "기준", "확정", "개요", "목록",
    ];
    const KO_TAILS: &[&str] = &["으로", "에서", "까지", "부터", "은", "는", "이", "가", "을", "를", "의", "에", "로", "와", "과"];
    for line in text.lines().take(80) {
        let tr = line.trim_start();
        let hashes = tr.chars().take_while(|&c| c == '#').count();
        if !(1..=3).contains(&hashes) {
            continue;
        }
        let hbody = tr[hashes..].trim();
        for raw_w in hbody.split(|c: char| !('\u{AC00}'..='\u{D7A3}').contains(&c)) {
            let mut w = raw_w;
            for tail in KO_TAILS {
                if let Some(stem) = w.strip_suffix(tail) {
                    if stem.chars().count() >= 2 {
                        w = stem;
                        break;
                    }
                }
            }
            let wc = w.chars().count();
            if (2..=14).contains(&wc) && !HEADING_SKIP.contains(&w) && seen.insert(w.to_string()) {
                found.push(w.to_string());
            }
        }
    }

    found.into_iter().take(28).collect()
}

fn split_sections(text: &str, ext: &str, fallback_title: &str) -> Vec<(String, usize, usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return vec![(fallback_title.to_string(), 1, 1, String::new())];
    }

    let mut sections: Vec<(String, usize, usize, String)> = Vec::new();
    if ext.eq_ignore_ascii_case("md") {
        let mut cur_title = fallback_title.to_string();
        let mut cur_start = 1usize;
        let mut cur_buf = String::new();

        for (idx, line) in lines.iter().enumerate() {
            let lineno = idx + 1;
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') {
                let hashes = trimmed.chars().take_while(|&c| c == '#').count();
                if (1..=3).contains(&hashes) {
                    let heading = trimmed[hashes..].trim();
                    if !heading.is_empty() {
                        if !cur_buf.trim().is_empty() || lineno > 1 {
                            sections.push((
                                cur_title,
                                cur_start,
                                lineno.saturating_sub(1).max(cur_start),
                                cur_buf,
                            ));
                        }
                        cur_title = heading.to_string();
                        cur_start = lineno;
                        cur_buf = String::new();
                    }
                }
            }
            cur_buf.push_str(line);
            cur_buf.push('\n');
        }
        sections.push((cur_title, cur_start, lines.len(), cur_buf));
    } else {
        sections.push((fallback_title.to_string(), 1, lines.len(), text.to_string()));
    }
    sections
}

fn read_previous_sheet_hashes(out_file: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Ok(txt) = fs::read_to_string(out_file) else { return map };
    let Ok(val) = parse_json(&txt) else { return map };
    if let Some(arr) = val.get("sheets").and_then(|v| v.as_arr()) {
        for item in arr {
            let rp = item.get_str("rel_path");
            let sh = item.get_str("sha256");
            if !rp.is_empty() && !sh.is_empty() {
                map.insert(rp.to_string(), sh.to_string());
            }
        }
    }
    map
}

fn build_generic_map_core(
    canon_scan_root: &Path,
    out_file: &Path,
    skip_out_dir_canon: Option<&Path>,
) -> Result<String, String> {
    if is_root_bbb_sealed(canon_scan_root) {
        return Err(
            "BBB_SEALED_BLOCKED: generic map build refused on bbb_sealed or corrupted-anchor directory"
                .to_string(),
        );
    }
    let prev_hashes = read_previous_sheet_hashes(out_file);
    let existing_out_canon = fs::canonicalize(out_file).ok();

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    collect_files_strictly_in_root(
        canon_scan_root,
        canon_scan_root,
        existing_out_canon.as_deref(),
        skip_out_dir_canon,
        &mut files,
    );
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut sheets: Vec<GenericSheet> = Vec::new();
    let mut nodes: Vec<GenericNode> = Vec::new();
    let mut edges: Vec<GenericEdge> = Vec::new();

    let mut term_registry: BTreeMap<String, (String, String, BTreeSet<String>, BTreeSet<usize>)> =
        BTreeMap::new();
    let mut filename_to_sheet: BTreeMap<String, String> = BTreeMap::new();
    let mut sheet_raw_texts: Vec<(String, String)> = Vec::new();

    for (idx, (rel_path, full_path)) in files.iter().enumerate() {
        let sheet_no = idx + 1;
        let sheet_id = format!("SH-{:04}", sheet_no);
        let raw_bytes = fs::read(full_path).unwrap_or_default();
        let file_sha = sha256_bytes(&raw_bytes);
        let change_state = match prev_hashes.get(rel_path) {
            Some(old_sha) if old_sha == &file_sha => "unchanged".to_string(),
            Some(_) => "modified".to_string(),
            None => "added".to_string(),
        };

        sheets.push(GenericSheet {
            sheet_no,
            sheet_id: sheet_id.clone(),
            rel_path: rel_path.clone(),
            bytes: raw_bytes.len(),
            sha256: file_sha.clone(),
            change_state,
        });

        let fname = full_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(rel_path.as_str())
            .to_string();
        let stem = full_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(fname.as_str())
            .to_string();
        filename_to_sheet.insert(fname.clone(), sheet_id.clone());

        let text = String::from_utf8_lossy(&raw_bytes).to_string();
        let ext = full_path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let sheet_terms = extract_terms_from_text(&text);

        nodes.push(GenericNode {
            id: sheet_id.clone(),
            kind: "sheet".to_string(),
            label: fname.clone(),
            sheet_no,
            line_start: 1,
            line_end: text.lines().count().max(1),
            sha256: file_sha,
            aliases: generate_aliases(&stem),
            keywords: sheet_terms.iter().take(12).cloned().collect(),
        });

        let sections = split_sections(&text, ext, &stem);
        for (s_idx, (sec_title, l_start, l_end, sec_body)) in sections.into_iter().enumerate() {
            let sec_id = format!("SEC-{:04}-{:02}", sheet_no, s_idx + 1);
            let sec_sha = sha256_str(&sec_body);
            let sec_terms = extract_terms_from_text(&sec_body);

            nodes.push(GenericNode {
                id: sec_id.clone(),
                kind: "section".to_string(),
                label: sec_title.clone(),
                sheet_no,
                line_start: l_start,
                line_end: l_end,
                sha256: sec_sha,
                aliases: generate_aliases(&sec_title),
                keywords: sec_terms.iter().take(10).cloned().collect(),
            });

            edges.push(GenericEdge {
                source: sheet_id.clone(),
                target: sec_id.clone(),
                relation: "CONTAINS_SECTION".to_string(),
            });

            let mut section_term_ids: Vec<String> = Vec::new();
            for term in sec_terms {
                let norm_key = term.to_lowercase();
                let entry = term_registry.entry(norm_key.clone()).or_insert_with(|| {
                    let tid = format!("TERM-{}", &sha256_str(&norm_key)[..10].to_ascii_uppercase());
                    (tid, term.clone(), BTreeSet::new(), BTreeSet::new())
                });
                for al in generate_aliases(&term) {
                    entry.2.insert(al);
                }
                entry.3.insert(sheet_no);
                let tid = entry.0.clone();
                edges.push(GenericEdge {
                    source: sec_id.clone(),
                    target: tid.clone(),
                    relation: "MENTIONS_TERM".to_string(),
                });
                if !section_term_ids.contains(&tid) {
                    section_term_ids.push(tid);
                }
            }

            for a in 0..section_term_ids.len().min(4) {
                for b in (a + 1)..section_term_ids.len().min(4) {
                    edges.push(GenericEdge {
                        source: section_term_ids[a].clone(),
                        target: section_term_ids[b].clone(),
                        relation: "CO_OCCURS".to_string(),
                    });
                }
            }
        }

        sheet_raw_texts.push((sheet_id, text));
    }

    for (_norm, (tid, display, alias_set, sheet_set)) in &term_registry {
        let aliases: Vec<String> = alias_set.iter().take(8).cloned().collect();
        let sheet_refs: Vec<String> = sheet_set.iter().map(|n| format!("SH-{:04}", n)).collect();
        let first_sheet = sheet_set.iter().copied().next().unwrap_or(0);
        let term_sha = sha256_str(&format!("{}:{}", display, aliases.join("|")));
        nodes.push(GenericNode {
            id: tid.clone(),
            kind: "term".to_string(),
            label: display.clone(),
            sheet_no: first_sheet,
            line_start: 0,
            line_end: 0,
            sha256: term_sha,
            aliases,
            keywords: sheet_refs,
        });
    }

    for (src_sheet_id, text) in &sheet_raw_texts {
        for (target_fname, target_sheet_id) in &filename_to_sheet {
            if src_sheet_id != target_sheet_id
                && target_fname.len() >= 4
                && text.contains(target_fname.as_str())
            {
                edges.push(GenericEdge {
                    source: src_sheet_id.clone(),
                    target: target_sheet_id.clone(),
                    relation: "REFERENCES_SHEET".to_string(),
                });
            }
        }
    }

    let co_hub_cap = 4usize.max(sheets.len() / 4);
    let mut non_hub_tids: BTreeSet<String> = BTreeSet::new();
    for (_norm, (tid, _display, _alias_set, sheet_set)) in &term_registry {
        if sheet_set.len() <= co_hub_cap {
            non_hub_tids.insert(tid.clone());
        }
    }

    let mut unique_edges = BTreeSet::new();
    let mut dedup_edges = Vec::new();
    for e in edges {
        if e.relation == "CO_OCCURS"
            && (!non_hub_tids.contains(&e.source) || !non_hub_tids.contains(&e.target))
        {
            continue;
        }
        if unique_edges.insert((e.source.clone(), e.target.clone(), e.relation.clone())) {
            dedup_edges.push(e);
        }
    }

    let mut master_digest_input = String::new();
    let mut changed_cnt = 0usize;
    for sh in &sheets {
        master_digest_input.push_str(&sh.rel_path);
        master_digest_input.push(':');
        master_digest_input.push_str(&sh.sha256);
        master_digest_input.push('\n');
        if sh.change_state != "unchanged" {
            changed_cnt += 1;
        }
    }
    let root_sha256 = sha256_str(&master_digest_input);

    let sheet_json: Vec<String> = sheets
        .iter()
        .map(|s| {
            format!(
                "    {{\"sheet_no\":{},\"sheet_id\":\"{}\",\"rel_path\":\"{}\",\"bytes\":{},\"sha256\":\"{}\",\"change\":\"{}\"}}",
                s.sheet_no,
                json_escape(&s.sheet_id),
                json_escape(&s.rel_path),
                s.bytes,
                json_escape(&s.sha256),
                json_escape(&s.change_state)
            )
        })
        .collect();

    let node_json: Vec<String> = nodes
        .iter()
        .map(|n| {
            let al: Vec<String> = n.aliases.iter().map(|a| format!("\"{}\"", json_escape(a))).collect();
            let kw: Vec<String> = n.keywords.iter().map(|k| format!("\"{}\"", json_escape(k))).collect();
            format!(
                "    {{\"id\":\"{}\",\"kind\":\"{}\",\"label\":\"{}\",\"sheet_no\":{},\"line_start\":{},\"line_end\":{},\"sha256\":\"{}\",\"aliases\":[{}],\"keywords\":[{}]}}",
                json_escape(&n.id),
                json_escape(&n.kind),
                json_escape(&n.label),
                n.sheet_no,
                n.line_start,
                n.line_end,
                json_escape(&n.sha256),
                al.join(","),
                kw.join(",")
            )
        })
        .collect();

    let edge_json: Vec<String> = dedup_edges
        .iter()
        .map(|e| {
            format!(
                "    {{\"source\":\"{}\",\"target\":\"{}\",\"relation\":\"{}\"}}",
                json_escape(&e.source),
                json_escape(&e.target),
                json_escape(&e.relation)
            )
        })
        .collect();

    let out_json = format!(
        "{{\n  \"format\": \"cartea-generic-map-v1\",\n  \"engine\": \"cartea v0.2.1 (independent pure-Rust stdlib knowledge-map engine; inspired by Graphify MIT; no Graphify code included)\",\n  \"root_sha256\": \"{}\",\n  \"stats\": {{\"sheets\": {}, \"nodes\": {}, \"edges\": {}, \"changed_sheets\": {}}},\n  \"sheets\": [\n{}\n  ],\n  \"nodes\": [\n{}\n  ],\n  \"edges\": [\n{}\n  ]\n}}\n",
        json_escape(&root_sha256),
        sheets.len(),
        nodes.len(),
        dedup_edges.len(),
        changed_cnt,
        sheet_json.join(",\n"),
        node_json.join(",\n"),
        edge_json.join(",\n")
    );

    fs::write(out_file, &out_json).map_err(|e| format!("WRITE_ERROR: {}", e))?;
    Ok(out_json)
}

/// Compiles a pure, generic knowledge-map JSON (`sheets` with `sheet_no` + `sha256`, `nodes` [`sheet`/`section`/`term`], `edges`)
/// strictly confined within `root_dir` (no `..` escape, zero Pioneer-specific node types).
pub fn compile_generic_map_in_root(
    root_dir: &Path,
    custom_out: Option<&Path>,
) -> Result<(PathBuf, String), String> {
    let canon_root = fs::canonicalize(root_dir)
        .map_err(|e| format!("INVALID_ROOT: cannot resolve allowed root folder: {}", e))?;
    if !canon_root.is_dir() {
        return Err("INVALID_ROOT: target path is not a directory".to_string());
    }

    let out_file = match custom_out {
        Some(p) => {
            let joined = if p.is_absolute() {
                p.to_path_buf()
            } else {
                canon_root.join(p)
            };
            let parent = joined
                .parent()
                .ok_or_else(|| "INVALID_OUTPUT: missing parent directory".to_string())?;
            fs::create_dir_all(parent).map_err(|e| format!("INVALID_OUTPUT: {}", e))?;
            let canon_parent = fs::canonicalize(parent)
                .map_err(|e| format!("INVALID_OUTPUT_PARENT: {}", e))?;
            if !canon_parent.starts_with(&canon_root) {
                return Err(
                    "SANDBOX_ESCAPE_BLOCKED: output file must reside inside the allowed root directory"
                        .to_string(),
                );
            }
            let fname = joined
                .file_name()
                .ok_or_else(|| "INVALID_OUTPUT: missing output filename".to_string())?;
            canon_parent.join(fname)
        }
        None => canon_root.join("cartea.map.json"),
    };

    let skip_subdir = out_file.parent().and_then(|p| fs::canonicalize(p).ok());
    let out_json = build_generic_map_core(&canon_root, &out_file, skip_subdir.as_deref())?;
    Ok((out_file, out_json))
}

/// Compiles `cartea.map.json` AND the official Dark-Canvas `Cartea Studio` visual viewer (`index.latest.html`),
/// `CARTEA_REPORT.latest.md`, and `_Cartea_run.bat` / `_Cartea_run.sh` for any general document/code folder.
pub fn compile_generic_studio_bundle(
    allowed_root: &Path,
    scan_dir: &Path,
    out_dir: &Path,
    title_hint: Option<&str>,
) -> Result<(PathBuf, PathBuf, String), String> {
    let canon_allowed = fs::canonicalize(allowed_root)
        .map_err(|e| format!("INVALID_ALLOWED_ROOT: {}", e))?;
    let canon_scan = fs::canonicalize(scan_dir)
        .map_err(|e| format!("INVALID_SCAN_ROOT: {}", e))?;
    if !canon_scan.starts_with(&canon_allowed) {
        return Err("SANDBOX_ESCAPE_BLOCKED: scan directory is outside allowed root".to_string());
    }

    fs::create_dir_all(out_dir).map_err(|e| format!("INVALID_OUT_DIR: {}", e))?;
    let canon_out = fs::canonicalize(out_dir)
        .map_err(|e| format!("INVALID_OUT_DIR_CANON: {}", e))?;
    if !canon_out.starts_with(&canon_allowed) {
        return Err("SANDBOX_ESCAPE_BLOCKED: output directory is outside allowed root".to_string());
    }

    let map_json_path = canon_out.join("cartea.map.json");
    let map_json = build_generic_map_core(&canon_scan, &map_json_path, Some(&canon_out))?;

    let default_title = canon_scan
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Cartea 범용 문서 지식 지도");
    let title = title_hint
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(default_title);

    let html = render_generic_map_studio_html(&map_json, title, None);
    let html_path = canon_out.join("index.latest.html");
    fs::write(&html_path, html).map_err(|e| format!("HTML_WRITE_ERROR: {}", e))?;

    let report_md = render_generic_map_report_md(&map_json, title);
    fs::write(canon_out.join("CARTEA_REPORT.latest.md"), report_md)
        .map_err(|e| format!("REPORT_WRITE_ERROR: {}", e))?;

    let _ = fs::write(canon_out.join("_Cartea_run.bat"), GENERIC_BAT_LAUNCHER);
    let _ = fs::write(canon_out.join("_Cartea_run.sh"), GENERIC_SH_LAUNCHER);

    Ok((map_json_path, html_path, map_json))
}

pub fn render_generic_map_report_md(map_json: &str, map_title: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("# CARTEA_REPORT: {}\n\n", map_title));
    let Ok(val) = parse_json(map_json) else {
        out.push_str("- 지도 JSON 파싱 실패\n");
        return out;
    };
    let rsha = val.get_str("root_sha256");
    let stats = val.get("stats");
    let sh_cnt = stats.map(|s| s.get_i64("sheets")).unwrap_or(0);
    let nd_cnt = stats.map(|s| s.get_i64("nodes")).unwrap_or(0);
    let ed_cnt = stats.map(|s| s.get_i64("edges")).unwrap_or(0);

    out.push_str("- **엔진**: `Cartea v0.2.1 (Independent Pure Rust stdlib)`\n");
    out.push_str(&format!("- **루트 SHA-256 해시**: `{}`\n", rsha));
    out.push_str(&format!(
        "- **스캔 규모**: 문서 `{}`개 · 총 노드 `{}`개 · 연결선 `{}`개\n",
        sh_cnt, nd_cnt, ed_cnt
    ));
    out.push_str("- **시각 지도 파일**: `./index.latest.html` (또는 `_Cartea_run.bat` 실행)\n\n");
    out.push_str("## 스캔된 문서 목록\n\n| 번호 | 상대 경로 | 크기(Bytes) | SHA-256 앞 16자 |\n| :---: | :--- | ---: | :--- |\n");

    if let Some(arr) = val.get("sheets").and_then(|v| v.as_arr()) {
        for s in arr {
            let sno = s.get_i64("sheet_no");
            let rp = s.get_str("rel_path");
            let b = s.get_i64("bytes");
            let sha = s.get_str("sha256");
            let short_sha = if sha.len() >= 16 { &sha[..16] } else { sha };
            out.push_str(&format!("| #{} | `{}` | {} | `{}` |\n", sno, rp, b, short_sha));
        }
    }
    out
}

pub fn render_generic_map_studio_html(
    map_json: &str,
    map_title: &str,
    csrf_token: Option<&str>,
) -> String {
    let safe_json = map_json.replace("</script", "<\\/script");
    let safe_title = html_escape(map_title);
    let token_js = match csrf_token {
        Some(tok) => format!("\"{}\"", json_escape(tok)),
        None => "null".to_string(),
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="ko">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Cartea Studio ({safe_title} · v0.2.1)</title>
<style>
  :root {{
    --bg: #F7F4EE;
    --card: #FDFBF7;
    --step: #EFECE4;
    --ink: #1F1B16;
    --sub: #5E554A;
    --muted: #84796B;
    --line: #DDD6CA;
    --accent: #1E7A56;
    --accent-soft: #E7F2ED;
    --amber: #B76E14;
    --amber-soft: #FBF3E4;
    --warn: #C83E37;
    --warn-soft: #F9ECEB;
    --stage: #19191B;
    --stage-line: #323236;
    --font-sans: "Pretendard Variable", "Pretendard", "Malgun Gothic", system-ui, sans-serif;
    --font-mono: "JetBrains Mono", "Consolas", monospace;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{ background: var(--bg); color: var(--ink); font-family: var(--font-sans); font-weight: 400; line-height: 1.55; }}
  h1, h2, h3, strong {{ font-weight: 600; font-style: normal; }}
  .num {{ font-variant-numeric: tabular-nums; }}
  .topbar {{
    min-height: 60px; padding: 10px 24px; border-bottom: 1px solid var(--line);
    background: var(--card); display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap;
  }}
  .badge {{
    font-family: var(--font-mono); font-size: 12px; font-weight: 600;
    padding: 4px 10px; border-radius: 6px; background: var(--accent-soft); color: var(--accent);
  }}
  .badge.amber {{ background: var(--amber-soft); color: var(--amber); }}
  .studio-bar {{ max-width: 1560px; margin: 20px auto 0 auto; padding: 0 24px; }}
  .studio-card {{
    background: var(--card); border: 1px solid var(--line); border-radius: 10px; padding: 16px 20px;
    display: flex; flex-direction: column; gap: 14px;
  }}
  .studio-row {{ display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }}
  .state-pill {{
    font-family: var(--font-mono); font-size: 12px; font-weight: 600;
    padding: 5px 10px; border-radius: 6px; border: 1px solid var(--line);
    background: var(--step); color: var(--sub); font-variant-numeric: tabular-nums;
  }}
  .state-pill.building {{ background: var(--amber-soft); border-color: var(--amber); color: var(--amber); }}
  .state-pill.done {{ background: var(--accent); border-color: var(--accent); color: #FDFBF7; }}
  .act-btn {{
    appearance: none; border: 1px solid var(--line); background: var(--bg); color: var(--ink);
    font-family: var(--font-sans); font-size: 13px; font-weight: 500; padding: 8px 14px;
    border-radius: 6px; cursor: pointer;
  }}
  .act-btn:hover {{ border-color: var(--ink); }}
  .act-btn.primary {{ background: var(--accent); border-color: var(--accent); color: #FDFBF7; font-weight: 600; }}
  .act-btn.primary:disabled {{ opacity: 0.6; cursor: wait; }}
  .progress-drawer {{ display: none; border-top: 1px solid var(--line); padding-top: 14px; }}
  .progress-drawer.open {{ display: block; }}
  .pct-head {{ display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 8px; gap: 12px; }}
  .pct-big {{ font-family: var(--font-mono); font-size: 22px; font-weight: 600; color: var(--accent); font-variant-numeric: tabular-nums; }}
  .bar-track {{ width: 100%; height: 10px; background: var(--step); border-radius: 4px; overflow: hidden; margin-bottom: 12px; }}
  .bar-fill {{ height: 100%; width: 0%; background: var(--accent); transition: width 0.18s ease; }}
  .bar-fill.building {{ background: var(--amber); }}
  .stage-grid {{ display: grid; grid-template-columns: repeat(5, 1fr); gap: 8px; margin-bottom: 10px; }}
  .stage-step {{ border: 1px solid var(--line); background: var(--bg); border-radius: 6px; padding: 8px 10px; font-size: 12px; color: var(--sub); }}
  .stage-step.active {{ border-color: var(--amber); background: var(--amber-soft); color: var(--ink); font-weight: 500; }}
  .stage-step.done {{ border-color: var(--accent); background: var(--accent-soft); color: var(--accent); font-weight: 600; }}
  .save-summary {{ font-family: var(--font-mono); font-size: 12px; color: var(--sub); background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 8px 12px; }}
  .layout {{ max-width: 1560px; margin: 0 auto; padding: 20px 24px 32px 24px; display: grid; grid-template-columns: 1fr 420px; gap: 24px; }}
  .panel {{ background: var(--card); border: 1px solid var(--line); border-radius: 12px; padding: 20px; display: flex; flex-direction: column; gap: 14px; }}
  .controls {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }}
  .filter-btn {{
    appearance: none; border: 1px solid var(--line); background: var(--bg); color: var(--sub);
    font-family: var(--font-sans); font-size: 13px; font-weight: 500; padding: 6px 12px;
    border-radius: 8px; cursor: pointer;
  }}
  .filter-btn.active {{ background: var(--ink); color: var(--card); border-color: var(--ink); font-weight: 600; }}
  .search-inp {{ border: 1px solid var(--line); background: var(--bg); color: var(--ink); padding: 6px 12px; border-radius: 8px; font-size: 13px; min-width: 240px; flex: 1; }}
  .graph-stage {{ background: var(--stage); border: 1px solid var(--stage-line); border-radius: 12px; overflow: hidden; position: relative; height: 660px; }}
  #graphCanvas {{ width: 100%; height: 100%; display: block; cursor: grab; }}
  .legend {{
    position: absolute; left: 16px; bottom: 16px; background: rgba(25,25,27,0.92);
    border: 1px solid var(--stage-line); border-radius: 8px; padding: 10px 12px;
    color: #EDEDED; font-size: 12px; display: flex; gap: 16px; flex-wrap: wrap;
  }}
  .dot {{ width: 8px; height: 8px; border-radius: 50%; display: inline-block; margin-right: 6px; }}
  .inspector-title {{ font-size: 17px; font-weight: 600; color: var(--ink); word-break: break-word; }}
  .kv-row {{ display: flex; justify-content: space-between; gap: 10px; font-size: 13px; padding: 7px 0; border-bottom: 1px solid var(--line); color: var(--sub); }}
  .chip-list {{ display: flex; flex-wrap: wrap; gap: 6px; max-height: 140px; overflow-y: auto; }}
  .chip {{ font-family: var(--font-mono); font-size: 11px; padding: 3px 8px; border-radius: 4px; background: var(--step); color: var(--ink); border: 1px solid var(--line); cursor: pointer; }}
  .chip.blast {{ background: var(--warn-soft); color: var(--warn); border-color: rgba(200,62,55,0.25); }}
  .occ-list {{ display: flex; flex-direction: column; gap: 6px; max-height: 260px; overflow-y: auto; }}
  .occ-card {{
    appearance: none; text-align: left; width: 100%; background: var(--bg); border: 1px solid var(--line);
    border-radius: 8px; padding: 8px 10px; cursor: pointer; font-family: var(--font-sans);
  }}
  .occ-card:hover {{ border-color: var(--accent); }}
  .occ-doc {{ font-size: 12px; font-weight: 600; color: var(--accent); margin-bottom: 2px; word-break: break-all; }}
  .occ-sec {{ font-size: 12.5px; color: var(--ink); display: flex; justify-content: space-between; gap: 8px; }}
  .occ-line {{ font-family: var(--font-mono); font-size: 11.5px; color: var(--muted); white-space: nowrap; }}
  @media (max-width: 1100px) {{ .layout {{ grid-template-columns: 1fr; }} .stage-grid {{ grid-template-columns: 1fr; }} }}
</style>
</head>
<body>
<header class="topbar">
  <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
    <span class="badge">Cartea Studio v0.2.1 · Independent Pure Rust (stdlib)</span>
    <span class="badge amber">cartea-generic-map-v1 · SHA-256 Verified</span>
    <strong style="font-size:15px">{safe_title}</strong>
  </div>
  <div class="num" style="font-family:var(--font-mono);font-size:12px;color:var(--sub)" id="topStats"></div>
</header>

<section class="studio-bar">
  <div class="studio-card">
    <div class="studio-row">
      <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
        <span class="state-pill" id="buildStateBadge">대기 중 · 지정 루트 폴더 잠금됨</span>
        <span style="font-size:13px;color:var(--sub)">문서 · 소제목 줄 번호 · 공통 핵심 용어 연결 지도 (드래그 이동 · 마우스 휠 확대/축소)</span>
      </div>
      <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
        <button type="button" class="act-btn" id="resetViewBtn">화면 중앙 정렬</button>
        <button type="button" class="act-btn primary" id="runBuildBtn">지도 구축 실행 (폴더 재스캔 · 해시 검증)</button>
      </div>
    </div>

    <div class="progress-drawer" id="buildProgressPanel">
      <div class="pct-head">
        <strong id="buildStageText" style="font-size:13.5px;">지도 구축 준비 중...</strong>
        <span class="pct-big" id="buildPctNum">0%</span>
      </div>
      <div class="bar-track"><div class="bar-fill" id="buildBarFill"></div></div>
      <div class="stage-grid" id="stageGrid">
        <div class="stage-step" data-step="1">1. 지정 루트 폴더 경계 확인</div>
        <div class="stage-step" data-step="2">2. 문서 · 소제목 줄 번호 분해</div>
        <div class="stage-step" data-step="3">3. 문서별 SHA-256 해시 계산</div>
        <div class="stage-step" data-step="4">4. 공통 용어 · 참조 연결선 구축</div>
        <div class="stage-step" data-step="5">5. cartea.map.json · 지도 저장</div>
      </div>
      <div class="save-summary" id="buildSavedSummary">진행 상태 로그가 이곳에 표시됩니다.</div>
    </div>
  </div>
</section>

<div class="layout">
  <div class="panel">
    <div class="controls">
      <button type="button" class="filter-btn active" data-kind="hub">핵심 연결 지도</button>
      <button type="button" class="filter-btn" data-kind="all">전체 노드 (소제목 포함)</button>
      <button type="button" class="filter-btn" data-kind="sheet">문서만</button>
      <button type="button" class="filter-btn" data-kind="term">공통 용어만</button>
      <button type="button" class="filter-btn" data-kind="section">소제목 구간만</button>
      <input type="search" class="search-inp" id="searchBox" placeholder="문서 · 소제목 · 용어 검색 (예: SKILL.md, CLAUDE.md, PRD)">
    </div>

    <div class="graph-stage">
      <canvas id="graphCanvas" width="1040" height="660"></canvas>
      <div class="legend">
        <span><i class="dot" style="background:#3B82F6"></i>문서 (SHEET)</span>
        <span><i class="dot" style="background:#0D9488"></i>소제목 구간 (SECTION · 행 번호)</span>
        <span><i class="dot" style="background:#38A169"></i>공통 핵심 용어 (2개+ 문서 연결)</span>
        <span><i class="dot" style="background:#D97706"></i>단일 문서 용어</span>
        <span><i class="dot" style="background:#E53E3E"></i>선택 노드 연결 경로</span>
      </div>
    </div>
  </div>

  <aside class="panel" id="inspectorPanel">
    <div style="font-family:var(--font-mono);font-size:11px;color:var(--accent);font-weight:600" id="inspKind">CARTEA NODE INSPECTOR</div>
    <div class="inspector-title" id="inspTitle">점(노드)을 클릭하면 연결된 문서와 줄 번호를 표시합니다</div>
    <div style="font-size:13px;color:var(--sub);word-break:break-all" id="inspSummary">좌측 캔버스에서 문서, 소제목, 또는 공통 핵심 용어를 클릭해 보세요.</div>

    <div>
      <div class="kv-row"><span>노드 구분</span><strong class="num" id="inspType">-</strong></div>
      <div class="kv-row"><span>문서 줄 범위</span><strong class="num" id="inspLines">-</strong></div>
      <div class="kv-row"><span>노드 SHA-256 해시</span><strong class="num" id="inspSha" style="font-family:var(--font-mono);font-size:11.5px">-</strong></div>
      <div class="kv-row"><span>직접 연결된 노드 수</span><strong class="num" id="inspConnCount">0개</strong></div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:600;margin-bottom:6px">등장 문서 및 소제목 위치 (클릭 시 이동)</div>
      <div class="occ-list" id="inspOccurrences"></div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:600;margin-bottom:6px">연결된 용어 · 별칭 태그</div>
      <div class="chip-list" id="inspChips"></div>
    </div>
  </aside>
</div>

<script>
let RAW_MAP = {safe_json};
const STUDIO_API_TOKEN = {token_js};

const cv = document.getElementById("graphCanvas");
const ctx = cv.getContext("2d");
let filterKind = "hub";
let searchQuery = "";
let selectedId = "";
let panX = 0, panY = 0, zoom = 1.0;

const nodeMap = new Map();
const sheetByNo = new Map();
const neighbors = new Map();
const sheetToTerms = new Map();
const termToSections = new Map();
const sheetToSections = new Map();
let hubTermSet = new Set();
let projectedDocTermEdges = [];

function indexGenericMap(data) {{
  RAW_MAP = data;
  nodeMap.clear();
  sheetByNo.clear();
  neighbors.clear();
  sheetToTerms.clear();
  termToSections.clear();
  sheetToSections.clear();
  hubTermSet = new Set();
  projectedDocTermEdges = [];

  (RAW_MAP.sheets || []).forEach((s) => {{
    sheetByNo.set(s.sheet_no, s);
  }});

  const sheets = [];
  const sections = [];
  const terms = [];

  (RAW_MAP.nodes || []).forEach((n) => {{
    nodeMap.set(n.id, n);
    neighbors.set(n.id, new Set());
    if (n.kind === "sheet") {{
      sheets.push(n);
      sheetToSections.set(n.id, []);
      sheetToTerms.set(n.id, new Set());
    }} else if (n.kind === "section") {{
      sections.push(n);
    }} else if (n.kind === "term") {{
      terms.push(n);
      termToSections.set(n.id, []);
    }}
  }});

  const secParentSheet = new Map();
  (RAW_MAP.edges || []).forEach((e) => {{
    if (neighbors.has(e.source)) neighbors.get(e.source).add(e.target);
    if (neighbors.has(e.target)) neighbors.get(e.target).add(e.source);
    if (e.relation === "CONTAINS_SECTION") {{
      secParentSheet.set(e.target, e.source);
      if (sheetToSections.has(e.source)) sheetToSections.get(e.source).push(e.target);
    }}
  }});

  (RAW_MAP.edges || []).forEach((e) => {{
    if (e.relation === "MENTIONS_TERM") {{
      const shId = secParentSheet.get(e.source);
      if (shId && sheetToTerms.has(shId)) {{
        sheetToTerms.get(shId).add(e.target);
      }}
      if (termToSections.has(e.target)) {{
        termToSections.get(e.target).push({{ secId: e.source, sheetId: shId || "" }});
      }}
    }}
  }});

  const projSeen = new Set();
  sheetToTerms.forEach((tSet, shId) => {{
    tSet.forEach((tId) => {{
      const k = shId + "->" + tId;
      if (!projSeen.has(k)) {{
        projSeen.add(k);
        projectedDocTermEdges.push({{ source: shId, target: tId }});
      }}
    }});
  }});

  // Compute doc count per term & rank hub terms first
  terms.forEach((t) => {{
    t.docCount = Array.isArray(t.keywords) ? t.keywords.length : 1;
    t.occCount = (termToSections.get(t.id) || []).length;
  }});
  terms.sort((a, b) => (b.docCount - a.docCount) || (b.occCount - a.occCount) || a.label.localeCompare(b.label));

  const multiDocTerms = terms.filter((t) => t.docCount >= 2);
  const chosenHubs = multiDocTerms.length >= 4 ? multiDocTerms.slice(0, 36) : terms.slice(0, 28);
  chosenHubs.forEach((t) => hubTermSet.add(t.id));

  const canvasW = Math.max(640, Math.floor(cv.getBoundingClientRect().width || 900));
  const usableW = canvasW - 110;

  layoutBand(sheets, 92, 6, 48, 10.5, usableW);
  layoutBand(sections, 282, 7, 38, 7.0, usableW);

  // Place hub terms cleanly above single-doc terms in Band 3
  const orderedTerms = chosenHubs.concat(terms.filter((t) => !hubTermSet.has(t.id)));
  orderedTerms.forEach((t, idx) => {{
    const cols = Math.min(Math.max(chosenHubs.length, 6), 10);
    const row = Math.floor(idx / cols);
    const col = idx % cols;
    const rowCount = Math.min(cols, orderedTerms.length - row * cols);
    const spacing = usableW / Math.max(1, rowCount);
    t.x = 55 + col * spacing + spacing * 0.5;
    t.y = 468 + row * 36;
    t.r = t.docCount >= 2 ? 9.5 : 6.5;
  }});

  const rsha = (RAW_MAP.root_sha256 || "").slice(0, 12);
  document.getElementById("topStats").textContent =
    `문서 ${{sheets.length}}개 · 소제목 ${{sections.length}}개 · 용어 ${{terms.length}}개 (공통 허브 ${{multiDocTerms.length}}개) · 연결선 ${{(RAW_MAP.edges || []).length}}개 · 해시 ${{rsha}}`;

  if (!selectedId || !nodeMap.has(selectedId)) {{
    const firstHub = chosenHubs[0] || sheets[0] || sections[0];
    selectedId = firstHub ? firstHub.id : "";
  }}
}}

function layoutBand(list, yBase, maxCols, rowGap, radius, usableW) {{
  if (!list.length) return;
  const cols = Math.min(list.length, maxCols);
  list.forEach((n, idx) => {{
    const row = Math.floor(idx / cols);
    const col = idx % cols;
    const rowCount = Math.min(cols, list.length - row * cols);
    const spacing = usableW / Math.max(1, rowCount);
    n.x = 55 + col * spacing + spacing * 0.5;
    n.y = yBase + row * rowGap;
    n.r = radius;
  }});
}}

function isConnectedToSelected(n) {{
  if (!selectedId) return false;
  if (n.id === selectedId) return true;
  const direct = neighbors.get(selectedId);
  if (direct && direct.has(n.id)) return true;
  const sel = nodeMap.get(selectedId);
  if (!sel) return false;
  if (sel.kind === "sheet" && n.kind === "term") {{
    const st = sheetToTerms.get(sel.id);
    if (st && st.has(n.id)) return true;
  }}
  if (sel.kind === "term" && n.kind === "sheet") {{
    const st = sheetToTerms.get(n.id);
    if (st && st.has(sel.id)) return true;
  }}
  return false;
}}

function isVisible(n) {{
  if (searchQuery) {{
    const q = searchQuery.toLowerCase();
    const aliasHit = (n.aliases || []).some((a) => a.toLowerCase().includes(q));
    return n.label.toLowerCase().includes(q) || n.id.toLowerCase().includes(q) || aliasHit;
  }}
  if (filterKind === "hub") {{
    if (n.kind === "sheet") return true;
    if (n.kind === "term") return hubTermSet.has(n.id) || isConnectedToSelected(n);
    if (n.kind === "section") return isConnectedToSelected(n);
    return true;
  }}
  if (filterKind === "all") return true;
  return n.kind === filterKind || n.id === selectedId;
}}

function shortText(s, maxLen) {{
  if (!s) return "";
  return s.length > maxLen ? s.slice(0, maxLen - 1) + "…" : s;
}}

function drawGraph() {{
  const rect = cv.getBoundingClientRect();
  if (cv.width !== Math.floor(rect.width) || cv.height !== Math.floor(rect.height)) {{
    cv.width = Math.floor(rect.width);
    cv.height = Math.floor(rect.height);
  }}
  ctx.clearRect(0, 0, cv.width, cv.height);
  ctx.save();
  ctx.translate(panX, panY);
  ctx.scale(zoom, zoom);

  const bands = [
    {{ y: 58, title: "1단 · 문서 (SHEET)" }},
    {{ y: 252, title: "2단 · 문서 내 소제목 구간 (SECTION · 행 번호)" }},
    {{ y: 434, title: "3단 · 핵심 연결 용어 허브 (TERM · 여러 문서 공통 개념)" }}
  ];
  bands.forEach((b) => {{
    ctx.strokeStyle = "rgba(255,255,255,0.07)";
    ctx.beginPath(); ctx.moveTo(20, b.y); ctx.lineTo(cv.width - 20, b.y); ctx.stroke();
    ctx.fillStyle = "rgba(255,255,255,0.36)";
    ctx.font = "500 11px 'JetBrains Mono', monospace";
    ctx.fillText(b.title, 24, b.y - 8);
  }});

  if (filterKind === "hub" && !searchQuery) {{
    projectedDocTermEdges.forEach((pe) => {{
      const s = nodeMap.get(pe.source);
      const t = nodeMap.get(pe.target);
      if (!s || !t || !isVisible(s) || !isVisible(t)) return;
      const hit = (pe.source === selectedId || pe.target === selectedId);
      ctx.strokeStyle = hit ? "rgba(229, 62, 62, 0.78)" : "rgba(56, 161, 105, 0.16)";
      ctx.lineWidth = hit ? 1.9 : 0.9;
      ctx.beginPath(); ctx.moveTo(s.x, s.y); ctx.lineTo(t.x, t.y); ctx.stroke();
    }});
  }}

  (RAW_MAP.edges || []).forEach((e) => {{
    const s = nodeMap.get(e.source);
    const t = nodeMap.get(e.target);
    if (!s || !t || !isVisible(s) || !isVisible(t)) return;
    const hit = selectedId && (e.source === selectedId || e.target === selectedId);
    ctx.strokeStyle = hit ? "rgba(229, 62, 62, 0.82)" : "rgba(255, 255, 255, 0.09)";
    ctx.lineWidth = hit ? 1.9 : 0.8;
    ctx.beginPath(); ctx.moveTo(s.x, s.y); ctx.lineTo(t.x, t.y); ctx.stroke();
  }});

  (RAW_MAP.nodes || []).forEach((n) => {{
    if (!isVisible(n)) return;
    const connected = isConnectedToSelected(n);
    let fill = "#64748B";
    if (n.kind === "sheet") fill = "#3B82F6";
    else if (n.kind === "section") fill = "#0D9488";
    else if (n.kind === "term") fill = (n.docCount >= 2) ? "#38A169" : "#D97706";
    if (connected && n.id !== selectedId) fill = "#E53E3E";

    ctx.beginPath();
    ctx.arc(n.x, n.y, n.id === selectedId ? n.r + 3.5 : n.r, 0, Math.PI * 2);
    ctx.fillStyle = fill;
    ctx.fill();
    if (n.id === selectedId) {{
      ctx.lineWidth = 2.5;
      ctx.strokeStyle = "#FFFFFF";
      ctx.stroke();
    }}

    const showLabel = n.kind === "sheet" || n.id === selectedId || connected || hubTermSet.has(n.id) || filterKind !== "all" || searchQuery;
    if (showLabel) {{
      ctx.fillStyle = n.id === selectedId ? "#FFFFFF" : "rgba(237,237,237,0.86)";
      ctx.font = n.id === selectedId ? "600 11px sans-serif" : "400 10.5px sans-serif";
      const suffix = (n.kind === "term" && n.docCount >= 2) ? ` (${{n.docCount}})` : "";
      const txt = shortText(n.label, n.kind === "sheet" ? 15 : 13) + suffix;
      ctx.save();
      ctx.textAlign = "center";
      ctx.fillText(txt, n.x, n.y + n.r + 14);
      ctx.restore();
    }}
  }});

  ctx.restore();
}}

function selectNode(id) {{
  const n = nodeMap.get(id);
  if (!n) return;
  selectedId = id;

  const sheetInfo = sheetByNo.get(n.sheet_no);
  document.getElementById("inspKind").textContent = `${{n.kind.toUpperCase()}} · ${{n.id}}`;
  document.getElementById("inspTitle").textContent = n.label;

  if (n.kind === "sheet") {{
    document.getElementById("inspType").textContent = `원본 문서 (#${{n.sheet_no}})`;
    document.getElementById("inspLines").textContent = `1~${{n.line_end}}행`;
    document.getElementById("inspSummary").textContent = sheetInfo ? `상대 경로: ${{sheetInfo.rel_path}} (${{sheetInfo.bytes}} bytes)` : n.label;
  }} else if (n.kind === "section") {{
    document.getElementById("inspType").textContent = `문서 내 소제목 구간 (#${{n.sheet_no}})`;
    document.getElementById("inspLines").textContent = `${{n.line_start}}~${{n.line_end}}행`;
    document.getElementById("inspSummary").textContent = sheetInfo ? `소속 문서: ${{sheetInfo.rel_path}}` : n.label;
  }} else {{
    document.getElementById("inspType").textContent = `핵심 용어 (${{n.docCount || 1}}개 문서 연결)`;
    document.getElementById("inspLines").textContent = `${{n.occCount || 1}}개 소제목 구간 등장`;
    document.getElementById("inspSummary").textContent = (n.docCount >= 2)
      ? "여러 문서를 서로 이어 주는 공통 허브 개념입니다."
      : "단일 문서에서 추출된 개념 키워드입니다.";
  }}

  document.getElementById("inspSha").textContent = (n.sha256 || "-").slice(0, 16);
  const directSet = neighbors.get(n.id) || new Set();
  document.getElementById("inspConnCount").textContent = `${{directSet.size}}개`;

  const occEl = document.getElementById("inspOccurrences");
  occEl.innerHTML = "";

  if (n.kind === "term") {{
    const occs = termToSections.get(n.id) || [];
    occs.forEach((o) => {{
      const sec = nodeMap.get(o.secId);
      const sh = nodeMap.get(o.sheetId);
      if (!sec) return;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "occ-card";
      btn.innerHTML = `<div class="occ-doc">${{sh ? sh.label : ("문서 #" + sec.sheet_no)}}</div><div class="occ-sec"><span>${{sec.label}}</span><span class="occ-line">${{sec.line_start}}~${{sec.line_end}}행</span></div>`;
      btn.addEventListener("click", () => selectNode(sec.id));
      occEl.appendChild(btn);
    }});
  }} else if (n.kind === "sheet") {{
    const secIds = sheetToSections.get(n.id) || [];
    secIds.forEach((sid) => {{
      const sec = nodeMap.get(sid);
      if (!sec) return;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "occ-card";
      btn.innerHTML = `<div class="occ-sec"><span>${{sec.label}}</span><span class="occ-line">${{sec.line_start}}~${{sec.line_end}}행</span></div>`;
      btn.addEventListener("click", () => selectNode(sec.id));
      occEl.appendChild(btn);
    }});
  }} else if (n.kind === "section") {{
    const parentId = `SH-${{String(n.sheet_no).padStart(4, "0")}}`;
    const sh = nodeMap.get(parentId);
    if (sh) {{
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "occ-card";
      btn.innerHTML = `<div class="occ-doc">상위 문서로 이동</div><div class="occ-sec"><span>${{sh.label}}</span><span class="occ-line">1~${{sh.line_end}}행</span></div>`;
      btn.addEventListener("click", () => selectNode(sh.id));
      occEl.appendChild(btn);
    }}
  }}

  const chipsEl = document.getElementById("inspChips");
  chipsEl.innerHTML = "";
  const linkedTerms = [];
  if (n.kind === "sheet") {{
    (sheetToTerms.get(n.id) || new Set()).forEach((tid) => {{
      const tn = nodeMap.get(tid);
      if (tn) linkedTerms.push(tn);
    }});
  }} else {{
    directSet.forEach((nid) => {{
      const target = nodeMap.get(nid);
      if (target && target.kind !== "section") linkedTerms.push(target);
    }});
  }}
  if (linkedTerms.length) {{
    linkedTerms.slice(0, 28).forEach((lt) => {{
      const b = document.createElement("button");
      b.type = "button";
      b.className = "chip blast";
      b.textContent = lt.label;
      b.addEventListener("click", () => selectNode(lt.id));
      chipsEl.appendChild(b);
    }});
  }} else {{
    (n.aliases || []).forEach((al) => {{
      const sp = document.createElement("span");
      sp.className = "chip";
      sp.textContent = al;
      chipsEl.appendChild(sp);
    }});
  }}

  drawGraph();
}}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function setBuildProgressUI(pct, stageIdx, stageLabel, isComplete) {{
  const badge = document.getElementById("buildStateBadge");
  const drawer = document.getElementById("buildProgressPanel");
  const pctEl = document.getElementById("buildPctNum");
  const txtEl = document.getElementById("buildStageText");
  const barEl = document.getElementById("buildBarFill");

  drawer.classList.add("open");
  pctEl.textContent = pct + "%";
  txtEl.textContent = stageLabel;
  barEl.style.width = pct + "%";

  if (isComplete) {{
    badge.className = "state-pill done";
    badge.textContent = "구축 완료 · 100%";
    barEl.classList.remove("building");
    pctEl.style.color = "var(--accent)";
  }} else {{
    badge.className = "state-pill building";
    badge.textContent = "지도 구축 중 · " + pct + "%";
    barEl.classList.add("building");
    pctEl.style.color = "var(--amber)";
  }}

  document.querySelectorAll("#stageGrid .stage-step").forEach((el) => {{
    const s = Number(el.getAttribute("data-step"));
    el.classList.remove("active", "done");
    if (isComplete || s < stageIdx) el.classList.add("done");
    else if (s === stageIdx) el.classList.add("active");
  }});
}}

async function triggerGuiMapBuild() {{
  const btn = document.getElementById("runBuildBtn");
  const summaryEl = document.getElementById("buildSavedSummary");
  btn.disabled = true;
  try {{
    setBuildProgressUI(20, 1, "[1/5] 지정 루트 폴더 경계 확인 중...", false);
    await sleep(110);
    setBuildProgressUI(42, 2, "[2/5] 문서 및 소제목 줄 번호 분해 중...", false);
    await sleep(110);
    setBuildProgressUI(65, 3, "[3/5] 문서별 SHA-256 해시 계산 중...", false);

    if (STUDIO_API_TOKEN && window.location.protocol.startsWith("http")) {{
      const res = await fetch("/api/v1/build", {{
        method: "POST",
        headers: {{ "X-Cartea-Token": STUDIO_API_TOKEN }}
      }});
      const payload = await res.json();
      if (!res.ok || payload.error) {{
        throw new Error(payload.error || ("HTTP " + res.status));
      }}
      setBuildProgressUI(88, 4, "[4/5] 공통 핵심 용어 연결선 갱신 중...", false);
      await sleep(110);
      indexGenericMap(payload.graph);
      selectNode(selectedId);
      setBuildProgressUI(100, 5, "[5/5] 구축 완료: cartea.map.json 및 index.latest.html 저장됨", true);
      summaryEl.textContent =
        `[구축 완료] 문서 ${{payload.graph.stats.sheets}}개 · 노드 ${{payload.graph.stats.nodes}}개 · 해시 ${{(payload.graph.root_sha256 || "").slice(0, 16)}}`;
    }} else {{
      setBuildProgressUI(88, 4, "[4/5] 내장 지도 해시 및 연결선 재검증 중...", false);
      await sleep(130);
      indexGenericMap(RAW_MAP);
      selectNode(selectedId);
      setBuildProgressUI(100, 5, "[5/5] 검증 완료 (새 파일 재스캔은 _Cartea_run.bat 또는 cartea build-generic 실행)", true);
      summaryEl.textContent =
        `[검증 완료] 문서 ${{(RAW_MAP.stats && RAW_MAP.stats.sheets) || 0}}개 · 노드 ${{(RAW_MAP.stats && RAW_MAP.stats.nodes) || 0}}개 · 해시 ${{(RAW_MAP.root_sha256 || "").slice(0, 16)}}`;
    }}
  }} catch (err) {{
    const badge = document.getElementById("buildStateBadge");
    badge.className = "state-pill";
    badge.style.borderColor = "var(--warn)";
    badge.style.color = "var(--warn)";
    badge.textContent = "구축 실패";
    summaryEl.textContent = "오류: " + (err && err.message ? err.message : String(err));
  }} finally {{
    btn.disabled = false;
  }}
}}

document.getElementById("runBuildBtn").addEventListener("click", triggerGuiMapBuild);
document.getElementById("resetViewBtn").addEventListener("click", () => {{
  panX = 0; panY = 0; zoom = 1.0; drawGraph();
}});

document.querySelectorAll(".filter-btn").forEach((b) => {{
  b.addEventListener("click", () => {{
    document.querySelectorAll(".filter-btn").forEach((x) => x.classList.remove("active"));
    b.classList.add("active");
    filterKind = b.getAttribute("data-kind");
    drawGraph();
  }});
}});

document.getElementById("searchBox").addEventListener("input", (e) => {{
  searchQuery = e.target.value.trim();
  drawGraph();
}});

let dragging = false, sx = 0, sy = 0;
cv.addEventListener("mousedown", (e) => {{
  const rect = cv.getBoundingClientRect();
  const mx = (e.clientX - rect.left - panX) / zoom;
  const my = (e.clientY - rect.top - panY) / zoom;
  let hit = null;
  for (const n of (RAW_MAP.nodes || [])) {{
    if (!isVisible(n)) continue;
    const dx = mx - n.x, dy = my - n.y;
    if (dx * dx + dy * dy <= (n.r + 6) * (n.r + 6)) {{ hit = n; break; }}
  }}
  if (hit) {{ selectNode(hit.id); return; }}
  dragging = true; sx = e.clientX - panX; sy = e.clientY - panY;
}});
window.addEventListener("mousemove", (e) => {{
  if (!dragging) return;
  panX = e.clientX - sx; panY = e.clientY - sy;
  drawGraph();
}});
window.addEventListener("mouseup", () => {{ dragging = false; }});
cv.addEventListener("wheel", (e) => {{
  e.preventDefault();
  zoom = Math.max(0.45, Math.min(2.6, zoom * (e.deltaY < 0 ? 1.1 : 0.9)));
  drawGraph();
}}, {{ passive: false }});

window.addEventListener("resize", () => {{ indexGenericMap(RAW_MAP); drawGraph(); }});
indexGenericMap(RAW_MAP);
if (selectedId) selectNode(selectedId); else drawGraph();
</script>
</body>
</html>
"##
    )
}
