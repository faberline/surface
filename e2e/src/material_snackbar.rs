//! Snackbar behavior through the real Gallery, Chrome input and WebGPU.

use super::material_web_contrast_png::{CanvasPng, Rgb};
use super::{click, point, state, until, Point};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};
use anyhow::{Context, Result};
use serde_json::{json, Value};

const SHOW_TEXT: &str = "snackbar-show-text";
const SHOW_UNDO: &str = "snackbar-show-undo";
const SHOW_LONG: &str = "snackbar-show-long";
const TEXT_MESSAGE: &str = "變更已儲存";
const UNDO_MESSAGE: &str = "專案已移到封存";
const LONG_MESSAGE: &str = "已將跨部門協作專案移到另一個工作區。你可以復原這項變更。";
const LIVE: &str = "document.querySelector('#surface-accessibility > [aria-live=polite]')";
pub(super) const MOTION_STEPS: [&str; 2] = ["M392", "M393"];

async fn visible_click(tab: &Tab, id: &str) -> Result<()> {
    let p = point(tab, id).await?;
    if p.b[1] < 0. || p.b[1] + p.b[3] > p.canvas[3] {
        let scale = tab.eval("devicePixelRatio").await?;
        tab.mouse_move(p.canvas[0] + 10., p.canvas[1] + 26.).await?;
        tab.wheel(0., (p.b[1] - 32.) * scale.as_f64().context("pixel ratio")?)
            .await?;
    }
    tab.wait_for(&format!(
        "(() => {{
            const [x,y,w,h] = window.gallery.control_bounds({});
            const c = document.querySelector('canvas').getBoundingClientRect();
            return w > 0 && h > 0 && x >= -1 && y >= -1 &&
                x+w <= c.width+1 && y+h <= c.height+1;
        }})()",
        js(id),
    ))
    .await?;
    click(tab, id).await
}

async fn ready(tab: &Tab, test: &str) -> Result<()> {
    until(tab, &format!("(r => {test})(s.snackbar)")).await?;
    tab.settle().await
}

async fn panel_id(tab: &Tab) -> Result<String> {
    let snack = &state(tab).await?["snackbar"];
    let id = snack["id"].as_u64().context("active Snackbar ID")?;
    let view = snack["view_id"]
        .as_str()
        .context("active Snackbar view ID")?;
    check_eq!(view, format!("gallery-snackbar-{id}"), "unique view ID");
    Ok(view.to_owned())
}

fn element(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

async fn projected_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await?;
    tab.wait_for(&format!("document.activeElement === {}", element(id)))
        .await
}

async fn project(tab: &Tab, id: &str) -> Result<()> {
    let target = element(id);
    tab.wait_for(&format!("{target} !== null")).await?;
    tab.eval(&format!("{target}.focus()")).await?;
    projected_focus(tab, id).await
}

async fn pin_clock(tab: &Tab) -> Result<()> {
    // Real tool input and animation frames still run. Only the host's reading
    // of the monotonic clock is pinned, so a slow CI runner cannot miss a toast.
    tab.eval(
        "(() => {
            window.snackbarClock = { start: performance.now(), elapsed: 0 };
            Object.defineProperty(performance, 'now', {
                configurable: true,
                value: () => window.snackbarClock.start + window.snackbarClock.elapsed,
            });
        })()",
    )
    .await?;
    tab.settle().await
}

async fn clock_at(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.snackbarClock.elapsed = {ms}"))
        .await?;
    tab.settle().await
}

async fn finish_entrance(tab: &Tab) -> Result<()> {
    tab.eval("window.snackbarClock.elapsed += 200").await?;
    tab.settle().await
}

async fn observe_announcements(tab: &Tab) -> Result<()> {
    tab.wait_for(&format!("{LIVE}?.getAttribute('aria-atomic') === 'true'"))
        .await?;
    tab.eval(&format!(
        "(() => {{
            const region = {LIVE};
            const messages = [];
            const observer = new MutationObserver(() => {{
                const message = region.textContent.trim();
                if (message) messages.push(message);
            }});
            observer.observe(region, {{childList:true, characterData:true, subtree:true}});
            window.snackbarAnnouncements = {{region,messages,observer}};
        }})()"
    ))
    .await?;
    Ok(())
}

