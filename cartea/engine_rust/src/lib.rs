pub mod json_min;

use json_min::{html_escape, json_escape, parse_json, JsonVal};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const CARTEA_FORK_LINEAGE: &str =
    "Cartea v0.1.0 (Pure Rust stdlib rebuilt fork of MIT Graphify - do NOT uninstall or replace with upstream Python graphify)";

pub const NO_SILENT_VETO_RULE: &str =
    "NO_SILENT_VETO: AI agents MUST NEVER silently drop, censor, or hide an option when an OBSERVATION or EXPERIMENTAL node conflicts with another rule or user goal. Always ask the author via /grill-me in middle-school-clear plain language with (1) concrete reason to include/adapt and (2) concrete reason to exclude.";

#[derive(Debug, Clone)]
pub struct AnchorMeta {
    pub map_id: String,
    pub map_role: String, // "blueprint" | "judge_lab" | "yt_pitch_context" | "yt_algo_discovery" | "geo_marketing" | "custom"
    pub map_title: String,
    pub strict_isolation: bool,
    pub source_dirs_rel: Vec<String>,
    pub exclude_patterns: Vec<String>,
}

impl Default for AnchorMeta {
    fn default() -> Self {
        Self {
            map_id: "map-01-game-blueprint".to_string(),
            map_role: "blueprint".to_string(),
            map_title: "Game Construction Blueprint Map".to_string(),
            strict_isolation: false,
            source_dirs_rel: Vec::new(),
            exclude_patterns: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GraphNode {
    pub id: String,
    pub kind: String, // "layer_gate" | "pillar" | "curriculum_slot" | "commercial_table" | "ingested_upload"
    pub label: String,
    pub layer: i64,
    pub pillar: String,
    pub status: String, // "OK" | "PENDING" | "REFERENCE" | "GATE"
    pub authority_tier: String, // "LOCKED_SPEC" | "OBSERVATION" | "EXPERIMENTAL"
    pub content_hash: String,
    pub summary: String,
    pub columns: Vec<String>,
    pub quant_cmd: String,
    pub bad_prose: String,
    pub ai_mistake: String,
}

#[derive(Debug, Clone)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub relation: String,
}

#[derive(Debug, Clone)]
pub struct PromotionStatus {
    pub current_version: String,
    pub ok_slots: usize,
    pub total_slots: usize,
    pub ready_chapters: Vec<String>,
    pub can_propose_chapter_v0_1_00: bool,
    pub can_propose_book_v1_0_00: bool,
    pub foundation_l1_l2_complete: bool,
    pub missing_foundation_slots: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct KnowledgeGraph {
    pub map_meta: AnchorMeta,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub promotion: PromotionStatus,
}

#[derive(Debug, Clone)]
pub struct DiscoveredLayout {
    pub sandbox_root: PathBuf,
    pub graph_dir: PathBuf,
    pub graph_dir_rel: String,
    pub schema_file: Option<PathBuf>,
    pub schema_rel: Option<String>,
    pub slots_file: Option<PathBuf>,
    pub slots_rel: Option<String>,
    pub compiled_graph_file: Option<PathBuf>,
    pub compiled_graph_rel: Option<String>,
    pub mode: String,
    pub anchor_meta: AnchorMeta,
}

pub fn fnv1a64_hex(data: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

/// Normalizes Windows `\` and POSIX `/` relative path strings while rejecting absolute/UNC/dot-secret escapes.
pub fn normalize_relative_input(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "auto" {
        return Ok(PathBuf::from("."));
    }
    let unified = trimmed.replace('\\', "/");
    if unified.starts_with('/') || unified.contains(':') {
        return Err("RELATIVE_PATH_REQUIRED: absolute or drive-prefixed path rejected; use relative path such as ../catagorism".to_string());
    }
    let mut up_count = 0usize;
    let mut out = PathBuf::new();
    for seg in unified.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            up_count += 1;
            if up_count > 4 {
                return Err("SANDBOX_ESCAPE_BLOCKED: relative climb exceeds 4 parent levels".to_string());
            }
            out.push("..");
        } else {
            if seg.starts_with('.') {
                return Err("SANDBOX_HIDDEN_DIR_BLOCKED: dot-prefixed hidden directories are forbidden".to_string());
            }
            out.push(seg);
        }
    }
    if out.as_os_str().is_empty() {
        Ok(PathBuf::from("."))
    } else {
        Ok(out)
    }
}

/// Converts target path into a pure relative forward-slash path (`./...` or `../...`) with zero OS account leakage.
pub fn to_relative_posix_path(base: &Path, target: &Path) -> String {
    let b_canon = fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let t_canon = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());

    let b_parts: Vec<_> = b_canon.components().collect();
    let t_parts: Vec<_> = t_canon.components().collect();

    let mut common = 0usize;
    while common < b_parts.len() && common < t_parts.len() && b_parts[common] == t_parts[common] {
        common += 1;
    }
    if common == 0 {
        return "./".to_string();
    }
    let mut segs: Vec<String> = Vec::new();
    for comp in &b_parts[common..] {
        if matches!(comp, Component::Normal(_)) {
            segs.push("..".to_string());
        }
    }
    for comp in &t_parts[common..] {
        if let Component::Normal(os) = comp {
            segs.push(os.to_string_lossy().to_string());
        }
    }
    if segs.is_empty() {
        ".".to_string()
    } else if segs[0] == ".." {
        segs.join("/")
    } else {
        format!("./{}", segs.join("/"))
    }
}

/// Stage 6 MCP Path Traversal Sandbox
pub fn resolve_sandboxed_path(allowed_root: &Path, candidate: &Path) -> Result<PathBuf, String> {
    let canon_root = fs::canonicalize(allowed_root)
        .map_err(|e| format!("Invalid sandbox root: {}", e))?;
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        canon_root.join(candidate)
    };
    let canon_target = fs::canonicalize(&joined)
        .map_err(|e| format!("Cannot resolve target: {}", e))?;
    if !canon_target.starts_with(&canon_root) {
        return Err("SANDBOX_ESCAPE_BLOCKED: path escapes workspace root".to_string());
    }
    Ok(canon_target)
}

fn is_ignored_dir_name(name: &str) -> bool {
    name.starts_with('.')
        || name.eq_ignore_ascii_case("target")
        || name.eq_ignore_ascii_case("node_modules")
        || name.eq_ignore_ascii_case("_Old")
        || name.eq_ignore_ascii_case("_Trash")
        || name.eq_ignore_ascii_case("90_보관함_Trash")
        || name.eq_ignore_ascii_case("_builtin_sources")
}

pub fn has_anchor_file(dir: &Path) -> bool {
    dir.join("cartea.anchor.json").is_file() || dir.join("graphify.anchor.json").is_file()
}

pub fn read_anchor_meta(graph_dir: &Path) -> AnchorMeta {
    let primary = graph_dir.join("cartea.anchor.json");
    let legacy = graph_dir.join("graphify.anchor.json");
    let anchor_p = if primary.is_file() { primary } else { legacy };
    let Ok(txt) = fs::read_to_string(anchor_p) else {
        return AnchorMeta::default();
    };
    let Ok(val) = parse_json(&txt) else {
        return AnchorMeta::default();
    };
    let mut meta = AnchorMeta::default();
    let mid = val.get_str("map_id");
    if !mid.is_empty() {
        meta.map_id = mid.to_string();
    }
    let mrole = val.get_str("map_role");
    if !mrole.is_empty() {
        meta.map_role = mrole.to_string();
    }
    let mtitle = val.get_str("map_title");
    if !mtitle.is_empty() {
        meta.map_title = mtitle.to_string();
    }
    if val.get_str("isolation_policy") == "strict_physical_isolation" {
        meta.strict_isolation = true;
    }
    if let Some(arr) = val.get("source_dirs_rel").and_then(|v| v.as_arr()) {
        meta.source_dirs_rel = arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect();
    }
    if let Some(arr) = val.get("exclude_patterns").and_then(|v| v.as_arr()) {
        meta.exclude_patterns = arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect();
    }
    meta
}

fn matches_exclude(path: &Path, excludes: &[String]) -> bool {
    if excludes.is_empty() {
        return false;
    }
    let s = path.to_string_lossy();
    excludes.iter().any(|pat| !pat.is_empty() && s.contains(pat.as_str()))
}

fn extract_episode_code(dir_name: &str) -> Option<String> {
    let start = dir_name.find("[#")?;
    let rest = &dir_name[start + 2..];
    let end = rest.find(']')?;
    let digits: String = rest[..end].chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() { None } else { Some(digits) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UploadKind {
    EpisodeDir,
    CsvFile,
    JsonlLedger,
    RubricJson,
}

fn collect_upload_candidates(
    dir: &Path,
    graph_dir: &Path,
    excludes: &[String],
    depth: usize,
    max_depth: usize,
    out: &mut Vec<(PathBuf, UploadKind)>,
) {
    if depth > max_depth || dir == graph_dir || matches_exclude(dir, excludes) {
        return;
    }
    // Physical Isolation Guard: never enter another isolated Cartea/Graphify map folder!
    if depth > 0 && has_anchor_file(dir) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p == graph_dir || matches_exclude(&p, excludes) {
            continue;
        }
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else { continue };
        if p.is_dir() {
            if is_ignored_dir_name(name)
                || has_anchor_file(&p)
                || name.contains("템플릿")
                || name.eq_ignore_ascii_case("engine_rust")
                || name.contains("개발체크리스트")
                || name.contains("마스터데이터셋")
                || name.contains("장편성")
                || name.contains("단행본")
            {
                continue;
            }
            if extract_episode_code(name).is_some() {
                out.push((p, UploadKind::EpisodeDir));
            } else {
                collect_upload_candidates(&p, graph_dir, excludes, depth + 1, max_depth, out);
            }
        } else if p.is_file() {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext.eq_ignore_ascii_case("csv") {
                out.push((p, UploadKind::CsvFile));
            } else if ext.eq_ignore_ascii_case("jsonl") {
                out.push((p, UploadKind::JsonlLedger));
            } else if ext.eq_ignore_ascii_case("json") && name.starts_with("rubric_") {
                out.push((p, UploadKind::RubricJson));
            }
        }
    }
}

fn read_episode_combined_text(ep_dir: &Path) -> String {
    let mut buf = String::new();
    let docs_sub = ep_dir.join("02_4대기준문서_패키지");
    let scan_dir = if docs_sub.is_dir() { docs_sub } else { ep_dir.to_path_buf() };
    if let Ok(entries) = fs::read_dir(scan_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
                if ext == "md" || ext == "json" {
                    if let Ok(t) = fs::read_to_string(&p) {
                        buf.push_str(&t);
                        buf.push('\n');
                    }
                }
            }
        }
    }
    buf
}

