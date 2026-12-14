//! Argument parsing and the command layer.
use crate::connection::{ClientError, Connection};
use crate::screenshot;
use crate::{EXIT_CLIENT, EXIT_PROTOCOL};
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::Path;
use surface_devtools_protocol::{
    Request, PAGE_SCREENSHOT, SCREENSHOT_MAX_SIDE, TRACE_MAX_CAPACITY, TRACE_MAX_LIMIT, VERSION,
    WAIT_MAX_TIMEOUT_MS,
};

pub const USAGE: &str = "\
usage: surface-devtools [--session <file>] <command>

The session file comes from --session or SURFACE_DEVTOOLS_SESSION.

commands:
  capabilities
  dom snapshot
  dom query [--id <id>] [--role <role>] [--name <name>]
  dom bindings
  dom scopes
  dom style <id>
  action activate <id>
  action fill <id> <text>
  action set-value <id> <number>
  action key <key> [--extend] [--by-word]
  paint display-list [--owner <id>]
  layout text-lines [--id <id>]
  input click <x> <y>
  input drag --from <x,y> --to <x,y> [--steps <n>]
  input scroll <x> <y> <dx> <dy>
  input text <text>
  input ime preedit <text> | commit <text> | cancel
  input events <file.json>
  page screenshot [--scale <number>] [--max-side <pixels>] [--out <file.png>]
  trace start [--capacity <records>]
  trace read [--after-seq <seq>] [--limit <records>]
  trace stop
  wait idle [--timeout-ms <ms>]
  wait node <id> <present|absent|enabled|disabled|focused|in_scope> [--timeout-ms <ms>]
  wait text [--id <id>] [--equals <text>] [--contains <text>] [--timeout-ms <ms>]
  mcp                       serve MCP over stdio

Output is JSON on stdout. Exit codes: 0 ok, 1 protocol error (code on
stderr), 2 usage, 3 session, app, connection or output file failure.";

#[derive(Debug, PartialEq)]
pub enum Command {
    /// One protocol call.
    Call { method: String, params: Value },
    /// Capture a page and save a PNG to a new local path.
    SaveScreenshot { params: Value, path: String },
    /// Subscribe to live trace events (`Trace.subscribe`) and print JSONL to stdout.
    Follow {
        after_seq: Option<u64>,
        kinds: Vec<String>,
        count: Option<u64>,
        timeout_ms: Option<u64>,
    },
    /// Serve MCP over stdio.
    Mcp,
}

