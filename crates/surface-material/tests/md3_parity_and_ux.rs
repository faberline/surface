use surface::{Length, Node, Rect, Role, Style, TextMeasurer, TextStyle};
use surface_app::{Application, Event, Key, KeyPress, Modifiers, Runtime, View};
use surface_material::{
    motion::{MotionScheme, MotionSpeed, MotionTrack},
    place_menu_at_point,
    shape::LayoutDirection,
    BannerAction, BannerOptions, BannerSeverity, BaselineSegmentedButtonOptions,
    BaselineSegmentedItem, BaselineSegmentedSelection, ButtonOptions, ButtonSize, ChipContent,
    ChipOptions, ChipStyle, CommandMenuEntry, CommandMenuItem, DataTableAlign, DataTableColumn,
    DataTableOptions, DataTableRow, DataTableSort, Density, IconButtonKind, IconButtonOptions,
    IconButtonShape, IconButtonSize, IconButtonWidth, MaterialIcon, MaterialSymbol, MenuAnchor,
    MenuAtOptions, MenuPlacement, MenuTypeahead, MenuTypeaheadItem, OutlinedTextFieldOptions,
    SelectAppearance, SelectMeasurement, SelectOption, SelectOptions, TargetMode, Theme,
    TYPEAHEAD_TIMEOUT_MS,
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

fn bounds_of<A: Application>(runtime: &Runtime<A>, id: &str) -> Rect {
    let node_id = runtime
        .dom()
        .by_id(id)
        .unwrap_or_else(|| panic!("missing node id `{id}`"));
    runtime.computed().unwrap().nodes[node_id.index()].bounds
}

#[test]
fn theme_defaults_and_density_target_mode_builders() {
    let default_theme = Theme::default();
    assert_eq!(default_theme.density, Density::Standard);
    assert_eq!(default_theme.target_mode, TargetMode::Auto);
    assert_eq!(default_theme.motion_scheme, MotionScheme::Expressive);
    assert_eq!(
        default_theme.spatial_spring(MotionSpeed::Fast),
        MotionScheme::Expressive.spring(MotionTrack::Spatial, MotionSpeed::Fast)
    );
    assert_eq!(default_theme.effective_density(None), Density::Standard);
    assert_eq!(
        default_theme.effective_density(Some(Density::Compact)),
        Density::Compact
    );

    // TargetMode::Auto enforces 48dp at Standard, but stays compact at Compact/Dense.
    assert_eq!(default_theme.hit_target_size(40., Density::Standard), 48.);
    assert_eq!(default_theme.hit_target_size(32., Density::Compact), 32.);
    assert_eq!(default_theme.hit_target_size(28., Density::Dense), 28.);

    // TargetMode::Touch always enforces 48dp even at Compact/Dense.
    let touch = default_theme
        .with_density(Density::Compact)
        .with_target_mode(TargetMode::Touch);
    assert_eq!(touch.hit_target_size(32., Density::Compact), 48.);
    assert_eq!(touch.hit_target_size(28., Density::Dense), 48.);

    // TargetMode::Pointer never inflates even at Standard.
    let pointer = default_theme.with_target_mode(TargetMode::Pointer);
    assert_eq!(pointer.hit_target_size(40., Density::Standard), 40.);
    assert_eq!(pointer.hit_target_size(32., Density::Compact), 32.);

    // MotionScheme opt-in to Standard.
    let std_motion = default_theme.with_motion_scheme(MotionScheme::Standard);
    assert_eq!(std_motion.motion_scheme, MotionScheme::Standard);
    assert_eq!(
        std_motion.spatial_spring(MotionSpeed::Fast).stiffness(),
        1400.
    );
}

struct DensityControlsApp {
    theme: Theme,
    selected: &'static str,
}

impl Application for DensityControlsApp {
    type Message = &'static str;

    fn update(&mut self, message: &'static str) {
        self.selected = message;
    }

    fn view(&self) -> View<&'static str> {
        let t = &self.theme;
        let btn = t
            .button_with_options(ButtonOptions::new("btn", "Save", 180.), "btn")
            .unwrap();
        let icon_btn = t
            .icon_button_with_options(
                IconButtonOptions {
                    id: "icon-btn",
                    name: "Refresh",
                    description: None,
                    kind: IconButtonKind::Standard,
                    size: IconButtonSize::Small,
                    width: IconButtonWidth::Default,
                    shape: IconButtonShape::Round,
                    disabled: false,
                },
                MaterialIcon::Command(MaterialSymbol::Close.icon()),
                "icon-btn",
            )
            .unwrap();
        let segmented = t
            .baseline_segmented_button(
                BaselineSegmentedButtonOptions {
                    id: "seg",
                    name: "Feature flag",
                    available_width: 320.,
                    direction: LayoutDirection::LeftToRight,
                    text_scale: 1.,
                    selection: BaselineSegmentedSelection::Single(self.selected),
                },
                [
                    BaselineSegmentedItem {
                        id: "seg-inherit",
                        label: Some("Inherit"),
                        name: None,
                        icon: None,
                        disabled: false,
                        on_activate: "seg-inherit",
                    },
                    BaselineSegmentedItem {
                        id: "seg-on",
                        label: Some("On"),
                        name: None,
                        icon: None,
                        disabled: false,
                        on_activate: "seg-on",
                    },
                    BaselineSegmentedItem {
                        id: "seg-off",
                        label: Some("Off"),
                        name: None,
                        icon: None,
                        disabled: false,
                        on_activate: "seg-off",
                    },
                ],
            )
            .unwrap();
        let chip = t
            .chip_with_options(
                ChipOptions {
                    id: "chip",
                    label: "Compact",
                    accessible_name: None,
                    direction: LayoutDirection::LeftToRight,
                    text_scale: 1.,
                    max_width: 200.,
                    disabled: false,
                },
                ChipContent::Assist {
                    style: ChipStyle::Flat,
                    leading: None,
                    message: "chip",
                },
            )
            .unwrap();
        let field = t
            .outlined_text_field(
                OutlinedTextFieldOptions::new("field", "Name", "Hangar"),
                |_| "field",
            )
            .unwrap();
        View::new(Node::new(Role::Window, "").styled(Style::column().gap(8.).padding(16.)))
            .children([btn, icon_btn, segmented, chip, field])
    }
}

