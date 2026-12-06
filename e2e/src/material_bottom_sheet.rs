//! Bottom sheet interactions through Chromium's trusted input and WebGPU paint.

use super::material_web_contrast_png::CanvasPng;
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

const PANEL: &str = "bottom-sheet-demo-panel";
const ANCHORS_MODE: &str = "bottom-sheet-demo-anchors-mode";
pub(super) const NESTED_STEPS: [&str; 2] = ["M456", "M457"];
pub(super) const EMPHASIZED_STEPS: [&str; 2] = ["M447", "M448"];
pub(super) const DESKTOP_STEPS: [&str; 2] = ["M462", "M463"];
const HANDLE: &str = "bottom-sheet-demo-panel-handle";
const CLOSE: &str = "bottom-sheet-demo-panel-close";
const TITLE: &str = "bottom-sheet-demo-panel-title";
const HEADER: &str = "bottom-sheet-demo-panel-header";
const CONTENT: &str = "bottom-sheet-demo-panel-content";
const LAYER: &str = "bottom-sheet-demo-panel-layer";
const OPEN: &str = "bottom-sheet-demo-open";
const MAIN: &str = "bottom-sheet-demo-main-action";
const ACTION: &str = "bottom-sheet-demo-action";
const DISABLED: &str = "bottom-sheet-demo-disabled";
const LAST: &str = "bottom-sheet-demo-last";
const DESCRIPTION: &str = "bottom-sheet-demo-description";

async fn sheet(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["bottom_sheet"].clone())
}

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.bottom_sheet)")).await?;
    tab.settle().await
}

async fn anchor(tab: &Tab, anchor: &str) -> Result<Value> {
    let height = match anchor {
        "closed" => "0",
        "peek" => "d.peek_height",
        "partial" => "d.partial_height",
        "expanded" => "d.expanded_height",
        other => bail!("invalid bottom sheet anchor {other}"),
    };
    ready(
        tab,
        &format!(
            "(d.anchors_mode ? d.anchor : d.state) === {} && !d.dragging && !d.settling && Math.abs(d.visible_height - {height}) <= 0.75",
            js(anchor)
        ),
    )
    .await?;
    sheet(tab).await
}

async fn select(tab: &Tab, id: &str, condition: &str) -> Result<()> {
    click(tab, id).await?;
    ready(tab, condition).await
}

async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}

fn projected(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

async fn model_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await
}

async fn focused(tab: &Tab, id: &str) -> Result<()> {
    model_focus(tab, id).await?;
    tab.wait_for(&format!("document.activeElement === {}", projected(id)))
        .await
}

async fn focus(tab: &Tab, id: &str) -> Result<()> {
    let element = projected(id);
    tab.wait_for(&format!("{element} !== null")).await?;
    tab.eval(&format!("{element}.focus()")).await?;
    focused(tab, id).await
}

async fn resize(tab: &Tab, width: u32, height: u32) -> Result<()> {
    tab.viewport(width, height + 44).await?;
    tab.wait_for(&format!(
        "(() => {{
            const v = JSON.parse(window.gallery.export_dom()).layout?.viewport;
            return v?.width === {width} && v?.height === {height}
        }})()"
    ))
    .await?;
    tab.settle().await
}

async fn bounds(tab: &Tab, id: &str) -> Result<[f64; 4]> {
    point(tab, id)
        .await?
        .b
        .as_slice()
        .try_into()
        .context("four control bounds")
}

async fn panel_bounds(tab: &Tab) -> Result<[f64; 4]> {
    let [x, y, width, height] = bounds(tab, PANEL).await?;
    let [_, _, viewport_width, viewport_height] = tab.canvas_box().await?;
    let model = sheet(tab).await?;
    let displayed = model["visible_height"]
        .as_f64()
        .context("bottom sheet height")?;
    let edge_inset = model["edge_inset"]
        .as_f64()
        .context("bottom sheet edge inset")?;
    check!(
        x >= -0.75 && y >= -0.75 && x + width <= viewport_width + 0.75
            && (y + height - viewport_height + edge_inset).abs() <= 0.75
            && (height - displayed).abs() <= 0.75,
        "panel fits the viewport and follows its bottom inset {edge_inset}: [{x},{y},{width},{height}], visible {displayed}"
    );
    Ok([x, y, width, height])
}

async fn detached_corners(tab: &Tab) -> Result<Value> {
    let export = dom(tab).await?;
    let corners = find_node(&export, PANEL)?["style"]["corners"].clone();
    for side in ["top_left", "top_right", "bottom_left", "bottom_right"] {
        check!(
            corners[side].as_f64().is_some_and(|radius| radius > 0.),
            "detached desktop sheet rounds {side}"
        );
    }
    Ok(corners)
}

fn total(value: &Value, field: &str) -> Result<u64> {
    value[field].as_u64().with_context(|| format!("no {field}"))
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<()> {
    tab.settle().await?;
    tab.screenshot(&env.artifact(&format!("material-bottom-sheet-{name}.png")))
        .await
}

async fn handle_focus_ink(env: &Env, tab: &Tab, name: &str, visible: bool) -> Result<()> {
    let [x, y, width, height] = bounds(tab, HEADER).await?;
    let cx = x + width / 2.;
    let cy = y + height / 2.;
    let contrast = &state(tab).await?["display_contrast"];
    let expected = if contrast["mode"] == "forced" {
        &contrast["system_colors"]["canvas"]["foreground"]
    } else {
        &contrast["theme"]["focus"]
    };
    let [r, g, b, _]: [u8; 4] = serde_json::from_value(expected.clone())?;
    let color = [r, g, b];
    let png =
        CanvasPng::capture_file(env, tab, &format!("material-bottom-sheet-{name}.png"), 2.).await?;
    for offset in [0.5, 1.5, 2.5] {
        for (xx, yy) in [
            (cx, cy - 18. + offset),
            (cx, cy + 18. - offset),
            (cx - 25. + offset, cy),
            (cx + 25. - offset, cy),
        ] {
            check_eq!(
                png.sample(xx, yy)? == color,
                visible,
                "handle focus at ({xx},{yy}) in {name}"
            );
        }
    }
    for yy in [cy - 19., cy - 14., cy + 14., cy + 19.] {
        check!(
            png.sample(cx, yy)? != color,
            "centered handle ring has a clear edge in {name}"
        );
    }
    Ok(())
}

async fn standard(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M50",
        "standard bottom sheet peeks and expands while the page stays live",
    );
    let initial = anchor(tab, "closed").await?;
    check_eq!(
        initial["presentation"],
        json!("standard"),
        "default presentation"
    );
    let main = point(tab, MAIN).await?;
    let outside = [2., 2., 10., 10.];
    let bare = painted_region(env, tab, "standard-before", outside).await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "peek").await?;
    focused(tab, OPEN).await?;
    let peek = panel_bounds(tab).await?;
    tab.wait_for(&format!(
        "{} !== null && {}?.getAttribute('aria-expanded') === 'false' && !document.querySelector('#surface-accessibility [aria-modal=true]')",
        projected(MAIN), projected(HANDLE)
    ))
    .await?;
    let export = dom(tab).await?;
    let layer = find_node(&export, LAYER)?;
    check_eq!(
        layer["style"]["background"][3],
        json!(0),
        "standard layer alpha"
    );
    tab.click(main.x, main.y).await?;
    ready(
        tab,
        &format!(
            "d.state === 'peek' && d.main_actions === {}",
            total(&initial, "main_actions")? + 1
        ),
    )
    .await?;
    let visible = painted_region(env, tab, "standard-peek", outside).await?;
    check!(
        visible == bare,
        "standard sheet leaves the background undimmed"
    );

    focus(tab, HANDLE).await?;
    handle_focus_ink(env, tab, "assistive-handle", true).await?;
    tab.press("Enter").await?;
    anchor(tab, "expanded").await?;
    let expanded = panel_bounds(tab).await?;
    check!(
        expanded[1] < peek[1] && expanded[3] > peek[3],
        "expanded sheet rises above its peek position"
    );
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-expanded') === 'true'",
        projected(HANDLE)
    ))
    .await?;
    focused(tab, HANDLE).await?;
    handle_focus_ink(env, tab, "keyboard-handle", true).await?;
    let header = point(tab, HEADER).await?;
    let [_, _, width, height] = bounds(tab, HANDLE).await?;
    check!(
        height == 48. && (header.b[2] - width - 48.).abs() <= 0.75,
        "the resize control and Close partition the 48 dp header"
    );
    tab.click(
        header.canvas[0] + header.b[0] + 24.,
        header.canvas[1] + header.b[1] + 24.,
    )
    .await?;
    anchor(tab, "peek").await?;
    tab.mouse_move(header.canvas[0] + 2., header.canvas[1] + 2.)
        .await?;
    model_focus(tab, HANDLE).await?;
    handle_focus_ink(env, tab, "pointer-handle", false).await?;
    check_eq!(
        panel_bounds(tab).await?,
        peek,
        "handle click returns to peek"
    );
    focus(tab, CLOSE).await?;
    tab.press("Enter").await?;
    let closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    check_eq!(
        total(&closed, "dismissals")?,
        total(&initial, "dismissals")? + 1,
        "close dismisses once"
    );
    resize(tab, 700, 640).await?;
    click(tab, OPEN).await?;
    anchor(tab, "peek").await?;
    let fitted = panel_bounds(tab).await?;
    check_eq!(fitted[0], 56., "700 dp attached sheet left margin");
    check_eq!(
        700. - fitted[0] - fitted[2],
        56.,
        "700 dp attached sheet right margin"
    );
    click(tab, HANDLE).await?;
    anchor(tab, "expanded").await?;
    check_eq!(panel_bounds(tab).await?[1], 56., "wide expanded top margin");
    click(tab, CLOSE).await?;
    anchor(tab, "closed").await?;
    resize(tab, 960, 760).await?;
    Ok(json!({"peek":peek,"expanded":expanded,"closed":closed,"fitted_700":fitted}))
}

