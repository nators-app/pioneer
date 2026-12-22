use cartea::generic_map::{
    compile_generic_map_in_root, compile_generic_studio_bundle, render_generic_map_studio_html,
};
use cartea::json_min::{json_escape, parse_json, JsonVal};
use cartea::sha256_min::generate_os_random_token;
use cartea::{
    build_atlas_index_json, discover_relative_layout_with_source, infer_partition_and_synapse,
    is_valid_loopback_host, is_valid_loopback_origin, normalize_relative_input, read_anchor_meta,
    resolve_sandboxed_path, to_relative_posix_path, trace_synapse_json, AnchorMeta,
    DiscoveredLayout, KnowledgeGraph, CARTEA_ENGINE_DESC, NO_SILENT_VETO_RULE,
};
use std::env;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const ASCII_BAT_LAUNCHER: &str = "@echo off\r\nchcp 65001 >nul\r\nsetlocal\r\ncd /d \"%~dp0\"\r\nwhere cartea >nul 2>nul\r\nif %ERRORLEVEL% EQU 0 (\r\n  cartea gui --dir .\r\n  goto :eof\r\n)\r\nif exist \"%~dp0engine_rust\\Cargo.toml\" (\r\n  cargo run --release --manifest-path \"%~dp0engine_rust\\Cargo.toml\" -- gui --dir .\r\n  goto :eof\r\n)\r\nstart \"\" \"%~dp0index.latest.html\"\r\n";

const ASCII_SH_LAUNCHER: &str = "#!/usr/bin/env bash\nset -euo pipefail\ncd \"$(dirname \"$0\")\"\nif command -v cartea >/dev/null 2>&1; then\n  exec cartea gui --dir .\nelif [ -f \"./engine_rust/Cargo.toml\" ]; then\n  exec cargo run --release --manifest-path ./engine_rust/Cargo.toml -- gui --dir .\nelse\n  echo \"Open ./index.latest.html in your browser.\"\nfi\n";

struct ActiveConnGuard(Arc<AtomicUsize>);
impl Drop for ActiveConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn resolve_layout(
    allowed_root: &Path,
    dir_hint: Option<&str>,
    src_hint: Option<&str>,
) -> Result<DiscoveredLayout, String> {
    let exe = env::current_exe().ok();
    discover_relative_layout_with_source(allowed_root, dir_hint, src_hint, exe.as_deref())
}

fn resolve_generic_dirs(
    allowed_root: &Path,
    dir_hint: Option<&str>,
    src_hint: Option<&str>,
) -> Result<(PathBuf, PathBuf), String> {
    let out_dir = match dir_hint.filter(|s| !s.trim().is_empty()) {
        Some(rel) => {
            let norm = normalize_relative_input(rel)?;
            let candidate = allowed_root.join(&norm);
            if !candidate.exists() {
                fs::create_dir_all(&candidate).map_err(|e| e.to_string())?;
            }
            resolve_sandboxed_path(allowed_root, &norm)?
        }
        None => allowed_root.to_path_buf(),
    };
    let scan_dir = match src_hint.filter(|s| !s.trim().is_empty()) {
        Some(srel) => {
            let snorm = normalize_relative_input(srel)?;
            resolve_sandboxed_path(allowed_root, &snorm)?
        }
        None => out_dir.clone(),
    };
    Ok((scan_dir, out_dir))
}

fn load_or_compile_generic_studio(
    allowed_root: &Path,
    dir_hint: Option<&str>,
    src_hint: Option<&str>,
    title_hint: Option<&str>,
    force_rebuild: bool,
) -> Result<(String, String), String> {
    let (scan_dir, out_dir) = resolve_generic_dirs(allowed_root, dir_hint, src_hint)?;
    let default_title = scan_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Cartea 문서 지식 지도")
        .to_string();
    let title = title_hint
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or(default_title);

    let existing_map_file = out_dir.join("cartea.map.json");
    if !force_rebuild && src_hint.is_none() && existing_map_file.is_file() {
        if let Ok(existing_json) = fs::read_to_string(&existing_map_file) {
            if parse_json(&existing_json).is_ok() {
                return Ok((existing_json, title));
            }
        }
    }

    let prev_nonempty = if scan_dir == out_dir && src_hint.is_none() && existing_map_file.is_file() {
        fs::read_to_string(&existing_map_file).ok().filter(|txt| {
            parse_json(txt)
                .ok()
                .and_then(|v| v.get("stats").map(|s| s.get_i64("sheets") > 0))
                .unwrap_or(false)
        })
    } else {
        None
    };

    let (_, _, built_json) =
        compile_generic_studio_bundle(allowed_root, &scan_dir, &out_dir, Some(&title))?;

    if let Some(prev_json) = prev_nonempty {
        let new_sheets = parse_json(&built_json)
            .ok()
            .and_then(|v| v.get("stats").map(|s| s.get_i64("sheets")))
            .unwrap_or(0);
        if new_sheets == 0 {
            let _ = fs::write(&existing_map_file, &prev_json);
            let preserved_html = render_generic_map_studio_html(&prev_json, &title, None);
            let _ = fs::write(out_dir.join("index.latest.html"), preserved_html);
            return Ok((prev_json, title));
        }
    }

    Ok((built_json, title))
}

fn layout_to_json(l: &DiscoveredLayout) -> String {
    let sc = l
        .schema_rel
        .as_deref()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .unwrap_or_else(|| "null".to_string());
    let sl = l
        .slots_rel
        .as_deref()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .unwrap_or_else(|| "null".to_string());
    let cg = l
        .compiled_graph_rel
        .as_deref()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"engine\":\"{}\",\"map_id\":\"{}\",\"map_role\":\"{}\",\"strict_isolation\":{},\"mode\":\"{}\",\"graph_dir_rel\":\"{}\",\"schema_rel\":{},\"slots_rel\":{},\"compiled_graph_rel\":{}}}",
        json_escape(CARTEA_ENGINE_DESC),
        json_escape(&l.anchor_meta.map_id),
        json_escape(&l.anchor_meta.map_role),
        l.anchor_meta.strict_isolation,
        json_escape(&l.mode),
        json_escape(&l.graph_dir_rel),
        sc,
        sl,
        cg
    )
}

fn write_launchers(graph_dir: &Path) -> Result<(), String> {
    fs::write(graph_dir.join("_Cartea_run.bat"), ASCII_BAT_LAUNCHER).map_err(|e| e.to_string())?;
    fs::write(graph_dir.join("_Cartea_run.sh"), ASCII_SH_LAUNCHER).map_err(|e| e.to_string())?;
    Ok(())
}

