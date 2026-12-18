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

#[test]
fn plain_and_rich_lists_preserve_disabled_ink_and_multi_select_headline_fonts() {
    use surface_material::{
        ListItem, ListLines, ListMode, ListOptions, ListStyle, ListTrailing,
        MultiSelectListOptions, RichListItem,
    };
    let disabled = Color::rgb(127, 128, 129);
    let mut rt = scene(|theme| {
        let DisplayContrast::Forced(system) = forced() else {
            unreachable!()
        };
        let colors = system.with_disabled_text(Color::rgb(127, 128, 129));
        let options = ListOptions {
            id: "plain",
            name: "Jobs",
            style: ListStyle::Standard,
            mode: ListMode::Action,
            direction: LayoutDirection::LeftToRight,
        };
        let row = |id, disabled| ListItem {
            id,
            headline: "Report",
            overline: None,
            supporting: Some("May"),
            leading: None,
            trailing: None,
            lines: ListLines::Two,
            disabled,
            on_activate: Some(id),
        };
        let badge = |id, label| {
            let item = RichListItem::new(row(id, true));
            assert_eq!(item.row().id, id);
            assert!(item.trailing().is_none());
            let suffix = ListTrailing::Badge {
                accessible_name: " ",
                label,
            };
            let item = item.with_trailing(suffix);
            assert_eq!(item.trailing(), Some(suffix));
            item
        };
        let multi = MultiSelectListOptions {
            id: "multi",
            name: "Selected reports",
            style: ListStyle::Segmented,
            direction: LayoutDirection::RightToLeft,
            is_selected: &|id| id == "done",
        };
        vec![
            theme.list_with_display_contrast(
                options,
                [row("offline", true)],
                DisplayContrast::Forced(colors),
            ),
            theme.rich_list_with_display_contrast(
                ListOptions {
                    id: "rich",
                    ..options
                },
                [badge("broken", Some("3"))],
                DisplayContrast::Forced(colors),
            ),
            theme.multi_select_rich_list_with_system_colors(
                multi,
                [
                    badge("count", Some("8")),
                    badge("dot", None),
                    RichListItem::from(row("done", false)),
                ],
                colors,
            ),
            theme.multi_select_list_with_headline_fonts(
                MultiSelectListOptions {
                    id: "custom",
                    ..multi
                },
                [row("open", false), row("pending", false)],
                |id| (id == "open").then(|| FontFamily::Named("Mono".into())),
            ),
        ]
    });
    for id in ["offline", "broken", "count", "dot"] {
        assert_eq!(
            node(&rt, &format!("{id}-headline")).style().foreground,
            disabled
        );
        assert!(rt.activate(id).is_err());
    }
    assert_eq!(node(&rt, "count-trailing-badge").name(), "8");
    assert_eq!(node(&rt, "dot-trailing-badge").name(), "Notification");
    assert_eq!(node(&rt, "done").is_checked(), Some(true));
    assert_eq!(
        node(&rt, "open-headline").style().font_family,
        FontFamily::Named("Mono".into())
    );
    assert_eq!(
        node(&rt, "open-supporting").style().font_family,
        FontFamily::Default
    );
    assert_eq!(
        node(&rt, "pending-headline").style().font_family,
        FontFamily::Default
    );
    rt.activate("open").unwrap();
    assert_eq!(rt.app().actions, ["open"]);
    assert_eq!(node(&rt, "open").is_checked(), Some(false));
}

#[test]
fn compact_floating_actions_remain_named_and_clickable_with_or_without_icons() {
    use surface_material::{
        ExpressiveFabContent, ExpressiveFabMotion, ExpressiveFabOptions, ExtendedFabContent,
        ExtendedFabMotion, ExtendedFabOptions,
    };
    let mut rt = scene(|theme| {
        let icon = || VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
        let mut controls = vec![theme.expressive_fab(
            ExpressiveFabOptions {
                id: "compose",
                name: "Compose",
                size: Default::default(),
                appearance: Default::default(),
                elevation: Default::default(),
                visible: true,
                disabled: false,
                restore_focus_to: None,
            },
            ExpressiveFabContent {
                icon: icon(),
                on_press: "compose",
            },
            &ExpressiveFabMotion::default(),
        )];
        for (id, width, has_icon) in [
            ("save", 48., true),
            ("send", f32::NAN, true),
            ("copy", 128., false),
        ] {
            controls.push(theme.extended_fab(
                ExtendedFabOptions {
                    id,
                    label: "建立 File",
                    name: Some("建立 File on device"),
                    size: surface_material::ExtendedFabSize::Large,
                    appearance: Default::default(),
                    elevation: Default::default(),
                    direction: LayoutDirection::RightToLeft,
                    available_width: width,
                    visible: true,
                    disabled: false,
                    restore_focus_to: None,
                },
                ExtendedFabContent {
                    icon: has_icon.then(icon),
                    on_press: id,
                },
                &ExtendedFabMotion::new(true, true),
            ));
        }
        controls
    });
    for id in ["compose", "save", "send", "copy"] {
        let action = node(&rt, id);
        assert_eq!(action.role(), Role::Button);
        assert_eq!(
            action.name(),
            if id == "compose" {
                "Compose"
            } else {
                "建立 File on device"
            }
        );
        let bounds = rt.computed().unwrap().nodes[rt.dom().by_id(id).unwrap().index()].bounds;
        assert!(
            bounds.width >= 48. && bounds.width.is_finite(),
            "{id}: {bounds:?}"
        );
        assert!(rt.activate(id).unwrap());
        rt.render_extended(600., 900., &mut Metrics).unwrap();
    }
    assert_eq!(rt.app().actions, ["compose", "save", "send", "copy"]);
}