async fn painted_region(env: &Env, tab: &Tab, name: &str, rect: [f64; 4]) -> Result<Vec<u8>> {
    capture(env, tab, name).await?;
    let input = File::open(env.artifact(&format!("material-bottom-sheet-{name}.png")))?;
    let mut decoder = png::Decoder::new(BufReader::new(input));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().context("PNG buffer size")?];
    let frame = reader.next_frame(&mut pixels)?;
    let channels = match frame.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => bail!("unexpected Chrome PNG color type {other:?}"),
    };
    let window_width = tab
        .eval("innerWidth")
        .await?
        .as_f64()
        .context("window width")?;
    let scale = f64::from(frame.width) / window_width;
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    let [x, y, width, height] = rect;
    let left = ((canvas_x + x + 2.) * scale).ceil() as usize;
    let top = ((canvas_y + y + 2.) * scale).ceil() as usize;
    let right = ((canvas_x + x + width - 2.) * scale).floor() as usize;
    let bottom = ((canvas_y + y + height - 2.) * scale).floor() as usize;
    check!(
        left < right
            && top < bottom
            && right <= frame.width as usize
            && bottom <= frame.height as usize,
        "crop is inside the WebGPU screenshot"
    );
    let mut region = Vec::new();
    for row in top..bottom {
        let offset = row * frame.line_size;
        for pixel in
            pixels[offset + left * channels..offset + right * channels].chunks_exact(channels)
        {
            region.extend_from_slice(&pixel[..3]);
        }
    }
    Ok(region)
}

fn changed_rgb_pixels(before: &[u8], after: &[u8]) -> Result<usize> {
    check_eq!(
        before.len(),
        after.len(),
        "painted regions have the same size"
    );
    check_eq!(before.len() % 3, 0, "painted regions contain RGB pixels");
    Ok(before
        .chunks_exact(3)
        .zip(after.chunks_exact(3))
        .filter(|(a, b)| a != b)
        .count())
}

async fn pin_motion_clock(tab: &Tab) -> Result<()> {
    tab.eval(
        "(() => {
            const start = Math.ceil(performance.now());
            window.bottomSheetMotionElapsed = 0;
            Object.defineProperty(performance, 'now', {
                configurable:true, value:() => start + window.bottomSheetMotionElapsed,
            });
        })()",
    )
    .await?;
    Ok(())
}

async fn advance_motion_clock(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.bottomSheetMotionElapsed = {ms}"))
        .await?;
    tab.settle().await
}

async fn set_motion_preference(tab: &Tab, reduced: bool) -> Result<()> {
    let value = if reduced { "reduce" } else { "no-preference" };
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":value}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "matchMedia('(prefers-reduced-motion: {value})').matches"
    ))
    .await?;
    ready(tab, &format!("d.reduced_motion === {reduced}")).await
}

async fn emphasized_standard_expansion(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        EMPHASIZED_STEPS[0],
        "standard sheet expansion follows the Emphasized path in painted frames",
    );
    resize(tab, 960, 760).await?;
    set_motion_preference(tab, false).await?;
    check_eq!(
        sheet(tab).await?["presentation"],
        json!("standard"),
        "the first motion case uses the standard sheet"
    );
    ready(tab, "d.text_scale === 1 && !d.skip_peek").await?;
    click(tab, OPEN).await?;
    let peek = anchor(tab, "peek").await?;
    let start_bounds = panel_bounds(tab).await?;
    let from = peek["peek_height"].as_f64().context("peek height")?;
    let to = peek["expanded_height"]
        .as_f64()
        .context("expanded height")?;
    let span = to - from;
    check!(span > 48., "standard sheet has a useful expansion range");
    let strip = [
        start_bounds[0] + 8.,
        start_bounds[1] + start_bounds[3] - to + 30.,
        start_bounds[2] - 16.,
        12.,
    ];
    check!(
        strip[1] >= 0. && strip[1] + strip[3] < start_bounds[1],
        "paint probe begins above the peek sheet and inside the expanded sheet"
    );
    let before = painted_region(env, tab, "standard-emphasized-before", strip).await?;

    pin_motion_clock(tab).await?;
    focus(tab, HANDLE).await?;
    tab.press("Enter").await?;
    // The application commits the target before the drawn height starts moving.
    ready(tab, "d.settling && d.state === 'expanded'").await?;
    check!(
        (panel_bounds(tab).await?[3] - from).abs() <= 0.75,
        "the frozen first frame still draws the peek height"
    );
    let mut frames = Vec::new();
    let mut moving_pixels = 0;
    // Sample the pinned MDC emphasized path at each time.
    for (ms, fraction) in [
        (40, 0.093480),
        (100, 0.772831),
        (200, 0.950612),
        (300, 0.991400),
    ] {
        advance_motion_clock(tab, ms).await?;
        let model = sheet(tab).await?;
        let height = model["visible_height"]
            .as_f64()
            .context("animated panel height")?;
        let expected = from + span * fraction;
        check!(
            (height - expected).abs() <= 0.75,
            "standard Emphasized height at {ms} ms is {height}, expected {expected}"
        );
        let bounds = panel_bounds(tab).await?;
        check!(
            (bounds[3] - height).abs() <= 0.75,
            "painted panel geometry follows its animated height"
        );
        frames.push(json!({"ms":ms,"height":height,"expected_fraction":fraction,"bounds":bounds}));
        if ms == 300 {
            let painted =
                painted_region(env, tab, "standard-emphasized-painted-300", strip).await?;
            moving_pixels = changed_rgb_pixels(&before, &painted)?;
            check!(
                moving_pixels > 12,
                "WebGPU pixels change as the sheet reaches the fixed probe"
            );
        }
    }
    advance_motion_clock(tab, 400).await?;
    let expanded = anchor(tab, "expanded").await?;
    let endpoint = panel_bounds(tab).await?;
    capture(env, tab, "standard-emphasized-expanded").await?;
    tab.eval("delete performance.now; delete window.bottomSheetMotionElapsed")
        .await?;
    Ok(
        json!({"peek":start_bounds,"expanded":endpoint,"frames":frames,
        "paint_probe":strip,"changed_pixels_at_300_ms":moving_pixels,
        "reduced_motion":expanded["reduced_motion"],"capture":"material-bottom-sheet-standard-emphasized-expanded.png"}),
    )
}

