//! Material tooltips through Chrome WebGPU and trusted pointer and keyboard input.

use super::{click, material_time_input::Raster, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

const PLAIN: &str = "tooltip-demo-plain";
const RICH: &str = "tooltip-demo-rich";
const PLAIN_POPUP: &str = "tooltip-demo-plain-popup";
const RICH_POPUP: &str = "tooltip-demo-rich-popup";
const BODY: &str = "tooltip-demo-body-action";
const ACTION: &str = "tooltip-demo-action";
const DESCRIPTION: &str = "複製目前所選的文字，不會變更原始內容。";
pub(super) const MOTION_STEPS: [&str; 2] = ["M399", "M400"];
pub(super) const PERSISTENCE_STEPS: [&str; 2] = ["M460", "M461"];

type Rect = [f64; 4];

async fn tooltip(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["tooltip"].clone())
}

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.tooltip)")).await?;
    tab.settle().await
}

async fn shown(tab: &Tab, id: &str) -> Result<()> {
    ready(tab, &format!("d.shown && d.active === {}", js(id))).await
}

async fn hidden(tab: &Tab) -> Result<()> {
    ready(tab, "!d.shown && d.active === null").await
}

async fn select(tab: &Tab, id: &str, condition: &str) -> Result<()> {
    click(tab, id).await?;
    ready(tab, condition).await
}

fn projected(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

async fn focused(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await?;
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
            const viewport = JSON.parse(window.gallery.export_dom()).layout?.viewport;
            return viewport?.width === {width} && viewport?.height === {height}
        }})()"
    ))
    .await?;
    tab.settle().await
}

async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}

async fn bounds(tab: &Tab, id: &str) -> Result<Rect> {
    point(tab, id)
        .await?
        .b
        .as_slice()
        .try_into()
        .context("four tooltip bounds")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.75
}

fn contains([x, y, w, h]: Rect, [cx, cy, cw, ch]: Rect) -> bool {
    cx >= x - 0.75 && cy >= y - 0.75 && cx + cw <= x + w + 0.75 && cy + ch <= y + h + 0.75
}

async fn position(tab: &Tab, owner: &str, popup: &str, side: &str) -> Result<Rect> {
    let [_, _, viewport_width, viewport_height] = tab.canvas_box().await?;
    let anchor = bounds(tab, owner).await?;
    let tip = bounds(tab, popup).await?;
    check!(
        contains([0., 0., viewport_width, viewport_height], tip),
        "tooltip fits the viewport {tip:?}"
    );
    let center = anchor[0] + anchor[2] / 2.;
    let expected_x = (center - tip[2] / 2.).clamp(0., (viewport_width - tip[2]).max(0.));
    check!(
        near(tip[0], expected_x),
        "tooltip centers on the owner and clamps at the edge"
    );
    let gap = if side == "above" {
        anchor[1] - tip[1] - tip[3]
    } else {
        tip[1] - anchor[1] - anchor[3]
    };
    check!(near(gap, 4.), "{side} tooltip leaves a 4 dp gap, got {gap}");
    check_eq!(
        tooltip(tab).await?["side"],
        json!(side),
        "reported popup side"
    );
    Ok(tip)
}

async fn move_over(tab: &Tab, id: &str) -> Result<()> {
    let target = point(tab, id).await?;
    tab.mouse_move(target.x, target.y).await?;
    tab.settle().await
}

async fn pin_clock(tab: &Tab) -> Result<()> {
    // Keep Chromium events and animation frames real. Only set elapsed time.
    tab.eval(
        "(() => {
        const start = Math.ceil(performance.now());
        window.tooltipTestElapsed = 0;
        Object.defineProperty(performance, 'now', {
            configurable: true, value: () => start + window.tooltipTestElapsed,
        });
    })()",
    )
    .await?;
    Ok(())
}

async fn advance(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.tooltipTestElapsed = {ms}"))
        .await?;
    tab.settle().await
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<()> {
    tab.settle().await?;
    tab.screenshot(&env.artifact(&format!("material-tooltip-{name}.png")))
        .await
}

async fn description(tab: &Tab) -> Result<Value> {
    let check_link = format!(
        "(() => {{
            const owner = {};
            const ref = owner?.getAttribute('aria-describedby');
            const tip = ref && document.getElementById(ref);
            return tip === {} && tip?.getAttribute('role') === 'tooltip'
                && (tip.textContent.includes({}) || tip.getAttribute('aria-label') === {});
        }})()",
        projected(PLAIN),
        projected(PLAIN_POPUP),
        js(DESCRIPTION),
        js(DESCRIPTION)
    );
    tab.wait_for(&check_link).await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let anchor = tree["nodes"]
        .as_array()
        .and_then(|nodes| {
            nodes.iter().find(|node| {
                node["ignored"] == false
                    && node["role"]["value"] == "button"
                    && node["name"]["value"] == "複製"
            })
        })
        .context("Chrome accessibility tree includes the Copy button")?;
    check_eq!(
        anchor["description"]["value"],
        json!(DESCRIPTION),
        "Chrome resolves the tooltip as the button description"
    );
    Ok(anchor["description"].clone())
}

