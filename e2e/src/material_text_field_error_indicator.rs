//! Error indicators in Text Fields through the real Chrome Canvas and AX.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_list_corners::reduced_motion;
use super::material_time_input::{
    activate, ax_property, ax_tree, bounds, contains, projected, resize, Raster,
};
use super::material_web_contrast::{contrast, media_scheme, palette_with_disabled};
use super::{click, focus, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M485", "M486", "M487"];

const ADORNMENTS_SHOW: &str = "text-field-error-indicator-demo-show";
const COUNTER_SHOW: &str = "text-field-counter-indicator-demo-show";
const ADORNMENTS_APPEARANCE: &str = "text-field-adornments-demo-appearance";
const ADORNMENTS_THEME: &str = "text-field-adornments-demo-theme";
const ADORNMENTS_RTL: &str = "text-field-adornments-demo-rtl";
const ADORNMENTS_LARGE: &str = "text-field-adornments-demo-large-text";
const ADORNMENTS_NARROW: &str = "text-field-adornments-demo-narrow";
const ADORNMENTS_ERROR: &str = "text-field-adornments-demo-error";
const ADORNMENTS_FIELD: &str = "text-field-adornments-demo-editable";
const ADORNMENTS_ACTION: &str = "text-field-adornments-demo-editable-trailing-action";
const COUNTER_FIELD: &str = "text-field-counter-demo-editable";
const COUNTER_DISABLED: &str = "text-field-counter-demo-disabled";
const ERROR_NAME: &str = "錯誤";
const VIEWPORT_HOME: (u32, u32) = (960, 2400);
const INLINE_OUTLINED: &str = "material-text-field-error-indicator-outlined.png";
const INLINE_FILLED: &str = "material-text-field-error-indicator-filled.png";
const COMPACT: &str = "material-text-field-error-indicator-compact-rtl-200.png";
const COUNTER_FORCED: &str = "material-text-field-error-indicator-counter-forced.png";

type Rect = [f64; 4];
type Rgb = [u8; 3];

fn rgb(value: &Value, role: &str) -> Result<Rgb> {
    let [r, g, b, alpha]: [u8; 4] =
        serde_json::from_value(value.clone()).with_context(|| format!("{role} RGBA"))?;
    check_eq!(alpha, 255, format!("{role} role is opaque"));
    Ok([r, g, b])
}

fn part(field: &str) -> String {
    format!("{field}-error-indicator")
}

async fn model(tab: &Tab, name: &str, condition: &str) -> Result<Value> {
    until(tab, &format!("(d => {condition})(s.{name})")).await?;
    tab.settle().await?;
    Ok(state(tab).await?[name].clone())
}

async fn has_node(tab: &Tab, id: &str) -> Result<bool> {
    tab.eval(&format!(
        "JSON.parse(window.gallery.export_dom()).dom.nodes.some(n => n.stable_id === {})",
        js(id)
    ))
    .await?
    .as_bool()
    .context("stable projected node lookup")
}

async fn dom_node(tab: &Tab, id: &str) -> Result<Value> {
    tab.eval(&format!(
        "JSON.parse(window.gallery.export_dom()).dom.nodes.find(n => n.stable_id === {}) ?? null",
        js(id)
    ))
    .await
}

async fn open(tab: &Tab, url: &str, show: &str, name: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, VIEWPORT_HOME.0, VIEWPORT_HOME.1).await?;
    reduced_motion(tab, true).await?;
    until(tab, &format!("s.section === 0 && !s.{name}.visible")).await?;
    if tab.eval(&format!("{} === null", projected(show))).await? == json!(true) {
        tab.mouse_move(450., 500.).await?;
        tab.wheel(0., 1600.).await?;
        tab.settle().await?;
    }
    activate(tab, show).await?;
    resize(tab, 960, 820).await?;
    Ok(())
}

async fn focus_editor(tab: &Tab, id: &str) -> Result<()> {
    click(tab, id).await?;
    focus(tab, id, "surface-text-input").await?;
    tab.settle().await
}

