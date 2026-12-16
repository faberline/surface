use surface_material_html::{
    carousel, circular_progress, divider, linear_progress, list, loading_indicator, nav_bar,
    progress_indicator, render_node, scroll_field, search, slider, toolbar, tooltip, validate_tree,
    CarouselItem, CarouselLayout, CarouselOptions, DividerInset, DividerOptions,
    DividerOrientation, DividerWeight, Host, Href, ListItem, ListItemAction, ListOptions,
    ListSelection, ListStyle, LoadingIndicatorKind, LoadingIndicatorOptions, NavBarLayout,
    NavBarOptions, NavDestination, Node, Plain, ProgressIndicatorOptions, ProgressKind,
    ProgressShape, ScrollChoice, ScrollFieldKind, ScrollFieldOptions, ScrollFieldSize, SearchKind,
    SearchOptions, SearchSuggestion, SearchSuggestionAction, SliderOptions, SliderSize,
    SubmitAction, ToolbarKind, ToolbarOptions, ToolbarOrientation, ToolbarPalette, TooltipKind,
    TooltipOptions, TooltipPlacement,
};
use surface_material_tokens::{Density, MaterialSymbol};

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestHost;

impl Host for TestHost {
    type Slot = String;
    type Handler = &'static str;
}

fn href(s: &str) -> Href {
    Href::new(s).expect("valid href")
}

fn slot(text: &'static str) -> Vec<Node<Plain>> {
    vec![Node::text(text)]
}

#[test]
fn search_bar_and_view_all_variants() {
    let bad_submit = SubmitAction::new().form("bad id");

    let view = search(
        SearchOptions::<TestHost>::new("srch-view", "q", "Search docs")
            .kind(SearchKind::View)
            .placeholder("Type to search...")
            .value("rust")
            .leading_icon(MaterialSymbol::Search)
            .clear_label("  ")
            .trailing("avatar".into())
            .open(true)
            .density(Density::Compact)
            .on_input("on_s_input")
            .on_change("on_s_change")
            .data("data-search", "view")
            .suggestion(
                SearchSuggestion::new(
                    "s-val",
                    "Rust book",
                    SearchSuggestionAction::SelectValue("rust"),
                )
                .supporting_text("Official docs")
                .leading_icon(MaterialSymbol::Info),
            )
            .suggestions([
                SearchSuggestion::new(
                    "s-link",
                    "Crates",
                    SearchSuggestionAction::Link(href("/crates")),
                )
                .supporting_text("Registry")
                .leading_icon(MaterialSymbol::Home),
                SearchSuggestion::new(
                    "s-sub",
                    "Submit query",
                    SearchSuggestionAction::Submit(SubmitAction::new()),
                )
                .supporting_text("Form post"),
                SearchSuggestion::new(
                    "s-cmd",
                    "Quick jump",
                    SearchSuggestionAction::Command("on_cmd"),
                )
                .leading_icon(MaterialSymbol::Check),
            ]),
    )
    .expect("valid search view");
    let dbg = format!("{view:?}");
    assert!(dbg.contains("sm-search--view"));
    assert!(dbg.contains("on_s_input"));
    assert!(dbg.contains("on_s_change"));
    assert!(dbg.contains("on_cmd"));

    let bar_dis = search(
        SearchOptions::<TestHost>::new("srch-bar", "q", "Find")
            .kind(SearchKind::Bar)
            .clear_label("Reset")
            .disabled(true),
    )
    .expect("valid disabled search bar");
    assert!(format!("{bar_dis:?}").contains("sm-search--disabled"));

    let bar_closed = search(
        SearchOptions::<TestHost>::new("srch-closed", "q", "Find").suggestion(
            SearchSuggestion::new(
                "sc-1",
                "Alpha",
                SearchSuggestionAction::SelectValue("alpha"),
            ),
        ),
    )
    .expect("valid closed search bar");
    assert!(format!("{bar_closed:?}").contains("hidden"));

    assert!(search(SearchOptions::<TestHost>::new("bad id", "q", "L")).is_none());
    assert!(search(SearchOptions::<TestHost>::new("s-x", " ", "L")).is_none());
    assert!(search(SearchOptions::<TestHost>::new("s-x", "q", " ")).is_none());
    assert!(search(SearchOptions::<TestHost>::new("s-x", "q", "L").data("bad", "1")).is_none());
    assert!(
        search(
            SearchOptions::<TestHost>::new("s-x", "q", "L").suggestion(SearchSuggestion::new(
                "bad id",
                "A",
                SearchSuggestionAction::SelectValue("a")
            ))
        )
        .is_none()
    );
    assert!(
        search(
            SearchOptions::<TestHost>::new("s-x", "q", "L").suggestion(SearchSuggestion::new(
                "ok",
                " ",
                SearchSuggestionAction::SelectValue("a")
            ))
        )
        .is_none()
    );
    assert!(search(
        SearchOptions::<TestHost>::new("s-x", "q", "L").suggestions([
            SearchSuggestion::new("dup", "A", SearchSuggestionAction::SelectValue("a")),
            SearchSuggestion::new("dup", "B", SearchSuggestionAction::SelectValue("b")),
        ])
    )
    .is_none());
    assert!(
        search(
            SearchOptions::<TestHost>::new("s-bf", "q", "L").suggestion(SearchSuggestion::new(
                "sg1",
                "Go",
                SearchSuggestionAction::Submit(bad_submit)
            ))
        )
        .is_none()
    );

    let plain_bar = search(SearchOptions::<Plain>::new("s-p", "q", "Find")).unwrap();
    assert!(validate_tree(&plain_bar).is_ok());
}

