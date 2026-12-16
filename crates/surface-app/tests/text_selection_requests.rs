//! Tests for `Queue::set_text_selection` and `Queue::move_caret_to_end`.
use std::{cell::RefCell, rc::Rc};
use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, ImeEvent, Queue, Runtime, TextSelection, View};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.25)
    }
}

#[derive(Clone)]
enum Msg {
    Edited(String),
    Autocomplete {
        value: String,
        move_to_end: bool,
    },
    AutocompleteHighlight {
        value: String,
        anchor: usize,
        cursor: usize,
    },
}

#[derive(Default)]
struct App {
    queue: Rc<RefCell<Option<Queue<Msg>>>>,
    value: String,
}

impl App {
    fn queue(&self) -> Queue<Msg> {
        self.queue.borrow().clone().expect("queue")
    }
}

impl Application for App {
    type Message = Msg;

    fn attach_queue(&mut self, queue: Queue<Msg>) {
        *self.queue.borrow_mut() = Some(queue);
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Edited(value) => self.value = value,
            Msg::Autocomplete { value, move_to_end } => {
                self.value = value;
                if move_to_end {
                    self.queue().move_caret_to_end("field");
                }
            }
            Msg::AutocompleteHighlight {
                value,
                anchor,
                cursor,
            } => {
                self.value = value;
                self.queue().set_text_selection("field", anchor, cursor);
            }
        }
    }

    fn view(&self) -> View<Msg> {
        View::new(Node::new(Role::Window, "App").styled(Style::column())).children([View::new(
            Node::new(Role::TextInput, "Search")
                .id("field")
                .text(&self.value)
                .styled(
                    Style::default()
                        .width(Length::Px(240.))
                        .height(Length::Px(32.)),
                ),
        )
        .on_input(Msg::Edited)])
    }
}

#[test]
fn move_caret_to_end_places_caret_after_controlled_autocomplete_with_same_id() {
    let mut rt = Runtime::new(App {
        value: "he".to_owned(),
        ..App::default()
    })
    .unwrap();
    rt.activate("field").unwrap();
    assert_eq!(
        rt.editor("field").unwrap().selection(),
        &TextSelection {
            anchor: 2,
            cursor: 2,
        }
    );

    // Without move_caret_to_end, syncing longer controlled text leaves caret at 2.
    rt.apply(Msg::Autocomplete {
        value: "hello".to_owned(),
        move_to_end: false,
    })
    .unwrap();
    assert_eq!(
        rt.editor("field").unwrap().selection(),
        &TextSelection {
            anchor: 2,
            cursor: 2,
        }
    );

    // With move_caret_to_end, the caret jumps to the end of the synced value.
    rt.apply(Msg::Autocomplete {
        value: "hello world".to_owned(),
        move_to_end: true,
    })
    .unwrap();
    assert_eq!(rt.editor("field").unwrap().value(), "hello world");
    assert_eq!(
        rt.editor("field").unwrap().selection(),
        &TextSelection {
            anchor: 11,
            cursor: 11,
        }
    );

    // Subsequent typing inserts right at the end.
    rt.dispatch(Event::Text("!".to_owned())).unwrap();
    assert_eq!(rt.app().value, "hello world!");
}

#[test]
fn set_text_selection_supports_ranges_and_clamps_to_utf8_boundaries() {
    let mut rt = Runtime::new(App {
        value: "ab".to_owned(),
        ..App::default()
    })
    .unwrap();
    rt.activate("field").unwrap();

    // Highlight an autocomplete suffix.
    rt.apply(Msg::AutocompleteHighlight {
        value: "abcdef".to_owned(),
        anchor: 2,
        cursor: 6,
    })
    .unwrap();
    assert_eq!(
        rt.editor("field").unwrap().selection(),
        &TextSelection {
            anchor: 2,
            cursor: 6,
        }
    );
    assert_eq!(rt.selected_text().as_deref(), Some("cdef"));

    // Mid-codepoint UTF-8 offsets and beyond-length offsets clamp cleanly.
    // "你好世界": 4 chars, 3 bytes each -> boundaries at 0, 3, 6, 9, 12.
    rt.apply(Msg::AutocompleteHighlight {
        value: "你好世界".to_owned(),
        anchor: 4,
        cursor: 999,
    })
    .unwrap();
    assert_eq!(
        rt.editor("field").unwrap().selection(),
        &TextSelection {
            anchor: 3,
            cursor: 12,
        }
    );
    assert_eq!(rt.selected_text().as_deref(), Some("好世界"));
}

#[test]
fn selection_request_queued_outside_update_applies_before_input_or_render() {
    let mut rt = Runtime::new(App {
        value: "hello".to_owned(),
        ..App::default()
    })
    .unwrap();
    rt.activate("field").unwrap();

    // Queue selection directly outside update, then render.
    rt.queue().set_text_selection("field", 1, 4);
    rt.render(300., 100., &mut Metrics).unwrap();
    assert_eq!(rt.selected_text().as_deref(), Some("ell"));

    // Queue move_caret_to_end directly outside update, then type immediately.
    rt.queue().move_caret_to_end("field");
    rt.dispatch(Event::Text("!".to_owned())).unwrap();
    assert_eq!(rt.app().value, "hello!");
}

#[test]
fn selection_request_ignores_missing_ids_and_active_ime_composition() {
    let mut rt = Runtime::new(App {
        value: "hi".to_owned(),
        ..App::default()
    })
    .unwrap();
    rt.activate("field").unwrap();

    // Unknown ID is silently ignored.
    rt.queue().move_caret_to_end("does-not-exist");
    rt.render(300., 100., &mut Metrics).unwrap();

    // Active IME composition is preserved.
    rt.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    rt.dispatch(Event::Ime(ImeEvent::Preedit {
        text: "ni".to_owned(),
        selection: Some((0, 2)),
    }))
    .unwrap();
    rt.queue().set_text_selection("field", 0, 0);
    rt.render(300., 100., &mut Metrics).unwrap();
    assert!(rt.editor("field").unwrap().is_composing());
    assert_eq!(
        rt.editor("field").unwrap().selection(),
        &TextSelection {
            anchor: 2,
            cursor: 2,
        }
    );
}