async fn show(tab: &Tab, control: &str, kind: &str) -> Result<String> {
    visible_click(tab, control).await?;
    ready(tab, &format!("r.visible === {}", js(kind))).await?;
    until(tab, &format!("s.focused === {}", js(control))).await?;
    finish_entrance(tab).await?;
    panel_id(tab).await
}

async fn passive(env: &Env, tab: &Tab) -> Result<()> {
    step(
        "M28",
        "Snackbar keeps trigger focus and expires a short message",
    );
    visible_click(tab, "section-2").await?;
    until(tab, "s.section === 2 && !s.dark").await?;
    pin_clock(tab).await?;
    observe_announcements(tab).await?;
    let id = show(tab, SHOW_TEXT, "text").await?;
    let status = element(&format!("{id}-text"));
    let action = element(&format!("{id}-action"));
    let dismiss = element(&format!("{id}-dismiss"));
    tab.wait_for(&format!(
        "{status}?.getAttribute('role') === 'status' &&
         {status}.getAttribute('aria-live') === 'off' && {status}.textContent === {} &&
         !{status}.hasAttribute('tabindex') && {action} === null && {dismiss} === null &&
         {LIVE}.textContent === {}",
        js(TEXT_MESSAGE),
        js(TEXT_MESSAGE)
    ))
    .await?;
    tab.screenshot(&env.artifact("material-snackbar-light-text.png"))
        .await?;
    clock_at(tab, 3900).await?;
    ready(tab, "r.visible === 'text' && r.expired === 0").await?;
    clock_at(tab, 4100).await?;
    ready(
        tab,
        "r.visible === null && r.expired === 1 && r.pending === 0",
    )
    .await?;
    until(tab, "s.focused === 'snackbar-show-text'").await?;
    tab.wait_for(&format!("{status} === null")).await
}

async fn control_paint(env: &Env, tab: &Tab, panel: &str, suffix: &str) -> Result<()> {
    let id = format!("{panel}-{suffix}");
    let control = point(tab, &id).await?;
    let colors = tab
        .eval(&format!(
            "(() => {{ const nodes = JSON.parse(gallery.export_dom()).dom.nodes;
         return [nodes.find(n=>n.stable_id==={}).style.background,
                 nodes.find(n=>n.stable_id==={}).style.foreground]; }})()",
            js(panel),
            js(&id)
        ))
        .await?;
    let [background, ink]: [[u8; 4]; 2] = serde_json::from_value(colors)?;
    let assert_paint = |name: &'static str, alpha: u16, ring: bool| {
        let file = format!("material-snackbar-{suffix}-{name}.png");
        let b = &control.b;
        async move {
            let img = CanvasPng::capture_file(env, tab, &file, 2.).await?;
            let fill: Rgb = std::array::from_fn(|i| {
                ((u16::from(background[i]) * (255 - alpha) + u16::from(ink[i]) * alpha + 127) / 255)
                    as u8
            });
            let x = b[0] + b[2] / 2.;
            let observed = img.sample(x, b[1] + 12.)?;
            check!(
                observed
                    .into_iter()
                    .zip(fill)
                    .all(|(a, b)| a.abs_diff(b) <= 1),
                "{suffix} {name} uses its own state color: expected {fill:?}, got {observed:?}"
            );
            let edge = img.sample(x, b[1] + 1.)?;
            let edge_is_ink = edge.into_iter().zip(ink).all(|(a, b)| a.abs_diff(b) <= 1);
            check_eq!(edge_is_ink, ring, "{suffix} {name} keyboard focus outline");
            Ok::<(), anyhow::Error>(())
        }
    };
    let neutral = point(tab, panel).await?;
    tab.mouse_move(neutral.x, neutral.y).await?;
    project(tab, SHOW_UNDO).await?;
    assert_paint("rest", 0, false).await?;
    tab.mouse_move(control.x, control.y).await?;
    assert_paint("hover", 20, false).await?;
    tab.mouse_down().await?;
    tab.eval("window.snackbarClock.elapsed += 350").await?;
    assert_paint("held", 26, false).await?;
    for (kind, buttons) in [("mouseMoved", 1), ("mouseReleased", 0)] {
        tab.cdp(
            "Input.dispatchMouseEvent",
            json!({"type":kind,"x":neutral.x,"y":neutral.y,
                "button":"left","buttons":buttons,"clickCount":1}),
        )
        .await?;
    }
    tab.wait_for("JSON.parse(gallery.export_dom()).interaction.pressed === null")
        .await?;
    ready(tab, "r.visible === 'undo'").await?;
    assert_paint("pointer-away", 0, false).await?;
    tab.press("Alt+G").await?;
    if suffix == "dismiss" {
        tab.press("Tab").await?;
    }
    until(tab, &format!("s.focused === {}", js(&id))).await?;
    assert_paint("keyboard", 26, true).await
}

