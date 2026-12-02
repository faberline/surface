//! Independent List action waves on the real browser canvas.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    material_list_corners::{distance, freeze, pixel, reduced_motion, tick},
    material_time_input::{
        activate, ax_property, ax_tree, bounds, focus_projected, focused, projected, resize, Raster,
    },
    state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

type Point = [f64; 2];
type Rgb = [u8; 3];

async fn open(tab: &Tab, url: &str, fixture: &str) -> Result<()> {
    tab.viewport(960, 2044).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2000).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, &format!("{fixture}-demo-show")).await?;
    tab.settle().await?;
    resize(tab, 960, 820).await?;
    reduced_motion(tab, false).await?;
    tab.eval(
        r#"(() => {
        window.extensionRippleTrace = [];
        const canvas = document.getElementById('surface');
        for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
            canvas.addEventListener(kind, e => window.extensionRippleTrace.push({
                kind, trusted:e.isTrusted, device:e.pointerType, x:e.clientX, y:e.clientY
            }), {capture:true, passive:true});
        }
    })()"#,
    )
    .await?;
    freeze(tab).await
}

async fn trace(tab: &Tab) -> Result<Value> {
    tab.eval("window.extensionRippleTrace").await
}

async fn move_to(tab: &Tab, [x, y]: Point) -> Result<()> {
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(canvas[0] + x, canvas[1] + y).await?;
    tab.settle().await
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-list-extension-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

fn sample(image: &Raster, [x, y]: Point) -> Result<Rgb> {
    pixel(image, [x, y, 0.5, 0.5])
}

async fn pressed(tab: &Tab, id: Option<&str>) -> Result<()> {
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        id.map_or_else(|| "null".into(), js),
    ))
    .await?;
    tab.settle().await
}

// Pointer focus lives in the Surface runtime. Enter the roving group with
// real keyboard input before checking Chrome's projected focus and AX tree.
async fn keyboard_focus(tab: &Tab, fixture: &str, target: &str) -> Result<Value> {
    let key = match fixture {
        "list-actions" => {
            focus_projected(tab, "list-actions-demo-before").await?;
            tab.press("Tab").await?;
            "ArrowRight"
        }
        "list-expand" => {
            let start = if target == "list-expand-header" {
                "list-expand-before"
            } else {
                "list-expand-header"
            };
            focus_projected(tab, start).await?;
            "ArrowDown"
        }
        "list-reorder" => {
            focus_projected(tab, "list-reorder-a").await?;
            "ArrowDown"
        }
        _ => anyhow::bail!("unknown list fixture {fixture}"),
    };
    tab.settle().await?;
    let mut visited = Vec::new();
    for _ in 0..16 {
        let focus = state(tab).await?["focused"].clone();
        if focus == target {
            break;
        }
        if visited.contains(&focus) {
            anyhow::bail!("{fixture} did not reach {target} using {key}: {visited:?}");
        }
        visited.push(focus);
        tab.press(key).await?;
        tab.settle().await?;
    }
    focused(tab, target)
        .await
        .with_context(|| format!("{fixture} keyboard path to {target}: {visited:?}"))?;
    let name = tab
        .eval(&format!(
            "{}?.getAttribute('aria-label')",
            projected(target)
        ))
        .await?;
    let name = name.as_str().context("focused button accessible name")?;
    let document = tab.cdp("DOM.getDocument", json!({})).await?;
    let selector = format!("#surface-accessibility [data-surface-id=\"{target}\"]");
    let found = tab
        .cdp(
            "DOM.querySelector",
            json!({"nodeId":document["root"]["nodeId"],"selector":selector}),
        )
        .await?;
    let described = tab
        .cdp("DOM.describeNode", json!({"nodeId":found["nodeId"]}))
        .await?;
    let backend = &described["node"]["backendNodeId"];
    check!(
        backend.is_number(),
        "focused projected button has a browser identity"
    );
    let tree = ax_tree(tab).await?;
    let button = tree
        .iter()
        .find(|n| {
            n["backendDOMNodeId"] == *backend
                && n["role"]["value"] == "button"
                && n["name"]["value"] == name
                && n["ignored"] == false
        })
        .context("Chrome AX node for the exact projected button")?;
    check_eq!(
        ax_property(button, "focused"),
        Some(&json!(true)),
        "Chrome AX reports the keyboard-focused button"
    );
    Ok(
        json!({"runtime":target,"dom_active":target,"ax_role":"button","ax_name":name,"ax_focused":true}),
    )
}

