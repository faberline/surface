//! Protocol-typed devtools executor. See `docs/devtools-protocol.md`.
//!
//! Methods use the same controlled state and input paths as the host.
//! The jet bridge (`bridge.rs`) is a thin adapter over [`Call`].
//!
//! The protocol has a closed set of error codes. A failure also keeps a
//! finer `reason`: the jet bridge code. The adapter sends the reason. The
//! executor sends the protocol code and puts the reason in front of the
//! message when it differs, for example `read_only: field x is read-only`.
//!
//! | reason | protocol code |
//! | --- | --- |
//! | `missing_node`, `disabled`, `outside_modal`, `action_failed` | same |
//! | `invalid_role`, `wrong_role`, `invalid_value` | `invalid_params` |
//! | `composition_active`, `no_focused_control` | `not_ready` |
//! | `read_only`, `serialization_failed` | `action_failed` |
use crate::{AppError, Application, EditKey, Event, KeyPress, Modifiers, Runtime};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use surface::{CellCursorShape, CellGrid, Node, NodeId, Role, TextMeasurer};
use surface_devtools_protocol::{
    Capabilities, ErrorCode, InputEvent, Limits, Reply, Request, DEFAULT_RING_SIZE,
    INPUT_MAX_EVENTS, REQUEST_CAP_BYTES, RESPONSE_CAP_BYTES, SCHEMA_DOM, SCHEMA_PAINT,
    SCHEMA_TRACE, TRACE_DEFAULT_LIMIT, TRACE_MAX_CAPACITY, TRACE_MAX_LIMIT,
    TRACE_READ_OVERHEAD_BYTES, VERSION,
};

/// The methods this executor runs.
pub(crate) const METHODS: [&str; 16] = [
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
    "Paint.displayList",
    "Layout.textLines",
    "Input.dispatch",
];

pub(crate) struct Failure {
    pub(crate) code: ErrorCode,
    /// The jet bridge code. It equals `code.as_str()` for protocol codes.
    pub(crate) reason: &'static str,
    pub(crate) message: String,
}
impl Failure {
    fn new(code: ErrorCode, reason: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            reason,
            message: message.into(),
        }
    }
    fn protocol(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::new(code, code.as_str(), message)
    }
    fn wire_message(&self) -> String {
        if self.reason == self.code.as_str() {
            self.message.clone()
        } else {
            format!("{}: {}", self.reason, self.message)
        }
    }
}
impl From<AppError> for Failure {
    fn from(error: AppError) -> Self {
        Self::protocol(ErrorCode::ActionFailed, error.to_string())
    }
}

/// A semantic key. The wire names are snake case, as in the jet bridge.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Key {
    Tab,
    Enter,
    Space,
    Escape,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Backspace,
    Delete,
    SelectAll,
    Undo,
    Redo,
}

/// One parsed executor call.
pub(crate) enum Call {
    Capabilities,
    Snapshot,
    Query {
        id: Option<String>,
        role: Option<String>,
        name: Option<String>,
    },
    Activate {
        id: String,
    },
    Fill {
        id: String,
        value: String,
    },
    SetValue {
        id: String,
        value: f64,
    },
    Key {
        key: Key,
        extend: bool,
        by_word: bool,
    },
    TraceStart {
        capacity: u64,
    },
    TraceStop,
    TraceRead {
        after_seq: Option<u64>,
        limit: u64,
        kinds: Option<Vec<surface_devtools_protocol::TraceKind>>,
    },
    PaintDisplayList {
        owner: Option<String>,
    },
    DomBindings,
    DomScopes,
    DomStyle {
        id: String,
    },
    LayoutTextLines {
        id: Option<String>,
    },
    InputDispatch {
        events: Vec<Event>,
    },
}

