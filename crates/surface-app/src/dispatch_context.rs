//! Context that a runtime publishes while it dispatches input or builds a view.
//!
//! Key handlers and view builders are plain closures without access to the
//! [`crate::Runtime`]. A component that needs the host clock for a key press
//! (a menu typeahead buffer) or the window size while it builds (a context
//! menu that flips at the window edge) reads it here. The values exist only
//! while the runtime is inside the call, and they are restored afterwards so
//! nested runtimes on one thread do not see each other's values.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SCOPE_EPOCH: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static INPUT_TIME_MS: Cell<Option<f64>> = const { Cell::new(None) };
    static INPUT_SCOPE_EPOCH: Cell<Option<u64>> = const { Cell::new(None) };
    static VIEW_VIEWPORT: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
    static VIEWPORT_READ: Cell<bool> = const { Cell::new(false) };
}

/// Allocate a fresh epoch token for a new runtime or modal scope transition.
pub(crate) fn next_scope_epoch() -> u64 {
    NEXT_SCOPE_EPOCH.fetch_add(1, Ordering::Relaxed)
}

/// The active modal-scope epoch for the key press being dispatched now.
///
/// Constant across view rebuilds while the same modal scope stays open, and
/// distinct whenever a modal opens, closes, or runs in a different [`crate::Runtime`].
/// A stateful key handler (such as a menu typeahead buffer) can reset stale
/// state when the epoch changes.
pub fn input_scope_epoch() -> Option<u64> {
    INPUT_SCOPE_EPOCH.with(Cell::get)
}

/// The host's monotonic clock, in milliseconds, for the key press that the
/// runtime is dispatching now.
///
/// This is the last value passed to [`crate::Runtime::set_time`]. Hosts
/// call it before they dispatch input, so the value is the time of the
/// event. It is `None` outside a key dispatch and when the host never set a
/// time. It never panics, also on `wasm32-unknown-unknown`.
pub fn input_time_ms() -> Option<f64> {
    INPUT_TIME_MS.with(Cell::get)
}

/// The logical viewport `(width, height)` of the runtime whose
/// [`crate::Application::view`] is running now.
///
/// It is `None` outside a view build and before the host reported a size.
/// A view that reads it is rebuilt when the viewport changes, so a popup
/// placed with it follows a window resize.
pub fn view_viewport() -> Option<(f32, f32)> {
    VIEWPORT_READ.with(|read| read.set(true));
    VIEW_VIEWPORT.with(Cell::get)
}

pub(crate) struct InputTimeScope(Option<f64>, Option<u64>);

impl Drop for InputTimeScope {
    fn drop(&mut self) {
        INPUT_TIME_MS.with(|cell| cell.set(self.0));
        INPUT_SCOPE_EPOCH.with(|cell| cell.set(self.1));
    }
}

/// Publish `now_ms` and `scope_epoch` until the returned guard drops.
pub(crate) fn enter_input_time(now_ms: Option<f64>, scope_epoch: u64) -> InputTimeScope {
    InputTimeScope(
        INPUT_TIME_MS.with(|cell| cell.replace(now_ms)),
        INPUT_SCOPE_EPOCH.with(|cell| cell.replace(Some(scope_epoch))),
    )
}

/// Run a view builder with `viewport` published. Also return whether the
/// builder read the viewport.
pub(crate) fn build_with_viewport<R>(
    viewport: Option<(f32, f32)>,
    build: impl FnOnce() -> R,
) -> (R, bool) {
    struct Restore(Option<(f32, f32)>, bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            VIEW_VIEWPORT.with(|cell| cell.set(self.0));
            VIEWPORT_READ.with(|cell| cell.set(self.1));
        }
    }
    let _restore = Restore(
        VIEW_VIEWPORT.with(|cell| cell.replace(viewport)),
        VIEWPORT_READ.with(|cell| cell.replace(false)),
    );
    let result = build();
    let read = VIEWPORT_READ.with(Cell::get);
    (result, read)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_exist_only_inside_their_scope() {
        assert_eq!(input_time_ms(), None);
        assert_eq!(input_scope_epoch(), None);
        {
            let _outer = enter_input_time(Some(10.), 7);
            assert_eq!(input_time_ms(), Some(10.));
            assert_eq!(input_scope_epoch(), Some(7));
            {
                let _inner = enter_input_time(None, 8);
                assert_eq!(input_time_ms(), None);
                assert_eq!(input_scope_epoch(), Some(8));
            }
            assert_eq!(input_time_ms(), Some(10.));
            assert_eq!(input_scope_epoch(), Some(7));
        }
        assert_eq!(input_time_ms(), None);
        assert_eq!(input_scope_epoch(), None);

        let (seen, read) = build_with_viewport(Some((800., 600.)), view_viewport);
        assert_eq!((seen, read), (Some((800., 600.)), true));
        let ((), read) = build_with_viewport(Some((800., 600.)), || ());
        assert!(!read);
        assert_eq!(view_viewport(), None);
    }
}
