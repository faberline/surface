//! Shared elevation specimens measured in real Gallery pixels.
use super::{
    material_badge::visible_click,
    material_list_corners::distance,
    material_time_input::{activate, bounds, focus_projected, focused, resize, Raster},
    material_web_contrast::{contrast, media_scheme, palette_with_disabled},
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

pub(super) const STEPS: [&str; 2] = ["M519", "M520"];
type Rect = [f64; 4];
type Rgb = [u8; 3];

async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 1100, 1600).await?;
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    visible_click(tab, "elevation-foundation-show").await?;
    until(tab, "s.elevation_foundation.visible").await?;
    tab.settle().await
}
async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-elevation-foundation-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}
fn rgb(v: &Value) -> Result<Rgb> {
    let rgba: [u8; 4] = serde_json::from_value(v.clone()).context("RGBA palette role")?;
    Ok([rgba[0], rgba[1], rgba[2]])
}
// Fixed coordinates are relative to each identical 72 x 56 caster.
// They cover both sides, bottom, and both rounded-corner diagonals.
fn grid(image: &Raster, [x, y, w, h]: Rect) -> Result<Vec<Rgb>> {
    [
        (-2., 28.),
        (-5., 28.),
        (74., 28.),
        (77., 28.),
        (36., 58.),
        (36., 61.),
        (36., 66.),
        (-2., -2.),
        (74., -2.),
        (-2., 58.),
        (74., 58.),
    ]
    .into_iter()
    .map(|(dx, dy)| {
        check!(
            (w - 72.).abs() < 0.1 && (h - 56.).abs() < 0.1,
            "fixed caster geometry"
        );
        image.sample(x + dx, y + dy)
    })
    .collect()
}
fn darkening(grid: &[Rgb], background: Rgb) -> u32 {
    grid.iter()
        .map(|p| {
            p.iter()
                .zip(background)
                .map(|(v, b)| u32::from(b.saturating_sub(*v)))
                .sum::<u32>()
        })
        .sum()
}
async fn measured(tab: &Tab, image: &Raster, id: &str) -> Result<Value> {
    let rect = bounds(tab, id).await?;
    let stage = bounds(tab, &format!("{id}-stage")).await?;
    let background = image.sample(stage[0] + 4., stage[1] + 4.)?;
    let pixels = grid(image, rect)?;
    Ok(
        json!({"id":id,"bounds":rect,"stage":stage,"background":background,"grid":pixels,"darkening":darkening(&pixels,background)}),
    )
}
async fn normal(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M519",
        "Elevation levels, independent shadow layers and ancestor clip paint in the Gallery",
    );
    media_scheme(tab, false, false, Some("light")).await?;
    open(tab, url).await?;
    focus_projected(tab, "elevation-foundation-back").await?;
    focused(tab, "elevation-foundation-back").await?;
    let image = capture(env, tab, "light-wide").await?;
    let mut levels = Vec::new();
    for level in 0..=5 {
        let item = measured(tab, &image, &format!("elevation-level-{level}")).await?;
        if level > 0 {
            check!(
                item["darkening"].as_u64().unwrap_or(0) > 0,
                "Level {level} casts a visible halo"
            );
        }
        levels.push(item);
    }
    let zero = &levels[0];
    check_eq!(
        zero["darkening"].as_u64(),
        Some(0),
        "Level 0 has no halo at the sampled points"
    );
    let mut isolated = Vec::new();
    for level in [3, 5] {
        let mut sample = Vec::new();
        for kind in ["ambient", "key", "combined"] {
            sample
                .push(measured(tab, &image, &format!("elevation-isolated-{level}-{kind}")).await?);
        }
        let a = sample[0]["darkening"].as_u64().context("ambient ink")?;
        let k = sample[1]["darkening"].as_u64().context("key ink")?;
        let both = sample[2]["darkening"].as_u64().context("combined ink")?;
        check!(
            a > 0 && k > 0,
            "Level {level} has visible independent shadow layers: {a}, {k}"
        );
        check!(
            both >= a && both >= k,
            "Level {level} combined layers retain both shadow contributions: {a}, {k}, {both}"
        );
        isolated.push(json!(sample));
    }
    let clip = bounds(tab, "elevation-clip").await?;
    let caster = bounds(tab, "elevation-clip-caster").await?;
    check!(
        caster[0] + caster[2] > clip[0] + clip[2],
        "caster crosses the ancestor clip"
    );
    let outside = image.sample(clip[0] + clip[2] + 4., clip[1] + 20.)?;
    let outside_reference = image.sample(clip[0] + clip[2] + 16., clip[1] + 20.)?;
    check!(
        distance(outside, outside_reference) <= 3,
        "ancestor clip excludes the caster and shadow outside its bounds"
    );
    let round = bounds(tab, "elevation-level-3").await?;
    let face = image.sample(round[0] + round[2] / 2., round[1] + round[3] / 2.)?;
    let corner = image.sample(round[0] + 1., round[1] + 1.)?;
    check!(
        distance(face, corner) > 3,
        "rounded caster corner does not paint as a square"
    );
    Ok(
        json!({"levels":levels,"isolated":isolated,"clip":clip,"caster":caster,"outside":outside,"outside_reference":outside_reference,"face":face,"corner":corner}),
    )
}
async fn forced(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M520",
        "Host Canvas and CanvasText replace shadows with a visible boundary",
    );
    media_scheme(tab, true, false, Some("dark")).await?;
    open(tab, url).await?;
    let appearance = contrast(tab, "forced").await?;
    let palette = palette_with_disabled(tab, &appearance).await?;
    activate(tab, "elevation-foundation-theme").await?;
    activate(tab, "elevation-foundation-host").await?;
    until(
        tab,
        "s.elevation_foundation.host_requested && s.elevation_foundation.host_available",
    )
    .await?;
    focused(tab, "elevation-foundation-host").await?;
    let image = capture(env, tab, "forced-dark-wide").await?;
    let canvas = rgb(&palette["pairs"]["canvas"]["background"])?;
    let ink = rgb(&palette["pairs"]["canvas"]["foreground"])?;
    check!(
        distance(canvas, ink) > 30,
        "host Canvas and CanvasText are visibly distinct"
    );
    let mut specimens = Vec::new();
    for id in [
        "elevation-level-0",
        "elevation-level-1",
        "elevation-level-2",
        "elevation-level-3",
        "elevation-level-4",
        "elevation-level-5",
        "elevation-isolated-3-ambient",
        "elevation-isolated-3-key",
        "elevation-isolated-3-combined",
        "elevation-isolated-5-ambient",
        "elevation-isolated-5-key",
        "elevation-isolated-5-combined",
    ] {
        let rect = bounds(tab, id).await?;
        let pixels = grid(&image, rect)?;
        check!(
            pixels.iter().all(|p| distance(*p, canvas) <= 3),
            "{id} has no visible shadow in the sampled region"
        );
        let face = image.sample(rect[0] + rect[2] / 2., rect[1] + rect[3] / 2.)?;
        let edge = image.sample(rect[0] + rect[2] / 2., rect[1] + 0.5)?;
        check!(distance(face, canvas) <= 3, "{id} face uses host Canvas");
        check!(
            distance(edge, ink) <= 8,
            "{id} boundary uses host CanvasText: {edge:?}, {ink:?}"
        );
        specimens.push(json!({"id":id,"bounds":rect,"grid":pixels,"face":face,"edge":edge}));
    }
    activate(tab, "elevation-foundation-rtl").await?;
    activate(tab, "elevation-foundation-large-text").await?;
    resize(tab, 320, 900).await?;
    until(
        tab,
        "s.elevation_foundation.rtl && s.elevation_foundation.text_scale === 2",
    )
    .await?;
    focus_projected(tab, "elevation-foundation-back").await?;
    focused(tab, "elevation-foundation-back").await?;
    capture(env, tab, "forced-dark-rtl-200").await?;
    Ok(
        json!({"palette":palette,"specimens":specimens,"compact_viewport":[320,900],"state":state(tab).await?["elevation_foundation"]}),
    )
}
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 1644, 2.).await?;
    let normal = normal(env, &tab, url).await?;
    let forced = forced(env, &tab, url).await?;
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "Elevation qualification page errors: {errors:?}"
    );
    env.write_json("browser-material-elevation-foundation-qualification.json", &json!({"browser":chrome.version,"steps":STEPS,"normal":normal,"forced":forced,"errors":errors}))
}
