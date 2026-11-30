use crate::Options;
#[cfg(not(target_os = "macos"))]
use std::marker::PhantomData;
#[cfg(target_os = "macos")]
use std::{path::PathBuf, rc::Rc};
pub use surface_wgpu::RasterCacheLimits;

/// Optional host capabilities. Existing runners use the default settings.
pub struct HostConfig<M> {
    pub(crate) options: Options,
    pub(crate) raster_cache: RasterCacheLimits,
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
