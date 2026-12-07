//! List system roles through Chrome's real paint and accessibility tree.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, resize,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    material_web_contrast_png::{CanvasPng, Rect, Rgb},
    state, until,
};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const FIRST: &str = "lists-a";
const DISABLED: &str = "lists-b";
const SELECTED: &str = "lists-c";
const LONG: &str = "lists-d";
const SCROLL: &str = "lists-scroll";
const POSTER: &str = "list-media-poster";

fn rgba(color: &Value, role: &str) -> Result<[u8; 4]> {
    serde_json::from_value(color.clone()).with_context(|| format!("CSS system color {role}"))
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn distance(actual: Rgb, expected: Rgb) -> u16 {
    actual
        .into_iter()
        .zip(expected)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

async fn open(tab: &Tab, url: &str, fixture: &str) -> Result<()> {
    tab.viewport(960, 2044).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2000).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, fixture).await?;
    resize(tab, 960, 820).await
}

async fn colors(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    for role in ["canvas", "button", "highlight"] {
        rgba(&css["pairs"][role]["foreground"], role)?;
        rgba(&css["pairs"][role]["background"], role)?;
    }
    rgba(&css["disabled_text"]["rgba"], "GrayText")?;
    Ok(css)
}

fn fill(
    image: &CanvasPng,
    rect: Rect,
    color: [u8; 4],
    backdrop: Rgb,
    label: &str,
) -> Result<Value> {
    let point = [rect[0] + rect[2] * 0.72, rect[1] + rect[3] * 0.6];
    let actual = image.sample(point[0], point[1])?;
    let byte = Blend::ByteSpace.over(backdrop, color);
    let linear = Blend::LinearLight.over(backdrop, color);
    check!(
        distance(actual, byte).min(distance(actual, linear)) <= 7,
        "{label} paint at {point:?}: got {actual:?}, expected {byte:?} or {linear:?}"
    );
    Ok(json!({"point":point,"actual":actual,"byte_space":byte,"linear_light":linear}))
}

async fn ink(tab: &Tab, image: &CanvasPng, id: &str, color: Rgb) -> Result<usize> {
    let rect = bounds(tab, id).await?;
    let count = image.count_color(rect, color)?;
    check!(count > 0, "{id} paints system ink {color:?} in {rect:?}");
    Ok(count)
}

async fn normal(tab: &Tab, scheme: &str) -> Result<()> {
    media_scheme(tab, false, false, Some(scheme)).await?;
    contrast(tab, "normal").await?;
    Ok(())
}

