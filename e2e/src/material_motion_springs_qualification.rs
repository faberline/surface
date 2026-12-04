//! Shared motion presets and real corner paint in the Gallery.
use super::{
    material_badge::visible_click,
    material_list_corners::{distance, freeze, leave_rows, reduced_motion, tick},
    material_time_input::{activate, bounds, focus_projected, focused, resize, Raster},
    state, until,
};
use crate::{
    browser::{Chrome, Tab},
    check,
    check::step,
    check_eq, Env,
};
use anyhow::{Context, Result};
use serde_json::{json, Value};

pub(super) const STEPS: [&str; 2] = ["M517", "M518"];
const SAMPLE: &str = "motion-springs-demo-sample";

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.motion_springs)")).await?;
    tab.settle().await
}
async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 820).await?;
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    visible_click(tab, "motion-springs-demo-show").await?;
    ready(tab, "d.visible && !d.expanded && d.changes === 0").await
}
async fn table(tab: &Tab) -> Result<Value> {
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let nodes = dom["dom"]["nodes"].as_array().context("DOM nodes")?;
    let mut entries = Vec::new();
    for (scheme, track, values) in [
        (
            "standard",
            "spatial",
            [(1400, "0.9"), (700, "0.9"), (300, "0.9")],
        ),
        (
            "standard",
            "effects",
            [(3800, "1.0"), (1600, "1.0"), (800, "1.0")],
        ),
        (
            "expressive",
            "spatial",
            [(800, "0.6"), (380, "0.8"), (200, "0.8")],
        ),
        (
            "expressive",
            "effects",
            [(3800, "1.0"), (1600, "1.0"), (800, "1.0")],
        ),
    ] {
        for (i, (speed, label)) in [("fast", "快"), ("default", "一般"), ("slow", "慢")]
            .into_iter()
            .enumerate()
        {
            let id = format!("motion-springs-{scheme}-{track}-{speed}");
            let expected = format!(
                "{} {label}  {} / {}",
                if track == "spatial" {
                    "空間"
                } else {
                    "效果"
                },
                values[i].0,
                values[i].1
            );
            let node = nodes
                .iter()
                .find(|node| node["stable_id"] == id)
                .with_context(|| format!("table node {id}"))?;
            check_eq!(
                node["text"].as_str(),
                Some(expected.as_str()),
                "motion table {id}"
            );
            entries.push(json!({"id":id,"text":expected}));
        }
    }
    Ok(json!(entries))
}
async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-motion-springs-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}
// Count face-colored pixels in a fixed corner patch, using the sample's own face color.
fn corner_ink(image: &Raster, [x, y, w, h]: [f64; 4]) -> Result<usize> {
    check!(w >= 64. && h >= 48., "sample retains a usable target");
    let face = image.sample(x + w / 2., y + 8.)?;
    let mut count = 0;
    for dy in 4..28 {
        for dx in 4..28 {
            if distance(
                image.sample(x + f64::from(dx) + 0.5, y + f64::from(dy) + 0.5)?,
                face,
            ) <= 12
            {
                count += 1;
            }
        }
    }
    Ok(count)
}
async fn normal(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step("M517", "Motion schemes show their tokens and a spatial spring reverses from its current corner paint");
    open(tab, url).await?;
    let tokens = table(tab).await?;
    leave_rows(tab).await?;
    focus_projected(tab, SAMPLE).await?;
    freeze(tab).await?;
    let rect = bounds(tab, SAMPLE).await?;
    let start = corner_ink(&capture(env, tab, "normal-start").await?, rect)?;
    tab.press("Enter").await?;
    ready(tab, "d.expanded && d.changes === 1").await?;
    focused(tab, SAMPLE).await?;
    tick(tab, 55).await?;
    let middle = corner_ink(&capture(env, tab, "normal-expanding").await?, rect)?;
    tab.press("Enter").await?;
    ready(tab, "!d.expanded && d.changes === 2").await?;
    let reversal = corner_ink(&capture(env, tab, "normal-reversal").await?, rect)?;
    tick(tab, 110).await?;
    let returning = corner_ink(&capture(env, tab, "normal-returning").await?, rect)?;
    tick(tab, 900).await?;
    let returned = corner_ink(&capture(env, tab, "normal-returned").await?, rect)?;
    tab.press("Enter").await?;
    ready(tab, "d.expanded && d.changes === 3").await?;
    tick(tab, 1800).await?;
    let end = corner_ink(&capture(env, tab, "normal-end").await?, rect)?;
    focused(tab, SAMPLE).await?;
    check!(
        middle > start && middle < end,
        "intermediate corner ink lies between settled endpoints: {start}, {middle}, {end}"
    );
    check!(
        reversal.abs_diff(middle) <= 5,
        "reversal keeps its current paint: {middle}, {reversal}"
    );
    check!(
        returning < middle && returning > returned,
        "corner visibly returns after reversal: {middle}, {returning}, {returned}"
    );
    check!(
        returned.abs_diff(start) <= 5,
        "return settles at original corner: {start}, {returned}"
    );
    check_eq!(
        bounds(tab, SAMPLE).await?,
        rect,
        "motion keeps focused target geometry"
    );
    Ok(
        json!({"table":tokens,"bounds":rect,"corner_ink":{"start":start,"middle":middle,"reversal":reversal,"returning":returning,"returned":returned,"end":end},"state":state(tab).await?["motion_springs"]}),
    )
}
async fn reduced(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M518",
        "Reduced motion settles the focused corner immediately in compact RTL at 200 percent",
    );
    reduced_motion(tab, true).await?;
    open(tab, url).await?;
    activate(tab, "motion-springs-demo-rtl").await?;
    activate(tab, "motion-springs-demo-large-text").await?;
    ready(tab, "d.rtl && d.text_scale === 2").await?;
    resize(tab, 320, 700).await?;
    leave_rows(tab).await?;
    focus_projected(tab, SAMPLE).await?;
    freeze(tab).await?;
    let rect = bounds(tab, SAMPLE).await?;
    let start = corner_ink(&capture(env, tab, "reduced-start").await?, rect)?;
    tab.press("Enter").await?;
    ready(tab, "d.expanded && d.changes === 1").await?;
    focused(tab, SAMPLE).await?;
    let immediate = corner_ink(&capture(env, tab, "reduced-immediate").await?, rect)?;
    tick(tab, 55).await?;
    let later = corner_ink(&capture(env, tab, "reduced-later").await?, rect)?;
    check!(
        immediate > start,
        "reduced motion reaches the smaller corner immediately: {start}, {immediate}"
    );
    check_eq!(
        immediate,
        later,
        "reduced motion has no subsequent interpolated corner"
    );
    check_eq!(
        bounds(tab, SAMPLE).await?,
        rect,
        "reduced motion keeps target geometry"
    );
    Ok(
        json!({"viewport":[320,700],"rtl":true,"text_scale":2,"reduced_motion":true,"bounds":rect,"corner_ink":{"start":start,"immediate":immediate,"later":later},"state":state(tab).await?["motion_springs"]}),
    )
}
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 864, 2.).await?;
    reduced_motion(&tab, false).await?;
    let normal = normal(env, &tab, url).await?;
    let reduced = reduced(env, &tab, url).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "Motion springs page errors: {errors:?}");
    env.write_json("browser-material-motion-springs-qualification.json", &json!({"browser":chrome.version,"steps":STEPS,"normal":normal,"reduced":reduced,"errors":errors}))
}
