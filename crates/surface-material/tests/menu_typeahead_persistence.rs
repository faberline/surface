//! Live runtime checks for the menu typeahead buffer and point-menu placement.
//!
//! Each typeahead focus message rebuilds the view. The 500 ms buffer must
//! survive that rebuild, and `Theme::menu_at` must flip at the window edge
//! without an explicit viewport.

use surface::{Rect, TextMeasurer, TextStyle};
use surface_app::{Application, Event, Key, KeyPress, Modifiers, Runtime, View};
use surface_material::{
    CommandMenuEntry, CommandMenuItem, Density, MenuAtOptions, MenuTypeahead, MenuTypeaheadItem,
    SelectMeasurement, SelectOption, SelectOptions, SharedMenuTypeahead, Theme,
};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, font_size: f32, _: Option<f32>) -> (f32, f32) {
        (
            (text.chars().count() as f32 * font_size * 0.6).max(1.),
            font_size * 1.4,
        )
    }
    fn measure_text(&mut self, text: &str, style: &TextStyle, _: Option<f32>) -> (f32, f32) {
        (
            (text.chars().count() as f32 * style.font_size * 0.6).max(1.),
            style.line_height.unwrap_or(style.font_size * 1.4),
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Open,
    Pick(&'static str),
    Focus(String),
    Dismiss,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// `command_menu_at_with_typeahead`, per-ID buffer.
    CommandAt,
    /// `command_menu_at`, focus-only per-ID buffer without a callback.
    CommandAtFocusOnly,
    /// `command_menu_at_with_typeahead_state`, caller-owned buffer.
    CommandAtState,
    /// Full trigger rectangle supplied by a separate view.
    TriggerOverlay,
    /// `menu_at` with caller-built item views.
    MenuAt,
    MenuAtState,
    /// `select_with_typeahead`.
    Select,
    /// `select`, focus-only per-ID buffer without a callback.
    SelectFocusOnly,
}

struct App {
    open: bool,
    viewport: bool,
    kind: Kind,
    position: (f32, f32),
    state: SharedMenuTypeahead,
    focus_messages: usize,
}

impl App {
    fn new(kind: Kind) -> Self {
        Self {
            open: false,
            viewport: true,
            kind,
            position: (100., 100.),
            state: MenuTypeahead::shared(),
            focus_messages: 0,
        }
    }
}

const ITEMS: [(&str, &str); 4] = [
    ("copy", "Copy"),
    ("duplicate", "Duplicate"),
    ("delete", "Delete"),
    ("edit", "Edit"),
];

impl Application for App {
    type Message = Msg;
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Open => self.open = true,
            Msg::Pick(_) | Msg::Dismiss => self.open = false,
            Msg::Focus(_) => self.focus_messages += 1,
        }
    }
    fn view(&self) -> View<Msg> {
        let t = Theme::dark().with_density(Density::Compact);
        let mut children = vec![t.button("trigger", "Open", Msg::Open)];
        if self.open && !matches!(self.kind, Kind::Select | Kind::SelectFocusOnly) {
            let mut options = MenuAtOptions::new("menu", "Actions", self.position)
                .with_restore_focus_to("trigger");
            if self.viewport {
                options = options.with_viewport(800., 600.);
            }
            let entries = || {
                ITEMS.map(|(id, label)| {
                    CommandMenuEntry::Item(CommandMenuItem {
                        id,
                        label,
                        leading_icon: None,
                        trailing_icon: None,
                        disabled: false,
                        on_press: Msg::Pick(id),
                    })
                })
            };
            let focus = |id: &str| Msg::Focus(id.to_owned());
            children.push(match self.kind {
                Kind::CommandAt => {
                    t.command_menu_at_with_typeahead(options, entries(), focus, Msg::Dismiss)
                }
                Kind::CommandAtFocusOnly => t.command_menu_at(options, entries(), Msg::Dismiss),
                Kind::CommandAtState => t.command_menu_at_with_typeahead_state(
                    options,
                    entries(),
                    &self.state,
                    focus,
                    Msg::Dismiss,
                ),
                Kind::TriggerOverlay => t.command_menu_overlay_with_typeahead_state(
                    options
                        .with_preferred_width(220.)
                        .with_density(Density::Standard),
                    surface_material::MenuAnchor::from_rect(
                        Rect::new(10., 5., 90., 30.),
                        Rect::new(0., 0., 320., 240.),
                    ),
                    entries(),
                    &self.state,
                    focus,
                    Msg::Dismiss,
                ),
                Kind::MenuAtState => t.menu_at_with_typeahead_state(
                    options,
                    ITEMS.map(|(id, label)| t.menu_item(id, label, false, Msg::Pick(id))),
                    &self.state,
                    Msg::Dismiss,
                ),
                Kind::MenuAt => t.menu_at_with_options(
                    options,
                    ITEMS.map(|(id, label)| t.menu_item(id, label, false, Msg::Pick(id))),
                    Msg::Dismiss,
                ),
                Kind::Select | Kind::SelectFocusOnly => unreachable!("select builds below"),
            });
        }
        if matches!(self.kind, Kind::Select | Kind::SelectFocusOnly) {
            let options = SelectOptions::new("sel", "Action").with_open(self.open);
            let anchor = surface_material::MenuAnchor {
                trigger: Rect::new(20., 60., 200., 56.),
                viewport: Rect::new(0., 0., 800., 600.),
            };
            let measurement = SelectMeasurement::new().with_anchor(anchor);
            let items = ITEMS.map(|(id, label)| SelectOption::new(id, label));
            children.push(if self.kind == Kind::Select {
                t.select_with_typeahead(
                    options,
                    items,
                    Msg::Open,
                    |_| Msg::Dismiss,
                    |id| Msg::Focus(id.to_owned()),
                    Msg::Dismiss,
                    &measurement,
                )
            } else {
                t.select(
                    options,
                    items,
                    Msg::Open,
                    |_| Msg::Dismiss,
                    Msg::Dismiss,
                    &measurement,
                )
            });
        }
        t.page(children)
    }
}

