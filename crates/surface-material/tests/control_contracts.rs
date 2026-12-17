//! Semantic and input contracts shared by the public Material constructors.
use surface::{Color, FontFamily, Node, Rect, Role, TextMeasurer};
use surface_app::{
    Application, DisplayContrast, Event, Key, KeyPress, Modifiers, Runtime, SystemColorPair,
    SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, AppBarScroll, AppBarTitleAlignment, BadgeBoundary, BadgeContent,
    BadgeMotion, BadgedAnchorOptions, BaselineButtonOptions, ButtonOptions, ButtonSize,
    ButtonTargetDensity, CheckValue, CheckboxMotion, CheckboxOptions, ChoiceState, IconButtonKind,
    IconButtonOptions, IconButtonShape, IconButtonSize, IconButtonWidth, LoadingIndicatorOptions,
    LoadingKind, MaterialIcon, NavigationBarMotion, NavigationRailItem, RadioMotion, RadioOptions,
    SnackbarOptions, TextFieldOptions, Theme, ToolbarButtonOptions, ToolbarPalette, VectorIcon,
};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

type Action = &'static str;
struct Scene {
    controls: fn(&Theme) -> Vec<View<Action>>,
    actions: Vec<Action>,
}

impl Application for Scene {
    type Message = Action;
    fn update(&mut self, action: Action) {
        self.actions.push(action);
    }
    fn view(&self) -> View<Action> {
        let theme = Theme::light();
        theme.page((self.controls)(&theme))
    }
}

fn scene(controls: fn(&Theme) -> Vec<View<Action>>) -> Runtime<Scene> {
    let mut rt = Runtime::new(Scene {
        controls,
        actions: vec![],
    })
    .unwrap();
    rt.render_extended(600., 900., &mut Metrics).unwrap();
    rt
}

fn node<'a>(rt: &'a Runtime<Scene>, id: &str) -> &'a Node {
    rt.dom()
        .get(rt.dom().by_id(id).unwrap_or_else(|| panic!("missing {id}")))
        .unwrap()
}

fn forced() -> DisplayContrast {
    let plain = SystemColorPair {
        foreground: Color::rgb(255, 255, 255),
        background: Color::rgb(0, 0, 0),
    };
    let inverted = SystemColorPair {
        foreground: plain.background,
        background: plain.foreground,
    };
    DisplayContrast::Forced(SystemContrastColors::new(plain, plain, inverted))
}

#[test]
fn desktop_and_touch_commands_keep_their_targets_and_names_in_forced_colors() {
    let mut rt = scene(|theme| {
        let icon = VectorIcon::new([[4., 4.], [20., 4.], [12., 20.]]).unwrap();
        let mut run = ButtonOptions::new("run", "Run", 160.);
        run.size = ButtonSize::ExtraSmall;
        run.accessible_name = Some("Run test");
        let options = IconButtonOptions {
            id: "help",
            name: "Help",
            description: None,
            kind: IconButtonKind::Standard,
            size: IconButtonSize::ExtraSmall,
            width: IconButtonWidth::Default,
            shape: IconButtonShape::Round,
            disabled: false,
        };
        vec![
            theme
                .button_with_display_contrast_and_target_density(
                    run,
                    forced(),
                    ButtonTargetDensity::Desktop,
                    "run",
                )
                .unwrap(),
            theme
                .baseline_button_with_display_contrast_and_target_density(
                    BaselineButtonOptions::new("retry", "Retry", 160.),
                    forced(),
                    ButtonTargetDensity::Touch,
                    "retry",
                )
                .unwrap(),
            theme
                .icon_button_with_options_and_display_contrast_and_target_density(
                    options,
                    MaterialIcon::Command(&icon),
                    forced(),
                    ButtonTargetDensity::Desktop,
                    "help",
                )
                .unwrap(),
            theme.icon_button_with_display_contrast(
                "back",
                "Go back",
                "←",
                IconButtonKind::Outlined,
                None,
                true,
                forced(),
                "back",
            ),
        ]
    });
    let bounds = |key| rt.computed().unwrap().nodes[rt.dom().by_id(key).unwrap().index()].bounds;
    assert_eq!(bounds("run").height, 32.);
    assert_eq!(bounds("help").height, 32.);
    assert_eq!(bounds("retry").height, 48.);
    assert_eq!(node(&rt, "run").name(), "Run test");
    assert!(node(&rt, "back").is_disabled());
    for key in ["run", "retry", "help"] {
        assert!(rt.activate(key).unwrap());
    }
    assert_eq!(rt.app().actions, ["run", "retry", "help"]);
    let theme = Theme::light();
    assert_eq!(theme.hit_target_size_for(32., true), 48.);
    assert_eq!(theme.hit_target_size_for(32., false), 32.);
}

