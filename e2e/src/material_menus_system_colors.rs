//! M471 compact expressive menu paint and keyboard behavior in forced colors.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focused, projected, resize, Raster,
};
use super::material_web_contrast::{contrast, media_scheme, palette_with_disabled};
use super::{state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "menu-demo-expressive-show";
const OPEN: &str = "menu-demo-opener";
const MENU: &str = "menu-demo-panel";
const PARENT: &str = "menu-demo-export";
const CHILD: &str = "menu-demo-export-panel";
const PDF: &str = "menu-demo-export-pdf";
const CSV: &str = "menu-demo-export-csv";
const LOCKED: &str = "menu-demo-choice-locked";
const LONG: &str = "menu-demo-choice-size";
const RECENT: &str = "menu-demo-choice-recent";
const VIEWPORT: &str = "menu-demo-panel-viewport";
const THUMB: &str = "menu-demo-panel-scroll-thumb";

pub(super) const STEPS: [&str; 1] = ["M471"];

async fn route(tab: &Tab, url: &str, height: u32) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2040).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, SHOW).await?;
    until(tab, "s.menu_demo.expressive === true").await?;
    activate(tab, "menu-demo-bottom").await?;
    activate(tab, "menu-demo-rtl").await?;
    activate(tab, "menu-demo-large-text").await?;
    activate(tab, "menu-demo-theme").await?;
    until(
        tab,
        "s.dark && s.menu_demo.bottom_anchor && s.menu_demo.rtl && s.menu_demo.text_scale === 2",
    )
    .await?;
    // Apply the settings before narrowing the real browser viewport.
    resize(tab, 320, height).await?;
    Ok(())
}

