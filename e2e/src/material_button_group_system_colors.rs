//! Material Button Group system colors through the real browser compositor.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{ax, ax_tree, bounds, focus_projected, focused, resize};
use super::material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend};
use super::material_web_contrast_png::{CanvasPng, Rect, Rgb};
use super::{click, state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M488", "M489", "M490"];

const SHOW: &str = "button-group-demo-show";
const OVERFLOW: &str = "button-group-track-overflow";
const MENU: &str = "button-group-track-menu";

fn item(index: usize) -> String {
    format!("button-group-item-{index}")
}

fn face(index: usize) -> String {
    format!("{}-face", item(index))
}

fn label(index: usize) -> String {
    format!("{}-label", item(index))
}

async fn open(tab: &Tab, url: &str, width: u32, height: u32) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, width, height).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, SHOW).await?;
    until(tab, "s.button_group.open").await?;
    tab.settle().await
}

async fn forced(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    palette_with_disabled(tab, &appearance).await
}

async fn normal(tab: &Tab) -> Result<()> {
    media_scheme(tab, false, false, Some("light")).await?;
    contrast(tab, "normal").await?;
    Ok(())
}

fn rgba(palette: &Value, role: &str) -> Result<[u8; 4]> {
    let value = match role {
        "Canvas" => &palette["pairs"]["canvas"]["background"],
        "CanvasText" => &palette["pairs"]["canvas"]["foreground"],
        "ButtonFace" => &palette["pairs"]["button"]["background"],
        "ButtonText" => &palette["pairs"]["button"]["foreground"],
        "Highlight" => &palette["pairs"]["highlight"]["background"],
        "HighlightText" => &palette["pairs"]["highlight"]["foreground"],
        "GrayText" => &palette["disabled_text"]["rgba"],
        _ => anyhow::bail!("unknown CSS system color {role}"),
    };
    serde_json::from_value(value.clone()).with_context(|| format!("CSS role {role}"))
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn over(base: Rgb, color: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(base, color)
}

fn inside_face([x, y, width, height]: Rect) -> [f64; 2] {
    [x + width / 2., y + height * 0.23]
}

async fn pixel(image: &CanvasPng, tab: &Tab, id: &str) -> Result<Rgb> {
    let [x, y] = inside_face(bounds(tab, id).await?);
    image.sample(x, y)
}

async fn face_pixels(image: &CanvasPng, tab: &Tab, index: usize, color: Rgb) -> Result<usize> {
    let [x, y, width, height] = bounds(tab, &face(index)).await?;
    image.count_color([x + 2., y + 2., width - 4., height - 4.], color)
}

async fn exported_color(tab: &Tab, id: &str, field: &str) -> Result<[u8; 4]> {
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    let node = find_node(&export, id)?;
    serde_json::from_value(node["style"][field].clone())
        .with_context(|| format!("exported {field} for {id}"))
}

async fn wide_standard(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "wide Standard group maps ButtonFace, Highlight and GrayText to measured CSS colors",
    );
    open(tab, url, 1100, 890).await?;
    let palette = forced(tab, "light").await?;
    let canvas = rgba(&palette, "Canvas")?;
    let button_face = rgba(&palette, "ButtonFace")?;
    let button_text = rgba(&palette, "ButtonText")?;
    let highlight = rgba(&palette, "Highlight")?;
    let highlight_text = rgba(&palette, "HighlightText")?;
    let gray = rgba(&palette, "GrayText")?;

    check_eq!(
        exported_color(tab, &face(0), "background").await?,
        button_face,
        "unselected item exports ButtonFace"
    );
    check_eq!(
        exported_color(tab, &label(0), "foreground").await?,
        button_text,
        "unselected label exports ButtonText"
    );
    check_eq!(
        exported_color(tab, &face(1), "background").await?,
        highlight,
        "selected item exports Highlight"
    );
    check_eq!(
        exported_color(tab, &label(1), "foreground").await?,
        highlight_text,
        "selected label exports HighlightText"
    );
    check_eq!(
        exported_color(tab, &label(2), "foreground").await?,
        gray,
        "disabled label exports GrayText"
    );
    let hit = bounds(tab, &item(0)).await?;
    check!(
        hit[2] >= 47.25 && hit[3] >= 47.25,
        "wide item retains a 48 dp target"
    );

    let image =
        CanvasPng::capture_file(env, tab, "button-group-system-wide-forced.png", 2.).await?;
    check_eq!(canvas[3], 255, "measured Canvas is opaque");
    let canvas_pixel = image.sample(1., 1.)?;
    check_eq!(
        canvas_pixel,
        rgb(canvas),
        "Canvas pixels match the measured CSS Canvas role"
    );
    check_eq!(
        pixel(&image, tab, &face(0)).await?,
        over(canvas_pixel, button_face),
        "unselected face paints ButtonFace over Canvas"
    );
    check_eq!(
        pixel(&image, tab, &face(1)).await?,
        over(canvas_pixel, highlight),
        "selected face paints Highlight over Canvas"
    );
    check_eq!(
        pixel(&image, tab, &face(2)).await?,
        canvas_pixel,
        "disabled face remains on Canvas"
    );
    for (index, role, foreground, base) in [
        (
            0,
            "ButtonText",
            button_text,
            over(canvas_pixel, button_face),
        ),
        (
            1,
            "HighlightText",
            highlight_text,
            over(canvas_pixel, highlight),
        ),
        (2, "GrayText", gray, canvas_pixel),
    ] {
        let label = label(index);
        check!(
            image.count_color(bounds(tab, &label).await?, over(base, foreground))? > 0,
            "actual {role} glyph pixels appear for item {index}"
        );
    }
    let activations = state(tab).await?["button_group"]["activations"].clone();
    focus_projected(tab, &item(0)).await?;
    focused(tab, &item(0)).await?;
    tab.press("ArrowRight").await?;
    focused(tab, &item(1)).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, &item(0)).await?;
    check_eq!(
        state(tab).await?["button_group"]["activations"],
        activations,
        "arrow navigation does not activate a command"
    );
    click(tab, &item(0)).await?;
    until(tab, "s.button_group.selected[0] === 0").await?;
    Ok(
        json!({"palette":palette,"canvas_pixel":canvas_pixel,"unselected_pixel":pixel(&image,tab,&face(0)).await?,"selected_pixel":pixel(&image,tab,&face(1)).await?,"target":hit}),
    )
}

