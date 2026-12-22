use pioneer_sec_audit::{
    ensure_standard_gitignore, resolve_sandboxed_path, scan_directory, scan_text_content, Finding,
};
use std::env;
use std::fs;
use std::path::PathBuf;

fn make_temp_sandbox(tag: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("pioneer_redteam_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp sandbox");
    dir
}

#[test]
fn redteam_stage1_detects_secret_tokens_and_os_paths() {
    let mut findings: Vec<Finding> = Vec::new();
    let sample_token = format!("{}{}", "ghp_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4");
    let sample_path = format!("{}{}{}", "C:\\", "Users\\", "alice_dev\\project\\secret.txt");
    let payload = format!("const KEY: &str = \"{}\";\n// path: {}\n", sample_token, sample_path);

    scan_text_content("src/config.rs", "rs", &payload, Some("alice_dev"), &mut findings);
    assert!(findings.iter().any(|f| f.rule_id == "SEC-KEY-001"), "Must catch leaked PAT");
    assert!(findings.iter().any(|f| f.rule_id == "SEC-PATH-001"), "Must catch OS account path");
}

#[test]
fn redteam_stage1_blocks_static_public_database_and_sourcemaps() {
    let sb = make_temp_sandbox("bulk_scrape");
    ensure_standard_gitignore(&sb).expect("write gitignore");
    fs::create_dir_all(sb.join("public")).unwrap();
    fs::write(sb.join("public").join("users.sqlite3"), b"SQLite format 3").unwrap();
    fs::write(sb.join("public").join("app.js.map"), b"{}").unwrap();

    let rep = scan_directory(&sb, false).expect("scan");
    let bulk_hits = rep.findings.iter().filter(|f| f.rule_id == "SEC-BULK-001").count();
    let _ = fs::remove_dir_all(&sb);
    assert_eq!(bulk_hits, 2, "Must block raw sqlite and sourcemap files inside public/");
}

#[test]
fn redteam_stage2_and_6_catches_sqli_format_and_wildcard_mcp_bind() {
    let mut findings: Vec<Finding> = Vec::new();
    let bad_rs = r#"
        fn bad_query(id: &str) {
            let q = format!("SELECT * FROM accounts WHERE id = {}", id);
            let addr = "0.0.0.0:9000";
        }
    "#;
    scan_text_content("src/db_api.rs", "rs", bad_rs, None, &mut findings);
    assert!(findings.iter().any(|f| f.rule_id == "SEC-SQL-001"), "Must catch dynamic SQL format!");
    assert!(findings.iter().any(|f| f.rule_id == "SEC-MCP-001"), "Must catch 0.0.0.0 wildcard bind");
}

#[test]
fn redteam_stage6_blocks_mcp_path_traversal_escape() {
    let sb = make_temp_sandbox("mcp_sandbox");
    let inner = sb.join("safe_workspace");
    fs::create_dir_all(&inner).unwrap();
    let outside_secret = sb.join("outside_secret.env");
    fs::write(&outside_secret, "SECRET=1").unwrap();

    let escape_attempt = PathBuf::from("..").join("outside_secret.env");
    let res = resolve_sandboxed_path(&inner, &escape_attempt);
    let _ = fs::remove_dir_all(&sb);
    assert!(res.is_err(), "MCP path traversal outside workspace root must be rejected");
}

#[test]
fn clean_compliant_workspace_passes_with_zero_findings() {
    let sb = make_temp_sandbox("clean_pass");
    ensure_standard_gitignore(&sb).unwrap();
    fs::write(sb.join(".env.example"), "APP_PORT=8080\nAPI_KEY=\n").unwrap();
    fs::create_dir_all(sb.join("src")).unwrap();
    fs::write(
        sb.join("src").join("main.rs"),
        "fn main() { let bind = \"127.0.0.1:8080\"; println!(\"{}\", bind); }\n",
    )
    .unwrap();

    let rep = scan_directory(&sb, false).unwrap();
    let _ = fs::remove_dir_all(&sb);
    assert!(rep.passed(), "Compliant Pure Rust workspace must pass with 0 findings");
}

#[test]
fn catches_second_os_path_after_placeholder_on_same_line_and_non_utf8() {
    let mut findings: Vec<Finding> = Vec::new();
    let real_leak = format!("example C:\\Users\\<user>\\ok then {}{}{}", "C:\\", "Users\\", "bob_real\\leak.ron");
    scan_text_content("data/defs.ron", "ron", &real_leak, None, &mut findings);
    assert!(
        findings.iter().any(|f| f.rule_id == "SEC-PATH-001"),
        "Scanner must inspect every path occurrence on a line, not stop after first <user> placeholder"
    );

    let sb = make_temp_sandbox("non_utf8_ron");
    ensure_standard_gitignore(&sb).unwrap();
    fs::write(sb.join("bad.ron"), [0xFFu8, 0xFE, 0x00, 0x81]).unwrap();
    let rep = scan_directory(&sb, false).unwrap();
    let _ = fs::remove_dir_all(&sb);
    assert!(rep.findings.iter().any(|f| f.rule_id == "SEC-UTF8-001"));
}