#[derive(Deserialize)]
struct QueryParams {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    name: Option<String>,
}
#[derive(Deserialize)]
struct IdParams {
    id: String,
}
#[derive(Deserialize)]
struct FillParams {
    id: String,
    value: String,
}
#[derive(Deserialize)]
struct SetValueParams {
    id: String,
    value: f64,
}
#[derive(Deserialize)]
struct KeyParams {
    key: Key,
    #[serde(default)]
    extend: bool,
    #[serde(default)]
    by_word: bool,
}
#[derive(Deserialize)]
struct TraceStartParams {
    #[serde(default)]
    capacity: Option<u64>,
}
#[derive(Deserialize)]
struct TraceReadParams {
    #[serde(default)]
    after_seq: Option<u64>,
    #[serde(default)]
    limit: Option<u64>,
    #[serde(default)]
    kinds: Option<Vec<surface_devtools_protocol::TraceKind>>,
}
#[derive(Deserialize)]
struct PaintDisplayListParams {
    #[serde(default)]
    owner: Option<String>,
}
#[derive(Deserialize)]
struct LayoutTextLinesParams {
    #[serde(default)]
    id: Option<String>,
}
#[derive(Deserialize)]
struct InputDispatchParams {
    #[serde(default)]
    events: Option<Vec<InputEvent>>,
    #[serde(default)]
    event: Option<InputEvent>,
}

fn params<T: DeserializeOwned>(method: &str, params: Value) -> Result<T, Failure> {
    serde_json::from_value(params)
        .map_err(|error| Failure::protocol(ErrorCode::InvalidParams, format!("{method}: {error}")))
}

impl Call {
    /// Unknown fields in `params` are tolerated.
    fn parse(method: &str, value: Value) -> Result<Self, Failure> {
        Ok(match method {
            "Devtools.capabilities" => Self::Capabilities,
            "DOM.snapshot" => Self::Snapshot,
            "DOM.query" => {
                let QueryParams { id, role, name } = params(method, value)?;
                Self::Query { id, role, name }
            }
            "DOM.bindings" => Self::DomBindings,
            "DOM.scopes" => Self::DomScopes,
            "DOM.style" => {
                let IdParams { id } = params(method, value)?;
                Self::DomStyle { id }
            }
            "Action.activate" => {
                let IdParams { id } = params(method, value)?;
                Self::Activate { id }
            }
            "Action.fill" => {
                let FillParams { id, value } = params(method, value)?;
                Self::Fill { id, value }
            }
            "Action.setValue" => {
                let SetValueParams { id, value } = params(method, value)?;
                Self::SetValue { id, value }
            }
            "Action.key" => {
                let KeyParams {
                    key,
                    extend,
                    by_word,
                } = params(method, value)?;
                Self::Key {
                    key,
                    extend,
                    by_word,
                }
            }
            "Trace.start" => {
                let TraceStartParams { capacity } = params(method, value)?;
                let capacity = capacity.unwrap_or(DEFAULT_RING_SIZE);
                if !(1..=TRACE_MAX_CAPACITY).contains(&capacity) {
                    return Err(Failure::protocol(
                        ErrorCode::InvalidParams,
                        format!("Trace.start: capacity must be between 1 and {TRACE_MAX_CAPACITY}"),
                    ));
                }
                Self::TraceStart { capacity }
            }
            "Trace.stop" => Self::TraceStop,
            "Trace.read" => {
                let TraceReadParams {
                    after_seq,
                    limit,
                    kinds,
                } = params(method, value)?;
                let limit = limit.unwrap_or(TRACE_DEFAULT_LIMIT);
                if !(1..=TRACE_MAX_LIMIT).contains(&limit) {
                    return Err(Failure::protocol(
                        ErrorCode::InvalidParams,
                        format!("Trace.read: limit must be between 1 and {TRACE_MAX_LIMIT}"),
                    ));
                }
                Self::TraceRead {
                    after_seq,
                    limit,
                    kinds,
                }
            }
            "Paint.displayList" => {
                let PaintDisplayListParams { owner } = params(method, value)?;
                Self::PaintDisplayList { owner }
            }
            "Layout.textLines" => {
                let LayoutTextLinesParams { id } = params(method, value)?;
                Self::LayoutTextLines { id }
            }
            "Input.dispatch" => {
                let InputDispatchParams { events, event } = params(method, value)?;
                let raw = match (events, event) {
                    (Some(list), None) => list,
                    (None, Some(single)) => vec![single],
                    (Some(_), Some(_)) => {
                        return Err(Failure::protocol(
                            ErrorCode::InvalidParams,
                            "Input.dispatch: provide either events or event, not both",
                        ))
                    }
                    (None, None) => {
                        return Err(Failure::protocol(
                            ErrorCode::InvalidParams,
                            "Input.dispatch: events or event is required",
                        ))
                    }
                };
                if raw.is_empty() || raw.len() > INPUT_MAX_EVENTS {
                    return Err(Failure::protocol(
                        ErrorCode::InvalidParams,
                        format!(
                            "Input.dispatch: event count must be between 1 and {INPUT_MAX_EVENTS}"
                        ),
                    ));
                }
                let mut converted = Vec::with_capacity(raw.len());
                for (index, item) in raw.iter().enumerate() {
                    let ev = crate::devtools_input::validate_and_convert(item).map_err(|msg| {
                        Failure::protocol(
                            ErrorCode::InvalidParams,
                            format!("Input.dispatch[{index}]: {msg}"),
                        )
                    })?;
                    converted.push(ev);
                }
                Self::InputDispatch { events: converted }
            }
            method => {
                return Err(Failure::protocol(
                    ErrorCode::UnknownMethod,
                    format!("unknown method {method}"),
                ))
            }
        })
    }
}

