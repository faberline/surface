use surface::{Align, Insets, Length, Node, Rect, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, DisplayContrast, FrameInput, FramePress, NestedSheetBounds,
    NestedSheetEvent, NestedTouchOrder, NestedTouchSession, VerticalScroll, View,
};
use surface_material::{
    shape::LayoutDirection, ButtonKind, ChoiceState, ExpressiveFabAppearance, ExpressiveFabContent,
    ExpressiveFabElevation, ExpressiveFabMotion, ExpressiveFabOptions, ExpressiveFabSize, Theme,
    ToolbarButtonOptions, ToolbarContent, ToolbarKind, ToolbarOptions, ToolbarPalette,
    ToolbarScroll, ToolbarScrollBehavior, ToolbarSlideEdge, ToolbarVisibility,
    ToolbarVisibilityMeasurement, ToolbarVisibilityMotion,
};

use crate::Message;

pub(crate) const SECTION: usize = 1;
const SHOW: &str = "toolbar-demo-show";
const BACK: &str = "toolbar-demo-back";
const BAR: &str = "toolbar-demo-bar";
const SCROLL: &str = "toolbar-demo-scroll";
const BODY_ACTION: &str = "toolbar-demo-body-action";
const OVERFLOW: &str = "toolbar-demo-overflow";
const MENU: &str = "toolbar-demo-overflow-menu";
const MENU_ACTION: &str = "toolbar-demo-overflow-action";
const FAB: &str = "toolbar-demo-action-fab";
const WORKSPACE: &str = "toolbar-demo-workspace";
const HORIZONTAL_MARGIN: f32 = 16.;
const VERTICAL_MARGIN: f32 = 24.;
const TARGET: f32 = 48.;
const ACTION_GAP: f32 = 4.;
const FAB_LANE: f32 = 56. + 8.;
const FLOATING_PADDING: f32 = 16.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToolbarEdge {
    Top,
    Bottom,
    Start,
    End,
}

#[derive(Clone, Copy)]
pub enum ToolbarEvent {
    Show,
    Back,
    Kind(ToolbarKind),
    Palette(ToolbarPalette),
    Edge(ToolbarEdge),
    Behavior(ToolbarScrollBehavior),
    Direction,
    TextScale,
    PairFab,
    KeepVisible,
    Preview,
    Scroll(ToolbarScroll),
    Touch(NestedSheetEvent, Option<VerticalScroll>, bool),
    Toggle,
    Action,
    Body,
    Overflow(bool),
    MenuAction,
}

pub(crate) struct ToolbarDemo {
    visible: bool,
    kind: ToolbarKind,
    palette: ToolbarPalette,
    edge: ToolbarEdge,
    behavior: ToolbarScrollBehavior,
    scroll: ToolbarScroll,
    slide: ToolbarVisibilityMotion,
    measurement: ToolbarVisibilityMeasurement,
    fab_motion: ExpressiveFabMotion,
    touch_session: NestedTouchSession,
    touch_origin: Option<ToolbarScroll>,
    offset: f32,
    viewport: [f32; 2],
    workspace_height: Option<f32>,
    rtl: bool,
    large_text: bool,
    fab: bool,
    keep_visible: bool,
    selected: bool,
    overflow_open: bool,
    overflow_bounds: Option<Rect>,
    actions: usize,
    body_actions: usize,
}

impl Default for ToolbarDemo {
    fn default() -> Self {
        Self {
            visible: false,
            kind: ToolbarKind::Docked,
            palette: ToolbarPalette::Standard,
            edge: ToolbarEdge::Bottom,
            behavior: ToolbarScrollBehavior::Pinned,
            scroll: ToolbarScroll::default(),
            slide: ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded),
            measurement: ToolbarVisibilityMeasurement::default(),
            fab_motion: ExpressiveFabMotion::new(),
            touch_session: NestedTouchSession::new(),
            touch_origin: None,
            offset: 0.,
            viewport: [960., 800.],
            workspace_height: None,
            rtl: false,
            large_text: false,
            fab: false,
            keep_visible: false,
            selected: false,
            overflow_open: false,
            overflow_bounds: None,
            actions: 0,
            body_actions: 0,
        }
    }
}

