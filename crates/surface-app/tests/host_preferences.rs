//! The host reports text size, pointer kind and direction (issue 452).

use surface::{Node, Role};
use surface_app::{Application, HostPreferences, Runtime, TextDirection, View};

#[derive(Default)]
struct App {
    reports: Vec<HostPreferences>,
}

impl Application for App {
    type Message = ();

    fn update(&mut self, (): ()) {}

    fn host_preferences_changed(&mut self, preferences: HostPreferences) -> bool {
        self.reports.push(preferences);
        true
    }

    fn text_scale(&self) -> f32 {
        self.reports
            .last()
            .and_then(|preferences| preferences.text_scale)
            .unwrap_or(1.)
    }

    fn view(&self) -> View<()> {
        View::new(Node::new(Role::Window, "Preferences"))
    }
}

#[test]
fn the_app_gets_each_new_report_once_and_can_follow_it() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    assert_eq!(runtime.host_preferences(), HostPreferences::default());

    let large = HostPreferences::default()
        .with_text_scale(1.5)
        .with_coarse_pointer(true)
        .with_direction(TextDirection::RightToLeft);
    assert!(runtime.host_preferences_changed(large).unwrap());
    assert!(!runtime.host_preferences_changed(large).unwrap());
    assert_eq!(runtime.host_preferences(), large);
    assert_eq!(runtime.app().reports, [large]);
    assert_eq!(runtime.app().text_scale(), 1.5);
}

#[test]
fn a_nonfinite_or_nonpositive_text_scale_is_not_reported() {
    for scale in [f32::NAN, f32::INFINITY, 0., -1.] {
        assert_eq!(
            HostPreferences::default().with_text_scale(scale).text_scale,
            None
        );
    }
}

#[test]
fn direction_comes_from_the_locale() {
    let right = [
        "ar", "ar-EG", "he_IL", "fa-IR", "ur", "yi", "ps-AF", "dv", "az-Arab",
    ];
    for tag in right {
        assert_eq!(
            TextDirection::from_locale(tag),
            Some(TextDirection::RightToLeft),
            "{tag}"
        );
    }
    for tag in ["en-US", "zh-Hant-TW", "ja", "az-Latn-AZ", "ar-Latn"] {
        assert_eq!(
            TextDirection::from_locale(tag),
            Some(TextDirection::LeftToRight),
            "{tag}"
        );
    }
    assert_eq!(TextDirection::from_locale(""), None);
}
