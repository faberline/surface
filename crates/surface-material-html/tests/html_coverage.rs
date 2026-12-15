use surface_material_html::{
    app_scaffold, badge, banner, baseline_button, button, card, checkbox, chip, chip_group, dialog,
    menu, nav_drawer, nav_rail, radio, radio_group, render_node, render_nodes, select, snackbar,
    switch, table, tabs, text_field, top_app_bar, validate_tree, AppScaffoldOptions, BadgeOptions,
    BannerOptions, BannerSeverity, BaselineButtonOptions, ButtonAction, ButtonAppearance,
    ButtonIcon, ButtonOptions, ButtonShape, ButtonSize, CardAction, CardButtonAction, CardContent,
    CardKind, CardOptions, CardTag, CheckboxOptions, ChipAction, ChipGroupOptions, ChipKind,
    ChipOptions, ChipRemoveAction, DialogOptions, Element, Event, Host, Href, IconSource,
    MenuEntry, MenuItem, MenuItemAction, MenuOptions, MenuPlacement, NavDestination, NavDrawerKind,
    NavDrawerOptions, NavDrawerSection, NavRailOptions, Node, Plain, RadioGroupOptions,
    RadioOption, RadioOptions, RadioOrientation, SelectAppearance, SelectItem, SelectOption,
    SelectOptions, SnackbarOptions, SubmitAction, SwitchOptions, TabItem, TableAlign, TableColumn,
    TableDensity, TableOptions, TableRow, TableSort, TabsOptions, TextFieldAppearance,
    TextFieldCounterOptions, TextFieldKind, TextFieldLines, TextFieldOptions, TopAppBarAppearance,
    TopAppBarOptions,
};
use surface_material_tokens::MaterialSymbol;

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
fn node_and_element_builders_clone_eq_debug_and_data_validation() {
    let el: Element<TestHost> = Element::new("div")
        .attr("id", "box")
        .opt_attr("title", Some("Hello"))
        .opt_attr("data-skip", None::<&str>)
        .flag("hidden", true)
        .event(Event::Click, "on_click")
        .children([Node::text("a"), Node::slot("slot-1".to_owned())]);

    let node = Node::element(el.clone());
    assert_eq!(node.clone(), Node::Element(el.clone()));
    assert_ne!(node, Node::text("a"));
    assert!(format!("{node:?}").contains("Element"));
    assert!(format!("{:?}", Node::<TestHost>::text("x")).contains("Text"));
    assert!(format!("{:?}", Node::<TestHost>::slot("s".into())).contains("Slot"));
    assert_eq!(
        Node::<TestHost>::slot("s".into()).clone(),
        Node::slot("s".into())
    );
    assert_eq!(Node::<TestHost>::text("t").clone(), Node::text("t"));
    assert_eq!(
        render_nodes(&[Node::<Plain>::text("hi"), Node::text("!")]),
        "hi!"
    );

    assert!(button(
        ButtonOptions::<Plain>::new("b1", "Go", ButtonAction::Submit(SubmitAction::new()))
            .data("onclick", "alert(1)")
    )
    .is_none());
    assert!(button(
        ButtonOptions::<Plain>::new("b2", "Go", ButtonAction::Submit(SubmitAction::new()))
            .data("data-BAD", "1")
    )
    .is_none());
}

