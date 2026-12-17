//! Browser proof for the controlled Material switch and its projected semantics.

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, near,
    projected, resize, Raster,
};
use super::{focus, material_web_contrast, point, state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "switch-demo-show";
const BACK: &str = "switch-demo-back";
const THEME: &str = "switch-demo-theme";
const RTL: &str = "switch-demo-rtl";
const LARGE: &str = "switch-demo-large-text";
const SCROLL: &str = "switch-demo-scroll";
const PLAIN: &str = "switch-demo-plain";
const SELECTED: &str = "switch-demo-selected-icon";
const BOTH: &str = "switch-demo-both-icons";
const DISABLED_OFF: &str = "switch-demo-disabled-off";
const DISABLED_ON: &str = "switch-demo-disabled-on";
const IDS: [&str; 5] = [PLAIN, SELECTED, BOTH, DISABLED_OFF, DISABLED_ON];
const NAMES: [&str; 5] = [
    "通知",
    "相機",
    "在行動網路上同步專案資料與附件",
    "位置存取",
    "自動備份",
];
const INITIAL: [bool; 5] = [false, true, false, false, true];
const AFTER_SPACE: [bool; 5] = [true, true, false, false, true];
const AFTER_CLICK: [bool; 5] = [true, false, false, false, true];
const AFTER_LABEL: [bool; 5] = [true, false, true, false, true];
const STEM: &str = "material-switch";
pub(super) const CONTRAST_STEPS: [&str; 1] = ["M397"];
pub(super) const DRAG_STEPS: [&str; 1] = ["M398"];
const DRAG_TRACE: &str = r#"
    (() => {
        window.switchDragContacts = [];
        const canvas = document.getElementById('surface');
        for (const kind of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel']) {
            document.addEventListener(kind, event => {
                if (event.target !== canvas) return;
                window.switchDragContacts.push({
                    kind, id: event.pointerId, device: event.pointerType,
                    trusted: event.isTrusted, buttons: event.buttons,
                });
            }, {capture: true, passive: true});
        }
    })()
"#;

type Rect = [f64; 4];
type Rgb = [u8; 3];

#[derive(Serialize)]
struct Geometry {
    row: Rect,
    track: Rect,
    handle: Rect,
    layer: Rect,
    label: Rect,
    icon: Option<Rect>,
}

fn size(rect: Rect) -> [f64; 2] {
    [rect[2], rect[3]]
}

fn center(rect: Rect) -> (f64, f64) {
    (rect[0] + rect[2] / 2., rect[1] + rect[3] / 2.)
}

async fn values(tab: &Tab, expected: [bool; 5], changes: u32) -> Result<Value> {
    until(
        tab,
        &format!(
            "s.switch_demo.changes === {changes} && JSON.stringify(s.switch_demo.checked) === {}",
            json!(json!(expected).to_string())
        ),
    )
    .await?;
    tab.settle().await?;
    let actual = state(tab).await?["switch_demo"].clone();
    check_eq!(
        actual["checked"],
        json!(expected),
        "controlled switch values"
    );
    check_eq!(actual["changes"], json!(changes), "effective value changes");
    Ok(actual)
}

async fn interaction(tab: &Tab, key: &str, id: Option<&str>) -> Result<()> {
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.{key} === {}",
        json!(id)
    ))
    .await
}

async fn optional_bounds(tab: &Tab, id: &str) -> Result<Option<Rect>> {
    let raw = tab
        .eval_f64s(&format!("window.gallery.control_bounds({id:?})"))
        .await?;
    match raw {
        empty if empty.is_empty() => Ok(None),
        rect => Ok(Some(rect.try_into().map_err(|rect| {
            anyhow::anyhow!("expected four bounds for {id}: {rect:?}")
        })?)),
    }
}

async fn geometry(
    tab: &Tab,
    id: &str,
    checked: bool,
    diameter: f64,
    icon: bool,
    rtl: bool,
) -> Result<Geometry> {
    let handle_id = format!("{id}-handle");
    let track_id = format!("{id}-track");
    let offset = if checked != rtl { 36. } else { 16. };
    tab.wait_for(&format!(
        "(() => {{ const h=window.gallery.control_bounds({handle_id:?});
            const track=window.gallery.control_bounds({track_id:?});
            return h[2] === {diameter} && Math.abs(h[0] + h[2] / 2 - track[0] - {offset}) < 0.05;
        }})()"
    ))
    .await?;
    tab.settle().await?;
    let row = bounds(tab, id).await?;
    let track = bounds(tab, &track_id).await?;
    let handle = bounds(tab, &handle_id).await?;
    let layer = bounds(tab, &format!("{id}-state-layer")).await?;
    let label = bounds(tab, &format!("{id}-label")).await?;
    let artwork = optional_bounds(tab, &format!("{id}-icon")).await?;
    check_eq!(size(track), [52., 32.], format!("{id} track"));
    check_eq!(size(handle), [diameter, diameter], format!("{id} handle"));
    check_eq!(size(layer), [40., 40.], format!("{id} state layer"));
    check_eq!(
        artwork.map(size),
        icon.then_some([16., 16.]),
        format!("{id} returned icon")
    );
    let (handle_x, handle_y) = center(handle);
    check!(
        near(handle_x - track[0], offset)
            && near(handle_y, center(track).1)
            && near(handle_x, center(layer).0)
            && near(handle_y, center(layer).1),
        "{id} handle and layer share the expected center"
    );
    check!(
        artwork.is_none_or(|rect| {
            contains(handle, rect)
                && near(center(rect).0, handle_x)
                && near(center(rect).1, handle_y)
        }),
        "{id} icon stays centered inside the handle"
    );
    check!(
        row[2] >= 48.
            && row[3] >= 48.
            && contains(row, label)
            && contains(row, track)
            && contains(row, layer)
            && (if rtl {
                track[0] + track[2] <= label[0]
            } else {
                label[0] + label[2] <= track[0]
            }),
        "{id} has a full hit row and mirrors the label and track by direction: {row:?}"
    );
    Ok(Geometry {
        row,
        track,
        handle,
        layer,
        label,
        icon: artwork,
    })
}

