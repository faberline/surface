use surface::{Align, Corners, Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::View;
use surface_material::{
    motion::{MotionScheme, MotionSpeed, MotionTrack},
    typography, ButtonKind, Theme,
};

use crate::Message;

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "motion-springs-demo-show";
const BACK: &str = "motion-springs-demo-back";

#[derive(Clone)]
pub enum MotionSpringsDemoEvent {
    Show,
    Back,
    ToggleDirection,
    ToggleLargeText,
    ToggleScheme,
    NextSpeed,
    ToggleSample,
}

pub(crate) struct MotionSpringsDemo {
    visible: bool,
    rtl: bool,
    large_text: bool,
    scheme: MotionScheme,
    speed: MotionSpeed,
    expanded: bool,
    changes: usize,
}

impl Default for MotionSpringsDemo {
    fn default() -> Self {
        Self {
            visible: false,
            rtl: false,
            large_text: false,
            scheme: MotionScheme::Standard,
            speed: MotionSpeed::Default,
            expanded: false,
            changes: 0,
        }
    }
}

impl MotionSpringsDemo {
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

    pub(crate) fn update(&mut self, event: MotionSpringsDemoEvent) {
        use MotionSpringsDemoEvent::*;
        match event {
            Show => self.visible = true,
            Back => self.leave(),
            ToggleDirection => self.rtl = !self.rtl,
            ToggleLargeText => self.large_text = !self.large_text,
            ToggleScheme => {
                self.scheme = match self.scheme {
                    MotionScheme::Standard => MotionScheme::Expressive,
                    MotionScheme::Expressive => MotionScheme::Standard,
                }
            }
            NextSpeed => {
                self.speed = match self.speed {
                    MotionSpeed::Fast => MotionSpeed::Default,
                    MotionSpeed::Default => MotionSpeed::Slow,
                    MotionSpeed::Slow => MotionSpeed::Fast,
                }
            }
            ToggleSample => {
                self.expanded = !self.expanded;
                self.changes += 1;
            }
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "動態彈簧",
                ButtonKind::Outlined,
                false,
                Message::MotionSpringsDemo(MotionSpringsDemoEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        use MotionSpringsDemoEvent::*;
        let event = Message::MotionSpringsDemo;
        let control = |id: &str, label: &str, selected: bool, message: Message| {
            let mut style = Style::row()
                .align(Align::Center)
                .justify(Align::Center)
                .padding(8.)
                .corners(Corners::all(24.))
                .background(if selected {
                    theme.colors.secondary_container
                } else {
                    theme.colors.surface_container
                })
                .foreground(if selected {
                    theme.colors.on_secondary_container
                } else {
                    theme.colors.on_surface
                })
                .with_text_style(typography::LABEL_LARGE);
            style.min_width = 48.;
            style.min_height = 48.;
            View::new(
                Node::new(Role::Button, label)
                    .id(id)
                    .selected(selected)
                    .text(label)
                    .text_scaling(TextScaling::Expand)
                    .focus_color(theme.colors.secondary)
                    .focus_outline_width(3.)
                    .styled(style),
            )
            .on_press(message)
            .accessible_activation()
        };
        let setting = |id, label, selected, action| control(id, label, selected, event(action));
        let control_node = Node::new(Role::Group, "設定")
            .id("motion-springs-demo-controls")
            .styled(
                Style::row()
                    .width(Length::Percent(1.))
                    .gap(8.)
                    .wrap(true)
                    .align(Align::Center),
            );
        let controls = View::new(if self.rtl {
            control_node.reverse_row()
        } else {
            control_node
        })
        .children([
            control(BACK, "返回", false, event(Back)).restore_focus_on_removal(SHOW),
            control("motion-springs-demo-theme", "深色", dark, Message::Theme),
            setting("motion-springs-demo-rtl", "右起", self.rtl, ToggleDirection),
            setting(
                "motion-springs-demo-large-text",
                "大字",
                self.large_text,
                ToggleLargeText,
            ),
            setting(
                "motion-springs-demo-scheme",
                "表現",
                self.scheme == MotionScheme::Expressive,
                ToggleScheme,
            ),
            control(
                "motion-springs-demo-speed",
                speed_label(self.speed),
                false,
                event(NextSpeed),
            ),
        ]);
        let spring = self.scheme.spring(MotionTrack::Spatial, self.speed);
        let mut sample_style = Style::column()
            .width(Length::Percent(1.))
            .align(Align::Center)
            .justify(Align::Center)
            .padding(12.)
            .corners(Corners::all(if self.expanded { 8. } else { 28. }))
            .background(theme.colors.secondary_container)
            .foreground(theme.colors.on_secondary_container)
            .with_text_style(typography::TITLE_MEDIUM);
        sample_style.min_height = 64.;
        sample_style.max_width = Length::Px(220.);
        let sample_node = Node::new(Role::Checkbox, "動態形狀")
            .id("motion-springs-demo-sample")
            .checked(self.expanded)
            .text("動態形狀")
            .text_scaling(TextScaling::Expand)
            .focus_color(theme.colors.secondary)
            .focus_outline_width(3.)
            .styled(sample_style);
        let sample = View::new(
            spring
                .interaction_corners(sample_node)
                .expect("spatial preset"),
        )
        .on_press(event(ToggleSample))
        .accessible_activation();
        let summary = theme.text(
            "motion-springs-demo-status",
            format!(
                "{} · {} · {}",
                scheme_label(self.scheme),
                speed_label(self.speed),
                if self.expanded { "方" } else { "圓" }
            ),
        );
        let schemes = [MotionScheme::Standard, MotionScheme::Expressive]
            .into_iter()
            .map(|scheme| scheme_table(theme, scheme, self.rtl));
        let scroll = View::new(
            Node::new(Role::Group, "彈簧範例")
                .id("motion-springs-demo-scroll")
                .styled(Style {
                    height: Length::Px(0.),
                    min_height: 120.,
                    max_height: Length::Percent(1.),
                    grow: 1.,
                    clip: true,
                    ..Style::column().gap(16.)
                }),
        )
        .children([summary, sample].into_iter().chain(schemes))
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        View::new(
            Node::new(Role::Group, "動態彈簧")
                .id("motion-springs-demo-body")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(16.)
                        .gap(16.)
                        .clip(true)
                        .background(theme.colors.surface)
                        .foreground(theme.colors.on_surface),
                ),
        )
        .children([
            theme.heading("motion-springs-demo-title", "動態彈簧"),
            controls,
            scroll,
        ])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        let spring = self.scheme.spring(MotionTrack::Spatial, self.speed);
        serde_json::json!({
            "visible": self.visible, "rtl": self.rtl, "text_scale": self.text_scale(),
            "scheme": scheme_label(self.scheme), "speed": speed_label(self.speed),
            "expanded": self.expanded, "changes": self.changes,
            "stiffness": spring.stiffness(), "damping_ratio": spring.damping_ratio(),
        })
    }
}

fn scheme_label(scheme: MotionScheme) -> &'static str {
    match scheme {
        MotionScheme::Standard => "標準",
        MotionScheme::Expressive => "表現",
    }
}
fn speed_label(speed: MotionSpeed) -> &'static str {
    match speed {
        MotionSpeed::Fast => "快",
        MotionSpeed::Default => "一般",
        MotionSpeed::Slow => "慢",
    }
}
fn scheme_table(theme: &Theme, scheme: MotionScheme, rtl: bool) -> View<Message> {
    let prefix = match scheme {
        MotionScheme::Standard => "standard",
        MotionScheme::Expressive => "expressive",
    };
    let heading = theme.text(
        &format!("motion-springs-{prefix}-title"),
        scheme_label(scheme),
    );
    let alignment = if rtl {
        TextAlignment::Right
    } else {
        TextAlignment::Left
    };
    let rows = [
        (MotionTrack::Spatial, "spatial", "空間"),
        (MotionTrack::Effects, "effects", "效果"),
    ]
    .into_iter()
    .flat_map(|(track, track_id, track_label)| {
        [
            (MotionSpeed::Fast, "fast"),
            (MotionSpeed::Default, "default"),
            (MotionSpeed::Slow, "slow"),
        ]
        .into_iter()
        .map(move |(speed, speed_id)| {
            let spring = scheme.spring(track, speed);
            let text = format!(
                "{} {}  {:.0} / {:.1}",
                track_label,
                speed_label(speed),
                spring.stiffness(),
                spring.damping_ratio()
            );
            View::new(
                Node::new(Role::Text, "")
                    .id(format!("motion-springs-{prefix}-{track_id}-{speed_id}"))
                    .text(text)
                    .text_alignment(alignment)
                    .shrink_to_fit_width()
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .with_text_style(typography::BODY_MEDIUM)
                            .foreground(theme.colors.on_surface),
                    ),
            )
            .without_interaction(None)
        })
    });
    View::new(
        Node::new(Role::Group, scheme_label(scheme))
            .id(format!("motion-springs-{prefix}"))
            .styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .padding(12.)
                    .gap(4.)
                    .background(theme.colors.surface_container)
                    .corners(Corners::all(12.)),
            ),
    )
    .children(std::iter::once(heading).chain(rows))
}