impl<A: Application> Runtime<A> {
    /// Advertise methods that the host handles before calling the executor.
    pub fn set_host_methods(&mut self, methods: &'static [&'static str]) {
        self.host_methods = methods;
    }

    /// Run one devtools request. A rejected request changes no state.
    pub fn execute_devtools(&mut self, request: Request) -> Reply {
        self.execute_devtools_inner(request, None)
    }

    /// Run one devtools request with a text measurer for `Layout.textLines`.
    pub fn execute_devtools_measured(
        &mut self,
        request: Request,
        measurer: &mut impl TextMeasurer,
    ) -> Reply {
        self.execute_devtools_inner(request, Some(measurer))
    }

    fn execute_devtools_inner(
        &mut self,
        request: Request,
        measurer: Option<&mut dyn TextMeasurer>,
    ) -> Reply {
        if request.v != VERSION {
            return Reply::error(
                request.id,
                ErrorCode::UnsupportedVersion,
                format!(
                    "protocol version {} is not supported; this is version {VERSION}",
                    request.v
                ),
            );
        }
        let outcome = Call::parse(&request.method, request.params).and_then(|call| match call {
            Call::LayoutTextLines { id } => {
                let Some(measurer) = measurer else {
                    return Err(Failure::protocol(ErrorCode::NotReady, "no measurer"));
                };
                self.devtools_layout_text_lines(id.as_deref(), measurer)
            }
            other => self.run_devtools(other),
        });
        match outcome {
            Ok(result) => Reply::ok(request.id, result),
            Err(failure) => Reply::error(request.id, failure.code, failure.wire_message()),
        }
    }

    fn devtools_capabilities(&self) -> Result<Value, Failure> {
        let methods = METHODS.into_iter().chain(self.host_methods.iter().copied());
        let mut domains: Vec<String> = Vec::new();
        for method in methods.clone() {
            let domain = method.split('.').next().unwrap_or(method);
            if !domains.iter().any(|known| known == domain) {
                domains.push(domain.into());
            }
        }
        let capabilities = Capabilities {
            version: VERSION,
            domains,
            methods: methods.map(str::to_owned).collect(),
            limits: Limits {
                request_bytes: REQUEST_CAP_BYTES,
                response_bytes: RESPONSE_CAP_BYTES,
                ring_size: DEFAULT_RING_SIZE,
            },
            schemas: vec![SCHEMA_DOM.into(), SCHEMA_TRACE.into(), SCHEMA_PAINT.into()],
        };
        let mut result = serialize(&capabilities)?;
        if let Value::Object(map) = &mut result {
            map.insert("application".into(), self.app.title().into());
        }
        Ok(result)
    }

    /// The DOM export, with the grid of each grid node added to its node.
    fn devtools_snapshot(&self) -> Result<Value, Failure> {
        let mut result = serialize(&self.snapshot())?;
        // The node array and the DOM share their indices.
        for (id, node) in self.dom.iter() {
            if let Some(grid) = node.cell_grid_value() {
                result["dom"]["nodes"][id.index()]["cell_grid"] = devtools_grid(grid);
            }
        }
        Ok(result)
    }

    fn devtools_trace_start(&mut self, capacity: u64) -> Result<Value, Failure> {
        if self.trace.is_some() {
            return Err(Failure::protocol(
                ErrorCode::ActionFailed,
                "trace is already started; call Trace.stop first",
            ));
        }
        let Some(factory) = &self.trace_clock else {
            return Err(Failure::protocol(
                ErrorCode::NotReady,
                "trace clock is not installed",
            ));
        };
        let recorder = crate::trace::Recorder::with_capacity(capacity as usize, factory());
        self.attach_trace(recorder);
        Ok(json!({
            "started": true,
            "capacity": capacity,
            "next_seq": 0,
        }))
    }

    fn devtools_trace_stop(&mut self) -> Result<Value, Failure> {
        let Some(recorder) = self.detach_trace() else {
            return Err(Failure::protocol(
                ErrorCode::NotReady,
                "no trace is running",
            ));
        };
        Ok(json!({
            "stopped": true,
            "records": recorder.len(),
        }))
    }

    fn devtools_trace_read(
        &mut self,
        after_seq: Option<u64>,
        limit: u64,
        kinds: Option<&[surface_devtools_protocol::TraceKind]>,
    ) -> Result<Value, Failure> {
        self.trace_drain_logs();
        let Some(recorder) = self.trace() else {
            return Err(Failure::protocol(
                ErrorCode::NotReady,
                "no trace is running",
            ));
        };
        let expected_first = match after_seq {
            None => 0,
            Some(after) => after.saturating_add(1),
        };
        let earliest = recorder.earliest_seq().unwrap_or(recorder.next_seq());
        let dropped = earliest.saturating_sub(expected_first);

        let limit = limit as usize;
        let cap = (RESPONSE_CAP_BYTES - TRACE_READ_OVERHEAD_BYTES) as usize;
        let mut array_bytes: usize = 2; // '[' and ']'
        let mut records: Vec<Value> = Vec::new();
        let mut last_seq: Option<u64> = None;
        let mut json_buf = String::new();
        let mut iter = recorder.records_after(after_seq).filter(|record| {
            kinds.is_none_or(|allowed| {
                let kind = match record.kind() {
                    crate::trace::RecordKind::Input => surface_devtools_protocol::TraceKind::Input,
                    crate::trace::RecordKind::Message => {
                        surface_devtools_protocol::TraceKind::Message
                    }
                    crate::trace::RecordKind::Update => {
                        surface_devtools_protocol::TraceKind::Update
                    }
                    crate::trace::RecordKind::Rebuild => {
                        surface_devtools_protocol::TraceKind::Rebuild
                    }
                    crate::trace::RecordKind::Layout => {
                        surface_devtools_protocol::TraceKind::Layout
                    }
                    crate::trace::RecordKind::Paint => surface_devtools_protocol::TraceKind::Paint,
                    crate::trace::RecordKind::Present => {
                        surface_devtools_protocol::TraceKind::Present
                    }
                    crate::trace::RecordKind::Error => surface_devtools_protocol::TraceKind::Error,
                    crate::trace::RecordKind::Log => surface_devtools_protocol::TraceKind::Log,
                };
                allowed.contains(&kind)
            })
        });

        for (max_fitting, record) in iter.by_ref().take(limit).enumerate() {
            json_buf.clear();
            record.write_json(&mut json_buf);
            let add = json_buf.len() + usize::from(!records.is_empty());
            if array_bytes + add > cap {
                return Err(Failure::protocol(
                    ErrorCode::TooLarge,
                    format!("trace read exceeds response cap; retry with limit <= {max_fitting}"),
                ));
            }
            let value: Value = serde_json::from_str(&json_buf).map_err(|error| {
                Failure::new(
                    ErrorCode::ActionFailed,
                    "serialization_failed",
                    error.to_string(),
                )
            })?;
            array_bytes += add;
            last_seq = Some(record.seq());
            records.push(value);
        }
        let more = iter.next().is_some();
        let next_after_seq = last_seq.or(after_seq);

        Ok(json!({
            "records": records,
            "next_after_seq": next_after_seq,
            "more": more,
            "dropped": dropped,
        }))
    }

    fn devtools_paint_display_list(&self, owner: Option<&str>) -> Result<Value, Failure> {
        let Some(mut export) = self.paint_snapshot() else {
            return Err(Failure::protocol(ErrorCode::NotReady, "no current frame"));
        };
        if let Some(owner) = owner {
            export
                .ops
                .retain(|op| op.owner.id.as_deref() == Some(owner));
        }
        serialize(&export)
    }

    fn devtools_dom_bindings(&self) -> Result<Value, Failure> {
        let bindings: Vec<Value> = self
            .bindings
            .iter()
            .map(|(node_id, binding)| {
                let id = self
                    .dom
                    .get(*node_id)
                    .ok()
                    .and_then(|node| node.stable_id());
                let mut handlers: Vec<&'static str> = Vec::new();
                if binding.activate.is_some() {
                    handlers.push("activate");
                }
                if binding.input.is_some() {
                    handlers.push("input");
                }
                if binding.value.is_some() {
                    handlers.push("value");
                }
                if binding.roving.is_some() {
                    handlers.push("roving");
                }
                if binding.dismiss.is_some() {
                    handlers.push("dismiss");
                }
                if binding.key.is_some() {
                    handlers.push("key");
                }
                if binding.context.is_some() {
                    handlers.push("context");
                }
                json!({
                    "id": id,
                    "handlers": handlers,
                    "read_only": binding.text_options.read_only,
                    "stick": binding.stick,
                })
            })
            .collect();
        Ok(json!({ "bindings": bindings }))
    }

    fn devtools_dom_scopes(&self) -> Result<Value, Failure> {
        let scopes: Vec<Value> = self
            .scopes
            .iter()
            .map(|scope| {
                json!({
                    "id": scope.id,
                    "restore": scope.restore,
                })
            })
            .collect();
        let active = self.scopes.last().map(|scope| scope.id.as_str());
        Ok(json!({
            "scopes": scopes,
            "active": active,
            "modal_outside": self.modal_outside,
        }))
    }

    fn devtools_dom_style(&self, id: &str) -> Result<Value, Failure> {
        let Some(frame) = self.paint_frame.as_ref() else {
            return Err(Failure::protocol(ErrorCode::NotReady, "no current frame"));
        };
        let declared_id = self.dom.by_id(id).ok_or_else(|| {
            Failure::protocol(
                ErrorCode::MissingNode,
                format!("no current node with ID {id}"),
            )
        })?;
        let presented_id = frame.dom.by_id(id).ok_or_else(|| {
            Failure::protocol(
                ErrorCode::MissingNode,
                format!("no current node with ID {id}"),
            )
        })?;
        let declared = self.dom.get(declared_id).map_err(AppError::from)?.style();
        let presented = frame.dom.get(presented_id).map_err(AppError::from)?.style();
        let animating = declared != presented;
        Ok(json!({
            "id": id,
            "declared": serialize(declared)?,
            "presented": serialize(presented)?,
            "animating": animating,
        }))
    }

    fn devtools_layout_text_lines(
        &self,
        target: Option<&str>,
        measurer: &mut dyn TextMeasurer,
    ) -> Result<Value, Failure> {
        let Some(computed) = self.computed.as_ref() else {
            return Err(Failure::protocol(ErrorCode::NotReady, "no current frame"));
        };
        let node_ids: Vec<NodeId> = match target {
            Some(id) => {
                let node_id = self.dom.by_id(id).ok_or_else(|| {
                    Failure::protocol(
                        ErrorCode::MissingNode,
                        format!("no current node with ID {id}"),
                    )
                })?;
                vec![node_id]
            }
            None => self
                .dom
                .iter()
                .filter_map(|(id, node)| node.text_value().is_some().then_some(id))
                .collect(),
        };
        let mut nodes = Vec::with_capacity(node_ids.len());
        for node_id in node_ids {
            let node = self.dom.get(node_id).map_err(AppError::from)?;
            let text = node.text_value().unwrap_or_default();
            let padded = computed.nodes[node_id.index()]
                .bounds
                .inset(node.style().padding);
            let style = node.style().text_style();
            let layout = measurer.text_layout_styled(text, &style, Some(padded.width));
            let lines: Vec<Value> = layout
                .clusters
                .chunk_by(|a, b| a.bounds.y == b.bounds.y)
                .map(|line| {
                    let start = line.iter().map(|c| c.bytes.start).min().unwrap_or(0);
                    let end = line.iter().map(|c| c.bytes.end).max().unwrap_or(0);
                    let min_x = line
                        .iter()
                        .map(|c| c.bounds.x)
                        .fold(f32::INFINITY, f32::min);
                    let max_x = line
                        .iter()
                        .map(|c| c.bounds.x + c.bounds.width)
                        .fold(f32::NEG_INFINITY, f32::max);
                    let y = line[0].bounds.y;
                    let height = line.iter().map(|c| c.bounds.height).fold(0.0_f32, f32::max);
                    let baseline = padded.y + y + style.font_size.min(height);
                    json!({
                        "text_range": [start, end],
                        "bounds": {
                            "x": padded.x + min_x,
                            "y": padded.y + y,
                            "width": (max_x - min_x).max(0.0),
                            "height": height,
                        },
                        "baseline": baseline,
                    })
                })
                .collect();
            nodes.push(json!({
                "id": node.stable_id(),
                "lines": lines,
            }));
        }
        Ok(json!({ "nodes": nodes }))
    }

    fn devtools_input_dispatch(&mut self, events: Vec<Event>) -> Result<Value, Failure> {
        crate::devtools_input::reset_message_count();
        let mut handled = Vec::with_capacity(events.len());
        for (index, event) in events.into_iter().enumerate() {
            match self.dispatch(event) {
                Ok(was_handled) => handled.push(was_handled),
                Err(error) => {
                    return Err(Failure::protocol(
                        ErrorCode::ActionFailed,
                        format!(
                            "Input.dispatch failed at index {index} (applied: {index}): {error}"
                        ),
                    ));
                }
            }
        }
        let messages = crate::devtools_input::message_count();
        Ok(json!({
            "handled": handled,
            "messages": messages,
            "rejected_at": Value::Null,
        }))
    }

    /// A target for an action: present, enabled and inside the active modal.
    fn devtools_target(&self, key: &str) -> Result<NodeId, Failure> {
        let id = self.dom.by_id(key).ok_or_else(|| {
            Failure::protocol(
                ErrorCode::MissingNode,
                format!("no current node with ID {key}"),
            )
        })?;
        let node = self.dom.get(id).map_err(AppError::from)?;
        if node.is_disabled() {
            return Err(Failure::protocol(
                ErrorCode::Disabled,
                format!("control {key} is disabled"),
            ));
        }
        if !self.in_scope(id) {
            return Err(Failure::protocol(
                ErrorCode::OutsideModal,
                format!("control {key} is outside the active modal"),
            ));
        }
        Ok(id)
    }

    fn composing(&self) -> bool {
        self.editors.values().any(|editor| editor.is_composing())
    }

    /// Run one parsed call. Validation happens before any state changes.
    pub(crate) fn run_devtools(&mut self, call: Call) -> Result<Value, Failure> {
        let changed = match call {
            Call::Capabilities => return self.devtools_capabilities(),
            Call::Snapshot => return self.devtools_snapshot(),
            Call::TraceStart { capacity } => return self.devtools_trace_start(capacity),
            Call::TraceStop => return self.devtools_trace_stop(),
            Call::TraceRead {
                after_seq,
                limit,
                kinds,
            } => return self.devtools_trace_read(after_seq, limit, kinds.as_deref()),
            Call::PaintDisplayList { owner } => {
                return self.devtools_paint_display_list(owner.as_deref())
            }
            Call::DomBindings => return self.devtools_dom_bindings(),
            Call::DomScopes => return self.devtools_dom_scopes(),
            Call::DomStyle { id } => return self.devtools_dom_style(&id),
            Call::LayoutTextLines { .. } => {
                return Err(Failure::protocol(ErrorCode::NotReady, "no measurer"));
            }
            Call::InputDispatch { events } => return self.devtools_input_dispatch(events),
            Call::Query { id, role, name } => {
                let role: Option<Role> = role
                    .map(|role| serde_json::from_value(role.into()))
                    .transpose()
                    .map_err(|_| {
                        Failure::new(
                            ErrorCode::InvalidParams,
                            "invalid_role",
                            "use a Surface Role enum name; for example TextInput",
                        )
                    })?;
                let matches: Vec<_> = self
                    .dom
                    .iter()
                    .filter(|(_, node)| {
                        id.as_deref().is_none_or(|id| node.stable_id() == Some(id))
                            && role.is_none_or(|role| node.role() == role)
                            && name.as_deref().is_none_or(|name| node.name() == name)
                    })
                    .map(|(id, node)| {
                        Ok(json!({
                            "node":devtools_node(node)?,
                            "layout":self.computed.as_ref().and_then(|layout| layout.nodes.get(id.index())),
                            "in_scope":self.in_scope(id)
                        }))
                    })
                    .collect::<Result<_, Failure>>()?;
                return Ok(json!({"matches":matches}));
            }
            Call::Activate { id } => {
                self.devtools_target(&id)?;
                self.activate(&id)?
            }
            Call::Fill { id, value } => {
                let target = self.devtools_target(&id)?;
                if self.dom.get(target).map_err(AppError::from)?.role() != Role::TextInput {
                    return Err(Failure::new(
                        ErrorCode::InvalidParams,
                        "wrong_role",
                        "fill requires a text input",
                    ));
                }
                if self.bindings[&target].text_options.read_only {
                    return Err(Failure::new(
                        ErrorCode::ActionFailed,
                        "read_only",
                        format!("field {id} is read-only"),
                    ));
                }
                if self.composing() {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "composition_active",
                        "finish composition or send Escape before filling",
                    ));
                }
                // Validate before changing focus. Do not activate an optional press handler.
                self.drop_focus_request();
                self.focused = Some(id);
                let end = value.len();
                self.dispatch(Event::InputValue {
                    value,
                    anchor: end,
                    cursor: end,
                })?
            }
            Call::SetValue { id, value } => {
                let target = self.devtools_target(&id)?;
                if self.dom.get(target).map_err(AppError::from)?.role() != Role::Slider {
                    return Err(Failure::new(
                        ErrorCode::InvalidParams,
                        "wrong_role",
                        "set_value requires a slider",
                    ));
                }
                if !value.is_finite() {
                    return Err(Failure::new(
                        ErrorCode::InvalidParams,
                        "invalid_value",
                        "range value must be finite",
                    ));
                }
                self.set_value(&id, value)?
            }
            Call::Key {
                key,
                extend,
                by_word,
            } => {
                if !matches!(key, Key::Escape) && self.composing() {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "composition_active",
                        "finish composition or send Escape before a semantic key",
                    ));
                }
                let input = self.input_snapshot();
                if !matches!(key, Key::Tab | Key::Escape) && self.focused_node().is_none() {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "no_focused_control",
                        "focus a control first",
                    ));
                }
                let multiline = input.as_ref().is_some_and(|input| input.multiline);
                if input.as_ref().is_some_and(|input| input.read_only)
                    && (matches!(
                        key,
                        Key::Space | Key::Backspace | Key::Delete | Key::Undo | Key::Redo
                    ) || (matches!(key, Key::Enter) && multiline))
                {
                    return Err(Failure::new(
                        ErrorCode::ActionFailed,
                        "read_only",
                        "the focused field is read-only",
                    ));
                }
                if matches!(key, Key::Enter) && !multiline {
                    let press = KeyPress::new(
                        crate::Key::Enter,
                        Modifiers {
                            shift: extend,
                            ..Modifiers::default()
                        },
                    );
                    let uses_key_navigation = self
                        .focused_node()
                        .and_then(|id| self.bindings.get(&id))
                        .is_some_and(|binding| binding.key_focus_navigation.is_some());
                    if input.is_some() || uses_key_navigation {
                        let consumed = self.key(&press)?;
                        self.cancel_keyboard_press();
                        if consumed {
                            return Ok(json!({"changed":true,"focused":self.focused}));
                        }
                    }
                }
                let text_input_arrow = match key {
                    Key::Up => Some(crate::Key::ArrowUp),
                    Key::Down => Some(crate::Key::ArrowDown),
                    _ => None,
                };
                if let Some(arrow) = text_input_arrow.filter(|_| {
                    input.is_some()
                        && !extend
                        && !by_word
                        && self
                            .focused_node()
                            .and_then(|id| self.bindings.get(&id))
                            .is_some_and(|binding| {
                                binding.key_focus_input != super::KeyFocusInput::Control
                            })
                }) {
                    if self.key(&KeyPress::new(arrow, Modifiers::default()))? {
                        return Ok(json!({"changed":true,"focused":self.focused}));
                    }
                }
                if input.is_none() && !extend && !by_word {
                    let deletion = match key {
                        Key::Backspace => Some(crate::Key::Backspace),
                        Key::Delete => Some(crate::Key::Delete),
                        _ => None,
                    };
                    if let Some(key) = deletion {
                        if self.key(&KeyPress::new(key, Modifiers::default()))? {
                            return Ok(json!({"changed":true,"focused":self.focused}));
                        }
                    }
                }
                let event = match key {
                    Key::Tab => Event::FocusNext { reverse: extend },
                    Key::Escape => Event::Cancel,
                    Key::Enter if multiline => Event::Text("\n".into()),
                    Key::Space if input.is_some() => Event::Text(" ".into()),
                    Key::Enter | Key::Space => Event::Activate,
                    Key::Left => edit(EditKey::Left, extend, by_word),
                    Key::Right => edit(EditKey::Right, extend, by_word),
                    Key::Up => edit(EditKey::Up, extend, by_word),
                    Key::Down => edit(EditKey::Down, extend, by_word),
                    Key::Home => edit(EditKey::Home, extend, by_word),
                    Key::End => edit(EditKey::End, extend, by_word),
                    Key::PageUp => edit(EditKey::PageUp, extend, by_word),
                    Key::PageDown => edit(EditKey::PageDown, extend, by_word),
                    Key::Backspace => edit(EditKey::Backspace, extend, by_word),
                    Key::Delete => edit(EditKey::Delete, extend, by_word),
                    Key::SelectAll => edit(EditKey::SelectAll, extend, by_word),
                    Key::Undo => edit(EditKey::Undo, extend, by_word),
                    Key::Redo => edit(EditKey::Redo, extend, by_word),
                };
                self.dispatch(event)?
            }
        };
        Ok(json!({"changed":changed,"focused":self.focused}))
    }
}

