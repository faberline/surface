use surface::{Color, Insets, Length, Node, PaintOp, Rect, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, ScrollbarVisibility, View};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Clicked,
    HideScroller,
}

struct ScrollApp {
    clicks: u32,
    show_scroller: bool,
    show_fixed_dialog: bool,
    show_modal: bool,
    button_over_track: bool,
    nested: bool,
}

impl Default for ScrollApp {
    fn default() -> Self {
        Self {
            clicks: 0,
            show_scroller: true,
            show_fixed_dialog: false,
            show_modal: false,
            button_over_track: false,
            nested: false,
        }
    }
}

impl Application for ScrollApp {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Clicked => self.clicks += 1,
            Msg::HideScroller => self.show_scroller = false,
        }
    }

    fn view(&self) -> View<Msg> {
        let mut children = Vec::new();

        if self.show_scroller {
            let mut scroller_children = Vec::new();
            if self.button_over_track {
                scroller_children.push(
                    View::new(
                        Node::new(Role::Button, "Cover").id("cover-btn").styled(
                            Style::default()
                                .width(Length::Px(100.))
                                .height(Length::Px(200.)),
                        ),
                    )
                    .on_press(Msg::Clicked),
                );
            }
            if self.nested {
                scroller_children.push(
                    View::new(
                        Node::new(Role::Group, "Inner").id("inner").styled(
                            Style::column()
                                .width(Length::Px(80.))
                                .height(Length::Px(120.))
                                .foreground(Color::rgb(40, 80, 120))
                                .clip(true),
                        ),
                    )
                    .children([View::new(
                        Node::new(Role::Group, "InnerTall").styled(
                            Style::default()
                                .width(Length::Px(80.))
                                .height(Length::Px(600.)),
                        ),
                    )]),
                );
            }
            scroller_children.push(View::new(
                Node::new(Role::Group, "Tall").styled(
                    Style::default()
                        .width(Length::Px(100.))
                        .height(Length::Px(1000.)),
                ),
            ));
            children.push(
                View::new(
                    Node::new(Role::Group, "List").id("list").styled(
                        Style::column()
                            .width(Length::Px(100.))
                            .height(Length::Px(200.))
                            .foreground(Color::rgb(20, 30, 40))
                            .clip(true),
                    ),
                )
                .children(scroller_children),
            );
        }

        children.push(
            View::new(
                Node::new(Role::Button, "FocusMe").id("focus-btn").styled(
                    Style::default()
                        .width(Length::Px(60.))
                        .height(Length::Px(30.)),
                ),
            )
            .on_press(Msg::Clicked),
        );

        if self.show_fixed_dialog {
            children.push(View::new(
                Node::new(Role::Dialog, "FixedDialog")
                    .id("fixed-dialog")
                    .styled(
                        Style::column()
                            .fixed(Insets {
                                left: Length::Px(0.),
                                top: Length::Px(0.),
                                right: Length::Auto,
                                bottom: Length::Auto,
                            })
                            .width(Length::Px(120.))
                            .height(Length::Px(220.))
                            .background(Color::rgb(255, 255, 255)),
                    ),
            ));
        }

        if self.show_modal {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Modal").id("modal").styled(
                        Style::column()
                            .fixed(Insets {
                                left: Length::Px(150.),
                                top: Length::Px(0.),
                                right: Length::Auto,
                                bottom: Length::Auto,
                            })
                            .width(Length::Px(100.))
                            .height(Length::Px(100.))
                            .background(Color::rgb(245, 245, 245)),
                    ),
                )
                .modal(Msg::Clicked)
                .children([View::new(
                    Node::new(Role::Button, "ModalBtn").id("modal-btn").styled(
                        Style::default()
                            .width(Length::Px(80.))
                            .height(Length::Px(30.)),
                    ),
                )
                .on_press(Msg::Clicked)]),
            );
        }

        View::new(Node::new(Role::Window, "Root").styled(Style::row())).children(children)
    }
}