async fn plain(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M69",
        "passive tooltip waits 500 ms, describes its owner, and dismisses without stealing focus",
    );
    focus(tab, BODY).await?;
    pin_clock(tab).await?;
    move_over(tab, PLAIN).await?;
    advance(tab, 499).await?;
    hidden(tab).await?;
    focused(tab, BODY).await?;
    advance(tab, 500).await?;
    shown(tab, PLAIN).await?;
    focused(tab, BODY).await?;
    let description = description(tab).await?;
    let tip = position(tab, PLAIN, PLAIN_POPUP, "above").await?;
    capture(env, tab, "plain-hover").await?;

    let anchor = point(tab, PLAIN).await?;
    let middle = (tip[1] + tip[3] + anchor.b[1]) / 2.;
    tab.mouse_move(anchor.x, anchor.canvas[1] + middle).await?;
    tab.settle().await?;
    shown(tab, PLAIN).await?;
    move_over(tab, PLAIN_POPUP).await?;
    shown(tab, PLAIN).await?;
    focused(tab, BODY).await?;
    move_over(tab, PLAIN).await?;

    tab.press("Escape").await?;
    hidden(tab).await?;
    focused(tab, BODY).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-describedby') === null && {} === null",
        projected(PLAIN),
        projected(PLAIN_POPUP)
    ))
    .await?;
    advance(tab, 1800).await?;
    hidden(tab).await?;
    move_over(tab, BODY).await?;
    move_over(tab, PLAIN).await?;
    advance(tab, 2299).await?;
    hidden(tab).await?;
    advance(tab, 2300).await?;
    shown(tab, PLAIN).await?;
    focused(tab, BODY).await?;
    move_over(tab, BODY).await?;
    advance(tab, 3100).await?;
    shown(tab, PLAIN).await?;
    move_over(tab, PLAIN_POPUP).await?;
    advance(tab, 4000).await?;
    shown(tab, PLAIN).await?;
    move_over(tab, BODY).await?;
    advance(tab, 5499).await?;
    shown(tab, PLAIN).await?;
    advance(tab, 5500).await?;
    hidden(tab).await?;
    tab.eval("delete performance.now").await?;
    Ok(json!({"owner":anchor.b,"popup":tip,"gap_probe_y":middle,
        "threshold_ms":500,"hover_exit_ms":1500,"reentry_cancels_exit":true,
        "description":description,"dismissed_without_focus_change":true}))
}

async fn rich(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M70",
        "rich tooltip has a nonmodal action, returns focus, and leaves outside actions live",
    );
    focus(tab, RICH).await?;
    shown(tab, RICH).await?;
    let popup = position(tab, RICH, RICH_POPUP, "above").await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('role') === 'dialog' && {}?.getAttribute('aria-label') === '分享設定'
            && {}?.getAttribute('aria-modal') !== 'true' && {} !== null
            && {}?.getAttribute('aria-expanded') === 'true'",
        projected(RICH_POPUP),
        projected(RICH_POPUP),
        projected(RICH_POPUP),
        projected(BODY),
        projected(RICH)
    ))
    .await?;
    focused(tab, RICH).await?;
    tab.press("Tab").await?;
    focused(tab, ACTION).await?;
    shown(tab, RICH).await?;
    capture(env, tab, "rich-action-focused").await?;
    let before = tooltip(tab).await?;
    let actions = before["actions"].as_u64().context("rich action count")?;
    tab.press("Enter").await?;
    ready(tab, &format!("!d.shown && d.actions === {}", actions + 1)).await?;
    focused(tab, RICH).await?;

    tab.press("Enter").await?;
    shown(tab, RICH).await?;
    tab.press("Tab").await?;
    focused(tab, ACTION).await?;
    tab.press("Escape").await?;
    hidden(tab).await?;
    focused(tab, RICH).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-expanded') === 'false'",
        projected(RICH)
    ))
    .await?;

    tab.press("Enter").await?;
    shown(tab, RICH).await?;
    let body_actions = before["body_actions"]
        .as_u64()
        .context("outside action count")?;
    click(tab, BODY).await?;
    ready(
        tab,
        &format!("!d.shown && d.body_actions === {}", body_actions + 1),
    )
    .await?;
    check_eq!(
        tooltip(tab).await?["actions"],
        json!(actions + 1),
        "outside click does not trigger the tooltip action"
    );
    select(tab, "tooltip-demo-top", "d.top").await?;
    focus(tab, RICH).await?;
    shown(tab, RICH).await?;
    let below = position(tab, RICH, RICH_POPUP, "below").await?;
    let title = bounds(tab, &format!("{RICH_POPUP}-title")).await?;
    let action_label = bounds(tab, &format!("{ACTION}-label")).await?;
    check!(
        near(action_label[0], title[0]),
        "the LTR rich action label starts in line with the title"
    );
    capture(env, tab, "rich-below").await?;
    tab.press("Escape").await?;
    hidden(tab).await?;
    Ok(
        json!({"popup":popup,"below":below,"body_actions":body_actions+1,"actions":actions+1,
        "focus_restored_to":RICH}),
    )
}

