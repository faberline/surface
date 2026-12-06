use surface::{Align, Length, Node, Rect, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, View};
use surface_material::{
    shape::LayoutDirection, BadgeBoundary, BadgeContent, BadgeMotion, BadgedAnchorOptions,
    BadgedNavigationBarItem, ChoiceState, IconButtonKind, IconButtonOptions, IconButtonShape,
    IconButtonSize, IconButtonWidth, MaterialIcon, NavigationBarIcon, Theme,
};

use crate::{rail_icons::Destination, Message};

pub(crate) const SECTION: usize = 3;
const INBOX: &str = "badge-inbox";
const SCROLL_OWNER: &str = "badge-scroll-owner";
const SHORT_LABEL_STATUS: &str = "本週新訊與提醒";
const PREVIEW_UNREAD_COUNT: u32 = 999;
const ICON_INSET: f32 = 12.;

#[derive(Clone, Copy, Default)]
pub enum BadgeMode {
    Hidden,
    #[default]
    Dot,
    Count,
    Label,
    MaterialLabel,
    MaterialLabelAcknowledged,
}

impl BadgeMode {
    #[cfg(target_arch = "wasm32")]
    fn key(self) -> &'static str {
        match self {
            Self::Hidden | Self::MaterialLabelAcknowledged => "hidden",
            Self::Dot => "dot",
            Self::Count => "count",
            Self::Label => "label",
            Self::MaterialLabel => "material-label",
        }
    }

    fn content(self, count: u32) -> BadgeContent<'static> {
        match self {
            Self::Hidden | Self::MaterialLabelAcknowledged => BadgeContent::Hidden,
            Self::Dot => BadgeContent::Dot,
            Self::Count => BadgeContent::Count(count),
            Self::Label => BadgeContent::Label("新"),
            Self::MaterialLabel => BadgeContent::localized_label(SHORT_LABEL_STATUS),
        }
    }
}

#[derive(Clone, Copy)]
pub enum BadgeEvent {
    Show(BadgeMode),
    Direction,
    Scale,
    ReceiveUnread,
    PressInbox,
    PressScrollOwner,
    SelectDestination(usize),
    ShowMotion,
    BackMotion,
    AcknowledgeMotion,
    ReopenMotion,
}

pub(crate) struct BadgeDemo {
    mode: BadgeMode,
    count: u32,
    presses: u32,
    scroll_presses: u32,
    scroll_unread: bool,
    selected: bool,
    nav: usize,
    navigation_unread: u32,
    rtl: bool,
    large_text: bool,
    motion_route: bool,
    motion_acknowledged: bool,
    motion: BadgeMotion,
    viewport: Rect,
}

impl Default for BadgeDemo {
    fn default() -> Self {
        Self {
            mode: BadgeMode::Dot,
            count: PREVIEW_UNREAD_COUNT,
            presses: 0,
            scroll_presses: 0,
            scroll_unread: true,
            selected: false,
            nav: 0,
            navigation_unread: PREVIEW_UNREAD_COUNT,
            rtl: false,
            large_text: false,
            motion_route: false,
            motion_acknowledged: false,
            motion: BadgeMotion::new(BadgeContent::Count(7)),
            viewport: Rect::new(0., 0., 960., 800.),
        }
    }
}

