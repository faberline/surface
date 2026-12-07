//! M469 dialog system colors and focus paint through real Chrome WebGPU.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_tree, bounds, focus_projected, focused, resize, Raster,
};
use super::material_web_contrast::{contrast, media_scheme, palette_with_disabled};
use super::{point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "dialog-demo-show";
const BASIC: &str = "dialog-demo-basic";
const ALERT: &str = "dialog-demo-alert";
const EDIT: &str = "dialog-demo-edit";
const DISCARD: &str = "dialog-demo-discard";
const EDITOR: &str = "dialog-demo-editor";
const CHANGED: &str = "秋日散步";
const DISCARDED: &str = "待捨棄";
const INPUT: &str = "document.getElementById('surface-text-input')";

type Rgb = [u8; 3];

async fn ready(tab: &Tab, predicate: &str) -> Result<()> {
    until(tab, &format!("(d => {predicate})(s.dialog_demo)")).await?;
    tab.settle().await
}

async fn route(tab: &Tab, url: &str, width: u32, height: u32) -> Result<()> {
    tab.viewport(960, 1844).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1800).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, SHOW).await?;
    ready(tab, "d.visible && d.open === null").await?;
    resize(tab, width, height).await
}

async fn open(tab: &Tab, id: &str, kind: &str) -> Result<()> {
    activate(tab, &format!("{id}-open")).await?;
    ready(tab, &format!("d.open === {}", js(kind))).await
}

async fn editor_focus(tab: &Tab) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(EDITOR))).await?;
    tab.wait_for(&format!(
        "document.activeElement === {INPUT} && {INPUT}.getAttribute('aria-label') === '行程名稱'"
    ))
    .await?;
    tab.settle().await
}

async fn fill(tab: &Tab, value: &str, saves: u64) -> Result<()> {
    editor_focus(tab).await?;
    tab.shortcut("a").await?;
    tab.insert_text(value).await?;
    ready(
        tab,
        &format!("d.draft === {} && d.saves === {saves}", js(value)),
    )
    .await
}

async fn screenshot(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    let path = env.artifact(name);
    tab.settle().await?;
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

fn rgb(value: &Value, what: &str) -> Result<Rgb> {
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(value.clone())
        .with_context(|| format!("{what} system RGBA bytes"))?;
    check_eq!(a, 255, "{what} system paint is opaque");
    Ok([r, g, b])
}

async fn forced_palette(tab: &Tab, scheme: &str) -> Result<(Value, Value)> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    let media = tab
        .eval_json(concat!(
            "JSON.stringify({",
            "forced:matchMedia('(forced-colors: active)').matches,",
            "more:matchMedia('(prefers-contrast: more)').matches,",
            "light:matchMedia('(prefers-color-scheme: light)').matches,",
            "dark:matchMedia('(prefers-color-scheme: dark)').matches",
            "})",
        ))
        .await?;
    check_eq!(media["forced"], true, "Chrome emulates forced colors");
    check_eq!(
        media["more"],
        false,
        "scenario does not also emulate increased contrast"
    );
    check_eq!(
        media[scheme],
        true,
        "Chrome emulates the requested color scheme"
    );
    check!(
        appearance["system_colors"].is_object(),
        "the app reports host system colors"
    );
    Ok((appearance, css))
}

