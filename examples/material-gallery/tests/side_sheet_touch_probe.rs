//! Runtime-level diagnostic for vertical touch scrolling in a detached modal
//! Side Sheet. This uses the exact Gallery application and Surface Runtime.
//! It does not exercise Metal presentation or the platform touch router.

use surface::{Rect, Role};
use surface_app::{Event, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::TextSystem;

const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 580.0;
const PANEL: &str = "sheet-demo-panel";
const HEADER: &str = "sheet-demo-panel-header";
const CONTENT: &str = "sheet-demo-panel-content";
const LONG: &str = "sheet-demo-long";
const LAST: &str = "sheet-demo-last";
const MAIN_STATUS: &str = "sheet-demo-main-status";

fn frame(runtime: &mut Runtime<Gallery>, fonts: &mut TextSystem) {
    runtime
        .render(WIDTH, HEIGHT, fonts)
        .expect("Gallery frame renders");
}

fn activate(runtime: &mut Runtime<Gallery>, fonts: &mut TextSystem, id: &str) {
    assert!(
        runtime.activate(id).expect("Gallery control activates"),
        "{id} changed"
    );
    frame(runtime, fonts);
}

fn bounds(runtime: &Runtime<Gallery>, id: &str) -> Rect {
    let node = runtime
        .dom()
        .by_id(id)
        .unwrap_or_else(|| panic!("missing node {id}"));
    runtime.computed().expect("layout exists").nodes[node.index()].bounds
}

fn main_status(runtime: &Runtime<Gallery>) -> String {
    let id = runtime
        .dom()
        .by_id(MAIN_STATUS)
        .expect("main status exists");
    runtime
        .dom()
        .get(id)
        .expect("main status node")
        .text_value()
        .unwrap()
        .to_owned()
}

fn touch(runtime: &mut Runtime<Gallery>, event: Event) {
    runtime
        .dispatch_touch(event)
        .expect("Runtime accepts touch event");
}

#[test]
fn vertical_touch_scroll_inside_detached_modal_does_not_dismiss_or_activate() {
    let mut runtime = Runtime::new(Gallery::default()).expect("Gallery Runtime starts");
    let mut fonts = TextSystem::default();
    runtime
        .set_viewport(WIDTH, HEIGHT)
        .expect("viewport is accepted");
    frame(&mut runtime, &mut fonts);
    activate(&mut runtime, &mut fonts, "section-2");
    activate(&mut runtime, &mut fonts, "side-sheet-demo-show");
    activate(&mut runtime, &mut fonts, "theme");
    activate(&mut runtime, &mut fonts, "sheet-demo-rtl");
    activate(&mut runtime, &mut fonts, "sheet-demo-scale");
    activate(&mut runtime, &mut fonts, "sheet-demo-modal");
    activate(&mut runtime, &mut fonts, "sheet-demo-detached");
    activate(&mut runtime, &mut fonts, "sheet-demo-open");

    let panel_id = runtime.dom().by_id(PANEL).expect("open Side Sheet panel");
    let panel_node = runtime.dom().get(panel_id).expect("panel node");
    assert_eq!(panel_node.role(), Role::Dialog);
    assert_eq!(panel_node.name(), "工作區詳細資料");
    let header_before = bounds(&runtime, HEADER);
    let content_before = bounds(&runtime, CONTENT);
    let text_before = bounds(&runtime, LONG);
    let last_before = bounds(&runtime, LAST);
    let metrics_before = runtime
        .scroll_metrics(CONTENT)
        .expect("Side Sheet content has scroll metrics");
    assert!(
        metrics_before.content.1 > metrics_before.viewport.1,
        "200% content must overflow its clipped viewport"
    );
    assert!(
        last_before.y + last_before.height > content_before.y + content_before.height,
        "the final action starts below the content viewport"
    );

    let action_status_before = main_status(&runtime);
    let origin = (
        text_before.x + text_before.width / 2.0,
        text_before.y + text_before.height / 2.0,
    );
    touch(
        &mut runtime,
        Event::PointerDown {
            x: origin.0,
            y: origin.1,
        },
    );
    let candidate = runtime.has_touch_scroll_capture();
    touch(
        &mut runtime,
        Event::PointerMove {
            x: origin.0 + 1.0,
            y: origin.1 - 96.0,
        },
    );
    frame(&mut runtime, &mut fonts);
    let moved = runtime
        .scroll_metrics(CONTENT)
        .expect("content scroll metrics remain");
    assert!(moved.offset.1 > metrics_before.offset.1,
            "vertical touch offset {:?} did not exceed {:?}; started at {:?}; scroll capture: {candidate}",
            moved.offset, metrics_before.offset, origin);
    assert_eq!(
        bounds(&runtime, HEADER),
        header_before,
        "header remains fixed"
    );
    assert!(
        runtime.dom().by_id(PANEL).is_some(),
        "horizontal dismiss recognizer did not close the sheet"
    );
    assert_eq!(
        runtime.focused(),
        Some("sheet-demo-panel-close"),
        "touch scrolling does not move modal focus"
    );
    assert_eq!(
        main_status(&runtime),
        action_status_before,
        "the main action did not run while scrolling the panel"
    );
    touch(
        &mut runtime,
        Event::PointerUp {
            x: origin.0 + 1.0,
            y: origin.1 - 96.0,
        },
    );
    frame(&mut runtime, &mut fonts);
    let released = runtime
        .scroll_metrics(CONTENT)
        .expect("content scroll metrics remain");
    assert!(
        released.offset.1 > metrics_before.offset.1,
        "normal touch release keeps the scroll position"
    );
    assert!(
        runtime.dom().by_id(PANEL).is_some(),
        "release leaves the sheet open"
    );
    assert_eq!(
        bounds(&runtime, HEADER),
        header_before,
        "header stays fixed after release"
    );

    let cancel_origin = (
        text_before.x + text_before.width / 2.0,
        text_before.y + text_before.height / 2.0,
    );
    let before_cancel = runtime.scroll_metrics(CONTENT).unwrap().offset.1;
    touch(
        &mut runtime,
        Event::PointerDown {
            x: cancel_origin.0,
            y: cancel_origin.1,
        },
    );
    touch(
        &mut runtime,
        Event::PointerMove {
            x: cancel_origin.0,
            y: cancel_origin.1 - 48.0,
        },
    );
    frame(&mut runtime, &mut fonts);
    assert!(
        runtime.scroll_metrics(CONTENT).unwrap().offset.1 > before_cancel,
        "second vertical touch changes the preview before cancellation"
    );
    assert!(
        runtime
            .cancel_touch_scroll_capture()
            .expect("touch capture cancels"),
        "active touch scroll reports cancellation"
    );
    frame(&mut runtime, &mut fonts);
    assert_eq!(
        runtime.scroll_metrics(CONTENT).unwrap().offset.1,
        before_cancel,
        "cancel restores this contact's starting scroll position"
    );
    assert!(
        runtime.dom().by_id(PANEL).is_some(),
        "cancel leaves the sheet open"
    );
    assert_eq!(
        bounds(&runtime, HEADER),
        header_before,
        "header remains fixed after cancellation"
    );
    assert_eq!(
        main_status(&runtime),
        action_status_before,
        "cancellation did not activate the main action"
    );
}