async fn surface_pixel(
    env: &Env,
    tab: &Tab,
    name: &str,
    tip: Rect,
    field: &str,
) -> Result<[u8; 3]> {
    capture(env, tab, name).await?;
    let file = File::open(env.artifact(&format!("material-tooltip-{name}.png")))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().context("PNG buffer size")?];
    let frame = reader.next_frame(&mut pixels)?;
    let channels = match frame.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => bail!("unexpected Chrome PNG color type {other:?}"),
    };
    let width = tab
        .eval("innerWidth")
        .await?
        .as_f64()
        .context("window width")?;
    let scale = f64::from(frame.width) / width;
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    let x = ((canvas_x + tip[0] + tip[2] / 2.) * scale).floor() as usize;
    let y = ((canvas_y + tip[1] + 2.) * scale).floor() as usize;
    check!(
        x < frame.width as usize && y < frame.height as usize,
        "tooltip paint probe fits the PNG"
    );
    let offset = y * frame.line_size + x * channels;
    let pixel: [u8; 3] = pixels[offset..offset + 3].try_into()?;
    let [r, g, b, _]: [u8; 4] = serde_json::from_value(tooltip(tab).await?[field].clone())?;
    let distance = pixel
        .into_iter()
        .zip([r, g, b])
        .map(|(actual, expected)| u16::from(actual.abs_diff(expected)))
        .sum::<u16>();
    check!(
        distance <= 8,
        "WebGPU paints {field}: {pixel:?}, expected {:?}",
        [r, g, b]
    );
    Ok(pixel)
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M71",
        "dark 320 dp RTL tooltips flip at the top, clamp at both edges, and wrap text at 200%",
    );
    select(tab, "tooltip-demo-scale", "d.text_scale === 2").await?;
    select(tab, "tooltip-demo-rtl", "d.rtl").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    // Capture the surrounding controls after the short dark-theme transition.
    tokio::time::sleep(Duration::from_millis(250)).await;
    select(tab, "tooltip-demo-top", "d.top").await?;
    resize(tab, 320, 580).await?;
    let mut edges = Vec::new();
    for edge in ["start", "end"] {
        click(tab, &format!("tooltip-demo-{edge}")).await?;
        tab.settle().await?;
        focus(tab, PLAIN).await?;
        shown(tab, PLAIN).await?;
        let tip = position(tab, PLAIN, PLAIN_POPUP, "below").await?;
        let anchor = bounds(tab, PLAIN).await?;
        let rich_anchor = bounds(tab, RICH).await?;
        check!(
            if edge == "start" {
                near(anchor[0] + anchor[2], 312.)
            } else {
                near(rich_anchor[0], 8.)
            },
            "RTL logical {edge} puts the trigger row against its physical edge"
        );
        if edge == "start" {
            check!(
                near(tip[0] + tip[2], 320.),
                "plain tip clamps against the right edge"
            );
        }
        let text_id = format!("{PLAIN_POPUP}-text");
        let export = dom(tab).await?;
        let text_node = find_node(&export, &text_id)?;
        check_eq!(
            text_node["text"],
            json!(DESCRIPTION),
            "localized tooltip text"
        );
        let line = text_node["style"]["line_height"]
            .as_f64()
            .context("tooltip line height")?
            * 2.;
        let text = bounds(tab, &text_id).await?;
        check!(
            contains(tip, text) && text[3] >= 2. * line - 0.75,
            "200% tooltip text wraps inside its measured bubble"
        );
        let caret = bounds(tab, &format!("{PLAIN_POPUP}-caret")).await?;
        check!(
            near(caret[1] + caret[3], tip[1]),
            "flipped caret points up from the tooltip"
        );
        let color = surface_pixel(
            env,
            tab,
            &format!("compact-dark-rtl-{edge}"),
            tip,
            "plain_surface",
        )
        .await?;
        edges.push(
            json!({"edge":edge,"anchor":anchor,"tip":tip,"text":text,"caret":caret,"color":color}),
        );
        tab.press("Escape").await?;
        hidden(tab).await?;
    }

    select(tab, "tooltip-demo-caret", "!d.caret").await?;
    focus(tab, RICH).await?;
    shown(tab, RICH).await?;
    let popup = position(tab, RICH, RICH_POPUP, "below").await?;
    check!(near(popup[0], 0.), "rich tip clamps against the left edge");
    let text = bounds(tab, &format!("{RICH_POPUP}-text")).await?;
    let title = bounds(tab, &format!("{RICH_POPUP}-title")).await?;
    let action = bounds(tab, ACTION).await?;
    let action_label = bounds(tab, &format!("{ACTION}-label")).await?;
    check!(
        near(action_label[0] + action_label[2], title[0] + title[2]),
        "the RTL rich action label starts in line with the title"
    );
    check!(
        [text, title, action]
            .into_iter()
            .all(|bounds| contains(popup, bounds)),
        "compact rich popup keeps its title, text and action in view"
    );
    check!(
        find_node(&dom(tab).await?, &format!("{RICH_POPUP}-caret")).is_err(),
        "caret switch removes the visual pointer"
    );
    let color = surface_pixel(env, tab, "compact-dark-rich", popup, "rich_surface").await?;
    tab.press("Escape").await?;
    hidden(tab).await?;
    Ok(
        json!({"edges":edges,"rich":{"bounds":popup,"text":text,"title":title,"action":action,"color":color}}),
    )
}

async fn touch(tab: &Tab, kind: &str, point: Option<(f64, f64)>) -> Result<()> {
    let points = point.map_or_else(|| json!([]), |(x, y)| json!([{"x":x,"y":y,"id":1}]));
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":kind,"touchPoints":points}),
    )
    .await?;
    tab.settle().await
}