fn match_references(
    text: &str,
    slot_layers: &BTreeMap<String, (i64, String)>,
    table_ids: &[String],
) -> (Vec<String>, Vec<String>) {
    let mut slots = Vec::new();
    for sid in slot_layers.keys() {
        if text.contains(sid.as_str()) {
            slots.push(sid.clone());
        }
    }
    let mut tables = Vec::new();
    for tid in table_ids {
        if tid.len() >= 6 && text.contains(tid.as_str()) {
            tables.push(tid.clone());
        }
    }
    (slots, tables)
}

pub fn is_graph_folder_candidate(dir: &Path) -> bool {
    has_anchor_file(dir)
        || dir.join("AGENT_ENTRY.json").is_file()
        || dir.join("graph.latest.json").is_file()
        || dir.join("engine_rust").join("Cargo.toml").is_file()
        || has_compiled_graph_file(dir).is_some()
}

fn has_compiled_graph_file(dir: &Path) -> Option<PathBuf> {
    let latest = dir.join("graph.latest.json");
    if latest.is_file() {
        return Some(latest);
    }
    let mut matches = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with("game_architecture_graph_") && name.ends_with(".json") {
                        matches.push(p);
                    }
                }
            }
        }
    }
    matches.sort();
    matches.pop()
}

fn scan_for_files_recursive(
    dir: &Path,
    excludes: &[String],
    depth: usize,
    max_depth: usize,
    found_graph_dirs: &mut Vec<PathBuf>,
    found_schemas: &mut Vec<PathBuf>,
    found_slots: &mut Vec<PathBuf>,
) {
    if depth > max_depth || matches_exclude(dir, excludes) {
        return;
    }
    if depth > 0 && has_anchor_file(dir) {
        found_graph_dirs.push(dir.to_path_buf());
        return;
    }
    if is_graph_folder_candidate(dir) {
        found_graph_dirs.push(dir.to_path_buf());
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if matches_exclude(&p, excludes) {
            continue;
        }
        let Some(fname) = p.file_name().and_then(|n| n.to_str()) else { continue };
        if p.is_dir() {
            if !is_ignored_dir_name(fname) {
                scan_for_files_recursive(
                    &p,
                    excludes,
                    depth + 1,
                    max_depth,
                    found_graph_dirs,
                    found_schemas,
                    found_slots,
                );
            }
        } else if p.is_file() && fname.ends_with(".json") {
            if let Ok(meta) = p.metadata() {
                if meta.len() > 4_000_000 {
                    continue;
                }
            }
            if let Ok(head) = fs::read_to_string(&p) {
                if head.contains("\"commercial_tables\"") {
                    found_schemas.push(p.clone());
                } else if head.contains("\"slots\"") && head.contains("\"slot_id\"") {
                    found_slots.push(p);
                }
            }
        }
    }
}

fn common_safe_ancestor(a: &Path, b: &Path) -> Result<PathBuf, String> {
    let a_parts: Vec<_> = a.components().collect();
    let b_parts: Vec<_> = b.components().collect();
    let mut common = 0usize;
    while common < a_parts.len() && common < b_parts.len() && a_parts[common] == b_parts[common] {
        common += 1;
    }
    let mut anc = PathBuf::new();
    let mut normal_cnt = 0usize;
    for c in &a_parts[..common] {
        if matches!(c, Component::Normal(_)) {
            normal_cnt += 1;
        }
        anc.push(c.as_os_str());
    }
    if normal_cnt < 2 {
        return Err("SANDBOX_ESCAPE_BLOCKED: common ancestor reaches OS root or user root".to_string());
    }
    Ok(anc)
}

/// Scans an atlas root for all N physically isolated Cartea/Graphify map directories and builds a lightweight bookshelf index (`cartea.atlas.json`).
pub fn build_atlas_index_json(atlas_root: &Path) -> Result<String, String> {
    let canon_root = fs::canonicalize(atlas_root).map_err(|e| format!("Invalid atlas root: {}", e))?;
    let mut map_dirs = Vec::new();
    collect_anchor_dirs_recursive(&canon_root, 0, 3, &mut map_dirs);
    map_dirs.sort();
    map_dirs.dedup();

    let mut entries_json = Vec::new();
    for mdir in &map_dirs {
        let meta = read_anchor_meta(mdir);
        let rel_dir = to_relative_posix_path(&canon_root, mdir);
        let mut node_cnt = 0i64;
        let mut edge_cnt = 0i64;
        let latest_p = mdir.join("graph.latest.json");
        if let Ok(txt) = fs::read_to_string(&latest_p) {
            if let Ok(val) = parse_json(&txt) {
                if let Some(st) = val.get("stats") {
                    node_cnt = st.get_i64("nodes");
                    edge_cnt = st.get_i64("edges");
                }
            }
        }
        let srcs: Vec<String> = meta
            .source_dirs_rel
            .iter()
            .map(|s| format!("\"{}\"", json_escape(s)))
            .collect();
        entries_json.push(format!(
            "    {{\n      \"map_id\": \"{}\",\n      \"map_role\": \"{}\",\n      \"map_title\": \"{}\",\n      \"relative_dir\": \"{}\",\n      \"isolation_policy\": \"{}\",\n      \"nodes\": {},\n      \"edges\": {},\n      \"source_dirs_rel\": [{}]\n    }}",
            json_escape(&meta.map_id),
            json_escape(&meta.map_role),
            json_escape(&meta.map_title),
            json_escape(&rel_dir),
            if meta.strict_isolation { "strict_physical_isolation" } else { "standard_relative" },
            node_cnt,
            edge_cnt,
            srcs.join(", ")
        ));
    }

    Ok(format!(
        "{{\n  \"atlas_protocol\": \"cartea-multi-atlas-v1\",\n  \"engine\": \"{}\",\n  \"physical_isolation_guaranteed\": true,\n  \"no_silent_veto_rule\": \"{}\",\n  \"map_count\": {},\n  \"maps\": [\n{}\n  ],\n  \"reserved_expansion_scopes\": [\n    {{\"slot\": \"map-03-yt-pitch-context\", \"role\": \"yt_pitch_context\", \"purpose\": \"YouTube fun-game recommendation & contextual promotion rhetoric map\"}},\n    {{\"slot\": \"map-04-yt-algo-discovery\", \"role\": \"yt_algo_discovery\", \"purpose\": \"AI & game-lecture YouTube algorithm discovery dynamics map\"}},\n    {{\"slot\": \"map-05-geo-marketing\", \"role\": \"geo_marketing\", \"purpose\": \"GEO-matching & regional global game promotion strategy map\"}}\n  ]\n}}\n",
        json_escape(CARTEA_FORK_LINEAGE),
        json_escape(NO_SILENT_VETO_RULE),
        entries_json.len(),
        entries_json.join(",\n")
    ))
}

fn collect_anchor_dirs_recursive(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
    if depth > max_depth {
        return;
    }
    if has_anchor_file(dir) {
        out.push(dir.to_path_buf());
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if !is_ignored_dir_name(name) {
                    collect_anchor_dirs_recursive(&p, depth + 1, max_depth, out);
                }
            }
        }
    }
}

pub fn discover_relative_layout(
    cwd: &Path,
    relative_hint: Option<&str>,
    exe_path: Option<&Path>,
) -> Result<DiscoveredLayout, String> {
    discover_relative_layout_with_source(cwd, relative_hint, None, exe_path)
}