#[derive(Debug, PartialEq)]
pub struct Parsed {
    pub session: Option<String>,
    pub command: Command,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

fn usage<T>(message: impl Into<String>) -> Result<T, UsageError> {
    Err(UsageError(message.into()))
}

/// Flags that take a value, and flags that do not.
const VALUE_FLAGS: [&str; 19] = [
    "--session",
    "--id",
    "--role",
    "--name",
    "--scale",
    "--max-side",
    "--out",
    "--capacity",
    "--after-seq",
    "--limit",
    "--kind",
    "--count",
    "--owner",
    "--from",
    "--to",
    "--steps",
    "--timeout-ms",
    "--equals",
    "--contains",
];
const SWITCHES: [&str; 2] = ["--extend", "--by-word"];

pub fn parse_args(args: &[String]) -> Result<Parsed, UsageError> {
    let mut positional: Vec<&str> = Vec::new();
    let mut values: Vec<(&str, &str)> = Vec::new();
    let mut switches: Vec<&str> = Vec::new();
    let mut iter = args.iter().map(String::as_str);
    let mut literal = false;
    while let Some(arg) = iter.next() {
        if literal || !arg.starts_with("--") {
            positional.push(arg);
        } else if arg == "--" {
            literal = true;
        } else if let Some(flag) = VALUE_FLAGS.iter().find(|flag| **flag == arg) {
            match iter
                .next()
                .filter(|value| arg != "--out" || !value.starts_with("--"))
            {
                Some(value) => values.push((flag, value)),
                None => return usage(format!("{arg} needs a value")),
            }
        } else if let Some(flag) = SWITCHES.iter().find(|flag| **flag == arg) {
            switches.push(flag);
        } else {
            return usage(format!("unknown option {arg}"));
        }
    }
    let session = take_value(&mut values, "--session")?;
    let command = match positional.as_slice() {
        ["mcp"] => Command::Mcp,
        ["capabilities"] | ["devtools", "capabilities"] => call("Devtools.capabilities", json!({})),
        ["dom", "snapshot"] => call("DOM.snapshot", json!({})),
        ["dom", "query"] => {
            let mut params = Map::new();
            for key in ["id", "role", "name"] {
                if let Some(value) = take_value(&mut values, &format!("--{key}"))? {
                    params.insert(key.into(), value.into());
                }
            }
            call("DOM.query", Value::Object(params))
        }
        ["dom", "bindings"] => call("DOM.bindings", json!({})),
        ["dom", "scopes"] => call("DOM.scopes", json!({})),
        ["dom", "style", id] => call("DOM.style", json!({"id": id})),
        ["action", "activate", id] => call("Action.activate", json!({"id": id})),
        ["action", "fill", id, value] => call("Action.fill", json!({"id": id, "value": value})),
        ["action", "set-value", id, value] => {
            let number = value
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .ok_or_else(|| UsageError(format!("{value:?} is not a finite number")))?;
            call("Action.setValue", json!({"id": id, "value": number}))
        }
        ["action", "key", key] => {
            let extend = take_switch(&mut switches, "--extend");
            let by_word = take_switch(&mut switches, "--by-word");
            call(
                "Action.key",
                json!({"key": key, "extend": extend, "by_word": by_word}),
            )
        }
        ["paint", "display-list"] => {
            let mut params = Map::new();
            if let Some(owner) = take_value(&mut values, "--owner")? {
                params.insert("owner".into(), owner.into());
            }
            call("Paint.displayList", Value::Object(params))
        }
        ["layout", "text-lines"] => {
            let mut params = Map::new();
            if let Some(id) = take_value(&mut values, "--id")? {
                params.insert("id".into(), id.into());
            }
            call("Layout.textLines", Value::Object(params))
        }
        ["input", "click", x, y] => {
            let x = parse_f32(x, "x")?;
            let y = parse_f32(y, "y")?;
            call(
                "Input.dispatch",
                json!({
                    "events": [
                        {"type": "pointer_down", "x": x, "y": y},
                        {"type": "pointer_up", "x": x, "y": y}
                    ]
                }),
            )
        }
        ["input", "drag"] => parse_input_drag(&mut values)?,
        ["input", "scroll", x, y, dx, dy] => {
            let x = parse_f32(x, "x")?;
            let y = parse_f32(y, "y")?;
            let dx = parse_f32(dx, "dx")?;
            let dy = parse_f32(dy, "dy")?;
            call(
                "Input.dispatch",
                json!({
                    "events": [{"type": "scroll", "x": x, "y": y, "delta_x": dx, "delta_y": dy}]
                }),
            )
        }
        ["input", "text", text] => call(
            "Input.dispatch",
            json!({"events": [{"type": "text", "text": text}]}),
        ),
        ["input", "ime", "preedit", text] => call(
            "Input.dispatch",
            json!({"events": [{"type": "ime", "event": {"type": "preedit", "text": text, "selection": null}}]}),
        ),
        ["input", "ime", "commit", text] => call(
            "Input.dispatch",
            json!({"events": [{"type": "ime", "event": {"type": "commit", "text": text}}]}),
        ),
        ["input", "ime", "cancel"] => call(
            "Input.dispatch",
            json!({"events": [{"type": "ime", "event": {"type": "cancel"}}]}),
        ),
        ["input", "events", path] => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| UsageError(format!("cannot read {path}: {e}")))?;
            let events: Value = serde_json::from_str(&text)
                .map_err(|e| UsageError(format!("invalid JSON in {path}: {e}")))?;
            if !events.is_array() {
                return usage(format!("{path} must contain a JSON array of InputEvent"));
            }
            call("Input.dispatch", json!({"events": events}))
        }
        ["page", "screenshot"] => parse_screenshot(&mut values)?,
        ["trace", "start"] => parse_trace_start(&mut values)?,
        ["trace", "read"] => parse_trace_read(&mut values)?,
        ["trace", "follow"] => parse_trace_follow(&mut values)?,
        ["trace", "stop"] => call("Trace.stop", json!({})),
        ["wait", "idle"] => parse_wait_idle(&mut values)?,
        ["wait", "node", id, state] => parse_wait_node(id, state, &mut values)?,
        ["wait", "text"] => parse_wait_text(&mut values)?,
        [] => return usage("no command"),
        ["dom"]
        | ["action"]
        | ["paint"]
        | ["layout"]
        | ["input"]
        | ["page"]
        | ["trace"]
        | ["wait"] => return usage("missing operation"),
        ["dom", op, ..]
        | ["action", op, ..]
        | ["paint", op, ..]
        | ["layout", op, ..]
        | ["input", op, ..]
        | ["page", op, ..]
        | ["trace", op, ..]
        | ["wait", op, ..] => return usage(format!("unknown or incomplete operation {op:?}")),
        [other, ..] => return usage(format!("unknown command {other:?}")),
    };
    if let Some((flag, _)) = values.first() {
        return usage(format!("{flag} does not apply to this command"));
    }
    if let Some(flag) = switches.first() {
        return usage(format!("{flag} does not apply to this command"));
    }
    Ok(Parsed { session, command })
}