fn key(rt: &mut Runtime<App>, ch: &str) {
    rt.key(&KeyPress::new(
        Key::Character(ch.into()),
        Modifiers::default(),
    ))
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
}

fn bounds(rt: &Runtime<App>, id: &str) -> Rect {
    let n = rt.dom().by_id(id).unwrap();
    rt.computed().unwrap().nodes[n.index()].bounds
}

fn open(kind: Kind) -> Runtime<App> {
    let mut rt = Runtime::new(App::new(kind)).unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    rt.activate("trigger").unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert_eq!(rt.focused(), Some("copy"));
    rt
}

#[test]
fn shortcuts_do_not_extend_the_typeahead_deadline() {
    let items = ITEMS.map(|(id, label)| MenuTypeaheadItem {
        id,
        label,
        disabled: false,
    });
    let mut search = MenuTypeahead::default().with_timeout_ms(50);
    assert_eq!(search.timeout_ms(), 50);
    assert_eq!(search.push_char('D', 100, &items, None), Some("duplicate"));
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    for press in [
        KeyPress::new(
            Key::Character("c".into()),
            Modifiers {
                meta: true,
                ..Modifiers::default()
            },
        ),
        KeyPress::new(
            Key::Character("e".into()),
            Modifiers {
                alt: true,
                ..Modifiers::default()
            },
        ),
        KeyPress::new(Key::Home, shift),
        KeyPress::new(Key::End, shift),
        KeyPress::new(Key::Character("\n".into()), Modifiers::default()),
    ] {
        assert_eq!(search.handle_key(&press, 125, &items, None), None);
        assert_eq!(search.buffer(), "d");
    }
    assert!(search.is_active(150));
    assert!(!search.is_active(151));
    assert_eq!(search.push_char('e', 151, &items, None), Some("edit"));
    assert_eq!(search.push_char('z', 152, &items, None), None);
    assert_eq!(search.push_char('d', 204, &[], None), None);
}

#[test]
fn empty_context_menus_keep_escape_without_a_focus_target() {
    struct Menu {
        with_search: bool,
        open: bool,
    }
    impl Application for Menu {
        type Message = ();
        fn update(&mut self, _: ()) {
            self.open = false;
        }
        fn view(&self) -> View<()> {
            let theme = Theme::dark();
            let menu = self.open.then(|| {
                let options = MenuAtOptions::new("empty", "Actions", (6., 6.));
                if self.with_search {
                    theme.command_menu_at_with_typeahead(
                        options,
                        [],
                        |_| panic!("no entry to focus"),
                        (),
                    )
                } else {
                    theme.command_menu_at(options, [], ())
                }
            });
            theme.page(menu)
        }
    }
    for with_search in [false, true] {
        let mut rt = Runtime::new(Menu {
            with_search,
            open: true,
        })
        .unwrap();
        rt.render(320., 240., &mut Metrics).unwrap();
        assert!(rt.dom().by_id("empty").is_some());
        for key in [Key::Home, Key::End, Key::Character("a".into())] {
            rt.key(&KeyPress::new(key, Modifiers::default())).unwrap();
            assert!(rt.app().open);
        }
        assert!(rt.dispatch(Event::Cancel).unwrap());
        assert!(!rt.app().open);
        assert!(rt.dom().by_id("empty").is_none());
    }
}

#[test]
fn command_menu_at_multi_char_typeahead_survives_rerender() {
    let mut rt = open(Kind::CommandAt);
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));
    key(&mut rt, "e");
    assert_eq!(
        rt.focused(),
        Some("delete"),
        "500 ms buffer lost across rebuild"
    );
    assert_eq!(rt.app().focus_messages, 2);
}

#[test]
fn a_tall_overlay_uses_the_full_trigger_and_keeps_keyboard_state() {
    let mut rt = open(Kind::TriggerOverlay);
    // A point instead of the trigger would leave enough space to open to
    // its right. Keep the menu below the button and scroll its contents.
    let expected = Rect::new(10., 39., 220., 193.);
    assert_eq!(bounds(&rt, "menu"), expected);
    key(&mut rt, "d");
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("delete"));
    assert_eq!(bounds(&rt, "menu"), expected);
    let escape = surface_app::KeyStroke::new(Some(Key::Escape), Modifiers::default());
    let outcome = rt.key_stroke(&escape, || None).unwrap();
    assert!(matches!(
        outcome,
        surface_app::KeyOutcome::Dispatch(Event::Cancel)
    ));
    rt.dispatch(Event::Cancel).unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert_eq!(rt.focused(), Some("trigger"));
    assert!(rt.dom().by_id("menu").is_none());
}

