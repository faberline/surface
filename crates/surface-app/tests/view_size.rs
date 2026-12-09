//! An application builds many `View` values on the stack before the runtime
//! takes them. The size of `View` therefore sets how much stack a view
//! function needs.

use surface_app::View;

/// A field that few views set belongs in the boxed rare part of `View`.
/// Put a new field there, or box it, before you raise this limit.
#[cfg(target_pointer_width = "64")]
#[test]
fn a_view_stays_within_its_size_budget() {
    let size = std::mem::size_of::<View<()>>();
    assert!(size <= 1536, "View is {size} bytes");
}
