//! Session recording and deterministic headless replay (`surface.replay.v1`, issue #160, O15).
use crate::{
    devtools_input, AppError, Application, DomExport, Event, Key, KeyPress, Modifiers, Runtime,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use surface::TextMeasurer;
use surface_devtools_protocol::InputEvent;

pub const REPLAY_SCHEMA: &str = "surface.replay.v1";
pub const MEASURER_FIXED_V1: &str = "fixed-metrics-v1";
const REDACTED_TEXT: &str = "[REDACTED]";

#[derive(Clone, Copy, Debug, Default)]
pub struct ReplayOptions {
    pub allow_incomplete: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("application runtime error: {0}")]
    App(#[from] AppError),
    #[error("replay parse error at line {line}: {message}")]
    Parse { line: usize, message: String },
    #[error("unsupported replay schema: {0}")]
    Schema(String),
    #[error("replay integrity check failed: expected hash {expected}, computed {actual}")]
    Edited { expected: String, actual: String },
    #[error("replay is incomplete (recorded external wake or out-of-band message); pass allow_incomplete to override")]
    Incomplete,
    #[error("replay is redacted and cannot be replayed for exact DOM equality")]
    Redacted,
    #[error("replay step {step} invalid: {message}")]
    InvalidStep { step: usize, message: String },
    #[error("replay diverged after step {step} (expected {expected_hash}, actual {actual_hash}) at {first_diff_path}")]
    Diverged {
        step: usize,
        expected_hash: String,
        actual_hash: String,
        first_diff_path: String,
    },
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReplayViewport {
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReplayHeader {
    pub schema: String,
    pub viewport: ReplayViewport,
    pub scale: f32,
    pub app: String,
    pub measurer: String,
    #[serde(default)]
    pub redacted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub meta: bool,
}

impl From<Modifiers> for ReplayModifiers {
    fn from(m: Modifiers) -> Self {
        Self {
            shift: m.shift,
            control: m.control,
            alt: m.alt,
            meta: m.meta,
        }
    }
}

impl From<ReplayModifiers> for Modifiers {
    fn from(m: ReplayModifiers) -> Self {
        Self {
            shift: m.shift,
            control: m.control,
            alt: m.alt,
            meta: m.meta,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value")]
pub enum ReplayKey {
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
    Space,
    Insert,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Character(String),
}

impl ReplayKey {
    fn from_key(key: &Key) -> Self {
        match key {
            Key::Enter => Self::Enter,
            Key::Escape => Self::Escape,
            Key::Tab => Self::Tab,
            Key::Backspace => Self::Backspace,
            Key::Delete => Self::Delete,
            Key::ArrowUp => Self::ArrowUp,
            Key::ArrowDown => Self::ArrowDown,
            Key::ArrowLeft => Self::ArrowLeft,
            Key::ArrowRight => Self::ArrowRight,
            Key::Home => Self::Home,
            Key::End => Self::End,
            Key::PageUp => Self::PageUp,
            Key::PageDown => Self::PageDown,
            Key::Space => Self::Space,
            Key::Insert => Self::Insert,
            Key::F1 => Self::F1,
            Key::F2 => Self::F2,
            Key::F3 => Self::F3,
            Key::F4 => Self::F4,
            Key::F5 => Self::F5,
            Key::F6 => Self::F6,
            Key::F7 => Self::F7,
            Key::F8 => Self::F8,
            Key::F9 => Self::F9,
            Key::F10 => Self::F10,
            Key::F11 => Self::F11,
            Key::F12 => Self::F12,
            Key::Character(c) => Self::Character(c.clone()),
        }
    }

    fn into_key(self) -> Key {
        match self {
            Self::Enter => Key::Enter,
            Self::Escape => Key::Escape,
            Self::Tab => Key::Tab,
            Self::Backspace => Key::Backspace,
            Self::Delete => Key::Delete,
            Self::ArrowUp => Key::ArrowUp,
            Self::ArrowDown => Key::ArrowDown,
            Self::ArrowLeft => Key::ArrowLeft,
            Self::ArrowRight => Key::ArrowRight,
            Self::Home => Key::Home,
            Self::End => Key::End,
            Self::PageUp => Key::PageUp,
            Self::PageDown => Key::PageDown,
            Self::Space => Key::Space,
            Self::Insert => Key::Insert,
            Self::F1 => Key::F1,
            Self::F2 => Key::F2,
            Self::F3 => Key::F3,
            Self::F4 => Key::F4,
            Self::F5 => Key::F5,
            Self::F6 => Key::F6,
            Self::F7 => Key::F7,
            Self::F8 => Key::F8,
            Self::F9 => Key::F9,
            Self::F10 => Key::F10,
            Self::F11 => Key::F11,
            Self::F12 => Key::F12,
            Self::Character(c) => Key::Character(c),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayKeyPress {
    pub key: ReplayKey,
    pub modifiers: ReplayModifiers,
    pub repeat: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReplayStep {
    Event {
        event: InputEvent,
    },
    Key {
        press: ReplayKeyPress,
    },
    Activate {
        id: String,
    },
    ReducedMotion {
        on: bool,
    },
    Frame {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct ReplayStepLine {
    t_ms: f64,
    step: ReplayStep,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ReplayEndLine {
    #[serde(rename = "type")]
    kind: String,
    hash: String,
    complete: bool,
    dom: String,
}

/// FNV-1a 64-bit hash formatted as 16 lowercase hex chars.
fn fnv1a_64_hex(bytes: &[u8]) -> String {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(PRIME);
    }
    format!("{hash:016x}")
}

fn redact_input_event(event: InputEvent) -> InputEvent {
    match event {
        InputEvent::Text { .. } => InputEvent::Text {
            text: REDACTED_TEXT.to_owned(),
        },
        InputEvent::InputValue { anchor, cursor, .. } => InputEvent::InputValue {
            value: REDACTED_TEXT.to_owned(),
            anchor: anchor.min(REDACTED_TEXT.len()),
            cursor: cursor.min(REDACTED_TEXT.len()),
        },
        other => other,
    }
}

/// Records deterministic inputs and time steps from a [`Runtime`].
#[derive(Clone, Debug)]
pub struct ReplayRecorder {
    header: ReplayHeader,
    now_ms: f64,
    steps: Vec<ReplayStepLine>,
    complete: bool,
}

impl ReplayRecorder {
    pub fn new(app: impl Into<String>, viewport: (f32, f32), scale: f32) -> Self {
        Self {
            header: ReplayHeader {
                schema: REPLAY_SCHEMA.to_owned(),
                viewport: ReplayViewport {
                    width: viewport.0,
                    height: viewport.1,
                },
                scale,
                app: app.into(),
                measurer: MEASURER_FIXED_V1.to_owned(),
                redacted: false,
            },
            now_ms: 0.0,
            steps: Vec::new(),
            complete: true,
        }
    }

    pub fn with_redact(mut self, redact: bool) -> Self {
        self.header.redacted = redact;
        self
    }

    pub fn is_complete(&self) -> bool {
        self.complete
    }

    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    pub(crate) fn set_time(&mut self, now_ms: f64) {
        self.now_ms = now_ms;
    }

    /// `private` is true while a password field has the focus.
    pub(crate) fn record_event(&mut self, event: &Event, private: bool) {
        // A composition has no redacted form, so leave it out of the replay.
        if private && matches!(event, Event::Ime(_) | Event::ImeFor { .. }) {
            self.complete = false;
            return;
        }
        let mut proto = devtools_input::from_app_event(event);
        if self.header.redacted || private {
            proto = redact_input_event(proto);
        }
        self.steps.push(ReplayStepLine {
            t_ms: self.now_ms,
            step: ReplayStep::Event { event: proto },
        });
    }

    pub(crate) fn record_key(&mut self, press: &KeyPress, private: bool) {
        let mut key = ReplayKey::from_key(&press.key);
        if self.header.redacted || private {
            if let ReplayKey::Character(_) = key {
                key = ReplayKey::Character("*".to_owned());
            }
        }
        self.steps.push(ReplayStepLine {
            t_ms: self.now_ms,
            step: ReplayStep::Key {
                press: ReplayKeyPress {
                    key,
                    modifiers: press.modifiers.into(),
                    repeat: press.repeat,
                },
            },
        });
    }

    pub(crate) fn record_activate(&mut self, id: &str) {
        self.steps.push(ReplayStepLine {
            t_ms: self.now_ms,
            step: ReplayStep::Activate { id: id.to_owned() },
        });
    }

    pub(crate) fn record_reduced_motion(&mut self, on: bool) {
        self.steps.push(ReplayStepLine {
            t_ms: self.now_ms,
            step: ReplayStep::ReducedMotion { on },
        });
    }

    pub(crate) fn record_frame(&mut self, width: f32, height: f32) {
        let (w, h) = if width == self.header.viewport.width && height == self.header.viewport.height
        {
            (None, None)
        } else {
            (Some(width), Some(height))
        };
        self.steps.push(ReplayStepLine {
            t_ms: self.now_ms,
            step: ReplayStep::Frame {
                width: w,
                height: h,
            },
        });
    }

    pub(crate) fn mark_incomplete(&mut self) {
        self.complete = false;
    }

    /// Finalize the recording against `runtime`'s current `export_dom()` snapshot.
    ///
    /// When `redacted` is enabled, `dom` is omitted (`REDACTED_TEXT`) so typed text
    /// inside text fields cannot leak through the final snapshot.
    pub fn finish<A: Application>(&self, runtime: &Runtime<A>) -> Result<String, ReplayError> {
        let dom = if self.header.redacted {
            REDACTED_TEXT.to_owned()
        } else {
            runtime.export_dom()?
        };
        let mut prefix = String::new();
        prefix.push_str(&serde_json::to_string(&self.header)?);
        prefix.push('\n');
        for step in &self.steps {
            prefix.push_str(&serde_json::to_string(step)?);
            prefix.push('\n');
        }
        let hash = fnv1a_64_hex(prefix.as_bytes());
        let end = ReplayEndLine {
            kind: "end".to_owned(),
            hash,
            complete: self.complete,
            dom,
        };
        prefix.push_str(&serde_json::to_string(&end)?);
        prefix.push('\n');
        Ok(prefix)
    }

    /// Write the finalized recording to `path` using `create_new(true)` and mode `0600` on unix.
    pub fn save_to_file<A: Application>(
        &self,
        runtime: &Runtime<A>,
        path: &Path,
    ) -> Result<(), ReplayError> {
        let jsonl = self.finish(runtime)?;
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(path)?;
        file.write_all(jsonl.as_bytes())?;
        file.flush()?;
        Ok(())
    }
}

impl<A: Application> Runtime<A> {
    pub fn attach_replay(&mut self, recorder: ReplayRecorder) {
        self.replay = Some(recorder);
    }

    pub fn detach_replay(&mut self) -> Option<ReplayRecorder> {
        self.replay.take()
    }

    pub fn replay(&self) -> Option<&ReplayRecorder> {
        self.replay.as_ref()
    }

    pub fn replay_mut(&mut self) -> Option<&mut ReplayRecorder> {
        self.replay.as_mut()
    }
}

/// Replay a `surface.replay.v1` JSONL recording against a fresh `app` and `measurer`.
pub fn run<A: Application>(
    app: A,
    replay_jsonl: &str,
    measurer: &mut impl TextMeasurer,
) -> Result<DomExport, ReplayError> {
    run_with_options(app, replay_jsonl, measurer, ReplayOptions::default())
}

/// Replay a `surface.replay.v1` JSONL recording with explicit options.
pub fn run_with_options<A: Application>(
    app: A,
    replay_jsonl: &str,
    measurer: &mut impl TextMeasurer,
    options: ReplayOptions,
) -> Result<DomExport, ReplayError> {
    let lines: Vec<&str> = replay_jsonl.lines().filter(|l| !l.is_empty()).collect();
    if lines.len() < 2 {
        return Err(ReplayError::Parse {
            line: 1,
            message: "replay must contain at least header and end lines".into(),
        });
    }

    let header: ReplayHeader = serde_json::from_str(lines[0]).map_err(|e| ReplayError::Parse {
        line: 1,
        message: e.to_string(),
    })?;
    if header.schema != REPLAY_SCHEMA {
        return Err(ReplayError::Schema(header.schema));
    }
    if header.redacted {
        return Err(ReplayError::Redacted);
    }

    let end_line_idx = lines.len() - 1;
    let end: ReplayEndLine =
        serde_json::from_str(lines[end_line_idx]).map_err(|e| ReplayError::Parse {
            line: end_line_idx + 1,
            message: e.to_string(),
        })?;
    if end.kind != "end" {
        return Err(ReplayError::Parse {
            line: end_line_idx + 1,
            message: format!("expected end line, got type '{}'", end.kind),
        });
    }

    // Verify FNV-1a 64 hash over header + all step lines (newline-terminated).
    let mut prefix = String::new();
    for line in &lines[..end_line_idx] {
        prefix.push_str(line);
        prefix.push('\n');
    }
    let computed_hash = fnv1a_64_hex(prefix.as_bytes());
    if computed_hash != end.hash {
        return Err(ReplayError::Edited {
            expected: end.hash,
            actual: computed_hash,
        });
    }

    if !end.complete && !options.allow_incomplete {
        return Err(ReplayError::Incomplete);
    }

    let mut runtime = Runtime::new(app)?;
    let step_count = end_line_idx - 1;
    for (idx, line) in lines[1..end_line_idx].iter().enumerate() {
        let step_num = idx + 1;
        let record: ReplayStepLine =
            serde_json::from_str(line).map_err(|e| ReplayError::Parse {
                line: step_num + 1,
                message: e.to_string(),
            })?;
        runtime.set_time(record.t_ms);
        match record.step {
            ReplayStep::Event { event } => {
                let app_event = devtools_input::validate_and_convert(&event).map_err(|msg| {
                    ReplayError::InvalidStep {
                        step: step_num,
                        message: msg,
                    }
                })?;
                let _ = runtime.dispatch(app_event)?;
            }
            ReplayStep::Key { press } => {
                let kp = KeyPress::new(press.key.into_key(), press.modifiers.into())
                    .with_repeat(press.repeat);
                let _ = runtime.key(&kp)?;
            }
            ReplayStep::Activate { id } => {
                let _ = runtime.activate(&id)?;
            }
            ReplayStep::ReducedMotion { on } => {
                runtime.set_reduced_motion(on);
            }
            ReplayStep::Frame { width, height } => {
                let w = width.unwrap_or(header.viewport.width);
                let h = height.unwrap_or(header.viewport.height);
                runtime.flush()?;
                let _ = runtime.render_extended(w, h, measurer)?;
            }
        }
    }

    let actual_dom = runtime.export_dom()?;
    if actual_dom != end.dom {
        let expected_hash = fnv1a_64_hex(end.dom.as_bytes());
        let actual_hash = fnv1a_64_hex(actual_dom.as_bytes());
        let first_diff_path = first_json_diff_path(&end.dom, &actual_dom);
        return Err(ReplayError::Diverged {
            step: step_count,
            expected_hash,
            actual_hash,
            first_diff_path,
        });
    }

    Ok(runtime.snapshot())
}

fn first_json_diff_path(expected_json: &str, actual_json: &str) -> String {
    let Ok(exp) = serde_json::from_str::<Value>(expected_json) else {
        return "$".to_owned();
    };
    let Ok(act) = serde_json::from_str::<Value>(actual_json) else {
        return "$".to_owned();
    };
    find_diff(&exp, &act, "$").unwrap_or_else(|| "$".to_owned())
}

fn find_diff(a: &Value, b: &Value, path: &str) -> Option<String> {
    if a == b {
        return None;
    }
    match (a, b) {
        (Value::Object(ma), Value::Object(mb)) => {
            for (k, va) in ma {
                let next = format!("{path}.{k}");
                match mb.get(k) {
                    Some(vb) => {
                        if let Some(d) = find_diff(va, vb, &next) {
                            return Some(d);
                        }
                    }
                    None => return Some(next),
                }
            }
            for k in mb.keys() {
                if !ma.contains_key(k) {
                    return Some(format!("{path}.{k}"));
                }
            }
            Some(path.to_owned())
        }
        (Value::Array(aa), Value::Array(ab)) => {
            for (i, (va, vb)) in aa.iter().zip(ab.iter()).enumerate() {
                let next = format!("{path}[{i}]");
                if let Some(d) = find_diff(va, vb, &next) {
                    return Some(d);
                }
            }
            if aa.len() != ab.len() {
                return Some(format!("{path}[{}]", aa.len().min(ab.len())));
            }
            Some(path.to_owned())
        }
        _ => Some(path.to_owned()),
    }
}
