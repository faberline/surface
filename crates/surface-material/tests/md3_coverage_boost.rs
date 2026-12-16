//! Targeted coverage tests for MD3 `Select`, `CommandMenu`, `DataTable`, and `Banner`.

use surface::{Length, Node, Rect, Role, Style, TextMeasurer, TextStyle};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, Key, KeyPress, Modifiers, Runtime, View,
};
use surface_material::{
    shape::LayoutDirection, BannerAction, BannerOptions, BannerSeverity, CommandMenuEntry,
    CommandMenuItem, CommandMenuMeasurement, CommandMenuOptions, DataTableAlign, DataTableColumn,
    DataTableOptions, DataTableRow, DataTableSort, Density, MaterialSymbol, MenuAnchor,
    MenuAtOptions, MenuTypeahead, SelectAppearance, SelectMeasurement, SelectOption, SelectOptions,
    SharedMenuTypeahead, Theme,
};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, font_size: f32, _max_width: Option<f32>) -> (f32, f32) {
        let width = text.chars().count() as f32 * (font_size * 0.6);
        (width.max(1.), font_size * 1.4)
    }

    fn measure_text(
        &mut self,
        text: &str,
        style: &TextStyle,
        _max_width: Option<f32>,
    ) -> (f32, f32) {
        let width = text.chars().count() as f32 * (style.font_size * 0.6);
        let height = style.line_height.unwrap_or(style.font_size * 1.4);
        (width.max(1.), height)
    }
}

fn node<'a, A: Application>(rt: &'a Runtime<A>, id: &str) -> &'a Node {
    let nid = rt
        .dom()
        .by_id(id)
        .unwrap_or_else(|| panic!("missing node id `{id}`"));
    rt.dom().get(nid).unwrap()
}

// ============================================================================
// Select coverage (`crates/surface-material/src/select.rs`)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
enum SelectMsg {
    Toggle,
    Pick(String),
    Focus(String),
    Dismiss,
}

struct SelectHarness {
    open: bool,
    disabled: bool,
    appearance: SelectAppearance,
    error: Option<&'static str>,
    supporting: Option<&'static str>,
    selected: Option<String>,
    width: f32,
    direction: LayoutDirection,
    density: Density,
    all_items_disabled: bool,
    use_explicit_state: bool,
    typeahead_state: SharedMenuTypeahead,
    measurement: SelectMeasurement,
    manual_anchor: Option<MenuAnchor>,
    picked: Vec<String>,
    focused_hits: Vec<String>,
}

impl Default for SelectHarness {
    fn default() -> Self {
        Self {
            open: false,
            disabled: false,
            appearance: SelectAppearance::Outlined,
            error: None,
            supporting: None,
            selected: None,
            width: 240.,
            direction: LayoutDirection::LeftToRight,
            density: Density::Standard,
            all_items_disabled: false,
            use_explicit_state: false,
            typeahead_state: MenuTypeahead::shared(),
            measurement: SelectMeasurement::new(),
            manual_anchor: None,
            picked: Vec::new(),
            focused_hits: Vec::new(),
        }
    }
}

impl Application for SelectHarness {
    type Message = SelectMsg;