async fn pointer_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await
}

/// Capture one live held wave. The first held frame is the hover/focus baseline.
async fn held(env: &Env, tab: &Tab, id: &str, tag: &str) -> Result<Value> {
    let rect = bounds(tab, id).await?;
    let [x, y, w, h] = rect;
    let near = [x + 12., y + 10.];
    let far = [x + w - 12., y + 10.];
    check!(
        w >= 48. && h >= 48.,
        "{id} has room for independent samples"
    );
    move_to(tab, near).await?;
    freeze(tab).await?;
    tab.mouse_down().await?;
    pressed(tab, Some(id)).await?;
    let first = capture(env, tab, &format!("{tag}-first")).await?;
    let initial = [sample(&first, near)?, sample(&first, far)?];
    tick(tab, 46).await?;
    let early = capture(env, tab, &format!("{tag}-early")).await?;
    let partial = [sample(&early, near)?, sample(&early, far)?];
    env.write_json(
        &format!("material-list-extension-{tag}-partial.json"),
        &json!({
            "id":id,"bounds":rect,"near":near,"far":far,"first":initial,"early":partial,
            "state":state(tab).await?,"trace":trace(tab).await?
        }),
    )?;
    check!(
        distance(initial[0], partial[0]) >= 5,
        "{id} paints a wave at its actual down point: {initial:?} {partial:?}"
    );
    check!(
        distance(initial[1], partial[1]) <= 4,
        "{id} opposite side remains outside the early wave: {initial:?} {partial:?}"
    );
    tick(tab, 225).await?;
    let full = capture(env, tab, &format!("{tag}-full")).await?;
    let expanded = [sample(&full, near)?, sample(&full, far)?];
    check!(
        distance(initial[1], expanded[1]) >= 5,
        "{id} wave reaches its opposite side: {initial:?} {expanded:?}"
    );
    Ok(
        json!({"id":id,"bounds":rect,"near":near,"far":far,"first":initial,"early":partial,"full":expanded,"times_ms":[0,46,225]}),
    )
}

async fn cancel(
    env: &Env,
    tab: &Tab,
    inspector: &str,
    field: &str,
    held: &Value,
    tag: &str,
) -> Result<Value> {
    let before = state(tab).await?[inspector][field].clone();
    let near: Point = serde_json::from_value(held["near"].clone())?;
    let far: Point = serde_json::from_value(held["far"].clone())?;
    move_to(tab, [2., 2.]).await?;
    tab.mouse_up().await?;
    pressed(tab, None).await?;
    check_eq!(
        state(tab).await?[inspector][field],
        before,
        "outside release dispatches no action"
    );
    let ended = capture(env, tab, &format!("{tag}-canceled")).await?;
    let pixels = [sample(&ended, near)?, sample(&ended, far)?];
    tick(tab, 500).await?;
    let later = capture(env, tab, &format!("{tag}-canceled-later")).await?;
    check_eq!(
        [sample(&later, near)?, sample(&later, far)?],
        pixels,
        "canceled press leaves no fading wave"
    );
    Ok(
        json!({"immediate":pixels,"later":[sample(&later,near)?,sample(&later,far)?],"count":before}),
    )
}

async fn action_profile(
    env: &Env,
    chrome: &Chrome,
    url: &str,
    id: &str,
    tag: &str,
) -> Result<Value> {
    let tab = chrome.page(960, 2044, 2.).await?;
    open(&tab, url, "list-actions").await?;
    let keyboard_before = keyboard_focus(&tab, "list-actions", id).await?;
    let canceled = held(env, &tab, id, &format!("{tag}-cancel")).await?;
    let canceled_pixels = cancel(env, &tab, "list_actions", "activations", &canceled, tag).await?;
    let accepted = held(env, &tab, id, &format!("{tag}-accepted")).await?;
    tab.mouse_up().await?;
    until(
        &tab,
        &format!(
            "s.list_actions.activations === 1 && s.list_actions.last === {}",
            js(id)
        ),
    )
    .await?;
    pointer_focus(&tab, id).await?;
    let keyboard_after = keyboard_focus(&tab, "list-actions", id).await?;
    let events = trace(&tab).await?;
    check!(
        events.as_array().is_some_and(|events| events
            .iter()
            .filter(|e| e["kind"] == "pointerdown" && e["trusted"] == true)
            .count()
            >= 2),
        "{id} used trusted mouse input"
    );
    Ok(
        json!({"canceled":canceled,"canceled_pixels":canceled_pixels,"accepted":accepted,"keyboard_before":keyboard_before,"keyboard_after":keyboard_after,"focus":state(&tab).await?["focused"],"state":state(&tab).await?["list_actions"],"trace":events}),
    )
}

