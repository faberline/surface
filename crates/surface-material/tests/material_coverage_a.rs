use surface::{Color, Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, DisplayContrast, Event, Runtime, SystemColorPair,
    SystemContrastColors, View,
};
use surface_material::{
    full_screen_dialog_layout, shape::LayoutDirection, AdaptiveNavigationScaffoldOptions,
    AppBarSearchContent, AppBarSearchMotion, AppBarSearchOptions, AppBarSearchTransition,
    BadgeContent, BadgedFlexibleNavigationBarItem, ChipContent, ChipGridLayout, ChipOptions,
    ChipRemove, ChipReorderBinding, ChipReorderField, ChipReorderInput, ChipReorderRequest,
    ChipReorderState, ChipStyle, ChoiceState, FullScreenDialogAnchor, FullScreenDialogMotion,
    FullScreenDialogOptions, FullScreenDialogTransition, NavigationBarDestination,
    NavigationBarMotion, NavigationRailItem, Theme, VectorIcon,
};

struct FixedMetrics;

impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, font_size: f32, max_width: Option<f32>) -> (f32, f32) {
        let w = text.chars().count() as f32 * font_size * 0.55;
        let capped = max_width.map_or(w, |limit| w.min(limit));
        let lines = max_width
            .filter(|&limit| limit > 0. && w > limit)
            .map_or(1., |limit| (w / limit).ceil());
        (capped, lines * font_size * 1.2)
    }
}

fn forced_contrast() -> DisplayContrast {
    DisplayContrast::Forced(SystemContrastColors::new(
        SystemColorPair {
            background: Color::rgb(0, 0, 0),
            foreground: Color::rgb(255, 255, 255),
        },
        SystemColorPair {
            background: Color::rgb(10, 10, 10),
            foreground: Color::rgb(255, 255, 0),
        },
        SystemColorPair {
            background: Color::rgb(0, 0, 200),
            foreground: Color::rgb(255, 255, 255),
        },
    ))
}

fn rect_of<A: Application>(rt: &Runtime<A>, id: &str) -> Rect {
    let node_id = rt.dom().by_id(id).unwrap_or_else(|| panic!("missing {id}"));
    rt.computed().unwrap().nodes[node_id.index()].bounds
}

// ============================================================================
// 1. chip_reorder.rs
// ============================================================================

#[derive(Clone)]
enum ReorderMsg {
    Input(ChipReorderInput),
    Tap(String),
    Remove,
}

struct ReorderApp {
    theme: Theme,
    contrast: DisplayContrast,
    expressive: bool,
    revision: u64,
    field_a: Vec<String>,
    field_b: Vec<String>,
    state: ChipReorderState,
    taps: Vec<String>,
    moves: Vec<ChipReorderRequest>,
}

impl ReorderApp {
    fn fields_spec<'a>(a: &'a [&'a str], b: &'a [&'a str]) -> [ChipReorderField<'a>; 2] {
        [
            ChipReorderField {
                id: "field-a",
                direction: LayoutDirection::LeftToRight,
                members: a,
            },
            ChipReorderField {
                id: "field-b",
                direction: LayoutDirection::LeftToRight,
                members: b,
            },
        ]
    }
}

impl Application for ReorderApp {
    type Message = ReorderMsg;

    fn update(&mut self, msg: ReorderMsg) {
        match msg {
            ReorderMsg::Tap(id) => self.taps.push(id),
            ReorderMsg::Remove => {}
            ReorderMsg::Input(input) => {
                let a: Vec<&str> = self.field_a.iter().map(String::as_str).collect();
                let b: Vec<&str> = self.field_b.iter().map(String::as_str).collect();
                let fields = Self::fields_spec(&a, &b);
                if let Some(req) = self.state.update(input, self.revision, &fields) {
                    self.moves.push(req.clone());
                    let src = if req.from == "field-a" {
                        &mut self.field_a
                    } else {
                        &mut self.field_b
                    };
                    src.retain(|x| x != &req.item);
                    let dst = if req.to == "field-a" {
                        &mut self.field_a
                    } else {
                        &mut self.field_b
                    };
                    if let Some(before) = &req.before {
                        let pos = dst.iter().position(|x| x == before).unwrap_or(dst.len());
                        dst.insert(pos, req.item);
                    } else {
                        dst.push(req.item);
                    }
                    self.revision += 1;
                }
            }
        }
    }