async fn capture(tab: &Tab, env: &Env, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(name);
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

fn color_count(image: &Raster, rect: Rect, color: Rgb) -> Result<usize> {
    Ok(image.colors(rect)?.get(&color).copied().unwrap_or(0))
}

async fn indicator(tab: &Tab, env: &Env, field: &str, screenshot: &str, ink: Rgb) -> Result<Value> {
    let id = part(field);
    check!(
        has_node(tab, &id).await?,
        "enabled invalid field has a stable error indicator"
    );
    let rect = bounds(tab, &id).await?;
    check!(
        (rect[2] - 24.).abs() <= 0.75 && (rect[3] - 24.).abs() <= 0.75,
        "error indicator keeps its 24 dp graphic bounds"
    );
    let dom = dom_node(tab, &id).await?;
    check_eq!(
        dom["role"],
        json!("Group"),
        "indicator is a passive semantic group"
    );
    check_eq!(dom["tab_index"], Value::Null, "indicator adds no Tab stop");
    check_eq!(dom["disabled"], json!(false), "indicator is not an action");
    let projected_node = tab
        .eval(&format!(
            "(() => {{ const node = {}; return node && {{role:node.getAttribute('role'),\
             name:node.getAttribute('aria-label'),tab_index:node.tabIndex,\
             interactive:node.matches('button,[role=button],a[href]')}}; }})()",
            projected(&id)
        ))
        .await?;
    check_eq!(
        projected_node,
        json!({"role":"group","name":ERROR_NAME,"tab_index":-1,"interactive":false}),
        "projected indicator is a named, noninteractive ARIA group"
    );
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(canvas[0] + 3., canvas[1] + 3.).await?;
    let image = capture(tab, env, screenshot).await?;
    let pigment = color_count(&image, rect, ink)?;
    check!(
        pigment > 8,
        "the projected error graphic paints visible role ink"
    );
    let tree = ax_tree(tab).await?;
    let named: Vec<_> = tree
        .iter()
        .filter(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "group"
                && node["name"]["value"] == ERROR_NAME
        })
        .collect();
    check_eq!(
        named.len(),
        1,
        "Chrome AX exposes one localized error graphic"
    );
    let node = named[0];
    let role = node["role"]["value"].as_str().context("AX graphic role")?;
    check!(
        ax_property(node, "focusable") != Some(&json!(true)),
        "error graphic is not focusable"
    );
    Ok(json!({"id":id,"bounds":rect,"role":role,"name":ERROR_NAME,
        "focusable":ax_property(node,"focusable"),"pigment_pixels":pigment,"capture":screenshot}))
}

async fn described_error(tab: &Tab, message: &str) -> Result<Value> {
    let described = tab
        .eval(
            r#"(() => {
                const field = document.getElementById('surface-text-input');
                const ids = field?.getAttribute('aria-describedby')?.trim().split(/\s+/) ?? [];
                return {invalid:field?.getAttribute('aria-invalid'), names:ids.map(id =>
                    document.getElementById(id)?.textContent)};
            })()"#,
        )
        .await?;
    check_eq!(
        described["invalid"],
        json!("true"),
        "invalid editor exposes its real invalid state"
    );
    check!(
        described["names"].as_array().is_some_and(|names| names
            .iter()
            .any(|name| name.as_str().is_some_and(|text| text.contains(message)))),
        "error description remains attached to the editor"
    );
    Ok(described)
}

async fn hover_error_icon(tab: &Tab, env: &Env, appearance: &str, palette: &Value) -> Result<()> {
    let [x, y, w, h] = bounds(tab, &format!("{ADORNMENTS_FIELD}-value-box")).await?;
    let canvas = tab.canvas_box().await?;
    let rect = bounds(tab, &part(ADORNMENTS_FIELD)).await?;
    let idle = rgb(&palette["error"], "resting error icon")?;
    let hover = rgb(&palette["on_error_container"], "hovered error icon")?;
    tab.mouse_move(canvas[0] + x + w / 2., canvas[1] + y + h / 2.)
        .await?;
    check!(
        state(tab).await?["focused"] != ADORNMENTS_FIELD,
        "hover preserves the prior focus"
    );
    let file = format!("material-text-field-error-indicator-{appearance}-hover.png");
    let frame = capture(tab, env, &file).await?;
    check!(
        color_count(&frame, rect, hover)? > 8 && color_count(&frame, rect, idle)? == 0,
        "{appearance} switches the passive error icon to OnErrorContainer on field hover"
    );
    tab.mouse_move(canvas[0] + 3., canvas[1] + 3.).await?;
    let file = format!("material-text-field-error-indicator-{appearance}-restored.png");
    let frame = capture(tab, env, &file).await?;
    check!(
        color_count(&frame, rect, idle)? > 8 && color_count(&frame, rect, hover)? == 0,
        "{appearance} restores Error when the pointer leaves"
    );
    Ok(())
}