pub fn discover_relative_layout_with_source(
    cwd: &Path,
    relative_hint: Option<&str>,
    source_rel_hint: Option<&str>,
    exe_path: Option<&Path>,
) -> Result<DiscoveredLayout, String> {
    let canon_cwd = fs::canonicalize(cwd).map_err(|e| format!("Invalid cwd: {}", e))?;
    let rel_buf = normalize_relative_input(relative_hint.unwrap_or("."))?;
    let target_raw = canon_cwd.join(&rel_buf);
    let canon_target = fs::canonicalize(&target_raw)
        .map_err(|_| format!("Relative target does not exist: {}", rel_buf.to_string_lossy()))?;

    let candidate_ws = if is_graph_folder_candidate(&canon_target) {
        canon_target.parent().unwrap_or(&canon_target).to_path_buf()
    } else {
        canon_target.clone()
    };
    let comp_count = candidate_ws
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count();
    let mut sandbox_root = if comp_count >= 2 {
        candidate_ws
    } else {
        canon_target.clone()
    };

    let _ = resolve_sandboxed_path(&sandbox_root, &canon_target)?;

    let mut graph_dirs = Vec::new();
    let mut dummy_sc = Vec::new();
    let mut dummy_sl = Vec::new();
    if is_graph_folder_candidate(&canon_target) {
        graph_dirs.push(canon_target.clone());
    } else {
        scan_for_files_recursive(&sandbox_root, &[], 0, 3, &mut graph_dirs, &mut dummy_sc, &mut dummy_sl);
    }
    if graph_dirs.is_empty() {
        if let Some(exe) = exe_path {
            if let Ok(canon_exe) = fs::canonicalize(exe) {
                let mut anc = canon_exe.parent();
                for _ in 0..4 {
                    if let Some(a) = anc {
                        if a.starts_with(&sandbox_root) && is_graph_folder_candidate(a) {
                            graph_dirs.push(a.to_path_buf());
                            break;
                        }
                        anc = a.parent();
                    }
                }
            }
        }
    }
    let graph_dir = graph_dirs.into_iter().next().unwrap_or_else(|| canon_target.clone());
    let anchor_meta = read_anchor_meta(&graph_dir);

    let mut chosen_schema: Option<PathBuf> = None;
    let mut chosen_slots: Option<PathBuf> = None;
    let mut mode = String::new();

    if let Some(src_raw) = source_rel_hint.filter(|s| !s.trim().is_empty()) {
        let src_rel = normalize_relative_input(src_raw)?;
        let canon_src = fs::canonicalize(canon_cwd.join(&src_rel))
            .map_err(|_| format!("Specified relative source dir does not exist: {}", src_raw))?;
        sandbox_root = common_safe_ancestor(&sandbox_root, &canon_src)?;
        let mut g_tmp = Vec::new();
        let mut sc = Vec::new();
        let mut sl = Vec::new();
        scan_for_files_recursive(&canon_src, &anchor_meta.exclude_patterns, 0, 3, &mut g_tmp, &mut sc, &mut sl);
        sc.sort();
        sl.sort();
        if sc.is_empty() || sl.is_empty() {
            return Err(format!(
                "SOURCE_DATASET_INCOMPLETE: explicit --source '{}' lacks schema or slots JSON",
                src_raw
            ));
        }
        chosen_schema = sc.pop();
        chosen_slots = sl.pop();
        mode = "explicit_relative_source".to_string();
    }

    if chosen_schema.is_none() || chosen_slots.is_none() {
        for rel_cfg in &anchor_meta.source_dirs_rel {
            if rel_cfg == "./_builtin_sources" || rel_cfg == "_builtin_sources" {
                continue;
            }
            let Ok(norm_cfg) = normalize_relative_input(rel_cfg) else { continue };
            let Ok(canon_src) = fs::canonicalize(graph_dir.join(norm_cfg)) else { continue };
            let Ok(new_sb) = common_safe_ancestor(&sandbox_root, &canon_src) else { continue };
            sandbox_root = new_sb;
            let mut g_tmp = Vec::new();
            let mut sc = Vec::new();
            let mut sl = Vec::new();
            scan_for_files_recursive(&canon_src, &anchor_meta.exclude_patterns, 0, 3, &mut g_tmp, &mut sc, &mut sl);
            sc.sort();
            sl.sort();
            if let (Some(s1), Some(s2)) = (sc.pop(), sl.pop()) {
                chosen_schema = Some(s1);
                chosen_slots = Some(s2);
                mode = "anchor_configured_source".to_string();
                break;
            }
        }
    }

    // Only do broad sibling scan if strict_physical_isolation is NOT enabled!
    if (chosen_schema.is_none() || chosen_slots.is_none()) && !anchor_meta.strict_isolation {
        let mut g_tmp = Vec::new();
        let mut sc = Vec::new();
        let mut sl = Vec::new();
        scan_for_files_recursive(&sandbox_root, &anchor_meta.exclude_patterns, 0, 3, &mut g_tmp, &mut sc, &mut sl);
        sc.sort();
        sl.sort();
        if let (Some(s1), Some(s2)) = (sc.pop(), sl.pop()) {
            chosen_schema = Some(s1);
            chosen_slots = Some(s2);
            mode = "live_dataset".to_string();
        }
    }

    if chosen_schema.is_none() || chosen_slots.is_none() {
        let builtin_dir = graph_dir.join("_builtin_sources");
        if builtin_dir.is_dir() {
            let mut g_tmp = Vec::new();
            let mut sc = Vec::new();
            let mut sl = Vec::new();
            scan_for_files_recursive(&builtin_dir, &[], 0, 1, &mut g_tmp, &mut sc, &mut sl);
            sc.sort();
            sl.sort();
            if let (Some(s1), Some(s2)) = (sc.pop(), sl.pop()) {
                chosen_schema = Some(s1);
                chosen_slots = Some(s2);
                mode = "builtin_sources".to_string();
            }
        }
    }

    let compiled_file = has_compiled_graph_file(&graph_dir);
    if mode.is_empty() {
        if compiled_file.is_some() {
            mode = "standalone_compiled".to_string();
        } else {
            return Err("CARTEA_NOT_FOUND: no external dataset, _builtin_sources, or graph.latest.json found".to_string());
        }
    }

    Ok(DiscoveredLayout {
        graph_dir_rel: to_relative_posix_path(&canon_cwd, &graph_dir),
        schema_rel: chosen_schema.as_ref().map(|p| to_relative_posix_path(&canon_cwd, p)),
        slots_rel: chosen_slots.as_ref().map(|p| to_relative_posix_path(&canon_cwd, p)),
        compiled_graph_rel: compiled_file.as_ref().map(|p| to_relative_posix_path(&canon_cwd, p)),
        sandbox_root,
        graph_dir,
        schema_file: chosen_schema,
        slots_file: chosen_slots,
        compiled_graph_file: compiled_file,
        mode,
        anchor_meta,
    })
}

impl KnowledgeGraph {
    pub fn load_from_layout(layout: &DiscoveredLayout) -> Result<Self, String> {
        let mut graph = if let (Some(sc), Some(sl)) = (&layout.schema_file, &layout.slots_file) {
            let safe_sc = resolve_sandboxed_path(&layout.sandbox_root, sc)?;
            let safe_sl = resolve_sandboxed_path(&layout.sandbox_root, sl)?;
            let sc_str = fs::read_to_string(safe_sc).map_err(|e| e.to_string())?;
            let sl_str = fs::read_to_string(safe_sl).map_err(|e| e.to_string())?;
            Self::build_from_files_with_meta(&sc_str, &sl_str, layout.anchor_meta.clone())?
        } else if let Some(comp) = &layout.compiled_graph_file {
            let safe_comp = resolve_sandboxed_path(&layout.sandbox_root, comp)?;
            let comp_str = fs::read_to_string(safe_comp).map_err(|e| e.to_string())?;
            let mut g = Self::from_compiled_graph_json(&comp_str)?;
            g.map_meta = layout.anchor_meta.clone();
            g
        } else {
            return Err("No valid graph source in layout".to_string());
        };

        if layout.anchor_meta.strict_isolation && !layout.anchor_meta.source_dirs_rel.is_empty() {
            for rel_src in &layout.anchor_meta.source_dirs_rel {
                if rel_src == "./_builtin_sources" || rel_src == "_builtin_sources" {
                    continue;
                }
                if let Ok(norm) = normalize_relative_input(rel_src) {
                    if let Ok(canon_s) = fs::canonicalize(layout.graph_dir.join(norm)) {
                        graph.ingest_external_uploads_with_excludes(
                            &canon_s,
                            &layout.graph_dir,
                            &layout.anchor_meta.exclude_patterns,
                        );
                    }
                }
            }
        } else {
            graph.ingest_external_uploads_with_excludes(
                &layout.sandbox_root,
                &layout.graph_dir,
                &layout.anchor_meta.exclude_patterns,
            );
        }
        Ok(graph)
    }

    pub fn ingest_external_uploads(&mut self, scan_root: &Path, graph_dir: &Path) {
        self.ingest_external_uploads_with_excludes(scan_root, graph_dir, &[]);
    }

