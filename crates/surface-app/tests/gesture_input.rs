use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    Application, Event, GesturePhase, MagnifyInput, Modifiers, Runtime, ScrollInput, View,
};

#[derive(Clone)]
enum Message {
    Zoom(MagnifyInput),
    Scroll(ScrollInput),
    ParentWheel(f32),
}

#[derive(Default)]
struct App {
    zoom: Vec<MagnifyInput>,
    wheel: Vec<ScrollInput>,
    remove_viewer_on_zoom: bool,
    modal: bool,
    replace_on_zoom: bool,
    rename_after_input: bool,
    disable_viewer: bool,
    decline_zoom: bool,
    open_after_zoom: Option<usize>,
    unclipped: bool,
    short_viewer: bool,
    clipped_viewer: bool,
    parent_wheel: Vec<f32>,
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Zoom(input) => {
                self.zoom.push(input);
                if self.open_after_zoom == Some(self.zoom.len()) {
                    self.modal = true;
                }
            }
            Message::Scroll(input) => self.wheel.push(input),
            Message::ParentWheel(delta) => self.parent_wheel.push(delta),
        }
    }

    fn view(&self) -> View<Message> {
        let spacer = View::new(
            Node::new(Role::Group, "spacer").styled(Style::column().height(Length::Px(20.))),
        );
        let viewer_height = if self.short_viewer { 25. } else { 200. };
        let changed = self.rename_after_input && !(self.zoom.is_empty() && self.wheel.is_empty());
        let decline = self.decline_zoom;
        let viewer = (!self.remove_viewer_on_zoom || self.zoom.is_empty()).then(|| {
            View::new(
                Node::new(
                    if self.replace_on_zoom && !self.zoom.is_empty() {
                        Role::Main
                    } else {
                        Role::Group
                    },
                    "viewer",
                )
                .id(if changed { "replacement" } else { "viewer" })
                .disabled(self.disable_viewer)
                .styled(
                    Style::column()
                        .height(Length::Px(viewer_height))
                        .clip(self.clipped_viewer),
                ),
            )
            .on_magnify(move |input| (!decline).then_some(Message::Zoom(input)))
            .on_scroll_input(|input| input.modifiers.meta.then_some(Message::Scroll(input)))
        });
        let tail = self.short_viewer.then(|| {
            View::new(
                Node::new(Role::Group, "tail").styled(Style::column().height(Length::Px(175.))),
            )
        });
        let scroll = View::new(
            Node::new(Role::Group, "scroller").id("scroller").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(100.))
                    .clip(!self.unclipped),
            ),
        )
        .children(viewer.into_iter().chain(tail));
        let scroll = if self.clipped_viewer {
            scroll.on_vertical_scroll(|input| {
                Some(surface_app::VerticalScrollResponse {
                    consumed: input.delta / 2.,
                    message: Message::ParentWheel(input.delta),
                })
            })
        } else {
            scroll
        };
        let content = View::new(
            Node::new(Role::Window, "Test")
                .id("root")
                .styled(Style::column().padding(10.)),
        )
        .children([spacer, scroll]);
        if self.modal {
            content.modal(Message::ParentWheel(0.))
        } else {
            content
        }
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}

fn render(runtime: &mut Runtime<App>) {
    runtime.render(320., 240., &mut Metrics).unwrap();
}

fn runtime(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    runtime
}