async fn m485(tab: &Tab, env: &Env, url: &str) -> Result<Value> {
    open(tab, url, ADORNMENTS_SHOW, "text_field_adornments_demo").await?;
    model(
        tab,
        "text_field_adornments_demo",
        "d.visible && d.error_indicator && !d.show_error && d.appearance === 'outlined'",
    )
    .await?;
    check!(
        !has_node(tab, &part(ADORNMENTS_FIELD)).await?,
        "valid Outlined field has no error graphic"
    );

    activate(tab, ADORNMENTS_ERROR).await?;
    let data = model(
        tab,
        "text_field_adornments_demo",
        "d.show_error && d.value === '' && d.actions === 0 && d.appearance === 'outlined'",
    )
    .await?;
    let outlined = indicator(
        tab,
        env,
        ADORNMENTS_FIELD,
        INLINE_OUTLINED,
        rgb(&data["palette"]["error"], "Outlined error")?,
    )
    .await?;
    hover_error_icon(tab, env, "outlined", &data["palette"]).await?;
    focus_editor(tab, ADORNMENTS_FIELD).await?;
    let outlined_description = described_error(tab, "大於零").await?;

    tab.press("Tab").await?;
    until(tab, &format!("s.focused === {}", js(ADORNMENTS_ACTION))).await?;
    tab.wait_for(&format!(
        "document.activeElement?.id === 'surface' || document.activeElement === {}",
        projected(ADORNMENTS_ACTION)
    ))
    .await?;
    tab.press("Enter").await?;
    let action_state = model(
        tab,
        "text_field_adornments_demo",
        "d.actions === 1 && d.value === '24' && d.show_error",
    )
    .await?;
    check_eq!(
        state(tab).await?["focused"],
        ADORNMENTS_ACTION,
        "trusted Enter keeps the separate trailing action focused"
    );
    check!(
        has_node(tab, &part(ADORNMENTS_FIELD)).await?,
        "indicator remains tied to the invalid field after the action"
    );

    activate(tab, ADORNMENTS_ERROR).await?;
    model(
        tab,
        "text_field_adornments_demo",
        "!d.show_error && d.actions === 1 && d.value === '24' && d.appearance === 'outlined'",
    )
    .await?;
    check!(
        !has_node(tab, &part(ADORNMENTS_FIELD)).await?,
        "recovered Outlined field removes its error graphic"
    );
    activate(tab, ADORNMENTS_APPEARANCE).await?;
    model(
        tab,
        "text_field_adornments_demo",
        "d.appearance === 'filled' && !d.show_error && d.value === '24' && d.actions === 1",
    )
    .await?;
    activate(tab, ADORNMENTS_ERROR).await?;
    let data = model(
        tab,
        "text_field_adornments_demo",
        "d.appearance === 'filled' && d.show_error && d.value === '24' && d.actions === 1",
    )
    .await?;
    let filled = indicator(
        tab,
        env,
        ADORNMENTS_FIELD,
        INLINE_FILLED,
        rgb(&data["palette"]["error"], "Filled error")?,
    )
    .await?;
    hover_error_icon(tab, env, "filled", &data["palette"]).await?;
    focus_editor(tab, ADORNMENTS_FIELD).await?;
    let filled_description = described_error(tab, "大於零").await?;
    activate(tab, ADORNMENTS_ERROR).await?;
    model(
        tab,
        "text_field_adornments_demo",
        "!d.show_error && d.appearance === 'filled' && d.actions === 1",
    )
    .await?;
    check!(
        !has_node(tab, &part(ADORNMENTS_FIELD)).await?,
        "recovered Filled field removes its error graphic"
    );
    Ok(
        json!({"outlined":outlined,"outlined_description":outlined_description,
        "action_enter":action_state,"filled":filled,"filled_description":filled_description,
        "recovered":true}),
    )
}