async fn switch_nodes(tab: &Tab, expected: [bool; 5]) -> Result<Vec<Value>> {
    let tree = ax_tree(tab).await?;
    let mut nodes = Vec::with_capacity(IDS.len());
    for (index, (id, name)) in IDS.into_iter().zip(NAMES).enumerate() {
        let node = ax(&tree, "switch", name)?;
        let expected_state = json!(if expected[index] { "true" } else { "false" });
        check_eq!(
            ax_property(node, "checked"),
            Some(&expected_state),
            format!("{id} AX value")
        );
        let disabled = index >= 3;
        check_eq!(
            ax_property(node, "disabled") == Some(&json!(true)),
            disabled,
            format!("{id} AX disabled state")
        );
        let proxy = projected(id);
        check_eq!(
            tab.eval(&format!("{proxy}?.hasAttribute('data-surface-action')"))
                .await?,
            !disabled,
            format!("{id} projected activation")
        );
        nodes.push(node.clone());
    }
    Ok(nodes)
}

async fn route(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1800).await?;
    until(tab, "s.section === 0 && !s.dark && !s.switch_demo.visible").await?;
    activate(tab, SHOW).await?;
    until(
        tab,
        "s.switch_demo.visible && !s.switch_demo.rtl && s.switch_demo.text_scale === 1",
    )
    .await?;
    focused(tab, BACK).await?;
    resize(tab, 960, 800).await
}

fn token(palette: &Value, name: &str) -> Result<Rgb> {
    let [r, g, b, alpha]: [u8; 4] = serde_json::from_value(palette[name].clone())
        .with_context(|| format!("authored switch token {name}"))?;
    check_eq!(alpha, 255, format!("{name} is an opaque theme token"));
    Ok([r, g, b])
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    let path = env.artifact(&format!("{STEM}-{name}.png"));
    tab.settle().await?;
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn mouse_input(tab: &Tab, kind: &str, point: (f64, f64), held: bool) -> Result<()> {
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({
            "type": kind,
            "x": point.0,
            "y": point.1,
            "button": if kind == "mouseMoved" { "none" } else { "left" },
            "buttons": u8::from(held),
            "clickCount": 1,
            "pointerType": "mouse",
        }),
    )
    .await?;
    Ok(())
}

async fn touch_input(tab: &Tab, kind: &str, point: Option<(f64, f64)>) -> Result<()> {
    let touch_points = point.map_or_else(
        || json!([]),
        |(x, y)| json!([{"x":x,"y":y,"id":1,"force":1.0}]),
    );
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":kind,"touchPoints":touch_points}),
    )
    .await?;
    Ok(())
}

async fn handle_center(tab: &Tab, id: &str) -> Result<(f64, f64)> {
    Ok(center(bounds(tab, &format!("{id}-handle")).await?))
}

fn canvas_point(canvas: [f64; 4], track: Rect, x: f64, y: f64) -> (f64, f64) {
    (canvas[0] + track[0] + x, canvas[1] + track[1] + y)
}

async fn drag_preview(
    tab: &Tab,
    id: &str,
    initial: (f64, f64),
    expected: [bool; 5],
    changes: u32,
    midpoint: f64,
    moving_right: bool,
) -> Result<((f64, f64), Vec<Value>)> {
    if moving_right {
        tab.wait_for(&format!("(() => {{const h=window.gallery.control_bounds({:?}+'-handle');return h[0]+h[2]/2>{midpoint};}})()", id)).await?;
    } else {
        tab.wait_for(&format!("(() => {{const h=window.gallery.control_bounds({:?}+'-handle');return h[0]+h[2]/2<{midpoint};}})()", id)).await?;
    }
    let after = handle_center(tab, id).await?;
    check!(
        if moving_right {
            after.0 > initial.0
        } else {
            after.0 < initial.0
        },
        "{id} thumb preview follows the physical drag direction: {initial:?} -> {after:?}"
    );
    values(tab, expected, changes).await?;
    let nodes = switch_nodes(tab, expected).await?;
    Ok((after, nodes))
}

async fn assert_trusted_sequence(tab: &Tab, device: &str, sequence: &[&str]) -> Result<Value> {
    let trace = tab.eval("window.switchDragContacts").await?;
    let events = trace.as_array().context("expected switch pointer trace")?;
    let mut next = 0;
    for event in events.iter().filter(|event| event["device"] == device) {
        if next < sequence.len() && event["trusted"] == true && event["kind"] == sequence[next] {
            next += 1;
        }
    }
    check!(
        next == sequence.len(),
        "trusted {device} pointer events include {sequence:?} in order: {trace}"
    );
    Ok(trace)
}

async fn semantics(env: &Env, tab: &Tab) -> Result<Value> {
    let before = values(tab, INITIAL, 0).await?;
    let plain = geometry(tab, PLAIN, false, 16., false, false).await?;
    let selected = geometry(tab, SELECTED, true, 24., true, false).await?;
    let both = geometry(tab, BOTH, false, 24., true, false).await?;
    let disabled_off = geometry(tab, DISABLED_OFF, false, 24., true, false).await?;
    let disabled_on = geometry(tab, DISABLED_ON, true, 24., true, false).await?;
    let ink = &before["palette"];
    let frame = capture(env, tab, "wide-settled").await?;
    let (plain_x, plain_y) = center(plain.handle);
    check_eq!(
        frame.sample(plain_x, plain_y)?,
        token(ink, "outline")?,
        "plain off handle paint"
    );
    check_eq!(
        frame.sample(plain_x, plain.handle[1] + plain.handle[3] + 1.5)?,
        token(ink, "surface_container_highest")?,
        "the enabled thumb casts no shadow onto the track"
    );
    let (track_x, track_y) = (selected.track[0] + 10., center(selected.track).1);
    check_eq!(
        frame.sample(track_x, track_y)?,
        token(ink, "primary")?,
        "selected track paint"
    );
    let selected_icon = selected.icon.context("selected-only icon rectangle")?;
    let primary = token(ink, "primary")?;
    let icon_pixels = frame
        .colors(selected_icon)?
        .get(&primary)
        .copied()
        .unwrap_or_default();
    check!(
        icon_pixels > 16,
        "selected-only variant paints its actual icon"
    );

    let nodes = switch_nodes(tab, INITIAL).await?;
    let order = [THEME, RTL, LARGE, PLAIN, SELECTED, BOTH, BACK];
    for id in order {
        tab.press("Tab").await?;
        focused(tab, id).await?;
    }
    tab.press("Shift+Tab").await?;
    focused(tab, BOTH).await?;
    let tree = ax_tree(tab).await?;
    let focused_node = ax(&tree, "switch", NAMES[2])?;
    check_eq!(
        ax_property(focused_node, "focused"),
        Some(&json!(true)),
        "real AX focus on the enabled switch"
    );
    values(tab, INITIAL, 0).await?;
    Ok(json!({
        "nodes": nodes, "focused_node": focused_node, "tab_order": order, "wrap_reverse": BOTH,
        "controls": [plain, selected, both, disabled_off, disabled_on], "selected_icon_primary_pixels": icon_pixels,
        "state": before, "capture": "material-switch-wide-settled.png",
    }))
}

