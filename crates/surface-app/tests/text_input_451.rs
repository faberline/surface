//! Password fields, input hints, caret blink and multi-click selection (#451).
use surface::{
    DisplayList, InputMode, Length, Node, PaintOp, PasswordMode, Rect, Role, Style, TextInputHints,
    TextMeasurer,
};
use surface_app::{
    Application, Event, ImeEvent, Modifiers, PointerButton, PointerInput, PointerPhase, Runtime,
    TextOptions, View,
};

/// Every char is 10 px wide.
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * 10., 20.)
    }
}

struct App {
    value: String,
    hints: TextInputHints,
    multiline: bool,
    disabled: bool,
}
impl App {
    fn new(value: &str) -> Self {
        Self {
            value: value.into(),
            hints: TextInputHints::new(),
            multiline: false,
            disabled: false,
        }
    }
    fn password(value: &str, mode: PasswordMode) -> Self {
        Self {
            hints: TextInputHints::new().password(mode),
            ..Self::new(value)
        }
    }
}
impl Application for App {
    type Message = String;
    fn update(&mut self, value: String) {
        self.value = value;
    }
    fn view(&self) -> View<String> {
        View::new(Node::new(Role::Window, "")).children([View::new(
            Node::new(Role::TextInput, "Field")
                .id("field")
                .text(&self.value)
                .disabled(self.disabled)
                .text_input_hints(self.hints.clone())
                // Room for three 24 px lines.
                .styled(Style::default().padding(10.).height(Length::Px(100.))),
        )
        .text_options(TextOptions {
            multiline: self.multiline,
            ..TextOptions::default()
        })
        .on_input(|value| value)])
    }
}

fn render(runtime: &mut Runtime<App>) -> DisplayList {
    runtime.render(800., 200., &mut Metrics).unwrap()
}

fn start(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    runtime
}

fn painted_text(paint: &DisplayList) -> String {
    format!("{:?}", paint.ops)
}

/// The window position of the middle of the `index`th char of the first line.
fn middle(index: usize, line: usize) -> (f32, f32) {
    (10. + index as f32 * 10. + 4., 10. + line as f32 * 20. + 10.)
}

fn press(runtime: &mut Runtime<App>, position: (f32, f32), click_count: u8) {
    for (phase, click_count) in [(PointerPhase::Down, click_count), (PointerPhase::Up, 0)] {
        runtime
            .dispatch_pointer_input(PointerInput {
                phase,
                button: Some(PointerButton::Primary),
                position,
                bounds: Rect::default(),
                modifiers: Modifiers::default(),
                click_count,
            })
            .unwrap();
        render(runtime);
    }
}

fn down_and_drag(runtime: &mut Runtime<App>, from: (f32, f32), to: (f32, f32), count: u8) {
    runtime.set_click_count(count);
    runtime
        .dispatch(Event::PointerDown {
            x: from.0,
            y: from.1,
        })
        .unwrap();
    render(runtime);
    runtime
        .dispatch(Event::PointerMove { x: to.0, y: to.1 })
        .unwrap();
    render(runtime);
}

#[test]
fn hidden_password_paints_dots_and_keeps_the_value_out_of_the_dom() {
    let mut runtime = start(App::password("s3cret", PasswordMode::Hidden));
    press(&mut runtime, middle(0, 0), 1);
    let paint = render(&mut runtime);
    assert!(painted_text(&paint).contains("••••••"));
    assert!(!painted_text(&paint).contains("s3cret"));
    let id = runtime.dom().by_id("field").unwrap();
    assert_eq!(
        runtime.dom().get(id).unwrap().text_value(),
        Some("••••••")
    );
    assert_eq!(runtime.editor("field").unwrap().value(), "s3cret");
}

#[test]
fn password_counts_one_dot_for_each_cjk_and_emoji_grapheme() {
    let mut runtime = start(App::password("密👨‍👩‍👧é", PasswordMode::Hidden));
    press(&mut runtime, (700., 20.), 1);
    assert!(painted_text(&render(&mut runtime)).contains("\"•••\""));
    // The caret stays on grapheme boundaries of the real value.
    assert_eq!(
        runtime.editor("field").unwrap().selection().cursor,
        "密👨‍👩‍👧é".len()
    );
    press(&mut runtime, (middle(0, 0).0 + 2., 20.), 1);
    assert_eq!(
        runtime.editor("field").unwrap().selection().cursor,
        "密".len(),
        "the right half of the first dot puts the caret after it"
    );
}

