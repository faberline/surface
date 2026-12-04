use surface::{
    Align, BoxShadow, Corners, Insets, Length, Node, Role, Style, TextAlignment, TextScaling,
};
use surface_app::{DisplayContrast, SystemContrastColors, View};
use surface_material::{typography, ButtonKind, Elevation, Theme};

use crate::Message;

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "elevation-foundation-show";
const BACK: &str = "elevation-foundation-back";
const LEVELS: [Elevation; 6] = [
    Elevation::Level0,
    Elevation::Level1,
    Elevation::Level2,
    Elevation::Level3,
    Elevation::Level4,
    Elevation::Level5,
];
const IDS: [&str; 6] = [
    "elevation-level-0",
    "elevation-level-1",
    "elevation-level-2",
    "elevation-level-3",
    "elevation-level-4",
    "elevation-level-5",
];

#[derive(Clone)]
pub enum ElevationFoundationEvent {
    Open,
    Back,
    ToggleDirection,
    ToggleLargeText,
    ToggleHost,
}

#[derive(Default)]
pub(crate) struct ElevationFoundationDemo {
    visible: bool,
    rtl: bool,
    large_text: bool,
    host_requested: bool,
}

impl ElevationFoundationDemo {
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
    pub(crate) fn update(&mut self, event: ElevationFoundationEvent) {
        use ElevationFoundationEvent::*;
        match event {
            Open => self.visible = true,
            Back => self.leave(),
            ToggleDirection => self.rtl = !self.rtl,
            ToggleLargeText => self.large_text = !self.large_text,
            ToggleHost => self.host_requested = !self.host_requested,
        }
    }
    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "高度與陰影",
                ButtonKind::Outlined,
                false,
                Message::ElevationFoundation(ElevationFoundationEvent::Open),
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
        use ElevationFoundationEvent::*;
        let host = match (self.host_requested, contrast) {
            (true, DisplayContrast::Forced(colors)) => Some(colors),
            _ => None,
        };
        let active = host.map_or(*theme, |colors| {
            Theme::from_forced_colors(
                (colors.canvas.background, colors.canvas.foreground),
                (colors.button.background, colors.button.foreground),
                dark,
            )
        });
        let theme = &active;
        let event = Message::ElevationFoundation;
        let control = |id: &str, label: &str, selected: bool, message: Message| {
            let mut style = Style::row()
                .align(Align::Center)
                .justify(Align::Center)
                .padding(8.)
                .with_text_style(typography::LABEL_LARGE)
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
                });
            if let Some(colors) = host {
                style = style.border(1., colors.canvas.foreground);
            }
            style.min_width = 48.;
            style.min_height = 48.;
            View::new(
                Node::new(Role::Button, label)
                    .id(id)
                    .selected(selected)
                    .text(label)
                    .text_scaling(TextScaling::Expand)
                    .focus_color(theme.colors.on_surface)
                    .focus_outline_width(3.)
                    .styled(style),
            )
            .on_press(message)
            .accessible_activation()
        };
        let controls_node = Node::new(Role::Group, "顯示設定")
            .id("elevation-foundation-controls")
            .styled(
                Style::row()
                    .width(Length::Percent(1.))
                    .gap(8.)
                    .wrap(true)
                    .align(Align::Center),
            );
        let controls = View::new(if self.rtl {
            controls_node.reverse_row()
        } else {
            controls_node
        })
        .children([
            control(BACK, "返回", false, event(Back)).restore_focus_on_removal(SHOW),
            control("elevation-foundation-theme", "深色", dark, Message::Theme),
            control(
                "elevation-foundation-rtl",
                "右起",
                self.rtl,
                event(ToggleDirection),
            ),
            control(
                "elevation-foundation-large-text",
                "大字",
                self.large_text,
                event(ToggleLargeText),
            ),
            control(
                "elevation-foundation-host",
                "系統色",
                self.host_requested,
                event(ToggleHost),
            ),
        ]);
        let host_status = if host.is_some() {
            "系統色：使用目前主機色彩"
        } else if self.host_requested {
            "系統色：目前不可用"
        } else {
            "色彩：目前主題"
        };
        let level_cells = LEVELS
            .into_iter()
            .zip(IDS)
            .enumerate()
            .map(|(index, (level, id))| {
                specimen(
                    theme,
                    host,
                    id,
                    &format!("L{index}"),
                    theme.elevation(level),
                    self.rtl,
                )
            });
        let isolation = [(3, Elevation::Level3), (5, Elevation::Level5)]
            .into_iter()
            .flat_map(|(level, kind)| {
                let [ambient, key] = theme.elevation(kind);
                [
                    ("ambient", "環境", [ambient, BoxShadow::NONE]),
                    ("key", "主光", [BoxShadow::NONE, key]),
                    ("combined", "合成", [ambient, key]),
                ]
                .into_iter()
                .map(move |(part, label, shadows)| {
                    let id = format!("elevation-isolated-{level}-{part}");
                    specimen(
                        theme,
                        host,
                        &id,
                        &format!("L{level} {label}"),
                        shadows,
                        self.rtl,
                    )
                })
            });
        let swatches = [
            ("lowest", "最低", theme.colors.surface_container_lowest),
            ("low", "較低", theme.colors.surface_container_low),
            ("container", "基準", theme.colors.surface_container),
            ("high", "較高", theme.colors.surface_container_high),
            ("highest", "最高", theme.colors.surface_container_highest),
        ]
        .into_iter()
        .map(|(id, label, color)| {
            let mut style = Style::column()
                .width(Length::Px(128.))
                .padding(8.)
                .corners(Corners::all(8.))
                .background(color);
            style.min_height = 64.;
            if let Some(colors) = host {
                style = style.border(1., colors.canvas.foreground);
            }
            View::new(
                Node::new(Role::Group, label)
                    .id(format!("elevation-tone-{id}"))
                    .styled(style),
            )
            .children([text(
                theme,
                &format!("elevation-tone-{id}-label"),
                label,
                self.rtl,
            )])
        });
        let clip_face = face(
            theme,
            host,
            "elevation-clip-caster",
            theme.elevation(Elevation::Level5),
        )
        .styled(face_style(theme, host).absolute(Insets {
            left: Length::Px(50.),
            top: Length::Px(8.),
            ..Insets::default()
        }));
        let clip = View::new(
            Node::new(Role::Group, "裁切陰影")
                .id("elevation-clip")
                .styled(
                    Style::column()
                        .width(Length::Px(96.))
                        .height(Length::Px(72.))
                        .background(theme.colors.surface)
                        .clip(true)
                        .border(1., theme.colors.outline),
                ),
        )
        .children([View::new(clip_face).without_interaction(None)]);
        let scroll = View::new(
            Node::new(Role::Group, "高度樣本")
                .id("elevation-foundation-scroll")
                .styled(Style {
                    height: Length::Px(0.),
                    min_height: 100.,
                    max_height: Length::Percent(1.),
                    grow: 1.,
                    clip: true,
                    ..Style::column().gap(12.)
                }),
        )
        .children([
            text(
                theme,
                "elevation-foundation-host-status",
                host_status,
                self.rtl,
            ),
            text(
                theme,
                "elevation-description",
                "陰影與表面色分開選擇。",
                self.rtl,
            ),
            text(theme, "elevation-levels-heading", "陰影層級", self.rtl),
            wrapping("elevation-levels", level_cells.collect(), self.rtl),
            text(theme, "elevation-isolated-heading", "分開光層", self.rtl),
            wrapping("elevation-isolated", isolation.collect(), self.rtl),
            text(theme, "elevation-clip-heading", "裁切", self.rtl),
            clip,
            text(theme, "elevation-tones-heading", "表面色調", self.rtl),
            wrapping("elevation-tones", swatches.collect(), self.rtl),
        ])
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        View::new(
            Node::new(Role::Window, "高度與陰影")
                .id("elevation-foundation-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(12.)
                        .gap(10.)
                        .clip(true)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([
            text(theme, "elevation-foundation-title", "高度與陰影", self.rtl),
            controls,
            scroll,
        ])
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, contrast: DisplayContrast) -> serde_json::Value {
        serde_json::json!({ "visible": self.visible, "rtl": self.rtl, "text_scale": self.text_scale(),
            "host_requested": self.host_requested, "host_available": matches!(contrast, DisplayContrast::Forced(_)) })
    }
}

