//! In-process semantic headless driver for Surface applications (issue #159, O14, carrying #68).
//!
//! Drives a [`surface_app::Runtime`] in-process with deterministic fixed text metrics
//! (`surface::testing::FixedMetrics`), a virtual clock for instant transition/animation
//! stepping, real-time deadline waits (`wait_realtime`) that poll [`Runtime::wake`],
//! typed semantic actions, and non-overwriting evidence bundles.
//!
//! No `winit` or `surface-platform` dependency is required. Optional offscreen GPU
//! screenshots are gated behind the `gpu` feature.

use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use surface::testing::FixedMetrics;
use surface::{Node, Rect, Role};
use surface_app::devtools_wait::{NodeWaitState, WaitCondition};
use surface_app::trace::Recorder;
use surface_app::{
    AppError, Application, DomExport, Event, KeyOutcome, KeyPress, KeyStroke, Runtime,
};

const FRAME_STEP_MS: f64 = 16.0;

/// Errors returned by [`Driver`] operations.
#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    #[error("application runtime error: {0}")]
    App(#[from] AppError),
    #[error("no node matched selector: {0}")]
    SelectorNotFound(String),
    #[error("selector matched {count} nodes (expected 1): {ids:?}")]
    AmbiguousSelector { count: usize, ids: Vec<String> },
    #[error("node '{0}' has no computed layout bounds")]
    MissingLayout(String),
    #[error("wait timed out: {0}")]
    Timeout(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Serialize(#[from] serde_json::Error),
    #[cfg(feature = "gpu")]
    #[error("GPU screenshot error: {0}")]
    Gpu(String),
}

/// Optional semantic state predicate on a [`Selector`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectorState {
    Enabled,
    Disabled,
    Focused,
    Checked,
    Selected,
}

/// Semantic node selector combining optional id, role, accessible name, and state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selector {
    pub id: Option<String>,
    pub role: Option<Role>,
    pub name: Option<String>,
    pub state: Option<SelectorState>,
}

impl Selector {
    pub fn by_id(id: impl Into<String>) -> Self {
        Self {
            id: Some(id.into()),
            ..Self::default()
        }
    }

    pub fn by_role(role: Role) -> Self {
        Self {
            role: Some(role),
            ..Self::default()
        }
    }

    pub fn by_name(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Self::default()
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn with_state(mut self, state: SelectorState) -> Self {
        self.state = Some(state);
        self
    }

    fn matches(&self, node: &Node, focused: Option<&str>) -> bool {
        if let Some(ref want_id) = self.id {
            if node.stable_id() != Some(want_id.as_str()) {
                return false;
            }
        }
        if let Some(want_role) = self.role {
            if node.role() != want_role {
                return false;
            }
        }
        if let Some(ref want_name) = self.name {
            if node.name() != want_name.as_str() {
                return false;
            }
        }
        if let Some(want_state) = self.state {
            let ok = match want_state {
                SelectorState::Enabled => !node.is_disabled(),
                SelectorState::Disabled => node.is_disabled(),
                SelectorState::Focused => node.stable_id().is_some() && node.stable_id() == focused,
                SelectorState::Checked => node.is_checked() == Some(true),
                SelectorState::Selected => node.is_selected() == Some(true),
            };
            if !ok {
                return false;
            }
        }
        true
    }
}

/// One resolved node returned by [`Driver::query`] or [`Driver::query_all`].
#[derive(Clone, Debug, PartialEq)]
pub struct NodeMatch {
    pub id: String,
    pub role: Role,
    pub name: String,
    pub bounds: Rect,
}

/// File paths written by [`Driver::write_evidence`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidencePaths {
    pub snapshot: PathBuf,
    pub trace: PathBuf,
    pub reason: PathBuf,
}

/// In-process headless driver over [`surface_app::Runtime`].
pub struct Driver<A: Application> {
    runtime: Runtime<A>,
    viewport: (f32, f32),
    measurer: FixedMetrics,
    clock: Rc<Cell<f64>>,
    clipboard: String,
}

