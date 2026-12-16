//! Downstream hooks requested by the weave/hangar review: theme color sync,
//! the pointer kind for `TargetMode::Auto`, and the Baseline segmented button
//! style (hide the selected check, single-line labels).

use surface::{Rect, TextMeasurer, TextStyle};
use surface_app::{Application, Runtime, View};
use surface_material::{
    shape::LayoutDirection, BaselineSegmentedButtonOptions, BaselineSegmentedItem,
    BaselineSegmentedSelection, BaselineSegmentedStyle, ColorScheme, Density, TargetMode, Theme,
};

/// Wraps text at the offered width, like a real font system.
struct WrappingMetrics;

impl TextMeasurer for WrappingMetrics {
    fn measure(&mut self, text: &str, font_size: f32, width: Option<f32>) -> (f32, f32) {
        wrap(text, font_size, font_size * 1.4, width)
    }
    fn measure_text(&mut self, text: &str, style: &TextStyle, width: Option<f32>) -> (f32, f32) {
        let line = style.line_height.unwrap_or(style.font_size * 1.4);
        wrap(text, style.font_size, line, width)
    }
}

fn wrap(text: &str, font_size: f32, line: f32, width: Option<f32>) -> (f32, f32) {
    let natural = (text.chars().count() as f32 * font_size * 0.6).max(1.);
    match width {
        Some(w) if w > 0. && natural > w => (w, (natural / w).ceil() * line),
        _ => (natural, line),
    }
}

#[derive(Clone, Debug)]
enum Msg {
    Pick,
}

struct Segmented {
    style: Option<BaselineSegmentedStyle>,
}

impl Application for Segmented {
    type Message = Msg;
    fn update(&mut self, _: Msg) {}
    fn view(&self) -> View<Msg> {
        let t = Theme::dark().with_density(Density::Compact);
        let options = BaselineSegmentedButtonOptions {
            id: "mode",
            name: "Mode",
            available_width: 220.,
            direction: LayoutDirection::LeftToRight,
            text_scale: 1.,
            selection: BaselineSegmentedSelection::Single("inherit"),
        };
        let items = || {
            [("inherit", "Inherit"), ("on", "On"), ("off", "Off")].map(|(id, label)| {
                BaselineSegmentedItem {
                    id,
                    label: Some(label),
                    name: None,
                    icon: None,
                    disabled: false,
                    on_activate: Msg::Pick,
                }
            })
        };
        let group = match self.style {
            Some(style) => t.baseline_segmented_button_styled(options, items(), style),
            None => t.baseline_segmented_button(options, items()),
        };
        t.page([group.expect("valid segmented button")])
    }
}

fn face(style: Option<BaselineSegmentedStyle>) -> (Rect, bool) {
    let mut rt = Runtime::new(Segmented { style }).unwrap();
    rt.render(400., 300., &mut WrappingMetrics).unwrap();
    let id = rt.dom().by_id("inherit-face").unwrap();
    let has_check = rt.dom().by_id("inherit-icon").is_some();
    (rt.computed().unwrap().nodes[id.index()].bounds, has_check)
}

#[test]
fn single_line_labels_keep_the_density_face_height() {
    let compact = Density::Compact.scale_height(40., 28.);
    let (wrapped, _) = face(None);
    assert!(
        wrapped.height > compact,
        "the default still wraps: {wrapped:?}"
    );
    let (single, has_check) = face(Some(
        BaselineSegmentedStyle::default()
            .with_single_line_labels(true)
            .with_selected_icon(false),
    ));
    assert_eq!(single.height, compact);
    assert!(!has_check, "show_selected_icon(false) hides the check");
    let (_, default_check) = face(Some(BaselineSegmentedStyle::default()));
    assert!(default_check, "the check stays by default");
}