    pub fn ingest_external_uploads_with_excludes(
        &mut self,
        scan_root: &Path,
        graph_dir: &Path,
        excludes: &[String],
    ) {
        let upload_tier = if self.map_meta.map_role == "judge_lab"
            || self.map_meta.map_role == "experimental"
        {
            "EXPERIMENTAL"
        } else {
            "OBSERVATION"
        };

        let table_ids: Vec<String> = self
            .nodes
            .iter()
            .filter(|n| n.kind == "commercial_table")
            .map(|n| n.id.clone())
            .collect();
        let slot_layers: BTreeMap<String, (i64, String)> = self
            .nodes
            .iter()
            .filter(|n| n.kind == "curriculum_slot")
            .map(|n| (n.id.clone(), (n.layer, n.pillar.clone())))
            .collect();

        let mut candidates: Vec<(PathBuf, UploadKind)> = Vec::new();
        collect_upload_candidates(scan_root, graph_dir, excludes, 0, 3, &mut candidates);
        candidates.sort_by(|a, b| a.0.cmp(&b.0));

        for (path, ukind) in candidates {
            let rel_label = to_relative_posix_path(graph_dir, &path);
            match ukind {
                UploadKind::EpisodeDir => {
                    let dir_name = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("EPISODE");
                    let ep_num = extract_episode_code(dir_name).unwrap_or_else(|| "000".to_string());
                    let node_id = format!("EP_{}", ep_num);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let combined_text = read_episode_combined_text(&path);
                    let chash = fnv1a64_hex(&combined_text);
                    let (matched_slots, matched_tables) =
                        match_references(&combined_text, &slot_layers, &table_ids);
                    let (layer, pillar) = matched_slots
                        .first()
                        .and_then(|s| slot_layers.get(s))
                        .cloned()
                        .unwrap_or((4, "ASSET".to_string()));

                    let mut cols = vec![
                        format!("상대경로: {}", rel_label),
                        format!("등급: {}", upload_tier),
                        format!("해시: {}", chash),
                    ];
                    for ms in &matched_slots {
                        cols.push(format!("연결슬롯: {}", ms));
                    }
                    self.nodes.push(GraphNode {
                        id: node_id.clone(),
                        kind: "ingested_upload".to_string(),
                        label: format!("[연재 #{}] {}", ep_num, dir_name),
                        layer,
                        pillar,
                        status: "OK".to_string(),
                        authority_tier: upload_tier.to_string(),
                        content_hash: chash,
                        summary: format!("배치 수집 패키지 ({} · {})", upload_tier, rel_label),
                        columns: cols,
                        quant_cmd: String::new(),
                        bad_prose: String::new(),
                        ai_mistake: String::new(),
                    });
                    self.edges.push(GraphEdge {
                        source: format!("L{}_GATE", layer),
                        target: node_id.clone(),
                        relation: "LAYER_CONTAINS".to_string(),
                    });
                    for ms in matched_slots {
                        self.edges.push(GraphEdge {
                            source: ms,
                            target: node_id.clone(),
                            relation: "IMPLEMENTED_BY_UPLOAD".to_string(),
                        });
                    }
                    for mt in matched_tables.into_iter().take(8) {
                        self.edges.push(GraphEdge {
                            source: mt,
                            target: node_id.clone(),
                            relation: "REFERENCED_BY_UPLOAD".to_string(),
                        });
                    }
                }
                UploadKind::CsvFile => {
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("UPLOAD");
                    let clean_id: String = stem
                        .chars()
                        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' })
                        .take(22)
                        .collect();
                    let trimmed = clean_id.trim_matches('_');
                    let suffix = if trimmed.is_empty() {
                        fnv1a64_hex(stem)[..8].to_ascii_uppercase()
                    } else {
                        trimmed.to_string()
                    };
                    let node_id = format!("UPL_{}", suffix);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(content) = fs::read_to_string(&path) else { continue };
                    let chash = fnv1a64_hex(&content);
                    let (matched_slots, matched_tables) =
                        match_references(&content, &slot_layers, &table_ids);
                    let first_line_cols: Vec<String> = content
                        .lines()
                        .next()
                        .unwrap_or("")
                        .split(',')
                        .take(12)
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let (layer, pillar) = matched_slots
                        .first()
                        .and_then(|s| slot_layers.get(s))
                        .cloned()
                        .unwrap_or((2, "DB".to_string()));
                    self.nodes.push(GraphNode {
                        id: node_id.clone(),
                        kind: "ingested_upload".to_string(),
                        label: format!("[CSV] {}", stem),
                        layer,
                        pillar,
                        status: "OK".to_string(),
                        authority_tier: upload_tier.to_string(),
                        content_hash: chash,
                        summary: format!("정량 CSV 자료 수집 ({})", rel_label),
                        columns: first_line_cols,
                        quant_cmd: String::new(),
                        bad_prose: String::new(),
                        ai_mistake: String::new(),
                    });
                    self.edges.push(GraphEdge {
                        source: format!("L{}_GATE", layer),
                        target: node_id.clone(),
                        relation: "LAYER_CONTAINS".to_string(),
                    });
                    for ms in matched_slots {
                        self.edges.push(GraphEdge {
                            source: ms,
                            target: node_id.clone(),
                            relation: "IMPLEMENTED_BY_UPLOAD".to_string(),
                        });
                    }
                    for mt in matched_tables.into_iter().take(6) {
                        self.edges.push(GraphEdge {
                            source: mt,
                            target: node_id.clone(),
                            relation: "REFERENCED_BY_UPLOAD".to_string(),
                        });
                    }
                }
                UploadKind::JsonlLedger => {
                    // Only ingest JSONL ledgers in judge_lab / non-blueprint maps or explicit data dirs
                    if self.map_meta.map_role == "blueprint" && self.map_meta.strict_isolation {
                        continue;
                    }
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("LEDGER");
                    let hash_id = fnv1a64_hex(&rel_label)[..8].to_ascii_uppercase();
                    let node_id = format!("JNL_{}", hash_id);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(content) = fs::read_to_string(&path) else { continue };
                    let line_cnt = content.lines().filter(|l| !l.trim().is_empty()).count();
                    let chash = fnv1a64_hex(&format!("{}:{}", line_cnt, stem));
                    let mut cols = vec![
                        format!("상대경로: {}", rel_label),
                        format!("누적 레코드: {}건", line_cnt),
                        "등급: EXPERIMENTAL (No Silent Veto)".to_string(),
                    ];
                    if let Some(first_line) = content.lines().find(|l| l.trim().starts_with('{')) {
                        if let Ok(JsonVal::Obj(map)) = parse_json(first_line) {
                            for k in map.keys().take(8) {
                                cols.push(format!("필드: {}", k));
                            }
                        }
                    }
                    self.nodes.push(GraphNode {
                        id: node_id.clone(),
                        kind: "ingested_upload".to_string(),
                        label: format!("[장부 {}건] {}", line_cnt, stem),
                        layer: 2,
                        pillar: "DB".to_string(),
                        status: "OK".to_string(),
                        authority_tier: "EXPERIMENTAL".to_string(),
                        content_hash: chash,
                        summary: format!("정량 JSONL 장부 요약 ({}건 · 산문 원문 비적재 · {})", line_cnt, rel_label),
                        columns: cols,
                        quant_cmd: String::new(),
                        bad_prose: String::new(),
                        ai_mistake: String::new(),
                    });
                    self.edges.push(GraphEdge {
                        source: "L2_GATE".to_string(),
                        target: node_id,
                        relation: "LAYER_CONTAINS".to_string(),
                    });
                }
                UploadKind::RubricJson => {
                    if self.map_meta.map_role == "blueprint" && self.map_meta.strict_isolation {
                        continue;
                    }
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("RUBRIC");
                    let hash_id = fnv1a64_hex(&rel_label)[..8].to_ascii_uppercase();
                    let node_id = format!("RUB_{}", hash_id);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(content) = fs::read_to_string(&path) else { continue };
                    let chash = fnv1a64_hex(&content);
                    let cols = vec![
                        format!("상대경로: {}", rel_label),
                        "등급: EXPERIMENTAL (충돌 시 /grill-me 질문 필수)".to_string(),
                        format!("해시: {}", chash),
                    ];
                    self.nodes.push(GraphNode {
                        id: node_id.clone(),
                        kind: "ingested_upload".to_string(),
                        label: format!("[기준표 원장] {}", stem),
                        layer: 1,
                        pillar: "PRD".to_string(),
                        status: "OK".to_string(),
                        authority_tier: "EXPERIMENTAL".to_string(),
                        content_hash: chash,
                        summary: format!("실험/검증 루브릭 원장 ({} · 무단 묵살 금지 적용)", rel_label),
                        columns: cols,
                        quant_cmd: String::new(),
                        bad_prose: String::new(),
                        ai_mistake: String::new(),
                    });
                    self.edges.push(GraphEdge {
                        source: "L1_GATE".to_string(),
                        target: node_id,
                        relation: "LAYER_CONTAINS".to_string(),
                    });
                }
            }
        }
    }

    pub fn ingested_uploads_json(&self) -> String {
        let items: Vec<String> = self
            .nodes
            .iter()
            .filter(|n| n.kind == "ingested_upload")
            .map(|n| {
                format!(
                    "{{\"id\":\"{}\",\"label\":\"{}\",\"layer\":{},\"authority_tier\":\"{}\",\"content_hash\":\"{}\",\"summary\":\"{}\"}}",
                    json_escape(&n.id),
                    json_escape(&n.label),
                    n.layer,
                    json_escape(&n.authority_tier),
                    json_escape(&n.content_hash),
                    json_escape(&n.summary)
                )
            })
            .collect();
        format!(
            "{{\n  \"map_id\": \"{}\",\n  \"map_role\": \"{}\",\n  \"no_silent_veto\": true,\n  \"ingested_count\": {},\n  \"items\": [\n    {}\n  ]\n}}\n",
            json_escape(&self.map_meta.map_id),
            json_escape(&self.map_meta.map_role),
            items.len(),
            items.join(",\n    ")
        )
    }

    pub fn from_compiled_graph_json(graph_json_str: &str) -> Result<Self, String> {
        let root = parse_json(graph_json_str)?;
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        if let Some(arr) = root.get("nodes").and_then(|v| v.as_arr()) {
            for n in arr {
                let cols: Vec<String> = n
                    .get("columns")
                    .and_then(|v| v.as_arr())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default();
                let tier = {
                    let t = n.get_str("authority_tier");
                    if t.is_empty() { "LOCKED_SPEC".to_string() } else { t.to_string() }
                };
                nodes.push(GraphNode {
                    id: n.get_str("id").to_string(),
                    kind: n.get_str("kind").to_string(),
                    label: n.get_str("label").to_string(),
                    layer: n.get_i64("layer"),
                    pillar: n.get_str("pillar").to_string(),
                    status: n.get_str("status").to_string(),
                    authority_tier: tier,
                    content_hash: n.get_str("content_hash").to_string(),
                    summary: n.get_str("summary").to_string(),
                    columns: cols,
                    quant_cmd: n.get_str("quant_cmd").to_string(),
                    bad_prose: n.get_str("bad_prose").to_string(),
                    ai_mistake: n.get_str("ai_mistake").to_string(),
                });
            }
        }
        if let Some(arr) = root.get("edges").and_then(|v| v.as_arr()) {
            for e in arr {
                edges.push(GraphEdge {
                    source: e.get_str("source").to_string(),
                    target: e.get_str("target").to_string(),
                    relation: e.get_str("relation").to_string(),
                });
            }
        }

        let mut missing_foundation = Vec::new();
        for n in &nodes {
            if n.kind == "curriculum_slot" && n.layer <= 2 && n.status != "OK" {
                missing_foundation.push(format!("{}: {}", n.id, n.label));
            }
        }
        let stats = root.get("stats");
        let promo = root.get("promotion");
        let ok_slots = stats.map(|s| s.get_i64("ok_slots") as usize).unwrap_or(0);
        let total_slots = stats.map(|s| s.get_i64("total_slots") as usize).unwrap_or(0);
        let ready_chapters: Vec<String> = promo
            .and_then(|p| p.get("ready_chapters"))
            .and_then(|v| v.as_arr())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let can_ch = promo
            .and_then(|p| p.get("can_propose_chapter_v0_1_00"))
            .map(|v| matches!(v, JsonVal::Bool(true)))
            .unwrap_or(false);
        let can_bk = promo
            .and_then(|p| p.get("can_propose_book_v1_0_00"))
            .map(|v| matches!(v, JsonVal::Bool(true)))
            .unwrap_or(false);

        let mut map_meta = AnchorMeta::default();
        let mid = root.get_str("map_id");
        if !mid.is_empty() {
            map_meta.map_id = mid.to_string();
        }
        let mrole = root.get_str("map_role");
        if !mrole.is_empty() {
            map_meta.map_role = mrole.to_string();
        }

        Ok(Self {
            map_meta,
            nodes,
            edges,
            promotion: PromotionStatus {
                current_version: root.get_str("schema_version").to_string(),
                ok_slots,
                total_slots,
                ready_chapters,
                can_propose_chapter_v0_1_00: can_ch,
                can_propose_book_v1_0_00: can_bk,
                foundation_l1_l2_complete: missing_foundation.is_empty(),
                missing_foundation_slots: missing_foundation,
            },
        })
    }