impl<A: Application> Driver<A> {
    /// Construct a new headless driver at the given logical viewport `(width, height)`.
    ///
    /// Attaches a trace recorder wired to the driver's virtual clock and renders the
    /// initial frame so layout bounds are immediately queryable.
    pub fn new(app: A, viewport: (f32, f32)) -> Result<Self, DriverError> {
        let mut runtime = Runtime::new(app)?;
        let clock = Rc::new(Cell::new(0.0));
        let clock_read = Rc::clone(&clock);
        runtime.attach_trace(Recorder::new(Box::new(move || clock_read.get())));
        runtime.set_time(0.0);
        let mut driver = Self {
            runtime,
            viewport,
            measurer: FixedMetrics,
            clock,
            clipboard: String::new(),
        };
        driver.render_frame()?;
        Ok(driver)
    }

    pub fn app(&self) -> &A {
        self.runtime.app()
    }

    pub fn runtime(&self) -> &Runtime<A> {
        &self.runtime
    }

    pub fn runtime_mut(&mut self) -> &mut Runtime<A> {
        &mut self.runtime
    }

    /// Current virtual clock timestamp in milliseconds.
    pub fn now_ms(&self) -> f64 {
        self.clock.get()
    }

    /// Advance the virtual clock by `delta_ms` milliseconds and render a frame.
    pub fn advance_ms(&mut self, delta_ms: f64) -> Result<(), DriverError> {
        let next = self.clock.get() + delta_ms.max(0.0);
        self.clock.set(next);
        self.runtime.set_time(next);
        self.runtime.wake()?;
        self.render_frame()
    }

    /// Render one headless frame using deterministic `FixedMetrics`.
    pub fn render_frame(&mut self) -> Result<(), DriverError> {
        let (w, h) = self.viewport;
        let _ = self.runtime.render_extended(w, h, &mut self.measurer)?;
        Ok(())
    }

    /// Capture the current semantic snapshot (`DomExport`).
    pub fn snapshot(&self) -> DomExport {
        self.runtime.snapshot()
    }

    /// Export all recorded trace events as JSONL.
    pub fn trace_jsonl(&self) -> String {
        self.runtime
            .trace()
            .map(Recorder::export_jsonl)
            .unwrap_or_default()
    }

    /// Return every node matching `selector` along with its computed layout bounds.
    pub fn query_all(&self, selector: &Selector) -> Vec<NodeMatch> {
        let dom = self.runtime.dom();
        let computed = self.runtime.computed();
        let focused = self.runtime.focused();
        let mut out = Vec::new();
        for (node_id, node) in dom.iter() {
            if !selector.matches(node, focused) {
                continue;
            }
            let Some(bounds) = computed
                .and_then(|c| c.nodes.iter().find(|n| n.id == node_id))
                .map(|c| c.bounds)
            else {
                continue;
            };
            let id = node
                .stable_id()
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{node_id:?}"));
            out.push(NodeMatch {
                id,
                role: node.role(),
                name: node.name().to_owned(),
                bounds,
            });
        }
        out
    }

    /// Resolve exactly one node matching `selector`, failing on 0 or >1 matches.
    pub fn query(&self, selector: &Selector) -> Result<NodeMatch, DriverError> {
        let mut matches = self.query_all(selector);
        match matches.len() {
            0 => Err(DriverError::SelectorNotFound(format!("{selector:?}"))),
            1 => Ok(matches.remove(0)),
            count => Err(DriverError::AmbiguousSelector {
                count,
                ids: matches.into_iter().map(|m| m.id).collect(),
            }),
        }
    }

    /// Click the center of the node matched by `selector`.
    pub fn click(&mut self, selector: &Selector) -> Result<(), DriverError> {
        let target = self.query(selector)?;
        let x = target.bounds.x + target.bounds.width * 0.5;
        let y = target.bounds.y + target.bounds.height * 0.5;
        self.runtime.dispatch(Event::PointerMove { x, y })?;
        self.runtime.dispatch(Event::PointerDown { x, y })?;
        self.runtime.dispatch(Event::PointerUp { x, y })?;
        self.render_frame()
    }