#[test]
fn color_scheme_sync_recomputes_derived_fields() {
    let base = Theme::dark()
        .with_density(Density::Dense)
        .with_target_mode(TargetMode::Pointer);
    let custom = ColorScheme::from_seed(surface::Color::rgb(0, 120, 90), true);
    let synced = base.with_color_scheme(custom, true);
    assert_eq!(synced.colors.primary, custom.primary);
    assert_eq!(synced.primary, custom.primary);
    assert_ne!(synced.disabled, base.disabled);
    assert_eq!(synced.density, Density::Dense);
    assert_eq!(synced.target_mode, TargetMode::Pointer);

    let mut edited = base;
    edited.colors = custom;
    edited.sync_derived_colors();
    assert_eq!(edited.disabled, synced.disabled);
    assert_eq!(edited.container, synced.container);
}

#[test]
fn auto_target_mode_follows_the_reported_pointer() {
    let theme = Theme::light();
    // Unknown pointer: Standard is touch-first, denser scales are fine.
    assert_eq!(theme.hit_target_size(32., Density::Standard), 48.);
    assert_eq!(theme.hit_target_size(32., Density::Compact), 32.);
    // A coarse pointer keeps 48 dp at any density, a fine one never adds it.
    let touch = theme.with_coarse_pointer(true);
    assert_eq!(touch.hit_target_size(32., Density::Compact), 48.);
    let mouse = theme.with_coarse_pointer(false);
    assert_eq!(mouse.hit_target_size(32., Density::Standard), 32.);
    assert_eq!(
        mouse
            .with_target_mode(TargetMode::Touch)
            .hit_target_size(32., Density::Standard),
        48.
    );
}

#[test]
fn nav_and_app_bar_follow_the_shared_density_curves() {
    use surface_material::{
        AppBarContent, AppBarKind, AppBarOptions, ChoiceState, MaterialSymbol,
        NavigationDrawerItem, NavigationRailItem,
    };

    struct NavApp(Density);
    impl Application for NavApp {
        type Message = Msg;
        fn update(&mut self, _: Msg) {}
        fn view(&self) -> View<Msg> {
            let t = Theme::light().with_density(self.0);
            let icon = MaterialSymbol::Home.icon();
            let bar = t.app_bar(
                AppBarOptions {
                    id: "bar",
                    kind: AppBarKind::Small,
                    title: "Title",
                    subtitle: None,
                    collapse: 0.,
                    scrolled: false,
                    direction: LayoutDirection::LeftToRight,
                },
                AppBarContent {
                    leading: None,
                    actions: vec![],
                    search: None,
                },
            );
            let drawer_item =
                t.navigation_drawer_item("drw", "Inbox", "I", ChoiceState::default(), Msg::Pick);
            let drawer_vec = t.navigation_drawer_item_with_icon(NavigationDrawerItem {
                id: "drw-vec",
                label: "Inbox",
                accessible_name: "",
                icon,
                direction: LayoutDirection::LeftToRight,
                state: ChoiceState::default(),
                message: Msg::Pick,
            });
            let rail_item = t.navigation_rail_item_with_icon(NavigationRailItem {
                id: "rail",
                label: "",
                accessible_name: "Home",
                icon,
                state: ChoiceState::default(),
                message: Msg::Pick,
            });
            t.page([bar, drawer_item, drawer_vec, rail_item])
        }
    }

    let bounds = |density: Density, id: &str| {
        let mut rt = Runtime::new(NavApp(density)).unwrap();
        rt.render(600., 400., &mut WrappingMetrics).unwrap();
        let node = rt.dom().by_id(id).unwrap();
        rt.computed().unwrap().nodes[node.index()].bounds.height
    };
    assert_eq!(bounds(Density::Standard, "bar"), 64.);
    assert_eq!(bounds(Density::Dense, "bar"), 48.);
    assert_eq!(bounds(Density::Standard, "drw"), 56.);
    assert_eq!(bounds(Density::Dense, "drw"), 36.);
    assert_eq!(bounds(Density::Standard, "drw-vec"), 56.);
    assert_eq!(bounds(Density::Dense, "drw-vec"), 36.);
    assert_eq!(bounds(Density::Standard, "rail"), 56.);
    assert_eq!(bounds(Density::Dense, "rail"), 40.);
}