async fn touch_journey(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M72",
        "trusted touch tap, long press, cancellation, and moved contact have distinct actions",
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.eval(
        "(() => {
        window.tooltipTouchEvents = [];
        for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
            document.addEventListener(kind, event => {
                if (event.target?.id === 'surface' && event.pointerType === 'touch') {
                    window.tooltipTouchEvents.push({kind, trusted:event.isTrusted});
                }
            }, {capture:true,passive:true});
        }
    })()",
    )
    .await?;
    pin_clock(tab).await?;
    let anchor = point(tab, PLAIN).await?;
    let start = Some((anchor.x, anchor.y));
    let away = Some((anchor.x - anchor.b[2] / 2. - 24., anchor.y));
    let before = tooltip(tab).await?["copies"]
        .as_u64()
        .context("copy count")?;

    touch(tab, "touchStart", start).await?;
    advance(tab, 100).await?;
    hidden(tab).await?;
    touch(tab, "touchEnd", None).await?;
    ready(tab, &format!("d.copies === {}", before + 1)).await?;
    hidden(tab).await?;
    focus(tab, BODY).await?;

    advance(tab, 1000).await?;
    touch(tab, "touchStart", start).await?;
    advance(tab, 1499).await?;
    hidden(tab).await?;
    advance(tab, 1500).await?;
    shown(tab, PLAIN).await?;
    capture(env, tab, "touch-held").await?;
    touch(tab, "touchEnd", None).await?;
    shown(tab, PLAIN).await?;
    check_eq!(
        tooltip(tab).await?["copies"],
        json!(before + 1),
        "long press consumes the underlying copy action"
    );
    advance(tab, 2999).await?;
    shown(tab, PLAIN).await?;
    advance(tab, 3000).await?;
    hidden(tab).await?;
    focus(tab, BODY).await?;

    advance(tab, 4000).await?;
    touch(tab, "touchStart", start).await?;
    advance(tab, 4500).await?;
    shown(tab, PLAIN).await?;
    touch(tab, "touchCancel", None).await?;
    hidden(tab).await?;
    check_eq!(
        tooltip(tab).await?["copies"],
        json!(before + 1),
        "canceled long press does not copy"
    );
    focus(tab, BODY).await?;

    advance(tab, 5000).await?;
    touch(tab, "touchStart", start).await?;
    advance(tab, 5100).await?;
    touch(tab, "touchMove", away).await?;
    advance(tab, 5600).await?;
    hidden(tab).await?;
    touch(tab, "touchEnd", None).await?;
    hidden(tab).await?;
    check_eq!(
        tooltip(tab).await?["copies"],
        json!(before + 1),
        "off-anchor contact neither opens nor copies"
    );

    let events = tab.eval("window.tooltipTouchEvents").await?;
    let observed = events.as_array().context("trusted Chrome touch events")?;
    for kind in ["pointerdown", "pointermove", "pointerup", "pointercancel"] {
        check!(
            observed
                .iter()
                .any(|event| event["kind"] == kind && event["trusted"] == true),
            "Chrome delivered trusted touch {kind}"
        );
    }
    tab.eval("delete performance.now").await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    Ok(json!({"copies":before+1,"hold_ms":500,"visible_after_release_ms":1500,"events":events}))
}

async fn start_gallery(tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    click(tab, "tooltip-demo-show").await?;
    hidden(tab).await
}

async fn journey(env: &Env, chrome: &Chrome, url: &str, tab: &Tab) -> Result<()> {
    start_gallery(tab).await?;
    let plain = plain(env, tab).await?;
    // Start the interactive scenario with a fresh browser clock and runtime.
    tab.goto(url).await?;
    start_gallery(tab).await?;
    let rich = rich(env, tab).await?;
    let compact = compact(env, tab).await?;
    tab.goto(url).await?;
    start_gallery(tab).await?;
    let touch = touch_journey(env, tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "tooltip page errors: {errors:?}");
    env.write_json(
        "browser-material-tooltip.json",
        &json!({
            "browser":chrome.version,"plain":plain,"rich":rich,"compact":compact,
            "touch":touch,"errors":errors,
        }),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    motion_preference(&tab, true).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, url, &tab).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-tooltip-failure.json", &dump);
        let _ = capture(env, &tab, "failure").await;
    }
    result
}

async fn motion_preference(tab: &Tab, reduced: bool) -> Result<()> {
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion",
            "value":if reduced {"reduce"} else {"no-preference"}}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "matchMedia('(prefers-reduced-motion: reduce)').matches === {reduced}"
    ))
    .await
}

async fn motion_png(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    capture(env, tab, name).await?;
    Raster::read(tab, env.artifact(&format!("material-tooltip-{name}.png"))).await
}

fn span_changed(before: &Raster, after: &Raster, [x, y, width, height]: Rect) -> Result<usize> {
    let row = y + height / 2.;
    let mut changed = 0;
    for at in 0..width.floor() as u32 {
        let x = x + f64::from(at) + 0.5;
        let baseline = before.sample(x, row)?;
        let current = after.sample(x, row)?;
        if baseline
            .into_iter()
            .zip(current)
            .any(|(a, b)| a.abs_diff(b) > 4)
        {
            changed += 1;
        }
    }
    Ok(changed)
}

