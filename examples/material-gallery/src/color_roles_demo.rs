//! Gallery samples of Material color roles and seeded contrast levels.

use surface::{Align, Color, Length, Node, Role, Style};
use surface_app::{DisplayContrast, View};
use surface_material::{ButtonKind, ChoiceState, ColorScheme, Theme};

use crate::{scroll_field_demo::control_row, Message};

const SHOW: &str = "color-roles-demo-show";
const BACK: &str = "color-roles-demo-back";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Violet,
    Green,
    Blue,
}

impl Seed {
    const ALL: [Self; 3] = [Self::Violet, Self::Green, Self::Blue];

    const fn id(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::Green => "green",
            Self::Blue => "blue",
        }
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Violet => "紫色",
            Self::Green => "綠色",
            Self::Blue => "藍色",
        }
    }
    const fn color(self) -> Color {
        match self {
            Self::Violet => Color::rgb(103, 80, 164),
            Self::Green => Color::rgb(0, 160, 60),
            Self::Blue => Color::rgb(0, 80, 255),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Standard,
    Medium,
    High,
}

impl Level {
    const ALL: [Self; 3] = [Self::Standard, Self::Medium, Self::High];

    const fn id(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Standard => "標準",
            Self::Medium => "中度",
            Self::High => "高度",
        }
    }
    const fn value(self) -> &'static str {
        match self {
            Self::Standard => "0.0",
            Self::Medium => "0.5",
            Self::High => "1.0",
        }
    }
    fn theme(self, seed: Seed, dark: bool) -> Theme {
        match self {
            Self::Standard => Theme::from_seed(seed.color(), dark),
            Self::Medium => Theme::from_seed_medium_contrast(seed.color(), dark),
            Self::High => Theme::from_seed_high_contrast(seed.color(), dark),
        }
    }
}

#[derive(Clone)]
pub enum ColorRolesEvent {
    Show,
    Back,
    SelectSeed(Seed),
    SelectLevel(Level),
    ToggleAllRoles,
}

pub(crate) struct ColorRolesDemo {
    visible: bool,
    seed: Seed,
    level: Level,
    all_roles: bool,
}

impl Default for ColorRolesDemo {
    fn default() -> Self {
        Self {
            visible: false,
            seed: Seed::Violet,
            level: Level::Standard,
            all_roles: false,
        }
    }
}

impl ColorRolesDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.all_roles = false;
    }

    pub(crate) fn update(&mut self, event: ColorRolesEvent) {
        match event {
            ColorRolesEvent::Show => self.visible = true,
            ColorRolesEvent::Back => self.leave(),
            ColorRolesEvent::SelectSeed(seed) => self.seed = seed,
            ColorRolesEvent::SelectLevel(level) => self.level = level,
            ColorRolesEvent::ToggleAllRoles => self.all_roles = !self.all_roles,
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "色彩角色與對比",
                ButtonKind::Outlined,
                false,
                Message::ColorRoles(ColorRolesEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        display_contrast: DisplayContrast,
    ) -> View<Message> {
        let palette = self.level.theme(self.seed, dark);
        let message = Message::ColorRoles;
        let seed_controls = control_row(
            Seed::ALL
                .into_iter()
                .map(|seed| {
                    theme
                        .segmented_button(
                            &format!("color-roles-demo-seed-{}", seed.id()),
                            seed.label(),
                            ChoiceState {
                                selected: self.seed == seed,
                                disabled: false,
                            },
                            message(ColorRolesEvent::SelectSeed(seed)),
                        )
                        .accessible_activation()
                })
                .collect(),
        );
        let level_controls = control_row(
            Level::ALL
                .into_iter()
                .map(|level| {
                    theme
                        .segmented_button(
                            &format!("color-roles-demo-level-{}", level.id()),
                            level.label(),
                            ChoiceState {
                                selected: self.level == level,
                                disabled: false,
                            },
                            message(ColorRolesEvent::SelectLevel(level)),
                        )
                        .accessible_activation()
                })
                .collect(),
        );

        let all_roles_toggle = theme
            .button_with(
                "color-roles-demo-all-toggle",
                if self.all_roles {
                    "隱藏全部 49 個角色"
                } else {
                    "查看全部 49 個角色"
                },
                ButtonKind::Outlined,
                false,
                message(ColorRolesEvent::ToggleAllRoles),
            )
            .accessible_activation();

        let mut scroll_style = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Px(0.))
            .grow(1.)
            .padding(8.)
            .gap(10.)
            .clip(true);
        scroll_style.max_width = Length::Px(880.);
        let mut samples = vec![
            heading(theme, "color-roles-demo-seed-heading", "種子色"),
            seed_controls,
            heading(theme, "color-roles-demo-level-heading", "對比程度"),
            level_controls,
            summary(theme, self.seed, self.level, dark, palette.colors.primary),
            heading(theme, "color-roles-demo-pairs-heading", "色彩角色配對"),
            pairs(theme, palette.colors),
            heading(theme, "color-roles-demo-surfaces-heading", "五層表面容器"),
            surfaces(theme, palette.colors),
            outline(&palette),
            host_pairs(theme, &palette, display_contrast),
            all_roles_toggle,
        ];
        if self.all_roles {
            samples.push(all_roles(theme, palette.colors));
        }
        let scroll = View::new(
            Node::new(Role::Group, "色彩角色預覽")
                .id("color-roles-demo-scroll")
                .styled(scroll_style),
        )
        .accessibility_scroll_pages()
        .children(samples);

        View::new(
            Node::new(Role::Window, "Material 色彩角色預覽")
                .id("color-roles-demo-demo")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .align(Align::Start)
                        .padding(16.)
                        .gap(12.)
                        .background(theme.background)
                        .foreground(theme.on_background)
                        .clip(true),
                ),
        )
        .children([
            theme.heading("color-roles-demo-title", "色彩角色與對比"),
            control_row(vec![
                theme
                    .tonal_button(BACK, "返回", message(ColorRolesEvent::Back))
                    .restore_focus_on_removal(SHOW)
                    .accessible_activation(),
                theme
                    .segmented_button(
                        "color-roles-demo-mode",
                        "深色主題",
                        ChoiceState {
                            selected: dark,
                            disabled: false,
                        },
                        Message::Theme,
                    )
                    .accessible_activation(),
            ]),
            scroll,
        ])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, dark: bool) -> serde_json::Value {
        let palette = self.level.theme(self.seed, dark);
        let mut colors = serde_json::Map::new();
        for (name, color) in role_values(palette.colors) {
            colors.insert(name.to_string(), serde_json::json!(hex(color)));
        }
        serde_json::json!({
            "visible": self.visible,
            "seed": self.seed.id(),
            "seed_hex": hex(self.seed.color()),
            "level": self.level.id(),
            "contrast": self.level.value(),
            "dark": dark,
            "all_roles": self.all_roles,
            "roles": serde_json::Value::Object(colors),
        })
    }
}

