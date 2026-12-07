//! Browser proof for application-owned badges on the Expressive navigation bar.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, near,
    projected, resize, Raster,
};
use super::{state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M385", "M386"];
const SHOW: &str = "navigation-badges-demo-show";
const BACK: &str = "navigation-badges-demo-back";
const THEME: &str = "navigation-badges-demo-theme";
const RTL: &str = "navigation-badges-demo-rtl";
const LARGE: &str = "navigation-badges-demo-large-text";
const BAR: &str = "navigation-badges-demo-bar";
const HOME: &str = "navigation-badges-demo-home";
const INBOX: &str = "navigation-badges-demo-inbox";
const UPDATES: &str = "navigation-badges-demo-updates";
const EXPLORE: &str = "navigation-badges-demo-explore";
const SETTINGS: &str = "navigation-badges-demo-settings";
const IDS: [&str; 5] = [HOME, INBOX, UPDATES, EXPLORE, SETTINGS];
const NAMES: [&str; 5] = [
    "首頁",
    "收件匣，1200 則未讀",
    "最新消息，有新內容",
    "探索路線，有新內容",
    "設定",
];
const PAGE_NAMES: [&str; 5] = ["首頁", "收件匣", "最新消息", "探索路線", "設定"];
const STEM: &str = "material-flexible-navigation-badges";
type Rect = [f64; 4];
type Rgb = [u8; 3];

fn pixels_near(image: &Raster, rect: Rect, color: Rgb) -> Result<usize> {
    Ok(image
        .colors(rect)?
        .iter()
        .filter(|(actual, _)| actual.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 8))
        .map(|(_, count)| count)
        .sum())
}

fn rgb(value: &Value, name: &str) -> Result<Rgb> {
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(value.clone())
        .with_context(|| format!("{name} is an RGBA palette token"))?;
    check_eq!(a, 255, "{name} is opaque");
    Ok([r, g, b])
}

async fn route(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1800).await?;
    activate(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    activate(tab, SHOW).await?;
    until(tab, "s.navigation_badges.visible").await?;
    focused(tab, BACK).await
}

async fn current(tab: &Tab, id: &str, page: &str, activations: u64) -> Result<()> {
    until(
        tab,
        &format!(
            "s.navigation_badges.selected === {id:?} && s.navigation_badges.page === {page:?} &&
             s.navigation_badges.activations === {activations}"
        ),
    )
    .await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-current') === 'page' &&
         document.querySelectorAll('#surface-accessibility [aria-current=page]').length === 1",
        projected(id)
    ))
    .await
}

async fn geometry(tab: &Tab, width: f64, horizontal: bool, rtl: bool) -> Result<Value> {
    let bar = bounds(tab, BAR).await?;
    check_eq!(bar[2], width, "the bar uses the measured viewport width");
    check_eq!(
        state(tab).await?["navigation_badges"]["horizontal"],
        json!(horizontal),
        "the measured breakpoint selects the expected layout"
    );
    let mut cells = Vec::new();
    for (index, id) in IDS.iter().copied().enumerate() {
        let cell = bounds(tab, id).await?;
        check!(
            cell[2] >= 48. && cell[3] >= 48.,
            "{id} has a usable hit target: {cell:?}"
        );
        check!(
            contains(bar, cell),
            "{id} stays inside the bar clip: {cell:?}"
        );
        let visual = if rtl { IDS.len() - 1 - index } else { index };
        let (expected_x, expected_width) = if horizontal {
            (
                bar[0] + (width - 112. * IDS.len() as f64) / 2. + 112. * visual as f64,
                112.,
            )
        } else {
            // The layout engine rounds cell edges. Adjacent widths can differ by one dp.
            let edge = |index| (bar[0] + width / IDS.len() as f64 * index as f64).round();
            (edge(visual), edge(visual + 1) - edge(visual))
        };
        check!(
            near(cell[0], expected_x) && near(cell[2], expected_width),
            "{id} follows the measured cell width and visual direction: {cell:?}"
        );
        cells.push(json!({"id":id,"bounds":cell}));
    }
    Ok(json!({"bar":bar,"cells":cells,"horizontal":horizontal,"rtl":rtl}))
}

