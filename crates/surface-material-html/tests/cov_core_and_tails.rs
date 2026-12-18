use surface_material_html::{
    app_scaffold, badge, banner, baseline_button, button, button_group, card, checkbox, chip,
    chip_group, css, dialog, extended_fab, fab, fab_menu, icon_button, list, menu, nav_drawer,
    nav_rail, radio, radio_group, render_node, scroll_field, search, segmented_button, select,
    slider, snackbar, split_button, switch, table, tabs, text_field, top_app_bar, validate_tree,
    AppScaffoldOptions, BadgeOptions, BannerOptions, BannerSeverity, BaselineButtonOptions,
    ButtonAction, ButtonGroupItem, ButtonGroupOptions, ButtonOptions, ButtonSize, CardButtonAction,
    CardContent, CardOptions, CheckboxOptions, ChipAction, ChipGroupOptions, ChipKind, ChipOptions,
    ChipRemoveAction, DialogOptions, Element, ExtendedFabOptions, FabMenuItem, FabMenuOptions,
    FabOptions, Host, Href, IconButtonOptions, ListItem, ListItemAction, ListOptions, MenuItem,
    MenuItemAction, MenuOptions, MenuPlacement, NavDestination, NavDrawerOptions, NavDrawerSection,
    NavRailOptions, Node, Plain, RadioGroupOptions, RadioOption, RadioOptions, ScrollFieldKind,
    ScrollFieldOptions, SearchOptions, SearchSuggestion, SearchSuggestionAction, SegmentAction,
    SegmentItem, SegmentedButtonOptions, SelectItem, SelectOption, SelectOptions, SliderOptions,
    SnackbarOptions, SplitButtonOptions, SubmitAction, SwitchOptions, TabItem, TableAlign,
    TableColumn, TableDensity, TableOptions, TableRow, TableSort, TabsOptions, TextFieldAdornments,
    TextFieldKind, TextFieldLines, TextFieldOptions, TopAppBarOptions, ValidationError,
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
fn feedback_density_and_edge_branches() {
    // Chip: density, Filter + Command (selected + disabled), Submit disabled, invalid data, invalid remove submit form
    let ch_cmd = chip(
        ChipOptions::<TestHost>::new("ch-cmd", "Filter")
            .kind(ChipKind::Filter)
            .action(ChipAction::Command("on_chip"))
            .selected(true)
            .disabled(true)
            .density(Density::Compact)
            .data("data-ch", "1"),
    )
    .expect("valid command filter chip");
    let dbg = format!("{ch_cmd:?}");
    assert!(dbg.contains("aria-pressed"));
    assert!(dbg.contains("on_chip"));

    let ch_sub_dis = chip(
        ChipOptions::<Plain>::new("ch-sub", "Tag")
            .action(ChipAction::Submit(SubmitAction::new()))
            .disabled(true)
            .density(Density::Comfortable),
    )
    .expect("valid disabled submit chip");
    assert!(render_node(&ch_sub_dis).contains("disabled"));

    assert!(chip(ChipOptions::<Plain>::new("ch-bad-d", "Tag").data("bad", "1")).is_none());
    assert!(chip(
        ChipOptions::<Plain>::new("ch-bad-rm", "Tag")
            .remove(ChipRemoveAction::Submit(SubmitAction::new().form("bad id")))
    )
    .is_none());
    assert!(chip(
        ChipOptions::<Plain>::new("ch-bad-rmd", "Tag")
            .remove(ChipRemoveAction::Submit(SubmitAction::new()))
            .data("bad", "1")
    )
    .is_none());

    // ChipGroup: density + invalid data
    let cg = chip_group(
        ChipGroupOptions::<Plain>::new("cg-1", "Tags")
            .chip(slot("A"))
            .density(Density::Compact),
    )
    .expect("valid chip group");
    assert!(validate_tree(&cg).is_ok());
    assert!(
        chip_group(ChipGroupOptions::<Plain>::new("cg-bad", "Tags").data("bad", "1")).is_none()
    );

    // Badge: invalid data
    assert!(badge::<Plain>(BadgeOptions::dot().data("bad", "1")).is_none());

    // Snackbar: density, blank dismiss_label fallback -> "Dismiss", timeout_ms(0), invalid data
    let sb = snackbar(
        SnackbarOptions::<Plain>::new("sb-1", "Saved")
            .dismissible(true)
            .dismiss_label("  ")
            .timeout_ms(0)
            .density(Density::Compact),
    )
    .expect("valid snackbar");
    let sb_html = render_node(&sb);
    assert!(sb_html.contains("aria-label=\"Dismiss\""));
    assert!(validate_tree(&sb).is_ok());
    assert!(snackbar(SnackbarOptions::<Plain>::new("sb-bad", "Saved").data("bad", "1")).is_none());

    // Banner: density, role("status"), show_icon(false), invalid data
    let bn = banner(
        BannerOptions::<Plain>::new("bn-1", "Heads up")
            .severity(BannerSeverity::Error)
            .role("status")
            .show_icon(false)
            .density(Density::Compact),
    )
    .expect("valid banner");
    assert!(render_node(&bn).contains("role=\"status\""));
    assert!(validate_tree(&bn).is_ok());
    assert!(banner(BannerOptions::<Plain>::new("bn-bad", "Hi").data("bad", "1")).is_none());
}

#[test]
fn card_heading_levels_density_and_error_paths() {
    for level in [4u8, 5, 6] {
        let id = format!("card-h{level}");
        let c = card(
            CardOptions::<Plain>::new(&id)
                .heading_level(level)
                .density(Density::Compact),
            CardContent::new().title("Title").subtitle("Sub"),
        )
        .expect("valid card");
        let html = render_node(&c);
        assert!(html.contains(&format!("<h{level}")));
        assert!(validate_tree(&c).is_ok());
    }

    // Passive card with name only (no title/subtitle)
    let passive_named = card(
        CardOptions::<Plain>::new("card-named").name("Summary card"),
        CardContent::new().supporting("Details"),
    )
    .expect("valid named passive card");
    assert!(validate_tree(&passive_named).is_ok());

    // Button card with name only (no title/subtitle)
    let press_named = card(
        CardOptions::<Plain>::new("card-press-named")
            .name("Select plan")
            .press(CardButtonAction::Submit(SubmitAction::new())),
        CardContent::new().supporting("Monthly"),
    )
    .expect("valid named press card");
    assert!(validate_tree(&press_named).is_ok());

    // Error paths across Passive, Link, Press, Toggle
    assert!(card(
        CardOptions::<Plain>::new("c-bad-p").data("bad", "1"),
        CardContent::new().title("T"),
    )
    .is_none());
    assert!(card(
        CardOptions::<Plain>::new("c-bad-l")
            .link(href("/x"))
            .data("bad", "1"),
        CardContent::new().title("T"),
    )
    .is_none());
    assert!(card(
        CardOptions::<Plain>::new("c-bad-pr")
            .press(CardButtonAction::Submit(SubmitAction::new().form("bad id"))),
        CardContent::new().title("T"),
    )
    .is_none());
    assert!(card(
        CardOptions::<Plain>::new("c-bad-prd")
            .press(CardButtonAction::Submit(SubmitAction::new()))
            .data("bad", "1"),
        CardContent::new().title("T"),
    )
    .is_none());
    assert!(card(
        CardOptions::<Plain>::new("c-bad-t")
            .toggle(true, CardButtonAction::Submit(SubmitAction::new()))
            .data("bad", "1"),
        CardContent::new().title("T"),
    )
    .is_none());
}

#[test]
fn selection_text_field_table_and_css_tails() {
    // Switch, Radio, RadioGroup, Select densities & edge branches
    let sw = switch(SwitchOptions::<Plain>::new("sw-d", "n", "Alerts").density(Density::Compact))
        .expect("valid switch");
    assert!(validate_tree(&sw).is_ok());
    assert!(switch(SwitchOptions::<Plain>::new("sw-b", "n", "A").data("bad", "1")).is_none());

    let rd = radio(RadioOptions::<Plain>::new("rd-d", "g", "v", "Opt").density(Density::Compact))
        .expect("valid radio");
    assert!(validate_tree(&rd).is_ok());

    let rg_dis = radio_group(
        RadioGroupOptions::<Plain>::new("rg-dis", "plan", "Plan")
            .option(RadioOption::new("rg-1", "a", "A"))
            .disabled(true)
            .error("Suppressed")
            .supporting_text("Pick one")
            .density(Density::Compact),
    )
    .expect("valid disabled radio group");
    let rg_html = render_node(&rg_dis);
    assert!(rg_html.contains("sm-radio-group--disabled"));
    assert!(rg_html.contains("Pick one"));
    assert!(validate_tree(&rg_dis).is_ok());
    assert!(radio_group(
        RadioGroupOptions::<Plain>::new("rg-bad", "p", "P")
            .option(RadioOption::new("rg-b1", "a", "A"))
            .data("bad", "1")
    )
    .is_none());

    // Select with placeholder and no selected_value (selects placeholder) + supporting_text + group error + density + invalid data
    let sel = select(
        SelectOptions::<Plain>::new("sel-ph", "country", "Country")
            .placeholder("Choose country")
            .option("tw", "Taiwan")
            .supporting_text("Your billing country")
            .density(Density::Compact),
    )
    .expect("valid select with placeholder");
    let sel_html = render_node(&sel);
    assert!(sel_html.contains("Choose country"));
    assert!(sel_html.contains("Your billing country"));
    assert!(sel_html.contains("selected"));
    assert!(validate_tree(&sel).is_ok());
    assert!(select(
        SelectOptions::<Plain>::new("sel-bg", "c", "C").item(SelectItem::Group {
            label: "Grp",
            disabled: false,
            options: vec![SelectOption::new("v", " ")],
        })
    )
    .is_none());
    assert!(select(SelectOptions::<Plain>::new("sel-b", "c", "C").data("bad", "1")).is_none());

    // TextField: Search/Tel/Url/Number kinds, Multiline via fixed_rows, TextFieldAdornments::new,
    // disabled(true).disabled(false), readonly(true).readonly(false), blank spoken_name affix, density
    let _adorn = TextFieldAdornments::new();
    for (i, kind) in [
        TextFieldKind::Search,
        TextFieldKind::Tel,
        TextFieldKind::Url,
        TextFieldKind::Number,
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("tf-k{i}");
        let node = text_field(
            TextFieldOptions::<Plain>::new(&id, "v", "Field")
                .kind(kind)
                .disabled(true)
                .disabled(false)
                .readonly(true)
                .readonly(false)
                .prefix("$", "  ")
                .density(Density::Compact),
        )
        .expect("valid typed text field");
        assert!(validate_tree(&node).is_ok());
    }

    let tf_multi = text_field(
        TextFieldOptions::<Plain>::new("tf-ml", "bio", "Bio")
            .lines(TextFieldLines::fixed_rows(4))
            .value("Hello multiline"),
    )
    .expect("valid multiline text field");
    let tf_html = render_node(&tf_multi);
    assert!(tf_html.contains("rows=\"4\""));
    assert!(tf_html.contains("Hello multiline"));
    assert!(validate_tree(&tf_multi).is_ok());

    // Table: full single-monomorphization coverage on Plain
    let tbl = table(
        TableOptions::<Plain>::new("tbl-d", "Users")
            .show_caption(true)
            .selectable(true)
            .select_all_label("  ")
            .density(TableDensity::Dense)
            .scale_density(Density::Compact)
            .column(
                TableColumn::new("name", "Name")
                    .align(TableAlign::Start)
                    .sort(TableSort::Ascending)
                    .header_slot(slot("User Name")),
            )
            .columns([TableColumn::new("score", "Score")
                .align(TableAlign::End)
                .sort(TableSort::Descending)])
            .row(
                TableRow::new("r1", [slot("Alice"), slot("99")])
                    .selected(true)
                    .selection(slot("Sel"))
                    .data("data-r", "1"),
            )
            .rows([TableRow::new("r2", [slot("Bob"), slot("80")])])
            .data("data-t", "1"),
    )
    .expect("valid table");
    let tbl_html = render_node(&tbl);
    assert!(tbl_html.contains("Select all rows"));
    assert!(validate_tree(&tbl).is_ok());

    let tbl_select_slot = table(
        TableOptions::<Plain>::new("tbl-ss", "Empty")
            .selectable(true)
            .select_all(slot("All"))
            .column(
                TableColumn::new("c1", "Col")
                    .align(TableAlign::Center)
                    .sort(TableSort::None),
            )
            .empty_state(slot("Nothing here")),
    )
    .expect("valid empty slot table");
    assert!(validate_tree(&tbl_select_slot).is_ok());

    let tbl_empty_text = table(
        TableOptions::<Plain>::new("tbl-et", "Empty text")
            .selectable(true)
            .select_all_label("Pick all")
            .column(TableColumn::new("c1", "Col"))
            .empty_text("No rows"),
    )
    .expect("valid empty text table");
    assert!(validate_tree(&tbl_empty_text).is_ok());

    let tbl_empty_default = table(
        TableOptions::<Plain>::new("tbl-ed", "Empty default").column(TableColumn::new("c1", "Col")),
    )
    .expect("valid default empty table");
    assert!(validate_tree(&tbl_empty_default).is_ok());

    assert!(
        table(TableOptions::<Plain>::new("bad id", "U").column(TableColumn::new("c1", "N")))
            .is_none()
    );
    assert!(table(
        TableOptions::<Plain>::new("tbl-bc", "U").column(TableColumn::new("bad id", "N"))
    )
    .is_none());
    assert!(
        table(TableOptions::<Plain>::new("tbl-bl", "U").column(TableColumn::new("c1", " ")))
            .is_none()
    );
    assert!(table(
        TableOptions::<Plain>::new("tbl-br", "U")
            .column(TableColumn::new("c1", "N"))
            .row(TableRow::new("bad id", [slot("A")]))
    )
    .is_none());
    assert!(table(
        TableOptions::<Plain>::new("tbl-brc", "U")
            .column(TableColumn::new("c1", "N"))
            .row(TableRow::new("r1", [slot("A"), slot("B")]))
    )
    .is_none());
    assert!(table(
        TableOptions::<Plain>::new("tbl-brd", "U")
            .column(TableColumn::new("c1", "N"))
            .row(TableRow::new("r1", [slot("A")]).data("bad", "1"))
    )
    .is_none());
    assert!(table(
        TableOptions::<Plain>::new("tbl-bd", "U")
            .column(TableColumn::new("c1", "N"))
            .data("bad", "1")
    )
    .is_none());

    // CSS helper
    let combined =
        css::generate_combined_css_with_parts("/*t*/", "/*b*/", "/*btn*/", "/*tf*/", "/*c*/");
    assert!(combined.contains("/*t*/"));
    assert!(combined.contains("/*c*/"));
}

#[test]
fn navigation_menu_button_checkbox_dialog_tabs_validate_and_href_tails() {
    // Navigation densities & invalid data
    let bar = top_app_bar(TopAppBarOptions::<Plain>::new("tab-d", "App").density(Density::Compact))
        .expect("valid top app bar");
    assert!(validate_tree(&bar).is_ok());
    assert!(top_app_bar(TopAppBarOptions::<Plain>::new("tab-b", "App").data("bad", "1")).is_none());

    let rail = nav_rail(
        NavRailOptions::<Plain>::new("nr-d", "Nav")
            .destination(NavDestination::new(
                "nrd1",
                "Home",
                href("/"),
                MaterialSymbol::Home,
            ))
            .density(Density::Compact),
    )
    .expect("valid nav rail");
    assert!(validate_tree(&rail).is_ok());
    assert!(nav_rail(
        NavRailOptions::<Plain>::new("nr-b", "Nav")
            .destination(NavDestination::new(
                "nrb1",
                "Home",
                href("/"),
                MaterialSymbol::Home
            ))
            .data("bad", "1")
    )
    .is_none());
    assert!(
        nav_rail(NavRailOptions::<Plain>::new("nr-bd", "Nav").destination(
            NavDestination::new("nrbd1", "Home", href("/"), MaterialSymbol::Home).data("bad", "1")
        ))
        .is_none()
    );

    let drawer = nav_drawer(
        NavDrawerOptions::<Plain>::new("nd-d", "Menu")
            .section(NavDrawerSection::new([NavDestination::new(
                "ndd1",
                "Home",
                href("/"),
                MaterialSymbol::Home,
            )]))
            .density(Density::Compact),
    )
    .expect("valid nav drawer");
    assert!(validate_tree(&drawer).is_ok());
    assert!(nav_drawer(
        NavDrawerOptions::<Plain>::new("nd-b", "Menu")
            .section(NavDrawerSection::new([NavDestination::new(
                "ndb1",
                "Home",
                href("/"),
                MaterialSymbol::Home,
            )]))
            .data("bad", "1")
    )
    .is_none());
    assert!(
        nav_drawer(
            NavDrawerOptions::<Plain>::new("nd-bd", "Menu").section(NavDrawerSection::new([
                NavDestination::new("ndbd1", "Home", href("/"), MaterialSymbol::Home)
                    .data("bad", "1")
            ]))
        )
        .is_none()
    );

    assert!(
        app_scaffold(AppScaffoldOptions::<Plain>::new("sc-b", slot("Main")).data("bad", "1"))
            .is_none()
    );

    // Menu: TopStart, TopEnd, density, invalid submit form, invalid data
    for (i, placement) in [MenuPlacement::TopStart, MenuPlacement::TopEnd]
        .into_iter()
        .enumerate()
    {
        let id = format!("mn-p{i}");
        let m = menu(
            MenuOptions::<Plain>::new(&id, slot("Actions"))
                .placement(placement)
                .density(Density::Compact)
                .item(MenuItem::new(
                    "Go",
                    MenuItemAction::Submit(SubmitAction::new()),
                )),
        )
        .expect("valid menu");
        assert!(validate_tree(&m).is_ok());
    }
    assert!(menu(
        MenuOptions::<Plain>::new("mn-bf", slot("A")).item(MenuItem::new(
            "Go",
            MenuItemAction::Submit(SubmitAction::new().form("bad id"))
        ))
    )
    .is_none());
    assert!(menu(
        MenuOptions::<Plain>::new("mn-bd", slot("A"))
            .data("bad", "1")
            .item(MenuItem::new(
                "Go",
                MenuItemAction::Submit(SubmitAction::new())
            ))
    )
    .is_none());
    assert!(menu(
        MenuOptions::<Plain>::new("mn-bid", slot("A")).item(
            MenuItem::new("Go", MenuItemAction::Submit(SubmitAction::new())).data("bad", "1")
        )
    )
    .is_none());

    // Button: Medium size, density, BaselineButtonOptions::density, empty submit name, blank accessible_name, disabled non-link, invalid submit form
    let btn = button(
        ButtonOptions::<Plain>::new(
            "btn-m",
            "Save",
            ButtonAction::Submit(SubmitAction::new().name("")),
        )
        .size(ButtonSize::Medium)
        .accessible_name("  ")
        .disabled(true)
        .density(Density::Compact),
    )
    .expect("valid medium disabled button");
    let btn_html = render_node(&btn);
    assert!(btn_html.contains("sm-button--medium"));
    assert!(btn_html.contains("disabled"));
    assert!(validate_tree(&btn).is_ok());
    let base_btn = baseline_button(
        BaselineButtonOptions::<Plain>::new(
            "bbtn-d",
            "Go",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .density(Density::Compact),
    )
    .expect("valid baseline button");
    assert!(validate_tree(&base_btn).is_ok());
    assert!(button(ButtonOptions::<Plain>::new(
        "btn-bf",
        "Save",
        ButtonAction::Submit(SubmitAction::new().form("bad id")),
    ))
    .is_none());

    // Checkbox: checked(false), indeterminate(true).indeterminate(false), density, invalid data
    let cb = checkbox(
        CheckboxOptions::<Plain>::new("cb-ind", "agree", "Agree")
            .checked(false)
            .indeterminate(true)
            .indeterminate(false)
            .density(Density::Compact),
    )
    .expect("valid checkbox");
    assert!(validate_tree(&cb).is_ok());
    assert!(checkbox(CheckboxOptions::<Plain>::new("cb-b", "a", "A").data("bad", "1")).is_none());

    // Dialog: actions([...]), density, invalid data
    let dlg = dialog(
        DialogOptions::<Plain>::new("dlg-d", "Confirm")
            .actions([slot("Cancel"), slot("OK")])
            .density(Density::Compact),
    )
    .expect("valid dialog");
    assert!(validate_tree(&dlg).is_ok());
    assert!(dialog(DialogOptions::<Plain>::new("dlg-b", "C").data("bad", "1")).is_none());

    // Tabs: on_change, density, invalid data
    let tb = tabs(
        TabsOptions::<TestHost>::new("tabs-h", "Sections")
            .tab(TabItem::new("t1", "One", "panel1".into()))
            .on_change("on_tab")
            .density(Density::Compact),
    )
    .expect("valid host tabs");
    assert!(format!("{tb:?}").contains("on_tab"));
    assert!(tabs(
        TabsOptions::<Plain>::new("tabs-b", "S")
            .tab(TabItem::new("tb1", "One", slot("P")))
            .data("bad", "1")
    )
    .is_none());

    // Validate: DanglingAriaLabelledBy, nested tabindex, nested interactive role
    let dangling_labelled = Element::<Plain>::new("div")
        .attr("aria-labelledby", "nonexistent-title")
        .into_node();
    let errs = validate_tree(&dangling_labelled).unwrap_err();
    assert!(errs
        .iter()
        .any(|e| matches!(e, ValidationError::DanglingAriaLabelledBy { .. })));

    let nested_tabindex = Element::<Plain>::new("button")
        .child(Element::new("span").attr("tabindex", "0").into_node())
        .into_node();
    assert!(validate_tree(&nested_tabindex).is_err());

    let nested_role = Element::<Plain>::new("button")
        .child(Element::new("span").attr("role", "button").into_node())
        .into_node();
    assert!(validate_tree(&nested_role).is_err());

    // Href: AsRef<str> and Display
    let h = href("/docs");
    assert_eq!(AsRef::<str>::as_ref(&h), "/docs");
    assert_eq!(format!("{h}"), "/docs");
}

#[test]
fn remaining_error_and_roving_paths_across_extended_families() {
    let bad_submit = SubmitAction::new().form("bad id");

    // node.rs apply_submit_attrs invalid form + error propagation in fab, extended_fab, fab_menu,
    // icon_button, segmented_button, search, split_button, list, button_group
    assert!(fab(FabOptions::<Plain>::new(
        "f-bf",
        "Add",
        MaterialSymbol::Add,
        ButtonAction::Submit(bad_submit.clone())
    ))
    .is_none());
    assert!(extended_fab(ExtendedFabOptions::<Plain>::new(
        "ef-bf",
        "Add",
        ButtonAction::Submit(bad_submit.clone())
    ))
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<Plain>::new("fm-bf", "Actions", MaterialSymbol::Add).entry(
            FabMenuItem::new(
                "Save",
                MaterialSymbol::Check,
                ButtonAction::Submit(bad_submit.clone())
            )
        )
    )
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<Plain>::new("fm-brd", "Actions", MaterialSymbol::Add)
            .data("bad", "1")
            .entry(FabMenuItem::new(
                "Save",
                MaterialSymbol::Check,
                ButtonAction::Submit(SubmitAction::new()),
            ))
    )
    .is_none());

    assert!(icon_button(IconButtonOptions::<Plain>::new(
        "ib-bf",
        "Add",
        MaterialSymbol::Add,
        ButtonAction::Submit(bad_submit.clone())
    ))
    .is_none());
    assert!(icon_button(
        IconButtonOptions::<Plain>::new(
            "ib-bd",
            "Add",
            MaterialSymbol::Add,
            ButtonAction::Submit(SubmitAction::new())
        )
        .data("bad", "1")
    )
    .is_none());

    assert!(scroll_field(
        ScrollFieldOptions::<Plain>::new(
            "sf-bd",
            "n",
            "N",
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

    // SegmentedButton: no selected segment -> falls back to first enabled segment; plus bad form/data
    let seg_none_sel = segmented_button(
        SegmentedButtonOptions::<Plain>::new("seg-unsel", "Choice").segments([
            SegmentItem::new("su1", "One", SegmentAction::Submit(SubmitAction::new()))
                .disabled(true),
            SegmentItem::new("su2", "Two", SegmentAction::Submit(SubmitAction::new())),
        ]),
    )
    .expect("valid unselected segmented button");
    assert!(validate_tree(&seg_none_sel).is_ok());

    assert!(segmented_button(
        SegmentedButtonOptions::<Plain>::new("seg-bf", "C").segments([
            SegmentItem::new("s1", "A", SegmentAction::Submit(bad_submit.clone())),
            SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<Plain>::new("seg-bd", "C")
            .data("bad", "1")
            .segments([
                SegmentItem::new("s1", "A", SegmentAction::Submit(SubmitAction::new())),
                SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
            ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<Plain>::new("seg-bid", "C").segments([
            SegmentItem::new("s1", "A", SegmentAction::Submit(SubmitAction::new()))
                .data("bad", "1"),
            SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());

    // Search bad submit form
    assert!(
        search(
            SearchOptions::<Plain>::new("s-bf", "q", "Find").suggestion(SearchSuggestion::new(
                "sg1",
                "Go",
                SearchSuggestionAction::Submit(bad_submit.clone())
            ))
        )
        .is_none()
    );

    // SplitButton bad submit form, bad data, bad menu item
    assert!(split_button(
        SplitButtonOptions::<Plain>::new("sb-bf", "Go", ButtonAction::Submit(bad_submit.clone()))
            .item(MenuItem::new(
                "Sub",
                MenuItemAction::Submit(SubmitAction::new())
            ))
    )
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<Plain>::new("sb-bd", "Go", ButtonAction::Submit(SubmitAction::new()))
            .data("bad", "1")
            .item(MenuItem::new(
                "Sub",
                MenuItemAction::Submit(SubmitAction::new())
            ))
    )
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<Plain>::new("sb-bi", "Go", ButtonAction::Submit(SubmitAction::new()))
            .item(MenuItem::new(
                "Sub",
                MenuItemAction::Submit(bad_submit.clone())
            ))
    )
    .is_none());

    // Slider bad data
    assert!(slider(SliderOptions::<Plain>::new("sl-bd", "v", "V").data("bad", "1")).is_none());

    // List: Submit/Command at roving_index=0 + bad form + bad data
    let lst_cmd = list(
        ListOptions::<TestHost>::new("l-cmd", "Actions")
            .item(ListItem::new("lc1", "Run").action(ListItemAction::Command("on_run"))),
    )
    .expect("valid command list");
    assert!(format!("{lst_cmd:?}").contains("tabindex"));
    assert!(list(
        ListOptions::<Plain>::new("l-bf", "A")
            .item(ListItem::new("li1", "X").action(ListItemAction::Submit(bad_submit.clone())))
    )
    .is_none());
    assert!(list(
        ListOptions::<Plain>::new("l-bd", "A")
            .data("bad", "1")
            .item(ListItem::new("li1", "X"))
    )
    .is_none());
    assert!(list(
        ListOptions::<Plain>::new("l-bid", "A").item(ListItem::new("li1", "X").data("bad", "1"))
    )
    .is_none());

    // ButtonGroup bad submit form, bad root data, bad item data
    assert!(
        button_group(ButtonGroupOptions::<Plain>::new("bg-bf", "G").items([
            ButtonGroupItem::new("b1", "A", ButtonAction::Submit(bad_submit)),
            ButtonGroupItem::new("b2", "B", ButtonAction::Submit(SubmitAction::new())),
        ]))
        .is_none()
    );
    assert!(button_group(
        ButtonGroupOptions::<Plain>::new("bg-bd", "G")
            .data("bad", "1")
            .items([
                ButtonGroupItem::new("b1", "A", ButtonAction::Submit(SubmitAction::new())),
                ButtonGroupItem::new("b2", "B", ButtonAction::Submit(SubmitAction::new())),
            ])
    )
    .is_none());
    assert!(
        button_group(
            ButtonGroupOptions::<Plain>::new("bg-bid", "G").items([
                ButtonGroupItem::new("b1", "A", ButtonAction::Submit(SubmitAction::new()))
                    .data("bad", "1"),
                ButtonGroupItem::new("b2", "B", ButtonAction::Submit(SubmitAction::new())),
            ])
        )
        .is_none()
    );
}

#[test]
fn selection_controls_reject_unlabelled_or_unaddressable_form_fields() {
    for (id, name, label) in [
        ("bad id", "plan", "Plan"),
        ("valid", "  ", "Plan"),
        ("valid", "plan", "\t"),
    ] {
        assert!(switch(SwitchOptions::<Plain>::new(id, name, label)).is_none());
        assert!(radio(RadioOptions::<Plain>::new(id, name, "basic", label)).is_none());
        assert!(
            select(SelectOptions::<Plain>::new(id, name, label).option("basic", "Basic")).is_none()
        );
        let group = RadioGroupOptions::<Plain>::new(id, name, label)
            .option(RadioOption::new("basic", "basic", "Basic"));
        assert!(radio_group(group).is_none());
    }
    for (value, label) in [("", "Premium"), ("premium", " ")] {
        let options = RadioGroupOptions::<Plain>::new("plans", "plan", "Plan")
            .option(RadioOption::new("basic", "basic", "Basic"))
            .option(RadioOption::new("premium", value, label));
        assert!(
            radio_group(options).is_none(),
            "a partial group would change the available choices"
        );
    }
}

#[test]
fn navigation_requires_labelled_landmarks_and_valid_destinations() {
    for (id, label, child, title) in [
        ("nav links", "Main", "home", "Home"),
        ("links", "  ", "home", "Home"),
        ("links", "Main", "bad link", "Home"),
        ("links", "Main", "home", " "),
    ] {
        let entry = || NavDestination::new(child, title, href("/"), MaterialSymbol::Home);
        assert!(nav_rail(NavRailOptions::<Plain>::new(id, label).destination(entry())).is_none());
        let drawer =
            NavDrawerOptions::<Plain>::new(id, label).section(NavDrawerSection::new([entry()]));
        assert!(nav_drawer(drawer).is_none());
    }
    let tree = app_scaffold(AppScaffoldOptions::<Plain>::new(
        "content",
        slot("Main content"),
    ))
    .unwrap();
    validate_tree(&tree).unwrap();
    let html = render_node(&tree);
    assert!(html.contains("<main"));
    assert!(html.contains("Main content"));
    assert!(!html.contains("sm-scaffold__top-bar"));
    assert!(!html.contains("sm-scaffold__nav"));
}

#[test]
fn blank_feedback_and_incomplete_data_attributes_do_not_render() {
    assert!(chip(ChipOptions::<Plain>::new("filter", " ")).is_none());
    assert!(chip_group(ChipGroupOptions::<Plain>::new("filters", " ").chip(slot("One"))).is_none());
    assert!(banner(BannerOptions::<Plain>::new("banner", "\n ")).is_none());
    assert!(snackbar(SnackbarOptions::<Plain>::new("bad id", "Saved")).is_none());
    assert!(badge::<Plain>(BadgeOptions::dot().data("data-", "n")).is_none());
    let valid = badge::<Plain>(BadgeOptions::dot().data("data-test_1", "v")).unwrap();
    assert!(render_node(&valid).contains(r#"data-test_1="v""#));
}

#[test]
fn equality_detects_changes_to_the_tag_attributes_listener_and_content() {
    use surface_material_html::Event;
    let build = |tag, label, action, text| {
        Element::<TestHost>::new(tag)
            .attr("aria-label", label)
            .event(Event::Click, action)
            .text(text)
    };
    let save = build("button", "Save file", "save", "Save");
    assert_eq!(save, build("button", "Save file", "save", "Save"));
    assert_ne!(save, build("a", "Save file", "save", "Save"));
    assert_ne!(save, build("button", "Save copy", "save", "Save"));
    assert_ne!(save, build("button", "Save file", "save_copy", "Save"));
    assert_ne!(save, build("button", "Save file", "save", "Save now"));
}