    /// Click the node matched by `selector` to focus it, then type `text`.
    pub fn type_text(&mut self, selector: &Selector, text: &str) -> Result<(), DriverError> {
        self.click(selector)?;
        self.runtime.dispatch(Event::Text(text.to_owned()))?;
        self.render_frame()
    }

    /// Route a key press through [`Runtime::key_stroke`] in the exact native host order.
    pub fn press_key(&mut self, press: KeyPress) -> Result<KeyOutcome, DriverError> {
        let key = press.key.clone();
        let stroke = KeyStroke::from(press);
        let outcome = self.runtime.key_stroke(&stroke, || None)?;
        match &outcome {
            KeyOutcome::Dispatch(event) => {
                self.runtime.dispatch(event.clone())?;
            }
            KeyOutcome::Copy => {
                if let Some(sel) = self.runtime.selected_text() {
                    if !sel.is_empty() {
                        self.clipboard = sel;
                    }
                }
            }
            KeyOutcome::Cut => {
                if let Some(sel) = self.runtime.selected_text() {
                    if !sel.is_empty() {
                        self.clipboard = sel;
                        let _ = self.runtime.cut_selection()?;
                    }
                }
            }
            KeyOutcome::Paste => {
                if !self.clipboard.is_empty() {
                    self.runtime.dispatch(Event::Text(self.clipboard.clone()))?;
                }
            }
            KeyOutcome::Composing | KeyOutcome::Consumed | KeyOutcome::Unused => {}
        }
        self.runtime.try_release_key(&key)?;
        self.render_frame()?;
        Ok(outcome)
    }

