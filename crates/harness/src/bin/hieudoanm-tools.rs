use harness::tools::mcp as tool_mcp;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PROTOCOL_VERSION: &str = "2025-11-25";
const MAX_READ: usize = 2 * 1024 * 1024;
const MAX_OUTPUT: usize = 256 * 1024;
const DEFAULT_TIMEOUT: u64 = 120;
const MAX_TIMEOUT: u64 = 600;

/// MCP/LLM tool names only allow [a-zA-Z0-9_-]; tool names are dotted
/// ("search.text"), so expose them underscore-joined ("search_text").
fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn toolbox_tools() -> Vec<(String, tool_mcp::Tool)> {
    tool_mcp::discover_tools()
        .into_iter()
        .map(|t| (sanitize(&t.name), t))
        .collect()
}

fn tools_list() -> Value {
    let mut tools = vec![
        json!({"name": "fs_read", "title": "Read File",
         "description": "Read a UTF-8 text file. Returns content (capped at 2 MiB).",
         "inputSchema": {"type": "object", "properties": {
             "path": {"type": "string", "description": "Absolute or relative file path"},
             "offset": {"type": "integer", "description": "Byte offset to start reading"},
             "limit": {"type": "integer", "description": "Max bytes to return"}
         }, "required": ["path"]},
         "annotations": {"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false}}),
        json!({"name": "fs_write", "title": "Write File",
         "description": "Write content to a file, creating parent directories as needed. Overwrites existing files.",
         "inputSchema": {"type": "object", "properties": {
             "path": {"type": "string"},
             "content": {"type": "string"}
         }, "required": ["path", "content"]},
         "annotations": {"readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false}}),
        json!({"name": "fs_list", "title": "List Directory",
         "description": "List entries in a directory (name, type, size).",
         "inputSchema": {"type": "object", "properties": {
             "path": {"type": "string"}
         }, "required": ["path"]},
         "annotations": {"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false}}),
        json!({"name": "run_command", "title": "Run Command",
         "description": "Run a shell command. Returns exit code, stdout and stderr (each capped at 256 KiB).",
         "inputSchema": {"type": "object", "properties": {
             "command": {"type": "string", "description": "Shell command line (run via sh -c)"},
             "cwd": {"type": "string", "description": "Working directory"},
             "timeout_secs": {"type": "integer", "description": "Timeout in seconds (default 120, max 600)"}
         }, "required": ["command"]},
         "annotations": {"readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": true}}),
    ];
    for (san, t) in toolbox_tools() {
        tools.push(json!({
            "name": san,
            "title": tool_mcp::titleize(&t.name),
            "description": t.description,
            "inputSchema": t.schema,
            "annotations": tool_mcp::annotations_for(&t.name),
        }));
    }
    Value::Array(tools)
}

fn ok(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn err(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn tool_text(id: &Value, text: String, is_error: bool) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": {
        "content": [{"type": "text", "text": text}],
        "isError": is_error
    }})
}

fn cap(s: String) -> String {
    if s.len() > MAX_OUTPUT {
        format!(
            "{}\n... [truncated at {} bytes]",
            &s[..MAX_OUTPUT],
            MAX_OUTPUT
        )
    } else {
        s
    }
}

fn call_tool(name: &str, args: &Value) -> Result<Value, String> {
    let text = match name {
        "fs_read" => {
            let path = args["path"].as_str().ok_or("missing path")?;
            let data = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            if data.len() > MAX_READ {
                return Err(format!(
                    "{path}: file too large ({} bytes, max {MAX_READ})",
                    data.len()
                ));
            }
            let mut offset = args["offset"].as_u64().unwrap_or(0) as usize;
            let limit = args["limit"].as_u64().unwrap_or(MAX_READ as u64) as usize;
            offset = offset.min(data.len());
            let end = (offset + limit).min(data.len());
            let slice = &data[offset..end];
            let content = String::from_utf8_lossy(slice);
            json!({"path": path, "offset": offset, "length": slice.len(),
                   "content": content})
            .to_string()
        }
        "fs_write" => {
            let path = args["path"].as_str().ok_or("missing path")?;
            let content = args["content"].as_str().ok_or("missing content")?;
            if let Some(parent) = Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| format!("{parent:?}: {e}"))?;
                }
            }
            std::fs::write(path, content).map_err(|e| format!("{path}: {e}"))?;
            format!("wrote {} bytes to {path}", content.len())
        }
        "fs_list" => {
            let path = args["path"].as_str().ok_or("missing path")?;
            let mut entries = Vec::new();
            for e in std::fs::read_dir(path).map_err(|e| format!("{path}: {e}"))? {
                let e = e.map_err(|e| e.to_string())?;
                let meta = e.metadata().ok();
                entries.push(json!({
                    "name": e.file_name().to_string_lossy(),
                    "dir": meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                    "size": meta.as_ref().map(|m| m.len()).unwrap_or(0)
                }));
            }
            entries.sort_by_key(|v| v["name"].as_str().unwrap_or("").to_string());
            json!({"path": path, "entries": entries}).to_string()
        }
        "run_command" => {
            let command = args["command"].as_str().ok_or("missing command")?;
            let timeout = args["timeout_secs"]
                .as_u64()
                .unwrap_or(DEFAULT_TIMEOUT)
                .clamp(1, MAX_TIMEOUT);
            let mut cmd = Command::new("sh");
            cmd.arg("-c")
                .arg(command)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(cwd) = args["cwd"].as_str() {
                cmd.current_dir(cwd);
            }
            let mut child = cmd.spawn().map_err(|e| format!("spawn: {e}"))?;
            let start = Instant::now();
            let status = loop {
                match child.try_wait().map_err(|e| e.to_string())? {
                    Some(s) => break Some(s),
                    None if start.elapsed() > Duration::from_secs(timeout) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break None;
                    }
                    None => std::thread::sleep(Duration::from_millis(50)),
                }
            };
            let out = child.wait_with_output().map_err(|e| e.to_string())?;
            let stdout = cap(String::from_utf8_lossy(&out.stdout).into_owned());
            let stderr = cap(String::from_utf8_lossy(&out.stderr).into_owned());
            match status {
                Some(s) => json!({
                    "exit_code": s.code(),
                    "timed_out": false,
                    "elapsed_ms": start.elapsed().as_millis(),
                    "stdout": stdout, "stderr": stderr
                })
                .to_string(),
                None => json!({
                    "exit_code": null, "timed_out": true,
                    "stdout": stdout, "stderr": stderr
                })
                .to_string(),
            }
        }
        other => {
            if let Some((_, tool)) = toolbox_tools().into_iter().find(|(san, _)| san == other) {
                return call_toolbox(&tool, args);
            }
            return Err(format!("unknown tool: {other}"));
        }
    };
    Ok(json!({"content": [{"type": "text", "text": text}], "isError": false}))
}

/// Run a toolbox tool by re-invoking this binary in `__tool` mode and
/// capturing its stdout — the same subprocess model the toolbox MCP server
/// used, minus the separate binary.
fn call_toolbox(tool: &tool_mcp::Tool, args: &Value) -> Result<Value, String> {
    let argv = tool_mcp::build_argv(tool, args);
    let exe = std::env::current_exe().map_err(|e| format!("cannot locate self: {e}"))?;
    let output = Command::new(exe)
        .arg("__tool")
        .args(&argv)
        .env("TOOLS_MCP_SOURCE", "mcp")
        .output()
        .map_err(|e| format!("failed to execute {}: {e}", argv.join(" ")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let mut text = stdout;
    if !output.status.success() && !stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    if !output.status.success() {
        if text.is_empty() {
            text = format!("command failed with status {}", output.status);
        }
        return Err(text.trim().to_string());
    }
    Ok(
        json!({"content": [{"type": "text", "text": cap(text.trim().to_string())}], "isError": false}),
    )
}

fn command_path(matches: &clap::ArgMatches) -> String {
    let mut parts = vec!["tools".to_string()];
    let mut current = matches;
    while let Some((name, sub)) = current.subcommand() {
        parts.push(name.to_string());
        current = sub;
    }
    parts.join(" ")
}

fn should_track(path: &str) -> bool {
    if path.is_empty() || path == "tools" {
        return false;
    }
    for prefix in ["tools help", "tools history"] {
        if path == prefix || path.starts_with(&format!("{prefix} ")) {
            return false;
        }
    }
    true
}

/// Hidden argv mode: `hieudoanm-tools __tool <module> <cmd> ...` runs the
/// toolbox clap dispatch directly (used by call_toolbox's subprocess exec).
fn run_toolbox(argv: &[String]) -> ! {
    let start = std::time::Instant::now();
    let mut full = vec!["tools".to_string()];
    full.extend(argv.iter().skip(2).cloned());
    let matches = match harness::tools::cli::command().try_get_matches_from(&full) {
        Ok(m) => m,
        Err(e) => e.exit(),
    };
    let path = command_path(&matches);
    let cwd = std::env::current_dir()
        .map(|d| d.display().to_string())
        .unwrap_or_default();
    let result = harness::tools::cli::dispatch(&matches);
    if should_track(&path) {
        let mcp_mode = std::env::var("TOOLS_MCP_SOURCE").as_deref() == Ok("mcp");
        let mut entry = harness::tools::history::Entry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            source: if mcp_mode { "mcp" } else { "cli" }.into(),
            command: if mcp_mode {
                path.strip_prefix("tools ").unwrap_or(&path).to_string()
            } else {
                path
            },
            cwd,
            duration_ms: start.elapsed().as_millis() as i64,
            error: String::new(),
        };
        if let Err(ref e) = result {
            entry.error = format!("{e:#}");
        }
        let _ = harness::tools::history::append(entry);
    }
    if let Err(e) = result {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
    std::process::exit(0);
}

fn handle(msg: &Value) -> Option<Value> {
    let method = msg["method"].as_str()?;
    let id = msg.get("id").cloned();
    let id = match id {
        Some(v) if !v.is_null() => v,
        _ => return None, // notification: never respond
    };
    match method {
        "initialize" => Some(ok(
            &id,
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "hieudoanm-tools", "version": env!("CARGO_PKG_VERSION")}
            }),
        )),
        "ping" => Some(ok(&id, json!({}))),
        "tools/list" => Some(ok(&id, json!({"tools": tools_list()}))),
        "tools/call" => {
            let params = &msg["params"];
            let name = params["name"].as_str().unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match call_tool(name, &args) {
                Ok(result) => Some(ok(&id, result)),
                Err(e) => Some(tool_text(&id, e, true)),
            }
        }
        _ => Some(err(&id, -32601, &format!("method not found: {method}"))),
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if argv.get(1).map(String::as_str) == Some("__tool") {
        run_toolbox(&argv);
    }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in BufReader::new(stdin.lock()).lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                let resp = err(&Value::Null, -32700, &format!("parse error: {e}"));
                let _ = writeln!(out, "{resp}");
                let _ = out.flush();
                continue;
            }
        };
        if let Some(resp) = handle(&msg) {
            let _ = writeln!(out, "{resp}");
            let _ = out.flush();
        }
    }
}