fn text(theme: &Theme, id: &str, value: &str, rtl: bool) -> View<Message> {
    View::new(
        Node::new(Role::Text, "")
            .id(id)
            .text(value)
            .text_alignment(if rtl {
                TextAlignment::Right
            } else {
                TextAlignment::Left
            })
            .text_scaling(TextScaling::Expand)
            .shrink_to_fit_width()
            .styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .with_text_style(typography::BODY_MEDIUM)
                    .foreground(theme.colors.on_surface),
            ),
    )
    .without_interaction(None)
}
fn wrapping(id: &str, children: Vec<View<Message>>, rtl: bool) -> View<Message> {
    let node = Node::new(Role::Group, "")
        .id(id)
        .styled(Style::row().width(Length::Percent(1.)).gap(8.).wrap(true));
    View::new(if rtl { node.reverse_row() } else { node }).children(children)
}
fn face_style(theme: &Theme, host: Option<SystemContrastColors>) -> Style {
    let mut style = Style::column()
        .width(Length::Px(72.))
        .height(Length::Px(56.))
        .radius(14.)
        .background(host.map_or(theme.colors.surface_container, |colors| {
            colors.canvas.background
        }));
    if let Some(colors) = host {
        style = style.border(1., colors.canvas.foreground);
    }
    style
}
fn face(
    theme: &Theme,
    host: Option<SystemContrastColors>,
    id: &str,
    shadows: [BoxShadow; 2],
) -> Node {
    Node::new(Role::Group, "")
        .id(id)
        .styled(face_style(theme, host))
        .box_shadows(shadows)
}
fn specimen(
    theme: &Theme,
    host: Option<SystemContrastColors>,
    id: &str,
    label: &str,
    shadows: [BoxShadow; 2],
    rtl: bool,
) -> View<Message> {
    let stage = View::new(
        Node::new(Role::Group, "").id(format!("{id}-stage")).styled(
            Style::column()
                .width(Length::Px(128.))
                .height(Length::Px(112.))
                .align(Align::Center)
                .justify(Align::Center)
                .background(theme.colors.surface),
        ),
    )
    .children([View::new(face(theme, host, id, shadows)).without_interaction(None)]);
    View::new(Node::new(Role::Group, label).styled(Style::column().width(Length::Px(128.)).gap(4.)))
        .children([text(theme, &format!("{id}-label"), label, rtl), stage])
        .without_interaction(None)
}