    fn view(&self) -> View<ReorderMsg> {
        let a: Vec<&str> = self.field_a.iter().map(String::as_str).collect();
        let b: Vec<&str> = self.field_b.iter().map(String::as_str).collect();
        let fields = Self::fields_spec(&a, &b);

        let build_field = |field_id: &str, items: &[String]| {
            let binding = ChipReorderBinding {
                field_id,
                revision: self.revision,
                fields: &fields,
            };
            let mut children: Vec<View<ReorderMsg>> = items
                .iter()
                .map(|id| {
                    let opts = ChipOptions {
                        id,
                        label: id,
                        accessible_name: None,
                        disabled: false,
                        direction: LayoutDirection::LeftToRight,
                        text_scale: 1.,
                        max_width: 160.,
                    };
                    let content = ChipContent::Input {
                        selected: false,
                        leading: None,
                        body: Some(ReorderMsg::Tap(id.clone())),
                        remove: ChipRemove {
                            accessible_name: "Remove",
                            message: ReorderMsg::Remove,
                        },
                    };
                    if self.expressive {
                        self.theme
                            .expressive_reorderable_input_chip_with_display_contrast(
                                opts,
                                content,
                                &self.state,
                                binding,
                                self.contrast,
                                ReorderMsg::Input,
                            )
                            .unwrap()
                    } else if matches!(self.contrast, DisplayContrast::Normal) {
                        self.theme
                            .reorderable_input_chip(
                                opts,
                                content,
                                &self.state,
                                binding,
                                ReorderMsg::Input,
                            )
                            .unwrap()
                    } else {
                        self.theme
                            .reorderable_input_chip_with_display_contrast(
                                opts,
                                content,
                                &self.state,
                                binding,
                                self.contrast,
                                ReorderMsg::Input,
                            )
                            .unwrap()
                    }
                })
                .collect();
            if let Some(overlay) = self.theme.chip_reorder_overlay(&self.state, field_id) {
                children.push(overlay);
            }
            View::new(
                Node::new(Role::Group, field_id).id(field_id).styled(
                    Style::row()
                        .width(Length::Px(360.))
                        .height(Length::Px(56.))
                        .gap(8.),
                ),
            )
            .children(children)
        };

        View::new(
            Node::new(Role::Window, "Reorder").styled(
                Style::column()
                    .width(Length::Px(400.))
                    .height(Length::Px(200.))
                    .gap(12.),
            ),
        )
        .children([
            build_field("field-a", &self.field_a),
            build_field("field-b", &self.field_b),
        ])
    }
}

#[test]
fn chip_reorder_drag_move_tap_overlay_forced_expressive_and_rejections() {
    let mut rt = Runtime::new(ReorderApp {
        theme: Theme::light(),
        contrast: DisplayContrast::Normal,
        expressive: false,
        revision: 1,
        field_a: vec!["c1".into(), "c2".into()],
        field_b: vec![],
        state: ChipReorderState::new(),
        taps: vec![],
        moves: vec![],
    })
    .unwrap();
    rt.render(400., 200., &mut FixedMetrics).unwrap();

    // Tap on chip body fires Tap message.
    let c1 = rect_of(&rt, "c1-chip");
    rt.dispatch(Event::PointerDown {
        x: c1.x + 12.,
        y: c1.y + c1.height / 2.,
    })
    .unwrap();
    rt.dispatch(Event::PointerUp {
        x: c1.x + 12.,
        y: c1.y + c1.height / 2.,
    })
    .unwrap();
    assert_eq!(rt.app().taps, ["c1"]);
    rt.render(400., 200., &mut FixedMetrics).unwrap();

    // Drag c1 from field-a into empty field-b -> preview overlay appears, drop moves c1.
    let fb = rect_of(&rt, "field-b");
    rt.dispatch(Event::PointerDown {
        x: c1.x + 12.,
        y: c1.y + c1.height / 2.,
    })
    .unwrap();
    rt.dispatch(Event::PointerMove {
        x: fb.x + 20.,
        y: fb.y + 20.,
    })
    .unwrap();
    assert!(rt.app().state.is_dragging());
    rt.render(400., 200., &mut FixedMetrics).unwrap();
    assert!(rt.dom().by_id("field-b-reorder-marker").is_some());

    rt.dispatch(Event::PointerUp {
        x: fb.x + 20.,
        y: fb.y + 20.,
    })
    .unwrap();
    assert!(!rt.app().state.is_dragging());
    assert_eq!(rt.app().field_a, ["c2"]);
    assert_eq!(rt.app().field_b, ["c1"]);

    // request_move validations + expressive + forced colors.
    let mut state = ChipReorderState::new();
    let fields = [
        ChipReorderField {
            id: "a",
            direction: LayoutDirection::LeftToRight,
            members: &["x", "y"],
        },
        ChipReorderField {
            id: "b",
            direction: LayoutDirection::RightToLeft,
            members: &["z"],
        },
    ];
    assert!(state.request_move(&fields, "x", "a", Some("y")).is_none()); // already before y
    assert!(state.request_move(&fields, "x", "a", Some("x")).is_none()); // self
    assert!(state
        .request_move(&fields, "x", "b", Some("missing"))
        .is_none());
    let req = state.request_move(&fields, "x", "b", Some("z")).unwrap();
    assert_eq!(req.to, "b");
    assert_eq!(req.before.as_deref(), Some("z"));

    // Invalid bindings return None.
    let theme = Theme::dark();
    let bad_fields = [ChipReorderField {
        id: "",
        direction: LayoutDirection::LeftToRight,
        members: &["x"],
    }];
    assert!(theme
        .reorderable_input_chip(
            ChipOptions {
                id: "x",
                label: "X",
                accessible_name: None,
                disabled: true,
                direction: LayoutDirection::LeftToRight,
                text_scale: 1.,
                max_width: 160.,
            },
            ChipContent::Input {
                selected: false,
                leading: None,
                body: Some(()),
                remove: ChipRemove {
                    accessible_name: "Remove",
                    message: (),
                },
            },
            &state,
            ChipReorderBinding {
                field_id: "",
                revision: 0,
                fields: &bad_fields,
            },
            |_| (),
        )
        .is_none());

    // Forced contrast & expressive render cleanly.
    let mut rt2 = Runtime::new(ReorderApp {
        theme: Theme::dark(),
        contrast: forced_contrast(),
        expressive: true,
        revision: 1,
        field_a: vec!["c1".into()],
        field_b: vec!["c2".into()],
        state: ChipReorderState::new(),
        taps: vec![],
        moves: vec![],
    })
    .unwrap();
    rt2.render(400., 200., &mut FixedMetrics).unwrap();
    assert!(rt2.dom().by_id("c1-chip").is_some());
}

// ============================================================================
// 2. app_bar_search.rs
// ============================================================================

#[derive(Clone)]
enum SearchMsg {
    Query(String),
    Clear,
    Close,
    Open,
}

struct SearchApp {
    theme: Theme,
    open: bool,
    with_motion: bool,
    rtl: bool,
    query: String,
    anchor: Option<Rect>,
    motion: AppBarSearchMotion,
    closed_count: usize,
}

impl Application for SearchApp {
    type Message = SearchMsg;

