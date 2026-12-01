use surface::{Length, Node, Role, Style};
use surface_app::{CursorStyle, View};
use surface_material::{shape, typography, Theme};

use crate::Message;

pub(crate) const SHOW: &str = "typography-letter-spacing-show";
const TITLE: &str = "字距";
const BACK: &str = "typography-letter-spacing-back";
const MODE: &str = "typography-letter-spacing-mode";
const BODY_CARD: &str = "typography-letter-spacing-body-large-card";
const BODY_ZERO: &str = "typography-letter-spacing-body-large-zero";
const BODY_TRACKED: &str = "typography-letter-spacing-body-large-tracked";
const DISPLAY_CARD: &str = "typography-letter-spacing-display-large-card";
const DISPLAY_ZERO: &str = "typography-letter-spacing-display-large-zero";
const DISPLAY_TRACKED: &str = "typography-letter-spacing-display-large-tracked";
const WRAP_CARD: &str = "typography-letter-spacing-wrap-card";
const WRAP_ZERO: &str = "typography-letter-spacing-wrap-zero";
const WRAP_TRACKED: &str = "typography-letter-spacing-wrap-tracked";
const EDITOR_CARD: &str = "typography-letter-spacing-editor-card";
const EDITOR: &str = "typography-letter-spacing-editor";

const BODY_SAMPLE: &str = "Office cafe\u{301} 繁體中文閱讀排版";
const DISPLAY_SAMPLE: &str = "Optical spacing";
const EDITOR_INITIAL: &str = "Office cafe\u{301} 繁體中文";
const WRAP_SAMPLE: &str = "Spacing sets lines";

#[derive(Clone)]
pub enum TypographyLetterSpacingEvent {
    Open,
    Back,
    ToggleCompact,
    Edit(String),
}

pub(crate) struct TypographyLetterSpacingDemo {
    visible: bool,
    compact: bool,
    editor: String,
}

impl Default for TypographyLetterSpacingDemo {
    fn default() -> Self {
        Self {
            visible: false,
            compact: false,
            editor: EDITOR_INITIAL.to_owned(),
        }
    }
}

impl TypographyLetterSpacingDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn compact(&self) -> bool {
        self.compact
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.compact {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.compact = false;
    }