async fn accessibility(tab: &Tab) -> Result<Value> {
    let tree = ax_tree(tab).await?;
    let navigation = ax(&tree, "navigation", "導覽列徽章範例")?;
    let mut items = Vec::new();
    for (index, (id, name)) in IDS.iter().zip(NAMES).enumerate() {
        let node = ax(&tree, "button", name)?;
        let disabled = ax_property(node, "disabled")
            .cloned()
            .unwrap_or(Value::Bool(false));
        check_eq!(
            disabled,
            json!(index == 4),
            "{id} exposes its disabled state"
        );
        let current = ax_property(node, "current").cloned().unwrap_or(Value::Null);
        items.push(json!({"id":id,"name":name,"disabled":disabled,"current":current}));
    }
    Ok(json!({"landmark":navigation["name"],"items":items}))
}

async fn capture(
    env: &Env,
    tab: &Tab,
    label: &str,
    width: f64,
    horizontal: bool,
    rtl: bool,
) -> Result<Value> {
    let layout = geometry(tab, width, horizontal, rtl).await?;
    let canvas = tab.canvas_box().await?;
    let viewport = [0., 0., canvas[2], canvas[3]];
    let title = bounds(tab, "navigation-badges-demo-title").await?;
    check!(
        contains(viewport, title),
        "the title stays inside the canvas"
    );
    let bar = layout["bar"].as_array().context("bar geometry")?;
    let bar_rect: Rect = serde_json::from_value(json!(bar))?;
    check!(
        contains(viewport, bar_rect),
        "bar is fully inside the canvas"
    );
    let data = state(tab).await?;
    let fill = rgb(&data["navigation_badges"]["error_color"], "Error")?;
    let ink = rgb(&data["navigation_badges"]["on_error_color"], "On Error")?;
    let path_name = format!("{STEM}-{label}.png");
    let path = env.artifact(&path_name);
    tab.settle().await?;
    tab.screenshot(&path).await?;
    let image = Raster::read(tab, path).await?;

    let mut paint = Vec::new();
    for (index, id) in IDS.iter().copied().enumerate() {
        let owner = bounds(tab, id).await?;
        let error_pixels = pixels_near(&image, owner, fill)?;
        let on_error_pixels = pixels_near(&image, owner, ink)?;
        match index {
            0 | 4 => {
                check_eq!(error_pixels, 0, "hidden {id} has no Error badge pixels");
            }
            1 | 3 => {
                check!(
                    error_pixels >= 30,
                    "content badge paints inside {id}: {error_pixels}"
                );
                check!(
                    on_error_pixels >= 4,
                    "content badge text paints inside {id}"
                );
            }
            2 => {
                check!(
                    error_pixels >= 8,
                    "dot badge paints inside {id}: {error_pixels}"
                );
            }
            _ => unreachable!(),
        }
        let label_paint = if horizontal && matches!(id, INBOX | EXPLORE) {
            let label_bounds = bounds(tab, &format!("{id}-label")).await?;
            check!(
                contains(owner, label_bounds),
                "the horizontal destination label stays inside {id}"
            );
            let overlap = pixels_near(&image, label_bounds, fill)?;
            check_eq!(
                overlap,
                0,
                "the badge must leave the horizontal label clear in {id} (RTL={rtl}, label={label_bounds:?})"
            );
            Some(json!({"bounds":label_bounds,"badge_pixels":overlap}))
        } else {
            None
        };
        paint.push(json!({"id":id,"owner":owner,"error_pixels":error_pixels,
            "on_error_pixels":on_error_pixels,"horizontal_label":label_paint}));
    }
    Ok(json!({
        "canvas":canvas,
        "device_pixel_ratio":tab.eval("devicePixelRatio").await?,
        "viewport":[canvas[2],canvas[3]],
        "layout":layout,
        "colors":{"error":fill,"on_error":ink},
        "paint":paint,
        "accessibility":accessibility(tab).await?,
        "screenshot":path_name,
    }))
}