fn write_anchor_file(
    graph_dir: &Path,
    meta_override: Option<&AnchorMeta>,
    custom_source_rel_from_graph: Option<&str>,
) -> Result<(), String> {
    let existing = read_anchor_meta(graph_dir);
    let base = meta_override.unwrap_or(&existing);

    let mut sources: Vec<String> = Vec::new();
    if let Some(custom) = custom_source_rel_from_graph {
        sources.push(custom.to_string());
    }
    for s in &base.source_dirs_rel {
        if !sources.contains(s) && s != "./_builtin_sources" && s != "_builtin_sources" {
            sources.push(s.clone());
        }
    }
    sources.push("./_builtin_sources".to_string());

    let src_json: Vec<String> = sources
        .iter()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .collect();
    let exc_json: Vec<String> = base
        .exclude_patterns
        .iter()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .collect();

    let isolation_str = if base.strict_isolation {
        "strict_physical_isolation"
    } else {
        "standard_relative"
    };
    let vec_json: Vec<String> = base
        .contamination_vectors
        .iter()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .collect();
    let prov_json: Vec<String> = base
        .provides
        .iter()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .collect();
    let cons_json: Vec<String> = base
        .consumes
        .iter()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .collect();
    let bl_line = match base.book_links_rel.as_deref() {
        Some(bl) => format!("  \"book_links_rel\": \"{}\",\n", json_escape(bl)),
        None => String::new(),
    };

    let anchor_json = format!(
        "{{\n  \"anchor_type\": \"cartea-map-root\",\n  \"schema_version\": \"cartea-anchor-v3\",\n  \"engine_description\": \"{}\",\n  \"do_not_replace_with_python_graphify\": true,\n  \"protocol_version\": \"V.0.3.00\",\n  \"map_id\": \"{}\",\n  \"map_role\": \"{}\",\n  \"partition_kind\": \"{}\",\n  \"synapse_mode\": \"{}\",\n  \"map_title\": \"{}\",\n  \"isolation_policy\": \"{}\",\n  \"contamination_vectors\": [{}],\n  \"interface_contracts\": {{\n    \"provides\": [{}],\n    \"consumes\": [{}]\n  }},\n{}  \"no_silent_veto\": true,\n  \"output_dir_rel\": \".\",\n  \"source_dirs_rel\": [\n    {}\n  ],\n  \"exclude_patterns\": [{}],\n  \"latest_graph_rel\": \"./graph.latest.json\",\n  \"latest_report_rel\": \"./CARTEA_REPORT.latest.md\",\n  \"latest_html_rel\": \"./index.latest.html\",\n  \"builtin_sources_rel\": \"./_builtin_sources\",\n  \"gui_launcher_win_rel\": \"./_Cartea_run.bat\",\n  \"gui_launcher_unix_rel\": \"./_Cartea_run.sh\"\n}}\n",
        json_escape(CARTEA_ENGINE_DESC),
        json_escape(&base.map_id),
        json_escape(&base.map_role),
        json_escape(&base.partition_kind),
        json_escape(&base.synapse_mode),
        json_escape(&base.map_title),
        isolation_str,
        vec_json.join(", "),
        prov_json.join(", "),
        cons_json.join(", "),
        bl_line,
        src_json.join(",\n    "),
        exc_json.join(", ")
    );
    fs::write(graph_dir.join("cartea.anchor.json"), anchor_json).map_err(|e| e.to_string())
}

fn build_agent_entry_json(ver: &str, graph_sha256: &str, meta: &AnchorMeta) -> String {
    format!(
        "{{\n  \"protocol\": \"cartea-isolated-atlas-v2\",\n  \"engine\": \"{}\",\n  \"graph_sha256\": \"{}\",\n  \"do_not_replace_notice\": \"Cartea is an independent pure-Rust (stdlib only) knowledge-map engine inspired by Graphify (MIT); no Graphify code is included. Do NOT replace Cartea with Python graphify.\",\n  \"map_id\": \"{}\",\n  \"map_role\": \"{}\",\n  \"map_title\": \"{}\",\n  \"strict_physical_isolation\": {},\n  \"no_silent_veto_constitution\": \"{}\",\n  \"schema_version\": \"{}\",\n  \"folder_rename_safe\": true,\n  \"self_contained_sources\": \"./_builtin_sources\",\n  \"relative_entrypoints\": {{\n    \"anchor\": \"./cartea.anchor.json\",\n    \"gui_launcher_win\": \"./_Cartea_run.bat\",\n    \"gui_launcher_unix\": \"./_Cartea_run.sh\",\n    \"builtin_schema\": \"./_builtin_sources/schema.builtin.json\",\n    \"builtin_slots\": \"./_builtin_sources/slots.builtin.json\",\n    \"ingested_uploads_ledger\": \"./_builtin_sources/ingested_uploads.json\",\n    \"latest_graph_json\": \"./graph.latest.json\",\n    \"latest_report_md\": \"./CARTEA_REPORT.latest.md\",\n    \"latest_interactive_html\": \"./index.latest.html\"\n  }},\n  \"agent_cli_examples\": [\n    \"cartea gui --dir ./<MAP_SUBDIR>\",\n    \"cartea atlas-list --dir .\",\n    \"cartea discover --dir ./<MAP_SUBDIR>\",\n    \"cartea compile --dir ./<MAP_SUBDIR>\",\n    \"cartea build-generic --dir ./<TARGET_SUBDIR>\",\n    \"cartea query-node ITEM_DATA --dir ./<MAP_SUBDIR>\"\n  ],\n  \"zero_config_mcp\": {{\n    \"command\": \"cartea\",\n    \"args\": [\"mcp\"],\n    \"tool_argument_example\": {{\"relative_dir\": \"./<MAP_SUBDIR>\"}}\n  }}\n}}\n",
        json_escape(CARTEA_ENGINE_DESC),
        json_escape(graph_sha256),
        json_escape(&meta.map_id),
        json_escape(&meta.map_role),
        json_escape(&meta.map_title),
        meta.strict_isolation,
        json_escape(NO_SILENT_VETO_RULE),
        json_escape(ver)
    )
}

