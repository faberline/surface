use surface_material_html::{
    app_scaffold, badge, banner, bottom_sheet, button, button_group, card, carousel, checkbox,
    chip, chip_group, circular_progress, date_picker, date_range_picker, dialog, divider,
    docked_date_picker, extended_fab, fab, fab_menu, icon_button, linear_progress, list,
    loading_indicator, menu, nav_bar, nav_drawer, nav_rail, progress_indicator, radio, radio_group,
    render_node, scroll_field, search, segmented_button, select, side_sheet, slider, snackbar,
    split_button, switch, table, tabs, text_field, time_picker, toolbar, tooltip, top_app_bar,
    validate_tree, AppScaffoldOptions, BadgeOptions, BannerOptions, BottomSheetOptions,
    ButtonAction, ButtonGroupItem, ButtonGroupKind, ButtonGroupOptions, ButtonGroupSelection,
    ButtonOptions, ButtonSize, CalendarDate, CardContent, CardOptions, CarouselItem,
    CarouselLayout, CarouselOptions, CheckboxOptions, ChipGroupOptions, ChipOptions,
    DatePickerOptions, DateRangePickerOptions, Density, DialogOptions, DividerInset,
    DividerOptions, DividerOrientation, DividerWeight, DockedDatePickerOptions, Element,
    ExtendedFabOptions, FabMenuItem, FabMenuOptions, FabOptions, FabPalette, FabSize, Host, Href,
    IconButtonAppearance, IconButtonOptions, IconButtonShape, IconButtonSize, IconButtonWidth,
    ListItem, ListItemAction, ListOptions, ListSelection, ListStyle, LoadingIndicatorKind,
    LoadingIndicatorOptions, MenuItem, MenuItemAction, MenuOptions, MenuPlacement, MotionScheme,
    NavBarLayout, NavBarOptions, NavDestination, NavDrawerOptions, NavDrawerSection,
    NavRailOptions, Node, Plain, ProgressIndicatorOptions, ProgressShape, RadioGroupOptions,
    RadioOption, RadioOptions, ScrollChoice, ScrollFieldKind, ScrollFieldOptions, ScrollFieldSize,
    SearchKind, SearchOptions, SearchSuggestion, SearchSuggestionAction, SegmentAction,
    SegmentItem, SegmentedButtonOptions, SegmentedSelection, SelectOptions, SheetKind,
    SideSheetEdge, SideSheetOptions, SliderOptions, SliderSize, SnackbarOptions,
    SplitButtonAppearance, SplitButtonOptions, SubmitAction, SwitchOptions, TabItem, TableColumn,
    TableOptions, TableRow, TabsOptions, TargetMode, TextFieldOptions, TimeClockFormat,
    TimePickerMode, TimePickerOptions, ToolbarKind, ToolbarOptions, ToolbarOrientation,
    ToolbarPalette, TooltipKind, TooltipOptions, TooltipPlacement, TopAppBarOptions,
    BUTTON_GROUP_CSS, CAROUSEL_CSS, COMBINED_CSS, DATE_PICKER_CSS, DIVIDER_CSS, ELEMENTS_JS,
    FAB_CSS, ICON_BUTTON_CSS, LIST_CSS, NAV_BAR_CSS, PROGRESS_CSS, SCROLL_FIELD_CSS, SEARCH_CSS,
    SEGMENTED_BUTTON_CSS, SHEET_CSS, SLIDER_CSS, SPLIT_BUTTON_CSS, TIME_PICKER_CSS, TOKENS_CSS,
    TOOLBAR_CSS, TOOLTIP_CSS,
};
use surface_material_tokens::MaterialSymbol;

struct CallbackHost;

impl Host for CallbackHost {
    type Slot = Vec<Node<CallbackHost>>;
    type Handler = Box<dyn Fn() + Send>;
}

fn noop() -> Box<dyn Fn() + Send> {
    Box::new(|| {})
}

fn href(s: &str) -> Href {
    Href::new(s).expect("valid href")
}

// ---------------------------------------------------------------------------
// 1. Density, MotionScheme, TargetMode re-exports & helpers
// ---------------------------------------------------------------------------