async fn m486(tab: &Tab, env: &Env, url: &str) -> Result<Value> {
    open(tab, url, ADORNMENTS_SHOW, "text_field_adornments_demo").await?;
    resize(tab, 320, 1240).await?;
    activate(tab, ADORNMENTS_THEME).await?;
    activate(tab, ADORNMENTS_RTL).await?;
    activate(tab, ADORNMENTS_LARGE).await?;
    activate(tab, ADORNMENTS_NARROW).await?;
    activate(tab, ADORNMENTS_ERROR).await?;
    let data = model(
        tab,
        "text_field_adornments_demo",
        "d.visible && d.dark && d.rtl && d.text_scale === 2 && d.narrow && d.show_error",
    )
    .await?;
    focus_editor(tab, ADORNMENTS_FIELD).await?;
    let face_id = format!("{ADORNMENTS_FIELD}-outline");
    let face = bounds(tab, &face_id).await?;
    let editor = bounds(tab, ADORNMENTS_FIELD).await?;
    let action = bounds(tab, ADORNMENTS_ACTION).await?;
    let icon = bounds(tab, &part(ADORNMENTS_FIELD)).await?;
    let description = bounds(tab, &format!("{ADORNMENTS_FIELD}-description")).await?;
    check!(
        face[2] <= 113.
            && editor[2] >= 48.
            && editor[3] >= 48.
            && action[2] == 48.
            && action[3] == 48.
            && contains([0., 0., 320., 1240.], face)
            && contains([0., 0., 320., 1240.], editor)
            && contains([0., 0., 320., 1240.], action)
            && contains([0., 0., 320., 1240.], description)
            && contains([0., 0., 320., 1240.], icon),
        "compact RTL double-size fallback keeps the editor and distinct 48 dp action in the viewport"
    );
    check!(
        icon[1] >= face[1] + face[3] - 0.75
            && !overlaps(editor, icon)
            && !overlaps(action, icon)
            && !overlaps(description, icon)
            && !overlaps(editor, action),
        "fallback indicator stays beside supporting copy and distinct from editor and action"
    );
    let image = capture(tab, env, COMPACT).await?;
    let ink = rgb(&data["palette"]["error"], "Compact error")?;
    let pigment = color_count(&image, icon, ink)?;
    check!(pigment > 8, "compact fallback paints visible error ink");
    let tree = ax_tree(tab).await?;
    let named: Vec<_> = tree
        .iter()
        .filter(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "group"
                && node["name"]["value"] == ERROR_NAME
        })
        .collect();
    check_eq!(named.len(), 1, "compact Chrome AX keeps one error graphic");
    check!(
        ax_property(named[0], "focusable") != Some(&json!(true)),
        "compact error graphic stays outside keyboard focus"
    );
    Ok(
        json!({"dark":data["dark"],"rtl":data["rtl"],"text_scale":data["text_scale"],
        "face":face,"editor":editor,"action":action,"indicator":icon,"pigment_pixels":pigment,
        "capture":COMPACT}),
    )
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