impl BadgeDemo {
    pub(crate) fn update(&mut self, event: BadgeEvent) {
        match event {
            BadgeEvent::Show(mode) => {
                if self.count == 0 && matches!(mode, BadgeMode::Count) {
                    self.count = PREVIEW_UNREAD_COUNT;
                }
                self.mode = mode;
            }
            BadgeEvent::Direction => self.rtl = !self.rtl,
            BadgeEvent::Scale => self.large_text = !self.large_text,
            BadgeEvent::ReceiveUnread => {
                self.count = self.count.saturating_add(1);
                self.navigation_unread = self.navigation_unread.saturating_add(1);
                self.scroll_unread = true;
                self.mode = BadgeMode::Count;
            }
            BadgeEvent::PressInbox => {
                self.count = 0;
                self.presses = self.presses.saturating_add(1);
                self.selected = !self.selected;
                self.mode = if matches!(
                    self.mode,
                    BadgeMode::MaterialLabel | BadgeMode::MaterialLabelAcknowledged
                ) {
                    BadgeMode::MaterialLabelAcknowledged
                } else {
                    BadgeMode::Hidden
                };
            }
            BadgeEvent::PressScrollOwner => {
                self.scroll_presses = self.scroll_presses.saturating_add(1);
                self.scroll_unread = false;
            }
            BadgeEvent::SelectDestination(index) => {
                self.nav = index;
                if index == 1 {
                    self.navigation_unread = 0;
                }
            }
            BadgeEvent::ShowMotion => {
                self.motion_route = true;
                self.motion_acknowledged = false;
            }
            BadgeEvent::BackMotion => self.motion_route = false,
            BadgeEvent::AcknowledgeMotion => self.motion_acknowledged = true,
            BadgeEvent::ReopenMotion => self.motion_acknowledged = false,
        }
    }

    pub(crate) fn motion_route(&self) -> bool {
        self.motion_route
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let changed = self.viewport.width != width || self.viewport.height != height;
        self.viewport = Rect::new(0., 0., width, height);
        changed
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        if !self.motion_route {
            return AnimationUpdate::default();
        }
        let content = if self.motion_acknowledged {
            BadgeContent::Hidden
        } else {
            BadgeContent::Count(7)
        };
        self.motion.advance(frame, content)
    }

    pub(crate) fn motion_view(&self, theme: &Theme, dark: bool) -> View<Message> {
        let name = if self.motion_acknowledged {
            "收件匣".to_owned()
        } else {
            "收件匣，7 則未讀".to_owned()
        };
        let anchor = theme
            .icon_button_with_options(
                IconButtonOptions {
                    id: "badge-motion-owner",
                    name: &name,
                    description: None,
                    kind: IconButtonKind::Tonal,
                    size: IconButtonSize::Small,
                    width: IconButtonWidth::Default,
                    shape: IconButtonShape::Round,
                    disabled: false,
                },
                MaterialIcon::Command(Destination::Inbox.icon()),
                Message::Badge(if self.motion_acknowledged {
                    BadgeEvent::ReopenMotion
                } else {
                    BadgeEvent::AcknowledgeMotion
                }),
            )
            .expect("valid Badge motion owner icon button")
            .accessible_activation();
        let animated = theme.badged_anchor_with_motion(
            anchor,
            "badge-motion-face",
            self.options(),
            self.viewport,
            &self.motion,
        );
        theme.card(
            "badge-motion-card",
            [
                theme.text("badge-motion-heading", "徽章淡出"),
                theme.text("badge-motion-help", "按 Enter 或點選收件匣來確認新訊息。"),
                animated,
                theme.row([theme
                    .switch(
                        "theme",
                        "深色模式",
                        ChoiceState {
                            selected: dark,
                            disabled: false,
                        },
                        Message::Theme,
                    )
                    .accessible_activation()]),
                theme.row([theme
                    .tonal_button(
                        "badge-motion-direction",
                        if self.rtl {
                            "由左至右"
                        } else {
                            "由右至左"
                        },
                        Message::Badge(BadgeEvent::Direction),
                    )
                    .accessible_activation()]),
                theme.row([theme
                    .tonal_button(
                        "badge-motion-scale",
                        if self.large_text {
                            "一般文字"
                        } else {
                            "放大文字"
                        },
                        Message::Badge(BadgeEvent::Scale),
                    )
                    .accessible_activation()]),
                theme.row([theme
                    .tonal_button(
                        "badge-motion-reopen",
                        "重新顯示",
                        Message::Badge(BadgeEvent::ReopenMotion),
                    )
                    .accessible_activation()]),
                theme.row([theme
                    .tonal_button(
                        "badge-motion-back",
                        "返回",
                        Message::Badge(BadgeEvent::BackMotion),
                    )
                    .restore_focus_on_removal("badge-motion-demo-show")
                    .accessible_activation()]),
            ],
        )
    }

    pub(crate) fn large_text(&self) -> bool {
        self.large_text
    }