#[test]
fn density_motion_and_target_mode_attributes_and_css_tokens() {
    let container = Element::<Plain>::new("section")
        .density(Density::Compact)
        .motion(MotionScheme::Standard)
        .target_mode(TargetMode::Pointer)
        .into_node();
    let html = render_node(&container);
    assert_eq!(
        html,
        "<section data-sm-density=\"-2\" data-sm-motion=\"standard\" data-sm-target=\"pointer\"></section>"
    );

    let dense_btn = button::<Plain>(
        ButtonOptions::new("db", "Save", ButtonAction::Submit(SubmitAction::new()))
            .density(Density::Dense),
    )
    .unwrap();
    assert!(render_node(&dense_btn).contains("data-sm-density=\"-3\""));

    // Tokens CSS emits Expressive & Standard motion tokens, reduced-motion overrides, and density scale.
    assert!(TOKENS_CSS.contains("--sm-motion-spatial-fast:"));
    assert!(TOKENS_CSS.contains("--sm-motion-spatial-default:"));
    assert!(TOKENS_CSS.contains("--sm-motion-spatial-slow:"));
    assert!(TOKENS_CSS.contains("--sm-motion-effects-fast:"));
    assert!(TOKENS_CSS.contains("--sm-motion-effects-default:"));
    assert!(TOKENS_CSS.contains("--sm-motion-effects-slow:"));
    assert!(TOKENS_CSS.contains("[data-sm-motion=\"expressive\"]"));
    assert!(TOKENS_CSS.contains("[data-sm-motion=\"standard\"]"));
    assert!(TOKENS_CSS.contains("[data-sm-density=\"0\"]"));
    assert!(TOKENS_CSS.contains("[data-sm-density=\"-1\"]"));
    assert!(TOKENS_CSS.contains("[data-sm-density=\"-2\"]"));
    assert!(TOKENS_CSS.contains("[data-sm-density=\"-3\"]"));
    assert!(TOKENS_CSS.contains("--sm-density-step: -8px;"));
    assert!(TOKENS_CSS.contains("--sm-density-offset: -12px;"));
    assert!(TOKENS_CSS.contains("@media (prefers-reduced-motion: reduce)"));

    // Base & combined CSS emit pointer: coarse / fine hit-target routing and hover: hover guards.
    assert!(COMBINED_CSS.contains("@media (pointer: coarse)"));
    assert!(COMBINED_CSS.contains("@media (pointer: fine)"));
    assert!(COMBINED_CSS.contains("@media (hover: hover)"));
    assert!(COMBINED_CSS.contains(":focus-visible"));
}

// ---------------------------------------------------------------------------
// 2. Actions Extended: IconButton, SegmentedButton, ButtonGroup, SplitButton, FAB/Extended/Menu
// ---------------------------------------------------------------------------