#[test]
fn magnify_uses_local_geometry_and_keeps_consecutive_samples() {
    let mut runtime = runtime(App::default());
    let start = MagnifyInput {
        position: (30., 45.),
        delta: 0.15,
        phase: GesturePhase::Started,
    };
    let moved = MagnifyInput {
        position: (33., 51.),
        delta: -0.06,
        phase: GesturePhase::Moved,
    };
    let ended = MagnifyInput {
        delta: 0.,
        phase: GesturePhase::Ended,
        ..moved
    };
    assert!(!runtime
        .dispatch_magnify(MagnifyInput {
            position: (30., 145.),
            ..start
        })
        .unwrap());
    assert!(!runtime
        .dispatch_magnify(MagnifyInput {
            delta: f64::NAN,
            ..start
        })
        .unwrap());
    assert!(runtime.dispatch_magnify(start).unwrap());
    assert!(runtime.dispatch_magnify(moved).unwrap());
    assert!(runtime.dispatch_magnify(ended).unwrap());
    render(&mut runtime);
    assert_eq!(
        runtime.app().zoom,
        [
            MagnifyInput {
                position: (20., 15.),
                ..start
            },
            MagnifyInput {
                position: (23., 21.),
                ..moved
            },
            MagnifyInput {
                position: (23., 21.),
                ..ended
            },
        ],
    );
}

#[test]
fn magnify_does_not_deliver_queued_input_to_a_removed_node() {
    let mut runtime = runtime(App {
        remove_viewer_on_zoom: true,
        ..App::default()
    });
    let input = MagnifyInput {
        position: (30., 45.),
        delta: 0.1,
        phase: GesturePhase::Moved,
    };
    assert!(runtime.dispatch_magnify(input).unwrap());
    runtime.dispatch_magnify(input).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.app().zoom.len(), 1);
}

#[test]
fn command_wheel_consumes_while_plain_wheel_falls_back() {
    let mut runtime = runtime(App::default());
    let command = ScrollInput {
        position: (30., 45.),
        delta: (0., 12.),
        modifiers: Modifiers {
            meta: true,
            ..Modifiers::default()
        },
    };
    assert!(runtime.dispatch_scroll_input(command).unwrap());
    assert!(runtime
        .dispatch(Event::Scroll {
            x: command.position.0,
            y: command.position.1,
            delta_x: 0.,
            delta_y: 8.,
        })
        .unwrap());
    assert!(runtime.dispatch_scroll_input(command).unwrap());
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroller").unwrap().offset, (0., 8.));
    assert_eq!(
        runtime.app().wheel,
        [
            ScrollInput {
                position: (20., 15.),
                ..command
            },
            ScrollInput {
                position: (20., 23.),
                ..command
            },
        ],
    );
}

#[test]
fn wheel_handler_can_live_on_a_non_scrolling_media_slot() {
    let mut runtime = runtime(App {
        unclipped: true,
        ..App::default()
    });
    let input = ScrollInput {
        position: (40., 50.),
        delta: (0., -12.),
        modifiers: Modifiers::default(),
    };
    assert!(!runtime.dispatch_scroll_input(input).unwrap());
    let command = ScrollInput {
        modifiers: Modifiers {
            meta: true,
            ..Modifiers::default()
        },
        ..input
    };
    assert!(runtime.dispatch_scroll_input(command).unwrap());
    assert_eq!(
        runtime.app().wheel,
        [ScrollInput {
            position: (30., 20.),
            ..command
        }],
    );
}

#[test]
fn clipped_viewer_declines_wheel_to_its_parents_partial_scroll_handler() {
    let mut runtime = runtime(App {
        clipped_viewer: true,
        ..App::default()
    });
    let input = ScrollInput {
        position: (30., 45.),
        delta: (0., 24.),
        modifiers: Modifiers::default(),
    };
    assert!(runtime.dispatch_scroll_input(input).unwrap());
    render(&mut runtime);
    assert_eq!(runtime.app().parent_wheel, [24.]);
    assert_eq!(
        runtime.scroll_metrics("scroller").unwrap().offset,
        (0., 12.)
    );
    assert_eq!(runtime.scroll_metrics("viewer").unwrap().offset, (0., 0.));
    assert!(runtime.app().wheel.is_empty());
}

