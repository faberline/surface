//! Cross-thread wake. Many calls coalesce into one pending event.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

struct Inner {
    pending: AtomicBool,
    notify: Box<dyn Fn() + Send + Sync>,
}

/// Asks the event loop for one `Application::wake` and one redraw.
///
/// `Clone + Send + Sync`: call it from any thread, on native and on the web.
/// It is cheap. While a wake is pending, further calls only read an atomic
/// flag. The host clears the flag when it handles the event, so a call made
/// while the app runs, or while a wake waits for the next frame, notifies
/// the event loop again. A call is never lost.
#[derive(Clone)]
pub struct WakeHandle(Arc<Inner>);

impl WakeHandle {
    pub(crate) fn new(notify: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(Inner {
            pending: AtomicBool::new(false),
            notify: Box::new(notify),
        }))
    }
    /// Request one update on the event loop. Safe from any thread.
    pub fn wake(&self) {
        if !self.0.pending.swap(true, Ordering::AcqRel) {
            (self.0.notify)();
        }
    }
    /// The host calls this when it takes the pending wake, before it runs
    /// the app or holds the wake for the next frame. A swap with `AcqRel`, not a plain store: a worker whose
    /// `wake` saw the old `true` skipped the notify, so the host must see
    /// that worker's earlier writes when it reads the app data next.
    pub(crate) fn acknowledge(&self) {
        self.0.pending.swap(false, Ordering::AcqRel);
    }
}

/// The event-loop side of a wake that the app lets wait for the next frame
/// (`Application::wake_on_redraw`). Any number of held wakes share one run
/// before one draw. A wake that must not wait takes the held one with it.
#[derive(Default)]
pub(crate) struct WakeDelivery {
    pending: bool,
}

/// What the host does with one wake event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WakeStep {
    /// The first held wake: ask for a frame; the wake runs before it draws.
    RequestRedraw,
    /// A frame is already requested for an earlier held wake.
    AwaitRedraw,
    /// Run the wake now.
    RunNow,
}

impl WakeDelivery {
    pub(crate) fn receive(&mut self, hold: bool) -> WakeStep {
        if !hold {
            self.pending = false;
            WakeStep::RunNow
        } else if std::mem::replace(&mut self.pending, true) {
            WakeStep::AwaitRedraw
        } else {
            WakeStep::RequestRedraw
        }
    }

    #[cfg(test)]
    pub(crate) fn pending(&self) -> bool {
        self.pending
    }

    /// True once when a wake is held but the window cannot draw, so the
    /// host must run it now instead of waiting for a frame.
    pub(crate) fn take_if_undrawable(&mut self, can_draw: bool) -> bool {
        self.pending && !can_draw && self.take()
    }

    /// True once when a held wake is due.
    pub(crate) fn take(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }
}

