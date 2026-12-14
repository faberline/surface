//! Wire types of the Surface devtools protocol. Data and serde only.
//! See `docs/devtools-protocol.md`.
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod input;
pub use input::{EditKey, ImeEvent, InputEvent};

/// The one integer major version of the protocol.
pub const VERSION: u32 = 1;
/// The largest request id a client may send: 2^53 - 1.
pub const MAX_ID: u64 = (1 << 53) - 1;
pub const REQUEST_CAP_BYTES: u64 = 1 << 20;
pub const RESPONSE_CAP_BYTES: u64 = 16 << 20;
pub const DEFAULT_RING_SIZE: u64 = 4096;
pub const TRACE_MAX_CAPACITY: u64 = 65_536;
pub const TRACE_DEFAULT_LIMIT: u64 = 1000;
pub const TRACE_MAX_LIMIT: u64 = 10_000;
pub const TRACE_READ_OVERHEAD_BYTES: u64 = 64 << 10;
pub const TRACE_MAX_SUBSCRIBERS: usize = 4;
pub const TRACE_SUBSCRIBER_QUEUE_CAP: usize = 1024;
pub const INPUT_MAX_EVENTS: usize = 256;
pub const INPUT_MAX_TEXT_BYTES: usize = 64 << 10;
pub const INPUT_MAX_SCROLL_DELTA: f32 = 100_000.0;
pub const WAIT_DEFAULT_TIMEOUT_MS: u64 = 5_000;
pub const WAIT_MAX_TIMEOUT_MS: u64 = 30_000;
pub const SCHEMA_DOM: &str = "surface.dom.v1";
pub const SCHEMA_TRACE: &str = "surface.trace.v1";
pub const SCHEMA_PAINT: &str = "surface.paint.v1";
pub const PAGE_SCREENSHOT: &str = "Page.screenshot";
pub const SCREENSHOT_DEFAULT_MAX_SIDE: u32 = 4096;
pub const SCREENSHOT_MAX_SIDE: u32 = 8192;
/// Methods this version of the crate knows. Later issues extend the list.
pub const METHODS: &[&str] = &[
    "Devtools.capabilities",
    "DOM.snapshot",
    "DOM.query",
    "DOM.bindings",
    "DOM.scopes",
    "DOM.style",
    "Action.activate",
    "Action.fill",
    "Action.setValue",
    "Action.key",
    "Trace.start",
    "Trace.stop",
    "Trace.read",
    "Trace.subscribe",
    "Trace.unsubscribe",
    "Paint.displayList",
    "Layout.textLines",
    PAGE_SCREENSHOT,
    "Input.dispatch",
    "Wait.idle",
    "Wait.node",
    "Wait.text",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    UnsupportedVersion,
    UnknownMethod,
    InvalidParams,
    Unauthorized,
    NotReady,
    MissingNode,
    Disabled,
    OutsideModal,
    TooLarge,
    Timeout,
    ActionFailed,
    HostTimeout,
    HostClosed,
    RenderFailed,
}
impl ErrorCode {
    pub const ALL: [ErrorCode; 14] = [
        Self::UnsupportedVersion,
        Self::UnknownMethod,
        Self::InvalidParams,
        Self::Unauthorized,
        Self::NotReady,
        Self::MissingNode,
        Self::Disabled,
        Self::OutsideModal,
        Self::TooLarge,
        Self::Timeout,
        Self::ActionFailed,
        Self::HostTimeout,
        Self::HostClosed,
        Self::RenderFailed,
    ];
    /// The wire string. It matches the serde form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedVersion => "unsupported_version",
            Self::UnknownMethod => "unknown_method",
            Self::InvalidParams => "invalid_params",
            Self::Unauthorized => "unauthorized",
            Self::NotReady => "not_ready",
            Self::MissingNode => "missing_node",
            Self::Disabled => "disabled",
            Self::OutsideModal => "outside_modal",
            Self::TooLarge => "too_large",
            Self::Timeout => "timeout",
            Self::ActionFailed => "action_failed",
            Self::HostTimeout => "host_timeout",
            Self::HostClosed => "host_closed",
            Self::RenderFailed => "render_failed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub v: u32,
    /// Clients keep ids at or below 2^53 - 1 (`MAX_ID`), so that JavaScript
    /// numbers hold them exactly.
    pub id: u64,
    pub method: String,
    #[serde(default = "empty_params")]
    pub params: Value,
}
fn empty_params() -> Value {
    Value::Object(Default::default())
}

/// Optional parameters for `Page.screenshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotParams {
    /// Output pixels per logical pixel. Defaults to the window scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    /// Limit for the longer image side in pixels. Defaults to 4096.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_side: Option<u32>,
}

/// PNG data and effective dimensions for one native Surface frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotResult {
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    pub data_base64: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
}

