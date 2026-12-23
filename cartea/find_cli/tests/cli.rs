//! cartea-find 시험 — 실제 실행 파일을 돌려 본다 (임시 폴더 · 손으로 쓴 작은 지도).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::io::Write;

const EXE: &str = env!("CARGO_BIN_EXE_cartea-find");

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("cartea_find_test_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

/// 문서 둘 + 바깥 비밀 하나 + 지도
fn fixture(name: &str) -> (PathBuf, PathBuf) {
    let base = tmp(name);
    let root = base.join("root");
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(base.join("secret.md"), "# 비밀\n바깥비밀낱말 여기\n").unwrap();
    fs::write(root.join("docs/policy.md"), "# 운영 정책\n머리말\n## 환불 규정\n주문 후 7일 안에 환불합니다.\n환불 규정은 카트레아에 적힘.\n## 배송\n택배로 보냅니다.\n").unwrap();
    fs::write(root.join("docs/faq.md"), "# 자주 묻는 것\n## 결제\n카드 결제는 카트레아 연동으로 합니다.\n").unwrap();
    // 지문이 비어 있으면 「지도와 같은 글」로 본다 (시험이 어느 운영 체제에서나 돌게)
    let (s1, s2) = ("", "");
    let map = format!(
        r#"{{"format":"cartea-generic-map-v1","engine":"test","root_sha256":"x","stats":{{}},
"sheets":[{{"sheet_no":1,"sheet_id":"SH-0001","rel_path":"docs/policy.md","sha256":"{s1}"}},
          {{"sheet_no":2,"sheet_id":"SH-0002","rel_path":"docs/faq.md","sha256":"{s2}"}},
          {{"sheet_no":3,"sheet_id":"SH-0003","rel_path":"../secret.md","sha256":""}}],
"nodes":[{{"id":"SH-0001","kind":"sheet","label":"docs/policy.md","sheet_no":1,"line_start":1,"line_end":7}},
         {{"id":"SEC-0001-01","kind":"section","label":"운영 정책","sheet_no":1,"line_start":1,"line_end":2}},
         {{"id":"SEC-0001-02","kind":"section","label":"환불 규정","sheet_no":1,"line_start":3,"line_end":5}},
         {{"id":"SEC-0001-03","kind":"section","label":"배송","sheet_no":1,"line_start":6,"line_end":7}},
         {{"id":"SH-0002","kind":"sheet","label":"docs/faq.md","sheet_no":2,"line_start":1,"line_end":3}},
         {{"id":"SEC-0002-01","kind":"section","label":"자주 묻는 것","sheet_no":2,"line_start":1,"line_end":1}},
         {{"id":"SEC-0002-02","kind":"section","label":"결제","sheet_no":2,"line_start":2,"line_end":3}},
         {{"id":"TERM-A","kind":"term","label":"카트레아","sheet_no":1,"line_start":0,"line_end":0,"aliases":["카트레아"]}}],
"edges":[{{"source":"SEC-0001-02","target":"TERM-A","relation":"MENTIONS_TERM"}},
         {{"source":"SEC-0002-02","target":"TERM-A","relation":"MENTIONS_TERM"}},
         {{"source":"SH-0001","target":"SEC-0001-01","relation":"CONTAINS_SECTION"}}]}}"#
    );
    fs::write(root.join("cartea.map.json"), map).unwrap();
    (base, root)
}

fn run(args: &[&str], stdin: Option<&str>) -> Output {
    let mut c = Command::new(EXE);
    c.args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::piped());
    let mut ch = c.spawn().unwrap();
    if let Some(s) = stdin {
        ch.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    } else {
        drop(ch.stdin.take());
    }
    ch.wait_with_output().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn finds_plain_korean_in_section_with_line_range() {
    let (_b, root) = fixture("plain");
    let o = run(&["--root", root.to_str().unwrap(), "환불 규정 며칠"], None);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let s = out(&o);
    let first = s.lines().find(|l| l.starts_with("1. ")).unwrap();
    assert!(first.contains("docs/policy.md:3-5"), "{}", s);
    assert!(first.contains("환불 규정"), "{}", s);
}

#[test]
fn neighbour_via_map_term_in_other_doc() {
    let (_b, root) = fixture("near");
    let o = run(&["--root", root.to_str().unwrap(), "--top", "1", "--near", "2", "환불 규정 카트레아"], None);
    let s = out(&o);
    assert!(s.contains("↳ docs/faq.md:2-3"), "{}", s);
    assert!(s.contains("카트레아"), "{}", s);
}

#[test]
fn outside_root_is_never_read() {
    let (_b, root) = fixture("outside");
    let o = run(&["--root", root.to_str().unwrap(), "--json", "바깥비밀낱말"], None);
    let s = out(&o);
    assert!(o.status.success());
    assert!(s.contains("\"skipped\":1"), "{}", s);
    assert!(s.contains("\"hits\":[]"), "{}", s);
    assert!(!s.contains("secret.md\",\"title"), "{}", s);
}