#[test]
fn compact_and_dense_controls_do_not_inflate_to_48dp_on_desktop_auto() {
    // Compact (-2) + Auto => 32dp buttons, icon buttons, segmented buttons; 28dp chips; 48dp text field
    let mut compact_rt = Runtime::new(DensityControlsApp {
        theme: Theme::dark().with_density(Density::Compact),
        selected: "seg-on",
    })
    .unwrap();
    compact_rt.render(640., 480., &mut Metrics).unwrap();
    assert_eq!(bounds_of(&compact_rt, "btn").height, 32.);
    assert_eq!(bounds_of(&compact_rt, "btn-face").height, 32.);
    assert_eq!(bounds_of(&compact_rt, "icon-btn").height, 32.);
    assert_eq!(bounds_of(&compact_rt, "icon-btn-face").height, 32.);
    assert_eq!(bounds_of(&compact_rt, "seg-on").height, 32.);
    assert_eq!(bounds_of(&compact_rt, "seg-on-face").height, 32.);
    assert_eq!(bounds_of(&compact_rt, "chip").height, 28.);
    assert_eq!(bounds_of(&compact_rt, "field").height, 48.);

    // Dense (-3) + Auto => 28dp buttons, icon buttons, segmented buttons; 28dp chips; 40dp text field
    let mut dense_rt = Runtime::new(DensityControlsApp {
        theme: Theme::dark().with_density(Density::Dense),
        selected: "seg-on",
    })
    .unwrap();
    dense_rt.render(640., 480., &mut Metrics).unwrap();
    assert_eq!(bounds_of(&dense_rt, "btn").height, 28.);
    assert_eq!(bounds_of(&dense_rt, "icon-btn").height, 28.);
    assert_eq!(bounds_of(&dense_rt, "seg-on").height, 28.);
    assert_eq!(bounds_of(&dense_rt, "seg-on-face").height, 28.);
    assert_eq!(bounds_of(&dense_rt, "field").height, 44.);

    // Compact (-2) + TargetMode::Touch => visual face stays 32dp, hit box expands to 48dp!
    let mut touch_rt = Runtime::new(DensityControlsApp {
        theme: Theme::dark()
            .with_density(Density::Compact)
            .with_target_mode(TargetMode::Touch),
        selected: "seg-on",
    })
    .unwrap();
    touch_rt.render(640., 480., &mut Metrics).unwrap();
    assert_eq!(bounds_of(&touch_rt, "btn").height, 48.);
    assert_eq!(bounds_of(&touch_rt, "btn-face").height, 32.);
    assert_eq!(bounds_of(&touch_rt, "icon-btn").height, 48.);
    assert_eq!(bounds_of(&touch_rt, "icon-btn-face").height, 32.);
    assert_eq!(bounds_of(&touch_rt, "seg-on").height, 48.);
    assert_eq!(bounds_of(&touch_rt, "seg-on-face").height, 32.);
    assert_eq!(bounds_of(&touch_rt, "chip").height, 48.);

    // Check button size tokens scale across all tiers without violating minimums.
    let mut medium_opts = ButtonOptions::new("m", "Medium", 200.);
    medium_opts.size = ButtonSize::Medium;
    assert!(Theme::light()
        .with_density(Density::Dense)
        .button_with_options(medium_opts, ())
        .is_some());
}