#[test]
fn list_styles_selections_actions_and_disclosures() {
    let bad_submit = SubmitAction::new().form("bad id");

    let host_list = list(
        ListOptions::<TestHost>::new("lst-multi", "Files")
            .style(ListStyle::Expressive)
            .selection(ListSelection::Multiple)
            .dividers(true)
            .density(Density::Compact)
            .data("data-list", "multi")
            .item(
                ListItem::new("li-1", "Readme")
                    .overline("DOCS")
                    .supporting_text("Markdown guide")
                    .leading("icon".into())
                    .trailing("meta".into())
                    .selected(true)
                    .data("data-row", "1"),
            )
            .items([
                ListItem::new("li-2", "Disabled static")
                    .overline("ONLY_OVERLINE")
                    .disabled(true),
                ListItem::new("li-3", "Active link")
                    .supporting_text("Only supporting")
                    .action(ListItemAction::Link(href("/doc"))),
                ListItem::new("li-4", "Disabled link")
                    .action(ListItemAction::Link(href("/doc")))
                    .disabled(true),
                ListItem::new("li-5", "Submit action")
                    .action(ListItemAction::Submit(SubmitAction::new()))
                    .disabled(true),
                ListItem::new("li-6", "Command action")
                    .action(ListItemAction::Command("on_row"))
                    .disabled(true)
                    .expanded(true)
                    .child("nested-1".into())
                    .children(["nested-2".into()]),
                ListItem::new("li-7", "Collapsed group")
                    .expanded(false)
                    .child("hidden-nested".into()),
            ]),
    )
    .expect("valid host list");
    assert!(format!("{host_list:?}").contains("on_row"));

    let seg_list = list(
        ListOptions::<TestHost>::new("lst-seg", "Settings")
            .style(ListStyle::Segmented)
            .selection(ListSelection::Single)
            .item(
                ListItem::new("ls-1", "Submit first")
                    .action(ListItemAction::Submit(SubmitAction::new())),
            )
            .item(ListItem::new("ls-2", "Command").action(ListItemAction::Command("on_cmd"))),
    )
    .expect("valid segmented list");
    assert!(format!("{seg_list:?}").contains("sm-list--segmented"));

    let std_list = list(
        ListOptions::<TestHost>::new("lst-std", "Links")
            .style(ListStyle::Standard)
            .selection(ListSelection::None)
            .item(ListItem::new("ls-a", "Cmd first").action(ListItemAction::Command("on_first")))
            .item(ListItem::new("ls-b", "Home").action(ListItemAction::Link(href("/home")))),
    )
    .expect("valid standard list");
    assert!(format!("{std_list:?}").contains("sm-list--standard"));

    assert!(
        list(ListOptions::<TestHost>::new("bad id", "L").item(ListItem::new("i1", "A"))).is_none()
    );
    assert!(
        list(ListOptions::<TestHost>::new("l-x", " ").item(ListItem::new("i1", "A"))).is_none()
    );
    assert!(list(ListOptions::<TestHost>::new("l-x", "L")).is_none());
    assert!(
        list(ListOptions::<TestHost>::new("l-x", "L").item(ListItem::new("bad id", "A"))).is_none()
    );
    assert!(
        list(ListOptions::<TestHost>::new("l-x", "L").item(ListItem::new("i1", " "))).is_none()
    );
    assert!(list(
        ListOptions::<TestHost>::new("l-x", "L")
            .items([ListItem::new("dup", "A"), ListItem::new("dup", "B"),])
    )
    .is_none());
    assert!(list(
        ListOptions::<TestHost>::new("l-bf", "L")
            .item(ListItem::new("i1", "A").action(ListItemAction::Submit(bad_submit)))
    )
    .is_none());
    assert!(list(
        ListOptions::<TestHost>::new("l-bd", "L")
            .data("bad", "1")
            .item(ListItem::new("i1", "A"))
    )
    .is_none());
    assert!(list(
        ListOptions::<TestHost>::new("l-bid", "L").item(ListItem::new("i1", "A").data("bad", "1"))
    )
    .is_none());

    let plain_list =
        list(ListOptions::<Plain>::new("lp", "L").item(ListItem::new("lp1", "A"))).unwrap();
    assert!(validate_tree(&plain_list).is_ok());
}

