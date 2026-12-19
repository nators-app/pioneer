use cartea::json_min::html_escape;
use cartea::{
    build_atlas_index_json, discover_relative_layout, normalize_relative_input,
    resolve_sandboxed_path, KnowledgeGraph,
};
use std::env;
use std::fs;
use std::path::PathBuf;

#[test]
fn redteam_foundation_lock_blocks_premature_graphics_layer4() {
    let schema = r#"{"commercial_tables":[{"table_id":"ITEM_DATA","layer":2,"pillar":"DB","domain":"아이템","estimated_rows":100,"sample_columns":["ITEM_ID"],"foreign_keys":[]},{"table_id":"ICON_LIST","layer":4,"pillar":"ASSET","domain":"아이콘","estimated_rows":50,"sample_columns":["ICON_ID"],"foreign_keys":["ITEM_DATA"]}]}"#;
    let slots = r##"{"schema_version":"V.0.0.02","slots":[{"slot_id":"S01","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"코어루프","episode_range":"#002","status":"PENDING","ref_tables":[],"must_fields":[],"bad_prose_cmd":"x","ai_common_mistake":"y","quant_ai_cmd":"z"},{"slot_id":"S19","layer":4,"pillar":"ASSET","chapter_group":"Ch04","title":"탈슬롭","episode_range":"#001","status":"OK","ref_tables":["ICON_LIST"],"must_fields":[],"bad_prose_cmd":"x","ai_common_mistake":"y","quant_ai_cmd":"z"}]}"##;

    let g = KnowledgeGraph::build_from_files(schema, slots).expect("build graph");
    let gate_res = g.check_foundation_gate(4);
    assert!(gate_res.is_err(), "Layer 4 graphics must alert when Layer 1/2 foundation is PENDING");
    let br = g.blast_radius("ITEM_DATA");
    assert!(br.contains(&"ICON_LIST".to_string()), "ITEM_DATA blast radius must propagate to ICON_LIST");
}

#[test]
fn redteam_xss_html_escape_and_mcp_path_sandbox() {
    let xss = html_escape("<script>alert('xss')</script>");
    assert!(!xss.contains('<') && !xss.contains('>'));

    let tmp = env::temp_dir().join("cartea_sb_test");
    let inner = tmp.join("root");
    let _ = fs::create_dir_all(&inner);
    fs::write(tmp.join("secret.env"), "K=V").unwrap();
    let res = resolve_sandboxed_path(&inner, &PathBuf::from("../secret.env"));
    let _ = fs::remove_dir_all(&tmp);
    assert!(res.is_err(), "Path traversal outside workspace root must be blocked");

    assert!(normalize_relative_input("C:\\Windows\\System32").is_err());
    assert!(normalize_relative_input("/etc/passwd").is_err());
    assert!(normalize_relative_input("../.ssh").is_err());
    assert!(normalize_relative_input("..\\..\\..\\..\\..\\outside").is_err());
}

