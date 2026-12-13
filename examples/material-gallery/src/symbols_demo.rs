use surface::{Align, Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::View;
use surface_material::{typography, ButtonKind, IconSize, MaterialSymbol, Theme};

use crate::Message;

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "symbols-demo-show";
const BACK: &str = "symbols-demo-back";
const SIZES: [(IconSize, &str); 5] = [
    (IconSize::Dp16, "16"),
    (IconSize::Dp20, "20"),
    (IconSize::Dp24, "24"),
    (IconSize::Dp40, "40"),
    (IconSize::Dp48, "48"),
];

#[derive(Clone)]
pub enum SymbolsDemoEvent {
    Open,
    Back,
    ToggleFilled,
    NextSize,
}

#[derive(Default)]
pub(crate) struct SymbolsDemo {
    visible: bool,
    filled: bool,
    /// An index in `SIZES`, counted from 24 dp.
    size: usize,
}

impl SymbolsDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
    }

    fn size(&self) -> (IconSize, &'static str) {
        // Index 0 is 24 dp, so the default page shows 24 dp.
        SIZES[(self.size + 2) % SIZES.len()]
    }

    pub(crate) fn update(&mut self, event: SymbolsDemoEvent) {
        match event {
            SymbolsDemoEvent::Open => self.visible = true,
            SymbolsDemoEvent::Back => self.leave(),
            SymbolsDemoEvent::ToggleFilled => self.filled = !self.filled,
            SymbolsDemoEvent::NextSize => self.size = (self.size + 1) % SIZES.len(),
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "Material Symbols 圖示",
                ButtonKind::Outlined,
                false,
                Message::SymbolsDemo(SymbolsDemoEvent::Open),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(&self, theme: &Theme) -> View<Message> {
        let event = Message::SymbolsDemo;
        let (size, size_name) = self.size();
        let button = |id: &str, label: &str, message: SymbolsDemoEvent| {
            theme
                .button_with(id, label, ButtonKind::Tonal, false, event(message))
                .accessible_activation()
        };
        let controls = View::new(
            Node::new(Role::Group, "顯示設定")
                .id("symbols-demo-controls")
                .styled(
                    Style::row()
                        .width(Length::Percent(1.))
                        .gap(8.)
                        .wrap(true)
                        .align(Align::Center),
                ),
        )
        .children([
            button(BACK, "返回", SymbolsDemoEvent::Back).restore_focus_on_removal(SHOW),
            button(
                "symbols-demo-filled",
                if self.filled {
                    "樣式：填滿"
                } else {
                    "樣式：外框"
                },
                SymbolsDemoEvent::ToggleFilled,
            ),
            button(
                "symbols-demo-size",
                &format!("大小：{size_name} dp"),
                SymbolsDemoEvent::NextSize,
            ),
        ]);
        let cells = MaterialSymbol::ALL.into_iter().map(|symbol| {
            let name = symbol.name();
            let icon = if self.filled {
                symbol.filled()
            } else {
                symbol.icon()
            };
            View::new(
                Node::new(Role::Group, name)
                    .id(format!("symbol-{name}"))
                    .styled(
                        Style::column()
                            .width(Length::Px(112.))
                            .gap(4.)
                            .padding(4.)
                            .align(Align::Center),
                    ),
            )
            .children([
                theme.decorative_icon(&format!("symbol-{name}-icon"), icon, size),
                View::new(
                    Node::new(Role::Text, "")
                        .id(format!("symbol-{name}-label"))
                        .text(name)
                        .text_alignment(TextAlignment::Center)
                        .text_scaling(TextScaling::Expand)
                        .styled(
                            Style::column()
                                .width(Length::Percent(1.))
                                .with_text_style(typography::LABEL_SMALL)
                                .foreground(theme.colors.on_surface_variant),
                        ),
                )
                .without_interaction(None),
            ])
            .without_interaction(None)
        });
        let grid = View::new(
            Node::new(Role::Group, "")
                .id("symbols-demo-grid")
                .styled(Style::row().width(Length::Percent(1.)).gap(4.).wrap(true)),
        )
        .children(cells);
        let scroll = View::new(
            Node::new(Role::Group, "圖示")
                .id("symbols-demo-scroll")
                .styled(Style {
                    height: Length::Px(0.),
                    min_height: 100.,
                    max_height: Length::Percent(1.),
                    grow: 1.,
                    clip: true,
                    ..Style::column()
                }),
        )
        .children([grid])
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        View::new(
            Node::new(Role::Window, "Material Symbols 圖示")
                .id("symbols-demo-page")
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
            theme.heading("symbols-demo-title", "Material Symbols 圖示"),
            controls,
            scroll,
        ])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        serde_json::json!({
            "visible": self.visible,
            "filled": self.filled,
            "size_dp": self.size().0.dp(),
            "count": MaterialSymbol::ALL.len(),
        })
    }
}