async fn setup_compact_modal_emphasis(tab: &Tab) -> Result<()> {
    start_gallery(tab).await?;
    select(tab, ANCHORS_MODE, "d.anchors_mode").await?;
    select(tab, "bottom-sheet-demo-rtl", "d.rtl").await?;
    select(tab, "bottom-sheet-demo-modal", "d.presentation === 'modal'").await?;
    select(tab, "bottom-sheet-demo-scale", "d.text_scale === 2").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    select(tab, "bottom-sheet-demo-skip-peek", "d.skip_peek").await?;
    resize(tab, 320, 580).await?;
    set_motion_preference(tab, false).await?;
    let profile = sheet(tab).await?;
    check!(
        profile["anchors_mode"] == true
            && profile["rtl"] == true
            && profile["text_scale"].as_f64() == Some(2.)
            && profile["presentation"] == "modal"
            && profile["skip_peek"] == true,
        "compact dark RTL modal profile is active: {profile}"
    );
    Ok(())
}

async fn emphasized_compact_modal_exit(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        EMPHASIZED_STEPS[1],
        "compact dark RTL modal exit follows Emphasized motion and Reduce Motion snaps",
    );
    setup_compact_modal_emphasis(tab).await?;
    click(tab, OPEN).await?;
    let expanded = anchor(tab, "expanded").await?;
    let expanded_bounds = panel_bounds(tab).await?;
    let from = expanded["visible_height"]
        .as_f64()
        .context("expanded modal height")?;
    let outside_strip = [
        expanded_bounds[0] + 8.,
        expanded_bounds[1] + 8.,
        expanded_bounds[2] - 16.,
        18.,
    ];
    let full_paint =
        painted_region(env, tab, "modal-emphasized-exit-before", outside_strip).await?;
    let dismissals = total(&expanded, "dismissals")?;
    pin_motion_clock(tab).await?;
    focus(tab, CLOSE).await?;
    tab.press("Enter").await?;
    ready(tab, "d.settling && d.anchor === 'closed'").await?;
    check!(
        (panel_bounds(tab).await?[3] - from).abs() <= 0.75,
        "the frozen first frame still draws the expanded modal height"
    );
    let mut frames = Vec::new();
    for (ms, fraction) in [(70, 0.635701), (175, 0.950612), (280, 0.994801)] {
        advance_motion_clock(tab, ms).await?;
        let model = sheet(tab).await?;
        let height = model["visible_height"]
            .as_f64()
            .context("modal exit height")?;
        let expected = from * (1. - fraction);
        check!(
            (height - expected).abs() <= 0.75,
            "modal Emphasized exit at {ms} ms is {height}, expected {expected}"
        );
        let bounds = panel_bounds(tab).await?;
        check!(
            (bounds[3] - height).abs() <= 0.75,
            "modal painted geometry follows its exit height"
        );
        frames.push(json!({"ms":ms,"height":height,"expected_fraction":fraction,"bounds":bounds}));
    }
    let moving_paint = painted_region(env, tab, "modal-emphasized-exit-mid", outside_strip).await?;
    let exit_changed_pixels = changed_rgb_pixels(&full_paint, &moving_paint)?;
    check!(
        exit_changed_pixels > 100,
        "modal exit changes the actual WebGPU pixels"
    );
    advance_motion_clock(tab, 350).await?;
    let closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    check_eq!(
        total(&closed, "dismissals")?,
        dismissals + 1,
        "normal modal exit dismisses once"
    );
    capture(env, tab, "modal-emphasized-exit-closed").await?;

    set_motion_preference(tab, true).await?;
    let before_reduced_open = tab
        .eval("window.bottomSheetMotionElapsed")
        .await?
        .as_u64()
        .context("frozen exit clock")?;
    click(tab, OPEN).await?;
    let reduced_expanded = anchor(tab, "expanded").await?;
    check_eq!(
        reduced_expanded["reduced_motion"],
        json!(true),
        "modal observes Reduce Motion"
    );
    let reduced_bounds = panel_bounds(tab).await?;
    let reduced_pixels = painted_region(env, tab, "modal-reduced-expanded", reduced_bounds).await?;
    focus(tab, CLOSE).await?;
    tab.press("Enter").await?;
    let reduced_closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    check!(
        !reduced_closed["settling"].as_bool().unwrap_or(true),
        "Reduce Motion removes the exit transition immediately"
    );
    check_eq!(
        tab.eval("window.bottomSheetMotionElapsed").await?,
        json!(before_reduced_open),
        "Reduce Motion closes with no animation clock advancement"
    );
    let reduced_after = painted_region(env, tab, "modal-reduced-closed", reduced_bounds).await?;
    let reduced_changed_pixels = changed_rgb_pixels(&reduced_pixels, &reduced_after)?;
    check!(
        reduced_changed_pixels > 100,
        "Reduce Motion changes the saved painted snapshot"
    );
    tab.eval("delete performance.now; delete window.bottomSheetMotionElapsed")
        .await?;
    Ok(
        json!({"profile":{"viewport":[320,580],"dark":true,"rtl":true,"text_scale":2,
            "presentation":"modal","anchors_mode":true},
        "expanded":expanded_bounds,"normal_exit_frames":frames,
        "normal_exit_changed_pixels":exit_changed_pixels,"closed":closed,
        "reduced_motion":{"expanded":reduced_bounds,"closed":reduced_closed,
            "clock_before":before_reduced_open,"clock_after":before_reduced_open,
            "changed_pixels":reduced_changed_pixels}}),
    )
}

pub(super) async fn run_emphasized(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let standard_tab = chrome.page(1100, 804, 2.).await?;
    standard_tab.goto(url).await?;
    start_gallery(&standard_tab).await?;
    let standard = emphasized_standard_expansion(env, &standard_tab).await?;

    let modal_tab = chrome.page(1100, 804, 2.).await?;
    modal_tab.goto(url).await?;
    let modal = emphasized_compact_modal_exit(env, &modal_tab).await?;
    let errors = [standard_tab.errors(), modal_tab.errors()];
    check!(
        errors.iter().all(|log| log.is_empty()),
        "no Emphasized bottom sheet page errors"
    );
    env.write_json(
        "browser-material-bottom-sheet-emphasized.json",
        &json!({"browser":chrome.version,"steps":EMPHASIZED_STEPS,
            "authorship":"newly authored equivalent tests; not recovered historical test bodies",
            "standard_expansion":standard,"compact_modal_exit":modal,"errors":errors}),
    )
}