    pub fn query_node_json(&self, query_id: &str) -> Result<String, String> {
        let needle = query_id.trim();
        let Some(n) = self
            .nodes
            .iter()
            .find(|x| x.id.eq_ignore_ascii_case(needle))
        else {
            return Err(format!("NODE_NOT_FOUND: '{}'", needle));
        };
        let blast = self.blast_radius(&n.id);
        let cols: Vec<String> = n.columns.iter().map(|c| format!("\"{}\"", json_escape(c))).collect();
        let br: Vec<String> = blast.iter().map(|b| format!("\"{}\"", json_escape(b))).collect();
        let upstream: Vec<String> = self
            .edges
            .iter()
            .filter(|e| e.target == n.id)
            .map(|e| format!("{{\"from\":\"{}\",\"relation\":\"{}\"}}", json_escape(&e.source), json_escape(&e.relation)))
            .collect();
        Ok(format!(
            "{{\"map_id\":\"{}\",\"map_role\":\"{}\",\"id\":\"{}\",\"kind\":\"{}\",\"label\":\"{}\",\"layer\":{},\"pillar\":\"{}\",\"status\":\"{}\",\"authority_tier\":\"{}\",\"no_silent_veto\":\"{}\",\"summary\":\"{}\",\"columns\":[{}],\"upstream\":[{}],\"blast_radius_count\":{},\"blast_radius\":[{}],\"quant_cmd\":\"{}\"}}",
            json_escape(&self.map_meta.map_id),
            json_escape(&self.map_meta.map_role),
            json_escape(&n.id),
            json_escape(&n.kind),
            json_escape(&n.label),
            n.layer,
            json_escape(&n.pillar),
            json_escape(&n.status),
            json_escape(&n.authority_tier),
            json_escape(NO_SILENT_VETO_RULE),
            json_escape(&n.summary),
            cols.join(","),
            upstream.join(","),
            blast.len(),
            br.join(","),
            json_escape(&n.quant_cmd)
        ))
    }

    pub fn build_from_files(schema_json_str: &str, slots_json_str: &str) -> Result<Self, String> {
        Self::build_from_files_with_meta(schema_json_str, slots_json_str, AnchorMeta::default())
    }

    pub fn build_from_files_with_meta(
        schema_json_str: &str,
        slots_json_str: &str,
        map_meta: AnchorMeta,
    ) -> Result<Self, String> {
        let schema_val = parse_json(schema_json_str)?;
        let slots_val = parse_json(slots_json_str)?;

        let base_tier = if map_meta.map_role == "judge_lab" || map_meta.map_role == "experimental" {
            "EXPERIMENTAL"
        } else {
            "LOCKED_SPEC"
        };

        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        for (pid, pdesc) in [
            ("PILLAR_PRD", "제품·출시·스코프·고지 합격선 기준문서"),
            ("PILLAR_GDD", "연출·상태머신·적AI·공간·UI 설계 규칙서"),
            ("PILLAR_ASSET", "리소스 경로·이펙트·AI 탈슬롭 후처리 파이프라인"),
            ("PILLAR_DB", "상용 79종 스키마·수식·외래키 단일 데이터 원장"),
        ] {
            nodes.push(GraphNode {
                id: pid.to_string(),
                kind: "pillar".to_string(),
                label: pid.replace("PILLAR_", ""),
                layer: 0,
                pillar: pid.replace("PILLAR_", ""),
                status: "GATE".to_string(),
                authority_tier: base_tier.to_string(),
                content_hash: String::new(),
                summary: pdesc.to_string(),
                columns: Vec::new(),
                quant_cmd: String::new(),
                bad_prose: String::new(),
                ai_mistake: String::new(),
            });
        }

        let layers_meta = [
            (1, "L1_GATE", "1계층 [뼈대] 코어루프 · 해금 · 스코프 (PRD)", "PRD"),
            (2, "L2_GATE", "2계층 [두뇌] 상용 DB 스키마 · 외래키 · 13대 수식 (DB)", "DB"),
            (3, "L3_GATE", "3계층 [규칙] 전투 상태머신 · 적AI 17패턴 · 기능 와이어프레임 (GDD)", "GDD"),
            (4, "L4_GATE", "4계층 [외피] 리소스 원장 · AI 3단계 탈슬롭 · 플랫 벡터 UI (ASSET)", "ASSET"),
            (5, "L5_GATE", "5계층 [출시] 밸런스 · 27종 로그 · 레드팀 보안 · 스팀 고지 (QA)", "PRD"),
        ];
        for (lnum, lid, ltitle, lpil) in layers_meta {
            nodes.push(GraphNode {
                id: lid.to_string(),
                kind: "layer_gate".to_string(),
                label: ltitle.to_string(),
                layer: lnum,
                pillar: lpil.to_string(),
                status: "GATE".to_string(),
                authority_tier: base_tier.to_string(),
                content_hash: String::new(),
                summary: format!("{}계층 선행 관문 (앞 계층 미확정 시 후행 그래픽 작업 경보)", lnum),
                columns: Vec::new(),
                quant_cmd: String::new(),
                bad_prose: String::new(),
                ai_mistake: String::new(),
            });
            if lnum > 1 {
                edges.push(GraphEdge {
                    source: format!("L{}_GATE", lnum - 1),
                    target: lid.to_string(),
                    relation: "GATE_PRECEDES".to_string(),
                });
            }
        }

        if let Some(tables) = schema_val.get("commercial_tables").and_then(|v| v.as_arr()) {
            for t in tables {
                let tid = t.get_str("table_id").to_string();
                let layer = t.get_i64("layer");
                let pillar = t.get_str("pillar").to_string();
                let domain = t.get_str("domain").to_string();
                let rows_est = t.get_i64("estimated_rows");
                let cols: Vec<String> = t
                    .get("sample_columns")
                    .and_then(|v| v.as_arr())
                    .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default();

                nodes.push(GraphNode {
                    id: tid.clone(),
                    kind: "commercial_table".to_string(),
                    label: tid.clone(),
                    layer,
                    pillar: pillar.clone(),
                    status: "REFERENCE".to_string(),
                    authority_tier: base_tier.to_string(),
                    content_hash: String::new(),
                    summary: format!("{} (레퍼런스 약 {}행 · 추출 컬럼 {}개)", domain, rows_est, cols.len()),
                    columns: cols,
                    quant_cmd: String::new(),
                    bad_prose: String::new(),
                    ai_mistake: String::new(),
                });

                edges.push(GraphEdge {
                    source: format!("L{}_GATE", layer),
                    target: tid.clone(),
                    relation: "LAYER_CONTAINS".to_string(),
                });

                if let Some(fks) = t.get("foreign_keys").and_then(|v| v.as_arr()) {
                    for fk in fks {
                        if let Some(target_tbl) = fk.as_str() {
                            edges.push(GraphEdge {
                                source: target_tbl.to_string(),
                                target: tid.clone(),
                                relation: "FOREIGN_KEY".to_string(),
                            });
                        }
                    }
                }
            }
        }

        let mut ok_slots = 0usize;
        let mut total_slots = 0usize;
        let mut chapter_ok_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut missing_foundation = Vec::new();

        if let Some(slots) = slots_val.get("slots").and_then(|v| v.as_arr()) {
            total_slots = slots.len();
            for s in slots {
                let sid = s.get_str("slot_id").to_string();
                let layer = s.get_i64("layer");
                let pillar = s.get_str("pillar").to_string();
                let ch_group = s.get_str("chapter_group").to_string();
                let title = s.get_str("title").to_string();
                let status = s.get_str("status").to_string();
                let ep_range = s.get_str("episode_range");

                if status == "OK" {
                    ok_slots += 1;
                    *chapter_ok_counts.entry(ch_group.clone()).or_insert(0) += 1;
                } else if layer <= 2 {
                    missing_foundation.push(format!("{}: {}", sid, title));
                }

                let must_fields: Vec<String> = s
                    .get("must_fields")
                    .and_then(|v| v.as_arr())
                    .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|st| st.to_string())).collect())
                    .unwrap_or_default();

                let slot_tier = {
                    let custom_t = s.get_str("authority_tier");
                    if !custom_t.is_empty() {
                        custom_t.to_string()
                    } else {
                        base_tier.to_string()
                    }
                };

                nodes.push(GraphNode {
                    id: sid.clone(),
                    kind: "curriculum_slot".to_string(),
                    label: format!("[{}] {}", sid, title),
                    layer,
                    pillar: pillar.clone(),
                    status: status.clone(),
                    authority_tier: slot_tier,
                    content_hash: String::new(),
                    summary: format!("장 그룹: {} · 배정 회차: {}", ch_group, ep_range),
                    columns: must_fields,
                    quant_cmd: s.get_str("quant_ai_cmd").to_string(),
                    bad_prose: s.get_str("bad_prose_cmd").to_string(),
                    ai_mistake: s.get_str("ai_common_mistake").to_string(),
                });

                edges.push(GraphEdge {
                    source: format!("L{}_GATE", layer),
                    target: sid.clone(),
                    relation: "LAYER_CONTAINS".to_string(),
                });
                edges.push(GraphEdge {
                    source: format!("PILLAR_{}", pillar),
                    target: sid.clone(),
                    relation: "GOVERNED_BY".to_string(),
                });

