use crate::Options;
#[cfg(not(target_os = "macos"))]
use std::marker::PhantomData;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::rc::Rc;
use std::sync::Arc;
pub use surface_wgpu::RasterCacheLimits;
use surface_wgpu::TextSystem;

#[derive(Clone)]
enum AppFont {
    Bytes(Arc<Vec<u8>>),
    #[cfg(not(target_arch = "wasm32"))]
    File(PathBuf),
}

/// Application fonts that a host adds to each text system it builds.
#[derive(Clone, Default)]
pub(crate) struct AppFonts(Vec<AppFont>);

impl AppFonts {
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    pub(crate) fn new(fonts: impl IntoIterator<Item = Vec<u8>>) -> Self {
        Self(
            fonts
                .into_iter()
                .map(|bytes| AppFont::Bytes(Arc::new(bytes)))
                .collect(),
        )
    }

    /// Add the fonts in registration order. Layout and painting both read
    /// `text`, so they resolve a named family to the same face.
    pub(crate) fn install(&self, text: &mut TextSystem) {
        for font in &self.0 {
            match font {
                AppFont::Bytes(bytes) => text.add_shared_font(bytes.clone()),
                #[cfg(not(target_arch = "wasm32"))]
                AppFont::File(path) => {
                    let _ = text.add_font_file(path);
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
type StartHandler = Box<dyn FnOnce(Result<(), crate::HostError>)>;

/// Optional host capabilities. Existing runners use the default settings.
pub struct HostConfig<M> {
    pub(crate) options: Options,
    pub(crate) raster_cache: RasterCacheLimits,
    pub(crate) fonts: AppFonts,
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
    pub(crate) option_as_meta: OptionAsMeta,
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
            fonts: AppFonts::default(),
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
            option_as_meta: OptionAsMeta::None,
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

    /// Register an application font from the bytes of a TrueType or OpenType
    /// file or collection. Call it once for each file.
    ///
    /// The host adds the font to the text system before the first frame, on
    /// the native and the web host. Text then selects it with
    /// `Style::font_family(FontFamily::Named(..))` and the family name that
    /// the font file declares. Layout and painting use the same face. See
    /// `TextSystem::add_font` for how a face joins the font database. Without
    /// the `bundled-fonts` feature the first usable font registered is the
    /// default family, so register that one first.
    ///
    /// A font belongs to the app that this config starts. An app from
    /// `mount` gets it too, but a second app, or the same app mounted again
    /// after an unmount, needs its own config with its own `with_font` calls.
    pub fn with_font(mut self, bytes: Vec<u8>) -> Self {
        self.fonts.0.push(AppFont::Bytes(Arc::new(bytes)));
        self
    }

    /// Register an application or system fallback font file from disk.
    ///
    /// The file is loaded lazily via `TextSystem::add_font_file` (zero-copy
    /// memory mapping) when the host creates its text system; missing or
    /// unreadable files are ignored gracefully.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_font_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.fonts.0.push(AppFont::File(path.into()));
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

    /// Treat both Option keys as Meta, for example for a terminal. Native
    /// macOS only. The default is off, and Option then types accented and
    /// special characters.
    ///
    /// With it on, Option+b reaches `View::on_key` as `Character("b")` with
    /// `alt`, and no Option chord with a character or Space types text into a
    /// field. That includes dead keys such as Option+e. Option with a named
    /// key, such as an arrow, works as before. Under a non-Latin input source
    /// the handler gets the ASCII character of the key.
    #[cfg(target_os = "macos")]
    pub fn with_option_as_meta(mut self) -> Self {
        self.option_as_meta = OptionAsMeta::Both;
        self
    }

    /// Treat only the left Option key as Meta while keeping the right Option
    /// key on the macOS keyboard layout for accented and special characters.
    /// Native macOS only.
    #[cfg(target_os = "macos")]
    pub fn with_left_option_as_meta(mut self) -> Self {
        self.option_as_meta = OptionAsMeta::OnlyLeft;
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum OptionAsMeta {
    #[default]
    None,
    OnlyLeft,
    Both,
}

#[cfg(target_os = "macos")]
impl OptionAsMeta {
    pub(crate) fn is_active(self, left_alt_pressed: bool) -> bool {
        match self {
            Self::None => false,
            Self::OnlyLeft => left_alt_pressed,
            Self::Both => true,
        }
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
    fn option_is_meta_only_when_the_app_asks() {
        let config = HostConfig::<()>::new(Options::default());
        assert_eq!(config.option_as_meta, OptionAsMeta::None);
        assert!(!config.option_as_meta.is_active(true));
        assert!(!config.option_as_meta.is_active(false));

        let both = HostConfig::<()>::new(Options::default()).with_option_as_meta();
        assert_eq!(both.option_as_meta, OptionAsMeta::Both);
        assert!(both.option_as_meta.is_active(true));
        assert!(both.option_as_meta.is_active(false));

        let left = HostConfig::<()>::new(Options::default()).with_left_option_as_meta();
        assert_eq!(left.option_as_meta, OptionAsMeta::OnlyLeft);
        assert!(left.option_as_meta.is_active(true));
        assert!(!left.option_as_meta.is_active(false));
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

#[cfg(test)]
mod font_tests {
    use super::*;
    use surface::{Align, FontFamily, Node, PaintOp, Role, Style};
    #[cfg(feature = "bundled-fonts")]
    use surface::{TextMeasurer, TextStyle};
    use surface_app::{Application, Runtime, View};

    const FAMILY: &str = "Tuffz";

    /// A copy of the bundled Tuffy font under the family name `Tuffz`, with
    /// half the units per em, so every glyph is twice as wide. It is built in
    /// memory for this test only.
    fn wide_font() -> Vec<u8> {
        let mut bytes = include_bytes!("../../surface-wgpu/assets/Tuffy.ttf").to_vec();
        let table = |bytes: &[u8], tag: &[u8; 4]| -> (usize, usize) {
            let count = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
            let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            (0..count)
                .map(|i| 12 + 16 * i)
                .find(|record| &bytes[*record..*record + 4] == tag)
                .map(|record| (word(record + 8) as usize, word(record + 12) as usize))
                .expect("font table")
        };
        let (head, _) = table(&bytes, b"head");
        let units = u16::from_be_bytes([bytes[head + 18], bytes[head + 19]]);
        bytes[head + 18..head + 20].copy_from_slice(&(units / 2).to_be_bytes());
        // The name table stores the family as single-byte and as UTF-16BE text.
        let (name, len) = table(&bytes, b"name");
        let wide: Vec<u8> = b"Tuffy".iter().flat_map(|b| [0, *b]).collect();
        let mut renamed = 0;
        for at in name..name + len {
            if bytes[at..].starts_with(b"Tuffy") {
                bytes[at + 4] = b'z';
                renamed += 1;
            } else if bytes[at..].starts_with(&wide) {
                bytes[at + 9] = b'z';
                renamed += 1;
            }
        }
        assert!(renamed > 0, "the font names its family");
        bytes
    }

    struct Labels;

    impl Application for Labels {
        type Message = ();

        fn update(&mut self, (): ()) {}

        fn view(&self) -> View<()> {
            let label = |id: &str, family: FontFamily| {
                View::new(
                    Node::new(Role::Text, id)
                        .id(id)
                        .text("Surface")
                        .styled(Style::default().font_family(family)),
                )
            };
            View::new(Node::new(Role::Window, "Fonts").styled(Style::column().align(Align::Start)))
                .children([
                    label("default", FontFamily::Default),
                    label("named", FontFamily::Named(FAMILY.into())),
                ])
        }
    }

    /// The laid-out width of each label and the family its paint op carries.
    fn frame(text: &mut TextSystem) -> [(f32, FontFamily); 2] {
        let mut runtime = Runtime::new(Labels).unwrap();
        let list = runtime.render(640., 480., text).unwrap();
        ["default", "named"].map(|id| {
            let node = runtime.dom().by_id(id).unwrap();
            let bounds = runtime.computed().unwrap().nodes[node.index()].bounds;
            let family = list
                .ops
                .iter()
                .find_map(|op| match op {
                    PaintOp::StyledText { rect, style, .. } if rect.y == bounds.y => {
                        Some(style.family.clone())
                    }
                    _ => None,
                })
                .unwrap_or_default();
            (bounds.width, family)
        })
    }

    /// Each app on a page has its own config and text system, and `mount`
    /// consumes the config. So an app mounted again brings the fonts again.
    /// This checks the config and text system part. It does not run `mount`,
    /// which exists only on wasm32.
    #[test]
    fn each_config_gives_its_fonts_to_its_own_text_systems() {
        let app = || {
            let config = HostConfig::<()>::new(Options::default()).with_font(wide_font());
            let mut text = TextSystem::default();
            config.fonts.clone().install(&mut text);
            (config, text)
        };
        let named_width = |text: &mut TextSystem| frame(text)[1].0;

        let first = app();
        let (_second, mut second_text) = app();
        let expected = named_width(&mut second_text);
        assert!(expected > named_width(&mut TextSystem::default()) * 1.5);

        // Unmounting one app takes nothing from the other one.
        drop(first);
        assert_eq!(named_width(&mut second_text), expected);
        // The app mounted again resolves the family as before.
        let (_again, mut text) = app();
        assert_eq!(named_width(&mut text), expected);
    }

    #[cfg(not(feature = "bundled-fonts"))]
    #[test]
    fn without_bundled_fonts_the_first_registered_font_draws_default_text() {
        let mut empty = TextSystem::default();
        assert_eq!(frame(&mut empty).map(|(width, _)| width), [0., 0.]);

        let config = HostConfig::<()>::new(Options::default()).with_font(wide_font());
        let mut text = TextSystem::default();
        config.fonts.install(&mut text);
        let [(default, _), (named, family)] = frame(&mut text);
        assert!(named > 0.);
        assert_eq!(default, named, "the font is also the default family");
        assert_eq!(family, FontFamily::Named(FAMILY.into()));
    }

    #[cfg(feature = "bundled-fonts")]
    #[test]
    fn a_registered_font_is_resolved_by_name_and_changes_text_metrics() {
        // Without the font the name is unknown and shapes like the default.
        let mut bundled = TextSystem::default();
        let [(default, _), (unknown, _)] = frame(&mut bundled);
        assert_eq!(unknown, default);

        let config = HostConfig::<()>::new(Options::default()).with_font(wide_font());
        let mut text = TextSystem::default();
        config.fonts.install(&mut text);

        let [(still_default, _), (named, family)] = frame(&mut text);
        assert_eq!(still_default, default, "default text keeps its face");
        assert!(
            named > default * 1.5,
            "the named face is twice as wide: {named} vs {default}"
        );
        // The paint op carries the family. The renderer shapes the op with
        // the text system that measured it, so it gets the same face.
        assert_eq!(family, FontFamily::Named(FAMILY.into()));
        let style = TextStyle {
            family,
            ..TextStyle::new(16.)
        };
        assert_eq!(text.measure_text("Surface", &style, None).0, named);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn with_font_file_ignores_missing_files_and_loads_existing_ones() {
        let dir = std::env::temp_dir().join(format!("surface-font-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let font_path = dir.join("wide.ttf");
        std::fs::write(&font_path, wide_font()).unwrap();
        let missing_path = dir.join("does-not-exist.ttf");

        let config = HostConfig::<()>::new(Options::default())
            .with_font_file(&missing_path)
            .with_font_file(&font_path);
        let mut text = TextSystem::default();
        config.fonts.install(&mut text);

        let [(default, _), (named, family)] = frame(&mut text);
        assert_eq!(family, FontFamily::Named(FAMILY.into()));
        assert!(named > 0. && (default == named || named > default * 1.5));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn host_config_builders_store_raster_limits_window_size_titlebar_and_fonts() {
        let limits = RasterCacheLimits {
            entries: 16,
            bytes: 1024,
        };
        let cfg = HostConfig::<()>::new(Options::default())
            .with_raster_cache_limits(limits)
            .with_min_inner_size(640, 480);
        #[cfg(target_os = "macos")]
        let cfg = cfg.with_titlebar(TitlebarStyle::FullSizeContent);
        assert_eq!(cfg.raster_cache, limits);
        assert_eq!(cfg.min_inner_size, Some((640, 480)));
        #[cfg(target_os = "macos")]
        assert_eq!(cfg.titlebar, TitlebarStyle::FullSizeContent);

        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        {
            let fonts = AppFonts::new(vec![vec![1, 2, 3]]);
            assert_eq!(fonts.0.len(), 1);
        }
    }
}