#[test]
fn scroll_field_numeric_choices_and_validation() {
    let sf_num = scroll_field(
        ScrollFieldOptions::<TestHost>::new(
            "sf-temp",
            "temp",
            "Temperature",
            ScrollFieldKind::Numeric {
                min: 16,
                max: 30,
                step: 2,
                value: 22,
                unit: Some("C"),
            },
        )
        .size(ScrollFieldSize::Small)
        .looping(true)
        .supporting_text("Target room temp")
        .error("Out of comfort range")
        .required(true)
        .density(Density::Compact)
        .on_change("on_sf_change")
        .data("data-sf", "num"),
    )
    .expect("valid numeric scroll field");
    assert!(format!("{sf_num:?}").contains("on_sf_change"));

    let sf_choices = scroll_field(
        ScrollFieldOptions::<TestHost>::new(
            "sf-month",
            "month",
            "Month",
            ScrollFieldKind::Choices {
                options: vec![
                    ScrollChoice::new("jan", "January"),
                    ScrollChoice::new("feb", "February"),
                ],
                selected_id: None,
            },
        )
        .size(ScrollFieldSize::Large)
        .supporting_text("Pick month")
        .error("Suppressed")
        .disabled(true),
    )
    .expect("valid choices scroll field");
    assert!(format!("{sf_choices:?}").contains("sm-scroll-field--disabled"));

    let sf_med = scroll_field(
        ScrollFieldOptions::<TestHost>::new(
            "sf-med",
            "size",
            "Size",
            ScrollFieldKind::Choices {
                options: vec![
                    ScrollChoice::new("s", "Small"),
                    ScrollChoice::new("m", "Medium"),
                ],
                selected_id: Some("m"),
            },
        )
        .size(ScrollFieldSize::Medium),
    )
    .expect("valid medium choices scroll field");
    assert!(format!("{sf_med:?}").contains("sm-scroll-field--medium"));

    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "bad id",
        "n",
        "L",
        ScrollFieldKind::Numeric {
            min: 0,
            max: 10,
            step: 1,
            value: 5,
            unit: None
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        " ",
        "L",
        ScrollFieldKind::Numeric {
            min: 0,
            max: 10,
            step: 1,
            value: 5,
            unit: None
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        "n",
        " ",
        ScrollFieldKind::Numeric {
            min: 0,
            max: 10,
            step: 1,
            value: 5,
            unit: None
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        "n",
        "L",
        ScrollFieldKind::Numeric {
            min: 10,
            max: 10,
            step: 1,
            value: 10,
            unit: None
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        "n",
        "L",
        ScrollFieldKind::Numeric {
            min: 0,
            max: 10,
            step: 0,
            value: 5,
            unit: None
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        "n",
        "L",
        ScrollFieldKind::Choices {
            options: vec![],
            selected_id: None
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        "n",
        "L",
        ScrollFieldKind::Choices {
            options: vec![ScrollChoice::new(" ", "Label")],
            selected_id: None,
        }
    ))
    .is_none());
    assert!(scroll_field(ScrollFieldOptions::<TestHost>::new(
        "sf-x",
        "n",
        "L",
        ScrollFieldKind::Choices {
            options: vec![ScrollChoice::new("id", " ")],
            selected_id: None,
        }
    ))
    .is_none());
    assert!(scroll_field(
        ScrollFieldOptions::<TestHost>::new(
            "sf-bd",
            "n",
            "L",
            ScrollFieldKind::Numeric {
                min: 0,
                max: 10,
                step: 1,
                value: 5,
                unit: None
            }
        )
        .data("bad", "1")
    )
    .is_none());
}

#[test]
fn slider_all_sizes_options_and_validation() {
    for (idx, size) in [
        SliderSize::ExtraSmall,
        SliderSize::Small,
        SliderSize::Medium,
        SliderSize::Large,
        SliderSize::ExtraLarge,
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("sl-{idx}");
        let node = slider(
            SliderOptions::<TestHost>::new(&id, "vol", "Volume")
                .range(-1.0, 1.0)
                .min(-1.0)
                .max(1.0)
                .value(if idx == 0 { -0.00001 } else { 0.5 })
                .step(0.5)
                .size(size)
                .show_value_indicator(idx % 2 == 0)
                .value_text("Half")
                .leading_icon(MaterialSymbol::Remove)
                .trailing_icon(MaterialSymbol::Add)
                .disabled(idx % 2 == 1)
                .density(Density::Compact)
                .on_input("on_sl_in")
                .on_change("on_sl_ch")
                .data("data-sl", "1"),
        )
        .expect("valid slider");
        let dbg = format!("{node:?}");
        assert!(dbg.contains("on_sl_in"));
        assert!(dbg.contains("on_sl_ch"));
    }

    let sl_many = slider(
        SliderOptions::<TestHost>::new("sl-many", "zoom", "Zoom")
            .range(0.0, 100.0)
            .value(0.0)
            .step(1.0)
            .show_value_indicator(false),
    )
    .expect("valid many-step slider");
    assert!(!format!("{sl_many:?}").contains("sm-slider__stops"));

    assert!(slider(SliderOptions::<TestHost>::new("bad id", "n", "L")).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", " ", "L")).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", " ")).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", "L").min(f64::NAN)).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", "L").max(f64::INFINITY)).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", "L").value(f64::NAN)).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", "L").range(10.0, 5.0)).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", "L").step(0.0)).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-x", "n", "L").step(f64::NAN)).is_none());
    assert!(slider(SliderOptions::<TestHost>::new("sl-bd", "n", "L").data("bad", "1")).is_none());

    let plain_sl = slider(SliderOptions::<Plain>::new("sl-p", "v", "Vol").value(50.0)).unwrap();
    assert!(validate_tree(&plain_sl).is_ok());
}

