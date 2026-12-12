use crate::Options;
#[cfg(not(target_os = "macos"))]
use std::marker::PhantomData;
#[cfg(target_os = "macos")]
use std::{path::PathBuf, rc::Rc};
pub use surface_wgpu::RasterCacheLimits;

#[cfg(target_arch = "wasm32")]
type StartHandler = Box<dyn FnOnce(Result<(), crate::HostError>)>;

/// Optional host capabilities. Existing runners use the default settings.
pub struct HostConfig<M> {
    pub(crate) options: Options,
    pub(crate) raster_cache: RasterCacheLimits,
    #[cfg(target_arch = "wasm32")]
    pub(crate) canvas: crate::web_dom::CanvasSource,
    #[cfg(target_arch = "wasm32")]
    pub(crate) status_id: Option<String>,
    #[cfg(target_arch = "wasm32")]
    pub(crate) started: Option<StartHandler>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) min_inner_size: Option<(u32, u32)>,
    #[cfg(target_os = "macos")]
    pub(crate) titlebar: TitlebarStyle,
    #[cfg(target_os = "macos")]
    pub(crate) native_layer: Option<crate::NativeLayerSlot>,
    #[cfg(target_os = "macos")]
    pub(crate) native_menus: Option<Vec<NativeMenu<M>>>,
    #[cfg(target_os = "macos")]
    pub(crate) file_open: Option<FileOpenHandler<M>>,
    #[cfg(not(target_os = "macos"))]
    message: PhantomData<fn() -> M>,
}

impl<M> HostConfig<M> {
    pub fn new(options: Options) -> Self {
        Self {
            options,
            raster_cache: RasterCacheLimits::default(),
            #[cfg(target_arch = "wasm32")]
            canvas: crate::web_dom::CanvasSource::Id("surface".to_owned()),
            #[cfg(target_arch = "wasm32")]
            status_id: Some("status".to_owned()),
            #[cfg(target_arch = "wasm32")]
            started: None,
            #[cfg(not(target_arch = "wasm32"))]
            min_inner_size: None,
            #[cfg(target_os = "macos")]
            titlebar: TitlebarStyle::Standard,
            #[cfg(target_os = "macos")]
            native_layer: None,
            #[cfg(target_os = "macos")]
            native_menus: None,
            #[cfg(target_os = "macos")]
            file_open: None,
            #[cfg(not(target_os = "macos"))]
            message: PhantomData,
        }
    }

    pub fn with_raster_cache_limits(mut self, limits: RasterCacheLimits) -> Self {
        self.raster_cache = limits;
        self
    }

    /// Call `handler` once: with `Ok` after the first frame is drawn, or with
    /// the error when the app cannot start, for example without WebGPU.
    ///
    /// The call always comes after `mount` has returned. It does not come
    /// when `mount` itself returns an error, or after an unmount. A canvas
    /// without a size draws no frame, so the call waits until it has one.
    #[cfg(target_arch = "wasm32")]
    pub fn with_on_start(
        mut self,
        handler: impl FnOnce(Result<(), crate::HostError>) + 'static,
    ) -> Self {
        self.started = Some(Box::new(handler));
        self
    }

    /// Draw into this canvas. The default is the element with id `surface`.
    #[cfg(target_arch = "wasm32")]
    pub fn with_canvas(mut self, canvas: web_sys::HtmlCanvasElement) -> Self {
        self.canvas = crate::web_dom::CanvasSource::Element(canvas);
        self
    }

    /// Draw into the canvas with this element id instead of `surface`.
    #[cfg(target_arch = "wasm32")]
    pub fn with_canvas_id(mut self, id: impl Into<String>) -> Self {
        self.canvas = crate::web_dom::CanvasSource::Id(id.into());
        self
    }

    /// Write "Ready" and error texts to the element with this id instead of
    /// `status`. A missing element is not an error.
    #[cfg(target_arch = "wasm32")]
    pub fn with_status_id(mut self, id: impl Into<String>) -> Self {
        self.status_id = Some(id.into());
        self
    }