async fn queued(env: &Env, tab: &Tab) -> Result<()> {
    step(
        "M29",
        "Queued actions advance once on Enter and pointer release",
    );
    let first = show(tab, SHOW_UNDO, "undo").await?;
    let action = format!("{first}-action");
    let dismiss = format!("{first}-dismiss");
    // Enqueue a second copy while the first is still present.
    visible_click(tab, SHOW_UNDO).await?;
    ready(tab, "r.visible === 'undo' && r.pending === 1").await?;
    check_eq!(
        panel_id(tab).await?,
        first,
        "FIFO keeps the first item visible"
    );
    clock_at(tab, 21000).await?;
    project(tab, &action).await?;
    tab.press("Tab").await?;
    projected_focus(tab, &dismiss).await?;
    ready(tab, "r.acted === 0 && r.dismissed === 0 && r.expired === 1").await?;
    tab.press("Shift+Tab").await?;
    projected_focus(tab, &action).await?;
    tab.eval(&format!("window.oldSnackbarAction = {}", element(&action)))
        .await?;
    tab.screenshot(&env.artifact("material-snackbar-light-action.png"))
        .await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "r.visible === 'undo' && r.pending === 0 && r.acted === 1",
    )
    .await?;
    projected_focus(tab, SHOW_UNDO).await?;
    finish_entrance(tab).await?;

    let second = panel_id(tab).await?;
    for suffix in ["action", "dismiss"] {
        control_paint(env, tab, &second, suffix).await?;
    }
    check!(
        second != first,
        "FIFO replacement retains a distinct view ID"
    );
    tab.wait_for(&format!("{} === null", element(&action)))
        .await?;
    tab.eval("window.oldSnackbarAction.click()").await?;
    tab.settle().await?;
    check_eq!(
        state(tab).await?["snackbar"]["acted"],
        1,
        "stale action ignored"
    );
    let at = point(tab, &format!("{second}-action")).await?;
    tab.mouse_move(at.x, at.y).await?;
    tab.mouse_down().await?;
    tab.settle().await?;
    check_eq!(
        state(tab).await?["snackbar"]["acted"],
        1,
        "pointer-down does not act"
    );
    tab.mouse_up().await?;
    ready(
        tab,
        "r.visible === null && r.acted === 2 && r.dismissed === 0 && r.expired === 1",
    )
    .await?;
    until(tab, "s.focused === 'snackbar-show-undo'").await
}

fn contains(parent: &Point, child: &Point) -> bool {
    child.b[0] >= parent.b[0] - 1.
        && child.b[1] >= parent.b[1] - 1.
        && child.b[0] + child.b[2] <= parent.b[0] + parent.b[2] + 1.
        && child.b[1] + child.b[3] <= parent.b[1] + parent.b[3] + 1.
}