#[test]
fn navigation_variants_slots_and_invalid_inputs() {
    for (level, tag) in [
        (1, "h1"),
        (2, "h2"),
        (3, "h3"),
        (4, "h4"),
        (5, "h5"),
        (6, "h6"),
    ] {
        let bar = top_app_bar(
            TopAppBarOptions::<TestHost>::new("bar", "Title")
                .heading_level(level)
                .appearance(match level {
                    1 => TopAppBarAppearance::Small,
                    2 => TopAppBarAppearance::CenterAligned,
                    3 => TopAppBarAppearance::Medium,
                    _ => TopAppBarAppearance::Large,
                })
                .elevated(level % 2 == 0)
                .leading("menu".into())
                .action("search".into())
                .actions(["more".into()])
                .data("data-bar", "1"),
        )
        .unwrap();
        assert!(format!("{bar:?}").contains(tag));
    }
    assert!(top_app_bar(TopAppBarOptions::<Plain>::new("bar", "Title").heading_level(0)).is_none());
    assert!(top_app_bar(TopAppBarOptions::<Plain>::new("bar", "Title").heading_level(7)).is_none());
    assert!(top_app_bar(TopAppBarOptions::<Plain>::new(" ", "Title")).is_none());
    assert!(top_app_bar(TopAppBarOptions::<Plain>::new("bar", "   ")).is_none());

    let rail = nav_rail(
        NavRailOptions::<Plain>::new("rail", "Main")
            .header(slot("HDR"))
            .destination(
                NavDestination::new("d1", "Inbox", href("/inbox"), MaterialSymbol::Home)
                    .active_icon(MaterialSymbol::Check)
                    .active(true)
                    .badge_dot()
                    .data("data-dest", "1"),
            )
            .destinations([
                NavDestination::new("d2", "Drafts", href("/drafts"), MaterialSymbol::Edit)
                    .badge("4"),
                NavDestination::new("d3", "Locked", href("/locked"), MaterialSymbol::Settings)
                    .disabled(true),
            ])
            .footer(slot("FTR"))
            .data("data-rail", "1"),
    )
    .unwrap();
    let html = render_node(&rail);
    assert!(html.contains("sm-nav-rail__header"));
    assert!(html.contains("sm-nav-rail__footer"));
    assert!(html.contains("sm-nav-rail__badge--dot"));
    assert!(html.contains("aria-disabled"));
    assert!(validate_tree(&rail).is_ok());

    assert!(nav_rail(NavRailOptions::<Plain>::new("rail", "Main")).is_none());
    assert!(
        nav_rail(
            NavRailOptions::<Plain>::new("rail", "Main").destination(NavDestination::new(
                "bad id",
                "X",
                href("/x"),
                MaterialSymbol::Home,
            ))
        )
        .is_none()
    );

    let drawer = nav_drawer(
        NavDrawerOptions::<Plain>::modal("drawer", "Menu")
            .kind(NavDrawerKind::Modal)
            .open(true)
            .header(slot("Top"))
            .section(
                NavDrawerSection::new([
                    NavDestination::new("n1", "Home", href("/"), MaterialSymbol::Home)
                        .active_icon(MaterialSymbol::Check)
                        .active(true)
                        .badge("9"),
                    NavDestination::new("n2", "Off", href("/off"), MaterialSymbol::Close)
                        .disabled(true),
                ])
                .heading("Primary"),
            )
            .sections([NavDrawerSection::new([NavDestination::new(
                "n3",
                "Settings",
                href("/settings"),
                MaterialSymbol::Settings,
            )])])
            .footer(slot("Bottom"))
            .data("data-drawer", "1"),
    )
    .unwrap();
    let html = render_node(&drawer);
    assert!(html.contains("sm-drawer--modal"));
    assert!(html.contains("sm-drawer__scrim"));
    assert!(html.contains("sm-drawer__divider"));
    assert!(html.contains("sm-drawer__footer"));
    assert!(validate_tree(&drawer).is_ok());

    assert!(nav_drawer(NavDrawerOptions::<Plain>::new("d", "Label")).is_none());
    assert!(nav_drawer(
        NavDrawerOptions::<Plain>::new("d", "Label").section(NavDrawerSection::new([]))
    )
    .is_none());
    assert!(
        nav_drawer(
            NavDrawerOptions::<Plain>::new("d", "Label").section(NavDrawerSection::new([
                NavDestination::new("n", " ", href("/"), MaterialSymbol::Home)
            ]))
        )
        .is_none()
    );

    let scaffold = app_scaffold(
        AppScaffoldOptions::<Plain>::new("app", slot("Body"))
            .main_id("custom-main")
            .skip_link_label(None)
            .top_bar(slot("Top"))
            .navigation(slot("Nav"))
            .data("data-app", "1"),
    )
    .unwrap();
    let html = render_node(&scaffold);
    assert!(html.contains("id=\"custom-main\""));
    assert!(!html.contains("sm-scaffold__skip"));
    assert!(validate_tree(&scaffold).is_ok());
    assert!(app_scaffold(AppScaffoldOptions::<Plain>::new("bad id", slot("x"))).is_none());
    assert!(
        app_scaffold(AppScaffoldOptions::<Plain>::new("app", slot("x")).main_id("bad id"))
            .is_none()
    );
}

