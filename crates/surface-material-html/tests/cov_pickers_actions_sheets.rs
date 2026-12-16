use surface_material_html::{
    bottom_sheet, button_group, date_picker, date_range_picker, days_in_month, docked_date_picker,
    extended_fab, fab, fab_menu, icon_button, render_node, segmented_button, side_sheet,
    split_button, time_picker, validate_tree, BottomSheetOptions, ButtonAction, ButtonGroupItem,
    ButtonGroupKind, ButtonGroupOptions, ButtonGroupSelection, ButtonSize, CalendarDate,
    DatePickerOptions, DateRangePickerOptions, DockedDatePickerOptions, ExtendedFabOptions,
    FabMenuItem, FabMenuOptions, FabOptions, FabPalette, FabSize, Host, Href, IconButtonAppearance,
    IconButtonOptions, IconButtonShape, IconButtonSize, IconButtonWidth, MenuEntry, MenuItem,
    MenuItemAction, MenuPlacement, Node, Plain, SegmentAction, SegmentItem, SegmentedButtonOptions,
    SegmentedSelection, SheetKind, SideSheetEdge, SideSheetOptions, SplitButtonAppearance,
    SplitButtonOptions, SubmitAction, TimeClockFormat, TimePickerMode, TimePickerOptions,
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
fn date_picker_calendar_helpers_and_all_variants() {
    assert!(CalendarDate::new(2026, 0, 1).is_none());
    assert!(CalendarDate::new(2026, 13, 1).is_none());
    assert!(CalendarDate::new(2026, 4, 0).is_none());
    assert!(CalendarDate::new(2026, 4, 31).is_none());
    assert_eq!(days_in_month(2026, 4), 30);
    assert_eq!(days_in_month(2026, 6), 30);
    assert_eq!(days_in_month(2026, 9), 30);
    assert_eq!(days_in_month(2026, 11), 30);
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2000, 2), 29);
    assert_eq!(days_in_month(1900, 2), 28);
    assert_eq!(days_in_month(2026, 0), 0);
    assert_eq!(days_in_month(2026, 13), 0);

    let jan1 = CalendarDate::new(2026, 1, 1).unwrap();
    let feb28 = CalendarDate::new(2026, 2, 28).unwrap();
    let apr15 = CalendarDate::new(2026, 4, 15).unwrap();
    assert_eq!(jan1.weekday(), 4);
    assert_eq!(feb28.weekday(), 6);
    assert_eq!(apr15.format_iso(), "2026-04-15");

    // All single/docked/range branches exercised on TestHost so one monomorphization hits every line
    let modal = date_picker(
        DatePickerOptions::<TestHost>::new("dp-modal", "ship_date", "Ship date")
            .value(CalendarDate::new(2026, 4, 15).unwrap())
            .min(CalendarDate::new(2026, 4, 5).unwrap())
            .max(CalendarDate::new(2026, 4, 25).unwrap())
            .display_month(2026, 4)
            .first_day_of_week(1)
            .open(true)
            .supporting_text("Pick a ship date")
            .error("Date required")
            .required(true)
            .density(Density::Compact)
            .on_change("on_dp_change")
            .data("data-dp", "modal"),
    )
    .expect("valid modal date picker");
    assert!(format!("{modal:?}").contains("on_dp_change"));

    let modal_disabled = date_picker(
        DatePickerOptions::<TestHost>::new("dp-dis", "ship_date", "Ship date")
            .value(CalendarDate::new(2026, 1, 2).unwrap())
            .min(CalendarDate::new(2026, 1, 10).unwrap())
            .max(CalendarDate::new(2026, 1, 20).unwrap())
            .display_month(2026, 1)
            .supporting_text("Helper")
            .error("Ignored while disabled")
            .disabled(true)
            .required(true)
            .density(Density::Comfortable)
            .data("data-dis", "1"),
    )
    .expect("valid disabled modal date picker");
    assert!(format!("{modal_disabled:?}").contains("sm-date-picker--disabled"));

    let modal_fallback = date_picker(
        DatePickerOptions::<TestHost>::new("dp-fb", "d", "Date")
            .min(CalendarDate::new(2027, 1, 1).unwrap()),
    )
    .expect("valid fallback modal date picker");
    assert!(format!("{modal_fallback:?}").contains("December 2026"));

    let docked_host = docked_date_picker(
        DockedDatePickerOptions::<TestHost>::new("dp-dock-h", "dock_date", "Dock date")
            .value(CalendarDate::new(2026, 6, 10).unwrap())
            .min(CalendarDate::new(2026, 6, 1).unwrap())
            .max(CalendarDate::new(2026, 6, 30).unwrap())
            .display_month(2026, 6)
            .first_day_of_week(6)
            .open(true)
            .supporting_text("Docked help")
            .error("Docked error")
            .disabled(false)
            .required(true)
            .density(Density::Dense)
            .on_change("on_dock_change")
            .data("data-dock", "1"),
    )
    .expect("valid docked host picker");
    assert!(format!("{docked_host:?}").contains("on_dock_change"));

    let docked_closed = docked_date_picker(
        DockedDatePickerOptions::<TestHost>::new("dp-dock-c", "dock_date", "Dock date")
            .open(false)
            .disabled(true)
            .supporting_text("Closed help"),
    )
    .expect("valid closed docked picker");
    assert!(format!("{docked_closed:?}").contains("sm-date-picker--docked"));

    let range_host = date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dp-range-h", "from", "to", "Stay")
            .range(
                Some(CalendarDate::new(2026, 9, 10).unwrap()),
                Some(CalendarDate::new(2026, 9, 15).unwrap()),
            )
            .min(CalendarDate::new(2026, 9, 1).unwrap())
            .max(CalendarDate::new(2026, 9, 25).unwrap())
            .display_month(2026, 9)
            .first_day_of_week(1)
            .open(true)
            .supporting_text("Select check-in and check-out")
            .error("Range invalid")
            .required(true)
            .density(Density::Compact)
            .on_change("on_range_change")
            .data("data-range", "1"),
    )
    .expect("valid host range picker");
    assert!(format!("{range_host:?}").contains("on_range_change"));

    let range_disabled = date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dp-range-d", "from", "to", "Stay")
            .range(None, Some(CalendarDate::new(2026, 11, 20).unwrap()))
            .disabled(true)
            .error("Suppressed")
            .supporting_text("Disabled stay"),
    )
    .expect("valid disabled range picker");
    assert!(format!("{range_disabled:?}").contains("sm-date-picker--disabled"));

    // Validation failures on TestHost
    assert!(date_picker(DatePickerOptions::<TestHost>::new("bad id", "n", "L")).is_none());
    assert!(date_picker(DatePickerOptions::<TestHost>::new("dp-x", " ", "L")).is_none());
    assert!(date_picker(DatePickerOptions::<TestHost>::new("dp-x", "n", " ")).is_none());
    assert!(
        date_picker(DatePickerOptions::<TestHost>::new("dp-x", "n", "L").first_day_of_week(7))
            .is_none()
    );
    assert!(date_picker(
        DatePickerOptions::<TestHost>::new("dp-x", "n", "L").display_month(2026, 0)
    )
    .is_none());
    assert!(date_picker(
        DatePickerOptions::<TestHost>::new("dp-x", "n", "L").display_month(2026, 13)
    )
    .is_none());
    assert!(date_picker(
        DatePickerOptions::<TestHost>::new("dp-x", "n", "L")
            .min(CalendarDate::new(2026, 5, 10).unwrap())
            .max(CalendarDate::new(2026, 5, 5).unwrap())
    )
    .is_none());
    assert!(
        date_picker(DatePickerOptions::<TestHost>::new("dp-x", "n", "L").data("bad", "1"))
            .is_none()
    );

    assert!(date_range_picker(DateRangePickerOptions::<TestHost>::new(
        "bad id", "a", "b", "L"
    ))
    .is_none());
    assert!(
        date_range_picker(DateRangePickerOptions::<TestHost>::new("dr", " ", "b", "L")).is_none()
    );
    assert!(
        date_range_picker(DateRangePickerOptions::<TestHost>::new("dr", "a", " ", "L")).is_none()
    );
    assert!(
        date_range_picker(DateRangePickerOptions::<TestHost>::new("dr", "a", "b", " ")).is_none()
    );
    assert!(date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dr", "a", "b", "L").first_day_of_week(7)
    )
    .is_none());
    assert!(date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dr", "a", "b", "L").display_month(2026, 13)
    )
    .is_none());
    assert!(date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dr", "a", "b", "L")
            .min(CalendarDate::new(2026, 5, 10).unwrap())
            .max(CalendarDate::new(2026, 5, 1).unwrap())
    )
    .is_none());
    assert!(date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dr", "a", "b", "L").range(
            Some(CalendarDate::new(2026, 5, 10).unwrap()),
            Some(CalendarDate::new(2026, 5, 5).unwrap()),
        )
    )
    .is_none());
    assert!(date_range_picker(
        DateRangePickerOptions::<TestHost>::new("dr", "a", "b", "L").data("bad", "1")
    )
    .is_none());

    // Plain render & structural check
    let plain_dp = date_picker(
        DatePickerOptions::<Plain>::new("dp-plain", "d", "Date")
            .value(CalendarDate::new(2026, 4, 15).unwrap()),
    )
    .expect("valid plain date picker");
    assert!(validate_tree(&plain_dp).is_ok());
}