#[test]
fn menu_at_viewport_collision_flips_above_and_leading_within_safe_inset() {
    let viewport = Rect::new(0., 0., 800., 600.);

    // Near top-left: opens Below, aligned to point.
    let top_left = place_menu_at_point(
        (24., 24.),
        viewport,
        (240., 200.),
        LayoutDirection::LeftToRight,
    )
    .expect("valid placement");
    assert_eq!(top_left.placement, MenuPlacement::Below);
    assert!(top_left.bounds.x >= 8.);
    assert!(top_left.bounds.y >= 24.);

    // Near bottom-right (issue 109!): flips Above and shifts left inside 8dp inset.
    let bottom_right = place_menu_at_point(
        (790., 590.),
        viewport,
        (240., 200.),
        LayoutDirection::LeftToRight,
    )
    .expect("valid placement");
    assert_eq!(bottom_right.placement, MenuPlacement::Above);
    assert!(bottom_right.bounds.x >= 8.);
    assert!(bottom_right.bounds.x + bottom_right.bounds.width <= 800. - 8. + 0.01);
    assert!(bottom_right.bounds.y >= 8.);
    assert!(bottom_right.bounds.y + bottom_right.bounds.height <= 590.);

    // Right on exact viewport corner (800, 600): clamped anchor still succeeds and stays inside inset.
    let exact_corner = place_menu_at_point(
        (800., 600.),
        viewport,
        (240., 200.),
        LayoutDirection::LeftToRight,
    )
    .expect("exact corner placement");
    assert_eq!(exact_corner.placement, MenuPlacement::Above);
    assert!(exact_corner.bounds.x + exact_corner.bounds.width <= 792.01);
    assert!(exact_corner.bounds.y + exact_corner.bounds.height <= 592.01);

    // Tall menu exceeding viewport height is constrained inside [8, 592] for internal scroll.
    let tall = place_menu_at_point(
        (40., 40.),
        viewport,
        (240., 900.),
        LayoutDirection::LeftToRight,
    )
    .expect("tall menu placement");
    assert!(tall.bounds.height <= 600. - 16. + 0.01);
    assert!(tall.bounds.y >= 8.);
}