#[test]
fn selection_switch_radio_and_select_cover_all_options_and_errors() {
    let sw = switch(
        SwitchOptions::<TestHost>::new("sw1", "notify", "Notifications")
            .value("yes")
            .checked(true)
            .disabled(true)
            .required(true)
            .icons(false)
            .icons(true)
            .checked_icon(MaterialSymbol::Check)
            .unchecked_icon(MaterialSymbol::Close)
            .supporting_text("Receive alerts")
            .on_change("on_sw")
            .data("data-sw", "1"),
    )
    .unwrap();
    assert!(format!("{sw:?}").contains("sm-switch--disabled"));
    assert!(switch(SwitchOptions::<Plain>::new("", "n", "L")).is_none());

    let r = radio(
        RadioOptions::<TestHost>::new("r1", "plan", "pro", "Pro")
            .checked(true)
            .disabled(true)
            .required(true)
            .supporting_text("Best value")
            .on_change("on_radio")
            .data("data-r", "1"),
    )
    .unwrap();
    assert!(format!("{r:?}").contains("sm-radio--disabled"));
    assert!(radio(RadioOptions::<Plain>::new("r1", "plan", "", "Pro")).is_none());

    let rg = radio_group(
        RadioGroupOptions::<TestHost>::new("rg1", "tier", "Tier")
            .option(RadioOption::new("t1", "a", "A").supporting_text("Alpha"))
            .options([RadioOption::new("t2", "b", "B").disabled(true)])
            .selected_value("a")
            .orientation(RadioOrientation::Horizontal)
            .disabled(false)
            .required(true)
            .supporting_text("Pick one")
            .error("Required")
            .on_change("on_rg")
            .data("data-rg", "1"),
    )
    .unwrap();
    assert!(format!("{rg:?}").contains("sm-radio-group--horizontal"));
    assert!(format!("{rg:?}").contains("sm-radio-group--error"));
    assert!(radio_group(RadioGroupOptions::<Plain>::new("rg", "n", "L")).is_none());
    assert!(radio_group(
        RadioGroupOptions::<Plain>::new("rg", "n", "L").option(RadioOption::new(" ", "a", "A"))
    )
    .is_none());

    let sel = select(
        SelectOptions::<TestHost>::new("sel1", "country", "Country")
            .appearance(SelectAppearance::Filled)
            .placeholder("Choose...")
            .option("tw", "Taiwan")
            .select_option(SelectOption::new("jp", "Japan").disabled(true))
            .group("Europe", [SelectOption::new("de", "Germany")])
            .item(SelectItem::Group {
                label: "Disabled",
                disabled: true,
                options: vec![SelectOption::new("xx", "None")],
            })
            .items([SelectItem::Option(SelectOption::new("us", "USA"))])
            .selected_value("tw")
            .required(true)
            .disabled(false)
            .leading_icon(MaterialSymbol::Search)
            .supporting_text("Billing country")
            .error("Invalid")
            .on_change("on_sel")
            .data("data-sel", "1"),
    )
    .unwrap();
    assert!(format!("{sel:?}").contains("sm-select--filled"));
    assert!(format!("{sel:?}").contains("optgroup"));
    assert!(select(SelectOptions::<Plain>::new("", "n", "L")).is_none());
    assert!(select(
        SelectOptions::<Plain>::new("s", "n", "L").group(" ", [SelectOption::new("a", "A")])
    )
    .is_none());
    assert!(select(SelectOptions::<Plain>::new("s", "n", "L").option("a", " ")).is_none());
}