async fn compact_scroll(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M53",
        "320 dp dark mode wraps 200% text and clips the real scrolled content",
    );
    select(tab, "bottom-sheet-demo-scale", "d.text_scale === 2").await?;
    resize(tab, 320, 420).await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "peek").await?;
    check_eq!(
        panel_bounds(tab).await?[3],
        210.,
        "the initial modal peek fits half of a short viewport"
    );
    tab.press("Escape").await?;
    anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    resize(tab, 960, 760).await?;
    select(tab, "bottom-sheet-demo-skip-peek", "d.skip_peek").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    resize(tab, 320, 580).await?;
    click(tab, OPEN).await?;
    anchor(tab, "expanded").await?;
    let panel = panel_bounds(tab).await?;
    let header = bounds(tab, HEADER).await?;
    let title = bounds(tab, TITLE).await?;
    let description = bounds(tab, DESCRIPTION).await?;
    let last_before = bounds(tab, LAST).await?;
    let content = point(tab, CONTENT).await?;
    let clip = bounds(tab, CONTENT).await?;
    let export = dom(tab).await?;
    let text = find_node(&export, DESCRIPTION)?;
    let line = text["style"]["line_height"]
        .as_f64()
        .context("description line height")?
        * 2.;
    check!(
        description[3] >= 2. * line - 0.75
            && description[0] >= clip[0] - 0.75
            && description[0] + description[2] <= clip[0] + clip[2] + 0.75,
        "long CJK text wraps inside the scaled panel"
    );
    check!(
        title[0] >= clip[0]
            && title[0] + title[2] <= clip[0] + clip[2] + 0.75
            && title[1] >= clip[1]
            && title[1] + title[3] <= clip[1] + clip[3] + 0.75,
        "scaled title is visible inside the content viewport"
    );
    check!(
        last_before[1] + last_before[3] > clip[1] + clip[3],
        "last control starts outside the scroll viewport"
    );
    tab.mouse_move(content.x, content.y).await?;
    tab.settle().await?;
    // Wheel scroll moves rows through the header's coordinates. Compare the
    // actual pixels there before and after scroll to check that paint clips.
    let before = painted_region(env, tab, "compact-dark-expanded", header).await?;
    let surface: [u8; 4] =
        serde_json::from_value(find_node(&export, PANEL)?["style"]["background"].clone())?;
    check!(
        surface[..3].iter().all(|c| *c < 96)
            && before.chunks_exact(3).any(|pixel| pixel == &surface[..3]),
        "WebGPU paints the dark surface in the compact header"
    );
    tab.wheel(0., 2600.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({})[1] < {}",
        js(LAST),
        last_before[1] - 24.
    ))
    .await?;
    tab.settle().await?;
    let last = bounds(tab, LAST).await?;
    let scrolled_description = bounds(tab, DESCRIPTION).await?;
    check_eq!(
        bounds(tab, HEADER).await?,
        header,
        "scroll keeps the header fixed"
    );
    check!(
        scrolled_description[1] < clip[1] - 16.
            && last[1] >= clip[1] - 0.75
            && last[1] + last[3] <= clip[1] + clip[3] + 0.75,
        "wheel moves rows under the clip and reveals the last control"
    );
    let after = painted_region(env, tab, "compact-dark-scrolled", header).await?;
    check!(
        before == after,
        "off-viewport scroll content changes no header pixel"
    );
    let before = sheet(tab).await?;
    click(tab, LAST).await?;
    ready(
        tab,
        &format!(
            "d.panel_actions === {}",
            total(&before, "panel_actions")? + 1
        ),
    )
    .await?;
    click(tab, CLOSE).await?;
    anchor(tab, "closed").await?;
    Ok(
        json!({"panel":panel,"header":header,"title":title,"content_clip":clip,
        "description_before":description,"description_after":scrolled_description,
        "last_before":last_before,"last_after":last,"fixed_header_bytes":after.len()}),
    )
}

async fn modal(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M51",
        "modal bottom sheet shields outside actions and restores opener focus",
    );
    select(tab, "bottom-sheet-demo-modal", "d.presentation === 'modal'").await?;
    let main = point(tab, MAIN).await?;
    let before = sheet(tab).await?;
    let outside = [2., 2., 10., 10.];
    let bare = painted_region(env, tab, "modal-before", outside).await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "peek").await?;
    focused(tab, HANDLE).await?;
    let panel = panel_bounds(tab).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-modal') === 'true' && {} === null && {} === null",
        projected(PANEL),
        projected(MAIN),
        projected(OPEN)
    ))
    .await?;
    let export = dom(tab).await?;
    check!(
        find_node(&export, LAYER)?["style"]["background"][3]
            .as_u64()
            .unwrap_or(0)
            > 0,
        "modal scrim alpha"
    );
    let visible = painted_region(env, tab, "modal-peek", outside).await?;
    check!(
        visible
            .iter()
            .zip(&bare)
            .all(|(after, before)| after < before),
        "WebGPU scrim darkens the outside pixels"
    );
    check!(
        main.y < main.canvas[1] + panel[1],
        "outside probe is above the sheet"
    );
    tab.click(main.x, main.y).await?;
    let after_scrim = anchor(tab, "closed").await?;
    model_focus(tab, OPEN).await?;
    check_eq!(
        after_scrim["main_actions"],
        before["main_actions"],
        "scrim shields the main action"
    );
    check_eq!(
        total(&after_scrim, "dismissals")?,
        total(&before, "dismissals")? + 1,
        "scrim dismisses once"
    );

    step(
        "M52",
        "modal keyboard scope omits the page and the disabled control",
    );
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "peek").await?;
    focused(tab, HANDLE).await?;
    tab.press("Space").await?;
    anchor(tab, "expanded").await?;
    focused(tab, HANDLE).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-disabled') === 'true'",
        projected(DISABLED)
    ))
    .await?;
    let controls = [HANDLE, CLOSE, ACTION, LAST];
    let mut visited = Vec::new();
    for key in ["Tab"; 4].into_iter().chain(["Shift+Tab"; 4]) {
        tab.press(key).await?;
        tab.settle().await?;
        let snapshot = state(tab).await?;
        let id = snapshot["focused"]
            .as_str()
            .context("focused modal control")?;
        check!(
            controls.contains(&id),
            "{key} stays within the modal controls: {id}"
        );
        focused(tab, id).await?;
        visited.push(id.to_owned());
    }
    check!(
        controls
            .iter()
            .all(|id| visited.iter().any(|seen| seen == id)),
        "each enabled modal control is reachable"
    );
    tab.press("Escape").await?;
    let closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    Ok(json!({"peek":panel,"after_scrim":after_scrim,"keyboard_path":visited,"closed":closed}))
}

#[derive(Clone, Copy)]
enum Device {
    Touch,
    Mouse,
}

#[derive(Clone, Copy)]
enum Phase {
    Start,
    Move,
    End,
    Cancel,
}

