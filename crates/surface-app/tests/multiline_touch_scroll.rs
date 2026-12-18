use surface::{
    DisplayList, Insets, Length, Node, PaintOp, Role, Style, TextAlignment, TextMeasurer,
};
use surface_app::{Application, Event, Runtime, TextOptions, VerticalScrollResponse, View};

const VALUE: &str = "a\nb\nc\nd\ne\nf";
const FIELD: &str = "editor";
const OUTER: &str = "form";

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size * 1.5)
    }
}

#[derive(Clone)]
enum Message {
    Edit,
    Wheel,
    RemoveOptIn,
}

struct Form {
    value: &'static str,
    opted_in: bool,
    outer: bool,
    custom_outer: bool,
    edits: usize,
    wheel_calls: usize,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            value: VALUE,
            opted_in: true,
            outer: true,
            custom_outer: false,
            edits: 0,
            wheel_calls: 0,
        }
    }
}

impl Application for Form {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Edit => self.edits += 1,
            Message::Wheel => self.wheel_calls += 1,
            Message::RemoveOptIn => self.opted_in = false,
        }
    }

    fn view(&self) -> View<Message> {
        let editor = View::new(
            Node::new(Role::TextInput, "Notes")
                .id(FIELD)
                .text(self.value)
                .styled(
                    Style::column()
                        .height(Length::Px(72.))
                        .font_size(16.)
                        .line_height(24.),
                ),
        )
        .text_options(TextOptions {
            multiline: true,
            ..Default::default()
        })
        .on_input(|_| Message::Edit);
        let editor = if self.opted_in {
            editor.multiline_text_viewport_from("text-viewport", TextAlignment::Left)
        } else {
            editor
        };
        let viewport = View::new(
            Node::new(Role::Group, "").id("text-viewport").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(48.))
                    .absolute(Insets {
                        left: Length::Px(20.),
                        top: Length::Px(12.),
                        ..Default::default()
                    }),
            ),
        )
        .without_interaction(None);
        let section =
            View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(72.))))
                .children([editor, viewport]);
        let space =
            View::new(
                Node::new(Role::Group, "")
                    .styled(Style::column().height(Length::Px(if self.outer { 200. } else { 0. }))),
            );
        let form = View::new(
            Node::new(Role::Group, "Form")
                .id(OUTER)
                .styled(Style::column().height(Length::Px(100.)).clip(true)),
        )
        .children([section, space]);
        if self.custom_outer {
            form.on_vertical_scroll(|scroll| {
                Some(VerticalScrollResponse {
                    consumed: scroll.delta,
                    message: Message::Wheel,
                })
            })
        } else {
            form
        }
    }
}

fn render(runtime: &mut Runtime<Form>) -> DisplayList {
    runtime.render(180., 160., &mut Metrics).unwrap()
}

fn offsets(runtime: &mut Runtime<Form>) -> (f32, f32) {
    let inner = render(runtime)
        .ops
        .into_iter()
        .find_map(|op| match op {
            PaintOp::StyledText { text, scroll, .. } if text == runtime.app().value => {
                Some(scroll.1)
            }
            _ => None,
        })
        .expect("the editor paints its text");
    (inner, runtime.scroll_metrics(OUTER).unwrap().offset.1)
}

fn down(runtime: &mut Runtime<Form>, y: f32) {
    runtime
        .dispatch_touch(Event::PointerDown { x: 21., y })
        .unwrap();
}

fn moved(runtime: &mut Runtime<Form>, y: f32) {
    runtime
        .dispatch_touch(Event::PointerMove { x: 21., y })
        .unwrap();
}

fn up(runtime: &mut Runtime<Form>, y: f32) {
    runtime
        .dispatch_touch(Event::PointerUp { x: 21., y })
        .unwrap();
}

#[test]
fn deferred_tap_places_the_caret_on_release_without_mutating_text() {
    let mut runtime = Runtime::new(Form::default()).unwrap();
    render(&mut runtime);
    let prior = runtime.editor(FIELD).unwrap().selection().clone();

    down(&mut runtime, 38.);
    assert!(runtime.has_touch_scroll_capture());
    assert_eq!(runtime.focused(), None);
    moved(&mut runtime, 40.);
    assert_eq!(runtime.editor(FIELD).unwrap().selection(), &prior);
    up(&mut runtime, 40.);

    assert!(!runtime.has_touch_scroll_capture());
    assert_eq!(runtime.focused(), Some(FIELD));
    let selection = runtime.editor(FIELD).unwrap().selection();
    assert_eq!((selection.anchor, selection.cursor), (2, 2));
    assert_eq!(runtime.editor(FIELD).unwrap().value(), VALUE);
    assert_eq!(runtime.app().edits, 0);
    assert_eq!(offsets(&mut runtime), (0., 0.));
}

