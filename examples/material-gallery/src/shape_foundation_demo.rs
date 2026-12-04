//! Shared rounded shapes, clipping and corner interaction.
use crate::{scroll_field_demo::control_row, Message};
use std::sync::OnceLock;
use surface::{Corners, Insets, Length, Node, RasterImage, Role, Style, TextScaling, Transition};
use surface_app::View;
use surface_material::{
    motion::{duration, easing},
    shape::{self, LayoutDirection},
    Theme,
};

pub(crate) const SHOW: &str = "shape-foundation-show";
const BACK: &str = "shape-foundation-back";

#[derive(Clone)]
pub enum ShapeFoundationEvent {
    Open,
    Back,
    Direction,
    Scale,
    Select,
}

#[derive(Default)]
pub(crate) struct ShapeFoundationDemo {
    visible: bool,
    rtl: bool,
    large: bool,
    selected: bool,
}

fn image() -> &'static RasterImage {
    static IMAGE: OnceLock<RasterImage> = OnceLock::new();
    IMAGE.get_or_init(|| {
        let mut pixels = Vec::with_capacity(16 * 16 * 4);
        for y in 0..16 {
            for x in 0..16 {
                pixels.extend_from_slice(if (x / 4 + y / 4) % 2 == 0 {
                    &[103, 80, 164, 255]
                } else {
                    &[232, 221, 255, 255]
                });
            }
        }
        RasterImage::new(16, 16, pixels).expect("shape checker image")
    })
}

