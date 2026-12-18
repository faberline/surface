//! Select is exposed as a combobox with a listbox (issue 452).

use surface::{ChoiceRole, Node, Rect, Role, TextMeasurer};
use surface_app::{Application, Runtime, View};
use surface_material::{MenuAnchor, SelectMeasurement, SelectOption, SelectOptions, Theme};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.6, size * 1.4)
    }
}

struct App {
    open: bool,
    selected: Option<&'static str>,
}

impl Application for App {
    type Message = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> View<()> {
        let anchor = MenuAnchor::from_rect(
            Rect::new(20., 20., 280., 56.),
            Rect::new(0., 0., 800., 600.),
        )
        .unwrap();
        let select = Theme::light().select(
            SelectOptions::new("region", "Region")
                .with_selected(self.selected)
                .with_open(self.open),
            [
                SelectOption::new("ap", "Asia Pacific"),
                SelectOption::new("eu", "Europe"),
                SelectOption::new("us", "Americas").with_disabled(true),
            ],
            (),
            |_| (),
            (),
            &SelectMeasurement::new().with_anchor(anchor),
        );
        View::new(Node::new(Role::Window, "Form")).children([select])
    }
}

fn runtime(open: bool, selected: Option<&'static str>) -> Runtime<App> {
    let mut runtime = Runtime::new(App { open, selected }).unwrap();
    runtime.render(800., 600., &mut Metrics).unwrap();
    runtime
}

fn node<'a>(runtime: &'a Runtime<App>, id: &str) -> &'a Node {
    let found = runtime.dom().by_id(id).expect(id);
    runtime.dom().get(found).unwrap()
}

#[test]
fn closed_trigger_is_a_combobox_with_its_label_value_and_expanded_state() {
    let empty = runtime(false, None);
    let trigger = node(&empty, "region-trigger");
    assert_eq!(
        trigger.accessibility_choice_role(),
        Some(ChoiceRole::ComboBox)
    );
    assert_eq!(trigger.combobox_label(), Some("Region"));
    assert_eq!(trigger.combobox_value(), None);
    assert_eq!(trigger.expanded_state(), Some(false));
    // The base role stays, so input and focus behavior do not change.
    assert_eq!(trigger.role(), Role::Button);

    let chosen = runtime(false, Some("eu"));
    assert_eq!(
        node(&chosen, "region-trigger").combobox_value(),
        Some("Europe")
    );
}

#[test]
fn open_popup_is_a_listbox_of_options_with_the_selected_state() {
    let runtime = runtime(true, Some("eu"));
    let popup = node(&runtime, "region-menu");
    assert_eq!(popup.accessibility_choice_role(), Some(ChoiceRole::ListBox));
    assert_eq!(popup.name(), "Region");
    for (id, selected) in [("ap", false), ("eu", true), ("us", false)] {
        let option = node(&runtime, &format!("region-option-{id}"));
        assert_eq!(option.accessibility_choice_role(), Some(ChoiceRole::Option));
        assert_eq!(option.is_selected(), Some(selected), "{id}");
    }
    assert!(node(&runtime, "region-option-us").is_disabled());
}

#[test]
fn the_frame_links_the_combobox_to_its_listbox_and_active_option() {
    let runtime = runtime(true, Some("eu"));
    let id = |key: &str| runtime.dom().by_id(key).unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(
        frame.controlled_listbox(id("region-trigger")),
        Some(id("region-menu"))
    );
    assert_eq!(frame.focused(), Some(id("region-option-eu")));
    assert_eq!(
        frame.active_combobox(),
        Some((id("region-trigger"), id("region-option-eu")))
    );
}

#[test]
fn a_closed_select_has_no_listbox_or_active_option() {
    let runtime = runtime(false, Some("eu"));
    let trigger = runtime.dom().by_id("region-trigger").unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(frame.controlled_listbox(trigger), None);
    assert_eq!(frame.active_combobox(), None);
}
