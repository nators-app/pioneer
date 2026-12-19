use gamebook_graphify::json_min::{json_escape, parse_json, JsonVal};
use gamebook_graphify::{
    discover_relative_layout_with_source, normalize_relative_input, to_relative_posix_path,
    DiscoveredLayout, KnowledgeGraph,
};
use std::env;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

fn generate_session_csrf_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xA5A5_5A5A_F0F0_0F0F);
    let mut z = nanos ^ ((process::id() as u64).wrapping_mul(0x9E3779B97F4A7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    let hi = z ^ (z >> 31);
    let lo = hi.wrapping_mul(0xD6E8FEB86659FD93).rotate_left(19);
    format!("{:016x}{:016x}", hi, lo)
}

fn resolve_layout(dir_hint: Option<&str>, src_hint: Option<&str>) -> Result<DiscoveredLayout, String> {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let env_dir = env::var("GRAPHIFY_DIR").ok();
    let env_src = env::var("GRAPHIFY_SOURCE").ok();
    let eff_dir = dir_hint.or(env_dir.as_deref());
    let eff_src = src_hint.or(env_src.as_deref());
    let exe = env::current_exe().ok();
    discover_relative_layout_with_source(&cwd, eff_dir, eff_src, exe.as_deref())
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
        "{{\"mode\":\"{}\",\"graph_dir_rel\":\"{}\",\"schema_rel\":{},\"slots_rel\":{},\"compiled_graph_rel\":{}}}",
        json_escape(&l.mode),
        json_escape(&l.graph_dir_rel),
        sc,
        sl,
        cg
    )
}

fn write_anchor_file(graph_dir: &PathBuf, custom_source_rel_from_graph: Option<&str>) -> Result<(), String> {
    let mut sources = Vec::new();
    if let Some(custom) = custom_source_rel_from_graph {
        sources.push(format!("\"{}\"", json_escape(custom)));
    }
    if let Ok(existing_txt) = fs::read_to_string(graph_dir.join("graphify.anchor.json")) {
        if let Ok(val) = parse_json(&existing_txt) {
            if let Some(arr) = val.get("source_dirs_rel").and_then(|v| v.as_arr()) {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        let q = format!("\"{}\"", json_escape(s));
                        if !sources.contains(&q) && s != ".." && s != "./_builtin_sources" {
                            sources.push(q);
                        }
                    }
                }
            }
        }
    }
    sources.push("\"..\"".to_string());
    sources.push("\"./_builtin_sources\"".to_string());

    let anchor_json = format!(
        "{{\n  \"anchor_type\": \"gamebook-graphify-root\",\n  \"protocol_version\": \"V.0.0.04\",\n  \"output_dir_rel\": \".\",\n  \"source_dirs_rel\": [\n    {}\n  ],\n  \"latest_graph_rel\": \"./graph.latest.json\",\n  \"latest_report_rel\": \"./GRAPH_REPORT.latest.md\",\n  \"latest_html_rel\": \"./index.latest.html\",\n  \"builtin_sources_rel\": \"./_builtin_sources\",\n  \"gui_launcher_rel\": \"./00_지도구축_스튜디오_실행.cmd\"\n}}\n",
        sources.join(",\n    ")
    );
    fs::write(graph_dir.join("graphify.anchor.json"), anchor_json).map_err(|e| e.to_string())
}

fn build_agent_entry_json(ver: &str) -> String {
    format!(
        "{{\n  \"protocol\": \"gamebook-graphify-relative-v4\",\n  \"schema_version\": \"{}\",\n  \"folder_rename_safe\": true,\n  \"self_contained_sources\": \"./_builtin_sources\",\n  \"external_relative_source_supported\": true,\n  \"gui_studio_supported\": true,\n  \"note\": \"Both THIS folder and any external data source folder work purely via relative paths. Double-click 00_지도구축_스튜디오_실행.cmd or run 'gamebook-graphify gui' for the live 0-100% progress GUI studio.\",\n  \"relative_entrypoints\": {{\n    \"anchor\": \"./graphify.anchor.json\",\n    \"gui_launcher\": \"./00_지도구축_스튜디오_실행.cmd\",\n    \"builtin_schema\": \"./_builtin_sources/schema.builtin.json\",\n    \"builtin_slots\": \"./_builtin_sources/slots.builtin.json\",\n    \"ingested_uploads_ledger\": \"./_builtin_sources/ingested_uploads.json\",\n    \"latest_graph_json\": \"./graph.latest.json\",\n    \"latest_report_md\": \"./GRAPH_REPORT.latest.md\",\n    \"latest_interactive_html\": \"./index.latest.html\"\n  }},\n  \"agent_cli_examples\": [\n    \"gamebook-graphify gui --dir ../<GRAPH_FOLDER>\",\n    \"gamebook-graphify discover --dir ../<GRAPH_FOLDER>\",\n    \"gamebook-graphify compile --dir ../<GRAPH_FOLDER> --source ../<EXTERNAL_DATA_FOLDER>\",\n    \"gamebook-graphify set-source --dir ../<GRAPH_FOLDER> --source ../../<NEW_DATA_FOLDER>\",\n    \"gamebook-graphify query-node ITEM_DATA --dir ../<GRAPH_FOLDER>\"\n  ],\n  \"zero_config_mcp\": {{\n    \"command\": \"gamebook-graphify\",\n    \"args\": [\"mcp\"],\n    \"tool_argument_example\": {{\"relative_dir\": \"../<GRAPH_FOLDER>\", \"source_rel\": \"../<OPTIONAL_DATA_FOLDER>\"}}\n  }}\n}}\n",
        json_escape(ver)
    )
}