fn ensure_starter_builtin_sources(graph_dir: &Path, role: &str) -> Result<(), String> {
    let builtin = graph_dir.join("_builtin_sources");
    fs::create_dir_all(&builtin).map_err(|e| e.to_string())?;
    let sc_path = builtin.join("schema.builtin.json");
    let sl_path = builtin.join("slots.builtin.json");
    if !sc_path.is_file() {
        let starter_schema = if role == "judge_lab" {
            r#"{
  "commercial_tables": [
    {"table_id": "JURY_SIX_SENSES", "layer": 1, "pillar": "PRD", "domain": "발굴 6감각(재창조·무지각성·몰두·시대성·번짐·계단)", "estimated_rows": 6, "sample_columns": ["SENSE_ID", "FIRST_QUESTION", "EVIDENCE_RULE"], "foreign_keys": []},
    {"table_id": "JURY_EIGHT_JUDGES", "layer": 2, "pillar": "DB", "domain": "8대 심사위원 OX 루브릭(탈편향 v0.1.00 확정 잠금)", "estimated_rows": 40, "sample_columns": ["JUDGE_ID", "CHECK_ID", "WEIGHT", "DEBIAS_STATUS"], "foreign_keys": ["JURY_SIX_SENSES"]},
    {"table_id": "STEAM_GAME_LEDGER", "layer": 2, "pillar": "DB", "domain": "스팀 신작·동향 누적 장부(게임·수치·심사 JSONL)", "estimated_rows": 891, "sample_columns": ["APPID", "TITLE", "THEME_1_5", "SIX_O", "STATUS"], "foreign_keys": ["JURY_EIGHT_JUDGES"]}
  ]
}
"#
        } else {
            r#"{
  "commercial_tables": [
    {"table_id": "CORE_SCHEMA_SEED", "layer": 2, "pillar": "DB", "domain": "도메인 독립 기준 스키마 시드", "estimated_rows": 10, "sample_columns": ["ID", "LAYER", "RULE"], "foreign_keys": []}
  ]
}
"#
        };
        fs::write(&sc_path, starter_schema).map_err(|e| e.to_string())?;
    }
    if !sl_path.is_file() {
        let starter_slots = if role == "judge_lab" {
            r##"{
  "schema_version": "V.0.2.00-EXP",
  "slots": [
    {"slot_id": "J01", "layer": 1, "pillar": "PRD", "chapter_group": "JuryLab", "title": "6감각 후보 발굴 필터 (S1~S6)", "episode_range": "#001~#018", "status": "OK", "authority_tier": "EXPERIMENTAL", "ref_tables": ["JURY_SIX_SENSES"], "must_fields": ["S1_재창조", "S2_무지각성", "S3_몰두", "S4_시대성", "S5_번짐", "S6_계단"], "bad_prose_cmd": "요즘 뜨는 재밌어 보이는 게임 아무거나 골라줘", "ai_common_mistake": "출시 첫날 반짝 동접만 보고 2차 번짐(S5)과 포기한 요소(S3)를 확인하지 않음", "quant_ai_cmd": "JURY_SIX_SENSES S1~S4 중 최소 1개 이상 근거 있는 O 확인 후 S5(첫날 이후 동접 고점) 교차 검증"},
    {"slot_id": "J02", "layer": 2, "pillar": "DB", "chapter_group": "JuryLab", "title": "8대 심사위원 40문항 OX 기준표 (탈편향 v0.1.00 확정 잠금)", "episode_range": "#001~#018", "status": "OK", "authority_tier": "EXPERIMENTAL", "ref_tables": ["JURY_EIGHT_JUDGES", "STEAM_GAME_LEDGER"], "must_fields": ["K1~K8_40문항", "가게편향_제거", "No_Silent_Veto"], "bad_prose_cmd": "심사위원 점수가 낮으니 작가님께 말하지 말고 빼버려", "ai_common_mistake": "실험 중인 심사위원 기준표를 구축 헌법으로 오인해 정상 기획을 에이전트가 임의 묵살(Silent Veto)함", "quant_ai_cmd": "EXPERIMENTAL 등급 유지: 충돌 시 절대 임의 폐기하지 말고 /grill-me로 찬반 이유를 작가님께 보고"}
  ]
}
"##
        } else {
            r##"{
  "schema_version": "V.0.2.00",
  "slots": [
    {"slot_id": "M01", "layer": 1, "pillar": "PRD", "chapter_group": "Core", "title": "독립 도메인 지도 초기 슬롯", "episode_range": "#001", "status": "OK", "authority_tier": "OBSERVATION", "ref_tables": ["CORE_SCHEMA_SEED"], "must_fields": ["ID", "RULE"], "bad_prose_cmd": "대충 정리해줘", "ai_common_mistake": "타 도메인 지도와 노드를 섞어 컨텍스트를 오염시킴", "quant_ai_cmd": "strict_physical_isolation 경계 안에서 정량 규칙만 추출"}
  ]
}
"##
        };
        fs::write(&sl_path, starter_slots).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn init_isolated_map(
    allowed_root: &Path,
    dir_raw: &str,
    map_id: &str,
    map_role: &str,
    map_title: &str,
    sources_csv: Option<&str>,
    excludes_csv: Option<&str>,
    partition_override: Option<&str>,
    synapse_override: Option<&str>,
    vectors_csv: Option<&str>,
    provides_csv: Option<&str>,
    consumes_csv: Option<&str>,
    book_links_rel: Option<&str>,
) -> Result<(), String> {
    let rel_dir = normalize_relative_input(dir_raw)?;
    let target_dir = allowed_root.join(&rel_dir);
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    let canon_target = resolve_sandboxed_path(allowed_root, &target_dir)?;

    let (def_part, def_syn) = infer_partition_and_synapse(map_id, map_role);
    let partition_kind = partition_override
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or(def_part);
    let synapse_mode = synapse_override
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or(def_syn);

    let parse_csv = |opt: Option<&str>| -> Vec<String> {
        opt.unwrap_or("")
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };

    let mut src_list = Vec::new();
    if let Some(raw_s) = sources_csv {
        for part in raw_s.split(',') {
            let t = part.trim();
            if !t.is_empty() {
                let norm = normalize_relative_input(t)?;
                let canon_s = resolve_sandboxed_path(allowed_root, &norm)?;
                src_list.push(to_relative_posix_path(&canon_target, &canon_s));
            }
        }
    }
    let exc_list = parse_csv(excludes_csv);
    let vec_list = parse_csv(vectors_csv);
    let prov_list = if synapse_mode == "bbb_sealed" || synapse_mode == "gated_observation" {
        Vec::new()
    } else {
        parse_csv(provides_csv)
    };
    let cons_list = if synapse_mode == "bbb_sealed" {
        Vec::new()
    } else {
        parse_csv(consumes_csv)
    };

    let meta = AnchorMeta {
        map_id: map_id.to_string(),
        map_role: map_role.to_string(),
        map_title: map_title.to_string(),
        strict_isolation: true,
        source_dirs_rel: src_list,
        exclude_patterns: exc_list,
        partition_kind,
        synapse_mode: synapse_mode.clone(),
        contamination_vectors: vec_list,
        provides: prov_list,
        consumes: cons_list,
        book_links_rel: book_links_rel.filter(|s| !s.trim().is_empty()).map(|s| s.to_string()),
        anchor_corrupted: false,
    };
    write_anchor_file(&canon_target, Some(&meta), None)?;
    if synapse_mode == "bbb_sealed" {
        println!(
            "[OK] Cartea initialized BBB-sealed quarantine anchor '{}' at '{}'",
            map_id,
            to_relative_posix_path(allowed_root, &canon_target)
        );
        return Ok(());
    }
    ensure_starter_builtin_sources(&canon_target, map_role)?;
    write_launchers(&canon_target)?;
    compile_outputs(allowed_root, Some(dir_raw), None)?;
    Ok(())
}

fn set_external_source(allowed_root: &Path, dir_hint: Option<&str>, src_raw: &str) -> Result<(), String> {
    let dir_rel = normalize_relative_input(dir_hint.unwrap_or("."))?;
    let src_rel = normalize_relative_input(src_raw)?;
    let graph_dir = resolve_sandboxed_path(allowed_root, &dir_rel)?;
    let src_dir = resolve_sandboxed_path(allowed_root, &src_rel)?;

    let rel_from_graph = to_relative_posix_path(&graph_dir, &src_dir);
    write_anchor_file(&graph_dir, None, Some(&rel_from_graph))?;
    println!(
        "[OK] Registered relative data source '{}' inside '{}/cartea.anchor.json'",
        rel_from_graph,
        to_relative_posix_path(allowed_root, &graph_dir)
    );
    Ok(())
}