    pub(crate) fn update(&mut self, event: TypographyLetterSpacingEvent) {
        match event {
            TypographyLetterSpacingEvent::Open => {
                self.visible = true;
                self.compact = false;
            }
            TypographyLetterSpacingEvent::Back => self.leave(),
            TypographyLetterSpacingEvent::ToggleCompact => self.compact = !self.compact,
            TypographyLetterSpacingEvent::Edit(value) => self.editor = value,
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .tonal_button(
                SHOW,
                TITLE,
                Message::TypographyLetterSpacing(TypographyLetterSpacingEvent::Open),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
            .suppress_repeated_activation()
    }

    fn specimen(
        id: &str,
        name: &str,
        sample: &str,
        style: surface::TextStyle,
        theme: &Theme,
    ) -> View<Message> {
        View::new(
            Node::new(Role::Text, name).id(id).text(sample).styled(
                Style::default()
                    .with_text_style(style)
                    .foreground(theme.on_container),
            ),
        )
    }

    fn label(id: &str, value: &str, theme: &Theme) -> View<Message> {
        theme.text(id, value)
    }

    fn body_style(tracking: f32) -> surface::TextStyle {
        let mut style = typography::BODY_LARGE.clone();
        style.letter_spacing = tracking;
        style
    }

    fn display_style(tracking: f32) -> surface::TextStyle {
        let mut style = typography::DISPLAY_LARGE.clone();
        style.letter_spacing = tracking;
        style
    }

    fn editor(&self, theme: &Theme) -> View<Message> {
        View::new(
            Node::new(Role::TextInput, "可編輯混合文字範例")
                .id(EDITOR)
                .text(self.editor.as_str())
                .text_input_caret_color(theme.colors.primary)
                .styled(
                    Style::default()
                        .width(Length::Percent(1.))
                        .height(Length::Px(56.))
                        .padding(8.)
                        .radius(10.)
                        .background(theme.input_container)
                        .foreground(theme.on_container)
                        .with_text_style(Self::body_style(0.5)),
                ),
        )
        .on_input(|value| {
            Message::TypographyLetterSpacing(TypographyLetterSpacingEvent::Edit(value))
        })
        .cursor(CursorStyle::Text)
    }

    pub(crate) fn view(&self, theme: &Theme) -> View<Message> {
        let body = if self.compact {
            let sample = View::new(
                Node::new(Role::Text, WRAP_SAMPLE)
                    .id(WRAP_ZERO)
                    .text(WRAP_SAMPLE)
                    .styled(
                        Style::default()
                            .width(Length::Px(272.))
                            .with_text_style(Self::body_style(0.))
                            .foreground(theme.on_container),
                    ),
            );
            let tracked = View::new(
                Node::new(
                    Role::Text,
                    "Spacing sets lines, plus one scaled spacing unit",
                )
                .id(WRAP_TRACKED)
                .text(WRAP_SAMPLE)
                .styled(
                    Style::default()
                        .width(Length::Px(272.))
                        .with_text_style(Self::body_style(0.5))
                        .foreground(theme.on_container),
                ),
            );
            View::new(
                Node::new(Role::Group, "Body Large wrap comparison")
                    .id(WRAP_CARD)
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .padding(8.)
                            .gap(8.)
                            .background(theme.container)
                            .foreground(theme.on_container)
                            .corners(shape::MEDIUM),
                    ),
            )
            .children([
                Self::label("typography-letter-spacing-wrap-zero-label", "0 sp", theme),
                sample,
                Self::label(
                    "typography-letter-spacing-wrap-tracked-label",
                    "+1 sp · Body Large at 200%",
                    theme,
                ),
                tracked,
            ])
        } else {
            let body = theme.card(
                BODY_CARD,
                [
                    Self::label(
                        "typography-letter-spacing-body-meta",
                        "16 sp · 24 sp 行高",
                        theme,
                    ),
                    Self::label("typography-letter-spacing-body-zero-label", "0 sp", theme),
                    Self::specimen(
                        BODY_ZERO,
                        "Body Large, zero letter spacing",
                        BODY_SAMPLE,
                        Self::body_style(0.),
                        theme,
                    ),
                    Self::label(
                        "typography-letter-spacing-body-tracked-label",
                        "+0.5 sp",
                        theme,
                    ),
                    Self::specimen(
                        BODY_TRACKED,
                        "Body Large, plus zero point five spacing",
                        BODY_SAMPLE,
                        Self::body_style(0.5),
                        theme,
                    ),
                ],
            );
            let display = theme.card(
                DISPLAY_CARD,
                [
                    Self::label(
                        "typography-letter-spacing-display-meta",
                        "57 sp · 64 sp 行高",
                        theme,
                    ),
                    Self::label(
                        "typography-letter-spacing-display-zero-label",
                        "0 sp",
                        theme,
                    ),
                    Self::specimen(
                        DISPLAY_ZERO,
                        "Display Large, zero letter spacing",
                        DISPLAY_SAMPLE,
                        Self::display_style(0.),
                        theme,
                    ),
                    Self::label(
                        "typography-letter-spacing-display-tracked-label",
                        "−0.2 sp",
                        theme,
                    ),
                    Self::specimen(
                        DISPLAY_TRACKED,
                        "Display Large, minus zero point two spacing",
                        DISPLAY_SAMPLE,
                        Self::display_style(-0.2),
                        theme,
                    ),
                ],
            );
            View::new(
                Node::new(Role::Group, "Letter spacing specimens")
                    .id("typography-letter-spacing-wide-specimens")
                    .styled(Style::column().gap(16.)),
            )
            .children([body, display])
        };

        let editor = theme.card(
            EDITOR_CARD,
            [
                Self::label(
                    "typography-letter-spacing-editor-label",
                    "可編輯 · Latin、分解重音與繁體中文",
                    theme,
                ),
                self.editor(theme),
            ],
        );
        let controls = theme.row([
            theme
                .tonal_button(
                    BACK,
                    "返回",
                    Message::TypographyLetterSpacing(TypographyLetterSpacingEvent::Back),
                )
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme.tonal_button(
                MODE,
                if self.compact {
                    "返回寬版"
                } else {
                    "320 dp · 200%"
                },
                Message::TypographyLetterSpacing(TypographyLetterSpacingEvent::ToggleCompact),
            ),
        ]);

        let content = [
            theme.heading("typography-letter-spacing-title", TITLE),
            theme.text(
                "typography-letter-spacing-description",
                "相同文字只改字距。窄版文字會依 200% 比例放大。",
            ),
            controls,
            body,
            editor,
        ];
        if self.compact {
            View::new(
                Node::new(Role::Window, "字距，深色窄版")
                    .id("surface-page")
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .height(Length::Percent(1.))
                            .padding(8.)
                            .gap(10.)
                            .clip(true)
                            .background(theme.background)
                            .foreground(theme.on_background),
                    ),
            )
            .children(content)
        } else {
            theme.page(content)
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        serde_json::json!({
            "visible": self.visible,
            "compact": self.compact,
            "text_scale": self.text_scale(),
            "editor": self.editor,
            "body_sample": BODY_SAMPLE,
            "display_sample": DISPLAY_SAMPLE,
            "wrap_sample": WRAP_SAMPLE,
        })
    }
}