#[test]
fn feedback_chips_badges_snackbars_and_banners() {
    let c1 = chip(
        ChipOptions::<TestHost>::new("c1", "Rust")
            .kind(ChipKind::Suggestion)
            .disabled(true)
            .action(ChipAction::Link(href("/rust")))
            .data("data-c", "1"),
    )
    .unwrap();
    assert!(format!("{c1:?}").contains("sm-chip--suggestion"));

    let c2 = chip(
        ChipOptions::<TestHost>::new("c2", "Tag")
            .kind(ChipKind::Input)
            .selected(true)
            .disabled(true)
            .icon(MaterialSymbol::Home)
            .action(ChipAction::Command("cmd"))
            .remove(ChipRemoveAction::Command("rm"))
            .remove_label("Delete Tag")
            .data("data-c", "2"),
    )
    .unwrap();
    assert!(format!("{c2:?}").contains("Delete Tag"));

    let c3 = chip(
        ChipOptions::<Plain>::new("c3", "Submit")
            .kind(ChipKind::Filter)
            .selected(true)
            .action(ChipAction::Submit(
                SubmitAction::new().name("f").value("1").form("my-form"),
            ))
            .remove(ChipRemoveAction::Submit(
                SubmitAction::new().form("my-form"),
            )),
    )
    .unwrap();
    assert!(render_node(&c3).contains("form=\"my-form\""));
    assert!(chip(
        ChipOptions::<Plain>::new("c4", "Bad")
            .action(ChipAction::Submit(SubmitAction::new().form("bad id")))
    )
    .is_none());
    assert!(chip(ChipOptions::<Plain>::new(" ", "Blank")).is_none());

    let cg = chip_group(
        ChipGroupOptions::<Plain>::new("cg", "Tags")
            .chip(vec![c3])
            .chips([slot("more")])
            .data("data-cg", "1"),
    )
    .unwrap();
    assert!(render_node(&cg).contains("sm-chip-group"));
    assert!(chip_group(ChipGroupOptions::<Plain>::new("", "Tags")).is_none());

    let b_dot = badge::<Plain>(
        BadgeOptions::dot()
            .accessible_name("Unread")
            .data("data-b", "1"),
    )
    .unwrap();
    assert!(render_node(&b_dot).contains("aria-label=\"Unread\""));
    let b_lbl = badge::<Plain>(BadgeOptions::label("5").accessible_name("5 alerts")).unwrap();
    assert!(render_node(&b_lbl).contains("aria-label=\"5 alerts\""));
    assert!(badge::<Plain>(BadgeOptions::label("  ")).is_none());

    let sb = snackbar(
        SnackbarOptions::<TestHost>::new("sb1", "Saved")
            .open(false)
            .action("undo".into())
            .dismissible(true)
            .dismiss_label("Close")
            .timeout_ms(4000)
            .on_close("on_close")
            .data("data-sb", "1"),
    )
    .unwrap();
    assert!(format!("{sb:?}").contains("data-sm-timeout-ms"));
    assert!(snackbar(SnackbarOptions::<Plain>::new("sb", " ")).is_none());

    for sev in [
        BannerSeverity::Info,
        BannerSeverity::Success,
        BannerSeverity::Warning,
        BannerSeverity::Error,
    ] {
        let bn = banner(
            BannerOptions::<Plain>::new("bn", "Body")
                .title("Heads up")
                .severity(sev)
                .role("alert")
                .icon(MaterialSymbol::Info)
                .show_icon(sev != BannerSeverity::Error)
                .action(slot("Act"))
                .actions([slot("Act2")])
                .data("data-bn", "1"),
        )
        .unwrap();
        assert!(render_node(&bn).contains("sm-banner"));
    }
    assert!(banner(BannerOptions::<Plain>::new("bn", "Body").role("region")).is_none());
    assert!(banner(BannerOptions::<Plain>::new(" ", "Body")).is_none());
}