async fn gesture(tab: &Tab, device: Device, phase: Phase, (x, y): (f64, f64)) -> Result<()> {
    match device {
        Device::Touch => {
            let kind = match phase {
                Phase::Start => "touchStart",
                Phase::Move => "touchMove",
                Phase::End => "touchEnd",
                Phase::Cancel => "touchCancel",
            };
            let points = if matches!(phase, Phase::Start | Phase::Move) {
                json!([{"x":x,"y":y,"id":1}])
            } else {
                json!([])
            };
            tab.cdp(
                "Input.dispatchTouchEvent",
                json!({"type":kind,"touchPoints":points}),
            )
            .await?;
        }
        Device::Mouse => {
            let (kind, buttons) = match phase {
                Phase::Start => {
                    tab.mouse_move(x, y).await?;
                    return tab.mouse_down().await;
                }
                Phase::Move => ("mouseMoved", 1),
                Phase::End => ("mouseReleased", 0),
                Phase::Cancel => bail!("Chrome does not send mouse cancellation through CDP"),
            };
            tab.cdp(
                "Input.dispatchMouseEvent",
                json!({"type":kind,"x":x,"y":y,"button":"left","buttons":buttons,"clickCount":1}),
            )
            .await?;
        }
    }
    Ok(())
}

async fn drag(tab: &Tab, device: Device, dy: f64) -> Result<(f64, f64)> {
    let handle = point(tab, HANDLE).await?;
    let header = bounds(tab, HEADER).await?;
    let close = bounds(tab, CLOSE).await?;
    let x = if close[0] <= header[0] + 1. {
        header[0] + header[2] - 24.
    } else {
        header[0] + 24.
    };
    let start = (handle.canvas[0] + x, handle.y);
    let end = (start.0, start.1 + dy);
    check!(
        end.1 > handle.canvas[1] && end.1 < handle.canvas[1] + handle.canvas[3],
        "drag lands inside canvas"
    );
    gesture(tab, device, Phase::Start, start).await?;
    gesture(tab, device, Phase::Move, end).await?;
    ready(tab, "d.dragging").await?;
    Ok(end)
}

async fn touch(tab: &Tab, enabled: bool) -> Result<()> {
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":enabled,"maxTouchPoints":1}),
    )
    .await?;
    Ok(())
}

async fn motion(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M54",
        "trusted vertical touch and mouse drag, rollback, collapse, and dismissal",
    );
    resize(tab, 960, 760).await?;
    select(tab, "bottom-sheet-demo-scale", "d.text_scale === 1").await?;
    select(tab, "bottom-sheet-demo-skip-peek", "!d.skip_peek").await?;
    select(
        tab,
        "bottom-sheet-demo-standard",
        "d.presentation === 'standard'",
    )
    .await?;
    click(tab, OPEN).await?;
    let peek = anchor(tab, "peek").await?;
    let peek_bounds = panel_bounds(tab).await?;
    let span = peek["expanded_height"]
        .as_f64()
        .context("expanded height")?
        - peek_bounds[3];
    check!(
        span >= 48.,
        "peek and expanded anchors have a usable drag range"
    );
    tab.eval(
        "(() => {
            window.bottomSheetPointerEvents = [];
            for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
                document.addEventListener(kind, e => {
                    if (e.target?.id === 'surface') {
                        window.bottomSheetPointerEvents.push({kind,device:e.pointerType,trusted:e.isTrusted});
                    }
                }, {capture:true,passive:true});
            }
        })()",
    ).await?;
    touch(tab, true).await?;
    let canceled_end = drag(tab, Device::Touch, -span * 0.72).await?;
    let held_bounds = panel_bounds(tab).await?;
    check!(
        held_bounds[3] > peek_bounds[3] + 20. && held_bounds[3] < peek_bounds[3] + span,
        "held touch renders an intermediate height"
    );
    capture(env, tab, "touch-held-up").await?;
    gesture(tab, Device::Touch, Phase::Cancel, canceled_end).await?;
    let rolled_back = anchor(tab, "peek").await?;
    check_eq!(
        rolled_back["dismissals"],
        peek["dismissals"],
        "cancel keeps original anchor without dismissal"
    );
    check_eq!(
        panel_bounds(tab).await?,
        peek_bounds,
        "cancel restores original rendered height"
    );

    let expanded_end = drag(tab, Device::Touch, -span * 0.82).await?;
    tokio::time::sleep(Duration::from_millis(150)).await;
    gesture(tab, Device::Touch, Phase::End, expanded_end).await?;
    anchor(tab, "expanded").await?;
    touch(tab, false).await?;
    let collapse_end = drag(tab, Device::Mouse, span * 0.85).await?;
    tokio::time::sleep(Duration::from_millis(150)).await;
    gesture(tab, Device::Mouse, Phase::End, collapse_end).await?;
    let collapsed = anchor(tab, "peek").await?;
    check_eq!(
        collapsed["dismissals"],
        peek["dismissals"],
        "standard down drag collapses without dismissing"
    );
    check_eq!(
        collapsed["panel_actions"],
        peek["panel_actions"],
        "drag does not activate a panel button"
    );
    click(tab, CLOSE).await?;
    anchor(tab, "closed").await?;

    select(tab, "bottom-sheet-demo-modal", "d.presentation === 'modal'").await?;
    click(tab, OPEN).await?;
    let modal_peek = anchor(tab, "peek").await?;
    touch(tab, true).await?;
    let dismissed_end = drag(tab, Device::Touch, panel_bounds(tab).await?[3] * 0.75).await?;
    tokio::time::sleep(Duration::from_millis(150)).await;
    gesture(tab, Device::Touch, Phase::End, dismissed_end).await?;
    let dismissed = anchor(tab, "closed").await?;
    model_focus(tab, OPEN).await?;
    touch(tab, false).await?;
    check_eq!(
        total(&dismissed, "dismissals")?,
        total(&modal_peek, "dismissals")? + 1,
        "down drag dismisses modal once"
    );
    check_eq!(
        dismissed["main_actions"],
        modal_peek["main_actions"],
        "modal drag does not reach the main action"
    );
    let events = tab.eval("window.bottomSheetPointerEvents").await?;
    let recorded = events.as_array().context("trusted pointer event log")?;
    for device in ["touch", "mouse"] {
        let expected = ["pointerdown", "pointermove", "pointerup"]
            .into_iter()
            .chain((device == "touch").then_some("pointercancel"));
        for kind in expected {
            check!(
                recorded
                    .iter()
                    .any(|e| e["device"] == device && e["kind"] == kind && e["trusted"] == true),
                "trusted {device} {kind}"
            );
        }
    }
    Ok(
        json!({"peek":peek_bounds,"held":held_bounds,"rolled_back":rolled_back,
        "collapsed":collapsed,"dismissed":dismissed,"events":events}),
    )
}

async fn reduced_motion(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M55",
        "Reduce Motion reaches all anchors while the animation clock is frozen",
    );
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({
            "features":[{"name":"prefers-reduced-motion","value":"reduce"}]
        }),
    )
    .await?;
    tab.wait_for("matchMedia('(prefers-reduced-motion: reduce)').matches")
        .await?;
    tab.eval(
        "(() => {
            const now = performance.now();
            Object.defineProperty(performance, 'now', {configurable:true,value:() => now});
        })()",
    )
    .await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    let peek = anchor(tab, "peek").await?;
    check_eq!(
        peek["reduced_motion"],
        json!(true),
        "the runtime observes Reduce Motion"
    );
    focus(tab, HANDLE).await?;
    tab.press("Enter").await?;
    let expanded = anchor(tab, "expanded").await?;
    capture(env, tab, "reduced-motion-expanded").await?;
    tab.press("Escape").await?;
    let closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    let export = dom(tab).await?;
    check!(
        find_node(&export, PANEL).is_err() && find_node(&export, LAYER).is_err(),
        "close removes panel and scrim immediately"
    );
    tab.eval("delete performance.now").await?;
    Ok(json!({"peek":peek,"expanded":expanded,"closed":closed}))
}

