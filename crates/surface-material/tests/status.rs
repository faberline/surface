use surface::{Role, TextMeasurer};
use surface_app::{Application, Runtime, View};
use surface_material::{typography::BODY_LARGE, Theme};

#[derive(Clone)]
enum Message {
    Save,
}
struct Page {
    saved: usize,
}
impl Application for Page {
    type Message = Message;
    fn update(&mut self, _: Message) {
        self.saved += 1;
    }
    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        theme.page([
            theme.text("body", "Draft"),
            theme.status("save-status", format!("Saved {} times", self.saved)),
            theme.button("save", "Save", Message::Save),
        ])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}

#[test]
fn status_is_body_text_with_the_status_role() {
    let mut runtime = Runtime::new(Page { saved: 0 }).unwrap();
    runtime.render(800., 600., &mut Metrics).unwrap();
    let dom = runtime.dom();
    let node = |id: &str| dom.get(dom.by_id(id).unwrap()).unwrap();
    let (status, text) = (node("save-status"), node("body"));

    assert_eq!(status.role(), Role::Status);
    assert_eq!(status.name(), "Saved 0 times");
    assert_eq!(status.text_value(), Some("Saved 0 times"));
    assert_eq!(status.style().text_style(), BODY_LARGE);
    // A status looks like body text. Only the role differs.
    assert_eq!(text.role(), Role::Text);
    assert_eq!(status.style(), text.style());
    assert!(!status.is_assertive_live_status());
}

#[test]
fn status_keeps_its_id_while_the_message_changes() {
    let mut runtime = Runtime::new(Page { saved: 0 }).unwrap();
    runtime.activate("save").unwrap();
    let dom = runtime.dom();
    let ids = dom.by_role_name(Role::Status, "Saved 1 times");
    assert_eq!(ids, [dom.by_id("save-status").unwrap()]);
}
