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
const INBOX: &str = "menu-demo-inbox";

pub(super) const STEPS: [&str; 1] = ["M471"];

async fn route(tab: &Tab, url: &str, height: u32) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2600).await?;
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

fn linear(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn projected_alpha(
    base: [u8; 4],
    ink: [u8; 4],
    sample: [u8; 3],
    linear_blend: bool,
) -> Result<f64> {
    let channel = |value: u8| {
        if linear_blend {
            linear(value)
        } else {
            f64::from(value)
        }
    };
    let mut dot = 0.;
    let mut length = 0.;
    for index in 0..3 {
        let delta = channel(ink[index]) - channel(base[index]);
        if delta.abs() < 0.08 {
            continue;
        }
        let movement = channel(sample[index]) - channel(base[index]);
        dot += delta * movement;
        length += delta * delta;
    }
    check!(
        length > 0.08,
        "ButtonText and ButtonFace have enough measured channel contrast to inspect the state layer"
    );
    Ok(dot / length)
}

async fn command_state_layer(env: &Env, tab: &Tab, css: &Value) -> Result<Value> {
    let base = rgba(&css["pairs"]["button"]["background"], "ButtonFace")?;
    let ink = rgba(&css["pairs"]["button"]["foreground"], "ButtonText")?;
    let before = state(tab).await?;
    check_eq!(
        before["menu_demo"]["commands_executed"],
        json!(0),
        "the enabled inbox command has not run before paint measurement"
    );
    check_eq!(
        before["focused"],
        json!("menu-demo-choice-name"),
        "pointer paint is independent of keyboard focus"
    );
    let face = bounds(tab, &format!("{INBOX}-face")).await?;
    // This point lies in the row's inner leading padding in RTL, away from its label and panel edge.
    let point = [face[0] + 7., face[1] + face[3] * 0.5];
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    tab.mouse_move(canvas_x + point[0], canvas_y + point[1])
        .await?;
    let hover_image = capture(env, tab, "material-menu-system-colors-command-hover.png").await?;
    let hover = hover_image.sample(point[0], point[1])?;
    tab.mouse_down().await?;
    let pressed_result = async {
        let image = capture(env, tab, "material-menu-system-colors-command-pressed.png").await?;
        image.sample(point[0], point[1])
    }
    .await;
    // Always release the real pointer, including when screenshot capture fails.
    let released = tab.mouse_up().await;
    let pressed = pressed_result?;
    released?;

    let estimates = |sample| -> Result<[f64; 2]> {
        Ok([
            projected_alpha(base, ink, sample, false)?,
            projected_alpha(base, ink, sample, true)?,
        ])
    };
    let hover_alpha = estimates(hover)?;
    let press_alpha = estimates(pressed)?;
    let expected_hover = 20. / 255.;
    let expected_press = 31. / 255.;
    let close = |values: [f64; 2], target: f64| {
        values
            .into_iter()
            .map(|value| (value - target).abs())
            .fold(f64::INFINITY, f64::min)
    };
    let hover_error = close(hover_alpha, expected_hover);
    let press_error = close(press_alpha, expected_press);
    check!(
        hover_error < 0.035,
        "the real hovered row pixel matches the measured ButtonFace/ButtonText 20/255 state layer: pixel {hover:?}, estimate {hover_alpha:?}"
    );
    check!(
        press_error < 0.04,
        "the real pressed row pixel matches the measured ButtonFace/ButtonText 31/255 state layer: pixel {pressed:?}, estimate {press_alpha:?}"
    );
    check!(
        press_alpha
            .into_iter()
            .zip(hover_alpha)
            .any(|(press, hover)| press > hover + 0.02),
        "the pressed pixel moves farther toward ButtonText than the hovered pixel"
    );
    let after = state(tab).await?;
    check_eq!(
        after["menu_demo"]["commands_executed"],
        json!(1),
        "pointer release completes one enabled command after the paint sample"
    );
    check_eq!(
        after["menu_demo"]["open"],
        json!(false),
        "the command closes its menu after pointer cleanup"
    );
    Ok(
        json!({"command":INBOX,"face_bounds":face,"sample_point":point,"button_face":base,"button_text":ink,
        "hover_rgb":hover,"pressed_rgb":pressed,"hover_alpha_estimates_byte_and_linear":hover_alpha,
        "press_alpha_estimates_byte_and_linear":press_alpha,"expected_alpha":{"hover":expected_hover,"press":expected_press},
        "hover_error":hover_error,"press_error":press_error,
        "hover_screenshot":"material-menu-system-colors-command-hover.png",
        "pressed_screenshot":"material-menu-system-colors-command-pressed.png",
        "pointer_released":true,"single_command_after_release":after["menu_demo"]["commands_executed"]}),
    )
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
    let pdf_row = bounds(tab, PDF).await?;
    let pdf_label = bounds(tab, "menu-demo-export-pdf-label").await?;
    let pdf_description = bounds(tab, "menu-demo-export-pdf-description").await?;
    let pdf_shortcut = bounds(tab, "menu-demo-export-pdf-trailing-label").await?;
    check!(
        [pdf_label, pdf_description, pdf_shortcut]
            .into_iter()
            .all(|rect| contains(pdf_row, rect))
            && pdf_shortcut[0] + pdf_shortcut[2] < pdf_label[0]
            && pdf_shortcut[0] + pdf_shortcut[2] < pdf_description[0],
        "the label, description and shortcut fit inside the compact RTL row without overlap"
    );
    let child_screenshot = "material-menu-system-colors-child-shortcut.png";
    let child_image = capture(env, tab, child_screenshot).await?;
    let button_text = rgba(&css["pairs"]["button"]["foreground"], "ButtonText")?;
    let button_face = rgba(&css["pairs"]["button"]["background"], "ButtonFace")?;
    let color_distance = |pixel: &[u8]| {
        pixel
            .iter()
            .zip(button_text)
            .map(|(actual, expected)| actual.abs_diff(expected))
            .max()
            .unwrap_or_default()
    };
    let antialias_tolerance = f64::from(color_distance(&button_face[..3])) * 0.6;
    let [x, y, w, h] = pdf_shortcut;
    let ink_left = child_image.colors([x, y, w / 2., h])?;
    let ink_right = child_image.colors([x + w / 2., y, w / 2., h])?;
    check!(
        [&ink_left, &ink_right].into_iter().all(|ink| ink
            .iter()
            .filter(|(pixel, _)| f64::from(color_distance(*pixel)) <= antialias_tolerance)
            .map(|(_, count)| count)
            .sum::<usize>()
            >= 6),
        "both halves of the full shortcut have visible ButtonText ink in the real Canvas"
    );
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
    tab.press("ArrowRight").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === null",
    )
    .await?;
    for _ in 0..5 {
        tab.press("ArrowDown").await?;
    }
    focused(tab, "menu-demo-choice-name").await?;
    let command_paint = command_state_layer(env, tab, &css).await?;
    Ok(
        json!({"viewport":[320,600],"rtl":true,"dark":true,"text_scale":2,
        "forced_colors":forced,"css_system_colors":css,"paint":top_paint,"disabled_paint":disabled_colors,
        "focus_independent_of_checked":true,"long_label":{"thumb_before":thumb_before,"thumb_after":thumb_after,"menu_viewport":menu_viewport,"bounds_before":label,"bounds_after":scrolled_label,"text":long_label,"screenshot":"material-menu-system-colors-long-label.png"},
        "submenu_bounds":child_bounds,"compact_shortcut":{"row":pdf_row,"label":pdf_label,
        "description":pdf_description,"shortcut":pdf_shortcut,"screenshot":child_screenshot},
        "enabled_command_state_layer":command_paint,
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