async fn uncovered_center(tab: &Tab, target: &str, panel: &str) -> Result<[f64; 2]> {
    let control = point(tab, target).await?;
    let overlay = super::material_time_input::bounds(tab, panel).await?;
    let x = control.b[0] + control.b[2] / 2.;
    let y = control.b[1] + control.b[3] / 2.;
    let clip: [f64; 4] = serde_json::from_value(tab.eval(&format!(
        "(() => {{const d=JSON.parse(gallery.export_dom());const i=d.dom.nodes.findIndex(n=>n.stable_id==={});const r=d.layout.nodes[i].clip;return [r.x,r.y,r.width,r.height];}})()",js(target)
    )).await?)?;
    check!(
        x >= clip[0]
            && x < clip[0] + clip[2]
            && y >= clip[1]
            && y < clip[1] + clip[3]
            && x >= 0.
            && x < control.canvas[2]
            && y >= 0.
            && y < control.canvas[3],
        "the focused {target} has a visible center"
    );
    let [left, top, width, height] = overlay;
    check!(
        x < left || x >= left + width || y < top || y >= top + height,
        "the focused {target} at {:?} is reachable beside the Snackbar {:?}",
        control.b,
        overlay
    );
    Ok([control.x, control.y])
}

async fn last_line(env: &Env, tab: &Tab, panel: &str, rtl: bool) -> Result<()> {
    let id = format!("{panel}-text");
    let [x, y, w, h] = super::material_time_input::bounds(tab, &id).await?;
    let color: [u8; 4] = serde_json::from_value(
        tab.eval(&format!(
            "JSON.parse(gallery.export_dom()).dom.nodes.find(n=>n.stable_id==={}).style.foreground",
            js(&id)
        ))
        .await?,
    )?;
    let side = if rtl { "rtl" } else { "ltr" };
    let img = CanvasPng::capture_file(
        env,
        tab,
        &format!("material-snackbar-{side}-last-line.png"),
        2.,
    )
    .await?;
    let band = w / 3.;
    let ink = [color[0], color[1], color[2]];
    let left = img.count_color([x, y + h - 38., band, 36.], ink)?;
    let right = img.count_color([x + w - band, y + h - 38., band, 36.], ink)?;
    let (start, end) = if rtl { (right, left) } else { (left, right) };
    check!(
        start > 12 && end == 0,
        "the short {side} last line aligns to its logical start: left={left}, right={right}"
    );
    Ok(())
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M30",
        "Dark RTL Snackbar wraps large CJK text in a 320 dp viewport",
    );
    let light_id = show(tab, SHOW_LONG, "long").await?;
    let light_panel = point(tab, &light_id).await?;
    let light_body = point(tab, &format!("{light_id}-text")).await?;
    tab.screenshot(&env.artifact("material-snackbar-light-long.png"))
        .await?;
    click(tab, &format!("{light_id}-dismiss")).await?;
    ready(
        tab,
        "r.visible === null && r.dismissed === 1 && r.acted === 2",
    )
    .await?;
    until(tab, "s.focused === 'snackbar-show-long'").await?;

    visible_click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    visible_click(tab, "snackbar-direction").await?;
    ready(tab, "r.rtl").await?;
    visible_click(tab, "snackbar-scale").await?;
    ready(tab, "r.text_scale === 2").await?;
    let id = show(tab, SHOW_LONG, "long").await?;
    project(tab, SHOW_LONG).await?;
    tab.viewport(320, 364).await?;
    tab.wait_for(
        "(() => {
            const canvas = document.querySelector('canvas');
            const v = JSON.parse(window.gallery.export_dom()).layout?.viewport;
            return v?.width === 320 && v.height === 320 &&
                canvas.width === 320*devicePixelRatio && canvas.height === 320*devicePixelRatio;
        })()",
    )
    .await?;
    tab.settle().await?;
    check_eq!(
        panel_id(tab).await?,
        id,
        "resize preserves the notification ID"
    );
    let panel = point(tab, &id).await?;
    let body = point(tab, &format!("{id}-text")).await?;
    let action = point(tab, &format!("{id}-action")).await?;
    let dismiss = point(tab, &format!("{id}-dismiss")).await?;
    check!(
        panel.b[0] >= 0.
            && panel.b[1] >= 0.
            && panel.b[0] + panel.b[2] <= 320.
            && panel.b[1] + panel.b[3] <= 320.,
        "Snackbar fits inside the compact viewport: {:?}",
        panel.b
    );
    check!(
        body.b[3] > 40. && body.b[3] > light_body.b[3] && panel.b[3] > light_panel.b[3],
        "large text wraps to multiple lines: {:?} vs {:?}",
        body.b,
        light_body.b
    );
    for control in [&action, &dismiss] {
        check!(
            contains(&panel, control)
                && control.b[2] >= 48.
                && control.b[3] >= 48.
                && control.b[1] >= body.b[1] + body.b[3] - 1.,
            "full-sized control is below the message: {:?}",
            control.b
        );
    }
    check!(contains(&panel, &body), "message stays inside the panel");
    check!(
        dismiss.b[0] + dismiss.b[2] <= action.b[0] + 1.,
        "RTL mirrors both independent controls"
    );
    tab.screenshot(&env.artifact("material-snackbar-dark-rtl-compact-200.png"))
        .await?;
    uncovered_center(tab, SHOW_LONG, &id).await?;
    last_line(env, tab, &id, true).await?;
    tab.press("Tab").await?;
    projected_focus(tab, "snackbar-direction").await?;
    tab.settle().await?;
    let [x, y] = uncovered_center(tab, "snackbar-direction", &id).await?;
    tab.click(x, y).await?;
    ready(tab, "!r.rtl && r.visible === 'long'").await?;
    last_line(env, tab, &id, false).await?;
    tab.press("Tab").await?;
    ready(tab, "s.focused === 'snackbar-scale'").await?;
    uncovered_center(tab, "snackbar-scale", &id).await?;
    tab.press("Shift+Tab").await?;
    ready(tab, "s.focused === 'snackbar-direction'").await?;
    tab.press("Enter").await?;
    ready(tab, "r.rtl && r.visible === 'long'").await?;
    Ok(
        json!({"id":id,"panel":panel.b,"body":body.b,"action":action.b,"dismiss":dismiss.b,
        "light_panel":light_panel.b,"light_body":light_body.b}),
    )
}