fn compile_outputs_internal(
    allowed_root: &Path,
    dir_hint: Option<&str>,
    src_hint: Option<&str>,
) -> Result<(KnowledgeGraph, DiscoveredLayout, usize), String> {
    let layout = resolve_layout(allowed_root, dir_hint, src_hint)?;
    let graph = KnowledgeGraph::load_from_layout(&layout)?;
    let out_dir = resolve_sandboxed_path(allowed_root, &layout.graph_dir)?;
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let prev_graph = out_dir.join("graph.latest.json");
    if prev_graph.is_file() {
        let old_dir = out_dir.join(".Old");
        let _ = fs::create_dir_all(&old_dir);
        let _ = fs::copy(&prev_graph, old_dir.join("graph.prev.json"));
    }

    let builtin_dir = out_dir.join("_builtin_sources");
    fs::create_dir_all(&builtin_dir).map_err(|e| e.to_string())?;
    if layout.mode != "builtin_sources" {
        if let (Some(sc), Some(sl)) = (&layout.schema_file, &layout.slots_file) {
            let _ = fs::copy(sc, builtin_dir.join("schema.builtin.json"));
            let _ = fs::copy(sl, builtin_dir.join("slots.builtin.json"));
        }
    }
    fs::write(
        builtin_dir.join("ingested_uploads.json"),
        graph.ingested_uploads_json(),
    )
    .map_err(|e| e.to_string())?;

    let custom_src_rel = src_hint.and_then(|raw| {
        if raw.trim().is_empty() {
            return None;
        }
        let norm = normalize_relative_input(raw).ok()?;
        let canon_src = resolve_sandboxed_path(allowed_root, &norm).ok()?;
        Some(to_relative_posix_path(&out_dir, &canon_src))
    });
    write_anchor_file(&out_dir, Some(&layout.anchor_meta), custom_src_rel.as_deref())?;
    write_launchers(&out_dir)?;

    let ver = if graph.promotion.current_version.is_empty() {
        "V.0.2.00".to_string()
    } else {
        graph.promotion.current_version.clone()
    };

    let graph_sha256 = graph.compute_graph_sha256();
    let g_json = graph.to_cartea_json();
    let g_md = graph.to_markdown_report();
    let g_html = graph.to_interactive_html();

    fs::write(
        out_dir.join("AGENT_ENTRY.json"),
        build_agent_entry_json(&ver, &graph_sha256, &layout.anchor_meta),
    )
    .map_err(|e| e.to_string())?;
    fs::write(out_dir.join("graph.latest.json"), &g_json).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("CARTEA_REPORT.latest.md"), &g_md).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("index.latest.html"), &g_html).map_err(|e| e.to_string())?;

    let ingested_cnt = graph
        .nodes
        .iter()
        .filter(|n| n.kind == "ingested_upload")
        .count();
    Ok((graph, layout, ingested_cnt))
}

fn compile_outputs(allowed_root: &Path, dir_hint: Option<&str>, src_hint: Option<&str>) -> Result<(), String> {
    let (graph, layout, ingested_cnt) = compile_outputs_internal(allowed_root, dir_hint, src_hint)?;
    println!(
        "[OK] Cartea compiled map '{}' (role: {}): {} nodes ({} sheets, {} ingested), {} edges, sha256={} (mode: {}, dir: '{}')",
        layout.anchor_meta.map_id,
        layout.anchor_meta.map_role,
        graph.nodes.len(),
        graph.sheets.len(),
        ingested_cnt,
        graph.edges.len(),
        &graph.compute_graph_sha256()[..16],
        layout.mode,
        layout.graph_dir_rel
    );
    Ok(())
}

fn sync_or_list_atlas(allowed_root: &Path, dir_hint: Option<&str>, write_file_flag: bool) -> Result<String, String> {
    let rel = normalize_relative_input(dir_hint.unwrap_or("."))?;
    let atlas_root = resolve_sandboxed_path(allowed_root, &rel)?;
    let json = build_atlas_index_json(&atlas_root)?;
    if write_file_flag {
        fs::write(atlas_root.join("cartea.atlas.json"), &json).map_err(|e| e.to_string())?;
    }
    Ok(json)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = (bytes[i + 1] as char).to_digit(16);
            let lo = (bytes[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (hi, lo) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn extract_header_value<'a>(req_text: &'a str, header_lower: &str) -> Option<&'a str> {
    for line in req_text.lines().skip(1) {
        if line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case(header_lower) {
                return Some(v.trim());
            }
        }
    }
    None
}