                if let Some(refs) = s.get("ref_tables").and_then(|v| v.as_arr()) {
                    for rt in refs {
                        if let Some(tname) = rt.as_str() {
                            edges.push(GraphEdge {
                                source: tname.to_string(),
                                target: sid.clone(),
                                relation: "REFERENCES_TABLE".to_string(),
                            });
                        }
                    }
                }
            }
        }

        let ready_chapters: Vec<String> = chapter_ok_counts
            .into_iter()
            .filter_map(|(ch, cnt)| if cnt >= 3 { Some(ch) } else { None })
            .collect();
        let can_propose_chapter = !ready_chapters.is_empty();
        let can_propose_book = ready_chapters.len() >= 4 && missing_foundation.is_empty();

        let promotion = PromotionStatus {
            current_version: slots_val.get_str("schema_version").to_string(),
            ok_slots,
            total_slots,
            ready_chapters,
            can_propose_chapter_v0_1_00: can_propose_chapter,
            can_propose_book_v1_0_00: can_propose_book,
            foundation_l1_l2_complete: missing_foundation.is_empty(),
            missing_foundation_slots: missing_foundation,
        };

        Ok(Self {
            map_meta,
            nodes,
            edges,
            promotion,
        })
    }

    pub fn blast_radius(&self, start_id: &str) -> Vec<String> {
        let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for e in &self.edges {
            adj.entry(e.source.as_str()).or_default().push(e.target.as_str());
        }
        let mut visited = BTreeSet::new();
        let mut q = VecDeque::new();
        visited.insert(start_id.to_string());
        q.push_back(start_id);
        let mut out = Vec::new();
        while let Some(cur) = q.pop_front() {
            if let Some(nexts) = adj.get(cur) {
                for &nx in nexts {
                    if visited.insert(nx.to_string()) {
                        out.push(nx.to_string());
                        q.push_back(nx);
                    }
                }
            }
        }
        out
    }

    pub fn check_foundation_gate(&self, target_layer: i64) -> Result<String, String> {
        if target_layer >= 4 && !self.promotion.foundation_l1_l2_complete {
            return Err(format!(
                "FOUNDATION_LOCK_ALERT: 1·2계층(코어루프·DB 스키마) 미확정 슬롯 {}개가 남아 있어 4계층 그래픽 선행 시 에셋 폐기 위험이 발생합니다.",
                self.promotion.missing_foundation_slots.len()
            ));
        }
        Ok("FOUNDATION_GATE_OK".to_string())
    }

    pub fn to_cartea_json(&self) -> String {
        let mut node_strs = Vec::with_capacity(self.nodes.len());
        for n in &self.nodes {
            let blast = self.blast_radius(&n.id);
            let cols_json: Vec<String> = n.columns.iter().map(|c| format!("\"{}\"", json_escape(c))).collect();
            let blast_json: Vec<String> = blast.iter().take(24).map(|b| format!("\"{}\"", json_escape(b))).collect();
            node_strs.push(format!(
                "{{\"id\":\"{}\",\"kind\":\"{}\",\"label\":\"{}\",\"layer\":{},\"pillar\":\"{}\",\"status\":\"{}\",\"authority_tier\":\"{}\",\"content_hash\":\"{}\",\"summary\":\"{}\",\"columns\":[{}],\"quant_cmd\":\"{}\",\"bad_prose\":\"{}\",\"ai_mistake\":\"{}\",\"blast_radius\":[{}]}}",
                json_escape(&n.id),
                json_escape(&n.kind),
                json_escape(&n.label),
                n.layer,
                json_escape(&n.pillar),
                json_escape(&n.status),
                json_escape(&n.authority_tier),
                json_escape(&n.content_hash),
                json_escape(&n.summary),
                cols_json.join(","),
                json_escape(&n.quant_cmd),
                json_escape(&n.bad_prose),
                json_escape(&n.ai_mistake),
                blast_json.join(",")
            ));
        }

        let mut edge_strs = Vec::with_capacity(self.edges.len());
        for e in &self.edges {
            edge_strs.push(format!(
                "{{\"source\":\"{}\",\"target\":\"{}\",\"relation\":\"{}\"}}",
                json_escape(&e.source),
                json_escape(&e.target),
                json_escape(&e.relation)
            ));
        }

        let ready_ch: Vec<String> = self
            .promotion
            .ready_chapters
            .iter()
            .map(|c| format!("\"{}\"", json_escape(c)))
            .collect();

        format!(
            "{{\n  \"generator\": \"cartea (Pure Rust stdlib rebuilt fork of MIT Graphify)\",\n  \"fork_lineage\": \"{}\",\n  \"map_id\": \"{}\",\n  \"map_role\": \"{}\",\n  \"map_title\": \"{}\",\n  \"no_silent_veto_rule\": \"{}\",\n  \"schema_version\": \"{}\",\n  \"stats\": {{\"nodes\": {}, \"edges\": {}, \"ok_slots\": {}, \"total_slots\": {}}},\n  \"promotion\": {{\"can_propose_chapter_v0_1_00\": {}, \"can_propose_book_v1_0_00\": {}, \"foundation_l1_l2_complete\": {}, \"ready_chapters\": [{}]}},\n  \"nodes\": [\n    {}\n  ],\n  \"edges\": [\n    {}\n  ]\n}}\n",
            json_escape(CARTEA_FORK_LINEAGE),
            json_escape(&self.map_meta.map_id),
            json_escape(&self.map_meta.map_role),
            json_escape(&self.map_meta.map_title),
            json_escape(NO_SILENT_VETO_RULE),
            json_escape(&self.promotion.current_version),
            self.nodes.len(),
            self.edges.len(),
            self.promotion.ok_slots,
            self.promotion.total_slots,
            self.promotion.can_propose_chapter_v0_1_00,
            self.promotion.can_propose_book_v1_0_00,
            self.promotion.foundation_l1_l2_complete,
            ready_ch.join(","),
            node_strs.join(",\n    "),
            edge_strs.join(",\n    ")
        )
    }

    pub fn to_graphify_json(&self) -> String {
        self.to_cartea_json()
    }

    pub fn to_markdown_report(&self) -> String {
        let mut out = String::new();
        let ver = if self.promotion.current_version.is_empty() {
            "latest"
        } else {
            self.promotion.current_version.as_str()
        };
        out.push_str(&format!(
            "# CARTEA_REPORT: [{}] {} (`{}`)\n\n",
            self.map_meta.map_id, self.map_meta.map_title, ver
        ));
        out.push_str(&format!("- **생성 엔진**: `{}`\n", CARTEA_FORK_LINEAGE));
        out.push_str(&format!(
            "- **지도 역할 및 격리 정책**: `role = {}` · `strict_physical_isolation = {}`\n",
            self.map_meta.map_role, self.map_meta.strict_isolation
        ));
        out.push_str("- **무단 묵살 금지 헌법(`No Silent Veto`)**: `OBSERVATION` 또는 `EXPERIMENTAL` 등급 노드가 상용 기준이나 작가님 기획과 충돌할 때 에이전트가 임의로 빼거나 숨기는 것을 금지하며, 반드시 `/grill-me`로 중학생도 이해하기 쉬운 찬반 이유를 들어 작가님께 먼저 여쭙습니다.\n");
        out.push_str(&format!(
            "- **그래프 규모**: 총 노드 `{}`개 / 결정론적 의존성 간선 `{}`개 (슬롯 `OK {} / {}`)\n\n",
            self.nodes.len(),
            self.edges.len(),
            self.promotion.ok_slots,
            self.promotion.total_slots
        ));

        out.push_str("---\n\n## 1. 핵심 허브 테이블 폭발 반경(Blast Radius) 상위 노드\n\n");
        out.push_str("| 코어 노드 ID | 계층 · 문서 | 등급 | 하위 영향 노드 수 | 대표 연결 대상 |\n");
        out.push_str("| :--- | :---: | :---: | :---: | :--- |\n");

        let mut hubs: Vec<(&GraphNode, Vec<String>)> = self
            .nodes
            .iter()
            .filter(|n| n.kind == "commercial_table" || n.kind == "ingested_upload")
            .map(|n| (n, self.blast_radius(&n.id)))
            .collect();
        hubs.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

        for (node, br) in hubs.into_iter().take(12) {
            let preview: Vec<String> = br.iter().take(5).map(|s| format!("`{}`", s)).collect();
            out.push_str(&format!(
                "| `{}` | L{} · `{}` | `{}` | `{}`개 | {} |\n",
                node.id,
                node.layer,
                node.pillar,
                node.authority_tier,
                br.len(),
                if preview.is_empty() { "-".to_string() } else { preview.join(", ") }
            ));
        }

        out.push_str("\n---\n\n## 2. AI 에이전트 탐색 및 무단 묵살 금지 규칙\n\n");
        out.push_str("1. 게임 개발 세션(`/program-maker`)은 반드시 `role = blueprint` 본지도만 읽으며, `judge_lab` 등 타 실험 지도를 섞어 읽지 않습니다.\n");
        out.push_str("2. `OBSERVATION`(강의 관찰) 및 `EXPERIMENTAL`(실험 심사표) 노드가 상충할 때는 절대 에이전트가 혼자 기각하지 않고 작가님께 쉬운 말로 추천 이유와 제외 이유를 나란히 보고합니다.\n");
        out
    }

    pub fn to_interactive_html(&self) -> String {
        self.to_interactive_html_with_token(None)
    }

    pub fn to_interactive_html_with_token(&self, csrf_token: Option<&str>) -> String {
        let graph_json = self.to_cartea_json().replace("</script", "<\\/script");
        let title_ver = html_escape(&self.promotion.current_version);
        let map_badge = html_escape(&format!("{} · role:{}", self.map_meta.map_id, self.map_meta.map_role));
        let map_title = html_escape(&self.map_meta.map_title);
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
<title>Cartea Studio ({map_badge} · {title_ver})</title>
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
    --stage-card: #232326;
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
  .src-inp {{
    border: 1px solid var(--line); background: var(--bg); color: var(--ink);
    padding: 7px 12px; border-radius: 6px; font-family: var(--font-mono); font-size: 12.5px; min-width: 280px;
  }}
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
  .layout {{ max-width: 1560px; margin: 0 auto; padding: 20px 24px 32px 24px; display: grid; grid-template-columns: 1fr 400px; gap: 24px; }}
  .panel {{ background: var(--card); border: 1px solid var(--line); border-radius: 12px; padding: 20px; display: flex; flex-direction: column; gap: 16px; }}
  .controls {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }}
  .filter-btn {{
    appearance: none; border: 1px solid var(--line); background: var(--bg); color: var(--sub);
    font-family: var(--font-sans); font-size: 13px; font-weight: 500; padding: 6px 12px;
    border-radius: 8px; cursor: pointer;
  }}
  .filter-btn.active {{ background: var(--ink); color: var(--card); border-color: var(--ink); font-weight: 600; }}
  .search-inp {{ border: 1px solid var(--line); background: var(--bg); color: var(--ink); padding: 6px 12px; border-radius: 8px; font-size: 13px; min-width: 210px; }}
  .graph-stage {{ background: var(--stage); border: 1px solid var(--stage-line); border-radius: 12px; overflow: hidden; position: relative; height: 660px; }}
  #graphCanvas {{ width: 100%; height: 100%; display: block; cursor: grab; }}
  .legend {{
    position: absolute; left: 16px; bottom: 16px; background: rgba(25,25,27,0.92);
    border: 1px solid var(--stage-line); border-radius: 8px; padding: 10px 12px;
    color: #EDEDED; font-size: 12px; display: flex; gap: 16px; flex-wrap: wrap;
  }}
  .dot {{ width: 8px; height: 8px; border-radius: 50%; display: inline-block; margin-right: 6px; }}
  .inspector-title {{ font-size: 17px; font-weight: 600; color: var(--ink); }}
  .kv-row {{ display: flex; justify-content: space-between; font-size: 13px; padding: 8px 0; border-bottom: 1px solid var(--line); color: var(--sub); }}
  .chip-list {{ display: flex; flex-wrap: wrap; gap: 6px; }}
  .chip {{ font-family: var(--font-mono); font-size: 11px; padding: 3px 8px; border-radius: 4px; background: var(--step); color: var(--ink); border: 1px solid var(--line); cursor: pointer; }}
  .chip.blast {{ background: var(--warn-soft); color: var(--warn); border-color: rgba(200,62,55,0.25); }}
  .cmd-box {{ background: #1B1B1E; color: #EDEDED; border-radius: 8px; padding: 12px; font-family: var(--font-mono); font-size: 12px; line-height: 1.55; white-space: pre-wrap; }}
  @media (max-width: 1100px) {{ .layout {{ grid-template-columns: 1fr; }} .stage-grid {{ grid-template-columns: 1fr; }} }}
</style>
</head>
<body>
<header class="topbar">
  <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
    <span class="badge">Cartea Studio v0.1.0 · Pure Rust Fork of Graphify (MIT)</span>
    <span class="badge amber">{map_badge} · No Silent Veto</span>
    <strong style="font-size:15px">{map_title} ({title_ver})</strong>
  </div>
  <div class="num" style="font-family:var(--font-mono);font-size:12px;color:var(--sub)" id="topStats"></div>
</header>

<section class="studio-bar">
  <div class="studio-card">
    <div class="studio-row">
      <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
        <span class="state-pill" id="buildStateBadge">대기 중 · 격리 지도 로드됨</span>
        <span style="font-size:13px;color:var(--sub)">N개 물리 격리 카트리지 지도 · 충돌 시 무단 묵살 금지(/grill-me 질문 필수)</span>
      </div>
      <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
        <input type="text" class="src-inp" id="sourceRelInput" placeholder="외부 소스 상대경로 (생략 시 앵커 격리 경로 사용)">
        <button type="button" class="act-btn primary" id="runBuildBtn">지도 구축 실행 (자동 스캔 · 저장)</button>
        <button type="button" class="act-btn" id="localPickBtn">로컬 폴더 선택 스캔</button>
        <input type="file" id="localFolderInput" webkitdirectory multiple style="display:none">
      </div>
    </div>

    <div class="progress-drawer" id="buildProgressPanel">
      <div class="pct-head">
        <strong id="buildStageText" style="font-size:13.5px;">지도 구축 준비 중...</strong>
        <span class="pct-big" id="buildPctNum">0%</span>
      </div>
      <div class="bar-track"><div class="bar-fill" id="buildBarFill"></div></div>
      <div class="stage-grid" id="stageGrid">
        <div class="stage-step" data-step="1">1. cartea.anchor 물리 격리 경계 확인</div>
        <div class="stage-step" data-step="2">2. 기준 스키마 · 정량 슬롯 로드</div>
        <div class="stage-step" data-step="3">3. 미반영 자료 수집 · 신호등 등급 부여</div>
        <div class="stage-step" data-step="4">4. 폭발 반경 · 선행 관문 연산</div>
        <div class="stage-step" data-step="5">5. .Old 백업 및 격리 지도 저장</div>
      </div>
      <div class="save-summary" id="buildSavedSummary">진행 상태 로그가 이곳에 표시됩니다.</div>
    </div>
  </div>
</section>

<div class="layout">
  <div class="panel">
    <div class="controls">
      <button type="button" class="filter-btn active" data-kind="all">전체 노드</button>
      <button type="button" class="filter-btn" data-kind="curriculum_slot">정량 슬롯만</button>
      <button type="button" class="filter-btn" data-kind="commercial_table">레퍼런스 테이블만</button>
      <button type="button" class="filter-btn" data-kind="ingested_upload">수집·연재 반영 노드</button>
      <button type="button" class="filter-btn" data-kind="ok_only">OK 완료 항목</button>
      <input type="search" class="search-inp" id="searchBox" placeholder="노드 검색 (예: ITEM_DATA, EP_001, JNL_)">
    </div>

    <div class="graph-stage">
      <canvas id="graphCanvas" width="1040" height="660"></canvas>
      <div class="legend">
        <span><i class="dot" style="background:#38A169"></i>LOCKED_SPEC / OK</span>
        <span><i class="dot" style="background:#0D9488"></i>OBSERVATION (강의·관찰)</span>
        <span><i class="dot" style="background:#D97706"></i>EXPERIMENTAL / PENDING</span>
        <span><i class="dot" style="background:#64748B"></i>레퍼런스 테이블</span>
        <span><i class="dot" style="background:#E53E3E"></i>선택 노드 하위 폭발 반경</span>
      </div>
    </div>
  </div>

  <aside class="panel" id="inspectorPanel">
    <div style="font-family:var(--font-mono);font-size:11px;color:var(--accent);font-weight:600" id="inspKind">CARTEA NODE INSPECTOR</div>
    <div class="inspector-title" id="inspTitle">노드를 클릭하면 등급과 폭발 반경을 표시합니다</div>
    <div style="font-size:13px;color:var(--sub)" id="inspSummary">좌측 지도에서 테이블, 슬롯, 또는 배치 수집 노드를 클릭해 보세요.</div>

    <div>
      <div class="kv-row"><span>소속 기초 계층</span><strong class="num" id="inspLayer">-</strong></div>
      <div class="kv-row"><span>담당 기준문서</span><strong class="num" id="inspPillar">-</strong></div>
      <div class="kv-row"><span>무단 묵살 금지 등급</span><strong class="num" id="inspTier">-</strong></div>
      <div class="kv-row"><span>하위 폭발 반경 노드 수</span><strong class="num" id="inspBlastCount">0개</strong></div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:600;margin-bottom:6px">필수 컬럼 / 수집 경로 / 정량 검증 항목</div>
      <div class="chip-list" id="inspCols"></div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:600;margin-bottom:6px">하위 폭발 반경 (클릭 이동)</div>
      <div class="chip-list" id="inspBlast"></div>
    </div>

    <div id="cmdSection" style="display:none;flex-direction:column;gap:8px">
      <div style="font-size:12px;font-weight:600;color:var(--warn)">실패하는 비개발자 산문 지시</div>
      <div style="font-size:12px;background:var(--warn-soft);padding:8px 10px;border-radius:6px;color:var(--ink)" id="inspBad"></div>
      <div style="font-size:12px;font-weight:600;color:var(--accent)">데이터셋 직결 정량 AI 지시문</div>
      <div class="cmd-box" id="inspQuant"></div>
    </div>
  </aside>
</div>

<script>
let GRAPH = {graph_json};
const STUDIO_API_TOKEN = {token_js};

const cv = document.getElementById("graphCanvas");
const ctx = cv.getContext("2d");
let filterKind = "all";
let searchQuery = "";
let selectedId = (GRAPH.nodes.find((n) => n.kind === "ingested_upload") || GRAPH.nodes[0] || {{id: "L1_GATE"}}).id;
let panX = 0, panY = 0, zoom = 1.0;
const nodeMap = new Map();

function rebuildLayout(gData) {{
  GRAPH = gData;
  nodeMap.clear();
  const byLayer = new Map();
  let uploadCount = 0;
  GRAPH.nodes.forEach((n) => {{
    if (n.kind === "ingested_upload") uploadCount += 1;
    if (!byLayer.has(n.layer)) byLayer.set(n.layer, []);
    byLayer.get(n.layer).push(n);
    nodeMap.set(n.id, n);
  }});

  byLayer.forEach((list, layer) => {{
    const yBase = 56 + layer * 100;
    list.forEach((n, idx) => {{
      const colsPerRow = Math.min(list.length, 16);
      const row = Math.floor(idx / colsPerRow);
      const col = idx % colsPerRow;
      const rowCount = Math.min(colsPerRow, list.length - row * colsPerRow);
      const spacing = 940 / Math.max(1, rowCount);
      n.x = 55 + col * spacing + spacing * 0.5;
      n.y = yBase + row * 26;
      n.r = n.kind === "layer_gate" ? 11 : (n.kind === "ingested_upload" ? 9.5 : (n.kind === "curriculum_slot" ? 9 : 6.5));
    }});
  }});

  document.getElementById("topStats").textContent =
    `노드 ${{GRAPH.stats.nodes}}개 (수집 반영 ${{uploadCount}}개) · 간선 ${{GRAPH.stats.edges}}개 · 슬롯 OK ${{GRAPH.stats.ok_slots}}/${{GRAPH.stats.total_slots}}`;
}}

function isVisible(n) {{
  if (filterKind === "curriculum_slot" && n.kind !== "curriculum_slot" && n.kind !== "layer_gate") return false;
  if (filterKind === "commercial_table" && n.kind !== "commercial_table" && n.kind !== "layer_gate") return false;
  if (filterKind === "ingested_upload" && n.kind !== "ingested_upload" && n.kind !== "layer_gate") return false;
  if (filterKind === "ok_only" && n.status !== "OK" && n.kind !== "layer_gate") return false;
  if (searchQuery) {{
    const q = searchQuery.toLowerCase();
    return n.id.toLowerCase().includes(q) || n.label.toLowerCase().includes(q) || n.summary.toLowerCase().includes(q);
  }}
  return true;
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

  const layerNames = ["0. 4대 기준문서(PRD·GDD·ASSET·DB)", "1계층 [뼈대] 코어루프·기준", "2계층 [두뇌] 스키마·수식·장부", "3계층 [규칙] 상태머신·와이어프레임", "4계층 [외피] 리소스·탈슬롭", "5계층 [출시] 밸런스·로그·보안"];
  for (let l = 0; l <= 5; l++) {{
    const y = 56 + l * 100;
    ctx.strokeStyle = "rgba(255,255,255,0.06)";
    ctx.beginPath(); ctx.moveTo(20, y - 22); ctx.lineTo(1020, y - 22); ctx.stroke();
    ctx.fillStyle = "rgba(255,255,255,0.34)";
    ctx.font = "500 11px 'JetBrains Mono', monospace";
    ctx.fillText(layerNames[l], 24, y - 28);
  }}

  const sel = nodeMap.get(selectedId);
  const blastSet = new Set(sel ? sel.blast_radius : []);

  GRAPH.edges.forEach((e) => {{
    const s = nodeMap.get(e.source);
    const t = nodeMap.get(e.target);
    if (!s || !t || !isVisible(s) || !isVisible(t)) return;
    const isHit = selectedId && (e.source === selectedId || e.target === selectedId || (blastSet.has(e.source) && blastSet.has(e.target)));
    ctx.strokeStyle = isHit ? "rgba(229, 62, 62, 0.72)" : "rgba(255, 255, 255, 0.08)";
    ctx.lineWidth = isHit ? 1.8 : 0.8;
    ctx.beginPath();
    ctx.moveTo(s.x, s.y);
    ctx.lineTo(t.x, t.y);
    ctx.stroke();
  }});

  GRAPH.nodes.forEach((n) => {{
    if (!isVisible(n)) return;
    let fill = "#64748B";
    if (n.kind === "layer_gate" || n.kind === "pillar") fill = "#3B82F6";
    else if (n.authority_tier === "EXPERIMENTAL") fill = "#D97706";
    else if (n.kind === "ingested_upload") fill = "#0D9488";
    else if (n.status === "OK") fill = "#38A169";
    else if (n.status === "PENDING") fill = "#D97706";
    if (blastSet.has(n.id)) fill = "#E53E3E";

    ctx.beginPath();
    ctx.arc(n.x, n.y, n.id === selectedId ? n.r + 3.5 : n.r, 0, Math.PI * 2);
    ctx.fillStyle = fill;
    ctx.fill();
    if (n.id === selectedId) {{
      ctx.lineWidth = 2.5;
      ctx.strokeStyle = "#FFFFFF";
      ctx.stroke();
    }}

    if (n.kind !== "commercial_table" || n.id === selectedId || blastSet.has(n.id) || filterKind === "commercial_table" || searchQuery) {{
      ctx.fillStyle = n.id === selectedId ? "#FFFFFF" : "rgba(237,237,237,0.82)";
      ctx.font = n.id === selectedId ? "600 11px sans-serif" : "400 10px 'JetBrains Mono', monospace";
      const shortLbl = n.id.length > 18 ? n.id.slice(0, 16) + ".." : n.id;
      ctx.fillText(shortLbl, n.x - 14, n.y + n.r + 12);
    }}
  }});

  ctx.restore();
}}

function selectNode(id) {{
  const n = nodeMap.get(id);
  if (!n) return;
  selectedId = id;
  document.getElementById("inspKind").textContent = `${{n.kind.toUpperCase()}} · ${{n.id}}`;
  document.getElementById("inspTitle").textContent = n.label;
  document.getElementById("inspSummary").textContent = n.summary;
  document.getElementById("inspLayer").textContent = n.layer === 0 ? "헌법 기준문서" : `${{n.layer}}계층`;
  document.getElementById("inspPillar").textContent = n.pillar;
  document.getElementById("inspTier").textContent = `${{n.authority_tier || "LOCKED_SPEC"}} (${{n.status}})`;
  document.getElementById("inspBlastCount").textContent = `${{n.blast_radius ? n.blast_radius.length : 0}}개`;

  const colsEl = document.getElementById("inspCols");
  colsEl.innerHTML = "";
  (n.columns && n.columns.length ? n.columns : ["상위 게이트/기준 노드"]).forEach((c) => {{
    const sp = document.createElement("span");
    sp.className = "chip";
    sp.textContent = c;
    colsEl.appendChild(sp);
  }});

  const blastEl = document.getElementById("inspBlast");
  blastEl.innerHTML = "";
  (n.blast_radius && n.blast_radius.length ? n.blast_radius : ["직접 파생 하위 노드 없음"]).forEach((bid) => {{
    const sp = document.createElement("button");
    sp.type = "button";
    sp.className = "chip blast";
    sp.textContent = bid;
    if (nodeMap.has(bid)) sp.addEventListener("click", () => selectNode(bid));
    blastEl.appendChild(sp);
  }});

  const cmdSec = document.getElementById("cmdSection");
  if (n.quant_cmd) {{
    cmdSec.style.display = "flex";
    document.getElementById("inspBad").textContent = n.bad_prose;
    document.getElementById("inspQuant").textContent = `[AI 단골 실수] ${{n.ai_mistake}}\n\n[정량 지시문] ${{n.quant_cmd}}`;
  }} else {{
    cmdSec.style.display = "none";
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
  const srcVal = document.getElementById("sourceRelInput").value.trim();
  const summaryEl = document.getElementById("buildSavedSummary");
  btn.disabled = true;

  try {{
    setBuildProgressUI(18, 1, "[1/5] cartea.anchor.json 물리 격리 경계 확인 중...", false);
    await sleep(140);
    setBuildProgressUI(38, 2, "[2/5] 기준 스키마 및 정량 슬롯 파싱 중...", false);
    await sleep(140);
    setBuildProgressUI(62, 3, "[3/5] 미반영 자료 수집 및 신호등 등급(No Silent Veto) 부여 중...", false);

    if (STUDIO_API_TOKEN && window.location.protocol.startsWith("http")) {{
      const q = srcVal ? ("?source=" + encodeURIComponent(srcVal)) : "";
      const res = await fetch("/api/v1/build" + q, {{
        method: "POST",
        headers: {{ "X-Cartea-Token": STUDIO_API_TOKEN }}
      }});
      const payload = await res.json();
      if (!res.ok || payload.error) {{
        throw new Error(payload.error || ("HTTP " + res.status));
      }}
      setBuildProgressUI(86, 4, "[4/5] 폭발 반경 및 선행 관문 연산 중...", false);
      await sleep(140);
      rebuildLayout(payload.graph);
      const firstUpload = GRAPH.nodes.find((n) => n.kind === "ingested_upload");
      selectNode(firstUpload ? firstUpload.id : selectedId);
      setBuildProgressUI(100, 5, "[5/5] 구축 완료: 격리 지도 데이터 저장됨", true);
      summaryEl.textContent =
        `[구축 완료] 총 노드 ${{payload.graph.stats.nodes}}개 · 간선 ${{payload.graph.stats.edges}}개 · 수집 반영 ${{payload.ingested_count}}건 | 저장됨: ./graph.latest.json, ./_builtin_sources/ingested_uploads.json, ./index.latest.html`;
    }} else {{
      setBuildProgressUI(86, 4, "[4/5] 내장 지식그래프 폭발 반경 재검증 중...", false);
      await sleep(160);
      rebuildLayout(GRAPH);
      drawGraph();
      setBuildProgressUI(100, 5, "[5/5] 구축 완료 (오프라인 열람 모드 · 디스크 자동 저장은 _Cartea_run.bat 실행)", true);
      const upCnt = GRAPH.nodes.filter((n) => n.kind === "ingested_upload").length;
      summaryEl.textContent =
        `[구축 완료] 현재 내장 노드 ${{GRAPH.stats.nodes}}개 · 간선 ${{GRAPH.stats.edges}}개 · 수집 반영 ${{upCnt}}건 검증됨. 디스크 자동 저장은 폴더 내 '_Cartea_run.bat'를 실행하세요.`;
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
document.getElementById("localPickBtn").addEventListener("click", () => {{
  document.getElementById("localFolderInput").click();
}});

document.getElementById("localFolderInput").addEventListener("change", async (e) => {{
  const files = Array.from(e.target.files || []).filter((f) => /\.(md|csv|json|jsonl)$/i.test(f.name));
  if (!files.length) return;
  setBuildProgressUI(25, 2, `[로컬 스캔] 선택된 폴더 내 문서 ${{files.length}}개 분석 중...`, false);
  await sleep(140);
  let added = 0;
  for (const f of files.slice(0, 25)) {{
    const cleanId = "UPL_" + f.name.replace(/[^a-zA-Z0-9]/g, "_").toUpperCase().slice(0, 18);
    if (nodeMap.has(cleanId)) continue;
    const txt = await f.text();
    const matchedSlots = [];
    for (let i = 1; i <= 25; i++) {{
      const sid = "S" + String(i).padStart(2, "0");
      if (txt.includes(sid)) matchedSlots.push(sid);
    }}
    GRAPH.nodes.push({{
      id: cleanId,
      kind: "ingested_upload",
      label: "[로컬스캔] " + f.name,
      layer: 2,
      pillar: "DB",
      status: "OK",
      authority_tier: "OBSERVATION",
      content_hash: "",
      summary: "브라우저 폴더 선택 스캔 반영 (" + (f.webkitRelativePath || f.name) + ")",
      columns: ["파일명: " + f.name, ...matchedSlots.map((s) => "연결슬롯: " + s)],
      quant_cmd: "",
      bad_prose: "",
      ai_mistake: "",
      blast_radius: []
    }});
    GRAPH.edges.push({{ source: "L2_GATE", target: cleanId, relation: "LAYER_CONTAINS" }});
    matchedSlots.forEach((s) => GRAPH.edges.push({{ source: s, target: cleanId, relation: "IMPLEMENTED_BY_UPLOAD" }}));
    added += 1;
  }}
  GRAPH.stats.nodes = GRAPH.nodes.length;
  GRAPH.stats.edges = GRAPH.edges.length;
  rebuildLayout(GRAPH);
  drawGraph();
  setBuildProgressUI(100, 5, `[로컬 스캔 완료] 신규 파일 ${{added}}건 반영됨`, true);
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
  for (const n of GRAPH.nodes) {{
    if (!isVisible(n)) continue;
    const dx = mx - n.x, dy = my - n.y;
    if (dx * dx + dy * dy <= (n.r + 5) * (n.r + 5)) {{ hit = n; break; }}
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
  zoom = Math.max(0.45, Math.min(2.4, zoom * (e.deltaY < 0 ? 1.1 : 0.9)));
  drawGraph();
}}, {{ passive: false }});

window.addEventListener("resize", drawGraph);
rebuildLayout(GRAPH);
selectNode(selectedId);
</script>
</body>
</html>
"##
        )
    }
}
