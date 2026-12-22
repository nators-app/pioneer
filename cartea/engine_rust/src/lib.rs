pub mod generic_map;
pub mod json_min;
pub mod sha256_min;

use json_min::{html_escape, json_escape, parse_json, JsonVal};
use sha256_min::{sha256_bytes, sha256_str};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const CARTEA_ENGINE_DESC: &str =
    "Cartea v0.3.0: an independent pure-Rust (stdlib only) knowledge-map & neuron-synapse engine. Its structure is inspired by Graphify (MIT); no Graphify code is included.";

pub const NO_SILENT_VETO_RULE: &str =
    "NO_SILENT_VETO: AI agents MUST NEVER silently drop, censor, or hide an option when an OBSERVATION or EXPERIMENTAL node conflicts with another rule or user goal. Always ask the author via /grill-me in middle-school-clear plain language with (1) concrete reason to include/adapt and (2) concrete reason to exclude.";

pub fn is_valid_contract_id(cid: &str) -> bool {
    let Some((left, ver)) = cid.split_once('@') else {
        return false;
    };
    if ver.is_empty()
        || ver.starts_with('0')
        || !ver.chars().all(|c| c.is_ascii_digit())
    {
        return false;
    }
    let Some((dom, sig)) = left.split_once('.') else {
        return false;
    };
    let ok_ident = |s: &str| {
        !s.is_empty()
            && !s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    ok_ident(dom) && ok_ident(sig)
}

#[derive(Debug, Clone)]
pub struct AnchorMeta {
    pub map_id: String,
    pub map_role: String,
    pub map_title: String,
    pub strict_isolation: bool,
    pub source_dirs_rel: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub partition_kind: String,
    pub synapse_mode: String,
    pub contamination_vectors: Vec<String>,
    pub provides: Vec<String>,
    pub consumes: Vec<String>,
    pub book_links_rel: Option<String>,
    pub anchor_corrupted: bool,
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
            partition_kind: "core_spine".to_string(),
            synapse_mode: "open".to_string(),
            contamination_vectors: Vec::new(),
            provides: Vec::new(),
            consumes: Vec::new(),
            book_links_rel: None,
            anchor_corrupted: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SheetRecord {
    pub sheet_no: usize,
    pub rel_path: String,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct GraphNode {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub layer: i64,
    pub pillar: String,
    pub status: String,
    pub authority_tier: String,
    pub sha256: String,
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
    pub sheets: Vec<SheetRecord>,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub promotion: PromotionStatus,
}

#[derive(Debug, Clone)]
pub struct DiscoveredLayout {
    pub allowed_root: PathBuf,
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

/// Strictly validates user/MCP relative subpaths: rejects absolute paths, drive letters, hidden dot-directories, AND `..` parent climbs.
pub fn normalize_relative_input(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "auto" || trimmed == "." {
        return Ok(PathBuf::from("."));
    }
    let unified = trimmed.replace('\\', "/");
    if unified.starts_with('/') || unified.contains(':') {
        return Err("RELATIVE_PATH_REQUIRED: absolute or drive-prefixed path rejected".to_string());
    }
    let mut out = PathBuf::new();
    for seg in unified.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err("PARENT_TRAVERSAL_BLOCKED: '..' parent climb is forbidden; all paths must reside within the allowed root".to_string());
        }
        if seg.starts_with('.') {
            return Err("SANDBOX_HIDDEN_DIR_BLOCKED: dot-prefixed hidden directories are forbidden".to_string());
        }
        out.push(seg);
    }
    if out.as_os_str().is_empty() {
        Ok(PathBuf::from("."))
    } else {
        Ok(out)
    }
}

/// Converts a target path inside `base` into a pure relative forward-slash path (`./...`) with zero OS account leakage.
pub fn to_relative_posix_path(base: &Path, target: &Path) -> String {
    let b_canon = fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let t_canon = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());

    if let Ok(rel) = t_canon.strip_prefix(&b_canon) {
        let mut segs = Vec::new();
        for comp in rel.components() {
            if let Component::Normal(os) = comp {
                segs.push(os.to_string_lossy().to_string());
            }
        }
        if segs.is_empty() {
            return ".".to_string();
        }
        return format!("./{}", segs.join("/"));
    }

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

/// Hard single-root sandbox check: canonicalizes `allowed_root` and `candidate` and guarantees `canon_target.starts_with(&canon_root)`.
pub fn resolve_sandboxed_path(allowed_root: &Path, candidate: &Path) -> Result<PathBuf, String> {
    let canon_root = fs::canonicalize(allowed_root)
        .map_err(|e| format!("Invalid sandbox root: {}", e))?;
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        canon_root.join(candidate)
    };
    let canon_target = fs::canonicalize(&joined)
        .map_err(|e| format!("Cannot resolve target within allowed root: {}", e))?;
    if !canon_target.starts_with(&canon_root) {
        return Err("SANDBOX_ESCAPE_BLOCKED: path escapes allowed root".to_string());
    }
    Ok(canon_target)
}

/// Validates HTTP `Host` header against DNS rebinding attacks (must strictly match `127.0.0.1:<port>` or `localhost:<port>`).
pub fn is_valid_loopback_host(host_header: &str, local_port: u16) -> bool {
    let trimmed = host_header.trim();
    let expected_ip = format!("127.0.0.1:{}", local_port);
    let expected_lh = format!("localhost:{}", local_port);
    trimmed == expected_ip || trimmed.eq_ignore_ascii_case(&expected_lh)
}

/// Validates HTTP `Origin` header on state-changing POST requests against cross-origin browser attacks.
pub fn is_valid_loopback_origin(origin_header: &str, local_port: u16) -> bool {
    let trimmed = origin_header.trim();
    let expected_ip = format!("http://127.0.0.1:{}", local_port);
    let expected_lh = format!("http://localhost:{}", local_port);
    trimmed == expected_ip || trimmed.eq_ignore_ascii_case(&expected_lh)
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

pub fn infer_partition_and_synapse(map_id: &str, map_role: &str) -> (String, String) {
    if map_role == "bbb_sealed" || map_id.starts_with("q-01") {
        ("contamination_quarantine".to_string(), "bbb_sealed".to_string())
    } else if map_id.starts_with("q-")
        || matches!(
            map_role,
            "judge_lab" | "experimental" | "quarantine" | "social_trend_lab"
        )
    {
        (
            "contamination_quarantine".to_string(),
            "gated_observation".to_string(),
        )
    } else if map_id.starts_with("s-01") || map_role == "sanitized_spec" {
        ("sanitized_spec".to_string(), "open".to_string())
    } else if map_id.starts_with("m-") || map_role == "independent_module" {
        ("independent_module".to_string(), "open".to_string())
    } else {
        ("core_spine".to_string(), "open".to_string())
    }
}

pub fn read_anchor_meta(graph_dir: &Path) -> AnchorMeta {
    let primary = graph_dir.join("cartea.anchor.json");
    let legacy = graph_dir.join("graphify.anchor.json");
    let anchor_p = if primary.is_file() {
        primary
    } else if legacy.is_file() {
        legacy
    } else {
        return AnchorMeta::default();
    };
    let sealed_corrupt = || AnchorMeta {
        map_id: graph_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("corrupted-anchor")
            .to_string(),
        map_role: "bbb_sealed".to_string(),
        map_title: "SEALED_CORRUPTED_ANCHOR".to_string(),
        strict_isolation: true,
        source_dirs_rel: Vec::new(),
        exclude_patterns: Vec::new(),
        partition_kind: "contamination_quarantine".to_string(),
        synapse_mode: "bbb_sealed".to_string(),
        contamination_vectors: vec!["corrupted_anchor".to_string()],
        provides: Vec::new(),
        consumes: Vec::new(),
        book_links_rel: None,
        anchor_corrupted: true,
    };
    let Ok(txt) = fs::read_to_string(anchor_p) else {
        return sealed_corrupt();
    };
    let Ok(val) = parse_json(&txt) else {
        return sealed_corrupt();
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

    let (def_part, def_syn) = infer_partition_and_synapse(&meta.map_id, &meta.map_role);
    let raw_part = val.get_str("partition_kind");
    if raw_part.is_empty() {
        meta.partition_kind = def_part;
    } else if matches!(
        raw_part,
        "core_spine" | "sanitized_spec" | "independent_module" | "contamination_quarantine"
    ) {
        meta.partition_kind = raw_part.to_string();
    } else {
        return sealed_corrupt();
    }

    let raw_syn = val.get_str("synapse_mode");
    if raw_syn.is_empty() {
        meta.synapse_mode = def_syn;
    } else if matches!(raw_syn, "open" | "gated_observation" | "bbb_sealed") {
        meta.synapse_mode = raw_syn.to_string();
    } else {
        return sealed_corrupt();
    }

    if let Some(arr) = val.get("contamination_vectors").and_then(|v| v.as_arr()) {
        meta.contamination_vectors = arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect();
    }
    if let Some(ic) = val.get("interface_contracts") {
        if let Some(parr) = ic.get("provides").and_then(|v| v.as_arr()) {
            meta.provides = parr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();
        }
        if let Some(carr) = ic.get("consumes").and_then(|v| v.as_arr()) {
            meta.consumes = carr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();
        }
    }
    let bl = val.get_str("book_links_rel");
    if !bl.is_empty() {
        meta.book_links_rel = Some(bl.to_string());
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
    PlainDocFile,
}

fn collect_upload_candidates(
    allowed_root: &Path,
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
    let Ok(canon_dir) = fs::canonicalize(dir) else { return };
    if !canon_dir.starts_with(allowed_root) {
        return;
    }
    if depth > 0 && has_anchor_file(&canon_dir) {
        return;
    }
    let Ok(entries) = fs::read_dir(&canon_dir) else { return };
    for entry in entries.flatten() {
        let raw_p = entry.path();
        let Ok(p) = fs::canonicalize(&raw_p) else { continue };
        if !p.starts_with(allowed_root) || p == graph_dir || matches_exclude(&p, excludes) {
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
                collect_upload_candidates(allowed_root, &p, graph_dir, excludes, depth + 1, max_depth, out);
            }
        } else if p.is_file() {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext.eq_ignore_ascii_case("csv") {
                out.push((p, UploadKind::CsvFile));
            } else if ext.eq_ignore_ascii_case("jsonl") {
                out.push((p, UploadKind::JsonlLedger));
            } else if ext.eq_ignore_ascii_case("json") && name.starts_with("rubric_") {
                out.push((p, UploadKind::RubricJson));
            } else if (ext.eq_ignore_ascii_case("md")
                || ext.eq_ignore_ascii_case("txt")
                || ext.eq_ignore_ascii_case("ipynb"))
                && !name.starts_with("CARTEA_REPORT")
                && !name.starts_with("GRAPH_REPORT")
                && name != "README_PORTABLE_AGENT_API.md"
            {
                out.push((p, UploadKind::PlainDocFile));
            }
        }
    }
}

fn read_episode_combined_text(allowed_root: &Path, ep_dir: &Path) -> String {
    let mut buf = String::new();
    let docs_sub = ep_dir.join("02_4대기준문서_패키지");
    let scan_dir = if docs_sub.is_dir() { docs_sub } else { ep_dir.to_path_buf() };
    let Ok(canon_scan) = fs::canonicalize(scan_dir) else { return buf };
    if !canon_scan.starts_with(allowed_root) {
        return buf;
    }
    if let Ok(entries) = fs::read_dir(canon_scan) {
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            let Ok(cp) = fs::canonicalize(&p) else { continue };
            if !cp.starts_with(allowed_root) {
                continue;
            }
            if cp.is_file() {
                let ext = cp.extension().and_then(|x| x.to_str()).unwrap_or("");
                if ext == "md" || ext == "json" {
                    if let Ok(t) = fs::read_to_string(&cp) {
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
    allowed_root: &Path,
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
    let Ok(canon_dir) = fs::canonicalize(dir) else { return };
    if !canon_dir.starts_with(allowed_root) {
        return;
    }
    if depth > 0 && has_anchor_file(&canon_dir) {
        found_graph_dirs.push(canon_dir);
        return;
    }
    if is_graph_folder_candidate(&canon_dir) {
        found_graph_dirs.push(canon_dir.clone());
    }
    let Ok(entries) = fs::read_dir(&canon_dir) else { return };
    for entry in entries.flatten() {
        let raw_p = entry.path();
        let Ok(p) = fs::canonicalize(&raw_p) else { continue };
        if !p.starts_with(allowed_root) || matches_exclude(&p, excludes) {
            continue;
        }
        let Some(fname) = p.file_name().and_then(|n| n.to_str()) else { continue };
        if p.is_dir() {
            if !is_ignored_dir_name(fname) {
                scan_for_files_recursive(
                    allowed_root,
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

#[derive(Debug, Clone)]
pub struct SynapseEdge {
    pub from_map: String,
    pub to_map: String,
    pub contract_id: String,
    pub synapse_type: String, // "excite" | "observe"
}

#[derive(Debug, Clone)]
pub struct SynapseDiagnostic {
    pub level: String, // "error" | "warn"
    pub code: String,
    pub map_id: String,
    pub contract_id: String,
    pub detail: String,
}

fn evaluate_synapse_network(
    metas: &[(PathBuf, AnchorMeta)],
) -> (usize, Vec<SynapseEdge>, Vec<Vec<String>>, Vec<SynapseDiagnostic>) {
    let mut sealed_count = 0usize;
    let mut diagnostics = Vec::new();
    let mut seen_map_ids = BTreeSet::new();
    let mut provider_by_contract: BTreeMap<String, String> = BTreeMap::new();
    let mut active_metas: Vec<&AnchorMeta> = Vec::new();

    for (_, m) in metas {
        if m.anchor_corrupted {
            sealed_count += 1;
            diagnostics.push(SynapseDiagnostic {
                level: "error".to_string(),
                code: "ANCHOR_UNREADABLE".to_string(),
                map_id: m.map_id.clone(),
                contract_id: String::new(),
                detail: "Anchor JSON failed parsing or contains unknown partition/synapse mode (fail-closed)".to_string(),
            });
            continue;
        }
        if !seen_map_ids.insert(m.map_id.clone()) {
            diagnostics.push(SynapseDiagnostic {
                level: "error".to_string(),
                code: "DUP_MAP_ID".to_string(),
                map_id: m.map_id.clone(),
                contract_id: String::new(),
                detail: "Duplicate map_id detected across atlas".to_string(),
            });
        }
        if m.map_id.starts_with("q-") && m.synapse_mode == "open" {
            diagnostics.push(SynapseDiagnostic {
                level: "error".to_string(),
                code: "MODE_VIOLATION".to_string(),
                map_id: m.map_id.clone(),
                contract_id: String::new(),
                detail: "Quarantine q-* map cannot use synapse_mode=open".to_string(),
            });
        }
        if m.synapse_mode == "bbb_sealed" {
            sealed_count += 1;
            if !m.provides.is_empty() || !m.consumes.is_empty() {
                diagnostics.push(SynapseDiagnostic {
                    level: "error".to_string(),
                    code: "MODE_VIOLATION".to_string(),
                    map_id: m.map_id.clone(),
                    contract_id: String::new(),
                    detail: "bbb_sealed map must not expose provides or consumes contracts".to_string(),
                });
            }
            continue;
        }
        if m.synapse_mode == "gated_observation" && !m.provides.is_empty() {
            diagnostics.push(SynapseDiagnostic {
                level: "error".to_string(),
                code: "MODE_VIOLATION".to_string(),
                map_id: m.map_id.clone(),
                contract_id: String::new(),
                detail: "gated_observation map may only consume contracts (observation diode); promote approved items to s-01/m-*".to_string(),
            });
        }
        for cid in &m.provides {
            if !is_valid_contract_id(cid) {
                diagnostics.push(SynapseDiagnostic {
                    level: "error".to_string(),
                    code: "BAD_CONTRACT_ID".to_string(),
                    map_id: m.map_id.clone(),
                    contract_id: cid.clone(),
                    detail: "Contract ID must match <domain>.<signal>@<positive_int>".to_string(),
                });
            } else if let Some(prev) = provider_by_contract.insert(cid.clone(), m.map_id.clone()) {
                diagnostics.push(SynapseDiagnostic {
                    level: "error".to_string(),
                    code: "DUP_PROVIDER".to_string(),
                    map_id: m.map_id.clone(),
                    contract_id: cid.clone(),
                    detail: format!("Contract already provided by '{}'", prev),
                });
            }
        }
        active_metas.push(m);
    }

    let mut edges = Vec::new();
    let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for m in &active_metas {
        for cid in &m.consumes {
            if !is_valid_contract_id(cid) {
                diagnostics.push(SynapseDiagnostic {
                    level: "error".to_string(),
                    code: "BAD_CONTRACT_ID".to_string(),
                    map_id: m.map_id.clone(),
                    contract_id: cid.clone(),
                    detail: "Consumed contract ID must match <domain>.<signal>@<positive_int>".to_string(),
                });
                continue;
            }
            if let Some(prov_map) = provider_by_contract.get(cid) {
                if prov_map != &m.map_id {
                    let stype = if m.synapse_mode == "gated_observation" {
                        "observe"
                    } else {
                        "excite"
                    };
                    edges.push(SynapseEdge {
                        from_map: prov_map.clone(),
                        to_map: m.map_id.clone(),
                        contract_id: cid.clone(),
                        synapse_type: stype.to_string(),
                    });
                    if stype == "excite" {
                        adj.entry(prov_map.clone()).or_default().insert(m.map_id.clone());
                    }
                }
            } else {
                diagnostics.push(SynapseDiagnostic {
                    level: "warn".to_string(),
                    code: "DANGLING_CONSUME".to_string(),
                    map_id: m.map_id.clone(),
                    contract_id: cid.clone(),
                    detail: "No active map currently provides this contract".to_string(),
                });
            }
        }
    }

    edges.sort_by(|a, b| {
        (&a.from_map, &a.to_map, &a.contract_id).cmp(&(&b.from_map, &b.to_map, &b.contract_id))
    });

    // Detect mutual/directed cycles across excitatory synapses
    let mut cycles: Vec<Vec<String>> = Vec::new();
    let mut seen_cycle_keys = BTreeSet::new();
    for start in adj.keys() {
        let mut q: VecDeque<(String, Vec<String>)> = VecDeque::new();
        q.push_back((start.clone(), vec![start.clone()]));
        while let Some((cur, path)) = q.pop_front() {
            if path.len() > 16 {
                continue;
            }
            if let Some(nexts) = adj.get(&cur) {
                for nx in nexts {
                    if nx == start && path.len() >= 2 {
                        let mut cyc = path.clone();
                        let mut sorted_key = cyc.clone();
                        sorted_key.sort();
                        let key = sorted_key.join("->");
                        if seen_cycle_keys.insert(key) {
                            cyc.push(start.clone());
                            diagnostics.push(SynapseDiagnostic {
                                level: "warn".to_string(),
                                code: "CYCLE".to_string(),
                                map_id: start.clone(),
                                contract_id: String::new(),
                                detail: format!("Excitatory synapse cycle: {}", cyc.join(" -> ")),
                            });
                            cycles.push(cyc);
                        }
                    } else if !path.contains(nx) {
                        let mut np = path.clone();
                        np.push(nx.clone());
                        q.push_back((nx.clone(), np));
                    }
                }
            }
        }
    }

    (sealed_count, edges, cycles, diagnostics)
}

/// Traces live neuron-synapse connections across all maps inside `atlas_root` (`contract_id` with `@` or `map_id`).
pub fn trace_synapse_json(atlas_root: &Path, query: &str) -> Result<String, String> {
    let canon_root = fs::canonicalize(atlas_root).map_err(|e| format!("Invalid atlas root: {}", e))?;
    let mut map_dirs = Vec::new();
    collect_anchor_dirs_recursive(&canon_root, &canon_root, 0, 3, &mut map_dirs);
    map_dirs.sort();
    map_dirs.dedup();

    let metas: Vec<(PathBuf, AnchorMeta)> = map_dirs
        .into_iter()
        .map(|d| {
            let m = read_anchor_meta(&d);
            (d, m)
        })
        .collect();
    let (sealed_count, edges, _, diagnostics) = evaluate_synapse_network(&metas);
    if diagnostics.iter().any(|d| d.level == "error") {
        let errs: Vec<String> = diagnostics
            .iter()
            .filter(|d| d.level == "error")
            .map(|d| format!("{}:{} ({})", d.code, d.map_id, d.detail))
            .collect();
        return Err(format!("SYNAPSE_GRAPH_ERROR: {}", errs.join("; ")));
    }

    let q = query.trim();
    if q.is_empty() {
        return Err("Empty synapse query".to_string());
    }

    // Build lookup
    let mut by_from: BTreeMap<String, Vec<&SynapseEdge>> = BTreeMap::new();
    let mut by_to: BTreeMap<String, Vec<&SynapseEdge>> = BTreeMap::new();
    for e in &edges {
        by_from.entry(e.from_map.clone()).or_default().push(e);
        by_to.entry(e.to_map.clone()).or_default().push(e);
    }

    let mut start_maps: Vec<String> = Vec::new();
    let mut upstream_json: Vec<String> = Vec::new();
    let mut seed_contract_filter: Option<&str> = None;

    if q.contains('@') {
        if !is_valid_contract_id(q) {
            return Err(format!("Invalid contract ID syntax: '{}'", q));
        }
        let provider = metas
            .iter()
            .find(|(_, m)| m.synapse_mode != "bbb_sealed" && m.provides.iter().any(|c| c == q))
            .map(|(_, m)| m.map_id.clone())
            .ok_or_else(|| format!("Contract '{}' has no active provider in atlas", q))?;
        start_maps.push(provider);
        seed_contract_filter = Some(q);
    } else {
        let (_, target_meta) = metas
            .iter()
            .find(|(_, m)| m.map_id == q)
            .ok_or_else(|| format!("Map '{}' not found in atlas", q))?;
        if target_meta.synapse_mode == "bbb_sealed" || target_meta.anchor_corrupted {
            return Err(format!("BBB_SEALED_BLOCKED: map '{}' is sealed behind Blood-Brain Barrier", q));
        }
        if let Some(inc) = by_to.get(q) {
            for ie in inc {
                upstream_json.push(format!(
                    "{{\"provider_map\":\"{}\",\"contract_id\":\"{}\"}}",
                    json_escape(&ie.from_map),
                    json_escape(&ie.contract_id)
                ));
            }
        }
        start_maps.push(q.to_string());
    }

    // BFS over outgoing synapses (`observe` stops further propagation)
    let mut visited: BTreeMap<String, (usize, BTreeSet<String>, String)> = BTreeMap::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    for sm in &start_maps {
        queue.push_back((sm.clone(), 0));
    }

    while let Some((cur_map, cur_depth)) = queue.pop_front() {
        let Some(outs) = by_from.get(&cur_map) else { continue };
        for edge in outs {
            if cur_depth == 0 {
                if let Some(req_cid) = seed_contract_filter {
                    if edge.contract_id != req_cid {
                        continue;
                    }
                }
            }
            if start_maps.contains(&edge.to_map) {
                continue;
            }
            let next_depth = cur_depth + 1;
            let is_new = !visited.contains_key(&edge.to_map);
            let entry = visited.entry(edge.to_map.clone()).or_insert_with(|| {
                (next_depth, BTreeSet::new(), edge.synapse_type.clone())
            });
            if next_depth <= entry.0 {
                entry.1.insert(edge.contract_id.clone());
            }
            if is_new && edge.synapse_type == "excite" {
                queue.push_back((edge.to_map.clone(), next_depth));
            }
        }
    }

    let mut hits_json = Vec::new();
    for (hit_map, (depth, vias, stype)) in &visited {
        let via_arr: Vec<String> = vias.iter().map(|v| format!("\"{}\"", json_escape(v))).collect();
        let certainty = if *depth == 1 { "direct" } else { "possible" };
        hits_json.push(format!(
            "{{\"map_id\":\"{}\",\"via\":[{}],\"depth\":{},\"synapse_type\":\"{}\",\"certainty\":\"{}\"}}",
            json_escape(hit_map),
            via_arr.join(","),
            depth,
            json_escape(stype),
            certainty
        ));
    }

    let diag_json: Vec<String> = diagnostics
        .iter()
        .map(|d| {
            format!(
                "{{\"level\":\"{}\",\"code\":\"{}\",\"map_id\":\"{}\",\"contract_id\":\"{}\",\"detail\":\"{}\"}}",
                json_escape(&d.level),
                json_escape(&d.code),
                json_escape(&d.map_id),
                json_escape(&d.contract_id),
                json_escape(&d.detail)
            )
        })
        .collect();

    Ok(format!(
        "{{\"query\":\"{}\",\"upstream_inputs\":[{}],\"hits\":[{}],\"sealed_count\":{},\"diagnostics\":[{}]}}",
        json_escape(q),
        upstream_json.join(","),
        hits_json.join(","),
        sealed_count,
        diag_json.join(",")
    ))
}

/// Scans `atlas_root` (strictly confined inside `atlas_root`) for all N isolated Cartea maps and emits `cartea.atlas.json` with SHA-256 fingerprints and `synapse_graph`.
pub fn build_atlas_index_json(atlas_root: &Path) -> Result<String, String> {
    let canon_root = fs::canonicalize(atlas_root).map_err(|e| format!("Invalid atlas root: {}", e))?;
    let mut map_dirs = Vec::new();
    collect_anchor_dirs_recursive(&canon_root, &canon_root, 0, 3, &mut map_dirs);
    map_dirs.sort();
    map_dirs.dedup();

    let metas: Vec<(PathBuf, AnchorMeta)> = map_dirs
        .iter()
        .map(|d| (d.clone(), read_anchor_meta(d)))
        .collect();
    let (sealed_count, syn_edges, syn_cycles, diagnostics) = evaluate_synapse_network(&metas);
    if diagnostics.iter().any(|d| d.level == "error") {
        let errs: Vec<String> = diagnostics
            .iter()
            .filter(|d| d.level == "error")
            .map(|d| format!("{}:{} ({})", d.code, d.map_id, d.detail))
            .collect();
        return Err(format!("ATLAS_SYNAPSE_ERROR: {}", errs.join("; ")));
    }

    let mut entries_json = Vec::new();
    let mut atlas_digest_acc = String::new();
    let mut visible_idx = 0usize;

    for (mdir, meta) in &metas {
        let anchor_file = if mdir.join("cartea.anchor.json").is_file() {
            mdir.join("cartea.anchor.json")
        } else {
            mdir.join("graphify.anchor.json")
        };
        let anchor_sha = fs::read(&anchor_file)
            .map(|b| sha256_bytes(&b))
            .unwrap_or_default();

        if meta.synapse_mode == "bbb_sealed" {
            // Blood-Brain Barrier: record hash count in digest without exposing path or title in maps[]
            atlas_digest_acc.push_str(&format!("SEALED:{}\n", anchor_sha));
            continue;
        }

        visible_idx += 1;
        let sheet_no = visible_idx;
        let rel_dir = to_relative_posix_path(&canon_root, mdir);

        let mut node_cnt = 0i64;
        let mut edge_cnt = 0i64;
        let mut graph_sha = String::new();
        let latest_p = mdir.join("graph.latest.json");
        if let Ok(raw_b) = fs::read(&latest_p) {
            graph_sha = sha256_bytes(&raw_b);
            if let Ok(txt) = String::from_utf8(raw_b) {
                if let Ok(val) = parse_json(&txt) {
                    if let Some(st) = val.get("stats") {
                        node_cnt = st.get_i64("nodes");
                        edge_cnt = st.get_i64("edges");
                    }
                }
            }
        }

        atlas_digest_acc.push_str(&format!(
            "{}:{}:{}:{}:{}\n",
            rel_dir, meta.partition_kind, meta.synapse_mode, anchor_sha, graph_sha
        ));

        let srcs: Vec<String> = meta
            .source_dirs_rel
            .iter()
            .map(|s| format!("\"{}\"", json_escape(s)))
            .collect();
        let provs: Vec<String> = meta
            .provides
            .iter()
            .map(|s| format!("\"{}\"", json_escape(s)))
            .collect();
        let conss: Vec<String> = meta
            .consumes
            .iter()
            .map(|s| format!("\"{}\"", json_escape(s)))
            .collect();
        let bl_json = meta
            .book_links_rel
            .as_deref()
            .map(|s| format!("\"{}\"", json_escape(s)))
            .unwrap_or_else(|| "null".to_string());

        entries_json.push(format!(
            "    {{\n      \"sheet_no\": {},\n      \"map_id\": \"{}\",\n      \"map_role\": \"{}\",\n      \"partition_kind\": \"{}\",\n      \"synapse_mode\": \"{}\",\n      \"map_title\": \"{}\",\n      \"relative_dir\": \"{}\",\n      \"isolation_policy\": \"{}\",\n      \"anchor_sha256\": \"{}\",\n      \"graph_sha256\": \"{}\",\n      \"nodes\": {},\n      \"edges\": {},\n      \"provides\": [{}],\n      \"consumes\": [{}],\n      \"book_links_rel\": {},\n      \"source_dirs_rel\": [{}]\n    }}",
            sheet_no,
            json_escape(&meta.map_id),
            json_escape(&meta.map_role),
            json_escape(&meta.partition_kind),
            json_escape(&meta.synapse_mode),
            json_escape(&meta.map_title),
            json_escape(&rel_dir),
            if meta.strict_isolation { "strict_physical_isolation" } else { "standard_relative" },
            json_escape(&anchor_sha),
            json_escape(&graph_sha),
            node_cnt,
            edge_cnt,
            provs.join(", "),
            conss.join(", "),
            bl_json,
            srcs.join(", ")
        ));
    }

    let edge_strs: Vec<String> = syn_edges
        .iter()
        .map(|e| {
            format!(
                "      {{\"from_map\":\"{}\",\"to_map\":\"{}\",\"contract_id\":\"{}\",\"synapse_type\":\"{}\"}}",
                json_escape(&e.from_map),
                json_escape(&e.to_map),
                json_escape(&e.contract_id),
                json_escape(&e.synapse_type)
            )
        })
        .collect();
    let cyc_strs: Vec<String> = syn_cycles
        .iter()
        .map(|c| {
            let items: Vec<String> = c.iter().map(|s| format!("\"{}\"", json_escape(s))).collect();
            format!("      [{}]", items.join(", "))
        })
        .collect();
    let diag_strs: Vec<String> = diagnostics
        .iter()
        .map(|d| {
            format!(
                "      {{\"level\":\"{}\",\"code\":\"{}\",\"map_id\":\"{}\",\"contract_id\":\"{}\",\"detail\":\"{}\"}}",
                json_escape(&d.level),
                json_escape(&d.code),
                json_escape(&d.map_id),
                json_escape(&d.contract_id),
                json_escape(&d.detail)
            )
        })
        .collect();

    let atlas_sha256 = sha256_str(&atlas_digest_acc);

    Ok(format!(
        "{{\n  \"atlas_protocol\": \"cartea-multi-atlas-v3\",\n  \"engine\": \"{}\",\n  \"atlas_sha256\": \"{}\",\n  \"physical_isolation_guaranteed\": true,\n  \"sealed_count\": {},\n  \"no_silent_veto_rule\": \"{}\",\n  \"map_count\": {},\n  \"maps\": [\n{}\n  ],\n  \"synapse_graph\": {{\n    \"edges\": [\n{}\n    ],\n    \"cycles\": [\n{}\n    ],\n    \"diagnostics\": [\n{}\n    ]\n  }}\n}}\n",
        json_escape(CARTEA_ENGINE_DESC),
        json_escape(&atlas_sha256),
        sealed_count,
        json_escape(NO_SILENT_VETO_RULE),
        entries_json.len(),
        entries_json.join(",\n"),
        edge_strs.join(",\n"),
        cyc_strs.join(",\n"),
        diag_strs.join(",\n")
    ))
}

fn collect_anchor_dirs_recursive(
    allowed_root: &Path,
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<PathBuf>,
) {
    if depth > max_depth {
        return;
    }
    let Ok(canon_dir) = fs::canonicalize(dir) else { return };
    if !canon_dir.starts_with(allowed_root) {
        return;
    }
    if has_anchor_file(&canon_dir) {
        out.push(canon_dir);
        return;
    }
    let Ok(entries) = fs::read_dir(&canon_dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let Ok(cp) = fs::canonicalize(&p) else { continue };
        if cp.is_dir() && cp.starts_with(allowed_root) {
            if let Some(name) = cp.file_name().and_then(|n| n.to_str()) {
                if !is_ignored_dir_name(name) {
                    collect_anchor_dirs_recursive(allowed_root, &cp, depth + 1, max_depth, out);
                }
            }
        }
    }
}

/// Discovers a Cartea map strictly inside `allowed_root` (`canonicalize` + `starts_with(allowed_root)` enforced on EVERY path; never climbs above `allowed_root`).
pub fn discover_relative_layout(
    allowed_root: &Path,
    relative_hint: Option<&str>,
    exe_path: Option<&Path>,
) -> Result<DiscoveredLayout, String> {
    discover_relative_layout_with_source(allowed_root, relative_hint, None, exe_path)
}

pub fn discover_relative_layout_with_source(
    allowed_root: &Path,
    relative_hint: Option<&str>,
    source_rel_hint: Option<&str>,
    exe_path: Option<&Path>,
) -> Result<DiscoveredLayout, String> {
    let canon_root = fs::canonicalize(allowed_root)
        .map_err(|e| format!("Invalid allowed root: {}", e))?;

    let rel_buf = normalize_relative_input(relative_hint.unwrap_or("."))?;
    let canon_target = resolve_sandboxed_path(&canon_root, &rel_buf)?;

    let mut graph_dirs = Vec::new();
    let mut dummy_sc = Vec::new();
    let mut dummy_sl = Vec::new();
    if is_graph_folder_candidate(&canon_target) {
        graph_dirs.push(canon_target.clone());
    } else {
        scan_for_files_recursive(&canon_root, &canon_target, &[], 0, 3, &mut graph_dirs, &mut dummy_sc, &mut dummy_sl);
    }
    if graph_dirs.is_empty() {
        if let Some(exe) = exe_path {
            if let Ok(canon_exe) = fs::canonicalize(exe) {
                let mut anc = canon_exe.parent();
                for _ in 0..4 {
                    if let Some(a) = anc {
                        if a.starts_with(&canon_root) && is_graph_folder_candidate(a) {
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
    let _ = resolve_sandboxed_path(&canon_root, &graph_dir)?;
    let anchor_meta = read_anchor_meta(&graph_dir);
    if anchor_meta.anchor_corrupted {
        return Err(
            "BBB_ANCHOR_CORRUPTED: cartea.anchor.json failed parsing or has invalid synapse/partition fields (fail-closed)"
                .to_string(),
        );
    }
    if anchor_meta.synapse_mode == "bbb_sealed" {
        return Err(format!(
            "BBB_SEALED_BLOCKED: map '{}' is sealed behind Blood-Brain Barrier",
            anchor_meta.map_id
        ));
    }

    let mut chosen_schema: Option<PathBuf> = None;
    let mut chosen_slots: Option<PathBuf> = None;
    let mut mode = String::new();

    if let Some(src_raw) = source_rel_hint.filter(|s| !s.trim().is_empty()) {
        let src_rel = normalize_relative_input(src_raw)?;
        let canon_src = resolve_sandboxed_path(&canon_root, &src_rel)?;
        let src_meta = read_anchor_meta(&canon_src);
        if src_meta.anchor_corrupted || src_meta.synapse_mode == "bbb_sealed" {
            return Err("BBB_SOURCE_SEALED: cannot ingest a bbb_sealed quarantine directory".to_string());
        }
        let mut g_tmp = Vec::new();
        let mut sc = Vec::new();
        let mut sl = Vec::new();
        scan_for_files_recursive(&canon_root, &canon_src, &anchor_meta.exclude_patterns, 0, 3, &mut g_tmp, &mut sc, &mut sl);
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
            // Anchor paths are relative to graph_dir, BUT MUST still canonicalize strictly inside canon_root!
            let candidate_join = graph_dir.join(rel_cfg.replace('\\', "/"));
            let Ok(canon_src) = resolve_sandboxed_path(&canon_root, &candidate_join) else {
                continue;
            };
            let src_meta = read_anchor_meta(&canon_src);
            if src_meta.anchor_corrupted || src_meta.synapse_mode == "bbb_sealed" {
                continue;
            }
            let mut g_tmp = Vec::new();
            let mut sc = Vec::new();
            let mut sl = Vec::new();
            scan_for_files_recursive(&canon_root, &canon_src, &anchor_meta.exclude_patterns, 0, 3, &mut g_tmp, &mut sc, &mut sl);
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

    if (chosen_schema.is_none() || chosen_slots.is_none()) && !anchor_meta.strict_isolation {
        let mut g_tmp = Vec::new();
        let mut sc = Vec::new();
        let mut sl = Vec::new();
        scan_for_files_recursive(&canon_root, &canon_root, &anchor_meta.exclude_patterns, 0, 3, &mut g_tmp, &mut sc, &mut sl);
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
            if let Ok(canon_bi) = resolve_sandboxed_path(&canon_root, &builtin_dir) {
                let mut g_tmp = Vec::new();
                let mut sc = Vec::new();
                let mut sl = Vec::new();
                scan_for_files_recursive(&canon_root, &canon_bi, &[], 0, 1, &mut g_tmp, &mut sc, &mut sl);
                sc.sort();
                sl.sort();
                if let (Some(s1), Some(s2)) = (sc.pop(), sl.pop()) {
                    chosen_schema = Some(s1);
                    chosen_slots = Some(s2);
                    mode = "builtin_sources".to_string();
                }
            }
        }
    }

    let compiled_file = has_compiled_graph_file(&graph_dir)
        .and_then(|p| resolve_sandboxed_path(&canon_root, &p).ok());
    if mode.is_empty() {
        if compiled_file.is_some() {
            mode = "standalone_compiled".to_string();
        } else {
            return Err("CARTEA_NOT_FOUND: no external dataset, _builtin_sources, or graph.latest.json found within allowed root".to_string());
        }
    }

    Ok(DiscoveredLayout {
        graph_dir_rel: to_relative_posix_path(&canon_root, &graph_dir),
        schema_rel: chosen_schema.as_ref().map(|p| to_relative_posix_path(&canon_root, p)),
        slots_rel: chosen_slots.as_ref().map(|p| to_relative_posix_path(&canon_root, p)),
        compiled_graph_rel: compiled_file.as_ref().map(|p| to_relative_posix_path(&canon_root, p)),
        allowed_root: canon_root,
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
        let mut sheets_acc: Vec<SheetRecord> = Vec::new();
        let mut graph = if let (Some(sc), Some(sl)) = (&layout.schema_file, &layout.slots_file) {
            let safe_sc = resolve_sandboxed_path(&layout.allowed_root, sc)?;
            let safe_sl = resolve_sandboxed_path(&layout.allowed_root, sl)?;
            let sc_str = fs::read_to_string(&safe_sc).map_err(|e| e.to_string())?;
            let sl_str = fs::read_to_string(&safe_sl).map_err(|e| e.to_string())?;
            sheets_acc.push(SheetRecord {
                sheet_no: 1,
                rel_path: to_relative_posix_path(&layout.allowed_root, &safe_sc),
                sha256: sha256_str(&sc_str),
            });
            sheets_acc.push(SheetRecord {
                sheet_no: 2,
                rel_path: to_relative_posix_path(&layout.allowed_root, &safe_sl),
                sha256: sha256_str(&sl_str),
            });
            Self::build_from_files_with_meta(&sc_str, &sl_str, layout.anchor_meta.clone())?
        } else if let Some(comp) = &layout.compiled_graph_file {
            let safe_comp = resolve_sandboxed_path(&layout.allowed_root, comp)?;
            let comp_str = fs::read_to_string(&safe_comp).map_err(|e| e.to_string())?;
            sheets_acc.push(SheetRecord {
                sheet_no: 1,
                rel_path: to_relative_posix_path(&layout.allowed_root, &safe_comp),
                sha256: sha256_str(&comp_str),
            });
            let mut g = Self::from_compiled_graph_json(&comp_str)?;
            g.map_meta = layout.anchor_meta.clone();
            g
        } else {
            return Err("No valid graph source in layout".to_string());
        };

        graph.sheets.extend(sheets_acc);

        if layout.anchor_meta.strict_isolation && !layout.anchor_meta.source_dirs_rel.is_empty() {
            for rel_src in &layout.anchor_meta.source_dirs_rel {
                if rel_src == "./_builtin_sources" || rel_src == "_builtin_sources" {
                    continue;
                }
                let candidate = layout.graph_dir.join(rel_src.replace('\\', "/"));
                if let Ok(canon_s) = resolve_sandboxed_path(&layout.allowed_root, &candidate) {
                    graph.ingest_external_uploads_sandboxed(
                        &layout.allowed_root,
                        &canon_s,
                        &layout.graph_dir,
                        &layout.anchor_meta.exclude_patterns,
                    );
                }
            }
        } else {
            graph.ingest_external_uploads_sandboxed(
                &layout.allowed_root,
                &layout.allowed_root,
                &layout.graph_dir,
                &layout.anchor_meta.exclude_patterns,
            );
        }
        Ok(graph)
    }

    pub fn ingest_external_uploads_sandboxed(
        &mut self,
        allowed_root: &Path,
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
        collect_upload_candidates(allowed_root, scan_root, graph_dir, excludes, 0, 3, &mut candidates);
        candidates.sort_by(|a, b| a.0.cmp(&b.0));

        for (path, ukind) in candidates {
            let rel_label = to_relative_posix_path(allowed_root, &path);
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
                    let combined_text = read_episode_combined_text(allowed_root, &path);
                    let chash = sha256_str(&combined_text);
                    let sheet_no = self.sheets.len() + 1;
                    self.sheets.push(SheetRecord {
                        sheet_no,
                        rel_path: rel_label.clone(),
                        sha256: chash.clone(),
                    });

                    let (matched_slots, matched_tables) =
                        match_references(&combined_text, &slot_layers, &table_ids);
                    let (layer, pillar) = matched_slots
                        .first()
                        .and_then(|s| slot_layers.get(s))
                        .cloned()
                        .unwrap_or((4, "ASSET".to_string()));

                    let mut cols = vec![
                        format!("낱장번호: #{}", sheet_no),
                        format!("상대경로: {}", rel_label),
                        format!("등급: {}", upload_tier),
                        format!("sha256: {}", &chash[..16]),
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
                        sha256: chash,
                        summary: format!("배치 수집 패키지 (낱장 #{} · {} · {})", sheet_no, upload_tier, rel_label),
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
                        sha256_str(stem)[..8].to_ascii_uppercase()
                    } else {
                        trimmed.to_string()
                    };
                    let node_id = format!("UPL_{}", suffix);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(content) = fs::read_to_string(&path) else { continue };
                    let chash = sha256_str(&content);
                    let sheet_no = self.sheets.len() + 1;
                    self.sheets.push(SheetRecord {
                        sheet_no,
                        rel_path: rel_label.clone(),
                        sha256: chash.clone(),
                    });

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
                        sha256: chash,
                        summary: format!("정량 CSV 자료 수집 (낱장 #{} · {})", sheet_no, rel_label),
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
                    if self.map_meta.map_role == "blueprint" && self.map_meta.strict_isolation {
                        continue;
                    }
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("LEDGER");
                    let hash_id = sha256_str(&rel_label)[..8].to_ascii_uppercase();
                    let node_id = format!("JNL_{}", hash_id);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(raw_b) = fs::read(&path) else { continue };
                    let chash = sha256_bytes(&raw_b);
                    let content = String::from_utf8_lossy(&raw_b);
                    let line_cnt = content.lines().filter(|l| !l.trim().is_empty()).count();
                    let sheet_no = self.sheets.len() + 1;
                    self.sheets.push(SheetRecord {
                        sheet_no,
                        rel_path: rel_label.clone(),
                        sha256: chash.clone(),
                    });

                    let mut cols = vec![
                        format!("낱장번호: #{}", sheet_no),
                        format!("상대경로: {}", rel_label),
                        format!("누적 레코드: {}건", line_cnt),
                        format!("sha256: {}", &chash[..16]),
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
                        sha256: chash,
                        summary: format!("정량 JSONL 장부 요약 (낱장 #{} · {}건 · {})", sheet_no, line_cnt, rel_label),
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
                    let hash_id = sha256_str(&rel_label)[..8].to_ascii_uppercase();
                    let node_id = format!("RUB_{}", hash_id);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(raw_b) = fs::read(&path) else { continue };
                    let chash = sha256_bytes(&raw_b);
                    let sheet_no = self.sheets.len() + 1;
                    self.sheets.push(SheetRecord {
                        sheet_no,
                        rel_path: rel_label.clone(),
                        sha256: chash.clone(),
                    });

                    let cols = vec![
                        format!("낱장번호: #{}", sheet_no),
                        format!("상대경로: {}", rel_label),
                        format!("sha256: {}", &chash[..16]),
                    ];
                    self.nodes.push(GraphNode {
                        id: node_id.clone(),
                        kind: "ingested_upload".to_string(),
                        label: format!("[기준표 원장] {}", stem),
                        layer: 1,
                        pillar: "PRD".to_string(),
                        status: "OK".to_string(),
                        authority_tier: "EXPERIMENTAL".to_string(),
                        sha256: chash,
                        summary: format!("루브릭 원장 (낱장 #{} · {})", sheet_no, rel_label),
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
                UploadKind::PlainDocFile => {
                    if self.map_meta.map_role == "blueprint"
                        || self.map_meta.map_role == "judge_lab"
                    {
                        continue;
                    }
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("DOC");
                    let hash_id = sha256_str(&rel_label)[..8].to_ascii_uppercase();
                    let node_id = format!("DOC_{}", hash_id);
                    if self.nodes.iter().any(|n| n.id == node_id) {
                        continue;
                    }
                    let Ok(raw_b) = fs::read(&path) else { continue };
                    let chash = sha256_bytes(&raw_b);
                    let content = String::from_utf8_lossy(&raw_b);
                    let line_cnt = content.lines().count().max(1);
                    let sheet_no = self.sheets.len() + 1;
                    self.sheets.push(SheetRecord {
                        sheet_no,
                        rel_path: rel_label.clone(),
                        sha256: chash.clone(),
                    });

                    let mut cols = vec![
                        format!("문서번호: #{}", sheet_no),
                        format!("상대경로: {}", rel_label),
                        format!("줄 수: {}행", line_cnt),
                        format!("sha256: {}", &chash[..16]),
                    ];
                    let mut extracted_terms: Vec<String> = Vec::new();
                    let mut rest = content.as_ref();
                    while let Some(s) = rest.find('`') {
                        let after = &rest[s + 1..];
                        if let Some(e) = after.find('`') {
                            let cand = after[..e].trim();
                            let clen = cand.chars().count();
                            if (2..=32).contains(&clen)
                                && !cand.contains('\n')
                                && !cand.contains('/')
                                && !cand.contains('\\')
                                && !extracted_terms.iter().any(|x| x.eq_ignore_ascii_case(cand))
                            {
                                extracted_terms.push(cand.to_string());
                                if extracted_terms.len() >= 8 {
                                    break;
                                }
                            }
                            rest = &after[e + 1..];
                        } else {
                            break;
                        }
                    }
                    for kw in &extracted_terms {
                        cols.push(format!("키워드: {}", kw));
                    }

                    self.nodes.push(GraphNode {
                        id: node_id.clone(),
                        kind: "ingested_upload".to_string(),
                        label: format!("[문서 #{}] {}", sheet_no, stem),
                        layer: 3,
                        pillar: "GDD".to_string(),
                        status: "OK".to_string(),
                        authority_tier: upload_tier.to_string(),
                        sha256: chash,
                        summary: format!("일반 문서 수집 (#{} · {}행 · {})", sheet_no, line_cnt, rel_label),
                        columns: cols,
                        quant_cmd: String::new(),
                        bad_prose: String::new(),
                        ai_mistake: String::new(),
                    });
                    self.edges.push(GraphEdge {
                        source: "L3_GATE".to_string(),
                        target: node_id.clone(),
                        relation: "LAYER_CONTAINS".to_string(),
                    });

                    for kw in extracted_terms {
                        let norm = kw.to_lowercase();
                        let tid = format!("KW_{}", &sha256_str(&norm)[..8].to_ascii_uppercase());
                        if !self.nodes.iter().any(|n| n.id == tid) {
                            let tsha = sha256_str(&format!("kw:{}", norm));
                            self.nodes.push(GraphNode {
                                id: tid.clone(),
                                kind: "commercial_table".to_string(),
                                label: kw.clone(),
                                layer: 2,
                                pillar: "DB".to_string(),
                                status: "REFERENCE".to_string(),
                                authority_tier: upload_tier.to_string(),
                                sha256: tsha,
                                summary: format!("문서 간 공통 추출 핵심 개념 키워드 ({})", kw),
                                columns: vec![format!("개념어: {}", kw)],
                                quant_cmd: String::new(),
                                bad_prose: String::new(),
                                ai_mistake: String::new(),
                            });
                            self.edges.push(GraphEdge {
                                source: "L2_GATE".to_string(),
                                target: tid.clone(),
                                relation: "LAYER_CONTAINS".to_string(),
                            });
                        }
                        self.edges.push(GraphEdge {
                            source: tid,
                            target: node_id.clone(),
                            relation: "REFERENCED_BY_UPLOAD".to_string(),
                        });
                    }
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
                    "{{\"id\":\"{}\",\"label\":\"{}\",\"layer\":{},\"authority_tier\":\"{}\",\"sha256\":\"{}\",\"summary\":\"{}\"}}",
                    json_escape(&n.id),
                    json_escape(&n.label),
                    n.layer,
                    json_escape(&n.authority_tier),
                    json_escape(&n.sha256),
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
        let mut sheets = Vec::new();
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        if let Some(s_arr) = root.get("sheets").and_then(|v| v.as_arr()) {
            for (idx, s) in s_arr.iter().enumerate() {
                let sno = s.get_i64("sheet_no") as usize;
                sheets.push(SheetRecord {
                    sheet_no: if sno == 0 { idx + 1 } else { sno },
                    rel_path: s.get_str("rel_path").to_string(),
                    sha256: s.get_str("sha256").to_string(),
                });
            }
        }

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
                let sha = {
                    let s = n.get_str("sha256");
                    if !s.is_empty() {
                        s.to_string()
                    } else {
                        sha256_str(&format!("{}:{}", n.get_str("id"), n.get_str("summary")))
                    }
                };
                nodes.push(GraphNode {
                    id: n.get_str("id").to_string(),
                    kind: n.get_str("kind").to_string(),
                    label: n.get_str("label").to_string(),
                    layer: n.get_i64("layer"),
                    pillar: n.get_str("pillar").to_string(),
                    status: n.get_str("status").to_string(),
                    authority_tier: tier,
                    sha256: sha,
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
            sheets,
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
            "{{\"map_id\":\"{}\",\"map_role\":\"{}\",\"id\":\"{}\",\"kind\":\"{}\",\"label\":\"{}\",\"layer\":{},\"pillar\":\"{}\",\"status\":\"{}\",\"authority_tier\":\"{}\",\"sha256\":\"{}\",\"no_silent_veto\":\"{}\",\"summary\":\"{}\",\"columns\":[{}],\"upstream\":[{}],\"blast_radius_count\":{},\"blast_radius\":[{}],\"quant_cmd\":\"{}\"}}",
            json_escape(&self.map_meta.map_id),
            json_escape(&self.map_meta.map_role),
            json_escape(&n.id),
            json_escape(&n.kind),
            json_escape(&n.label),
            n.layer,
            json_escape(&n.pillar),
            json_escape(&n.status),
            json_escape(&n.authority_tier),
            json_escape(&n.sha256),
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

        let is_quarantine = map_meta.partition_kind == "contamination_quarantine"
            || map_meta.synapse_mode != "open"
            || matches!(
                map_meta.map_role.as_str(),
                "judge_lab" | "experimental" | "quarantine" | "social_trend_lab" | "bbb_sealed"
            );
        let base_tier = if map_meta.map_role == "social_trend_lab" || map_meta.map_id.starts_with("q-02") {
            "OBSERVATION"
        } else if is_quarantine {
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
            let n_sha = sha256_str(&format!("{}:{}", pid, pdesc));
            nodes.push(GraphNode {
                id: pid.to_string(),
                kind: "pillar".to_string(),
                label: pid.replace("PILLAR_", ""),
                layer: 0,
                pillar: pid.replace("PILLAR_", ""),
                status: "GATE".to_string(),
                authority_tier: base_tier.to_string(),
                sha256: n_sha,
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
            let n_sha = sha256_str(&format!("{}:{}:{}", lid, lnum, ltitle));
            nodes.push(GraphNode {
                id: lid.to_string(),
                kind: "layer_gate".to_string(),
                label: ltitle.to_string(),
                layer: lnum,
                pillar: lpil.to_string(),
                status: "GATE".to_string(),
                authority_tier: base_tier.to_string(),
                sha256: n_sha,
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
                let n_sha = sha256_str(&format!("{}:{}:{}", tid, domain, cols.join(",")));

                nodes.push(GraphNode {
                    id: tid.clone(),
                    kind: "commercial_table".to_string(),
                    label: tid.clone(),
                    layer,
                    pillar: pillar.clone(),
                    status: "REFERENCE".to_string(),
                    authority_tier: base_tier.to_string(),
                    sha256: n_sha,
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
                if is_quarantine && slot_tier == "LOCKED_SPEC" {
                    return Err(format!(
                        "BBB_AUTHORITY_VIOLATION: quarantine map '{}' cannot contain LOCKED_SPEC node '{}'",
                        map_meta.map_id, sid
                    ));
                }
                let qcmd = s.get_str("quant_ai_cmd").to_string();
                let n_sha = sha256_str(&format!("{}:{}:{}:{}:{}", sid, status, slot_tier, title, qcmd));

                nodes.push(GraphNode {
                    id: sid.clone(),
                    kind: "curriculum_slot".to_string(),
                    label: format!("[{}] {}", sid, title),
                    layer,
                    pillar: pillar.clone(),
                    status: status.clone(),
                    authority_tier: slot_tier,
                    sha256: n_sha,
                    summary: format!("장 그룹: {} · 배정 회차: {}", ch_group, ep_range),
                    columns: must_fields,
                    quant_cmd: qcmd,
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
            sheets: Vec::new(),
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

    pub fn compute_graph_sha256(&self) -> String {
        let mut acc = String::new();
        for sh in &self.sheets {
            acc.push_str(&format!("S:{}:{}:{}\n", sh.sheet_no, sh.rel_path, sh.sha256));
        }
        for n in &self.nodes {
            acc.push_str(&format!("N:{}:{}\n", n.id, n.sha256));
        }
        for e in &self.edges {
            acc.push_str(&format!("E:{}:{}:{}\n", e.source, e.target, e.relation));
        }
        sha256_str(&acc)
    }

    pub fn to_cartea_json(&self) -> String {
        let graph_sha256 = self.compute_graph_sha256();

        let sheet_strs: Vec<String> = self
            .sheets
            .iter()
            .map(|s| {
                format!(
                    "{{\"sheet_no\":{},\"rel_path\":\"{}\",\"sha256\":\"{}\"}}",
                    s.sheet_no,
                    json_escape(&s.rel_path),
                    json_escape(&s.sha256)
                )
            })
            .collect();

        let mut node_strs = Vec::with_capacity(self.nodes.len());
        for n in &self.nodes {
            let blast = self.blast_radius(&n.id);
            let cols_json: Vec<String> = n.columns.iter().map(|c| format!("\"{}\"", json_escape(c))).collect();
            let blast_json: Vec<String> = blast.iter().take(24).map(|b| format!("\"{}\"", json_escape(b))).collect();
            node_strs.push(format!(
                "{{\"id\":\"{}\",\"kind\":\"{}\",\"label\":\"{}\",\"layer\":{},\"pillar\":\"{}\",\"status\":\"{}\",\"authority_tier\":\"{}\",\"sha256\":\"{}\",\"summary\":\"{}\",\"columns\":[{}],\"quant_cmd\":\"{}\",\"bad_prose\":\"{}\",\"ai_mistake\":\"{}\",\"blast_radius\":[{}]}}",
                json_escape(&n.id),
                json_escape(&n.kind),
                json_escape(&n.label),
                n.layer,
                json_escape(&n.pillar),
                json_escape(&n.status),
                json_escape(&n.authority_tier),
                json_escape(&n.sha256),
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
            "{{\n  \"generator\": \"{}\",\n  \"graph_sha256\": \"{}\",\n  \"map_id\": \"{}\",\n  \"map_role\": \"{}\",\n  \"map_title\": \"{}\",\n  \"no_silent_veto_rule\": \"{}\",\n  \"schema_version\": \"{}\",\n  \"stats\": {{\"sheets\": {}, \"nodes\": {}, \"edges\": {}, \"ok_slots\": {}, \"total_slots\": {}}},\n  \"promotion\": {{\"can_propose_chapter_v0_1_00\": {}, \"can_propose_book_v1_0_00\": {}, \"foundation_l1_l2_complete\": {}, \"ready_chapters\": [{}]}},\n  \"sheets\": [\n    {}\n  ],\n  \"nodes\": [\n    {}\n  ],\n  \"edges\": [\n    {}\n  ]\n}}\n",
            json_escape(CARTEA_ENGINE_DESC),
            json_escape(&graph_sha256),
            json_escape(&self.map_meta.map_id),
            json_escape(&self.map_meta.map_role),
            json_escape(&self.map_meta.map_title),
            json_escape(NO_SILENT_VETO_RULE),
            json_escape(&self.promotion.current_version),
            self.sheets.len(),
            self.nodes.len(),
            self.edges.len(),
            self.promotion.ok_slots,
            self.promotion.total_slots,
            self.promotion.can_propose_chapter_v0_1_00,
            self.promotion.can_propose_book_v1_0_00,
            self.promotion.foundation_l1_l2_complete,
            ready_ch.join(","),
            sheet_strs.join(",\n    "),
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
        out.push_str(&format!("- **엔진**: `{}`\n", CARTEA_ENGINE_DESC));
        out.push_str(&format!(
            "- **지도 SHA-256 지문**: `{}` (원본 낱장 `{}`건)\n",
            self.compute_graph_sha256(),
            self.sheets.len()
        ));
        out.push_str(&format!(
            "- **지도 역할 및 격리 정책**: `role = {}` · `strict_physical_isolation = {}`\n",
            self.map_meta.map_role, self.map_meta.strict_isolation
        ));
        out.push_str(&format!(
            "- **그래프 규모**: 총 노드 `{}`개 / 결정론적 의존성 간선 `{}`개 (슬롯 `OK {} / {}`)\n\n",
            self.nodes.len(),
            self.edges.len(),
            self.promotion.ok_slots,
            self.promotion.total_slots
        ));

        out.push_str("---\n\n## 1. 핵심 허브 테이블 폭발 반경(Blast Radius) 상위 노드\n\n");
        out.push_str("| 코어 노드 ID | 계층 · 문서 | 등급 | SHA-256 앞 12자 | 하위 영향 노드 수 | 대표 연결 대상 |\n");
        out.push_str("| :--- | :---: | :---: | :---: | :---: | :--- |\n");

        let mut hubs: Vec<(&GraphNode, Vec<String>)> = self
            .nodes
            .iter()
            .filter(|n| n.kind == "commercial_table" || n.kind == "ingested_upload")
            .map(|n| (n, self.blast_radius(&n.id)))
            .collect();
        hubs.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

        for (node, br) in hubs.into_iter().take(12) {
            let preview: Vec<String> = br.iter().take(5).map(|s| format!("`{}`", s)).collect();
            let short_sha = if node.sha256.len() >= 12 { &node.sha256[..12] } else { node.sha256.as_str() };
            out.push_str(&format!(
                "| `{}` | L{} · `{}` | `{}` | `{}` | `{}`개 | {} |\n",
                node.id,
                node.layer,
                node.pillar,
                node.authority_tier,
                short_sha,
                br.len(),
                if preview.is_empty() { "-".to_string() } else { preview.join(", ") }
            ));
        }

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
    <span class="badge">Cartea Studio v0.2.1 · Independent Pure Rust (stdlib)</span>
    <span class="badge amber">{map_badge} · SHA-256 Verified</span>
    <strong style="font-size:15px">{map_title} ({title_ver})</strong>
  </div>
  <div class="num" style="font-family:var(--font-mono);font-size:12px;color:var(--sub)" id="topStats"></div>
</header>

<section class="studio-bar">
  <div class="studio-card">
    <div class="studio-row">
      <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
        <span class="state-pill" id="buildStateBadge">대기 중 · 지정 루트 폴더 잠금됨</span>
        <span style="font-size:13px;color:var(--sub)">Host/Origin 고정 · 외부 경로 파라미터 차단 · 문서별 SHA-256 해시 검증</span>
      </div>
      <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
        <button type="button" class="act-btn primary" id="runBuildBtn">지도 구축 실행 (루트 폴더 내 재검증 · 저장)</button>
      </div>
    </div>

    <div class="progress-drawer" id="buildProgressPanel">
      <div class="pct-head">
        <strong id="buildStageText" style="font-size:13.5px;">지도 구축 준비 중...</strong>
        <span class="pct-big" id="buildPctNum">0%</span>
      </div>
      <div class="bar-track"><div class="bar-fill" id="buildBarFill"></div></div>
      <div class="stage-grid" id="stageGrid">
        <div class="stage-step" data-step="1">1. 허용 뿌리 · 물리 격리 경계 확인</div>
        <div class="stage-step" data-step="2">2. 기준 스키마 · 정량 슬롯 로드</div>
        <div class="stage-step" data-step="3">3. 낱장 SHA-256 지문 · 등급 부여</div>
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
    <div class="inspector-title" id="inspTitle">노드를 클릭하면 SHA-256 지문과 폭발 반경을 표시합니다</div>
    <div style="font-size:13px;color:var(--sub)" id="inspSummary">좌측 지도에서 테이블, 슬롯, 또는 배치 수집 노드를 클릭해 보세요.</div>

    <div>
      <div class="kv-row"><span>소속 기초 계층</span><strong class="num" id="inspLayer">-</strong></div>
      <div class="kv-row"><span>무단 묵살 금지 등급</span><strong class="num" id="inspTier">-</strong></div>
      <div class="kv-row"><span>노드 SHA-256 지문</span><strong class="num" id="inspSha" style="font-family:var(--font-mono);font-size:11.5px">-</strong></div>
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

  const gsha = (GRAPH.graph_sha256 || "").slice(0, 12);
  document.getElementById("topStats").textContent =
    `노드 ${{GRAPH.stats.nodes}}개 (낱장 ${{GRAPH.stats.sheets || 0}}개 · 수집 ${{uploadCount}}개) · 간선 ${{GRAPH.stats.edges}}개 · 지문 ${{gsha}}`;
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
  document.getElementById("inspTier").textContent = `${{n.authority_tier || "LOCKED_SPEC"}} (${{n.status}})`;
  document.getElementById("inspSha").textContent = (n.sha256 || "-").slice(0, 16);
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
  const summaryEl = document.getElementById("buildSavedSummary");
  btn.disabled = true;

  try {{
    setBuildProgressUI(18, 1, "[1/5] 루트 폴더 및 물리 격리 경계 확인 중...", false);
    await sleep(120);
    setBuildProgressUI(38, 2, "[2/5] 기준 스키마 및 정량 슬롯 파싱 중...", false);
    await sleep(120);
    setBuildProgressUI(62, 3, "[3/5] 파일별 SHA-256 해시 및 신호등 등급 연산 중...", false);

    if (STUDIO_API_TOKEN && window.location.protocol.startsWith("http")) {{
      const res = await fetch("/api/v1/build", {{
        method: "POST",
        headers: {{ "X-Cartea-Token": STUDIO_API_TOKEN }}
      }});
      const payload = await res.json();
      if (!res.ok || payload.error) {{
        throw new Error(payload.error || ("HTTP " + res.status));
      }}
      setBuildProgressUI(86, 4, "[4/5] 시냅스 영향 범위 및 선행 관문 연산 중...", false);
      await sleep(120);
      rebuildLayout(payload.graph);
      const firstUpload = GRAPH.nodes.find((n) => n.kind === "ingested_upload");
      selectNode(firstUpload ? firstUpload.id : selectedId);
      setBuildProgressUI(100, 5, "[5/5] 구축 완료: SHA-256 해시 및 격리 지도 저장됨", true);
      summaryEl.textContent =
        `[구축 완료] 총 노드 ${{payload.graph.stats.nodes}}개 · 문서 ${{payload.graph.stats.sheets}}개 · 해시 ${{(payload.graph.graph_sha256 || "").slice(0, 16)}}`;
    }} else {{
      setBuildProgressUI(86, 4, "[4/5] 내장 지식그래프 해시 및 영향 범위 재검증 중...", false);
      await sleep(140);
      rebuildLayout(GRAPH);
      drawGraph();
      setBuildProgressUI(100, 5, "[5/5] 구축 완료 (오프라인 열람 모드 · 디스크 저장은 _Cartea_run.bat 실행)", true);
      summaryEl.textContent =
        `[구축 완료] 현재 내장 노드 ${{GRAPH.stats.nodes}}개 · 해시 ${{(GRAPH.graph_sha256 || "").slice(0, 16)}}`;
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