fn parse_screenshot(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let mut params = Map::new();
    if let Some(scale) = take_value(values, "--scale")? {
        let scale = scale
            .parse::<f32>()
            .ok()
            .filter(|scale| scale.is_finite() && *scale > 0.)
            .ok_or_else(|| UsageError("--scale needs a positive finite number".into()))?;
        params.insert("scale".into(), json!(scale));
    }
    if let Some(max_side) = take_value(values, "--max-side")? {
        let max_side = max_side
            .parse::<u32>()
            .ok()
            .filter(|max_side| (1..=SCREENSHOT_MAX_SIDE).contains(max_side))
            .ok_or_else(|| {
                UsageError(format!(
                    "--max-side needs a whole number from 1 to {SCREENSHOT_MAX_SIDE}"
                ))
            })?;
        params.insert("max_side".into(), json!(max_side));
    }
    let params = Value::Object(params);
    match take_value(values, "--out")? {
        Some(path) if path.is_empty() => usage("--out needs a file path"),
        Some(path) => Ok(Command::SaveScreenshot { params, path }),
        None => Ok(call(PAGE_SCREENSHOT, params)),
    }
}

fn parse_trace_start(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let mut params = Map::new();
    if let Some(capacity) = take_value(values, "--capacity")? {
        let capacity = capacity
            .parse::<u64>()
            .ok()
            .filter(|c| (1..=TRACE_MAX_CAPACITY).contains(c))
            .ok_or_else(|| {
                UsageError(format!(
                    "--capacity needs a whole number from 1 to {TRACE_MAX_CAPACITY}"
                ))
            })?;
        params.insert("capacity".into(), json!(capacity));
    }
    Ok(call("Trace.start", Value::Object(params)))
}

fn parse_trace_read(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let mut params = Map::new();
    if let Some(after_seq) = take_value(values, "--after-seq")? {
        let after_seq = after_seq
            .parse::<u64>()
            .map_err(|_| UsageError("--after-seq needs a non-negative integer".into()))?;
        params.insert("after_seq".into(), json!(after_seq));
    }
    if let Some(limit) = take_value(values, "--limit")? {
        let limit = limit
            .parse::<u64>()
            .ok()
            .filter(|l| (1..=TRACE_MAX_LIMIT).contains(l))
            .ok_or_else(|| {
                UsageError(format!(
                    "--limit needs a whole number from 1 to {TRACE_MAX_LIMIT}"
                ))
            })?;
        params.insert("limit".into(), json!(limit));
    }
    let mut kinds: Vec<String> = Vec::new();
    let mut i = 0;
    while i < values.len() {
        if values[i].0 == "--kind" {
            let (_, val) = values.remove(i);
            kinds.push(val.to_owned());
        } else {
            i += 1;
        }
    }
    if !kinds.is_empty() {
        params.insert("kinds".into(), json!(kinds));
    }
    Ok(call("Trace.read", Value::Object(params)))
}

fn parse_trace_follow(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let after_seq = match take_value(values, "--after-seq")? {
        Some(raw) => Some(
            raw.parse::<u64>()
                .map_err(|_| UsageError("--after-seq needs a non-negative integer".into()))?,
        ),
        None => None,
    };
    let count = match take_value(values, "--count")? {
        Some(raw) => Some(
            raw.parse::<u64>()
                .ok()
                .filter(|c| *c >= 1)
                .ok_or_else(|| UsageError("--count needs a positive integer".into()))?,
        ),
        None => None,
    };
    let timeout_ms = match take_value(values, "--timeout-ms")? {
        Some(raw) => Some(
            raw.parse::<u64>()
                .ok()
                .filter(|t| *t >= 1)
                .ok_or_else(|| UsageError("--timeout-ms needs a positive integer".into()))?,
        ),
        None => None,
    };
    let mut kinds: Vec<String> = Vec::new();
    let mut i = 0;
    while i < values.len() {
        if values[i].0 == "--kind" {
            let (_, val) = values.remove(i);
            kinds.push(val.to_owned());
        } else {
            i += 1;
        }
    }
    Ok(Command::Follow {
        after_seq,
        kinds,
        count,
        timeout_ms,
    })
}