fn scrollbar_quads(dl: &surface::DisplayList, rgb: (u8, u8, u8)) -> Vec<(Rect, u8)> {
    dl.ops
        .iter()
        .filter_map(|op| match op {
            PaintOp::Quad {
                rect,
                radius,
                color: Color(r, g, b, a),
                ..
            } if (*r, *g, *b) == rgb && *radius == 5. => Some((*rect, *a)),
            _ => None,
        })
        .collect()
}

#[test]
fn thumb_drag_exact_offset_and_independent_of_render_timing() {
    // Track height = 200, thumb height = 40, travel = 160, max_offset = 800 -> 5px offset per 1px move.
    let mut rt_render_each = Runtime::new(ScrollApp::default()).unwrap();
    rt_render_each.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt_render_each
        .render(300., 300., &mut FixedMetrics)
        .unwrap();

    assert!(rt_render_each
        .dispatch(Event::PointerDown { x: 95., y: 20. })
        .unwrap());
    assert!(rt_render_each
        .dispatch(Event::PointerMove { x: 95., y: 50. })
        .unwrap());
    rt_render_each
        .render(300., 300., &mut FixedMetrics)
        .unwrap();
    assert!(rt_render_each
        .dispatch(Event::PointerMove { x: 95., y: 80. })
        .unwrap());
    rt_render_each
        .render(300., 300., &mut FixedMetrics)
        .unwrap();
    let offset_with_renders = rt_render_each.scroll_metrics("list").unwrap().offset.1;
    assert_eq!(offset_with_renders, 60. * 800. / 160.); // 300.0

    // Two moves with NO render between them must give the exact same result!
    let mut rt_no_mid_render = Runtime::new(ScrollApp::default()).unwrap();
    rt_no_mid_render.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt_no_mid_render
        .render(300., 300., &mut FixedMetrics)
        .unwrap();

    assert!(rt_no_mid_render
        .dispatch(Event::PointerDown { x: 95., y: 20. })
        .unwrap());
    assert!(rt_no_mid_render
        .dispatch(Event::PointerMove { x: 95., y: 50. })
        .unwrap());
    assert!(rt_no_mid_render
        .dispatch(Event::PointerMove { x: 95., y: 80. })
        .unwrap());
    rt_no_mid_render
        .render(300., 300., &mut FixedMetrics)
        .unwrap();
    let offset_without_mid_render = rt_no_mid_render.scroll_metrics("list").unwrap().offset.1;
    assert_eq!(offset_without_mid_render, offset_with_renders);
}

#[test]
fn thumb_drag_clamps_to_wheel_max_and_zero_and_survives_pointer_leave() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt.render(300., 300., &mut FixedMetrics).unwrap();

    // Measure wheel max_offset on a parallel runtime.
    let mut wheel_rt = Runtime::new(ScrollApp::default()).unwrap();
    wheel_rt.render(300., 300., &mut FixedMetrics).unwrap();
    wheel_rt
        .dispatch(Event::Scroll {
            x: 50.,
            y: 50.,
            delta_x: 0.,
            delta_y: 10_000.,
        })
        .unwrap();
    wheel_rt.render(300., 300., &mut FixedMetrics).unwrap();
    let wheel_max = wheel_rt.scroll_metrics("list").unwrap().offset.1;

    // Drag far below track even after PointerLeave.
    rt.dispatch(Event::PointerDown { x: 95., y: 10. }).unwrap();
    rt.dispatch(Event::PointerLeave).unwrap();
    rt.dispatch(Event::PointerMove { x: 95., y: 900. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, wheel_max);

    // Drag far above track clamps back to 0.
    rt.dispatch(Event::PointerMove { x: 95., y: -500. })
        .unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 0.);
}

