//! Exactly the same state and view are used on desktop and the web.
use surface::{Length, Node, Role, Style};
use surface_app::{Application, View};
use surface_material::Theme;

#[cfg(target_arch = "wasm32")]
type Action = Box<dyn FnOnce()>;
// A browser test sets this to run code inside the app's `wake`.
#[cfg(target_arch = "wasm32")]
thread_local! {static ON_WAKE: std::cell::RefCell<Option<Action>> = const { std::cell::RefCell::new(None) };}
// Text written from outside the event loop (a browser timer). `wake` reads it.
#[cfg(target_arch = "wasm32")]
thread_local! {static MAILBOX: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };}

#[derive(Default)]
pub struct Showcase {
    pub count: u32,
    pub dark: bool,
    pub name: String,
    pub scroll_name: String,
}
#[derive(Clone)]
pub enum Message {
    Increment,
    Reset,
    ToggleTheme,
    Name(String),
    ScrollName(String),
    Noop,
}
impl Application for Showcase {
    type Message = Message;
    fn title(&self) -> &str {
        "Surface · Material showcase"
    }
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.count = self.count.saturating_add(1),
            Message::Reset => self.count = 0,
            Message::ToggleTheme => self.dark = !self.dark,
            Message::Name(name) => self.name = name,
            Message::ScrollName(name) => self.scroll_name = name,
            Message::Noop => {}
        }
    }
    fn wake(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(text) = MAILBOX.with(|slot| slot.borrow_mut().take()) {
            self.name = text;
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(action) = ON_WAKE.with(|slot| slot.borrow_mut().take()) {
            action();
        }
    }
    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        theme.page([
            theme.heading("title", "Surface"),
            theme.text("subtitle", "One Rust app. Desktop GPU and WebGPU."),
            theme.card(
                "counter-card",
                [
                    theme.heading("counter", format!("{}", self.count)),
                    theme.text(
                        "counter-label",
                        "State lives in Rust. The view is a function of that state.",
                    ),
                    theme.row([
                        theme.button("increment", "Add one", Message::Increment),
                        theme.tonal_button("reset", "Reset", Message::Reset),
                        theme.disabled_button("disabled", "Disabled", Message::Increment),
                    ]),
                ],
            ),
            theme.card(
                "profile-card",
                [
                    theme.text("name-label", "Your name"),
                    theme.text_field("name", "Your name", &self.name, Message::Name),
                    theme.text(
                        "greeting",
                        if self.name.is_empty() {
                            "Hello, Rust.".to_owned()
                        } else {
                            format!("Hello, {}.", self.name)
                        },
                    ),
                    theme.checkbox("dark-mode", "Dark theme", self.dark, Message::ToggleTheme),
                ],
            ),
            View::new(
                Node::new(Role::Group, "Scroll fixture")
                    .id("scroll-fixture")
                    .styled(Style::column().height(Length::Px(160.)).clip(true)),
            )
            .vertical_touch_scroll()
            .children([
                theme.tonal_button("scroll-first", "Scroll first", Message::Noop),
                View::new(
                    Node::new(Role::Group, "Scroll spacer")
                        .styled(Style::default().height(Length::Px(320.))),
                ),
                theme.text_field(
                    "scroll-name",
                    "Scroll name",
                    &self.scroll_name,
                    Message::ScrollName,
                ),
            ]),
            theme.text(
                "footer",
                "Use Tab to move focus. Press Enter or Space to activate a control.",
            ),
        ])
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use std::{
        cell::RefCell,
        rc::{Rc, Weak},
    };
    use surface_app::Runtime;
    use surface_platform::{HostConfig, HostError, MountedApp, WakeHandle};
    use wasm_bindgen::prelude::*;
    use web_sys::HtmlCanvasElement;
    thread_local! {static APP:RefCell<Option<Rc<RefCell<Runtime<Showcase>>>>>=const{RefCell::new(None)};}
    thread_local! {static WAKE:RefCell<Option<WakeHandle>>=const{RefCell::new(None)};}
    #[wasm_bindgen(start)]
    pub fn start() -> Result<(), JsValue> {
        console_error_panic_hook::set_once();
        // A page without the default canvas mounts apps itself.
        let has_canvas = web_sys::window()
            .and_then(|window| window.document())
            .is_some_and(|document| document.get_element_by_id("surface").is_some());
        if !has_canvas {
            return Ok(());
        }
        surface_platform::run_with_wake(Default::default(), |wake| {
            let runtime = Rc::new(RefCell::new(
                Runtime::new(Showcase::default())
                    .map_err(|e| surface_platform::HostError::new(e.to_string()))?,
            ));
            APP.with(|slot| *slot.borrow_mut() = Some(runtime.clone()));
            WAKE.with(|slot| *slot.borrow_mut() = Some(wake));
            Ok(runtime)
        })
        .map_err(|e| JsValue::from_str(&e.to_string()))
    }
    /// Browser-test hook: a JS timer writes state outside input dispatch,
    /// then wakes the host. The name field shows the text after `wake`.
    #[wasm_bindgen]
    pub fn write_from_timer(text: String) {
        MAILBOX.with(|slot| *slot.borrow_mut() = Some(text));
        WAKE.with(|slot| slot.borrow().as_ref().expect("app started").wake());
    }
    /// Example diagnostics for browser smoke tests; the framework needs no JS UI.
    #[wasm_bindgen]
    pub fn export_dom() -> Result<String, JsValue> {
        page_app().export_dom()
    }
    #[wasm_bindgen]
    pub fn inspect() -> String {
        page_app().inspect()
    }
    #[wasm_bindgen]
    pub fn control_bounds(id: &str) -> Vec<f32> {
        page_app().control_bounds(id)
    }
    #[wasm_bindgen]
    pub fn editing_state() -> Vec<String> {
        page_app().editing_state()
    }
    #[wasm_bindgen]
    pub fn input_caret() -> Vec<f32> {
        page_app().input_caret()
    }

    fn page_app() -> Diagnostics {
        APP.with(|app| Diagnostics(app.borrow().clone().expect("app started")))
    }

    struct Diagnostics(Rc<RefCell<Runtime<Showcase>>>);

    impl Diagnostics {
        fn export_dom(&self) -> Result<String, JsValue> {
            self.0
                .borrow()
                .export_dom()
                .map_err(|error| JsValue::from_str(&error.to_string()))
        }
        fn inspect(&self) -> String {
            let runtime = self.0.borrow();
            let state = runtime.app();
            format!(
                "count={};dark={};name={};nodes={};focused={}",
                state.count,
                state.dark,
                state.name,
                runtime.dom().len(),
                runtime.focused().unwrap_or("")
            )
        }
        fn control_bounds(&self, id: &str) -> Vec<f32> {
            let runtime = self.0.borrow();
            let Some(node) = runtime.dom().by_id(id) else {
                return vec![];
            };
            let Some(computed) = runtime.computed() else {
                return vec![];
            };
            let r = computed.nodes[node.index()].bounds;
            vec![r.x, r.y, r.width, r.height]
        }
        fn editing_state(&self) -> Vec<String> {
            let runtime = self.0.borrow();
            runtime
                .editor("name")
                .map(|e| {
                    vec![
                        e.value().to_owned(),
                        e.display_value(),
                        e.selection().anchor.to_string(),
                        e.selection().cursor.to_string(),
                        e.is_composing().to_string(),
                    ]
                })
                .unwrap_or_default()
        }
        fn input_caret(&self) -> Vec<f32> {
            let runtime = self.0.borrow();
            runtime
                .input_snapshot()
                .and_then(|s| s.caret)
                .map(|r| vec![r.x, r.y, r.width, r.height])
                .unwrap_or_default()
        }
    }

    /// A showcase in a page that other code owns. See `web/embed.html`.
    #[wasm_bindgen]
    pub struct Embedded {
        app: Rc<MountedApp>,
        // Weak: a strong reference would keep the state after `unmount`.
        runtime: Weak<RefCell<Runtime<Showcase>>>,
        wake: WakeHandle,
    }

    /// Mount a showcase on the page's own canvas. `on_start` gets one
    /// argument: undefined when the first frame is drawn, or an error text.
    #[wasm_bindgen]
    pub fn mount(
        canvas: HtmlCanvasElement,
        status_id: String,
        on_start: js_sys::Function,
    ) -> Result<Embedded, JsValue> {
        let config = HostConfig::new(Default::default())
            .with_canvas(canvas)
            .with_status_id(status_id)
            .with_on_start(move |result| {
                let error = result.err().map(|error| error.to_string().into());
                let _ = on_start.call1(&JsValue::NULL, &error.unwrap_or(JsValue::UNDEFINED));
            });
        mount_with(config)
    }

    /// Mount a showcase on the canvas with this id, without a status element.
    #[wasm_bindgen]
    pub fn mount_by_id(canvas_id: String) -> Result<Embedded, JsValue> {
        let config = HostConfig::new(Default::default())
            .with_canvas_id(canvas_id)
            .without_status();
        mount_with(config)
    }

    fn mount_with(config: HostConfig<Message>) -> Result<Embedded, JsValue> {
        let mut built = None;
        let app = surface_platform::mount(config, |wake| {
            let runtime = Rc::new(RefCell::new(
                Runtime::new(Showcase::default()).map_err(|e| HostError::new(e.to_string()))?,
            ));
            built = Some((Rc::downgrade(&runtime), wake));
            Ok(runtime)
        })
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let (runtime, wake) = built.expect("a mounted app was built");
        Ok(Embedded {
            app: Rc::new(app),
            runtime,
            wake,
        })
    }

    #[wasm_bindgen]
    impl Embedded {
        pub fn unmount(&self) {
            self.app.unmount();
        }
        pub fn is_mounted(&self) -> bool {
            self.app.is_mounted()
        }
        /// Browser-test hook: wake the app, as a timer or a socket does.
        pub fn wake(&self) {
            self.wake.wake();
        }
        /// Browser-test hook: unmount from inside the app's own wake callback.
        pub fn unmount_from_app(&self) {
            let app = self.app.clone();
            ON_WAKE.with(|slot| *slot.borrow_mut() = Some(Box::new(move || app.unmount())));
            self.wake.wake();
        }
        /// False when the app state was dropped.
        pub fn has_state(&self) -> bool {
            self.runtime.strong_count() > 0
        }
        pub fn inspect(&self) -> Option<String> {
            Some(self.diagnostics()?.inspect())
        }
        pub fn control_bounds(&self, id: &str) -> Vec<f32> {
            self.diagnostics()
                .map(|app| app.control_bounds(id))
                .unwrap_or_default()
        }
        pub fn input_caret(&self) -> Vec<f32> {
            self.diagnostics()
                .map(|app| app.input_caret())
                .unwrap_or_default()
        }
        fn diagnostics(&self) -> Option<Diagnostics> {
            self.runtime.upgrade().map(Diagnostics)
        }
    }
}