async fn light(env: &Env, tab: &Tab) -> Result<Value> {
    resize(tab, 599, 720).await?;
    until(
        tab,
        "s.navigation_badges.preview_width === 599 && !s.navigation_badges.horizontal",
    )
    .await?;
    current(tab, INBOX, PAGE_NAMES[1], 0).await?;
    check_eq!(
        state(tab).await?["navigation_badges"]["destinations"],
        json!(IDS),
        "stable destination IDs stay in source order"
    );
    check_eq!(
        state(tab).await?["navigation_badges"]["selected"],
        json!(INBOX),
        "the application-owned default selection is Inbox"
    );
    let mut layouts = vec![geometry(tab, 599., false, false).await?];
    resize(tab, 600, 720).await?;
    until(
        tab,
        "s.navigation_badges.preview_width === 600 && s.navigation_badges.horizontal",
    )
    .await?;
    current(tab, INBOX, PAGE_NAMES[1], 0).await?;
    layouts.push(geometry(tab, 600., true, false).await?);
    resize(tab, 599, 720).await?;
    until(
        tab,
        "s.navigation_badges.preview_width === 599 && !s.navigation_badges.horizontal",
    )
    .await?;
    current(tab, INBOX, PAGE_NAMES[1], 0).await?;

    let mut focus_order = Vec::new();
    focus_projected(tab, BACK).await?;
    for id in [THEME, RTL, LARGE, HOME] {
        tab.press("Tab").await?;
        focused(tab, id).await?;
        focus_order.push(id);
    }
    tab.press("Enter").await?;
    current(tab, HOME, PAGE_NAMES[0], 1).await?;
    focused(tab, HOME).await?;
    for id in [INBOX, UPDATES, EXPLORE] {
        tab.press("Tab").await?;
        focused(tab, id).await?;
        current(tab, HOME, PAGE_NAMES[0], 1).await?;
        focus_order.push(id);
    }
    layouts.push(geometry(tab, 599., false, false).await?);

    resize(tab, 600, 720).await?;
    until(
        tab,
        "s.navigation_badges.preview_width === 600 && s.navigation_badges.horizontal",
    )
    .await?;
    current(tab, HOME, PAGE_NAMES[0], 1).await?;
    check_eq!(
        state(tab).await?["navigation_badges"]["destinations"],
        json!(IDS),
        "breakpoint changes keep destination identity"
    );
    layouts.push(geometry(tab, 600., true, false).await?);
    focused(tab, EXPLORE).await?;
    let image = capture(env, tab, "wide-light-600", 600., true, false).await?;

    let bad = bounds(tab, SETTINGS).await?;
    let canvas = tab.canvas_box().await?;
    let x = canvas[0] + bad[0] + bad[2] / 2.;
    let y = canvas[1] + bad[1] + bad[3] / 2.;
    tab.click(x, y).await?;
    tab.settle().await?;
    current(tab, HOME, PAGE_NAMES[0], 1).await?;
    check!(
        state(tab).await?["focused"] != SETTINGS,
        "disabled pointer target never focuses"
    );

    activate(tab, RTL).await?;
    until(tab, "s.navigation_badges.rtl").await?;
    let rtl_image = capture(env, tab, "wide-light-rtl-600", 600., true, true).await?;
    activate(tab, RTL).await?;
    until(tab, "!s.navigation_badges.rtl").await?;
    resize(tab, 599, 720).await?;
    until(
        tab,
        "!s.navigation_badges.horizontal && s.navigation_badges.preview_width === 599",
    )
    .await?;
    current(tab, HOME, PAGE_NAMES[0], 1).await?;
    layouts.push(geometry(tab, 599., false, false).await?);
    let tree = accessibility(tab).await?;
    Ok(
        json!({"layouts":layouts,"focus_order":focus_order,"current_after_resize":HOME,
        "activations":1,"disabled_pointer":SETTINGS,"accessibility":tree,"image":image,"rtl_image":rtl_image}),
    )
}

