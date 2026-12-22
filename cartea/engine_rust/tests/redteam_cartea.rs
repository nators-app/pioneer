use cartea::generic_map::{compile_generic_map_in_root, compile_generic_studio_bundle};
use cartea::json_min::{html_escape, parse_json};
use cartea::sha256_min::{generate_os_random_token, sha256_str};
use cartea::{
    build_atlas_index_json, discover_relative_layout, is_valid_loopback_host,
    is_valid_loopback_origin, normalize_relative_input, resolve_sandboxed_path,
    trace_synapse_json, KnowledgeGraph,
};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn nist_sha256_vectors_and_os_csprng_token_uniqueness() {
    // Fix ③ & ⑤: Verify FIPS 180-4 SHA-256 test vectors and OS CSPRNG token generation
    assert_eq!(
        sha256_str(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_str("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let t1 = generate_os_random_token();
    let t2 = generate_os_random_token();
    assert_eq!(t1.len(), 64);
    assert_eq!(t2.len(), 64);
    assert_ne!(t1, t2, "OS CSPRNG tokens generated in the same instant/PID must never collide");
}

#[test]
fn redteam_host_origin_and_parent_traversal_blocked() {
    // Fix ①: Host & Origin checks against DNS rebinding and cross-origin POST
    assert!(is_valid_loopback_host("127.0.0.1:7879", 7879));
    assert!(is_valid_loopback_host("localhost:7879", 7879));
    assert!(!is_valid_loopback_host("evil.rebind.attacker.com:7879", 7879));
    assert!(!is_valid_loopback_host("127.0.0.1:9999", 7879));
    assert!(!is_valid_loopback_host("", 7879));

    assert!(is_valid_loopback_origin("http://127.0.0.1:7879", 7879));
    assert!(is_valid_loopback_origin("http://localhost:7879", 7879));
    assert!(!is_valid_loopback_origin("http://evil.com", 7879));
    assert!(!is_valid_loopback_origin("null", 7879));
    assert!(!is_valid_loopback_origin("", 7879));

    // Fix ②: '..' parent climb is strictly forbidden in normalize_relative_input AND resolve_sandboxed_path
    let xss = html_escape("<script>alert('xss')</script>");
    assert!(!xss.contains('<') && !xss.contains('>'));

    assert!(normalize_relative_input("..").is_err(), "'..' must be rejected");
    assert!(normalize_relative_input("../sibling").is_err(), "'../sibling' must be rejected");
    assert!(normalize_relative_input("sub/../../outside").is_err(), "nested '..' must be rejected");
    assert!(normalize_relative_input("C:\\Windows\\System32").is_err());
    assert!(normalize_relative_input("/etc/passwd").is_err());
    assert!(normalize_relative_input(".ssh").is_err());

    let tmp = env::temp_dir().join("cartea_strict_root_test");
    let _ = fs::remove_dir_all(&tmp);
    let allowed = tmp.join("allowed_project");
    let outside = tmp.join("outside_secret");
    fs::create_dir_all(&allowed).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.json"), "{\"commercial_tables\":[]}").unwrap();

    // Attempting to escape allowed_root via discover or resolve_sandboxed_path must fail
    assert!(resolve_sandboxed_path(&allowed, &PathBuf::from("../outside_secret")).is_err());
    assert!(discover_relative_layout(&allowed, Some("../outside_secret"), None).is_err());

    // Even if an anchor file inside allowed_root tries to reference `../../outside_secret`, it MUST NOT escape allowed_root!
    let sub_map = allowed.join("map_sub");
    let bi = sub_map.join("_builtin_sources");
    fs::create_dir_all(&bi).unwrap();
    fs::write(
        sub_map.join("cartea.anchor.json"),
        r#"{"anchor_type":"cartea-map-root","source_dirs_rel":["../../outside_secret","./_builtin_sources"]}"#,
    ).unwrap();
    fs::write(
        bi.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"SAFE_TBL","layer":2,"pillar":"DB","domain":"안전","estimated_rows":1,"sample_columns":["ID"],"foreign_keys":[]}]}"#,
    ).unwrap();
    fs::write(
        bi.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.2.00","slots":[{"slot_id":"S01","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"안전","episode_range":"#001","status":"OK","ref_tables":["SAFE_TBL"],"must_fields":["ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"CMD"}]}"##,
    ).unwrap();

    let l = discover_relative_layout(&allowed, Some("./map_sub"), None).unwrap();
    assert_eq!(l.mode, "builtin_sources", "Out-of-root anchor source must be ignored and fall back safely");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn redteam_http_dns_rebinding_query_injection_and_slowloris_nonblocking() {
    // End-to-end live TCP red-team test for Fixes ①, ②, ④!
    let exe = env!("CARGO_BIN_EXE_cartea");
    let tmp = env::temp_dir().join("cartea_http_redteam_test");
    let _ = fs::remove_dir_all(&tmp);
    let bi = tmp.join("_builtin_sources");
    fs::create_dir_all(&bi).unwrap();
    fs::write(
        tmp.join("cartea.anchor.json"),
        r#"{"anchor_type":"cartea-map-root","map_id":"http-test","map_role":"blueprint","map_title":"HTTPTest"}"#,
    ).unwrap();
    fs::write(
        bi.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"ITEM_DATA","layer":2,"pillar":"DB","domain":"아이템","estimated_rows":1,"sample_columns":["ID"],"foreign_keys":[]}]}"#,
    ).unwrap();
    fs::write(
        bi.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.2.00","slots":[{"slot_id":"S01","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"코어","episode_range":"#001","status":"OK","ref_tables":["ITEM_DATA"],"must_fields":["ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"CMD"}]}"##,
    ).unwrap();

    let port: u16 = 18971;
    let mut child = Command::new(exe)
        .args(["gui", "--no-open", "--port", &port.to_string(), "--dir", "."])
        .current_dir(&tmp)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn cartea gui server");

    // Wait for server bind
    let addr = format!("127.0.0.1:{}", port);
    for _ in 0..25 {
        if TcpStream::connect(&addr).is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(40));
    }

    // 1) Fix ④: Open a stalled slowloris connection that sends NOTHING — server must NOT hang other clients!
    let _stalled_conn = TcpStream::connect(&addr).expect("open stalled connection");

    // 2) Concurrent legitimate request MUST complete swiftly (< 800ms) while _stalled_conn is hanging!
    let t0 = Instant::now();
    let mut good = TcpStream::connect(&addr).unwrap();
    write!(
        good,
        "GET /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
        port
    ).unwrap();
    let mut resp = String::new();
    good.read_to_string(&mut resp).unwrap();
    assert!(t0.elapsed() < Duration::from_millis(900), "Stalled socket must not block concurrent HTTP requests");
    assert!(resp.starts_with("HTTP/1.1 200 OK"), "Valid loopback Host must succeed: {}", resp);

    // 3) Fix ①: DNS Rebinding evil Host header MUST return 403 Forbidden
    let mut rebind = TcpStream::connect(&addr).unwrap();
    write!(
        rebind,
        "GET / HTTP/1.1\r\nHost: evil.attacker.rebind:{}\r\nConnection: close\r\n\r\n",
        port
    ).unwrap();
    let mut rb_resp = String::new();
    rebind.read_to_string(&mut rb_resp).unwrap();
    assert!(rb_resp.starts_with("HTTP/1.1 403 Forbidden"), "DNS rebinding Host must be 403: {}", rb_resp);

    // 4) Fix ②: Query string ?dir= or ?source= over HTTP MUST return 400 Bad Request
    let mut qinj = TcpStream::connect(&addr).unwrap();
    write!(
        qinj,
        "GET /api/v1/graph?dir=../other HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
        port
    ).unwrap();
    let mut qi_resp = String::new();
    qinj.read_to_string(&mut qi_resp).unwrap();
    assert!(qi_resp.starts_with("HTTP/1.1 400 Bad Request"), "?dir= over HTTP must be 400: {}", qi_resp);

    // 5) Fix ①: Cross-origin POST /api/v1/build MUST return 403 Forbidden
    let mut xpost = TcpStream::connect(&addr).unwrap();
    write!(
        xpost,
        "POST /api/v1/build HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: http://evil.example.com\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        port
    ).unwrap();
    let mut xp_resp = String::new();
    xpost.read_to_string(&mut xp_resp).unwrap();
    assert!(xp_resp.starts_with("HTTP/1.1 403 Forbidden"), "Cross-origin POST must be 403: {}", xp_resp);

    let _ = child.kill();
    let _ = child.wait();
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn n_map_physical_isolation_sha256_fingerprints_and_generic_archive_map() {
    let tmp = env::temp_dir().join("cartea_v2_nmap_and_generic_test");
    let _ = fs::remove_dir_all(&tmp);

    let atlas = tmp.join("atlas_root");
    let map1 = atlas.join("map_01_blueprint");
    let map1_bi = map1.join("_builtin_sources");
    let lectures_src = atlas.join("lectures_src").join("261219_[#001]_LectureOne");

    let map2 = atlas.join("map_02_judge_lab");
    let map2_bi = map2.join("_builtin_sources");
    let judge_src = atlas.join("judge_src");
    let judge_trend = judge_src.join("261218_[#018]_TrendReport");

    fs::create_dir_all(&map1_bi).unwrap();
    fs::create_dir_all(&lectures_src).unwrap();
    fs::create_dir_all(&map2_bi).unwrap();
    fs::create_dir_all(&judge_trend).unwrap();

    fs::write(
        map1.join("cartea.anchor.json"),
        r#"{"anchor_type":"cartea-map-root","map_id":"map-01-blueprint","map_role":"blueprint","map_title":"Blueprint","isolation_policy":"strict_physical_isolation","source_dirs_rel":["../lectures_src","./_builtin_sources"]}"#,
    ).unwrap();
    fs::write(
        map1_bi.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"ITEM_DATA","layer":2,"pillar":"DB","domain":"아이템","estimated_rows":10,"sample_columns":["ID"],"foreign_keys":[]}]}"#,
    ).unwrap();
    fs::write(
        map1_bi.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.2.00","slots":[{"slot_id":"S01","layer":1,"pillar":"PRD","chapter_group":"Ch01","title":"코어","episode_range":"#001","status":"OK","ref_tables":["ITEM_DATA"],"must_fields":["ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"CMD1"}]}"##,
    ).unwrap();
    fs::write(lectures_src.join("01_PRD.md"), "S01 ITEM_DATA lecture spec").unwrap();

    fs::write(
        map2.join("cartea.anchor.json"),
        r#"{"anchor_type":"cartea-map-root","map_id":"map-02-judge","map_role":"judge_lab","map_title":"JudgeLab","isolation_policy":"strict_physical_isolation","source_dirs_rel":["../judge_src","./_builtin_sources"]}"#,
    ).unwrap();
    fs::write(
        map2_bi.join("schema.builtin.json"),
        r#"{"commercial_tables":[{"table_id":"JURY_RUBRIC","layer":2,"pillar":"DB","domain":"심사","estimated_rows":40,"sample_columns":["CHECK_ID"],"foreign_keys":[]}]}"#,
    ).unwrap();
    fs::write(
        map2_bi.join("slots.builtin.json"),
        r##"{"schema_version":"V.0.2.00-EXP","slots":[{"slot_id":"J01","layer":1,"pillar":"PRD","chapter_group":"Jury","title":"심사슬롯","episode_range":"#018","status":"OK","ref_tables":["JURY_RUBRIC"],"must_fields":["CHECK_ID"],"bad_prose_cmd":"a","ai_common_mistake":"b","quant_ai_cmd":"JCMD"}]}"##,
    ).unwrap();
    fs::write(judge_trend.join("report.md"), "J01 JURY_RUBRIC trend").unwrap();

    let l1 = discover_relative_layout(&atlas, Some("./map_01_blueprint"), None).unwrap();
    let g1 = KnowledgeGraph::load_from_layout(&l1).unwrap();
    let g1_json = g1.to_cartea_json();
    let parsed1 = parse_json(&g1_json).unwrap();
    assert_eq!(parsed1.get_str("graph_sha256").len(), 64, "graph.latest.json must embed 64-hex SHA-256");
    assert!(g1.sheets.iter().all(|s| s.sha256.len() == 64), "every sheet must have 64-hex SHA-256");
    assert!(g1.query_node_json("EP_018").is_err(), "strict isolation must block Judge Lab nodes");
    fs::write(map1.join("graph.latest.json"), &g1_json).unwrap();

    let l2 = discover_relative_layout(&atlas, Some("./map_02_judge_lab"), None).unwrap();
    let g2 = KnowledgeGraph::load_from_layout(&l2).unwrap();
    fs::write(map2.join("graph.latest.json"), g2.to_cartea_json()).unwrap();

    let atlas_json = build_atlas_index_json(&atlas).unwrap();
    let parsed_atlas = parse_json(&atlas_json).unwrap();
    assert_eq!(parsed_atlas.get_str("atlas_sha256").len(), 64, "cartea.atlas.json must embed 64-hex SHA-256");

    // Fix [4]: Generic standalone map mode for `_Archive` (no Pioneer node kinds!)
    let archive_dir = tmp.join("_Archive");
    fs::create_dir_all(archive_dir.join("202612")).unwrap();
    fs::write(
        archive_dir.join("202612").join("결정기록.md"),
        "# 결정 사항\n- 「핵심 낱말 별칭」과 `cartea_map` 규칙을 적용한다.\n- 참고: 인수인계.md\n",
    ).unwrap();
    fs::write(
        archive_dir.join("202612").join("인수인계.md"),
        "# 인수인계\n- `cartea_map` 지문 검사\n",
    ).unwrap();

    let (out_p, gen_json) = compile_generic_map_in_root(&archive_dir, None).unwrap();
    assert!(out_p.is_file());
    assert!(!gen_json.contains("layer_gate") && !gen_json.contains("curriculum_slot"));
    let gen_val = parse_json(&gen_json).unwrap();
    assert_eq!(gen_val.get_str("format"), "cartea-generic-map-v1");
    assert_eq!(gen_val.get_str("root_sha256").len(), 64);
    let sheets = gen_val.get("sheets").and_then(|v| v.as_arr()).unwrap();
    assert_eq!(sheets.len(), 2);
    assert_eq!(sheets[0].get_i64("sheet_no"), 1);
    assert_eq!(sheets[0].get_str("sha256").len(), 64);

    // Writing outside `_Archive` must be blocked!
    assert!(
        compile_generic_map_in_root(&archive_dir, Some(&PathBuf::from("../escape.json"))).is_err(),
        "Generic compiler must never write outside _Archive root"
    );

    // Fix [6]: Verify general Markdown lecture folder produces full Dark-Canvas `Cartea Studio` (`index.latest.html`)!
    let lecture_root = tmp.join("AI_Agent_4th_Lectures");
    let map_out = lecture_root.join("cartea_강의지도");
    fs::create_dir_all(&lecture_root).unwrap();
    fs::write(
        lecture_root.join("01_바이브코딩과_스펙기반코딩.md"),
        "# 바이브 코딩 개요\n- `SKILL.md` 와 `CLAUDE.md` 규칙을 적용합니다.\n## 과제 안내\n- `PRD.md` 와 **핵심 지도** 를 제출합니다.\n",
    )
    .unwrap();
    fs::write(
        lecture_root.join("02_AI_코딩도구_설정_PRD.md"),
        "# 컨텍스트 아키텍처\n- `SKILL.md` 와 `CLAUDE.md` 및 `.env` 격리를 함께 검증합니다.\n",
    )
    .unwrap();

    let (json_p, html_p, bundle_json) = compile_generic_studio_bundle(
        &lecture_root,
        &lecture_root,
        &map_out,
        Some("AI 에이전트 강의 지도"),
    )
    .unwrap();
    assert!(json_p.is_file(), "cartea.map.json must be written");
    assert!(html_p.is_file(), "index.latest.html must be written automatically");
    let html_txt = fs::read_to_string(&html_p).unwrap();
    assert!(
        html_txt.contains("id=\"graphCanvas\"") && html_txt.contains("Cartea Studio v0.2.1"),
        "Generic folder build must emit the official Dark-Canvas Cartea Studio graph viewer"
    );
    let bval = parse_json(&bundle_json).unwrap();
    assert_eq!(bval.get("stats").unwrap().get_i64("sheets"), 2, "Output subfolder must not self-ingest");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn neuron_synapse_14_map_and_bbb_quarantine_enforcement() {
    let exe = env!("CARGO_BIN_EXE_cartea");
    let tmp = env::temp_dir().join("cartea_v3_synapse_bbb_test");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    // 1. Initialize spine s-00 -> module m-03 -> module m-08 + observation q-02 + sealed q-01 via CLI
    let run_cli = |args: &[&str]| -> std::process::Output {
        Command::new(exe)
            .args(args)
            .current_dir(&tmp)
            .output()
            .expect("run cartea cli")
    };

    let out_s0 = run_cli(&[
        "init-map",
        "--dir", "s-00-spine",
        "--id", "s-00-spine",
        "--role", "blueprint",
        "--partition", "core_spine",
        "--synapse-mode", "open",
        "--provides", "spine.commit_key@1,spine.entity_id@1",
    ]);
    assert!(out_s0.status.success(), "s-00 init failed: {}", String::from_utf8_lossy(&out_s0.stderr));

    let out_m3 = run_cli(&[
        "init-map",
        "--dir", "m-03-ballistics",
        "--id", "m-03-ballistics",
        "--role", "blueprint",
        "--partition", "independent_module",
        "--synapse-mode", "open",
        "--consumes", "spine.commit_key@1",
        "--provides", "ballistics.resolve_hit@1",
    ]);
    assert!(out_m3.status.success());

    let out_m8 = run_cli(&[
        "init-map",
        "--dir", "m-08-godot-ui",
        "--id", "m-08-godot-ui",
        "--role", "blueprint",
        "--partition", "independent_module",
        "--synapse-mode", "open",
        "--consumes", "ballistics.resolve_hit@1",
    ]);
    assert!(out_m8.status.success());

    let out_q2 = run_cli(&[
        "init-map",
        "--dir", "q-02-social-lab",
        "--id", "q-02-social-lab",
        "--role", "social_trend_lab",
        "--partition", "contamination_quarantine",
        "--synapse-mode", "gated_observation",
        "--consumes", "ballistics.resolve_hit@1",
        "--book-links", "./book_links.json",
    ]);
    assert!(out_q2.status.success());

    let out_q1 = run_cli(&[
        "init-map",
        "--dir", "q-01-sealed-rea",
        "--id", "q-01-sealed-rea",
        "--role", "bbb_sealed",
        "--partition", "contamination_quarantine",
        "--synapse-mode", "bbb_sealed",
    ]);
    assert!(out_q1.status.success());
    fs::write(tmp.join("q-01-sealed-rea").join("forbidden_raw.md"), "# Raw Decompile").unwrap();

    // 2. Re-compile m-03 and verify synapse contracts survive compile (P0 #2 regression test)
    let recomp = run_cli(&["compile", "--dir", "m-03-ballistics"]);
    assert!(recomp.status.success());
    let m3_anchor = fs::read_to_string(tmp.join("m-03-ballistics").join("cartea.anchor.json")).unwrap();
    assert!(m3_anchor.contains("ballistics.resolve_hit@1"));
    assert!(m3_anchor.contains("spine.commit_key@1"));

    // 3. BBB blocks direct discover/query/generic-scan of q-01-sealed-rea
    assert!(discover_relative_layout(&tmp, Some("q-01-sealed-rea"), None).is_err());
    assert!(compile_generic_map_in_root(&tmp.join("q-01-sealed-rea"), None).is_err());

    // Generic scan on parent tmp must NOT vacuum up q-01-sealed-rea/forbidden_raw.md
    fs::write(tmp.join("root_readme.md"), "# Root Overview\n- `StrataArk` overview\n").unwrap();
    let (_, root_gen) = compile_generic_map_in_root(&tmp, None).unwrap();
    assert!(!root_gen.contains("forbidden_raw.md"), "BBB sealed child dir must never be vacuumed by generic scan");

    // 4. Atlas v3 hides q-01 from maps[], reports sealed_count == 1, and builds synapse_graph
    let atlas_txt = build_atlas_index_json(&tmp).unwrap();
    let atlas_val = parse_json(&atlas_txt).unwrap();
    assert_eq!(atlas_val.get_str("atlas_protocol"), "cartea-multi-atlas-v3");
    assert_eq!(atlas_val.get_i64("sealed_count"), 1);
    assert_eq!(atlas_val.get_i64("map_count"), 4);
    assert!(!atlas_txt.contains("q-01-sealed-rea"));

    // 5. Synapse trace from s-00-spine reaches m-03 (depth 1, direct) and m-08 + q-02 (depth 2, possible)
    let trace_txt = trace_synapse_json(&tmp, "s-00-spine").unwrap();
    assert!(trace_txt.contains("\"map_id\":\"m-03-ballistics\"") && trace_txt.contains("\"certainty\":\"direct\""));
    assert!(trace_txt.contains("\"map_id\":\"m-08-godot-ui\"") && trace_txt.contains("\"certainty\":\"possible\""));
    assert!(trace_txt.contains("\"map_id\":\"q-02-social-lab\"") && trace_txt.contains("\"synapse_type\":\"observe\""));

    // 6. Corrupted anchor fails closed
    fs::write(tmp.join("m-08-godot-ui").join("cartea.anchor.json"), "{broken_json").unwrap();
    assert!(discover_relative_layout(&tmp, Some("m-08-godot-ui"), None).is_err());
    assert!(build_atlas_index_json(&tmp).is_err());

    let _ = fs::remove_dir_all(&tmp);
}
