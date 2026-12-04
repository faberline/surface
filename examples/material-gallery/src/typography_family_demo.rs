//! Material type roles with an optional Brand and Plain family request.
use surface::{Align, FontFamily, Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::{CursorStyle, View};
use surface_material::{
    typography::{TypeFamilies, TypeRole},
    Theme,
};

use crate::{scroll_field_demo::control_row, Message};

pub(crate) const SHOW: &str = "typography-family-demo-show";
const BACK: &str = "typography-family-demo-back";
const SAMPLE: &str = "Aa 繁體中文 简体中文";
const ARABIC: &str = "القراءة واضحة · Surface 123";
const INITIAL: &str = "Office cafe\u{301} 繁體中文";

#[derive(Clone)]
pub enum TypographyFamilyEvent {
    Open,
    Back,
    ToggleFamilies,
    ToggleDirection,
    ToggleScale,
    Edit(String),
}

pub(crate) struct TypographyFamilyDemo {
    visible: bool,
    families: bool,
    rtl: bool,
    large_text: bool,
    editor: String,
}

impl Default for TypographyFamilyDemo {
    fn default() -> Self {
        Self {
            visible: false,
            families: false,
            rtl: false,
            large_text: false,
            editor: INITIAL.into(),
        }
    }
}

impl TypographyFamilyDemo {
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
    pub(crate) fn update(&mut self, event: TypographyFamilyEvent) {
        use TypographyFamilyEvent::*;
        match event {
            Open => self.visible = true,
            Back => self.leave(),
            ToggleFamilies => self.families = !self.families,
            ToggleDirection => self.rtl = !self.rtl,
            ToggleScale => self.large_text = !self.large_text,
            Edit(value) => self.editor = value,
        }
    }
    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .tonal_button(
                SHOW,
                "字體家族",
                Message::TypographyFamily(TypographyFamilyEvent::Open),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }
    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        use TypographyFamilyEvent::*;
        let control = |id, label, event| {
            theme
                .tonal_button(id, label, Message::TypographyFamily(event))
                .accessible_activation()
        };
        let controls = control_row(vec![
            control(BACK, "返回", Back).restore_focus_on_removal(SHOW),
            theme
                .tonal_button(
                    "typography-family-demo-theme",
                    if dark { "淺色" } else { "深色" },
                    Message::Theme,
                )
                .accessible_activation(),
            control(
                "typography-family-demo-families",
                if self.families {
                    "指定家族"
                } else {
                    "預設家族"
                },
                ToggleFamilies,
            ),
            control(
                "typography-family-demo-rtl",
                if self.rtl { "右至左" } else { "左至右" },
                ToggleDirection,
            ),
            control(
                "typography-family-demo-scale",
                if self.large_text { "200%" } else { "100%" },
                ToggleScale,
            ),
        ]);
        let families = if self.families {
            TypeFamilies::new(
                FontFamily::Named("Tuffy".into()),
                FontFamily::Named("Noto Sans CJK TC".into()),
            )
        } else {
            TypeFamilies::default()
        };
        let alignment = if self.rtl {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let sample = |id: &str, name: &str, value: &str, style: surface::TextStyle, align| {
            View::new(
                Node::new(Role::Text, name)
                    .id(id)
                    .text(value)
                    .text_alignment(align)
                    .text_scaling(TextScaling::Expand)
                    .shrink_to_fit_width()
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .foreground(theme.colors.on_surface)
                            .with_text_style(style),
                    ),
            )
            .without_interaction(None)
        };
        let rows = [
            (
                "display-large",
                "Display Large",
                TypeRole::DisplayLarge,
                "Brand",
            ),
            (
                "display-medium",
                "Display Medium",
                TypeRole::DisplayMedium,
                "Brand",
            ),
            (
                "display-small",
                "Display Small",
                TypeRole::DisplaySmall,
                "Brand",
            ),
            (
                "headline-large",
                "Headline Large",
                TypeRole::HeadlineLarge,
                "Brand",
            ),
            (
                "headline-medium",
                "Headline Medium",
                TypeRole::HeadlineMedium,
                "Brand",
            ),
            (
                "headline-small",
                "Headline Small",
                TypeRole::HeadlineSmall,
                "Brand",
            ),
            ("title-large", "Title Large", TypeRole::TitleLarge, "Brand"),
            (
                "title-medium",
                "Title Medium",
                TypeRole::TitleMedium,
                "Plain",
            ),
            ("title-small", "Title Small", TypeRole::TitleSmall, "Plain"),
            ("body-large", "Body Large", TypeRole::BodyLarge, "Plain"),
            ("body-medium", "Body Medium", TypeRole::BodyMedium, "Plain"),
            ("body-small", "Body Small", TypeRole::BodySmall, "Plain"),
            ("label-large", "Label Large", TypeRole::LabelLarge, "Plain"),
            (
                "label-medium",
                "Label Medium",
                TypeRole::LabelMedium,
                "Plain",
            ),
            ("label-small", "Label Small", TypeRole::LabelSmall, "Plain"),
        ]
        .into_iter()
        .map(|(id, label, role, family)| {
            let base = families.base(role);
            let emphasized = families.emphasized(role);
            let metrics = |style: &surface::TextStyle| {
                format!(
                    "{} / {} · {} · {}",
                    style.font_size,
                    style.line_height.unwrap_or(0.),
                    style.letter_spacing,
                    style.weight
                )
            };
            let prefix = format!("typography-family-{id}");
            View::new(
                Node::new(Role::Group, format!("{label} · {family}"))
                    .id(format!("{prefix}-card"))
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .padding(12.)
                            .gap(6.)
                            .corners(surface_material::shape::MEDIUM)
                            .background(theme.colors.surface_container),
                    ),
            )
            .children([
                theme.text(&format!("{prefix}-label"), format!("{label} · {family}")),
                theme.text(
                    &format!("{prefix}-base-metrics"),
                    format!("標準  {}", metrics(&base)),
                ),
                sample(
                    &format!("{prefix}-base"),
                    "標準字體樣本",
                    SAMPLE,
                    base,
                    alignment,
                ),
                theme.text(
                    &format!("{prefix}-emphasized-metrics"),
                    format!("強調  {}", metrics(&emphasized)),
                ),
                sample(
                    &format!("{prefix}-emphasized"),
                    "強調字體樣本",
                    SAMPLE,
                    emphasized,
                    alignment,
                ),
            ])
            .without_interaction(None)
        });
        let mut editor_style = Style::column()
            .width(Length::Percent(1.))
            .padding(12.)
            .background(theme.colors.surface_container)
            .foreground(theme.colors.on_surface)
            .with_text_style(families.base(TypeRole::BodyLarge));
        editor_style.min_height = 56.;
        let editor = View::new(
            Node::new(Role::TextInput, "混合文字")
                .id("typography-family-demo-editor")
                .text(self.editor.as_str())
                .text_input_caret_color(theme.colors.primary)
                .text_scaling(TextScaling::Expand)
                .styled(editor_style),
        )
        .on_input(|value| Message::TypographyFamily(Edit(value)))
        .cursor(CursorStyle::Text);
        let scroll = View::new(
            Node::new(Role::Group, "字體角色")
                .id("typography-family-demo-scroll")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Px(0.))
                        .grow(1.)
                        .gap(12.)
                        .clip(true),
                ),
        )
        .children(
            [
                theme.text(
                    "typography-family-demo-status",
                    if self.families {
                        "Brand：Tuffy · Plain：Noto Sans CJK TC"
                    } else {
                        "Brand 和 Plain：預設"
                    },
                ),
                sample(
                    "typography-family-demo-arabic",
                    "阿拉伯文與英文",
                    ARABIC,
                    families.base(TypeRole::BodyLarge),
                    TextAlignment::Right,
                ),
                editor,
            ]
            .into_iter()
            .chain(rows),
        )
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        View::new(
            Node::new(Role::Window, "字體家族")
                .id("typography-family-demo")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .align(Align::Start)
                        .padding(12.)
                        .gap(8.)
                        .clip(true)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([
            theme.heading("typography-family-demo-title", "字體家族"),
            controls,
            scroll,
        ])
        .restore_focus_in_subtree_on_removal(SHOW)
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, dark: bool) -> serde_json::Value {
        serde_json::json!({"visible":self.visible,"dark":dark,"rtl":self.rtl,"text_scale":self.text_scale(),
            "families":self.families,"brand":if self.families {"Tuffy"} else {"Default"},
            "plain":if self.families {"Noto Sans CJK TC"} else {"Default"},"editor":self.editor})
    }
}