#[test]
fn time_picker_modes_formats_and_validation() {
    let scroll_am = time_picker(
        TimePickerOptions::<TestHost>::new("tp-scroll", "alarm", "Alarm")
            .mode(TimePickerMode::Scroll)
            .format(TimeClockFormat::Hour12)
            .time(0, 5)
            .open(true)
            .supporting_text("Wake up")
            .error("Time is required")
            .required(true)
            .density(Density::Compact)
            .on_change("on_tp_change")
            .data("data-tp", "scroll"),
    )
    .expect("valid scroll time picker");
    let dbg = format!("{scroll_am:?}");
    assert!(dbg.contains("sm-time-picker--scroll"));
    assert!(dbg.contains("sm-time-picker--open"));
    assert!(dbg.contains("sm-time-picker--error"));
    assert!(dbg.contains("on_tp_change"));

    let dial_disabled = time_picker(
        TimePickerOptions::<TestHost>::new("tp-dial-dis", "meeting", "Meeting")
            .mode(TimePickerMode::Dial)
            .format(TimeClockFormat::Hour12)
            .hour(15)
            .minute(30)
            .error("Suppressed")
            .supporting_text("Afternoon slot")
            .disabled(true),
    )
    .expect("valid disabled dial time picker");
    assert!(format!("{dial_disabled:?}").contains("sm-time-picker--disabled"));

    let dial_am = time_picker(
        TimePickerOptions::<TestHost>::new("tp-dial-am", "morning", "Morning")
            .mode(TimePickerMode::Dial)
            .format(TimeClockFormat::Hour12)
            .time(9, 15),
    )
    .expect("valid am dial time picker");
    assert!(format!("{dial_am:?}").contains("sm-time-picker__period-btn--active"));

    let input_24 = time_picker(
        TimePickerOptions::<TestHost>::new("tp-in", "start", "Start")
            .mode(TimePickerMode::Input)
            .format(TimeClockFormat::Hour24),
    )
    .expect("valid 24h input time picker");
    assert!(format!("{input_24:?}").contains("sm-time-picker--input"));

    // Invalid inputs on TestHost
    assert!(time_picker(TimePickerOptions::<TestHost>::new("bad id", "n", "L")).is_none());
    assert!(time_picker(TimePickerOptions::<TestHost>::new("tp-x", " ", "L")).is_none());
    assert!(time_picker(TimePickerOptions::<TestHost>::new("tp-x", "n", " ")).is_none());
    assert!(time_picker(TimePickerOptions::<TestHost>::new("tp-x", "n", "L").hour(24)).is_none());
    assert!(time_picker(TimePickerOptions::<TestHost>::new("tp-x", "n", "L").minute(60)).is_none());
    assert!(
        time_picker(TimePickerOptions::<TestHost>::new("tp-x", "n", "L").data("bad", "1"))
            .is_none()
    );

    let plain_tp = time_picker(TimePickerOptions::<Plain>::new("tp-p", "t", "Time").time(14, 0))
        .expect("valid plain time picker");
    assert!(render_node(&plain_tp).contains("14:00"));
    assert!(validate_tree(&plain_tp).is_ok());
}