async fn simple_motion(env: &Env, tab: &Tab) -> Result<Value> {
    focus(tab, BODY).await?;
    pin_clock(tab).await?;
    let baseline = motion_png(env, tab, "motion-baseline").await?;
    move_over(tab, PLAIN).await?;
    advance(tab, 499).await?;
    hidden(tab).await?;
    advance(tab, 500).await?;
    shown(tab, PLAIN).await?;
    ready(
        tab,
        &format!("d.motion_target_open && d.motion_owner === {}", js(PLAIN)),
    )
    .await?;
    let root_id = tab.eval(&format!("{}?.id", projected(PLAIN_POPUP))).await?;
    check!(
        root_id.is_string(),
        "the entering tooltip has a real AX identity"
    );
    advance(tab, 535).await?;
    ready(tab, "d.motion_scale > 0.8 && d.motion_scale < 1 && d.motion_opacity > 0 && d.motion_opacity < 1").await?;
    let entering = tooltip(tab).await?;
    let area = position(tab, PLAIN, PLAIN_POPUP, "above").await?;
    let canvas = tab.canvas_box().await?;
    let entry = motion_png(env, tab, "motion-plain-entering").await?;
    let entered_span = span_changed(&baseline, &entry, area)?;
    description(tab).await?;
    advance(tab, 1000).await?;
    ready(tab, "d.motion_scale === 1 && d.motion_opacity === 1").await?;
    check_eq!(
        bounds(tab, PLAIN_POPUP).await?,
        area,
        "paint motion preserves layout bounds"
    );
    check_eq!(
        tab.eval(&format!("{}?.id", projected(PLAIN_POPUP))).await?,
        root_id,
        "paint frames preserve the AX tooltip identity"
    );
    let visible_count = tab
        .eval("document.querySelectorAll('#surface-accessibility [role=tooltip]').length")
        .await?;
    check_eq!(
        visible_count,
        1,
        "one tooltip describes the control through the entrance"
    );
    focused(tab, BODY).await?;
    let shown = motion_png(env, tab, "motion-plain-shown").await?;
    let shown_span = span_changed(&baseline, &shown, area)?;
    check!(
        entered_span > 8 && entered_span < shown_span,
        "the original WebGPU entry shows a shorter painted tooltip than the end"
    );
    tab.press("Escape").await?;
    hidden(tab).await?;
    ready(
        tab,
        &format!("d.exiting && d.retiring_owner === {}", js(PLAIN)),
    )
    .await?;
    tab.wait_for(&format!(
        "{} === null && {}?.getAttribute('aria-describedby') === null",
        projected(PLAIN_POPUP),
        projected(PLAIN)
    ))
    .await?;
    focused(tab, BODY).await?;
    advance(tab, 1035).await?;
    ready(
        tab,
        "d.exiting && d.motion_opacity > 0 && d.motion_opacity < 1",
    )
    .await?;
    let fading = tooltip(tab).await?;
    let leaving = motion_png(env, tab, "motion-plain-leaving").await?;
    let leaving_span = span_changed(&baseline, &leaving, area)?;
    check!(
        leaving_span > 8,
        "retiring paint is visible after its accessible relationship leaves"
    );
    advance(tab, 1500).await?;
    ready(tab, "!d.exiting && d.motion_owner === null").await?;
    let cleared = motion_png(env, tab, "motion-plain-cleared").await?;
    let cleared_span = span_changed(&baseline, &cleared, area)?;
    check_eq!(cleared_span, 0, "no tooltip pixels remain at the end");
    Ok(
        json!({"area":area,"canvas":canvas,"entry":entering,"retired":fading,"stable_ax_id":root_id,
        "changed_spans":{"entering":entered_span,"shown":shown_span,"leaving":leaving_span,"cleared":cleared_span},
        "screenshots":{"baseline":"material-tooltip-motion-baseline.png",
            "entering":"material-tooltip-motion-plain-entering.png","shown":"material-tooltip-motion-plain-shown.png",
            "leaving":"material-tooltip-motion-plain-leaving.png","cleared":"material-tooltip-motion-plain-cleared.png"}}),
    )
}

async fn rich_motion(tab: &Tab) -> Result<Value> {
    move_over(tab, BODY).await?;
    focus(tab, RICH).await?;
    shown(tab, RICH).await?;
    advance(tab, 2050).await?;
    ready(tab, "d.motion_opacity === 1").await?;
    let popup = position(tab, RICH, RICH_POPUP, "above").await?;
    tab.press("Tab").await?;
    focused(tab, ACTION).await?;
    tab.press("Escape").await?;
    hidden(tab).await?;
    focused(tab, RICH).await?;
    tab.wait_for(&format!(
        "{} === null && {} === null",
        projected(ACTION),
        projected(RICH_POPUP)
    ))
    .await?;
    advance(tab, 2085).await?;
    ready(
        tab,
        "d.exiting && d.motion_opacity > 0 && d.motion_opacity < 1",
    )
    .await?;
    let closing = tooltip(tab).await?;
    tab.press("Enter").await?;
    shown(tab, RICH).await?;
    let reopened = tooltip(tab).await?;
    let opacity = |state: &Value| state["motion_opacity"].as_f64().unwrap_or_default();
    check!(
        opacity(&reopened) > 0. && (opacity(&reopened) - opacity(&closing)).abs() < 0.05,
        "reopening reverses from the sampled closing frame"
    );
    check_eq!(
        reopened["motion_owner"],
        json!(RICH),
        "only the rich tooltip owns this motion"
    );
    advance(tab, 2160).await?;
    let updated = tooltip(tab).await?;
    check!(
        opacity(&updated) > opacity(&reopened),
        "the reopened tooltip moves back toward opacity"
    );
    check_eq!(
        bounds(tab, RICH_POPUP).await?,
        popup,
        "reversal keeps the measured popup"
    );
    check_eq!(
        tab.eval("document.querySelectorAll('#surface-accessibility [role=dialog]').length")
            .await?,
        1,
        "one named dialog remains through the visual reversal"
    );
    focused(tab, RICH).await?;
    Ok(
        json!({"popup":popup,"closing":closing,"reopened":reopened,"updated":updated,"focus_restored_to":RICH}),
    )
}

async fn compact_reduced(env: &Env, tab: &Tab) -> Result<Value> {
    select(tab, "tooltip-demo-scale", "d.text_scale === 2").await?;
    select(tab, "tooltip-demo-rtl", "d.rtl").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    select(tab, "tooltip-demo-top", "d.top").await?;
    resize(tab, 320, 580).await?;
    pin_clock(tab).await?;
    focus(tab, RICH).await?;
    shown(tab, RICH).await?;
    advance(tab, 35).await?;
    ready(tab, "d.motion_opacity > 0 && d.motion_opacity < 1").await?;
    motion_preference(tab, true).await?;
    ready(tab, "d.motion_scale === 1 && d.motion_opacity === 1").await?;
    let popup = position(tab, RICH, RICH_POPUP, "below").await?;
    let original =
        surface_pixel(env, tab, "motion-dark-rtl-reduced", popup, "rich_surface").await?;
    let canvas = tab.canvas_box().await?;
    tab.press("Tab").await?;
    focused(tab, ACTION).await?;
    tab.press("Escape").await?;
    hidden(tab).await?;
    ready(
        tab,
        "!d.exiting && d.motion_owner === null && d.motion_opacity === 0",
    )
    .await?;
    focused(tab, RICH).await?;
    tab.wait_for(&format!("{} === null", projected(RICH_POPUP)))
        .await?;
    Ok(
        json!({"viewport":[320,580],"canvas":canvas,"popup":popup,"surface":original,
              "screenshot":"material-tooltip-motion-dark-rtl-reduced.png",
              "focus_restored_to":RICH,"snapped":true}),
    )
}