async fn contact(tab: &Tab, id: &str) -> Result<(f64, f64)> {
    let target = point(tab, id).await?;
    let area: Rect = target
        .b
        .try_into()
        .map_err(|_| anyhow::anyhow!("hit bounds for {id}"))?;
    let scroller = bounds(tab, SCROLL).await?;
    check!(
        contains(scroller, area) && contains([0., 0., target.canvas[2], target.canvas[3]], area),
        "{id} is visible inside the scroll viewport before pointer input: {area:?}"
    );
    Ok((target.x, target.y))
}

async fn activation(env: &Env, tab: &Tab) -> Result<Value> {
    focus_projected(tab, PLAIN).await?;
    tab.press("Space").await?;
    let space = values(tab, AFTER_SPACE, 1).await?;
    focused(tab, PLAIN).await?;
    let enabled_on = geometry(tab, PLAIN, true, 24., false, false).await?;

    let key_frame = capture(env, tab, "keyboard-selected").await?;
    check_eq!(
        key_frame.sample(center(enabled_on.track).0, enabled_on.track[1] - 4.)?,
        token(&space["palette"], "secondary")?,
        "keyboard focus paints the outer switch outline"
    );
    let (x, y) = contact(tab, &format!("{SELECTED}-track")).await?;
    tab.click(x, y).await?;
    let click = values(tab, AFTER_CLICK, 2).await?;
    let enabled_off = geometry(tab, SELECTED, false, 16., false, false).await?;
    tab.mouse_move(3., tab.canvas_box().await?[1] + 3.).await?;
    until(tab, &format!("s.focused === {SELECTED:?}")).await?;
    let mouse_frame = capture(env, tab, "pointer-away").await?;
    check_eq!(
        mouse_frame.sample(center(enabled_off.track).0, enabled_off.track[1] - 4.)?,
        token(&click["palette"], "surface")?,
        "the logical pointer focus does not paint a keyboard outline"
    );
    focus_projected(tab, SELECTED).await?;
    let assistive_frame = capture(env, tab, "assistive-focus").await?;
    check_eq!(
        assistive_frame.sample(center(enabled_off.track).0, enabled_off.track[1] - 4.)?,
        token(&click["palette"], "secondary")?,
        "explicit assistive focus paints the outline on the already-focused switch"
    );
    values(tab, AFTER_CLICK, 2).await?;
    for id in [DISABLED_OFF, DISABLED_ON] {
        let (x, y) = contact(tab, &format!("{id}-track")).await?;
        tab.click(x, y).await?;
        values(tab, AFTER_CLICK, 2).await?;
    }
    let nodes = switch_nodes(tab, AFTER_CLICK).await?;
    Ok(json!({
        "space": {"id":PLAIN, "state":space, "geometry":enabled_on},
        "click": {"id":SELECTED, "state":click, "geometry":enabled_off},
        "disabled_pointer": [DISABLED_OFF, DISABLED_ON], "nodes_after":nodes,
    }))
}

async fn press_geometry(env: &Env, tab: &Tab) -> Result<Value> {
    focus_projected(tab, BACK).await?;
    let (x, y) = contact(tab, &format!("{SELECTED}-track")).await?;
    tab.mouse_move(x, y).await?;
    interaction(tab, "hovered", Some(SELECTED)).await?;
    let hover = geometry(tab, SELECTED, false, 16., false, false).await?;
    let hover_image = capture(env, tab, "hovered").await?;
    let (cx, cy) = center(hover.handle);
    let hover_center = hover_image.sample(cx, cy)?;
    let hover_edge = hover_image.sample(cx + 11., cy)?;
    check!(
        hover_center != hover_edge,
        "hover leaves the pixel beyond the 16 dp handle in its track"
    );

    tab.mouse_down().await?;
    interaction(tab, "pressed", Some(SELECTED)).await?;
    let held = geometry(tab, SELECTED, false, 28., false, false).await?;
    values(tab, AFTER_CLICK, 2).await?;
    let held_image = capture(env, tab, "held").await?;
    let held_center = held_image.sample(cx, cy)?;
    let held_edge = held_image.sample(cx + 11., cy)?;
    check_eq!(
        held_center,
        held_edge,
        "held pixels reach inside the expanded 28 dp handle"
    );
    check!(
        hover_edge != held_edge,
        "the real handle footprint expands under contact"
    );

    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    let outside = json!({"x":canvas_x + 1.,"y":canvas_y + 1.});
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseMoved","x":outside["x"],"y":outside["y"],"button":"none","buttons":1}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseReleased","x":outside["x"],"y":outside["y"],"button":"left","buttons":0,"clickCount":1}),
    )
    .await?;
    interaction(tab, "pressed", None).await?;
    let outside_state = values(tab, AFTER_CLICK, 2).await?;
    let release = geometry(tab, SELECTED, false, 16., false, false).await?;

    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[{"x":x,"y":y,"id":1}]}),
    )
    .await?;
    interaction(tab, "pressed", Some(SELECTED)).await?;
    let touch_held = geometry(tab, SELECTED, false, 28., false, false).await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    interaction(tab, "pressed", None).await?;
    let canceled_state = values(tab, AFTER_CLICK, 2).await?;
    let canceled = geometry(tab, SELECTED, false, 16., false, false).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    Ok(json!({
        "hover": hover, "mouse_held": held, "mouse_release_outside": release, "touch_held": touch_held,
        "touch_cancel":canceled, "outside_state":outside_state, "canceled_state":canceled_state,
        "paint":{"hover_center":hover_center,"hover_edge":hover_edge,"held_center":held_center,"held_edge":held_edge},
        "captures":["material-switch-hovered.png","material-switch-held.png"],
    }))
}