async fn compact_connected(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(STEPS[1], "Connected group keeps measured system colors, targets, and keyboard focus at 320 dp in dark RTL");
    open(tab, url, 1100, 890).await?;
    click(tab, "button-group-connected").await?;
    until(tab, "s.button_group.kind === 'connected'").await?;
    click(tab, "button-group-direction").await?;
    until(tab, "s.button_group.rtl").await?;
    click(tab, "button-group-large-text").await?;
    until(tab, "s.button_group.text_scale === 2").await?;
    click(tab, "button-group-theme").await?;
    until(tab, "s.dark").await?;
    resize(tab, 320, 620).await?;
    let palette = forced(tab, "dark").await?;
    let canvas = rgba(&palette, "Canvas")?;
    let highlight = rgba(&palette, "Highlight")?;
    let gray = rgba(&palette, "GrayText")?;
    let items = [item(0), item(1), item(3), item(4)];
    let rects = items.iter().map(|id| bounds(tab, id)).collect::<Vec<_>>();
    let mut geometry = Vec::new();
    for rect in rects {
        geometry.push(rect.await?);
    }
    check!(
        geometry.iter().all(|r| r[2] >= 47.25 && r[3] >= 47.25),
        "each enabled compact item keeps a 48 dp target"
    );
    check!(
        geometry[0][0] > geometry[3][0],
        "RTL places logical first item at the physical right edge"
    );
    check_eq!(
        exported_color(tab, &face(1), "background").await?,
        highlight,
        "selected connected item uses Highlight"
    );
    check_eq!(
        exported_color(tab, &face(2), "background").await?,
        canvas,
        "disabled connected item uses Canvas"
    );
    check_eq!(
        exported_color(tab, &label(2), "foreground").await?,
        gray,
        "disabled connected item uses GrayText"
    );
    let image = CanvasPng::capture_file(
        env,
        tab,
        "button-group-system-compact-dark-rtl-forced.png",
        2.,
    )
    .await?;
    let mut forced_pixels = Vec::new();
    for (index, color, role) in [
        (
            0,
            over(rgb(canvas), rgba(&palette, "ButtonFace")?),
            "ButtonFace",
        ),
        (1, over(rgb(canvas), highlight), "Highlight"),
        (2, rgb(canvas), "Canvas"),
    ] {
        let pixels = face_pixels(&image, tab, index, color).await?;
        check!(pixels >= 128, "compact face {index} paints measured {role}");
        forced_pixels.push(pixels);
    }
    focus_projected(tab, &item(0)).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, &item(1)).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, &item(3)).await?;
    let selected_before = state(tab).await?["button_group"]["selected"].clone();
    tab.press("Enter").await?;
    until(tab, "s.button_group.selected.includes(3)").await?;
    focused(tab, &item(3)).await?;
    let selected_for_restore = state(tab).await?["button_group"]["selected"].clone();
    check_eq!(
        state(tab).await?["button_group"]["activations"][2],
        0,
        "arrow navigation skips the disabled item"
    );
    let selected_enabled = state(tab).await?["button_group"]["selected"].clone();
    click(tab, &item(2)).await?;
    check_eq!(
        state(tab).await?["button_group"]["selected"],
        selected_enabled,
        "disabled pointer activation preserves selection"
    );
    check_eq!(
        state(tab).await?["button_group"]["activations"][2],
        0,
        "disabled pointer activation runs no command"
    );
    normal(tab).await?;
    let normal_rects = items.iter().map(|id| bounds(tab, id)).collect::<Vec<_>>();
    let mut restored = Vec::new();
    for rect in normal_rects {
        restored.push(rect.await?);
    }
    for (before, after) in geometry.iter().zip(&restored) {
        check!(
            before.iter().zip(after).all(|(a, b)| (a - b).abs() <= 0.75),
            "restoring normal colors keeps item geometry"
        );
    }
    let restored_image = CanvasPng::capture_file(
        env,
        tab,
        "button-group-system-compact-dark-rtl-normal.png",
        2.,
    )
    .await?;
    let normal_canvas = restored_image.sample(1., 1.)?;
    let normal_face = exported_color(tab, &face(3), "background").await?;
    let normal_pixels =
        face_pixels(&restored_image, tab, 3, over(normal_canvas, normal_face)).await?;
    check!(
        normal_pixels >= 128,
        "normal WebGPU pixels match the normal selected face color"
    );
    check_eq!(
        state(tab).await?["button_group"]["selected"],
        selected_for_restore,
        "restoring normal colors preserves selection"
    );
    Ok(
        json!({"palette":palette,"geometry":geometry,"forced_face_pixels":forced_pixels,
            "normal_geometry":restored,"selected_before":selected_before,
            "selected_for_restore":selected_for_restore,"selected_after":state(tab).await?["button_group"]["selected"],
            "normal_face_pixels":normal_pixels,"normal_image_size":restored_image.dimensions()}),
    )
}

