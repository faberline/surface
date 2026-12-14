use surface::{Color, EdgeFade, ExtendedPaintOp, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    Application, DisplayContrast, Event, Runtime, SystemColorPair, SystemContrastColors, View,
};

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

#[derive(Clone, Copy)]
struct StripApp {
    fade: EdgeFade,
    clicks: usize,
}

impl Application for StripApp {
    type Message = ();

    fn update(&mut self, _: ()) {
        self.clicks += 1;
    }

    fn view(&self) -> View<()> {
        let mut strip = Node::new(Role::Group, "Tabs").id("strip").styled(
            Style::row()
                .width(Length::Px(160.))
                .height(Length::Px(40.))
                .background(Color::rgb(245, 245, 250))
                .clip(true),
        );
        if self.fade.is_active() {
            strip = strip.edge_fade(self.fade);
        }
        let tab = View::new(
            Node::new(Role::Button, "First Tab")
                .id("tab-0")
                .text("First Tab")
                .styled(
                    Style::default()
                        .width(Length::Px(80.))
                        .height(Length::Px(40.)),
                ),
        )
        .on_press(());
        View::new(Node::new(Role::Window, "App").styled(Style::column()))
            .children([View::new(strip).children([tab])])
    }
}

#[test]
fn edge_fade_keeps_pointer_targets_and_accessibility_unchanged_and_disables_in_forced_colors() {
    let mut plain = Runtime::new(StripApp {
        fade: EdgeFade::ZERO,
        clicks: 0,
    })
    .unwrap();
    let mut faded = Runtime::new(StripApp {
        fade: EdgeFade::horizontal(24., 24.),
        clicks: 0,
    })
    .unwrap();

    let plain_list = plain.render_extended(200., 80., &mut Metrics).unwrap();
    let faded_list = faded.render_extended(200., 80., &mut Metrics).unwrap();

    // Display list emits BeginEdgeFade in normal contrast, none without fade.
    assert!(!plain_list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::BeginEdgeFade { .. })));
    assert!(faded_list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::BeginEdgeFade { .. })));

    // Accessibility tree nodes & bounds are unchanged by edge_fade.
    let plain_a11y = plain.accessibility_frame().unwrap();
    let faded_a11y = faded.accessibility_frame().unwrap();
    let plain_tab = plain.dom().by_id("tab-0").unwrap();
    let faded_tab = faded.dom().by_id("tab-0").unwrap();
    assert!(plain_a11y.focus_target(plain_tab).is_some());
    assert!(faded_a11y.focus_target(faded_tab).is_some());
    assert_eq!(
        plain_a11y.activation_target(plain_tab).is_some(),
        faded_a11y.activation_target(faded_tab).is_some()
    );
    assert_eq!(plain_tab, faded_tab);
    assert_eq!(
        plain.computed().unwrap().nodes[plain_tab.index()].bounds,
        faded.computed().unwrap().nodes[faded_tab.index()].bounds
    );

    // Clicking inside the left 24px faded zone still hits and activates tab-0.
    faded
        .dispatch(Event::PointerDown { x: 6., y: 20. })
        .unwrap();
    faded.dispatch(Event::PointerUp { x: 6., y: 20. }).unwrap();
    assert_eq!(faded.app().clicks, 1);
    assert_eq!(faded.focused(), Some("tab-0"));

    // Forced colors disables EdgeFade completely.
    let forced = DisplayContrast::Forced(SystemContrastColors::new(
        SystemColorPair {
            background: Color::rgb(0, 0, 0),
            foreground: Color::rgb(255, 255, 255),
        },
        SystemColorPair {
            background: Color::rgb(0, 0, 0),
            foreground: Color::rgb(255, 255, 0),
        },
        SystemColorPair {
            background: Color::rgb(0, 255, 255),
            foreground: Color::rgb(0, 0, 0),
        },
    ));
    faded.set_display_contrast(forced).unwrap();
    let forced_list = faded.render_extended(200., 80., &mut Metrics).unwrap();
    assert!(!forced_list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::BeginEdgeFade { .. })));
}