async fn m487(tab: &Tab, env: &Env, url: &str) -> Result<Value> {
    open(tab, url, COUNTER_SHOW, "text_field_counter_demo").await?;
    let initial = model(
        tab,
        "text_field_counter_demo",
        "d.visible && d.error_indicator && d.limit === 5",
    )
    .await?;
    focus_editor(tab, COUNTER_FIELD).await?;
    tab.shortcut("a").await?;
    tab.insert_text("甲乙丙丁戊己").await?;
    let over = model(
        tab,
        "text_field_counter_demo",
        "d.value === '甲乙丙丁戊己' && d.edits === 1",
    )
    .await?;
    let id = part(COUNTER_FIELD);
    check!(
        has_node(tab, &id).await?,
        "over-limit counter exposes the error indicator"
    );
    let normal = indicator(
        tab,
        env,
        COUNTER_FIELD,
        "material-text-field-error-indicator-counter-normal.png",
        rgb(&over["palette"]["error"], "Counter error")?,
    )
    .await?;
    let over_description = described_error(tab, "最多 5 個字").await?;

    focus_editor(tab, COUNTER_FIELD).await?;
    tab.shortcut("a").await?;
    tab.insert_text("標籤").await?;
    let recovered = model(
        tab,
        "text_field_counter_demo",
        "d.value === '標籤' && d.edits === 2",
    )
    .await?;
    check!(
        !has_node(tab, &id).await?,
        "counter recovery removes the error indicator"
    );
    focus_editor(tab, COUNTER_FIELD).await?;
    tab.shortcut("a").await?;
    tab.insert_text("甲乙丙丁戊己").await?;
    let over_again = model(
        tab,
        "text_field_counter_demo",
        "d.value === '甲乙丙丁戊己' && d.edits === 3",
    )
    .await?;

    media_scheme(tab, true, false, Some("light")).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    let canvas = rgb(&css["pairs"]["canvas"]["background"], "CSS Canvas")?;
    let canvas_text = rgb(&css["pairs"]["canvas"]["foreground"], "CSS CanvasText")?;
    let field_matches_canvas = css["pairs"]["field"] == css["pairs"]["canvas"];
    let forced = capture(tab, env, COUNTER_FORCED).await?;
    check_eq!(
        forced.sample(4., 4.)?,
        canvas,
        "forced page clear paints actual CSS Canvas"
    );
    let icon = bounds(tab, &id).await?;
    let canvas_text_pixels = color_count(&forced, icon, canvas_text)?;
    check!(
        canvas_text_pixels > 8,
        "forced counter icon paints actual CSS CanvasText over the Canvas field"
    );
    let disabled_id = part(COUNTER_DISABLED);
    check!(
        !has_node(tab, &disabled_id).await?,
        "disabled counter field never gets an error icon"
    );
    let tree = ax_tree(tab).await?;
    let named: Vec<_> = tree
        .iter()
        .filter(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "group"
                && node["name"]["value"] == ERROR_NAME
        })
        .collect();
    check_eq!(
        named.len(),
        1,
        "forced AX retains only the enabled error graphic"
    );
    check!(
        ax_property(named[0], "focusable") != Some(&json!(true)),
        "forced error graphic remains nonfocusable"
    );
    media_scheme(tab, false, false, Some("light")).await?;
    contrast(tab, "normal").await?;
    Ok(
        json!({"initial":initial["value"],"over_limit":over["value"],
        "over_limit_description":over_description,"normal":normal,"recovered":recovered["value"],
        "over_limit_again":over_again["value"],"css":css,"field_matches_canvas":field_matches_canvas,
        "canvas":canvas,"canvas_text":canvas_text,"forced_canvas_text_pixels":canvas_text_pixels,
        "disabled_indicator_absent":true,"forced_capture":COUNTER_FORCED}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 864, 2.).await?;
    step(
        STEPS[0],
        "Outlined and Filled errors recover without changing the editor or trailing action",
    );
    let outlined_filled = m485(&tab, env, url).await?;
    step(
        STEPS[1],
        "320 dp dark RTL double-size errors keep a separate fallback icon and hit targets",
    );
    let compact = m486(&tab, env, url).await?;
    step(
        STEPS[2],
        "counter overflow and recovery control a nonfocusable CanvasText error graphic",
    );
    let counter = m487(&tab, env, url).await?;
    check!(
        tab.errors().is_empty(),
        "Text Field error indicator fixtures have no page errors"
    );
    env.write_json(
        "material-text-field-error-indicator.json",
        &json!({"browser":chrome.version,"outlined_filled":outlined_filled,
            "compact":compact,"counter":counter,"page_errors":tab.errors()}),
    )
}