pub(super) async fn run_motion(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    motion_preference(&tab, false).await?;
    tab.goto(url).await?;
    start_gallery(&tab).await?;
    step(
        MOTION_STEPS[0],
        "plain and rich tooltip scale and fade while exit retires help and focus immediately",
    );
    let plain = simple_motion(env, &tab)
        .await
        .context("M399 plain motion")?;
    let rich = rich_motion(&tab).await.context("M399 rich motion")?;
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "Tooltip motion page has no errors: {errors:?}"
    );

    let compact = chrome.page(960, 804, 2.).await?;
    motion_preference(&compact, false).await?;
    compact.goto(url).await?;
    start_gallery(&compact).await?;
    step(
        MOTION_STEPS[1],
        "dark 320 dp RTL at 200% text snaps the measured rich tooltip with Reduce Motion",
    );
    let reduced = compact_reduced(env, &compact).await.context("M400")?;
    let errors = compact.errors();
    check!(
        errors.is_empty(),
        "Reduced Motion page has no errors: {errors:?}"
    );
    env.write_json(
        "browser-material-tooltip-motion.json",
        &json!({"browser":chrome.version,"steps":MOTION_STEPS,
                           "plain":plain,"rich":rich,"reduced":reduced,"errors":errors}),
    )
}

async fn persistent_open(tab: &Tab) -> Result<()> {
    focus(tab, RICH).await?;
    tab.press("Enter").await?;
    ready(
        tab,
        &format!("d.shown && d.active === {} && d.persistent", js(RICH)),
    )
    .await?;
    shown(tab, RICH).await
}

async fn nonmodal_ax(tab: &Tab, side: &str) -> Result<(Rect, Value)> {
    tab.wait_for(&format!(
        "{}?.getAttribute('role') === 'dialog' && {}?.getAttribute('aria-label') === '分享設定'
            && {}?.getAttribute('aria-modal') !== 'true' && {}?.getAttribute('aria-expanded') === 'true'
            && {} !== null",
        projected(RICH_POPUP),
        projected(RICH_POPUP),
        projected(RICH_POPUP),
        projected(RICH),
        projected(ACTION),
    ))
    .await?;
    let popup = position(tab, RICH, RICH_POPUP, side).await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let dialog = tree["nodes"]
        .as_array()
        .and_then(|nodes| {
            nodes.iter().find(|node| {
                node["ignored"] == false
                    && node["role"]["value"] == "dialog"
                    && node["name"]["value"] == "分享設定"
            })
        })
        .context("Chrome exposes the rich tooltip as a named dialog")?;
    check!(
        !dialog["properties"].as_array().is_some_and(|properties| {
            properties
                .iter()
                .any(|property| property["name"] == "modal" && property["value"]["value"] == true)
        }),
        "the rich tooltip is nonmodal in Chrome's accessibility tree"
    );
    Ok((popup, dialog.clone()))
}

async fn blank_surface_point(tab: &Tab) -> Result<(f64, f64)> {
    let export = dom(tab).await?;
    let ids = export["dom"]["nodes"]
        .as_array()
        .context("exported Material Gallery nodes")?
        .iter()
        .filter(|node| matches!(node["role"].as_str(), Some("Button" | "Switch" | "Dialog")))
        .filter_map(|node| node["stable_id"].as_str())
        .collect::<Vec<_>>();
    let ids = serde_json::to_string(&ids)?;
    let point = tab
        .eval(&format!(
            "(() => {{
                const canvas = document.querySelector('canvas').getBoundingClientRect();
                const ids = {ids};
                const bounds = ids.map(id => window.gallery.control_bounds(id))
                    .filter(b => b?.length === 4 && b[2] > 0 && b[3] > 0);
                const candidates = [
                    [4, 4], [canvas.width - 4, 4], [4, canvas.height - 4],
                    [canvas.width - 4, canvas.height - 4],
                    [canvas.width - 4, canvas.height / 2], [4, canvas.height / 2],
                    [canvas.width / 2, canvas.height - 4]
                ];
                const blank = candidates.find(([x,y]) => !bounds.some(([a,b,w,h]) =>
                    x >= a && x <= a+w && y >= b && y <= b+h));
                return blank ? [canvas.x + blank[0], canvas.y + blank[1]] : null;
            }})()"
        ))
        .await?;
    let values = point
        .as_array()
        .context("a blank point outside every exported Gallery control")?;
    Ok((
        values[0].as_f64().context("blank x coordinate")?,
        values[1].as_f64().context("blank y coordinate")?,
    ))
}

