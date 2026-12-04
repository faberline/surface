//! Interactive Material state-layer and focus specimens.
use surface::{Align, Corners, Length, Node, Role, Style};
use surface_app::{DisplayContrast, View};
use surface_material::{
    shape::LayoutDirection, ButtonOptions, CardAction, CardContent, CardInteraction, CardKind,
    ListItem, ListLines, ListMode, ListOptions, ListStyle, MaterialCardOptions, Theme,
};

use crate::{scroll_field_demo::control_row, Message};

pub(crate) const SHOW: &str = "state-layers-demo-show";
const BACK: &str = "state-layers-demo-back";
const ENABLED: &str = "state-layers-demo-button";
const DISABLED: &str = "state-layers-demo-disabled";
const FALLBACK: &str = "state-layers-demo-fallback";
const CARD: &str = "state-layers-demo-card";
const DISABLED_CARD: &str = "state-layers-demo-disabled-card";
const SELECTED_ROW: &str = "state-layers-demo-selected-row";
const OTHER_ROW: &str = "state-layers-demo-other-row";
const DISABLED_ROW: &str = "state-layers-demo-disabled-row";

#[derive(Clone)]
pub enum StateLayersEvent {
    Open,
    Back,
    Direction,
    Scale,
    ButtonAction,
    CardAction,
    SelectRow(&'static str),
}

pub(crate) struct StateLayersDemo {
    open: bool,
    rtl: bool,
    large: bool,
    selected_row: &'static str,
    button_actions: u32,
    card_actions: u32,
}

impl Default for StateLayersDemo {
    fn default() -> Self {
        Self {
            open: false,
            rtl: false,
            large: false,
            selected_row: SELECTED_ROW,
            button_actions: 0,
            card_actions: 0,
        }
    }
}

impl StateLayersDemo {
    pub(crate) fn visible(&self) -> bool {
        self.open
    }

