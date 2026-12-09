use std::cell::Cell;
use surface::{DomError, Node, Role, Style, TextMeasurer};
use surface_app::{AppError, Appearance, Application, Runtime, View};

#[derive(Default)]
struct App {
    dark: bool,
    seen: Vec<Appearance>,
    views: Cell<usize>,
    // The dark view repeats a stable ID while this is set.
    broken_dark: Cell<bool>,
}

impl Application for App {
    type Message = ();

    fn update(&mut self, _: ()) {}

    fn appearance_changed(&mut self, appearance: Appearance) -> bool {
        self.seen.push(appearance);
        let dark = appearance == Appearance::Dark;
        let changed = self.dark != dark;
        self.dark = dark;
        changed
    }

    fn view(&self) -> View<()> {
        self.views.set(self.views.get() + 1);
        let name = if self.dark { "Dark" } else { "Light" };
        let button =
            |id: &str| View::new(Node::new(Role::Button, "Keep").id(id).text("Keep")).on_press(());
        let second = if self.dark && self.broken_dark.get() {
            "keep"
        } else {
            "other"
        };
        View::new(
            Node::new(Role::Window, name)
                .id("root")
                .styled(Style::column()),
        )
        .children([button("keep"), button(second)])
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size / 2., size * 1.5)
    }
}

fn root_name(runtime: &Runtime<App>) -> String {
    let dom = runtime.dom();
    dom.get(dom.root()).unwrap().name().to_owned()
}

#[test]
fn the_default_hook_ignores_the_appearance() {
    struct Plain;
    impl Application for Plain {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Plain"))
        }
    }
    let mut runtime = Runtime::new(Plain).unwrap();
    assert!(!runtime.appearance_changed(Appearance::Dark).unwrap());
    assert!(!runtime.appearance_changed(Appearance::Light).unwrap());
}

#[test]
fn the_view_is_rebuilt_only_when_the_app_asks() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(200., 200., &mut Metrics).unwrap();
    assert!(runtime.activate("keep").unwrap());
    assert_eq!(runtime.focused(), Some("keep"));
    let views = runtime.app().views.get();

    assert!(!runtime.appearance_changed(Appearance::Light).unwrap());
    assert_eq!(runtime.app().views.get(), views);
    assert_eq!(root_name(&runtime), "Light");

    assert!(runtime.appearance_changed(Appearance::Dark).unwrap());
    assert_eq!(runtime.app().views.get(), views + 1);
    assert_eq!(root_name(&runtime), "Dark");
    assert_eq!(runtime.focused(), Some("keep"));

    // The same value again reaches the app, which keeps its view.
    assert!(!runtime.appearance_changed(Appearance::Dark).unwrap());
    assert_eq!(runtime.app().views.get(), views + 1);
    assert_eq!(
        runtime.app().seen,
        [Appearance::Light, Appearance::Dark, Appearance::Dark]
    );
}

#[test]
fn a_failed_rebuild_keeps_the_view_and_is_tried_again() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.app().broken_dark.set(true);

    let failed = runtime.appearance_changed(Appearance::Dark);
    assert!(matches!(failed, Err(AppError::Dom(DomError::DuplicateId(id))) if id == "keep"));
    assert_eq!(root_name(&runtime), "Light");

    // The app already holds the dark state and reports no change, but the
    // rebuild it asked for is still owed.
    runtime.app().broken_dark.set(false);
    assert!(runtime.appearance_changed(Appearance::Dark).unwrap());
    assert_eq!(root_name(&runtime), "Dark");
    assert!(!runtime.appearance_changed(Appearance::Dark).unwrap());
}