    fn update(&mut self, msg: SelectMsg) {
        match msg {
            SelectMsg::Toggle => self.open = !self.open,
            SelectMsg::Pick(id) => {
                self.picked.push(id.clone());
                self.selected = Some(id);
                self.open = false;
            }
            SelectMsg::Focus(id) => self.focused_hits.push(id),
            SelectMsg::Dismiss => self.open = false,
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.measurement.advance("sel", &frame)
    }

    fn view(&self) -> View<SelectMsg> {
        let theme = Theme::light();
        let mut opts = SelectOptions::new("sel", "Region")
            .with_placeholder("Select one")
            .with_selected(self.selected.as_deref())
            .with_open(self.open)
            .with_disabled(self.disabled)
            .with_appearance(self.appearance)
            .with_width(self.width)
            .with_direction(self.direction)
            .with_density(self.density)
            .with_restore_focus_to("fallback-btn");
        if let Some(supporting) = self.supporting {
            opts = opts.with_supporting_text(supporting);
        }
        if let Some(error) = self.error {
            opts = opts.with_error(error);
        }

        let items = if self.all_items_disabled {
            vec![
                SelectOption::new("ap", "Asia Pacific").with_disabled(true),
                SelectOption::new("eu", "Europe").with_disabled(true),
            ]
        } else {
            vec![
                SelectOption::new("ap", "Asia Pacific"),
                SelectOption::new("br", "Brazil").with_disabled(true),
                SelectOption::new("de", "Denmark"),
                SelectOption::new("deu", "Deutschland"),
            ]
        };

        let effective_measurement = match self.manual_anchor {
            Some(anchor) => SelectMeasurement::new().with_anchor(anchor),
            None => self.measurement,
        };

        let select_view = if self.use_explicit_state {
            theme.select_with_typeahead_state(
                opts,
                items,
                SelectMsg::Toggle,
                |id| SelectMsg::Pick(id.to_owned()),
                &self.typeahead_state,
                |id| SelectMsg::Focus(id.to_owned()),
                SelectMsg::Dismiss,
                &effective_measurement,
            )
        } else {
            theme.select(
                opts,
                items,
                SelectMsg::Toggle,
                |id| SelectMsg::Pick(id.to_owned()),
                SelectMsg::Dismiss,
                &effective_measurement,
            )
        };

        let fallback = theme.button("fallback-btn", "Fallback", SelectMsg::Dismiss);
        View::new(Node::new(Role::Window, "").styled(Style::column().padding(16.).gap(12.)))
            .children([fallback, select_view])
    }
}

#[test]
fn select_measurement_advance_typeahead_state_rtl_and_disabled_options() {
    let mut rt = Runtime::new(SelectHarness {
        use_explicit_state: true,
        direction: LayoutDirection::RightToLeft,
        density: Density::Compact,
        supporting: Some("Pick your deployment region"),
        ..SelectHarness::default()
    })
    .unwrap();

    // Before first render, measurement has no anchor or content height.
    assert!(rt.app().measurement.anchor().is_none());
    assert!(rt.app().measurement.content_height().is_none());

    // Render and settle so `SelectMeasurement::advance` measures the trigger anchor.
    for _ in 0..3 {
        rt.render(800., 600., &mut Metrics).unwrap();
    }
    assert!(rt.app().measurement.anchor().is_some());
    assert!(rt.app().measurement.content_height().is_none());
    assert!(rt.dom().by_id("sel-supporting").is_some());
    assert_eq!(node(&rt, "sel-label").text_value(), Some("Region"));

    // Open the select and settle so `content_height` is measured too.
    rt.activate("sel-trigger").unwrap();
    for _ in 0..3 {
        rt.render(800., 600., &mut Metrics).unwrap();
    }
    assert!(rt.app().open);
    assert!(rt.app().measurement.content_height().is_some());
    assert!(rt.dom().by_id("sel-option-br").is_some());
    assert!(node(&rt, "sel-option-br").is_disabled());

    // Multi-character typeahead via caller-owned `SharedMenuTypeahead` ("d" -> Denmark, "deu" -> Deutschland).
    rt.set_time(100.);
    rt.key(&KeyPress::new(
        Key::Character("d".into()),
        Modifiers::default(),
    ))
    .unwrap();
    assert_eq!(rt.focused(), Some("sel-option-de"));
    rt.set_time(200.);
    rt.key(&KeyPress::new(
        Key::Character("e".into()),
        Modifiers::default(),
    ))
    .unwrap();
    rt.set_time(250.);
    rt.key(&KeyPress::new(
        Key::Character("u".into()),
        Modifiers::default(),
    ))
    .unwrap();
    assert_eq!(rt.focused(), Some("sel-option-deu"));
    assert!(!rt.app().focused_hits.is_empty());

    // Activate selected option.
    rt.activate("sel-option-deu").unwrap();
    assert!(!rt.app().open);
    assert_eq!(rt.app().selected.as_deref(), Some("deu"));
}

#[test]
fn select_outlined_and_filled_disabled_error_width_and_unplaceable_variants() {
    // 1. Outlined + disabled + supporting text + invalid width (falls back to DEFAULT_WIDTH)
    let mut rt = Runtime::new(SelectHarness {
        appearance: SelectAppearance::Outlined,
        disabled: true,
        supporting: Some("Disabled helper"),
        width: f32::NAN,
        ..SelectHarness::default()
    })
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert!(node(&rt, "sel-trigger").is_disabled());
    assert!(rt.dom().by_id("sel-supporting").is_some());

    // 2. Outlined + error
    let mut rt = Runtime::new(SelectHarness {
        appearance: SelectAppearance::Outlined,
        error: Some("Selection is required"),
        ..SelectHarness::default()
    })
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert!(node(&rt, "sel-trigger").is_invalid());
    assert_eq!(
        node(&rt, "sel-supporting").text_value(),
        Some("Selection is required")
    );

    // 3. Filled appearance: rest, open, error, disabled
    let valid_anchor = MenuAnchor::from_rect(
        Rect::new(20., 40., 240., 56.),
        Rect::new(0., 0., 800., 600.),
    )
    .unwrap();
    for (open, disabled, error) in [
        (false, false, None),
        (true, false, None),
        (false, false, Some("Invalid region")),
        (false, true, Some("Ignored when disabled")),
    ] {
        let mut rt = Runtime::new(SelectHarness {
            appearance: SelectAppearance::Filled,
            open,
            disabled,
            error,
            manual_anchor: Some(valid_anchor),
            ..SelectHarness::default()
        })
        .unwrap();
        rt.render(800., 600., &mut Metrics).unwrap();
        assert!(rt.dom().by_id("sel-trigger").is_some());
        if open && !disabled {
            assert!(rt.dom().by_id("sel-menu").is_some());
        } else {
            assert!(rt.dom().by_id("sel-menu").is_none());
        }
    }

    // 4. Open with all options disabled => initial_focus is None => stays collapsed
    let mut rt = Runtime::new(SelectHarness {
        open: true,
        all_items_disabled: true,
        manual_anchor: Some(valid_anchor),
        ..SelectHarness::default()
    })
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert!(rt.dom().by_id("sel-menu").is_none());

    // 5. Open with tiny viewport so `place_menu` returns None => stays collapsed
    let tiny_anchor =
        MenuAnchor::from_rect(Rect::new(2., 2., 4., 4.), Rect::new(0., 0., 10., 10.)).unwrap();
    let mut rt = Runtime::new(SelectHarness {
        open: true,
        manual_anchor: Some(tiny_anchor),
        ..SelectHarness::default()
    })
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert!(rt.dom().by_id("sel-menu").is_none());
}

// ============================================================================
// CommandMenu coverage (`crates/surface-material/src/command_menu.rs`)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
enum CmdMsg {
    Toggle,
    Pick(&'static str),
    Focus(String),
    Dismiss,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CmdMode {
    Plain,
    Typeahead,
    TypeaheadState,
}

struct CmdMenuHarness {
    mode: CmdMode,
    open: bool,
    separator_only: bool,
    measurement: CommandMenuMeasurement,
    state: SharedMenuTypeahead,
    picked: Vec<&'static str>,
    focused: Vec<String>,
}

impl CmdMenuHarness {
    fn new(mode: CmdMode) -> Self {
        Self {
            mode,
            open: false,
            separator_only: false,
            measurement: CommandMenuMeasurement::default(),
            state: MenuTypeahead::shared(),
            picked: Vec::new(),
            focused: Vec::new(),
        }
    }
}

impl Application for CmdMenuHarness {
    type Message = CmdMsg;

    fn update(&mut self, msg: CmdMsg) {
        match msg {
            CmdMsg::Toggle => self.open = !self.open,
            CmdMsg::Pick(id) => {
                self.picked.push(id);
                self.open = false;
            }
            CmdMsg::Focus(id) => self.focused.push(id),
            CmdMsg::Dismiss => self.open = false,
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.measurement.advance("cmd-menu", "cmd-trigger", &frame)
    }

    fn view(&self) -> View<CmdMsg> {
        let theme = Theme::dark().with_density(Density::Compact);
        let trigger = View::new(
            Node::new(Role::Button, "Open")
                .id("cmd-trigger")
                .styled(Style::row().width(Length::Px(4.)).height(Length::Px(4.))),
        )
        .on_press(CmdMsg::Toggle)
        .accessible_activation();

        let options = CommandMenuOptions {
            id: "cmd-menu",
            label: "Commands",
            trigger_id: "cmd-trigger",
            open: self.open,
            direction: LayoutDirection::LeftToRight,
            preferred_width: 220.,
            restore_focus_to: None,
        };

        let entries = if self.separator_only {
            vec![CommandMenuEntry::Separator { id: "only-sep" }]
        } else {
            vec![
                CommandMenuEntry::Separator { id: "lead-sep" },
                CommandMenuEntry::Item(CommandMenuItem {
                    id: "cmd-copy",
                    label: "Copy",
                    leading_icon: None,
                    trailing_icon: None,
                    disabled: false,
                    on_press: CmdMsg::Pick("cmd-copy"),
                }),
                CommandMenuEntry::Separator { id: "mid-sep" },
                CommandMenuEntry::Item(CommandMenuItem {
                    id: "cmd-disabled",
                    label: "Disabled",
                    leading_icon: None,
                    trailing_icon: None,
                    disabled: true,
                    on_press: CmdMsg::Pick("cmd-disabled"),
                }),
                CommandMenuEntry::Item(CommandMenuItem {
                    id: "cmd-save",
                    label: "Save",
                    leading_icon: None,
                    trailing_icon: None,
                    disabled: false,
                    on_press: CmdMsg::Pick("cmd-save"),
                }),
            ]
        };

        let menu = match self.mode {
            CmdMode::Plain => theme.command_menu(
                options,
                trigger,
                entries,
                CmdMsg::Dismiss,
                &self.measurement,
            ),
            CmdMode::Typeahead => theme.command_menu_with_typeahead(
                options,
                trigger,
                entries,
                |id| CmdMsg::Focus(id.to_owned()),
                CmdMsg::Dismiss,
                &self.measurement,
            ),
            CmdMode::TypeaheadState => theme.command_menu_with_typeahead_state(
                options,
                trigger,
                entries,
                &self.state,
                |id| CmdMsg::Focus(id.to_owned()),
                CmdMsg::Dismiss,
                &self.measurement,
            ),
        };

        View::new(Node::new(Role::Window, "").styled(Style::column().padding(2.))).children([menu])
    }
}

#[test]
fn command_menu_with_typeahead_and_state_and_edge_cases() {
    for mode in [CmdMode::Typeahead, CmdMode::TypeaheadState] {
        let mut rt = Runtime::new(CmdMenuHarness::new(mode)).unwrap();
        // Closed state
        for _ in 0..3 {
            rt.render(800., 600., &mut Metrics).unwrap();
        }
        assert!(rt.dom().by_id("cmd-menu").is_none());

        // Open and settle
        rt.activate("cmd-trigger").unwrap();
        for _ in 0..3 {
            rt.render(800., 600., &mut Metrics).unwrap();
        }
        assert!(rt.dom().by_id("cmd-menu").is_some());
        assert!(rt.dom().by_id("mid-sep").is_some());
        assert_eq!(rt.focused(), Some("cmd-copy"));

        // Typeahead 's' jumps to "cmd-save"
        rt.set_time(50.);
        rt.key(&KeyPress::new(
            Key::Character("s".into()),
            Modifiers::default(),
        ))
        .unwrap();
        assert_eq!(rt.focused(), Some("cmd-save"));
        assert_eq!(
            rt.app().focused.last().map(String::as_str),
            Some("cmd-save")
        );

        // Activate "cmd-save"
        rt.activate("cmd-save").unwrap();
        assert_eq!(rt.app().picked, vec!["cmd-save"]);
    }

    // Separator-only entries (no items) => returns collapsed for both Plain and Typeahead
    for mode in [CmdMode::Plain, CmdMode::Typeahead] {
        let mut h = CmdMenuHarness::new(mode);
        h.separator_only = true;
        let mut rt = Runtime::new(h).unwrap();
        for _ in 0..3 {
            rt.render(800., 600., &mut Metrics).unwrap();
        }
        rt.activate("cmd-trigger").unwrap();
        for _ in 0..3 {
            rt.render(800., 600., &mut Metrics).unwrap();
        }
        assert!(rt.dom().by_id("cmd-menu").is_none());
    }

    // Tiny viewport (10x10 with 4x4 trigger) => anchor exists, `place_menu` returns None => collapsed
    for mode in [CmdMode::Plain, CmdMode::Typeahead] {
        let mut rt = Runtime::new(CmdMenuHarness::new(mode)).unwrap();
        for _ in 0..3 {
            rt.render(10., 10., &mut Metrics).unwrap();
        }
        assert!(rt.app().measurement.anchor().is_some());
        rt.activate("cmd-trigger").unwrap();
        for _ in 0..3 {
            rt.render(10., 10., &mut Metrics).unwrap();
        }
        assert!(rt.dom().by_id("cmd-menu").is_none());
    }
}

#[test]
fn command_menu_at_options_separators_rtl_density_and_unplaceable_fallback() {
    struct MenuAtApp {
        use_typeahead: bool,
        tiny_viewport: bool,
    }
    impl Application for MenuAtApp {
        type Message = CmdMsg;
        fn update(&mut self, _: CmdMsg) {}
        fn view(&self) -> View<CmdMsg> {
            let t = Theme::light();
            let mut opts = MenuAtOptions::new("ctx", "Context", (20., 20.))
                .with_preferred_width(180.)
                .with_direction(LayoutDirection::RightToLeft)
                .with_density(Density::Dense)
                .with_restore_focus_to("ctx-root");
            opts = if self.tiny_viewport {
                opts.with_viewport(10., 10.)
            } else {
                opts.with_viewport(640., 480.)
            };
            let entries = [
                CommandMenuEntry::Item(CommandMenuItem {
                    id: "ctx-a",
                    label: "Alpha",
                    leading_icon: None,
                    trailing_icon: None,
                    disabled: false,
                    on_press: CmdMsg::Pick("ctx-a"),
                }),
                CommandMenuEntry::Separator { id: "ctx-sep" },
                CommandMenuEntry::Item(CommandMenuItem {
                    id: "ctx-b",
                    label: "Beta",
                    leading_icon: None,
                    trailing_icon: None,
                    disabled: false,
                    on_press: CmdMsg::Pick("ctx-b"),
                }),
            ];
            let panel = if self.use_typeahead {
                t.command_menu_at_with_typeahead(
                    opts,
                    entries,
                    |id| CmdMsg::Focus(id.to_owned()),
                    CmdMsg::Dismiss,
                )
            } else {
                t.command_menu_at(opts, entries, CmdMsg::Dismiss)
            };
            View::new(Node::new(Role::Window, "").id("ctx-root")).children([panel])
        }
    }

    for (use_typeahead, tiny_viewport) in [(false, false), (true, false), (false, true)] {
        let mut rt = Runtime::new(MenuAtApp {
            use_typeahead,
            tiny_viewport,
        })
        .unwrap();
        rt.render(640., 480., &mut Metrics).unwrap();
        assert!(rt.dom().by_id("ctx").is_some());
        assert!(rt.dom().by_id("ctx-sep").is_some());
    }
}

// ============================================================================
// DataTable coverage (`crates/surface-material/src/data_table.rs`)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
enum TableMsg {
    Sort,
    SelectAll,
    RowSelect(usize),
    RowActivate(usize),
}

struct TableHarness {
    selectable: bool,
    rtl: bool,
    activated: Vec<usize>,
}

impl Application for TableHarness {
    type Message = TableMsg;

    fn update(&mut self, msg: TableMsg) {
        if let TableMsg::RowActivate(i) = msg {
            self.activated.push(i);
        }
    }

    fn view(&self) -> View<TableMsg> {
        let theme = Theme::light();
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let opts = DataTableOptions::new("dt", "Deployments")
            .with_selectable(self.selectable)
            .with_select_all_label("Select all deployments")
            .with_on_select_all(TableMsg::SelectAll)
            .with_direction(direction)
            .with_density(Density::Dense);

        let cols = [
            DataTableColumn::new("c-name", "Name")
                .with_width(140.)
                .with_sort(DataTableSort::Ascending)
                .with_on_sort(TableMsg::Sort),
            DataTableColumn::new("c-status", "Status").with_align(DataTableAlign::Center),
            DataTableColumn::new("c-count", "Count").with_align(DataTableAlign::End),
        ];

        let rows = [
            DataTableRow::new("row-0", ["API", "OK", "12"])
                .with_on_select(TableMsg::RowSelect(0))
                .with_on_activate(TableMsg::RowActivate(0)),
            DataTableRow::new("row-1", ["Worker", "Idle", "0"])
                .with_disabled(true)
                .with_on_activate(TableMsg::RowActivate(1)),
        ];

        View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(500.))))
            .children([theme.data_table(opts, cols, rows)])
    }
}

#[test]
fn data_table_rtl_center_align_row_activation_unchecked_and_non_selectable() {
    // Selectable + RTL + unchecked select-all + fixed-width sortable header + center align + row activation
    let mut rt = Runtime::new(TableHarness {
        selectable: true,
        rtl: true,
        activated: Vec::new(),
    })
    .unwrap();
    rt.render(500., 400., &mut Metrics).unwrap();

    let select_all = node(&rt, "dt-select-all");
    assert_eq!(select_all.name(), "Select all deployments");
    assert_eq!(select_all.is_checked(), Some(false));
    assert!(!select_all.is_mixed());
    assert_eq!(node(&rt, "c-status-label").text_value(), Some("Status"));

    assert_eq!(node(&rt, "row-0").role(), Role::Row);
    assert!(!node(&rt, "row-0").is_disabled());
    assert!(node(&rt, "row-1").is_disabled());
    let row_id = rt.dom().by_id("row-0").unwrap();
    let row_bounds = rt.computed().unwrap().nodes[row_id.index()].bounds;
    assert!(row_bounds.height >= 36.);

    // Non-selectable table
    let mut rt = Runtime::new(TableHarness {
        selectable: false,
        rtl: false,
        activated: Vec::new(),
    })
    .unwrap();
    rt.render(500., 400., &mut Metrics).unwrap();
    assert!(rt.dom().by_id("dt-select-all").is_none());
    assert!(rt.dom().by_id("row-0-select").is_none());
}

// ============================================================================
// Banner coverage (`crates/surface-material/src/banner.rs`)
// ============================================================================

#[test]
fn banner_custom_icon_rtl_and_density_override() {
    #[derive(Clone)]
    enum BannerMsg {
        Retry,
        Close,
    }
    struct BannerApp;
    impl Application for BannerApp {
        type Message = BannerMsg;
        fn update(&mut self, _: BannerMsg) {}
        fn view(&self) -> View<BannerMsg> {
            let theme = Theme::light();
            let opts = BannerOptions::new("b-rtl", "Connection restored")
                .with_title("Status")
                .with_severity(BannerSeverity::Success)
                .with_icon(MaterialSymbol::CheckCircle.icon())
                .with_direction(LayoutDirection::RightToLeft)
                .with_density(Density::Dense);
            View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(500.))))
                .children([theme.banner(
                    opts,
                    [BannerAction::new("b-retry", "Retry", BannerMsg::Retry)],
                    Some(BannerMsg::Close),
                )])
        }
    }

    let mut rt = Runtime::new(BannerApp).unwrap();
    rt.render(500., 200., &mut Metrics).unwrap();
    assert!(rt.dom().by_id("b-rtl").is_some());
    assert!(rt.dom().by_id("b-rtl-icon").is_some());
    assert!(rt.dom().by_id("b-rtl-actions").is_some());
    assert_eq!(node(&rt, "b-rtl-title").text_value(), Some("Status"));
    assert_eq!(
        node(&rt, "b-rtl-message").text_value(),
        Some("Connection restored")
    );
}