#[test]
fn panning_consumes_inner_then_outer_and_reverses_from_contact_origin() {
    let mut runtime = Runtime::new(Form::default()).unwrap();
    runtime.activate(FIELD).unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 2,
        })
        .unwrap();
    let selection = runtime.editor(FIELD).unwrap().selection().clone();
    assert_eq!(offsets(&mut runtime), (0., 0.));

    down(&mut runtime, 56.);
    moved(&mut runtime, 32.);
    assert_eq!(offsets(&mut runtime), (24., 0.));
    moved(&mut runtime, -64.);
    assert_eq!(offsets(&mut runtime), (96., 24.));
    moved(&mut runtime, -64.);
    assert_eq!(offsets(&mut runtime), (96., 24.));
    moved(&mut runtime, -44.);
    assert_eq!(offsets(&mut runtime), (96., 4.));
    moved(&mut runtime, -36.);
    up(&mut runtime, -16.);
    assert_eq!(offsets(&mut runtime), (72., 0.));

    assert!(!runtime.has_touch_scroll_capture());
    assert_eq!(runtime.focused(), Some(FIELD));
    assert_eq!(runtime.editor(FIELD).unwrap().selection(), &selection);
    assert_eq!(runtime.editor(FIELD).unwrap().value(), VALUE);
    assert_eq!(runtime.app().edits, 0);
}

#[test]
fn release_can_take_the_axis_and_capture_loss_restores_both_previews() {
    let mut runtime = Runtime::new(Form::default()).unwrap();
    assert_eq!(offsets(&mut runtime), (0., 0.));

    down(&mut runtime, 56.);
    up(&mut runtime, 32.);
    assert_eq!(offsets(&mut runtime), (24., 0.));
    assert_eq!(runtime.focused(), None);

    down(&mut runtime, 56.);
    moved(&mut runtime, -46.);
    assert_eq!(offsets(&mut runtime), (96., 30.));
    assert!(runtime.cancel_touch_scroll_capture().unwrap());
    assert_eq!(offsets(&mut runtime), (24., 0.));

    up(&mut runtime, 54.);
    assert!(!runtime.has_touch_scroll_capture());
    assert_eq!(runtime.focused(), None);
    assert_eq!(offsets(&mut runtime), (24., 0.));
}

#[test]
fn resize_and_changed_editor_opt_in_reject_stale_releases() {
    let mut runtime = Runtime::new(Form::default()).unwrap();
    assert_eq!(offsets(&mut runtime), (0., 0.));

    down(&mut runtime, 56.);
    moved(&mut runtime, -64.);
    assert_eq!(offsets(&mut runtime), (96., 24.));
    assert!(runtime.pointer_geometry_changed().unwrap());
    render(&mut runtime);
    up(&mut runtime, 56.);
    assert_eq!(offsets(&mut runtime), (0., 0.));
    assert_eq!(runtime.focused(), None);

    down(&mut runtime, 56.);
    runtime.apply(Message::RemoveOptIn).unwrap();
    render(&mut runtime);
    assert!(!runtime.has_touch_scroll_capture());
    up(&mut runtime, 56.);
    assert_eq!(runtime.focused(), None);
    down(&mut runtime, 32.);
    assert!(!runtime.has_touch_scroll_capture());
    assert_eq!(runtime.focused(), Some(FIELD));
}

#[test]
fn a_fitting_editor_hands_motion_to_the_outer_scroll_area() {
    let mut runtime = Runtime::new(Form {
        value: "a",
        ..Default::default()
    })
    .unwrap();
    assert_eq!(offsets(&mut runtime), (0., 0.));

    down(&mut runtime, 40.);
    assert!(runtime.has_touch_scroll_capture());
    up(&mut runtime, 20.);
    assert_eq!(offsets(&mut runtime), (0., 20.));
    assert_eq!(runtime.focused(), None);

    let mut fitted = Runtime::new(Form {
        value: "a",
        outer: false,
        ..Default::default()
    })
    .unwrap();
    render(&mut fitted);
    down(&mut fitted, 40.);
    assert!(!fitted.has_touch_scroll_capture());
    assert_eq!(fitted.focused(), Some(FIELD));
}