async fn disabled(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 2044, 2.).await?;
    open(&tab, url, "list-actions").await?;
    let id = "list-action-b-more";
    let [x, y, w, _] = bounds(&tab, id).await?;
    let at = [x + w / 2., y + 10.];
    move_to(&tab, at).await?;
    let before = capture(env, &tab, "disabled-before").await?;
    tab.mouse_down().await?;
    pressed(&tab, None).await?;
    tick(&tab, 75).await?;
    let after = capture(env, &tab, "disabled-held").await?;
    check_eq!(
        sample(&after, at)?,
        sample(&before, at)?,
        "disabled action paints no press wave"
    );
    tab.mouse_up().await?;
    check_eq!(
        state(&tab).await?["list_actions"]["activations"],
        json!(0),
        "disabled action dispatches nothing"
    );
    Ok(
        json!({"id":id,"point":at,"before":sample(&before,at)?,"held":sample(&after,at)?,"state":state(&tab).await?["list_actions"],"trace":trace(&tab).await?}),
    )
}

async fn expansion(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 2044, 2.).await?;
    open(&tab, url, "list-expand").await?;
    let header_keyboard = keyboard_focus(&tab, "list-expand", "list-expand-header").await?;
    let header = held(env, &tab, "list-expand-header", "header").await?;
    tab.mouse_up().await?;
    until(
        &tab,
        "s.list_expand.expanded && s.list_expand.toggles === 1",
    )
    .await?;
    // Settle disclosure before checking the child ripple's own clock.
    reduced_motion(&tab, true).await?;
    let child_node = projected("list-expand-child-a");
    tab.wait_for(&format!(
        "{child_node}?.getAttribute('data-surface-action') === 'press'"
    ))
    .await?;
    reduced_motion(&tab, false).await?;
    let child_keyboard = keyboard_focus(&tab, "list-expand", "list-expand-child-a").await?;
    let child = held(env, &tab, "list-expand-child-a", "child").await?;
    let canceled_pixels = cancel(env, &tab, "list_expand", "activations", &child, "child").await?;
    let child_accepted = held(env, &tab, "list-expand-child-a", "child-accepted").await?;
    tab.mouse_up().await?;
    until(
        &tab,
        "s.list_expand.activations === 1 && s.list_expand.last === 'list-expand-child-a'",
    )
    .await?;
    pointer_focus(&tab, "list-expand-child-a").await?;
    let child_keyboard_after = keyboard_focus(&tab, "list-expand", "list-expand-child-a").await?;
    Ok(
        json!({"header":header,"header_keyboard":header_keyboard,"child_keyboard":child_keyboard,"child_keyboard_after":child_keyboard_after,"child_cancel":child,"child_canceled_pixels":canceled_pixels,"child":child_accepted,"focus":state(&tab).await?["focused"],"state":state(&tab).await?["list_expand"],"trace":trace(&tab).await?}),
    )
}