#[test]
fn plain_tooltip_exit_leaves_only_paint_and_never_takes_focus() {
    use surface_material::{TooltipMotion, TooltipOptions, TooltipSide};
    let rt = scene(|theme| {
        let options = TooltipOptions {
            id: "help",
            text: "Keyboard shortcuts",
            title: None,
            anchor: Rect::new(132., 120., 48., 48.),
            viewport: Rect::new(0., 0., 600., 900.),
            preferred: TooltipSide::Above,
            direction: LayoutDirection::LeftToRight,
            caret: true,
            restore_focus_to: "owner",
            measured_size: Some((160., 48.)),
        };
        assert!(theme
            .plain_tooltip_with_motion::<Action>(options, false, &TooltipMotion::new(false))
            .is_none());
        vec![
            View::new(Node::new(Role::Button, "Help").id("owner")).on_press("help"),
            theme
                .plain_tooltip_with_motion(options, false, &TooltipMotion::new(true))
                .unwrap(),
        ]
    });
    let tip = rt.dom().by_id("help").unwrap();
    let frame = rt.accessibility_frame().unwrap();
    assert!(frame.node(tip).is_none());
    assert!(frame.focus_target(tip).is_none());
    assert!(frame.activation_target(tip).is_none());
    assert_eq!(rt.focused(), None);
}

#[test]
fn standard_drawer_and_swipeable_modal_keep_system_colors_and_focus_boundaries() {
    use surface_material::{
        ModalNavigationDrawerOptions, NavigationDrawerItem, NavigationDrawerSwipe,
        StandardNavigationDrawerOptions,
    };
    let mut rt = scene(|theme| {
        let DisplayContrast::Forced(colors) = forced() else {
            unreachable!()
        };
        let direction = LayoutDirection::RightToLeft;
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
        let link = |id| {
            theme.navigation_drawer_item_with_system_colors(
                NavigationDrawerItem {
                    id,
                    label: id,
                    accessible_name: id,
                    icon: &icon,
                    direction,
                    state: ChoiceState::default(),
                    message: id,
                },
                colors,
            )
        };
        let mut swipe = NavigationDrawerSwipe::default();
        swipe.set_viewport(600., 900.);
        let sheet = theme.standard_navigation_drawer_sheet_with_system_colors(
            StandardNavigationDrawerOptions {
                id: "nav",
                navigation_name: "Navigation",
                headline: Some("Documents"),
                direction,
            },
            [
                theme.navigation_drawer_section_heading_with_system_colors(
                    "Recent", direction, colors,
                ),
                link("page"),
            ],
            colors,
        );
        let overlay = theme.swipeable_modal_navigation_drawer_with_system_colors(
            ModalNavigationDrawerOptions {
                id: "popup",
                name: "Destinations",
                navigation_name: "Links",
                close_name: "Close",
                direction,
            },
            [link("inbox")],
            "dismiss",
            &swipe,
            true,
            |_| "drag",
            colors,
        );
        std::iter::once(sheet).chain(overlay).collect()
    });
    assert_eq!(node(&rt, "popup").style().background, Color::rgb(0, 0, 0));
    assert_eq!(node(&rt, "nav").style().background, Color::rgb(0, 0, 0));
    assert_eq!(
        rt.accessibility_frame().unwrap().modal_root(),
        rt.dom().by_id("popup")
    );
    assert!(rt.activate("page").is_err());
    assert!(rt.activate("inbox").unwrap());
    rt.dispatch(Event::Cancel).unwrap();
    assert_eq!(rt.app().actions, ["inbox", "dismiss"]);
}