async fn accessibility(tab: &Tab, compact: &Value) -> Result<Value> {
    step(
        "M31",
        "Snackbar exposes passive status and separate named controls",
    );
    let id = compact["id"].as_str().context("compact ID")?;
    let status = element(&format!("{id}-text"));
    let action = element(&format!("{id}-action"));
    let dismiss = element(&format!("{id}-dismiss"));
    tab.wait_for(&format!(
        "{status}?.getAttribute('role') === 'status' && {status}.textContent === {} &&
         {status}.getAttribute('aria-live') === 'off' && !{status}.hasAttribute('tabindex') &&
         {LIVE} === window.snackbarAnnouncements.region && {LIVE}.textContent === {} &&
         {action}?.getAttribute('role') === 'button' &&
         {action}.getAttribute('aria-label') === '復原工作區移動' &&
         {dismiss}?.getAttribute('role') === 'button' &&
         {dismiss}.getAttribute('aria-label') === '關閉通知' &&
         document.querySelector('#surface-accessibility [aria-modal=true]') === null",
        js(LONG_MESSAGE),
        js(LONG_MESSAGE)
    ))
    .await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let nodes = tree["nodes"]
        .as_array()
        .context("Chrome accessibility tree")?;
    let exposed = |role: &str, name: &str| {
        nodes.iter().any(|node| {
            node["ignored"] == false
                && node["role"]["value"] == role
                && node["name"]["value"] == name
        })
    };
    check!(
        exposed("button", "復原工作區移動"),
        "Chrome exposes the action by name"
    );
    check!(
        exposed("button", "關閉通知"),
        "Chrome exposes the dismiss action by name"
    );
    check!(
        nodes
            .iter()
            .any(|node| node["ignored"] == false && node["role"]["value"] == "status"),
        "Chrome exposes the passive status role"
    );
    let messages = tab.eval("window.snackbarAnnouncements.messages").await?;
    check_eq!(
        messages,
        json!([
            TEXT_MESSAGE,
            UNDO_MESSAGE,
            UNDO_MESSAGE,
            LONG_MESSAGE,
            LONG_MESSAGE
        ]),
        "a stable polite region updates once per notification, including repeated text"
    );

    click(tab, &format!("{id}-dismiss")).await?;
    ready(
        tab,
        "r.visible === null && r.acted === 2 && r.dismissed === 2 && r.expired === 1",
    )
    .await?;
    until(tab, "s.focused === 'snackbar-show-long'").await?;
    tab.wait_for(&format!(
        "{status} === null && {action} === null && {dismiss} === null"
    ))
    .await?;
    Ok(
        json!({"status":LONG_MESSAGE,"action":"復原工作區移動","dismiss":"關閉通知",
        "announcements":messages}),
    )
}

