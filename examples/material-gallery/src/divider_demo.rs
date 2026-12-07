use surface::{Align, Length, Node, Role, Style, TextAlignment, TextStyle};
use surface_app::View;
use surface_material::{
    adaptive::WindowWidthSizeClass, shape::LayoutDirection, typography, ButtonKind, ChoiceState,
    DividerKind, DividerLayout, DividerWeight, ListItem, ListLines, ListMode, ListOptions,
    ListStyle, SideSheetContent, SideSheetEdge, SideSheetOptions, SideSheetPresentation,
    SideSheetStyle, Theme,
};

use crate::{scroll_field_demo::control_row, Message};

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "divider-demo-show";
const BACK: &str = "divider-demo-back";
const SHORT_VIEWPORT_HEIGHT: f32 = 400.;

#[derive(Clone)]
pub enum DividerDemoEvent {
    Show,
    Back,
    ToggleDirection,
    ToggleLargeText,
    ToggleWeight,
    OpenSheet,
    DismissSheet,
    ActivateRelated,
    ActivateSheet,
}

#[derive(Default)]
pub(crate) struct DividerDemo {
    visible: bool,
    rtl: bool,
    large_text: bool,
    heavy: bool,
    scroll_whole_page: bool,
    sheet_open: bool,
    related_activations: usize,
    sheet_activations: usize,
}