async fn persistent_wide(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    start_gallery(&tab).await?;
    if state(&tab).await?["dark"] == true {
        click(&tab, "theme").await?;
        until(&tab, "!s.dark").await?;
    }
    select(&tab, "tooltip-demo-persistent", "d.persistent_mode").await?;
    pin_clock(&tab).await?;
    step(
        PERSISTENCE_STEPS[0],
        "persistent rich tooltip survives idle, focus and hover departure, while outside mouse, Escape and action remain live",
    );
    move_over(&tab, RICH).await?;
    advance(&tab, 600).await?;
    hidden(&tab).await?;
    move_over(&tab, BODY).await?;
    focus(&tab, RICH).await?;
    hidden(&tab).await?;
    persistent_open(&tab).await?;
    advance(&tab, 1_000).await?;
    ready(&tab, "d.motion_opacity >= 0.999 && d.motion_scale >= 0.999").await?;
    let (popup, ax_dialog) = nonmodal_ax(&tab, "above").await?;
    let pixel = surface_pixel(env, &tab, "persistent-wide-open", popup, "rich_surface").await?;
    let before = tooltip(&tab).await?;
    let before_actions = before["actions"].as_u64().context("action count")?;
    let before_body = before["body_actions"]
        .as_u64()
        .context("outside action count")?;

    tab.press("Tab").await?;
    focused(&tab, ACTION).await?;
    shown(&tab, RICH).await?;
    tab.press("Tab").await?;
    tab.wait_for(&format!(
        "!{}.contains(document.activeElement)",
        projected(RICH_POPUP)
    ))
    .await?;
    move_over(&tab, BODY).await?;
    advance(&tab, 11_000).await?;
    ready(
        &tab,
        &format!("d.shown && d.persistent && d.active === {}", js(RICH)),
    )
    .await?;
    let idle_pixel = surface_pixel(
        env,
        &tab,
        "persistent-wide-after-idle",
        popup,
        "rich_surface",
    )
    .await?;
    check_eq!(
        tooltip(&tab).await?["actions"],
        json!(before_actions),
        "focus, hover and elapsed time do not activate the rich action"
    );

    focus(&tab, BODY)
        .await
        .context("focus outside before Escape")?;
    tab.press("Escape").await?;
    hidden(&tab).await?;
    focused(&tab, BODY)
        .await
        .context("Escape preserves outside keyboard focus")?;

    persistent_open(&tab).await?;
    tab.press("Tab").await?;
    focused(&tab, ACTION).await?;
    tab.press("Escape").await?;
    hidden(&tab).await?;
    focused(&tab, RICH).await?;

    persistent_open(&tab).await?;
    tab.press("Tab").await?;
    focused(&tab, ACTION).await?;
    tab.press("Enter").await?;
    ready(
        &tab,
        &format!(
            "!d.shown && !d.persistent && d.actions === {}",
            before_actions + 1
        ),
    )
    .await?;
    focused(&tab, RICH).await?;

    persistent_open(&tab).await?;
    let (body_x, body_y) = {
        let body = point(&tab, BODY).await?;
        (body.x, body.y)
    };
    tab.click(body_x, body_y).await?;
    ready(
        &tab,
        &format!(
            "!d.shown && !d.persistent && d.body_actions === {}",
            before_body + 1
        ),
    )
    .await?;
    until(&tab, &format!("s.focused === {}", js(BODY)))
        .await
        .context("outside pointer press focuses Body in the Surface runtime")?;
    check_eq!(
        tooltip(&tab).await?["actions"],
        json!(before_actions + 1),
        "outside Body click does not activate the rich action"
    );

    persistent_open(&tab).await?;
    let (blank_x, blank_y) = blank_surface_point(&tab).await?;
    tab.click(blank_x, blank_y).await?;
    hidden(&tab).await?;
    check_eq!(
        tooltip(&tab).await?["body_actions"],
        json!(before_body + 1),
        "blank outside mouse press dismisses without activating Body"
    );
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "persistent wide page has no errors: {errors:?}"
    );
    Ok(json!({
        "profile":{"viewport":[960,760],"dark":false,"rtl":false,"text_scale":1},
        "popup":popup,"ax_dialog":ax_dialog,"surface_pixel":pixel,"after_idle_pixel":idle_pixel,
        "idle_ms":10_000,"outside_focus_allowed":true,"outside_escape_focus":BODY,
        "escape_focus_restored_to":RICH,
        "action_focus_restored_to":RICH,"body_actions_after_mouse":before_body+1,
        "actions_after_action":before_actions+1,"blank_mouse":[blank_x,blank_y],
        "screenshots":["material-tooltip-persistent-wide-open.png","material-tooltip-persistent-wide-after-idle.png"],
        "errors":errors
    }))
}

