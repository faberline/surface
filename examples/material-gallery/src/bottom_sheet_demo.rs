use surface::{Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::{
    AnimationFrame, AnimationUpdate, NestedSheetEvent, SystemContrastColors, VerticalDrag, View,
};
use surface_material::{
    shape::LayoutDirection, typography, AnchoredBottomSheetMotion, BottomSheetAnchor,
    BottomSheetAnchors, BottomSheetContent, BottomSheetHeights, BottomSheetMotion,
    BottomSheetOptions, BottomSheetPlacement, BottomSheetPresentation, BottomSheetState,
    ButtonKind, ChoiceState, Theme,
};

use crate::Message;

pub(crate) const SECTION: usize = 2;
const SHOW: &str = "bottom-sheet-demo-show";
const BACK: &str = "bottom-sheet-demo-back";
const OPEN: &str = "bottom-sheet-demo-open";
const PANEL: &str = "bottom-sheet-demo-panel";
const DESKTOP_CONTROL_MIN_WIDTH: f32 = 600.;
const WIDE_SHEET_WIDTH: f32 = 640.;

#[derive(Clone, Copy)]
pub enum BottomSheetEvent {
    Show,
    Back,
    Open,
    Toggle,
    Dismiss,
    Presentation(BottomSheetPresentation),
    SkipPeek,
    TextScale,
    MainAction,
    PanelAction,
    Drag(VerticalDrag),
    NestedTouch(NestedSheetEvent),
    AnchorsMode,
    Direction,
    DesktopGap,
}

pub(crate) struct BottomSheetDemo {
    visible: bool,
    state: BottomSheetState,
    presentation: BottomSheetPresentation,
    skip_peek: bool,
    large_text: bool,
    placement: BottomSheetPlacement,
    viewport_width: f32,
    viewport_height: f32,
    motion: BottomSheetMotion,
    reduced_motion: bool,
    main_actions: usize,
    panel_actions: usize,
    dismissals: usize,
    anchors_mode: bool,
    rtl: bool,
    anchor: BottomSheetAnchor,
    anchored_motion: AnchoredBottomSheetMotion,
}

impl Default for BottomSheetDemo {
    fn default() -> Self {
        let presentation = BottomSheetPresentation::Standard;
        let state = BottomSheetState::Closed;
        let heights = BottomSheetHeights::new(206., 624.);
        Self {
            visible: false,
            state,
            presentation,
            skip_peek: false,
            large_text: false,
            placement: BottomSheetPlacement::Attached,
            viewport_width: 0.,
            viewport_height: 800.,
            motion: BottomSheetMotion::new(state, heights, presentation),
            reduced_motion: false,
            main_actions: 0,
            panel_actions: 0,
            dismissals: 0,
            anchors_mode: false,
            rtl: false,
            anchor: BottomSheetAnchor::Closed,
            anchored_motion: AnchoredBottomSheetMotion::new(
                BottomSheetAnchor::Closed,
                BottomSheetAnchors::new(heights, Some(415.)),
                presentation,
            ),
        }
    }
}

impl BottomSheetDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.state = BottomSheetState::Closed;
        self.anchor = BottomSheetAnchor::Closed;
        self.reset_motion();
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let old_placement = self.effective_placement();
        let width_changed = self.viewport_width != width;
        let height_changed = self.viewport_height != height;
        let width_class_changed =
            (self.viewport_width > WIDE_SHEET_WIDTH) != (width > WIDE_SHEET_WIDTH);
        self.viewport_width = width;
        self.viewport_height = height;
        if height_changed || width_class_changed || old_placement != self.effective_placement() {
            self.reset_motion();
        }
        self.visible && (width_changed || height_changed)
    }

    fn show_desktop_control(&self) -> bool {
        self.viewport_width >= DESKTOP_CONTROL_MIN_WIDTH
    }

    pub(crate) fn viewport_width(&self) -> f32 {
        self.viewport_width
    }

    fn effective_placement(&self) -> BottomSheetPlacement {
        if self.show_desktop_control() {
            self.placement
        } else {
            BottomSheetPlacement::Attached
        }
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        self.reduced_motion = frame.reduced_motion;
        if !self.visible {
            return AnimationUpdate::default();
        }
        if self.anchors_mode {
            let (update, state) = self
                .anchored_motion
                .advance(frame.now_ms, frame.reduced_motion);
            if let Some(state) = state {
                self.set_anchor(state);
            }
            update
        } else {
            let (update, state) = self.motion.advance(frame.now_ms, frame.reduced_motion);
            if let Some(state) = state {
                self.set_state(state);
            }
            update
        }
    }

    pub(crate) fn update(&mut self, event: BottomSheetEvent) {
        use BottomSheetState::{Closed, Expanded, Peek};
        match event {
            BottomSheetEvent::Show => self.visible = true,
            BottomSheetEvent::Back => self.leave(),
            BottomSheetEvent::Open if self.state == Closed => {
                if self.anchors_mode {
                    self.set_anchor(if self.can_collapse() {
                        BottomSheetAnchor::PartiallyExpanded
                    } else {
                        BottomSheetAnchor::Expanded
                    });
                } else {
                    self.set_state(if self.can_collapse() { Peek } else { Expanded });
                }
            }
            BottomSheetEvent::Open | BottomSheetEvent::Dismiss => {
                if self.anchors_mode {
                    self.set_anchor(BottomSheetAnchor::Closed);
                } else {
                    self.set_state(Closed);
                }
            }
            BottomSheetEvent::Toggle if self.anchors_mode => self.set_anchor(match self.anchor {
                BottomSheetAnchor::Closed | BottomSheetAnchor::Peek => {
                    BottomSheetAnchor::PartiallyExpanded
                }
                BottomSheetAnchor::PartiallyExpanded => BottomSheetAnchor::Expanded,
                BottomSheetAnchor::Expanded if self.can_collapse() => BottomSheetAnchor::Peek,
                BottomSheetAnchor::Expanded
                    if self.presentation == BottomSheetPresentation::Modal =>
                {
                    BottomSheetAnchor::Closed
                }
                BottomSheetAnchor::Expanded => BottomSheetAnchor::Expanded,
            }),
            BottomSheetEvent::Toggle => self.set_state(match self.state {
                Closed | Peek => Expanded,
                Expanded if self.can_collapse() => Peek,
                Expanded if self.presentation == BottomSheetPresentation::Modal => Closed,
                Expanded => Expanded,
            }),
            BottomSheetEvent::Presentation(presentation) => {
                self.presentation = presentation;
                self.reset_motion();
            }
            BottomSheetEvent::SkipPeek => {
                self.skip_peek = !self.skip_peek;
                if self.skip_peek && self.state == Peek {
                    if self.anchors_mode {
                        self.anchor = BottomSheetAnchor::Expanded;
                    }
                    self.state = Expanded;
                }
                self.reset_motion();
            }
            BottomSheetEvent::TextScale => {
                self.large_text = !self.large_text;
                self.reset_motion();
            }
            BottomSheetEvent::MainAction => self.main_actions += 1,
            BottomSheetEvent::PanelAction => self.panel_actions += 1,
            BottomSheetEvent::Drag(event) => {
                if self.anchors_mode {
                    self.anchored_motion.apply(event);
                } else {
                    self.motion.apply(event);
                }
            }
            BottomSheetEvent::NestedTouch(event) => self.anchored_motion.apply_nested_touch(event),
            BottomSheetEvent::Direction => self.rtl = !self.rtl,
            BottomSheetEvent::DesktopGap => {
                self.placement = match self.placement {
                    BottomSheetPlacement::Attached => BottomSheetPlacement::DesktopDetached,
                    BottomSheetPlacement::DesktopDetached => BottomSheetPlacement::Attached,
                };
                self.reset_motion();
            }
            BottomSheetEvent::AnchorsMode => {
                self.anchors_mode = !self.anchors_mode;
                self.anchor = match self.state {
                    Closed => BottomSheetAnchor::Closed,
                    Peek => BottomSheetAnchor::PartiallyExpanded,
                    Expanded => BottomSheetAnchor::Expanded,
                };
                self.reset_motion();
            }
        }
    }

    fn set_state(&mut self, state: BottomSheetState) {
        let state = if state == BottomSheetState::Peek && !self.can_collapse() {
            BottomSheetState::Expanded
        } else {
            state
        };
        if self.state != state {
            self.state = state;
            self.motion.set_state(state);
            if state == BottomSheetState::Closed {
                self.dismissals += 1;
            }
        }
    }

    fn reset_motion(&mut self) {
        let anchors = self.anchors();
        self.anchor = anchors.canonical(self.anchor);
        if self.anchors_mode {
            self.state = state_for_anchor(self.anchor);
        } else if self.state == BottomSheetState::Peek && !self.can_collapse() {
            self.state = BottomSheetState::Expanded;
        }
        self.motion = BottomSheetMotion::new(self.state, self.heights(), self.presentation);
        self.anchored_motion =
            AnchoredBottomSheetMotion::new(self.anchor, anchors, self.presentation);
    }

    fn geometry(&self, with_partial: bool) -> (BottomSheetHeights, Option<f32>) {
        let top_margin = if self.viewport_width > WIDE_SHEET_WIDTH {
            56.
        } else {
            72.
        };
        let expanded = (self.viewport_height - top_margin - self.effective_placement().inset())
            .clamp(48., 624.);
        if self.skip_peek {
            return (BottomSheetHeights::new(expanded, expanded), None);
        }
        let modal = self.presentation == BottomSheetPresentation::Modal;
        let opening_limit = if modal {
            (self.viewport_height * 0.5).clamp(48., expanded)
        } else {
            expanded
        };
        let preferred_peek: f32 = if self.large_text { 246. } else { 206. };
        let mut peek = preferred_peek.min(opening_limit);
        let partial = with_partial.then(|| ((peek + expanded) * 0.5).min(opening_limit));
        if let Some(p) = partial.filter(|p| *p < expanded && *p == peek && *p > 48.) {
            peek = (48. + p) * 0.5;
        }
        (BottomSheetHeights::new(peek, expanded), partial)
    }

    fn heights(&self) -> BottomSheetHeights {
        self.geometry(self.anchors_mode).0
    }

    fn can_collapse(&self) -> bool {
        let heights = self.heights();
        heights.peek() < heights.expanded()
    }

    fn anchors(&self) -> BottomSheetAnchors {
        let (heights, partial) = self.geometry(true);
        BottomSheetAnchors::new(heights, partial)
    }

    fn set_anchor(&mut self, anchor: BottomSheetAnchor) {
        let anchor = self.anchors().canonical(anchor);
        if self.anchor != anchor {
            self.anchor = anchor;
            self.anchored_motion.set_state(anchor);
            self.state = state_for_anchor(anchor);
            if anchor == BottomSheetAnchor::Closed {
                self.dismissals += 1;
            }
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                "bottom-sheet-demo-show",
                "底部面板",
                ButtonKind::Outlined,
                false,
                Message::BottomSheet(BottomSheetEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        system_colors: Option<SystemContrastColors>,
    ) -> View<Message> {
        use BottomSheetState::{Closed, Expanded, Peek};
        let forced_theme = system_colors.map(|colors| {
            Theme::from_forced_colors(
                (colors.canvas.background, colors.canvas.foreground),
                (colors.button.background, colors.button.foreground),
                dark,
            )
        });
        let theme = forced_theme.as_ref().unwrap_or(theme);
        let handle_label = match (self.state, self.can_collapse(), self.presentation) {
            (Expanded, true, _) => "收合底部面板",
            (Expanded, false, BottomSheetPresentation::Modal) => "收起底部面板",
            (Expanded, false, BottomSheetPresentation::Standard) => "底部面板已展開",
            (Closed | Peek, _, _) => "展開底部面板",
        };
        let content = BottomSheetContent {
            body: self.body(theme, dark),
            panel: self.panel(theme),
            on_toggle: Message::BottomSheet(BottomSheetEvent::Toggle),
            on_dismiss: Message::BottomSheet(BottomSheetEvent::Dismiss),
        };
        let options = BottomSheetOptions {
            id: PANEL,
            title: "工作區篩選",
            handle_label,
            close_label: "關閉底部面板",
            restore_focus_to: OPEN,
            presentation: self.presentation,
            heights: self.heights(),
        }
        .with_placement(self.effective_placement())
        .with_available_width(self.viewport_width);
        let options = system_colors.map_or(options, |colors| options.with_system_colors(colors));
        let sheet = if self.anchors_mode {
            theme.bottom_sheet_with_nested_touch_and_placement(
                options,
                &self.anchored_motion,
                self.direction(),
                content,
                |event| Message::BottomSheet(BottomSheetEvent::Drag(event)),
                |event| Message::BottomSheet(BottomSheetEvent::NestedTouch(event)),
            )
        } else {
            theme.bottom_sheet_with_motion_and_placement(
                options,
                self.state,
                &self.motion,
                content,
                |event| Message::BottomSheet(BottomSheetEvent::Drag(event)),
            )
        };
        View::new(
            Node::new(Role::Window, "底部面板")
                .id("bottom-sheet-demo-page")
                .styled(Style::column().background(theme.colors.surface).clip(true)),
        )
        .children([sheet])
    }

    fn body(&self, theme: &Theme, dark: bool) -> View<Message> {
        let toggle = |id, label, selected, event| {
            theme
                .segmented_button(id, label, choice(selected), Message::BottomSheet(event))
                .accessible_activation()
        };
        let tools = theme.row([
            theme
                .tonal_button(BACK, "返回", Message::BottomSheet(BottomSheetEvent::Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme.switch("theme", "深色", choice(dark), Message::Theme),
            toggle(
                "bottom-sheet-demo-scale",
                "大字",
                self.large_text,
                BottomSheetEvent::TextScale,
            ),
        ]);
        let presentations = theme.row(
            [
                (
                    "bottom-sheet-demo-standard",
                    "標準",
                    BottomSheetPresentation::Standard,
                ),
                (
                    "bottom-sheet-demo-modal",
                    "模態",
                    BottomSheetPresentation::Modal,
                ),
            ]
            .map(|(id, label, mode)| {
                toggle(
                    id,
                    label,
                    self.presentation == mode,
                    BottomSheetEvent::Presentation(mode),
                )
            }),
        );
        let anchors_toggle = toggle(
            "bottom-sheet-demo-anchors-mode",
            "錨點與內容捲動",
            self.anchors_mode,
            BottomSheetEvent::AnchorsMode,
        );
        let rtl_toggle = self.anchors_mode.then(|| {
            toggle(
                "bottom-sheet-demo-rtl",
                "由右至左",
                self.rtl,
                BottomSheetEvent::Direction,
            )
        });
        let skip_peek = theme.switch(
            "bottom-sheet-demo-skip-peek",
            "直接展開",
            choice(self.skip_peek),
            Message::BottomSheet(BottomSheetEvent::SkipPeek),
        );
        let desktop_gap = self.show_desktop_control().then(|| {
            theme.switch(
                "bottom-sheet-demo-desktop-gap",
                "桌面留邊",
                choice(self.placement == BottomSheetPlacement::DesktopDetached),
                Message::BottomSheet(BottomSheetEvent::DesktopGap),
            )
        });
        let open = self.state != BottomSheetState::Closed;
        let actions = theme.row([
            theme
                .tonal_button(
                    OPEN,
                    if open { "收起面板" } else { "開啟面板" },
                    Message::BottomSheet(BottomSheetEvent::Open),
                )
                .disclosure_expanded(open)
                .accessible_activation(),
            theme
                .tonal_button(
                    "bottom-sheet-demo-main-action",
                    "更新頁面",
                    Message::BottomSheet(BottomSheetEvent::MainAction),
                )
                .accessible_activation(),
        ]);
        View::new(
            Node::new(Role::Group, "主要內容")
                .id("bottom-sheet-demo-main")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(12.)
                        .gap(8.)
                        .background(theme.colors.surface_container),
                ),
        )
        .children([
            tools,
            presentations,
            theme.row(std::iter::once(anchors_toggle).chain(rtl_toggle)),
            theme.row(std::iter::once(skip_peek).chain(desktop_gap)),
            actions,
            theme.text(
                "bottom-sheet-demo-status",
                format!("頁面更新 {} 次", self.main_actions),
            ),
        ])
        .accessibility_scroll_pages()
    }

    fn direction(&self) -> LayoutDirection {
        if self.anchors_mode && self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        }
    }

    fn panel(&self, theme: &Theme) -> View<Message> {
        let action = |id, label, disabled| {
            theme
                .button_with(
                    id,
                    label,
                    ButtonKind::Tonal,
                    disabled,
                    Message::BottomSheet(BottomSheetEvent::PanelAction),
                )
                .accessible_activation()
        };
        let paragraph = |id, label: &'static str| {
            let paragraph = Node::new(Role::Text, label)
                .id(id)
                .text(label)
                .text_scaling(TextScaling::Expand)
                .shrink_to_fit_width()
                .styled(
                    Style::default()
                        .with_text_style(typography::BODY_MEDIUM)
                        .foreground(theme.colors.on_surface_variant),
                );
            let paragraph = match self.direction() {
                LayoutDirection::LeftToRight => paragraph,
                LayoutDirection::RightToLeft => paragraph.text_alignment(TextAlignment::Right),
            };
            View::new(paragraph)
        };
        View::new(Node::new(Role::Group, "").styled(Style::column().gap(16.))).children([
            action("bottom-sheet-demo-action", "套用篩選", false),
            paragraph("bottom-sheet-demo-description", "選擇要顯示的工作區項目。篩選結果會包含你有權查看的設計檔、測試結果、討論和發佈紀錄。"),
            action("bottom-sheet-demo-disabled", "清除篩選", true),
            paragraph("bottom-sheet-demo-projects", "工作區成員可以用專案類別和更新時間縮小範圍。含註解的項目仍會顯示在搜尋結果中。"),
            paragraph("bottom-sheet-demo-matches", "若結果太多，可先篩選最近更新的資料。若找不到項目，可清除條件並重新套用篩選。"),
            action("bottom-sheet-demo-last", "檢視所有結果", false),
        ])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        let heights = self.heights();
        let mut inspect = serde_json::json!({
            "state": match self.state {
                BottomSheetState::Closed => "closed",
                BottomSheetState::Peek => "peek",
                BottomSheetState::Expanded => "expanded",
            },
            "presentation": match self.presentation {
                BottomSheetPresentation::Standard => "standard",
                BottomSheetPresentation::Modal => "modal",
            },
            "visible_height": if self.anchors_mode { self.anchored_motion.visible_height() } else { self.motion.visible_height() },
            "peek_height": heights.height(BottomSheetState::Peek),
            "expanded_height": heights.height(BottomSheetState::Expanded),
            "dragging": if self.anchors_mode { self.anchored_motion.is_dragging() } else { self.motion.is_dragging() },
            "settling": if self.anchors_mode { self.anchored_motion.is_settling() } else { self.motion.is_settling() },
            "reduced_motion": self.reduced_motion,
            "skip_peek": self.skip_peek,
            "desktop_detached": self.effective_placement() == BottomSheetPlacement::DesktopDetached,
            "edge_inset": self.effective_placement().inset(),
            "main_actions": self.main_actions,
            "panel_actions": self.panel_actions,
            "dismissals": self.dismissals,
            "text_scale": self.text_scale(),
        });
        if self.anchors_mode {
            inspect["anchors_mode"] = serde_json::json!(true);
            inspect["rtl"] = serde_json::json!(self.rtl);
            inspect["anchor"] = serde_json::json!(match self.anchor {
                BottomSheetAnchor::Closed => "closed",
                BottomSheetAnchor::Peek => "peek",
                BottomSheetAnchor::PartiallyExpanded => "partial",
                BottomSheetAnchor::Expanded => "expanded",
            });
            inspect["partial_height"] = serde_json::json!(self.anchors().partial());
        }
        inspect
    }
}