async fn start_gallery(tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({
            "features":[{"name":"prefers-reduced-motion","value":"no-preference"}]
        }),
    )
    .await?;
    click(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    click(tab, "bottom-sheet-demo-show").await
}

async fn nested_sample(tab: &Tab) -> Result<Value> {
    let exported = dom(tab).await?;
    let scroll = find_node(&exported, CONTENT)?["style"]["scroll_y"]
        .as_f64()
        .context("bottom sheet content scroll offset")?;
    Ok(json!({
        "panel": panel_bounds(tab).await?,
        "header": bounds(tab, HEADER).await?,
        "scroll_y": scroll,
    }))
}

fn scroll_y(sample: &Value) -> Result<f64> {
    sample["scroll_y"].as_f64().context("sample scroll offset")
}

async fn keyboard_anchors(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        NESTED_STEPS[0],
        "keyboard opens a distinct partial anchor and expands or closes the standard sheet",
    );
    select(tab, ANCHORS_MODE, "d.anchors_mode").await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    let partial = anchor(tab, "partial").await?;
    let peek = partial["peek_height"].as_f64().context("peek height")?;
    let middle = partial["partial_height"]
        .as_f64()
        .context("partial height")?;
    let expanded = partial["expanded_height"]
        .as_f64()
        .context("expanded height")?;
    check!(
        peek + 1. < middle && middle + 1. < expanded,
        "three distinct fitted heights"
    );
    let partial_frame = nested_sample(tab).await?;
    capture(env, tab, "nested-wide-light-partial").await?;

    click(tab, MAIN).await?;
    ready(
        tab,
        &format!(
            "d.main_actions === {}",
            total(&partial, "main_actions")? + 1
        ),
    )
    .await?;
    focus(tab, HANDLE).await?;
    tab.press("Enter").await?;
    anchor(tab, "expanded").await?;
    let expanded_frame = nested_sample(tab).await?;
    capture(env, tab, "nested-wide-light-expanded").await?;
    tab.press("Space").await?;
    anchor(tab, "peek").await?;
    tab.press("Enter").await?;
    anchor(tab, "partial").await?;
    focus(tab, CLOSE).await?;
    tab.press("Enter").await?;
    anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "partial").await?;
    click(tab, "bottom-sheet-demo-back").await?;
    click(tab, "bottom-sheet-demo-show").await?;
    anchor(tab, "closed").await?;
    tab.wait_for(&format!("{} === null", projected(PANEL)))
        .await?;
    click(tab, OPEN).await?;
    anchor(tab, "partial").await?;
    Ok(json!({"partial":partial_frame,"expanded":expanded_frame,"restored_focus":OPEN}))
}

async fn nested_touch(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        NESTED_STEPS[1],
        "one compact modal touch expands, scrolls, reverses and cancels across the boundary",
    );
    select(tab, ANCHORS_MODE, "d.anchors_mode").await?;
    select(tab, "bottom-sheet-demo-rtl", "d.rtl").await?;
    select(tab, "bottom-sheet-demo-modal", "d.presentation === 'modal'").await?;
    select(tab, "bottom-sheet-demo-scale", "d.text_scale === 2").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    resize(tab, 320, 580).await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    )
    .await?;
    ready(tab, "d.reduced_motion").await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    let partial = anchor(tab, "partial").await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('role') === 'dialog'",
        projected(PANEL)
    ))
    .await?;
    let start = nested_sample(tab).await?;
    check!(
        scroll_y(&start)?.abs() <= 0.75,
        "partial content starts at its top"
    );
    let trailing = bounds(tab, CLOSE).await?;
    let header = bounds(tab, HEADER).await?;
    check!(trailing[0] - header[0] <= 1., "RTL close is on the left");
    capture(env, tab, "nested-compact-dark-rtl-partial").await?;
    let middle = partial["partial_height"]
        .as_f64()
        .context("partial height")?;
    let expanded = partial["expanded_height"]
        .as_f64()
        .context("expanded height")?;
    check_eq!(middle, 290., "320×580 modal opens at half the viewport");
    check_eq!(
        expanded,
        508.,
        "72 dp stays above the compact expanded sheet"
    );
    check_eq!(
        partial["peek_height"].as_f64(),
        Some(246.),
        "enlarged text retains a distinct peek"
    );
    let span = expanded - middle;
    check!(span > 48., "compact layout still has room to expand");
    let p = point(tab, CONTENT).await?;
    let start_point = (p.x, p.y);
    let partway = (p.x, p.y - span * 0.5);
    let beyond = (p.x, p.y - span - 32.);
    let reverse = (p.x, p.y - span + 24.);
    check!(
        beyond.1 > p.canvas[1],
        "the full gesture remains inside the canvas"
    );

    tab.eval(r#"(() => {
        window.bottomSheetNestedTrace = [];
        for (const kind of ['pointerdown', 'pointerup', 'pointercancel']) {
            document.addEventListener(kind, e => {
                if (e.target?.id === 'surface' && e.pointerType === 'touch') {
                    window.bottomSheetNestedTrace.push({kind, id: e.pointerId, trusted: e.isTrusted});
                }
            }, {capture:true, passive:true});
        }
    })()"#)
    .await?;
    touch(tab, true).await?;
    gesture(tab, Device::Touch, Phase::Start, start_point).await?;
    gesture(tab, Device::Touch, Phase::Move, partway).await?;
    ready(
        tab,
        &format!(
            "d.dragging && d.visible_height > {middle} + 8 && d.visible_height < {expanded} - 8"
        ),
    )
    .await?;
    let opening = nested_sample(tab).await?;
    check!(
        scroll_y(&opening)?.abs() <= 0.75,
        "upward movement opens the sheet before scrolling"
    );
    gesture(tab, Device::Touch, Phase::Move, beyond).await?;
    ready(
        tab,
        &format!("d.dragging && Math.abs(d.visible_height - {expanded}) <= 0.75"),
    )
    .await?;
    let scrolling = nested_sample(tab).await?;
    check!(
        scroll_y(&scrolling)? >= 12.,
        "movement beyond the anchor scrolls content on the same touch"
    );
    capture(env, tab, "nested-compact-dark-rtl-content-scrolled").await?;

    gesture(tab, Device::Touch, Phase::Move, reverse).await?;
    ready(
        tab,
        &format!("d.dragging && d.visible_height < {expanded} - 8"),
    )
    .await?;
    let reversed = nested_sample(tab).await?;
    check!(
        scroll_y(&reversed)?.abs() <= 0.75,
        "content returns to its top before the sheet folds"
    );
    gesture(tab, Device::Touch, Phase::Cancel, reverse).await?;
    let cancelled = anchor(tab, "partial").await?;
    let restored = nested_sample(tab).await?;
    check_eq!(
        restored,
        start,
        "cancel restores the sheet and content geometry"
    );
    check_eq!(
        cancelled["panel_actions"],
        partial["panel_actions"],
        "cancel activates no child"
    );
    capture(env, tab, "nested-compact-dark-rtl-cancelled").await?;

    gesture(tab, Device::Touch, Phase::Start, start_point).await?;
    gesture(tab, Device::Touch, Phase::Move, beyond).await?;
    ready(
        tab,
        &format!("d.dragging && Math.abs(d.visible_height - {expanded}) <= 0.75"),
    )
    .await?;
    tokio::time::sleep(Duration::from_millis(150)).await;
    gesture(tab, Device::Touch, Phase::End, beyond).await?;
    let released = anchor(tab, "expanded").await?;
    let committed = nested_sample(tab).await?;
    check!(
        scroll_y(&committed)? >= 12.,
        "release keeps the committed child scroll position"
    );
    check_eq!(
        released["panel_actions"],
        partial["panel_actions"],
        "release activates no child"
    );
    touch(tab, false).await?;
    let events = tab.eval("window.bottomSheetNestedTrace").await?;
    let events = events.as_array().context("trusted touch trace")?;
    let kinds = events
        .iter()
        .map(|event| event["kind"].as_str())
        .collect::<Vec<_>>();
    check_eq!(
        kinds,
        [
            Some("pointerdown"),
            Some("pointercancel"),
            Some("pointerdown"),
            Some("pointerup")
        ],
        "Chrome delivered one cancel and one release"
    );
    check!(
        events.iter().all(|event| event["trusted"] == true)
            && events[0]["id"] == events[1]["id"]
            && events[2]["id"] == events[3]["id"],
        "each trusted Chrome contact kept its pointer ID"
    );

    focus(tab, HANDLE).await?;
    tab.press("Escape").await?;
    let closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    check_eq!(
        total(&closed, "dismissals")?,
        total(&partial, "dismissals")? + 1,
        "Escape dismisses the modal once"
    );
    Ok(json!({
        "start":start,"opening":opening,"scrolling":scrolling,"reversed":reversed,
        "restored":restored,"committed":committed,"trusted_touch_events":events,
        "restored_focus":OPEN,
    }))
}

