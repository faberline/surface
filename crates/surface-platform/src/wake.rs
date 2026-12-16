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
/// while the app runs, or while the host holds a wake, notifies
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
    /// Request an immediate wake even if a redraw-deferred wake is already
    /// pending. Use this together with `Application::wake_is_urgent`.
    pub fn wake_urgent(&self) {
        self.0.pending.store(true, Ordering::Release);
        (self.0.notify)();
    }
    /// The host calls this when it takes the pending wake, before it runs
    /// the app or holds the wake. A swap with `AcqRel`, not a plain store: a worker whose
    /// `wake` saw the old `true` skipped the notify, so the host must see
    /// that worker's earlier writes when it reads the app data next.
    pub(crate) fn acknowledge(&self) {
        self.0.pending.swap(false, Ordering::AcqRel);
    }
}

/// While the window cannot draw, at most one held-back wake run starts in
/// this time, about 60 per second. This is the frame rate that an app which
/// asks for `wake_on_redraw` already handles in a visible window, so work
/// that its `wake` does, such as reading a worker's output, keeps its pace.
/// A wake after a longer quiet time has no delay.
pub(crate) const HIDDEN_WAKE_INTERVAL_MS: f64 = 1000. / 60.;

/// When the app wants one wake to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WakeMode {
    /// At once: the app did not ask to wait, or the wake is urgent.
    Now,
    /// Before the next frame.
    NextFrame,
    /// The app would wait for a frame, but the window cannot draw one.
    Limited,
}

/// The mode of a wake that arrives now.
pub(crate) fn wake_mode<A: surface_app::Application>(app: &A, can_draw: bool) -> WakeMode {
    if !app.wake_on_redraw() || app.wake_is_urgent() {
        WakeMode::Now
    } else if can_draw {
        WakeMode::NextFrame
    } else {
        WakeMode::Limited
    }
}

/// The event-loop side of a wake that the app lets wait
/// (`Application::wake_on_redraw`). Any number of held wakes share one run:
/// before one draw, or after [`HIDDEN_WAKE_INTERVAL_MS`] while the window
/// cannot draw. A wake that must not wait takes the held one with it.
///
/// It reads no clock. The host passes the time in milliseconds, and `None`
/// when the platform has no clock, which turns the limit off so a wake can
/// never stall.
#[derive(Default)]
pub(crate) struct WakeDelivery {
    pending: bool,
    /// A frame is requested for the held wake.
    frame_requested: bool,
    last_run: Option<f64>,
}

/// What the host does with one wake event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WakeStep {
    /// The first held wake: ask for a frame; the wake runs before it draws.
    RequestRedraw,
    /// A frame is already requested for an earlier held wake.
    AwaitRedraw,
    /// The wake is held until its time; `poll` returns the delay.
    AwaitDeadline,
    /// Run the wake now.
    RunNow,
}

/// What the host does with a held wake before the event loop sleeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WakePoll {
    /// Nothing is held, or its frame is requested: sleep until an event.
    Idle,
    /// The window can draw again: ask for the frame that runs the wake.
    RequestRedraw,
    /// The held wake is due: run it now.
    Run,
    /// Sleep at most this many milliseconds, then poll again.
    Sleep(f64),
}

impl WakeDelivery {
    pub(crate) fn receive(&mut self, mode: WakeMode, now: Option<f64>) -> WakeStep {
        match mode {
            WakeMode::Now => {
                self.run(now);
                WakeStep::RunNow
            }
            WakeMode::NextFrame => {
                self.pending = true;
                if std::mem::replace(&mut self.frame_requested, true) {
                    WakeStep::AwaitRedraw
                } else {
                    WakeStep::RequestRedraw
                }
            }
            WakeMode::Limited => {
                self.frame_requested = false;
                if self.delay(now) > 0. {
                    self.pending = true;
                    WakeStep::AwaitDeadline
                } else {
                    self.run(now);
                    WakeStep::RunNow
                }
            }
        }
    }