#[test]
fn touch_never_changes_a_custom_vertical_owner_or_triggers_its_wheel_hook() {
    let mut runtime = Runtime::new(Form {
        custom_outer: true,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(offsets(&mut runtime), (0., 0.));
    down(&mut runtime, 56.);
    up(&mut runtime, -64.);
    assert_eq!(offsets(&mut runtime), (96., 0.));
    assert_eq!(runtime.app().wheel_calls, 0);
}

#[test]
fn caret_requests_reveal_the_requested_row_without_stealing_focus_or_editing() {
    let mut rt = Runtime::new(Form::default()).unwrap();
    render(&mut rt);
    rt.queue().set_text_selection(FIELD, 0, 0);
    assert_eq!(offsets(&mut rt), (0., 0.));
    assert_eq!(rt.focused(), None);
    rt.activate(FIELD).unwrap();
    render(&mut rt);
    rt.queue().move_caret_to_end(FIELD);
    assert_eq!(offsets(&mut rt), (96., 0.));
    assert_eq!(rt.editor(FIELD).unwrap().selection().cursor, VALUE.len());
    let end = rt.input_snapshot().unwrap().caret.unwrap();
    rt.queue().move_caret_to_end(FIELD);
    assert_eq!(offsets(&mut rt), (96., 0.));
    assert_eq!(rt.input_snapshot().unwrap().caret, Some(end));
    rt.queue().set_text_selection(FIELD, 1, 0);
    assert_eq!(offsets(&mut rt), (0., 0.));
    assert_eq!(rt.selected_text().as_deref(), Some("a"));
    assert_eq!(rt.app().edits, 0);
}

#[test]
fn preedit_preserves_a_multiline_selection_through_visual_navigation() {
    use surface_app::{EditKey, ImeEvent};
    let mut rt = Runtime::new(Form::default()).unwrap();
    rt.activate(FIELD).unwrap();
    rt.dispatch(Event::Select {
        anchor: 0,
        cursor: 1,
    })
    .unwrap();
    render(&mut rt);
    rt.dispatch(Event::Ime(ImeEvent::Preedit {
        text: "ㄅ".into(),
        selection: None,
    }))
    .unwrap();
    render(&mut rt);
    let pending = rt.editor(FIELD).unwrap().selection().clone();
    for key in [EditKey::Down, EditKey::PageUp, EditKey::Home, EditKey::End] {
        rt.dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap();
    }
    rt.dispatch(Event::Select {
        anchor: 4,
        cursor: 5,
    })
    .unwrap();
    assert_eq!(rt.editor(FIELD).unwrap().selection(), &pending);
    assert!(rt.input_snapshot().unwrap().composing);
    assert_eq!(rt.app().edits, 0);
    rt.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap();
    assert_eq!(rt.selected_text().as_deref(), Some("a"));
}

#[test]
fn fling_goes_to_the_editor_first_then_the_ancestor() {
    let mut runtime = Runtime::new(Form::default()).unwrap();
    runtime.set_time(0.);
    render(&mut runtime);
    runtime.activate(FIELD).unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 2,
        })
        .unwrap();
    assert_eq!(offsets(&mut runtime), (0., 0.));
    runtime.set_time(0.);
    down(&mut runtime, 56.);
    // 3 px per 10 ms upward is 300 px/s: 105 px of fling after an 18 px pan.
    for step in 1..=6 {
        runtime.set_time(10. * step as f64);
        moved(&mut runtime, 56. - 3. * step as f32);
    }
    up(&mut runtime, 56. - 18.);
    let (inner0, outer0) = offsets(&mut runtime);
    assert_eq!(inner0, 18.);
    assert_eq!(outer0, 0.);
    assert!(runtime.needs_frame());
    runtime.set_time(60. + 10_000.);
    let (inner, outer) = offsets(&mut runtime);
    // The editor holds at most 96. The rest of the fling moves the form.
    assert_eq!(inner, 96.);
    // 18 + 105 = 123 px in total: 96 in the editor, 27 in the form.
    assert!((outer - 27.).abs() < 1.5, "{outer}");
    runtime.set_time(60. + 10_100.);
    offsets(&mut runtime);
    assert!(!runtime.needs_frame());
}