#[test]
fn queued_plain_wheel_keeps_scrolling_after_declining_viewer_leaves_the_pointer() {
    let mut runtime = runtime(App {
        short_viewer: true,
        ..App::default()
    });
    let scroll = ScrollInput {
        position: (30., 45.),
        delta: (0., 30.),
        modifiers: Modifiers::default(),
    };
    assert!(runtime.dispatch_scroll_input(scroll).unwrap());
    assert!(runtime.dispatch_scroll_input(scroll).unwrap());
    render(&mut runtime);
    assert_eq!(
        runtime.scroll_metrics("scroller").unwrap().offset,
        (0., 60.)
    );
    assert!(runtime.app().wheel.is_empty());
}

#[test]
fn a_modal_keeps_only_the_bounded_burst_and_rechecks_geometry_before_replay() {
    let mut rt = runtime(App {
        modal: true,
        ..App::default()
    });
    let sample = MagnifyInput {
        phase: GesturePhase::Moved,
        position: (30., 45.),
        delta: 0.1,
    };
    for position in [(f32::NAN, 45.), (30., f32::INFINITY)] {
        assert!(!rt
            .dispatch_magnify(MagnifyInput { position, ..sample })
            .unwrap());
    }
    assert!(rt
        .dispatch_magnify(MagnifyInput {
            phase: GesturePhase::Started,
            ..sample
        })
        .unwrap());
    for n in 1..=32 {
        assert!(rt
            .dispatch_magnify(MagnifyInput {
                delta: f64::from(n) / 100.,
                ..sample
            })
            .unwrap());
    }
    assert!(!rt.dispatch_magnify(sample).unwrap());
    render(&mut rt);
    let samples = &rt.app().zoom;
    assert_eq!(samples.len(), 33);
    for (index, zoom) in samples.iter().enumerate().skip(1) {
        assert_eq!(zoom.delta, index as f64 / 100.);
        assert_eq!(zoom.position, (20., 15.));
    }
    // The first missed hit stops the rest of this burst.
    assert!(rt.dispatch_magnify(sample).unwrap());
    assert!(rt
        .dispatch_magnify(MagnifyInput {
            position: (240., 200.),
            ..sample
        })
        .unwrap());
    assert!(rt.dispatch_magnify(sample).unwrap());
    render(&mut rt);
    assert_eq!(rt.app().zoom.len(), 34);
}

#[test]
fn a_changed_role_with_the_same_id_cannot_take_over_a_pinch() {
    let mut rt = runtime(App {
        replace_on_zoom: true,
        ..App::default()
    });
    let sample = MagnifyInput {
        phase: GesturePhase::Moved,
        position: (30., 45.),
        delta: 0.2,
    };
    assert!(rt.dispatch_magnify(sample).unwrap());
    assert!(rt.dispatch_magnify(sample).unwrap());
    render(&mut rt);
    assert_eq!(rt.app().zoom.len(), 1);
    assert_eq!(
        rt.dom()
            .get(rt.dom().by_id("viewer").unwrap())
            .unwrap()
            .role(),
        Role::Main
    );
    assert!(rt.dispatch_magnify(sample).unwrap());
    assert_eq!(rt.app().zoom.len(), 2);
}

const PINCH: MagnifyInput = MagnifyInput {
    phase: GesturePhase::Moved,
    position: (30., 45.),
    delta: 0.25,
};

#[test]
fn magnification_requires_a_live_enabled_handler_that_accepts_the_event() {
    for app in [
        App {
            disable_viewer: true,
            ..App::default()
        },
        App {
            decline_zoom: true,
            ..App::default()
        },
    ] {
        let mut rt = runtime(app);
        assert!(!rt.dispatch_magnify(PINCH).unwrap());
        assert!(!rt.dispatch_magnify(PINCH).unwrap());
        assert!(rt.app().zoom.is_empty());
    }
    let mut rt = runtime(App::default());
    rt.pointer_geometry_changed().unwrap();
    assert!(!rt.dispatch_magnify(PINCH).unwrap());
    render(&mut rt);
    assert!(rt.dispatch_magnify(PINCH).unwrap());
    assert_eq!(rt.app().zoom.len(), 1);
}