fn set_external_source(dir_hint: Option<&str>, src_raw: &str) -> Result<(), String> {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let canon_cwd = fs::canonicalize(&cwd).map_err(|e| e.to_string())?;
    let dir_rel = normalize_relative_input(dir_hint.unwrap_or("."))?;
    let src_rel = normalize_relative_input(src_raw)?;
    let graph_dir = fs::canonicalize(canon_cwd.join(dir_rel))
        .map_err(|_| "Target graph directory does not exist".to_string())?;
    let src_dir = fs::canonicalize(canon_cwd.join(src_rel))
        .map_err(|_| "Target source directory does not exist".to_string())?;

    let rel_from_graph = to_relative_posix_path(&graph_dir, &src_dir);
    write_anchor_file(&graph_dir, Some(&rel_from_graph))?;
    println!(
        "[OK] Registered relative data source '{}' inside '{}/graphify.anchor.json'",
        rel_from_graph,
        to_relative_posix_path(&canon_cwd, &graph_dir)
    );
    Ok(())
}

fn compile_outputs_internal(
    dir_hint: Option<&str>,
    src_hint: Option<&str>,
) -> Result<(KnowledgeGraph, DiscoveredLayout, usize), String> {
    let layout = resolve_layout(dir_hint, src_hint)?;
    let graph = KnowledgeGraph::load_from_layout(&layout)?;
    let out_dir = &layout.graph_dir;
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;

    // Non-destructive backup of previous graph.latest.json into .Old/graph.prev.json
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
        let cwd = env::current_dir().ok()?;
        let norm = normalize_relative_input(raw).ok()?;
        let canon_src = fs::canonicalize(cwd.join(norm)).ok()?;
        Some(to_relative_posix_path(out_dir, &canon_src))
    });
    write_anchor_file(out_dir, custom_src_rel.as_deref())?;

    let ver = if graph.promotion.current_version.is_empty() {
        "V.0.0.02".to_string()
    } else {
        graph.promotion.current_version.clone()
    };

    let g_json = graph.to_graphify_json();
    let g_md = graph.to_markdown_report();
    let g_html = graph.to_interactive_html();

    fs::write(out_dir.join("AGENT_ENTRY.json"), build_agent_entry_json(&ver))
        .map_err(|e| e.to_string())?;
    fs::write(out_dir.join("graph.latest.json"), &g_json).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("GRAPH_REPORT.latest.md"), &g_md).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("index.latest.html"), &g_html).map_err(|e| e.to_string())?;

    let ingested_cnt = graph
        .nodes
        .iter()
        .filter(|n| n.kind == "ingested_upload")
        .count();
    Ok((graph, layout, ingested_cnt))
}