    fn update(&mut self, msg: SearchMsg) {
        match msg {
            SearchMsg::Query(q) => self.query = q,
            SearchMsg::Clear => self.query.clear(),
            SearchMsg::Close => {
                self.open = false;
                self.closed_count += 1;
            }
            SearchMsg::Open => self.open = true,
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        if let Some(a) = AppBarSearchMotion::measured_anchor(&frame, "trigger") {
            self.anchor = Some(a);
        }
        self.motion.advance(
            &frame,
            self.open,
            self.anchor,
            Rect::new(0., 0., 360., 600.),
        )
    }

    fn view(&self) -> View<SearchMsg> {
        let trigger = View::new(
            Node::new(Role::Button, "Search").id("trigger").styled(
                Style::column()
                    .width(Length::Px(320.))
                    .height(Length::Px(56.)),
            ),
        )
        .on_press(SearchMsg::Open);
        let opts = AppBarSearchOptions {
            id: "s",
            title: "Search",
            input_label: "Query",
            close_label: "Close",
            clear_label: "Clear",
            query: &self.query,
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
        };
        let content = AppBarSearchContent {
            results: View::new(Node::new(Role::Group, "Results")),
            on_close: SearchMsg::Close,
            on_clear: SearchMsg::Clear,
        };
        let modal = if self.with_motion {
            self.theme.app_bar_search_view_with_motion(
                opts,
                content,
                SearchMsg::Query,
                AppBarSearchTransition {
                    open: self.open,
                    anchor: self.anchor,
                    viewport: Rect::new(0., 0., 360., 600.),
                    motion: &self.motion,
                    restore_focus_to: Some("trigger"),
                },
            )
        } else if self.open {
            Some(
                self.theme
                    .app_bar_search_view(opts, content, SearchMsg::Query),
            )
        } else {
            None
        };
        View::new(Node::new(Role::Window, "App")).children(std::iter::once(trigger).chain(modal))
    }
}

#[test]
fn app_bar_search_view_static_and_motion_ltr_and_rtl() {
    // Static modal LTR & RTL with non-empty query showing clear button.
    for rtl in [false, true] {
        let mut rt = Runtime::new(SearchApp {
            theme: Theme::light(),
            open: true,
            with_motion: false,
            rtl,
            query: "hello".into(),
            anchor: None,
            motion: AppBarSearchMotion::new(true),
            closed_count: 0,
        })
        .unwrap();
        rt.render(360., 600., &mut FixedMetrics).unwrap();
        assert!(rt.dom().by_id("s-view").is_some());
        assert!(rt.dom().by_id("s-clear").is_some());
        assert!(rt.activate("s-clear").unwrap());
        assert_eq!(rt.app().query, "");
        assert!(rt.activate("s-close").unwrap());
        assert!(!rt.app().open);
    }

    // Motion open -> mid-flight -> close retiring modal -> settled closed.
    let mut rt = Runtime::new(SearchApp {
        theme: Theme::dark(),
        open: false,
        with_motion: true,
        rtl: false,
        query: String::new(),
        anchor: None,
        motion: AppBarSearchMotion::new(false),
        closed_count: 0,
    })
    .unwrap();
    rt.set_time(0.);
    rt.render(360., 600., &mut FixedMetrics).unwrap();
    assert!(rt.dom().by_id("s-view").is_none());

    rt.apply(SearchMsg::Open).unwrap();
    rt.set_time(50.);
    rt.render(360., 600., &mut FixedMetrics).unwrap();
    assert!(rt.dom().by_id("s-view").is_some());
    rt.set_time(120.);
    rt.render(360., 600., &mut FixedMetrics).unwrap();

    rt.apply(SearchMsg::Close).unwrap();
    rt.set_time(130.);
    rt.render(360., 600., &mut FixedMetrics).unwrap();
    assert!(rt.dom().by_id("s-view").is_some()); // retiring modal still paints
}

// ============================================================================
// 3. adaptive_navigation_scaffold.rs & 4. chip_group.rs
// ============================================================================

#[test]
fn adaptive_navigation_scaffold_all_breakpoints_variants_and_rejections() {
    let theme = Theme::light();
    let motion = NavigationBarMotion::new(Some("d1"));
    let page = || View::new(Node::new(Role::Group, "Page").id("page"));
    let icon = VectorIcon::from_svg_path("M4 4h16v16H4z").unwrap();
    let sel_icon = VectorIcon::from_svg_path("M2 2h20v20H2z").unwrap();
    let rail_items = || {
        ["d1", "d2", "d3"]
            .into_iter()
            .enumerate()
            .map(|(i, id)| NavigationRailItem {
                id,
                label: id,
                accessible_name: id,
                icon: &icon,
                state: ChoiceState {
                    selected: i == 0,
                    disabled: false,
                },
                message: i,
            })
    };
    let badged_items = || {
        rail_items().map(|item| BadgedFlexibleNavigationBarItem {
            item,
            badge: BadgeContent::localized_label("2"),
        })
    };
    let dest_items = || {
        rail_items().map(|item| NavigationBarDestination {
            item,
            selected_icon: Some(&sel_icon),
            badge: Some(BadgeContent::Dot),
        })
    };

    for width in [400., 700., 1000.] {
        for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
            let opts = AdaptiveNavigationScaffoldOptions {
                id: "sc",
                navigation_id: "nav",
                name: "Navigation",
                available_width: width,
                available_height: 600.,
                direction,
            };
            assert!(theme
                .adaptive_navigation_scaffold(opts, page(), rail_items())
                .is_some());
            assert!(theme
                .adaptive_navigation_scaffold_with_badges(opts, page(), badged_items())
                .is_some());
            assert!(theme
                .adaptive_navigation_scaffold_with_bar_contrast(opts, page(), dest_items(), None)
                .is_some());
            assert!(theme
                .adaptive_navigation_scaffold_with_bar_motion(
                    opts,
                    page(),
                    dest_items(),
                    None,
                    &motion,
                )
                .is_some());
        }
    }

