#![forbid(unsafe_code)]

use cartea_standalone::generic_map::compile_generic_map_in_root;
use cartea_standalone::json_min::{json_escape, parse_json};
use cartea_standalone::STANDALONE_ENGINE_DESC;
use std::env;
use std::path::{Component, Path, PathBuf};
use std::process;

fn validate_out_subpath(raw: &str) -> Result<PathBuf, String> {
    let unified = raw.trim().replace('\\', "/");
    if unified.is_empty() {
        return Ok(PathBuf::from("cartea.map.json"));
    }
    if unified.starts_with('/') || unified.contains(':') {
        return Err("RELATIVE_OUTPUT_REQUIRED: --out must be a relative path inside the given root directory".to_string());
    }
    let mut out = PathBuf::new();
    for seg in unified.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err("PARENT_TRAVERSAL_BLOCKED: '..' is forbidden in --out".to_string());
        }
        if seg.starts_with('.') {
            return Err("HIDDEN_OUTPUT_BLOCKED: dot-prefixed segments are forbidden in --out".to_string());
        }
        out.push(seg);
    }
    if out.as_os_str().is_empty() {
        Ok(PathBuf::from("cartea.map.json"))
    } else {
        Ok(out)
    }
}

fn rel_display(root: &Path, target: &Path) -> String {
    if let Ok(r) = target.strip_prefix(root) {
        let parts: Vec<String> = r
            .components()
            .filter_map(|c| match c {
                Component::Normal(s) => Some(s.to_string_lossy().to_string()),
                _ => None,
            })
            .collect();
        if !parts.is_empty() {
            return format!("./{}", parts.join("/"));
        }
    }
    "./cartea.map.json".to_string()
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!(
            "{}\nUsage: cartea-standalone <ROOT_DIR> [--out <REL_JSON_IN_ROOT>] [--stdout]",
            STANDALONE_ENGINE_DESC
        );
        process::exit(if args.is_empty() { 2 } else { 0 });
    }

    let mut root_arg: Option<String> = None;
    let mut out_arg: Option<String> = None;
    let mut print_stdout = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" | "--dir" if i + 1 < args.len() => {
                root_arg = Some(args[i + 1].clone());
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_arg = Some(args[i + 1].clone());
                i += 2;
            }
            "--stdout" => {
                print_stdout = true;
                i += 1;
            }
            val if !val.starts_with("--") && root_arg.is_none() => {
                root_arg = Some(val.to_string());
                i += 1;
            }
            other => {
                eprintln!("Unknown argument: {}", other);
                process::exit(2);
            }
        }
    }

    let Some(root_raw) = root_arg else {
        eprintln!("Missing <ROOT_DIR>. Usage: cartea-standalone <ROOT_DIR> [--out <REL_JSON_IN_ROOT>]");
        process::exit(2);
    };

    let out_rel = match out_arg {
        Some(ref raw_o) => match validate_out_subpath(raw_o) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },
        None => None,
    };

    let root_path = PathBuf::from(&root_raw);
    match compile_generic_map_in_root(&root_path, out_rel.as_deref()) {
        Ok((written_file, json_text)) => {
            if print_stdout {
                print!("{}", json_text);
            } else {
                let canon_r = std::fs::canonicalize(&root_path).unwrap_or(root_path);
                let rel_out = rel_display(&canon_r, &written_file);
                let (root_sha, sheets_n, nodes_n, edges_n) = parse_json(&json_text)
                    .ok()
                    .map(|v| {
                        let st = v.get("stats");
                        (
                            v.get_str("root_sha256").to_string(),
                            st.map(|s| s.get_i64("sheets")).unwrap_or(0),
                            st.map(|s| s.get_i64("nodes")).unwrap_or(0),
                            st.map(|s| s.get_i64("edges")).unwrap_or(0),
                        )
                    })
                    .unwrap_or_default();
                println!(
                    "{{\"status\":\"ok\",\"out\":\"{}\",\"root_sha256\":\"{}\",\"sheets\":{},\"nodes\":{},\"edges\":{}}}",
                    json_escape(&rel_out),
                    json_escape(&root_sha),
                    sheets_n,
                    nodes_n,
                    edges_n
                );
            }
        }
        Err(e) => {
            eprintln!("{}", e);
            process::exit(1);
        }
    }
}
