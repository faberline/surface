//! Real browser system colors through Material slider Canvas paint and AX.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_list_corners::reduced_motion;
use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, resize,
};
use super::material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend};
use super::material_web_contrast_png::{CanvasPng, Rect, Rgb};
use super::{state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M481", "M482"];

const STANDARD_SHOW: &str = "slider-demo-show";
const FORMS_SHOW: &str = "slider-forms-demo-show";
const RANGE_SHOW: &str = "range-slider-demo-show";
const RANGE_THEME: &str = "range-slider-demo-theme";
const RANGE_RTL: &str = "range-slider-demo-rtl";
const RANGE_LARGE: &str = "range-slider-demo-large-text";
const INSET_SHOW: &str = "slider-inset-demo-show";
const VERTICAL_CENTERED_SHOW: &str = "vertical-centered-slider-demo-show";
const RANGE_ID: &str = "range-slider-demo-continuous";
const RANGE_DISABLED: &str = "range-slider-demo-disabled";
const RANGE_UPPER: &str = "range-slider-demo-continuous-upper";

fn rgba(value: &Value, role: &str) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).with_context(|| format!("CSS system color {role}"))
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn composite(base: Rgb, role: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(base, role)
}

async fn canvas_backdrop(image: &CanvasPng, canvas: [u8; 4]) -> Result<Rgb> {
    check_eq!(canvas[3], 255, "the measured Canvas role is opaque");
    let actual = image.sample(1., 1.)?;
    check_eq!(
        actual,
        rgb(canvas),
        "the clear surface paints the Canvas role"
    );
    Ok(actual)
}

fn center([x, y, w, h]: Rect) -> [f64; 2] {
    [x + w / 2., y + h / 2.]
}

async fn node_color(tab: &Tab, id: &str, field: &str) -> Result<[u8; 4]> {
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    let node = find_node(&export, id)?;
    let value = match field {
        "background" | "foreground" | "border_color" => &node["style"][field],
        "focus_color" => &node["focus_color"],
        "fill_contour" => &node["fill_contour"]["color"],
        other => anyhow::bail!("unsupported exported slider color field {other}"),
    };
    serde_json::from_value(value.clone())
        .with_context(|| format!("exported {field} color for {id}"))
}

async fn expect_color(tab: &Tab, id: &str, field: &str, expected: [u8; 4]) -> Result<()> {
    check_eq!(
        node_color(tab, id, field).await?,
        expected,
        "{id} exports its actual {field} role color"
    );
    Ok(())
}

async fn pixel(image: &CanvasPng, tab: &Tab, id: &str) -> Result<Rgb> {
    let [x, y] = center(bounds(tab, id).await?);
    image.sample(x, y)
}

async fn forced_colors(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    palette_with_disabled(tab, &appearance).await
}

async fn normal_colors(tab: &Tab, scheme: &str) -> Result<()> {
    media_scheme(tab, false, false, Some(scheme)).await?;
    contrast(tab, "normal").await?;
    Ok(())
}

async fn open_fixture(tab: &Tab, url: &str, show: &str, state_key: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1900).await?;
    reduced_motion(tab, true).await?;
    until(tab, &format!("s.section === 0 && !s.{state_key}.visible")).await?;
    activate(tab, show).await?;
    until(tab, &format!("s.{state_key}.visible")).await?;
    Ok(())
}