async fn persistent_compact(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    start_gallery(&tab).await?;
    if tooltip(&tab).await?["text_scale"] != 2 {
        select(&tab, "tooltip-demo-scale", "d.text_scale === 2").await?;
    }
    if tooltip(&tab).await?["rtl"] != true {
        select(&tab, "tooltip-demo-rtl", "d.rtl").await?;
    }
    if state(&tab).await?["dark"] != true {
        click(&tab, "theme").await?;
        until(&tab, "s.dark").await?;
    }
    if tooltip(&tab).await?["top"] != true {
        select(&tab, "tooltip-demo-top", "d.top").await?;
    }
    if tooltip(&tab).await?["caret"] != false {
        select(&tab, "tooltip-demo-caret", "!d.caret").await?;
    }
    resize(&tab, 320, 580).await?;
    select(&tab, "tooltip-demo-persistent", "d.persistent_mode").await?;
    pin_clock(&tab).await?;
    step(
        PERSISTENCE_STEPS[1],
        "compact dark RTL 200% persistent tooltip dismisses on trusted outside touch and leaves the underlying actions live",
    );
    persistent_open(&tab)
        .await
        .context("open at the top of the 320 × 580 viewport")?;
    advance(&tab, 1_000).await?;
    ready(&tab, "d.motion_opacity >= 0.999 && d.motion_scale >= 0.999").await?;
    let (popup, ax_dialog) = nonmodal_ax(&tab, "below").await?;
    let export = dom(&tab).await?;
    check!(
        find_node(&export, &format!("{RICH_POPUP}-caret")).is_err(),
        "disabled caret is absent from the compact rich popup"
    );
    let text = bounds(&tab, &format!("{RICH_POPUP}-text")).await?;
    let title = bounds(&tab, &format!("{RICH_POPUP}-title")).await?;
    let action = bounds(&tab, ACTION).await?;
    check!(
        [text, title, action]
            .into_iter()
            .all(|item| contains(popup, item)),
        "flipped compact popup keeps its title, text and action in view"
    );
    let pixel = surface_pixel(
        env,
        &tab,
        "persistent-compact-dark-rtl",
        popup,
        "rich_surface",
    )
    .await?;
    let before = tooltip(&tab).await?;
    let before_actions = before["actions"].as_u64().context("action count")?;
    let before_body = before["body_actions"]
        .as_u64()
        .context("outside action count")?;
    let (blank_x, blank_y) = blank_surface_point(&tab).await?;

    tab.press("Tab").await?;
    focused(&tab, ACTION).await?;
    tab.press("Tab").await?;
    tab.wait_for(&format!(
        "!{}.contains(document.activeElement)",
        projected(RICH_POPUP)
    ))
    .await?;
    move_over(&tab, BODY).await?;
    advance(&tab, 11_000).await?;
    ready(
        &tab,
        &format!("d.shown && d.persistent && d.active === {}", js(RICH)),
    )
    .await?;

    tab.eval(
        "(() => {
            window.tooltipPersistentEvents = [];
            for (const kind of ['pointerdown','pointerup']) {
                document.addEventListener(kind, event => {
                    if (event.pointerType === 'touch') window.tooltipPersistentEvents.push({
                        kind, trusted:event.isTrusted, target:event.target?.id,
                        x:event.clientX, y:event.clientY
                    });
                }, {capture:true,passive:true});
            }
        })()",
    )
    .await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    touch(&tab, "touchStart", Some((blank_x, blank_y))).await?;
    touch(&tab, "touchEnd", None).await?;
    ready(
        &tab,
        &format!(
            "!d.shown && !d.persistent && d.body_actions === {}",
            before_body
        ),
    )
    .await?;
    resize(&tab, 320, 760).await?;
    focus(&tab, "tooltip-demo-bottom").await?;
    tab.press("Enter").await?;
    ready(&tab, "!d.top").await?;
    persistent_open(&tab)
        .await
        .context("open at the bottom of the 320 × 760 viewport")?;
    let [tip_x, tip_y, tip_w, tip_h] = position(&tab, RICH, RICH_POPUP, "above").await?;
    let body = point(&tab, BODY).await?;
    let (local_x, local_y) = (body.x - body.canvas[0], body.y - body.canvas[1]);
    check!(
        local_x < tip_x || local_x >= tip_x + tip_w || local_y < tip_y || local_y >= tip_y + tip_h,
        "the compact Body touch point is outside the open tooltip"
    );
    let (body_x, body_y) = (body.x, body.y);
    touch(&tab, "touchStart", Some((body_x, body_y))).await?;
    touch(&tab, "touchEnd", None).await?;
    ready(
        &tab,
        &format!(
            "!d.shown && !d.persistent && d.body_actions === {}",
            before_body + 1
        ),
    )
    .await?;
    check_eq!(
        tooltip(&tab).await?["actions"],
        json!(before_actions),
        "outside Body touch does not activate the rich action"
    );
    let owner = point(&tab, RICH).await?;
    let contact = Some((owner.x, owner.y));
    touch(&tab, "touchStart", contact).await?;
    advance(&tab, 11_499).await?;
    hidden(&tab).await?;
    advance(&tab, 11_500).await?;
    hidden(&tab).await?;
    advance(&tab, 12_200).await?;
    touch(&tab, "touchEnd", None).await?;
    hidden(&tab)
        .await
        .context("long press release stays closed")?;

    advance(&tab, 12_500).await?;
    touch(&tab, "touchStart", contact).await?;
    advance(&tab, 12_590).await?;
    touch(&tab, "touchEnd", None).await?;
    ready(&tab, "d.shown && d.persistent").await?;
    tab.press("Escape").await?;
    hidden(&tab).await?;
    let touch_events = tab.eval("window.tooltipPersistentEvents").await?;
    let observed = touch_events
        .as_array()
        .context("trusted persistent touch records")?;
    check!(
        observed
            .iter()
            .filter(|event| event["kind"] == "pointerdown" && event["trusted"] == true)
            .count()
            >= 4
            && observed
                .iter()
                .filter(|event| event["kind"] == "pointerup" && event["trusted"] == true)
                .count()
                >= 4,
        "outside taps, the owner hold and the short owner tap deliver trusted pointer events"
    );

    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    persistent_open(&tab)
        .await
        .context("reopen after the compact Body touch")?;
    tab.press("Escape").await?;
    hidden(&tab).await?;
    focused(&tab, RICH).await?;
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "persistent compact page has no errors: {errors:?}"
    );
    Ok(json!({
        "profile":{"viewport":[320,580],"dark":true,"rtl":true,"text_scale":2,"side":"below","caret":false},
        "popup":popup,"text":text,"title":title,"action":action,"ax_dialog":ax_dialog,"surface_pixel":pixel,
        "blank_touch":[blank_x,blank_y],"body_touch_viewport":[320,760],"trusted_touch_events":touch_events,
        "body_actions_after_touch":before_body+1,
        "actions_unchanged":before_actions,"escape_focus_restored_to":RICH,
        "screenshots":["material-tooltip-persistent-compact-dark-rtl.png"],"errors":errors
    }))
}

pub(super) async fn run_persistence(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let wide = persistent_wide(env, chrome, url)
        .await
        .context("M460 wide light persistence")?;
    let compact = persistent_compact(env, chrome, url)
        .await
        .context("M461 compact dark RTL persistence")?;
    env.write_json(
        "browser-material-tooltip-persistence.json",
        &json!({"browser":chrome.version,"steps":PERSISTENCE_STEPS,
                "wide_light":wide,"compact_dark_rtl":compact}),
    )
}