#[test]
fn search_labels_and_rail_selection_survive_short_visible_captions() {
    let mut rt = scene(|theme| {
        let icon = VectorIcon::new([[4., 4.], [20., 4.], [12., 20.]]).unwrap();
        let rail = NavigationRailItem {
            id: "inbox",
            label: "Inbox",
            accessible_name: "Inbox, 2 unread",
            icon: &icon,
            state: ChoiceState {
                selected: true,
                disabled: false,
            },
            message: "inbox",
        };
        vec![
            theme.app_bar_leading_icon_button("back", "Back", "←", false, "back"),
            theme.app_bar_search_entry("find", "Find files", "find"),
            theme.app_bar_search_entry_aligned(
                "search",
                "Search all messages",
                "Search",
                LayoutDirection::RightToLeft,
                AppBarTitleAlignment::Center,
                "search",
            ),
            theme.navigation_rail_item_with_motion(
                rail,
                None,
                &NavigationBarMotion::new(Some("inbox")),
            ),
            theme.toolbar_button(
                ToolbarButtonOptions {
                    id: "pin",
                    label: "Pin",
                    icon: "P",
                    palette: ToolbarPalette::Vibrant,
                    selected: Some(false),
                    disabled: false,
                },
                "pin",
            ),
        ]
    });
    assert_eq!(node(&rt, "search").name(), "Search all messages");
    assert_eq!(node(&rt, "search-label").text_value(), Some("Search"));
    assert_eq!(node(&rt, "inbox").name(), "Inbox, 2 unread");
    assert_eq!(node(&rt, "inbox").is_selected(), Some(true));
    for key in ["back", "find", "search", "inbox", "pin"] {
        assert!(rt.activate(key).unwrap());
    }
    assert_eq!(rt.app().actions, ["back", "find", "search", "inbox", "pin"]);
}

#[test]
fn bar_tint_follows_content_or_collapse_and_recovers_from_invalid_offsets() {
    for (collapse, expected) in [(f32::NAN, 0.), (-1., 0.), (0.25, 0.25), (2., 1.)] {
        let bar = AppBarScroll::new(collapse, 6.);
        assert_eq!(bar.collapse(), expected);
        assert!(bar.scrolled());
        for offset in [f32::INFINITY, 0., -12.] {
            let moved = bar.with_content_offset(offset);
            assert_eq!(moved.collapse(), expected);
            assert_eq!(moved.scrolled(), expected > 0.);
        }
    }
}

#[test]
fn mixed_and_disabled_choices_preserve_their_semantics_and_activation_rules() {
    let mut rt = scene(|theme| {
        let direction = LayoutDirection::RightToLeft;
        let checkbox = CheckboxOptions {
            id: "all",
            label: "All",
            name: Some("Select all"),
            value: CheckValue::Mixed,
            disabled: false,
            error: true,
            error_description: Some("Selection incomplete"),
            direction,
            text_scale: 1.5,
        };
        let radio = RadioOptions {
            id: "fixed",
            label: "Fixed",
            name: Some(" "),
            state: ChoiceState {
                selected: true,
                disabled: true,
            },
            direction,
            text_scale: 1.,
        };
        vec![
            theme.checkbox_with_options(checkbox, &CheckboxMotion::new(), |value| {
                if value == CheckValue::Checked {
                    "checked"
                } else {
                    "unchecked"
                }
            }),
            theme.radio_with_options(radio, &RadioMotion::new(), "fixed"),
        ]
    });
    assert_eq!(node(&rt, "all").name(), "Select all");
    assert!(node(&rt, "all").is_mixed());
    assert_eq!(node(&rt, "fixed").name(), "Fixed");
    assert!(node(&rt, "fixed").is_disabled());
    assert!(rt.activate("fixed").is_err());
    assert!(rt.activate("all").unwrap());
    assert_eq!(rt.app().actions, ["checked"]);
}