#[test]
fn drag_preserves_focus_and_ends_on_up_cancel_and_scroller_removal() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt.render(300., 300., &mut FixedMetrics).unwrap();

    // Focus the button first.
    rt.dispatch(Event::PointerDown { x: 120., y: 15. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 120., y: 15. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.focused(), Some("focus-btn"));

    // Start thumb drag -> focus unchanged, PointerUp ends drag.
    rt.dispatch(Event::PointerDown { x: 95., y: 10. }).unwrap();
    assert_eq!(rt.focused(), Some("focus-btn"));
    rt.dispatch(Event::PointerMove { x: 95., y: 30. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 95., y: 30. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 100.);
    // Subsequent move does not drag.
    rt.dispatch(Event::PointerMove { x: 95., y: 90. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 100.);

    // Cancel ends drag AND keeps offset.
    rt.dispatch(Event::PointerDown { x: 95., y: 30. }).unwrap();
    rt.dispatch(Event::PointerMove { x: 95., y: 50. }).unwrap();
    assert!(rt.dispatch(Event::Cancel).unwrap());
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 200.);
    rt.dispatch(Event::PointerMove { x: 95., y: 120. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 200.);

    // Removing the scroller mid-drag ends the drag with no error.
    rt.dispatch(Event::PointerDown { x: 95., y: 50. }).unwrap();
    rt.apply(Msg::HideScroller).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    rt.dispatch(Event::PointerMove { x: 95., y: 90. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 95., y: 90. }).unwrap();
}

#[test]
fn track_click_pages_one_viewport_fraction_and_thumb_click_does_not_page() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt.render(300., 300., &mut FixedMetrics).unwrap();

    // Clicking on the thumb (y=20 in 0..40) does NOT page.
    rt.dispatch(Event::PointerDown { x: 95., y: 20. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 95., y: 20. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 0.);

    // Clicking below the thumb (y=120) pages down by 0.9 * 200 = 180.
    rt.dispatch(Event::PointerDown { x: 95., y: 120. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 95., y: 120. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 180.);

    // Clicking above the thumb (thumb is now at y = 180/800 * 160 = 36..76; click at y=10) pages up to 0.
    rt.dispatch(Event::PointerDown { x: 95., y: 10. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 95., y: 10. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 0.);
}

#[test]
fn hit_rules_cover_descendant_button_fixed_dialog_modal_and_never() {
    // 1. Descendant button covering the track still lets the track work (and does not click the button).
    let mut rt_btn = Runtime::new(ScrollApp {
        button_over_track: true,
        ..Default::default()
    })
    .unwrap();
    rt_btn.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt_btn.render(300., 300., &mut FixedMetrics).unwrap();
    rt_btn
        .dispatch(Event::PointerDown { x: 95., y: 120. })
        .unwrap();
    rt_btn
        .dispatch(Event::PointerUp { x: 95., y: 120. })
        .unwrap();
    rt_btn.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt_btn.scroll_metrics("list").unwrap().offset.1, 180.);
    assert_eq!(rt_btn.app().clicks, 0);

    // 2. Fixed dialog above the scroller blocks the track.
    let mut rt_fixed = Runtime::new(ScrollApp {
        show_fixed_dialog: true,
        ..Default::default()
    })
    .unwrap();
    rt_fixed.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt_fixed.render(300., 300., &mut FixedMetrics).unwrap();
    rt_fixed
        .dispatch(Event::PointerDown { x: 95., y: 120. })
        .unwrap();
    rt_fixed
        .dispatch(Event::PointerUp { x: 95., y: 120. })
        .unwrap();
    rt_fixed.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt_fixed.scroll_metrics("list").unwrap().offset.1, 0.);

    // 3. Out-of-scope scroller under a modal ignores scrollbar input.
    let mut rt_modal = Runtime::new(ScrollApp {
        show_modal: true,
        ..Default::default()
    })
    .unwrap();
    rt_modal.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt_modal.render(300., 300., &mut FixedMetrics).unwrap();
    rt_modal
        .dispatch(Event::PointerDown { x: 95., y: 120. })
        .unwrap();
    rt_modal
        .dispatch(Event::PointerUp { x: 95., y: 120. })
        .unwrap();
    rt_modal.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt_modal.scroll_metrics("list").unwrap().offset.1, 0.);

    // 4. ScrollbarVisibility::Never paints no ops and ignores track input.
    let mut rt_never = Runtime::new(ScrollApp::default()).unwrap();
    rt_never.set_scrollbar_visibility(ScrollbarVisibility::Never);
    let dl = rt_never.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(scrollbar_quads(&dl, (20, 30, 40)).is_empty());
    rt_never
        .dispatch(Event::PointerDown { x: 95., y: 120. })
        .unwrap();
    rt_never
        .dispatch(Event::PointerUp { x: 95., y: 120. })
        .unwrap();
    rt_never.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt_never.scroll_metrics("list").unwrap().offset.1, 0.);
}