    // Invalid height and invalid item count return None across all variants.
    let short = AdaptiveNavigationScaffoldOptions {
        id: "sc",
        navigation_id: "nav",
        name: "Nav",
        available_width: 400.,
        available_height: 40.,
        direction: LayoutDirection::LeftToRight,
    };
    assert!(theme
        .adaptive_navigation_scaffold(short, page(), rail_items())
        .is_none());
    assert!(theme
        .adaptive_navigation_scaffold_with_badges(short, page(), badged_items())
        .is_none());
    assert!(theme
        .adaptive_navigation_scaffold_with_bar_contrast(short, page(), dest_items(), None)
        .is_none());
    let ok = AdaptiveNavigationScaffoldOptions {
        available_height: 600.,
        ..short
    };
    assert!(theme
        .adaptive_navigation_scaffold(ok, page(), rail_items().take(2))
        .is_none());
    assert!(theme
        .adaptive_navigation_scaffold_with_badges(ok, page(), badged_items().take(2))
        .is_none());
    assert!(theme
        .adaptive_navigation_scaffold_with_bar_contrast(ok, page(), dest_items().take(2), None)
        .is_none());
}

struct ChipGridApp {
    theme: Theme,
    layout: ChipGridLayout,
    rtl: bool,
}

impl Application for ChipGridApp {
    type Message = ();

