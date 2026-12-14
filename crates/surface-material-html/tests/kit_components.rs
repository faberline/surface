use surface_material_html::{
    app_scaffold, badge, banner, button, card, checkbox, chip, chip_group, dialog, menu,
    nav_drawer, nav_rail, radio, radio_group, render_node, select, snackbar, switch, table, tabs,
    text_field, top_app_bar, validate_tree, AppScaffoldOptions, BadgeOptions, BannerOptions,
    BannerSeverity, ButtonAction, ButtonOptions, CardContent, CardOptions, CheckboxOptions,
    CheckboxState, ChipAction, ChipGroupOptions, ChipKind, ChipOptions, ChipRemoveAction,
    DialogOptions, Element, Event, Host, Href, MenuEntry, MenuItem, MenuItemAction, MenuOptions,
    MenuPlacement, NavDestination, NavDrawerKind, NavDrawerOptions, NavDrawerSection,
    NavRailOptions, Node, Plain, RadioGroupOptions, RadioOption, RadioOptions, RadioOrientation,
    SelectAppearance, SelectOption, SelectOptions, SnackbarOptions, SubmitAction, SwitchOptions,
    TabItem, TableAlign, TableColumn, TableDensity, TableOptions, TableRow, TableSort,
    TabsAppearance, TabsOptions, TextFieldOptions, TopAppBarAppearance, TopAppBarOptions,
    CHECKBOX_CSS, COMBINED_CSS, DIALOG_CSS, ELEMENTS_JS, FEEDBACK_CSS, MENU_CSS, NAVIGATION_CSS,
    SELECTION_CSS, TABLE_CSS, TABS_CSS,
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

// ---------------------------------------------------------------------------
// 1. Checkbox
// ---------------------------------------------------------------------------

#[test]
fn checkbox_states_validation_and_events() {
    let checked = checkbox::<Plain>(
        CheckboxOptions::new("agree", "agree", "Accept terms")
            .value("yes")
            .checked(true)
            .required(true)
            .supporting_text("Required to continue."),
    )
    .expect("valid checked checkbox");
    validate_tree(&checked).expect("checked checkbox valid");
    let html = render_node(&checked);
    assert!(html.starts_with("<surface-checkbox class=\"sm-checkbox-host\">"));
    assert!(html.contains("type=\"checkbox\""));
    assert!(html.contains("name=\"agree\" value=\"yes\" checked required"));
    assert!(html.contains("aria-describedby=\"agree-support\""));
    assert!(html.contains("<label class=\"sm-checkbox__label\" for=\"agree\">Accept terms</label>"));
    assert!(html.contains(
        "<p id=\"agree-support\" class=\"sm-checkbox__support\">Required to continue.</p>"
    ));

    // Indeterminate sets aria-checked="mixed" and data-sm-indeterminate="true".
    let mixed = checkbox::<Plain>(
        CheckboxOptions::new("sel-all", "sel", "Select items")
            .state(CheckboxState::Indeterminate)
            .error("Choose at least one item."),
    )
    .unwrap();
    validate_tree(&mixed).unwrap();
    let mixed_html = render_node(&mixed);
    assert!(mixed_html.contains("sm-checkbox--indeterminate"));
    assert!(mixed_html.contains("sm-checkbox--error"));
    assert!(mixed_html.contains("aria-checked=\"mixed\""));
    assert!(mixed_html.contains("data-sm-indeterminate=\"true\""));
    assert!(mixed_html.contains("aria-invalid=\"true\""));

    // Disabled suppresses error & aria-invalid.
    let disabled = checkbox::<Plain>(
        CheckboxOptions::new("dis-cb", "dis", "Disabled")
            .disabled(true)
            .error("Hidden error"),
    )
    .unwrap();
    validate_tree(&disabled).unwrap();
    let dis_html = render_node(&disabled);
    assert!(dis_html.contains("sm-checkbox--disabled"));
    assert!(dis_html.contains(" disabled"));
    assert!(!dis_html.contains("aria-invalid"));
    assert!(!dis_html.contains("Hidden error"));

    // Event::Change attaches on <input>.
    let with_event =
        checkbox::<CallbackHost>(CheckboxOptions::new("cb-ev", "cb", "Notify").on_change(noop()))
            .unwrap();
    let Node::Element(host) = with_event else {
        panic!("expected surface-checkbox");
    };
    let Node::Element(root) = &host.children[0] else {
        panic!("expected root div");
    };
    let Node::Element(row) = &root.children[0] else {
        panic!("expected row div");
    };
    let Node::Element(ctrl) = &row.children[0] else {
        panic!("expected control span");
    };
    let Node::Element(input) = &ctrl.children[0] else {
        panic!("expected input");
    };
    assert_eq!(input.events.len(), 1);
    assert_eq!(input.events[0].0, Event::Change);

    // Invalid inputs return None.
    assert!(checkbox::<Plain>(CheckboxOptions::new("", "n", "L")).is_none());
    assert!(checkbox::<Plain>(CheckboxOptions::new("bad id", "n", "L")).is_none());
    assert!(checkbox::<Plain>(CheckboxOptions::new("id", "", "L")).is_none());
    assert!(checkbox::<Plain>(CheckboxOptions::new("id", "n", "  ")).is_none());
}

// ---------------------------------------------------------------------------
// 2. Selection: Switch, Radio / Radio Group, Select
// ---------------------------------------------------------------------------

#[test]
fn switch_radio_group_and_select_components() {
    // Switch with icons & Change event.
    let sw = switch::<Plain>(
        SwitchOptions::new("dark-mode", "dark_mode", "Dark theme")
            .checked(true)
            .icons(true)
            .supporting_text("Follows system when off."),
    )
    .expect("valid switch");
    validate_tree(&sw).unwrap();
    let sw_html = render_node(&sw);
    assert!(sw_html.starts_with("<surface-switch class=\"sm-switch-host\">"));
    assert!(sw_html.contains("type=\"checkbox\" role=\"switch\""));
    assert!(sw_html.contains("sm-switch--with-icons"));
    assert!(sw_html.contains("sm-switch__icon--on"));
    assert!(sw_html.contains("sm-switch__icon--off"));
    assert!(sw_html.contains("aria-describedby=\"dark-mode-support\""));

    let sw_ev =
        switch::<CallbackHost>(SwitchOptions::new("sw-ev", "sw", "Alerts").on_change(noop()))
            .unwrap();
    let Node::Element(sw_host) = sw_ev else {
        panic!("expected surface-switch");
    };
    let Node::Element(sw_root) = &sw_host.children[0] else {
        panic!("expected root");
    };
    let Node::Element(sw_row) = &sw_root.children[0] else {
        panic!("expected row");
    };
    let Node::Element(sw_ctrl) = &sw_row.children[0] else {
        panic!("expected ctrl");
    };
    let Node::Element(sw_input) = &sw_ctrl.children[0] else {
        panic!("expected input");
    };
    assert_eq!(sw_input.events[0].0, Event::Change);

    // Standalone radio.
    let r = radio::<Plain>(RadioOptions::new("r1", "plan", "pro", "Pro").checked(true)).unwrap();
    validate_tree(&r).unwrap();
    assert!(render_node(&r).contains("<surface-radio class=\"sm-radio-host\">"));

    // Radio group (<fieldset> + <legend>) with error.
    let group = radio_group::<Plain>(
        RadioGroupOptions::new("shipping", "shipping", "Shipping speed")
            .orientation(RadioOrientation::Horizontal)
            .option(
                RadioOption::new("ship-std", "standard", "Standard").supporting_text("3 to 5 days"),
            )
            .option(RadioOption::new("ship-exp", "express", "Express").disabled(true))
            .selected_value("standard")
            .required(true)
            .error("Select an available shipping speed."),
    )
    .expect("valid radio group");
    validate_tree(&group).unwrap();
    let grp_html = render_node(&group);
    assert!(grp_html.starts_with("<fieldset id=\"shipping\" class=\"sm-radio-group sm-radio-group--horizontal sm-radio-group--error\""));
    assert!(grp_html.contains("<legend class=\"sm-radio-group__legend\">Shipping speed</legend>"));
    assert!(grp_html.contains("aria-invalid=\"true\""));
    assert!(grp_html.contains("aria-describedby=\"shipping-support\""));
    assert!(grp_html.contains("id=\"ship-std\""));
    assert!(grp_html.contains("value=\"standard\" checked required"));
    assert!(grp_html.contains("id=\"ship-exp\""));
    assert!(grp_html.contains("disabled"));

    // Empty radio group rejected.
    assert!(radio_group::<Plain>(RadioGroupOptions::new("empty", "e", "Empty")).is_none());

    // Select (Outlined & Filled, option + optgroup, placeholder, error).
    let sel_out = select::<Plain>(
        SelectOptions::new("region", "region", "Region")
            .appearance(SelectAppearance::Outlined)
            .placeholder("Choose a region")
            .option("tw", "Taiwan")
            .group(
                "APAC",
                [
                    SelectOption::new("sg", "Singapore"),
                    SelectOption::new("jp", "Japan").disabled(true),
                ],
            )
            .selected_value("sg")
            .required(true)
            .leading_icon(MaterialSymbol::Language)
            .error("Region is required."),
    )
    .expect("valid outlined select");
    validate_tree(&sel_out).unwrap();
    let sel_html = render_node(&sel_out);
    assert!(sel_html.starts_with("<surface-select class=\"sm-select-host\">"));
    assert!(sel_html.contains("sm-select--outlined sm-select--error"));
    assert!(sel_html.contains("<select id=\"region\" class=\"sm-select__control\" name=\"region\" required aria-invalid=\"true\" aria-describedby=\"region-support\">"));
    assert!(sel_html.contains("<optgroup label=\"APAC\">"));
    assert!(sel_html.contains("<option value=\"sg\" selected>Singapore</option>"));
    assert!(sel_html.contains("<option value=\"jp\" disabled>Japan</option>"));
    assert!(sel_html.contains("sm-select__outline"));

    let sel_filled = select::<Plain>(
        SelectOptions::new("role", "role", "Role")
            .appearance(SelectAppearance::Filled)
            .option("dev", "Developer")
            .disabled(true)
            .error("Suppressed"),
    )
    .unwrap();
    validate_tree(&sel_filled).unwrap();
    let filled_html = render_node(&sel_filled);
    assert!(filled_html.contains("sm-select--filled sm-select--disabled"));
    assert!(!filled_html.contains("sm-select__outline"));
    assert!(!filled_html.contains("Suppressed"));
}

// ---------------------------------------------------------------------------
// 3. Dialog
// ---------------------------------------------------------------------------

#[test]
fn dialog_semantics_slots_and_close_event() {
    let cancel_btn = button::<Plain>(
        ButtonOptions::new(
            "dlg-cancel",
            "Cancel",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .data("data-sm-dialog-close", "cancel"),
    )
    .unwrap();

    let dlg = dialog::<Plain>(
        DialogOptions::new("confirm-del", "Delete workspace?")
            .open(true)
            .icon(MaterialSymbol::Delete)
            .supporting_text("This action cannot be undone.")
            .body(vec![Element::new("p")
                .text("All drafts will be removed.")
                .into_node()])
            .action(vec![cancel_btn])
            .close_on_backdrop(false),
    )
    .expect("valid dialog");
    validate_tree(&dlg).unwrap();

    let html = render_node(&dlg);
    assert!(html.starts_with(
        "<surface-dialog class=\"sm-dialog-host\" data-sm-dialog-id=\"confirm-del\">"
    ));
    assert!(html.contains("<dialog id=\"confirm-del\" class=\"sm-dialog\" aria-labelledby=\"confirm-del-headline\" aria-describedby=\"confirm-del-supporting\" open data-sm-close-on-backdrop=\"false\">"));
    assert!(html.contains(
        "<h2 id=\"confirm-del-headline\" class=\"sm-dialog__headline\">Delete workspace?</h2>"
    ));
    assert!(html.contains("data-sm-dialog-close=\"cancel\""));

    // Event::Close attaches on <dialog>.
    let dlg_ev =
        dialog::<CallbackHost>(DialogOptions::new("dlg-ev", "Confirm").on_close(noop())).unwrap();
    let Node::Element(host) = dlg_ev else {
        panic!("expected surface-dialog");
    };
    let Node::Element(dialog_el) = &host.children[0] else {
        panic!("expected dialog");
    };
    assert_eq!(dialog_el.events[0].0, Event::Close);

    assert!(dialog::<Plain>(DialogOptions::new("", "Title")).is_none());
    assert!(dialog::<Plain>(DialogOptions::new("id", "   ")).is_none());
}

// ---------------------------------------------------------------------------
// 4. Menu
// ---------------------------------------------------------------------------

#[test]
fn menu_items_dividers_disabled_and_command_events() {
    let trigger = button::<Plain>(ButtonOptions::new(
        "more-btn",
        "Actions",
        ButtonAction::Submit(SubmitAction::new()),
    ))
    .unwrap();

    let m = menu::<Plain>(
        MenuOptions::new("row-menu", vec![trigger])
            .label("Row actions")
            .placement(MenuPlacement::BottomEnd)
            .item(
                MenuItem::new("Open", MenuItemAction::Link(Href::new("/items/1").unwrap()))
                    .leading_icon(MaterialSymbol::OpenInNew)
                    .trailing_text("Enter"),
            )
            .divider()
            .item(
                MenuItem::new(
                    "Archive",
                    MenuItemAction::Submit(SubmitAction::new().name("op").value("archive")),
                )
                .leading_icon(MaterialSymbol::Archive)
                .disabled(true),
            )
            .item(
                MenuItem::new(
                    "Blocked link",
                    MenuItemAction::Link(Href::new("/bad").unwrap()),
                )
                .disabled(true),
            ),
    )
    .expect("valid menu");
    validate_tree(&m).unwrap();

    let html = render_node(&m);
    assert!(html.starts_with("<surface-menu class=\"sm-menu-host\">"));
    assert!(html.contains("sm-menu sm-menu--bottom-end"));
    assert!(html.contains("data-sm-menu-trigger=\"true\""));
    assert!(html.contains("<div id=\"row-menu-list\" class=\"sm-menu__list\" role=\"menu\" aria-label=\"Row actions\" hidden>"));
    assert!(html.contains(
        "<a class=\"sm-menu__item\" role=\"menuitem\" tabindex=\"-1\" href=\"/items/1\">"
    ));
    assert!(html.contains("<hr class=\"sm-menu__divider\" role=\"separator\">"));
    assert!(html.contains("type=\"submit\" name=\"op\" value=\"archive\" disabled"));
    assert!(html.contains("aria-disabled=\"true\""));

    // Command menu item attaches Event::Click.
    let cmd_menu = menu::<CallbackHost>(
        MenuOptions::new("cmd-m", vec![])
            .item(MenuItem::new("Run", MenuItemAction::Command(noop()))),
    )
    .unwrap();
    let Node::Element(host) = cmd_menu else {
        panic!("expected surface-menu");
    };
    let Node::Element(root) = &host.children[0] else {
        panic!("expected root");
    };
    let Node::Element(list) = &root.children[1] else {
        panic!("expected menu list");
    };
    let Node::Element(item) = &list.children[0] else {
        panic!("expected menuitem");
    };
    assert_eq!(item.events[0].0, Event::Click);

    // Menu with only dividers or no entries returns None.
    assert!(menu::<Plain>(MenuOptions::new("empty-m", vec![])).is_none());
    assert!(
        menu::<Plain>(MenuOptions::new("div-only", vec![]).entries([MenuEntry::Divider])).is_none()
    );
}

// ---------------------------------------------------------------------------
// 5. Tabs
// ---------------------------------------------------------------------------

#[test]
fn tabs_primary_secondary_accessibility_and_validation() {
    let t = tabs::<Plain>(
        TabsOptions::new("settings-tabs", "Settings sections")
            .appearance(TabsAppearance::Primary)
            .active_index(1)
            .tab(
                TabItem::new(
                    "general",
                    "General",
                    vec![Element::new("p").text("General settings").into_node()],
                )
                .icon(MaterialSymbol::Settings),
            )
            .tab(
                TabItem::new(
                    "alerts",
                    "Alerts",
                    vec![Element::new("p").text("Alert rules").into_node()],
                )
                .icon(MaterialSymbol::Notifications)
                .badge("4"),
            )
            .tab(TabItem::new("legacy", "Legacy", vec![]).disabled(true)),
    )
    .expect("valid tabs");
    validate_tree(&t).unwrap();

    let html = render_node(&t);
    assert!(html.starts_with("<surface-tabs class=\"sm-tabs-host\">"));
    assert!(html.contains("sm-tabs sm-tabs--primary"));
    assert!(html.contains("role=\"tablist\" aria-label=\"Settings sections\""));
    assert!(html.contains("id=\"settings-tabs-tab-general\" type=\"button\" class=\"sm-tabs__tab sm-tabs__tab--with-icon\" role=\"tab\" aria-selected=\"false\" aria-controls=\"settings-tabs-panel-general\" tabindex=\"-1\""));
    assert!(html.contains("id=\"settings-tabs-tab-alerts\" type=\"button\" class=\"sm-tabs__tab sm-tabs__tab--active sm-tabs__tab--with-icon\" role=\"tab\" aria-selected=\"true\" aria-controls=\"settings-tabs-panel-alerts\" tabindex=\"0\""));
    assert!(html.contains("<div id=\"settings-tabs-panel-general\" class=\"sm-tabs__panel\" role=\"tabpanel\" aria-labelledby=\"settings-tabs-tab-general\" tabindex=\"0\" hidden>"));
    assert!(html.contains("<div id=\"settings-tabs-panel-alerts\" class=\"sm-tabs__panel\" role=\"tabpanel\" aria-labelledby=\"settings-tabs-tab-alerts\" tabindex=\"0\"><p>Alert rules</p></div>"));

    let sec = tabs::<Plain>(
        TabsOptions::new("sub-tabs", "Subsections")
            .appearance(TabsAppearance::Secondary)
            .tab(TabItem::new("a", "Overview", vec![])),
    )
    .unwrap();
    assert!(render_node(&sec).contains("sm-tabs--secondary"));

    // Invalid: empty, out-of-range active_index, duplicate tab id.
    assert!(tabs::<Plain>(TabsOptions::new("t", "Tabs")).is_none());
    assert!(tabs::<Plain>(
        TabsOptions::new("t", "Tabs")
            .tab(TabItem::new("a", "A", vec![]))
            .active_index(1),
    )
    .is_none());
    assert!(tabs::<Plain>(
        TabsOptions::new("t", "Tabs")
            .tab(TabItem::new("dup", "A", vec![]))
            .tab(TabItem::new("dup", "B", vec![])),
    )
    .is_none());
}

// ---------------------------------------------------------------------------
// 6. Table
// ---------------------------------------------------------------------------

#[test]
fn table_sortable_selectable_dense_and_empty_state() {
    let row_cb = Element::<Plain>::new("input")
        .attr("type", "checkbox")
        .attr("aria-label", "Select row 1")
        .flag("checked", true)
        .into_node();

    let tbl = table::<Plain>(
        TableOptions::new("deploys", "Recent deployments")
            .show_caption(true)
            .density(TableDensity::Dense)
            .selectable(true)
            .column(TableColumn::new("svc", "Service").sort(TableSort::Ascending))
            .column(
                TableColumn::new("latency", "P99 (ms)")
                    .align(TableAlign::End)
                    .sort(TableSort::None),
            )
            .row(
                TableRow::new(
                    "dep-1",
                    [vec![Node::text("api-gateway")], vec![Node::text("42")]],
                )
                .selection(vec![row_cb])
                .selected(true),
            ),
    )
    .expect("valid table");
    validate_tree(&tbl).unwrap();

    let html = render_node(&tbl);
    assert!(html.starts_with("<surface-table class=\"sm-table-host\">"));
    assert!(html.contains("sm-table sm-table--dense"));
    assert!(html.contains("data-sm-select-all=\"true\""));
    assert!(html.contains("aria-sort=\"ascending\""));
    assert!(html.contains("aria-sort=\"none\""));
    assert!(html.contains("sm-table__cell--end"));
    assert!(html.contains("sm-table__row sm-table__row--selected\" aria-selected=\"true\""));
    assert!(html.contains("data-sm-row-select=\"true\""));

    // Empty state table spans selectable + data columns.
    let empty_tbl = table::<Plain>(
        TableOptions::new("empty-tbl", "Results")
            .selectable(true)
            .column(TableColumn::new("c1", "Name"))
            .column(TableColumn::new("c2", "Status"))
            .empty_text("No matching records."),
    )
    .unwrap();
    validate_tree(&empty_tbl).unwrap();
    assert!(render_node(&empty_tbl)
        .contains("<td class=\"sm-table__empty-cell\" colspan=\"3\">No matching records.</td>"));

    // Mismatched row cell count rejected.
    assert!(table::<Plain>(
        TableOptions::new("bad-tbl", "Bad")
            .column(TableColumn::new("c1", "A"))
            .column(TableColumn::new("c2", "B"))
            .row(TableRow::new("r1", [vec![Node::text("only one")]])),
    )
    .is_none());
}

// ---------------------------------------------------------------------------
// 7. Navigation: Top App Bar, Nav Rail, Nav Drawer, App Scaffold
// ---------------------------------------------------------------------------

#[test]
fn navigation_components_and_app_scaffold() {
    let toggle_btn = button::<Plain>(
        ButtonOptions::new(
            "open-nav",
            "Menu",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .leading_icon(MaterialSymbol::Menu)
        .data("data-sm-drawer-toggle", "main-drawer"),
    )
    .unwrap();

    let bar = top_app_bar::<Plain>(
        TopAppBarOptions::new("app-bar", "Surface Console")
            .appearance(TopAppBarAppearance::CenterAligned)
            .elevated(true)
            .leading(vec![toggle_btn]),
    )
    .expect("valid top app bar");
    validate_tree(&bar).unwrap();
    let bar_html = render_node(&bar);
    assert!(bar_html.contains("<header id=\"app-bar\" class=\"sm-app-bar sm-app-bar--center-aligned sm-app-bar--elevated\">"));
    assert!(bar_html.contains("<h1 class=\"sm-app-bar__title\">Surface Console</h1>"));

    let rail = nav_rail::<Plain>(
        NavRailOptions::new("primary-rail", "Primary navigation")
            .destination(
                NavDestination::new(
                    "rail-home",
                    "Home",
                    Href::new("/").unwrap(),
                    MaterialSymbol::Home,
                )
                .active(true),
            )
            .destination(
                NavDestination::new(
                    "rail-inbox",
                    "Inbox",
                    Href::new("/inbox").unwrap(),
                    MaterialSymbol::Inbox,
                )
                .badge("12"),
            )
            .destination(
                NavDestination::new(
                    "rail-locked",
                    "Admin",
                    Href::new("/admin").unwrap(),
                    MaterialSymbol::Lock,
                )
                .disabled(true),
            ),
    )
    .expect("valid nav rail");
    validate_tree(&rail).unwrap();
    let rail_html = render_node(&rail);
    assert!(rail_html.contains(
        "<nav id=\"primary-rail\" class=\"sm-nav-rail\" aria-label=\"Primary navigation\">"
    ));
    assert!(rail_html.contains("aria-current=\"page\""));
    assert!(rail_html.contains("sm-nav-rail__badge--label\">12</span>"));
    assert!(rail_html.contains("role=\"link\" aria-disabled=\"true\""));

    let drawer = nav_drawer::<Plain>(
        NavDrawerOptions::modal("main-drawer", "Main drawer")
            .kind(NavDrawerKind::Modal)
            .section(
                NavDrawerSection::new([NavDestination::new(
                    "drw-dash",
                    "Dashboard",
                    Href::new("/dashboard").unwrap(),
                    MaterialSymbol::Dashboard,
                )
                .active(true)])
                .heading("Workspace"),
            )
            .section(NavDrawerSection::new([NavDestination::new(
                "drw-set",
                "Settings",
                Href::new("/settings").unwrap(),
                MaterialSymbol::Settings,
            )])),
    )
    .expect("valid modal drawer");
    validate_tree(&drawer).unwrap();
    let drw_html = render_node(&drawer);
    assert!(drw_html.starts_with(
        "<surface-drawer class=\"sm-drawer-host\" data-sm-drawer-id=\"main-drawer\">"
    ));
    assert!(drw_html.contains("sm-drawer--modal"));
    assert!(drw_html.contains("sm-drawer__scrim"));
    assert!(drw_html.contains("aria-modal=\"true\""));
    assert!(drw_html.contains("<hr class=\"sm-drawer__divider\">"));

    let scaffold = app_scaffold::<Plain>(
        AppScaffoldOptions::new(
            "app-shell",
            vec![Element::new("p").text("Main content").into_node()],
        )
        .top_bar(vec![bar])
        .navigation(vec![rail, drawer]),
    )
    .expect("valid scaffold");
    validate_tree(&scaffold).unwrap();
    let shell_html = render_node(&scaffold);
    assert!(shell_html.contains("href=\"#app-shell-main\""));
    assert!(shell_html
        .contains("<main id=\"app-shell-main\" class=\"sm-scaffold__main\" tabindex=\"-1\">"));
}

// ---------------------------------------------------------------------------
// 8. Feedback: Chip, Chip Group, Badge, Snackbar, Banner
// ---------------------------------------------------------------------------

#[test]
fn feedback_chips_badge_snackbar_and_banner() {
    let filter_chip = chip::<Plain>(
        ChipOptions::new("flt-rust", "Rust")
            .kind(ChipKind::Filter)
            .selected(true)
            .action(ChipAction::Submit(
                SubmitAction::new().name("tag").value("rust"),
            )),
    )
    .expect("valid filter chip");

    let input_chip = chip::<Plain>(
        ChipOptions::new("inp-alice", "Alice")
            .kind(ChipKind::Input)
            .icon(MaterialSymbol::Person)
            .action(ChipAction::Link(Href::new("/users/alice").unwrap()))
            .remove(ChipRemoveAction::Submit(
                SubmitAction::new().name("remove").value("alice"),
            )),
    )
    .expect("valid removable input chip");

    let group = chip_group::<Plain>(
        ChipGroupOptions::new("tags", "Active filters")
            .chip(vec![filter_chip])
            .chip(vec![input_chip]),
    )
    .unwrap();
    validate_tree(&group).expect("chips with sibling remove button must have no nested controls");
    let grp_html = render_node(&group);
    assert!(grp_html.contains("sm-chip--filter sm-chip--selected"));
    assert!(grp_html.contains("aria-pressed=\"true\""));
    assert!(grp_html.contains("sm-chip--input sm-chip--removable"));
    assert!(grp_html.contains("aria-label=\"Remove Alice\""));

    // Badges (dot & label).
    let dot = badge::<Plain>(BadgeOptions::dot()).unwrap();
    assert_eq!(
        render_node(&dot),
        "<span class=\"sm-badge sm-badge--dot\" aria-hidden=\"true\"></span>"
    );
    let count =
        badge::<Plain>(BadgeOptions::label("99+").accessible_name("99 plus unread")).unwrap();
    assert_eq!(
        render_node(&count),
        "<span class=\"sm-badge sm-badge--label\" aria-label=\"99 plus unread\">99+</span>"
    );
    assert!(badge::<Plain>(BadgeOptions::label("   ")).is_none());

    // Snackbar with auto-dismiss timeout & dismiss button.
    let undo_btn = button::<Plain>(ButtonOptions::new(
        "undo-btn",
        "Undo",
        ButtonAction::Submit(SubmitAction::new()),
    ))
    .unwrap();
    let sb = snackbar::<Plain>(
        SnackbarOptions::new("saved-toast", "Draft saved.")
            .action(vec![undo_btn])
            .dismissible(true)
            .timeout_ms(5000),
    )
    .unwrap();
    validate_tree(&sb).unwrap();
    let sb_html = render_node(&sb);
    assert!(sb_html.starts_with("<surface-snackbar class=\"sm-snackbar-host\">"));
    assert!(sb_html.contains(
        "role=\"status\" aria-live=\"polite\" aria-atomic=\"true\" data-sm-timeout-ms=\"5000\""
    ));
    assert!(sb_html.contains("data-sm-snackbar-dismiss=\"true\""));

    // Banners across all 4 severities.
    for (severity, expected_role, expected_class) in [
        (BannerSeverity::Info, "status", "sm-banner--info"),
        (BannerSeverity::Success, "status", "sm-banner--success"),
        (BannerSeverity::Warning, "alert", "sm-banner--warning"),
        (BannerSeverity::Error, "alert", "sm-banner--error"),
    ] {
        let b = banner::<Plain>(
            BannerOptions::new("bnr", "Status detail")
                .title("Heads up")
                .severity(severity),
        )
        .unwrap();
        validate_tree(&b).unwrap();
        let b_html = render_node(&b);
        assert!(b_html.contains(expected_class));
        assert!(b_html.contains(&format!("role=\"{expected_role}\"")));
    }

    // Invalid banner role rejected.
    assert!(banner::<Plain>(BannerOptions::new("b", "Msg").role("dialog")).is_none());
}

// ---------------------------------------------------------------------------
// 9. Escaping & Full 11-family Composed Page Validation
// ---------------------------------------------------------------------------

#[test]
fn escaping_across_all_new_families_and_full_page_structural_check() {
    let nasty = "<script>alert(\"x\")</script>&'<b>";
    let expected_escaped = "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;&amp;&#39;&lt;b&gt;";

    let cb = checkbox::<Plain>(CheckboxOptions::new("e-cb", "cb", nasty)).unwrap();
    assert!(render_node(&cb).contains(expected_escaped));

    let sw = switch::<Plain>(SwitchOptions::new("e-sw", "sw", nasty)).unwrap();
    assert!(render_node(&sw).contains(expected_escaped));

    let sel =
        select::<Plain>(SelectOptions::new("e-sel", "sel", nasty).option("v", nasty)).unwrap();
    assert!(render_node(&sel).contains(expected_escaped));

    let dlg = dialog::<Plain>(DialogOptions::new("e-dlg", nasty).supporting_text(nasty)).unwrap();
    assert!(render_node(&dlg).contains(expected_escaped));

    let sb = snackbar::<Plain>(SnackbarOptions::new("e-sb", nasty)).unwrap();
    assert!(render_node(&sb).contains(expected_escaped));

    let bnr = banner::<Plain>(BannerOptions::new("e-bnr", nasty).title(nasty)).unwrap();
    assert!(render_node(&bnr).contains(expected_escaped));

    // Compose all 11 component families into a single page and validate!
    let full_page = app_scaffold::<Plain>(
        AppScaffoldOptions::new(
            "full-page",
            vec![
                bnr,
                card::<Plain>(
                    CardOptions::new("summary-card"),
                    CardContent::new().title("Settings").body(vec![
                        text_field::<Plain>(TextFieldOptions::new("tf-1", "name", "Name")).unwrap(),
                        cb,
                        sw,
                        sel,
                    ]),
                )
                .unwrap(),
                tabs::<Plain>(TabsOptions::new("page-tabs", "Views").tab(TabItem::new(
                    "t1",
                    "Data",
                    vec![table::<Plain>(
                            TableOptions::new("page-tbl", "Metrics")
                                .column(TableColumn::new("k", "Key"))
                                .row(TableRow::new("r1", [vec![Node::text("Uptime")]])),
                        )
                        .unwrap()],
                )))
                .unwrap(),
                menu::<Plain>(
                    MenuOptions::new(
                        "page-menu",
                        vec![button::<Plain>(ButtonOptions::new(
                            "menu-trig",
                            "Open",
                            ButtonAction::Submit(SubmitAction::new()),
                        ))
                        .unwrap()],
                    )
                    .item(MenuItem::new(
                        "Refresh",
                        MenuItemAction::Submit(SubmitAction::new()),
                    )),
                )
                .unwrap(),
                chip_group::<Plain>(ChipGroupOptions::new("page-chips", "Tags").chip(vec![
                    chip::<Plain>(ChipOptions::new("c1", "v1")).unwrap(),
                    badge::<Plain>(BadgeOptions::label("3")).unwrap(),
                ]))
                .unwrap(),
                dlg,
                sb,
            ],
        )
        .top_bar(vec![top_app_bar::<Plain>(TopAppBarOptions::new(
            "page-bar", "Kit Demo",
        ))
        .unwrap()])
        .navigation(vec![nav_rail::<Plain>(
            NavRailOptions::new("page-rail", "Sections").destination(
                NavDestination::new(
                    "nav-1",
                    "Home",
                    Href::new("/").unwrap(),
                    MaterialSymbol::Home,
                )
                .active(true),
            ),
        )
        .unwrap()]),
    )
    .expect("composed full page");

    validate_tree(&full_page).expect("all 11 families combined must satisfy structural invariants");
    let page_html = render_node(&full_page);
    assert!(!page_html.contains("<script>"));
    assert!(!page_html.contains("<style"));
    assert!(!page_html.contains(" style="));
    assert!(!page_html.contains(" onclick="));
}

#[test]
fn all_component_css_files_and_js_elements_are_bundled() {
    for css in [
        CHECKBOX_CSS,
        SELECTION_CSS,
        DIALOG_CSS,
        MENU_CSS,
        TABS_CSS,
        TABLE_CSS,
        NAVIGATION_CSS,
        FEEDBACK_CSS,
    ] {
        assert!(css.contains("@layer surface-material"));
        assert!(css.contains("forced-colors: active"));
        assert!(COMBINED_CSS.contains(css.trim_end()));
    }

    for class_name in [
        "SurfaceCheckboxElement",
        "SurfaceDialogElement",
        "SurfaceMenuElement",
        "SurfaceTabsElement",
        "SurfaceTableElement",
        "SurfaceDrawerElement",
        "SurfaceSnackbarElement",
    ] {
        assert!(
            ELEMENTS_JS.contains(class_name),
            "surface-elements.js missing {class_name}"
        );
    }
}
