//! MCP over stdio: `initialize`, `tools/list`, `tools/call`.
//!
//! Hand-written JSON-RPC 2.0, one message per line. One tool per protocol
//! method. The tool list and the descriptions come from
//! `Devtools.capabilities` of the connected app.
use crate::connection::Connection;
use crate::screenshot;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use surface_devtools_protocol::{
    Request, DEFAULT_RING_SIZE, PAGE_SCREENSHOT, SCREENSHOT_DEFAULT_MAX_SIDE, SCREENSHOT_MAX_SIDE,
    TRACE_DEFAULT_LIMIT, TRACE_MAX_CAPACITY, TRACE_MAX_LIMIT, VERSION, WAIT_DEFAULT_TIMEOUT_MS,
    WAIT_MAX_TIMEOUT_MS,
};

const SUPPORTED: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];
const LATEST: &str = "2025-06-18";

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;

/// An MCP server over one connection. It caches `Devtools.capabilities`.
#[derive(Default)]
pub struct McpServer {
    capabilities: Option<Value>,
    next_id: u64,
}

impl McpServer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Handle one JSON-RPC line. Returns the response, or `None` for a
    /// notification.
    pub fn handle_line(&mut self, conn: &mut dyn Connection, line: &str) -> Option<Value> {
        let message: Value = match serde_json::from_str(line) {
            Ok(message) => message,
            Err(error) => {
                return Some(failure(
                    Value::Null,
                    PARSE_ERROR,
                    &format!("parse error: {error}"),
                ))
            }
        };
        let Some(object) = message.as_object() else {
            return Some(failure(
                Value::Null,
                INVALID_REQUEST,
                "expected a JSON object",
            ));
        };
        let id = object.get("id").cloned();
        let Some(method) = object.get("method").and_then(Value::as_str) else {
            return id.map(|id| failure(id, INVALID_REQUEST, "no method"));
        };
        let params = object.get("params").cloned().unwrap_or(Value::Null);
        let Some(id) = id else {
            // A notification gets no response, known or not.
            return None;
        };
        Some(match method {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or("");
                let version = SUPPORTED.iter().find(|v| **v == asked).unwrap_or(&LATEST);
                success(
                    id,
                    json!({
                        "protocolVersion": version,
                        "capabilities": {"tools": {"listChanged": false}},
                        "serverInfo": {
                            "name": "surface-devtools",
                            "version": env!("CARGO_PKG_VERSION"),
                        },
                    }),
                )
            }
            "ping" => success(id, json!({})),
            "tools/list" => match self.capabilities(conn) {
                Ok(capabilities) => success(id, json!({"tools": tools(&capabilities)})),
                Err(message) => failure(id, INTERNAL_ERROR, &message),
            },
            "tools/call" => self.call_tool(conn, id, &params),
            other => failure(id, METHOD_NOT_FOUND, &format!("method not found: {other}")),
        })
    }

    /// Serve until the input ends. One response line per request line.
    pub fn serve(
        &mut self,
        conn: &mut dyn Connection,
        input: &mut dyn BufRead,
        out: &mut dyn Write,
    ) -> std::io::Result<()> {
        let mut line = String::new();
        loop {
            line.clear();
            if input.read_line(&mut line)? == 0 {
                return Ok(());
            }
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            if let Some(response) = self.handle_line(conn, text) {
                writeln!(out, "{response}")?;
                out.flush()?;
            }
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Request {
        self.next_id += 1;
        Request {
            v: VERSION,
            id: self.next_id,
            method: method.into(),
            params,
        }
    }

    /// `Devtools.capabilities`, fetched once.
    fn capabilities(&mut self, conn: &mut dyn Connection) -> Result<Value, String> {
        if let Some(cached) = &self.capabilities {
            return Ok(cached.clone());
        }
        let request = self.request("Devtools.capabilities", json!({}));
        let reply = conn.call(&request).map_err(|e| e.to_string())?;
        let result = match (reply.ok, reply.result, reply.error) {
            (true, Some(result), _) => result,
            (_, _, Some(error)) => {
                return Err(format!(
                    "Devtools.capabilities: {}: {}",
                    error.code.as_str(),
                    error.message
                ))
            }
            _ => return Err("Devtools.capabilities: no result".into()),
        };
        self.capabilities = Some(result.clone());
        Ok(result)
    }

    fn call_tool(&mut self, conn: &mut dyn Connection, id: Value, params: &Value) -> Value {
        let Some(name) = params["name"].as_str() else {
            return failure(id, INVALID_PARAMS, "tools/call needs a tool name");
        };
        let arguments = match params.get("arguments") {
            None | Some(Value::Null) => json!({}),
            Some(arguments) if arguments.is_object() => arguments.clone(),
            Some(_) => return failure(id, INVALID_PARAMS, "arguments must be an object"),
        };
        let capabilities = match self.capabilities(conn) {
            Ok(capabilities) => capabilities,
            Err(message) => return failure(id, INTERNAL_ERROR, &message),
        };
        // Only methods the app lists are forwarded.
        let method = methods(&capabilities)
            .into_iter()
            .find(|method| tool_name(method) == name);
        let Some(method) = method else {
            return failure(id, INVALID_PARAMS, &format!("unknown tool {name:?}"));
        };
        let request = self.request(&method, arguments);
        // The request is sent once. A failure is reported, not retried.
        match conn.call(&request) {
            Ok(reply) if reply.ok && method == PAGE_SCREENSHOT => success(
                id,
                screenshot_tool_result(reply.result.unwrap_or(Value::Null)),
            ),
            Ok(reply) if reply.ok => success(
                id,
                tool_result(false, &reply.result.unwrap_or(Value::Null).to_string()),
            ),
            Ok(reply) => {
                let (code, message) = reply
                    .error
                    .map(|error| (error.code.as_str(), error.message))
                    .unwrap_or(("unknown", String::new()));
                success(id, tool_result(true, &format!("error: {code}: {message}")))
            }
            Err(error) => success(id, tool_result(true, &format!("error: {error}"))),
        }
    }
}

fn tool_result(is_error: bool, text: &str) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

fn screenshot_tool_result(result: Value) -> Value {
    match screenshot::parse(result) {
        Ok((image, _)) => json!({
            "content": [
                {"type": "image", "mimeType": "image/png", "data": image.data_base64},
                {"type": "text", "text": screenshot::metadata(&image).to_string()}
            ],
            "isError": false
        }),
        Err(error) => tool_result(true, &format!("error: {error}")),
    }
}

fn success(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn failure(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn methods(capabilities: &Value) -> Vec<String> {
    capabilities["methods"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|m| m.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// The tool name of a protocol method, e.g. `Action.setValue` ->
/// `action_set_value`.
pub fn tool_name(method: &str) -> String {
    let mut name = String::new();
    let mut previous_lower = false;
    for ch in method.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && previous_lower {
                name.push('_');
            }
            name.push(ch.to_ascii_lowercase());
            previous_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else {
            if !name.ends_with('_') {
                name.push('_');
            }
            previous_lower = false;
        }
    }
    name
}

fn tools(capabilities: &Value) -> Vec<Value> {
    let application = capabilities["application"]
        .as_str()
        .unwrap_or("a Surface app");
    let version = &capabilities["version"];
    let schemas = capabilities["schemas"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let limits = &capabilities["limits"];
    methods(capabilities)
        .into_iter()
        .map(|method| {
            let domain = method.split('.').next().unwrap_or(&method);
            let (summary, schema) = known(&method);
            json!({
                "name": tool_name(&method),
                "description": format!(
                    "{summary} Surface devtools method {method} ({domain} domain, protocol \
                     version {version}) on {application}. Schemas: {schemas}. Request limit \
                     {} bytes, response limit {} bytes.",
                    limits["request_bytes"], limits["response_bytes"]
                ),
                "inputSchema": schema,
            })
        })
        .collect()
}

/// A summary and an input schema for the methods the client knows. Any
/// other method listed by the app gets a generic object schema.
fn known(method: &str) -> (&'static str, Value) {
    let string = json!({"type": "string"});
    match method {
        "Devtools.capabilities" => (
            "Describe the protocol: methods, limits and schemas.",
            json!({"type": "object", "properties": {}}),
        ),
        "DOM.snapshot" => (
            "Return the surface.dom.v1 snapshot with layout. A node with a \
             CellGrid also has cell_grid, with its text, size and cursor.",
            json!({"type": "object", "properties": {}}),
        ),
        "DOM.query" => (
            "Find nodes by stable id, role and accessible name.",
            json!({"type": "object", "properties": {
                "id": string, "role": string, "name": string}}),
        ),
        "DOM.bindings" => (
            "List event binding kinds and flags on nodes without exporting closures or message values.",
            json!({"type": "object", "properties": {}}),
        ),
        "DOM.scopes" => (
            "Return the active focus and modal scope stack.",
            json!({"type": "object", "properties": {}}),
        ),
        "DOM.style" => (
            "Return the declared and presented Style of a node and whether it is mid-transition.",
            json!({"type": "object", "properties": {"id": string}, "required": ["id"]}),
        ),
        "Paint.displayList" => (
            "Return the surface.paint.v1 display list of the last frame, optionally filtered by owner stable id.",
            json!({"type": "object", "properties": {
                "owner": string
            }}),
        ),
        "Layout.textLines" => (
            "Return laid-out line boxes (text_range, bounds, baseline) for all text nodes or one node id.",
            json!({"type": "object", "properties": {
                "id": string
            }}),
        ),
        "Input.dispatch" => (
            "Dispatch one or more typed InputEvent items through Runtime::dispatch (pointer, scroll, drag, text, IME).",
            json!({"type": "object", "properties": {
                "events": {"type": "array", "items": {"type": "object"}, "minItems": 1, "maxItems": 256},
                "event": {"type": "object"}
            }}),
        ),
        "Wait.idle" => (
            "Wait without blocking until the message queue is empty, needs_frame is false, layout is present, and no redraw is pending.",
            json!({"type": "object", "properties": {
                "timeout_ms": {"type": "integer", "minimum": 1, "maximum": WAIT_MAX_TIMEOUT_MS,
                    "default": WAIT_DEFAULT_TIMEOUT_MS}
            }}),
        ),
        "Wait.node" => (
            "Wait until a node reaches a semantic state (present, absent, enabled, disabled, focused, in_scope).",
            json!({"type": "object", "properties": {
                "id": string,
                "state": {"type": "string", "enum": ["present", "absent", "enabled", "disabled", "focused", "in_scope"]},
                "timeout_ms": {"type": "integer", "minimum": 1, "maximum": WAIT_MAX_TIMEOUT_MS,
                    "default": WAIT_DEFAULT_TIMEOUT_MS}
            }, "required": ["id", "state"]}),
        ),
        "Wait.text" => (
            "Wait until a node's accessible name or text-input display value matches equals/contains.",
            json!({"type": "object", "properties": {
                "id": string,
                "equals": string,
                "contains": string,
                "timeout_ms": {"type": "integer", "minimum": 1, "maximum": WAIT_MAX_TIMEOUT_MS,
                    "default": WAIT_DEFAULT_TIMEOUT_MS}
            }}),
        ),
        "Action.activate" => (
            "Activate a control, as a click or Enter would.",
            json!({"type": "object", "properties": {"id": string}, "required": ["id"]}),
        ),
        "Action.fill" => (
            "Replace the text of a text input.",
            json!({"type": "object",
                "properties": {"id": string, "value": string}, "required": ["id", "value"]}),
        ),
        "Action.setValue" => (
            "Set the numeric value of a slider or similar control.",
            json!({"type": "object",
                "properties": {"id": string, "value": {"type": "number"}},
                "required": ["id", "value"]}),
        ),
        "Action.key" => (
            "Send a semantic key to the focused control.",
            json!({"type": "object",
                "properties": {
                    "key": {"type": "string", "enum": [
                        "tab", "enter", "space", "escape", "left", "right", "up", "down",
                        "home", "end", "page_up", "page_down", "backspace", "delete",
                        "select_all", "undo", "redo"]},
                    "extend": {"type": "boolean"},
                    "by_word": {"type": "boolean"}},
                "required": ["key"]}),
        ),
        PAGE_SCREENSHOT => (
            "Capture the current native Surface frame as PNG.",
            json!({"type": "object", "properties": {
                "scale": {"type": "number", "exclusiveMinimum": 0,
                    "description": "Pixels per logical unit. Defaults to the window scale."},
                "max_side": {"type": "integer", "minimum": 1, "maximum": SCREENSHOT_MAX_SIDE,
                    "default": SCREENSHOT_DEFAULT_MAX_SIDE,
                    "description": "Maximum size of the longer side in pixels."}
            }}),
        ),
        "Trace.start" => (
            "Attach a new trace ring recorder to the running application.",
            json!({"type": "object", "properties": {
                "capacity": {"type": "integer", "minimum": 1, "maximum": TRACE_MAX_CAPACITY,
                    "default": DEFAULT_RING_SIZE,
                    "description": "Number of records kept in the ring."}
            }}),
        ),
        "Trace.read" => (
            "Read trace records after an optional cursor sequence number.",
            json!({"type": "object", "properties": {
                "after_seq": {"type": "integer", "minimum": 0,
                    "description": "Return records with seq strictly greater than after_seq."},
                "limit": {"type": "integer", "minimum": 1, "maximum": TRACE_MAX_LIMIT,
                    "default": TRACE_DEFAULT_LIMIT,
                    "description": "Maximum number of records to return."}
            }}),
        ),
        "Trace.stop" => (
            "Detach and discard the active trace recorder.",
            json!({"type": "object", "properties": {}}),
        ),
        _ => (
            "Call a method the client has no schema for.",
            json!({"type": "object", "additionalProperties": true}),
        ),
    }
}
