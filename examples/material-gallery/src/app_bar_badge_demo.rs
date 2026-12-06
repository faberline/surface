use surface::{Length, Node, Role, Style};
use surface_app::View;
use surface_material::{
    shape::LayoutDirection, AppBarContent, AppBarKind, AppBarOptions, BadgeContent,
    BadgedAnchorOptions, ButtonKind, ChoiceState, IconButtonKind, IconButtonOptions,
    IconButtonShape, IconButtonSize, IconButtonWidth, MaterialIcon, Theme,
};

use crate::{rail_icons, scroll_field_demo::control_row, Message};

pub(crate) const SECTION: usize = 1;
const SHOW: &str = "app-bar-badge-demo-show";
const BACK: &str = "app-bar-badge-demo-back";
const BAR: &str = "app-bar-badge-demo-bar";
const INBOX: &str = "app-bar-badge-demo-inbox";
const ACTIVITY: &str = "app-bar-badge-demo-activity";
const THEME: &str = "app-bar-badge-demo-theme";
const RTL: &str = "app-bar-badge-demo-rtl";
const LARGE: &str = "app-bar-badge-demo-large";
const RESET: &str = "app-bar-badge-demo-reset";
const COUNT_CLEARANCE_DP: f32 = 48.;

#[derive(Clone)]
pub enum AppBarBadgeEvent {
    Show,
    Back,
    ToggleDirection,
    ToggleLargeText,
    AcknowledgeInbox,
    AcknowledgeActivity,
    Reset,
}

pub(crate) struct AppBarBadgeDemo {
    visible: bool,
    rtl: bool,
    large_text: bool,
    inbox_pending: bool,
    activity_pending: bool,
    inbox_acks: usize,
    activity_acks: usize,
}

impl Default for AppBarBadgeDemo {
    fn default() -> Self {
        Self {
            visible: false,
            rtl: false,
            large_text: false,
            inbox_pending: true,
            activity_pending: true,
            inbox_acks: 0,
            activity_acks: 0,
        }
    }
}