    fn update(&mut self, _: ()) {}

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.layout.advance(&frame, 200., 1., &["a", "b", "c"])
    }

    fn view(&self) -> View<()> {
        let members = ["a", "b", "c"];
        let rows = self.layout.rows(200., 1., &members);
        let grid_rows = rows.into_iter().map(|range| {
            members[range].iter().map(|&id| {
                self.theme
                    .chip_in_grid(
                        ChipOptions {
                            id,
                            label: "Chip",
                            accessible_name: None,
                            disabled: false,
                            direction: LayoutDirection::LeftToRight,
                            text_scale: 1.,
                            max_width: 200.,
                        },
                        ChipContent::Assist {
                            style: ChipStyle::Flat,
                            leading: None,
                            message: (),
                        },
                    )
                    .unwrap()
            })
        });
        self.theme.chip_grid(
            "cg",
            "Chips",
            if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            grid_rows,
        )
    }
}

#[test]
fn chip_grid_layout_packs_measured_chips_and_handles_edge_cases() {
    for rtl in [false, true] {
        let mut rt = Runtime::new(ChipGridApp {
            theme: Theme::light(),
            layout: ChipGridLayout::default(),
            rtl,
        })
        .unwrap();
        rt.set_time(0.);
        rt.render(220., 200., &mut FixedMetrics).unwrap();
        rt.set_time(16.);
        rt.render(220., 200., &mut FixedMetrics).unwrap();
        let rows = rt.app().layout.rows(200., 1., &["a", "b", "c"]);
        assert!(!rows.is_empty());
        assert!(rows.len() < 3, "chips should pack into fewer than 3 rows");
    }
}