async fn overflow_menu(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[2],
        "forced-color overflow opens a named menu and runs one reachable command",
    );
    open(tab, url, 1100, 890).await?;
    click(tab, "button-group-size-xl").await?;
    until(tab, "s.button_group.size === 'xl'").await?;
    click(tab, "button-group-commands").await?;
    until(tab, "s.button_group.selection === 'commands'").await?;
    resize(tab, 320, 620).await?;
    let palette = forced(tab, "light").await?;
    let canvas = rgba(&palette, "Canvas")?;
    let canvas_text = rgba(&palette, "CanvasText")?;
    let trigger = bounds(tab, OVERFLOW).await?;
    check!(
        trigger[2] >= 47.25 && trigger[3] >= 47.25,
        "overflow trigger keeps a 48 dp target"
    );
    focus_projected(tab, OVERFLOW).await?;
    tab.press("Enter").await?;
    until(tab, "s.button_group.overflow_open").await?;
    let menu_bounds = bounds(tab, MENU).await?;
    let export = super::material_time_input::projected("button-group-item-4");
    tab.wait_for(&format!("{export}?.getAttribute('role') === 'menuitem' && {export}.getAttribute('aria-label') === '匯出'")).await?;
    let tree = ax_tree(tab).await?;
    ax(&tree, "menu", "更多工具")?;
    ax(&tree, "menuitem", "匯出")?;
    let image =
        CanvasPng::capture_file(env, tab, "button-group-system-overflow-menu-forced.png", 2.)
            .await?;
    check_eq!(
        exported_color(tab, MENU, "background").await?,
        canvas,
        "overflow menu uses Canvas"
    );
    check_eq!(
        exported_color(tab, "button-group-item-4", "foreground").await?,
        canvas_text,
        "menu command uses CanvasText"
    );
    let [x, y, width, height] = menu_bounds;
    let menu_pixel = image.sample(x + width - 5., y + height / 2.)?;
    check_eq!(
        menu_pixel,
        rgb(canvas),
        "menu surface paints the measured Canvas role"
    );
    check!(
        image.count_color(
            bounds(tab, "button-group-item-4-label").await?,
            over(rgb(canvas), canvas_text)
        )? > 0,
        "reachable menu item paints CanvasText glyph pixels"
    );
    let before = state(tab).await?["button_group"]["activations"][4]
        .as_u64()
        .context("export command count")?;
    focus_projected(tab, "button-group-item-4").await?;
    tab.press("Enter").await?;
    until(
        tab,
        &format!(
            "!s.button_group.overflow_open && s.button_group.activations[4] === {}",
            before + 1
        ),
    )
    .await?;
    focused(tab, OVERFLOW).await?;
    Ok(
        json!({"palette":palette,"trigger":trigger,"menu":menu_bounds,"menu_pixel":menu_pixel,"activation_before":before,"activation_after":before+1}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 894, 2.).await?;
    let wide = wide_standard(env, &tab, url).await?;
    let compact = compact_connected(env, &tab, url).await?;
    let overflow = overflow_menu(env, &tab, url).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "Button Group page errors: {errors:?}");
    env.write_json("browser-material-button-group-system-colors.json", &json!({"browser":chrome.version,"wide":wide,"compact":compact,"overflow":overflow,"errors":errors}))
}