async fn journey(env: &Env, tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    tab.cdp("Accessibility.enable", json!({})).await?;
    let adapter = tab
        .eval(
            "(async () => { const gpu = await navigator.gpu.requestAdapter();
            if (!gpu) return null;
            const {vendor, architecture, isFallbackAdapter} = gpu.info;
            return {vendor, architecture, isFallbackAdapter};
        })()",
        )
        .await?;
    check!(!adapter.is_null(), "WebGPU adapter is available");
    passive(env, tab).await?;
    queued(env, tab).await?;
    let compact = compact(env, tab).await?;
    let accessibility = accessibility(tab, &compact).await?;
    check!(
        tab.errors().is_empty(),
        "Snackbar page errors: {:?}",
        tab.errors()
    );
    env.write_json(
        "browser-material-snackbar.json",
        &json!({"adapter":adapter,"compact":compact,"accessibility":accessibility,
            "state":state(tab).await?["snackbar"]}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, &tab).await;
    if result.is_err() {
        let receipt = state(&tab)
            .await
            .unwrap_or_else(|error| json!({"error":error.to_string()}));
        let _ = env.write_json("material-snackbar-failure.json", &receipt);
        let _ = tab
            .screenshot(&env.artifact("material-snackbar-failure.png"))
            .await;
    }
    result
}

async fn set_motion_preference(tab: &Tab, preference: &str) -> Result<()> {
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":preference}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "matchMedia({}).matches",
        js(format!("(prefers-reduced-motion: {preference})"))
    ))
    .await
}