/// True when this wake is held for the next frame: the app asks for it,
/// the wake is not urgent and the window can draw.
pub(crate) fn holds_wake<A: surface_app::Application>(app: &A, can_draw: bool) -> bool {
    can_draw && app.wake_on_redraw() && !app.wake_is_urgent()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    };
    use std::{thread, time::Duration};
    use surface::{Length, Node, Role, Style, TextMeasurer};
    use surface_app::{Application, Event, Runtime, View};

    #[test]
    fn handle_is_clone_send_sync_and_fits_a_wake_closure() {
        fn assert_traits<T: Clone + Send + Sync + 'static>() {}
        assert_traits::<WakeHandle>();
        let handle = WakeHandle::new(|| {});
        let _closure: Arc<dyn Fn() + Send + Sync> = Arc::new(move || handle.wake());
    }

    #[test]
    fn many_wakes_from_many_threads_queue_one_event() {
        let (tx, rx) = mpsc::channel();
        let handle = WakeHandle::new(move || tx.send(()).unwrap());
        let workers: Vec<_> = (0..4)
            .map(|_| {
                let handle = handle.clone();
                thread::spawn(move || (0..5000).for_each(|_| handle.wake()))
            })
            .collect();
        workers.into_iter().for_each(|w| w.join().unwrap());
        assert_eq!(rx.try_iter().count(), 1, "20000 wakes, one pending event");
        handle.acknowledge();
        handle.wake();
        assert_eq!(rx.try_iter().count(), 1, "a wake after delivery is new");
    }

    #[derive(Clone)]
    enum Msg {}
    struct Polling {
        produced: Arc<AtomicUsize>,
        seen: usize,
        updates: usize,
    }
    impl Application for Polling {
        type Message = Msg;
        fn update(&mut self, message: Msg) {
            match message {}
        }
        fn wake(&mut self) {
            self.seen = self.produced.load(Ordering::SeqCst);
            self.updates += 1;
        }
        fn view(&self) -> View<Msg> {
            View::new(Node::new(Role::Text, format!("seen={}", self.seen)))
        }
    }

    #[test]
    fn worker_thread_wakes_many_times_and_update_runs_far_fewer() {
        const WAKES: usize = 20_000;
        let produced = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel();
        let handle = WakeHandle::new(move || tx.send(()).unwrap());
        let mut runtime = Runtime::new(Polling {
            produced: produced.clone(),
            seen: 0,
            updates: 0,
        })
        .unwrap();
        let worker = {
            let handle = handle.clone();
            thread::spawn(move || {
                for _ in 0..WAKES {
                    produced.fetch_add(1, Ordering::SeqCst);
                    handle.wake();
                }
            })
        };
        // This thread plays the event loop. It stops only after the worker
        // finished and every pending wake is handled, so a slow worker
        // cannot end the loop early.
        loop {
            match rx.recv_timeout(Duration::from_millis(10)) {
                Ok(()) => {
                    handle.acknowledge();
                    runtime.wake().unwrap();
                }
                Err(_) if worker.is_finished() => {
                    if rx.try_recv().is_err() {
                        break;
                    }
                    handle.acknowledge();
                    runtime.wake().unwrap();
                }
                Err(_) => {}
            }
        }
        worker.join().unwrap();
        let app = runtime.app();
        assert!(app.updates >= 1, "update never ran");
        assert_eq!(app.seen, WAKES, "the last wake must not be lost");
        assert!(
            app.updates * 10 < WAKES,
            "{} updates for {WAKES} wakes",
            app.updates
        );
    }

    #[derive(Default)]
    struct Streaming {
        wakes: usize,
        stops: usize,
        move_stop: bool,
    }

    impl Application for Streaming {
        type Message = ();

        fn update(&mut self, _: ()) {
            self.stops += 1;
        }

        fn wake(&mut self) {
            self.wakes += 1;
        }

        fn wake_on_redraw(&self) -> bool {
            true
        }

        fn view(&self) -> View<()> {
            let spacer = if self.move_stop && self.wakes != 0 {
                52.
            } else {
                0.
            };
            View::new(Node::new(Role::Window, "Stream").styled(Style::column())).children([
                View::new(
                    Node::new(Role::Group, "").styled(Style::default().height(Length::Px(spacer))),
                ),
                View::new(
                    Node::new(Role::Button, "Stop")
                        .id("stop")
                        .styled(Style::default().height(Length::Px(48.))),
                )
                .on_press(()),
            ])
        }
    }

    struct Metrics;

    impl TextMeasurer for Metrics {
        fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
            (0., 0.)
        }
    }

    fn press_stop(runtime: &mut Runtime<Streaming>) {
        runtime.render(100., 140., &mut Metrics).unwrap();
        runtime
            .dispatch(Event::PointerDown { x: 20., y: 20. })
            .unwrap();
    }

    #[test]
    fn direct_wake_retains_its_contract_and_a_release_in_the_gap_is_lost() {
        let mut runtime = Runtime::new(Streaming::default()).unwrap();
        press_stop(&mut runtime);
        runtime.wake().unwrap();
        assert!(runtime.computed().is_none());
        runtime
            .dispatch(Event::PointerUp { x: 20., y: 20. })
            .unwrap();
        assert_eq!(runtime.app().stops, 0);
    }

    #[test]
    fn a_wake_drawn_in_the_same_callback_passes_a_release_through_current_geometry() {
        for move_stop in [false, true] {
            let mut runtime = Runtime::new(Streaming {
                move_stop,
                ..Streaming::default()
            })
            .unwrap();
            assert!(runtime.app().wake_on_redraw());
            press_stop(&mut runtime);
            runtime.wake().unwrap();
            runtime.render_extended(100., 140., &mut Metrics).unwrap();
            runtime
                .dispatch(Event::PointerUp { x: 20., y: 20. })
                .unwrap();
            assert_eq!(runtime.app().wakes, 1);
            assert_eq!(runtime.app().stops, usize::from(!move_stop));
        }
    }

    #[test]
    fn several_worker_wakes_leave_input_current_and_run_once_before_redraw() {
        let mut runtime = Runtime::new(Streaming::default()).unwrap();
        let mut delivery = WakeDelivery::default();
        press_stop(&mut runtime);

        assert!(matches!(delivery.receive(true), WakeStep::RequestRedraw));
        for _ in 0..100 {
            assert!(matches!(delivery.receive(true), WakeStep::AwaitRedraw));
        }
        assert_eq!(runtime.app().wakes, 0);
        assert!(runtime.computed().is_some());
        runtime
            .dispatch(Event::PointerUp { x: 20., y: 20. })
            .unwrap();
        assert_eq!(runtime.app().stops, 1);

        assert!(delivery.take());
        runtime.wake().unwrap();
        runtime.render_extended(100., 140., &mut Metrics).unwrap();
        assert_eq!(runtime.app().wakes, 1);
        assert!(runtime.computed().is_some());
        assert!(!delivery.take());
    }

    #[test]
    fn an_urgent_notification_can_consume_an_already_deferred_wake() {
        let (tx, rx) = mpsc::channel();
        let wake = WakeHandle::new(move || tx.send(()).unwrap());
        let mut delivery = WakeDelivery::default();

        wake.wake();
        rx.try_recv().unwrap();
        wake.acknowledge();
        assert!(matches!(delivery.receive(true), WakeStep::RequestRedraw));
        assert!(delivery.pending());

        wake.wake();
        rx.try_recv().unwrap();
        wake.acknowledge();
        assert!(matches!(delivery.receive(false), WakeStep::RunNow));
        assert!(
            !delivery.take(),
            "the next redraw must not run the wake again"
        );
    }

    #[test]
    fn an_app_without_the_hooks_has_each_wake_run_at_once() {
        let app = Polling {
            produced: Arc::new(AtomicUsize::new(0)),
            seen: 0,
            updates: 0,
        };
        assert!(!app.wake_on_redraw());
        assert!(!app.wake_is_urgent());
        let mut delivery = WakeDelivery::default();
        for _ in 0..3 {
            assert_eq!(delivery.receive(false), WakeStep::RunNow);
            assert!(!delivery.pending());
        }
    }

    struct Hooks {
        on_redraw: bool,
        urgent: bool,
    }

    impl Application for Hooks {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn wake_on_redraw(&self) -> bool {
            self.on_redraw
        }
        fn wake_is_urgent(&self) -> bool {
            self.urgent
        }
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Hooks"))
        }
    }

    #[test]
    fn the_host_holds_a_wake_only_for_an_app_that_asks_and_a_window_that_draws() {
        let hold = |on_redraw, urgent, can_draw| holds_wake(&Hooks { on_redraw, urgent }, can_draw);
        assert!(hold(true, false, true));
        assert!(!hold(true, true, true), "an urgent wake runs at once");
        assert!(!hold(true, false, false), "a window that cannot draw");
        assert!(!hold(false, false, true), "the app did not ask");
        assert!(!hold(false, true, true));
    }

    #[test]
    fn a_held_wake_is_flushed_only_when_the_window_cannot_draw() {
        let mut delivery = WakeDelivery::default();
        assert!(!delivery.take_if_undrawable(false), "nothing is held");

        assert_eq!(delivery.receive(true), WakeStep::RequestRedraw);
        assert!(!delivery.take_if_undrawable(true), "a frame will come");
        assert!(delivery.pending());
        assert!(delivery.take_if_undrawable(false));
        assert!(!delivery.pending());
        assert!(!delivery.take_if_undrawable(false), "it runs once");
        assert!(!delivery.take(), "the next redraw has nothing to run");
    }

    #[test]
    fn a_redraw_takes_the_held_wake_once_before_it_draws() {
        let mut delivery = WakeDelivery::default();
        assert!(!delivery.take(), "a redraw with no held wake only draws");
        delivery.receive(true);
        delivery.receive(true);
        assert!(delivery.take(), "the wake runs before the draw");
        assert!(!delivery.take(), "a second redraw only draws");
    }
}
