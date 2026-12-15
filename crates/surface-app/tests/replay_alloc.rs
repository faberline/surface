//! Allocation overhead of the replay hooks (issue #160, O15). Own test binary
//! because it installs a counting global allocator.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};
use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};

const CYCLE_ALLOCS: u64 = 4001;
const CYCLES: usize = 100;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

struct Counting;
fn bump() {
    let _ = COUNTING.try_with(|on| {
        if on.get() {
            let _ = COUNT.try_with(|n| n.set(n.get() + 1));
        }
    });
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn count(f: impl FnOnce()) -> u64 {
    COUNT.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    f();
    COUNTING.with(|on| on.set(false));
    COUNT.with(Cell::get)
}

#[derive(Clone)]
enum Msg {
    Bump,
}
struct App {
    n: u32,
}
impl Application for App {
    type Message = Msg;
    fn update(&mut self, Msg::Bump: Msg) {
        self.n += 1;
    }
    fn view(&self) -> View<Msg> {
        View::new(Node::new(Role::Window, "Alloc").styled(Style::column())).children([View::new(
            Node::new(Role::Button, "OK")
                .id("ok")
                .styled(Style::default().height(Length::Px(40.))),
        )
        .on_press(Msg::Bump)])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size * 1.5)
    }
}

fn runtime() -> Runtime<App> {
    let mut runtime = Runtime::new(App { n: 0 }).unwrap();
    runtime.render(320., 240., &mut Metrics).unwrap();
    runtime
}

fn cycles(runtime: &mut Runtime<App>) {
    for _ in 0..CYCLES {
        runtime
            .dispatch(Event::PointerDown { x: 10., y: 10. })
            .unwrap();
        runtime
            .dispatch(Event::PointerUp { x: 10., y: 10. })
            .unwrap();
        runtime.render(320., 240., &mut Metrics).unwrap();
    }
}

#[test]
fn unattached_replay_hooks_do_not_allocate() {
    let mut rt = runtime();
    let allocs = count(|| cycles(&mut rt));
    assert_eq!(allocs, CYCLE_ALLOCS);
}

#[cfg(feature = "devtools")]
#[test]
fn attached_replay_recorder_allocates_negative_control() {
    use surface_app::replay::ReplayRecorder;
    let mut rt = runtime();
    rt.attach_replay(ReplayRecorder::new("Alloc", (320., 240.), 1.0));
    let allocs = count(|| cycles(&mut rt));
    assert!(
        allocs > CYCLE_ALLOCS,
        "negative control: attached replay recorder should allocate above {CYCLE_ALLOCS}, got {allocs}"
    );
}