    /// True while a wake is held.
    pub(crate) fn pending(&self) -> bool {
        self.pending
    }

    /// Call before the event loop sleeps, after every event of this turn.
    pub(crate) fn poll(&mut self, can_draw: bool, now: Option<f64>) -> WakePoll {
        if !self.pending {
            return WakePoll::Idle;
        }
        if can_draw {
            return if std::mem::replace(&mut self.frame_requested, true) {
                WakePoll::Idle
            } else {
                WakePoll::RequestRedraw
            };
        }
        // A requested frame may never come now.
        self.frame_requested = false;
        let delay = self.delay(now);
        if delay > 0. {
            WakePoll::Sleep(delay)
        } else {
            self.run(now);
            WakePoll::Run
        }
    }

    /// True once when a held wake runs before the frame that is being drawn.
    /// A frame for a window that cannot draw does not pass the limit.
    pub(crate) fn take_for_redraw(&mut self, can_draw: bool, now: Option<f64>) -> bool {
        let due = self.pending && (can_draw || self.delay(now) <= 0.);
        if due {
            self.run(now);
        }
        due
    }

    /// Receive a wake event while keeping `handle` armed when the wake is
    /// deferred (`NextFrame` or `Limited`). That prevents worker threads from
    /// flooding `EventLoopProxy::send_event(UserEvent::Wake)` while a redraw
    /// or hidden-window deadline is already pending; `handle` is acknowledged
    /// right before `Application::wake` runs.
    pub(crate) fn receive_with(
        &mut self,
        handle: &WakeHandle,
        mode: WakeMode,
        now: Option<f64>,
    ) -> WakeStep {
        let step = self.receive(mode, now);
        if step == WakeStep::RunNow {
            handle.acknowledge();
        }
        step
    }

    /// Poll a held wake before sleeping, acknowledging `handle` when it runs.
    pub(crate) fn poll_with(
        &mut self,
        handle: &WakeHandle,
        can_draw: bool,
        now: Option<f64>,
    ) -> WakePoll {
        let poll = self.poll(can_draw, now);
        if poll == WakePoll::Run {
            handle.acknowledge();
        }
        poll
    }

    /// Take a held wake before drawing a frame, acknowledging `handle` right
    /// before `Application::wake` runs.
    pub(crate) fn take_for_redraw_with(
        &mut self,
        handle: &WakeHandle,
        can_draw: bool,
        now: Option<f64>,
    ) -> bool {
        let due = self.take_for_redraw(can_draw, now);
        if due {
            handle.acknowledge();
        }
        due
    }

    /// Milliseconds until the next limited run may start.
    fn delay(&self, now: Option<f64>) -> f64 {
        match (self.last_run, now) {
            (Some(last), Some(now)) => (last + HIDDEN_WAKE_INTERVAL_MS - now).max(0.),
            _ => 0.,
        }
    }

    fn run(&mut self, now: Option<f64>) {
        self.pending = false;
        self.frame_requested = false;
        self.last_run = now;
    }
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
    use winit::event_loop::ControlFlow;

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

        assert!(matches!(
            delivery.receive(WakeMode::NextFrame, None),
            WakeStep::RequestRedraw
        ));
        for _ in 0..100 {
            assert!(matches!(
                delivery.receive(WakeMode::NextFrame, None),
                WakeStep::AwaitRedraw
            ));
        }
        assert_eq!(runtime.app().wakes, 0);
        assert!(runtime.computed().is_some());
        runtime
            .dispatch(Event::PointerUp { x: 20., y: 20. })
            .unwrap();
        assert_eq!(runtime.app().stops, 1);