#[test]
fn typing_and_composing_in_a_password_field_stay_hidden() {
    let mut runtime = start(App::password("ab", PasswordMode::Hidden));
    press(&mut runtime, (700., 20.), 1);
    runtime.dispatch(Event::Text("c".into())).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
    let paint = render(&mut runtime);
    assert!(painted_text(&paint).contains("••••"));
    assert!(!painted_text(&paint).contains('ㄓ'));
    assert_eq!(runtime.app().value, "abc");
}

#[test]
fn password_never_copies_or_cuts_and_a_shown_password_paints_its_value() {
    for mode in [PasswordMode::Hidden, PasswordMode::Shown] {
        let mut runtime = start(App::password("s3cret", mode));
        press(&mut runtime, middle(1, 0), 3);
        assert_eq!(
            runtime.editor("field").unwrap().selection().range(),
            0..6,
            "{mode:?}"
        );
        assert_eq!(runtime.selected_text(), None, "{mode:?}");
        assert!(!runtime.cut_selection().unwrap(), "{mode:?}");
        assert_eq!(runtime.app().value, "s3cret", "{mode:?}");
        let text = painted_text(&render(&mut runtime));
        assert_eq!(text.contains("s3cret"), mode == PasswordMode::Shown);
    }
}

#[test]
fn a_disabled_hidden_password_is_masked_too() {
    let runtime = start(App {
        disabled: true,
        ..App::password("s3cret", PasswordMode::Hidden)
    });
    let id = runtime.dom().by_id("field").unwrap();
    assert_eq!(
        runtime.dom().get(id).unwrap().text_value(),
        Some("••••••")
    );
}

#[test]
fn the_focused_field_reports_its_hints_to_the_host() {
    let hints = TextInputHints::new()
        .input_mode(InputMode::Email)
        .enter_key_hint(surface::EnterKeyHint::Send)
        .autocomplete("email")
        .spellcheck(true);
    let mut runtime = start(App {
        hints: hints.clone(),
        ..App::new("a")
    });
    assert_eq!(runtime.focused_input_hints(), None);
    press(&mut runtime, middle(0, 0), 1);
    assert_eq!(runtime.focused_input_hints(), Some(hints));
}

fn caret_painted(runtime: &mut Runtime<App>, now_ms: f64) -> bool {
    runtime.set_time(now_ms);
    let paint = render(runtime);
    let caret = runtime.input_snapshot().unwrap().caret.unwrap();
    paint
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, .. } if *rect == caret))
}

fn focused_at_zero() -> Runtime<App> {
    let mut runtime = start(App::new("hello"));
    runtime.set_time(0.);
    press(&mut runtime, (700., 20.), 1);
    runtime
}

#[test]
fn caret_blinks_at_the_host_rate_without_a_frame_loop() {
    let mut runtime = focused_at_zero();
    runtime.set_caret_blink_interval(Some(300.));
    assert!(caret_painted(&mut runtime, 0.));
    assert_eq!(runtime.caret_blink_deadline_ms(), Some(300.));
    assert!(caret_painted(&mut runtime, 299.));
    assert!(!caret_painted(&mut runtime, 300.));
    assert_eq!(runtime.caret_blink_deadline_ms(), Some(600.));
    assert!(!runtime.needs_frame(), "a blink must not run a frame loop");
    assert!(caret_painted(&mut runtime, 600.));
}

#[test]
fn caret_blink_defaults_to_half_a_second() {
    let mut runtime = focused_at_zero();
    assert!(caret_painted(&mut runtime, 499.));
    assert!(!caret_painted(&mut runtime, 500.));
}

#[test]
fn typing_and_caret_moves_restart_the_blink_visible() {
    let mut runtime = focused_at_zero();
    assert!(!caret_painted(&mut runtime, 600.));
    runtime.dispatch(Event::Text("!".into())).unwrap();
    assert!(caret_painted(&mut runtime, 700.));
    assert!(caret_painted(&mut runtime, 1199.));
    assert!(!caret_painted(&mut runtime, 1200.));
    press(&mut runtime, (700., 20.), 1);
    assert!(
        caret_painted(&mut runtime, 1200.),
        "a press on the same place shows the caret again"
    );
}

