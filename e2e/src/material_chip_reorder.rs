//! Browser evidence for the controlled chip reorder example.
use super::material_chips::{drag_move, drop_at};
use super::material_list_corners::reduced_motion;
use super::material_time_input::{
    activate, ax, ax_tree, bounds, contains, focus_projected, focused, resize, Raster,
};
use super::{focus, state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, Env};
use anyhow::{bail, Result};
use serde_json::{json, Value};

const SHOW: &str = "chip-reorder-show";
const BACK: &str = "chip-reorder-back";
const SCROLL: &str = "chip-reorder-scroll";
const CHEN: &str = "chip-reorder-chen";
const MEI: &str = "chip-reorder-mei";
const CC: &str = "chip-reorder-cc";
const CC_MARKER: &str = "chip-reorder-cc-reorder-marker";
const LIN: &str = "chip-reorder-lin";
const TAN: &str = "chip-reorder-tan";

async fn ready(tab: &Tab, predicate: &str) -> Result<Value> {
    until(tab, &format!("(d => {predicate})(s.chip_demo.reorder)")).await?;
    tab.settle().await?;
    Ok(state(tab).await?["chip_demo"]["reorder"].clone())
}
async fn point(tab: &Tab, id: &str) -> Result<[f64; 2]> {
    fractional_point(tab, id, 0.5).await
}

async fn fractional_point(tab: &Tab, id: &str, x: f64) -> Result<[f64; 2]> {
    let b = bounds(tab, id).await?;
    let c = tab.canvas_box().await?;
    Ok([c[0] + b[0] + b[2] * x, c[1] + b[1] + b[3] * 0.5])
}
async fn reveal(tab: &Tab, viewport: &str, id: &str) -> Result<()> {
    for _ in 0..16 {
        let v = bounds(tab, viewport).await?;
        let b = bounds(tab, id).await?;
        if contains(v, b) {
            return Ok(());
        }
        let c = tab.canvas_box().await?;
        tab.mouse_move(c[0] + v[0] + v[2] / 2., c[1] + v[1] + v[3] / 2.)
            .await?;
        tab.wheel(0., if b[1] < v[1] { -120. } else { 120. })
            .await?;
        tab.settle().await?;
    }
    bail!("could not reveal {id} inside {viewport}")
}
async fn start_drag(tab: &Tab, from: &str, [tx, ty]: [f64; 2]) -> Result<()> {
    let [x, y] = point(tab, from).await?;
    tab.mouse_move(x, y).await?;
    tab.mouse_down().await?;
    drag_move(tab, [x + (tx - x) * 0.5, y + (ty - y) * 0.5]).await?;
    drag_move(tab, [tx, ty]).await
}
async fn touch(tab: &Tab, phase: &str, at: Option<[f64; 2]>) -> Result<()> {
    let points = at.map_or_else(Vec::new, |[x, y]| vec![json!({"x":x,"y":y,"id":1})]);
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":phase,"touchPoints":points}),
    )
    .await?;
    Ok(())
}