pub(super) async fn run_nested(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    start_gallery(&tab).await?;
    let wide = keyboard_anchors(env, &tab).await?;
    tab.goto(url).await?;
    start_gallery(&tab).await?;
    let compact = nested_touch(env, &tab).await?;
    check!(
        tab.errors().is_empty(),
        "nested bottom sheet has no browser errors"
    );
    env.write_json(
        "browser-material-bottom-sheet-nested.json",
        &json!({
            "browser":chrome.version,"steps":NESTED_STEPS,"wide":wide,"compact":compact,
        }),
    )
}

async fn desktop_standard_gap(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        DESKTOP_STEPS[0],
        "wide light standard sheet keeps a measured desktop gap and live page",
    );
    resize(tab, 1280, 980).await?;
    let initial = sheet(tab).await?;
    check!(
        initial["desktop_detached"] == false && initial["edge_inset"].as_f64() == Some(0.),
        "desktop gap is opt-in and starts attached: {initial}"
    );
    select(
        tab,
        "bottom-sheet-demo-desktop-gap",
        "d.desktop_detached && d.edge_inset === 16",
    )
    .await?;
    resize(tab, 1280, 900).await?;
    let resized = sheet(tab).await?;
    check!(
        resized["desktop_detached"] == true && resized["edge_inset"].as_f64() == Some(16.),
        "desktop detach setting survives a viewport resize"
    );
    resize(tab, 320, 580).await?;
    ready(tab, "!d.desktop_detached && d.edge_inset === 0").await?;
    click(tab, OPEN).await?;
    anchor(tab, "peek").await?;
    let compact = panel_bounds(tab).await?;
    check_eq!(
        [compact[0], compact[2]],
        [0., 320.],
        "narrow viewport uses a full-width attached sheet"
    );
    click(tab, CLOSE).await?;
    anchor(tab, "closed").await?;
    resize(tab, 1280, 980).await?;
    ready(tab, "d.desktop_detached && d.edge_inset === 16").await?;
    select(tab, ANCHORS_MODE, "d.anchors_mode").await?;
    let profile = sheet(tab).await?;
    check!(
        profile["presentation"] == "standard"
            && profile["desktop_detached"] == true
            && profile["edge_inset"].as_f64() == Some(16.),
        "wide light detached standard profile is active: {profile}"
    );

    let main = point(tab, MAIN).await?;
    let start = total(&profile, "main_actions")?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    let partial = anchor(tab, "partial").await?;
    let partial_bounds = panel_bounds(tab).await?;
    check!(
        (partial_bounds[1] + partial_bounds[3]
            - (980.
                - partial["edge_inset"]
                    .as_f64()
                    .context("partial edge inset")?))
        .abs()
            <= 0.75,
        "partial sheet bottom is 16 dp above the viewport edge"
    );
    let corners = detached_corners(tab).await?;
    tab.wait_for(&format!(
        "{} !== null && {}?.getAttribute('aria-modal') !== 'true'",
        projected(MAIN),
        projected(PANEL)
    ))
    .await?;
    let export = dom(tab).await?;
    let layer = find_node(&export, LAYER)?;
    check_eq!(
        layer["style"]["background"][3],
        json!(0),
        "standard detached layer does not dim the page"
    );
    check!(
        main.b[1] + main.b[3] / 2. < partial_bounds[1]
            || main.b[0] + main.b[2] / 2. < partial_bounds[0]
            || main.b[0] + main.b[2] / 2. > partial_bounds[0] + partial_bounds[2],
        "the page action is outside the partial sheet"
    );
    tab.click(main.x, main.y).await?;
    let after_page_action = anchor(tab, "partial").await?;
    check_eq!(
        total(&after_page_action, "main_actions")?,
        start + 1,
        "standard sheet leaves the outside action live"
    );
    capture(env, tab, "desktop-standard-partial").await?;

    focus(tab, HANDLE).await?;
    tab.press("Enter").await?;
    let expanded = anchor(tab, "expanded").await?;
    let expanded_bounds = panel_bounds(tab).await?;
    let expanded_corners = detached_corners(tab).await?;
    check!(
        (expanded_bounds[1] + expanded_bounds[3]
            - (980.
                - expanded["edge_inset"]
                    .as_f64()
                    .context("expanded edge inset")?))
        .abs()
            <= 0.75,
        "expanded sheet bottom remains 16 dp above the viewport edge"
    );
    capture(env, tab, "desktop-standard-expanded").await?;
    focus(tab, CLOSE).await?;
    tab.press("Enter").await?;
    let closed = anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    Ok(json!({
        "profile":{"viewport":[1280,980],"theme":"light","direction":"ltr","presentation":"standard"},
        "initial":{"desktop_detached":initial["desktop_detached"],"edge_inset":initial["edge_inset"]},
        "resized":{"viewport":[1280,900],"desktop_detached":resized["desktop_detached"],"edge_inset":resized["edge_inset"]},
        "partial":{"bounds":partial_bounds,"edge_inset":partial["edge_inset"],"corners":corners,
            "outside_action_count":after_page_action["main_actions"],"capture":"material-bottom-sheet-desktop-standard-partial.png"},
        "expanded":{"bounds":expanded_bounds,"edge_inset":expanded["edge_inset"],"corners":expanded_corners,
            "capture":"material-bottom-sheet-desktop-standard-expanded.png"},
        "closed":closed,"restored_focus":OPEN
    }))
}