#[test]
fn fab_extended_fab_and_fab_menu_all_variants() {
    let bad_submit = SubmitAction::new().form("bad id");
    let palettes = [
        FabPalette::PrimaryContainer,
        FabPalette::Primary,
        FabPalette::SecondaryContainer,
        FabPalette::Secondary,
        FabPalette::TertiaryContainer,
        FabPalette::Tertiary,
        FabPalette::Surface,
    ];
    let sizes = [
        FabSize::Small,
        FabSize::Standard,
        FabSize::Medium,
        FabSize::Large,
    ];

    for (i, palette) in palettes.into_iter().enumerate() {
        let size = sizes[i % sizes.len()];
        let id = format!("fab-{i}");
        let node = fab(FabOptions::<TestHost>::new(
            &id,
            "Add",
            MaterialSymbol::Add,
            ButtonAction::Link(href("/add")),
        )
        .size(size)
        .palette(palette)
        .lowered(i % 2 == 0)
        .disabled(i % 3 == 0)
        .density(Density::Compact)
        .data("data-fab", "1"))
        .expect("valid fab");
        assert!(format!("{node:?}").contains("sm-fab"));
    }

    let fab_cmd = fab(FabOptions::<TestHost>::new(
        "fab-cmd",
        "Run",
        MaterialSymbol::Add,
        ButtonAction::Command("on_fab"),
    )
    .disabled(true))
    .expect("valid command fab");
    assert!(format!("{fab_cmd:?}").contains("on_fab"));

    let fab_submit = fab(FabOptions::<TestHost>::new(
        "fab-sub",
        "Save",
        MaterialSymbol::Check,
        ButtonAction::Submit(SubmitAction::new()),
    )
    .disabled(true))
    .expect("valid submit fab");
    assert!(format!("{fab_submit:?}").contains("disabled"));

    assert!(fab(FabOptions::<TestHost>::new(
        "bad id",
        "Add",
        MaterialSymbol::Add,
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(fab(FabOptions::<TestHost>::new(
        "fab-b",
        "   ",
        MaterialSymbol::Add,
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(fab(FabOptions::<TestHost>::new(
        "fab-f",
        "Add",
        MaterialSymbol::Add,
        ButtonAction::Submit(bad_submit.clone())
    ))
    .is_none());
    assert!(fab(FabOptions::<TestHost>::new(
        "fab-d",
        "Add",
        MaterialSymbol::Add,
        ButtonAction::Submit(SubmitAction::new())
    )
    .data("bad", "1"))
    .is_none());

    // Extended FAB on TestHost
    let efab_link = extended_fab(
        ExtendedFabOptions::<TestHost>::new(
            "efab-link",
            "Compose",
            ButtonAction::Link(href("/compose")),
        )
        .icon(MaterialSymbol::Edit)
        .size(FabSize::Large)
        .palette(FabPalette::Tertiary)
        .expanded(false)
        .lowered(true)
        .disabled(true)
        .density(Density::Compact)
        .data("data-efab", "1"),
    )
    .expect("valid collapsed link extended fab");
    assert!(format!("{efab_link:?}").contains("sm-fab--collapsed"));

    let efab_link_active = extended_fab(
        ExtendedFabOptions::<TestHost>::new(
            "efab-link-on",
            "Compose",
            ButtonAction::Link(href("/compose")),
        )
        .palette(FabPalette::Secondary)
        .size(FabSize::Medium),
    )
    .expect("valid active link extended fab");
    assert!(format!("{efab_link_active:?}").contains("/compose"));

    let efab_cmd = extended_fab(
        ExtendedFabOptions::<TestHost>::new("efab-cmd", "New", ButtonAction::Command("on_efab"))
            .disabled(true),
    )
    .expect("valid command extended fab");
    assert!(format!("{efab_cmd:?}").contains("on_efab"));

    let efab_sub = extended_fab(
        ExtendedFabOptions::<TestHost>::new(
            "efab-sub",
            "Submit",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .disabled(true),
    )
    .expect("valid submit extended fab");
    assert!(format!("{efab_sub:?}").contains("submit"));

    assert!(extended_fab(ExtendedFabOptions::<TestHost>::new(
        "bad id",
        "L",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(extended_fab(ExtendedFabOptions::<TestHost>::new(
        "ef-x",
        " ",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(extended_fab(
        ExtendedFabOptions::<TestHost>::new("ef-x", "L", ButtonAction::Submit(SubmitAction::new()))
            .expanded(false)
    )
    .is_none());
    assert!(extended_fab(ExtendedFabOptions::<TestHost>::new(
        "ef-x",
        "L",
        ButtonAction::Submit(bad_submit.clone())
    ))
    .is_none());
    assert!(extended_fab(
        ExtendedFabOptions::<TestHost>::new("ef-x", "L", ButtonAction::Submit(SubmitAction::new()))
            .data("bad", "1")
    )
    .is_none());

    // FAB Menu on TestHost
    let fm_open = fab_menu(
        FabMenuOptions::<TestHost>::new("fm-open", "Actions", MaterialSymbol::Add)
            .close_icon(MaterialSymbol::Close)
            .close_label("Dismiss")
            .palette(FabPalette::SecondaryContainer)
            .open(true)
            .density(Density::Compact)
            .data("data-fm", "open")
            .entry(
                FabMenuItem::new(
                    "Run",
                    MaterialSymbol::Check,
                    ButtonAction::Command("on_item"),
                )
                .disabled(true)
                .data("data-item", "1"),
            )
            .entries([
                FabMenuItem::new(
                    "Docs",
                    MaterialSymbol::Info,
                    ButtonAction::Link(href("/docs")),
                )
                .disabled(true),
                FabMenuItem::new(
                    "Home",
                    MaterialSymbol::Home,
                    ButtonAction::Link(href("/home")),
                ),
                FabMenuItem::new(
                    "Save",
                    MaterialSymbol::Edit,
                    ButtonAction::Submit(SubmitAction::new()),
                ),
            ]),
    )
    .expect("valid open fab menu");
    let fm_dbg = format!("{fm_open:?}");
    assert!(fm_dbg.contains("sm-fab-menu--open"));
    assert!(fm_dbg.contains("Dismiss"));

    let fm_closed = fab_menu(
        FabMenuOptions::<TestHost>::new("fm-closed", "Actions", MaterialSymbol::Add)
            .entry(FabMenuItem::new(
                "Link",
                MaterialSymbol::Info,
                ButtonAction::Link(href("/x")),
            ))
            .entry(
                FabMenuItem::new(
                    "Dis",
                    MaterialSymbol::Edit,
                    ButtonAction::Submit(SubmitAction::new()),
                )
                .disabled(true),
            ),
    )
    .expect("valid closed fab menu");
    assert!(format!("{fm_closed:?}").contains("hidden"));

    assert!(fab_menu(FabMenuOptions::<TestHost>::new(
        "bad id",
        "A",
        MaterialSymbol::Add
    ))
    .is_none());
    assert!(fab_menu(FabMenuOptions::<TestHost>::new(
        "fm-e",
        " ",
        MaterialSymbol::Add
    ))
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<TestHost>::new("fm-e", "A", MaterialSymbol::Add).close_label(" ")
    )
    .is_none());
    let seven: Vec<_> = (0..7)
        .map(|_| {
            FabMenuItem::<TestHost>::new(
                "X",
                MaterialSymbol::Add,
                ButtonAction::Submit(SubmitAction::new()),
            )
        })
        .collect();
    assert!(fab_menu(
        FabMenuOptions::<TestHost>::new("fm-7", "A", MaterialSymbol::Add).entries(seven)
    )
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<TestHost>::new("fm-bl", "A", MaterialSymbol::Add).entry(FabMenuItem::new(
            " ",
            MaterialSymbol::Add,
            ButtonAction::Submit(SubmitAction::new())
        ))
    )
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<TestHost>::new("fm-bf", "A", MaterialSymbol::Add).entry(FabMenuItem::new(
            "Ok",
            MaterialSymbol::Add,
            ButtonAction::Submit(bad_submit)
        ))
    )
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<TestHost>::new("fm-bd", "A", MaterialSymbol::Add).entry(
            FabMenuItem::new(
                "Ok",
                MaterialSymbol::Add,
                ButtonAction::Submit(SubmitAction::new())
            )
            .data("bad", "1")
        )
    )
    .is_none());
    assert!(fab_menu(
        FabMenuOptions::<TestHost>::new("fm-brd", "A", MaterialSymbol::Add)
            .data("bad", "1")
            .entry(FabMenuItem::new(
                "Ok",
                MaterialSymbol::Add,
                ButtonAction::Submit(SubmitAction::new())
            ))
    )
    .is_none());
}

#[test]
fn button_group_split_button_segmented_and_icon_button() {
    let bad_submit = SubmitAction::new().form("bad id");

    // ButtonGroup on TestHost
    for (idx, size) in [
        ButtonSize::ExtraSmall,
        ButtonSize::Small,
        ButtonSize::Medium,
        ButtonSize::Large,
        ButtonSize::ExtraLarge,
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("bg-{idx}");
        let id1 = format!("bg-{idx}-1");
        let id2 = format!("bg-{idx}-2");
        let id3 = format!("bg-{idx}-3");
        let id4 = format!("bg-{idx}-4");
        let node = button_group(
            ButtonGroupOptions::<TestHost>::new(&id, "Toolbar")
                .kind(if idx % 2 == 0 {
                    ButtonGroupKind::Standard
                } else {
                    ButtonGroupKind::Connected
                })
                .size(size)
                .selection(match idx % 3 {
                    0 => ButtonGroupSelection::None,
                    1 => ButtonGroupSelection::Single,
                    _ => ButtonGroupSelection::Multiple,
                })
                .density(Density::Compact)
                .data("data-bg", "1")
                .item(
                    ButtonGroupItem::icon_only(
                        &id1,
                        "Bold",
                        MaterialSymbol::Edit,
                        ButtonAction::Command("on_bold"),
                    )
                    .selected(idx != 0)
                    .data("data-item", "1"),
                )
                .items([
                    ButtonGroupItem::new(&id2, "Link", ButtonAction::Link(href("/l")))
                        .accessible_name("Go link")
                        .icon(MaterialSymbol::Home),
                    ButtonGroupItem::new(&id3, "DisLink", ButtonAction::Link(href("/dl")))
                        .disabled(true),
                    ButtonGroupItem::new(&id4, "DisSub", ButtonAction::Submit(SubmitAction::new()))
                        .disabled(true),
                ]),
        )
        .expect("valid button group");
        assert!(format!("{node:?}").contains("on_bold"));
    }

    assert!(button_group(ButtonGroupOptions::<TestHost>::new("bad id", "G")).is_none());
    assert!(button_group(ButtonGroupOptions::<TestHost>::new("bg-x", " ")).is_none());
    assert!(
        button_group(
            ButtonGroupOptions::<TestHost>::new("bg-x", "G").item(ButtonGroupItem::new(
                "i1",
                "One",
                ButtonAction::Submit(SubmitAction::new())
            ))
        )
        .is_none()
    );
    assert!(
        button_group(ButtonGroupOptions::<TestHost>::new("bg-x", "G").items([
            ButtonGroupItem::new("bad id", "One", ButtonAction::Submit(SubmitAction::new())),
            ButtonGroupItem::new("i2", "Two", ButtonAction::Submit(SubmitAction::new())),
        ]))
        .is_none()
    );
    assert!(
        button_group(ButtonGroupOptions::<TestHost>::new("bg-x", "G").items([
            ButtonGroupItem::new("dup", "One", ButtonAction::Submit(SubmitAction::new())),
            ButtonGroupItem::new("dup", "Two", ButtonAction::Submit(SubmitAction::new())),
        ]))
        .is_none()
    );
    assert!(
        button_group(ButtonGroupOptions::<TestHost>::new("bg-x", "G").items([
            ButtonGroupItem::new("i1", "  ", ButtonAction::Submit(SubmitAction::new())),
            ButtonGroupItem::new("i2", "Two", ButtonAction::Submit(SubmitAction::new())),
        ]))
        .is_none()
    );
    assert!(
        button_group(ButtonGroupOptions::<TestHost>::new("bg-bf", "G").items([
            ButtonGroupItem::new("i1", "One", ButtonAction::Submit(bad_submit.clone())),
            ButtonGroupItem::new("i2", "Two", ButtonAction::Submit(SubmitAction::new())),
        ]))
        .is_none()
    );
    assert!(button_group(
        ButtonGroupOptions::<TestHost>::new("bg-bd", "G")
            .data("bad", "1")
            .items([
                ButtonGroupItem::new("i1", "One", ButtonAction::Submit(SubmitAction::new())),
                ButtonGroupItem::new("i2", "Two", ButtonAction::Submit(SubmitAction::new())),
            ])
    )
    .is_none());
    assert!(button_group(
        ButtonGroupOptions::<TestHost>::new("bg-bid", "G").items([
            ButtonGroupItem::new("i1", "One", ButtonAction::Submit(SubmitAction::new()))
                .data("bad", "1"),
            ButtonGroupItem::new("i2", "Two", ButtonAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());

    // SplitButton on TestHost (covering all placements including TopStart/TopEnd for menu.rs!)
    for (idx, (app, size, placement)) in [
        (
            SplitButtonAppearance::Elevated,
            ButtonSize::ExtraSmall,
            MenuPlacement::BottomStart,
        ),
        (
            SplitButtonAppearance::Filled,
            ButtonSize::Small,
            MenuPlacement::BottomEnd,
        ),
        (
            SplitButtonAppearance::Tonal,
            ButtonSize::Medium,
            MenuPlacement::TopStart,
        ),
        (
            SplitButtonAppearance::Outlined,
            ButtonSize::Large,
            MenuPlacement::TopEnd,
        ),
        (
            SplitButtonAppearance::Filled,
            ButtonSize::ExtraLarge,
            MenuPlacement::BottomEnd,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("sb-{idx}");
        let node = split_button(
            SplitButtonOptions::<TestHost>::new(&id, "Send", ButtonAction::Link(href("/send")))
                .menu_label("Send options")
                .appearance(app)
                .size(size)
                .icon(MaterialSymbol::Send)
                .open(idx % 2 == 0)
                .disabled(idx % 2 == 1)
                .placement(placement)
                .density(Density::Compact)
                .data("data-sb", "1")
                .entries([
                    MenuEntry::Item(MenuItem::new(
                        "Schedule",
                        MenuItemAction::Submit(SubmitAction::new()),
                    )),
                    MenuEntry::Divider,
                ]),
        )
        .expect("valid split button");
        assert!(format!("{node:?}").contains("sm-split-button"));
    }

    let sb_cmd_dis = split_button(
        SplitButtonOptions::<TestHost>::new("sb-cmd", "Run", ButtonAction::Command("on_run"))
            .disabled(true)
            .item(MenuItem::new("Now", MenuItemAction::Command("on_now")))
            .divider(),
    )
    .expect("valid disabled command split button");
    assert!(format!("{sb_cmd_dis:?}").contains("on_run"));

    let sb_sub = split_button(
        SplitButtonOptions::<TestHost>::new(
            "sb-sub",
            "Submit",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .item(MenuItem::new(
            "Now",
            MenuItemAction::Submit(SubmitAction::new()),
        )),
    )
    .expect("valid submit split button");
    assert!(format!("{sb_sub:?}").contains("submit"));

    assert!(split_button(SplitButtonOptions::<TestHost>::new(
        "bad id",
        "S",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(split_button(SplitButtonOptions::<TestHost>::new(
        "sb-e",
        " ",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<TestHost>::new("sb-e", "S", ButtonAction::Submit(SubmitAction::new()))
            .menu_label(" ")
    )
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<TestHost>::new("sb-e", "S", ButtonAction::Submit(SubmitAction::new()))
            .divider()
    )
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<TestHost>::new("sb-bf", "S", ButtonAction::Submit(bad_submit.clone()))
            .item(MenuItem::new(
                "A",
                MenuItemAction::Submit(SubmitAction::new())
            ))
    )
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<TestHost>::new(
            "sb-bi",
            "S",
            ButtonAction::Submit(SubmitAction::new())
        )
        .item(MenuItem::new(
            "A",
            MenuItemAction::Submit(bad_submit.clone())
        ))
    )
    .is_none());
    assert!(split_button(
        SplitButtonOptions::<TestHost>::new(
            "sb-bd",
            "S",
            ButtonAction::Submit(SubmitAction::new())
        )
        .data("bad", "1")
        .item(MenuItem::new(
            "A",
            MenuItemAction::Submit(SubmitAction::new())
        ))
    )
    .is_none());

    // SegmentedButton on TestHost
    let seg_multi = segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-m", "Filters")
            .selection(SegmentedSelection::Multiple)
            .show_check(true)
            .density(Density::Compact)
            .data("data-seg", "multi")
            .segment(
                SegmentItem::new("seg-m1", "Open", SegmentAction::Command("on_open"))
                    .accessible_name("Open items")
                    .icon(MaterialSymbol::Check)
                    .selected(true)
                    .data("data-s", "1"),
            )
            .segments([SegmentItem::icon_only(
                "seg-m2",
                "Closed",
                MaterialSymbol::Close,
                SegmentAction::Submit(SubmitAction::new()),
            )
            .disabled(true)]),
    )
    .expect("valid multi segmented button");
    assert!(format!("{seg_multi:?}").contains("aria-pressed"));

    let seg_single = segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-nc", "Sort")
            .selection(SegmentedSelection::Single)
            .show_check(false)
            .segments([
                SegmentItem::new("seg-n1", "Asc", SegmentAction::Submit(SubmitAction::new()))
                    .icon(MaterialSymbol::Add)
                    .disabled(true),
                SegmentItem::new("seg-n2", "Desc", SegmentAction::Submit(SubmitAction::new())),
            ]),
    )
    .expect("valid single no-check segmented button");
    assert!(format!("{seg_single:?}").contains("radiogroup"));

    assert!(segmented_button(SegmentedButtonOptions::<TestHost>::new("bad id", "S")).is_none());
    assert!(segmented_button(SegmentedButtonOptions::<TestHost>::new("seg-x", " ")).is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-x", "S").segments([
            SegmentItem::new("bad id", "A", SegmentAction::Submit(SubmitAction::new())),
            SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-x", "S").segments([
            SegmentItem::new("dup", "A", SegmentAction::Submit(SubmitAction::new())),
            SegmentItem::new("dup", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-x", "S").segments([
            SegmentItem::new("s1", "  ", SegmentAction::Submit(SubmitAction::new())),
            SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-bf", "S").segments([
            SegmentItem::new("s1", "A", SegmentAction::Submit(bad_submit.clone())),
            SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-bd", "S")
            .data("bad", "1")
            .segments([
                SegmentItem::new("s1", "A", SegmentAction::Submit(SubmitAction::new())),
                SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
            ])
    )
    .is_none());
    assert!(segmented_button(
        SegmentedButtonOptions::<TestHost>::new("seg-bid", "S").segments([
            SegmentItem::new("s1", "A", SegmentAction::Submit(SubmitAction::new()))
                .data("bad", "1"),
            SegmentItem::new("s2", "B", SegmentAction::Submit(SubmitAction::new())),
        ])
    )
    .is_none());

    // IconButton on TestHost
    for (idx, (app, size, width, shape)) in [
        (
            IconButtonAppearance::Standard,
            IconButtonSize::ExtraSmall,
            IconButtonWidth::Default,
            IconButtonShape::Round,
        ),
        (
            IconButtonAppearance::Filled,
            IconButtonSize::Small,
            IconButtonWidth::Narrow,
            IconButtonShape::Square,
        ),
        (
            IconButtonAppearance::Tonal,
            IconButtonSize::Medium,
            IconButtonWidth::Wide,
            IconButtonShape::Round,
        ),
        (
            IconButtonAppearance::Outlined,
            IconButtonSize::Large,
            IconButtonWidth::Narrow,
            IconButtonShape::Square,
        ),
        (
            IconButtonAppearance::Filled,
            IconButtonSize::ExtraLarge,
            IconButtonWidth::Wide,
            IconButtonShape::Round,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("ib-{idx}");
        let node = icon_button(
            IconButtonOptions::<TestHost>::new(
                &id,
                "Star",
                MaterialSymbol::Star,
                ButtonAction::Command("on_star"),
            )
            .selected_icon(MaterialSymbol::Favorite)
            .appearance(app)
            .size(size)
            .width(width)
            .shape(shape)
            .selected(idx % 2 == 0)
            .disabled(idx % 2 == 1)
            .density(Density::Compact)
            .data("data-ib", "1"),
        )
        .expect("valid icon button");
        assert!(format!("{node:?}").contains("on_star"));
    }

    let ib_sub = icon_button(IconButtonOptions::<TestHost>::new(
        "ib-sub",
        "Submit",
        MaterialSymbol::Check,
        ButtonAction::Submit(SubmitAction::new()),
    ))
    .expect("valid submit icon button");
    assert!(format!("{ib_sub:?}").contains("submit"));

    let ib_link = icon_button(
        IconButtonOptions::<TestHost>::new(
            "ib-l",
            "Home",
            MaterialSymbol::Home,
            ButtonAction::Link(href("/home")),
        )
        .data("data-l", "1"),
    )
    .expect("valid link icon button");
    assert!(format!("{ib_link:?}").contains("/home"));

    let ib_link_dis = icon_button(
        IconButtonOptions::<TestHost>::new(
            "ib-ld",
            "Home",
            MaterialSymbol::Home,
            ButtonAction::Link(href("/home")),
        )
        .disabled(true),
    )
    .expect("valid disabled link icon button");
    assert!(format!("{ib_link_dis:?}").contains("aria-disabled"));

    assert!(icon_button(IconButtonOptions::<TestHost>::new(
        "bad id",
        "X",
        MaterialSymbol::Home,
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(icon_button(IconButtonOptions::<TestHost>::new(
        "ib-x",
        " ",
        MaterialSymbol::Home,
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(icon_button(
        IconButtonOptions::<TestHost>::new(
            "ib-x",
            "X",
            MaterialSymbol::Home,
            ButtonAction::Link(href("/"))
        )
        .selected(true)
    )
    .is_none());
    assert!(icon_button(IconButtonOptions::<TestHost>::new(
        "ib-bf",
        "X",
        MaterialSymbol::Home,
        ButtonAction::Submit(bad_submit)
    ))
    .is_none());
    assert!(icon_button(
        IconButtonOptions::<TestHost>::new(
            "ib-bd",
            "X",
            MaterialSymbol::Home,
            ButtonAction::Submit(SubmitAction::new())
        )
        .data("bad", "1")
    )
    .is_none());
}

#[test]
fn bottom_sheet_and_side_sheet_all_variants() {
    let bs_std = bottom_sheet(
        BottomSheetOptions::<TestHost>::standard("bs-std", "Details")
            .kind(SheetKind::Standard)
            .open(false)
            .show_drag_handle(false)
            .body("body".into())
            .action("ok".into())
            .actions(["cancel".into()])
            .close_label("  ")
            .close_on_backdrop(false)
            .density(Density::Compact)
            .on_close("on_bs_close")
            .data("data-bs", "1"),
    )
    .expect("valid standard bottom sheet");
    let bs_dbg = format!("{bs_std:?}");
    assert!(bs_dbg.contains("hidden"));
    assert!(bs_dbg.contains("on_bs_close"));

    let bs_modal = bottom_sheet(
        BottomSheetOptions::<TestHost>::new("bs-modal", "Confirm")
            .open(true)
            .close_on_backdrop(false)
            .close_label("Dismiss")
            .body("Body text".into())
            .action("OK".into()),
    )
    .expect("valid modal bottom sheet");
    assert!(format!("{bs_modal:?}").contains("Dismiss"));

    let ss_host = side_sheet(
        SideSheetOptions::<TestHost>::standard("ss-std", "Inspector")
            .kind(SheetKind::Modal)
            .edge(SideSheetEdge::Start)
            .open(true)
            .body("inspect".into())
            .action("apply".into())
            .actions(["reset".into()])
            .close_label("Close panel")
            .close_on_backdrop(false)
            .density(Density::Dense)
            .on_close("on_ss_close")
            .data("data-ss", "1"),
    )
    .expect("valid side sheet");
    assert!(format!("{ss_host:?}").contains("sm-sheet--edge-start"));

    let ss_plain = side_sheet(
        SideSheetOptions::<TestHost>::new("ss-plain", "Filters")
            .kind(SheetKind::Standard)
            .edge(SideSheetEdge::End)
            .open(false)
            .close_label("   "),
    )
    .expect("valid closed standard side sheet");
    assert!(format!("{ss_plain:?}").contains("hidden"));

    assert!(bottom_sheet(BottomSheetOptions::<TestHost>::new("bad id", "H")).is_none());
    assert!(bottom_sheet(BottomSheetOptions::<TestHost>::new("bs-x", " ")).is_none());
    assert!(side_sheet(SideSheetOptions::<TestHost>::new("bad id", "H")).is_none());
    assert!(side_sheet(SideSheetOptions::<TestHost>::new("ss-x", " ")).is_none());
    assert!(
        bottom_sheet(BottomSheetOptions::<TestHost>::new("bs-d", "H").data("bad", "1")).is_none()
    );

    let bs_render =
        bottom_sheet(BottomSheetOptions::<Plain>::new("bs-r", "H").body(slot("Hi"))).unwrap();
    assert!(validate_tree(&bs_render).is_ok());
}