async fn standard(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open_fixture(tab, url, STANDARD_SHOW, "slider_demo").await?;
    let css = forced_colors(tab, "light").await?;
    focus_projected(tab, "slider-demo-m").await?;
    until(tab, "s.slider_demo.engaged[2]").await?;
    focused(tab, "slider-demo-m").await?;

    let canvas = rgba(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let canvas_text = rgba(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let highlight = rgba(&css["pairs"]["highlight"]["background"], "Highlight")?;
    let highlight_text = rgba(&css["pairs"]["highlight"]["foreground"], "HighlightText")?;
    let button_face = rgba(&css["pairs"]["button"]["background"], "ButtonFace")?;
    let button_text = rgba(&css["pairs"]["button"]["foreground"], "ButtonText")?;
    let gray = rgba(&css["disabled_text"]["rgba"], "GrayText")?;

    for (id, role) in [
        ("slider-demo-m-active", highlight),
        ("slider-demo-m-handle", highlight),
        ("slider-demo-m-inactive", canvas),
        ("slider-demo-s-tick-1", highlight_text),
        ("slider-demo-disabled-active", gray),
        ("slider-demo-disabled-handle", gray),
        ("slider-demo-m-label", button_face),
        ("slider-demo-m-label-text", button_text),
    ] {
        expect_color(
            tab,
            id,
            if id.ends_with("label-text") {
                "foreground"
            } else {
                "background"
            },
            role,
        )
        .await?;
    }
    expect_color(tab, "slider-demo-m-inactive", "border_color", canvas_text).await?;
    expect_color(tab, "slider-demo-m-focus", "focus_color", canvas_text).await?;
    check_eq!(
        node_color(tab, "slider-demo-m-inactive", "background").await?,
        canvas,
        "inactive support keeps the complete Canvas role"
    );

    let label = bounds(tab, "slider-demo-m-label").await?;
    let label_text = bounds(tab, "slider-demo-m-label-text").await?;
    check!(
        contains(label, label_text),
        "the focused ButtonText remains inside its ButtonFace value label"
    );
    let image = CanvasPng::capture_file(
        env,
        tab,
        "browser-material-slider-system-standard-forced.png",
        2.,
    )
    .await?;
    let canvas_pixel = canvas_backdrop(&image, canvas).await?;
    let active_ink = composite(canvas_pixel, highlight);
    let tick_ink = composite(active_ink, highlight_text);
    let disabled_ink = composite(canvas_pixel, gray);
    let button_fill = composite(canvas_pixel, button_face);
    let button_ink = composite(button_fill, button_text);
    let active_pixel = pixel(&image, tab, "slider-demo-m-active").await?;
    let handle_pixel = pixel(&image, tab, "slider-demo-m-handle").await?;
    let inactive_pixel = pixel(&image, tab, "slider-demo-m-inactive").await?;
    let tick_pixel = pixel(&image, tab, "slider-demo-s-tick-1").await?;
    let disabled_track_pixel = pixel(&image, tab, "slider-demo-disabled-active").await?;
    let disabled_handle_pixel = pixel(&image, tab, "slider-demo-disabled-handle").await?;
    check_eq!(
        active_pixel,
        active_ink,
        "Standard active span paints the measured Highlight role over Canvas"
    );
    check_eq!(
        handle_pixel,
        active_ink,
        "Standard handle paints the measured Highlight role over Canvas"
    );
    check_eq!(
        inactive_pixel,
        canvas_pixel,
        "Standard inactive span supports Canvas"
    );
    check_eq!(
        tick_pixel,
        tick_ink,
        "active discrete tick paints the measured HighlightText role over Highlight"
    );
    check_eq!(
        disabled_track_pixel,
        disabled_ink,
        "disabled span paints the measured GrayText role over Canvas"
    );
    check_eq!(
        disabled_handle_pixel,
        disabled_ink,
        "disabled handle paints the measured GrayText role over Canvas"
    );
    let inactive = bounds(tab, "slider-demo-m-inactive").await?;
    check!(
        image.count_color(inactive, composite(canvas_pixel, canvas_text))? > 0,
        "inactive track edge paints CanvasText"
    );
    let ring = bounds(tab, "slider-demo-m-focus").await?;
    check!(
        image.count_color(ring, composite(canvas_pixel, canvas_text))?
            + image.count_color(ring, composite(active_ink, canvas_text))?
            > 0,
        "the actual focused outline paints CanvasText"
    );
    let label_fill_pixels = image.count_color(label, button_fill)?;
    let label_text_pixels = image.count_color(label_text, button_ink)?;
    check!(
        label_fill_pixels > 40 && label_text_pixels > 5,
        "the focused value label paints the measured ButtonFace and ButtonText pair"
    );
    Ok(
        json!({"css":css,"active_pixel":active_pixel,"handle_pixel":handle_pixel,
        "inactive_pixel":inactive_pixel,"tick_pixel":tick_pixel,"disabled_track_pixel":disabled_track_pixel,
        "disabled_handle_pixel":disabled_handle_pixel,"focus_color":canvas_text,
        "canvas_pixel":canvas_pixel,"active_ink":active_ink,"tick_ink":tick_ink,
        "disabled_ink":disabled_ink,"button_fill":button_fill,"button_ink":button_ink,
        "ring_pixels":image.count_color(ring,composite(canvas_pixel,canvas_text))?
            + image.count_color(ring,composite(active_ink,canvas_text))?,
        "label_fill_pixels":label_fill_pixels,"label_text_pixels":label_text_pixels,
        "capture":"browser-material-slider-system-standard-forced.png"}),
    )
}

async fn centered(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open_fixture(tab, url, FORMS_SHOW, "slider_forms_demo").await?;
    let css = forced_colors(tab, "light").await?;
    let canvas = rgba(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let canvas_text = rgba(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let highlight = rgba(&css["pairs"]["highlight"]["background"], "Highlight")?;
    let image = CanvasPng::capture_file(
        env,
        tab,
        "browser-material-slider-system-centered-forced.png",
        2.,
    )
    .await?;
    let canvas_pixel = canvas_backdrop(&image, canvas).await?;
    let active_ink = composite(canvas_pixel, highlight);
    let id = "slider-forms-demo-centered-positive";
    expect_color(tab, &format!("{id}-active"), "background", highlight).await?;
    expect_color(tab, &format!("{id}-handle"), "background", highlight).await?;
    for suffix in ["inactive-min", "inactive-max"] {
        let part = format!("{id}-{suffix}");
        expect_color(tab, &part, "background", canvas).await?;
        expect_color(tab, &part, "border_color", canvas_text).await?;
    }
    let centered_active = pixel(&image, tab, &format!("{id}-active")).await?;
    let centered_handle = pixel(&image, tab, &format!("{id}-handle")).await?;
    check_eq!(
        centered_active,
        active_ink,
        "Centered horizontal span paints Highlight over Canvas"
    );
    check_eq!(
        centered_handle,
        active_ink,
        "Centered horizontal handle paints Highlight over Canvas"
    );
    let id = "slider-forms-demo-vertical-continuous";
    expect_color(tab, &format!("{id}-active"), "background", highlight).await?;
    expect_color(tab, &format!("{id}-handle"), "background", highlight).await?;
    let vertical_active = pixel(&image, tab, &format!("{id}-active")).await?;
    let vertical_handle = pixel(&image, tab, &format!("{id}-handle")).await?;
    check_eq!(
        vertical_active,
        active_ink,
        "vertical Standard span paints Highlight over Canvas"
    );
    check_eq!(
        vertical_handle,
        active_ink,
        "vertical Standard handle paints Highlight over Canvas"
    );
    Ok(
        json!({"css":css,"centered_active":centered_active,"centered_handle":centered_handle,
        "vertical_active":vertical_active,"vertical_handle":vertical_handle,
        "canvas_pixel":canvas_pixel,"active_ink":active_ink,
        "capture":"browser-material-slider-system-centered-forced.png"}),
    )
}

async fn vertical_centered(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open_fixture(
        tab,
        url,
        VERTICAL_CENTERED_SHOW,
        "vertical_centered_slider_demo",
    )
    .await?;
    let css = forced_colors(tab, "light").await?;
    let canvas = rgba(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let canvas_text = rgba(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let highlight = rgba(&css["pairs"]["highlight"]["background"], "Highlight")?;
    let image = CanvasPng::capture_file(
        env,
        tab,
        "browser-material-slider-system-vertical-centered-forced.png",
        2.,
    )
    .await?;
    let canvas_pixel = canvas_backdrop(&image, canvas).await?;
    let active_ink = composite(canvas_pixel, highlight);
    let id = "vertical-centered-slider-demo-positive";
    expect_color(tab, &format!("{id}-active"), "background", highlight).await?;
    expect_color(tab, &format!("{id}-handle"), "background", highlight).await?;
    for suffix in ["inactive-min", "inactive-max"] {
        let part = format!("{id}-{suffix}");
        expect_color(tab, &part, "background", canvas).await?;
        expect_color(tab, &part, "border_color", canvas_text).await?;
    }
    let active_pixel = pixel(&image, tab, &format!("{id}-active")).await?;
    let handle_pixel = pixel(&image, tab, &format!("{id}-handle")).await?;
    check_eq!(
        active_pixel,
        active_ink,
        "vertical Centered span paints Highlight over Canvas"
    );
    check_eq!(
        handle_pixel,
        active_ink,
        "vertical Centered handle paints Highlight over Canvas"
    );
    Ok(
        json!({"css":css,"active_pixel":active_pixel,"handle_pixel":handle_pixel,
        "inactive_min":bounds(tab, &format!("{id}-inactive-min")).await?,
        "inactive_max":bounds(tab, &format!("{id}-inactive-max")).await?,
        "canvas_pixel":canvas_pixel,"active_ink":active_ink,
        "capture":"browser-material-slider-system-vertical-centered-forced.png"}),
    )
}

async fn range(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open_fixture(tab, url, RANGE_SHOW, "range_slider_demo").await?;
    let css = forced_colors(tab, "light").await?;
    let canvas = rgba(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let canvas_text = rgba(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let highlight = rgba(&css["pairs"]["highlight"]["background"], "Highlight")?;
    let image = CanvasPng::capture_file(
        env,
        tab,
        "browser-material-slider-system-range-forced.png",
        2.,
    )
    .await?;
    let canvas_pixel = canvas_backdrop(&image, canvas).await?;
    let active_ink = composite(canvas_pixel, highlight);
    expect_color(tab, &format!("{RANGE_ID}-active"), "background", highlight).await?;
    for suffix in ["lower-handle", "upper-handle"] {
        expect_color(
            tab,
            &format!("{RANGE_ID}-{suffix}"),
            "background",
            highlight,
        )
        .await?;
    }
    for suffix in ["inactive-min", "inactive-max"] {
        let part = format!("{RANGE_ID}-{suffix}");
        expect_color(tab, &part, "background", canvas).await?;
        expect_color(tab, &part, "border_color", canvas_text).await?;
    }
    let active_pixel = pixel(&image, tab, &format!("{RANGE_ID}-active")).await?;
    let lower_pixel = pixel(&image, tab, &format!("{RANGE_ID}-lower-handle")).await?;
    let upper_pixel = pixel(&image, tab, &format!("{RANGE_ID}-upper-handle")).await?;
    check_eq!(
        active_pixel,
        active_ink,
        "Range span paints Highlight over Canvas"
    );
    check_eq!(
        lower_pixel,
        active_ink,
        "lower Range handle paints Highlight over Canvas"
    );
    check_eq!(
        upper_pixel,
        active_ink,
        "upper Range handle paints Highlight over Canvas"
    );
    Ok(
        json!({"css":css,"canvas_pixel":canvas_pixel,"active_ink":active_ink,
        "active_pixel":active_pixel,"lower_pixel":lower_pixel,"upper_pixel":upper_pixel,
        "capture":"browser-material-slider-system-range-forced.png"}),
    )
}

async fn inset(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open_fixture(tab, url, INSET_SHOW, "slider_inset_demo").await?;
    let css = forced_colors(tab, "light").await?;
    let canvas = rgba(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let highlight = rgba(&css["pairs"]["highlight"]["background"], "Highlight")?;
    let highlight_text = rgba(&css["pairs"]["highlight"]["foreground"], "HighlightText")?;
    let image = CanvasPng::capture_file(
        env,
        tab,
        "browser-material-slider-system-inset-forced.png",
        2.,
    )
    .await?;
    let canvas_pixel = canvas_backdrop(&image, canvas).await?;
    let active_ink = composite(canvas_pixel, highlight);
    let id = "slider-inset-demo-horizontal-medium";
    expect_color(tab, &format!("{id}-active"), "background", highlight).await?;
    expect_color(
        tab,
        &format!("{id}-inset-icon-active-glyph"),
        "fill_contour",
        highlight_text,
    )
    .await?;
    let active_pixel = pixel(&image, tab, &format!("{id}-active")).await?;
    check_eq!(
        active_pixel,
        active_ink,
        "inset Standard span paints Highlight over Canvas"
    );
    let icon = bounds(tab, &format!("{id}-inset-icon-active-glyph")).await?;
    let icon_ink = composite(active_ink, highlight_text);
    let icon_point = [icon[0] + icon[2] / 3., icon[1] + icon[3] / 2.];
    let icon_pixel = image.sample(icon_point[0], icon_point[1])?;
    check_eq!(
        icon_pixel,
        icon_ink,
        "inset art paints HighlightText over its Highlight track"
    );
    let icon_coverage = image.count_color(icon, icon_ink)?;
    check!(
        icon_coverage > 0,
        "inset artwork has solid HighlightText coverage"
    );
    Ok(
        json!({"css":css,"canvas_pixel":canvas_pixel,"active_ink":active_ink,
        "active_pixel":active_pixel,"icon":icon,"icon_point":icon_point,"icon_ink":icon_ink,
        "icon_pixel":icon_pixel,"icon_coverage":icon_coverage,
        "capture":"browser-material-slider-system-inset-forced.png"}),
    )
}

async fn wide(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(960, 1944, 2.).await?;
    let standard = standard(env, &tab, url).await?;
    let centered = centered(env, &tab, url).await?;
    let vertical_centered = vertical_centered(env, &tab, url).await?;
    let range = range(env, &tab, url).await?;
    let inset = inset(env, &tab, url).await?;
    Ok(
        json!({"standard":standard,"centered":centered,"vertical_centered":vertical_centered,
        "range":range,"inset":inset,"page_errors":tab.errors()}),
    )
}

async fn compact(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(320, 924, 2.).await?;
    open_fixture(&tab, url, RANGE_SHOW, "range_slider_demo").await?;
    resize(&tab, 320, 880).await?;
    for setting in [RANGE_THEME, RANGE_RTL, RANGE_LARGE] {
        activate(&tab, setting).await?;
    }
    until(
        &tab,
        "s.range_slider_demo.dark && s.range_slider_demo.rtl && s.range_slider_demo.text_scale === 2",
    )
    .await?;
    normal_colors(&tab, "dark").await?;
    let before_geometry = [
        bounds(&tab, &format!("{RANGE_ID}-lower")).await?,
        bounds(&tab, &format!("{RANGE_ID}-upper")).await?,
    ];
    let viewport = [0., 0., 320., 880.];
    check!(
        before_geometry
            .into_iter()
            .all(|target| contains(viewport, target) && target[2] >= 48. && target[3] >= 48.),
        "dark RTL 200% keeps both independent Range targets visible in two axes"
    );
    focus_projected(&tab, RANGE_UPPER).await?;
    focused(&tab, RANGE_UPPER).await?;
    let base_name = "browser-material-slider-system-range-compact-before.png";
    let base = CanvasPng::capture_file(env, &tab, base_name, 2.).await?;
    let css = forced_colors(&tab, "dark").await?;
    let shape = bounds(&tab, RANGE_ID).await?;
    let before_model = state(&tab).await?["range_slider_demo"]["samples"][0].clone();
    let tree = ax_tree(&tab).await?;
    let lower = ax(&tree, "slider", "連續下限")?;
    let upper = ax(&tree, "slider", "連續上限")?;
    check_eq!(
        [
            lower["value"]["value"].as_f64(),
            upper["value"]["value"].as_f64()
        ],
        [Some(25.), Some(75.)],
        "compact Range exposes independent lower and upper AX values"
    );

    tab.press("ArrowLeft").await?;
    until(
        &tab,
        "s.range_slider_demo.samples[0].values[1] === 80 && s.range_slider_demo.samples[0].requests[1] === 1",
    )
    .await?;
    focused(&tab, RANGE_UPPER).await?;
    let upper_ax = ax_tree(&tab).await?;
    check_eq!(
        ax(&upper_ax, "slider", "連續上限")?["value"]["value"].as_f64(),
        Some(80.),
        "RTL key change reaches only the upper accessibility thumb"
    );
    tab.press("ArrowRight").await?;
    until(
        &tab,
        "s.range_slider_demo.samples[0].values[1] === 75 && s.range_slider_demo.samples[0].requests[1] === 2",
    )
    .await?;
    let values = &state(&tab).await?["range_slider_demo"]["samples"][0]["values"];
    check_eq!(
        [values[0].as_f64(), values[1].as_f64()],
        [Some(25.), Some(75.)],
        "peer value remains independent when the upper keyboard action reverses"
    );
    focused(&tab, RANGE_UPPER).await?;

    focus_projected(&tab, RANGE_UPPER).await?;
    focused(&tab, RANGE_UPPER).await?;
    let forced_name = "browser-material-slider-system-range-compact-forced.png";
    CanvasPng::capture_file(env, &tab, forced_name, 2.).await?;
    normal_colors(&tab, "dark").await?;
    focused(&tab, RANGE_UPPER).await?;
    let restored_name = "browser-material-slider-system-range-compact-restored.png";
    let restored = CanvasPng::capture_file(env, &tab, restored_name, 2.).await?;
    check_eq!(
        base.dimensions(),
        restored.dimensions(),
        "normal restoration keeps the same 320 dp Canvas"
    );
    check!(
        std::fs::read(env.artifact(base_name))? == std::fs::read(env.artifact(restored_name))?,
        "turning off system colors restores the same dark RTL Range pixels"
    );
    check_eq!(
        bounds(&tab, RANGE_ID).await?,
        shape,
        "normal restoration keeps the same Range geometry"
    );
    forced_colors(&tab, "dark").await?;
    let canvas = tab.canvas_box().await?;
    let scroll = center(bounds(&tab, "range-slider-demo-scroll").await?);
    tab.mouse_move(canvas[0] + scroll[0], canvas[1] + scroll[1])
        .await?;
    tab.wheel(0., 720.).await?;
    tab.settle().await?;
    let disabled = state(&tab).await?["range_slider_demo"]["samples"][3].clone();
    check_eq!(
        disabled["disabled"],
        json!(true),
        "disabled Range model flag"
    );
    let tree = ax_tree(&tab).await?;
    for name in ["停用下限", "停用上限"] {
        check_eq!(
            ax_property(ax(&tree, "slider", name)?, "disabled"),
            Some(&json!(true)),
            "Chrome exposes the disabled Range thumb"
        );
    }
    let disabled_target = bounds(&tab, RANGE_DISABLED).await?;
    check!(
        contains(viewport, disabled_target),
        "disabled Range target is inside the compact viewport"
    );
    let (x, y) = (
        canvas[0] + center(disabled_target)[0],
        canvas[1] + center(disabled_target)[1],
    );
    tab.mouse_move(x, y).await?;
    tab.mouse_down().await?;
    check_eq!(
        tab.eval_json("window.gallery.export_dom()").await?["interaction"]["pressed"],
        Value::Null,
        "disabled Range does not enter the pressed state"
    );
    tab.mouse_up().await?;
    check_eq!(
        state(&tab).await?["range_slider_demo"]["samples"][3]["requests"],
        json!([0, 0]),
        "disabled Range ignores real pointer input"
    );

    Ok(
        json!({"viewport":[320,880],"css":css,"targets":before_geometry,
        "before":before_model,"after":state(&tab).await?["range_slider_demo"]["samples"][0],
        "disabled":disabled,"forced_capture":forced_name,"restored_capture":restored_name,
        "page_errors":tab.errors()}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        STEPS[0],
        "real browser system colors paint standard, centered, range, and inset sliders",
    );
    let wide = wide(env, chrome, url).await?;
    check!(
        wide["page_errors"].as_array().is_some_and(Vec::is_empty),
        "wide slider system-color pages have no errors"
    );
    step(
        STEPS[1],
        "compact dark RTL Range keeps independent keyboard values and restores normal paint",
    );
    let compact = compact(env, chrome, url).await?;
    check!(
        compact["page_errors"].as_array().is_some_and(Vec::is_empty),
        "compact Range system-color page has no errors"
    );
    env.write_json(
        "browser-material-slider-system-colors.json",
        &json!({"browser":chrome.version,"wide":wide,"compact":compact}),
    )
}