    /// Write no status text. Use this when the page has its own element with
    /// id `status`.
    #[cfg(target_arch = "wasm32")]
    pub fn without_status(mut self) -> Self {
        self.status_id = None;
        self
    }

    /// Set the minimum content size in logical pixels.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_min_inner_size(mut self, width: u32, height: u32) -> Self {
        self.min_inner_size = Some((width, height));
        self
    }

    #[cfg(target_os = "macos")]
    pub fn with_titlebar(mut self, style: TitlebarStyle) -> Self {
        self.titlebar = style;
        self
    }

    #[cfg(target_os = "macos")]
    pub fn with_native_layer(mut self, slot: crate::NativeLayerSlot) -> Self {
        self.native_layer = Some(slot);
        self
    }

    /// Add application menus and route the standard Quit item through the app.
    /// An empty list enables just the Quit handling.
    #[cfg(target_os = "macos")]
    pub fn with_native_menus(mut self, menus: Vec<NativeMenu<M>>) -> Self {
        self.native_menus = Some(menus);
        self
    }

    /// Map Finder opens and window drops to application messages.
    #[cfg(target_os = "macos")]
    pub fn with_file_open_handler(
        mut self,
        handler: impl Fn(FileOpenRequest) -> Option<M> + 'static,
    ) -> Self {
        self.file_open = Some(Rc::new(handler));
        self
    }
}

#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlebarStyle {
    Standard,
    /// Hide the title text and let app content extend into the titlebar.
    FullSizeContent,
}

#[cfg(target_os = "macos")]
pub(crate) type FileOpenHandler<M> = Rc<dyn Fn(FileOpenRequest) -> Option<M>>;

#[cfg(target_os = "macos")]
pub(crate) fn dispatch_file_open<A: surface_app::Application>(
    runtime: &mut surface_app::Runtime<A>,
    handler: &FileOpenHandler<A::Message>,
    request: FileOpenRequest,
) -> Result<bool, surface_app::AppError> {
    let Some(message) = handler(request) else {
        return Ok(false);
    };
    runtime.apply(message)?;
    Ok(true)
}

#[cfg(target_os = "macos")]
#[derive(Clone, Debug, PartialEq)]
pub enum FileOpenRequest {
    System(Vec<PathBuf>),
    /// The drop point in logical pixels from the content area's top left.
    Drop {
        paths: Vec<PathBuf>,
        position: (f32, f32),
    },
}

#[cfg(target_os = "macos")]
pub struct NativeMenu<M> {
    pub title: String,
    pub items: Vec<NativeMenuItem<M>>,
}

#[cfg(target_os = "macos")]
pub struct NativeMenuItem<M> {
    pub title: String,
    pub message: M,
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use surface::{Node, Role};
    use surface_app::{Application, Runtime, View};

    #[derive(Default)]
    struct App(Vec<FileOpenRequest>);

    impl Application for App {
        type Message = FileOpenRequest;

        fn update(&mut self, request: FileOpenRequest) {
            self.0.push(request);
        }

        fn view(&self) -> View<Self::Message> {
            View::new(Node::new(Role::Window, "Files"))
        }
    }

    #[test]
    fn file_requests_reach_update_in_order_with_the_drop_point() {
        let config = HostConfig::new(Options::default()).with_file_open_handler(Some);
        let handler = config.file_open.unwrap();
        let mut runtime = Runtime::new(App::default()).unwrap();
        let system = FileOpenRequest::System(vec!["before launch.mov".into()]);
        let drop = FileOpenRequest::Drop {
            paths: vec!["first.mov".into(), "second.mov".into()],
            position: (137., 88.),
        };

        assert!(dispatch_file_open(&mut runtime, &handler, system.clone()).unwrap());
        assert!(dispatch_file_open(&mut runtime, &handler, drop.clone()).unwrap());
        assert_eq!(runtime.app().0, vec![system, drop]);
    }
}