#[test]
fn decorated_actions_keep_ownership_and_escape_stays_within_the_snackbar() {
    let mut rt = scene(|theme| {
        let options = BadgedAnchorOptions::default();
        let outside = theme.tonal_button("open", "Open inbox", "open");
        let count = theme.button("count", "Two new messages", "count");
        vec![
            theme.badged_anchor_with_motion(
                outside,
                "notice-badge",
                options,
                Rect::new(0., 0., 600., 900.),
                &BadgeMotion::default(),
            ),
            theme.badged_anchor_with_clearance(
                count,
                "count",
                BadgeContent::Count(2),
                options,
                BadgeBoundary::Owner,
            ),
            theme.snackbar("passive", "Saved", None, None),
            theme.snackbar_with_escape(
                "active",
                "Removed",
                Some(("Undo", "undo")),
                Some(("Dismiss", "dismiss")),
                SnackbarOptions::default(),
                || "escape",
            ),
        ]
    });
    assert_eq!(node(&rt, "count").name(), "Two new messages");
    assert!(rt.dom().by_id("passive-action").is_none());
    assert!(rt.activate("open").unwrap());
    rt.dispatch(Event::Cancel).unwrap();
    assert_eq!(rt.app().actions, ["open"]);
    assert_eq!(rt.focused(), Some("open"));
    assert!(rt.activate("count").unwrap());
    assert!(rt.activate("active-action").unwrap());
    assert!(rt.dispatch(Event::Cancel).unwrap());
    assert_eq!(rt.app().actions, ["open", "count", "undo", "escape"]);
}

#[test]
fn filled_fields_keep_submit_local_to_the_editor_with_focus() {
    let mut rt = scene(|theme| {
        vec![
            theme
                .filled_text_field(TextFieldOptions::new("plain", "Title", "A"), |_| "edit")
                .unwrap(),
            theme
                .filled_text_field_with_submit(
                    TextFieldOptions::new("submit", "Name", "B"),
                    |_| "edit",
                    || Some("submit"),
                )
                .unwrap(),
            theme
                .filled_text_field_with_submit_and_font(
                    TextFieldOptions::new("font", "Code", "C"),
                    &FontFamily::Named("Mono".into()),
                    |_| "edit",
                    || Some("font"),
                )
                .unwrap(),
        ]
    });
    for (id, value) in [("plain", "A"), ("submit", "B"), ("font", "C")] {
        assert_eq!(node(&rt, id).role(), Role::TextInput);
        assert_eq!(node(&rt, id).text_value(), Some(value));
        rt.activate(id).unwrap();
        let handled = rt
            .key(&KeyPress::new(Key::Enter, Modifiers::default()))
            .unwrap();
        assert_eq!(handled, id != "plain");
    }
    assert_eq!(rt.app().actions, ["submit", "font"]);
}

#[test]
fn determinate_progress_uses_the_same_clamped_fraction_for_accessibility() {
    for (progress, expected) in [
        (f32::NAN, 0.),
        (-1., 0.),
        (0.375, 0.375),
        (f32::INFINITY, 1.),
    ] {
        let view = Theme::dark().loading_indicator_with_progress::<()>(
            LoadingIndicatorOptions {
                id: "download",
                name: "Download",
                kind: LoadingKind::Contained,
                size: f32::NAN,
            },
            progress,
        );
        assert_eq!(view.node().range_value().unwrap().value, expected);
        assert!(!view.node().is_focusable());
    }
}