#[test]
fn n_map_physical_isolation_and_no_silent_veto_prevent_cross_contamination() {
    let tmp = env::temp_dir().join("cartea_nmap_isolation_test");
    let _ = fs::remove_dir_all(&tmp);

    // Build 2 physically isolated sibling domains under <tmp>/atlas_root:
    //   1) map_01_blueprint (reads ONLY ./lectures_src, role = blueprint)
    //   2) map_02_judge_lab (reads ONLY ./judge_src, role = judge_lab)
    let atlas = tmp.join("atlas_root");
    let map1 = atlas.join("map_01_blueprint");
    let map1_builtin = map1.join("_builtin_sources");
    let lectures_src = atlas.join("lectures_src").join("261219_[#001]_LectureOne");

    let map2 = atlas.join("map_02_judge_lab");
    let map2_builtin = map2.join("_builtin_sources");
    let judge_src = atlas.join("judge_src");
    let judge_trend = judge_src.join("261218_[#018]_TrendReport");

    fs::create_dir_all(&map1_builtin).unwrap();
    fs::create_dir_all(&lectures_src).unwrap();
    fs::create_dir_all(&map2_builtin).unwrap();
    fs::create_dir_all(&judge_trend).unwrap();

    // Map 1: Blueprint anchor (strict_physical_isolation)
    fs::write(
        map1.join("cartea.anchor.json"),
        r#"{"anchor_type":"cartea-map-root","map_id":"map-01-blueprint","map_role":"blueprint","map_title":"Blueprint","isolation_policy":"strict_physical_isolation","source_dirs_rel":["../lectures_src","./_builtin_sources"]}"#,
    ).unwrap();
    fs::write(
        map1_builtin.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"ITEM_DATA","layer":2,"pillar":"DB","domain":"아이템","estimated_rows":10,"sample_columns":["ID"],"foreign_keys":[]}]}"#,
    ).unwrap();
    fs::write(
        map1_builtin.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.1.00","slots":[{"slot_id":"S01","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"코어","episode_range":"#001","status":"OK","ref_tables":["ITEM_DATA"],"must_fields":["ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"CMD1"}]}"##,
    ).unwrap();
    fs::write(lectures_src.join("01_PRD.md"), "S01 ITEM_DATA lecture spec").unwrap();

    // Map 2: Judge Lab anchor (strict_physical_isolation)
    fs::write(
        map2.join("cartea.anchor.json"),
        r#"{"anchor_type":"cartea-map-root","map_id":"map-02-judge","map_role":"judge_lab","map_title":"JudgeLab","isolation_policy":"strict_physical_isolation","source_dirs_rel":["../judge_src","./_builtin_sources"]}"#,
    ).unwrap();
    fs::write(
        map2_builtin.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"JURY_RUBRIC","layer":2,"pillar":"DB","domain":"심사","estimated_rows":40,"sample_columns":["CHECK_ID"],"foreign_keys":[]}]}"#,
    ).unwrap();
    fs::write(
        map2_builtin.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.1.00-EXP","slots":[{"slot_id":"J01","layer":1,"pillar":"PRD","chapter_group":"Jury","title":"심사슬롯","episode_range":"#018","status":"OK","ref_tables":["JURY_RUBRIC"],"must_fields":["CHECK_ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"JCMD"}]}"##,
    ).unwrap();
    fs::write(judge_trend.join("report.md"), "J01 JURY_RUBRIC trend").unwrap();
    fs::write(judge_src.join("steam_ledger.jsonl"), "{\"appid\":1,\"title\":\"Test\"}\n{\"appid\":2,\"title\":\"Test2\"}\n").unwrap();

    let l1 = discover_relative_layout(&atlas, Some("./map_01_blueprint"), None).unwrap();
    let g1 = KnowledgeGraph::load_from_layout(&l1).unwrap();
    // Map 1 MUST contain EP_001 (OBSERVATION) and MUST NOT contain EP_018 or JNL_* from Map 2!
    let ep1 = g1.query_node_json("EP_001").expect("Map 1 must have EP_001");
    assert!(ep1.contains("\"OBSERVATION\""));
    assert!(ep1.contains("NO_SILENT_VETO"));
    assert!(g1.query_node_json("EP_018").is_err(), "Map 1 must be 100% isolated from Judge Lab EP_018");
    assert!(!g1.nodes.iter().any(|n| n.id.starts_with("JNL_")), "Map 1 must not ingest Judge Lab JSONL");

    let l2 = discover_relative_layout(&atlas, Some("./map_02_judge_lab"), None).unwrap();
    let g2 = KnowledgeGraph::load_from_layout(&l2).unwrap();
    // Map 2 MUST contain EP_018 (EXPERIMENTAL) and JNL_* and MUST NOT contain EP_001 from Map 1!
    let ep18 = g2.query_node_json("EP_018").expect("Map 2 must have EP_018");
    assert!(ep18.contains("\"EXPERIMENTAL\""));
    assert!(g2.nodes.iter().any(|n| n.id.starts_with("JNL_")), "Map 2 must summarize JSONL ledger");
    assert!(g2.query_node_json("EP_001").is_err(), "Map 2 must be 100% isolated from Blueprint EP_001");

    // Bookshelf Atlas lists both maps without leaking OS absolute paths
    let atlas_json = build_atlas_index_json(&atlas).expect("build atlas index");
    assert!(atlas_json.contains("\"map_count\": 2"));
    assert!(atlas_json.contains("map-01-blueprint"));
    assert!(atlas_json.contains("map-02-judge"));
    assert!(!atlas_json.contains(':') || !atlas_json.contains("\\\\Users\\\\"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn backward_compatible_legacy_graphify_anchor_and_renamed_catagorism_still_work() {
    let tmp = env::temp_dir().join("cartea_legacy_compat_test");
    let _ = fs::remove_dir_all(&tmp);

    let catagorism_dir = tmp.join("catagorism");
    let data_dir = tmp.join("custom_data_box");
    let agent_cwd = tmp.join("my_agent_workdir");
    fs::create_dir_all(&catagorism_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();
    fs::create_dir_all(&agent_cwd).unwrap();

    // Legacy `graphify.anchor.json` must still be auto-recognized by Cartea!
    fs::write(
        catagorism_dir.join("graphify.anchor.json"),
        r#"{"anchor_type":"gamebook-graphify-root"}"#,
    )
    .unwrap();

    let schema = r#"{"commercial_tables":[{"table_id":"ITEM_DATA","layer":2,"pillar":"DB","domain":"아이템","estimated_rows":100,"sample_columns":["ITEM_ID","GRADE"],"foreign_keys":[]}]}"#;
    let slots = r##"{"schema_version":"V.0.0.02","slots":[{"slot_id":"S05","layer":2,"pillar":"DB","chapter_group":"Ch02","title":"아이템테이블","episode_range":"#005","status":"PENDING","ref_tables":["ITEM_DATA"],"must_fields":["ITEM_ID"],"bad_prose_cmd":"x","ai_common_mistake":"y","quant_ai_cmd":"DEFINE ITEM_DATA"}]}"##;
    fs::write(data_dir.join("any_name_schema.json"), schema).unwrap();
    fs::write(data_dir.join("any_name_slots.json"), slots).unwrap();

    let layout = discover_relative_layout(&agent_cwd, Some("..\\catagorism"), None)
        .expect("Must discover ..\\catagorism with legacy graphify.anchor.json");
    assert_eq!(layout.mode, "live_dataset");
    assert_eq!(layout.graph_dir_rel, "../catagorism");

    let g = KnowledgeGraph::load_from_layout(&layout).expect("load from legacy layout");
    fs::write(catagorism_dir.join("graph.latest.json"), g.to_cartea_json()).unwrap();
    fs::remove_dir_all(&data_dir).unwrap();

    let standalone_layout = discover_relative_layout(&agent_cwd, Some("../catagorism"), None)
        .expect("Standalone compiled fallback");
    assert_eq!(standalone_layout.mode, "standalone_compiled");
    let g_standalone = KnowledgeGraph::load_from_layout(&standalone_layout).unwrap();
    assert!(g_standalone.query_node_json("S05").unwrap().contains("DEFINE ITEM_DATA"));

    let _ = fs::remove_dir_all(&tmp);
}
