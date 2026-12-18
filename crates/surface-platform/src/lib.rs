//! Thin desktop/browser window host. The application never sees platform events.
mod appearance;
mod clipboard;
mod close;
#[cfg(not(target_arch = "wasm32"))]
mod cursor;
#[cfg(feature = "devtools")]
mod devtools;
#[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
mod headless;
mod host_config;
mod host_preferences;
#[cfg(any(target_arch = "wasm32", test))]
mod host_style;
#[cfg(not(target_arch = "wasm32"))]
mod ime_session;
mod key_order;
mod key_route;
mod keyboard;
#[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
mod macos_accessibility;
#[cfg(target_os = "macos")]
mod macos_file_open;
#[cfg(target_os = "macos")]
mod macos_key_layout;
#[cfg(target_os = "macos")]
mod macos_layer;
#[cfg(target_os = "macos")]
mod macos_menu;
mod motion;
// The web host uses only its click count.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
mod pointer_route;
#[cfg(any(target_arch = "wasm32", test))]
mod press_guard;
#[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
mod screenshot;
mod touch_route;
#[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
mod trace_file;
mod wake;
#[cfg(target_arch = "wasm32")]
mod web_accessibility;
#[cfg(any(target_arch = "wasm32", test))]
mod web_contrast;
#[cfg(target_arch = "wasm32")]
mod web_dom;
#[cfg(target_arch = "wasm32")]
mod web_host;
#[cfg(target_arch = "wasm32")]
mod web_input;
#[cfg(any(target_arch = "wasm32", test))]
mod web_pointer_capture;
pub use clipboard::{Clipboard, ClipboardError};
#[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
pub use headless::{run_headless_runtime, run_headless_runtime_with_fonts};
#[cfg(target_os = "macos")]
pub use host_config::{FileOpenRequest, NativeMenu, NativeMenuItem, TitlebarStyle};
pub use host_config::{HostConfig, RasterCacheLimits};
#[cfg(target_os = "macos")]
pub use macos_layer::NativeLayerSlot;
use std::{cell::RefCell, rc::Rc, sync::Arc};
use surface_app::{Application, Event, Key, Runtime, ScrollInput};
use surface_wgpu::Renderer;
pub use wake::WakeHandle;
#[cfg(target_arch = "wasm32")]
pub use web_host::MountedApp;
#[cfg(target_arch = "wasm32")]
use winit::event::MouseButton;
#[cfg(not(target_arch = "wasm32"))]
use winit::event::MouseScrollDelta;
#[cfg(not(target_arch = "wasm32"))]
use winit::event_loop::EventLoop;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow},
    window::{Window, WindowId},
};

fn drawable_size(window: &Window) -> (winit::dpi::PhysicalSize<u32>, f32) {
    let scale = window.scale_factor() as f32;
    #[cfg(not(target_arch = "wasm32"))]
    {
        (window.inner_size(), scale)
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::WindowExtWebSys;
        let canvas = window.canvas().expect("web window owns a canvas");
        // Use the CSS box as the logical viewport. Browser device-pixel
        // ResizeObserver reports can differ under emulation and page scaling.
        let size = winit::dpi::PhysicalSize::new(
            (canvas.client_width() as f32 * scale).round() as u32,
            (canvas.client_height() as f32 * scale).round() as u32,
        );
        if canvas.width() != size.width {
            canvas.set_width(size.width);
        }
        if canvas.height() != size.height {
            canvas.set_height(size.height);
        }
        (size, scale)
    }
}

/// Test seam for the native close smoke. Not part of the supported API.
/// 0 = no window was released, 1 = the window and gpu were gone before the app
/// state dropped, 2 = the window was still alive. Read it from the app's `Drop`.
#[doc(hidden)]
pub static WINDOW_RELEASED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[derive(Clone, Debug)]
pub struct Options {
    pub width: u32,
    pub height: u32,
    pub close_after_frames: Option<u32>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            width: 960,
            height: 800,
            close_after_frames: None,
        }
    }
}
#[derive(Debug, thiserror::Error)]
#[error("Surface host: {0}")]
pub struct HostError(String);
impl HostError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}
/// Sends events to the host. On the web one event loop serves all apps of the
/// module, so its proxy also names the app.
#[cfg(not(target_arch = "wasm32"))]
type HostProxy = winit::event_loop::EventLoopProxy<UserEvent>;
#[cfg(target_arch = "wasm32")]
type HostProxy = web_host::AppProxy;

struct Gpu {
    surface: wgpu::Surface<'static>,
    renderer: Renderer,
    config: wgpu::SurfaceConfiguration,
    clear: wgpu::Color,
    #[cfg(target_os = "macos")]
    composition: Option<macos_layer::Composition>,
}

#[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
struct PresentedFrame {
    list: surface::ExtendedDisplayList,
    size: (u32, u32),
    scale: f32,
}
impl Gpu {
    async fn new(
        window: Arc<Window>,
        cache: RasterCacheLimits,
        fonts: host_config::AppFonts,
        #[cfg(target_os = "macos")] slot: Option<NativeLayerSlot>,
    ) -> Result<Self, HostError> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        #[cfg(target_os = "macos")]
        let composition = slot
            .map(|slot| macos_layer::Composition::new(&window, slot))
            .transpose()?;
        #[cfg(target_os = "macos")]
        let native_layer = composition.is_some();
        #[cfg(not(target_os = "macos"))]
        let native_layer = false;
        let window_surface = || {
            instance
                .create_surface(window.clone())
                .map_err(|e| HostError(e.to_string()))
        };
        #[cfg(target_os = "macos")]
        let surface = match &composition {
            Some(composition) => composition.surface(&instance)?,
            None => window_surface()?,
        };
        #[cfg(not(target_os = "macos"))]
        let surface = window_surface()?;
        let adapter = Renderer::request(&instance, Some(&surface))
            .await
            .map_err(|e| HostError(e.to_string()))?;
        let (size, _) = drawable_size(&window);
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| HostError("no surface configuration".to_owned()))?;
        // Prefer a non-sRGB target: Material color bytes then map directly to pixels.
        let capabilities = surface.get_capabilities(&adapter);
        if let Some(format) = capabilities.formats.iter().find(|f| !f.is_srgb()) {
            config.format = *format;
        }
        let clear = if native_layer {
            // wgpu 24's Metal backend uses this mode to make CAMetalLayer
            // non-opaque. Core Animation blends the premultiplied render target.
            let mode = wgpu::CompositeAlphaMode::PostMultiplied;
            if !capabilities.alpha_modes.contains(&mode) {
                return Err(HostError::new(
                    "the native layer needs a transparent Metal surface",
                ));
            }
            config.alpha_mode = mode;
            wgpu::Color::TRANSPARENT
        } else {
            wgpu::Color::BLACK
        };
        let mut renderer = Renderer::new_with_raster_cache_limits(&adapter, config.format, cache)
            .await
            .map_err(|e| HostError(e.to_string()))?;
        fonts.install(&mut renderer.text);
        surface.configure(&renderer.device, &config);
        Ok(Self {
            surface,
            renderer,
            config,
            clear,
            #[cfg(target_os = "macos")]
            composition,
        })
    }
    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.renderer.device, &self.config);
    }
}
#[cfg(target_arch = "wasm32")]
impl Drop for Gpu {
    fn drop(&mut self) {
        // An unmounted app must not wait for the browser's garbage collector.
        self.renderer.device.destroy();
    }
}
/// On wasm32 `HostProxy` is not `Send`: `UserEvent` carries
/// wasm-only payloads that are not `Send` (`Ready`). The proxy's own waker is
/// thread-safe, and wasm32 here has one thread (no atomics). Sound only
/// because this wrapper sends the payload-free `UserEvent::Wake`. Never send
/// a variant with a payload through it.
struct SendProxy(HostProxy);
impl SendProxy {
    // A method, so a closure captures the whole wrapper, not its field.
    fn send_wake(&self) -> Result<(), winit::event_loop::EventLoopClosed<UserEvent>> {
        self.0.send_event(UserEvent::Wake)
    }
}
#[cfg(target_arch = "wasm32")]
unsafe impl Send for SendProxy {}
#[cfg(target_arch = "wasm32")]
unsafe impl Sync for SendProxy {}
enum UserEvent {
    Wake,
    #[cfg(not(target_arch = "wasm32"))]
    ToggleFullscreen,
    #[cfg(target_os = "macos")]
    MacMenu(macos_menu::MenuAction),
    #[cfg(target_os = "macos")]
    MacFileOpen(FileOpenRequest),
    #[cfg(target_os = "macos")]
    MacDisplayOptionsChanged,
    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    AccessKit(accesskit_winit::Event),
    #[cfg(feature = "devtools")]
    Bridge {
        request: jet_bridge_protocol::Request,
        reply: devtools::Reply,
    },
    /// A devtools protocol request from the native loopback transport.
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    /// Boxed, so `UserEvent` stays small (`clippy::result_large_err`).
    Devtools {
        request: Box<surface_devtools_protocol::Request>,
        reply: devtools::DevtoolsReply,
    },
    #[cfg(target_arch = "wasm32")]
    Ready(Result<Box<Gpu>, HostError>),
    #[cfg(target_arch = "wasm32")]
    VerifyWebFocus,
    #[cfg(target_arch = "wasm32")]
    WebDisplayContrast,
    #[cfg(target_arch = "wasm32")]
    WebAccessibility(web_accessibility::Action),
    #[cfg(target_arch = "wasm32")]
    WebPointerCaptureLost,
    #[cfg(target_arch = "wasm32")]
    WebScroll(ScrollInput),
}
#[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::AccessKit(event)
    }
}
#[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
struct PendingWait {
    id: u64,
    condition: surface_app::devtools_wait::WaitCondition,
    started: std::time::Instant,
    deadline: std::time::Instant,
    start_frames: u32,
    reply: devtools::DevtoolsReply,
}