#[test]
fn hover_changes_thumb_alpha_and_restores_on_leave() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    let dl0 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    let quads0 = scrollbar_quads(&dl0, (20, 30, 40));
    assert_eq!(quads0.len(), 2);
    assert_eq!(quads0[1].1, 0x80);

    // Move onto thumb -> hover alpha 0xB0.
    assert!(rt.dispatch(Event::PointerMove { x: 95., y: 20. }).unwrap());
    let dl1 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl1, (20, 30, 40))[1].1, 0xB0);

    // Move off thumb -> back to 0x80.
    assert!(rt.dispatch(Event::PointerMove { x: 20., y: 20. }).unwrap());
    let dl2 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl2, (20, 30, 40))[1].1, 0x80);
}

#[test]
fn auto_fade_timing_hover_hold_and_reduced_motion() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    rt.set_time(0.0);
    // Before activity, Auto shows nothing and needs_frame is false.
    let dl_init = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(scrollbar_quads(&dl_init, (20, 30, 40)).is_empty());
    assert!(!rt.needs_frame());

    // Wheel at t=0 -> full at t=999 with needs_frame true.
    rt.dispatch(Event::Scroll {
        x: 50.,
        y: 50.,
        delta_x: 0.,
        delta_y: 40.,
    })
    .unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(rt.needs_frame());

    rt.set_time(999.0);
    let dl_999 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    let q999 = scrollbar_quads(&dl_999, (20, 30, 40));
    assert_eq!(q999.len(), 2);
    assert_eq!(q999[0].1, 0x1F);
    assert_eq!(q999[1].1, 0x80);
    assert!(rt.needs_frame());

    // At t=1100 -> ~half alpha, still needs_frame.
    rt.set_time(1100.0);
    let dl_1100 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    let q1100 = scrollbar_quads(&dl_1100, (20, 30, 40));
    assert_eq!(q1100.len(), 2);
    assert_eq!(q1100[1].1, 64);
    assert!(rt.needs_frame());

    // At t=1200 -> hidden and needs_frame false.
    rt.set_time(1200.0);
    let dl_1200 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(scrollbar_quads(&dl_1200, (20, 30, 40)).is_empty());
    assert!(!rt.needs_frame());

    // Hover keeps it at full past hold+fade, then fades after unhover.
    rt.set_time(2000.0);
    rt.dispatch(Event::PointerMove { x: 95., y: 20. }).unwrap();
    rt.set_time(5000.0);
    let dl_hover = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl_hover, (20, 30, 40))[1].1, 0xB0);
    rt.dispatch(Event::PointerMove { x: 10., y: 20. }).unwrap();
    rt.set_time(5999.0);
    let dl_post = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl_post, (20, 30, 40))[1].1, 0x80);
    assert!(rt.needs_frame());
    rt.set_time(6200.0);
    let dl_done = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(scrollbar_quads(&dl_done, (20, 30, 40)).is_empty());
    assert!(!rt.needs_frame());

    // Reduced motion: full at t=999 with needs_frame true, none at t=1000 with needs_frame false.
    let mut rt_red = Runtime::new(ScrollApp::default()).unwrap();
    rt_red.set_reduced_motion(true);
    rt_red.set_time(0.0);
    rt_red.render(300., 300., &mut FixedMetrics).unwrap();
    rt_red
        .dispatch(Event::Scroll {
            x: 50.,
            y: 50.,
            delta_x: 0.,
            delta_y: 40.,
        })
        .unwrap();
    rt_red.set_time(999.0);
    let dl_r999 = rt_red.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl_r999, (20, 30, 40)).len(), 2);
    assert!(rt_red.needs_frame());

    rt_red.set_time(1000.0);
    let dl_r1000 = rt_red.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(scrollbar_quads(&dl_r1000, (20, 30, 40)).is_empty());
    assert!(!rt_red.needs_frame());
}