fn state_for_anchor(anchor: BottomSheetAnchor) -> BottomSheetState {
    match anchor {
        BottomSheetAnchor::Closed => BottomSheetState::Closed,
        BottomSheetAnchor::Expanded => BottomSheetState::Expanded,
        BottomSheetAnchor::Peek | BottomSheetAnchor::PartiallyExpanded => BottomSheetState::Peek,
    }
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coalesced_height_expands_on_open_and_can_dismiss_a_modal() {
        for mode in [
            BottomSheetPresentation::Standard,
            BottomSheetPresentation::Modal,
        ] {
            for anchors_mode in [false, true] {
                let mut demo = BottomSheetDemo::default();
                demo.viewport_changed(320., 144.);
                demo.update(BottomSheetEvent::Presentation(mode));
                if anchors_mode {
                    demo.update(BottomSheetEvent::AnchorsMode);
                }
                assert!(!demo.can_collapse());
                demo.update(BottomSheetEvent::Open);
                assert_eq!(demo.state, BottomSheetState::Expanded);
                demo.update(BottomSheetEvent::Toggle);
                let expected = if mode == BottomSheetPresentation::Modal {
                    BottomSheetState::Closed
                } else {
                    BottomSheetState::Expanded
                };
                assert_eq!(demo.state, expected);
            }
        }
    }
}