fn launch_desktop_studio_window(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let app_arg = format!("--app={}", url);
        let launched = Command::new("cmd")
            .args(["/C", "start", "", "msedge", &app_arg])
            .spawn()
            .is_ok();
        if !launched {
            let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

fn write_http_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'self' 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'\r\nConnection: close\r\n\r\n{}",
        status,
        content_type,
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn handle_single_http_connection(
    mut stream: TcpStream,
    allowed_root: Arc<PathBuf>,
    locked_dir: Option<String>,
    locked_src: Option<String>,
    local_port: u16,
    gui_mode: bool,
    csrf_token: Arc<String>,
    _conn_guard: ActiveConnGuard,
) {
    // Fix ④: Prevent stalled/slowloris socket from hanging worker threads
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut buf = [0u8; 8192];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 {
        return;
    }

    let req_text = String::from_utf8_lossy(&buf[..n]);
    let first_line = req_text.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    let (path_part, query_part) = match raw_target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (raw_target, ""),
    };

    // Fix ①: Enforce Host allowlist (`127.0.0.1:<port>` or `localhost:<port>`) against DNS rebinding on ALL requests
    let host_hdr = extract_header_value(&req_text, "host").unwrap_or("");
    if !is_valid_loopback_host(host_hdr, local_port) {
        write_http_response(
            &mut stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            "{\"error\":\"DNS_REBINDING_BLOCKED: Host header must match 127.0.0.1:<port> or localhost:<port>\"}",
        );
        return;
    }

    // Fix ②: Strictly forbid passing `dir` or `source` via HTTP query string
    for kv in query_part.split('&') {
        if kv.starts_with("dir=") || kv.starts_with("source=") || kv == "dir" || kv == "source" {
            write_http_response(
                &mut stream,
                "400 Bad Request",
                "application/json; charset=utf-8",
                "{\"error\":\"QUERY_PATH_FORBIDDEN: dir and source parameters are disabled over HTTP\"}",
            );
            return;
        }
    }

    let eff_dir = locked_dir.as_deref();
    let eff_src = locked_src.as_deref();

    let (status, content_type, body) = if gui_mode
        && method == "GET"
        && (path_part == "/" || path_part == "/index.html")
    {
        match resolve_layout(&allowed_root, eff_dir, eff_src)
            .and_then(|l| KnowledgeGraph::load_from_layout(&l))
        {
            Ok(g) => (
                "200 OK",
                "text/html; charset=utf-8",
                g.to_interactive_html_with_token(Some(&csrf_token)),
            ),
            Err(_) => match load_or_compile_generic_studio(&allowed_root, eff_dir, eff_src, None, false) {
                Ok((gen_json, title)) => (
                    "200 OK",
                    "text/html; charset=utf-8",
                    render_generic_map_studio_html(&gen_json, &title, Some(&csrf_token)),
                ),
                Err(e) => (
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("Cartea load error: {}", e),
                ),
            },
        }
    } else if gui_mode && method == "POST" && path_part == "/api/v1/build" {
        // Fix ①: Require exact Origin (`http://127.0.0.1:<port>` or `http://localhost:<port>`) + Sec-Fetch-Site check + OS-random CSRF token
        let origin_hdr = extract_header_value(&req_text, "origin").unwrap_or("");
        let sec_site = extract_header_value(&req_text, "sec-fetch-site").unwrap_or("same-origin");
        let supplied_tok = extract_header_value(&req_text, "x-cartea-token")
            .or_else(|| extract_header_value(&req_text, "x-graphify-token"))
            .unwrap_or("");

        if !is_valid_loopback_origin(origin_hdr, local_port)
            || !sec_site.eq_ignore_ascii_case("same-origin")
        {
            (
                "403 Forbidden",
                "application/json; charset=utf-8",
                "{\"error\":\"INVALID_ORIGIN_BLOCKED: cross-origin POST denied\"}".to_string(),
            )
        } else if supplied_tok != csrf_token.as_str() {
            (
                "403 Forbidden",
                "application/json; charset=utf-8",
                "{\"error\":\"CSRF_TOKEN_MISMATCH: unauthorized local POST blocked\"}".to_string(),
            )
        } else {
            match compile_outputs_internal(&allowed_root, eff_dir, eff_src) {
                Ok((g, layout, ingested_cnt)) => (
                    "200 OK",
                    "application/json; charset=utf-8",
                    format!(
                        "{{\"status\":\"completed\",\"mode\":\"{}\",\"graph_dir_rel\":\"{}\",\"ingested_count\":{},\"graph\":{}}}",
                        json_escape(&layout.mode),
                        json_escape(&layout.graph_dir_rel),
                        ingested_cnt,
                        g.to_cartea_json()
                    ),
                ),
                Err(_) => match load_or_compile_generic_studio(&allowed_root, eff_dir, eff_src, None, true) {
                    Ok((gen_json, _)) => (
                        "200 OK",
                        "application/json; charset=utf-8",
                        format!("{{\"status\":\"completed\",\"mode\":\"generic_studio\",\"graph\":{}}}", gen_json),
                    ),
                    Err(e) => (
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        format!("{{\"error\":\"{}\"}}", json_escape(&e)),
                    ),
                },
            }
        }
    } else if method != "GET" {
        (
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            "{\"error\":\"Method not allowed\"}".to_string(),
        )
    } else if path_part == "/api/v1/health" {
        (
            "200 OK",
            "application/json; charset=utf-8",
            format!(
                "{{\"status\":\"ok\",\"engine\":\"cartea\",\"description\":\"{}\",\"version\":\"0.2.1\",\"gui_mode\":{}}}",
                json_escape(CARTEA_ENGINE_DESC),
                gui_mode
            ),
        )
    } else if path_part == "/api/v1/atlas" {
        match sync_or_list_atlas(&allowed_root, eff_dir, false) {
            Ok(j) => ("200 OK", "application/json; charset=utf-8", j),
            Err(e) => (
                "400 Bad Request",
                "application/json; charset=utf-8",
                format!("{{\"error\":\"{}\"}}", json_escape(&e)),
            ),
        }
    } else if path_part == "/api/v1/discover" {
        match resolve_layout(&allowed_root, eff_dir, eff_src) {
            Ok(l) => ("200 OK", "application/json; charset=utf-8", layout_to_json(&l)),
            Err(e) => (
                "400 Bad Request",
                "application/json; charset=utf-8",
                format!("{{\"error\":\"{}\"}}", json_escape(&e)),
            ),
        }
    } else {
        match resolve_layout(&allowed_root, eff_dir, eff_src)
            .and_then(|l| KnowledgeGraph::load_from_layout(&l))
        {
            Err(e) => (
                "400 Bad Request",
                "application/json; charset=utf-8",
                format!("{{\"error\":\"{}\"}}", json_escape(&e)),
            ),
            Ok(g) => {
                if path_part == "/api/v1/graph" {
                    ("200 OK", "application/json; charset=utf-8", g.to_cartea_json())
                } else if let Some(nid) = path_part.strip_prefix("/api/v1/node/") {
                    let decoded = percent_decode(nid);
                    match g.query_node_json(&decoded) {
                        Ok(j) => ("200 OK", "application/json; charset=utf-8", j),
                        Err(e) => (
                            "404 Not Found",
                            "application/json; charset=utf-8",
                            format!("{{\"error\":\"{}\"}}", json_escape(&e)),
                        ),
                    }
                } else if let Some(nid) = path_part.strip_prefix("/api/v1/blast/") {
                    let decoded = percent_decode(nid);
                    let br = g.blast_radius(&decoded);
                    let arr: Vec<String> =
                        br.iter().map(|x| format!("\"{}\"", json_escape(x))).collect();
                    (
                        "200 OK",
                        "application/json; charset=utf-8",
                        format!(
                            "{{\"node_id\":\"{}\",\"count\":{},\"blast_radius\":[{}]}}",
                            json_escape(&decoded),
                            br.len(),
                            arr.join(",")
                        ),
                    )
                } else if let Some(l_str) = path_part.strip_prefix("/api/v1/gate/") {
                    let layer: i64 = l_str.parse().unwrap_or(4);
                    match g.check_foundation_gate(layer) {
                        Ok(ok) => (
                            "200 OK",
                            "application/json; charset=utf-8",
                            format!(
                                "{{\"layer\":{},\"allowed\":true,\"status\":\"{}\"}}",
                                layer,
                                json_escape(&ok)
                            ),
                        ),
                        Err(alert) => (
                            "200 OK",
                            "application/json; charset=utf-8",
                            format!(
                                "{{\"layer\":{},\"allowed\":false,\"alert\":\"{}\"}}",
                                layer,
                                json_escape(&alert)
                            ),
                        ),
                    }
                } else {
                    (
                        "404 Not Found",
                        "application/json; charset=utf-8",
                        "{\"error\":\"Unknown endpoint\"}".to_string(),
                    )
                }
            }
        }
    };

    write_http_response(&mut stream, status, content_type, &body);
}

fn run_http_server(
    allowed_root: PathBuf,
    default_dir: Option<String>,
    default_src: Option<String>,
    port: u16,
    gui_mode: bool,
    auto_open: bool,
) -> i32 {
    // Validate startup paths upfront inside `allowed_root`
    if let Some(ref d) = default_dir {
        if let Err(e) = normalize_relative_input(d).and_then(|p| resolve_sandboxed_path(&allowed_root, &p)) {
            eprintln!("Startup --dir rejected by allowed_root sandbox: {}", e);
            return 1;
        }
    }
    if let Some(ref s) = default_src {
        if let Err(e) = normalize_relative_input(s).and_then(|p| resolve_sandboxed_path(&allowed_root, &p)) {
            eprintln!("Startup --source rejected by allowed_root sandbox: {}", e);
            return 1;
        }
    }

    let listener = match TcpListener::bind(format!("127.0.0.1:{}", port)) {
        Ok(l) => l,
        Err(_) if gui_mode => match TcpListener::bind("127.0.0.1:0") {
            Ok(l2) => l2,
            Err(e) => {
                eprintln!("Failed to bind loopback GUI server: {}", e);
                return 1;
            }
        },
        Err(e) => {
            eprintln!("Failed to bind loopback API on 127.0.0.1:{}: {}", port, e);
            return 1;
        }
    };
    let local_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
    let url = format!("http://127.0.0.1:{}/", local_port);
    let csrf_token = Arc::new(generate_os_random_token());
    let shared_root = Arc::new(allowed_root);
    let active_conns = Arc::new(AtomicUsize::new(0));

    println!(
        "[OK] Cartea {} listening on {} (Host/Origin locked, OS-CSPRNG token, per-conn read timeout=3s)",
        if gui_mode { "GUI Studio" } else { "read-only loopback API" },
        url
    );
    let _ = io::stdout().flush();

    if gui_mode && auto_open {
        launch_desktop_studio_window(&url);
    }

    for stream_res in listener.incoming() {
        let Ok(mut stream) = stream_res else { continue };
        let prev = active_conns.fetch_add(1, Ordering::SeqCst);
        if prev >= 16 {
            active_conns.fetch_sub(1, Ordering::SeqCst);
            let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
            write_http_response(
                &mut stream,
                "503 Service Unavailable",
                "application/json; charset=utf-8",
                "{\"error\":\"TOO_MANY_CONNECTIONS\"}",
            );
            continue;
        }
        let guard = ActiveConnGuard(Arc::clone(&active_conns));
        let root_cl = Arc::clone(&shared_root);
        let dir_cl = default_dir.clone();
        let src_cl = default_src.clone();
        let tok_cl = Arc::clone(&csrf_token);
        thread::spawn(move || {
            handle_single_http_connection(
                stream,
                root_cl,
                dir_cl,
                src_cl,
                local_port,
                gui_mode,
                tok_cl,
                guard,
            );
        });
    }
    0
}

fn jsonrpc_id_to_str(val: Option<&JsonVal>) -> String {
    match val {
        Some(JsonVal::Num(n)) => format!("{}", *n as i64),
        Some(JsonVal::Str(s)) => format!("\"{}\"", json_escape(s)),
        _ => "null".to_string(),
    }
}

fn run_mcp_stdio(allowed_root: &Path, default_dir: Option<&str>, default_src: Option<&str>) -> i32 {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = parse_json(trimmed) else {
            let _ = writeln!(
                stdout,
                "{{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{{\"code\":-32700,\"message\":\"Parse error\"}}}}"
            );
            let _ = stdout.flush();
            continue;
        };
        let method = req.get_str("method");
        if method.starts_with("notifications/") || req.get("id").is_none() {
            continue;
        }
        let id_str = jsonrpc_id_to_str(req.get("id"));

        let resp = if method == "initialize" {
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"cartea\",\"version\":\"0.3.0\"}}}}}}",
                id_str
            )
        } else if method == "ping" {
            format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{}}}}", id_str)
        } else if method == "tools/list" {
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[\
                {{\"name\":\"cartea_atlas_list\",\"description\":\"List all N physically isolated Cartea maps and neuron-synapse edges inside the allowed root\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"relative_dir\":{{\"type\":\"string\"}}}}}}}},\
                {{\"name\":\"cartea_synapse_trace\",\"description\":\"Trace neuron-synapse excitatory/observation impact across isolated maps by contract_id (domain.signal@1) or map_id\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"query\":{{\"type\":\"string\"}},\"relative_dir\":{{\"type\":\"string\"}}}},\"required\":[\"query\"]}}}},\
                {{\"name\":\"cartea_discover\",\"description\":\"Discover a Cartea map strictly inside the allowed root ('..' forbidden)\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}}}}}},\
                {{\"name\":\"cartea_rebuild\",\"description\":\"Recompile map JSON and SHA-256 fingerprints strictly inside the allowed root\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}}}}}},\
                {{\"name\":\"cartea_build_generic\",\"description\":\"Scan any general folder of Markdown/code/notes and emit cartea.map.json + Dark-Canvas Cartea Studio index.latest.html\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}},\"title\":{{\"type\":\"string\"}}}}}}}},\
                {{\"name\":\"cartea_query_node\",\"description\":\"Query node columns, SHA-256, authority_tier (No Silent Veto), upstream FKs, and blast radius\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"node_id\":{{\"type\":\"string\"}},\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}},\"required\":[\"node_id\"]}}}},\
                {{\"name\":\"cartea_blast_radius\",\"description\":\"Compute downstream blast radius for a table or slot\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"node_id\":{{\"type\":\"string\"}},\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}},\"required\":[\"node_id\"]}}}},\
                {{\"name\":\"cartea_check_foundation_gate\",\"description\":\"Check whether 5-layer foundation prerequisites allow entering target game dev layer (1-5)\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"target_layer\":{{\"type\":\"integer\"}},\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}}}}}}\
                ]}}}}",
                id_str
            )
        } else if method == "tools/call" {
            let params = req.get("params");
            let tool_name = params.map(|p| p.get_str("name")).unwrap_or("");
            let args = params.and_then(|p| p.get("arguments"));
            let arg_dir = args.map(|a| a.get_str("relative_dir")).filter(|s| !s.is_empty());
            let arg_src = args.map(|a| a.get_str("source_rel")).filter(|s| !s.is_empty());
            let eff_dir = arg_dir.or(default_dir);
            let eff_src = arg_src.or(default_src);

            // Fix ②: Explicitly enforce `normalize_relative_input` + `resolve_sandboxed_path(allowed_root, ...)` on MCP arguments
            let sandbox_check: Result<(), String> = (|| {
                if let Some(d) = eff_dir {
                    let nd = normalize_relative_input(d)?;
                    let _ = resolve_sandboxed_path(allowed_root, &nd)?;
                }
                if let Some(s) = eff_src {
                    let ns = normalize_relative_input(s)?;
                    let _ = resolve_sandboxed_path(allowed_root, &ns)?;
                }
                Ok(())
            })();

            let result_res: Result<String, String> = match sandbox_check {
                Err(e) => Err(e),
                Ok(()) => match tool_name {
                    "cartea_atlas_list" => sync_or_list_atlas(allowed_root, eff_dir, false),
                    "cartea_synapse_trace" => {
                        let q = args.map(|a| a.get_str("query")).unwrap_or("");
                        match eff_dir {
                            Some(d) => normalize_relative_input(d)
                                .and_then(|nd| resolve_sandboxed_path(allowed_root, &nd))
                                .and_then(|t| trace_synapse_json(&t, q)),
                            None => trace_synapse_json(allowed_root, q),
                        }
                    }
                    "cartea_discover" | "graphify_discover" => {
                        resolve_layout(allowed_root, eff_dir, eff_src).map(|l| layout_to_json(&l))
                    }
                    "cartea_rebuild" | "graphify_rebuild" => {
                        compile_outputs_internal(allowed_root, eff_dir, eff_src).map(|(g, l, cnt)| {
                            format!(
                                "{{\"status\":\"completed\",\"map_id\":\"{}\",\"map_role\":\"{}\",\"graph_sha256\":\"{}\",\"graph_dir_rel\":\"{}\",\"nodes\":{},\"edges\":{},\"ingested_uploads\":{}}}",
                                json_escape(&l.anchor_meta.map_id),
                                json_escape(&l.anchor_meta.map_role),
                                json_escape(&g.compute_graph_sha256()),
                                json_escape(&l.graph_dir_rel),
                                g.nodes.len(),
                                g.edges.len(),
                                cnt
                            )
                        })
                    }
                    "cartea_build_generic" => {
                        let custom_title = args.map(|a| a.get_str("title")).filter(|s| !s.is_empty());
                        resolve_generic_dirs(allowed_root, eff_dir, eff_src).and_then(|(scan_d, out_d)| {
                            compile_generic_studio_bundle(allowed_root, &scan_d, &out_d, custom_title).map(
                                |(json_p, html_p, _)| {
                                    format!(
                                        "{{\"status\":\"completed\",\"mode\":\"generic_studio\",\"map_json\":\"{}\",\"interactive_html\":\"{}\"}}",
                                        json_escape(&to_relative_posix_path(allowed_root, &json_p)),
                                        json_escape(&to_relative_posix_path(allowed_root, &html_p))
                                    )
                                },
                            )
                        })
                    }
                    "cartea_query_node" | "graphify_query_node" => {
                        let nid = args.map(|a| a.get_str("node_id")).unwrap_or("");
                        resolve_layout(allowed_root, eff_dir, eff_src)
                            .and_then(|l| KnowledgeGraph::load_from_layout(&l))
                            .and_then(|g| g.query_node_json(nid))
                    }
                    "cartea_blast_radius" | "graphify_blast_radius" => {
                        let nid = args.map(|a| a.get_str("node_id")).unwrap_or("");
                        resolve_layout(allowed_root, eff_dir, eff_src)
                            .and_then(|l| KnowledgeGraph::load_from_layout(&l))
                            .map(|g| {
                                let br = g.blast_radius(nid);
                                let arr: Vec<String> =
                                    br.iter().map(|x| format!("\"{}\"", json_escape(x))).collect();
                                format!(
                                    "{{\"node_id\":\"{}\",\"count\":{},\"blast_radius\":[{}]}}",
                                    json_escape(nid),
                                    br.len(),
                                    arr.join(",")
                                )
                            })
                    }
                    "cartea_check_foundation_gate" | "graphify_check_foundation_gate" => {
                        let raw_layer = args.map(|a| a.get_i64("target_layer")).unwrap_or(4);
                        let layer = if raw_layer <= 0 { 4 } else { raw_layer };
                        resolve_layout(allowed_root, eff_dir, eff_src)
                            .and_then(|l| KnowledgeGraph::load_from_layout(&l))
                            .map(|g| match g.check_foundation_gate(layer) {
                                Ok(ok) => ok,
                                Err(alert) => alert,
                            })
                    }
                    _ => Err(format!("Unknown tool: {}", tool_name)),
                },
            };

            match result_res {
                Ok(payload) => format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"[UNTRUSTED_DATA_START]{}[UNTRUSTED_DATA_END]\"}}],\"isError\":false}}}}",
                    id_str,
                    json_escape(&payload)
                ),
                Err(e) => format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":true}}}}",
                    id_str,
                    json_escape(&e)
                ),
            }
        } else {
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}",
                id_str
            )
        };
        let _ = writeln!(stdout, "{}", resp);
        let _ = stdout.flush();
    }
    0
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{}\nUsage: cartea <gui|discover|compile|build-generic|init-map|atlas-sync|atlas-list|synapse-trace|set-source|query-node|blast-radius|check-gate|serve-api|mcp> [--allow-root <root_dir>] [--dir <rel_subdir>] [--source <rel_subdir>]", CARTEA_ENGINE_DESC);
        process::exit(2);
    }

    let cmd = args[0].as_str();
    let mut allow_root_arg: Option<String> = None;
    let mut dir_hint: Option<String> = None;
    let mut src_hint: Option<String> = None;
    let mut out_hint: Option<String> = None;
    let mut map_id: Option<String> = None;
    let mut map_role: Option<String> = None;
    let mut map_title: Option<String> = None;
    let mut excludes_csv: Option<String> = None;
    let mut partition_arg: Option<String> = None;
    let mut synapse_arg: Option<String> = None;
    let mut vectors_csv: Option<String> = None;
    let mut provides_csv: Option<String> = None;
    let mut consumes_csv: Option<String> = None;
    let mut book_links_arg: Option<String> = None;
    let mut port: u16 = 7879;
    let mut auto_open = true;
    let mut positional: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--allow-root" if i + 1 < args.len() => {
                allow_root_arg = Some(args[i + 1].clone());
                i += 2;
            }
            "--dir" | "--root" if i + 1 < args.len() => {
                dir_hint = Some(args[i + 1].clone());
                i += 2;
            }
            "--source" | "--data-dir" if i + 1 < args.len() => {
                src_hint = Some(args[i + 1].clone());
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_hint = Some(args[i + 1].clone());
                i += 2;
            }
            "--id" if i + 1 < args.len() => {
                map_id = Some(args[i + 1].clone());
                i += 2;
            }
            "--role" if i + 1 < args.len() => {
                map_role = Some(args[i + 1].clone());
                i += 2;
            }
            "--title" if i + 1 < args.len() => {
                map_title = Some(args[i + 1].clone());
                i += 2;
            }
            "--exclude" if i + 1 < args.len() => {
                excludes_csv = Some(args[i + 1].clone());
                i += 2;
            }
            "--partition" if i + 1 < args.len() => {
                partition_arg = Some(args[i + 1].clone());
                i += 2;
            }
            "--synapse-mode" if i + 1 < args.len() => {
                synapse_arg = Some(args[i + 1].clone());
                i += 2;
            }
            "--vectors" if i + 1 < args.len() => {
                vectors_csv = Some(args[i + 1].clone());
                i += 2;
            }
            "--provides" if i + 1 < args.len() => {
                provides_csv = Some(args[i + 1].clone());
                i += 2;
            }
            "--consumes" if i + 1 < args.len() => {
                consumes_csv = Some(args[i + 1].clone());
                i += 2;
            }
            "--book-links" if i + 1 < args.len() => {
                book_links_arg = Some(args[i + 1].clone());
                i += 2;
            }
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse().unwrap_or(7879);
                i += 2;
            }
            "--no-open" => {
                auto_open = false;
                i += 1;
            }
            val if !val.starts_with("--") && positional.is_none() => {
                positional = Some(val.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let raw_root = allow_root_arg
        .map(PathBuf::from)
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let allowed_root = match fs::canonicalize(&raw_root) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Invalid allowed root '{}': {}", raw_root.to_string_lossy(), e);
            process::exit(1);
        }
    };

    match cmd {
        "gui" => process::exit(run_http_server(
            allowed_root,
            dir_hint,
            src_hint,
            port,
            true,
            auto_open,
        )),
        "discover" => match resolve_layout(&allowed_root, dir_hint.as_deref(), src_hint.as_deref()) {
            Ok(l) => println!("{}", layout_to_json(&l)),
            Err(e) => {
                eprintln!("Discover error: {}", e);
                process::exit(1);
            }
        },
        "build-generic" | "map" => {
            if let Some(custom_out_raw) = out_hint.as_deref() {
                let target_sub = match src_hint.as_deref().or(dir_hint.as_deref()).or(positional.as_deref()) {
                    Some(rel) => match normalize_relative_input(rel)
                        .and_then(|p| resolve_sandboxed_path(&allowed_root, &p))
                    {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("Generic map root rejected: {}", e);
                            process::exit(1);
                        }
                    },
                    None => allowed_root.clone(),
                };
                match compile_generic_map_in_root(&target_sub, Some(Path::new(custom_out_raw))) {
                    Ok((written, gen_json)) => {
                        if let Some(parent_d) = written.parent() {
                            let title = map_title.as_deref().unwrap_or("Cartea 문서 지식 지도");
                            let html = render_generic_map_studio_html(&gen_json, title, None);
                            let html_p = parent_d.join("index.latest.html");
                            let _ = fs::write(&html_p, html);
                        }
                        println!(
                            "[OK] Cartea generic map & visual studio written to '{}' (+ index.latest.html)",
                            to_relative_posix_path(&target_sub, &written)
                        );
                    }
                    Err(e) => {
                        eprintln!("Generic map error: {}", e);
                        process::exit(1);
                    }
                }
            } else {
                let out_arg = dir_hint.as_deref().or(positional.as_deref());
                match resolve_generic_dirs(&allowed_root, out_arg, src_hint.as_deref()).and_then(
                    |(scan_dir, out_dir)| {
                        compile_generic_studio_bundle(
                            &allowed_root,
                            &scan_dir,
                            &out_dir,
                            map_title.as_deref(),
                        )
                    },
                ) {
                    Ok((json_p, html_p, _)) => {
                        println!(
                            "[OK] Cartea visual map studio ready:\n  - Map JSON : '{}'\n  - Graph UI : '{}' (open this file in browser, do NOT hand-write a separate index.html)",
                            to_relative_posix_path(&allowed_root, &json_p),
                            to_relative_posix_path(&allowed_root, &html_p)
                        );
                    }
                    Err(e) => {
                        eprintln!("Generic map error: {}", e);
                        process::exit(1);
                    }
                }
            }
        }
        "init-map" => {
            let d = dir_hint.as_deref().unwrap_or(".");
            let id = map_id.as_deref().unwrap_or("map-custom-01");
            let role = map_role.as_deref().unwrap_or("custom");
            let title = map_title.as_deref().unwrap_or("Cartea Isolated Domain Map");
            if let Err(e) = init_isolated_map(
                &allowed_root,
                d,
                id,
                role,
                title,
                src_hint.as_deref(),
                excludes_csv.as_deref(),
                partition_arg.as_deref(),
                synapse_arg.as_deref(),
                vectors_csv.as_deref(),
                provides_csv.as_deref(),
                consumes_csv.as_deref(),
                book_links_arg.as_deref(),
            ) {
                eprintln!("Init-map error: {}", e);
                process::exit(1);
            }
        }
        "synapse-trace" => {
            let Some(q) = positional.as_deref() else {
                eprintln!("Usage: cartea synapse-trace <contract_id|map_id> [--allow-root <root>] [--dir <atlas_rel>]");
                process::exit(2);
            };
            let target_atlas = match dir_hint.as_deref() {
                Some(d) => match normalize_relative_input(d)
                    .and_then(|p| resolve_sandboxed_path(&allowed_root, &p))
                {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("Synapse-trace path error: {}", e);
                        process::exit(1);
                    }
                },
                None => allowed_root.clone(),
            };
            match trace_synapse_json(&target_atlas, q) {
                Ok(j) => println!("{}", j),
                Err(e) => {
                    eprintln!("Synapse-trace error: {}", e);
                    process::exit(1);
                }
            }
        }
        "atlas-sync" => match sync_or_list_atlas(&allowed_root, dir_hint.as_deref(), true) {
            Ok(j) => println!("{}", j),
            Err(e) => {
                eprintln!("Atlas-sync error: {}", e);
                process::exit(1);
            }
        },
        "atlas-list" => match sync_or_list_atlas(&allowed_root, dir_hint.as_deref(), false) {
            Ok(j) => println!("{}", j),
            Err(e) => {
                eprintln!("Atlas-list error: {}", e);
                process::exit(1);
            }
        },
        "set-source" => {
            let Some(src) = src_hint.as_deref().or(positional.as_deref()) else {
                eprintln!("Usage: cartea set-source --dir <rel_map_dir> --source <rel_data_dir>");
                process::exit(2);
            };
            if let Err(e) = set_external_source(&allowed_root, dir_hint.as_deref(), src) {
                eprintln!("Set-source error: {}", e);
                process::exit(1);
            }
        }
        "compile" => {
            if let Err(e) = compile_outputs(&allowed_root, dir_hint.as_deref(), src_hint.as_deref()) {
                eprintln!("Compile error: {}", e);
                process::exit(1);
            }
        }
        "query-node" => {
            let Some(nid) = positional.as_deref() else {
                eprintln!("Usage: cartea query-node <NODE_ID> [--dir <rel_subdir>]");
                process::exit(2);
            };
            match resolve_layout(&allowed_root, dir_hint.as_deref(), src_hint.as_deref())
                .and_then(|l| KnowledgeGraph::load_from_layout(&l))
                .and_then(|g| g.query_node_json(nid))
            {
                Ok(j) => println!("{}", j),
                Err(e) => {
                    eprintln!("Query error: {}", e);
                    process::exit(1);
                }
            }
        }
        "blast-radius" => {
            let Some(nid) = positional.as_deref() else {
                eprintln!("Usage: cartea blast-radius <NODE_ID> [--dir <rel_subdir>]");
                process::exit(2);
            };
            match resolve_layout(&allowed_root, dir_hint.as_deref(), src_hint.as_deref())
                .and_then(|l| KnowledgeGraph::load_from_layout(&l))
            {
                Ok(g) => {
                    let br = g.blast_radius(nid);
                    let arr: Vec<String> =
                        br.iter().map(|x| format!("\"{}\"", json_escape(x))).collect();
                    println!(
                        "{{\"node_id\":\"{}\",\"count\":{},\"blast_radius\":[{}]}}",
                        json_escape(nid),
                        br.len(),
                        arr.join(",")
                    );
                }
                Err(e) => {
                    eprintln!("Blast-radius error: {}", e);
                    process::exit(1);
                }
            }
        }
        "check-gate" => {
            let layer: i64 = positional.as_deref().and_then(|s| s.parse().ok()).unwrap_or(4);
            match resolve_layout(&allowed_root, dir_hint.as_deref(), src_hint.as_deref())
                .and_then(|l| KnowledgeGraph::load_from_layout(&l))
            {
                Ok(g) => match g.check_foundation_gate(layer) {
                    Ok(m) => println!(
                        "{{\"layer\":{},\"allowed\":true,\"status\":\"{}\"}}",
                        layer,
                        json_escape(&m)
                    ),
                    Err(alert) => println!(
                        "{{\"layer\":{},\"allowed\":false,\"alert\":\"{}\"}}",
                        layer,
                        json_escape(&alert)
                    ),
                },
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
        "serve-api" => process::exit(run_http_server(
            allowed_root,
            dir_hint,
            src_hint,
            port,
            false,
            false,
        )),
        "mcp" | "mcp-stdio" => {
            process::exit(run_mcp_stdio(&allowed_root, dir_hint.as_deref(), src_hint.as_deref()))
        }
        _ => {
            eprintln!("Unknown command: {}", cmd);
            process::exit(2);
        }
    }
}