fn edit(key: EditKey, extend: bool, by_word: bool) -> Event {
    Event::Edit {
        key,
        extend,
        by_word,
    }
}

/// One node as `DOM.query` returns it.
fn devtools_node(node: &Node) -> Result<Value, Failure> {
    let mut result = serialize(node)?;
    if let Some(grid) = node.cell_grid_value() {
        result["cell_grid"] = devtools_grid(grid);
    }
    Ok(result)
}

/// The `cell_grid` field of a node: size, text and cursor. It has no colors,
/// flags or cells. The text can hold private content, so only a devtools
/// reply carries it.
fn devtools_grid(grid: &CellGrid) -> Value {
    let cursor = grid.cursor_state().map(|cursor| {
        let shape = match cursor.shape {
            CellCursorShape::Block => "Block",
            CellCursorShape::HollowBlock => "HollowBlock",
            CellCursorShape::Bar => "Bar",
            CellCursorShape::Underline => "Underline",
        };
        json!({"column":cursor.column,"row":cursor.row,"shape":shape})
    });
    json!({
        "columns":grid.columns(),
        "rows":grid.rows(),
        "text":grid.text(),
        "cursor":cursor
    })
}

fn serialize<T: serde::Serialize>(value: &T) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| {
        Failure::new(
            ErrorCode::ActionFailed,
            "serialization_failed",
            error.to_string(),
        )
    })
}