    pub(crate) fn leave(&mut self) {
        self.open = false;
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn update(&mut self, event: StateLayersEvent) {
        match event {
            StateLayersEvent::Open => self.open = true,
            StateLayersEvent::Back => self.leave(),
            StateLayersEvent::Direction => self.rtl = !self.rtl,
            StateLayersEvent::Scale => self.large = !self.large,
            StateLayersEvent::ButtonAction => {
                self.button_actions = self.button_actions.saturating_add(1)
            }
            StateLayersEvent::CardAction => self.card_actions = self.card_actions.saturating_add(1),
            StateLayersEvent::SelectRow(id) => self.selected_row = id,
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        let open = Message::StateLayers(StateLayersEvent::Open);
        theme
            .tonal_button(SHOW, "狀態層與焦點", open.clone())
            .on_press_then_focus(open, BACK)
            .accessible_activation()
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        contrast: DisplayContrast,
    ) -> View<Message> {
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let action = Message::StateLayers(StateLayersEvent::ButtonAction);
        let button = |id, label, disabled| {
            let mut options = ButtonOptions::new(id, label, 240.);
            options.direction = direction;
            options.text_scale = self.text_scale();
            options.disabled = disabled;
            theme
                .button_with_options(options, action.clone())
                .expect("valid interaction sample metrics")
        };
        let card = |id, name, disabled| {
            theme.material_action_card(
                MaterialCardOptions {
                    id,
                    name,
                    kind: CardKind::Filled,
                    direction,
                    disabled,
                    interaction: CardInteraction::Rest,
                    restore_focus_to: Some(BACK),
                },
                CardContent {
                    title: Some(name),
                    subtitle: None,
                    supporting: None,
                    media: None,
                    body: None,
                },
                CardAction::Press(Message::StateLayers(StateLayersEvent::CardAction)),
            )
        };
        let list = theme.list_with_display_contrast(
            ListOptions {
                id: "state-layers-demo-list",
                name: "選取項目",
                style: ListStyle::Standard,
                mode: ListMode::SingleSelect {
                    selected_id: Some(self.selected_row),
                },
                direction,
            },
            [
                (SELECTED_ROW, "主要項目", false),
                (OTHER_ROW, "另一項", false),
                (DISABLED_ROW, "停用項目", true),
            ]
            .map(|(id, headline, disabled)| ListItem {
                id,
                headline,
                overline: None,
                supporting: None,
                leading: None,
                trailing: None,
                lines: ListLines::One,
                disabled,
                on_activate: (!disabled)
                    .then_some(Message::StateLayers(StateLayersEvent::SelectRow(id))),
            }),
            contrast,
        );
        let fallback = View::new(
            Node::new(Role::Button, "共用狀態")
                .id(FALLBACK)
                .text("共用狀態")
                .styled(
                    Style::row()
                        .align(Align::Center)
                        .justify(Align::Center)
                        .width(Length::Px(168.))
                        .height(Length::Px(56.))
                        .padding(8.)
                        .corners(Corners::all(16.))
                        .background(theme.colors.surface_container_high)
                        .foreground(theme.colors.on_surface)
                        .state_layer(theme.colors.on_surface),
                )
                .focus_color(theme.colors.primary)
                .focus_outline_width(3.)
                .press_ripple_on_focusable(),
        )
        .on_press(action.clone())
        .accessible_activation();
        let scroll = View::new(
            Node::new(Role::Group, "狀態範例")
                .id("state-layers-demo-scroll")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Px(0.))
                        .grow(1.)
                        .padding(8.)
                        .gap(12.)
                        .clip(true),
                ),
        )
        .accessibility_scroll_pages()
        .vertical_touch_scroll()
        .children([
            theme.text(
                "state-layers-demo-description",
                "使用滑鼠或鍵盤操作控制項。",
            ),
            theme.text("state-layers-demo-buttons-heading", "實心按鈕"),
            control_row(vec![
                button(ENABLED, "儲存", false),
                button(DISABLED, "停用", true),
            ]),
            theme.text(
                "state-layers-demo-button-count",
                format!("按鈕動作：{}", self.button_actions),
            ),
            control_row(vec![fallback]),
            list,
            theme.text("state-layers-demo-cards-heading", "填色卡片"),
            card(CARD, "詳細資料", false),
            card(DISABLED_CARD, "停用卡片", true),
            theme.text(
                "state-layers-demo-card-count",
                format!("卡片動作：{}", self.card_actions),
            ),
        ]);
        View::new(
            Node::new(Role::Window, "狀態層與焦點")
                .id("state-layers-demo")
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
            theme.heading("state-layers-demo-title", "狀態層與焦點"),
            control_row(vec![
                theme
                    .tonal_button(BACK, "返回", Message::StateLayers(StateLayersEvent::Back))
                    .on_press_then_focus(Message::StateLayers(StateLayersEvent::Back), SHOW)
                    .accessible_activation(),
                theme
                    .tonal_button(
                        "state-layers-demo-mode",
                        if dark { "淺色" } else { "深色" },
                        Message::Theme,
                    )
                    .accessible_activation(),
                theme
                    .tonal_button(
                        "state-layers-demo-direction",
                        if self.rtl { "右至左" } else { "左至右" },
                        Message::StateLayers(StateLayersEvent::Direction),
                    )
                    .accessible_activation(),
                theme
                    .tonal_button(
                        "state-layers-demo-scale",
                        if self.large { "200%" } else { "100%" },
                        Message::StateLayers(StateLayersEvent::Scale),
                    )
                    .accessible_activation(),
            ]),
            scroll,
        ])
        .restore_focus_in_subtree_on_removal(SHOW)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, dark: bool) -> serde_json::Value {
        serde_json::json!({
            "open": self.open,
            "dark": dark,
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
            "selected_row": self.selected_row,
            "button_actions": self.button_actions,
            "card_actions": self.card_actions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gallery;
    use surface_app::Runtime;

    #[test]
    fn state_layers_route_mounts() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        runtime.apply(Message::Section(3)).unwrap();
        assert!(runtime.activate(SHOW).unwrap());
        for specimen in [ENABLED, DISABLED, CARD, DISABLED_CARD] {
            assert!(runtime.dom().by_id(specimen).is_some(), "{specimen}");
        }
    }
}