async fn modes(env: &Env, tab: &Tab, url: &str) -> Result<Vec<Value>> {
    open(tab, url, "lists-demo-show").await?;
    normal(tab, "light").await?;
    let mut results = Vec::new();
    for (mode, variant, role) in [
        ("passive", "baseline", "canvas"),
        ("action", "standard", "button"),
        ("select", "segmented", "highlight"),
        ("multi", "segmented", "highlight"),
    ] {
        activate(tab, &format!("lists-demo-{variant}")).await?;
        activate(tab, &format!("lists-demo-{mode}")).await?;
        until(
            tab,
            &format!("s.lists.mode === '{mode}' && s.lists.variant === '{variant}'"),
        )
        .await?;
        let interactive = mode != "passive";
        if interactive {
            focus_projected(tab, FIRST).await?;
        }
        let before_name = format!("material-lists-system-{mode}-before.png");
        let before = CanvasPng::capture_file(env, tab, &before_name, 2.).await?;
        let rect = bounds(tab, SELECTED).await?;
        let disabled = bounds(tab, DISABLED).await?;
        let css = colors(tab, "light").await?;
        let canvas = rgb(rgba(&css["pairs"]["canvas"]["background"], "Canvas")?);
        let pair = &css["pairs"][role];
        let image = CanvasPng::capture_file(
            env,
            tab,
            &format!("material-lists-system-{mode}-forced.png"),
            2.,
        )
        .await?;
        let painted = fill(&image, rect, rgba(&pair["background"], role)?, canvas, role)?;
        let foreground = ink(
            tab,
            &image,
            "lists-c-headline",
            rgb(rgba(&pair["foreground"], role)?),
        )
        .await?;
        let gray = rgb(rgba(&css["disabled_text"]["rgba"], "GrayText")?);
        let disabled_fill = fill(
            &image,
            disabled,
            [canvas[0], canvas[1], canvas[2], 255],
            canvas,
            "disabled row Canvas",
        )?;
        let disabled_ink = ink(tab, &image, "lists-b-headline", gray).await?;
        let tree = ax_tree(tab).await?;
        match mode {
            "passive" => {
                ax(&tree, "list", "書籤")?;
            }
            "action" => {
                ax(&tree, "button", "河")?;
                check_eq!(
                    ax_property(ax(&tree, "button", "海")?, "disabled"),
                    Some(&json!(true)),
                    "disabled List button"
                );
            }
            _ => {
                ax(&tree, "listbox", "書籤")?;
                let option = ax(&tree, "option", "河")?;
                check_eq!(
                    ax_property(option, "selected"),
                    Some(&json!(true)),
                    "controlled selection remains visible"
                );
            }
        }
        if interactive {
            focused(tab, FIRST).await?;
        }
        normal(tab, "light").await?;
        let restored_name = format!("material-lists-system-{mode}-restored.png");
        let restored = CanvasPng::capture_file(env, tab, &restored_name, 2.).await?;
        check_eq!(
            bounds(tab, SELECTED).await?,
            rect,
            "changing system colors preserves row geometry"
        );
        check_eq!(
            before.dimensions(),
            restored.dimensions(),
            "changing system colors preserves the viewport"
        );
        check!(
            std::fs::read(env.artifact(&before_name))?
                == std::fs::read(env.artifact(&restored_name))?,
            "normal Lists paint restores byte for byte"
        );
        if interactive {
            focused(tab, FIRST).await?;
        }
        results.push(json!({"mode":mode,"variant":variant,"css":css,"row":rect,
            "paint":painted,"foreground_pixels":foreground,"disabled_paint":disabled_fill,
            "disabled_ink_pixels":disabled_ink,"dimensions":image.dimensions()}));
    }
    colors(tab, "light").await?;
    tab.press("ArrowDown").await?;
    focused(tab, SELECTED).await?;
    tab.press("Space").await?;
    until(
        tab,
        "s.lists.activations === 1 && !s.lists.selected_ids.includes('lists-c')",
    )
    .await?;
    check!(
        state(tab).await?["lists"]["selected_ids"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row == "lists-f")),
        "keyboard toggles only the focused option"
    );
    normal(tab, "light").await?;
    Ok(results)
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    activate(tab, "lists-demo-select").await?;
    for toggle in ["theme", "rtl", "large-text"] {
        activate(tab, &format!("lists-demo-{toggle}")).await?;
    }
    until(tab, "s.dark && s.lists.rtl && s.lists.text_scale === 2").await?;
    resize(tab, 320, 900).await?;
    focus_projected(tab, FIRST).await?;
    tab.press("ArrowDown").await?;
    focused(tab, SELECTED).await?;
    tab.press("ArrowDown").await?;
    focused(tab, LONG).await?;
    let row = bounds(tab, LONG).await?;
    let title = bounds(tab, "lists-d-headline").await?;
    check!(
        contains(bounds(tab, SCROLL).await?, row) && contains(row, title) && title[3] > 55.,
        "dark RTL 200% keeps complete wrapped title and the focused row visible"
    );
    let before =
        CanvasPng::capture_file(env, tab, "material-lists-system-compact-before.png", 2.).await?;
    let css = colors(tab, "dark").await?;
    focused(tab, LONG).await?;
    let image =
        CanvasPng::capture_file(env, tab, "material-lists-system-compact-forced.png", 2.).await?;
    let pixels = ink(
        tab,
        &image,
        "lists-d-headline",
        rgb(rgba(&css["pairs"]["canvas"]["foreground"], "CanvasText")?),
    )
    .await?;
    normal(tab, "dark").await?;
    focused(tab, LONG).await?;
    check_eq!(
        bounds(tab, LONG).await?,
        row,
        "forced colors preserve the compact focus geometry"
    );
    let restored =
        CanvasPng::capture_file(env, tab, "material-lists-system-compact-restored.png", 2.).await?;
    check_eq!(
        restored.dimensions(),
        before.dimensions(),
        "compact screenshots retain scale"
    );
    Ok(
        json!({"row":row,"title":title,"focus":LONG,"headline_pixels":pixels,
        "dimensions":image.dimensions(),"system_colors":css}),
    )
}