/// Exercises actual trusted browser input; touch and accessibility speech are not physical-device proof.
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        "M468",
        "controlled chip reorder, cancellation and accessible compact controls",
    );
    let tab = chrome.page(960, 1800, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    reduced_motion(&tab, true).await?;
    activate(&tab, "chip-demo-show").await?;
    reveal(&tab, "chip-demo-preview", SHOW).await?;
    focus_projected(&tab, SHOW).await?;
    tab.press("Enter").await?;
    ready(&tab, "d.visible && d.moves === 0 && d.removals === 0").await?;
    resize(&tab, 960, 804).await?;
    reveal(&tab, SCROLL, CHEN).await?;
    let [x, y] = point(&tab, CHEN).await?;
    tab.click(x, y).await?;
    let before = ready(
        &tab,
        "d.selected === 'chip-reorder-chen' && d.edits === 1 && d.removals === 0",
    )
    .await?;
    focus(&tab, CHEN, "surface").await?;
    reveal(&tab, SCROLL, LIN).await?;
    let after_lin = fractional_point(&tab, &format!("{LIN}-chip"), 0.75).await?;
    start_drag(&tab, CHEN, after_lin).await?;
    ready(&tab, "d.dragging && d.moves === 0 && d.edits === 1").await?;
    drop_at(&tab, after_lin).await?;
    let same = ready(
        &tab,
        "d.moves === 1 && d.removals === 0 && d.selected === 'chip-reorder-chen'",
    )
    .await?;
    check!(
        same["fields"]["to"] == json!([MEI, LIN, CHEN])
            && same["fields"]["cc"] == before["fields"]["cc"],
        "same-field drag changes To only"
    );
    reveal(&tab, SCROLL, TAN).await?;
    let before_tan = fractional_point(&tab, &format!("{TAN}-chip"), 0.25).await?;
    start_drag(&tab, CHEN, before_tan).await?;
    let moving = ready(&tab, "d.dragging && d.moves === 1 && d.removals === 0").await?;
    let marker = bounds(&tab, CC_MARKER).await?;
    check!(
        contains(bounds(&tab, CC).await?, marker) && marker[2] > 0. && marker[3] > 0.,
        "cross-field marker appears inside Cc"
    );
    check!(
        moving["fields"] == same["fields"],
        "preview keeps caller order"
    );
    let path = env.artifact("material-chip-reorder-moving.png");
    tab.screenshot(&path).await?;
    let primary: [u8; 4] =
        serde_json::from_value(state(&tab).await?["display_contrast"]["theme"]["primary"].clone())?;
    let [r, g, b, _] = primary;
    let icon = bounds(&tab, "chip-reorder-chen-remove-icon").await?;
    let image = Raster::read(&tab, path).await?;
    check!(
        image.colors(icon)?.get(&[r, g, b]).copied().unwrap_or(0) > 20,
        "dragged recipient paints the remove icon with Primary"
    );
    drop_at(&tab, before_tan).await?;
    let cross = ready(&tab, "d.moves === 2 && d.removals === 0 && d.selected === 'chip-reorder-chen' && d.fields.cc.includes('chip-reorder-chen') && !d.fields.to.includes('chip-reorder-chen')").await?;
    check!(
        cross["fields"]["cc"] == json!([CHEN, TAN]),
        "Cc receives Chen before Tan"
    );
    focus(&tab, CHEN, "surface").await?;
    let [x, y] = point(&tab, CHEN).await?;
    tab.mouse_move(x, y).await?;
    tab.mouse_down().await?;
    let moved = [x + 24., y + 16.];
    drag_move(&tab, moved).await?;
    ready(&tab, "d.dragging && d.moves === 2").await?;
    tab.press("Escape").await?;
    drop_at(&tab, moved).await?;
    let canceled = ready(&tab, "!d.dragging && d.moves === 2 && d.removals === 0").await?;
    check!(canceled["fields"] == cross["fields"], "Escape cancels drag");
    let [x, y] = point(&tab, CHEN).await?;
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(x, y).await?;
    tab.mouse_down().await?;
    let outside = [canvas[0] + 2., canvas[1] + 2.];
    drag_move(&tab, outside).await?;
    ready(&tab, "d.dragging && d.moves === 2").await?;
    drop_at(&tab, outside).await?;
    let invalid = ready(&tab, "!d.dragging && d.moves === 2 && d.removals === 0").await?;
    check!(
        invalid["fields"] == cross["fields"],
        "outside drop preserves order"
    );
    tab.screenshot(&env.artifact("material-chip-reorder-wide.png"))
        .await?;
    let wide_ax = ax_tree(&tab).await?;
    ax(&wide_ax, "button", "小陳")?;
    ax(&wide_ax, "button", "移除小陳")?;
    env.write_json("material-chip-reorder-wide-ax.json", &json!(wide_ax))?;
    for id in [
        "chip-reorder-theme",
        "chip-reorder-rtl",
        "chip-reorder-large",
    ] {
        activate(&tab, id).await?;
    }
    ready(&tab, "d.rtl && d.text_scale === 2").await?;
    resize(&tab, 320, 800).await?;
    focus_projected(&tab, "chip-reorder-move-field").await?;
    tab.press("Enter").await?;
    let compact = ready(
        &tab,
        "d.moves === 3 && d.removals === 0 && d.fields.to.includes('chip-reorder-chen')",
    )
    .await?;
    reveal(&tab, SCROLL, CHEN).await?;
    focused(&tab, CHEN).await?;
    reveal(&tab, SCROLL, MEI).await?;
    let at = point(&tab, CHEN).await?;
    let before_mei = fractional_point(&tab, &format!("{MEI}-chip"), 0.75).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    touch(&tab, "touchStart", Some(at)).await?;
    touch(&tab, "touchMove", Some(before_mei)).await?;
    ready(&tab, "d.dragging && d.moves === 3").await?;
    touch(&tab, "touchCancel", None).await?;
    let touch_cancel = ready(&tab, "!d.dragging && d.moves === 3 && d.removals === 0").await?;
    check!(
        touch_cancel["fields"] == compact["fields"],
        "emulated touch cancellation preserves order"
    );
    touch(&tab, "touchStart", Some(at)).await?;
    touch(&tab, "touchMove", Some(before_mei)).await?;
    ready(&tab, "d.dragging && d.moves === 3").await?;
    touch(&tab, "touchEnd", None).await?;
    let touch_move = ready(&tab, "!d.dragging && d.moves === 4 && d.removals === 0").await?;
    check!(
        touch_move["fields"]["to"] == json!([CHEN, MEI, LIN]),
        "RTL touch reorders within To"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false,"maxTouchPoints":1}),
    )
    .await?;
    tab.screenshot(&env.artifact("material-chip-reorder-compact.png"))
        .await?;
    let compact_ax = ax_tree(&tab).await?;
    ax(&compact_ax, "button", "小陳")?;
    ax(&compact_ax, "button", "移除小陳")?;
    env.write_json("material-chip-reorder-compact-ax.json", &json!(compact_ax))?;

    resize(&tab, 320, 440).await?;
    focus_projected(&tab, "chip-reorder-move-field").await?;
    tab.press("Tab").await?;
    focused(&tab, CHEN).await?;
    check!(
        contains([0., 0., 320., 440.], bounds(&tab, CHEN).await?),
        "short 320 dp RTL viewport scrolls the focused chip into view"
    );
    resize(&tab, 320, 800).await?;
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(canvas[0] + 4., canvas[1] + 8.).await?;
    tab.wheel(0., -900.).await?;
    tab.settle().await?;
    activate(&tab, BACK).await?;
    until(&tab, "!s.chip_demo.reorder.visible").await?;
    focused(&tab, SHOW).await?;
    check!(tab.errors().is_empty(), "chip reorder page has no errors");
    env.write_json("material-chip-reorder.json", &json!({"before":before,"same":same,"cross":cross,"canceled":canceled,"invalid":invalid,"compact":compact,"touch_cancel":touch_cancel,"touch_move":touch_move,"limits":["emulated touch, not physical input or spoken accessibility"]}))?;
    Ok(())
}