#[test]
fn menu_typeahead_500ms_prefix_cycling_disabled_skip_and_home_end() {
    assert_eq!(TYPEAHEAD_TIMEOUT_MS, 500);
    let items = [
        MenuTypeaheadItem {
            id: "copy",
            label: "Copy",
            disabled: false,
        },
        MenuTypeaheadItem {
            id: "save",
            label: "Save",
            disabled: false,
        },
        MenuTypeaheadItem {
            id: "save-disabled",
            label: "Save Disabled",
            disabled: true,
        },
        MenuTypeaheadItem {
            id: "save-as",
            label: "Save As",
            disabled: false,
        },
        MenuTypeaheadItem {
            id: "settings",
            label: "Settings",
            disabled: false,
        },
    ];
    let mut ta = MenuTypeahead::new();

    // Typing "s" from "copy" jumps to "save".
    assert_eq!(ta.push_char('s', 100, &items, Some("copy")), Some("save"));
    // Typing "a" within 500ms keeps "save" ("sa").
    assert_eq!(ta.push_char('a', 250, &items, Some("save")), Some("save"));
    // Multi-word space while active: "sa" -> "save a" matches "save-as" (skipping disabled).
    assert_eq!(ta.push_char('v', 300, &items, Some("save")), Some("save"));
    assert_eq!(ta.push_char('e', 350, &items, Some("save")), Some("save"));
    let space = KeyPress::new(Key::Space, Modifiers::default());
    assert_eq!(
        ta.handle_key(&space, 400, &items, Some("save")),
        Some("save-as")
    );
    assert_eq!(
        ta.push_char('a', 450, &items, Some("save-as")),
        Some("save-as")
    );

    // After > 500ms inactivity, Space with inactive buffer returns None (activates item).
    assert!(!ta.is_active(1000));
    assert_eq!(ta.handle_key(&space, 1000, &items, Some("save-as")), None);

    // After timeout, pressing 's' starts fresh and cycles after "save-as" -> "settings".
    assert_eq!(
        ta.push_char('s', 1050, &items, Some("save-as")),
        Some("settings")
    );
    // Repeated 's' within 500ms cycles forward cyclically -> wraps to "save".
    assert_eq!(
        ta.push_char('s', 1200, &items, Some("settings")),
        Some("save")
    );

    // Ctrl+S is ignored by typeahead.
    let ctrl_s = KeyPress::new(
        Key::Character("s".into()),
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
    );
    assert_eq!(ta.handle_key(&ctrl_s, 1300, &items, Some("save")), None);

    // Home / End jump to first and last enabled items.
    let home = KeyPress::new(Key::Home, Modifiers::default());
    let end = KeyPress::new(Key::End, Modifiers::default());
    assert_eq!(
        ta.handle_key(&home, 1400, &items, Some("save")),
        Some("copy")
    );
    assert_eq!(
        ta.handle_key(&end, 1450, &items, Some("copy")),
        Some("settings")
    );
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ContextMsg {
    Open,
    Pick(&'static str),
    TypeaheadFocus(String),
    Dismiss,
}

struct ContextMenuApp {
    open: bool,
    picked: Vec<&'static str>,
    typeahead_hits: Vec<String>,
}

impl Application for ContextMenuApp {
    type Message = ContextMsg;

    fn update(&mut self, msg: ContextMsg) {
        match msg {
            ContextMsg::Open => self.open = true,
            ContextMsg::Pick(id) => {
                self.picked.push(id);
                self.open = false;
            }
            ContextMsg::TypeaheadFocus(id) => self.typeahead_hits.push(id),
            ContextMsg::Dismiss => self.open = false,
        }
    }

    fn view(&self) -> View<ContextMsg> {
        let t = Theme::dark().with_density(Density::Compact);
        let trigger = t.button("ctx-trigger", "Open", ContextMsg::Open);
        let mut children = vec![trigger];
        if self.open {
            let options = MenuAtOptions::new("ctx-menu", "Workspace actions", (790., 590.))
                .with_viewport(800., 600.)
                .with_restore_focus_to("ctx-trigger");
            children.push(t.command_menu_at_with_typeahead(
                options,
                [
                    CommandMenuEntry::Item(CommandMenuItem {
                        id: "ctx-copy",
                        label: "Copy",
                        leading_icon: None,
                        trailing_icon: None,
                        disabled: false,
                        on_press: ContextMsg::Pick("ctx-copy"),
                    }),
                    CommandMenuEntry::Item(CommandMenuItem {
                        id: "ctx-rename",
                        label: "Rename",
                        leading_icon: None,
                        trailing_icon: None,
                        disabled: false,
                        on_press: ContextMsg::Pick("ctx-rename"),
                    }),
                    CommandMenuEntry::Item(CommandMenuItem {
                        id: "ctx-delete",
                        label: "Delete",
                        leading_icon: None,
                        trailing_icon: None,
                        disabled: false,
                        on_press: ContextMsg::Pick("ctx-delete"),
                    }),
                ],
                |id| ContextMsg::TypeaheadFocus(id.to_owned()),
                ContextMsg::Dismiss,
            ));
        }
        t.page(children)
    }
}

#[test]
fn command_menu_at_flips_near_edge_supports_typeahead_and_restores_focus_on_escape() {
    let mut rt = Runtime::new(ContextMenuApp {
        open: false,
        picked: Vec::new(),
        typeahead_hits: Vec::new(),
    })
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    rt.activate("ctx-trigger").unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();

    assert!(rt.app().open);
    assert_eq!(rt.focused(), Some("ctx-copy"));

    // Menu bounds flipped inside 800x600 safe inset (8dp).
    let menu_rect = bounds_of(&rt, "ctx-menu");
    assert!(menu_rect.x >= 8.);
    assert!(menu_rect.x + menu_rect.width <= 792.01);
    assert!(menu_rect.y >= 8.);
    assert!(menu_rect.y + menu_rect.height <= 592.01);

    // Compact (-2) menu item height is 40dp.
    assert_eq!(bounds_of(&rt, "ctx-copy").height, 40.);

    // Typing 'r' jumps focus via live MenuTypeahead to "ctx-rename".
    rt.key(&KeyPress::new(
        Key::Character("r".into()),
        Modifiers::default(),
    ))
    .unwrap();
    assert_eq!(rt.focused(), Some("ctx-rename"));

    // Pressing End jumps to last enabled item ("ctx-delete"), Home returns to "ctx-copy".
    rt.key(&KeyPress::new(Key::End, Modifiers::default()))
        .unwrap();
    assert_eq!(rt.focused(), Some("ctx-delete"));
    rt.key(&KeyPress::new(Key::Home, Modifiers::default()))
        .unwrap();
    assert_eq!(rt.focused(), Some("ctx-copy"));

    // Escape closes menu and restores focus to ctx-trigger.
    rt.dispatch(Event::Cancel).unwrap();
    assert!(!rt.app().open);
    assert_eq!(rt.focused(), Some("ctx-trigger"));
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BannerMsg {
    Action(&'static str),
    Dismiss,
}

struct BannerApp {
    severity: BannerSeverity,
    density: Density,
    actions: Vec<&'static str>,
    dismissed: bool,
}

impl Application for BannerApp {
    type Message = BannerMsg;

    fn update(&mut self, msg: BannerMsg) {
        match msg {
            BannerMsg::Action(a) => self.actions.push(a),
            BannerMsg::Dismiss => self.dismissed = true,
        }
    }

    fn view(&self) -> View<BannerMsg> {
        let t = Theme::light().with_density(self.density);
        let opts = BannerOptions::new("notice", "Auto-Ask waiting for confirmation")
            .with_title("Permission required")
            .with_severity(self.severity)
            .with_dismiss_label("Dismiss banner");
        View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(600.))))
            .children([t.banner(
                opts,
                [
                    BannerAction::new("notice-allow", "Allow", BannerMsg::Action("allow")),
                    BannerAction::new("notice-deny", "Deny", BannerMsg::Action("deny"))
                        .with_disabled(true),
                ],
                Some(BannerMsg::Dismiss),
            )])
    }
}

#[test]
fn banner_renders_severities_density_actions_and_dismiss() {
    for severity in [
        BannerSeverity::Info,
        BannerSeverity::Success,
        BannerSeverity::Warning,
        BannerSeverity::Error,
    ] {
        let mut rt = Runtime::new(BannerApp {
            severity,
            density: Density::Compact,
            actions: Vec::new(),
            dismissed: false,
        })
        .unwrap();
        rt.render(600., 200., &mut Metrics).unwrap();
        assert!(rt.dom().by_id("notice").is_some());
        assert!(rt.dom().by_id("notice-icon").is_some());
        assert!(rt.dom().by_id("notice-title").is_some());
        let msg_node = rt
            .dom()
            .get(rt.dom().by_id("notice-message").unwrap())
            .unwrap();
        assert_eq!(msg_node.role(), Role::Status);

        rt.activate("notice-allow").unwrap();
        assert_eq!(rt.app().actions, vec!["allow"]);
        rt.activate("notice-dismiss").unwrap();
        assert!(rt.app().dismissed);
    }

    // Verify Dense (-3) min height is smaller than Standard (0) for single-line banner.
    struct SingleLineBanner(Density);
    impl Application for SingleLineBanner {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            let t = Theme::light().with_density(self.0);
            View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(500.))))
                .children([t.banner(BannerOptions::new("b", "Short notice"), [], None)])
        }
    }
    let mut std_rt = Runtime::new(SingleLineBanner(Density::Standard)).unwrap();
    std_rt.render(500., 200., &mut Metrics).unwrap();
    let mut dense_rt = Runtime::new(SingleLineBanner(Density::Dense)).unwrap();
    dense_rt.render(500., 200., &mut Metrics).unwrap();
    assert_eq!(bounds_of(&std_rt, "b").height, 52.);
    // Contract #34 curve (`banner::DENSITY_HEIGHT`): 52 / 48 / 44 / 36.
    assert_eq!(bounds_of(&dense_rt, "b").height, 36.);
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TableMsg {
    Sort,
    ToggleAll,
    ToggleRow(usize),
}