async fn media(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open(tab, url, "list-media-demo-show").await?;
    normal(tab, "light").await?;
    let node = bounds(tab, "list-media-poster-media").await?;
    let point = [node[0] + node[2] * 0.5, node[1] + node[3] * 0.5];
    let before =
        CanvasPng::capture_file(env, tab, "material-lists-system-media-before.png", 2.).await?;
    let original = before.sample(point[0], point[1])?;
    let css = colors(tab, "light").await?;
    let forced =
        CanvasPng::capture_file(env, tab, "material-lists-system-media-forced.png", 2.).await?;
    let raster_pixel = forced.sample(point[0], point[1])?;
    check_eq!(
        raster_pixel,
        original,
        "host colors leave the real raster sample intact"
    );
    let canvas = &css["pairs"]["canvas"];
    let face = rgba(&canvas["background"], "Canvas")?;
    let painted = fill(
        &forced,
        bounds(tab, POSTER).await?,
        face,
        rgb(face),
        "passive Media Canvas",
    )?;
    let pixels = ink(
        tab,
        &forced,
        "list-media-poster-headline",
        rgb(rgba(&canvas["foreground"], "CanvasText")?),
    )
    .await?;
    Ok(
        json!({"raster_point":point,"raster_pixel":raster_pixel,"paint":painted,
        "headline_pixels":pixels,"dimensions":forced.dimensions()}),
    )
}

async fn disabled_extensions(env: &Env, tab: &Tab, url: &str) -> Result<Vec<Value>> {
    let mut results = Vec::new();
    for (route, owner, name, paint, unchanged) in [
        ("list-actions", "list-action-b", "海", "list-action-b-headline",
            "s.list_actions.activations === 0 && s.list_actions.last === null"),
        ("list-expand", "list-expand-child-disabled", "暫停行程", "list-expand-child-disabled-headline",
            "s.list_expand.expanded && s.list_expand.toggles === 1 && s.list_expand.activations === 0"),
        ("list-reorder", "list-reorder-a-up", "上移筆記", "list-reorder-a-up-icon",
            "s.list_reorder.moves === 0 && s.list_reorder.order[0] === 'list-reorder-a'"),
    ] {
        open(tab, url, &format!("{route}-demo-show")).await?;
        if route == "list-expand" {
            activate(tab, "list-expand-header").await?;
        }
        for scheme in ["light", "dark"] {
            let css = colors(tab, scheme).await?;
            let gray = rgb(rgba(&css["disabled_text"]["rgba"], "GrayText")?);
            let file = format!("material-{route}-disabled-forced-{scheme}.png");
            let image = CanvasPng::capture_file(env, tab, &file, 2.).await?;
            let pixels = ink(tab, &image, paint, gray).await?;
            let tree = ax_tree(tab).await?;
            check_eq!(ax_property(ax(&tree, "button", name)?, "disabled"), Some(&json!(true)),
                "Chrome exposes {owner} as disabled under {scheme} system colors");
            super::click(tab, owner).await?;
            tab.settle().await?;
            until(tab, unchanged).await?;
            results.push(json!({"owner":owner,"scheme":scheme,"gray_text":gray,
                "paint":paint,"pixels":pixels,"screenshot":file}));
        }
    }
    Ok(results)
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        "M476",
        "Lists apply system color roles while preserving state, focus and raster content",
    );
    let tab = chrome.page(960, 1644, 2.).await?;
    let result = async {
        let modes = modes(env, &tab, url).await?;
        let compact = compact(env, &tab).await?;
        let media = media(env, &tab, url).await?;
        let disabled = disabled_extensions(env, &tab, url).await?;
        check!(
            tab.errors().is_empty(),
            "List system color page errors: {:?}",
            tab.errors()
        );
        env.write_json(
            "browser-material-lists-system-colors.json",
            &json!({"step":"M476","modes":modes,"compact":compact,"media":media,
                "disabled_extensions":disabled}),
        )
    }
    .await;
    if let Err(error) = &result {
        let info = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":tab.eval_json("window.gallery.export_dom()").await.ok()});
        let _ = env.write_json("material-lists-system-colors-failure.json", &info);
        let _ = tab
            .screenshot(&env.artifact("material-lists-system-colors-failure.png"))
            .await;
    }
    result
}
