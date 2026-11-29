use crate::tools::cli;

use serde_json::{json, Map, Value};

const SKIP_NAMES: [&str; 1] = ["help"];

#[derive(Clone, Copy, PartialEq)]
enum FlagKind {
    Bool,
    Array,
    Value,
}

pub struct Tool {
    pub name: String,
    pub argv: Vec<String>,
    pub description: String,
    pub schema: Value,
    pub flags: Map<String, Value>,
}

/// All four MCP hints for a tool, always serialized with camelCase keys.
/// Human-readable display title derived from the tool name.
pub fn titleize(name: &str) -> String {
    let mut out = String::new();
    let mut cap = true;
    for c in name.chars() {
        if c == '_' || c == '-' {
            out.push(' ');
            cap = true;
        } else if cap {
            out.extend(c.to_uppercase());
            cap = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub fn annotations_for(name: &str) -> Value {
    let (read_only, destructive, idempotent, open_world) = hints_for(name);
    json!({
        "readOnlyHint": read_only,
        "destructiveHint": destructive,
        "idempotentHint": idempotent,
        "openWorldHint": open_world,
    })
}

/// Hint tuple: (read_only, destructive, idempotent, open_world).
///
/// Tools are discovered from the clap tree, so hints are classified by name.
/// The default is a local, read-only, idempotent call; overrides below cover
/// file-writing commands, remote APIs, interactive sessions, and random output.
fn hints_for(name: &str) -> (bool, bool, bool, bool) {
    const RO: (bool, bool, bool, bool) = (true, false, true, false);
    const OPEN_RO: (bool, bool, bool, bool) = (true, false, true, true);
    const WRITE: (bool, bool, bool, bool) = (false, false, true, false);

    // Commands that write files or clear local state.
    match name {
        "history.clear" => return (false, true, true, false),
        "file.write" | "file.chmod" => return WRITE,
        "file.edit" => return (false, false, false, false),
        "data.archive" | "data.ebook" | "data.excel.to-csv" | "data.split" => return WRITE,
        "docsify.cobra" | "docsify.obsidian" | "docsify.scan" | "docsify.tree" => return WRITE,
        _ => {}
    }
    if name.starts_with("image.") && !matches!(name, "image.info" | "image.dominant") {
        return WRITE;
    }
    if name.starts_with("pdf.") && !name.starts_with("pdf.inspect") && name != "pdf.extract.text" {
        return WRITE;
    }
    if name.starts_with("video.") {
        return WRITE;
    }
    if matches!(
        name,
        "web.snapshot"
            | "web.simplify"
            | "web.simplify.md"
            | "web.simplify.csv"
            | "web.simplify.images"
            | "web.youtube.fetch"
            | "web.youtube.thumbnails"
    ) {
        return (false, false, true, true);
    }
    // gh.* commands fetch repo data and write an SVG/text output file.
    if name.starts_with("gh.") {
        return (false, false, true, true);
    }
    // Commands whose output is random or interactive: same args, new result.
    if is_non_idempotent(name) {
        return (true, false, false, open_world(name));
    }
    if open_world(name) {
        return OPEN_RO;
    }
    RO
}

/// True when the command reaches an external network service.
fn open_world(name: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "english.",
        "doi.",
        "search.web",
        "web.",
        "chess.com.",
        "chess.lichess.",
    ];
    PREFIXES.iter().any(|p| name.starts_with(p))
}

/// True for commands whose output differs between identical invocations
/// (RNG, wall-clock sessions) but that mutate nothing.
fn is_non_idempotent(name: &str) -> bool {
    matches!(
        name,
        "crypto.uuid"
            | "crypto.keygen"
            | "crypto.passwd"
            | "crypto.totp"
            | "chess.play"
            | "chess.setup"
            | "chess.chess960.random"
    )
}

fn flag_kind(arg: &clap::Arg) -> FlagKind {
    use clap::builder::ArgAction::*;
    match arg.get_action() {
        SetTrue | SetFalse => FlagKind::Bool,
        Append => FlagKind::Array,
        _ => FlagKind::Value,
    }
}

fn flag_json_type(arg: &clap::Arg) -> &'static str {
    match flag_kind(arg) {
        FlagKind::Bool => "boolean",
        FlagKind::Array => "array",
        FlagKind::Value => {
            let dbg = format!("{:?}", arg.get_value_parser());
            if dbg.contains("i64")
                || dbg.contains("u64")
                || dbg.contains("usize")
                || dbg.contains("isize")
            {
                "integer"
            } else if dbg.contains("f64") || dbg.contains("f32") {
                "number"
            } else {
                "string"
            }
        }
    }
}

fn arg_prop_name(arg: &clap::Arg) -> String {
    arg.get_long()
        .map(|s| s.to_string())
        .unwrap_or_else(|| arg.get_id().as_str().to_string())
}

fn build_schema(
    cmd: &clap::Command,
    inherited_globals: &[clap::Arg],
) -> (Value, Map<String, Value>) {
    let mut props = Map::new();
    let mut flags = Map::new();
    let mut seen = std::collections::HashSet::new();
    // Inherited global args first, then the command's own args (own wins on dup).
    let own_args: Vec<&clap::Arg> = cmd.get_arguments().collect();
    let effective: Vec<&clap::Arg> = inherited_globals
        .iter()
        .chain(own_args.iter().copied())
        .collect();
    for arg in effective.into_iter().rev() {
        if arg.get_index().is_some() {
            continue; // positionals are exposed via _args
        }
        let name = arg_prop_name(arg);
        if name == "help" || !seen.insert(name.clone()) {
            continue;
        }
        let kind = flag_kind(arg);
        let mut prop = Map::new();
        prop.insert("type".into(), Value::from(flag_json_type(arg)));
        let help = arg
            .get_help()
            .map(|h| h.to_string())
            .or_else(|| arg.get_long_help().map(|h| h.to_string()))
            .unwrap_or_default();
        if !help.is_empty() {
            prop.insert("description".into(), Value::from(help));
        }
        if kind == FlagKind::Array {
            prop.insert("items".into(), json!({"type": "string"}));
        }
        if kind != FlagKind::Bool {
            if let Some(def) = arg.get_default_values().first() {
                let def = def.to_string_lossy().to_string();
                if !def.is_empty() && def != "0" {
                    prop.insert("default".into(), Value::from(def));
                }
            }
        }
        let possible: Vec<String> = arg
            .get_possible_values()
            .iter()
            .map(|p| p.get_name().to_string())
            .collect();
        if !possible.is_empty() {
            prop.insert(
                "enum".into(),
                Value::Array(possible.iter().map(|s| Value::from(s.clone())).collect()),
            );
        }
        flags.insert(
            name.clone(),
            Value::from(match kind {
                FlagKind::Bool => "bool",
                FlagKind::Array => "array",
                FlagKind::Value => "value",
            }),
        );
        props.insert(name, Value::Object(prop));
    }
    props.insert(
        "_args".into(),
        json!({
            "type": "array",
            "description": "Positional command-line arguments",
            "items": {"type": "string"},
        }),
    );
    (
        json!({"type": "object", "properties": Value::Object(props)}),
        flags,
    )
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c2 in chars.by_ref() {
                if c2.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn command_usage(cmd: &clap::Command) -> String {
    strip_ansi(&cmd.clone().render_usage().to_string())
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches("Usage:")
        .trim()
        .to_string()
}

fn discover(
    cmd: &clap::Command,
    name: &str,
    argv: &[String],
    tools: &mut Vec<Tool>,
    globals: &[clap::Arg],
) {
    let about = cmd
        .get_long_about()
        .map(|s| s.to_string())
        .or_else(|| cmd.get_about().map(|s| s.to_string()))
        .unwrap_or_default();
    let mut description = about;
    let usage = command_usage(cmd);
    if !usage.is_empty() {
        if !description.is_empty() {
            description.push_str("\n\n");
        }
        description.push_str("Usage: ");
        description.push_str(&usage);
    }
    let (schema, flags) = build_schema(cmd, globals);
    tools.push(Tool {
        name: name.to_string(),
        argv: argv.to_vec(),
        description,
        schema,
        flags,
    });
    let mut child_globals: Vec<clap::Arg> = globals.to_vec();
    for arg in cmd.get_arguments() {
        if arg.is_global_set() {
            child_globals.retain(|a| arg_prop_name(a) != arg_prop_name(arg));
            child_globals.push(arg.clone());
        }
    }
    for sub in cmd.get_subcommands() {
        let sub_name = sub.get_name();
        if SKIP_NAMES.contains(&sub_name) {
            continue;
        }
        let mut child_argv = argv.to_vec();
        child_argv.push(sub_name.to_string());
        discover(
            sub,
            &format!("{name}.{sub_name}"),
            &child_argv,
            tools,
            &child_globals,
        );
    }
}

pub fn discover_tools() -> Vec<Tool> {
    let root = cli::command();
    let mut tools = Vec::new();
    for sub in root.get_subcommands() {
        let name = sub.get_name();
        if SKIP_NAMES.contains(&name) {
            continue;
        }
        discover(sub, name, &[name.to_string()], &mut tools, &[]);
    }
    tools.sort_by(|a, b| a.name.cmp(&b.name));
    tools
}

fn value_to_arg_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

pub fn build_argv(tool: &Tool, arguments: &Value) -> Vec<String> {
    let mut argv = tool.argv.clone();
    let mut pos_args = Vec::new();
    if let Some(obj) = arguments.as_object() {
        for (key, value) in obj {
            if key == "_args" {
                if let Some(arr) = value.as_array() {
                    for a in arr {
                        pos_args.push(value_to_arg_string(a));
                    }
                }
                continue;
            }
            let kind = tool
                .flags
                .get(key)
                .and_then(|k| k.as_str())
                .unwrap_or("value");
            match kind {
                "bool" => {
                    if value.as_bool() == Some(true) {
                        argv.push(format!("--{key}"));
                    }
                }
                "array" => {
                    if let Some(arr) = value.as_array() {
                        for item in arr {
                            argv.push(format!("--{key}={}", value_to_arg_string(item)));
                        }
                    } else {
                        argv.push(format!("--{key}={}", value_to_arg_string(value)));
                    }
                }
                _ => {
                    argv.push(format!("--{key}={}", value_to_arg_string(value)));
                }
            }
        }
    }
    argv.extend(pos_args);
    argv
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed_tools() -> Vec<Value> {
        let tools = discover_tools();
        assert!(!tools.is_empty());
        tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "title": titleize(&t.name),
                    "description": t.description,
                    "inputSchema": t.schema,
                    "annotations": annotations_for(&t.name),
                })
            })
            .collect()
    }

    #[test]
    fn tools_list_includes_expected_tools() {
        let tools = listed_tools();
        let names: Vec<&str> = tools
            .iter()
            .map(|t| t["name"].as_str().expect("tool name"))
            .collect();
        for expected in [
            "crypto.uuid",
            "file.read",
            "file.write",
            "search.web",
            "semver.validate",
            "version",
        ] {
            assert!(names.contains(&expected), "missing tool {expected}");
        }
    }

    #[test]
    fn every_tool_declares_all_four_hints() {
        for tool in listed_tools() {
            let name = tool["name"].as_str().expect("tool name");
            let annotations = &tool["annotations"];
            for hint in [
                "readOnlyHint",
                "destructiveHint",
                "idempotentHint",
                "openWorldHint",
            ] {
                assert!(
                    annotations.get(hint).is_some_and(Value::is_boolean),
                    "{name} missing boolean annotation {hint}: {annotations}"
                );
            }
        }
    }

    #[test]
    fn hints_reflect_command_semantics() {
        let tools = listed_tools();
        let hints = |name: &str| -> Value {
            tools
                .iter()
                .find(|t| t["name"] == name)
                .unwrap_or_else(|| panic!("missing tool {name}"))["annotations"]
                .clone()
        };
        // Pure local reads.
        assert_eq!(
            hints("semver.validate"),
            json!({
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false,
            })
        );
        // Local file writes: not read-only, still idempotent.
        assert_eq!(hints("file.write")["readOnlyHint"], json!(false));
        assert_eq!(hints("file.write")["idempotentHint"], json!(true));
        assert_eq!(hints("image.resize")["readOnlyHint"], json!(false));
        assert_eq!(hints("pdf.extract.text")["readOnlyHint"], json!(true));
        // Local writes that also touch the network are not read-only.
        assert_eq!(hints("gh.coc")["readOnlyHint"], json!(false));
        assert_eq!(hints("gh.coc")["openWorldHint"], json!(true));
        // Remote reads vs remote writes.
        assert_eq!(hints("search.web")["openWorldHint"], json!(true));
        assert_eq!(hints("search.web")["readOnlyHint"], json!(true));
        assert_eq!(hints("web.weather")["openWorldHint"], json!(true));
        assert_eq!(hints("web.snapshot")["readOnlyHint"], json!(false));
        // Random tools are read-only but not idempotent.
        for name in ["crypto.uuid", "crypto.passwd", "crypto.totp"] {
            let ann = hints(name);
            assert_eq!(ann["readOnlyHint"], json!(true), "{name}");
            assert_eq!(ann["idempotentHint"], json!(false), "{name}");
        }
    }

    #[test]
    fn build_argv_maps_flags_and_positionals() {
        let tools = discover_tools();
        let tool = tools
            .iter()
            .find(|t| t.name == "file.read")
            .expect("file.read tool");
        let argv = build_argv(
            tool,
            &json!({"file": "main.rs", "lines": 5, "_args": ["extra"]}),
        );
        assert_eq!(
            argv,
            vec!["file", "read", "--file=main.rs", "--lines=5", "extra"]
        );
    }
}