async fn assert_basic_paint(
    env: &Env,
    tab: &Tab,
    id: &str,
    action_id: &str,
    artifact: &str,
    css: &Value,
) -> Result<Value> {
    let panel = bounds(tab, id).await?;
    let action = bounds(tab, action_id).await?;
    focus_projected(tab, action_id).await?;
    focused(tab, action_id).await?;
    let canvas = rgb(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let canvas_text = rgb(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let button = rgb(&css["pairs"]["button"]["background"], "ButtonFace")?;
    let button_text = rgb(&css["pairs"]["button"]["foreground"], "ButtonText")?;
    let image = screenshot(env, tab, artifact).await?;
    let panel_fill = image.colors(panel)?;
    let action_fill = image.colors(action)?;
    let focused_face: Rgb = std::array::from_fn(|c| {
        ((u16::from(button[c]) * 229 + u16::from(button_text[c]) * 26 + 127) / 255) as u8
    });
    check!(
        panel_fill.get(&canvas).copied().unwrap_or(0) > 100,
        "the actual dialog panel paints Canvas background"
    );
    check!(
        action_fill.get(&focused_face).copied().unwrap_or(0) > 100,
        "focused action paints ButtonText at 10% over ButtonFace: {focused_face:?}"
    );
    let top_edge = image.sample(panel[0] + panel[2] * 0.5, panel[1] + 1.)?;
    let action_edge = image.sample(action[0] + action[2] * 0.5, action[1] + 4.5)?;
    let focus_strip = [action[0] - 3., action[1] + 5., 3., action[3] - 10.];
    let focus_pixels = image
        .colors(focus_strip)?
        .get(&canvas_text)
        .copied()
        .unwrap_or(0);
    check_eq!(
        top_edge,
        canvas_text,
        "dialog boundary visibly paints CanvasText"
    );
    check_eq!(
        action_edge,
        button_text,
        "action boundary visibly paints ButtonText"
    );
    check!(
        focus_pixels > 10,
        "focused action paints an exterior CanvasText ring"
    );
    Ok(json!({
        "panel_bounds": panel,
        "action_bounds": action,
        "canvas_pixels": panel_fill.get(&canvas).copied().unwrap_or(0),
        "focused_button_face_rgb": focused_face,
        "button_face_pixels": action_fill.get(&focused_face).copied().unwrap_or(0),
        "panel_boundary_rgb": top_edge,
        "action_boundary_rgb": action_edge,
        "action_focus_canvas_text_pixels": focus_pixels,
        "screenshot": artifact,
    }))
}

async fn wide_light(env: &Env, tab: &Tab) -> Result<Value> {
    let current = state(tab).await?;
    if current["dark"].as_bool() != Some(false) {
        activate(tab, "dialog-demo-theme").await?;
    }
    if current["dialog_demo"]["rtl"].as_bool() != Some(false) {
        activate(tab, "dialog-demo-rtl").await?;
    }
    if current["dialog_demo"]["text_scale"].as_f64() != Some(1.) {
        activate(tab, "dialog-demo-large-text").await?;
    }
    until(
        tab,
        "!s.dark && !s.dialog_demo.rtl && s.dialog_demo.text_scale === 1",
    )
    .await?;
    let (appearance, css) = forced_palette(tab, "light").await?;
    open(tab, BASIC, "basic").await?;
    ready(tab, "d.opacity.basic === 1").await?;
    focused(tab, "dialog-demo-basic-cancel").await?;
    let basic_ax = ax_tree(tab).await?;
    ax(&basic_ax, "dialog", "行程通知")?;
    let basic = assert_basic_paint(
        env,
        tab,
        BASIC,
        "dialog-demo-basic-confirm",
        "material-dialog-contrast-wide-light-basic.png",
        &css,
    )
    .await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === null && d.opacity.basic === 0").await?;
    focused(tab, "dialog-demo-basic-open").await?;

    open(tab, ALERT, "alert").await?;
    ready(tab, "d.opacity.alert === 1").await?;
    focus_projected(tab, "dialog-demo-alert-confirm").await?;
    let alert_ax = ax_tree(tab).await?;
    ax(&alert_ax, "alertdialog", "連線中斷")?;
    let alert = assert_basic_paint(
        env,
        tab,
        ALERT,
        "dialog-demo-alert-confirm",
        "material-dialog-contrast-wide-light-alert.png",
        &css,
    )
    .await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'alert' && d.alerts === 0").await?;
    focus_projected(tab, "dialog-demo-alert-confirm").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === null && d.alerts === 1 && d.opacity.alert === 0",
    )
    .await?;
    focused(tab, "dialog-demo-alert-open").await?;

    open(tab, EDIT, "edit").await?;
    ready(tab, "d.presentation === 'basic'").await?;
    editor_focus(tab).await?;
    ax(&ax_tree(tab).await?, "dialog", "編輯行程")?;
    focus_projected(tab, "dialog-demo-edit-confirm").await?;
    let editor = assert_basic_paint(
        env,
        tab,
        EDIT,
        "dialog-demo-edit-confirm",
        "material-dialog-contrast-wide-light-edit.png",
        &css,
    )
    .await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === null && d.saves === 0").await?;
    focused(tab, "dialog-demo-edit-open").await?;
    Ok(
        json!({"scheme":"light","appearance":appearance,"css_system_colors":css,
               "basic":basic,"alert":alert,"basic_editor":editor}),
    )
}

async fn compact_dark(env: &Env, tab: &Tab) -> Result<Value> {
    for id in [
        "dialog-demo-theme",
        "dialog-demo-rtl",
        "dialog-demo-large-text",
    ] {
        activate(tab, id).await?;
    }
    until(
        tab,
        "s.dark && s.dialog_demo.rtl && s.dialog_demo.text_scale === 2",
    )
    .await?;
    media_scheme(tab, true, false, Some("dark")).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    check_eq!(
        tab.eval("devicePixelRatio").await?,
        2,
        "Chrome captures at DPR 2"
    );
    check_eq!(
        tab.eval("matchMedia('(prefers-color-scheme: dark)').matches")
            .await?,
        true,
        "Chrome emulates dark color scheme"
    );

    resize(tab, 320, 400).await?;
    open(tab, EDIT, "edit").await?;
    ready(tab, "d.presentation === 'fullscreen'").await?;
    editor_focus(tab).await?;
    let panel = bounds(tab, EDIT).await?;
    check_eq!(
        panel,
        [0., 0., 320., 400.],
        "compact Full-screen fills its viewport"
    );
    let ax_before = ax_tree(tab).await?;
    ax(&ax_before, "dialog", "編輯行程")?;
    ax(&ax_before, "button", "關閉")?;
    ax(&ax_before, "button", "儲存")?;

    let close_before = bounds(tab, "dialog-demo-edit-close").await?;
    let save_before = bounds(tab, "dialog-demo-edit-action").await?;
    let notice_before = bounds(tab, "dialog-demo-edit-notice").await?;
    check!(
        close_before[2] >= 48.
            && close_before[3] >= 48.
            && save_before[2] >= 48.
            && save_before[3] >= 48.,
        "Close and Save retain complete targets"
    );
    let image = screenshot(
        env,
        tab,
        "material-dialog-contrast-compact-dark-rtl-200-edit.png",
    )
    .await?;
    let field = bounds(tab, EDITOR).await?;
    let canvas = rgb(&css["pairs"]["canvas"]["background"], "Canvas")?;
    let canvas_text = rgb(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
    let field_pair = css["field"]
        .as_object()
        .map(|_| &css["field"])
        .unwrap_or(&css["pairs"]["canvas"]);
    let field_face = rgb(&field_pair["background"], "Field or Canvas")?;
    check!(
        image.colors(panel)?.get(&canvas).copied().unwrap_or(0) > 100,
        "Full-screen surface paints the system Canvas background"
    );
    check!(
        image.colors(field)?.get(&field_face).copied().unwrap_or(0) > 50,
        "focused editor paints the system Field background"
    );
    let field_border = image.sample(field[0] + 1., field[1] + field[3] * 0.5)?;
    check_eq!(
        field_border,
        canvas_text,
        "focused editor boundary paints CanvasText"
    );

    focus_projected(tab, "dialog-demo-edit-close").await?;
    let close_focus = screenshot(
        env,
        tab,
        "material-dialog-contrast-compact-dark-rtl-200-close-focus.png",
    )
    .await?;
    let close_focus_bounds = bounds(tab, "dialog-demo-edit-close").await?;
    let close_focus_pixels = close_focus
        .colors([
            close_focus_bounds[0] - 1.,
            close_focus_bounds[1] + 5.,
            3.,
            close_focus_bounds[3] - 10.,
        ])?
        .get(&canvas_text)
        .copied()
        .unwrap_or(0);
    check!(
        close_focus_pixels > 10,
        "focused Close paints an exterior CanvasText ring"
    );
    focus_projected(tab, "dialog-demo-edit-action").await?;
    let save_focus = screenshot(
        env,
        tab,
        "material-dialog-contrast-compact-dark-rtl-200-save-focus.png",
    )
    .await?;
    let save_focus_bounds = bounds(tab, "dialog-demo-edit-action").await?;
    let save_focus_pixels = save_focus
        .colors([
            save_focus_bounds[0] - 3.,
            save_focus_bounds[1] + 5.,
            3.,
            save_focus_bounds[3] - 10.,
        ])?
        .get(&canvas_text)
        .copied()
        .unwrap_or(0);
    check!(
        save_focus_pixels > 10,
        "focused Save paints an exterior CanvasText ring"
    );
    tab.press("Tab").await?;
    editor_focus(tab).await?;

    let pointer = point(tab, "dialog-demo-edit-body").await?;
    tab.mouse_move(pointer.x, pointer.y).await?;
    tab.wheel(0., 720.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds('dialog-demo-edit-notice')[1] < {}",
        notice_before[1] - 8.
    ))
    .await?;
    tab.settle().await?;
    let notice_after = bounds(tab, "dialog-demo-edit-notice").await?;
    let close_after = bounds(tab, "dialog-demo-edit-close").await?;
    let save_after = bounds(tab, "dialog-demo-edit-action").await?;
    check_eq!(
        close_after,
        close_before,
        "Close stays pinned while body scrolls"
    );
    check_eq!(
        save_after,
        save_before,
        "Save stays pinned while body scrolls"
    );
    check!(
        notice_after[1] < notice_before[1],
        "trusted wheel moves Full-screen body content"
    );
    let scrolled = screenshot(
        env,
        tab,
        "material-dialog-contrast-compact-dark-rtl-200-edit-scrolled.png",
    )
    .await?;
    let _ = scrolled;

    fill(tab, CHANGED, 0).await?;
    tab.press("Escape").await?;
    ready(
        tab,
        "d.open === 'discard' && d.draft === '秋日散步' && d.saves === 0 && d.opacity.discard === 1",
    )
    .await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    let discard_ax = ax_tree(tab).await?;
    let discard_dialog = ax(&discard_ax, "alertdialog", "捨棄變更？")?;
    check_eq!(
        discard_dialog["description"]["value"],
        "未儲存的行程變更會遺失。",
        "Chrome AX retains the complete warning before scrolling"
    );
    ax(&discard_ax, "button", "繼續編輯")?;
    ax(&discard_ax, "button", "捨棄變更")?;
    check!(
        ax(&discard_ax, "textbox", "行程名稱").is_err(),
        "nested confirmation hides editor from Chrome AX"
    );
    let discard_panel = bounds(tab, DISCARD).await?;
    let cancel = bounds(tab, "dialog-demo-discard-cancel").await?;
    let confirm = bounds(tab, "dialog-demo-discard-confirm").await?;
    let discard_image = screenshot(
        env,
        tab,
        "material-dialog-contrast-compact-dark-rtl-200-discard.png",
    )
    .await?;
    check!(
        discard_image
            .colors(discard_panel)?
            .get(&canvas)
            .copied()
            .unwrap_or(0)
            > 100,
        "nested dialog paints Canvas background"
    );
    check_eq!(
        discard_image.sample(
            discard_panel[0] + discard_panel[2] * 0.5,
            discard_panel[1] + 1.
        )?,
        canvas_text,
        "nested dialog paints its system boundary"
    );

    let supporting = "dialog-demo-discard-supporting";
    let body = bounds(tab, "dialog-demo-discard-body").await?;
    let support_before = bounds(tab, supporting).await?;
    let pointer = point(tab, "dialog-demo-discard-body").await?;
    tab.mouse_move(pointer.x, pointer.y).await?;
    tab.wheel(0., 220.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({})[1] < {}",
        js(supporting),
        support_before[1] - 8.
    ))
    .await?;
    let support_after = bounds(tab, supporting).await?;
    let second_top = (support_after[1] + support_after[3] / 2.).max(body[1]);
    let second_bottom = (support_after[1] + support_after[3]).min(body[1] + body[3]);
    check!(
        second_bottom > second_top,
        "the last warning line reaches the scroll viewport"
    );
    let warning = screenshot(
        env,
        tab,
        "material-dialog-contrast-compact-dark-rtl-200-discard-scrolled.png",
    )
    .await?;
    let warning_pixels = warning
        .colors([
            support_after[0],
            second_top,
            support_after[2],
            second_bottom - second_top,
        ])?
        .get(&canvas_text)
        .copied()
        .unwrap_or(0);
    check!(
        warning_pixels > 100,
        "the scrolled warning paints readable last-line CanvasText"
    );
    check_eq!(
        bounds(tab, "dialog-demo-discard-cancel").await?,
        cancel,
        "Keep stays pinned"
    );
    check_eq!(
        bounds(tab, "dialog-demo-discard-confirm").await?,
        confirm,
        "Discard stays pinned"
    );

    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === 'edit' && d.draft === '秋日散步' && d.saves === 0",
    )
    .await?;
    editor_focus(tab).await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'discard'").await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    tab.press("Tab").await?;
    focused(tab, "dialog-demo-discard-confirm").await?;
    tab.press("Shift+Tab").await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'edit' && d.saves === 0").await?;
    editor_focus(tab).await?;

    fill(tab, CHANGED, 0).await?;
    focus_projected(tab, "dialog-demo-edit-action").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === null && d.saved === '秋日散步' && d.saves === 1",
    )
    .await?;
    focused(tab, "dialog-demo-edit-open").await?;
    open(tab, EDIT, "edit").await?;
    fill(tab, DISCARDED, 1).await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'discard' && d.draft === '待捨棄'").await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    tab.press("Tab").await?;
    focused(tab, "dialog-demo-discard-confirm").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === null && d.saved === '秋日散步' && d.draft === d.saved && d.saves === 1 && d.discards === 1",
    )
    .await?;
    focused(tab, "dialog-demo-edit-open").await?;

    open(tab, EDIT, "edit").await?;
    focus_projected(tab, "dialog-demo-edit-close").await?;
    tab.press("Enter").await?;
    ready(tab, "d.open === null && d.saves === 1").await?;
    focused(tab, "dialog-demo-edit-open").await?;

    let before_restore = state(tab).await?;
    media_scheme(tab, false, false, Some("dark")).await?;
    let normal = contrast(tab, "normal").await?;
    check!(
        normal["system_colors"].is_null(),
        "normal contrast restores without system-color pairs"
    );
    Ok(json!({
        "scheme":"dark", "emulated_dark_theme":true, "rtl":true, "text_scale":2,
        "appearance":appearance, "css_system_colors":css, "panel_bounds":panel,
        "field_bounds":field, "field_boundary_rgb":field_border,
        "close_before":close_before, "close_after":close_after,
        "save_before":save_before, "save_after":save_after,
        "close_focus_canvas_text_pixels":close_focus_pixels,
        "save_focus_canvas_text_pixels":save_focus_pixels,
        "notice_before":notice_before, "notice_after":notice_after,
        "discard":{"panel":discard_panel,"continue":cancel,"discard":confirm,"ax_names":["繼續編輯","捨棄變更"],
                   "warning_ax":discard_dialog["description"]["value"],"warning_last_line_pixels":warning_pixels,
                   "escape_keep_focus_return":EDITOR},
        "save_count":before_restore["dialog_demo"]["saves"],
        "discard_count":before_restore["dialog_demo"]["discards"],
        "close_focus_return":"dialog-demo-edit-open",
        "normal_restore":normal,
    }))
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        "M469",
        "Dialog system colors, visible boundary paint, compact pinned actions and nested discard focus",
    );
    let tab = chrome.page(960, 844, 2.).await?;
    let mut report = json!({
        "browser":chrome.version,
        "environment":"Chrome CDP emulates forced-colors and color-scheme; it does not prove OS settings, live speech, or physical input",
        "spoken_output_claim":false,
    });
    let result: Result<()> = async {
        route(&tab, url, 960, 720).await?;
        let adapter = tab.eval("(async()=>{const a=await navigator.gpu?.requestAdapter(); return a?{available:true,isFallbackAdapter:a.info.isFallbackAdapter}:null})()").await?;
        check!(
            adapter["available"] == true && adapter["isFallbackAdapter"].is_boolean(),
            "Chrome provides a WebGPU adapter: {adapter}"
        );
        report["webgpu_adapter"] = adapter;
        report["wide_light"] = wide_light(env, &tab).await?;
        report["compact_dark"] = compact_dark(env, &tab).await?;
        check!(
            tab.errors().is_empty(),
            "no page errors: {:?}",
            tab.errors()
        );
        Ok(())
    }
    .await;
    report["errors"] = json!(tab.errors());
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["ax_at_failure"] = json!(ax_tree(&tab).await.unwrap_or_default());
        report["state_at_failure"] = state(&tab).await.unwrap_or(Value::Null);
        report["dom_at_failure"] = tab
            .eval_json("window.gallery.export_dom()")
            .await
            .unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact("material-dialog-contrast-failure.png"))
            .await;
    }
    env.write_json("material-dialog-contrast.json", &report)?;
    result
}