fn host_pairs(theme: &Theme, seeded: &Theme, display: DisplayContrast) -> View<Message> {
    let (page, action, focus, caption) = match display {
        DisplayContrast::Forced(colors) => (
            (colors.canvas.background, colors.canvas.foreground),
            (colors.button.background, colors.button.foreground),
            colors.canvas.foreground,
            "系統色對",
        ),
        _ => (
            (seeded.background, seeded.on_background),
            (seeded.primary, seeded.on_primary),
            seeded.colors.outline,
            "種子色備援",
        ),
    };
    let samples = [
        ("canvas", "Canvas 與 CanvasText", page),
        ("button", "ButtonFace 與 ButtonText", action),
    ];
    View::new(
        Node::new(Role::Group, caption)
            .id("color-roles-demo-host-pairs")
            .styled(Style::column().gap(6.)),
    )
    .children(
        [heading(theme, "color-roles-demo-host-mode", caption)]
            .into_iter()
            .chain(samples.map(|(id, label, (fill, ink))| {
                View::new(
                    Node::new(Role::Text, label)
                        .id(format!("color-roles-demo-host-{id}"))
                        .text(label)
                        .shrink_to_fit_width()
                        .styled(
                            Style::column()
                                .width(Length::Percent(1.))
                                .padding(10.)
                                .background(fill)
                                .foreground(ink)
                                .border(1., focus),
                        ),
                )
            })),
    )
}

fn heading(theme: &Theme, id: &str, label: &str) -> View<Message> {
    View::new(
        Node::new(Role::Heading, label).id(id).text(label).styled(
            Style::default()
                .with_text_style(surface_material::typography::TITLE_SMALL)
                .foreground(theme.colors.on_surface),
        ),
    )
}

fn text(theme: &Theme, id: &str, value: &str) -> View<Message> {
    View::new(
        Node::new(Role::Text, value).id(id).text(value).styled(
            Style::default()
                .with_text_style(surface_material::typography::LABEL_LARGE)
                .foreground(theme.colors.on_surface),
        ),
    )
}

fn summary(theme: &Theme, seed: Seed, level: Level, dark: bool, primary: Color) -> View<Message> {
    let label = format!(
        "{} {} · {} {} · {}",
        seed.label(),
        hex(seed.color()),
        level.label(),
        level.value(),
        if dark { "深色" } else { "淺色" },
    );
    View::new(
        Node::new(Role::Group, "目前色彩方案")
            .id("color-roles-demo-selection")
            .styled(
                Style::row()
                    .width(Length::Percent(1.))
                    .wrap(true)
                    .gap(8.)
                    .padding(8.)
                    .background(theme.colors.surface_container_low)
                    .foreground(theme.colors.on_surface),
            ),
    )
    .children([
        text(theme, "color-roles-demo-selection-label", &label),
        chip("color-roles-demo-selection-primary", primary),
    ])
}