fn compile_outputs(dir_hint: Option<&str>, src_hint: Option<&str>) -> Result<(), String> {
    let (graph, layout, ingested_cnt) = compile_outputs_internal(dir_hint, src_hint)?;
    println!(
        "[OK] gamebook-graphify compiled {} nodes ({} ingested uploads), {} edges (source mode: {}, graph dir: '{}')",
        graph.nodes.len(),
        ingested_cnt,
        graph.edges.len(),
        layout.mode,
        layout.graph_dir_rel
    );
    Ok(())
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

fn parse_query_param(query: &str, key: &str) -> Option<String> {
    let prefix = format!("{}=", key);
    for kv in query.split('&') {
        if let Some(val) = kv.strip_prefix(&prefix) {
            return Some(percent_decode(val));
        }
    }
    None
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
        // Try frameless Windows 11 Edge desktop app mode first, fallback to default browser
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

fn run_http_server(
    default_dir: Option<&str>,
    default_src: Option<&str>,
    port: u16,
    gui_mode: bool,
    auto_open: bool,
) -> i32 {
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
    let csrf_token = generate_session_csrf_token();

    println!(
        "[OK] gamebook-graphify {} listening on {}",
        if gui_mode { "GUI Studio" } else { "read-only loopback API" },
        url
    );
    let _ = io::stdout().flush();

    if gui_mode && auto_open {
        launch_desktop_studio_window(&url);
    }

    for stream_res in listener.incoming() {
        let Ok(mut stream) = stream_res else { continue };
        let mut buf = [0u8; 8192];
        let Ok(n) = stream.read(&mut buf) else { continue };
        if n == 0 {
            continue;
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
        let q_dir = parse_query_param(query_part, "dir");
        let q_src = parse_query_param(query_part, "source");
        let eff_dir = q_dir.as_deref().or(default_dir);
        let eff_src = q_src.as_deref().or(default_src);

        let (status, content_type, body) = if gui_mode
            && method == "GET"
            && (path_part == "/" || path_part == "/index.html")
        {
            match resolve_layout(eff_dir, eff_src).and_then(|l| KnowledgeGraph::load_from_layout(&l))
            {
                Ok(g) => (
                    "200 OK",
                    "text/html; charset=utf-8",
                    g.to_interactive_html_with_token(Some(&csrf_token)),
                ),
                Err(e) => (
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    format!("Graph load error: {}", e),
                ),
            }
        } else if gui_mode && method == "POST" && path_part == "/api/v1/build" {
            let supplied_tok = extract_header_value(&req_text, "x-graphify-token").unwrap_or("");
            if supplied_tok != csrf_token {
                (
                    "403 Forbidden",
                    "application/json; charset=utf-8",
                    "{\"error\":\"CSRF_TOKEN_MISMATCH: unauthorized local POST blocked\"}".to_string(),
                )
            } else {
                match compile_outputs_internal(eff_dir, eff_src) {
                    Ok((g, layout, ingested_cnt)) => (
                        "200 OK",
                        "application/json; charset=utf-8",
                        format!(
                            "{{\"status\":\"completed\",\"mode\":\"{}\",\"graph_dir_rel\":\"{}\",\"ingested_count\":{},\"graph\":{}}}",
                            json_escape(&layout.mode),
                            json_escape(&layout.graph_dir_rel),
                            ingested_cnt,
                            g.to_graphify_json()
                        ),
                    ),
                    Err(e) => (
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        format!("{{\"error\":\"{}\"}}", json_escape(&e)),
                    ),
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
                    "{{\"status\":\"ok\",\"engine\":\"gamebook-graphify\",\"version\":\"0.0.4\",\"gui_mode\":{}}}",
                    gui_mode
                ),
            )
        } else if path_part == "/api/v1/discover" {
            match resolve_layout(eff_dir, eff_src) {
                Ok(l) => ("200 OK", "application/json; charset=utf-8", layout_to_json(&l)),
                Err(e) => (
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    format!("{{\"error\":\"{}\"}}", json_escape(&e)),
                ),
            }
        } else {
            match resolve_layout(eff_dir, eff_src).and_then(|l| KnowledgeGraph::load_from_layout(&l))
            {
                Err(e) => (
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    format!("{{\"error\":\"{}\"}}", json_escape(&e)),
                ),
                Ok(g) => {
                    if path_part == "/api/v1/graph" {
                        ("200 OK", "application/json; charset=utf-8", g.to_graphify_json())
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

        let resp = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nX-Frame-Options: DENY\r\nConnection: close\r\n\r\n{}",
            status,
            content_type,
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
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

fn run_mcp_stdio(default_dir: Option<&str>, default_src: Option<&str>) -> i32 {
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
        if method == "notifications/initialized" {
            continue;
        }
        let id_str = jsonrpc_id_to_str(req.get("id"));

        let resp = if method == "initialize" {
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"gamebook-graphify\",\"version\":\"0.0.4\"}}}}}}",
                id_str
            )
        } else if method == "tools/list" {
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[\
                {{\"name\":\"graphify_discover\",\"description\":\"Auto-discover renamed graphify folder (e.g. ../catagorism) and optional external relative source_rel folder\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}}}}}},\
                {{\"name\":\"graphify_rebuild\",\"description\":\"Scan external uploaded files and recompile graph.latest.json, _builtin_sources, and index.latest.html\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}}}}}},\
                {{\"name\":\"graphify_query_node\",\"description\":\"Query node columns, upstream FKs, blast radius, and quantitative AI prompt\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"node_id\":{{\"type\":\"string\"}},\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}},\"required\":[\"node_id\"]}}}},\
                {{\"name\":\"graphify_blast_radius\",\"description\":\"Compute downstream blast radius for a table or slot\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"node_id\":{{\"type\":\"string\"}},\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}},\"required\":[\"node_id\"]}}}},\
                {{\"name\":\"graphify_check_foundation_gate\",\"description\":\"Check whether 5-layer foundation prerequisites allow entering target game dev layer (1-5)\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"target_layer\":{{\"type\":\"integer\"}},\"relative_dir\":{{\"type\":\"string\"}},\"source_rel\":{{\"type\":\"string\"}}}}}}}}\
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

            let result_res: Result<String, String> = match tool_name {
                "graphify_discover" => resolve_layout(eff_dir, eff_src).map(|l| layout_to_json(&l)),
                "graphify_rebuild" => compile_outputs_internal(eff_dir, eff_src).map(|(g, l, cnt)| {
                    format!(
                        "{{\"status\":\"completed\",\"graph_dir_rel\":\"{}\",\"nodes\":{},\"edges\":{},\"ingested_uploads\":{}}}",
                        json_escape(&l.graph_dir_rel),
                        g.nodes.len(),
                        g.edges.len(),
                        cnt
                    )
                }),
                "graphify_query_node" => {
                    let nid = args.map(|a| a.get_str("node_id")).unwrap_or("");
                    resolve_layout(eff_dir, eff_src)
                        .and_then(|l| KnowledgeGraph::load_from_layout(&l))
                        .and_then(|g| g.query_node_json(nid))
                }
                "graphify_blast_radius" => {
                    let nid = args.map(|a| a.get_str("node_id")).unwrap_or("");
                    resolve_layout(eff_dir, eff_src)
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
                "graphify_check_foundation_gate" => {
                    let raw_layer = args.map(|a| a.get_i64("target_layer")).unwrap_or(4);
                    let layer = if raw_layer <= 0 { 4 } else { raw_layer };
                    resolve_layout(eff_dir, eff_src)
                        .and_then(|l| KnowledgeGraph::load_from_layout(&l))
                        .map(|g| match g.check_foundation_gate(layer) {
                            Ok(ok) => ok,
                            Err(alert) => alert,
                        })
                }
                _ => Err(format!("Unknown tool: {}", tool_name)),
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
        eprintln!(
            "Usage: gamebook-graphify <gui|discover|compile|set-source|query-node|blast-radius|check-gate|serve-api|mcp> [--dir <rel_graph_dir>] [--source <rel_data_dir>]"
        );
        process::exit(2);
    }

    let cmd = args[0].as_str();
    let mut dir_hint: Option<String> = None;
    let mut src_hint: Option<String> = None;
    let mut port: u16 = 7879;
    let mut auto_open = true;
    let mut positional: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" | "--root" if i + 1 < args.len() => {
                dir_hint = Some(args[i + 1].clone());
                i += 2;
            }
            "--source" | "--data-dir" if i + 1 < args.len() => {
                src_hint = Some(args[i + 1].clone());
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

    match cmd {
        "gui" => process::exit(run_http_server(
            dir_hint.as_deref(),
            src_hint.as_deref(),
            port,
            true,
            auto_open,
        )),
        "discover" => match resolve_layout(dir_hint.as_deref(), src_hint.as_deref()) {
            Ok(l) => println!("{}", layout_to_json(&l)),
            Err(e) => {
                eprintln!("Discover error: {}", e);
                process::exit(1);
            }
        },
        "set-source" => {
            let Some(src) = src_hint.as_deref().or(positional.as_deref()) else {
                eprintln!("Usage: gamebook-graphify set-source --dir <rel_graph_dir> --source <rel_data_dir>");
                process::exit(2);
            };
            if let Err(e) = set_external_source(dir_hint.as_deref(), src) {
                eprintln!("Set-source error: {}", e);
                process::exit(1);
            }
        }
        "compile" => {
            if let Err(e) = compile_outputs(dir_hint.as_deref(), src_hint.as_deref()) {
                eprintln!("Compile error: {}", e);
                process::exit(1);
            }
        }
        "query-node" => {
            let Some(nid) = positional.as_deref() else {
                eprintln!("Usage: gamebook-graphify query-node <NODE_ID> [--dir <rel_path>] [--source <rel_data_path>]");
                process::exit(2);
            };
            match resolve_layout(dir_hint.as_deref(), src_hint.as_deref())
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
                eprintln!("Usage: gamebook-graphify blast-radius <NODE_ID> [--dir <rel_path>] [--source <rel_data_path>]");
                process::exit(2);
            };
            match resolve_layout(dir_hint.as_deref(), src_hint.as_deref())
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
            match resolve_layout(dir_hint.as_deref(), src_hint.as_deref())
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
            dir_hint.as_deref(),
            src_hint.as_deref(),
            port,
            false,
            false,
        )),
        "mcp" | "mcp-stdio" => process::exit(run_mcp_stdio(dir_hint.as_deref(), src_hint.as_deref())),
        _ => {
            eprintln!("Unknown command: {}", cmd);
            process::exit(2);
        }
    }
}