async fn desktop_modal_gap(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        DESKTOP_STEPS[1],
        "wide dark RTL modal scrim covers the detached bottom gap",
    );
    resize(tab, 1280, 980).await?;
    select(tab, "theme", "s.dark").await?;
    select(tab, ANCHORS_MODE, "d.anchors_mode").await?;
    select(tab, "bottom-sheet-demo-rtl", "d.rtl").await?;
    select(tab, "bottom-sheet-demo-modal", "d.presentation === 'modal'").await?;
    select(
        tab,
        "bottom-sheet-demo-desktop-gap",
        "d.desktop_detached && d.edge_inset === 16",
    )
    .await?;
    let profile = sheet(tab).await?;
    check!(
        profile["presentation"] == "modal"
            && profile["rtl"] == true
            && profile["desktop_detached"] == true
            && profile["edge_inset"].as_f64() == Some(16.),
        "wide dark RTL detached modal profile is active: {profile}"
    );
    let gap = [635., 968., 10., 8.];
    let bare_gap = painted_region(env, tab, "desktop-modal-gap-before", gap).await?;
    let main = point(tab, MAIN).await?;
    let before = sheet(tab).await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "partial").await?;
    focus(tab, HANDLE).await?;
    tab.press("Enter").await?;
    let expanded = anchor(tab, "expanded").await?;
    let expanded_bounds = panel_bounds(tab).await?;
    let corners = detached_corners(tab).await?;
    let [_, _, viewport_width, viewport_height] = tab.canvas_box().await?;
    check!(
        (expanded_bounds[0] + expanded_bounds[2] / 2. - viewport_width / 2.).abs() <= 0.75
            && expanded_bounds[2] <= 640.75,
        "wide modal sheet is centered and stays within its desktop width cap"
    );
    check!(
        (expanded_bounds[1] + expanded_bounds[3] - (viewport_height - 16.)).abs() <= 0.75,
        "expanded modal leaves exactly 16 dp at the bottom edge"
    );
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-modal') === 'true' && {} === null",
        projected(PANEL),
        projected(MAIN)
    ))
    .await?;
    let export = dom(tab).await?;
    let layer = find_node(&export, LAYER)?;
    check!(
        layer["style"]["background"][3]
            .as_f64()
            .is_some_and(|alpha| alpha > 0.),
        "modal scrim has visible alpha"
    );
    capture(env, tab, "desktop-modal-expanded").await?;
    let painted_gap = painted_region(env, tab, "desktop-modal-gap-scrim", gap).await?;
    check!(
        painted_gap
            .iter()
            .zip(&bare_gap)
            .all(|(after, before)| after < before),
        "modal scrim paints over every sampled pixel in the 16 dp bottom gap"
    );
    let gap_changed = changed_rgb_pixels(&bare_gap, &painted_gap)?;

    let main_local = [main.x - main.canvas[0], main.y - main.canvas[1]];
    check!(
        main_local[0] < expanded_bounds[0]
            || main_local[0] > expanded_bounds[0] + expanded_bounds[2]
            || main_local[1] < expanded_bounds[1]
            || main_local[1] > expanded_bounds[1] + expanded_bounds[3],
        "underlying action point lies outside the modal sheet"
    );
    let dismissals = total(&expanded, "dismissals")?;
    tab.click(main.x, main.y).await?;
    let after_main = anchor(tab, "closed").await?;
    model_focus(tab, OPEN).await?;
    check_eq!(
        total(&after_main, "main_actions")?,
        total(&before, "main_actions")?,
        "modal scrim blocks the underlying action"
    );
    check_eq!(
        total(&after_main, "dismissals")?,
        dismissals + 1,
        "outside action point dismisses the modal without activation"
    );

    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "partial").await?;
    focus(tab, HANDLE).await?;
    tab.press("Enter").await?;
    let reopened = anchor(tab, "expanded").await?;
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    tab.click(canvas_x + 640., canvas_y + 972.).await?;
    let after_gap = anchor(tab, "closed").await?;
    model_focus(tab, OPEN).await?;
    tab.wait_for(&format!(
        "{} !== null && {} === null",
        projected(OPEN),
        projected(PANEL)
    ))
    .await?;
    check_eq!(
        total(&after_gap, "dismissals")?,
        total(&reopened, "dismissals")? + 1,
        "clicking the bottom gap dismisses the modal and restores focus"
    );
    check_eq!(
        total(&after_gap, "main_actions")?,
        total(&before, "main_actions")?,
        "bottom-gap dismissal does not activate the page action"
    );
    capture(env, tab, "desktop-modal-gap-closed").await?;
    tab.cdp("Emulation.setEmulatedMedia", json!({"features":[{"name":"forced-colors","value":"active"},{"name":"prefers-color-scheme","value":"dark"},{"name":"prefers-reduced-motion","value":"reduce"}]})).await?;
    until(tab, "s.display_contrast.mode === 'forced'").await?;
    focus(tab, OPEN).await?;
    tab.press("Enter").await?;
    anchor(tab, "partial").await?;
    focused(tab, HANDLE).await?;
    handle_focus_ink(env, tab, "forced-dark-keyboard-handle", true).await?;
    tab.press("Escape").await?;
    anchor(tab, "closed").await?;
    focused(tab, OPEN).await?;
    Ok(json!({
        "profile":{"viewport":[1280,980],"theme":"dark","direction":"rtl","presentation":"modal"},
        "expanded":{"bounds":expanded_bounds,"edge_inset":expanded["edge_inset"],"corners":corners,
            "capture":"material-bottom-sheet-desktop-modal-expanded.png"},
        "bottom_gap":{"probe":gap,"changed_pixels":gap_changed,
            "scrim_capture":"material-bottom-sheet-desktop-modal-gap-scrim.png",
            "closed_capture":"material-bottom-sheet-desktop-modal-gap-closed.png"},
        "blocked_action":{"bounds":main.b,"main_actions_before":before["main_actions"],
            "main_actions_after":after_main["main_actions"],"modal_dismissed":true},
        "focus_after_outside_dismissal":OPEN,"closed":after_gap
    }))
}

pub(super) async fn run_desktop(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let standard_tab = chrome.page(1280, 1024, 2.).await?;
    standard_tab.goto(url).await?;
    start_gallery(&standard_tab).await?;
    let standard = desktop_standard_gap(env, &standard_tab).await?;

    let modal_tab = chrome.page(1280, 1024, 2.).await?;
    modal_tab.goto(url).await?;
    start_gallery(&modal_tab).await?;
    let modal = desktop_modal_gap(env, &modal_tab).await?;
    let errors = [standard_tab.errors(), modal_tab.errors()];
    check!(
        errors.iter().all(|log| log.is_empty()),
        "detached desktop sheets have no browser errors"
    );
    env.write_json(
        "browser-material-bottom-sheet-desktop.json",
        &json!({"browser":chrome.version,"steps":DESKTOP_STEPS,
            "standard_light":standard,"modal_dark_rtl":modal,"errors":errors}),
    )
}

async fn journey(env: &Env, chrome: &Chrome, url: &str, tab: &Tab) -> Result<()> {
    start_gallery(tab).await?;
    let standard = standard(env, tab).await?;
    let modal = modal(env, tab).await?;
    // Start from a new Gallery instance so the keyboard pass's focused
    // last action cannot carry its scroll position into the compact check.
    tab.goto(url).await?;
    start_gallery(tab).await?;
    select(tab, "bottom-sheet-demo-modal", "d.presentation === 'modal'").await?;
    let compact = compact_scroll(env, tab).await?;
    let motion = motion(env, tab).await?;
    let reduced = reduced_motion(env, tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "bottom sheet page errors: {errors:?}");
    env.write_json(
        "browser-material-bottom-sheet.json",
        &json!({
            "browser":chrome.version,"standard":standard,"modal":modal,
            "compact":compact,"motion":motion,"reduced_motion":reduced,"errors":errors,
        }),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, url, &tab).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-bottom-sheet-failure.json", &dump);
        let _ = capture(env, &tab, "failure").await;
    }
    result
}