struct Host<A: Application> {
    runtime: Rc<RefCell<Runtime<A>>>,
    config: HostConfig<A::Message>,
    #[cfg(target_os = "macos")]
    native_menu: Option<macos_menu::Menu<A::Message>>,
    #[cfg(target_os = "macos")]
    file_open: Option<macos_file_open::MacFileOpen>,
    gpu: Option<Gpu>,
    window: Option<Arc<Window>>,
    last_title: String,
    #[cfg_attr(
        not(any(target_arch = "wasm32", feature = "devtools")),
        allow(dead_code)
    )]
    proxy: HostProxy,
    wake: WakeHandle,
    wake_delivery: wake::WakeDelivery,
    /// How long the shared page loop may sleep before this app's held wake
    /// is due. The page loop sleeps for the shortest one of its apps.
    #[cfg(target_arch = "wasm32")]
    wake_sleep: Option<std::time::Duration>,
    /// The last occlusion state the window reported.
    occluded: bool,
    /// Set once the loop began to exit; later close requests are ignored.
    closing: bool,
    /// Set when this app ends. The page's event loop then drops the host.
    #[cfg(target_arch = "wasm32")]
    finished: bool,
    /// An app in a page that other code owns. It does not take the focus,
    /// and the page's CSS sets the canvas size.
    #[cfg(target_arch = "wasm32")]
    embedded: bool,
    #[cfg(target_arch = "wasm32")]
    web_canvas: Option<web_dom::CanvasAttributes>,
    #[cfg(feature = "devtools")]
    bridge: Option<devtools::Bridge>,
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    devtools: Option<devtools::DevtoolsServer>,
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    trace: Option<trace_file::TraceFile>,
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    pending_waits: Vec<PendingWait>,
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    redraw_pending: bool,
    pointer: (f32, f32),
    touch: touch_route::TouchRoute,
    #[cfg(not(target_arch = "wasm32"))]
    cursor: surface_app::CursorStyle,
    mods: key_order::Mods,
    #[cfg(target_os = "macos")]
    left_alt: bool,
    route: pointer_route::PointerRoute,
    #[cfg(target_arch = "wasm32")]
    key_order: key_order::KeyOrder<winit::event::KeyEvent>,
    frames: u32,
    error: Option<HostError>,
    clock: motion::Clock,
    #[cfg(target_arch = "wasm32")]
    web_input: Option<web_input::WebInput<A>>,
    #[cfg(target_arch = "wasm32")]
    web_accessibility: Option<web_accessibility::WebAccessibility>,
    #[cfg(target_arch = "wasm32")]
    web_pointer_capture: Option<web_pointer_capture::WebPointerCapture>,
    #[cfg(target_arch = "wasm32")]
    reduced_motion: Option<motion::ReducedMotionWatch>,
    #[cfg(target_arch = "wasm32")]
    web_display_contrast: Option<web_contrast::DisplayContrastWatch>,
    #[cfg(target_arch = "wasm32")]
    web_pointer_kind: Option<host_preferences::PointerWatch>,
    #[cfg(target_os = "macos")]
    _mac_display_options: motion::MacDisplayOptionsWatch,
    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    accessibility_adapter: Option<accesskit_winit::Adapter>,
    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    accessibility_tree: macos_accessibility::Tree,
    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    accessibility_geometry: Option<(winit::dpi::PhysicalSize<u32>, f32)>,
    #[cfg(not(target_arch = "wasm32"))]
    clipboard: Option<arboard::Clipboard>,
    #[cfg(not(target_arch = "wasm32"))]
    ime: ime_session::ImeSession,
}
impl<A: Application> Host<A> {
    fn new(
        runtime: Rc<RefCell<Runtime<A>>>,
        config: HostConfig<A::Message>,
        proxy: HostProxy,
        wake: WakeHandle,
        #[cfg(target_os = "macos")] file_open: Option<macos_file_open::MacFileOpen>,
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))] trace: Option<
            trace_file::TraceFile,
        >,
        #[cfg(target_os = "macos")] mac_display_options: motion::MacDisplayOptionsWatch,
    ) -> Self {
        Self {
            runtime,
            config,
            #[cfg(target_os = "macos")]
            native_menu: None,
            #[cfg(target_os = "macos")]
            file_open,
            gpu: None,
            window: None,
            last_title: String::new(),
            proxy,
            wake,
            wake_delivery: wake::WakeDelivery::default(),
            #[cfg(target_arch = "wasm32")]
            wake_sleep: None,
            occluded: false,
            closing: false,
            #[cfg(target_arch = "wasm32")]
            finished: false,
            #[cfg(target_arch = "wasm32")]
            embedded: false,
            #[cfg(target_arch = "wasm32")]
            web_canvas: None,
            #[cfg(feature = "devtools")]
            bridge: None,
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            devtools: None,
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            trace,
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            pending_waits: Vec::new(),
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            redraw_pending: false,
            pointer: (0., 0.),
            touch: touch_route::TouchRoute::default(),
            #[cfg(not(target_arch = "wasm32"))]
            cursor: surface_app::CursorStyle::Default,
            mods: key_order::Mods::default(),
            #[cfg(target_os = "macos")]
            left_alt: false,
            route: pointer_route::PointerRoute::default(),
            #[cfg(target_arch = "wasm32")]
            key_order: key_order::KeyOrder::new(),
            frames: 0,
            error: None,
            clock: motion::Clock::new(),
            #[cfg(target_arch = "wasm32")]
            web_input: None,
            #[cfg(target_arch = "wasm32")]
            web_accessibility: None,
            #[cfg(target_arch = "wasm32")]
            web_pointer_capture: None,
            #[cfg(target_arch = "wasm32")]
            reduced_motion: None,
            #[cfg(target_arch = "wasm32")]
            web_display_contrast: None,
            #[cfg(target_arch = "wasm32")]
            web_pointer_kind: None,
            #[cfg(target_os = "macos")]
            _mac_display_options: mac_display_options,
            #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
            accessibility_adapter: None,
            #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
            accessibility_tree: macos_accessibility::Tree::default(),
            #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
            accessibility_geometry: None,
            #[cfg(not(target_arch = "wasm32"))]
            clipboard: None,
            #[cfg(not(target_arch = "wasm32"))]
            ime: ime_session::ImeSession::default(),
        }
    }
    /// End this app. On the web the event loop can serve other apps.
    fn exit(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        for wait in self.pending_waits.drain(..) {
            wait.reply.send(surface_devtools_protocol::Reply::error(
                wait.id,
                surface_devtools_protocol::ErrorCode::HostClosed,
                "the application window closed while waiting",
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        event_loop.exit();
        #[cfg(target_arch = "wasm32")]
        {
            let _ = event_loop;
            self.finished = true;
        }
    }
    /// Report the start once, unless the page has unmounted the app.
    #[cfg(target_arch = "wasm32")]
    fn report_start(&mut self, result: Result<(), HostError>) {
        if let Some(handler) = self.config.started.take() {
            if self.proxy.is_mounted() {
                handler(result);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn show_status(&self, text: &str) {
        let id = self.config.status_id.as_deref();
        if let Some(status) = id.and_then(web_dom::element_by_id) {
            status.set_text_content(Some(text));
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn refresh_web_display_contrast(&mut self) {
        if self.closing {
            return;
        }
        let Some(watch) = &mut self.web_display_contrast else {
            return;
        };
        let rebuilt = watch.refresh(&mut self.runtime.borrow_mut());
        if rebuilt {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    /// Handles the held web key press with the modifiers seen so far.
    #[cfg(target_arch = "wasm32")]
    fn deliver_held_key(
        &mut self,
        event_loop: &ActiveEventLoop,
        held: Option<(winit::event::KeyEvent, key_order::Mods)>,
    ) {
        if let Some((event, mods)) = held {
            self.mods = mods;
            self.key_input(event_loop, event);
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn flush_held_key(&mut self, event_loop: &ActiveEventLoop) {
        let held = self.key_order.flush();
        self.deliver_held_key(event_loop, held);
    }
    #[cfg(feature = "devtools")]
    fn install_bridge(&mut self, event_loop: &ActiveEventLoop) {
        let result =
            devtools::Bridge::install(self.proxy.clone(), self.runtime.borrow().app().title());
        match result {
            Ok(bridge) => self.bridge = bridge,
            Err(error) => self.fail(event_loop, error),
        }
    }
    /// Starts the devtools protocol transport when `SURFACE_DEVTOOLS_SESSION`
    /// is set. It has its own listener, token and session file.
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn install_devtools(&mut self, event_loop: &ActiveEventLoop) {
        if self.error.is_some() {
            return;
        }
        let result = devtools::DevtoolsServer::install(
            self.proxy.clone(),
            self.runtime.borrow().app().title(),
        );
        match result {
            Ok(server) => {
                let methods: &'static [&'static str] = if server.is_some()
                    && self
                        .gpu
                        .as_ref()
                        .is_some_and(|gpu| screenshot::supports_format(gpu.config.format))
                {
                    &[
                        surface_devtools_protocol::PAGE_SCREENSHOT,
                        "Wait.idle",
                        "Wait.node",
                        "Wait.text",
                        "Trace.subscribe",
                        "Trace.unsubscribe",
                    ]
                } else if server.is_some() {
                    &[
                        "Wait.idle",
                        "Wait.node",
                        "Wait.text",
                        "Trace.subscribe",
                        "Trace.unsubscribe",
                    ]
                } else {
                    &[]
                };
                self.runtime.borrow_mut().set_host_methods(methods);
                self.devtools = server;
            }
            Err(error) => self.fail(event_loop, error),
        }
    }
    /// Like `bridge_request`, on the devtools executor.
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn devtools_request(
        &mut self,
        event_loop: &ActiveEventLoop,
        request: surface_devtools_protocol::Request,
        reply: devtools::DevtoolsReply,
    ) {
        use surface_devtools_protocol::{ErrorCode, Reply, PAGE_SCREENSHOT};
        if request.method == PAGE_SCREENSHOT {
            reply.send(self.screenshot(event_loop, request));
            return;
        }
        if request.method.starts_with("Wait.") {
            self.devtools_wait(request, reply);
            return;
        }
        if request.method == "Trace.subscribe" {
            self.devtools_trace_subscribe(request, reply);
            return;
        }
        if request.method == "Trace.unsubscribe" {
            self.devtools_trace_unsubscribe(request, reply);
            return;
        }
        let is_trace_stop = request.method == "Trace.stop";
        if self.gpu.is_none() || self.window.is_none() {
            reply.send(Reply::error(
                request.id,
                ErrorCode::NotReady,
                "the application renderer is not ready",
            ));
            return;
        }
        // Read queries must use current geometry. Actions then present their new state.
        self.draw(event_loop);
        if self.error.is_some() {
            reply.send(Reply::error(
                request.id,
                ErrorCode::RenderFailed,
                "the application renderer failed",
            ));
            return;
        }
        let mutating = surface_devtools_protocol::is_mutating(&request.method);
        let id = request.id;
        let response = self.runtime.borrow_mut().execute_devtools_measured(
            request,
            &mut self.gpu.as_mut().expect("checked above").renderer.text,
        );
        if mutating {
            self.draw(event_loop);
            if self.error.is_some() {
                reply.send(Reply::error(
                    id,
                    ErrorCode::RenderFailed,
                    "the renderer failed after handling the action; application state may have changed",
                ));
                return;
            }
        }
        if is_trace_stop && response.ok {
            if let Some(server) = &self.devtools {
                let next_seq = response
                    .result
                    .as_ref()
                    .and_then(|r| r.get("next_seq"))
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                if let Ok(mut hub) = server.hub().lock() {
                    hub.notify_stopped(next_seq);
                }
            }
        } else {
            self.publish_trace_subscribers();
        }
        reply.send(response);
    }

    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn publish_trace_subscribers(&self) {
        let Some(server) = &self.devtools else {
            return;
        };
        let Ok(mut hub) = server.hub().lock() else {
            return;
        };
        if hub.is_empty() {
            return;
        }
        let runtime = self.runtime.borrow();
        if let Some(recorder) = runtime.trace() {
            hub.publish_from_recorder(recorder);
        }
    }

    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn devtools_trace_subscribe(
        &mut self,
        request: surface_devtools_protocol::Request,
        reply: devtools::DevtoolsReply,
    ) {
        use surface_devtools_protocol::{ErrorCode, Reply, VERSION};
        if request.v != VERSION {
            reply.send(Reply::error(
                request.id,
                ErrorCode::UnsupportedVersion,
                format!(
                    "protocol version {} is not supported; this is version {VERSION}",
                    request.v
                ),
            ));
            return;
        }
        let Some(server) = &self.devtools else {
            reply.send(Reply::error(
                request.id,
                ErrorCode::NotReady,
                "devtools server not ready",
            ));
            return;
        };
        let conn_id = request
            .params
            .get("_conn_id")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        let after_seq = request
            .params
            .get("after_seq")
            .and_then(serde_json::Value::as_u64);
        let kinds = request
            .params
            .get("kinds")
            .and_then(serde_json::Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect::<Vec<_>>()
            });
        let runtime = self.runtime.borrow();
        let Some(recorder) = runtime.trace() else {
            reply.send(Reply::error(
                request.id,
                ErrorCode::NotReady,
                "no trace is running",
            ));
            return;
        };
        let next_seq = recorder.next_seq();
        let start_cursor = match after_seq {
            Some(seq) => Some(seq),
            None => next_seq.checked_sub(1),
        };
        let Ok(mut hub) = server.hub().lock() else {
            reply.send(Reply::error(
                request.id,
                ErrorCode::ActionFailed,
                "subscriber lock poisoned",
            ));
            return;
        };
        let Some((tx, slow)) = hub.take_pending(conn_id) else {
            reply.send(Reply::error(
                request.id,
                ErrorCode::ActionFailed,
                "missing subscriber channel",
            ));
            return;
        };
        if let Err(msg) = hub.subscribe_with_flag(conn_id, start_cursor, kinds, tx, slow) {
            reply.send(Reply::error(request.id, ErrorCode::NotReady, msg));
            return;
        }
        hub.publish_from_recorder(recorder);
        reply.send(Reply::ok(
            request.id,
            serde_json::json!({ "subscribed": true, "next_seq": next_seq }),
        ));
    }

    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn devtools_trace_unsubscribe(
        &mut self,
        request: surface_devtools_protocol::Request,
        reply: devtools::DevtoolsReply,
    ) {
        use surface_devtools_protocol::{ErrorCode, Reply, VERSION};
        if request.v != VERSION {
            reply.send(Reply::error(
                request.id,
                ErrorCode::UnsupportedVersion,
                format!(
                    "protocol version {} is not supported; this is version {VERSION}",
                    request.v
                ),
            ));
            return;
        }
        let conn_id = request
            .params
            .get("_conn_id")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        let unsubscribed = self
            .devtools
            .as_ref()
            .and_then(|s| s.hub().lock().ok())
            .is_some_and(|mut hub| hub.unsubscribe(conn_id));
        reply.send(Reply::ok(
            request.id,
            serde_json::json!({ "unsubscribed": unsubscribed }),
        ));
    }

    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn devtools_wait(
        &mut self,
        request: surface_devtools_protocol::Request,
        reply: devtools::DevtoolsReply,
    ) {
        use surface_devtools_protocol::{ErrorCode, Reply, VERSION};
        if request.v != VERSION {
            reply.send(Reply::error(
                request.id,
                ErrorCode::UnsupportedVersion,
                format!(
                    "protocol version {} is not supported; this is version {VERSION}",
                    request.v
                ),
            ));
            return;
        }
        if self.gpu.is_none() || self.window.is_none() {
            reply.send(Reply::error(
                request.id,
                ErrorCode::NotReady,
                "the application renderer is not ready",
            ));
            return;
        }
        let parsed = match surface_app::devtools_wait::parse_wait_request(
            &request.method,
            &request.params,
        ) {
            Ok(parsed) => parsed,
            Err((code, message)) => {
                reply.send(Reply::error(request.id, code, message));
                return;
            }
        };
        if self
            .runtime
            .borrow()
            .wait_status(&parsed.condition, self.redraw_pending)
            .is_ok()
        {
            reply.send(Reply::ok(
                request.id,
                serde_json::json!({"waited_ms": 0.0, "frames": 0}),
            ));
            return;
        }
        let now = std::time::Instant::now();
        self.pending_waits.push(PendingWait {
            id: request.id,
            condition: parsed.condition,
            started: now,
            deadline: now + std::time::Duration::from_millis(parsed.timeout_ms),
            start_frames: self.frames,
            reply,
        });
    }

    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn poll_pending_waits(&mut self) -> Option<std::time::Duration> {
        if self.pending_waits.is_empty() {
            return None;
        }
        let now = std::time::Instant::now();
        let mut remaining = Vec::with_capacity(self.pending_waits.len());
        let mut earliest: Option<std::time::Duration> = None;
        let runtime = self.runtime.borrow();
        for wait in self.pending_waits.drain(..) {
            match runtime.wait_status(&wait.condition, self.redraw_pending) {
                Ok(()) => {
                    let waited_ms = wait.started.elapsed().as_secs_f64() * 1000.0;
                    let frames = self.frames.saturating_sub(wait.start_frames);
                    wait.reply.send(surface_devtools_protocol::Reply::ok(
                        wait.id,
                        serde_json::json!({"waited_ms": waited_ms, "frames": frames}),
                    ));
                }
                Err(reason) if now >= wait.deadline => {
                    wait.reply.send(surface_devtools_protocol::Reply::error(
                        wait.id,
                        surface_devtools_protocol::ErrorCode::Timeout,
                        reason.to_string(),
                    ));
                }
                Err(_) => {
                    let left = wait.deadline.saturating_duration_since(now);
                    earliest = Some(earliest.map_or(left, |cur| cur.min(left)));
                    remaining.push(wait);
                }
            }
        }
        self.pending_waits = remaining;
        earliest
    }

    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    fn screenshot(
        &mut self,
        event_loop: &ActiveEventLoop,
        request: surface_devtools_protocol::Request,
    ) -> surface_devtools_protocol::Reply {
        use surface_devtools_protocol::{ErrorCode, Reply, VERSION};

        if request.v != VERSION {
            return Reply::error(
                request.id,
                ErrorCode::UnsupportedVersion,
                format!("use protocol version {VERSION}"),
            );
        }
        let params = match screenshot::params(&request.params) {
            Ok(params) => params,
            Err(message) => return Reply::error(request.id, ErrorCode::InvalidParams, message),
        };
        let (window, gpu) =
            match screenshot::ready(self.window.as_ref(), self.gpu.as_ref(), request.id) {
                Ok(ready) => ready,
                Err(reply) => return reply,
            };
        if !screenshot::supports_format(gpu.config.format) {
            return Reply::error(
                request.id,
                ErrorCode::RenderFailed,
                "the window uses an unsupported screenshot color format",
            );
        }
        if window.is_minimized() == Some(true) || window.is_visible() == Some(false) {
            return Reply::error(request.id, ErrorCode::NotReady, "the window is not visible");
        }
        let mut presented = None;
        self.draw_frame(event_loop, Some(&mut presented));
        if self.error.is_some() {
            return Reply::error(
                request.id,
                ErrorCode::RenderFailed,
                "the application renderer failed",
            );
        }
        let (Some(gpu), Some(frame)) = (&mut self.gpu, presented) else {
            return Reply::error(
                request.id,
                ErrorCode::NotReady,
                "no frame was presented for capture",
            );
        };
        screenshot::capture(
            &mut gpu.renderer,
            &frame.list,
            frame.size,
            frame.scale,
            request.id,
            params,
        )
    }

    #[cfg(feature = "devtools")]
    fn bridge_request(
        &mut self,
        event_loop: &ActiveEventLoop,
        request: jet_bridge_protocol::Request,
        reply: devtools::Reply,
    ) {
        use jet_bridge_protocol::Response;
        if self.gpu.is_none() || self.window.is_none() {
            reply.send(Response::error(
                request.id,
                "not_ready",
                "the application renderer is not ready",
            ));
            return;
        }
        // Read queries must use current geometry. Actions then present their new state.
        self.draw(event_loop);
        if self.error.is_some() {
            reply.send(Response::error(
                request.id,
                "render_failed",
                "the application renderer failed",
            ));
            return;
        }
        let mutating = request.command.is_mutating();
        let id = request.id;
        let response = self.runtime.borrow_mut().execute_bridge(request);
        if mutating {
            self.draw(event_loop);
            if self.error.is_some() {
                reply.send(Response::error(id, "render_failed", "the renderer failed after handling the action; application state may have changed"));
                return;
            }
        }
        reply.send(response);
    }
    /// The window reported its light or dark theme, at creation or on a
    /// change. Redraw only when the app rebuilt its view.
    fn appearance_changed(&mut self, event_loop: &ActiveEventLoop, theme: winit::window::Theme) {
        let result = appearance::deliver(&mut self.runtime.borrow_mut(), Some(theme));
        match result {
            Ok(true) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
                self.sync_title();
                self.sync_text_input();
            }
            Ok(false) => {}
            Err(error) => self.fail(event_loop, error),
        }
    }
    fn sync_title(&mut self) {
        let Some(window) = &self.window else {
            return;
        };
        let current = self.runtime.borrow().app().title().to_owned();
        if let Some(title) = take_changed_title(&mut self.last_title, &current) {
            window.set_title(&title);
        }
    }
    /// True when a requested frame will be drawn soon, so a held wake does
    /// not wait on a window that draws nothing.
    fn can_wake_on_redraw(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        if web_sys::window()
            .and_then(|window| window.document())
            .is_some_and(|document| document.hidden())
        {
            return false;
        }
        self.gpu.is_some()
            && !self.occluded
            && self.window.as_ref().is_some_and(|window| {
                let (size, _) = drawable_size(window);
                size.width > 0
                    && size.height > 0
                    && window.is_visible() != Some(false)
                    && window.is_minimized() != Some(true)
            })
    }
    /// One coalesced wake: run the app hook, rebuild, redraw once. An app
    /// that sets `wake_on_redraw` has the run held until the next frame, or
    /// rate limited while the window cannot draw.
    fn wake_app(&mut self, event_loop: &ActiveEventLoop) {
        let can_draw = self.can_wake_on_redraw();
        let mode = wake::wake_mode(self.runtime.borrow().app(), can_draw);
        match self
            .wake_delivery
            .receive_with(&self.wake, mode, self.clock.now_ms())
        {
            wake::WakeStep::RequestRedraw => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            wake::WakeStep::AwaitRedraw | wake::WakeStep::AwaitDeadline => {}
            wake::WakeStep::RunNow => self.run_wake_and_redraw(event_loop),
        }
    }
    fn run_wake_and_redraw(&mut self, event_loop: &ActiveEventLoop) {
        if self.run_app_wake(event_loop) {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
        // The app may have changed the focused field, as after an input.
        self.sync_text_input();
    }
    /// Handle a held wake before the loop sleeps. Returns how long the loop
    /// may sleep, or `None` to sleep until the next event.
    fn poll_held_wake(&mut self, event_loop: &ActiveEventLoop) -> Option<std::time::Duration> {
        if !self.wake_delivery.pending() {
            return None;
        }
        let can_draw = self.can_wake_on_redraw();
        match self
            .wake_delivery
            .poll_with(&self.wake, can_draw, self.clock.now_ms())
        {
            wake::WakePoll::Idle => {}
            wake::WakePoll::RequestRedraw => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            wake::WakePoll::Run => self.run_wake_and_redraw(event_loop),
            wake::WakePoll::Sleep(ms) => {
                return Some(std::time::Duration::from_secs_f64(ms / 1000.));
            }
        }
        None
    }
    /// Draw when the caret is due to blink. Returns the time until then.
    fn poll_caret_blink(&mut self) -> Option<std::time::Duration> {
        let deadline = self.runtime.try_borrow().ok()?.caret_blink_deadline_ms()?;
        if !self.can_wake_on_redraw() {
            return None;
        }
        let left = deadline - self.clock.now_ms()?;
        if left > 0. {
            return Some(std::time::Duration::from_secs_f64(left / 1000.));
        }
        self.window.as_ref()?.request_redraw();
        None
    }
    /// Run the app's wake hook and rebuild. False after a failure.
    fn run_app_wake(&mut self, event_loop: &ActiveEventLoop) -> bool {
        let result = self.runtime.borrow_mut().wake();
        match result {
            Ok(()) => {
                self.sync_title();
                true
            }
            Err(error) => {
                self.fail(event_loop, error);
                false
            }
        }
    }
    /// Draw one frame. A held wake runs first, so no input event can fall
    /// between its rebuild and the layout of this frame.
    fn redraw_requested(&mut self, event_loop: &ActiveEventLoop) {
        // Ask the window about its state only while a wake is held.
        let due = self.wake_delivery.pending() && {
            let can_draw = self.can_wake_on_redraw();
            self.wake_delivery
                .take_for_redraw_with(&self.wake, can_draw, self.clock.now_ms())
        };
        if due && !self.run_app_wake(event_loop) {
            return;
        }
        self.draw(event_loop);
    }
    /// The user asked to close the window. The app may veto. On allow the
    /// loop exits; `run_with_wake` then drops the host and the app state.
    fn close_requested(&mut self, event_loop: &ActiveEventLoop) {
        let step = close::close_request_step(&mut self.runtime.borrow_mut(), &mut self.closing);
        match step {
            close::HostStep::Exit => self.exit(event_loop),
            close::HostStep::Stay => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
                self.sync_title();
                self.sync_text_input();
            }
            close::HostStep::Fail(message) => self.fail(event_loop, message),
        }
    }
    /// Exit when the app queued a close command. Called from
    /// `about_to_wait`, so every path that runs `update` is covered.
    #[cfg(not(target_arch = "wasm32"))]
    fn exit_if_app_closed(&mut self, event_loop: &ActiveEventLoop) {
        if close::should_exit(&mut self.runtime.borrow_mut(), &mut self.closing) {
            self.exit(event_loop);
        }
    }
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: impl std::fmt::Display) {
        let message = error.to_string();
        eprintln!("Surface error: {message}");
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        if let Some(trace) = &mut self.trace {
            if let Some(recorder) = self.runtime.borrow().trace() {
                trace.error(recorder, &message);
            }
            trace.finish();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let text = format!("Surface error: {message}");
            // The page can have no status element. Never fail silently.
            web_sys::console::error_1(&text.as_str().into());
            self.show_status(&text);
            self.report_start(Err(HostError(message.clone())));
        }
        self.error = Some(HostError(message));
        self.exit(event_loop);
    }
    fn input(&mut self, event_loop: &ActiveEventLoop, event: Event) {
        #[cfg(target_arch = "wasm32")]
        self.stop_following_web_focus_on_press(&event);
        self.dispatch_input(event_loop, |runtime| runtime.dispatch(event));
    }
    fn reset_pointer_route(&mut self) {
        self.touch.reset();
        #[cfg(target_arch = "wasm32")]
        if let Some(capture) = &self.web_pointer_capture {
            capture.reset();
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn track_web_drag_down(&self, touch: Option<u64>) {
        use web_pointer_capture::DragOwner;
        if let Some(capture) = &self.web_pointer_capture {
            let runtime = self.runtime.borrow();
            let owner = if runtime.has_point_drag() {
                Some(DragOwner::Point)
            } else if runtime.has_slider_pair_capture() {
                Some(DragOwner::SliderPair)
            } else if touch.is_some() && runtime.has_touch_scroll_capture() {
                Some(DragOwner::TouchScroll)
            } else {
                None
            };
            capture.accept_down(touch, owner);
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn cancel_lost_web_drag(&mut self, event_loop: &ActiveEventLoop) {
        use web_pointer_capture::DragOwner;
        let loss = self
            .web_pointer_capture
            .as_ref()
            .and_then(web_pointer_capture::WebPointerCapture::take_loss);
        if let Some(contact) = loss {
            if self.touch.retire_web_contact(contact.pointer.touch_id()) {
                self.dispatch_input(event_loop, |runtime| match contact.owner {
                    DragOwner::Point => runtime.cancel_point_drag(),
                    DragOwner::SliderPair => runtime.cancel_slider_pair_capture(),
                    DragOwner::TouchScroll => runtime.cancel_touch_scroll_capture(),
                });
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn stop_following_web_focus_on_press(&mut self, event: &Event) {
        if matches!(event, Event::PointerDown { .. }) {
            if let Some(tree) = &mut self.web_accessibility {
                tree.follow_focus(false);
            }
        }
    }
    fn dispatch_input(
        &mut self,
        event_loop: &ActiveEventLoop,
        action: impl FnOnce(&mut Runtime<A>) -> Result<bool, surface_app::AppError>,
    ) {
        let result = {
            let mut runtime = self.runtime.borrow_mut();
            if let Some(now) = self.clock.now_ms() {
                runtime.set_time(now);
            }
            action(&mut runtime)
        };
        match result {
            Ok(true) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            Ok(false) => {}
            Err(error) => self.fail(event_loop, error),
        }
        self.sync_title();
        self.sync_text_input();
        #[cfg(not(target_arch = "wasm32"))]
        self.sync_cursor();
    }
    #[cfg(target_arch = "wasm32")]
    fn verify_web_focus(&mut self, event_loop: &ActiveEventLoop) {
        use winit::platform::web::WindowExtWebSys;
        let canvas_focused = self
            .window
            .as_ref()
            .and_then(|window| window.canvas())
            .is_some_and(|canvas| {
                web_sys::window()
                    .and_then(|browser| browser.document())
                    .and_then(|document| document.active_element())
                    .is_some_and(|active| active == *canvas.as_ref())
            });
        if canvas_focused
            || self
                .web_input
                .as_ref()
                .is_some_and(|input| input.owns_focus())
            || self
                .web_accessibility
                .as_ref()
                .is_some_and(|tree| tree.owns_focus())
        {
            return;
        }
        self.reset_pointer_route();
        if let Some(tree) = &mut self.web_accessibility {
            tree.follow_focus(false);
        }
        self.input(event_loop, Event::Blur);
    }
    #[cfg(target_arch = "wasm32")]
    fn web_accessibility_action(
        &mut self,
        event_loop: &ActiveEventLoop,
        action: web_accessibility::Action,
    ) {
        use surface_app::{AccessibilityActivationResult, AccessibilityFocusResult};
        use web_accessibility::Action;
        if matches!(action, Action::Press(_))
            && self.runtime.borrow().accessibility_frame().is_none()
        {
            self.draw(event_loop);
            if self.closing || self.error.is_some() {
                return;
            }
        }
        let mut follow_focus = false;
        self.dispatch_input(event_loop, |runtime| match action {
            Action::Focus(target) => {
                let result = runtime.accessibility_focus(&target)?;
                follow_focus = matches!(
                    result,
                    AccessibilityFocusResult::Moved | AccessibilityFocusResult::Unchanged
                );
                Ok(matches!(
                    result,
                    AccessibilityFocusResult::Moved | AccessibilityFocusResult::Rebuilt
                ))
            }
            Action::Press(target) => {
                let result = runtime.accessibility_activate(&target)?;
                follow_focus = result == AccessibilityActivationResult::Activated;
                Ok(matches!(
                    result,
                    AccessibilityActivationResult::Activated
                        | AccessibilityActivationResult::Rebuilt
                ))
            }
            Action::Key(source, press, event) => runtime.accessibility_key(&source, &press, event),
            Action::FollowFocus => {
                follow_focus = true;
                Ok(true)
            }
            Action::ReleaseKey(key) => runtime.try_release_key(&key),
        });
        if follow_focus {
            if let Some(tree) = &mut self.web_accessibility {
                tree.follow_focus(true);
            }
        }
    }
    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    fn publish_accessibility(&mut self, size: winit::dpi::PhysicalSize<u32>, scale: f32) {
        let Some(adapter) = &mut self.accessibility_adapter else {
            return;
        };
        let runtime = self.runtime.borrow();
        let Some(frame) = runtime.accessibility_frame() else {
            return;
        };
        adapter.update_if_active(|| {
            self.accessibility_geometry = Some((size, scale));
            self.accessibility_tree.update(frame, scale)
        });
    }

    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    fn accessibility_event(&mut self, event_loop: &ActiveEventLoop, event: accesskit_winit::Event) {
        use accesskit_winit::WindowEvent::{
            AccessibilityDeactivated, ActionRequested, InitialTreeRequested,
        };
        let Some(window) = self
            .window
            .as_ref()
            .filter(|window| window.id() == event.window_id)
        else {
            return;
        };
        if self.closing {
            return;
        }
        match event.window_event {
            InitialTreeRequested => {
                self.accessibility_tree.reset();
                self.accessibility_geometry = None;
                window.request_redraw();
            }
            ActionRequested(request) => {
                if self.accessibility_geometry != Some(drawable_size(window)) || !window.has_focus()
                {
                    return;
                }
                let result = self
                    .accessibility_tree
                    .action(&mut self.runtime.borrow_mut(), request);
                match result {
                    Ok(true) => {
                        window.request_redraw();
                        self.sync_title();
                        self.sync_text_input();
                    }
                    Ok(false) => {}
                    Err(error) => self.fail(event_loop, error),
                }
            }
            AccessibilityDeactivated => {
                self.accessibility_tree.reset();
                self.accessibility_geometry = None;
            }
        }
    }
    fn sync_text_input(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(input) = &self.web_input {
            input.sync();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(window) = &self.window {
            let input = self.runtime.borrow().input_snapshot();
            let target = input
                .as_ref()
                .filter(|i| !i.read_only)
                .map(|i| i.id.clone());
            let password = self
                .runtime
                .borrow()
                .focused_input_hints()
                .is_some_and(|hints| hints.password != surface::PasswordMode::Off);
            window.set_ime_purpose(if password {
                winit::window::ImePurpose::Password
            } else {
                winit::window::ImePurpose::Normal
            });
            let allowed = target.is_some();
            for allowed in self.ime.focus(target) {
                window.set_ime_allowed(allowed);
            }
            if let Some(caret) = input.and_then(|i| i.caret).filter(|_| allowed) {
                window.set_ime_cursor_area(
                    winit::dpi::LogicalPosition::new(caret.x, caret.y),
                    winit::dpi::LogicalSize::new(caret.width.max(1.), caret.height.max(1.)),
                );
            }
        }
    }
    fn draw(&mut self, event_loop: &ActiveEventLoop) {
        self.draw_frame(
            event_loop,
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            None,
        );
    }

    fn draw_frame(
        &mut self,
        event_loop: &ActiveEventLoop,
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))] presented: Option<
            &mut Option<PresentedFrame>,
        >,
    ) {
        let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) else {
            return;
        };
        let (size, scale) = drawable_size(window);
        if size.width == 0 || size.height == 0 {
            return;
        }
        #[cfg(target_os = "macos")]
        if let Some(composition) = &gpu.composition {
            composition.resize(f64::from(scale));
        }
        if gpu.config.width != size.width || gpu.config.height != size.height {
            gpu.resize(size.width, size.height);
        }
        let (result, animating) = {
            let mut runtime = self.runtime.borrow_mut();
            if let Some(now) = self.clock.now_ms() {
                runtime.set_time(now);
            }
            let result = runtime.render_extended(
                size.width as f32 / scale,
                size.height as f32 / scale,
                &mut gpu.renderer.text,
            );
            (result, runtime.needs_frame())
        };
        let list = match result {
            Ok(list) => list,
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        };
        // Keep drawing while a transition runs. winit maps this to
        // requestAnimationFrame on the web.
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        {
            self.redraw_pending = animating;
        }
        if animating {
            window.request_redraw();
        }
        let frame = match gpu.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                gpu.resize(size.width, size.height);
                window.request_redraw();
                return;
            }
            Err(wgpu::SurfaceError::Timeout) => {
                window.request_redraw();
                return;
            }
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        let present_start = self
            .runtime
            .borrow_mut()
            .trace_mut()
            .map(surface_app::trace::Recorder::now_ms);
        if let Err(error) = gpu.renderer.render_extended_with_clear(
            &list,
            &view,
            size.width,
            size.height,
            scale,
            gpu.clear,
        ) {
            self.fail(event_loop, error);
            return;
        }
        #[cfg(target_os = "macos")]
        if let Some(composition) = &gpu.composition {
            composition.update(
                &self.runtime.borrow(),
                size.width as f32 / scale,
                size.height as f32 / scale,
                scale,
            );
        }
        frame.present();
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        if let Some(presented) = presented {
            *presented = Some(PresentedFrame {
                list,
                size: (size.width, size.height),
                scale,
            });
        }
        self.frames += 1;
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        if let Some(start) = present_start {
            let mut runtime = self.runtime.borrow_mut();
            if let Some(recorder) = runtime.trace_mut() {
                let end = recorder.now_ms();
                recorder.record_present(start, end - start);
                if let Some(trace) = &mut self.trace {
                    trace.drain(recorder);
                }
                if let Some(server) = &self.devtools {
                    if let Ok(mut hub) = server.hub().lock() {
                        hub.publish_from_recorder(recorder);
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        if self.frames == 1 {
            self.show_status("Ready · Rust / WASM / WebGPU");
        }
        if let Some(limit) = self.config.options.close_after_frames {
            if self.frames >= limit {
                self.exit(event_loop);
            } else {
                window.request_redraw();
            }
        }
        self.sync_title();
        self.sync_text_input();
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;
            let canvas = self.window.as_ref().and_then(|window| window.canvas());
            if let (Some(tree), Some(canvas)) = (&mut self.web_accessibility, canvas) {
                let result = self
                    .runtime
                    .borrow()
                    .accessibility_frame()
                    .map(|frame| tree.publish(&frame, &canvas));
                if let Some(Err(error)) = result {
                    self.fail(
                        event_loop,
                        format!("browser accessibility bridge: {error:?}"),
                    );
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        self.report_start(Ok(()));
        #[cfg(not(target_arch = "wasm32"))]
        self.sync_cursor();
        #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
        self.publish_accessibility(size, scale);
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        let _ = self.poll_pending_waits();
    }
}
impl<A: Application> ApplicationHandler<UserEvent> for Host<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let initial_title = self.runtime.borrow().app().title().to_owned();
        let attributes = Window::default_attributes()
            .with_title(initial_title.clone())
            .with_inner_size(LogicalSize::new(
                self.config.options.width,
                self.config.options.height,
            ));
        #[cfg(not(target_arch = "wasm32"))]
        let attributes = if let Some((width, height)) = self.config.min_inner_size {
            attributes.with_min_inner_size(LogicalSize::new(width, height))
        } else {
            attributes
        };
        #[cfg(target_os = "macos")]
        let attributes = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            match self.config.titlebar {
                TitlebarStyle::Standard => attributes,
                TitlebarStyle::FullSizeContent => attributes
                    .with_title_hidden(true)
                    .with_titlebar_transparent(true)
                    .with_fullsize_content_view(true),
            }
        };
        #[cfg(target_os = "macos")]
        let attributes = {
            use winit::platform::macos::{OptionAsAlt, WindowAttributesExtMacOS};
            match self.config.option_as_meta {
                host_config::OptionAsMeta::None => attributes,
                host_config::OptionAsMeta::OnlyLeft => {
                    attributes.with_option_as_alt(OptionAsAlt::OnlyLeft)
                }
                host_config::OptionAsMeta::Both => attributes.with_option_as_alt(OptionAsAlt::Both),
            }
        };
        #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
        let attributes = attributes.with_visible(false);
        #[cfg(target_arch = "wasm32")]
        let attributes = {
            use winit::platform::web::WindowAttributesExtWebSys;
            let Some(canvas) = self.config.canvas.find() else {
                let message = self.config.canvas.missing();
                self.fail(event_loop, message);
                return;
            };
            let mut attributes = attributes;
            if self.embedded {
                attributes = attributes.with_active(false);
                if web_dom::has_css_size(&canvas) {
                    attributes.inner_size = None;
                }
            }
            self.web_canvas = Some(web_dom::CanvasAttributes::save(
                &canvas,
                attributes.inner_size.is_some(),
            ));
            attributes
                .with_canvas(Some(canvas))
                // `WebInput::embed` decides this for each event instead.
                .with_prevent_default(!self.embedded)
        };
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        };
        self.last_title = initial_title;
        self.window = Some(window.clone());
        #[cfg(target_os = "macos")]
        if let Some(file_open) = &mut self.file_open {
            let proxy = self.proxy.clone();
            if let Err(error) = file_open.watch_drops(&window, move |paths, position| {
                let _ = proxy.send_event(UserEvent::MacFileOpen(FileOpenRequest::Drop {
                    paths,
                    position,
                }));
            }) {
                self.fail(event_loop, error);
                return;
            }
        }
        #[cfg(target_os = "macos")]
        {
            let (menus, explicit) = macos_menu::take_install_plan(&mut self.config.native_menus);
            let proxy = self.proxy.clone();
            match macos_menu::Menu::install(menus, move |action| {
                let _ = proxy.send_event(UserEvent::MacMenu(action));
            }) {
                Ok(menu) => self.native_menu = Some(menu),
                Err(error) if explicit => {
                    self.fail(event_loop, error);
                    return;
                }
                Err(_) => {}
            }
        }
        #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
        {
            self.accessibility_adapter = Some(accesskit_winit::Adapter::with_event_loop_proxy(
                event_loop,
                &window,
                self.proxy.clone(),
            ));
            window.set_visible(true);
        }
        // Report the initial appearance before the first frame, so the first
        // draw already uses the matching colors.
        if let Some(theme) = window.theme() {
            self.appearance_changed(event_loop, theme);
            if self.error.is_some() {
                return;
            }
        }
        #[cfg(target_arch = "wasm32")]
        let ids = web_dom::Ids::unused();
        #[cfg(target_arch = "wasm32")]
        match web_input::WebInput::new(
            self.runtime.clone(),
            window.clone(),
            self.proxy.clone(),
            &ids,
            self.embedded,
        ) {
            Ok(input) => self.web_input = Some(input),
            Err(error) => {
                self.fail(event_loop, format!("browser input bridge: {error:?}"));
                return;
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;
            if let Some(canvas) = window.canvas() {
                match web_pointer_capture::WebPointerCapture::new(canvas, self.proxy.clone()) {
                    Ok(capture) => self.web_pointer_capture = Some(capture),
                    Err(error) => {
                        self.fail(event_loop, format!("browser pointer capture: {error:?}"));
                        return;
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        match web_accessibility::WebAccessibility::new(self.proxy.clone(), ids) {
            Ok(tree) => self.web_accessibility = Some(tree),
            Err(error) => {
                self.fail(
                    event_loop,
                    format!("browser accessibility bridge: {error:?}"),
                );
                return;
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let (Some(input), Some(tree)) = (&mut self.web_input, &self.web_accessibility) {
            let result = input
                .function_keys(tree.root(), self.proxy.clone(), self.embedded)
                .and_then(|()| match self.embedded {
                    true => input.embed(tree.root()),
                    false => Ok(()),
                });
            if let Err(error) = result {
                self.fail(event_loop, format!("browser input bridge: {error:?}"));
                return;
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;

            self.reduced_motion =
                motion::ReducedMotionWatch::new(self.runtime.clone(), window.clone());
            if let Some(canvas) = window.canvas() {
                let proxy = self.proxy.clone();
                match web_contrast::DisplayContrastWatch::new(canvas, move || {
                    let _ = proxy.send_event(UserEvent::WebDisplayContrast);
                }) {
                    Ok(watch) => self.web_display_contrast = watch,
                    Err(error) => web_sys::console::warn_2(
                        &"Surface could not observe Web display contrast:".into(),
                        &error,
                    ),
                }
            }
            self.refresh_web_display_contrast();
            self.web_pointer_kind =
                host_preferences::PointerWatch::new(self.runtime.clone(), window.clone());
        }
        host_preferences::refresh(&mut self.runtime.borrow_mut());
        #[cfg(not(target_arch = "wasm32"))]
        match pollster::block_on(Gpu::new(
            window,
            self.config.raster_cache,
            self.config.fonts.clone(),
            #[cfg(target_os = "macos")]
            self.config.native_layer.take(),
        )) {
            Ok(gpu) => {
                self.gpu = Some(gpu);
                #[cfg(feature = "devtools")]
                self.install_bridge(event_loop);
                #[cfg(feature = "devtools")]
                self.install_devtools(event_loop);
                self.window.as_ref().unwrap().request_redraw();
            }
            Err(error) => self.fail(event_loop, error),
        }
        #[cfg(target_arch = "wasm32")]
        {
            let proxy = self.proxy.clone();
            let cache = self.config.raster_cache;
            let fonts = self.config.fonts.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = Gpu::new(window, cache, fonts).await.map(Box::new);
                let _ = proxy.send_event(UserEvent::Ready(result));
            });
        }
    }
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Wake => self.wake_app(event_loop),
            #[cfg(not(target_arch = "wasm32"))]
            UserEvent::ToggleFullscreen => {
                if let Some(window) = self.window.as_ref().filter(|_| !self.closing) {
                    let fullscreen = window
                        .fullscreen()
                        .is_none()
                        .then_some(winit::window::Fullscreen::Borderless(None));
                    window.set_fullscreen(fullscreen);
                }
            }
            #[cfg(target_os = "macos")]
            UserEvent::MacMenu(macos_menu::MenuAction::Quit) => self.close_requested(event_loop),
            #[cfg(target_os = "macos")]
            UserEvent::MacMenu(macos_menu::MenuAction::Item(index)) => {
                if let Some(message) = self
                    .native_menu
                    .as_ref()
                    .filter(|_| !self.closing)
                    .and_then(|menu| menu.message(index))
                {
                    self.dispatch_input(event_loop, |runtime| {
                        runtime.apply(message)?;
                        Ok(true)
                    });
                }
            }
            #[cfg(target_os = "macos")]
            UserEvent::MacFileOpen(request) => {
                let handler = self
                    .config
                    .file_open
                    .as_ref()
                    .filter(|_| !self.closing)
                    .cloned();
                if let Some(handler) = handler {
                    self.dispatch_input(event_loop, |runtime| {
                        host_config::dispatch_file_open(runtime, &handler, request)
                    });
                }
            }
            #[cfg(target_arch = "wasm32")]
            UserEvent::WebDisplayContrast => self.refresh_web_display_contrast(),
            #[cfg(target_arch = "wasm32")]
            UserEvent::WebScroll(scroll) => {
                self.dispatch_input(event_loop, |runtime| runtime.dispatch_scroll_input(scroll));
            }
            #[cfg(target_os = "macos")]
            UserEvent::MacDisplayOptionsChanged => {
                let changed = !self.closing
                    && motion::refresh_display_options(&mut self.runtime.borrow_mut());
                if changed {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
            UserEvent::AccessKit(event) => self.accessibility_event(event_loop, event),
            #[cfg(feature = "devtools")]
            UserEvent::Bridge { request, reply } => self.bridge_request(event_loop, request, reply),
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            UserEvent::Devtools { request, reply } => {
                self.devtools_request(event_loop, *request, reply)
            }
            #[cfg(target_arch = "wasm32")]
            UserEvent::Ready(Ok(gpu)) => {
                self.gpu = Some(*gpu);
                #[cfg(feature = "devtools")]
                self.install_bridge(event_loop);
                if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                    let size = window.inner_size();
                    gpu.resize(size.width, size.height);
                    window.request_redraw();
                }
            }
            #[cfg(target_arch = "wasm32")]
            UserEvent::Ready(Err(error)) => self.fail(event_loop, error),
            #[cfg(target_arch = "wasm32")]
            UserEvent::VerifyWebFocus => self.verify_web_focus(event_loop),
            #[cfg(target_arch = "wasm32")]
            UserEvent::WebAccessibility(action) => {
                self.web_accessibility_action(event_loop, action)
            }
            #[cfg(target_arch = "wasm32")]
            UserEvent::WebPointerCaptureLost => self.cancel_lost_web_drag(event_loop),
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_arch = "wasm32")]
        self.flush_held_key(event_loop);
        // A held wake never waits for a frame that cannot come. Run it, or
        // wake the loop when it is due, so the app does not stall.
        let sleep = self.poll_held_wake(event_loop);
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        let sleep = match (sleep, self.poll_pending_waits()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let sleep = match (sleep, self.poll_caret_blink()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        #[cfg(not(target_arch = "wasm32"))]
        event_loop.set_control_flow(wake_control_flow(sleep));
        #[cfg(target_arch = "wasm32")]
        {
            self.wake_sleep = sleep;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.exit_if_app_closed(event_loop);
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Chrome may deliver the next move or up immediately after loss.
        // Drain before winit can dispatch either for the old contact.
        #[cfg(target_arch = "wasm32")]
        self.cancel_lost_web_drag(event_loop);
        #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
        if let (Some(window), Some(adapter)) = (
            self.window.as_ref().filter(|window| window.id() == _id),
            &mut self.accessibility_adapter,
        ) {
            adapter.process_event(window, &event);
        }
        // The web backend sends a key press before its modifier change.
        // Any other event first handles the held key, which keeps the order.
        #[cfg(target_arch = "wasm32")]
        if !matches!(
            event,
            WindowEvent::KeyboardInput { .. } | WindowEvent::ModifiersChanged(_)
        ) {
            self.flush_held_key(event_loop);
        }
        match event {
            WindowEvent::CloseRequested => self.close_requested(event_loop),
            WindowEvent::RedrawRequested => self.redraw_requested(event_loop),
            WindowEvent::Occluded(occluded) => {
                self.occluded = occluded;
                if let Some(window) = self.window.as_ref().filter(|_| !occluded) {
                    window.request_redraw();
                }
            }
            WindowEvent::ThemeChanged(theme) => self.appearance_changed(event_loop, theme),
            WindowEvent::Resized(size) => {
                // A browser has no event for its text size or language.
                #[cfg(target_arch = "wasm32")]
                host_preferences::refresh(&mut self.runtime.borrow_mut());
                self.reset_pointer_route();
                self.dispatch_input(event_loop, Runtime::pointer_geometry_changed);
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.reset_pointer_route();
                self.dispatch_input(event_loop, Runtime::pointer_geometry_changed);
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.touch.active() {
                    return;
                }
                let scale = self
                    .window
                    .as_ref()
                    .map(|w| w.scale_factor() as f32)
                    .unwrap_or(1.);
                self.pointer = (position.x as f32 / scale, position.y as f32 / scale);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let input = surface_app::PointerInput {
                        phase: surface_app::PointerPhase::Move,
                        button: self.route.held_button(),
                        position: self.pointer,
                        bounds: surface::Rect::default(),
                        modifiers: self.mods,
                        click_count: 0,
                    };
                    self.dispatch_input(event_loop, |runtime| {
                        runtime.dispatch_pointer_input(input)
                    });
                }
                #[cfg(target_arch = "wasm32")]
                self.input(
                    event_loop,
                    Event::PointerMove {
                        x: self.pointer.0,
                        y: self.pointer.1,
                    },
                );
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::MouseInput { state, button, .. } => {
                if self.touch.active() {
                    return;
                }
                let button = pointer_route::from_winit_button(button);
                let pressed = state == ElementState::Pressed;
                let raw = self.route.raw_mouse(
                    button,
                    pressed,
                    self.mods,
                    self.pointer,
                    self.clock.now_ms(),
                );
                let mut raw_handled = false;
                self.dispatch_input(event_loop, |runtime| {
                    raw_handled = runtime.try_pointer_input(raw)?;
                    Ok(raw_handled)
                });
                if self.error.is_some() {
                    return;
                }
                if raw_handled {
                    self.route.note_raw_handled(button, pressed);
                    return;
                }
                let step = self.route.route_mouse(
                    button,
                    pressed,
                    self.mods,
                    self.pointer,
                    cfg!(target_os = "macos"),
                );
                match step {
                    pointer_route::PointerStep::Primary(event)
                        if self.touch.mouse_primary(state) =>
                    {
                        self.input(event_loop, event);
                    }
                    pointer_route::PointerStep::Secondary(event) => self.input(event_loop, event),
                    _ => {}
                }
            }
            #[cfg(target_arch = "wasm32")]
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if !self.touch.mouse_primary(state) {
                    return;
                }
                let (x, y) = self.pointer;
                let down = state == ElementState::Pressed;
                // The web route sends no raw pointer input. Count the clicks.
                let clicks = self
                    .route
                    .raw_mouse(
                        surface_app::PointerButton::Primary,
                        down,
                        self.mods,
                        self.pointer,
                        self.clock.now_ms(),
                    )
                    .click_count;
                if down {
                    self.runtime.borrow_mut().set_click_count(clicks);
                }
                if !down {
                    if let Some(capture) = &self.web_pointer_capture {
                        capture.mouse_up();
                    }
                }
                self.input(
                    event_loop,
                    if down {
                        Event::PointerDown { x, y }
                    } else {
                        Event::PointerUp { x, y }
                    },
                );
                if down {
                    self.track_web_drag_down(None);
                }
            }
            WindowEvent::Touch(touch) => {
                let scale = self.window.as_ref().map(|w| w.scale_factor()).unwrap_or(1.);
                #[cfg(target_arch = "wasm32")]
                let touch_id = touch.id;
                match self.touch.route(touch, scale) {
                    touch_route::TouchStep::Pointer(event) => {
                        #[cfg(target_arch = "wasm32")]
                        self.stop_following_web_focus_on_press(&event);
                        #[cfg(target_arch = "wasm32")]
                        let down = matches!(event, Event::PointerDown { .. });
                        let released = matches!(event, Event::PointerUp { .. });
                        self.dispatch_input(event_loop, move |runtime| {
                            let changed = runtime.dispatch_touch(event)?;
                            let left = released && runtime.dispatch(Event::PointerLeave)?;
                            Ok(changed || left)
                        });
                        #[cfg(target_arch = "wasm32")]
                        if down {
                            self.track_web_drag_down(Some(touch_id));
                        }
                    }
                    touch_route::TouchStep::Cancel => {
                        self.dispatch_input(event_loop, |runtime| {
                            let changed = runtime.cancel_pointer()?;
                            Ok(runtime.dispatch(Event::PointerLeave)? || changed)
                        });
                    }
                    touch_route::TouchStep::Ignore => {}
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * 32., -y * 32.),
                    MouseScrollDelta::PixelDelta(p) => {
                        let s = self
                            .window
                            .as_ref()
                            .map(|w| w.scale_factor() as f32)
                            .unwrap_or(1.);
                        (-p.x as f32 / s, -p.y as f32 / s)
                    }
                };
                let scroll = ScrollInput {
                    position: self.pointer,
                    delta: (dx, dy),
                    modifiers: self.mods,
                };
                self.dispatch_input(event_loop, |runtime| runtime.dispatch_scroll_input(scroll));
            }
            #[cfg(target_os = "macos")]
            WindowEvent::PinchGesture { delta, phase, .. } => {
                use surface_app::{GesturePhase, MagnifyInput};
                use winit::event::TouchPhase;
                let phase = match phase {
                    TouchPhase::Started => GesturePhase::Started,
                    TouchPhase::Moved => GesturePhase::Moved,
                    TouchPhase::Ended => GesturePhase::Ended,
                    TouchPhase::Cancelled => GesturePhase::Cancelled,
                };
                let magnify = MagnifyInput {
                    position: self.pointer,
                    delta,
                    phase,
                };
                self.dispatch_input(event_loop, |runtime| runtime.dispatch_magnify(magnify));
            }
            #[cfg(target_arch = "wasm32")]
            WindowEvent::ModifiersChanged(m) => {
                self.mods = key_route::from_winit_mods(m.state());
                let held = self.key_order.modifiers(self.mods);
                self.deliver_held_key(event_loop, held);
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::ModifiersChanged(m) => {
                self.mods = key_route::from_winit_mods(m.state());
                #[cfg(target_os = "macos")]
                {
                    self.left_alt = m.lalt_state() == winit::keyboard::ModifiersKeyState::Pressed;
                }
            }
            WindowEvent::Focused(false) => {
                #[cfg(target_arch = "wasm32")]
                web_accessibility::defer_focus_check(&self.proxy);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.reset_pointer_route();
                    self.route = pointer_route::PointerRoute::default();
                    self.dispatch_input(event_loop, Runtime::window_deactivated);
                }
            }
            // The web host has the same fault: it dispatches `Event::Blur` on
            // another path, and nothing there restores the focus yet.
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::Focused(true) => {
                if host_preferences::refresh(&mut self.runtime.borrow_mut()) {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
                // This also opens the text input area for the restored field.
                self.dispatch_input(event_loop, Runtime::window_activated);
            }
            WindowEvent::CursorLeft { .. } => {
                self.input(event_loop, Event::PointerLeave);
                #[cfg(not(target_arch = "wasm32"))]
                self.apply_cursor(surface_app::CursorStyle::Default);
            }
            #[cfg(target_arch = "wasm32")]
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let held = self.key_order.press(event);
                self.deliver_held_key(event_loop, held);
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.key_input(event_loop, event);
            }
            // A synthetic release comes from a focus loss, not from the user,
            // so it must not activate. The blur that follows cancels the press.
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if matches!(
                key_route::from_winit(&event.logical_key),
                Some(Key::Space | Key::Enter)
            ) =>
            {
                let key = key_route::from_winit(&event.logical_key).unwrap();
                #[cfg(target_arch = "wasm32")]
                self.flush_held_key(event_loop);
                self.dispatch_input(event_loop, |runtime| runtime.try_release_key(&key));
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::Ime(event) => {
                if let Some(event) = self.ime.event(event) {
                    self.input(event_loop, event);
                }
            }
            _ => {}
        }
    }
}
pub fn run<A: Application>(app: A) -> Result<(), HostError> {
    let runtime = Runtime::new(app).map_err(|e| HostError(e.to_string()))?;
    run_runtime(Rc::new(RefCell::new(runtime)), Options::default())
}
pub fn run_runtime<A: Application>(
    runtime: Rc<RefCell<Runtime<A>>>,
    options: Options,
) -> Result<(), HostError> {
    run_with_wake(options, |_| Ok(runtime))
}
/// Like `run_runtime`, but first gives `build` a `WakeHandle` for the new
/// event loop. Keep the handle in your worker, wrap it in
/// `Arc<dyn Fn() + Send + Sync>`, and call it from any thread. The host then
/// calls `Application::wake` once per coalesced wake and redraws.
pub fn run_with_wake<A: Application>(
    options: Options,
    build: impl FnOnce(WakeHandle) -> Result<Rc<RefCell<Runtime<A>>>, HostError>,
) -> Result<(), HostError> {
    run_with_host_config(HostConfig::new(options), |wake, _| build(wake))
}

/// A handle to request native window changes from the running app.
#[derive(Clone)]
pub struct WindowControls {
    #[cfg(not(target_arch = "wasm32"))]
    proxy: HostProxy,
}

impl WindowControls {
    /// Enter or leave borderless fullscreen on the window's current monitor.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn toggle_fullscreen(&self) {
        let _ = self.proxy.send_event(UserEvent::ToggleFullscreen);
    }
}

/// Start the Surface event loop with optional host capabilities.
pub fn run_with_host_config<A: Application>(
    config: HostConfig<A::Message>,
    build: impl FnOnce(WakeHandle, WindowControls) -> Result<Rc<RefCell<Runtime<A>>>, HostError>,
) -> Result<(), HostError> {
    #[cfg(not(target_arch = "wasm32"))]
    return run_native(config, build);
    #[cfg(target_arch = "wasm32")]
    {
        let canvas = config.canvas.find();
        let _app = web_host::start(canvas, |proxy| {
            let wake = wake_handle(proxy.clone());
            let runtime = build(wake.clone(), WindowControls {})?;
            Ok(Host::new(runtime, config, proxy, wake))
        })?;
        Ok(())
    }
}

/// Mount an app into a page that other code owns, and get a handle that
/// unmounts it. `build` gets a `WakeHandle` like in [`run_with_wake`].
///
/// Choose the canvas with [`HostConfig::with_canvas`] or
/// [`HostConfig::with_canvas_id`]. Unlike [`run_with_host_config`], this does
/// not focus the canvas, and the page's CSS sets the canvas size.
/// `Options::width` and `Options::height` apply only to a canvas without a
/// CSS size.
///
/// It returns before the first frame. A later failure, such as a browser
/// without WebGPU, goes to the console and the status element, and
/// [`MountedApp::is_mounted`] becomes false.
#[cfg(target_arch = "wasm32")]
pub fn mount<A: Application>(
    config: HostConfig<A::Message>,
    build: impl FnOnce(WakeHandle) -> Result<Rc<RefCell<Runtime<A>>>, HostError>,
) -> Result<MountedApp, HostError> {
    let canvas = config
        .canvas
        .find()
        .ok_or_else(|| HostError(config.canvas.missing()))?;
    web_host::start(Some(canvas), |proxy| {
        let wake = wake_handle(proxy.clone());
        let runtime = build(wake.clone())?;
        let mut host = Host::new(runtime, config, proxy, wake);
        host.embedded = true;
        Ok(host)
    })
}

/// Return `Some(new_title)` when `current` differs from `last_title`, updating `last_title`.
fn take_changed_title(last_title: &mut String, current: &str) -> Option<String> {
    if last_title.as_str() == current {
        None
    } else {
        *last_title = current.to_owned();
        Some(last_title.clone())
    }
}

/// Sleep until the next event, or also until a held wake is due. Never
/// `Poll`, and no timer while no wake is held.
fn wake_control_flow(sleep: Option<std::time::Duration>) -> ControlFlow {
    sleep.map_or(ControlFlow::Wait, ControlFlow::wait_duration)
}

fn wake_handle(proxy: HostProxy) -> WakeHandle {
    let proxy = SendProxy(proxy);
    WakeHandle::new(move || {
        // The app is gone after exit; a late wake is then ignored.
        let _ = proxy.send_wake();
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn run_native<A: Application>(
    config: HostConfig<A::Message>,
    build: impl FnOnce(WakeHandle, WindowControls) -> Result<Rc<RefCell<Runtime<A>>>, HostError>,
) -> Result<(), HostError> {
    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .map_err(|e| HostError(e.to_string()))?;
    let wake = wake_handle(event_loop.create_proxy());
    let controls = WindowControls {
        proxy: event_loop.create_proxy(),
    };
    let runtime = build(wake.clone(), controls)?;
    #[cfg(target_os = "macos")]
    let file_open = if config.file_open.is_some() {
        let proxy = event_loop.create_proxy();
        Some(macos_file_open::MacFileOpen::install(move |paths| {
            let _ = proxy.send_event(UserEvent::MacFileOpen(FileOpenRequest::System(paths)));
        })?)
    } else {
        None
    };
    #[cfg(feature = "devtools")]
    if let Some(level_raw) = std::env::var_os("SURFACE_LOG") {
        let level_str = level_raw.to_string_lossy();
        if let Ok(level) = level_str.parse::<log::LevelFilter>() {
            let _ = surface_app::trace::install_logger(level);
        }
    }
    #[cfg(feature = "devtools")]
    let trace = trace_file::TraceFile::from_env_value(std::env::var_os(trace_file::ENV))
        .map_err(HostError)?;
    #[cfg(feature = "devtools")]
    runtime.borrow_mut().set_trace_clock(Box::new(|| {
        let clock = trace_file::TraceClock::now();
        Box::new(move || clock.now_ms())
    }));
    #[cfg(feature = "devtools")]
    if let Some(trace) = &trace {
        eprintln!("Surface trace: writing {}", trace.path().display());
        runtime
            .borrow_mut()
            .attach_trace(surface_app::trace::Recorder::new(trace.recorder_clock()));
    }
    #[cfg(not(target_os = "macos"))]
    if motion::reduced_motion_from_env() {
        runtime.borrow_mut().set_reduced_motion(true);
    }
    #[cfg(target_os = "macos")]
    if let Some(interval) = motion::mac_caret_blink_ms() {
        runtime
            .borrow_mut()
            .set_caret_blink_interval(Some(interval));
    }
    #[cfg(target_os = "macos")]
    let mac_display_options = {
        let proxy = event_loop.create_proxy();
        let watch = motion::MacDisplayOptionsWatch::new(move || {
            let _ = proxy.send_event(UserEvent::MacDisplayOptionsChanged);
        });
        motion::refresh_display_options(&mut runtime.borrow_mut());
        watch
    };
    let mut host = Host::new(
        runtime,
        config,
        event_loop.create_proxy(),
        wake,
        #[cfg(target_os = "macos")]
        file_open,
        #[cfg(feature = "devtools")]
        trace,
        #[cfg(target_os = "macos")]
        mac_display_options,
    );
    let result = event_loop.run_app(&mut host);
    // Close the window before the app cleanup runs in `Drop`, so a slow
    // child stop or worker join does not freeze a visible window. This
    // runs on the `Err` path too, before `?` drops the runtime.
    let window = host.window.as_ref().map(Arc::downgrade);
    #[cfg(feature = "devtools")]
    if let Some(server) = &host.devtools {
        let next_seq = host
            .runtime
            .borrow()
            .trace()
            .map_or(0, surface_app::trace::Recorder::next_seq);
        if let Ok(mut hub) = server.hub().lock() {
            hub.notify_closed(next_seq);
        }
    }
    #[cfg(feature = "devtools")]
    if let Some(trace) = &mut host.trace {
        if let Some(recorder) = host.runtime.borrow().trace() {
            trace.drain(recorder);
        }
        trace.finish();
    }
    host.gpu = None;
    #[cfg(target_os = "macos")]
    if let Some(mut file_open) = host.file_open.take() {
        file_open.unwatch_drops();
    }
    #[cfg(all(target_os = "macos", feature = "macos-accessibility"))]
    {
        host.accessibility_adapter = None;
    }
    host.window = None;
    if let Some(window) = window {
        let state = if window.strong_count() == 0 { 1 } else { 2 };
        WINDOW_RELEASED.store(state, std::sync::atomic::Ordering::SeqCst);
    }
    result.map_err(|e| HostError(e.to_string()))?;
    if let Some(error) = host.error {
        return Err(error);
    }
    if let Some(expected) = host.config.options.close_after_frames {
        if host.frames < expected {
            return Err(HostError(format!(
                "smoke run closed after {} of {expected} frames",
                host.frames
            )));
        }
        eprintln!("Surface smoke: presented {} native GPU frames", host.frames);
    }
    Ok(())
}

#[cfg(test)]
mod title_tests {
    use super::take_changed_title;
    use surface::{Node, Role};
    use surface_app::{Application, Runtime, View};

    struct DynamicTitleApp {
        title: String,
    }

    impl Application for DynamicTitleApp {
        type Message = String;

        fn title(&self) -> &str {
            &self.title
        }

        fn update(&mut self, next: String) {
            self.title = next;
        }

        fn wake(&mut self) {
            self.title = "Woken Title".to_owned();
        }

        fn view(&self) -> View<String> {
            View::new(Node::new(Role::Window, &self.title))
        }
    }

    #[test]
    fn dynamic_title_updates_only_when_app_title_changes() {
        let mut rt = Runtime::new(DynamicTitleApp {
            title: "Initial".to_owned(),
        })
        .unwrap();
        let mut last_title = rt.app().title().to_owned();

        assert_eq!(take_changed_title(&mut last_title, rt.app().title()), None);

        rt.apply("Terminal — zsh".to_owned()).unwrap();
        assert_eq!(
            take_changed_title(&mut last_title, rt.app().title()).as_deref(),
            Some("Terminal — zsh")
        );
        assert_eq!(take_changed_title(&mut last_title, rt.app().title()), None);

        rt.wake().unwrap();
        assert_eq!(
            take_changed_title(&mut last_title, rt.app().title()).as_deref(),
            Some("Woken Title")
        );
        assert_eq!(take_changed_title(&mut last_title, rt.app().title()), None);
    }
}