fn pair_samples(
    colors: ColorScheme,
) -> [(&'static str, &'static str, Color, &'static str, Color); 6] {
    [
        (
            "primary",
            "主要色",
            colors.primary,
            "on_primary",
            colors.on_primary,
        ),
        (
            "primary-container",
            "主要色容器",
            colors.primary_container,
            "on_primary_container",
            colors.on_primary_container,
        ),
        (
            "secondary-container",
            "次要色容器",
            colors.secondary_container,
            "on_secondary_container",
            colors.on_secondary_container,
        ),
        (
            "tertiary-container",
            "第三色容器",
            colors.tertiary_container,
            "on_tertiary_container",
            colors.on_tertiary_container,
        ),
        ("error", "錯誤", colors.error, "on_error", colors.on_error),
        (
            "inverse-surface",
            "反相表面",
            colors.inverse_surface,
            "inverse_on_surface",
            colors.inverse_on_surface,
        ),
    ]
}

fn pairs(theme: &Theme, colors: ColorScheme) -> View<Message> {
    let cells = pair_samples(colors)
        .into_iter()
        .map(|(id, label, bg, fg_name, fg)| {
            let bg_name = match id {
                "primary" => "primary",
                "primary-container" => "primary_container",
                "secondary-container" => "secondary_container",
                "tertiary-container" => "tertiary_container",
                "error" => "error",
                _ => "inverse_surface",
            };
            let value = format!("{bg_name} {} · {fg_name} {}", hex(bg), hex(fg));
            View::new(
                Node::new(Role::Group, label)
                    .id(format!("color-roles-demo-pair-{id}"))
                    .styled(
                        Style::column()
                            .width(Length::Percent(0.48))
                            .padding(8.)
                            .gap(6.)
                            .background(theme.colors.surface_container_low)
                            .foreground(theme.colors.on_surface),
                    ),
            )
            .children([
                text(theme, &format!("color-roles-demo-label-{id}"), label),
                View::new(
                    Node::new(Role::Text, "Aa")
                        .id(format!("color-roles-demo-paint-{id}"))
                        .text("Aa")
                        .styled(
                            Style::default()
                                .width(Length::Percent(1.))
                                .height(Length::Px(34.))
                                .padding(6.)
                                .background(bg)
                                .foreground(fg),
                        ),
                ),
                text(theme, &format!("color-roles-demo-value-{id}"), &value),
            ])
        });
    View::new(
        Node::new(Role::Group, "六組前景與背景配對")
            .id("color-roles-demo-pairs")
            .styled(Style::row().width(Length::Percent(1.)).wrap(true).gap(8.)),
    )
    .children(cells)
}

fn surface_values(c: ColorScheme) -> [(&'static str, &'static str, Color); 5] {
    [
        ("lowest", "最低", c.surface_container_lowest),
        ("low", "低", c.surface_container_low),
        ("base", "標準", c.surface_container),
        ("high", "高", c.surface_container_high),
        ("highest", "最高", c.surface_container_highest),
    ]
}

fn surfaces(theme: &Theme, colors: ColorScheme) -> View<Message> {
    let cells = surface_values(colors)
        .into_iter()
        .map(|(id, label, color)| {
            View::new(
                Node::new(Role::Group, format!("表面容器 {label}"))
                    .id(format!("color-roles-demo-surface-{id}"))
                    .styled(
                        Style::column()
                            .width(Length::Percent(0.3))
                            .padding(6.)
                            .gap(4.)
                            .background(theme.colors.surface_container_low)
                            .foreground(theme.colors.on_surface),
                    ),
            )
            .children([
                chip(&format!("color-roles-demo-paint-surface-{id}"), color),
                text(
                    theme,
                    &format!("color-roles-demo-value-surface-{id}"),
                    &format!("{label} {}", hex(color)),
                ),
            ])
        });
    View::new(
        Node::new(Role::Group, "由低至高的表面容器")
            .id("color-roles-demo-surfaces")
            .styled(Style::row().width(Length::Percent(1.)).wrap(true).gap(8.)),
    )
    .children(cells)
}

fn outline(theme: &Theme) -> View<Message> {
    let color = theme.colors.outline;
    View::new(
        Node::new(Role::Group, "輪廓色")
            .id("color-roles-demo-outline")
            .styled(
                Style::row()
                    .width(Length::Percent(1.))
                    .align(Align::Center)
                    .gap(8.)
                    .padding(8.)
                    .background(theme.colors.surface)
                    .foreground(theme.colors.on_surface),
            ),
    )
    .children([
        chip("color-roles-demo-paint-outline", color),
        text(
            theme,
            "color-roles-demo-value-outline",
            &format!("輪廓 {}", hex(color)),
        ),
    ])
}

fn chip(id: &str, color: Color) -> View<Message> {
    View::new(
        Node::new(Role::Group, "色彩樣本").id(id).styled(
            Style::default()
                .width(Length::Px(28.))
                .height(Length::Px(22.))
                .background(color),
        ),
    )
}

fn role_values(c: ColorScheme) -> [(&'static str, Color); 49] {
    [
        ("primary", c.primary),
        ("on_primary", c.on_primary),
        ("primary_container", c.primary_container),
        ("on_primary_container", c.on_primary_container),
        ("inverse_primary", c.inverse_primary),
        ("primary_fixed", c.primary_fixed),
        ("primary_fixed_dim", c.primary_fixed_dim),
        ("on_primary_fixed", c.on_primary_fixed),
        ("on_primary_fixed_variant", c.on_primary_fixed_variant),
        ("secondary", c.secondary),
        ("on_secondary", c.on_secondary),
        ("secondary_container", c.secondary_container),
        ("on_secondary_container", c.on_secondary_container),
        ("secondary_fixed", c.secondary_fixed),
        ("secondary_fixed_dim", c.secondary_fixed_dim),
        ("on_secondary_fixed", c.on_secondary_fixed),
        ("on_secondary_fixed_variant", c.on_secondary_fixed_variant),
        ("tertiary", c.tertiary),
        ("on_tertiary", c.on_tertiary),
        ("tertiary_container", c.tertiary_container),
        ("on_tertiary_container", c.on_tertiary_container),
        ("tertiary_fixed", c.tertiary_fixed),
        ("tertiary_fixed_dim", c.tertiary_fixed_dim),
        ("on_tertiary_fixed", c.on_tertiary_fixed),
        ("on_tertiary_fixed_variant", c.on_tertiary_fixed_variant),
        ("error", c.error),
        ("on_error", c.on_error),
        ("error_container", c.error_container),
        ("on_error_container", c.on_error_container),
        ("surface_dim", c.surface_dim),
        ("surface", c.surface),
        ("surface_tint", c.surface_tint),
        ("surface_bright", c.surface_bright),
        ("surface_container_lowest", c.surface_container_lowest),
        ("surface_container_low", c.surface_container_low),
        ("surface_container", c.surface_container),
        ("surface_container_high", c.surface_container_high),
        ("surface_container_highest", c.surface_container_highest),
        ("on_surface", c.on_surface),
        ("on_surface_variant", c.on_surface_variant),
        ("outline", c.outline),
        ("outline_variant", c.outline_variant),
        ("inverse_surface", c.inverse_surface),
        ("inverse_on_surface", c.inverse_on_surface),
        ("surface_variant", c.surface_variant),
        ("background", c.background),
        ("on_background", c.on_background),
        ("shadow", c.shadow),
        ("scrim", c.scrim),
    ]
}

fn all_roles(theme: &Theme, colors: ColorScheme) -> View<Message> {
    let rows = role_values(colors).into_iter().map(|(name, color)| {
        View::new(
            Node::new(Role::Group, name)
                .id(format!("color-roles-demo-all-{name}"))
                .styled(
                    Style::row()
                        .width(Length::Percent(1.))
                        .align(Align::Center)
                        .wrap(true)
                        .gap(8.)
                        .padding(6.)
                        .background(theme.colors.surface_container_low)
                        .foreground(theme.colors.on_surface),
                ),
        )
        .children([
            role_row_text(
                theme,
                &format!("color-roles-demo-label-all-{name}"),
                name,
                0.44,
            ),
            chip(&format!("color-roles-demo-paint-all-{name}"), color),
            role_row_text(
                theme,
                &format!("color-roles-demo-value-all-{name}"),
                &hex(color),
                0.28,
            ),
        ])
    });
    View::new(
        Node::new(Role::Group, "全部 49 個色彩角色")
            .id("color-roles-demo-all")
            .styled(Style::column().width(Length::Percent(1.)).gap(4.)),
    )
    .children(rows)
}

fn role_row_text(theme: &Theme, id: &str, value: &str, width: f32) -> View<Message> {
    View::new(
        Node::new(Role::Text, value).id(id).text(value).styled(
            Style::default()
                .width(Length::Percent(width))
                .with_text_style(surface_material::typography::LABEL_MEDIUM)
                .foreground(theme.colors.on_surface),
        ),
    )
}

fn hex(Color(r, g, b, _): Color) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