#[test]
fn carousel_progress_nav_bar_tooltip_toolbar_and_divider() {
    for (idx, layout) in [
        CarouselLayout::MultiBrowse,
        CarouselLayout::Uncontained,
        CarouselLayout::Hero,
        CarouselLayout::FullScreen,
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("car-{idx}");
        let s1 = format!("car-{idx}-s1");
        let s2 = format!("car-{idx}-s2");
        let node = carousel(
            CarouselOptions::<Plain>::new(&id, "Gallery")
                .layout(layout)
                .show_controls(idx != 3)
                .prev_label(if idx == 0 { " " } else { "Back" })
                .next_label(if idx == 0 { " " } else { "Forward" })
                .density(Density::Compact)
                .data("data-car", "1")
                .item(CarouselItem::new(&s1, "Slide 1", slot("A")))
                .items([CarouselItem::new(&s2, "Slide 2", slot("B"))]),
        )
        .expect("valid carousel");
        assert!(validate_tree(&node).is_ok());
    }
    assert!(carousel(
        CarouselOptions::<Plain>::new("bad id", "G").item(CarouselItem::new("s1", "A", slot("A")))
    )
    .is_none());
    assert!(carousel(
        CarouselOptions::<Plain>::new("car-x", " ").item(CarouselItem::new("s1", "A", slot("A")))
    )
    .is_none());
    assert!(carousel(CarouselOptions::<Plain>::new("car-x", "G")).is_none());
    assert!(carousel(
        CarouselOptions::<Plain>::new("car-x", "G").item(CarouselItem::new(
            "bad id",
            "A",
            slot("A")
        ))
    )
    .is_none());
    assert!(carousel(
        CarouselOptions::<Plain>::new("car-x", "G").item(CarouselItem::new("s1", " ", slot("A")))
    )
    .is_none());
    assert!(carousel(CarouselOptions::<Plain>::new("car-x", "G").items([
        CarouselItem::new("dup", "A", slot("A")),
        CarouselItem::new("dup", "B", slot("B")),
    ]))
    .is_none());

    let lp_ind = linear_progress::<Plain>(
        ProgressIndicatorOptions::linear("lp-ind", "Syncing")
            .shape(ProgressShape::Wavy)
            .value_text("Working")
            .density(Density::Compact)
            .data("data-lp", "1"),
    )
    .expect("valid indeterminate linear progress");
    assert!(render_node(&lp_ind).contains("sm-progress__bar"));
    assert!(validate_tree(&lp_ind).is_ok());

    let lp_det = progress_indicator::<Plain>(
        ProgressIndicatorOptions::new("lp-det", "Uploading")
            .kind(ProgressKind::Linear)
            .shape(ProgressShape::Flat)
            .value(0.75),
    )
    .expect("valid determinate linear progress");
    assert!(render_node(&lp_det).contains("75%"));

    let cp_ind =
        circular_progress::<Plain>(ProgressIndicatorOptions::circular("cp-ind", "Loading"))
            .expect("valid indeterminate circular progress");
    assert!(validate_tree(&cp_ind).is_ok());

    let cp_det = circular_progress::<Plain>(
        ProgressIndicatorOptions::circular("cp-det", "Download")
            .value(0.4)
            .value_text("40 percent"),
    )
    .expect("valid determinate circular progress");
    assert!(render_node(&cp_det).contains("stroke-dashoffset=\"60\""));

    assert!(progress_indicator::<Plain>(ProgressIndicatorOptions::new("bad id", "L")).is_none());
    assert!(progress_indicator::<Plain>(ProgressIndicatorOptions::new("p-x", " ")).is_none());
    assert!(
        progress_indicator::<Plain>(ProgressIndicatorOptions::new("p-x", "L").value(-0.1))
            .is_none()
    );
    assert!(
        progress_indicator::<Plain>(ProgressIndicatorOptions::new("p-x", "L").value(1.1)).is_none()
    );
    assert!(
        progress_indicator::<Plain>(ProgressIndicatorOptions::new("p-x", "L").value(f32::NAN))
            .is_none()
    );

    let load_def = loading_indicator::<Plain>(
        LoadingIndicatorOptions::new("ld-def", "Loading")
            .kind(LoadingIndicatorKind::Default)
            .density(Density::Compact)
            .data("data-ld", "1"),
    )
    .expect("valid default loading indicator");
    let load_cnt = loading_indicator::<Plain>(
        LoadingIndicatorOptions::new("ld-cnt", "Fetching").kind(LoadingIndicatorKind::Contained),
    )
    .expect("valid contained loading indicator");
    assert!(render_node(&load_def).contains("sm-loading--default"));
    assert!(render_node(&load_cnt).contains("sm-loading--contained"));
    assert!(loading_indicator::<Plain>(LoadingIndicatorOptions::new("bad id", "L")).is_none());
    assert!(loading_indicator::<Plain>(LoadingIndicatorOptions::new("ld-x", " ")).is_none());

    let nb = nav_bar::<Plain>(
        NavBarOptions::new("nb-main", "Primary nav")
            .layout(NavBarLayout::Horizontal)
            .density(Density::Compact)
            .data("data-nb", "1")
            .destination(
                NavDestination::new("nb-1", "Home", href("/"), MaterialSymbol::Home)
                    .active_icon(MaterialSymbol::Check)
                    .active(true)
                    .badge_dot()
                    .data("data-d", "1"),
            )
            .destinations([
                NavDestination::new("nb-2", "Inbox", href("/inbox"), MaterialSymbol::Mail)
                    .badge("9+"),
                NavDestination::new("nb-3", "Locked", href("/locked"), MaterialSymbol::Settings)
                    .disabled(true),
            ]),
    )
    .expect("valid nav bar");
    assert!(validate_tree(&nb).is_ok());

    assert!(nav_bar::<Plain>(NavBarOptions::new("bad id", "N")).is_none());
    assert!(nav_bar::<Plain>(NavBarOptions::new("nb-x", " ")).is_none());
    assert!(nav_bar::<Plain>(
        NavBarOptions::new("nb-x", "N").destination(NavDestination::new(
            "d1",
            "A",
            href("/a"),
            MaterialSymbol::Home
        ))
    )
    .is_none());
    assert!(
        nav_bar::<Plain>(NavBarOptions::new("nb-x", "N").destinations([
            NavDestination::new("bad id", "A", href("/a"), MaterialSymbol::Home),
            NavDestination::new("d2", "B", href("/b"), MaterialSymbol::Home),
        ]))
        .is_none()
    );
    assert!(
        nav_bar::<Plain>(NavBarOptions::new("nb-x", "N").destinations([
            NavDestination::new("d1", " ", href("/a"), MaterialSymbol::Home),
            NavDestination::new("d2", "B", href("/b"), MaterialSymbol::Home),
        ]))
        .is_none()
    );

    for (idx, placement) in [
        TooltipPlacement::Top,
        TooltipPlacement::Bottom,
        TooltipPlacement::Start,
        TooltipPlacement::End,
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("tt-{idx}");
        let node = tooltip(
            TooltipOptions::<Plain>::new(&id, slot("Trigger"), "Helpful hint")
                .kind(if idx % 2 == 0 {
                    TooltipKind::Rich
                } else {
                    TooltipKind::Plain
                })
                .subhead("Subhead")
                .placement(placement)
                .open(idx % 2 == 0)
                .density(Density::Compact)
                .data("data-tt", "1"),
        )
        .expect("valid tooltip");
        assert!(validate_tree(&node).is_ok());
    }
    let tt_rich = tooltip(
        TooltipOptions::<Plain>::new("tt-rich", slot("?"), "Details")
            .rich()
            .subhead("Title")
            .action(slot("Learn more"))
            .open(true),
    )
    .expect("valid rich tooltip");
    assert!(render_node(&tt_rich).contains("sm-tooltip__actions"));
    assert!(tooltip(TooltipOptions::<Plain>::new("bad id", slot("?"), "Hi")).is_none());
    assert!(tooltip(TooltipOptions::<Plain>::new("tt-x", slot("?"), " ")).is_none());
    assert!(
        tooltip(TooltipOptions::<Plain>::new("tt-x", slot("?"), "Hi").action(slot("Act")))
            .is_none()
    );

    let tb_float = toolbar(
        ToolbarOptions::<Plain>::new("tb-f", "Tools")
            .kind(ToolbarKind::Floating)
            .palette(ToolbarPalette::Vibrant)
            .orientation(ToolbarOrientation::Vertical)
            .item(slot("Cut"))
            .items([slot("Copy"), slot("Paste")])
            .fab(slot("Add"))
            .density(Density::Compact)
            .data("data-tb", "1"),
    )
    .expect("valid floating vertical toolbar");
    assert!(validate_tree(&tb_float).is_ok());

    assert!(toolbar(ToolbarOptions::<Plain>::new("bad id", "T").item(slot("A"))).is_none());
    assert!(toolbar(ToolbarOptions::<Plain>::new("tb-x", " ").item(slot("A"))).is_none());
    assert!(toolbar(ToolbarOptions::<Plain>::new("tb-x", "T")).is_none());
    assert!(toolbar(
        ToolbarOptions::<Plain>::new("tb-x", "T")
            .kind(ToolbarKind::Docked)
            .orientation(ToolbarOrientation::Vertical)
            .item(slot("A"))
    )
    .is_none());

    for (inset, orient, weight, deco) in [
        (
            DividerInset::Full,
            DividerOrientation::Horizontal,
            DividerWeight::Regular,
            false,
        ),
        (
            DividerInset::Leading,
            DividerOrientation::Vertical,
            DividerWeight::Heavy,
            false,
        ),
        (
            DividerInset::Middle,
            DividerOrientation::Horizontal,
            DividerWeight::Heavy,
            true,
        ),
    ] {
        let d = divider::<Plain>(
            DividerOptions::new()
                .inset(inset)
                .orientation(orient)
                .weight(weight)
                .decorative(deco)
                .label("Section break")
                .data("data-div", "1"),
        )
        .expect("valid divider");
        assert!(validate_tree(&d).is_ok());
    }
    let dv = divider::<Plain>(DividerOptions::new().vertical().label("Split"))
        .expect("valid vertical divider");
    assert!(render_node(&dv).contains("aria-orientation=\"vertical\""));
    assert!(divider::<Plain>(DividerOptions::new().data("bad", "1")).is_none());
}
