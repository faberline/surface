use surface::{Align, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, SystemContrastColors, View};
use surface_material::{
    adaptive::WindowWidthSizeClass, shape::LayoutDirection, BadgeContent, ChoiceState,
    FlexibleNavigationBarOptions, NavigationBarDestination, NavigationBarMotion,
    NavigationRailItem, Theme,
};

use crate::{flexible_navigation_bar_demo::icon, scroll_field_demo::control_row, Message};

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "navigation-badges-demo-show";
const BACK: &str = "navigation-badges-demo-back";
const BAR: &str = "navigation-badges-demo-bar";
const MAX_PREVIEW_WIDTH: f32 = 839.;
const DISABLED: usize = 4;
const IDS: [&str; 5] = [
    "navigation-badges-demo-home",
    "navigation-badges-demo-inbox",
    "navigation-badges-demo-updates",
    "navigation-badges-demo-explore",
    "navigation-badges-demo-settings",
];
const LABELS: [&str; 5] = ["首頁", "收件匣", "最新消息", "探索路線", "設定"];
const NAMES: [&str; 5] = [
    "首頁",
    "收件匣，1200 則未讀",
    "最新消息，有新內容",
    "探索路線，有新內容",
    "設定",
];
const COUNT: u32 = 1200;

#[derive(Clone)]
pub enum FlexibleNavigationBadgeDemoEvent {
    Show,
    Back,
    ToggleDirection,
    ToggleLargeText,
    Choose(usize),
}

pub(crate) struct FlexibleNavigationBadgeDemo {
    visible: bool,
    viewport_width: f32,
    rtl: bool,
    large_text: bool,
    selected: usize,
    activations: usize,
    acknowledged: [bool; IDS.len()],
    motion: NavigationBarMotion,
}

impl Default for FlexibleNavigationBadgeDemo {
    fn default() -> Self {
        Self {
            visible: false,
            viewport_width: 320.,
            rtl: false,
            large_text: false,
            selected: 1,
            activations: 0,
            acknowledged: [false; IDS.len()],
            motion: NavigationBarMotion::new(Some(IDS[1])),
        }
    }
}

impl FlexibleNavigationBadgeDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
    }

    pub(crate) fn viewport_changed(&mut self, width: f32) -> bool {
        let previous = self.preview_width();
        self.viewport_width = width;
        self.visible && previous != self.preview_width()
    }

    fn preview_width(&self) -> f32 {
        self.viewport_width.min(MAX_PREVIEW_WIDTH)
    }

    fn horizontal(&self) -> bool {
        WindowWidthSizeClass::from_dp(self.preview_width()) == Some(WindowWidthSizeClass::Medium)
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        if !self.visible {
            return AnimationUpdate::default();
        }
        self.motion.advance(frame, Some(IDS[self.selected]))
    }

    pub(crate) fn update(&mut self, event: FlexibleNavigationBadgeDemoEvent) {
        use FlexibleNavigationBadgeDemoEvent::*;
        match event {
            Show => {
                self.visible = true;
                self.motion = NavigationBarMotion::new(Some(IDS[self.selected]));
            }
            Back => self.leave(),
            ToggleDirection => self.rtl = !self.rtl,
            ToggleLargeText => self.large_text = !self.large_text,
            Choose(index) if index < IDS.len() && index != DISABLED => {
                self.selected = index;
                self.activations += 1;
                self.acknowledged[index] = true;
            }
            Choose(_) => {}
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "徽章導覽",
                surface_material::ButtonKind::Outlined,
                false,
                Message::FlexibleNavigationBadgeDemo(FlexibleNavigationBadgeDemoEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    fn badge(&self, index: usize) -> BadgeContent<'static> {
        if self.acknowledged[index] {
            return BadgeContent::Hidden;
        }
        match index {
            1 => BadgeContent::Count(COUNT),
            2 => BadgeContent::Dot,
            3 => BadgeContent::Label("新"),
            _ => BadgeContent::Hidden,
        }
    }

    fn accessible_name(&self, index: usize) -> &'static str {
        if self.acknowledged[index] {
            LABELS[index]
        } else {
            NAMES[index]
        }
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        colors: Option<SystemContrastColors>,
    ) -> View<Message> {
        use FlexibleNavigationBadgeDemoEvent::*;
        let event = Message::FlexibleNavigationBadgeDemo;
        let preview_width = self.preview_width();
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let options = FlexibleNavigationBarOptions {
            id: BAR,
            name: "導覽列徽章範例",
            available_width: preview_width,
            direction,
        };
        let items = (0..IDS.len()).map(|index| NavigationBarDestination {
            item: NavigationRailItem {
                id: IDS[index],
                label: LABELS[index],
                accessible_name: self.accessible_name(index),
                icon: icon(index, false),
                state: ChoiceState {
                    selected: self.selected == index,
                    disabled: index == DISABLED,
                },
                message: event(Choose(index)),
            },
            selected_icon: Some(icon(index, true)),
            badge: Some(self.badge(index)),
        });
        let bar = if self.horizontal() {
            theme.horizontal_flexible_navigation_bar_with_motion(
                options,
                items,
                colors,
                &self.motion,
            )
        } else {
            theme.flexible_navigation_bar_with_motion(options, items, colors, &self.motion)
        };
        let bar = bar.unwrap_or_else(|| {
            theme.text(
                "navigation-badges-demo-width-hint",
                "請將視窗加寬至 240 dp 以上。",
            )
        });

        let toggle = |id, label, selected, message| {
            theme
                .segmented_button(id, label, choice(selected), message)
                .accessible_activation()
        };
        let controls = control_row(vec![
            toggle("navigation-badges-demo-theme", "深色", dark, Message::Theme),
            toggle(
                "navigation-badges-demo-rtl",
                "右起",
                self.rtl,
                event(ToggleDirection),
            ),
            toggle(
                "navigation-badges-demo-large-text",
                "大字",
                self.large_text,
                event(ToggleLargeText),
            ),
        ]);
        let header = View::new(
            Node::new(Role::Group, "")
                .id("navigation-badges-demo-header")
                .styled(
                    Style::row()
                        .width(Length::Percent(1.))
                        .align(Align::Center)
                        .wrap(true)
                        .padding(16.)
                        .gap(12.),
                ),
        )
        .children([
            theme
                .tonal_button(BACK, "返回", event(Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme.heading("navigation-badges-demo-title", "導覽徽章"),
        ]);
        let controls = View::new(
            Node::new(Role::Group, "")
                .id("navigation-badges-demo-controls")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .padding(16.)
                        .gap(8.),
                ),
        )
        .children([
            controls,
            theme.text(
                "navigation-badges-demo-page",
                format!(
                    "目前頁面：{} · 已選取 {} 次",
                    LABELS[self.selected], self.activations
                ),
            ),
        ]);
        let spacer = View::new(
            Node::new(Role::Group, "")
                .id("navigation-badges-demo-spacer")
                .styled(Style::column().height(Length::Px(0.)).grow(1.)),
        );
        let bar_holder = View::new(
            Node::new(Role::Group, "")
                .id("navigation-badges-demo-bar-holder")
                .styled(
                    Style::row()
                        .width(Length::Percent(1.))
                        .justify(Align::Center)
                        .align(Align::End),
                ),
        )
        .children([bar]);

        View::new(
            Node::new(Role::Window, "Material gallery")
                .id("navigation-badges-demo")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .align(Align::Stretch)
                        .background(theme.colors.surface_container_low)
                        .foreground(theme.on_background)
                        .clip(true),
                ),
        )
        .children([header, controls, spacer, bar_holder])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        let width = self.preview_width();
        let badges = (0..IDS.len())
            .map(|index| match self.badge(index) {
                BadgeContent::Hidden => "hidden",
                BadgeContent::Dot => "dot",
                BadgeContent::Label(label) => label,
                BadgeContent::Count(_) => "999+",
            })
            .collect::<Vec<_>>();
        let names = (0..IDS.len())
            .map(|index| self.accessible_name(index))
            .collect::<Vec<_>>();
        serde_json::json!({
            "visible": self.visible,
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
            "preview_width": width,
            "horizontal": self.horizontal(),
            "count": IDS.len(),
            "unread_count": if self.acknowledged[1] { 0 } else { COUNT },
            "destinations": IDS,
            "accessible_names": names,
            "disabled": IDS[DISABLED],
            "selected": IDS[self.selected],
            "page": LABELS[self.selected],
            "activations": self.activations,
            "badges": badges,
            "dark": theme.is_dark,
            "error_color": theme.colors.error,
            "on_error_color": theme.colors.on_error,
        })
    }
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}