impl AppBarBadgeDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "應用列通知徽章",
                ButtonKind::Outlined,
                false,
                app(AppBarBadgeEvent::Show),
            )
            .restore_focus_on_removal(ACTIVITY)
            .accessible_activation()
    }

    pub(crate) fn update(&mut self, event: AppBarBadgeEvent) {
        match event {
            AppBarBadgeEvent::Show => {
                self.visible = true;
                self.inbox_pending = true;
                self.activity_pending = true;
                self.inbox_acks = 0;
                self.activity_acks = 0;
            }
            AppBarBadgeEvent::Back => self.leave(),
            AppBarBadgeEvent::ToggleDirection => self.rtl = !self.rtl,
            AppBarBadgeEvent::ToggleLargeText => self.large_text = !self.large_text,
            AppBarBadgeEvent::AcknowledgeInbox if self.inbox_pending => {
                self.inbox_pending = false;
                self.inbox_acks += 1;
            }
            AppBarBadgeEvent::AcknowledgeActivity if self.activity_pending => {
                self.activity_pending = false;
                self.activity_acks += 1;
            }
            AppBarBadgeEvent::AcknowledgeInbox | AppBarBadgeEvent::AcknowledgeActivity => {}
            AppBarBadgeEvent::Reset => {
                self.inbox_pending = true;
                self.activity_pending = true;
            }
        }
    }

    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        let direction = self.direction();
        let app_bar = theme.app_bar(
            AppBarOptions {
                id: BAR,
                title: "通知",
                subtitle: None,
                kind: AppBarKind::Small,
                direction,
                collapse: 0.,
                scrolled: false,
            },
            self.bar_content(theme, direction),
        );
        let controls = control_row(vec![
            theme
                .tonal_button(BACK, "返回", app(AppBarBadgeEvent::Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme.switch(
                THEME,
                "深色",
                ChoiceState {
                    selected: dark,
                    disabled: false,
                },
                Message::Theme,
            ),
            theme
                .segmented_button(
                    RTL,
                    "右至左",
                    ChoiceState {
                        selected: self.rtl,
                        disabled: false,
                    },
                    app(AppBarBadgeEvent::ToggleDirection),
                )
                .accessible_activation(),
            theme
                .segmented_button(
                    LARGE,
                    "大字",
                    ChoiceState {
                        selected: self.large_text,
                        disabled: false,
                    },
                    app(AppBarBadgeEvent::ToggleLargeText),
                )
                .accessible_activation(),
            theme
                .tonal_button(RESET, "重設徽章", app(AppBarBadgeEvent::Reset))
                .accessible_activation(),
        ]);
        View::new(
            Node::new(Role::Window, "應用列通知徽章")
                .id("app-bar-badge-demo-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .background(theme.colors.surface),
                ),
        )
        .children([app_bar, controls])
    }

    fn direction(&self) -> LayoutDirection {
        if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        }
    }

    fn bar_content(&self, theme: &Theme, direction: LayoutDirection) -> AppBarContent<Message> {
        let inbox_name = self.inbox_name();
        let activity_name = self.activity_name();
        let inbox = theme
            .icon_button_with_options(
                IconButtonOptions {
                    id: INBOX,
                    name: &inbox_name,
                    description: None,
                    kind: IconButtonKind::Standard,
                    size: IconButtonSize::Small,
                    width: IconButtonWidth::Default,
                    shape: IconButtonShape::Round,
                    disabled: false,
                },
                MaterialIcon::Command(rail_icons::Destination::Inbox.icon()),
                app(AppBarBadgeEvent::AcknowledgeInbox),
            )
            .expect("valid Gallery icon button");
        let inbox = theme.badged_anchor(
            inbox,
            if self.inbox_pending {
                BadgeContent::Count(1234)
            } else {
                BadgeContent::Hidden
            },
            BadgedAnchorOptions {
                direction,
                top_inset: 12.,
                end_inset: 4.,
            },
        );
        let activity = theme
            .icon_button_with_options(
                IconButtonOptions {
                    id: ACTIVITY,
                    name: &activity_name,
                    description: None,
                    kind: IconButtonKind::Standard,
                    size: IconButtonSize::Small,
                    width: IconButtonWidth::Default,
                    shape: IconButtonShape::Round,
                    disabled: false,
                },
                MaterialIcon::Command(rail_icons::more()),
                app(AppBarBadgeEvent::AcknowledgeActivity),
            )
            .expect("valid Gallery icon button");
        let activity = theme.badged_anchor(
            activity,
            if self.activity_pending {
                BadgeContent::Dot
            } else {
                BadgeContent::Hidden
            },
            BadgedAnchorOptions {
                direction,
                top_inset: 12.,
                end_inset: 12.,
            },
        );
        // Reserve the trailing space used by the offset count at large text
        // sizes. The offset keeps most of the Inbox artwork visible.
        let count_clearance = View::new(
            Node::new(Role::Group, "")
                .id("app-bar-badge-demo-count-clearance")
                .styled(Style::row().width(Length::Px(COUNT_CLEARANCE_DP))),
        )
        .without_interaction(None);
        AppBarContent {
            leading: None,
            actions: vec![activity, inbox, count_clearance],
            search: None,
        }
    }

    fn inbox_name(&self) -> String {
        if self.inbox_pending {
            "收件匣，1,234 封未讀訊息".to_owned()
        } else {
            "收件匣".to_owned()
        }
    }

    fn activity_name(&self) -> String {
        if self.activity_pending {
            "最新活動，有新的通知".to_owned()
        } else {
            "最新活動".to_owned()
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        let rgba = |color: surface::Color| [color.0, color.1, color.2, color.3];
        serde_json::json!({
            "visible": self.visible,
            "rtl": self.rtl,
            "large_text": self.large_text,
            "text_scale": self.text_scale(),
            "inbox_pending": self.inbox_pending,
            "activity_pending": self.activity_pending,
            "inbox_acks": self.inbox_acks,
            "activity_acks": self.activity_acks,
            "inbox_name": self.inbox_name(),
            "activity_name": self.activity_name(),
            "count_input": 1234,
            "count_label": self.inbox_pending.then_some("999+"),
            "count_clearance_dp": COUNT_CLEARANCE_DP,
            "button_ids": [INBOX, ACTIVITY],
            "icon_ids": [format!("{INBOX}-icon"), format!("{ACTIVITY}-icon")],
            "error": rgba(theme.colors.error),
            "on_error": rgba(theme.colors.on_error),
            "on_surface_variant": rgba(theme.colors.on_surface_variant),
        })
    }
}

fn app(event: AppBarBadgeEvent) -> Message {
    Message::AppBarBadge(event)
}