async fn thumb_wave(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    use super::material_time_scroll::{advance, freeze};

    let tab = chrome.page(960, 1844, 2.).await?;
    route(&tab, url).await?;
    freeze(&tab).await?;
    let (cx, cy) = handle_center(&tab, PLAIN).await?;
    let canvas = tab.canvas_box().await?;
    let rest = capture(env, &tab, "ripple-rest").await?;
    let background = rest.sample(cx, cy - 18.)?;
    check_eq!(
        rest.sample(cx, cy + 18.)?,
        background,
        "both halo samples are clear at rest"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    touch_input(
        &tab,
        "touchStart",
        Some((canvas[0] + cx, canvas[1] + cy - 13.)),
    )
    .await?;
    interaction(&tab, "pressed", Some(PLAIN)).await?;
    // Draw the first pressed frame while the test clock is still at zero.
    tab.settle().await?;
    // A touch ripple starts 150 ms after that frame.
    advance(&tab, 180).await?;
    let early = capture(env, &tab, "ripple-early").await?;
    let near = early.sample(cx, cy - 18.)?;
    check!(
        near != background,
        "the wave reaches the contact side first"
    );
    check_eq!(
        early.sample(cx, cy + 18.)?,
        background,
        "the far edge has no early ripple"
    );
    advance(&tab, 450).await?;
    let held = capture(env, &tab, "ripple-full").await?;
    let full = held.sample(cx, cy - 18.)?;
    check!(
        full != background && full != near,
        "the held ripple reaches full opacity"
    );
    check_eq!(
        held.sample(cx, cy + 18.)?,
        full,
        "both ends of the 40 dp halo fill"
    );
    check_eq!(
        held.sample(cx, cy - 22.)?,
        background,
        "the ripple stays within its circle"
    );
    touch_input(&tab, "touchCancel", None).await?;
    advance(&tab, 900).await?;
    let canceled = capture(env, &tab, "ripple-canceled").await?;
    check_eq!(
        canceled.sample(cx, cy - 18.)?,
        background,
        "cancel clears the contact side"
    );
    check_eq!(
        canceled.sample(cx, cy + 18.)?,
        background,
        "cancel clears the far side"
    );
    values(&tab, INITIAL, 0).await?;
    Ok(json!({"contact":[cx,cy-13.],"near_at_30":near,"full_at_300":full,"rest":background}))
}

async fn compact(env: &Env, tab: &Tab, wide_label_height: f64) -> Result<Value> {
    for setting in [THEME, RTL, LARGE] {
        activate(tab, setting).await?;
    }
    until(
        tab,
        "s.dark && s.switch_demo.rtl && s.switch_demo.text_scale === 2",
    )
    .await?;
    resize(tab, 320, 640).await?;
    let before = geometry(tab, BOTH, false, 24., true, true).await?;
    check!(
        before.label[3] >= 96. && before.label[3] > 2. * wide_label_height,
        "200% CJK label occupies at least two 48 dp lines: {:?}",
        before.label
    );
    let (x, y) = contact(tab, &format!("{BOTH}-label")).await?;
    tab.click(x, y).await?;
    let after = values(tab, AFTER_LABEL, 3).await?;
    let selected = geometry(tab, BOTH, true, 24., true, true).await?;
    check_eq!(
        before.row,
        selected.row,
        "toggling does not move the hit cell"
    );
    check_eq!(
        before.label,
        selected.label,
        "toggling preserves the wrapped label"
    );
    check!(
        center(selected.handle).0 < center(before.handle).0,
        "RTL moves the selected handle to the physical left"
    );
    let nodes = switch_nodes(tab, AFTER_LABEL).await?;
    // Physical pointer input keeps the canvas focused. The switch owns
    // Runtime focus, and M274 checks its browser focus from the keyboard.
    focus(tab, BOTH, "surface").await?;

    let frame = capture(env, tab, "compact-dark-rtl-200").await?;
    let primary = token(&after["palette"], "primary")?;
    check_eq!(
        frame.sample(selected.track[0] + 42., center(selected.track).1)?,
        primary,
        "selected dark RTL track paints the primary token"
    );
    let icon = selected.icon.context("RTL both-state icon rectangle")?;
    let icon_pixels = frame
        .colors(icon)?
        .get(&primary)
        .copied()
        .unwrap_or_default();
    check!(
        icon_pixels > 16,
        "the checked icon still paints at compact RTL"
    );
    focus_projected(tab, BACK).await?;
    resize(tab, 320, 240).await?;
    let scroll = bounds(tab, SCROLL).await?;
    let before_swipe = bounds(tab, DISABLED_ON).await?;
    check!(
        !contains(scroll, before_swipe),
        "the final disabled switch starts outside the short viewport"
    );
    let [ox, oy, _, _] = tab.canvas_box().await?;
    let x = ox + scroll[0] + scroll[2] / 2.;
    let bottom = oy + scroll[1] + scroll[3] - 8.;
    let top = oy + scroll[1] + 8.;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    for _ in 0..8 {
        if contains(scroll, bounds(tab, DISABLED_ON).await?) {
            break;
        }
        touch_input(tab, "touchStart", Some((x, bottom))).await?;
        for i in 1..=6 {
            touch_input(
                tab,
                "touchMove",
                Some((x, bottom + (top - bottom) * f64::from(i) / 6.)),
            )
            .await?;
        }
        touch_input(tab, "touchEnd", None).await?;
        tab.settle().await?;
    }
    let after_swipe = bounds(tab, DISABLED_ON).await?;
    check!(
        contains(scroll, after_swipe),
        "real touch reveals the entire final switch in the 320 by 240 viewport"
    );
    values(tab, AFTER_LABEL, 3).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    // The returning launcher is inside the main gallery scroll view.
    resize(tab, 960, 1800).await?;
    activate(tab, BACK).await?;
    until(tab, "!s.switch_demo.visible").await?;
    focused(tab, SHOW).await?;
    values(tab, AFTER_LABEL, 3).await?;
    Ok(json!({
        "viewport":[320,640], "dark":true, "wide_label_height":wide_label_height, "state":after,
        "before":before, "selected":selected, "label_contact":[x,y], "nodes":nodes,
        "icon_primary_pixels":icon_pixels, "label_focus":{"runtime":BOTH,"browser":"surface"},
        "focus_restored":SHOW,
        "capture":"material-switch-compact-dark-rtl-200.png",
    }))
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"no-preference"}]}),
    )
    .await?;
    let mut report = json!({"browser":chrome.version});
    let result: Result<()> = async {
        step("M274", "switch sizes, icons and checked/disabled names in the real browser accessibility tree");
        route(&tab, url).await.context("M274 route")?;
        report["reduced_motion"] = tab.eval("matchMedia('(prefers-reduced-motion: reduce)').matches").await?;
        check_eq!(report["reduced_motion"], false, "the ordinary interaction runs with motion enabled");
        report["adapter"] = tab.eval("(async()=>{const a=await navigator.gpu?.requestAdapter();if(!a)return null;const {isFallbackAdapter,vendor,architecture}=a.info;return {isFallbackAdapter,vendor,architecture};})()").await?;
        check!(report["adapter"]["isFallbackAdapter"].is_boolean(), "WebGPU reports actual adapter metadata");
        report["accessibility"] = semantics(env, &tab).await.context("M274")?;
        let wide_label_height = report["accessibility"]["controls"][2]["label"][3]
            .as_f64()
            .context("wide both-icon label height")?;
        step("M275", "Space and actual pointer input each request one controlled switch update");
        report["activation"] = activation(env, &tab).await.context("M275")?;
        step("M276", "hover, held handle enlargement, outside release and touch cancellation");
        report["press_geometry"] = press_geometry(env, &tab).await.context("M276")?;
        report["ripple"] = thumb_wave(env, chrome, url).await.context("M276 thumb ripple")?;
        step("M277", "dark compact RTL at 200% wraps text and accepts a click within the full label");
        report["compact"] = compact(env, &tab, wide_label_height).await.context("M277")?;
        check!(tab.errors().is_empty(), "no page errors: {:?}", tab.errors());
        Ok(())
    }.await;
    report["errors"] = json!(tab.errors());
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["state_at_failure"] = state(&tab).await.unwrap_or(Value::Null);
        report["dom_at_failure"] = tab
            .eval_json("window.gallery.export_dom()")
            .await
            .unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact(&format!("{STEM}-failure.png")))
            .await;
    }
    env.write_json(&format!("browser-{STEM}.json"), &report)?;
    result
}