#[cfg(unix)]
#[test]
fn symlink_escape_is_skipped() {
    let (base, root) = fixture("link");
    std::os::unix::fs::symlink(base.join("secret.md"), root.join("docs/link.md")).unwrap();
    let m = fs::read_to_string(root.join("cartea.map.json")).unwrap().replace("../secret.md", "docs/link.md");
    fs::write(root.join("cartea.map.json"), m).unwrap();
    let s = out(&run(&["--root", root.to_str().unwrap(), "--json", "바깥비밀낱말"], None));
    assert!(s.contains("\"skipped\":1") && s.contains("\"hits\":[]"), "{}", s);
}

#[test]
fn stale_doc_is_flagged() {
    let (_b, root) = fixture("stale");
    fs::write(root.join("docs/faq.md"), "# 자주 묻는 것\n## 결제\n카드 결제는 카트레아 연동으로 합니다.\n덧붙인 줄 새말씀\n").unwrap();
    let m = fs::read_to_string(root.join("cartea.map.json")).unwrap().replacen("\"rel_path\":\"docs/faq.md\",\"sha256\":\"\"", "\"rel_path\":\"docs/faq.md\",\"sha256\":\"00ff\"", 1);
    fs::write(root.join("cartea.map.json"), m).unwrap();
    let s = out(&run(&["--root", root.to_str().unwrap(), "--json", "새말씀"], None));
    assert!(s.contains("\"stale\":1"), "{}", s);
    assert!(s.contains("\"stale\":true"), "{}", s);
}

#[test]
fn open_prints_only_that_range_and_only_map_docs() {
    let (_b, root) = fixture("open");
    let s = out(&run(&["--root", root.to_str().unwrap(), "--open", "docs/policy.md:3-4"], None));
    assert!(s.contains("3│ ## 환불 규정") && s.contains("4│ 주문 후 7일") && !s.contains("5│"), "{}", s);
    let o = run(&["--root", root.to_str().unwrap(), "--open", "cartea.map.json:1-2"], None);
    assert_eq!(o.status.code(), Some(1));
    let o = run(&["--root", root.to_str().unwrap(), "--open", "../secret.md"], None);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn branches_and_contract_json() {
    let (_b, root) = fixture("branch");
    let s = out(&run(&["--root", root.to_str().unwrap(), "--json", "환불 규정 | 택배 배송"], None));
    assert!(s.starts_with("{\"contract\":\"cartea-find/adapter-1\""), "{}", s);
    assert_eq!(s.matches("\"query\":").count(), 2, "{}", s);
    let c = out(&run(&["--contract"], None));
    assert!(c.contains("\"contract\":\"cartea-find/adapter-1\"") && c.contains("JSON Lines"));
}

#[test]
fn bundle_from_stdin_with_excerpt_and_budget() {
    let docs = "{\"name\":\"x#0\",\"title\":\"엑스\",\"text\":\"첫 줄\\n결재 문은 통과 표가 있어야 열립니다\\n끝 줄\"}\n{\"name\":\"y#0\",\"text\":\"관계 없는 글\"}\n";
    let o = run(&["--docs", "-", "--json", "--show", "lines", "결재 문 통과 표"], Some(docs));
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let s = out(&o);
    assert!(s.contains("\"name\":\"x#0\"") && s.contains("\"title\":\"엑스\""), "{}", s);
    assert!(s.contains("\"excerpt\":[\"결재 문은 통과 표가 있어야 열립니다\"]"), "{}", s);
    let long = format!("{{\"name\":\"a\",\"text\":\"{}\"}}\n{{\"name\":\"b\",\"text\":\"{}\"}}\n", "결재 결재 ".repeat(200), "결재 ".repeat(200));
    let s = out(&run(&["--docs", "-", "--json", "--show", "full", "--budget", "500", "결재"], Some(&long)));
    assert!(s.contains("\"cut\":1"), "{}", s);
}

#[test]
fn control_characters_are_cleaned() {
    let docs = "{\"name\":\"e\",\"text\":\"위험한 \\u001b[2J 글자 \\u202e 뒤집기 낱말\"}\n";
    let s = out(&run(&["--docs", "-", "--show", "lines", "위험한 글자"], Some(docs)));
    assert!(!s.contains('\u{1b}') && !s.contains('\u{202e}'), "{:?}", s);
}

#[test]
fn wrong_map_format_fails_cleanly() {
    let base = tmp("badmap");
    fs::write(base.join("cartea.map.json"), "{\"format\":\"other\"}").unwrap();
    let o = run(&["--root", base.to_str().unwrap(), "아무 말"], None);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("MAP_FORMAT"));
}

#[test]
fn eval_scores_questions() {
    let (_b, root) = fixture("eval");
    let q = root.join("q.json");
    fs::write(&q, "{\"questions\":[{\"id\":\"a\",\"q\":\"환불은 며칠 안에?\",\"keys\":[\"7일 안에 환불\"]},{\"id\":\"n\",\"q\":\"타로 카드 기능\",\"keys\":[]}]}").unwrap();
    let s = out(&run(&["--root", root.to_str().unwrap(), "--eval", q.to_str().unwrap(), "--json", "--show", "lines"], None));
    assert!(s.contains("\"positive\":1") && s.contains("\"in_answer\":1") && s.contains("\"absent\":[1,1]"), "{}", s);
}

#[test]
fn usage_and_bad_option() {
    assert_eq!(run(&[], None).status.code(), Some(2));
    assert_eq!(run(&["--nope"], None).status.code(), Some(2));
    assert_eq!(run(&["--top", "0", "x"], None).status.code(), Some(2));
}
