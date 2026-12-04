//! Shared focus, state-layer and ripple samples in the real Gallery.
use super::{
    click,
    material_badge::{reveal, visible_click},
    material_list_corners::{distance, freeze, leave_rows, reduced_motion, tick},
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, focus_projected, focused, resize, Raster,
    },
    material_web_contrast::Blend,
    point, state, until,
};
use crate::{
    browser::{js, Chrome, Tab},
    check,
    check::step,
    check_eq, Env,
};
use anyhow::{Context, Result};
use serde_json::{json, Value};

pub(super) const STEPS: [&str; 3] = ["M525", "M526", "M527"];
const SHOW: &str = "state-layers-demo-show";
const BACK: &str = "state-layers-demo-back";
const BUTTON: &str = "state-layers-demo-button";
const DISABLED: &str = "state-layers-demo-disabled";
const FALLBACK: &str = "state-layers-demo-fallback";
const SELECTED: &str = "state-layers-demo-selected-row";
const OTHER: &str = "state-layers-demo-other-row";

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.state_layers)")).await?;
    tab.settle().await
}
async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1200).await?;
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    reveal(tab, SHOW).await?;
    activate(tab, SHOW).await?;
    ready(
        tab,
        "d.open && !d.rtl && d.text_scale === 1 && d.button_actions === 0",
    )
    .await?;
    focused(tab, BACK).await
}
async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}
fn node<'a>(dom: &'a Value, id: &str) -> Result<&'a Value> {
    dom["dom"]["nodes"]
        .as_array()
        .context("DOM nodes")?
        .iter()
        .find(|n| n["stable_id"] == id)
        .with_context(|| format!("node {id}"))
}
fn color(value: &Value) -> Result<[u8; 3]> {
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(value.clone())?;
    check_eq!(a, 255, "opaque color");
    Ok([r, g, b])
}
async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-interaction-foundation-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}
async fn to_tab(tab: &Tab, id: &str) -> Result<Vec<String>> {
    let mut seen = Vec::new();
    for _ in 0..30 {
        let current = state(tab).await?["focused"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        if current == id {
            focused(tab, id).await?;
            return Ok(seen);
        }
        tab.press("Tab").await?;
        tab.settle().await?;
        seen.push(
            state(tab).await?["focused"]
                .as_str()
                .unwrap_or("")
                .to_owned(),
        );
    }
    anyhow::bail!("Tab did not reach {id}: {seen:?}")
}
async fn move_canvas(tab: &Tab, x: f64, y: f64) -> Result<()> {
    let c = tab.canvas_box().await?;
    tab.mouse_move(c[0] + x, c[1] + y).await?;
    tab.settle().await
}
async fn pressed(tab: &Tab, id: Option<&str>) -> Result<()> {
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        id.map_or_else(|| "null".into(), js)
    ))
    .await?;
    tab.settle().await
}
async fn focus_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M525",
        "Keyboard and pointer focus remain visible while disabled controls are skipped",
    );
    open(tab, url).await?;
    let mut trace = to_tab(tab, BUTTON).await?;
    let rect = bounds(tab, BUTTON).await?;
    check!(
        rect[2] >= 48. && rect[3] >= 48.,
        "button target is at least 48 dp"
    );
    let focus_id = format!("{BUTTON}-focus");
    let focus_rect = bounds(tab, &focus_id).await?;
    let exported = dom(tab).await?;
    let ink = color(&node(&exported, &focus_id)?["focus_color"])?;
    let image = capture(env, tab, "keyboard-focus").await?;
    let focus_pixels = image
        .colors(focus_rect)?
        .iter()
        .filter(|(c, _)| distance(**c, ink) <= 8)
        .map(|(_, n)| *n)
        .sum::<usize>();
    check!(
        focus_pixels > 4,
        "keyboard focus outline paints visible ink"
    );
    let tree = ax_tree(tab).await?;
    let disabled = ax(&tree, "button", "停用")?;
    check_eq!(
        ax_property(disabled, "disabled"),
        Some(&json!(true)),
        "Chrome AX exposes disabled button"
    );
    trace.extend(to_tab(tab, FALLBACK).await?);
    check!(
        !trace.iter().any(|id| id == DISABLED),
        "Tab skips the disabled button between the active controls"
    );
    click(tab, DISABLED).await?;
    ready(tab, "d.button_actions === 0").await?;
    check!(
        state(tab).await?["focused"] != DISABLED,
        "disabled button cannot take focus"
    );
    click(tab, BUTTON).await?;
    ready(tab, "d.button_actions === 1").await?;
    check_eq!(
        state(tab).await?["focused"],
        json!(BUTTON),
        "the pointer selects the same runtime focus target"
    );
    capture(env, tab, "pointer-focus").await?;
    activate(tab, BACK).await?;
    ready(tab, "!d.open").await?;
    focused(tab, SHOW).await?;
    Ok(
        json!({"tab_trace":trace,"target":rect,"focus":focus_rect,"focus_pixels":focus_pixels,"pointer_actions":1}),
    )
}
async fn state_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step("M526","Fallback state ink uses its real hover, focus and pressed alpha; canceled selection stays selected");
    open(tab, url).await?;
    let rect = bounds(tab, FALLBACK).await?;
    let sample = [rect[0] + 20., rect[1] + rect[3] / 2.];
    let exported = dom(tab).await?;
    let n = node(&exported, FALLBACK)?;
    let base = color(&n["style"]["background"])?;
    let ink = color(&n["style"]["state_layer"])?;
    leave_rows(tab).await?;
    let rest = capture(env, tab, "state-rest")
        .await?
        .sample(sample[0], sample[1])?;
    check!(
        distance(rest, base) <= 5,
        "fallback rest uses its surface color"
    );
    move_canvas(tab, sample[0], sample[1]).await?;
    let hovered = capture(env, tab, "state-hover")
        .await?
        .sample(sample[0], sample[1])?;
    let expected_hover = Blend::ByteSpace.over(base, [ink[0], ink[1], ink[2], 20]);
    check!(
        distance(hovered, expected_hover) <= 8,
        "hover paints default 20/255: {hovered:?} {expected_hover:?}"
    );
    leave_rows(tab).await?;
    let trace = to_tab(tab, FALLBACK).await?;
    let focus_pixel = capture(env, tab, "state-focus")
        .await?
        .sample(sample[0], sample[1])?;
    check!(
        distance(focus_pixel, base) <= 5,
        "fallback focus alpha is zero"
    );
    reduced_motion(tab, true).await?;
    move_canvas(tab, sample[0], sample[1]).await?;
    tab.mouse_down().await?;
    pressed(tab, Some(FALLBACK)).await?;
    let held = capture(env, tab, "state-pressed")
        .await?
        .sample(sample[0], sample[1])?;
    let expected_press = Blend::ByteSpace.over(base, [ink[0], ink[1], ink[2], 31]);
    check!(
        distance(held, expected_press) <= 8,
        "reduced press paints default 31/255: {held:?} {expected_press:?}"
    );
    move_canvas(tab, 2., 2.).await?;
    tab.mouse_up().await?;
    pressed(tab, None).await?;
    ready(
        tab,
        "d.button_actions === 0 && d.selected_row === 'state-layers-demo-selected-row'",
    )
    .await?;
    let p = point(tab, OTHER).await?;
    tab.mouse_move(p.x, p.y).await?;
    tab.mouse_down().await?;
    pressed(tab, Some(OTHER)).await?;
    move_canvas(tab, 2., 2.).await?;
    tab.mouse_up().await?;
    pressed(tab, None).await?;
    ready(
        tab,
        "d.selected_row === 'state-layers-demo-selected-row' && d.button_actions === 0",
    )
    .await?;
    let after_cancel = dom(tab).await?;
    check_eq!(
        node(&after_cancel, SELECTED)?["checked"],
        true,
        "canceled row leaves selected value intact"
    );
    capture(env, tab, "state-canceled-selection").await?;
    Ok(
        json!({"sample":sample,"base":base,"ink":ink,"rest":rest,"hover":hovered,"focus":focus_pixel,"pressed":held,"trace":trace}),
    )
}
async fn ripple_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M527",
        "Compact ripple grows from the accepted press, clips, cancels and respects Reduce Motion",
    );
    reduced_motion(tab, false).await?;
    open(tab, url).await?;
    for id in [
        "state-layers-demo-mode",
        "state-layers-demo-direction",
        "state-layers-demo-scale",
    ] {
        activate(tab, id).await?;
    }
    ready(tab, "d.dark && d.rtl && d.text_scale === 2").await?;
    resize(tab, 320, 1000).await?;
    focus_projected(tab, FALLBACK).await?;
    leave_rows(tab).await?;
    freeze(tab).await?;
    let rect = bounds(tab, FALLBACK).await?;
    // Keep both probes above the centered label glyphs.
    let near = [rect[0] + 20., rect[1] + 12.];
    let far = [rect[0] + rect[2] - 20., near[1]];
    let n = dom(tab).await?;
    let n = node(&n, FALLBACK)?;
    let base = color(&n["style"]["background"])?;
    let ink = color(&n["style"]["state_layer"])?;
    let token = Blend::ByteSpace.over(base, [ink[0], ink[1], ink[2], 31]);
    move_canvas(tab, near[0], near[1]).await?;
    tab.mouse_down().await?;
    pressed(tab, Some(FALLBACK)).await?;
    tick(tab, 46).await?;
    let early = capture(env, tab, "ripple-early").await?;
    let early_near = early.sample(near[0], near[1])?;
    let early_far = early.sample(far[0], far[1])?;
    check!(
        distance(early_near, base) > 5 && distance(early_far, base) <= 5,
        "early wave stays near its origin: {early_near:?} {early_far:?}"
    );
    tick(tab, 225).await?;
    let full = capture(env, tab, "ripple-held").await?;
    let full_near = full.sample(near[0], near[1])?;
    let full_far = full.sample(far[0], far[1])?;
    check!(
        distance(full_near, token) <= 8 && distance(full_far, token) <= 8,
        "held wave reaches both points: near={full_near:?} far={full_far:?} expected={token:?}"
    );
    let corner = full.sample(rect[0] + 0.5, rect[1] + 0.5)?;
    check!(
        distance(corner, token) > 8,
        "ripple remains clipped at the rounded corner"
    );
    tab.mouse_up().await?;
    pressed(tab, None).await?;
    ready(tab, "d.button_actions === 1").await?;
    leave_rows(tab).await?;
    tick(tab, 400).await?;
    let released = capture(env, tab, "ripple-released").await?;
    let released_near = released.sample(near[0], near[1])?;
    check!(
        distance(released_near, base) <= 5,
        "released wave clears back to the fallback surface"
    );
    move_canvas(tab, near[0], near[1]).await?;
    tab.mouse_down().await?;
    pressed(tab, Some(FALLBACK)).await?;
    move_canvas(tab, 2., 2.).await?;
    tab.mouse_up().await?;
    pressed(tab, None).await?;
    ready(tab, "d.button_actions === 1").await?;
    reduced_motion(tab, true).await?;
    move_canvas(tab, near[0], near[1]).await?;
    tab.mouse_down().await?;
    pressed(tab, Some(FALLBACK)).await?;
    let static_image = capture(env, tab, "ripple-reduced").await?;
    let stable = [
        static_image.sample(near[0], near[1])?,
        static_image.sample(far[0], far[1])?,
    ];
    check!(
        stable.iter().all(|p| distance(*p, token) <= 8),
        "reduced motion uses the static press layer"
    );
    tick(tab, 700).await?;
    let later = capture(env, tab, "ripple-reduced-held").await?;
    check_eq!(
        [
            later.sample(near[0], near[1])?,
            later.sample(far[0], far[1])?
        ],
        stable,
        "reduced hold stays static"
    );
    move_canvas(tab, 2., 2.).await?;
    tab.mouse_up().await?;
    pressed(tab, None).await?;
    ready(tab, "d.button_actions === 1").await?;
    check_eq!(
        bounds(tab, FALLBACK).await?,
        rect,
        "ripple preserves target bounds"
    );
    Ok(
        json!({"bounds":rect,"near":near,"far":far,"base":base,"token":token,"early":[early_near,early_far],"full":[full_near,full_far],"released":released_near,"corner":corner,"reduced":stable,"actions":1}),
    )
}
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1244, 2.).await?;
    let result:Result<()>=async{
        reduced_motion(&tab,false).await?;
        let focus=focus_case(env,&tab,url).await?;
        let states=state_case(env,&tab,url).await?;
        let ripple=ripple_case(env,&tab,url).await?;
        let errors=tab.errors();check!(errors.is_empty(),"Interaction page errors: {errors:?}");
        env.write_json("browser-material-interaction-foundation.json",&json!({"browser":chrome.version,"steps":STEPS,"focus":focus,"states":states,"ripple":ripple,"errors":errors}))
    }.await;
    if let Err(error) = &result {
        let _=env.write_json("material-interaction-foundation-failure.json",&json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),"dom":dom(&tab).await.ok()}));
        let _ = tab
            .screenshot(&env.artifact("material-interaction-foundation-failure.png"))
            .await;
    }
    result
}