pub(super) async fn run_thumb_drag(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        DRAG_STEPS[0],
        "mouse and touch drag preview the switch thumb, commit once on release, and honor RTL",
    );
    let tab = chrome.page(960, 1844, 2.).await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"no-preference"}]}),
    )
    .await?;
    let mut report = json!({"browser":chrome.version,"steps":DRAG_STEPS});
    let result: Result<()> = async {
        route(&tab, url).await.context("M398 route")?;
        values(&tab, INITIAL, 0).await?;
        tab.eval(DRAG_TRACE).await?;

        // A drag that stays on the off side must not change the controlled value.
        let off = geometry(&tab, PLAIN, false, 16., false, false).await?;
        let track = off.track;
        let canvas = tab.canvas_box().await?;
        let threshold = track[0] + track[2] / 2.;
        let start = canvas_point(canvas, track, 16., track[3] / 2.);
        let same_side = canvas_point(canvas, track, 23., track[3] / 2.);
        mouse_input(&tab, "mouseMoved", start, false).await?;
        mouse_input(&tab, "mousePressed", start, true).await?;
        mouse_input(&tab, "mouseMoved", same_side, true).await?;
        values(&tab, INITIAL, 0).await?;
        let same_side_preview = handle_center(&tab, PLAIN).await?;
        check!(
            center(off.handle).0 < same_side_preview.0 && same_side_preview.0 < threshold,
            "an LTR thumb stays on the off side of the midpoint"
        );
        mouse_input(&tab, "mouseReleased", same_side, false).await?;
        values(&tab, INITIAL, 0).await?;
        switch_nodes(&tab, INITIAL).await?;

        // Moving only on the vertical axis must not flip a horizontal switch.
        let vertical_start = handle_center(&tab, PLAIN).await?;
        let vertical_press = (canvas[0] + vertical_start.0, canvas[1] + vertical_start.1);
        let vertical_move = (vertical_press.0, vertical_press.1 + 10.);
        mouse_input(&tab, "mouseMoved", vertical_press, false).await?;
        mouse_input(&tab, "mousePressed", vertical_press, true).await?;
        mouse_input(&tab, "mouseMoved", vertical_move, true).await?;
        values(&tab, INITIAL, 0).await?;
        switch_nodes(&tab, INITIAL).await?;
        mouse_input(&tab, "mouseReleased", vertical_move, false).await?;
        values(&tab, INITIAL, 0).await?;

        // Crossing the midpoint previews the new position. State and AX change
        // only once, after the real mouse release.
        let ltr_start = handle_center(&tab, PLAIN).await?;
        let ltr_target = canvas_point(canvas, track, 30., track[3] / 2.);
        mouse_input(&tab, "mouseMoved", (canvas[0] + ltr_start.0, canvas[1] + ltr_start.1), false).await?;
        mouse_input(&tab, "mousePressed", (canvas[0] + ltr_start.0, canvas[1] + ltr_start.1), true).await?;
        mouse_input(&tab, "mouseMoved", ltr_target, true).await?;
        let (ltr_preview, ltr_nodes) =
            drag_preview(&tab, PLAIN, ltr_start, INITIAL, 0, threshold, true).await?;
        mouse_input(&tab, "mouseReleased", ltr_target, false).await?;
        let on_state = [true, true, false, false, true];
        let on = values(&tab, on_state, 1).await?;
        let ltr_committed = geometry(&tab, PLAIN, true, 24., false, false).await?;
        check_eq!(ltr_committed.track, off.track, "drag keeps the LTR track in place");
        switch_nodes(&tab, on_state).await?;

        // Starting on the on side and staying there also leaves the value alone.
        let same_on_start = handle_center(&tab, PLAIN).await?;
        let same_on_target = canvas_point(canvas, track, 29., track[3] / 2.);
        mouse_input(&tab, "mouseMoved", (canvas[0] + same_on_start.0, canvas[1] + same_on_start.1), false).await?;
        mouse_input(&tab, "mousePressed", (canvas[0] + same_on_start.0, canvas[1] + same_on_start.1), true).await?;
        mouse_input(&tab, "mouseMoved", same_on_target, true).await?;
        values(&tab, on_state, 1).await?;
        mouse_input(&tab, "mouseReleased", same_on_target, false).await?;
        values(&tab, on_state, 1).await?;

        // Touch cancellation returns the thumb without committing. A second
        // touch crosses back and commits once on touchEnd.
        tab.cdp(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":true,"maxTouchPoints":1}),
        )
        .await?;
        let touch_on_start = handle_center(&tab, PLAIN).await?;
        let touch_from_on = (canvas[0] + touch_on_start.0, canvas[1] + touch_on_start.1);
        let touch_off_target = canvas_point(canvas, track, 20., track[3] / 2.);
        touch_input(&tab, "touchStart", Some(touch_from_on)).await?;
        touch_input(&tab, "touchMove", Some(touch_off_target)).await?;
        let (cancel_preview, _) = drag_preview(
            &tab,
            PLAIN,
            touch_on_start,
            on_state,
            1,
            threshold,
            false,
        )
        .await?;
        touch_input(&tab, "touchCancel", None).await?;
        values(&tab, on_state, 1).await?;
        let cancel_return = geometry(&tab, PLAIN, true, 24., false, false).await?;

        let touch_on_start = handle_center(&tab, PLAIN).await?;
        let touch_on_point = (canvas[0] + touch_on_start.0, canvas[1] + touch_on_start.1);
        touch_input(&tab, "touchStart", Some(touch_on_point)).await?;
        touch_input(&tab, "touchMove", Some(touch_off_target)).await?;
        let (touch_preview, _) = drag_preview(
            &tab,
            PLAIN,
            touch_on_start,
            on_state,
            1,
            threshold,
            false,
        )
        .await?;
        touch_input(&tab, "touchEnd", None).await?;
        let off_state = INITIAL;
        let off_after_touch = values(&tab, off_state, 2).await?;
        let touch_committed = geometry(&tab, PLAIN, false, 16., false, false).await?;
        switch_nodes(&tab, off_state).await?;
        tab.cdp(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":false}),
        )
        .await?;

        // Disabled switches never start a value change, even if the pointer
        // travels across their full track.
        let disabled = geometry(&tab, DISABLED_ON, true, 24., true, false).await?;
        let disabled_start = handle_center(&tab, DISABLED_ON).await?;
        let disabled_track = disabled.track;
        let disabled_track_threshold = disabled_track[0] + disabled_track[2] / 2.;
        let disabled_canvas = tab.canvas_box().await?;
        let disabled_from = (
            disabled_canvas[0] + disabled_start.0,
            disabled_canvas[1] + disabled_start.1,
        );
        let disabled_to = canvas_point(
            disabled_canvas,
            disabled_track,
            18.,
            disabled_track[3] / 2.,
        );
        mouse_input(&tab, "mouseMoved", disabled_from, false).await?;
        mouse_input(&tab, "mousePressed", disabled_from, true).await?;
        mouse_input(&tab, "mouseMoved", disabled_to, true).await?;
        values(&tab, off_state, 2).await?;
        switch_nodes(&tab, off_state).await?;
        mouse_input(&tab, "mouseReleased", disabled_to, false).await?;
        values(&tab, off_state, 2).await?;

        let mouse_trace = assert_trusted_sequence(
            &tab,
            "mouse",
            &["pointerdown", "pointermove", "pointerup"],
        )
        .await?;
        let touch_trace = assert_trusted_sequence(
            &tab,
            "touch",
            &[
                "pointerdown",
                "pointermove",
                "pointercancel",
                "pointerdown",
                "pointermove",
                "pointerup",
            ],
        )
        .await?;

        // A final touch proves the physical direction reverses in dark RTL at
        // 200% text. The focused switch remains the runtime target on the canvas.
        for setting in [THEME, RTL, LARGE] {
            activate(&tab, setting).await?;
        }
        until(&tab, "s.dark && s.switch_demo.rtl && s.switch_demo.text_scale === 2").await?;
        resize(&tab, 320, 640).await?;
        let rtl_off = geometry(&tab, BOTH, false, 24., true, true).await?;
        check!(
            center(rtl_off.handle).0 > center(rtl_off.track).0,
            "RTL keeps the unchecked thumb on the physical right"
        );
        focus_projected(&tab, BOTH).await?;
        let rtl_canvas = tab.canvas_box().await?;
        let rtl_threshold = rtl_off.track[0] + rtl_off.track[2] / 2.;
        let rtl_start = handle_center(&tab, BOTH).await?;
        let rtl_from = (rtl_canvas[0] + rtl_start.0, rtl_canvas[1] + rtl_start.1);
        let rtl_to = canvas_point(rtl_canvas, rtl_off.track, 23., rtl_off.track[3] / 2.);
        tab.cdp(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":true,"maxTouchPoints":1}),
        )
        .await?;
        touch_input(&tab, "touchStart", Some(rtl_from)).await?;
        touch_input(&tab, "touchMove", Some(rtl_to)).await?;
        let rtl_expected = [false, true, false, false, true];
        let (rtl_preview, rtl_nodes) = drag_preview(
            &tab,
            BOTH,
            rtl_start,
            rtl_expected,
            2,
            rtl_threshold,
            false,
        )
        .await?;
        touch_input(&tab, "touchEnd", None).await?;
        let rtl_on_state = [false, true, true, false, true];
        let rtl_state = values(&tab, rtl_on_state, 3).await?;
        let rtl_selected = geometry(&tab, BOTH, true, 24., true, true).await?;
        check!(
            center(rtl_selected.handle).0 < center(rtl_off.handle).0,
            "RTL moves the checked thumb to the physical left"
        );
        switch_nodes(&tab, rtl_on_state).await?;
        until(&tab, &format!("s.focused === {BOTH:?}")).await?;
        let focus_host = tab.eval("document.activeElement?.id ?? null").await?;
        let frame = capture(env, &tab, "thumb-drag-compact-dark-rtl-200").await?;
        check_eq!(frame.sample(center(rtl_selected.track).0, rtl_selected.track[1]-4.)?,
                  token(&rtl_state["palette"], "surface")?,
                  "after the committed touch drag the logical focus keeps the ordinary surface outside its track");
        let label_colors = frame.colors(rtl_selected.label)?;
        let background = label_colors
            .iter()
            .max_by_key(|(_, count)| *count)
            .map(|(color, _)| *color)
            .context("compact RTL label pixels")?;
        let luminance = |[r, g, b]: Rgb| {
            let channel = |value: u8| {
                let value = f64::from(value) / 255.;
                if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
        };
        let bg_luminance = luminance(background);
        let readable_pixels: usize = label_colors
            .iter()
            .filter(|(color, _)| {
                let foreground = luminance(**color);
                let (light, dark) = if foreground >= bg_luminance {
                    (foreground, bg_luminance)
                } else {
                    (bg_luminance, foreground)
                };
                (light + 0.05) / (dark + 0.05) >= 4.5
            })
            .map(|(_, count)| *count)
            .sum();
        check!(
            readable_pixels >= 32,
            "the compact RTL label keeps readable dark-theme ink in the original PNG: {readable_pixels} pixels"
        );
        check!(
            contains([0., 0., 320., 640.], rtl_selected.label),
            "the full large RTL switch label remains inside the compact viewport"
        );
        let rtl_touch_trace = assert_trusted_sequence(
            &tab,
            "touch",
            &[
                "pointerdown",
                "pointermove",
                "pointercancel",
                "pointerdown",
                "pointermove",
                "pointerup",
                "pointerdown",
                "pointermove",
                "pointerup",
            ],
        )
        .await?;
        check!(tab.errors().is_empty(), "no page errors: {:?}", tab.errors());
        report["ltr"] = json!({
            "initial":INITIAL,"same_side":same_side_preview,"vertical_motion":"unchanged",
            "preview":ltr_preview,"preview_nodes":ltr_nodes,"committed":on_state,"changes":1,
            "same_on_side":"unchanged","touch_cancel_preview":cancel_preview,
            "touch_cancel_return":cancel_return,"touch_preview":touch_preview,
            "touch_committed":off_state,"changes_after_touch":2,
            "disabled":"unchanged","mouse_trace":mouse_trace,"touch_trace":touch_trace,
            "states":{"mouse":on,"touch":off_after_touch},
            "geometries":{"ltr_off":off,"ltr_on":ltr_committed,"touch_off":touch_committed},
            "disabled_geometry":disabled,"disabled_midpoint":disabled_track_threshold,
        });
        report["rtl"] = json!({
            "viewport":[320,640],"canvas":rtl_canvas,"dark":true,"text_scale":2,"before":rtl_off,
            "preview":rtl_preview,"preview_nodes":rtl_nodes,"committed":rtl_on_state,
            "changes":3,"selected":rtl_selected,"focus":"switch-demo-both-icons",
            "active_element":focus_host,"readable_label_pixels":readable_pixels,
            "capture":"material-switch-thumb-drag-compact-dark-rtl-200.png",
            "touch_trace":rtl_touch_trace,"state":rtl_state,
        });
        Ok(())
    }
    .await;
    let _ = tab
        .cdp(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":false}),
        )
        .await;
    report["errors"] = json!(tab.errors());
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["state_at_failure"] = state(&tab).await.unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact("material-switch-thumb-drag-failure.png"))
            .await;
    }
    env.write_json("browser-material-switch-thumb-drag.json", &report)?;
    result
}