async fn reorder(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 2044, 2.).await?;
    open(&tab, url, "list-reorder").await?;
    let keyboard_before = keyboard_focus(&tab, "list-reorder", "list-reorder-a-down").await?;
    let movement = held(env, &tab, "list-reorder-a-down", "move").await?;
    tab.mouse_up().await?;
    until(
        &tab,
        "s.list_reorder.moves === 1 && s.list_reorder.activations === 0",
    )
    .await?;
    pointer_focus(&tab, "list-reorder-a-down").await?;
    let keyboard_after = keyboard_focus(&tab, "list-reorder", "list-reorder-a-down").await?;
    let first = state(&tab).await?["list_reorder"].clone();
    open(&tab, url, "list-reorder").await?;
    let grip = bounds(&tab, "list-reorder-b-grip").await?;
    let row_c = bounds(&tab, "list-reorder-c-item").await?;
    let from = [grip[0] + grip[2] / 2., grip[1] + grip[3] / 2.];
    let to = [from[0], row_c[1] + row_c[3] / 2. + 3.];
    move_to(&tab, from).await?;
    let probe = [grip[0] + 9., grip[1] + 9.];
    let rest = capture(env, &tab, "grip-rest").await?;
    tab.mouse_down().await?;
    tick(&tab, 75).await?;
    let before = capture(env, &tab, "grip-held").await?;
    check_eq!(
        sample(&before, probe)?,
        sample(&rest, probe)?,
        "drag grip does not paint an action ripple"
    );
    move_to(&tab, to).await?;
    tab.wait_for("window.gallery.control_bounds('list-reorder-items-lift').length === 4")
        .await?;
    let _preview = capture(env, &tab, "grip-lift").await?;
    tab.mouse_up().await?;
    until(
        &tab,
        "s.list_reorder.moves === 1 && s.list_reorder.activations === 0",
    )
    .await?;
    let events = trace(&tab).await?;
    check!(
        events
            .as_array()
            .is_some_and(|events| ["pointerdown", "pointermove", "pointerup"]
                .iter()
                .all(|kind| events
                    .iter()
                    .any(|e| e["kind"] == *kind && e["trusted"] == true))),
        "grip drag uses trusted mouse input"
    );
    Ok(
        json!({"move":movement,"keyboard_before":keyboard_before,"keyboard_after":keyboard_after,"move_state":first,"grip":{"bounds":grip,"from":from,"to":to,"probe":probe,"rest_pixel":sample(&rest,probe)?,"held_pixel":sample(&before,probe)?,"state":state(&tab).await?["list_reorder"],"trace":events}}),
    )
}

async fn reduced(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 2044, 2.).await?;
    open(&tab, url, "list-actions").await?;
    let id = "list-action-a";
    let keyboard_before = keyboard_focus(&tab, "list-actions", id).await?;
    let rect = bounds(&tab, id).await?;
    let near = [rect[0] + 12., rect[1] + 10.];
    let far = [rect[0] + rect[2] - 12., rect[1] + 10.];
    move_to(&tab, near).await?;
    freeze(&tab).await?;
    tab.mouse_down().await?;
    pressed(&tab, Some(id)).await?;
    tick(&tab, 46).await?;
    let partial = capture(env, &tab, "reduced-partial").await?;
    reduced_motion(&tab, true).await?;
    let static_frame = capture(env, &tab, "reduced-static").await?;
    let before = [sample(&partial, near)?, sample(&partial, far)?];
    let static_pixels = [sample(&static_frame, near)?, sample(&static_frame, far)?];
    check!(
        distance(before[1], static_pixels[1]) >= 5,
        "Reduce Motion replaces the partial wave with full static press"
    );
    check_eq!(
        tab.eval("window.listCornersClock").await?,
        json!(46),
        "Reduce Motion does not advance the clock"
    );
    tick(&tab, 390).await?;
    let later = capture(env, &tab, "reduced-held").await?;
    check_eq!(
        [sample(&later, near)?, sample(&later, far)?],
        static_pixels,
        "static reduced press remains stable"
    );
    tab.mouse_up().await?;
    until(
        &tab,
        "s.list_actions.activations === 1 && s.list_actions.last === 'list-action-a'",
    )
    .await?;
    pointer_focus(&tab, id).await?;
    let keyboard_after = keyboard_focus(&tab, "list-actions", id).await?;
    Ok(
        json!({"keyboard_before":keyboard_before,"keyboard_after":keyboard_after,"id":id,"bounds":rect,"near":near,"far":far,"partial":before,"static":static_pixels,"focus":state(&tab).await?["focused"],"state":state(&tab).await?["list_actions"],"trace":trace(&tab).await?}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        "M477",
        "independent List actions show bounded press waves and keep drag behavior",
    );
    let result = async {
        let primary = action_profile(env, chrome, url, "list-action-a", "primary").await?;
        let pin = action_profile(env, chrome, url, "list-action-a-pin", "pin").await?;
        let more = action_profile(env, chrome, url, "list-action-a-more", "more").await?;
        let disabled = disabled(env, chrome, url).await?;
        let expansion = expansion(env, chrome, url).await?;
        let reorder = reorder(env, chrome, url).await?;
        let reduced = reduced(env, chrome, url).await?;
        env.write_json("browser-material-list-extension-ripple.json", &json!({"browser":chrome.version,"dpr":2,"viewport":[960,820],"primary":primary,"pin":pin,"more":more,"disabled":disabled,"expansion":expansion,"reorder":reorder,"reduced":reduced}))
    }.await;
    result.context("M477 independent List action ripples")
}
