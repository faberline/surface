use crate::Message;
use std::rc::Rc;
use surface::{Align, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, PointDrag, PointDragSession, View};
use surface_material::{
    ButtonKind, LoadingIndicatorMotion, LoadingIndicatorOptions, LoadingKind, Theme,
};

const SHOW: &str = "loading-pull-refresh-show";
const BACK: &str = "loading-pull-refresh-back";
const SCROLL: &str = "loading-pull-refresh-scroll";
const ANCHOR: &str = "loading-pull-refresh-anchor";
const THRESHOLD: f32 = 64.;

#[derive(Clone, Copy)]
pub enum PullRefreshEvent {
    Open,
    Back,
    Refresh,
    Complete,
    ToggleDirection,
    ToggleLargeText,
    Gesture { event: PointDrag, at_top: bool },
}
#[derive(Default)]
pub(crate) struct PullRefreshDemo {
    visible: bool,
    busy: bool,
    requests: usize,
    distance: f32,
    tracking: bool,
    invalidated: bool,
    rtl: bool,
    large_text: bool,
    session: PointDragSession,
    motion: LoadingIndicatorMotion,
}
impl PullRefreshDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }
    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }
    pub(crate) fn leave(&mut self) {
        *self = Self::default();
    }
    fn refresh(&mut self) {
        if !self.busy {
            self.requests += 1;
            self.busy = true;
        }
        self.distance = 0.;
        self.tracking = false;
        self.invalidated = false;
    }
    pub(crate) fn update(&mut self, event: PullRefreshEvent) {
        match event {
            PullRefreshEvent::Open => self.visible = true,
            PullRefreshEvent::Back => self.leave(),
            PullRefreshEvent::Refresh => self.refresh(),
            PullRefreshEvent::ToggleDirection => self.rtl = !self.rtl,
            PullRefreshEvent::ToggleLargeText => self.large_text = !self.large_text,
            PullRefreshEvent::Complete => {
                self.busy = false;
                self.motion = LoadingIndicatorMotion::default();
            }
            PullRefreshEvent::Gesture { event, at_top } => match event {
                PointDrag::Move { origin, position } => {
                    if self.busy {
                        return;
                    }
                    self.tracking = true;
                    self.invalidated |= !at_top;
                    self.distance = if self.invalidated {
                        0.
                    } else {
                        (position.1 - origin.1).clamp(0., THRESHOLD)
                    };
                }
                PointDrag::End { origin, position } => {
                    let trigger = !self.busy
                        && self.tracking
                        && !self.invalidated
                        && at_top
                        && position.1 - origin.1 >= THRESHOLD;
                    self.distance = 0.;
                    self.tracking = false;
                    self.invalidated = false;
                    if trigger {
                        self.refresh();
                    }
                }
                PointDrag::Cancel | PointDrag::Tap { .. } => {
                    self.distance = 0.;
                    self.tracking = false;
                    self.invalidated = false;
                }
                _ => {
                    self.distance = 0.;
                    self.tracking = false;
                    self.invalidated = true;
                }
            },
        }
    }
    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        self.motion.advance(frame, self.visible && self.busy)
    }
    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "下拉更新",
                ButtonKind::Outlined,
                false,
                Message::PullRefresh(PullRefreshEvent::Open),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }
    pub(crate) fn view(&self, theme: &Theme, dark: bool) -> View<Message> {
        let ids: Rc<[String]> = vec![SCROLL.to_owned(), ANCHOR.to_owned()].into();
        let handle_node = Node::new(Role::Group, "下拉區域")
            .id("loading-pull-refresh-handle")
            .styled(
                Style::row()
                    .width(Length::Percent(1.))
                    .height(Length::Px(72.))
                    .align(Align::Center)
                    .gap(12.),
            );
        let handle = View::new(if self.rtl {
            handle_node.reverse_row()
        } else {
            handle_node
        })
        .on_point_drag_with_layout(self.session.clone(), ids, |event, _, layout| {
            let mut targets = layout.targets();
            let scroll = targets.next().and_then(|(_, item)| item);
            let anchor = targets.next().and_then(|(_, item)| item);
            let at_top = match (scroll, anchor) {
                (Some(scroll), Some(anchor)) => {
                    let s = scroll.bounds;
                    let a = anchor.bounds;
                    s.height > 0.
                        && a.height > 0.
                        && (s.y - a.y).abs() <= 0.5
                        && a.y >= scroll.clip.y - 0.5
                        && a.y + a.height <= scroll.clip.y + scroll.clip.height + 0.5
                }
                _ => false,
            };
            Some(Message::PullRefresh(PullRefreshEvent::Gesture {
                event,
                at_top,
            }))
        })
        .children([
            if self.busy {
                theme.loading_indicator_with_motion(
                    LoadingIndicatorOptions {
                        id: "loading-pull-refresh-indicator",
                        name: "重新整理中",
                        kind: LoadingKind::Contained,
                        size: 48.,
                    },
                    &self.motion,
                )
            } else if self.tracking && !self.invalidated {
                theme.loading_indicator_with_progress(
                    LoadingIndicatorOptions {
                        id: "loading-pull-refresh-indicator",
                        name: "下拉進度",
                        kind: LoadingKind::Contained,
                        size: 48.,
                    },
                    self.distance / THRESHOLD,
                )
            } else {
                View::new(
                    Node::new(Role::Group, "")
                        .id("loading-pull-refresh-placeholder")
                        .styled(
                            Style::default()
                                .width(Length::Px(48.))
                                .height(Length::Px(48.)),
                        ),
                )
            },
            theme.text(
                "loading-pull-refresh-prompt",
                if self.busy {
                    "重新整理中"
                } else {
                    "在此下拉更新"
                },
            ),
        ]);
        let list = View::new(
            Node::new(Role::Group, "更新項目").id(SCROLL).styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .height(Length::Px(0.))
                    .grow(1.)
                    .clip(true),
            ),
        )
        .accessibility_scroll_pages()
        .children(
            std::iter::once(theme.text(ANCHOR, "最新項目")).chain((1..=36).map(|i| {
                theme.text(
                    &format!("loading-pull-refresh-row-{i}"),
                    format!("項目 {i}"),
                )
            })),
        );
        View::new(
            Node::new(Role::Window, "下拉更新")
                .id("loading-pull-refresh-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(12.)
                        .gap(8.)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([
            theme.heading("loading-pull-refresh-title", "下拉更新"),
            crate::scroll_field_demo::control_row(vec![
                theme
                    .tonal_button(BACK, "返回", Message::PullRefresh(PullRefreshEvent::Back))
                    .restore_focus_on_removal(SHOW)
                    .accessible_activation(),
                theme
                    .button_with(
                        "loading-pull-refresh-action",
                        "重新整理",
                        ButtonKind::Tonal,
                        self.busy,
                        Message::PullRefresh(PullRefreshEvent::Refresh),
                    )
                    .restore_focus_on_removal("loading-pull-refresh-complete")
                    .accessible_activation(),
                theme
                    .button_with(
                        "loading-pull-refresh-complete",
                        "完成",
                        ButtonKind::Tonal,
                        !self.busy,
                        Message::PullRefresh(PullRefreshEvent::Complete),
                    )
                    .restore_focus_on_removal("loading-pull-refresh-action")
                    .accessible_activation(),
            ]),
            crate::scroll_field_demo::control_row(vec![
                theme
                    .segmented_button(
                        "loading-pull-refresh-theme",
                        "深色",
                        surface_material::ChoiceState {
                            selected: dark,
                            disabled: false,
                        },
                        Message::Theme,
                    )
                    .accessible_activation(),
                theme
                    .segmented_button(
                        "loading-pull-refresh-rtl",
                        "右起",
                        surface_material::ChoiceState {
                            selected: self.rtl,
                            disabled: false,
                        },
                        Message::PullRefresh(PullRefreshEvent::ToggleDirection),
                    )
                    .accessible_activation(),
                theme
                    .segmented_button(
                        "loading-pull-refresh-large-text",
                        "大字",
                        surface_material::ChoiceState {
                            selected: self.large_text,
                            disabled: false,
                        },
                        Message::PullRefresh(PullRefreshEvent::ToggleLargeText),
                    )
                    .accessible_activation(),
            ]),
            theme.text(
                "loading-pull-refresh-count",
                format!("更新次數：{}", self.requests),
            ),
            handle,
            list,
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gallery;
    use surface::{Rect, TextMeasurer};
    use surface_app::{Application, Event, Runtime, ScrollTarget};
    struct Fonts;
    impl TextMeasurer for Fonts {
        fn measure(&mut self, text: &str, size: f32, max: Option<f32>) -> (f32, f32) {
            let width = text.chars().count() as f32 * size * 0.5;
            (width.min(max.unwrap_or(width)), size * 1.5)
        }
    }
    fn draw(rt: &mut Runtime<Gallery>, w: f32, h: f32) {
        rt.render(w, h, &mut Fonts).unwrap();
    }
    fn rect(rt: &Runtime<Gallery>, id: &str) -> Rect {
        rt.computed().unwrap().nodes[rt.dom().by_id(id).unwrap().index()].bounds
    }
    fn down(rt: &mut Runtime<Gallery>, w: f32, h: f32) -> (f32, f32) {
        let b = rect(rt, "loading-pull-refresh-handle");
        let p = (b.x + b.width / 2., b.y + 12.);
        rt.dispatch_touch(Event::PointerDown { x: p.0, y: p.1 })
            .unwrap();
        draw(rt, w, h);
        p
    }
    fn mov(rt: &mut Runtime<Gallery>, p: (f32, f32), dy: f32, w: f32, h: f32) {
        rt.dispatch_touch(Event::PointerMove {
            x: p.0,
            y: p.1 + dy,
        })
        .unwrap();
        draw(rt, w, h);
    }
    fn up(rt: &mut Runtime<Gallery>, p: (f32, f32), dy: f32, w: f32, h: f32) {
        rt.dispatch_touch(Event::PointerUp {
            x: p.0,
            y: p.1 + dy,
        })
        .unwrap();
        draw(rt, w, h);
    }
    #[test]
    fn route_handles_threshold_cancel_busy_and_scroll_protection() {
        for (w, h) in [(960., 804.), (320., 640.)] {
            let mut rt = Runtime::new(Gallery::default()).unwrap();
            draw(&mut rt, w, h);
            rt.apply(Message::Section(1)).unwrap();
            draw(&mut rt, w, h);
            for _ in 0..160 {
                if rt.focused() == Some(SHOW) {
                    break;
                }
                rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
                draw(&mut rt, w, h);
            }
            assert_eq!(rt.focused(), Some(SHOW));
            rt.dispatch(Event::Activate).unwrap();
            draw(&mut rt, w, h);
            if w == 320. {
                for id in [
                    "loading-pull-refresh-theme",
                    "loading-pull-refresh-rtl",
                    "loading-pull-refresh-large-text",
                ] {
                    assert!(rt.activate(id).unwrap());
                    draw(&mut rt, w, h);
                }
                assert!(rt.app().dark && rt.app().pull_refresh_demo.rtl);
                assert_eq!(rt.app().text_scale(), 2.);
                for id in [
                    BACK,
                    "loading-pull-refresh-action",
                    "loading-pull-refresh-complete",
                    "loading-pull-refresh-theme",
                    "loading-pull-refresh-rtl",
                    "loading-pull-refresh-large-text",
                    "loading-pull-refresh-handle",
                    SCROLL,
                ] {
                    let item = &rt.computed().unwrap().nodes[rt.dom().by_id(id).unwrap().index()];
                    let (b, c) = (item.bounds, item.clip);
                    assert!(
                        b.width > 0.
                            && b.height > 0.
                            && b.x >= c.x
                            && b.y >= c.y
                            && b.x + b.width <= c.x + c.width
                            && b.y + b.height <= c.y + c.height,
                        "{id}: {b:?} {c:?}"
                    );
                }
                assert!(
                    rect(&rt, "loading-pull-refresh-placeholder").x
                        > rect(&rt, "loading-pull-refresh-prompt").x
                );
            }
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 63., w, h);
            up(&mut rt, p, 63., w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 0);
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 80., w, h);
            mov(&mut rt, p, 20., w, h);
            up(&mut rt, p, 20., w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 0);
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 80., w, h);
            rt.cancel_pointer().unwrap();
            draw(&mut rt, w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 0);
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 64., w, h);
            up(&mut rt, p, 64., w, h);
            assert!(rt.app().pull_refresh_demo.busy);
            assert_eq!(rt.app().pull_refresh_demo.requests, 1);
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 80., w, h);
            up(&mut rt, p, 80., w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 1);
            rt.set_reduced_motion(true);
            rt.set_time(0.);
            draw(&mut rt, w, h);
            let reduced_pose = rt.app().pull_refresh_demo.motion.pose();
            rt.set_time(1000.);
            draw(&mut rt, w, h);
            assert_eq!(rt.app().pull_refresh_demo.motion.pose(), reduced_pose);
            assert_eq!(rt.app().pull_refresh_demo.motion.elapsed_ms(), 0.);
            rt.apply(Message::PullRefresh(PullRefreshEvent::Refresh))
                .unwrap();
            draw(&mut rt, w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 1);
            rt.apply(Message::PullRefresh(PullRefreshEvent::Complete))
                .unwrap();
            draw(&mut rt, w, h);
            assert!(rt.scroll_to(SCROLL, ScrollTarget::Offset { x: 0., y: 100. }));
            draw(&mut rt, w, h);
            assert!(rt.scroll_metrics(SCROLL).unwrap().offset.1 > 0.);
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 80., w, h);
            up(&mut rt, p, 80., w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 1);
            assert!(rt.scroll_to(SCROLL, ScrollTarget::Top));
            draw(&mut rt, w, h);
            let p = down(&mut rt, w, h);
            mov(&mut rt, p, 80., w, h);
            assert!(rt.scroll_to(SCROLL, ScrollTarget::Offset { x: 0., y: 100. }));
            draw(&mut rt, w, h);
            up(&mut rt, p, 80., w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 1);
            let area = rect(&rt, SCROLL);
            let prior = rt.scroll_metrics(SCROLL).unwrap().offset.1;
            rt.dispatch(Event::Scroll {
                x: area.x + 20.,
                y: area.y + 20.,
                delta_x: 0.,
                delta_y: 70.,
            })
            .unwrap();
            draw(&mut rt, w, h);
            assert!(rt.scroll_metrics(SCROLL).unwrap().offset.1 > prior);
            for _ in 0..160 {
                if rt.focused() == Some("loading-pull-refresh-action") {
                    break;
                }
                rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
                draw(&mut rt, w, h);
            }
            assert_eq!(rt.focused(), Some("loading-pull-refresh-action"));
            rt.dispatch(Event::Activate).unwrap();
            draw(&mut rt, w, h);
            assert_eq!(rt.app().pull_refresh_demo.requests, 2);
            assert_eq!(rt.focused(), Some("loading-pull-refresh-complete"));
            let indicator = rt.dom().by_id("loading-pull-refresh-indicator").unwrap();
            let ax = rt.accessibility_frame().unwrap();
            assert_eq!(ax.node(indicator).unwrap().node.role(), Role::Progress);
            assert!(!ax.accepts_focus(indicator));
            assert!(ax.activation_target(indicator).is_none());
            assert!(rt
                .dom()
                .get(rt.dom().by_id("loading-pull-refresh-action").unwrap())
                .unwrap()
                .is_disabled());
            rt.dispatch(Event::Activate).unwrap();
            draw(&mut rt, w, h);
            assert!(!rt.app().pull_refresh_demo.busy);
            assert_eq!(rt.focused(), Some("loading-pull-refresh-action"));
            for _ in 0..160 {
                if rt.focused() == Some(BACK) {
                    break;
                }
                rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
                draw(&mut rt, w, h);
            }
            assert_eq!(rt.focused(), Some(BACK));
            rt.dispatch(Event::Activate).unwrap();
            draw(&mut rt, w, h);
            assert_eq!(rt.focused(), Some(SHOW));
        }
    }
}