pub(super) async fn run_motion(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    use super::material_time_input::{resize, Raster};

    let tab = chrome.page(960, 804, 2.).await?;
    set_motion_preference(&tab, "no-preference").await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    visible_click(&tab, "section-2").await?;
    until(&tab, "s.section === 2 && !s.dark").await?;
    pin_clock(&tab).await?;
    observe_announcements(&tab).await?;

    step(
        MOTION_STEPS[0],
        "Snackbar exit keeps paint while removing status and controls immediately",
    );
    let id = show(&tab, SHOW_UNDO, "undo").await?;
    let status = element(&format!("{id}-text"));
    let dismiss = format!("{id}-dismiss");
    let before = point(&tab, &id).await?;
    let focus = point(&tab, &dismiss).await?;
    let rest_path = env.artifact("material-snackbar-motion-light-rest.png");
    tab.screenshot(&rest_path).await?;
    let rest_image = Raster::read(&tab, rest_path).await?;
    let light_fill = rest_image.sample(before.b[0] + 8., before.b[1] + 8.)?;
    project(&tab, &dismiss).await?;
    tab.press("Enter").await?;
    ready(
        &tab,
        &format!("r.visible === null && r.dismissed === 1 && r.presented_id === {id:?}"),
    )
    .await?;
    projected_focus(&tab, SHOW_UNDO).await?;
    tab.wait_for(&format!(
        "{status} === null && {} === null && {} === null",
        element(&dismiss),
        element(&format!("{id}-action"))
    ))
    .await?;
    tab.click(focus.x, focus.y).await?;
    ready(&tab, "r.dismissed === 1 && r.acted === 0").await?;

    clock_at(&tab, 220).await?;
    let retired = point(&tab, &id).await?;
    check!(
        retired.b[1] > before.b[1],
        "exit moves toward the lower edge"
    );
    check_eq!(retired.b[3], before.b[3], "exit keeps the measured height");
    let exit_progress = state(&tab).await?["snackbar"]["motion_progress"].clone();
    let exit_path = env.artifact("material-snackbar-motion-light-exit.png");
    tab.screenshot(&exit_path).await?;
    let exit_image = Raster::read(&tab, exit_path).await?;
    check_eq!(
        exit_image.sample(retired.b[0] + 8., retired.b[1] + 8.)?,
        light_fill,
        "the departing Snackbar still paints its surface"
    );
    check!(
        exit_image.sample(before.b[0] + 8., before.b[1] + 8.)? != light_fill,
        "the retired view no longer paints at the original position"
    );
    clock_at(&tab, 620).await?;
    ready(&tab, "r.presented_id === null && r.motion_progress === 0").await?;
    check_eq!(
        tab.eval("window.snackbarAnnouncements.messages").await?,
        json!([UNDO_MESSAGE]),
        "exit paint never repeats the status message"
    );

    step(
        MOTION_STEPS[1],
        "Reduce Motion settles a narrow dark RTL Snackbar and preserves focus",
    );
    visible_click(&tab, "theme").await?;
    visible_click(&tab, "snackbar-direction").await?;
    visible_click(&tab, "snackbar-scale").await?;
    until(
        &tab,
        "s.dark && s.snackbar.rtl && s.snackbar.text_scale === 2",
    )
    .await?;
    set_motion_preference(&tab, "reduce").await?;
    visible_click(&tab, SHOW_LONG).await?;
    ready(&tab, "r.visible === 'long' && r.motion_progress === 1").await?;
    let id = panel_id(&tab).await?;
    resize(&tab, 320, 720).await?;
    let narrow = point(&tab, &id).await?;
    check!(
        narrow.b[0] >= 0.
            && narrow.b[1] >= 0.
            && narrow.b[0] + narrow.b[2] <= narrow.canvas[2]
            && narrow.b[1] + narrow.b[3] <= narrow.canvas[3],
        "the open large-text Snackbar stays within the narrow viewport"
    );
    let dark_path = env.artifact("material-snackbar-motion-dark-rtl-200.png");
    tab.screenshot(&dark_path).await?;
    let dark_fill = Raster::read(&tab, dark_path)
        .await?
        .sample(narrow.b[0] + 8., narrow.b[1] + 8.)?;
    check!(
        dark_fill != light_fill,
        "the dark theme changes the surface paint"
    );
    project(&tab, &format!("{id}-dismiss")).await?;
    tab.press("Space").await?;
    ready(
        &tab,
        "r.visible === null && r.presented_id === null && r.dismissed === 2 && r.motion_progress === 0",
    )
    .await?;
    projected_focus(&tab, SHOW_LONG).await?;
    check!(
        tab.errors().is_empty(),
        "Snackbar motion has no page errors"
    );
    env.write_json(
        "material-snackbar-motion.json",
        &json!({"browser":chrome.version, "steps": MOTION_STEPS,
            "light_rest":before.b, "light_exit":retired.b, "exit_progress":exit_progress,
            "dark_rtl_200":narrow.b, "light_fill":light_fill, "dark_fill":dark_fill,
            "canvases":[before.canvas, retired.canvas, narrow.canvas],
            "state":state(&tab).await?["snackbar"], "errors":tab.errors()}),
    )
}

pub(super) const KEYBOARD_STEPS: [&str; 2] = ["M419", "M420"];

