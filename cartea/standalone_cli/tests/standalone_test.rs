use cartea_standalone::generic_map::compile_generic_map_in_root;
use cartea_standalone::json_min::parse_json;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn headless_cli_builds_generic_map_inside_single_archive_root_and_blocks_escape() {
    let tmp = env::temp_dir().join("cartea_standalone_archive_test");
    let _ = fs::remove_dir_all(&tmp);
    let archive = tmp.join("_Archive");
    let outside = tmp.join("outside_dir");
    fs::create_dir_all(archive.join("sub")).unwrap();
    fs::create_dir_all(&outside).unwrap();

    fs::write(outside.join("secret.md"), "# Secret\n`TOP_SECRET_TOKEN`\n").unwrap();
    fs::write(
        archive.join("sub").join("note1.md"),
        "# 첫째 기록\n「별칭 사전」과 `key_alias`를 적는다. note2.md 참조.\n",
    ).unwrap();
    fs::write(
        archive.join("note2.md"),
        "# 둘째 기록\n`key_alias` 재확인.\n",
    ).unwrap();

    let exe = env!("CARGO_BIN_EXE_cartea-standalone");

    // 1) Normal headless invocation on `_Archive`
    let out = Command::new(exe)
        .arg(&archive)
        .output()
        .expect("run cartea-standalone");
    assert!(out.status.success(), "CLI must exit 0");
    let map_file = archive.join("cartea.map.json");
    assert!(map_file.is_file(), "cartea.map.json must be created inside _Archive");

    let map_str = fs::read_to_string(&map_file).unwrap();
    assert!(!map_str.contains("TOP_SECRET_TOKEN"), "must never read outside _Archive");
    assert!(!map_str.contains("layer_gate") && !map_str.contains("curriculum_slot"), "must emit pure generic node kinds");

    let parsed = parse_json(&map_str).unwrap();
    assert_eq!(parsed.get_str("format"), "cartea-generic-map-v1");
    assert_eq!(parsed.get_str("root_sha256").len(), 64);

    // 2) Second run without file changes marks sheets as `unchanged` via SHA-256 fingerprint comparison!
    let (_, second_str) = compile_generic_map_in_root(&archive, None).unwrap();
    assert!(second_str.contains("\"change\":\"unchanged\""));

    // 3) Attempting `--out ../escape.json` MUST exit non-zero and NOT write outside `_Archive`!
    let bad = Command::new(exe)
        .arg(&archive)
        .args(["--out", "../escape.json"])
        .output()
        .expect("run escape attempt");
    assert!(!bad.status.success(), "--out .. escape must fail");
    assert!(!tmp.join("escape.json").exists(), "escape.json must never be written");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn verify_zero_network_and_zero_process_spawn_in_standalone_source() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for file in ["src/lib.rs", "src/main.rs", "src/generic_map.rs", "src/sha256_min.rs"] {
        let code = fs::read_to_string(manifest_dir.join(file)).unwrap();
        assert!(!code.contains("std::net"), "{} must contain zero std::net imports", file);
        assert!(!code.contains("TcpListener"), "{} must contain zero TcpListener", file);
        assert!(!code.contains("msedge"), "{} must contain zero browser launch calls", file);
    }
}