impl DividerDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.sheet_open = false;
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let scroll_whole_page = height < SHORT_VIEWPORT_HEIGHT
            || WindowWidthSizeClass::from_dp(width) == Some(WindowWidthSizeClass::Compact);
        let changed = self.scroll_whole_page != scroll_whole_page;
        self.scroll_whole_page = scroll_whole_page;
        self.visible && changed
    }

    pub(crate) fn update(&mut self, event: DividerDemoEvent) {
        use DividerDemoEvent::{
            ActivateRelated, ActivateSheet, Back, DismissSheet, OpenSheet, Show, ToggleDirection,
            ToggleLargeText, ToggleWeight,
        };
        match event {
            Show => self.visible = true,
            Back => self.leave(),
            ToggleDirection => self.rtl = !self.rtl,
            ToggleLargeText => self.large_text = !self.large_text,
            ToggleWeight => self.heavy = !self.heavy,
            OpenSheet => self.sheet_open = true,
            DismissSheet => self.sheet_open = false,
            ActivateRelated => self.related_activations += 1,
            ActivateSheet => self.sheet_activations += 1,
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "分隔線",
                ButtonKind::Outlined,
                false,
                Message::DividerDemo(DividerDemoEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        use DividerDemoEvent::{
            ActivateRelated, ActivateSheet, Back, DismissSheet, OpenSheet, ToggleDirection,
            ToggleLargeText, ToggleWeight,
        };
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let text_alignment = if self.rtl {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let weight = if self.heavy {
            DividerWeight::Heavy
        } else {
            DividerWeight::Regular
        };
        let horizontal = |id, kind| {
            theme.decorative_divider_with_weight(
                id,
                DividerLayout::Horizontal { kind, direction },
                weight,
            )
        };
        let heading = |id: &str, label: &str, typography: TextStyle| {
            View::new(
                Node::new(Role::Heading, label)
                    .id(id)
                    .text(label)
                    .text_alignment(text_alignment)
                    .styled(
                        Style::column()
                            .with_text_style(typography)
                            .foreground(theme.on_background),
                    ),
            )
        };
        let text = |id: &str, label: String| {
            View::new(
                Node::new(Role::Text, label.clone())
                    .id(id)
                    .text(label)
                    .text_alignment(text_alignment)
                    .styled(
                        Style::column()
                            .with_text_style(typography::BODY_LARGE)
                            .foreground(theme.on_background),
                    ),
            )
        };
        let named_heading = |id: &str, label: &str| heading(id, label, typography::TITLE_MEDIUM);
        let sample = |id: &str, label: &str, divider| {
            View::new(Node::new(Role::Group, "").styled(Style::column().gap(4.)))
                .children([named_heading(id, label), divider])
        };
        let vertical_row = Node::new(Role::Group, "").styled(
            Style::row()
                .align(Align::Center)
                .gap(16.)
                .height(Length::Px(64.))
                .width(Length::Percent(1.)),
        );
        let vertical_row = if self.rtl {
            vertical_row.reverse_row()
        } else {
            vertical_row
        };
        let vertical = View::new(vertical_row).children([
            theme.text("divider-demo-items", "項目"),
            theme.decorative_divider_with_weight(
                "divider-demo-vertical",
                DividerLayout::Vertical,
                weight,
            ),
            theme.text("divider-demo-notes", "備註"),
        ]);
        let item = |id, headline, event| ListItem {
            id,
            headline,
            overline: None,
            supporting: None,
            leading: None,
            trailing: None,
            lines: ListLines::One,
            disabled: false,
            on_activate: Some(Message::DividerDemo(event)),
        };
        let related_list = theme.list_with_dividers(
            ListOptions {
                id: "divider-demo-related-list",
                name: "相關項目",
                style: ListStyle::Baseline,
                mode: ListMode::Action,
                direction,
            },
            [
                item("divider-demo-related-a", "草稿設定", ActivateRelated),
                item("divider-demo-related-b", "草稿版本", ActivateRelated),
            ],
            |id| {
                (id == "divider-demo-related-a")
                    .then_some(("divider-demo-related-rule", DividerKind::Inset))
            },
        );
        let related =
            View::new(Node::new(Role::Group, "相關項目範例").styled(Style::column().gap(8.)))
                .children([
                    named_heading("divider-demo-related-heading", "相關項目"),
                    related_list,
                ]);
        let unrelated =
            View::new(Node::new(Role::Group, "不相關項目範例").styled(Style::column().gap(8.)))
                .children([
                    named_heading("divider-demo-unrelated-heading", "其他內容"),
                    theme.decorative_divider(
                        "divider-demo-unrelated-divider",
                        DividerLayout::Horizontal {
                            kind: DividerKind::Full,
                            direction,
                        },
                    ),
                    text(
                        "divider-demo-unrelated-copy",
                        "這一區與上方草稿項目無關。".into(),
                    ),
                ]);
        let heavy_break = View::new(
            Node::new(Role::Group, "主要區段分隔線範例")
                .id("divider-demo-heavy-break-group")
                .styled(Style::column().gap(16.)),
        )
        .children([
            named_heading("divider-demo-heavy-before", "目前工作"),
            theme.decorative_divider_with_weight(
                "divider-demo-heavy-major-break",
                DividerLayout::Horizontal {
                    kind: DividerKind::Full,
                    direction,
                },
                DividerWeight::Heavy,
            ),
            named_heading("divider-demo-heavy-after", "封存工作"),
        ]);
        let composition = View::new(
            Node::new(Role::Group, "清單與側邊面板中的分隔線")
                .id("divider-demo-composition")
                .styled(Style::column().gap(16.)),
        )
        .children([
            named_heading("divider-demo-composition-heading", "清單與側邊面板"),
            related,
            unrelated,
            heavy_break,
            text(
                "divider-demo-activation-status",
                format!(
                    "清單操作 {} 次；面板操作 {} 次",
                    self.related_activations, self.sheet_activations
                ),
            ),
            theme
                .tonal_button(
                    "divider-demo-sheet-open",
                    "開啟分隔線細節",
                    Message::DividerDemo(OpenSheet),
                )
                .accessible_activation(),
        ]);
        let toggle = |id, label, selected, event| {
            theme
                .segmented_button(
                    id,
                    label,
                    ChoiceState {
                        selected,
                        disabled: false,
                    },
                    Message::DividerDemo(event),
                )
                .accessible_activation()
        };
        let controls = control_row(vec![
            theme
                .tonal_button(BACK, "返回", Message::DividerDemo(Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme
                .switch(
                    "divider-demo-theme",
                    "深色",
                    ChoiceState {
                        selected: dark,
                        disabled: false,
                    },
                    Message::Theme,
                )
                .accessible_activation(),
            toggle("divider-demo-rtl", "右起", self.rtl, ToggleDirection),
            toggle(
                "divider-demo-large-text",
                "大字",
                self.large_text,
                ToggleLargeText,
            ),
            toggle("divider-demo-weight", "粗線", self.heavy, ToggleWeight),
        ]);
        let scroll = View::new(
            Node::new(Role::Group, "分隔線範例")
                .id("divider-demo-scroll")
                .styled(Style {
                    height: Length::Px(0.),
                    min_height: if self.scroll_whole_page { 0. } else { 140. },
                    max_height: Length::Percent(1.),
                    grow: 1.,
                    clip: true,
                    ..Style::column()
                }),
        )
        .vertical_touch_scroll()
        .accessibility_scroll_pages();
        let samples = [
            sample(
                "divider-demo-full-label",
                "全寬",
                horizontal("divider-demo-full", DividerKind::Full),
            ),
            sample(
                "divider-demo-inset-label",
                "單側內縮",
                horizontal("divider-demo-inset", DividerKind::Inset),
            ),
            sample(
                "divider-demo-middle-label",
                "兩側內縮",
                horizontal("divider-demo-middle", DividerKind::MiddleInset),
            ),
            sample("divider-demo-vertical-label", "垂直", vertical),
            composition,
        ];
        let title = heading("divider-demo-title", "分隔線", typography::HEADLINE_LARGE);
        let body = View::new(
            Node::new(Role::Group, "分隔線")
                .id("divider-demo-body")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(28.)
                        .gap(24.)
                        .clip(true)
                        .background(theme.colors.surface)
                        .foreground(theme.colors.on_surface),
                ),
        );
        let body = if self.scroll_whole_page {
            let spacer = View::new(
                Node::new(Role::Group, "").styled(Style::column().height(Length::Px(24.))),
            );
            let header = View::new(Node::new(Role::Group, "").styled(Style::column().gap(24.)))
                .children([title, controls]);
            body.children([scroll.children([header, spacer].into_iter().chain(samples))])
        } else {
            body.children([title, controls, scroll.children(samples)])
        };
        let sheet = theme.side_sheet(
            SideSheetOptions {
                id: "divider-demo-sheet-panel",
                title: "分隔線細節",
                close_label: "關閉分隔線細節",
                restore_focus_to: "divider-demo-sheet-open",
                presentation: SideSheetPresentation::Modal,
                style: SideSheetStyle::Docked,
                edge: SideSheetEdge::End,
                direction,
            },
            self.sheet_open,
            SideSheetContent {
                body,
                panel: View::new(
                    Node::new(Role::Group, "分隔線細節面板").styled(Style::column().gap(12.)),
                )
                .children([
                    theme.list_with_dividers(
                        ListOptions {
                            id: "divider-demo-sheet-list",
                            name: "草稿細節",
                            style: ListStyle::Baseline,
                            mode: ListMode::Action,
                            direction,
                        },
                        [
                            item("divider-demo-sheet-item-a", "草稿名稱", ActivateSheet),
                            item("divider-demo-sheet-item-b", "草稿位置", ActivateSheet),
                        ],
                        |id| {
                            (id == "divider-demo-sheet-item-a")
                                .then_some(("divider-demo-sheet-inset", DividerKind::Inset))
                        },
                    ),
                    theme.decorative_divider_with_weight(
                        "divider-demo-sheet-full",
                        DividerLayout::Horizontal {
                            kind: DividerKind::Full,
                            direction,
                        },
                        DividerWeight::Regular,
                    ),
                    named_heading("divider-demo-sheet-unrelated-heading", "其他資料"),
                    text(
                        "divider-demo-sheet-unrelated-copy",
                        "此處內容與草稿設定無關。".into(),
                    ),
                ]),
                on_dismiss: Message::DividerDemo(DismissSheet),
            },
        );
        View::new(
            Node::new(Role::Window, "分隔線").id("surface-page").styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .height(Length::Percent(1.))
                    .clip(true)
                    .background(theme.colors.surface),
            ),
        )
        .children([sheet])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        serde_json::json!({
            "sheet_open": self.sheet_open,
            "related_activations": self.related_activations,
            "sheet_activations": self.sheet_activations,
            "outline_variant": theme.colors.outline_variant,
        })
    }
}
