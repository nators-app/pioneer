use crate::json_min::{json_escape, parse_json};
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
        "md" | "txt" | "json" | "jsonl" | "csv" | "tsv" | "toml" | "yaml" | "yml" | "rs" | "py" | "ts" | "js" | "html" | "xml"
    )
}

fn is_skipped_dir(name: &str) -> bool {
    name.starts_with('.')
        || name.eq_ignore_ascii_case("target")
        || name.eq_ignore_ascii_case("node_modules")
        || name.eq_ignore_ascii_case("__pycache__")
}

fn collect_files_strictly_in_root(
    canon_root: &Path,
    cur: &Path,
    skip_out_canon: Option<&Path>,
    out: &mut Vec<(String, PathBuf)>,
) {
    let Ok(entries) = fs::read_dir(cur) else { return };
    for entry in entries.flatten() {
        let raw_p = entry.path();
        // Reject symlinks escaping canon_root via canonicalize + starts_with
        let Ok(canon_p) = fs::canonicalize(&raw_p) else { continue };
        if !canon_p.starts_with(canon_root) {
            continue;
        }
        if let Some(skip_p) = skip_out_canon {
            if canon_p == skip_p {
                continue;
            }
        }
        let Some(fname) = canon_p.file_name().and_then(|n| n.to_str()) else { continue };
        if canon_p.is_dir() {
            if !is_skipped_dir(fname) {
                collect_files_strictly_in_root(canon_root, &canon_p, skip_out_canon, out);
            }
        } else if canon_p.is_file() {
            if fname == "cartea.map.json" || fname == "graph.latest.json" || fname == "cartea.anchor.json" {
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
            if candidate.chars().count() >= 2
                && candidate.chars().count() <= 40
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

    // 3. JSON / TOML key definitions `"key":`
    for line in text.lines().take(120) {
        let trimmed = line.trim();
        if let Some(rest_q) = trimmed.strip_prefix('"') {
            if let Some(end_q) = rest_q.find('"') {
                let key = &rest_q[..end_q];
                let after_q = rest_q[end_q + 1..].trim_start();
                if after_q.starts_with(':') && key.len() >= 2 && key.len() <= 32 {
                    if seen.insert(key.to_string()) {
                        found.push(key.to_string());
                    }
                }
            }
        }
    }

    found.into_iter().take(24).collect()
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
                            sections.push((cur_title, cur_start, lineno.saturating_sub(1).max(cur_start), cur_buf));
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

/// Compiles a pure, generic knowledge-map JSON (`sheets` with `sheet_no` + `sha256`, `nodes` [`sheet`/`section`/`term`], `edges`)
/// strictly confined within `root_dir` (no `..` escape, no network, no GUI, zero Pioneer-specific node types).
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
                return Err("SANDBOX_ESCAPE_BLOCKED: output file must reside inside the allowed root directory".to_string());
            }
            let fname = joined
                .file_name()
                .ok_or_else(|| "INVALID_OUTPUT: missing output filename".to_string())?;
            canon_parent.join(fname)
        }
        None => canon_root.join("cartea.map.json"),
    };

    let prev_hashes = read_previous_sheet_hashes(&out_file);
    let existing_out_canon = fs::canonicalize(&out_file).ok();

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    collect_files_strictly_in_root(&canon_root, &canon_root, existing_out_canon.as_deref(), &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut sheets: Vec<GenericSheet> = Vec::new();
    let mut nodes: Vec<GenericNode> = Vec::new();
    let mut edges: Vec<GenericEdge> = Vec::new();

    // Term table: canonical_lower -> (term_node_id, display_label, BTreeSet<alias>, BTreeSet<sheet_no>)
    let mut term_registry: BTreeMap<String, (String, String, BTreeSet<String>, BTreeSet<usize>)> =
        BTreeMap::new();
    // Sheet filename -> sheet_id lookup for cross-sheet reference edges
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

            // Link co-occurring terms within the same section (bounded to top 4 to prevent edge explosion)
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

    // Materialize `term` nodes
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

    // Cross-sheet reference edges (`REFERENCES_SHEET`)
    for (src_sheet_id, text) in &sheet_raw_texts {
        for (target_fname, target_sheet_id) in &filename_to_sheet {
            if src_sheet_id != target_sheet_id && target_fname.len() >= 4 && text.contains(target_fname.as_str()) {
                edges.push(GenericEdge {
                    source: src_sheet_id.clone(),
                    target: target_sheet_id.clone(),
                    relation: "REFERENCES_SHEET".to_string(),
                });
            }
        }
    }

    // Deduplicate edges deterministically
    let mut unique_edges = BTreeSet::new();
    let mut dedup_edges = Vec::new();
    for e in edges {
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
        "{{\n  \"format\": \"cartea-generic-map-v1\",\n  \"engine\": \"cartea (independent pure-Rust stdlib knowledge-map engine; inspired by Graphify MIT; no Graphify code included)\",\n  \"root_sha256\": \"{}\",\n  \"stats\": {{\"sheets\": {}, \"nodes\": {}, \"edges\": {}, \"changed_sheets\": {}}},\n  \"sheets\": [\n{}\n  ],\n  \"nodes\": [\n{}\n  ],\n  \"edges\": [\n{}\n  ]\n}}\n",
        json_escape(&root_sha256),
        sheets.len(),
        nodes.len(),
        dedup_edges.len(),
        changed_cnt,
        sheet_json.join(",\n"),
        node_json.join(",\n"),
        edge_json.join(",\n")
    );

    fs::write(&out_file, &out_json).map_err(|e| format!("WRITE_ERROR: {}", e))?;
    Ok((out_file, out_json))
}