#[test]
fn md3_option_and_enum_derived_traits_work() {
    assert_eq!(SelectAppearance::default(), SelectAppearance::Outlined);
    assert!(!format!("{:?}", SelectAppearance::Filled).is_empty());
    let opt = SelectOption::new("a", "Alpha");
    assert_eq!(opt, SelectOption::new("a", "Alpha"));
    assert!(!format!("{opt:?}").is_empty());
    let sel_opts = SelectOptions::new("s", "Label");
    assert!(!format!("{sel_opts:?}").is_empty());
    let meas = SelectMeasurement::default();
    assert!(!format!("{meas:?}").is_empty());

    let menu_opts = MenuAtOptions::new("m", "Menu", (0., 0.));
    assert!(!format!("{menu_opts:?}").is_empty());

    assert_eq!(DataTableAlign::default(), DataTableAlign::Start);
    assert!(!format!("{:?}", DataTableAlign::Center).is_empty());
    assert_eq!(DataTableSort::default(), DataTableSort::None);
    assert!(!format!("{:?}", DataTableSort::Descending).is_empty());

    assert_eq!(BannerSeverity::default(), BannerSeverity::Info);
    assert!(!format!("{:?}", BannerSeverity::Warning).is_empty());
    let banner_opts = BannerOptions::new("b", "Msg");
    assert!(!format!("{banner_opts:?}").is_empty());
}