    /// Drag pointer from `from` to `to` across `steps` interpolated moves.
    pub fn drag(
        &mut self,
        from: (f32, f32),
        to: (f32, f32),
        steps: usize,
    ) -> Result<(), DriverError> {
        let steps = steps.max(1);
        self.runtime.dispatch(Event::PointerMove {
            x: from.0,
            y: from.1,
        })?;
        self.runtime.dispatch(Event::PointerDown {
            x: from.0,
            y: from.1,
        })?;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let x = from.0 + (to.0 - from.0) * t;
            let y = from.1 + (to.1 - from.1) * t;
            self.runtime.dispatch(Event::PointerMove { x, y })?;
        }
        self.runtime
            .dispatch(Event::PointerUp { x: to.0, y: to.1 })?;
        self.render_frame()
    }

    /// Scroll at logical point `at` by `(delta_x, delta_y)`.
    pub fn scroll(&mut self, at: (f32, f32), delta: (f32, f32)) -> Result<(), DriverError> {
        self.runtime
            .dispatch(Event::PointerMove { x: at.0, y: at.1 })?;
        self.runtime.dispatch(Event::Scroll {
            x: at.0,
            y: at.1,
            delta_x: delta.0,
            delta_y: delta.1,
        })?;
        self.render_frame()
    }

    /// Step the virtual clock until `condition` holds or `timeout_ms` virtual ms elapse.
    pub fn wait_condition(
        &mut self,
        condition: &WaitCondition,
        timeout_ms: f64,
    ) -> Result<(), DriverError> {
        let start = self.clock.get();
        let deadline = start + timeout_ms.max(0.0);
        loop {
            self.runtime.wake()?;
            self.render_frame()?;
            match self.runtime.wait_status(condition, false) {
                Ok(()) => return Ok(()),
                Err(reason) => {
                    let now = self.clock.get();
                    if now >= deadline {
                        return Err(DriverError::Timeout(reason.to_string()));
                    }
                    let next = (now + FRAME_STEP_MS).min(deadline);
                    self.clock.set(next);
                    self.runtime.set_time(next);
                }
            }
        }
    }

    /// Step the virtual clock until the runtime is idle (no pending animations/frames/queue).
    pub fn wait_idle(&mut self, timeout_ms: f64) -> Result<(), DriverError> {
        self.wait_condition(&WaitCondition::Idle, timeout_ms)
    }

    /// Step the virtual clock until node `id` satisfies `state`.
    pub fn wait_for(
        &mut self,
        id: &str,
        state: NodeWaitState,
        timeout_ms: f64,
    ) -> Result<(), DriverError> {
        self.wait_condition(
            &WaitCondition::Node {
                id: id.to_owned(),
                state,
            },
            timeout_ms,
        )
    }

    /// Step the virtual clock until a text predicate holds.
    pub fn wait_text(
        &mut self,
        id: Option<&str>,
        equals: Option<&str>,
        contains: Option<&str>,
        timeout_ms: f64,
    ) -> Result<(), DriverError> {
        self.wait_condition(
            &WaitCondition::Text {
                id: id.map(str::to_owned),
                equals: equals.map(str::to_owned),
                contains: contains.map(str::to_owned),
            },
            timeout_ms,
        )
    }

    /// Wait in real wall-clock time for background work posted via [`Runtime::queue`],
    /// polling [`Runtime::wake`] and re-rendering until `condition` holds or `timeout` elapses.
    pub fn wait_realtime(
        &mut self,
        condition: &WaitCondition,
        timeout: Duration,
    ) -> Result<(), DriverError> {
        let deadline = Instant::now() + timeout;
        loop {
            self.runtime.wake()?;
            self.render_frame()?;
            match self.runtime.wait_status(condition, false) {
                Ok(()) => return Ok(()),
                Err(reason) => {
                    if Instant::now() >= deadline {
                        return Err(DriverError::Timeout(reason.to_string()));
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    }

    /// Write an immutable failure evidence bundle (`<label>.snapshot.json`, `<label>.trace.jsonl`,
    /// `<label>.reason.txt`) under `dir`. Never overwrites an existing file (`create_new(true)`).
    pub fn write_evidence(
        &self,
        dir: &Path,
        label: &str,
        reason: &str,
    ) -> Result<EvidencePaths, DriverError> {
        fs::create_dir_all(dir)?;
        let snapshot_path = dir.join(format!("{label}.snapshot.json"));
        let trace_path = dir.join(format!("{label}.trace.jsonl"));
        let reason_path = dir.join(format!("{label}.reason.txt"));

        let snapshot_json = serde_json::to_string_pretty(&self.snapshot())?;
        let trace_jsonl = self.trace_jsonl();

        write_new_file(&snapshot_path, snapshot_json.as_bytes())?;
        write_new_file(&trace_path, trace_jsonl.as_bytes())?;
        write_new_file(&reason_path, reason.as_bytes())?;

        Ok(EvidencePaths {
            snapshot: snapshot_path,
            trace: trace_path,
            reason: reason_path,
        })
    }

    /// Render the current frame offscreen with `surface-wgpu` and save an RGBA8 PNG.
    ///
    /// Requires the `gpu` feature and a real GPU adapter. Never overwrites an existing file.
    #[cfg(feature = "gpu")]
    pub fn capture_png(&mut self, path: &Path) -> Result<(), DriverError> {
        let (w_f, h_f) = self.viewport;
        let width = w_f.round().max(1.0) as u32;
        let height = h_f.round().max(1.0) as u32;

        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(surface_wgpu::Renderer::request(&instance, None))
            .map_err(|e| DriverError::Gpu(e.to_string()))?;
        let mut renderer = pollster::block_on(surface_wgpu::Renderer::new(
            &adapter,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        ))
        .map_err(|e| DriverError::Gpu(e.to_string()))?;

        let list = self.runtime.render_extended(w_f, h_f, &mut renderer.text)?;
        let capture = renderer
            .capture_extended(&list, width, height, 1.0)
            .map_err(|e| DriverError::Gpu(e.to_string()))?;

        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let file = OpenOptions::new().write(true).create_new(true).open(path)?;
        let mut encoder = png::Encoder::new(file, capture.width, capture.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| DriverError::Gpu(e.to_string()))?;
        writer
            .write_image_data(&capture.rgba)
            .map_err(|e| DriverError::Gpu(e.to_string()))?;
        Ok(())
    }
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.flush()
}
