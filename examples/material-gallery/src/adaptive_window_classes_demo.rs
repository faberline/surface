use surface::{Align, Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::View;
use surface_material::{
    adaptive::{WindowHeightSizeClass, WindowSizeClass, WindowWidthSizeClass},
    typography, ButtonKind, ChoiceState, Theme,
};

use crate::Message;

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "adaptive-window-classes-demo-show";
const BACK: &str = "adaptive-window-classes-demo-back";
const CONTENT: &str = "adaptive-window-classes-demo-content";

#[derive(Clone)]
pub enum AdaptiveWindowClassesEvent {
    Show,
    Back,
    ToggleDirection,
    ToggleLargeText,
}

pub(crate) struct AdaptiveWindowClassesDemo {
    visible: bool,
    viewport: (f32, f32),
    rtl: bool,
    large_text: bool,
}

impl Default for AdaptiveWindowClassesDemo {
    fn default() -> Self {
        Self {
            visible: false,
            viewport: (960., 760.),
            rtl: false,
            large_text: false,
        }
    }
}

impl AdaptiveWindowClassesDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let previous = std::mem::replace(&mut self.viewport, (width, height));
        self.visible && previous != self.viewport
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn update(&mut self, event: AdaptiveWindowClassesEvent) {
        match event {
            AdaptiveWindowClassesEvent::Show => self.visible = true,
            AdaptiveWindowClassesEvent::Back => self.leave(),
            AdaptiveWindowClassesEvent::ToggleDirection => self.rtl = !self.rtl,
            AdaptiveWindowClassesEvent::ToggleLargeText => self.large_text = !self.large_text,
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "視窗大小類別",
                ButtonKind::Outlined,
                false,
                Message::AdaptiveWindowClasses(AdaptiveWindowClassesEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        use AdaptiveWindowClassesEvent::{Back, ToggleDirection, ToggleLargeText};

        let direction = if self.rtl {
            "右至左（RTL）"
        } else {
            "左至右（LTR）"
        };
        let scale = if self.large_text { "200%" } else { "100%" };
        let classified = WindowSizeClass::from_dp(self.viewport.0, self.viewport.1);
        let width_class = classified.map(|value| width_name(value.width));
        let height_class = classified.map(|value| height_name(value.height));
        let alignment = if self.rtl {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let line = |id: &str, text: &str| line(theme, id, text, alignment);

        let controls = Node::new(Role::Group, "").styled(
            Style::row()
                .width(Length::Percent(1.))
                .gap(8.)
                .wrap(true)
                .align(Align::Center),
        );
        let controls = if self.rtl {
            controls.reverse_row()
        } else {
            controls
        };
        let controls = View::new(controls).children([
            theme
                .tonal_button(BACK, "返回", Message::AdaptiveWindowClasses(Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme
                .segmented_button(
                    "adaptive-window-classes-demo-theme",
                    "深色",
                    choice(dark),
                    Message::Theme,
                )
                .accessible_activation(),
            theme
                .segmented_button(
                    "adaptive-window-classes-demo-rtl",
                    "右至左",
                    choice(self.rtl),
                    Message::AdaptiveWindowClasses(ToggleDirection),
                )
                .accessible_activation(),
            theme
                .segmented_button(
                    "adaptive-window-classes-demo-large-text",
                    "大字",
                    choice(self.large_text),
                    Message::AdaptiveWindowClasses(ToggleLargeText),
                )
                .accessible_activation(),
        ]);

        let mut body = Vec::new();
        body.push(heading(
            theme,
            "adaptive-window-classes-demo-title",
            "視窗大小類別",
            alignment,
        ));
        body.push(line(
            "adaptive-window-classes-demo-size",
            &format!(
                "目前可用視窗：{:.0} × {:.0} dp",
                self.viewport.0, self.viewport.1
            ),
        ));
        body.push(line(
            "adaptive-window-classes-demo-width",
            &format!("寬度類別：{}", width_class.unwrap_or("無法分類")),
        ));
        body.push(line(
            "adaptive-window-classes-demo-height",
            &format!("高度類別：{}", height_class.unwrap_or("無法分類")),
        ));
        body.push(line(
            "adaptive-window-classes-demo-direction",
            &format!("閱讀方向：{direction}"),
        ));
        body.push(line(
            "adaptive-window-classes-demo-text-scale",
            &format!("文字大小偏好：{scale}"),
        ));
        body.push(line(
            "adaptive-window-classes-demo-width-breakpoints",
            "寬度類別分界為 600、840、1200 和 1600 dp。",
        ));
        body.push(line(
            "adaptive-window-classes-demo-height-breakpoints",
            "高度類別分界為 480 和 900 dp。",
        ));
        let fallback = match classified.map(|value| value.height) {
            Some(WindowHeightSizeClass::Compact) => {
                "短視窗備用配置：返回動作保持可見，以下說明可分頁捲動。"
            }
            Some(_) => "內容依可用高度排版；視窗大小變更時重新分類。",
            None => "目前的邏輯尺寸無效；保留返回動作，等待新的視窗尺寸。",
        };
        body.push(line("adaptive-window-classes-demo-fallback", fallback));

        let content = View::new(
            Node::new(Role::Group, "視窗類別說明").id(CONTENT).styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .height(Length::Px(0.))
                    .grow(1.)
                    .gap(10.)
                    .clip(true),
            ),
        )
        .accessibility_scroll_pages()
        .children(body);

        View::new(
            Node::new(Role::Window, "視窗大小類別")
                .id("surface-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .align(Align::Stretch)
                        .padding(12.)
                        .gap(8.)
                        .background(theme.background)
                        .foreground(theme.on_background)
                        .clip(true),
                ),
        )
        .children([controls, content])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        let classified = WindowSizeClass::from_dp(self.viewport.0, self.viewport.1);
        serde_json::json!({
            "visible": self.visible,
            "document": "surface-page",
            "viewport_dp": { "width": self.viewport.0, "height": self.viewport.1 },
            "width_class": classified.map(|value| width_name(value.width)),
            "height_class": classified.map(|value| height_name(value.height)),
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
            "back_id": BACK,
        })
    }
}

fn width_name(class: WindowWidthSizeClass) -> &'static str {
    match class {
        WindowWidthSizeClass::Compact => "Compact",
        WindowWidthSizeClass::Medium => "Medium",
        WindowWidthSizeClass::Expanded => "Expanded",
        WindowWidthSizeClass::Large => "Large",
        WindowWidthSizeClass::ExtraLarge => "Extra large",
    }
}

fn height_name(class: WindowHeightSizeClass) -> &'static str {
    match class {
        WindowHeightSizeClass::Compact => "Compact",
        WindowHeightSizeClass::Medium => "Medium",
        WindowHeightSizeClass::Expanded => "Expanded",
    }
}

fn heading(theme: &Theme, id: &str, text: &str, alignment: TextAlignment) -> View<Message> {
    View::new(
        Node::new(Role::Heading, text)
            .id(id)
            .text(text)
            .text_alignment(alignment)
            .text_scaling(TextScaling::Expand)
            .styled(
                Style::column()
                    .with_text_style(typography::TITLE_LARGE)
                    .foreground(theme.on_background),
            ),
    )
}

fn line(theme: &Theme, id: &str, text: &str, alignment: TextAlignment) -> View<Message> {
    View::new(
        Node::new(Role::Text, text)
            .id(id)
            .text(text)
            .text_alignment(alignment)
            .text_scaling(TextScaling::Expand)
            .styled(
                Style::default()
                    .with_text_style(typography::BODY_LARGE)
                    .foreground(theme.colors.on_surface),
            ),
    )
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}