#[test]
fn closing_or_waiting_for_an_update_prevents_pinch_replay() {
    for close in [true, false] {
        let mut rt = runtime(App::default());
        assert!(rt.dispatch_magnify(PINCH).unwrap());
        assert!(rt.dispatch_magnify(PINCH).unwrap());
        if close {
            rt.queue().close();
        } else {
            rt.queue().post(Message::ParentWheel(30.));
        }
        render(&mut rt);
        assert_eq!(rt.app().zoom.len(), 1);
        if !close {
            rt.flush().unwrap();
            render(&mut rt);
            assert_eq!(rt.app().parent_wheel, [30.]);
            assert_eq!(rt.app().zoom.len(), 1);
        }
    }
}

#[test]
fn changing_the_modal_scope_ends_the_pinch_at_the_changing_sample() {
    for open_after in [1, 2] {
        let mut rt = runtime(App {
            open_after_zoom: Some(open_after),
            ..App::default()
        });
        assert!(rt.dispatch_magnify(PINCH).unwrap());
        for _ in 0..2 {
            assert_eq!(rt.dispatch_magnify(PINCH).unwrap(), open_after == 2);
        }
        render(&mut rt);
        assert!(rt.app().modal);
        assert_eq!(rt.app().zoom.len(), open_after);
        assert!(rt.dispatch_magnify(PINCH).unwrap());
        assert_eq!(rt.app().zoom.len(), open_after + 1);
    }
}

#[test]
fn an_identical_viewer_with_a_different_id_cannot_inherit_zoom_or_command_wheel() {
    for zoom in [true, false] {
        let mut rt = runtime(App {
            rename_after_input: true,
            unclipped: true,
            ..App::default()
        });
        let send = |rt: &mut Runtime<App>| {
            if zoom {
                rt.dispatch_magnify(PINCH).unwrap()
            } else {
                rt.dispatch_scroll_input(ScrollInput {
                    position: PINCH.position,
                    delta: (0., 1.),
                    modifiers: Modifiers {
                        meta: true,
                        ..Modifiers::default()
                    },
                })
                .unwrap()
            }
        };
        assert!(send(&mut rt));
        assert!(send(&mut rt));
        render(&mut rt);
        assert!(rt.dom().by_id("replacement").is_some());
        assert_eq!(rt.app().zoom.len() + rt.app().wheel.len(), 1);
        assert!(send(&mut rt));
        assert_eq!(rt.app().zoom.len() + rt.app().wheel.len(), 2);
    }
}

#[test]
fn a_wheel_burst_ends_when_a_moving_pointer_leaves_the_only_viewer() {
    let mut rt = runtime(App {
        unclipped: true,
        ..App::default()
    });
    for position in [PINCH.position, (250., 60.), PINCH.position] {
        assert!(rt
            .dispatch_scroll_input(ScrollInput {
                position,
                delta: (0., 10.),
                modifiers: Modifiers {
                    meta: true,
                    ..Modifiers::default()
                }
            })
            .unwrap());
    }
    render(&mut rt);
    assert_eq!(rt.app().wheel.len(), 1);
}

#[test]
fn a_declined_diagonal_or_horizontal_gesture_does_not_transfer_a_vertical_delta() {
    for delta in [(2., 0.), (3., 30.)] {
        let mut rt = runtime(App {
            clipped_viewer: true,
            ..App::default()
        });
        assert!(rt
            .dispatch_scroll_input(ScrollInput {
                position: PINCH.position,
                delta,
                modifiers: Modifiers::default()
            })
            .unwrap());
        assert!(!rt.scroll_input_used());
        render(&mut rt);
        assert!(rt.app().parent_wheel.is_empty());
        assert_eq!(rt.scroll_metrics("scroller").unwrap().offset, (0., 0.));
    }
}