// ============================================================================
// 5. full_screen_dialog.rs + full_screen_dialog/motion.rs
// ============================================================================

#[derive(Clone)]
enum FsMsg {
    Open,
    Close,
    Save,
}

struct FsApp {
    theme: Theme,
    open: bool,
    rtl: bool,
    contrast: DisplayContrast,
    anchor: Option<FullScreenDialogAnchor>,
    motion: FullScreenDialogMotion,
    saved: usize,
}

impl Application for FsApp {
    type Message = FsMsg;

    fn update(&mut self, msg: FsMsg) {
        match msg {
            FsMsg::Open => self.open = true,
            FsMsg::Close => self.open = false,
            FsMsg::Save => self.saved += 1,
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        if let Some(a) = FullScreenDialogAnchor::measured(
            &frame,
            "fab",
            16.,
            self.theme.colors.primary_container,
        ) {
            self.anchor = Some(a);
        }
        self.motion.advance(
            &frame,
            self.open,
            self.anchor,
            Rect::new(0., 0., 400., 600.),
        )
    }

    fn view(&self) -> View<FsMsg> {
        let fab = View::new(
            Node::new(Role::Button, "New").id("fab").styled(
                Style::column()
                    .width(Length::Px(56.))
                    .height(Length::Px(56.)),
            ),
        )
        .on_press(FsMsg::Open);
        let opts = FullScreenDialogOptions {
            id: "fs",
            title: "Create event",
            body_label: "Form",
            close_label: "Close",
            action_label: "Save",
            action_disabled: false,
            initial_focus: Some("fs-action"),
            restore_focus_to: Some("fab"),
            viewport: Rect::new(0., 0., 400., 600.),
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
        };
        let body = View::new(
            Node::new(Role::Group, "Body").styled(Style::column().height(Length::Px(120.))),
        );
        let transition = FullScreenDialogTransition {
            open: self.open,
            anchor: self.anchor,
            motion: &self.motion,
        };
        let modal = match self.contrast {
            DisplayContrast::Normal => self.theme.full_screen_dialog_with_motion(
                opts,
                body,
                FsMsg::Close,
                FsMsg::Save,
                transition,
            ),
            contrast => self
                .theme
                .full_screen_dialog_with_motion_and_display_contrast(
                    opts,
                    body,
                    FsMsg::Close,
                    FsMsg::Save,
                    transition,
                    contrast,
                ),
        };
        View::new(Node::new(Role::Window, "FS")).children(std::iter::once(fab).chain(modal))
    }
}

#[test]
fn full_screen_dialog_motion_extended_paint_forced_and_invalid_viewport() {
    let invalid_opts = FullScreenDialogOptions {
        id: "fs",
        title: "T",
        body_label: "B",
        close_label: "C",
        action_label: "A",
        action_disabled: true,
        initial_focus: None,
        restore_focus_to: None,
        viewport: Rect::new(0., 0., 40., 40.),
        direction: LayoutDirection::LeftToRight,
    };
    assert!(full_screen_dialog_layout(invalid_opts).is_none());
    let theme = Theme::light();
    assert!(theme
        .full_screen_dialog(invalid_opts, View::new(Node::new(Role::Group, "")), (), ())
        .is_none());

    for (rtl, contrast) in [(false, DisplayContrast::Normal), (true, forced_contrast())] {
        let mut rt = Runtime::new(FsApp {
            theme: Theme::light(),
            open: false,
            rtl,
            contrast,
            anchor: None,
            motion: FullScreenDialogMotion::default(),
            saved: 0,
        })
        .unwrap();
        rt.set_time(0.);
        rt.render_extended(400., 600., &mut FixedMetrics).unwrap();
        assert!(rt.dom().by_id("fs").is_none());

        rt.apply(FsMsg::Open).unwrap();
        rt.set_time(40.);
        rt.render_extended(400., 600., &mut FixedMetrics).unwrap();
        assert!(rt.dom().by_id("fs").is_some());

        rt.set_time(1000.);
        rt.render_extended(400., 600., &mut FixedMetrics).unwrap();
        assert!(rt.activate("fs-action").unwrap());
        assert_eq!(rt.app().saved, 1);

        rt.apply(FsMsg::Close).unwrap();
        rt.set_time(1030.);
        rt.render_extended(400., 600., &mut FixedMetrics).unwrap();
        assert!(rt.dom().by_id("fs").is_some());
    }
}

#[test]
fn dialog_reversal_reuses_the_clipped_shell_but_restores_input_immediately() {
    use surface::{ExtendedDisplayList, ExtendedPaintOp};
    fn transform(display: &ExtendedDisplayList) -> Option<surface::PaintTransform> {
        display.ops().iter().find_map(|op| match op {
            ExtendedPaintOp::BeginTransformGroup { transform } => Some(*transform),
            _ => None,
        })
    }
    for contrast in [DisplayContrast::Normal, forced_contrast()] {
        let mut rt = Runtime::new(FsApp {
            theme: Theme::light(),
            open: false,
            rtl: false,
            contrast,
            anchor: None,
            motion: FullScreenDialogMotion::default(),
            saved: 0,
        })
        .unwrap();
        let frame = |rt: &mut Runtime<FsApp>, now| {
            rt.set_time(now);
            rt.render_extended(400., 600., &mut FixedMetrics).unwrap()
        };
        // Settle the launcher geometry before requesting an open transition.
        frame(&mut rt, 0.);
        frame(&mut rt, 16.);
        let bounds = rect_of(&rt, "fab");
        let measured = AnimationFrame {
            dom: rt.dom(),
            layout: rt.computed(),
            now_ms: Some(16.),
            reduced_motion: false,
        };
        for radius in [-1., f32::NAN, f32::INFINITY] {
            assert!(FullScreenDialogAnchor::measured(
                &measured,
                "fab",
                radius,
                Color::rgb(0, 0, 0)
            )
            .is_none());
        }
        rt.activate("fab").unwrap();
        let start = frame(&mut rt, 32.);
        assert_eq!(transform(&start).unwrap().clip, bounds);
        assert_eq!(rt.focused(), Some("fs-action"));
        let mid = frame(&mut rt, 102.);
        let active = transform(&mid).unwrap();
        assert!(active.clip.width > bounds.width && active.clip.width < 400.);
        assert!(active.radius > 0. && active.radius < 16.);
        assert!(mid.ops().iter().any(|op| matches!(op,
            ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.points().len() > 4
                && (path.rect().width - active.clip.width).abs() < 0.01
                && (path.rect().height - active.clip.height).abs() < 0.01
        )));
        rt.apply(FsMsg::Close).unwrap();
        let outgoing = frame(&mut rt, 102.);
        assert_eq!(transform(&outgoing), Some(active));
        assert_eq!(rt.focused(), Some("fab"));
        assert!(rt.activate("fs-action").is_err());
        assert_eq!(rt.app().saved, 0);
        rt.set_reduced_motion(true);
        let done = frame(&mut rt, 118.);
        assert!(transform(&done).is_none());
        assert!(rt.dom().by_id("fs").is_none());
        assert!(rt.dom().by_id("fs-transform-layer").is_none());
    }
}