struct TableApp {
    density: Density,
    sort: DataTableSort,
    selected: [bool; 3],
}

impl Application for TableApp {
    type Message = TableMsg;

    fn update(&mut self, msg: TableMsg) {
        match msg {
            TableMsg::Sort => {
                self.sort = match self.sort {
                    DataTableSort::None | DataTableSort::Descending => DataTableSort::Ascending,
                    DataTableSort::Ascending => DataTableSort::Descending,
                };
            }
            TableMsg::ToggleAll => {
                let all = self.selected[0] && self.selected[1];
                self.selected[0] = !all;
                self.selected[1] = !all;
            }
            TableMsg::ToggleRow(i) => self.selected[i] = !self.selected[i],
        }
    }

    fn view(&self) -> View<TableMsg> {
        let t = Theme::light().with_density(self.density);
        let opts = DataTableOptions::new("tbl", "Metrics")
            .with_selectable(true)
            .with_on_select_all(TableMsg::ToggleAll);
        let cols = [
            DataTableColumn::new("col-name", "Name")
                .with_sort(self.sort)
                .with_on_sort(TableMsg::Sort),
            DataTableColumn::new("col-count", "Count")
                .with_align(DataTableAlign::End)
                .with_width(100.),
        ];
        let rows = [
            DataTableRow::new("r0", ["Alpha", "42"])
                .with_selected(self.selected[0])
                .with_on_select(TableMsg::ToggleRow(0)),
            DataTableRow::new("r1", ["Beta", "108"])
                .with_selected(self.selected[1])
                .with_on_select(TableMsg::ToggleRow(1)),
            DataTableRow::new("r2", ["Disabled", "0"])
                .with_disabled(true)
                .with_selected(self.selected[2])
                .with_on_select(TableMsg::ToggleRow(2)),
        ];
        View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(500.))))
            .children([t.data_table(opts, cols, rows)])
    }
}