impl ShapeFoundationDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }
    pub(crate) fn leave(&mut self) {
        self.visible = false;
    }
    pub(crate) fn text_scale(&self) -> f32 {
        if self.large {
            2.
        } else {
            1.
        }
    }
    pub(crate) fn update(&mut self, event: ShapeFoundationEvent) {
        use ShapeFoundationEvent::*;
        match event {
            Open => self.visible = true,
            Back => self.leave(),
            Direction => self.rtl = !self.rtl,
            Scale => self.large = !self.large,
            Select => self.selected = !self.selected,
        }
    }
    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .tonal_button(
                SHOW,
                "圓角與裁切",
                Message::ShapeFoundation(ShapeFoundationEvent::Open),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }
    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        use ShapeFoundationEvent::*;
        let control = |id, label, event| {
            theme
                .tonal_button(id, label, Message::ShapeFoundation(event))
                .accessible_activation()
        };
        let controls = control_row(vec![
            control(BACK, "返回", Back).restore_focus_on_removal(SHOW),
            theme
                .tonal_button(
                    "shape-foundation-theme",
                    if dark { "淺色" } else { "深色" },
                    Message::Theme,
                )
                .accessible_activation(),
            control(
                "shape-foundation-rtl",
                if self.rtl { "右至左" } else { "左至右" },
                Direction,
            ),
            control(
                "shape-foundation-scale",
                if self.large { "200%" } else { "100%" },
                Scale,
            ),
        ]);
        let shapes = [
            (
                "start-ltr",
                "Start · LTR",
                shape::start(16., LayoutDirection::LeftToRight),
            ),
            (
                "end-ltr",
                "End · LTR",
                shape::end(16., LayoutDirection::LeftToRight),
            ),
            (
                "start-rtl",
                "Start · RTL",
                shape::start(16., LayoutDirection::RightToLeft),
            ),
            (
                "end-rtl",
                "End · RTL",
                shape::end(16., LayoutDirection::RightToLeft),
            ),
        ]
        .into_iter()
        .map(|(id, label, corners)| {
            View::new(
                Node::new(Role::Group, label)
                    .styled(Style::column().width(Length::Px(220.)).gap(4.)),
            )
            .children([
                theme.text(&format!("shape-foundation-{id}-label"), label),
                View::new(
                    Node::new(Role::Group, "")
                        .id(format!("shape-foundation-{id}"))
                        .styled(
                            Style::column()
                                .width(Length::Px(220.))
                                .height(Length::Px(48.))
                                .corners(corners)
                                .background(theme.colors.primary_container),
                        ),
                )
                .without_interaction(None),
            ])
            .without_interaction(None)
        });
        let row = View::new(
            Node::new(Role::Group, "邏輯圓角")
                .id("shape-foundation-corners")
                .styled(Style::row().width(Length::Percent(1.)).gap(8.).wrap(true)),
        )
        .children(shapes);
        let picture = View::new(
            Node::new(Role::Group, "")
                .id("shape-foundation-image")
                .styled(
                    Style::column()
                        .width(Length::Px(240.))
                        .height(Length::Px(92.))
                        .absolute(Insets {
                            left: Length::Px(-12.),
                            top: Length::Px(-4.),
                            ..Insets::default()
                        }),
                )
                .raster_image(image().clone()),
        )
        .without_interaction(None);
        let text = View::new(
            Node::new(Role::Text, "")
                .id("shape-foundation-text")
                .text("圖片與文字共同裁切")
                .text_scaling(TextScaling::Expand)
                .styled(
                    Style::row()
                        .width(Length::Px(240.))
                        .absolute(Insets {
                            left: Length::Px(-12.),
                            top: Length::Px(0.),
                            ..Insets::default()
                        })
                        .background(theme.colors.primary)
                        .foreground(theme.colors.on_primary),
                ),
        )
        .without_interaction(None);
        let inner = View::new(
            Node::new(Role::Group, "")
                .id("shape-foundation-rounded-inner")
                .styled(
                    Style::column()
                        .width(Length::Px(200.))
                        .height(Length::Px(72.))
                        .corners(Corners::all(16.))
                        .background(theme.colors.primary_container),
                )
                .clip_rounded_descendant_paint(16., None),
        )
        .children([picture, text])
        .without_interaction(None);
        let rounded = View::new(
            Node::new(Role::Group, "巢狀裁切")
                .id("shape-foundation-rounded-outer")
                .styled(
                    Style::column()
                        .width(Length::Px(216.))
                        .height(Length::Px(88.))
                        .padding(8.)
                        .corners(Corners::all(24.))
                        .background(theme.colors.surface_container_high),
                )
                .clip_rounded_descendant_paint(24., None),
        )
        .children([inner])
        .without_interaction(None);
        let rect = View::new(
            Node::new(Role::Group, "矩形裁切")
                .id("shape-foundation-rect-clip")
                .styled(
                    Style::column()
                        .width(Length::Px(216.))
                        .height(Length::Px(72.))
                        .corners(Corners::all(24.))
                        .background(theme.colors.primary_container)
                        .clip(true),
                ),
        )
        .children([View::new(
            Node::new(Role::Group, "")
                .id("shape-foundation-rect-image")
                .styled(
                    Style::column()
                        .width(Length::Px(216.))
                        .height(Length::Px(72.)),
                )
                .raster_image(image().clone()),
        )
        .without_interaction(None)])
        .without_interaction(None);
        let resting = if self.selected {
            shape::start(
                8.,
                if self.rtl {
                    LayoutDirection::RightToLeft
                } else {
                    LayoutDirection::LeftToRight
                },
            )
        } else {
            Corners::all(28.)
        };
        let motion_image = View::new(
            Node::new(Role::Group, "")
                .id("shape-foundation-motion-image")
                .styled(
                    Style::column()
                        .width(Length::Px(240.))
                        .height(Length::Px(64.))
                        .absolute(Insets {
                            left: Length::Px(-12.),
                            top: Length::Px(0.),
                            ..Insets::default()
                        }),
                )
                .raster_image(image().clone()),
        )
        .without_interaction(None);
        let motion_text = View::new(
            Node::new(Role::Text, "")
                .id("shape-foundation-motion-text")
                .text(if self.selected {
                    "已選取 · 圖片與文字"
                } else {
                    "選取 · 圖片與文字"
                })
                .styled(
                    Style::row()
                        .width(Length::Px(240.))
                        .absolute(Insets {
                            left: Length::Px(-12.),
                            top: Length::Px(0.),
                            ..Insets::default()
                        })
                        .background(theme.colors.primary)
                        .foreground(theme.colors.on_primary),
                ),
        )
        .without_interaction(None);
        let subject = View::new(
            Node::new(Role::Button, "變換圓角")
                .id("shape-foundation-motion")
                .checked(self.selected)
                .text_scaling(TextScaling::Expand)
                .focus_color(theme.colors.primary)
                .focus_outline_width(3.)
                .styled(
                    Style::row()
                        .width(Length::Px(216.))
                        .height(Length::Px(64.))
                        .padding(12.)
                        .corners(resting)
                        .transition(Transition::new(duration::MEDIUM3, easing::LINEAR))
                        .background(theme.colors.primary_container)
                        .foreground(theme.colors.on_primary_container),
                )
                .interaction_corners(None, Some(Corners::all(8.)), None)
                .animate_interaction_corners()
                .clip_descendants_to_presented_corners(),
        )
        .on_press(Message::ShapeFoundation(Select))
        .accessible_activation()
        .focus_on_pointer_release()
        .children([motion_image, motion_text]);
        let scroll = View::new(
            Node::new(Role::Group, "形狀樣本")
                .id("shape-foundation-scroll")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Px(0.))
                        .grow(1.)
                        .gap(12.)
                        .clip(true),
                ),
        )
        .children([
            theme.text("shape-foundation-description", "Start 和 End 跟隨方向。"),
            row,
            theme.text("shape-foundation-clip-label", "巢狀圓角裁切：圖片與文字"),
            rounded,
            theme.text("shape-foundation-rect-label", "一般矩形裁切"),
            rect,
            theme.text(
                "shape-foundation-motion-label",
                "切換圓角。圖片與文字會沿著變動中的輪廓裁切。",
            ),
            subject,
        ])
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        View::new(
            Node::new(Role::Window, "圓角與裁切")
                .id("shape-foundation-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(12.)
                        .gap(8.)
                        .clip(true)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([
            theme.heading("shape-foundation-title", "圓角與裁切"),
            controls,
            scroll,
        ])
        .restore_focus_in_subtree_on_removal(SHOW)
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, dark: bool) -> serde_json::Value {
        serde_json::json!({"visible":self.visible,"rtl":self.rtl,"text_scale":self.text_scale(),"selected":self.selected,"dark":dark})
    }
}