#[test]
fn inline_rail_badges_do_not_add_actions_or_replace_the_selected_destination() {
    use surface_material::{
        WideNavigationRailMode, WideNavigationRailMotion, WideNavigationRailMotionKind,
    };
    let mut rt = scene(|theme| {
        let DisplayContrast::Forced(colors) = forced() else {
            unreachable!()
        };
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
        let row = |id, selected, mode| {
            theme.wide_navigation_rail_item_with_system_colors(
                mode,
                LayoutDirection::LeftToRight,
                NavigationRailItem {
                    id,
                    label: id,
                    accessible_name: id,
                    icon: &icon,
                    state: ChoiceState {
                        selected,
                        disabled: false,
                    },
                    message: id,
                },
                Some(BadgeContent::Count(3)),
                colors,
            )
        };
        let expanded = WideNavigationRailMode::Expanded;
        vec![
            theme.animated_scrollable_wide_navigation_rail_with_system_colors(
                "main",
                "Destinations",
                WideNavigationRailMotion::new(true, WideNavigationRailMotionKind::Inline).frame(),
                None,
                [row("home", true, expanded), row("search", false, expanded)],
                colors,
            ),
            theme.scrollable_wide_navigation_rail(
                "other",
                "More",
                WideNavigationRailMode::Collapsed,
                None,
                [row("more", false, WideNavigationRailMode::Collapsed)],
            ),
        ]
    });
    assert_eq!(node(&rt, "home").is_selected(), Some(true));
    assert_eq!(node(&rt, "search").is_selected(), Some(false));
    assert!(rt.activate("search").unwrap());
    assert_eq!(rt.app().actions, ["search"]);
    assert_eq!(node(&rt, "home").is_selected(), Some(true));
    assert_eq!(node(&rt, "search").is_selected(), Some(false));
    assert!(rt.activate("more").unwrap());
    assert_eq!(rt.app().actions, ["search", "more"]);
}

#[test]
fn modal_wide_rail_tolerates_unmeasured_space_and_retires_when_fully_hidden() {
    use surface_material::{
        ModalWideNavigationRailOptions, ModalWideNavigationRailSwipeOptions,
        WideNavigationRailMotion, WideNavigationRailMotionKind, WideNavigationRailSwipe,
    };
    let mut rt = scene(|theme| {
        let DisplayContrast::Forced(colors) = forced() else {
            unreachable!()
        };
        let options = ModalWideNavigationRailOptions {
            id: "wide",
            name: "Navigate",
            navigation_name: "Links",
            close_name: "Close",
            direction: LayoutDirection::RightToLeft,
        };
        let draw = |swipe: &WideNavigationRailSwipe, open| {
            theme.swipeable_modal_wide_navigation_rail_with_system_colors(
                options,
                [View::new(Node::new(Role::Button, "Inbox").id("inbox")).on_press("go")],
                "close",
                ModalWideNavigationRailSwipeOptions {
                    open,
                    frame: WideNavigationRailMotion::new(open, WideNavigationRailMotionKind::Modal)
                        .frame(),
                    swipe,
                },
                |_, _| "drag",
                colors,
            )
        };
        let mut swipe = WideNavigationRailSwipe::default();
        // Before the first layout the panel has a fallback width, with no drag binding.
        assert!(draw(&swipe, true).is_some());
        swipe.set_viewport(600., 900.);
        assert!(draw(&swipe, false).is_none());
        vec![draw(&swipe, true).unwrap()]
    });
    assert_eq!(
        rt.accessibility_frame().unwrap().modal_root(),
        rt.dom().by_id("wide")
    );
    assert_eq!(node(&rt, "wide").style().background, Color::rgb(0, 0, 0));
    rt.dispatch(Event::Cancel).unwrap();
    assert_eq!(rt.app().actions, ["close"]);
}

#[test]
fn key_handlers_and_custom_fonts_share_one_editor_and_keep_the_label_font() {
    use surface_material::OutlinedTextFieldOptions;
    for (id, text_scale) in [(" ", 1.), ("id", 0.), ("id", f32::NAN), ("id", f32::MAX)] {
        let mut options = OutlinedTextFieldOptions::new(id, "File", "Report");
        options.text_scale = text_scale;
        assert!(Theme::light()
            .outlined_text_field(options, |_| "input")
            .is_none());
    }
    let mut rt = scene(|theme| {
        let font = FontFamily::Named("Mono".into());
        let options = OutlinedTextFieldOptions::new("file", "File", "報表.txt");
        let field = theme
            .text_fields_for(DisplayContrast::Normal)
            .with_key_handler(|key| (key.key == Key::ArrowUp).then_some("previous"))
            .with_value_font(&font)
            .outlined_with_submit(options, |_| "input", || Some("submit"))
            .unwrap();
        vec![field]
    });
    assert_eq!(
        node(&rt, "file").style().font_family,
        FontFamily::Named("Mono".into())
    );
    assert_eq!(
        node(&rt, "file-floating-label").style().font_family,
        FontFamily::Default
    );
    rt.activate("file").unwrap();
    assert!(rt
        .key(&KeyPress::new(Key::ArrowUp, Modifiers::default()))
        .unwrap());
    assert_eq!(rt.app().actions, ["previous"]);
    assert_eq!(rt.input_snapshot().unwrap().value, "報表.txt");
}

#[test]
fn pressed_state_ink_takes_priority_over_hover_for_an_opaque_surface() {
    let theme = Theme::light();
    let face = Color::rgb(25, 50, 200);
    let ink = Color::rgb(225, 150, 100);
    for (pressed, hovered, expected) in [
        (false, false, face),
        (false, true, Color::rgb(41, 58, 192)),
        (true, false, Color::rgb(49, 62, 188)),
        (true, true, Color::rgb(49, 62, 188)),
    ] {
        assert_eq!(theme.state_layer(face, ink, pressed, hovered), expected);
    }
}