#[test]
fn no_clock_auto_shows_after_wheel_and_never_fades() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    let dl0 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert!(scrollbar_quads(&dl0, (20, 30, 40)).is_empty());

    rt.dispatch(Event::Scroll {
        x: 50.,
        y: 50.,
        delta_x: 0.,
        delta_y: 40.,
    })
    .unwrap();
    let dl1 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl1, (20, 30, 40)).len(), 2);
    assert!(!rt.needs_frame());

    // Subsequent renders without clock keep it visible.
    let dl2 = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl2, (20, 30, 40)).len(), 2);
}

#[test]
fn nested_scrollers_drag_inner_without_moving_outer() {
    let mut rt = Runtime::new(ScrollApp {
        nested: true,
        ..Default::default()
    })
    .unwrap();
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt.render(300., 300., &mut FixedMetrics).unwrap();

    // Inner is 80x120 at (0,0), so its vertical track is x=70..80, y=0..120.
    // Drag inner thumb down by 40px.
    rt.dispatch(Event::PointerDown { x: 75., y: 10. }).unwrap();
    rt.dispatch(Event::PointerMove { x: 75., y: 50. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 75., y: 50. }).unwrap();
    rt.render(300., 300., &mut FixedMetrics).unwrap();

    assert!(rt.scroll_metrics("inner").unwrap().offset.1 > 0.);
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 0.);
}

#[test]
fn auto_activity_triggers_only_on_wheel_drag_track_and_hover() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    rt.set_time(0.0);
    rt.render(300., 300., &mut FixedMetrics).unwrap();

    // Programmatic scroll_to moves the offset without spuriously waking the Auto scrollbar.
    rt.queue()
        .scroll_to("list", surface_app::ScrollTarget::Offset { x: 0., y: 120. });
    rt.flush().unwrap();
    let dl_prog = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 120.);
    assert!(scrollbar_quads(&dl_prog, (20, 30, 40)).is_empty());
    assert!(!rt.needs_frame());

    // Track click wakes the Auto scrollbar and starts its hold/fade window.
    rt.set_time(50.0);
    assert!(rt.dispatch(Event::PointerDown { x: 95., y: 160. }).unwrap());
    let dl_track = rt.render(300., 300., &mut FixedMetrics).unwrap();
    assert_eq!(scrollbar_quads(&dl_track, (20, 30, 40)).len(), 2);
    assert!(rt.needs_frame());
}

#[test]
fn a_captured_auto_thumb_survives_pointer_leave_and_fades_after_release() {
    let mut rt = Runtime::new(ScrollApp::default()).unwrap();
    let paint = |rt: &mut Runtime<ScrollApp>, now| {
        rt.set_time(now);
        let frame = rt.render(300., 300., &mut FixedMetrics).unwrap();
        scrollbar_quads(&frame, (20, 30, 40))
    };
    assert!(paint(&mut rt, 0.).is_empty());
    assert!(rt.dispatch(Event::PointerDown { x: 95., y: 20. }).unwrap());
    rt.dispatch(Event::PointerLeave).unwrap();
    let held = paint(&mut rt, 3000.);
    assert_eq!(held.len(), 2);
    assert_eq!(held[1].1, 0xCC);
    rt.dispatch(Event::PointerMove { x: 160., y: 60. }).unwrap();
    let moved = paint(&mut rt, 6000.);
    assert_eq!(moved[1].1, 0xCC);
    assert_eq!(moved[1].0.y - held[1].0.y, 40.);
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 200.);
    rt.dispatch(Event::PointerUp { x: 160., y: 60. }).unwrap();
    assert_eq!(paint(&mut rt, 6001.)[1].1, 0x80);
    assert!(paint(&mut rt, 7300.).is_empty());
    assert_eq!(rt.scroll_metrics("list").unwrap().offset.1, 200.);
    assert!(!rt.needs_frame());
}