fn parse_f32(raw: &str, name: &str) -> Result<f32, UsageError> {
    raw.parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| UsageError(format!("{name} must be a finite number, got {raw:?}")))
}

fn parse_point(raw: &str, flag: &str) -> Result<(f32, f32), UsageError> {
    let Some((a, b)) = raw.split_once(',') else {
        return usage(format!("{flag} must be <x,y>, got {raw:?}"));
    };
    Ok((parse_f32(a.trim(), flag)?, parse_f32(b.trim(), flag)?))
}

fn parse_input_drag(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let from = take_value(values, "--from")?
        .ok_or_else(|| UsageError("input drag requires --from <x,y>".into()))?;
    let to = take_value(values, "--to")?
        .ok_or_else(|| UsageError("input drag requires --to <x,y>".into()))?;
    let (x0, y0) = parse_point(&from, "--from")?;
    let (x1, y1) = parse_point(&to, "--to")?;
    let steps = match take_value(values, "--steps")? {
        Some(raw) => raw
            .parse::<usize>()
            .ok()
            .filter(|s| (1..=254).contains(s))
            .ok_or_else(|| UsageError("--steps must be between 1 and 254".into()))?,
        None => 8,
    };
    let mut events = Vec::with_capacity(steps + 2);
    events.push(json!({"type": "pointer_down", "x": x0, "y": y0}));
    for step in 1..=steps {
        let t = step as f32 / steps as f32;
        events.push(json!({
            "type": "pointer_move",
            "x": x0 + (x1 - x0) * t,
            "y": y0 + (y1 - y0) * t,
        }));
    }
    events.push(json!({"type": "pointer_up", "x": x1, "y": y1}));
    Ok(call("Input.dispatch", json!({"events": events})))
}

fn take_timeout_ms(values: &mut Vec<(&str, &str)>) -> Result<Option<u64>, UsageError> {
    let Some(raw) = take_value(values, "--timeout-ms")? else {
        return Ok(None);
    };
    let ms = raw
        .parse::<u64>()
        .ok()
        .filter(|ms| (1..=WAIT_MAX_TIMEOUT_MS).contains(ms))
        .ok_or_else(|| {
            UsageError(format!(
                "--timeout-ms needs a whole number from 1 to {WAIT_MAX_TIMEOUT_MS}"
            ))
        })?;
    Ok(Some(ms))
}

fn parse_wait_idle(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let mut params = Map::new();
    if let Some(ms) = take_timeout_ms(values)? {
        params.insert("timeout_ms".into(), json!(ms));
    }
    Ok(call("Wait.idle", Value::Object(params)))
}

fn parse_wait_node(
    id: &str,
    state: &str,
    values: &mut Vec<(&str, &str)>,
) -> Result<Command, UsageError> {
    if !matches!(
        state,
        "present" | "absent" | "enabled" | "disabled" | "focused" | "in_scope"
    ) {
        return usage(format!("unknown wait node state {state:?}"));
    }
    let mut params = Map::new();
    params.insert("id".into(), id.into());
    params.insert("state".into(), state.into());
    if let Some(ms) = take_timeout_ms(values)? {
        params.insert("timeout_ms".into(), json!(ms));
    }
    Ok(call("Wait.node", Value::Object(params)))
}

fn parse_wait_text(values: &mut Vec<(&str, &str)>) -> Result<Command, UsageError> {
    let mut params = Map::new();
    if let Some(id) = take_value(values, "--id")? {
        params.insert("id".into(), id.into());
    }
    let equals = take_value(values, "--equals")?;
    let contains = take_value(values, "--contains")?;
    if equals.is_none() && contains.is_none() {
        return usage("wait text requires --equals and/or --contains");
    }
    if let Some(eq) = equals {
        params.insert("equals".into(), eq.into());
    }
    if let Some(c) = contains {
        params.insert("contains".into(), c.into());
    }
    if let Some(ms) = take_timeout_ms(values)? {
        params.insert("timeout_ms".into(), json!(ms));
    }
    Ok(call("Wait.text", Value::Object(params)))
}

fn call(method: &str, params: Value) -> Command {
    Command::Call {
        method: method.into(),
        params,
    }
}

/// Remove one flag and return its value. A repeated flag is an error.
fn take_value(values: &mut Vec<(&str, &str)>, flag: &str) -> Result<Option<String>, UsageError> {
    let mut found = None;
    let mut count = 0;
    values.retain(|(name, value)| {
        if *name == flag {
            count += 1;
            found = Some(value.to_string());
            false
        } else {
            true
        }
    });
    if count > 1 {
        return usage(format!("{flag} given more than once"));
    }
    Ok(found)
}