async fn dark_rtl_large(env: &Env, tab: &Tab) -> Result<Value> {
    resize(tab, 320, 720).await?;
    activate(tab, THEME).await?;
    until(tab, "s.navigation_badges.dark").await?;
    activate(tab, RTL).await?;
    until(tab, "s.navigation_badges.rtl").await?;
    activate(tab, LARGE).await?;
    until(tab, "s.navigation_badges.text_scale === 2").await?;
    current(tab, HOME, PAGE_NAMES[0], 1).await?;
    let image = capture(env, tab, "compact-dark-rtl-200", 320., false, true).await?;
    let geometry = geometry(tab, 320., false, true).await?;
    let data = state(tab).await?;
    check_eq!(data["navigation_badges"]["dark"], true, "dark theme");
    check_eq!(data["navigation_badges"]["rtl"], true, "RTL layout");
    check_eq!(
        data["navigation_badges"]["text_scale"],
        2.0,
        "large text scale"
    );
    let ax = accessibility(tab).await?;
    Ok(
        json!({"geometry":geometry,"dark":true,"rtl":true,"text_scale":2.0,
        "current":data["navigation_badges"]["selected"],"accessibility":ax,"image":image}),
    )
}

async fn acknowledge(env: &Env, tab: &Tab) -> Result<Value> {
    activate(tab, INBOX).await?;
    current(tab, INBOX, PAGE_NAMES[1], 2).await?;
    focused(tab, INBOX).await?;
    until(
        tab,
        "s.navigation_badges.badges[1] === 'hidden' && s.navigation_badges.unread_count === 0",
    )
    .await?;
    let tree = ax_tree(tab).await?;
    let button = ax(&tree, "button", PAGE_NAMES[1])?;
    let accessible_name = button["name"]["value"].clone();
    let fill = rgb(
        &state(tab).await?["navigation_badges"]["error_color"],
        "Error",
    )?;
    let filename = format!("{STEM}-acknowledged.png");
    let path = env.artifact(&filename);
    tab.screenshot(&path).await?;
    let image = Raster::read(tab, path).await?;
    check_eq!(
        pixels_near(&image, bounds(tab, INBOX).await?, fill)?,
        0,
        "acknowledging the count badge clears its paint"
    );
    Ok(json!({"id":INBOX,"accessible_name":accessible_name,"activations":2,"screenshot":filename}))
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 844, 2.0).await?;
    route(&tab, url).await?;
    step(
        STEPS[0],
        "Navigation badge owners and selection persist across 599 and 600 dp",
    );
    let light = light(env, &tab).await?;
    step(
        STEPS[1],
        "Dark RTL large text keeps badge paint inside targets and clears an acknowledged count",
    );
    let dark = dark_rtl_large(env, &tab).await?;
    let acknowledged = acknowledge(env, &tab).await?;
    activate(&tab, BACK).await?;
    until(&tab, "s.section === 3 && !s.navigation_badges.visible").await?;
    focused(&tab, SHOW).await?;
    env.write_json(
        "browser-material-flexible-navigation-badges.json",
        &json!({
            "browser":chrome.version,"steps":STEPS,"light":light,"dark":dark,
            "acknowledged":acknowledged,"errors":tab.errors()
        }),
    )?;
    check!(
        tab.errors().is_empty(),
        "page errors: {}",
        tab.errors().join("\n")
    );
    Ok(())
}