async fn forced_colors(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        CONTRAST_STEPS[0],
        "switches use resolved forced-color pairs and keep checked states and focus",
    );
    route(tab, url).await?;
    let normal = material_web_contrast::contrast(tab, "normal").await?;
    values(tab, INITIAL, 0).await?;
    let normal_on = geometry(tab, SELECTED, true, 24., true, false).await?;
    let (normal_x, normal_y) = (normal_on.track[0] + 10., center(normal_on.track).1);
    let normal_frame = capture(env, tab, "contrast-normal").await?;
    let normal_track = normal_frame.sample(normal_x, normal_y)?;
    check_eq!(
        normal_track,
        token(&normal["theme"], "primary")?,
        "normal selected track uses Primary"
    );

    focus_projected(tab, PLAIN).await?;
    material_web_contrast::media(tab, true, false).await?;
    let forced = material_web_contrast::contrast(tab, "forced").await?;
    let css = material_web_contrast::palette_with_disabled(tab, &forced).await?;
    let system = &forced["system_colors"];
    let canvas = &system["canvas"];
    let selected = &system["selected_item"];
    let active = if selected.is_object() {
        selected
    } else {
        canvas
    };
    let canvas_bg = token(canvas, "background")?;
    let canvas_fg = token(canvas, "foreground")?;
    let selected_bg = token(active, "background")?;
    let selected_fg = token(active, "foreground")?;
    let disabled_ink = if system["disabled_text"].is_array() {
        let [r, g, b, alpha]: [u8; 4] =
            serde_json::from_value(system["disabled_text"].clone()).context("resolved GrayText")?;
        check_eq!(alpha, 255, "GrayText is opaque");
        [r, g, b]
    } else {
        canvas_fg
    };
    check!(
        canvas_bg != canvas_fg && selected_bg != selected_fg,
        "both system pairs keep contrasting faces and marks"
    );
    focused(tab, PLAIN).await?;
    values(tab, INITIAL, 0).await?;
    let nodes = switch_nodes(tab, INITIAL).await?;
    let plain = geometry(tab, PLAIN, false, 16., false, false).await?;
    let on = geometry(tab, SELECTED, true, 24., true, false).await?;
    let off = geometry(tab, BOTH, false, 24., true, false).await?;
    let disabled_off = geometry(tab, DISABLED_OFF, false, 24., true, false).await?;
    let disabled_on = geometry(tab, DISABLED_ON, true, 24., true, false).await?;
    check_eq!(on.row, normal_on.row, "contrast preserves the switch row");
    check_eq!(on.track, normal_on.track, "contrast preserves the track");
    check_eq!(
        on.handle,
        normal_on.handle,
        "contrast preserves handle geometry"
    );
    let focus_ring = bounds(tab, &format!("{PLAIN}-focus-ring")).await?;
    let forced_canvas = tab.canvas_box().await?;
    let frame = capture(env, tab, "forced").await?;
    let focus_ink = frame.sample(center(focus_ring).0, focus_ring[1] + 1.5)?;
    check_eq!(focus_ink, canvas_fg, "focus uses its own CanvasText ring");
    let mut paint = Vec::new();
    for (id, layout, checked, disabled) in [
        (PLAIN, &plain, false, false),
        (SELECTED, &on, true, false),
        (BOTH, &off, false, false),
        (DISABLED_OFF, &disabled_off, false, true),
        (DISABLED_ON, &disabled_on, true, true),
    ] {
        let (face, handle) = if disabled {
            (canvas_bg, disabled_ink)
        } else if checked && selected.is_object() {
            (selected_bg, selected_fg)
        } else {
            (canvas_bg, canvas_fg)
        };
        let offset = if checked { 10. } else { 42. };
        let track_paint = frame.sample(layout.track[0] + offset, center(layout.track).1)?;
        check_eq!(
            track_paint,
            face,
            format!("{id} track uses its paired background")
        );
        let handle_pixels = frame
            .colors(layout.handle)?
            .get(&handle)
            .copied()
            .unwrap_or_default();
        check!(handle_pixels > 100, "{id} paints the paired handle");
        let icon_pixels = if let Some(icon) = layout.icon {
            let pixels = frame.colors(icon)?.get(&face).copied().unwrap_or_default();
            check!(
                pixels > 12,
                "{id} paints the matching icon against its handle"
            );
            Some(pixels)
        } else {
            None
        };
        if disabled {
            let outline = frame.sample(center(layout.track).0, layout.track[1] + 0.75)?;
            check_eq!(
                outline,
                disabled_ink,
                format!("{id} uses disabled outline ink")
            );
        }
        let label_pixels = if disabled {
            let pixels = frame
                .colors(layout.label)?
                .get(&disabled_ink)
                .copied()
                .unwrap_or_default();
            check!(pixels > 12, "{id} paints the disabled label ink");
            Some(pixels)
        } else {
            None
        };
        paint.push(json!({"id":id,"layout":layout,"track":track_paint,"handle":handle,
            "handle_pixels":handle_pixels,"icon_pixels":icon_pixels,"disabled_label_pixels":label_pixels}));
    }

    tab.press("Enter").await?;
    let changed = values(tab, AFTER_SPACE, 1).await?;
    focused(tab, PLAIN).await?;
    let selected_nodes = switch_nodes(tab, AFTER_SPACE).await?;
    material_web_contrast::media(tab, false, false).await?;
    let restored = material_web_contrast::contrast(tab, "normal").await?;
    values(tab, AFTER_SPACE, 1).await?;
    focused(tab, PLAIN).await?;
    let after = geometry(tab, PLAIN, true, 24., false, false).await?;
    let restored_frame = capture(env, tab, "contrast-restored").await?;
    check_eq!(
        restored_frame.sample(after.track[0] + 10., center(after.track).1)?,
        token(&restored["theme"], "primary")?,
        "returning to normal restores the authored selected paint"
    );
    Ok(json!({
        "normal":{"preference":normal,"layout":normal_on,"track":normal_track,
            "capture":"material-switch-contrast-normal.png"},
        "forced":{"preference":forced,"css_witness":css,"nodes":nodes,"paint":paint,
            "focus_ring":focus_ring,"focus_ink":focus_ink,"canvas":forced_canvas,
            "selected_pair_present":selected.is_object(),"capture":"material-switch-forced.png"},
        "activation":{"state":changed,"nodes":selected_nodes,"focused":PLAIN},
        "restored":{"preference":restored,"layout":after,"focused":PLAIN,
            "capture":"material-switch-contrast-restored.png"}
    }))
}

pub(super) async fn run_forced_colors(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 800, 2.).await?;
    material_web_contrast::media(&tab, false, false).await?;
    let result = forced_colors(env, &tab, url).await;
    let errors = tab.errors();
    let passed = result.is_ok() && errors.is_empty();
    let report = match result {
        Ok(proof) => {
            json!({"browser":chrome.version,"forced_colors":proof,"errors":errors,"passed":passed})
        }
        Err(error) => {
            let _ = tab
                .screenshot(&env.artifact("material-switch-forced-failure.png"))
                .await;
            json!({"browser":chrome.version,"failure":format!("{error:#}"),"errors":errors,"passed":passed})
        }
    };
    env.write_json("browser-material-switch-forced.json", &report)?;
    anyhow::ensure!(
        passed,
        "Switch forced-colors Browser proof failed: {report}"
    );
    Ok(())
}