fn take_switch(switches: &mut Vec<&str>, flag: &str) -> bool {
    let before = switches.len();
    switches.retain(|name| *name != flag);
    switches.len() != before
}

/// Send one call. The result JSON goes to `out`, a protocol error to `err`.
/// Returns the exit code. The request is sent once.
pub fn execute_call(
    conn: &mut dyn Connection,
    method: &str,
    params: Value,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    execute(conn, method, params, out, err, Ok)
}

pub(crate) fn execute_screenshot(
    conn: &mut dyn Connection,
    params: Value,
    path: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    execute(conn, PAGE_SCREENSHOT, params, out, err, |result| {
        screenshot::save_png(result, path)
    })
}

pub(crate) fn execute_follow(
    conn: &mut dyn Connection,
    after_seq: Option<u64>,
    kinds: &[String],
    count: Option<u64>,
    timeout_ms: Option<u64>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut params = Map::new();
    if let Some(after_seq) = after_seq {
        params.insert("after_seq".into(), json!(after_seq));
    }
    if !kinds.is_empty() {
        params.insert("kinds".into(), json!(kinds));
    }
    let req = Request {
        v: VERSION,
        id: 1,
        method: "Trace.subscribe".into(),
        params: Value::Object(params),
    };
    match conn.call(&req) {
        Ok(reply) if reply.ok => {}
        Ok(reply) => {
            let (code, message) = reply
                .error
                .map(|e| (e.code.as_str(), e.message))
                .unwrap_or(("unknown", String::new()));
            let _ = writeln!(err, "error: {code}: {message}");
            return EXIT_PROTOCOL;
        }
        Err(error) => {
            let _ = writeln!(err, "surface-devtools: {error}");
            return EXIT_CLIENT;
        }
    }

    let deadline =
        timeout_ms.map(|ms| std::time::Instant::now() + std::time::Duration::from_millis(ms));
    let mut received: u64 = 0;
    loop {
        if let Some(max_count) = count {
            if received >= max_count {
                break;
            }
        }
        let poll = match deadline {
            Some(dl) => {
                let Some(rem) = dl.checked_duration_since(std::time::Instant::now()) else {
                    break;
                };
                rem.min(std::time::Duration::from_millis(200))
            }
            None => std::time::Duration::from_millis(200),
        };
        match conn.read_event_line(poll) {
            Ok(Some(line)) => {
                if line.is_empty() {
                    continue;
                }
                let _ = writeln!(out, "{line}");
                let _ = out.flush();
                received += 1;
                if let Ok(val) = serde_json::from_str::<Value>(&line) {
                    if matches!(
                        val.get("event").and_then(Value::as_str),
                        Some("Trace.stopped" | "Trace.closed")
                    ) {
                        break;
                    }
                }
            }
            Ok(None) => {
                if deadline.is_some_and(|dl| std::time::Instant::now() >= dl) {
                    break;
                }
            }
            Err(error) => {
                let _ = writeln!(err, "surface-devtools: {error}");
                return EXIT_CLIENT;
            }
        }
    }
    let _ = conn.call(&Request {
        v: VERSION,
        id: 2,
        method: "Trace.unsubscribe".into(),
        params: json!({}),
    });
    0
}

fn execute(
    conn: &mut dyn Connection,
    method: &str,
    params: Value,
    out: &mut dyn Write,
    err: &mut dyn Write,
    finish: impl FnOnce(Value) -> Result<Value, ClientError>,
) -> i32 {
    let request = Request {
        v: VERSION,
        id: 1,
        method: method.into(),
        params,
    };
    match conn.call(&request) {
        Ok(reply) if reply.ok => match finish(reply.result.unwrap_or(Value::Null)) {
            Ok(result) => {
                let _ = writeln!(out, "{result}");
                0
            }
            Err(error) => {
                let _ = writeln!(err, "surface-devtools: {error}");
                EXIT_CLIENT
            }
        },
        Ok(reply) => {
            let (code, message) = reply
                .error
                .map(|error| (error.code.as_str(), error.message))
                .unwrap_or(("unknown", String::new()));
            let _ = writeln!(err, "error: {code}: {message}");
            EXIT_PROTOCOL
        }
        Err(error) => {
            let _ = writeln!(err, "surface-devtools: {error}");
            EXIT_CLIENT
        }
    }
}
