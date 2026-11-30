//! Browser proof for Regular and Bold font rendering in the Gallery.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{activate, bounds, contains, focused, resize, Raster};
use super::{state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "font-weight-demo-show";
const THEME: &str = "font-weight-demo-theme";
const CARD: &str = "font-weight-demo";
const REGULAR: &str = "font-weight-demo-regular";
const BOLD: &str = "font-weight-demo-bold";
const SAMPLE: &str = "Surface 繁體中文";
const STEM: &str = "material-typography-font-weight";

type Rect = [f64; 4];
type Rgb = [u8; 3];

pub(super) const STEPS: [&str; 2] = ["M383", "M384"];

async fn specimen(tab: &Tab, id: &str) -> Result<Value> {
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    let node = export["dom"]["nodes"]
        .as_array()
        .context("Gallery DOM nodes")?
        .iter()
        .find(|node| node["stable_id"] == id)
        .with_context(|| format!("Gallery DOM node {id}"))?;
    Ok(node.clone())
}

async fn route(tab: &Tab, url: &str, width: u32, height: u32, dark: bool) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, width, height).await?;
    activate(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    activate(tab, SHOW).await?;
    until(tab, "s.section === 4").await?;
    focused(tab, "font-weight-demo-back").await?;
    if dark {
        activate(tab, THEME).await?;
        until(tab, "s.dark").await?;
    }
    check_eq!(
        state(tab).await?["dark"],
        dark,
        "the requested theme is active"
    );
    Ok(())
}

fn metrics(node: &Value, expected_weight: u64) -> Result<(f64, f64, Rgb)> {
    check_eq!(
        node["text"].as_str(),
        Some(SAMPLE),
        "both specimens use the same text"
    );
    let recorded_weight = &node["style"]["font_weight"];
    let actual_weight = if recorded_weight.is_null() {
        400
    } else {
        recorded_weight.as_u64().context("font weight")?
    };
    check_eq!(
        actual_weight,
        expected_weight,
        "the specimen uses the requested font weight"
    );
    let font_size = node["style"]["font_size"].as_f64().context("font size")?;
    let line_height = node["style"]["line_height"]
        .as_f64()
        .context("line height")?;
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(node["style"]["foreground"].clone())?;
    check_eq!(a, 255, "specimen foreground is opaque");
    Ok((font_size, line_height, [r, g, b]))
}

fn ink_pixels(image: &Raster, rect: Rect, color: Rgb) -> Result<usize> {
    let colors = image.colors(rect)?;
    Ok(colors
        .iter()
        .filter(|(sample, _)| {
            sample
                .iter()
                .zip(color)
                .all(|(actual, expected)| actual.abs_diff(expected) <= 8)
        })
        .map(|(_, count)| count)
        .sum())
}

async fn capture(env: &Env, tab: &Tab, label: &str) -> Result<Value> {
    let canvas = tab.canvas_box().await?;
    let viewport = [0., 0., canvas[2], canvas[3]];
    let card = bounds(tab, CARD).await?;
    let regular_rect = bounds(tab, REGULAR).await?;
    let bold_rect = bounds(tab, BOLD).await?;
    check!(
        contains(viewport, card),
        "font weight card is fully visible: {card:?}"
    );
    check!(
        contains(card, regular_rect),
        "Regular text stays inside its card"
    );
    check!(contains(card, bold_rect), "Bold text stays inside its card");

    let regular = specimen(tab, REGULAR).await?;
    let bold = specimen(tab, BOLD).await?;
    let (regular_size, regular_line, color) = metrics(&regular, 400)?;
    let (bold_size, bold_line, bold_color) = metrics(&bold, 700)?;
    check_eq!(
        regular_size,
        bold_size,
        "both weights use the same font size"
    );
    check_eq!(
        regular_line,
        bold_line,
        "both weights use the same line height"
    );
    check_eq!(color, bold_color, "both weights use the same foreground");
    check_eq!(regular_size, 16., "both specimens use the 16 dp type size");
    check_eq!(
        regular_line,
        24.,
        "both specimens use the 24 dp line height"
    );

    let filename = format!("{STEM}-{label}.png");
    let path = env.artifact(&filename);
    tab.screenshot(&path).await?;
    let image = Raster::read(tab, path).await?;
    let regular_ink = ink_pixels(&image, regular_rect, color)?;
    let bold_ink = ink_pixels(&image, bold_rect, color)?;
    check!(
        regular_ink >= 12,
        "Regular glyphs appear in the screenshot: {regular_ink}"
    );
    check!(
        bold_ink > regular_ink,
        "Bold paints more foreground pixels: {bold_ink} > {regular_ink}"
    );

    Ok(json!({
        "canvas":canvas,
        "device_pixel_ratio":tab.eval("devicePixelRatio").await?,
        "card":card,
        "regular":{"bounds":regular_rect,"weight":400,"font_size":regular_size,
            "line_height":regular_line,"foreground":color,"ink_pixels":regular_ink},
        "bold":{"bounds":bold_rect,"weight":700,"font_size":bold_size,
            "line_height":bold_line,"foreground":bold_color,"ink_pixels":bold_ink},
        "screenshot":filename
    }))
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 844, 2.0).await?;
    step(
        STEPS[0],
        "Regular and Bold font assets paint at the same size in light mode",
    );
    route(&tab, url, 960, 800, false).await?;
    let light = capture(env, &tab, "wide-light").await?;

    step(
        STEPS[1],
        "Regular and Bold remain distinct and unclipped in compact dark mode",
    );
    route(&tab, url, 320, 720, true).await?;
    let dark = capture(env, &tab, "compact-dark").await?;
    activate(&tab, "font-weight-demo-back").await?;
    until(&tab, "s.section === 3").await?;
    focused(&tab, SHOW).await?;

    env.write_json(
        "material-typography-font-weight.json",
        &json!({"light":light,"dark":dark}),
    )?;
    Ok(())
}