impl ToolbarDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.overflow_open = false;
        self.scroll = ToolbarScroll::default();
        self.slide = ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded);
        self.measurement = ToolbarVisibilityMeasurement::default();
        self.fab_motion = ExpressiveFabMotion::new();
        self.workspace_height = None;
        self.offset = 0.;
        self.reset_touch();
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let next = [width, height];
        let changed = next != self.viewport;
        self.viewport = next;
        if changed {
            self.workspace_height = None;
        }
        changed && self.visible
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        if !self.visible {
            return AnimationUpdate::default();
        }
        if let Some(body) = frame
            .dom
            .by_id(SCROLL)
            .and_then(|id| frame.dom.get(id).ok())
        {
            self.offset = body.style().scroll_y;
        }
        let next = frame.dom.by_id(OVERFLOW).and_then(|id| {
            frame
                .layout?
                .nodes
                .get(id.index())
                .map(|geometry| geometry.bounds)
        });
        let mut rebuild = next.is_some_and(|bounds| {
            let changed = self.overflow_bounds.replace(bounds) != Some(bounds);
            changed && self.overflow_open
        });
        if let Some(height) = frame.dom.by_id(WORKSPACE).and_then(|id| {
            frame
                .layout?
                .nodes
                .get(id.index())
                .map(|row| row.bounds.height)
        }) {
            let before = self.placement();
            let previous_count = self.action_capacity(before.0);
            self.workspace_height = Some(height);
            let after = self.placement();
            rebuild |= before != after || previous_count != self.action_capacity(after.0);
        }
        let slide = self.slide.advance(frame, self.scroll.visibility());
        let measure = self.measurement.advance(BAR, frame);
        AnimationUpdate {
            rebuild: rebuild || slide.rebuild || measure.rebuild,
            request_next: slide.request_next || measure.request_next,
        }
    }

    pub(crate) fn fab_frame(
        &mut self,
        frame: &AnimationFrame<'_>,
        input: &FrameInput<'_>,
        press: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> AnimationUpdate {
        if !self.visible || !self.has_fab() {
            return AnimationUpdate::default();
        }
        self.fab_motion
            .advance(FAB, frame, input, press, hovered, true)
    }

    pub(crate) fn update(&mut self, event: ToolbarEvent) {
        if matches!(
            event,
            ToolbarEvent::Kind(_)
                | ToolbarEvent::Behavior(_)
                | ToolbarEvent::Edge(_)
                | ToolbarEvent::Direction
                | ToolbarEvent::TextScale
                | ToolbarEvent::PairFab
                | ToolbarEvent::KeepVisible
                | ToolbarEvent::Preview
        ) {
            self.reset_touch();
        }
        match event {
            ToolbarEvent::Show => self.visible = true,
            ToolbarEvent::Back => self.leave(),
            ToolbarEvent::Kind(kind) => {
                self.kind = kind;
                self.edge = match (kind, self.edge) {
                    (ToolbarKind::Docked, _) => ToolbarEdge::Bottom,
                    (ToolbarKind::FloatingVertical, ToolbarEdge::Start) => ToolbarEdge::Start,
                    (ToolbarKind::FloatingVertical, _) => ToolbarEdge::End,
                    (_, ToolbarEdge::Top) => ToolbarEdge::Top,
                    _ => ToolbarEdge::Bottom,
                };
                if kind == ToolbarKind::Docked
                    && self.behavior == ToolbarScrollBehavior::CollapseOnScroll
                {
                    self.behavior = ToolbarScrollBehavior::Pinned;
                }
                self.scroll = ToolbarScroll::default();
            }
            ToolbarEvent::Palette(palette) => self.palette = palette,
            ToolbarEvent::Edge(edge) if self.kind != ToolbarKind::Docked => self.edge = edge,
            ToolbarEvent::Edge(_) => {}
            ToolbarEvent::Behavior(behavior) => {
                self.behavior = behavior;
                self.scroll = ToolbarScroll::default();
            }
            ToolbarEvent::Direction => self.rtl = !self.rtl,
            ToolbarEvent::TextScale => self.large_text = !self.large_text,
            ToolbarEvent::PairFab => self.fab = !self.fab,
            ToolbarEvent::KeepVisible => {
                self.keep_visible = !self.keep_visible;
                if self.keep_visible {
                    self.scroll = ToolbarScroll::default();
                }
            }
            ToolbarEvent::Preview => {
                self.scroll = self.scroll.with_visibility(self.next_visibility());
            }
            ToolbarEvent::Scroll(scroll) => self.scroll = scroll,
            ToolbarEvent::Touch(event, scroll, toolbar_has_focus) => {
                self.update_touch(event, scroll, toolbar_has_focus);
            }
            ToolbarEvent::Toggle => {
                self.selected = !self.selected;
                self.actions += 1;
            }
            ToolbarEvent::Action => self.actions += 1,
            ToolbarEvent::Body => self.body_actions += 1,
            ToolbarEvent::Overflow(open) => self.overflow_open = open,
            ToolbarEvent::MenuAction => {
                self.actions += 1;
                self.overflow_open = false;
            }
        }
    }

    fn reset_touch(&mut self) {
        self.touch_session = NestedTouchSession::new();
        self.touch_origin = None;
    }

    fn update_touch(
        &mut self,
        event: NestedSheetEvent,
        movement: Option<VerticalScroll>,
        toolbar_has_focus: bool,
    ) {
        if matches!(event, NestedSheetEvent::Cancel) {
            if let Some(origin) = self.touch_origin.take() {
                self.scroll = origin;
            }
            return;
        }
        if let Some(movement) = movement {
            self.touch_origin.get_or_insert(self.scroll);
            if let Some(response) = self.scroll.apply(
                movement,
                self.behavior,
                self.keep_visible || toolbar_has_focus,
                |state| state,
            ) {
                self.scroll = response.message;
            }
        }
        if matches!(event, NestedSheetEvent::End { .. }) {
            self.touch_origin = None;
        }
    }

    fn next_visibility(&self) -> ToolbarVisibility {
        match self.scroll.visibility() {
            ToolbarVisibility::Expanded if self.kind != ToolbarKind::Docked => {
                ToolbarVisibility::Collapsed
            }
            ToolbarVisibility::Expanded | ToolbarVisibility::Collapsed => ToolbarVisibility::Hidden,
            ToolbarVisibility::Hidden => ToolbarVisibility::Expanded,
        }
    }

    fn has_fab(&self) -> bool {
        self.kind != ToolbarKind::Docked && self.fab
    }

    fn placement(&self) -> (ToolbarKind, ToolbarEdge) {
        if self.kind == ToolbarKind::FloatingVertical && self.action_capacity(self.kind) < 2 {
            (ToolbarKind::FloatingHorizontal, ToolbarEdge::Bottom)
        } else {
            (self.kind, self.edge)
        }
    }

    fn action_capacity(&self, kind: ToolbarKind) -> usize {
        let (extent, reserved) = match kind {
            ToolbarKind::Docked => (self.viewport[0], 2. * HORIZONTAL_MARGIN),
            ToolbarKind::FloatingHorizontal => {
                (self.viewport[0], 2. * HORIZONTAL_MARGIN + FLOATING_PADDING)
            }
            ToolbarKind::FloatingVertical => (
                self.workspace_height.unwrap_or(self.viewport[1]),
                2. * VERTICAL_MARGIN + FLOATING_PADDING,
            ),
        };
        let fab = if self.has_fab() { FAB_LANE } else { 0. };
        (((extent - reserved - fab + ACTION_GAP) / (TARGET + ACTION_GAP)) as usize).min(5)
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "工具列",
                ButtonKind::Outlined,
                false,
                app(ToolbarEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        contrast: DisplayContrast,
    ) -> View<Message> {
        let mut children = Vec::new();
        let settings = self.settings(theme, dark);
        let controls = if self.viewport[0] < 560. {
            Some(settings)
        } else {
            children.push(settings);
            None
        };
        let body = self.body(theme, controls);
        let bar = self.bar(theme, contrast);
        let workspace = match self.placement().0 {
            ToolbarKind::Docked => vec![body, bar],
            _ => vec![body, self.floating(bar)],
        };
        children.push(
            View::new(
                Node::new(Role::Group, "")
                    .id(WORKSPACE)
                    .styled(Style::column().height(Length::Px(0.)).grow(1.)),
            )
            .children(workspace),
        );
        if self.overflow_open {
            children.push(self.menu(theme));
        }
        View::new(
            Node::new(Role::Window, "工具列")
                .id("toolbar-demo-page")
                .styled(
                    Style::column()
                        .height(Length::Percent(1.))
                        .background(theme.colors.surface),
                ),
        )
        .children(children)
        .on_nested_vertical_touch_with_scroll(
            self.touch_session.clone(),
            SCROLL,
            NestedSheetBounds {
                position: 0.,
                min: 0.,
                max: 0.,
            },
            // The toolbar follows the content. It does not take any drag distance.
            NestedTouchOrder::SheetFirst,
            |event, scroll, focus| {
                app(ToolbarEvent::Touch(
                    event,
                    scroll,
                    focus.is_some_and(toolbar_focus),
                ))
            },
        )
    }

    fn floating(&self, bar: View<Message>) -> View<Message> {
        let (kind, edge) = self.placement();
        let (align, justify) = match edge {
            ToolbarEdge::Top => (Align::Center, Align::Start),
            ToolbarEdge::Bottom => (Align::Center, Align::End),
            ToolbarEdge::Start | ToolbarEdge::End if self.floating_on_left() => {
                (Align::Start, Align::Center)
            }
            ToolbarEdge::Start | ToolbarEdge::End => (Align::End, Align::Center),
        };
        let margin = if kind == ToolbarKind::FloatingVertical {
            VERTICAL_MARGIN
        } else {
            HORIZONTAL_MARGIN
        };
        let mut style = Style::column()
            .absolute(Insets::all(margin))
            .align(align)
            .justify(justify);
        style.z_index = 10;
        View::new(
            Node::new(Role::Group, "")
                .id("toolbar-demo-floating-layer")
                .styled(style),
        )
        .children([bar])
        .pass_nested_touch_through_layout()
    }

    fn floating_on_left(&self) -> bool {
        (self.edge == ToolbarEdge::Start) != self.rtl
    }

    fn slide_edge(&self) -> ToolbarSlideEdge {
        match self.placement().1 {
            ToolbarEdge::Top => ToolbarSlideEdge::Top,
            ToolbarEdge::Bottom => ToolbarSlideEdge::Bottom,
            ToolbarEdge::Start | ToolbarEdge::End if self.floating_on_left() => {
                ToolbarSlideEdge::Left
            }
            ToolbarEdge::Start | ToolbarEdge::End => ToolbarSlideEdge::Right,
        }
    }

    fn body_style(&self) -> Style {
        let style = Style::column().clip(true);
        let (kind, edge) = self.placement();
        if self.viewport[0] >= 560. || kind == ToolbarKind::Docked || self.slide.progress() == 0. {
            return style.height(Length::Px(0.)).grow(1.);
        }
        let mut insets = Insets::all(0.);
        let margin = if kind == ToolbarKind::FloatingVertical {
            VERTICAL_MARGIN
        } else {
            HORIZONTAL_MARGIN
        };
        let bar = if self.has_fab() {
            56. + 8. * self.slide.expansion()
        } else {
            64.
        };
        let gap = Length::Px((margin + bar + 8.) * self.slide.progress());
        match edge {
            ToolbarEdge::Top => insets.top = gap,
            ToolbarEdge::Bottom => insets.bottom = gap,
            ToolbarEdge::Start | ToolbarEdge::End if self.floating_on_left() => insets.left = gap,
            ToolbarEdge::Start | ToolbarEdge::End => insets.right = gap,
        }
        style.absolute(insets)
    }

    fn bar(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        let (kind, _) = self.placement();
        let capacity = self.action_capacity(kind);
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let button = |id, label, icon, selected, disabled, event| {
            theme.toolbar_button_with_display_contrast(
                ToolbarButtonOptions {
                    id,
                    label,
                    icon,
                    palette: self.palette,
                    selected,
                    disabled,
                },
                app(event),
                contrast,
            )
        };
        let leading = (capacity >= 3).then(|| {
            button(
                "toolbar-demo-lead",
                "返回",
                if self.rtl { "→" } else { "←" },
                None,
                false,
                ToolbarEvent::Action,
            )
            .restore_focus_on_removal(OVERFLOW)
        });
        let core = button(
            "toolbar-demo-core",
            "釘選",
            "★",
            Some(self.selected),
            false,
            ToolbarEvent::Toggle,
        );
        let inactive = (capacity >= 4).then(|| {
            button(
                "toolbar-demo-disabled",
                "尚未開放",
                "×",
                None,
                true,
                ToolbarEvent::Action,
            )
        });
        let extra = (capacity >= 5).then(|| {
            button(
                "toolbar-demo-extra",
                "分享",
                "↑",
                None,
                false,
                ToolbarEvent::Action,
            )
            .restore_focus_on_removal(OVERFLOW)
        });
        let menu = button(
            OVERFLOW,
            "更多動作",
            "…",
            None,
            false,
            ToolbarEvent::Overflow(true),
        )
        .menu_expanded(self.overflow_open);
        let trailing = inactive.into_iter().chain(extra).chain([menu]);
        let content = if kind == ToolbarKind::Docked {
            ToolbarContent {
                leading: vec![],
                core: vec![self.docked_actions(leading.into_iter().chain([core]).chain(trailing))],
                trailing: vec![],
                fab: None,
            }
        } else {
            ToolbarContent {
                leading: leading.into_iter().collect(),
                core: vec![core],
                trailing: trailing.collect(),
                fab: self.has_fab().then(|| self.paired_fab(theme, contrast)),
            }
        };
        theme.toolbar_with_visibility_motion(
            ToolbarOptions {
                id: BAR,
                name: "編輯工具列",
                kind,
                palette: self.palette,
                direction,
                visibility: self.scroll.visibility(),
                restore_focus_to: BODY_ACTION,
            },
            content,
            self.slide_edge(),
            &self.slide,
            &self.measurement,
        )
    }

    fn docked_actions(&self, actions: impl Iterator<Item = View<Message>>) -> View<Message> {
        let compact = self.viewport[0] < 600.;
        let style = Style::row()
            .width(Length::Percent(1.))
            .align(Align::Center)
            .justify(Align::Center)
            .gap(if compact { ACTION_GAP } else { 32. });
        let mut row = Node::new(Role::Group, "").styled(style);
        if self.rtl {
            row = row.reverse_row();
        }
        View::new(row).children(actions.map(|action| {
            if compact {
                let slot = Style::row()
                    .width(Length::Px(0.))
                    .grow(1.)
                    .justify(Align::Center);
                View::new(Node::new(Role::Group, "").styled(slot)).children([action])
            } else {
                action
            }
        }))
    }

    fn paired_fab(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        theme.expressive_fab_with_display_contrast(
            ExpressiveFabOptions {
                id: FAB,
                name: "新增",
                size: ExpressiveFabSize::Regular,
                appearance: match self.palette {
                    ToolbarPalette::Standard => ExpressiveFabAppearance::TonalSecondary,
                    ToolbarPalette::Vibrant => ExpressiveFabAppearance::TonalTertiary,
                },
                elevation: ExpressiveFabElevation::Lowered,
                visible: true,
                disabled: false,
                restore_focus_to: None,
            },
            ExpressiveFabContent {
                icon: crate::fab_demo::add_icon(),
                on_press: app(ToolbarEvent::Action),
            },
            &self.fab_motion,
            contrast,
        )
    }
    fn settings(&self, theme: &Theme, dark: bool) -> View<Message> {
        use ToolbarEdge::{Bottom, End, Start, Top};
        use ToolbarKind::{Docked, FloatingHorizontal, FloatingVertical};
        use ToolbarPalette::{Standard, Vibrant};
        use ToolbarScrollBehavior::{CollapseOnScroll, HideOnScroll, Pinned};
        let choose = |id, label, selected, event| {
            theme
                .segmented_button(id, label, choice(selected), app(event))
                .accessible_activation()
        };
        let display = theme.row([
            theme
                .tonal_button(BACK, "返回", app(ToolbarEvent::Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme.switch("theme", "深色", choice(dark), Message::Theme),
            choose(
                "toolbar-demo-rtl",
                "右至左",
                self.rtl,
                ToolbarEvent::Direction,
            ),
            choose(
                "toolbar-demo-scale",
                "大字",
                self.large_text,
                ToolbarEvent::TextScale,
            ),
        ]);
        let kinds = [
            (Docked, "toolbar-demo-docked", "停駐"),
            (FloatingHorizontal, "toolbar-demo-horizontal", "橫向"),
            (FloatingVertical, "toolbar-demo-vertical", "直向"),
        ];
        let colors = [
            (Standard, "toolbar-demo-standard", "標準"),
            (Vibrant, "toolbar-demo-vibrant", "鮮明"),
        ];
        let edges: &[_] = match self.kind {
            FloatingVertical => &[
                (Start, "toolbar-demo-start", "起側"),
                (End, "toolbar-demo-end", "末側"),
            ],
            FloatingHorizontal => &[
                (Top, "toolbar-demo-top", "頂端"),
                (Bottom, "toolbar-demo-bottom", "底端"),
            ],
            Docked => &[(Bottom, "toolbar-demo-bottom", "底端")],
        };
        let mut modes = vec![
            (Pinned, "toolbar-demo-pinned", "固定"),
            (HideOnScroll, "toolbar-demo-hide-on-scroll", "捲動隱藏"),
        ];
        if self.kind != Docked {
            modes.push((
                CollapseOnScroll,
                "toolbar-demo-collapse-on-scroll",
                "捲動收合",
            ));
        }
        let mut extras = vec![
            theme.switch(
                "toolbar-demo-keep-visible",
                "保持顯示",
                choice(self.keep_visible),
                app(ToolbarEvent::KeepVisible),
            ),
            theme
                .tonal_button(
                    "toolbar-demo-preview",
                    match self.next_visibility() {
                        ToolbarVisibility::Expanded => "顯示",
                        ToolbarVisibility::Collapsed => "收合",
                        ToolbarVisibility::Hidden => "隱藏",
                    },
                    app(ToolbarEvent::Preview),
                )
                .accessible_activation(),
        ];
        if self.kind != Docked {
            extras.push(theme.switch(
                "toolbar-demo-fab",
                "新增按鈕",
                choice(self.fab),
                app(ToolbarEvent::PairFab),
            ));
        }
        View::new(Node::new(Role::Group, "工具列設定").styled(Style::column().padding(6.).gap(4.)))
            .children([
                display,
                theme.row(kinds.map(|(k, id, label)| {
                    choose(id, label, self.kind == k, ToolbarEvent::Kind(k))
                })),
                theme.row(colors.map(|(c, id, label)| {
                    choose(id, label, self.palette == c, ToolbarEvent::Palette(c))
                })),
                theme.row(edges.iter().map(|&(edge, id, label)| {
                    choose(id, label, self.edge == edge, ToolbarEvent::Edge(edge))
                })),
                theme.row(modes.into_iter().map(|(mode, id, label)| {
                    choose(
                        id,
                        label,
                        self.behavior == mode,
                        ToolbarEvent::Behavior(mode),
                    )
                })),
                theme.row(extras),
            ])
    }

    fn body(&self, theme: &Theme, controls: Option<View<Message>>) -> View<Message> {
        let status = theme.text(
            "toolbar-demo-status",
            format!(
                "工具列動作 {} 次，開啟項目 {} 次",
                self.actions, self.body_actions
            ),
        );
        let open = theme.row([theme
            .tonal_button(BODY_ACTION, "開啟項目", app(ToolbarEvent::Body))
            .accessible_activation()]);
        let rows = (0..24).map(|row| {
            let label = ["設計紀錄", "測試結果", "發佈進度"][row % 3];
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("toolbar-demo-row-{row}"))
                    .styled(
                        Style::column()
                            .padding(12.)
                            .background(theme.colors.surface_container_low),
                    ),
            )
            .children([theme.heading(&format!("toolbar-demo-row-title-{row}"), label)])
        });
        let motion = self.scroll;
        let behavior = self.behavior;
        let keep = self.keep_visible;
        let items =
            View::new(Node::new(Role::Group, "").styled(Style::column().padding(8.).gap(6.)))
                .children(controls.into_iter().chain([status, open]).chain(rows));
        View::new(
            Node::new(Role::Group, "工作區內容")
                .id(SCROLL)
                .styled(self.body_style()),
        )
        .children([items])
        .accessibility_scroll_pages()
        .on_vertical_scroll_with_focus(move |gesture, focus| {
            motion.apply(
                gesture,
                behavior,
                keep || focus.is_some_and(toolbar_focus),
                |scroll| app(ToolbarEvent::Scroll(scroll)),
            )
        })
    }

    fn menu(&self, theme: &Theme) -> View<Message> {
        let bounds = self.overflow_bounds.unwrap_or(Rect {
            x: 12.,
            y: 12.,
            width: 48.,
            height: 48.,
        });
        let [width, height] = self.viewport;
        let capacity = self.action_capacity(self.placement().0);
        let main = theme
            .menu_item(
                MENU_ACTION,
                "重新整理",
                false,
                app(ToolbarEvent::MenuAction),
            )
            .accessible_activation();
        let moved = |id, label| {
            theme
                .menu_item(id, label, false, app(ToolbarEvent::MenuAction))
                .accessible_activation()
        };
        let disabled = theme.menu_item(
            "toolbar-demo-overflow-disabled",
            "尚未開放",
            true,
            app(ToolbarEvent::MenuAction),
        );
        let items: Vec<_> = [main]
            .into_iter()
            .chain((capacity < 3).then(|| moved("toolbar-demo-overflow-back", "返回")))
            .chain((capacity < 5).then(|| moved("toolbar-demo-overflow-share", "分享")))
            .chain([disabled])
            .collect();
        let menu_height = 16. + TARGET * items.len() as f32;
        let right = bounds.x + bounds.width;
        let x = (if self.rtl { bounds.x } else { right - 240. }).clamp(0., (width - 240.).max(0.));
        let below = bounds.y + bounds.height + 8.;
        let y = if below + menu_height <= height {
            below
        } else {
            (bounds.y - 8. - menu_height).max(0.)
        };
        theme.menu_at(
            MENU,
            "其他動作",
            (x, y),
            items,
            app(ToolbarEvent::Overflow(false)),
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        let (palette, container, selected_container) = match self.palette {
            ToolbarPalette::Standard => (
                "standard",
                theme.colors.surface_container,
                theme.colors.secondary_container,
            ),
            ToolbarPalette::Vibrant => (
                "vibrant",
                theme.colors.primary_container,
                theme.colors.surface_container,
            ),
        };
        serde_json::json!({
            "kind": match self.placement().0 {
                ToolbarKind::Docked => "docked",
                ToolbarKind::FloatingHorizontal => "horizontal",
                ToolbarKind::FloatingVertical => "vertical",
            },
            "palette": palette, "container": container, "selected_container": selected_container,
            "visibility": match self.scroll.visibility() {
                ToolbarVisibility::Expanded => "expanded",
                ToolbarVisibility::Collapsed => "collapsed",
                ToolbarVisibility::Hidden => "hidden",
            },
            "edge": match self.placement().1 {
                ToolbarEdge::Top => "top", ToolbarEdge::Bottom => "bottom",
                ToolbarEdge::Start => "start", ToolbarEdge::End => "end",
            },
            "behavior": match self.behavior {
                ToolbarScrollBehavior::Pinned => "pinned",
                ToolbarScrollBehavior::HideOnScroll => "hide-on-scroll",
                ToolbarScrollBehavior::CollapseOnScroll => "collapse-on-scroll",
            },
            "rtl": self.rtl, "fab": self.has_fab(), "selected": self.selected,
            "scrolled_offset": self.offset, "keep_visible": self.keep_visible,
            "touch_active": self.touch_origin.is_some(),
            "slide_progress": self.slide.progress(),
            "expansion_progress": self.slide.expansion(),
            "overflow_open": self.overflow_open, "actions": self.actions, "body_actions": self.body_actions,
            "text_scale": self.text_scale(),
        })
    }
}

fn toolbar_focus(id: &str) -> bool {
    matches!(
        id,
        "toolbar-demo-lead" | "toolbar-demo-core" | "toolbar-demo-extra" | OVERFLOW | FAB
    )
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}

fn app(event: ToolbarEvent) -> Message {
    Message::Toolbar(event)
}
