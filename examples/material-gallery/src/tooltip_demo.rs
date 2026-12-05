use surface::{Align, Color, Insets, Length, Node, Rect, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, FrameInput, InputAnimationUpdate, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    typography, ButtonKind, ChoiceState, Theme, TooltipInput, TooltipMotion, TooltipOptions,
    TooltipPlacement, TooltipSide, TooltipState,
};

use crate::Message;

pub(crate) const SECTION: usize = 2;
const SHOW: &str = "tooltip-demo-show";
const BACK: &str = "tooltip-demo-back";
const PLAIN: &str = "tooltip-demo-plain";
const RICH: &str = "tooltip-demo-rich";
const PLAIN_POPUP: &str = "tooltip-demo-plain-popup";
const RICH_POPUP: &str = "tooltip-demo-rich-popup";
const ACTION: &str = "tooltip-demo-action";
const PLAIN_TEXT: &str = "複製目前所選的文字，不會變更原始內容。";
const RICH_TITLE: &str = "分享設定";
const RICH_TEXT: &str = "你可以在分享之前查看誰能存取這個工作區。";
const PERSISTENT_TOUCH_HOLD_MS: f64 = 500.;
const ACTION_TARGET: f32 = 48.;
const ANCHORS: [&str; 2] = [PLAIN, RICH];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TooltipAlignment {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy)]
pub enum TooltipEvent {
    Show,
    Back,
    Top(bool),
    Alignment(TooltipAlignment),
    Direction,
    TextScale,
    Caret,
    Persistence,
    Copy,
    OpenRich,
    Action,
    Body,
}

pub(crate) struct TooltipDemo {
    visible: bool,
    top: bool,
    alignment: TooltipAlignment,
    rtl: bool,
    large_text: bool,
    caret: bool,
    persistent_mode: bool,
    viewport: [f32; 2],
    anchors: [Option<Rect>; 2],
    popup: Option<Rect>,
    measured_size: Option<(f32, f32)>,
    state: TooltipState,
    exit_anchor: Option<&'static str>,
    motion: TooltipMotion,
    copies: usize,
    actions: usize,
    body_actions: usize,
}

impl Default for TooltipDemo {
    fn default() -> Self {
        Self {
            visible: false,
            top: false,
            alignment: TooltipAlignment::Center,
            rtl: false,
            large_text: false,
            caret: true,
            persistent_mode: false,
            viewport: [960., 800.],
            anchors: [None; 2],
            popup: None,
            measured_size: None,
            state: TooltipState::default(),
            exit_anchor: None,
            motion: TooltipMotion::default(),
            copies: 0,
            actions: 0,
            body_actions: 0,
        }
    }
}