        assert!(delivery.take_for_redraw(true, None));
        runtime.wake().unwrap();
        runtime.render_extended(100., 140., &mut Metrics).unwrap();
        assert_eq!(runtime.app().wakes, 1);
        assert!(runtime.computed().is_some());
        assert!(!delivery.take_for_redraw(true, None));
    }

    #[test]
    fn an_urgent_notification_can_consume_an_already_deferred_wake() {
        let (tx, rx) = mpsc::channel();
        let wake = WakeHandle::new(move || tx.send(()).unwrap());
        let mut delivery = WakeDelivery::default();

        wake.wake();
        rx.try_recv().unwrap();
        wake.acknowledge();
        assert!(matches!(
            delivery.receive(WakeMode::NextFrame, None),
            WakeStep::RequestRedraw
        ));
        assert!(delivery.pending());

        wake.wake();
        rx.try_recv().unwrap();
        wake.acknowledge();
        assert!(matches!(
            delivery.receive(WakeMode::Now, None),
            WakeStep::RunNow
        ));
        assert!(
            !delivery.take_for_redraw(true, None),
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
            assert_eq!(delivery.receive(WakeMode::Now, None), WakeStep::RunNow);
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
        let mode = |on_redraw, urgent, can_draw| wake_mode(&Hooks { on_redraw, urgent }, can_draw);
        assert_eq!(mode(true, false, true), WakeMode::NextFrame);
        assert_eq!(mode(true, true, true), WakeMode::Now, "an urgent wake");
        assert_eq!(mode(true, false, false), WakeMode::Limited, "cannot draw");
        assert_eq!(mode(true, true, false), WakeMode::Now, "urgent, hidden");
        for can_draw in [false, true] {
            assert_eq!(mode(false, false, can_draw), WakeMode::Now, "did not ask");
            assert_eq!(mode(false, true, can_draw), WakeMode::Now);
        }
    }

    #[test]
    fn a_held_wake_is_flushed_only_when_the_window_cannot_draw() {
        let mut delivery = WakeDelivery::default();
        assert_eq!(
            delivery.poll(false, None),
            WakePoll::Idle,
            "nothing is held"
        );

        assert_eq!(
            delivery.receive(WakeMode::NextFrame, None),
            WakeStep::RequestRedraw
        );
        assert_eq!(
            delivery.poll(true, None),
            WakePoll::Idle,
            "a frame will come"
        );
        assert!(delivery.pending());
        assert_eq!(delivery.poll(false, None), WakePoll::Run);
        assert!(!delivery.pending());
        assert_eq!(delivery.poll(false, None), WakePoll::Idle, "it runs once");
        assert!(
            !delivery.take_for_redraw(true, None),
            "the next redraw has nothing to run"
        );
    }

    /// One limited wake at `now` milliseconds.
    fn limited(delivery: &mut WakeDelivery, now: f64) -> WakeStep {
        delivery.receive(WakeMode::Limited, Some(now))
    }

    #[test]
    fn many_wakes_while_hidden_run_at_the_limited_rate_and_the_last_one_runs() {
        let mut delivery = WakeDelivery::default();
        let mut runs = Vec::new();
        // One wake every 0.1 ms for one second, then silence.
        for tick in 0..10_000 {
            let now = f64::from(tick) / 10.;
            if limited(&mut delivery, now) == WakeStep::RunNow {
                runs.push(now);
            }
            if delivery.poll(false, Some(now)) == WakePoll::Run {
                runs.push(now);
            }
        }
        assert_eq!(runs[0], 0., "the first wake runs at once");
        assert!((55..=61).contains(&runs.len()), "{} runs", runs.len());
        assert!(runs
            .windows(2)
            .all(|pair| pair[1] - pair[0] >= HIDDEN_WAKE_INTERVAL_MS - 1e-9));
        // No other event arrives: the loop sleeps until the deadline.
        let last_wake = 999.9;
        assert!(delivery.pending());
        let WakePoll::Sleep(delay) = delivery.poll(false, Some(last_wake)) else {
            panic!("the held wake needs a deadline");
        };
        assert!(delay > 0. && delay <= HIDDEN_WAKE_INTERVAL_MS);
        assert_eq!(
            delivery.poll(false, Some(last_wake + delay + 1e-6)),
            WakePoll::Run
        );
        assert_eq!(delivery.poll(false, Some(last_wake + 100.)), WakePoll::Idle);
    }

    #[test]
    fn a_wake_after_a_quiet_time_runs_at_once_and_idle_sets_no_deadline() {
        let mut delivery = WakeDelivery::default();
        assert_eq!(delivery.poll(false, Some(0.)), WakePoll::Idle);
        for now in [0., 100., 5_000.] {
            assert_eq!(limited(&mut delivery, now), WakeStep::RunNow);
            assert_eq!(delivery.poll(false, Some(now)), WakePoll::Idle);
        }
        assert_eq!(limited(&mut delivery, 5_001.), WakeStep::AwaitDeadline);
        // A wake that arrives late takes the held one with it.
        assert_eq!(limited(&mut delivery, 5_100.), WakeStep::RunNow);
        assert_eq!(delivery.poll(false, Some(5_100.)), WakePoll::Idle);
    }

    #[test]
    fn an_urgent_wake_takes_the_limited_one_with_it() {
        let mut delivery = WakeDelivery::default();
        limited(&mut delivery, 0.);
        assert_eq!(limited(&mut delivery, 1.), WakeStep::AwaitDeadline);
        assert_eq!(delivery.receive(WakeMode::Now, Some(2.)), WakeStep::RunNow);
        assert_eq!(delivery.poll(false, Some(3.)), WakePoll::Idle);
        assert!(!delivery.take_for_redraw(true, Some(3.)));
    }

    #[test]
    fn a_limited_wake_runs_once_before_the_frame_when_the_window_returns() {
        let mut delivery = WakeDelivery::default();
        limited(&mut delivery, 0.);
        assert_eq!(limited(&mut delivery, 1.), WakeStep::AwaitDeadline);
        assert_eq!(delivery.poll(true, Some(2.)), WakePoll::RequestRedraw);
        assert_eq!(delivery.poll(true, Some(2.)), WakePoll::Idle, "one request");
        assert!(delivery.take_for_redraw(true, Some(2.)), "no extra delay");
        assert!(!delivery.take_for_redraw(true, Some(3.)), "no second run");
        assert_eq!(delivery.poll(false, Some(100.)), WakePoll::Idle);
    }

    #[test]
    fn a_wake_held_for_a_frame_is_limited_when_the_window_hides() {
        let mut delivery = WakeDelivery::default();
        delivery.receive(WakeMode::NextFrame, Some(0.));
        assert!(delivery.take_for_redraw(true, Some(1.)));
        delivery.receive(WakeMode::NextFrame, Some(2.));
        let WakePoll::Sleep(delay) = delivery.poll(false, Some(3.)) else {
            panic!("the run a moment ago counts");
        };
        assert!((delay - (1. + HIDDEN_WAKE_INTERVAL_MS - 3.)).abs() < 1e-9);
        // Visible again before the deadline: the frame is requested anew.
        assert_eq!(delivery.poll(true, Some(4.)), WakePoll::RequestRedraw);
    }

    #[test]
    fn a_frame_for_a_hidden_window_does_not_pass_the_limit() {
        let mut delivery = WakeDelivery::default();
        limited(&mut delivery, 0.);
        limited(&mut delivery, 1.);
        assert!(!delivery.take_for_redraw(false, Some(2.)));
        assert!(delivery.pending());
        assert!(delivery.take_for_redraw(false, Some(20.)));
    }

    #[test]
    fn a_platform_without_a_clock_never_holds_a_limited_wake() {
        let mut delivery = WakeDelivery::default();
        for _ in 0..3 {
            assert_eq!(delivery.receive(WakeMode::Limited, None), WakeStep::RunNow);
        }
    }

    #[test]
    fn the_loop_sleeps_until_an_event_unless_a_wake_is_held() {
        assert_eq!(crate::wake_control_flow(None), ControlFlow::Wait);
        assert!(matches!(
            crate::wake_control_flow(Some(Duration::from_millis(16))),
            ControlFlow::WaitUntil(_)
        ));
    }

    #[test]
    fn a_redraw_takes_the_held_wake_once_before_it_draws() {
        let mut delivery = WakeDelivery::default();
        assert!(
            !delivery.take_for_redraw(true, None),
            "a redraw with no held wake only draws"
        );
        delivery.receive(WakeMode::NextFrame, None);
        delivery.receive(WakeMode::NextFrame, None);
        assert!(
            delivery.take_for_redraw(true, None),
            "the wake runs before the draw"
        );
        assert!(
            !delivery.take_for_redraw(true, None),
            "a second redraw only draws"
        );
    }

    #[test]
    fn next_frame_wake_prevents_runloop_send_event_flood_until_redraw() {
        let (tx, rx) = mpsc::channel();
        let handle = WakeHandle::new(move || tx.send(()).unwrap());
        let mut delivery = WakeDelivery::default();

        // First worker wake notifies the event loop once.
        handle.wake();
        assert_eq!(rx.try_iter().count(), 1);
        assert_eq!(
            delivery.receive_with(&handle, WakeMode::NextFrame, Some(0.)),
            WakeStep::RequestRedraw
        );

        // Thousands of worker wakes before RedrawRequested must NOT send
        // redundant UserEvent::Wake notifications into the event loop.
        for _ in 0..1_000 {
            handle.wake();
        }
        assert_eq!(
            rx.try_iter().count(),
            0,
            "no redundant wake events while NextFrame redraw is pending"
        );

        // RedrawRequested takes the held wake and re-arms the handle.
        assert!(delivery.take_for_redraw_with(&handle, true, Some(16.)));
        assert!(!delivery.take_for_redraw_with(&handle, true, Some(17.)));

        // A worker wake after redraw notifies once for the next frame.
        handle.wake();
        assert_eq!(rx.try_iter().count(), 1);
    }

    #[test]
    fn wake_urgent_still_wakes_immediately_while_next_frame_is_pending() {
        let (tx, rx) = mpsc::channel();
        let handle = WakeHandle::new(move || tx.send(()).unwrap());
        let mut delivery = WakeDelivery::default();

        handle.wake();
        assert_eq!(rx.try_iter().count(), 1);
        assert_eq!(
            delivery.receive_with(&handle, WakeMode::NextFrame, Some(0.)),
            WakeStep::RequestRedraw
        );

        // Ordinary wake is coalesced; urgent wake still reaches the loop.
        handle.wake();
        assert_eq!(rx.try_iter().count(), 0);
        handle.wake_urgent();
        assert_eq!(rx.try_iter().count(), 1);
        assert_eq!(
            delivery.receive_with(&handle, WakeMode::Now, Some(1.)),
            WakeStep::RunNow
        );
        assert!(!delivery.take_for_redraw_with(&handle, true, Some(16.)));
    }

    #[test]
    fn hidden_limited_wake_also_avoids_flooding_until_deadline_runs() {
        let (tx, rx) = mpsc::channel();
        let handle = WakeHandle::new(move || tx.send(()).unwrap());
        let mut delivery = WakeDelivery::default();

        // First wake while hidden runs immediately and acknowledges.
        handle.wake();
        assert_eq!(rx.try_iter().count(), 1);
        assert_eq!(
            delivery.receive_with(&handle, WakeMode::Limited, Some(0.)),
            WakeStep::RunNow
        );

        // Second wake within the hidden interval is held; subsequent wakes do not flood.
        handle.wake();
        assert_eq!(rx.try_iter().count(), 1);
        assert_eq!(
            delivery.receive_with(&handle, WakeMode::Limited, Some(1.)),
            WakeStep::AwaitDeadline
        );
        for _ in 0..500 {
            handle.wake();
        }
        assert_eq!(rx.try_iter().count(), 0);

        // Once the deadline expires, poll_with runs and re-arms the handle.
        assert_eq!(delivery.poll_with(&handle, false, Some(20.)), WakePoll::Run);
        handle.wake();
        assert_eq!(rx.try_iter().count(), 1);
    }
}