#[test]
fn actions_extended_builders_aria_roving_and_validation() {
    // Icon button (toggle + selected_icon + appearances)
    let ib = icon_button::<Plain>(
        IconButtonOptions::new(
            "pin-btn",
            "Pin workspace",
            MaterialSymbol::Star,
            ButtonAction::Submit(SubmitAction::new().name("pin").value("1")),
        )
        .selected_icon(MaterialSymbol::Favorite)
        .appearance(IconButtonAppearance::Tonal)
        .size(IconButtonSize::Medium)
        .width(IconButtonWidth::Wide)
        .shape(IconButtonShape::Square)
        .selected(true)
        .density(Density::Compact),
    )
    .expect("valid icon button");
    validate_tree(&ib).unwrap();
    let ib_html = render_node(&ib);
    assert!(ib_html.starts_with("<surface-icon-button class=\"sm-icon-button-host\">"));
    assert!(ib_html.contains("aria-label=\"Pin workspace\""));
    assert!(ib_html.contains("aria-pressed=\"true\""));
    assert!(ib_html.contains("sm-icon-button--tonal"));
    assert!(ib_html.contains("data-sm-density=\"-2\""));
    // Toggle on Link rejected
    assert!(icon_button::<Plain>(
        IconButtonOptions::new(
            "bad-ib",
            "Go",
            MaterialSymbol::Home,
            ButtonAction::Link(href("/"))
        )
        .selected(true)
    )
    .is_none());

    // Segmented button (single-select radiogroup with roving tabindex + checkmark)
    let seg = segmented_button::<Plain>(
        SegmentedButtonOptions::new("auto-ask", "Auto-Ask mode")
            .selection(SegmentedSelection::Single)
            .segment(
                SegmentItem::new("aa-off", "Off", SegmentAction::Submit(SubmitAction::new()))
                    .disabled(true),
            )
            .segment(
                SegmentItem::new("aa-on", "On", SegmentAction::Submit(SubmitAction::new()))
                    .selected(true),
            )
            .segment(SegmentItem::icon_only(
                "aa-auto",
                "Auto",
                MaterialSymbol::Tune,
                SegmentAction::Submit(SubmitAction::new()),
            ))
            .density(Density::Compact),
    )
    .expect("valid segmented button");
    validate_tree(&seg).unwrap();
    let seg_html = render_node(&seg);
    assert!(seg_html.starts_with(
        "<surface-segmented-button class=\"sm-segmented-button-host\" data-sm-selection=\"single\""
    ));
    assert!(seg_html.contains("role=\"radiogroup\""));
    assert!(seg_html.contains(
        "id=\"aa-on\" type=\"submit\" role=\"radio\" aria-checked=\"true\" tabindex=\"0\""
    ));
    assert!(seg_html.contains(
        "id=\"aa-off\" type=\"submit\" role=\"radio\" aria-checked=\"false\" tabindex=\"-1\""
    ));
    assert!(seg_html.contains("sm-segmented__check"));
    // Reject < 2 or > 5 segments
    assert!(
        segmented_button::<Plain>(SegmentedButtonOptions::new("s1", "One").segment(
            SegmentItem::new("a", "A", SegmentAction::Submit(SubmitAction::new()))
        ))
        .is_none()
    );

    // Button group (connected)
    let bg = button_group::<Plain>(
        ButtonGroupOptions::new("align-grp", "Text alignment")
            .kind(ButtonGroupKind::Connected)
            .size(ButtonSize::Small)
            .selection(ButtonGroupSelection::Single)
            .item(
                ButtonGroupItem::new("al-l", "Left", ButtonAction::Submit(SubmitAction::new()))
                    .selected(true),
            )
            .item(ButtonGroupItem::new(
                "al-r",
                "Right",
                ButtonAction::Submit(SubmitAction::new()),
            )),
    )
    .expect("valid button group");
    validate_tree(&bg).unwrap();
    let bg_html = render_node(&bg);
    assert!(bg_html.starts_with(
        "<surface-button-group class=\"sm-button-group-host\" data-sm-selection=\"single\">"
    ));
    assert!(bg_html.contains("sm-button-group--connected"));
    assert!(bg_html.contains("aria-pressed=\"true\""));

    // Split button
    let sb = split_button::<CallbackHost>(
        SplitButtonOptions::new("deploy-split", "Deploy", ButtonAction::Command(noop()))
            .appearance(SplitButtonAppearance::Filled)
            .icon(MaterialSymbol::Send)
            .menu_label("Deploy options")
            .placement(MenuPlacement::BottomEnd)
            .item(MenuItem::new(
                "Deploy staging",
                MenuItemAction::Command(noop()),
            ))
            .divider()
            .item(MenuItem::new(
                "Deploy canary",
                MenuItemAction::Link(href("/canary")),
            )),
    )
    .expect("valid split button");
    let Node::Element(sb_host) = sb else {
        panic!("expected surface-split-button");
    };
    assert_eq!(sb_host.tag, "surface-split-button");

    let sb_plain = split_button::<Plain>(
        SplitButtonOptions::new(
            "save-split",
            "Save",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .item(MenuItem::new(
            "Save copy",
            MenuItemAction::Link(href("/copy")),
        )),
    )
    .unwrap();
    validate_tree(&sb_plain).unwrap();
    assert!(render_node(&sb_plain).contains("aria-haspopup=\"menu\""));

    // FAB, Extended FAB, FAB Menu
    let f = fab::<Plain>(
        FabOptions::new(
            "new-fab",
            "Compose",
            MaterialSymbol::Add,
            ButtonAction::Link(href("/new")),
        )
        .size(FabSize::Large)
        .palette(FabPalette::TertiaryContainer)
        .lowered(true),
    )
    .unwrap();
    validate_tree(&f).unwrap();
    assert!(render_node(&f).contains("sm-fab--large sm-fab--tertiary-container sm-fab--lowered"));

    let ef = extended_fab::<Plain>(
        ExtendedFabOptions::new(
            "create-ef",
            "New file",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .icon(MaterialSymbol::Edit)
        .expanded(true),
    )
    .unwrap();
    validate_tree(&ef).unwrap();
    assert!(render_node(&ef).contains("sm-fab--extended"));

    let fm = fab_menu::<Plain>(
        FabMenuOptions::new("quick-fab", "Create", MaterialSymbol::Add)
            .entry(FabMenuItem::new(
                "New doc",
                MaterialSymbol::Description,
                ButtonAction::Link(href("/new/doc")),
            ))
            .entry(FabMenuItem::new(
                "Upload",
                MaterialSymbol::Upload,
                ButtonAction::Submit(SubmitAction::new()),
            )),
    )
    .unwrap();
    validate_tree(&fm).unwrap();
    let fm_html = render_node(&fm);
    assert!(fm_html.starts_with("<surface-fab-menu class=\"sm-fab-menu-host\">"));
    assert!(fm_html.contains("data-sm-fab-toggle=\"true\""));
    assert!(fm_html.contains("role=\"menuitem\""));
}

// ---------------------------------------------------------------------------
// 3. Inputs & Search: Slider, ScrollField, Search
// ---------------------------------------------------------------------------

#[test]
fn inputs_extended_slider_scroll_field_and_search() {
    let sl = slider::<CallbackHost>(
        SliderOptions::new("vol", "volume", "Volume")
            .range(0.0, 100.0)
            .value(40.0)
            .step(10.0)
            .size(SliderSize::Medium)
            .value_text("40%")
            .leading_icon(MaterialSymbol::VolumeOff)
            .trailing_icon(MaterialSymbol::VolumeUp)
            .on_input(noop())
            .on_change(noop()),
    )
    .unwrap();
    let Node::Element(sl_host) = sl else {
        panic!("expected surface-slider");
    };
    assert_eq!(sl_host.tag, "surface-slider");

    let sl_plain = slider::<Plain>(
        SliderOptions::new("vol-p", "volume", "Volume")
            .range(0.0, 100.0)
            .value(50.0)
            .step(25.0),
    )
    .unwrap();
    validate_tree(&sl_plain).unwrap();
    let sl_html = render_node(&sl_plain);
    assert!(sl_html.contains("type=\"range\""));
    assert!(sl_html.contains("sm-slider__bubble"));
    assert!(sl_html.contains("sm-slider__stops"));
    assert!(slider::<Plain>(SliderOptions::new("bad-sl", "v", "V").range(10.0, 5.0)).is_none());

    // Scroll field (Numeric & Choices)
    let sf_num = scroll_field::<Plain>(
        ScrollFieldOptions::new(
            "qty",
            "qty",
            "Quantity",
            ScrollFieldKind::Numeric {
                min: 1,
                max: 10,
                step: 1,
                value: 3,
                unit: Some("items"),
            },
        )
        .size(ScrollFieldSize::Small)
        .looping(true)
        .supporting_text("Pick 1 to 10"),
    )
    .unwrap();
    validate_tree(&sf_num).unwrap();
    let sf_html = render_node(&sf_num);
    assert!(sf_html.starts_with("<surface-scroll-field class=\"sm-scroll-field-host\">"));
    assert!(sf_html.contains("role=\"spinbutton\""));
    assert!(sf_html.contains("data-sm-looping=\"true\""));

    let sf_ch = scroll_field::<Plain>(ScrollFieldOptions::new(
        "tz",
        "tz",
        "Timezone",
        ScrollFieldKind::Choices {
            options: vec![
                ScrollChoice::new("utc", "UTC"),
                ScrollChoice::new("tpe", "Asia/Taipei"),
            ],
            selected_id: Some("tpe"),
        },
    ))
    .unwrap();
    validate_tree(&sf_ch).unwrap();
    assert!(render_node(&sf_ch).contains("<select id=\"tz\""));

    // Search combobox
    let sr = search::<Plain>(
        SearchOptions::new("cmd-search", "q", "Search commands")
            .kind(SearchKind::View)
            .placeholder("Type a command...")
            .value("theme")
            .open(true)
            .suggestion(
                SearchSuggestion::new(
                    "opt-theme",
                    "Theme settings",
                    SearchSuggestionAction::SelectValue("Theme settings"),
                )
                .leading_icon(MaterialSymbol::Palette)
                .supporting_text("Colors & contrast"),
            )
            .suggestion(SearchSuggestion::new(
                "opt-docs",
                "Open docs",
                SearchSuggestionAction::Link(href("/docs")),
            )),
    )
    .unwrap();
    validate_tree(&sr).unwrap();
    let sr_html = render_node(&sr);
    assert!(sr_html.starts_with("<surface-search class=\"sm-search-host\">"));
    assert!(sr_html.contains("role=\"combobox\""));
    assert!(sr_html.contains("aria-controls=\"cmd-search-listbox\""));
    assert!(sr_html.contains("role=\"listbox\""));
    assert!(sr_html.contains("role=\"option\""));
}

// ---------------------------------------------------------------------------
// 4. Containment & Overlays: Sheet, Carousel, Divider, List, Tooltip
// ---------------------------------------------------------------------------

#[test]
fn containment_extended_sheet_carousel_divider_list_tooltip() {
    let bs = bottom_sheet::<Plain>(
        BottomSheetOptions::new("filter-sheet", "Filters")
            .open(true)
            .show_drag_handle(true)
            .body(vec![Node::text("Filter controls")]),
    )
    .unwrap();
    validate_tree(&bs).unwrap();
    let bs_html = render_node(&bs);
    assert!(bs_html
        .starts_with("<surface-sheet class=\"sm-sheet-host\" data-sm-sheet-id=\"filter-sheet\">"));
    assert!(bs_html.contains("<dialog id=\"filter-sheet\" class=\"sm-sheet sm-sheet--bottom sm-sheet--modal sm-sheet--open\""));
    assert!(bs_html.contains("sm-sheet__handle"));

    let ss = side_sheet::<Plain>(
        SideSheetOptions::standard("inspector", "Inspector")
            .kind(SheetKind::Standard)
            .edge(SideSheetEdge::Start)
            .body(vec![Node::text("Details")]),
    )
    .unwrap();
    validate_tree(&ss).unwrap();
    assert!(render_node(&ss).contains("<aside id=\"inspector\" class=\"sm-sheet sm-sheet--side sm-sheet--standard sm-sheet--edge-start sm-sheet--open\""));

    let car = carousel::<Plain>(
        CarouselOptions::new("gallery", "Featured cards")
            .layout(CarouselLayout::Hero)
            .item(CarouselItem::new("s1", "Slide 1", vec![Node::text("One")]))
            .item(CarouselItem::new("s2", "Slide 2", vec![Node::text("Two")])),
    )
    .unwrap();
    validate_tree(&car).unwrap();
    let car_html = render_node(&car);
    assert!(car_html.starts_with("<surface-carousel class=\"sm-carousel-host\">"));
    assert!(car_html.contains("aria-roledescription=\"carousel\""));
    assert!(car_html.contains("tabindex=\"0\""));
    assert!(car_html.contains("tabindex=\"-1\""));

    let div_h = divider::<Plain>(
        DividerOptions::new()
            .inset(DividerInset::Middle)
            .weight(DividerWeight::Heavy)
            .decorative(true),
    )
    .unwrap();
    validate_tree(&div_h).unwrap();
    assert!(render_node(&div_h).contains("<hr class=\"sm-divider sm-divider--horizontal sm-divider--middle-inset sm-divider--heavy\" aria-hidden=\"true\">"));

    let div_v = divider::<Plain>(
        DividerOptions::new()
            .orientation(DividerOrientation::Vertical)
            .label("Section divider"),
    )
    .unwrap();
    validate_tree(&div_v).unwrap();
    assert!(render_node(&div_v).contains("role=\"separator\" aria-orientation=\"vertical\""));

    let lst = list::<Plain>(
        ListOptions::new("inbox-list", "Messages")
            .style(ListStyle::Expressive)
            .selection(ListSelection::Single)
            .dividers(true)
            .item(
                ListItem::new("m1", "Deploy complete")
                    .overline("OPS")
                    .supporting_text("All pods healthy.")
                    .selected(true)
                    .trailing(vec![Node::text("2m")]),
            )
            .item(
                ListItem::new("m2", "Open logs")
                    .action(ListItemAction::Link(href("/logs")))
                    .child(vec![Node::text("Nested details")]),
            ),
    )
    .unwrap();
    validate_tree(&lst).unwrap();
    let lst_html = render_node(&lst);
    assert!(
        lst_html.starts_with("<surface-list class=\"sm-list-host\" data-sm-selection=\"single\">")
    );
    assert!(lst_html.contains("role=\"listbox\""));
    assert!(lst_html.contains("role=\"option\""));
    assert!(lst_html.contains("sm-list__item--three-line"));

    let tip_plain = tooltip::<Plain>(
        TooltipOptions::new(
            "copy-tip",
            vec![button::<Plain>(ButtonOptions::new(
                "copy-btn",
                "Copy",
                ButtonAction::Submit(SubmitAction::new()),
            ))
            .unwrap()],
            "Copy link",
        )
        .placement(TooltipPlacement::Bottom),
    )
    .unwrap();
    validate_tree(&tip_plain).unwrap();
    let tip_html = render_node(&tip_plain);
    assert!(tip_html.starts_with("<surface-tooltip class=\"sm-tooltip-host\">"));
    assert!(tip_html.contains("aria-describedby=\"copy-tip-tip\""));
    assert!(tip_html.contains("id=\"copy-tip-tip\" class=\"sm-tooltip__popup\" role=\"tooltip\""));

    let tip_rich = tooltip::<Plain>(
        TooltipOptions::new("rich-tip", vec![Node::text("Info")], "More context here.")
            .kind(TooltipKind::Rich)
            .subhead("Keyboard shortcuts")
            .action(vec![Node::text("Learn more")]),
    )
    .unwrap();
    validate_tree(&tip_rich).unwrap();
    assert!(render_node(&tip_rich).contains("sm-tooltip--rich"));
    // Action rejected on Plain tooltip
    assert!(tooltip::<Plain>(
        TooltipOptions::new("bad-tip", vec![Node::text("X")], "Text")
            .action(vec![Node::text("Act")])
    )
    .is_none());
}

// ---------------------------------------------------------------------------
// 5. Navigation Extended, Progress/Loading, and Pickers
// ---------------------------------------------------------------------------

#[test]
fn nav_bar_toolbar_progress_loading_and_pickers() {
    let nb = nav_bar::<Plain>(
        NavBarOptions::new("bottom-nav", "Primary")
            .layout(NavBarLayout::Horizontal)
            .destination(
                NavDestination::new("nb-home", "Home", href("/"), MaterialSymbol::Home)
                    .active(true),
            )
            .destination(
                NavDestination::new(
                    "nb-alerts",
                    "Alerts",
                    href("/alerts"),
                    MaterialSymbol::Notifications,
                )
                .badge("3"),
            ),
    )
    .unwrap();
    validate_tree(&nb).unwrap();
    assert!(render_node(&nb).contains("sm-nav-bar--horizontal"));
    assert!(nav_bar::<Plain>(NavBarOptions::new("nb-bad", "Bad")).is_none());

    let tb = toolbar::<Plain>(
        ToolbarOptions::new("edit-tb", "Formatting")
            .kind(ToolbarKind::Floating)
            .palette(ToolbarPalette::Vibrant)
            .orientation(ToolbarOrientation::Horizontal)
            .item(vec![icon_button::<Plain>(IconButtonOptions::new(
                "tb-edit",
                "Edit",
                MaterialSymbol::Edit,
                ButtonAction::Submit(SubmitAction::new()),
            ))
            .unwrap()])
            .fab(vec![fab::<Plain>(FabOptions::new(
                "tb-fab",
                "Add",
                MaterialSymbol::Add,
                ButtonAction::Submit(SubmitAction::new()),
            ))
            .unwrap()]),
    )
    .unwrap();
    validate_tree(&tb).unwrap();
    let tb_html = render_node(&tb);
    assert!(tb_html.starts_with("<surface-toolbar class=\"sm-toolbar-host\">"));
    assert!(tb_html.contains("role=\"toolbar\""));
    assert!(tb_html.contains("sm-toolbar--floating sm-toolbar--vibrant"));
    // Vertical docked toolbar rejected
    assert!(toolbar::<Plain>(
        ToolbarOptions::new("bad-tb", "Bad")
            .kind(ToolbarKind::Docked)
            .orientation(ToolbarOrientation::Vertical)
            .item(vec![Node::text("x")])
    )
    .is_none());

    // Progress & Loading
    let lp = linear_progress::<Plain>(
        ProgressIndicatorOptions::new("up-prog", "Uploading")
            .shape(ProgressShape::Wavy)
            .value(0.65)
            .value_text("65% uploaded"),
    )
    .unwrap();
    validate_tree(&lp).unwrap();
    let lp_html = render_node(&lp);
    assert!(lp_html.contains("role=\"progressbar\""));
    assert!(lp_html.contains("aria-valuenow=\"65\""));
    assert!(lp_html.contains("<progress class=\"sm-progress__native\""));

    let cp =
        circular_progress::<Plain>(ProgressIndicatorOptions::new("sync-prog", "Syncing")).unwrap();
    validate_tree(&cp).unwrap();
    assert!(render_node(&cp)
        .contains("sm-progress--circular sm-progress--flat sm-progress--indeterminate"));

    let cp_det = progress_indicator::<Plain>(
        ProgressIndicatorOptions::circular("det-prog", "Building").value(0.4),
    )
    .unwrap();
    validate_tree(&cp_det).unwrap();
    assert!(render_node(&cp_det).contains("stroke-dashoffset=\"60\""));
    assert!(
        progress_indicator::<Plain>(ProgressIndicatorOptions::new("bad-p", "X").value(1.5))
            .is_none()
    );

    let loader = loading_indicator::<Plain>(
        LoadingIndicatorOptions::new("load-1", "Loading results")
            .kind(LoadingIndicatorKind::Contained)
            .density(Density::Compact),
    )
    .unwrap();
    validate_tree(&loader).unwrap();
    assert!(render_node(&loader).contains("aria-busy=\"true\""));

    // Date pickers (Modal, Docked, Range)
    let dec16 = CalendarDate::new(2026, 12, 16).unwrap();
    let dec20 = CalendarDate::new(2026, 12, 20).unwrap();
    assert!(CalendarDate::new(2026, 2, 29).is_none());
    assert!(CalendarDate::new(2024, 2, 29).is_some());

    let dp_modal = date_picker::<Plain>(
        DatePickerOptions::new("start-dt", "start_date", "Start date")
            .value(dec16)
            .min(CalendarDate::new(2026, 12, 1).unwrap())
            .max(CalendarDate::new(2026, 12, 31).unwrap()),
    )
    .unwrap();
    validate_tree(&dp_modal).unwrap();
    let dp_html = render_node(&dp_modal);
    assert!(dp_html.starts_with(
        "<surface-date-picker class=\"sm-date-picker-host\" data-sm-picker-mode=\"modal\""
    ));
    assert!(dp_html.contains("type=\"date\""));
    assert!(dp_html.contains("role=\"grid\""));
    assert!(dp_html.contains("data-sm-date=\"2026-12-16\""));

    let dp_docked = docked_date_picker::<Plain>(
        DockedDatePickerOptions::new("due-dt", "due_date", "Due date")
            .value(dec16)
            .open(true),
    )
    .unwrap();
    validate_tree(&dp_docked).unwrap();
    assert!(render_node(&dp_docked).contains("sm-date-picker--docked"));

    let dp_range = date_range_picker::<Plain>(
        DateRangePickerOptions::new("trip-dt", "from", "to", "Trip dates")
            .range(Some(dec16), Some(dec20)),
    )
    .unwrap();
    validate_tree(&dp_range).unwrap();
    assert!(render_node(&dp_range).contains("sm-date-picker__day--in-range"));

    // Time picker (Input, Dial, Scroll; 24h & 12h)
    let tp_dial = time_picker::<Plain>(
        TimePickerOptions::new("alarm-tm", "alarm", "Alarm time")
            .mode(TimePickerMode::Dial)
            .format(TimeClockFormat::Hour12)
            .time(14, 30)
            .supporting_text("Local time"),
    )
    .unwrap();
    validate_tree(&tp_dial).unwrap();
    let tp_html = render_node(&tp_dial);
    assert!(tp_html.starts_with("<surface-time-picker class=\"sm-time-picker-host\">"));
    assert!(tp_html.contains("type=\"time\""));
    assert!(tp_html.contains("value=\"14:30\""));
    assert!(tp_html.contains("sm-time-picker__dial"));
    assert!(tp_html.contains("data-sm-time-period=\"pm\""));
    assert!(!tp_html.contains("style="));
    assert!(time_picker::<Plain>(TimePickerOptions::new("bad-t", "t", "T").hour(24)).is_none());
    assert!(time_picker::<Plain>(TimePickerOptions::new("bad-t", "t", "T").minute(60)).is_none());
}

// ---------------------------------------------------------------------------
// 6. Full 40-family Composed Page Validation & Strict CSP JS Check
// ---------------------------------------------------------------------------

#[test]
fn all_40_families_compose_into_valid_page_and_css_js_are_strict_csp_safe() {
    let nasty = "<script>alert(\"x\")</script>&'<b>";
    let escaped = "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;&amp;&#39;&lt;b&gt;";
    let esc_tip =
        tooltip::<Plain>(TooltipOptions::new("et", vec![Node::text("t")], nasty)).unwrap();
    assert!(render_node(&esc_tip).contains(escaped));

    let d1 = CalendarDate::new(2026, 12, 16).unwrap();
    let page = app_scaffold::<Plain>(
        AppScaffoldOptions::new(
            "full-40",
            vec![
                banner::<Plain>(BannerOptions::new("b40", "System ready")).unwrap(),
                button::<Plain>(ButtonOptions::new(
                    "btn40",
                    "Primary",
                    ButtonAction::Submit(SubmitAction::new()),
                ))
                .unwrap(),
                icon_button::<Plain>(IconButtonOptions::new(
                    "ib40",
                    "Settings",
                    MaterialSymbol::Settings,
                    ButtonAction::Submit(SubmitAction::new()),
                ))
                .unwrap(),
                segmented_button::<Plain>(
                    SegmentedButtonOptions::new("seg40", "Mode")
                        .segment(
                            SegmentItem::new(
                                "seg40-a",
                                "A",
                                SegmentAction::Submit(SubmitAction::new()),
                            )
                            .selected(true),
                        )
                        .segment(SegmentItem::new(
                            "seg40-b",
                            "B",
                            SegmentAction::Submit(SubmitAction::new()),
                        )),
                )
                .unwrap(),
                button_group::<Plain>(
                    ButtonGroupOptions::new("bg40", "Actions")
                        .item(ButtonGroupItem::new(
                            "bg40-1",
                            "One",
                            ButtonAction::Submit(SubmitAction::new()),
                        ))
                        .item(ButtonGroupItem::new(
                            "bg40-2",
                            "Two",
                            ButtonAction::Submit(SubmitAction::new()),
                        )),
                )
                .unwrap(),
                split_button::<Plain>(
                    SplitButtonOptions::new(
                        "sb40",
                        "Run",
                        ButtonAction::Submit(SubmitAction::new()),
                    )
                    .item(MenuItem::new(
                        "Run all",
                        MenuItemAction::Submit(SubmitAction::new()),
                    )),
                )
                .unwrap(),
                fab::<Plain>(FabOptions::new(
                    "fab40",
                    "Add",
                    MaterialSymbol::Add,
                    ButtonAction::Submit(SubmitAction::new()),
                ))
                .unwrap(),
                extended_fab::<Plain>(ExtendedFabOptions::new(
                    "efab40",
                    "Create",
                    ButtonAction::Submit(SubmitAction::new()),
                ))
                .unwrap(),
                fab_menu::<Plain>(
                    FabMenuOptions::new("fm40", "Quick actions", MaterialSymbol::Add).entry(
                        FabMenuItem::new(
                            "Item",
                            MaterialSymbol::Edit,
                            ButtonAction::Submit(SubmitAction::new()),
                        ),
                    ),
                )
                .unwrap(),
                text_field::<Plain>(TextFieldOptions::new("tf40", "name", "Name")).unwrap(),
                checkbox::<Plain>(CheckboxOptions::new("cb40", "ok", "Confirm")).unwrap(),
                radio::<Plain>(RadioOptions::new("r40", "rad", "v", "Option")).unwrap(),
                radio_group::<Plain>(
                    RadioGroupOptions::new("rg40", "grp", "Choose")
                        .option(RadioOption::new("rg40-1", "a", "A")),
                )
                .unwrap(),
                switch::<Plain>(SwitchOptions::new("sw40", "sw", "Enable")).unwrap(),
                select::<Plain>(SelectOptions::new("sel40", "sel", "Region").option("tw", "TW"))
                    .unwrap(),
                slider::<Plain>(SliderOptions::new("sl40", "vol", "Volume").value(30.0)).unwrap(),
                chip_group::<Plain>(ChipGroupOptions::new("cg40", "Tags").chip(vec![
                    chip::<Plain>(ChipOptions::new("ch40", "Tag")).unwrap(),
                ]))
                .unwrap(),
                scroll_field::<Plain>(ScrollFieldOptions::new(
                    "sf40",
                    "num",
                    "Count",
                    ScrollFieldKind::Numeric {
                        min: 0,
                        max: 5,
                        step: 1,
                        value: 2,
                        unit: None,
                    },
                ))
                .unwrap(),
                menu::<Plain>(MenuOptions::new("m40", vec![Node::text("Menu")]).item(
                    MenuItem::new("Refresh", MenuItemAction::Submit(SubmitAction::new())),
                ))
                .unwrap(),
                search::<Plain>(SearchOptions::new("sr40", "q", "Search")).unwrap(),
                card::<Plain>(CardOptions::new("c40"), CardContent::new().title("Summary"))
                    .unwrap(),
                dialog::<Plain>(DialogOptions::new("d40", "Dialog")).unwrap(),
                bottom_sheet::<Plain>(BottomSheetOptions::new("bs40", "Bottom")).unwrap(),
                side_sheet::<Plain>(SideSheetOptions::new("ss40", "Side")).unwrap(),
                carousel::<Plain>(
                    CarouselOptions::new("car40", "Slides").item(CarouselItem::new(
                        "car40-1",
                        "One",
                        vec![Node::text("1")],
                    )),
                )
                .unwrap(),
                divider::<Plain>(DividerOptions::new()).unwrap(),
                list::<Plain>(
                    ListOptions::new("lst40", "Items").item(ListItem::new("lst40-1", "Row")),
                )
                .unwrap(),
                tooltip::<Plain>(TooltipOptions::new(
                    "tip40",
                    vec![Node::text("Hover")],
                    "Tip",
                ))
                .unwrap(),
                tabs::<Plain>(TabsOptions::new("tabs40", "Views").tab(TabItem::new(
                    "t1",
                    "Tab",
                    vec![Node::text("Body")],
                )))
                .unwrap(),
                toolbar::<Plain>(
                    ToolbarOptions::new("tb40", "Tools").item(vec![Node::text("Tool")]),
                )
                .unwrap(),
                badge::<Plain>(BadgeOptions::label("7")).unwrap(),
                snackbar::<Plain>(SnackbarOptions::new("snk40", "Saved")).unwrap(),
                linear_progress::<Plain>(
                    ProgressIndicatorOptions::new("lp40", "Progress").value(0.5),
                )
                .unwrap(),
                loading_indicator::<Plain>(LoadingIndicatorOptions::new("ld40", "Loading"))
                    .unwrap(),
                table::<Plain>(
                    TableOptions::new("tbl40", "Data")
                        .column(TableColumn::new("k", "Key"))
                        .row(TableRow::new("row1", [vec![Node::text("Val")]])),
                )
                .unwrap(),
                date_picker::<Plain>(DatePickerOptions::new("dp40", "dt", "Date").value(d1))
                    .unwrap(),
                time_picker::<Plain>(TimePickerOptions::new("tp40", "tm", "Time").time(10, 15))
                    .unwrap(),
            ],
        )
        .top_bar(vec![top_app_bar::<Plain>(TopAppBarOptions::new(
            "bar40",
            "40 Families",
        ))
        .unwrap()])
        .navigation(vec![
            nav_rail::<Plain>(NavRailOptions::new("rail40", "Rail").destination(
                NavDestination::new("nr1", "Home", href("/"), MaterialSymbol::Home),
            ))
            .unwrap(),
            nav_bar::<Plain>(
                NavBarOptions::new("nbar40", "Bottom")
                    .destination(NavDestination::new(
                        "nb1",
                        "Home",
                        href("/"),
                        MaterialSymbol::Home,
                    ))
                    .destination(NavDestination::new(
                        "nb2",
                        "More",
                        href("/more"),
                        MaterialSymbol::Apps,
                    )),
            )
            .unwrap(),
            nav_drawer::<Plain>(NavDrawerOptions::modal("drw40", "Drawer").section(
                NavDrawerSection::new([NavDestination::new(
                    "nd1",
                    "Home",
                    href("/"),
                    MaterialSymbol::Home,
                )]),
            ))
            .unwrap(),
        ]),
    )
    .expect("all 40 families compose cleanly");

    validate_tree(&page).expect("all 40 families must satisfy structural HTML invariants");
    let html = render_node(&page);
    assert!(!html.contains("<script"));
    assert!(!html.contains("<style"));
    assert!(!html.contains(" style="));
    assert!(!html.contains(" onclick="));

    // All 18 new CSS files are bundled into COMBINED_CSS and contain @layer + forced-colors
    for css in [
        ICON_BUTTON_CSS,
        SEGMENTED_BUTTON_CSS,
        BUTTON_GROUP_CSS,
        SPLIT_BUTTON_CSS,
        FAB_CSS,
        SLIDER_CSS,
        SCROLL_FIELD_CSS,
        SEARCH_CSS,
        SHEET_CSS,
        CAROUSEL_CSS,
        DIVIDER_CSS,
        LIST_CSS,
        TOOLTIP_CSS,
        NAV_BAR_CSS,
        TOOLBAR_CSS,
        PROGRESS_CSS,
        DATE_PICKER_CSS,
        TIME_PICKER_CSS,
    ] {
        assert!(css.contains("@layer surface-material"));
        assert!(css.contains("forced-colors: active"));
        assert!(COMBINED_CSS.contains(css.trim_end()));
    }

    // All 25 custom elements registered & strict CSP safety verified
    for tag in [
        "surface-button",
        "surface-text-field",
        "surface-card",
        "surface-checkbox",
        "surface-dialog",
        "surface-menu",
        "surface-tabs",
        "surface-table",
        "surface-drawer",
        "surface-snackbar",
        "surface-icon-button",
        "surface-segmented-button",
        "surface-button-group",
        "surface-split-button",
        "surface-fab-menu",
        "surface-slider",
        "surface-scroll-field",
        "surface-search",
        "surface-sheet",
        "surface-carousel",
        "surface-list",
        "surface-tooltip",
        "surface-toolbar",
        "surface-date-picker",
        "surface-time-picker",
    ] {
        assert!(
            ELEMENTS_JS.contains(&format!("\"{tag}\"")),
            "surface-elements.js missing custom element tag `{tag}`"
        );
    }
    assert!(!ELEMENTS_JS.contains("eval("));
    assert!(!ELEMENTS_JS.contains("new Function"));
    assert!(!ELEMENTS_JS.contains("innerHTML"));
    assert!(!ELEMENTS_JS.contains("outerHTML"));
    assert!(!ELEMENTS_JS.contains("insertAdjacentHTML"));
    assert!(!ELEMENTS_JS.contains("document.write"));
    assert!(!ELEMENTS_JS.contains(".style."));
    assert!(!ELEMENTS_JS.contains("setAttribute(\"style\""));
    assert!(!ELEMENTS_JS.contains("setAttribute('style'"));
}
