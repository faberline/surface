//! Material type roles with an optional Brand and Plain family request.
use surface::{Align, FontFamily, Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::{CursorStyle, ModalDismissal, View};
use surface_material::{
    shape::LayoutDirection,
    typography::{TypeFamilies, TypeRole},
    BasicDialogContent, BasicDialogOptions, ListItem, ListLines, ListMode, ListOptions, ListStyle,
    OutlinedTextFieldOptions, Theme,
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
    EditPath(String),
    EditFilledPath(String),
    OpenPathDialog,
    ClosePathDialog,
}

pub(crate) struct TypographyFamilyDemo {
    visible: bool,
    families: bool,
    rtl: bool,
    large_text: bool,
    editor: String,
    path_outlined: String,
    path_filled: String,
    path_dialog_open: bool,
}

impl Default for TypographyFamilyDemo {
    fn default() -> Self {
        Self {
            visible: false,
            families: false,
            rtl: false,
            large_text: false,
            editor: INITIAL.into(),
            path_outlined: "crates/surface-material/src/list.rs".into(),
            path_filled: "src/目錄/main.rs".into(),
            path_dialog_open: false,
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
            EditPath(value) => self.path_outlined = value,
            EditFilledPath(value) => self.path_filled = value,
            OpenPathDialog => self.path_dialog_open = true,
            ClosePathDialog => self.path_dialog_open = false,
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
        let component_font = if self.families {
            FontFamily::Named("Tuffy".into())
        } else {
            FontFamily::Named("Menlo".into())
        };
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let component_list = theme.list_with_headline_fonts(
            ListOptions {
                id: "typography-family-component-list",
                name: "檔案路徑清單",
                style: ListStyle::Segmented,
                mode: ListMode::Passive,
                direction,
            },
            [
                ListItem {
                    id: "typography-family-list-mono",
                    headline: "crates/surface-material/src/list.rs",
                    overline: None,
                    supporting: Some("自訂字體標題，預設字體說明"),
                    leading: None,
                    trailing: None,
                    lines: ListLines::Two,
                    disabled: false,
                    on_activate: None,
                },
                ListItem {
                    id: "typography-family-list-default",
                    headline: "一般預設字體列",
                    overline: None,
                    supporting: Some("全部維持預設字體"),
                    leading: None,
                    trailing: None,
                    lines: ListLines::Two,
                    disabled: false,
                    on_activate: None,
                },
            ],
            |row_id| (row_id == "typography-family-list-mono").then(|| component_font.clone()),
        );
        let mut outlined_opts = OutlinedTextFieldOptions::new(
            "typography-family-outlined-path",
            "檔案路徑 (Outlined)",
            &self.path_outlined,
        );
        outlined_opts.placeholder = Some("輸入檔案路徑");
        outlined_opts.supporting_text = Some("僅輸入值套用自訂字體");
        outlined_opts.direction = direction;
        outlined_opts.text_scale = self.text_scale();
        let outlined_field = theme.outlined_text_field_with_submit_and_font(
            outlined_opts,
            &component_font,
            |v| Message::TypographyFamily(EditPath(v)),
            || None,
        );
        let mut filled_opts = OutlinedTextFieldOptions::new(
            "typography-family-filled-path",
            "檔案路徑 (Filled)",
            &self.path_filled,
        );
        filled_opts.placeholder = Some("輸入檔案路徑");
        filled_opts.supporting_text = Some("標籤與提示維持預設字體");
        filled_opts.direction = direction;
        filled_opts.text_scale = self.text_scale();
        let filled_field = theme.filled_text_field_with_submit_and_font(
            filled_opts,
            &component_font,
            |v| Message::TypographyFamily(EditFilledPath(v)),
            || None,
        );
        let dialog_trigger = theme
            .tonal_button(
                "typography-family-open-dialog",
                "開啟路徑對話框",
                Message::TypographyFamily(OpenPathDialog),
            )
            .accessible_activation();
        let component_showcase = View::new(
            Node::new(Role::Group, "元件字體範例")
                .id("typography-family-components")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .padding(12.)
                        .gap(12.)
                        .corners(surface_material::shape::MEDIUM)
                        .background(theme.colors.surface_container),
                ),
        )
        .children(
            [
                theme.text("typography-family-components-title", "元件字體範例"),
                component_list,
            ]
            .into_iter()
            .chain(outlined_field)
            .chain(filled_field)
            .chain([dialog_trigger]),
        );
        let path_dialog = self.path_dialog_open.then(|| {
            theme.basic_dialog_with_supporting_font(
                BasicDialogOptions {
                    id: "typography-family-path-dialog",
                    label: "確認檔案路徑",
                    heading: Some("確認刪除檔案？"),
                    supporting: Some("crates/surface-material/src/outlined_text_field.rs"),
                    icon: None,
                    window_size: (480., 716.),
                    preferred_width: 320.,
                    direction,
                    dismissal: ModalDismissal::default(),
                    alert: false,
                    initial_focus: None,
                    restore_focus_to: Some("typography-family-open-dialog"),
                },
                BasicDialogContent {
                    extra: Vec::new(),
                    confirm: ("確定", Message::TypographyFamily(ClosePathDialog)),
                    cancel: Some(("取消", Message::TypographyFamily(ClosePathDialog))),
                    on_dismiss: Message::TypographyFamily(ClosePathDialog),
                },
                &component_font,
            )
        });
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
            .chain(rows)
            .chain([component_showcase]),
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
        .children(
            [
                theme.heading("typography-family-demo-title", "字體家族"),
                controls,
                scroll,
            ]
            .into_iter()
            .chain(path_dialog.flatten()),
        )
        .restore_focus_in_subtree_on_removal(SHOW)
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, dark: bool) -> serde_json::Value {
        serde_json::json!({"visible":self.visible,"dark":dark,"rtl":self.rtl,"text_scale":self.text_scale(),
            "families":self.families,"brand":if self.families {"Tuffy"} else {"Default"},
            "plain":if self.families {"Noto Sans CJK TC"} else {"Default"},"editor":self.editor})
    }
}