    fn direction(&self) -> LayoutDirection {
        if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        }
    }

    fn options(&self) -> BadgedAnchorOptions {
        BadgedAnchorOptions {
            direction: self.direction(),
            top_inset: ICON_INSET,
            end_inset: ICON_INSET,
        }
    }

    fn inbox(&self, theme: &Theme) -> View<Message> {
        let name = match self.mode {
            BadgeMode::Hidden | BadgeMode::MaterialLabelAcknowledged => "收件匣".to_owned(),
            BadgeMode::Dot | BadgeMode::Label => "收件匣，有新訊息".to_owned(),
            BadgeMode::Count => format!("收件匣，{} 則未讀", self.count),
            BadgeMode::MaterialLabel => format!("收件匣，{SHORT_LABEL_STATUS}"),
        };
        let button = if matches!(
            self.mode,
            BadgeMode::MaterialLabel | BadgeMode::MaterialLabelAcknowledged
        ) {
            theme
                .icon_button_with_options(
                    IconButtonOptions {
                        id: INBOX,
                        name: &name,
                        description: None,
                        kind: IconButtonKind::Tonal,
                        size: IconButtonSize::Small,
                        width: IconButtonWidth::Default,
                        shape: IconButtonShape::Round,
                        disabled: false,
                    },
                    MaterialIcon::Toggle {
                        checked: self.selected,
                        off: Destination::Inbox.icon(),
                        on: Destination::Inbox.icon(),
                    },
                    Message::Badge(BadgeEvent::PressInbox),
                )
                .expect("valid Badge short-label owner icon button")
        } else {
            theme.icon_button(
                INBOX,
                &name,
                "信",
                IconButtonKind::Tonal,
                Some(self.selected),
                false,
                Message::Badge(BadgeEvent::PressInbox),
            )
        }
        .accessible_activation();
        View::new(
            Node::new(Role::Group, "")
                .id("badge-anchor-surface")
                .styled(
                    Style::row()
                        .height(Length::Px(84.))
                        .align(Align::Center)
                        .justify(Align::Center),
                ),
        )
        .children([theme.badged_anchor(
            button,
            self.mode.content(self.count),
            self.options(),
        )])
    }

    fn navigation(&self, theme: &Theme) -> View<Message> {
        let (inbox, inbox_badge) = if self.navigation_unread == 0 {
            ("收件匣".to_owned(), BadgeContent::Hidden)
        } else {
            (
                format!("收件匣，{} 則未讀", self.navigation_unread),
                BadgeContent::Count(self.navigation_unread),
            )
        };
        let items = [
            (
                "badge-nav-0",
                "首頁",
                "首頁",
                Destination::Home,
                BadgeContent::Hidden,
            ),
            (
                "badge-nav-1",
                "收件匣",
                inbox.as_str(),
                Destination::Inbox,
                inbox_badge,
            ),
            (
                "badge-nav-2",
                "封存",
                "封存，有新訊息",
                Destination::Archive,
                BadgeContent::Dot,
            ),
        ];
        theme.navigation_bar_with_direction(
            "badge-navigation",
            "徽章導覽",
            self.direction(),
            items.into_iter().enumerate().map(
                |(index, (id, label, accessible_name, icon, badge))| {
                    theme.navigation_bar_item_with_badge_clearance(
                        BadgedNavigationBarItem {
                            id,
                            label,
                            accessible_name,
                            icon: NavigationBarIcon::Vector(icon.icon()),
                            badge,
                            state: ChoiceState {
                                selected: self.nav == index,
                                disabled: index == 2,
                            },
                            direction: self.direction(),
                            message: Message::Badge(BadgeEvent::SelectDestination(index)),
                        },
                        BadgeBoundary::Owner,
                    )
                },
            ),
        )
    }

    fn scroll_fixture(&self, theme: &Theme) -> View<Message> {
        let (name, badge) = if self.scroll_unread {
            ("收件匣，1200 則未讀", BadgeContent::Count(1200))
        } else {
            ("收件匣", BadgeContent::Hidden)
        };
        let owner = theme
            .icon_button(
                SCROLL_OWNER,
                name,
                "信",
                IconButtonKind::Tonal,
                None,
                false,
                Message::Badge(BadgeEvent::PressScrollOwner),
            )
            .accessible_activation()
            .accessibility_scroll_into_view();
        let owner = theme.badged_anchor_with_clearance(
            owner,
            SCROLL_OWNER,
            badge,
            self.options(),
            BadgeBoundary::Clip,
        );
        let mut edge = Style::row().height(Length::Px(48.)).justify(if self.rtl {
            Align::Start
        } else {
            Align::End
        });
        edge.min_height = 48.;
        let edge = View::new(Node::new(Role::Group, "").styled(edge)).children([owner]);
        let mut content = Style::column().padding(16.).gap(24.);
        content.min_height = 220.;
        let content = View::new(Node::new(Role::Group, "").styled(content)).children([
            theme.text("badge-scroll-recent", "近期訊息"),
            theme.text("badge-scroll-older", "較早的訊息"),
        ]);
        let mut viewport = Style::column()
            .height(Length::Px(112.))
            .clip(true)
            .background(theme.colors.surface_container_high);
        viewport.min_height = 112.;
        View::new(
            Node::new(Role::Group, "訊息清單")
                .id("badge-scroll")
                .styled(viewport),
        )
        .children([edge, content])
        .accessibility_scroll_pages()
    }

    pub(crate) fn card(&self, theme: &Theme) -> View<Message> {
        let change = |id, label, event| {
            theme
                .tonal_button(id, label, Message::Badge(event))
                .accessible_activation()
        };
        theme.card(
            "badge-card",
            [
                theme.text("badge-heading", "徽章"),
                change("badge-motion-demo-show", "徽章淡出", BadgeEvent::ShowMotion),
                theme.row([
                    theme.badge("badge-standalone-dot", "有新訊息", None),
                    theme.badge("badge-standalone-label", "有新內容", Some("新")),
                ]),
                theme.row([
                    change("badge-show-dot", "圓點", BadgeEvent::Show(BadgeMode::Dot)),
                    change(
                        "badge-show-count",
                        "數量",
                        BadgeEvent::Show(BadgeMode::Count),
                    ),
                    change(
                        "badge-show-label",
                        "短標籤",
                        BadgeEvent::Show(BadgeMode::Label),
                    ),
                    change(
                        "badge-show-hidden",
                        "隱藏",
                        BadgeEvent::Show(BadgeMode::Hidden),
                    ),
                ]),
                theme.row([
                    change("badge-add-unread", "新增未讀", BadgeEvent::ReceiveUnread),
                    change(
                        "badge-direction",
                        if self.rtl {
                            "由左至右"
                        } else {
                            "由右至左"
                        },
                        BadgeEvent::Direction,
                    ),
                    change(
                        "badge-scale",
                        if self.large_text {
                            "一般文字"
                        } else {
                            "放大文字"
                        },
                        BadgeEvent::Scale,
                    ),
                ]),
                self.inbox(theme),
                self.navigation(theme),
                self.scroll_fixture(theme),
                change(
                    "badge-show-material-label",
                    "四字標籤",
                    BadgeEvent::Show(BadgeMode::MaterialLabel),
                ),
            ],
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, text_scale: f32, theme: &Theme) -> serde_json::Value {
        serde_json::json!({
            "kind": self.mode.key(),
            "count": self.count,
            "presses": self.presses,
            "scroll_presses": self.scroll_presses,
            "selected": self.selected,
            "nav": self.nav,
            "navigation_unread": self.navigation_unread,
            "rtl": self.rtl,
            "text_scale": text_scale,
            "error": theme.colors.error,
            "on_error": theme.colors.on_error,
        })
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect_motion(&self) -> serde_json::Value {
        serde_json::json!({
            "visible": self.motion_route,
            "acknowledged": self.motion_acknowledged,
            "opacity": self.motion.opacity(),
            "owner": "badge-motion-owner",
            "badge": "badge-motion-face",
            "name": if self.motion_acknowledged { "收件匣" } else { "收件匣，7 則未讀" },
        })
    }
}