#[test]
fn cards_tables_buttons_text_fields_menus_and_misc() {
    let default_content: CardContent<'_, Plain> = CardContent::default();
    assert!(default_content.title.is_none());

    let passive = card(
        CardOptions::<Plain>::new("card1")
            .name("Summary")
            .kind(CardKind::Elevated)
            .tag(CardTag::Section)
            .heading_level(2)
            .data("data-card", "1"),
        CardContent::new()
            .title("Hello")
            .subtitle("Sub")
            .supporting("Support")
            .media(slot("Img"))
            .body(slot("Body"))
            .action(slot("One"))
            .actions([slot("Two")]),
    )
    .unwrap();
    assert!(render_node(&passive).contains("<section"));
    assert!(validate_tree(&passive).is_ok());

    let disabled_link = card(
        CardOptions::<Plain>::new("card2")
            .name("Open Doc")
            .kind(CardKind::Filled)
            .tag(CardTag::Article)
            .disabled(true)
            .action(CardAction::Link(href("/doc"))),
        CardContent::new()
            .title("Doc")
            .subtitle("Sub")
            .supporting("Details")
            .media(slot("M"))
            .body(slot("B"))
            .action(slot("A1")),
    )
    .unwrap();
    let dl_html = render_node(&disabled_link);
    assert!(dl_html.contains("aria-disabled"));
    assert!(dl_html.contains("sm-card__body"));
    assert!(dl_html.contains("sm-card__actions"));

    let press_disabled = card(
        CardOptions::<TestHost>::new("card3")
            .name("Press card")
            .disabled(true)
            .press(CardButtonAction::Submit(
                SubmitAction::new().name("c").value("1").form("f1"),
            )),
        CardContent::new()
            .title("Press")
            .subtitle("Sub")
            .supporting("Support")
            .media("M".into()),
    )
    .unwrap();
    assert!(format!("{press_disabled:?}").contains("disabled"));

    let seed_css =
        surface_material_html::theme_css_from_seed(surface_material_tokens::DEFAULT_SEED);
    assert!(seed_css.contains("--md-sys-color-primary"));

    assert!(card(CardOptions::<Plain>::new("c"), CardContent::new()).is_none());
    assert!(card(
        CardOptions::<Plain>::new("c").heading_level(9),
        CardContent::new().title("T")
    )
    .is_none());
    assert!(card(
        CardOptions::<Plain>::new("c").press(CardButtonAction::Submit(SubmitAction::new())),
        CardContent::new().title("T").body(slot("nope"))
    )
    .is_none());

    let tbl = table(
        TableOptions::<Plain>::new("t1", "Items")
            .show_caption(true)
            .density(TableDensity::Dense)
            .select_all_label("All")
            .select_all(slot("SA"))
            .columns([
                TableColumn::new("c1", "Name")
                    .align(TableAlign::Center)
                    .sort(TableSort::Descending)
                    .header_slot(slot("H1")),
                TableColumn::new("c2", "Size")
                    .align(TableAlign::End)
                    .sort(TableSort::None),
            ])
            .rows([TableRow::new("r1", [slot("A"), slot("1")])
                .selection(slot("chk"))
                .selected(true)
                .data("data-row", "1")])
            .data("data-tbl", "1"),
    )
    .unwrap();
    assert!(render_node(&tbl).contains("aria-sort=\"descending\""));
    let empty_tbl = table(
        TableOptions::<Plain>::new("t2", "Empty")
            .column(TableColumn::new("c1", "Col"))
            .empty_state(slot("Nothing here")),
    )
    .unwrap();
    assert!(render_node(&empty_tbl).contains("Nothing here"));
    assert!(table(TableOptions::<Plain>::new("t3", "Bad")).is_none());
    assert!(table(
        TableOptions::<Plain>::new("t4", "Bad")
            .column(TableColumn::new("c1", "Col"))
            .row(TableRow::new("r1", []))
    )
    .is_none());

    let btn = button(
        ButtonOptions::<Plain>::new(
            "b-el",
            "Elevated",
            ButtonAction::Submit(SubmitAction::new().form("f1")),
        )
        .appearance(ButtonAppearance::Elevated)
        .size(ButtonSize::ExtraLarge)
        .shape(ButtonShape::Square)
        .icon(ButtonIcon::Trailing(IconSource::SymbolFilled(
            MaterialSymbol::Check,
        ))),
    )
    .unwrap();
    assert!(render_node(&btn).contains("sm-button--elevated"));

    let base = baseline_button(
        BaselineButtonOptions::<Plain>::new("bb", "Base", ButtonAction::Link(href("/b")))
            .accessible_name("Base link")
            .disabled(true)
            .icon(ButtonIcon::Leading(IconSource::custom_path(
                "M0 0h24v24H0z",
            )))
            .leading_icon(MaterialSymbol::Home)
            .trailing_icon(MaterialSymbol::Check)
            .data("data-bb", "1"),
    )
    .unwrap();
    assert!(render_node(&base).contains("aria-disabled"));

    let tf = text_field(
        TextFieldOptions::<TestHost>::new("tf1", "email", "Email")
            .appearance(TextFieldAppearance::Filled)
            .lines(TextFieldLines::SingleLine)
            .kind(TextFieldKind::Email)
            .disabled(true)
            .disabled(false)
            .readonly(true)
            .readonly(false)
            .placeholder("a@b.com")
            .autocomplete("email")
            .autofocus(true)
            .label_above(true)
            .leading_icon(MaterialSymbol::Search)
            .trailing_icon(MaterialSymbol::Close)
            .prefix("$", "dollars")
            .suffix("USD", "US dollars")
            .counter(20)
            .counter_options(TextFieldCounterOptions::new(30))
            .on_input("on_in")
            .on_change("on_ch")
            .data("data-tf", "1"),
    )
    .unwrap();
    assert!(format!("{tf:?}").contains("autocomplete"));
    assert!(text_field(
        TextFieldOptions::<Plain>::new("tf", "n", "L").lines(TextFieldLines::Multiline(0))
    )
    .is_none());
    assert!(text_field(TextFieldOptions::<Plain>::new("tf", "n", "L").counter(0)).is_none());

    for placement in [
        MenuPlacement::BottomStart,
        MenuPlacement::BottomEnd,
        MenuPlacement::TopStart,
        MenuPlacement::TopEnd,
    ] {
        let m = menu(
            MenuOptions::<Plain>::new("m1", slot("Open"))
                .label("Actions")
                .open(true)
                .placement(placement)
                .entries([
                    MenuEntry::Item(
                        MenuItem::new("Go", MenuItemAction::Link(href("/go")))
                            .leading_icon(MaterialSymbol::Home)
                            .trailing_icon(MaterialSymbol::Check)
                            .trailing_text("⌘G")
                            .disabled(true)
                            .data("data-mi", "1"),
                    ),
                    MenuEntry::Divider,
                    MenuEntry::Item(MenuItem::new(
                        "Send",
                        MenuItemAction::Submit(SubmitAction::new().name("s").value("1").form("f1")),
                    )),
                ])
                .data("data-m", "1"),
        )
        .unwrap();
        assert!(render_node(&m).contains("sm-menu--open"));
    }
    assert!(menu(MenuOptions::<Plain>::new(" ", slot("x"))).is_none());
    assert!(menu(MenuOptions::<Plain>::new("m", slot("x")).divider()).is_none());
    assert!(menu(
        MenuOptions::<Plain>::new("m", slot("x"))
            .item(MenuItem::new(" ", MenuItemAction::Link(href("/a"))))
    )
    .is_none());

    let chk = checkbox(
        CheckboxOptions::<Plain>::new("chk", "agree", "Agree")
            .value("1")
            .disabled(true)
            .required(true)
            .supporting_text("Terms")
            .data("data-chk", "1"),
    )
    .unwrap();
    assert!(render_node(&chk).contains("sm-checkbox--disabled"));

    let t = tabs(
        TabsOptions::<Plain>::new("tb", "Sections")
            .tab(TabItem::new("t1", "One", slot("P1")).icon(MaterialSymbol::Home))
            .tabs([TabItem::new("t2", "Two", slot("P2")).disabled(true)])
            .active_index(0)
            .data("data-tabs", "1"),
    )
    .unwrap();
    assert!(render_node(&t).contains("sm-tabs"));

    let d = dialog(
        DialogOptions::<TestHost>::new("dlg", "Confirm")
            .open(true)
            .body("body".into())
            .action("ok".into())
            .on_close("on_close")
            .data("data-dlg", "1"),
    )
    .unwrap();
    assert!(format!("{d:?}").contains("sm-dialog"));

    let sym = IconSource::Symbol(MaterialSymbol::Home);
    let filled = IconSource::SymbolFilled(MaterialSymbol::Home);
    let custom = IconSource::custom_path("M0 0h24v24H0z");
    assert!(!sym.path().is_empty());
    assert!(!filled.path().is_empty());
    assert_eq!(custom.path(), "M0 0h24v24H0z");
    let h = href("https://example.com/path");
    assert_eq!(h.as_str(), "https://example.com/path");
}