impl TooltipDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.state = TooltipState::default();
        self.exit_anchor = None;
        self.motion = TooltipMotion::default();
        self.invalidate_layout();
    }

    fn invalidate_layout(&mut self) {
        self.anchors = [None; 2];
        self.popup = None;
        self.measured_size = None;
        if self.exit_anchor.take().is_some() {
            self.motion = TooltipMotion::default();
        }
    }

    pub(crate) fn dismiss(&mut self) -> bool {
        let prior = self.state.active().and_then(anchor_id);
        let dismissed = self.state.dismiss();
        if dismissed {
            self.exit_anchor = prior;
        }
        dismissed
    }

    pub(crate) fn nonmodal_primary_press(
        &mut self,
        frame: AnimationFrame<'_>,
        (x, y): (f32, f32),
    ) -> bool {
        if !self.visible || !self.state.is_persistent() {
            return false;
        }
        let Some(anchor) = self.state.active() else {
            return false;
        };
        let Some(layout) = frame.layout else {
            return false;
        };
        let contains = |id| {
            frame.dom.by_id(id).is_some_and(|node| {
                layout.nodes.get(node.index()).is_some_and(|geometry| {
                    geometry.bounds.contains(x, y) && geometry.clip.contains(x, y)
                })
            })
        };
        if contains(anchor) || contains(popup_id(anchor)) {
            return false;
        }
        self.dismiss()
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
        if self.viewport == next {
            return false;
        }
        self.viewport = next;
        self.invalidate_layout();
        self.visible
    }

    fn viewport_rect(&self) -> Rect {
        Rect {
            x: 0.,
            y: 0.,
            width: self.viewport[0],
            height: self.viewport[1],
        }
    }

    pub(crate) fn frame(
        &mut self,
        frame: &AnimationFrame<'_>,
        input: FrameInput<'_>,
    ) -> InputAnimationUpdate {
        if !self.visible {
            return InputAnimationUpdate::default();
        }
        let rect = |id: &str| {
            let id = frame.dom.by_id(id)?;
            let layout = frame.layout?;
            let geometry = layout.nodes.get(id.index())?;
            let bounds = geometry.bounds;
            (bounds.width > 0. && bounds.height > 0.).then_some(bounds)
        };
        let mut rebuild = false;
        if frame.layout.is_some() {
            let anchors = ANCHORS.map(rect);
            rebuild |= anchors != self.anchors && self.state.active().is_some();
            self.anchors = anchors;
            self.popup = self
                .state
                .active()
                .and_then(|anchor| rect(popup_id(anchor)));
        }
        let automatic = |anchor: &&str| !self.persistent_mode || *anchor != RICH;
        let hover = input
            .pointer
            .and_then(|point| self.anchor_at(point))
            .filter(automatic);
        let focus = input
            .focused
            .filter(|key| ANCHORS.contains(key))
            .filter(automatic);
        let touch_anchor = input.touch.and_then(|contact| {
            let dx = contact.position.0 - contact.origin.0;
            let dy = contact.position.1 - contact.origin.1;
            if dx * dx + dy * dy <= 64. {
                self.anchor_at(contact.origin)
            } else {
                None
            }
        });
        let persistent_hold = input
            .touch
            .filter(|_| self.persistent_mode && touch_anchor == Some(RICH))
            .and_then(|contact| frame.now_ms.zip(contact.started_ms))
            .map(|(now, start)| now - start)
            .filter(|elapsed| elapsed.is_finite())
            .map(|elapsed| elapsed >= PERSISTENT_TOUCH_HOLD_MS);
        let active_rect = self.state.active().and_then(|key| self.anchor_rect(key));
        let popup_active = self.measured_size.is_some()
            && self.popup.is_some_and(|popup| {
                input.focused == Some(ACTION)
                    || input.pointer.is_some_and(|point| {
                        popup.contains(point.0, point.1)
                            || active_rect.is_some_and(|anchor| gap_contains(anchor, popup, point))
                    })
            });
        let previous = self.state.active().and_then(anchor_id);
        let update = self.state.update(TooltipInput {
            now_ms: frame.now_ms,
            hovered_anchor: hover,
            focused_anchor: focus,
            popup_active,
            touching: input.touch.is_some(),
            touch_anchor: touch_anchor.filter(automatic),
            touch_started_ms: input.touch.and_then(|contact| contact.started_ms),
            touch_cancelled: input.touch_cancelled,
        });
        let current = self.state.active().and_then(anchor_id);
        if update.changed {
            if let Some(anchor) = current {
                let prior_owner = previous.or(self.exit_anchor.take());
                if prior_owner != Some(anchor) {
                    self.popup = None;
                    self.measured_size = None;
                    self.motion = TooltipMotion::default();
                }
            } else {
                self.exit_anchor = previous;
            }
            rebuild = true;
        } else if current.is_some() {
            if let Some(bounds) = self.popup {
                let size = (bounds.width, bounds.height);
                if self.measured_size != Some(size) {
                    self.measured_size = Some(size);
                    rebuild = true;
                }
            }
        }
        let motion_update = self.motion.advance(frame, current.is_some());
        if current.is_none() && self.exit_anchor.is_some() && self.motion.opacity() == 0. {
            self.exit_anchor = None;
            self.popup = None;
            self.measured_size = None;
            rebuild = true;
        }
        InputAnimationUpdate {
            animation: AnimationUpdate {
                rebuild,
                request_next: motion_update.request_next
                    || update.request_next
                    || persistent_hold == Some(false)
                    || self.anchors.iter().all(Option::is_none)
                    || (self.state.active().is_some() && self.measured_size.is_none()),
            },
            suppress_touch_activation: update.suppress_touch_activation
                || persistent_hold == Some(true),
        }
    }

    fn anchor_rect(&self, key: &str) -> Option<Rect> {
        let index = ANCHORS.iter().position(|anchor| *anchor == key)?;
        self.anchors[index]
    }

    fn anchor_at(&self, point: (f32, f32)) -> Option<&'static str> {
        ANCHORS
            .into_iter()
            .zip(self.anchors)
            .find_map(|(name, rect)| {
                rect.filter(|bounds| bounds.contains(point.0, point.1))
                    .map(|_| name)
            })
    }

    fn placement(&self, anchor: &str) -> Option<TooltipPlacement> {
        let interactive = anchor == RICH;
        let visible_height = if interactive { ACTION_TARGET } else { 24. };
        surface_material::place_tooltip(
            self.anchor_rect(anchor)?,
            self.measured_size?,
            self.viewport_rect(),
            preferred_side(anchor),
        )
        .filter(|placed| {
            placed.bounds.height >= visible_height
                && (!interactive || placed.bounds.width >= ACTION_TARGET)
        })
    }

    pub(crate) fn update(&mut self, event: TooltipEvent) {
        match event {
            TooltipEvent::Show => self.visible = true,
            TooltipEvent::Back => self.leave(),
            TooltipEvent::Top(top) => {
                self.top = top;
                self.invalidate_layout();
            }
            TooltipEvent::Alignment(alignment) => {
                self.alignment = alignment;
                self.invalidate_layout();
            }
            TooltipEvent::Direction => {
                self.rtl = !self.rtl;
                self.invalidate_layout();
            }
            TooltipEvent::TextScale => {
                self.large_text = !self.large_text;
                self.invalidate_layout();
            }
            TooltipEvent::Caret => {
                self.caret = !self.caret;
                self.measured_size = None;
                if self.exit_anchor.take().is_some() {
                    self.motion = TooltipMotion::default();
                }
            }
            TooltipEvent::Persistence => {
                self.persistent_mode = !self.persistent_mode;
                if self.state.active() == Some(RICH) {
                    self.dismiss();
                }
            }
            TooltipEvent::Copy => {
                self.copies += 1;
            }
            TooltipEvent::OpenRich => {
                let prior_owner = self
                    .state
                    .active()
                    .and_then(anchor_id)
                    .or(self.exit_anchor.take());
                if self.persistent_mode {
                    self.state.activate_persistent(RICH);
                } else {
                    self.state.activate(RICH);
                }
                if prior_owner != Some(RICH) {
                    self.popup = None;
                    self.measured_size = None;
                    self.motion = TooltipMotion::default();
                }
            }
            TooltipEvent::Action => {
                self.actions += 1;
                self.dismiss();
            }
            TooltipEvent::Body => {
                self.body_actions += 1;
                if !self.state.is_persistent() {
                    self.dismiss();
                }
            }
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "提示泡泡",
                ButtonKind::Outlined,
                false,
                app(TooltipEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        let mut anchors = self.triggers(theme);
        let popup = self.popup(theme);
        anchors.extend(popup);
        let mut children = Vec::new();
        let settings = self.settings(theme, dark);
        let spacer = View::new(Node::new(Role::Group, "").styled(Style::column().grow(1.)));
        if self.top {
            children.extend(anchors);
            children.push(settings);
            children.push(spacer);
        } else {
            children.push(settings);
            children.push(spacer);
            children.extend(anchors);
        }
        View::new(
            Node::new(Role::Window, "提示泡泡")
                .id("tooltip-demo-page")
                .styled(
                    Style::column()
                        .height(Length::Percent(1.))
                        .padding(8.)
                        .gap(8.)
                        .background(theme.colors.surface),
                ),
        )
        .children(children)
    }

    fn triggers(&self, theme: &Theme) -> Vec<View<Message>> {
        let side = match self.alignment {
            TooltipAlignment::Center => Align::Center,
            TooltipAlignment::Start => Align::Start,
            TooltipAlignment::End => Align::End,
        };
        let mut row = Node::new(Role::Group, "")
            .id("tooltip-demo-anchor-row")
            .styled(Style::row().align(Align::Center).justify(side).gap(8.));
        if self.rtl {
            row = row.reverse_row();
        }
        vec![View::new(row).children([
            theme
                .tonal_button(PLAIN, "複製", app(TooltipEvent::Copy))
                .described_by(PLAIN_POPUP)
                .accessible_activation(),
            theme
                .tonal_button(RICH, "分享", app(TooltipEvent::OpenRich))
                .disclosure_expanded(
                    self.state.active() == Some(RICH) && self.placement(RICH).is_some(),
                )
                .accessible_activation(),
        ])]
    }

    fn settings(&self, theme: &Theme, dark: bool) -> View<Message> {
        use TooltipAlignment::{Center, End, Start};
        let control = |id, label, selected, event| {
            theme
                .segmented_button(id, label, choice(selected), app(event))
                .accessible_activation()
        };
        View::new(Node::new(Role::Group, "提示設定").styled(Style::column().gap(6.))).children([
            theme.row([
                theme
                    .tonal_button(BACK, "返回", app(TooltipEvent::Back))
                    .restore_focus_on_removal(SHOW)
                    .accessible_activation(),
                theme.switch("theme", "深色", choice(dark), Message::Theme),
                control(
                    "tooltip-demo-rtl",
                    "右至左",
                    self.rtl,
                    TooltipEvent::Direction,
                ),
                control(
                    "tooltip-demo-scale",
                    "大字",
                    self.large_text,
                    TooltipEvent::TextScale,
                ),
            ]),
            theme.row([
                control(
                    "tooltip-demo-top",
                    "頂端",
                    self.top,
                    TooltipEvent::Top(true),
                ),
                control(
                    "tooltip-demo-bottom",
                    "底端",
                    !self.top,
                    TooltipEvent::Top(false),
                ),
                control(
                    "tooltip-demo-start",
                    "起側",
                    self.alignment == Start,
                    TooltipEvent::Alignment(Start),
                ),
                control(
                    "tooltip-demo-center",
                    "置中",
                    self.alignment == Center,
                    TooltipEvent::Alignment(Center),
                ),
                control(
                    "tooltip-demo-end",
                    "末側",
                    self.alignment == End,
                    TooltipEvent::Alignment(End),
                ),
            ]),
            theme.row([
                theme.switch(
                    "tooltip-demo-caret",
                    "指向標記",
                    choice(self.caret),
                    app(TooltipEvent::Caret),
                ),
                theme
                    .tonal_button(
                        "tooltip-demo-body-action",
                        "查看項目",
                        app(TooltipEvent::Body),
                    )
                    .accessible_activation(),
            ]),
            theme.switch(
                "tooltip-demo-persistent",
                "保持詳細提示",
                choice(self.persistent_mode),
                app(TooltipEvent::Persistence),
            ),
            theme.text(
                "tooltip-demo-status",
                format!(
                    "複製 {} 次，選項 {} 次，查看 {} 次",
                    self.copies, self.actions, self.body_actions
                ),
            ),
        ])
    }

    fn popup(&self, theme: &Theme) -> Option<View<Message>> {
        let active = self.state.active();
        let anchor = active.or(self.exit_anchor)?;
        let open = active.is_some();
        let rich = anchor == RICH;
        let options = TooltipOptions {
            id: popup_id(anchor),
            text: if rich { RICH_TEXT } else { PLAIN_TEXT },
            title: rich.then_some(RICH_TITLE),
            anchor: self.anchor_rect(anchor)?,
            viewport: self.viewport_rect(),
            preferred: preferred_side(anchor),
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            caret: self.caret,
            restore_focus_to: anchor,
            measured_size: self.measured_size,
        };
        if rich {
            theme.rich_tooltip_with_motion(
                options,
                Some(self.rich_action(theme)),
                open,
                &self.motion,
            )
        } else {
            theme.plain_tooltip_with_motion(options, open, &self.motion)
        }
    }

    fn rich_action(&self, theme: &Theme) -> View<Message> {
        let text = "查看選項";
        let ink = theme.colors.primary;
        let mut button = Style::row()
            .align(Align::Center)
            .justify(if self.rtl { Align::End } else { Align::Start })
            .corners(shape::FULL)
            .state_layer(ink);
        button.min_height = ACTION_TARGET;
        button.min_width = ACTION_TARGET;
        let label = View::new(
            Node::new(Role::Text, "")
                .id(format!("{ACTION}-label"))
                .text(text)
                .styled(
                    Style::column()
                        .foreground(ink)
                        .with_text_style(typography::LABEL_LARGE),
                ),
        )
        .without_interaction(None);
        let ring = View::new(
            Node::new(Role::Group, "")
                .styled(
                    Style::column()
                        .absolute(Insets::all(-5.))
                        .corners(shape::FULL),
                )
                .focus_outline_from_parent()
                .focus_outline_width(3.)
                .focus_color(theme.colors.secondary),
        )
        .without_interaction(None);
        View::new(
            Node::new(Role::Button, text)
                .id(ACTION)
                .styled(button)
                .state_layer_alphas(20, 26, 26)
                .focus_color(Color::TRANSPARENT),
        )
        .children([label, ring])
        .on_press(app(TooltipEvent::Action))
        .accessible_activation()
        .focus_on_pointer_release()
        .protect_composition_on_press()
        .suppress_repeated_activation()
        .cursor(CursorStyle::Pointer)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        let motion_target_open = self.state.active().is_some();
        let motion_owner = self.state.active().or(self.exit_anchor);
        let placement = self
            .state
            .active()
            .and_then(|anchor| self.placement(anchor));
        serde_json::json!({
            "active": self.state.active(),
            "persistent_mode": self.persistent_mode,
            "persistent": self.state.is_persistent(),
            "shown": placement.is_some(),
            "side": placement.map(|value| match value.side {
                TooltipSide::Above => "above", TooltipSide::Below => "below",
            }),
            "top": self.top, "rtl": self.rtl, "text_scale": self.text_scale(), "caret": self.caret,
            "copies": self.copies, "actions": self.actions, "body_actions": self.body_actions,
            "exiting": self.exit_anchor.is_some(), "motion_target_open": motion_target_open,
            "motion_owner": motion_owner, "retiring_owner": self.exit_anchor,
            "motion_scale": self.motion.scale(),
            "motion_opacity": self.motion.opacity(),
            "plain_surface": theme.colors.inverse_surface, "rich_surface": theme.colors.surface_container,
        })
    }
}

fn preferred_side(anchor: &str) -> TooltipSide {
    if anchor == RICH {
        TooltipSide::Below
    } else {
        TooltipSide::Above
    }
}

pub(crate) fn gap_contains(anchor: Rect, popup: Rect, (x, y): (f32, f32)) -> bool {
    let left = anchor.x.max(popup.x);
    let right = (anchor.x + anchor.width).min(popup.x + popup.width);
    let above = popup.y + popup.height <= anchor.y && y >= popup.y + popup.height && y <= anchor.y;
    let below =
        anchor.y + anchor.height <= popup.y && y >= anchor.y + anchor.height && y <= popup.y;
    x >= left && x <= right && (above || below)
}

fn popup_id(anchor: &str) -> &'static str {
    match anchor {
        RICH => RICH_POPUP,
        _ => PLAIN_POPUP,
    }
}

fn anchor_id(anchor: &str) -> Option<&'static str> {
    match anchor {
        PLAIN => Some(PLAIN),
        RICH => Some(RICH),
        _ => None,
    }
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}

fn app(event: TooltipEvent) -> Message {
    Message::Tooltip(event)
}