#[test]
fn data_table_sort_mixed_select_all_and_density_heights() {
    let mut rt = Runtime::new(TableApp {
        density: Density::Compact,
        sort: DataTableSort::Ascending,
        selected: [true, false, false],
    })
    .unwrap();
    rt.render(500., 400., &mut Metrics).unwrap();

    let table_node = rt.dom().get(rt.dom().by_id("tbl").unwrap()).unwrap();
    assert_eq!(table_node.role(), Role::Table);

    // Contract #38 curves at Compact (-2): header 56/52/44/36 -> 44dp,
    // row 52/48/40/36 -> 40dp (the same values as the HTML tokens.css).
    assert_eq!(bounds_of(&rt, "tbl-header").height, 44.);
    assert_eq!(bounds_of(&rt, "r0").height, 40.);

    // One of two enabled rows selected => select-all checkbox is Mixed (indeterminate).
    let select_all = rt
        .dom()
        .get(rt.dom().by_id("tbl-select-all").unwrap())
        .unwrap();
    assert_eq!(select_all.role(), Role::Checkbox);
    assert!(select_all.is_mixed());
    assert_eq!(select_all.is_checked(), Some(true));

    // Activating select-all selects all enabled rows -> Checked (not Mixed).
    rt.activate("tbl-select-all").unwrap();
    let select_all = rt
        .dom()
        .get(rt.dom().by_id("tbl-select-all").unwrap())
        .unwrap();
    assert!(!select_all.is_mixed());
    assert_eq!(select_all.is_checked(), Some(true));

    // Activating sort column toggles Ascending -> Descending.
    rt.activate("col-name").unwrap();
    assert_eq!(rt.app().sort, DataTableSort::Descending);
    let col_header = rt
        .dom()
        .get(rt.dom().by_id("col-name-header-cell").unwrap())
        .unwrap();
    assert_eq!(col_header.role(), Role::ColumnHeader);
    assert!(col_header.name().contains("sorted descending"));
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SelectMsg {
    Toggle,
    Pick(String),
    Focus(String),
    Dismiss,
}

struct SelectApp {
    open: bool,
    selected: Option<String>,
    appearance: SelectAppearance,
    density: Density,
    anchor: MenuAnchor,
    focused_via_typeahead: Vec<String>,
}

impl Application for SelectApp {
    type Message = SelectMsg;

    fn update(&mut self, msg: SelectMsg) {
        match msg {
            SelectMsg::Toggle => self.open = !self.open,
            SelectMsg::Pick(id) => {
                self.selected = Some(id);
                self.open = false;
            }
            SelectMsg::Focus(id) => self.focused_via_typeahead.push(id),
            SelectMsg::Dismiss => self.open = false,
        }
    }

    fn view(&self) -> View<SelectMsg> {
        let t = Theme::light().with_density(self.density);
        let opts = SelectOptions::new("sel", "Region")
            .with_placeholder("Choose region")
            .with_selected(self.selected.as_deref())
            .with_open(self.open)
            .with_appearance(self.appearance);
        let measurement = SelectMeasurement::new().with_anchor(self.anchor);
        let items = [
            SelectOption::new("ap", "Asia Pacific"),
            SelectOption::new("eu", "Europe"),
            SelectOption::new("na", "North America"),
        ];
        View::new(Node::new(Role::Window, "").styled(Style::column().padding(16.))).children([t
            .select_with_typeahead(
                opts,
                items,
                SelectMsg::Toggle,
                |id| SelectMsg::Pick(id.to_owned()),
                |id| SelectMsg::Focus(id.to_owned()),
                SelectMsg::Dismiss,
                &measurement,
            )])
    }
}

#[test]
fn select_opens_flips_near_bottom_supports_typeahead_checkmark_and_escape_restore() {
    // Anchor near bottom of 600px viewport so popup must flip Above!
    let anchor = MenuAnchor::from_rect(
        Rect::new(20., 530., 280., 48.),
        Rect::new(0., 0., 800., 600.),
    )
    .unwrap();
    let mut rt = Runtime::new(SelectApp {
        open: false,
        selected: Some("eu".into()),
        appearance: SelectAppearance::Outlined,
        density: Density::Compact,
        anchor,
        focused_via_typeahead: Vec::new(),
    })
    .unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();

    // Compact (-2) face height: 56 - 8 = 48dp.
    assert_eq!(bounds_of(&rt, "sel-trigger").height, 48.);

    // Open popup by activating trigger.
    rt.activate("sel-trigger").unwrap();
    rt.render(800., 600., &mut Metrics).unwrap();
    assert!(rt.app().open);
    // Initial focus goes directly to the active selected option ("sel-option-eu") with checkmark.
    assert_eq!(rt.focused(), Some("sel-option-eu"));
    assert!(rt.dom().by_id("sel-option-eu-check").is_some());
    assert!(rt.dom().by_id("sel-option-ap-check").is_none());

    // Popup flipped Above the trigger (y + height <= trigger.y).
    let popup_rect = bounds_of(&rt, "sel-menu");
    assert!(popup_rect.y + popup_rect.height <= 530.);
    assert!(popup_rect.y >= 8.);

    // Typeahead 'n' jumps focus to "North America" ("sel-option-na").
    rt.key(&KeyPress::new(
        Key::Character("n".into()),
        Modifiers::default(),
    ))
    .unwrap();
    assert_eq!(rt.focused(), Some("sel-option-na"));

    // Escape closes popup and restores focus to trigger.
    rt.dispatch(Event::Cancel).unwrap();
    assert!(!rt.app().open);
    assert_eq!(rt.focused(), Some("sel-trigger"));

    // ArrowDown on focused trigger re-opens popup, and activating "sel-option-na" selects it.
    rt.key(&KeyPress::new(Key::ArrowDown, Modifiers::default()))
        .unwrap();
    assert!(rt.app().open);
    rt.activate("sel-option-na").unwrap();
    assert!(!rt.app().open);
    assert_eq!(rt.app().selected.as_deref(), Some("na"));
}

#[test]
fn material_coverage_json_lists_40_families_with_three_tracks() {
    // The per-track status rules are checked by `cargo xtask coverage`.
    let raw = include_str!("../../../docs/material-coverage.json");
    for track in ["canvas_native", "canvas_web", "html"] {
        let count = raw.matches(&format!("\"{track}\": {{")).count();
        assert_eq!(count, 40, "expected 40 `{track}` records");
    }
    assert!(raw.contains("\"id\": \"banner\""));
    assert!(raw.contains("\"id\": \"table\""));
    assert!(raw.contains("\"id\": \"select\""));
}