/// A reply is either ok with a `result`, or not ok with an `error`. The
/// wire JSON has `ok` next to the id. A line with both, or neither, is
/// rejected on parse.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawReply")]
pub struct Reply {
    pub id: u64,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
}
#[derive(Deserialize)]
struct RawReply {
    id: u64,
    ok: bool,
    // `Some(null)` and a missing field differ, so keep the double Option.
    #[serde(default, deserialize_with = "present")]
    result: Option<Value>,
    #[serde(default)]
    error: Option<ErrorBody>,
}
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}
impl TryFrom<RawReply> for Reply {
    type Error = String;
    fn try_from(raw: RawReply) -> Result<Self, String> {
        match (raw.ok, &raw.result, &raw.error) {
            (true, Some(_), None) | (false, None, Some(_)) => Ok(Self {
                id: raw.id,
                ok: raw.ok,
                result: raw.result,
                error: raw.error,
            }),
            (true, None, _) => Err("an ok reply needs a result".into()),
            (false, _, None) => Err("a failed reply needs an error".into()),
            _ => Err("a reply holds a result or an error, not both".into()),
        }
    }
}
impl Reply {
    pub fn ok(id: u64, result: Value) -> Self {
        Self {
            id,
            ok: true,
            result: Some(result),
            error: None,
        }
    }
    pub fn error(id: u64, code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            id,
            ok: false,
            result: None,
            error: Some(ErrorBody {
                code,
                message: message.into(),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub event: String,
    pub seq: u64,
    pub params: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    pub request_bytes: u64,
    pub response_bytes: u64,
    pub ring_size: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Capabilities {
    pub version: u32,
    pub domains: Vec<String>,
    pub methods: Vec<String>,
    pub limits: Limits,
    pub schemas: Vec<String>,
}
impl Capabilities {
    /// What this version of the crate describes. A host may narrow it.
    pub fn current() -> Self {
        let mut domains: Vec<String> = Vec::new();
        for method in METHODS {
            let domain = method.split('.').next().unwrap_or(method);
            if !domains.iter().any(|d| d == domain) {
                domains.push(domain.to_string());
            }
        }
        Self {
            version: VERSION,
            domains,
            methods: METHODS.iter().map(|m| m.to_string()).collect(),
            limits: Limits {
                request_bytes: REQUEST_CAP_BYTES,
                response_bytes: RESPONSE_CAP_BYTES,
                ring_size: DEFAULT_RING_SIZE,
            },
            schemas: vec![SCHEMA_DOM.into(), SCHEMA_TRACE.into(), SCHEMA_PAINT.into()],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TraceKind {
    Input,
    Message,
    Update,
    Rebuild,
    Layout,
    Paint,
    Present,
    Error,
    Log,
}

/// One line of `surface.trace.v1`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceRecord {
    pub seq: u64,
    pub frame: u64,
    pub kind: TraceKind,
    pub t_ms: f64,
    pub dur_ms: f64,
    pub data: Value,
}

/// Parse one request line. Errors come back as the reply to send.
///
/// Order: JSON and envelope shape (`invalid_params`), then `v`
/// (`unsupported_version`), then the method (`unknown_method`). Unknown
/// fields in the envelope and in `params` are tolerated. A missing `params`
/// is `{}`. When the id cannot be read, the error reply has id 0.
pub fn parse_request(line: &str) -> Result<Request, Reply> {
    let invalid = |id: u64, message: &str| Reply::error(id, ErrorCode::InvalidParams, message);
    let value: Value =
        serde_json::from_str(line).map_err(|e| invalid(0, &format!("invalid JSON: {e}")))?;
    let id = value.get("id").and_then(Value::as_u64);
    let Some(id) = id else {
        return Err(invalid(0, "request needs an integer id"));
    };
    match value.get("v").and_then(Value::as_u64) {
        Some(v) if v == u64::from(VERSION) => {}
        Some(v) => {
            return Err(Reply::error(
                id,
                ErrorCode::UnsupportedVersion,
                format!("protocol version {v} is not supported; this is version {VERSION}"),
            ))
        }
        None => return Err(invalid(id, "request needs an integer v")),
    }
    let request: Request =
        serde_json::from_value(value).map_err(|e| invalid(id, &e.to_string()))?;
    if !METHODS.contains(&request.method.as_str()) {
        return Err(Reply::error(
            id,
            ErrorCode::UnknownMethod,
            format!("unknown method {}", request.method),
        ));
    }
    Ok(request)
}

/// Whether a devtools method can mutate application state and requires
/// a frame redraw after execution (`Action.*` and `Input.*`).
pub fn is_mutating(method: &str) -> bool {
    method.starts_with("Action.") || method.starts_with("Input.")
}

/// For `Wait.*` requests, returns the effective per-request timeout in
/// milliseconds (default `WAIT_DEFAULT_TIMEOUT_MS`, clamped to
/// `1..=WAIT_MAX_TIMEOUT_MS`). Returns `None` for non-wait methods.
pub fn wait_host_timeout_ms(request: &Request) -> Option<u64> {
    if !request.method.starts_with("Wait.") {
        return None;
    }
    let ms = request
        .params
        .get("timeout_ms")
        .and_then(Value::as_u64)
        .unwrap_or(WAIT_DEFAULT_TIMEOUT_MS)
        .clamp(1, WAIT_MAX_TIMEOUT_MS);
    Some(ms)
}