pub(super) async fn run_keyboard_feedback(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    visible_click(&tab, "section-2").await?;
    until(&tab, "s.section === 2").await?;
    pin_clock(&tab).await?;
    step(
        KEYBOARD_STEPS[0],
        "Snackbar shortcut and Escape keep actions untouched",
    );
    let first = show(&tab, SHOW_UNDO, "undo").await?;
    project(&tab, SHOW_UNDO).await?;
    tab.press("Escape").await?;
    ready(
        &tab,
        "r.visible === 'undo' && r.dismissed === 0 && r.acted === 0",
    )
    .await?;
    tab.press("Alt+G").await?;
    projected_focus(&tab, &format!("{first}-action")).await?;
    tab.settle().await?;
    tab.screenshot(&env.artifact("material-snackbar-shortcut-action.png"))
        .await?;
    tab.press("Escape").await?;
    ready(
        &tab,
        "r.visible === null && r.dismissed === 1 && r.acted === 0",
    )
    .await?;
    projected_focus(&tab, SHOW_UNDO).await?;
    let second = show(&tab, SHOW_UNDO, "undo").await?;
    tab.wait_for("document.activeElement === document.querySelector('canvas')")
        .await?;
    tab.press("Alt+G").await?;
    projected_focus(&tab, &format!("{second}-action")).await?;
    tab.press("Tab").await?;
    projected_focus(&tab, &format!("{second}-dismiss")).await?;
    tab.press("Escape").await?;
    ready(
        &tab,
        "r.visible === null && r.dismissed === 2 && r.acted === 0",
    )
    .await?;
    projected_focus(&tab, SHOW_UNDO).await?;

    let moved = show(&tab, SHOW_UNDO, "undo").await?;
    project(&tab, "section-1").await?;
    tab.press("Enter").await?;
    ready(&tab, "s.section === 1 && r.visible === 'undo'").await?;
    tab.press("Alt+G").await?;
    projected_focus(&tab, &format!("{moved}-action")).await?;
    tab.press("Escape").await?;
    ready(
        &tab,
        "r.visible === null && r.dismissed === 3 && r.acted === 0",
    )
    .await?;
    projected_focus(&tab, "section-1").await?;
    project(&tab, "section-2").await?;
    tab.press("Enter").await?;
    until(&tab, "s.section === 2").await?;

    step(
        KEYBOARD_STEPS[1],
        "Passive Snackbar retains equivalent inline feedback after expiry",
    );
    let id = show(&tab, SHOW_TEXT, "text").await?;
    let inline = element("snackbar-inline-feedback");
    let status = element(&format!("{id}-text"));
    tab.wait_for(&format!(
        "{inline}?.textContent === {} && {status}?.textContent === {inline}.textContent",
        js(TEXT_MESSAGE)
    ))
    .await?;
    let inline_position = point(&tab, "snackbar-inline-feedback").await?.b;
    tab.screenshot(&env.artifact("material-snackbar-inline-before.png"))
        .await?;
    tab.eval("window.snackbarClock.elapsed += 4100").await?;
    tab.settle().await?;
    ready(
        &tab,
        "r.visible === null && r.expired === 1 && r.acted === 0",
    )
    .await?;
    tab.eval("window.snackbarClock.elapsed += 250").await?;
    ready(&tab, "r.presented_id === null").await?;
    tab.wait_for(&format!(
        "{status} === null && {inline}?.textContent === {}",
        js(TEXT_MESSAGE)
    ))
    .await?;
    tab.screenshot(&env.artifact("material-snackbar-inline-after.png"))
        .await?;
    check!(
        tab.errors().is_empty(),
        "Snackbar keyboard page errors: {:?}",
        tab.errors()
    );
    env.write_json(
        "material-snackbar-keyboard-feedback.json",
        &json!({
            "browser":chrome.version,"steps":KEYBOARD_STEPS,"first":first,"second":second,
            "outside_escape_kept_open":true,"action_escape":true,"close_escape":true,
            "focus_restored":SHOW_UNDO,"passive_message":TEXT_MESSAGE,
            "inline_after_expiry":tab.eval(&format!("{inline}.textContent")).await?,
            "inline_before_bounds":inline_position,
            "inline_after_bounds":point(&tab, "snackbar-inline-feedback").await?.b,
            "canvas":tab.canvas_box().await?,"dpr":tab.eval("devicePixelRatio").await?,
            "state":state(&tab).await?["snackbar"],"errors":tab.errors()
        }),
    )
}