fn rgba(value: &Value, name: &str) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).with_context(|| format!("{name} RGBA system color"))
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    let path = env.artifact(name);
    tab.settle().await?;
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn paint(env: &Env, tab: &Tab, css: &Value) -> Result<Value> {
    let menu = bounds(tab, MENU).await?;
    let canvas_text = rgba(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let canvas = rgba(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let selected = if css["selected_item"].is_object() {
        css["selected_item"].clone()
    } else {
        css["pairs"]["highlight"].clone()
    };
    let selected_bg = rgba(&selected["background"], "SelectedItem or Highlight")?;
    let selected_fg = rgba(&selected["foreground"], "SelectedItemText or HighlightText")?;
    let image = capture(env, tab, "material-menu-system-colors-compact-rtl.png").await?;
    let boundary = image.colors([menu[0], menu[1], 2., menu[3]])?;
    let canvas_text_pixels = boundary.get(&canvas_text[..3]).copied().unwrap_or(0);
    check!(
        canvas_text_pixels > 0,
        "the visible menu boundary paints CanvasText in the actual Canvas screenshot"
    );
    let recent_face = bounds(tab, &format!("{RECENT}-face")).await?;
    let selected_pixels = image
        .colors(recent_face)?
        .get(&selected_bg[..3])
        .copied()
        .unwrap_or(0);
    check!(
        selected_pixels > 0,
        "the selected radio row paints the resolved SelectedItem or Highlight background"
    );
    Ok(
        json!({"menu_bounds":menu,"boundary_canvas_text_pixels":canvas_text_pixels,
        "canvas":canvas,"canvas_text":canvas_text,
        "selected_pair_source":if css["selected_item"].is_object(){"SelectedItem"}else{"Highlight fallback"},
        "selected_background":selected_bg,"selected_foreground":selected_fg,
        "selected_radio_background_pixels":selected_pixels,
        "screenshot":"material-menu-system-colors-compact-rtl.png"}),
    )
}

async fn disabled_paint(tab: &Tab, image: &Raster, css: &Value) -> Result<Value> {
    let gray = rgba(&css["disabled_text"]["rgba"], "GrayText")?;
    let face = bounds(tab, &format!("{LOCKED}-face")).await?;
    let mark = bounds(tab, &format!("{LOCKED}-leading")).await?;
    let face_ink = image.colors(face)?.get(&gray[..3]).copied().unwrap_or(0);
    let mark_ink = image.colors(mark)?.get(&gray[..3]).copied().unwrap_or(0);
    check!(
        face_ink > mark_ink && mark_ink > 0,
        "the real Canvas shows the disabled choice label and mark in GrayText"
    );
    Ok(json!({"gray_text":gray,"face_pixels":face_ink,"mark_pixels":mark_ink}))
}

async fn journey(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "compact dark RTL Expressive menu uses system colors and keeps focus, scrolling, and keyboard behavior",
    );
    route(tab, url, 600).await?;
    media_scheme(tab, true, false, Some("dark")).await?;
    let forced = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &forced).await?;
    check_eq!(
        forced["system_colors"]["canvas"].is_object(),
        true,
        "forced colors provide Canvas roles"
    );
    activate(tab, OPEN).await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === null",
    )
    .await?;
    focused(tab, PARENT).await?;
    until(tab, "s.menu_demo.menu_progress === 1").await?;
    let focus_before = state(tab).await?["focused"].clone();
    check_eq!(
        focus_before,
        json!(PARENT),
        "keyboard focus is independent of the checked row"
    );
    let choice = state(tab).await?["menu_demo"]["choice"].clone();
    check!(
        choice["sort"] == json!("menu-demo-choice-recent")
            && choice["checked"]
                .as_array()
                .is_some_and(|rows| rows.contains(&json!(LOCKED))),
        "the selected radio and disabled checked row stay selected while focus is on the parent row"
    );
    for _ in 0..5 {
        tab.press("ArrowDown").await?;
    }
    focused(tab, "menu-demo-choice-name").await?;
    let menu_viewport = bounds(tab, VIEWPORT).await?;
    let top_paint = paint(env, tab, &css).await?;
    let label = bounds(tab, LONG).await?;
    let thumb_before = bounds(tab, THUMB).await?;
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    tab.mouse_move(
        canvas_x + menu_viewport[0] + menu_viewport[2] / 2.,
        canvas_y + menu_viewport[1] + menu_viewport[3] / 2.,
    )
    .await?;
    tab.wheel(0., 480.).await?;
    tab.settle().await?;
    let thumb_after = bounds(tab, THUMB).await?;
    let scrolled_label = bounds(tab, LONG).await?;
    check!(
        thumb_after != thumb_before && contains(menu_viewport, scrolled_label),
        "wheel input moves the menu viewport to reveal the long choice label"
    );
    let long_label = tab
        .eval(&format!("{}?.getAttribute('aria-label')", projected(LONG)))
        .await?;
    check!(
        long_label
            .as_str()
            .is_some_and(|s| s.contains("檔案大小與可用空間的詳細資料")),
        "the revealed row keeps its complete long label"
    );
    let scrolled_image = capture(env, tab, "material-menu-system-colors-long-label.png").await?;
    let disabled_colors = disabled_paint(tab, &scrolled_image, &css).await?;
    // Parent is the first row; return to it after the scroll before opening the submenu.
    tab.press("Home").await?;
    focused(tab, PARENT).await?;
    tab.settle().await?;
    tab.press("ArrowLeft").await?;
    until(tab, "s.menu_demo.active_submenu === 'menu-demo-export'").await?;
    focused(tab, PDF).await?;
    let child_bounds = bounds(tab, CHILD).await?;
    let child_focus = state(tab).await?["focused"].clone();
    tab.press("ArrowRight").await?;
    until(tab, "s.menu_demo.active_submenu === null").await?;
    focused(tab, PARENT).await?;
    let rtl_child =
        json!({"open_key":"ArrowLeft","return_key":"ArrowRight","child_focus":child_focus});
    // Open the child again and verify Escape first returns to its parent row.
    tab.press("ArrowLeft").await?;
    until(tab, "s.menu_demo.active_submenu === 'menu-demo-export'").await?;
    focused(tab, PDF).await?;
    tab.press("Escape").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === null",
    )
    .await?;
    focused(tab, PARENT).await?;
    tab.press("Escape").await?;
    until(tab, "!s.menu_demo.open").await?;
    focused(tab, OPEN).await?;
    // The disabled CSV has no activation path. Verify its disabled AX state and unchanged state.
    activate(tab, OPEN).await?;
    until(tab, "s.menu_demo.open").await?;
    focused(tab, PARENT).await?;
    tab.press("ArrowLeft").await?;
    until(tab, "s.menu_demo.active_submenu === 'menu-demo-export'").await?;
    focused(tab, PDF).await?;
    let tree = ax_tree(tab).await?;
    let csv = ax(&tree, "menuitem", "匯出 CSV").context("disabled CSV menu item")?;
    check_eq!(
        ax_property(csv, "disabled"),
        Some(&json!(true)),
        "CSV exposes its disabled accessibility state"
    );
    // The disabled row is in the child submenu. Reach it with trusted keyboard input.
    tab.press("ArrowDown").await?;
    focused(tab, CSV).await?;
    let before_disabled = state(tab).await?;
    tab.press("Enter").await?;
    tab.settle().await?;
    let after_disabled = state(tab).await?;
    check_eq!(
        after_disabled["menu_demo"]["open"],
        before_disabled["menu_demo"]["open"],
        "disabled CSV activation keeps the menu open"
    );
    check_eq!(
        after_disabled["menu_demo"]["commands_executed"],
        before_disabled["menu_demo"]["commands_executed"],
        "disabled CSV activation does not dispatch a command"
    );
    check_eq!(
        after_disabled["menu_demo"]["active_submenu"],
        before_disabled["menu_demo"]["active_submenu"],
        "disabled CSV activation keeps the submenu state"
    );
    Ok(
        json!({"viewport":[320,600],"rtl":true,"dark":true,"text_scale":2,
        "forced_colors":forced,"css_system_colors":css,"paint":top_paint,"disabled_paint":disabled_colors,
        "focus_independent_of_checked":true,"long_label":{"thumb_before":thumb_before,"thumb_after":thumb_after,"menu_viewport":menu_viewport,"bounds_before":label,"bounds_after":scrolled_label,"text":long_label,"screenshot":"material-menu-system-colors-long-label.png"},
        "submenu_bounds":child_bounds,
        "rtl_submenu_keys":rtl_child,"escape_returns_to_parent_then_opener":true,
        "disabled_csv_no_action":true,"errors":tab.errors()}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    let tab = chrome.page(320, 600, 2.).await?;
    let result = journey(env, &tab, url).await;
    let mut report = json!({"browser":chrome.version,"errors":tab.errors()});
    match result {
        Ok(value) => {
            report["result"] = value;
            env.write_json("material-menu-system-colors.json", &report)?;
            Ok(report)
        }
        Err(error) => {
            report["failure"] = json!(format!("{error:#}"));
            report["state"] = state(&tab).await.unwrap_or(Value::Null);
            report["dom"] = tab
                .eval_json("window.gallery.export_dom()")
                .await
                .unwrap_or(Value::Null);
            let _ = tab
                .screenshot(&env.artifact("material-menu-system-colors-failure.png"))
                .await;
            env.write_json("material-menu-system-colors.json", &report)?;
            Err(error)
        }
    }
}
