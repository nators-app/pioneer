use gamebook_graphify::json_min::html_escape;
use gamebook_graphify::{
    discover_relative_layout, discover_relative_layout_with_source, normalize_relative_input,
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

    let tmp = env::temp_dir().join("graphify_sb_test");
    let inner = tmp.join("root");
    let _ = fs::create_dir_all(&inner);
    fs::write(tmp.join("secret.env"), "K=V").unwrap();
    let res = resolve_sandboxed_path(&inner, &PathBuf::from("../secret.env"));
    let _ = fs::remove_dir_all(&tmp);
    assert!(res.is_err(), "Path traversal outside workspace root must be blocked");

    // Reject absolute drive paths and hidden dot-folders in relative input
    assert!(normalize_relative_input("C:\\Windows\\System32").is_err());
    assert!(normalize_relative_input("/etc/passwd").is_err());
    assert!(normalize_relative_input("../.ssh").is_err());
    assert!(normalize_relative_input("..\\..\\..\\..\\..\\outside").is_err());
}

#[test]
fn separated_engine_folder_and_external_relative_source_plus_builtin_fallback() {
    let tmp = env::temp_dir().join("graphify_separated_source_test");
    let _ = fs::remove_dir_all(&tmp);

    // Put engine in `<tmp>/branch_a/tools/catagorism`
    // Put external data source in `<tmp>/branch_b/my_external_sources` (completely separate tree!)
    // Put agent working dir in `<tmp>/branch_a/app`
    let catagorism = tmp.join("branch_a").join("tools").join("catagorism");
    let builtin = catagorism.join("_builtin_sources");
    let ext_source = tmp.join("branch_b").join("my_external_sources");
    let agent_cwd = tmp.join("branch_a").join("app");

    fs::create_dir_all(&builtin).unwrap();
    fs::create_dir_all(&ext_source).unwrap();
    fs::create_dir_all(&agent_cwd).unwrap();

    fs::write(
        catagorism.join("graphify.anchor.json"),
        r#"{"anchor_type":"gamebook-graphify-root","source_dirs_rel":["./_builtin_sources"]}"#,
    )
    .unwrap();

    // Built-in default dataset has BUILTIN_TABLE
    fs::write(
        builtin.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"BUILTIN_TABLE","layer":2,"pillar":"DB","domain":"내장","estimated_rows":10,"sample_columns":["ID"],"foreign_keys":[]}]}"#,
    )
    .unwrap();
    fs::write(
        builtin.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.0.03","slots":[{"slot_id":"S01","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"내장슬롯","episode_range":"#001","status":"OK","ref_tables":["BUILTIN_TABLE"],"must_fields":["ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"BUILTIN_CMD"}]}"##,
    )
    .unwrap();

    // External separate dataset has EXTERNAL_NEW_TABLE
    fs::write(
        ext_source.join("new_project_schema.json"),
        r#"{"commercial_tables":[{"table_id":"EXTERNAL_NEW_TABLE","layer":2,"pillar":"DB","domain":"외부분리","estimated_rows":99,"sample_columns":["EXT_ID"],"foreign_keys":[]}]}"#,
    )
    .unwrap();
    fs::write(
        ext_source.join("new_project_slots.json"),
        r##"{"schema_version":"V.0.0.03","slots":[{"slot_id":"S02","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"외부슬롯","episode_range":"#002","status":"OK","ref_tables":["EXTERNAL_NEW_TABLE"],"must_fields":["EXT_ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"EXT_CMD"}]}"##,
    )
    .unwrap();

    // Case A: Without `--source`, catagorism uses its own embedded `./_builtin_sources` (100% self-contained recompilable!)
    let layout_builtin = discover_relative_layout_with_source(
        &agent_cwd,
        Some("..\\tools\\catagorism"),
        None,
        None,
    )
    .expect("builtin fallback");
    assert_eq!(layout_builtin.mode, "builtin_sources");
    let g_builtin = KnowledgeGraph::load_from_layout(&layout_builtin).unwrap();
    assert!(g_builtin.query_node_json("BUILTIN_TABLE").is_ok());

    // Case B: With explicit relative `--source ..\..\branch_b\my_external_sources`, it reads the separate external source tree!
    let layout_ext = discover_relative_layout_with_source(
        &agent_cwd,
        Some("..\\tools\\catagorism"),
        Some("..\\..\\branch_b\\my_external_sources"),
        None,
    )
    .expect("separated relative source");
    assert_eq!(layout_ext.mode, "explicit_relative_source");
    assert!(!layout_ext.schema_rel.as_ref().unwrap().contains(':'));
    let g_ext = KnowledgeGraph::load_from_layout(&layout_ext).unwrap();
    assert!(g_ext.query_node_json("EXTERNAL_NEW_TABLE").is_ok());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn relative_discovery_works_when_folder_renamed_to_catagorism_in_both_modes() {
    let tmp = env::temp_dir().join("graphify_catagorism_rename_test");
    let _ = fs::remove_dir_all(&tmp);

    // Simulate a completely renamed project structure:
    //   <tmp>/catagorism/             (renamed from _01_Graphify_종합지도!)
    //   <tmp>/custom_data_box/        (renamed dataset folder!)
    //   <tmp>/my_agent_workdir/       (agent's current working directory, reading `..\catagorism`)
    let catagorism_dir = tmp.join("catagorism");
    let data_dir = tmp.join("custom_data_box");
    let agent_cwd = tmp.join("my_agent_workdir");
    fs::create_dir_all(&catagorism_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();
    fs::create_dir_all(&agent_cwd).unwrap();

    fs::write(
        catagorism_dir.join("graphify.anchor.json"),
        r#"{"anchor_type":"gamebook-graphify-root"}"#,
    )
    .unwrap();

    let schema = r#"{"commercial_tables":[{"table_id":"ITEM_DATA","layer":2,"pillar":"DB","domain":"아이템","estimated_rows":100,"sample_columns":["ITEM_ID","GRADE"],"foreign_keys":[]}]}"#;
    let slots = r##"{"schema_version":"V.0.0.02","slots":[{"slot_id":"S05","layer":2,"pillar":"DB","chapter_group":"Ch02","title":"아이템테이블","episode_range":"#005","status":"PENDING","ref_tables":["ITEM_DATA"],"must_fields":["ITEM_ID"],"bad_prose_cmd":"x","ai_common_mistake":"y","quant_ai_cmd":"DEFINE ITEM_DATA"}]}"##;
    fs::write(data_dir.join("any_name_schema.json"), schema).unwrap();
    fs::write(data_dir.join("any_name_slots.json"), slots).unwrap();

    // 1) Test Windows backslash relative path `..\catagorism` from `my_agent_workdir`!
    let layout = discover_relative_layout(&agent_cwd, Some("..\\catagorism"), None)
        .expect("Must discover ..\\catagorism with renamed sibling dataset");
    assert_eq!(layout.mode, "live_dataset");
    assert_eq!(layout.graph_dir_rel, "../catagorism");
    // Ensure zero absolute paths leak into *_rel fields
    assert!(!layout.graph_dir_rel.contains(':'));

    let g = KnowledgeGraph::load_from_layout(&layout).expect("load from renamed layout");
    let node_json = g.query_node_json("ITEM_DATA").expect("query ITEM_DATA");
    assert!(node_json.contains("\"ITEM_DATA\""));

    // 2) Test Standalone Portable Mode: copy ONLY `graph.latest.json` into `catagorism` and delete `custom_data_box`!
    fs::write(catagorism_dir.join("graph.latest.json"), g.to_graphify_json()).unwrap();
    fs::remove_dir_all(&data_dir).unwrap();

    let standalone_layout = discover_relative_layout(&agent_cwd, Some("../catagorism"), None)
        .expect("Must work standalone when copied to another repo without dataset folder");
    assert_eq!(standalone_layout.mode, "standalone_compiled");
    let g_standalone = KnowledgeGraph::load_from_layout(&standalone_layout)
        .expect("load standalone compiled graph");
    assert!(g_standalone.query_node_json("S05").unwrap().contains("DEFINE ITEM_DATA"));
    assert!(g_standalone.check_foundation_gate(4).is_err());

    let _ = fs::remove_dir_all(&tmp);
}