#[test]
fn caret_does_not_blink_with_reduced_motion_or_when_turned_off() {
    let mut runtime = focused_at_zero();
    runtime.set_reduced_motion(true);
    assert!(caret_painted(&mut runtime, 600.));
    assert_eq!(runtime.caret_blink_deadline_ms(), None);
    runtime.set_reduced_motion(false);
    runtime.set_caret_blink_interval(None);
    assert!(caret_painted(&mut runtime, 1600.));
    assert_eq!(runtime.caret_blink_deadline_ms(), None);
}

#[test]
fn blur_ends_the_blink_deadline() {
    let mut runtime = focused_at_zero();
    render(&mut runtime);
    runtime.dispatch(Event::Blur).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.caret_blink_deadline_ms(), None);
}

fn selected(runtime: &Runtime<App>) -> String {
    runtime.editor("field").unwrap().selected_text().to_owned()
}

#[test]
fn double_click_selects_the_word_under_the_pointer() {
    // The right half of the last letter still picks that word, not the space.
    let mut runtime = start(App::new("hello world"));
    press(&mut runtime, (middle(4, 0).0 + 4., 20.), 2);
    assert_eq!(selected(&runtime), "hello");
    press(&mut runtime, middle(7, 0), 2);
    assert_eq!(selected(&runtime), "world");
    press(&mut runtime, (700., 20.), 2);
    assert_eq!(selected(&runtime), "world");
}

#[test]
fn double_click_keeps_cjk_and_emoji_clusters_whole() {
    let mut runtime = start(App::new("中文 👨‍👩‍👧 カタカナ"));
    press(&mut runtime, middle(1, 0), 2);
    assert_eq!(selected(&runtime), "文");
    press(&mut runtime, middle(5, 0), 2);
    assert_eq!(selected(&runtime), "👨‍👩‍👧");
    press(&mut runtime, middle(11, 0), 2);
    assert_eq!(selected(&runtime), "カタカナ");
}

#[test]
fn triple_click_selects_a_single_line_value_or_one_multiline_line() {
    let mut runtime = start(App::new("hello world"));
    press(&mut runtime, middle(2, 0), 3);
    assert_eq!(selected(&runtime), "hello world");

    let mut runtime = start(App {
        multiline: true,
        ..App::new("first line\n第二行 🎉\nlast")
    });
    press(&mut runtime, middle(1, 1), 3);
    assert_eq!(selected(&runtime), "第二行 🎉");
    press(&mut runtime, middle(1, 1), 4);
    assert_eq!(selected(&runtime), "第二行 🎉");
}

#[test]
fn a_single_click_after_a_double_click_places_the_caret() {
    let mut runtime = start(App::new("hello world"));
    press(&mut runtime, middle(1, 0), 2);
    press(&mut runtime, middle(1, 0), 1);
    assert_eq!(selected(&runtime), "");
}

#[test]
fn drag_after_a_double_click_extends_by_words_both_ways() {
    let mut runtime = start(App::new("one two three"));
    down_and_drag(&mut runtime, middle(5, 0), middle(9, 0), 2);
    assert_eq!(selected(&runtime), "two three");
    runtime
        .dispatch(Event::PointerMove {
            x: middle(1, 0).0,
            y: 20.,
        })
        .unwrap();
    assert_eq!(selected(&runtime), "one two");
    let selection = runtime.editor("field").unwrap().selection().clone();
    assert!(selection.cursor < selection.anchor, "{selection:?}");
}

#[test]
fn drag_after_a_triple_click_extends_by_lines() {
    let mut runtime = start(App {
        multiline: true,
        ..App::new("ab\ncd\nef")
    });
    down_and_drag(&mut runtime, middle(0, 1), middle(0, 2), 3);
    assert_eq!(selected(&runtime), "cd\nef");
}

#[test]
fn a_click_count_applies_to_one_press_only() {
    let mut runtime = start(App::new("hello world"));
    down_and_drag(&mut runtime, middle(1, 0), middle(1, 0), 2);
    runtime
        .dispatch(Event::PointerUp {
            x: middle(1, 0).0,
            y: 20.,
        })
        .unwrap();
    render(&mut runtime);
    runtime
        .dispatch(Event::PointerDown {
            x: middle(1, 0).0,
            y: 20.,
        })
        .unwrap();
    assert_eq!(selected(&runtime), "");
}