#[test]
fn caller_owned_typeahead_state_survives_rerender() {
    let mut rt = open(Kind::CommandAtState);
    key(&mut rt, "d");
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("delete"));
    assert_eq!(rt.app().state.borrow().buffer(), "de");
}

#[test]
fn menu_at_item_views_get_persistent_typeahead() {
    let mut rt = open(Kind::MenuAt);
    // Compact (-2) scales `menu_item` from 48 dp to 40 dp.
    assert_eq!(bounds(&rt, "copy").height, 40.);
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("delete"));
}

#[test]
fn command_menu_at_without_callback_has_persistent_typeahead() {
    let mut rt = open(Kind::CommandAtFocusOnly);
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("delete"));
}

#[test]
fn host_clock_expires_the_buffer_after_500_ms() {
    let mut rt = Runtime::new(App::new(Kind::CommandAt)).unwrap();
    rt.set_time(1_000.);
    rt.render(800., 600., &mut Metrics).unwrap();
    rt.activate("trigger").unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));
    // 600 ms later the buffer has expired: "e" alone jumps to Edit.
    rt.set_time(1_600.);
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("edit"));
    // Within 500 ms, "d" then "e" is the prefix "de".
    rt.set_time(3_000.);
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));
    rt.set_time(3_200.);
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("delete"));
}

#[test]
fn closing_and_reopening_within_500_ms_resets_the_buffer() {
    let mut rt = Runtime::new(App::new(Kind::CommandAt)).unwrap();
    rt.set_time(1_000.);
    rt.render(800., 600., &mut Metrics).unwrap();
    rt.activate("trigger").unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));

    // Close with Cancel (Escape) and reopen 50 ms later: the stale "d" buffer must clear.
    rt.set_time(1_050.);
    rt.dispatch(Event::Cancel).unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert_eq!(rt.focused(), Some("trigger"));
    rt.set_time(1_100.);
    rt.activate("trigger").unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert_eq!(rt.focused(), Some("copy"));
    key(&mut rt, "e");
    assert_eq!(
        rt.focused(),
        Some("edit"),
        "reopened menu should not carry the closed session's buffer"
    );
}

#[test]
fn select_multi_char_typeahead_survives_rerender() {
    for kind in [Kind::Select, Kind::SelectFocusOnly] {
        let mut app = App::new(kind);
        app.open = true;
        let mut rt = Runtime::new(app).unwrap();
        rt.render(800., 600., &mut Metrics).unwrap();
        rt.render(800., 600., &mut Metrics).unwrap();
        assert_eq!(rt.focused(), Some("sel-option-copy"));
        key(&mut rt, "d");
        assert_eq!(rt.focused(), Some("sel-option-duplicate"));
        key(&mut rt, "e");
        assert_eq!(rt.focused(), Some("sel-option-delete"));
    }
}

#[test]
fn menu_at_without_viewport_flips_inside_the_runtime_viewport() {
    for kind in [Kind::CommandAt, Kind::MenuAt] {
        let mut app = App::new(kind);
        app.open = true;
        app.viewport = false;
        app.position = (790., 590.);
        let mut rt = Runtime::new(app).unwrap();
        rt.render(800., 600., &mut Metrics).unwrap();
        let r = bounds(&rt, "menu");
        assert!(
            r.x >= 8. && r.y >= 8. && r.x + r.width <= 792.01 && r.y + r.height <= 592.01,
            "menu overflows the 800x600 viewport: {r:?}"
        );
        // A resize rebuilds the view, so the menu follows the window.
        rt.render(400., 300., &mut Metrics).unwrap();
        let r = bounds(&rt, "menu");
        assert!(
            r.x + r.width <= 392.01 && r.y + r.height <= 292.01,
            "menu did not follow the resize: {r:?}"
        );
    }
}

#[test]
fn a_shared_buffer_on_caller_built_items_keeps_the_prefix_and_ignores_shortcuts() {
    let mut rt = open(Kind::MenuAtState);
    key(&mut rt, "d");
    assert_eq!(rt.focused(), Some("duplicate"));
    rt.key(&KeyPress::new(
        Key::Character("x".into()),
        Modifiers {
            meta: true,
            ..Modifiers::default()
        },
    ))
    .unwrap();
    assert_eq!(rt.app().state.borrow().buffer(), "d");
    rt.wake().unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    key(&mut rt, "e");
    assert_eq!(rt.focused(), Some("delete"));
    assert_eq!(rt.app().state.borrow().buffer(), "de");
    assert_eq!(rt.app().focus_messages, 0);
    assert!(rt.app().open);
    rt.dispatch(Event::Cancel).unwrap();
    assert_eq!(rt.focused(), Some("trigger"));
}
