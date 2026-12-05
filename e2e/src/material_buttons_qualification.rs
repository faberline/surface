//! Baseline and Expressive common Buttons with measured browser system colors.

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{json, Value};

use super::material_list_corners::reduced_motion;
use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, near,
    projected, resize, Raster,
};
use super::material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend};
use super::{click, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M491", "M492", "M493"];

const EXPRESSIVE_SHOW: &str = "button-demo-show";
const BASELINE_SHOW: &str = "button-baseline-demo-show";
const THEME: &str = "button-demo-theme";
const RTL: &str = "button-demo-rtl";
const LARGE_TEXT: &str = "button-demo-large-text";
const SCROLL: &str = "button-demo-scroll";
const COMMANDS: [(&str, &str, &str); 5] = [
    ("elevated", "surface_container_low", "primary"),
    ("filled", "primary", "on_primary"),
    ("tonal", "secondary_container", "on_secondary_container"),
    ("outlined", "background", "primary"),
    ("text", "background", "primary"),
];
const EXPRESSIVE_COMMANDS: [&str; 5] = ["elevated", "filled", "tonal", "outlined", "text"];
const TOGGLE: &str = "button-demo-toggle-filled";
const BASELINE_WRAPPED: &str = "button-baseline-wrapped";
const BASELINE_DISABLED: &str = "button-baseline-disabled-filled";

type Rect = [f64; 4];
type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
struct Geometry {
    hit: Rect,
    face: Rect,
    label: Rect,
    focus: Rect,
}

fn part(id: &str, suffix: &str) -> String {
    format!("{id}-{suffix}")
}

async fn route(tab: &Tab, url: &str, baseline: bool, height: u32) -> Result<Value> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2200).await?;
    reduced_motion(tab, true).await?;
    until(tab, "s.section === 0 && !s.button_demo.visible").await?;
    let launcher = if baseline {
        BASELINE_SHOW
    } else {
        EXPRESSIVE_SHOW
    };
    if tab
        .eval(&format!("{} === null", projected(launcher)))
        .await?
        == json!(true)
    {
        tab.mouse_move(450., 500.).await?;
        tab.wheel(0., 1600.).await?;
        tab.settle().await?;
    }
    activate(tab, launcher).await?;
    until(
        tab,
        &format!(
            "s.button_demo.visible && s.button_demo.baseline === {baseline} && !s.button_demo.dark && !s.button_demo.rtl && s.button_demo.text_scale === 1"
        ),
    )
    .await?;
    resize(tab, 960, height).await?;
    button_model(tab).await
}

async fn button_model(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["button_demo"].clone())
}

async fn ready(tab: &Tab, condition: &str) -> Result<Value> {
    until(tab, &format!("(d => {condition})(s.button_demo)")).await?;
    tab.settle().await?;
    button_model(tab).await
}

async fn export(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}

async fn geometry(tab: &Tab, id: &str) -> Result<Geometry> {
    let g = Geometry {
        hit: bounds(tab, id).await?,
        face: bounds(tab, &part(id, "face")).await?,
        label: bounds(tab, &part(id, "label")).await?,
        focus: bounds(tab, &part(id, "focus")).await?,
    };
    check!(
        g.hit[2] >= 47.25
            && g.hit[3] >= 47.25
            && contains(g.hit, g.face)
            && contains(g.face, g.label),
        "{id} keeps a 48 dp action target around its face and label"
    );
    check!(
        (g.face[0] - g.focus[0] - 5.).abs() <= 0.75
            && (g.face[1] - g.focus[1] - 5.).abs() <= 0.75
            && (g.focus[2] - g.face[2] - 10.).abs() <= 0.75
            && (g.focus[3] - g.face[3] - 10.).abs() <= 0.75,
        "{id} keeps its separate 5 dp focus margin"
    );
    Ok(g)
}

fn rgba(value: &Value) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).context("four CSS or theme color channels")
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn over(base: Rgb, color: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(base, color)
}

fn palette_color(model: &Value, role: &str) -> Result<[u8; 4]> {
    rgba(&model["palette"][role]).with_context(|| format!("normal Button theme role {role}"))
}

fn center([x, y, width, height]: Rect) -> [f64; 2] {
    [x + width / 2., y + height / 2.]
}

fn face_pixel(image: &Raster, face: Rect) -> Result<Rgb> {
    image.sample(face[0] + face[2] / 2., face[1] + 3.5)
}

fn ink(image: &Raster, rect: Rect, color: Rgb) -> Result<usize> {
    Ok(image.colors(rect)?.get(&color).copied().unwrap_or(0))
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(name);
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

fn style_color(export: &Value, id: &str, field: &str) -> Result<[u8; 4]> {
    let node = find_node(export, id)?;
    rgba(&node["style"][field]).with_context(|| format!("{id} style {field}"))
}

fn corners(export: &Value, id: &str) -> Result<[f64; 4]> {
    let style = &find_node(export, id)?["style"];
    let radii = &style["corners"];
    if radii.is_null() {
        let radius = style["radius"].as_f64().context("uniform corner radius")?;
        return Ok([radius; 4]);
    }
    let mut result = [0.; 4];
    for (out, side) in
        result
            .iter_mut()
            .zip(["top_left", "top_right", "bottom_right", "bottom_left"])
    {
        *out = radii[side].as_f64().context("corner radius")?;
    }
    Ok(result)
}

fn round(corners: [f64; 4]) -> bool {
    corners[0] > 0.
        && corners
            .iter()
            .all(|radius| (*radius - corners[0]).abs() <= 0.75)
}

async fn ax_button(tree: &[Value], model: &Value, id: &str, disabled: bool) -> Result<()> {
    let name = model["names"][id]
        .as_str()
        .with_context(|| format!("accessible name for {id}"))?;
    let matches: Vec<_> = tree
        .iter()
        .filter(|node| {
            node["ignored"] == false
                && node["name"]["value"] == name
                && matches!(
                    node["role"]["value"].as_str(),
                    Some("button" | "toggleButton")
                )
        })
        .collect();
    check_eq!(matches.len(), 1, "{id} is one named Chrome AX action");
    let button = matches[0];
    check_eq!(
        ax_property(button, "disabled") == Some(&json!(true)),
        disabled,
        "{id} Chrome AX disabled state"
    );
    Ok(())
}

async fn pressed(tab: &Tab, expected: Option<&str>) -> Result<()> {
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        json!(expected)
    ))
    .await?;
    tab.settle().await
}

async fn baseline_wide(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "Baseline commands keep their 40 dp faces, intrinsic labels, disabled state and round cancel contour",
    );
    let model = route(tab, url, true, 1800).await?;
    let normal = contrast(tab, "normal").await?;
    let theme = &normal["theme"];
    let page = rgb(palette_color(&model, "background")?);
    let image = capture(env, tab, "material-buttons-baseline-wide.png").await?;
    check_eq!(
        image.sample(1., 1.)?,
        page,
        "the normal Baseline page paints its measured background"
    );
    let tree = ax_tree(tab).await?;
    let exported = export(tab).await?;
    let mut examples = Vec::new();
    for (kind, fill_role, ink_role) in COMMANDS {
        let id = format!("button-baseline-command-{kind}");
        let g = geometry(tab, &id).await?;
        check!(
            near(g.face[3], 40.) && g.face[2] >= g.label[2],
            "{id} keeps a 40 dp face with intrinsic label width"
        );
        check!(g.face[2] < 400., "{id} does not stretch to the row width");
        ax_button(&tree, &model, &id, false).await?;
        let expected_fill = palette_color(&model, fill_role)?;
        let expected_ink = palette_color(&model, ink_role)?;
        check_eq!(
            face_pixel(&image, g.face)?,
            over(page, expected_fill),
            "Baseline {kind} face uses its measured theme role"
        );
        check!(
            ink(
                &image,
                g.label,
                over(over(page, expected_fill), expected_ink)
            )? > 10,
            "Baseline {kind} label paints its paired theme role"
        );
        if kind == "outlined" {
            let edge = image.sample(g.face[0] + 0.5, center(g.face)[1])?;
            check_eq!(
                edge,
                rgb(rgba(&theme["outline"])?),
                "Baseline Outlined border uses the theme outline"
            );
        }
        let label_id = part(&id, "label");
        check_eq!(
            tab.eval(&format!("{} === null", projected(&label_id)))
                .await?,
            json!(true),
            "the visible Baseline label stays inside its button name"
        );
        let face_corners = corners(&exported, &part(&id, "face"))?;
        check!(round(face_corners), "{id} starts with a full-round face");
        examples.push(json!({"id":id,"geometry":g,"corners":face_corners}));
    }

    let disabled_ids = [
        "button-baseline-disabled-filled",
        "button-baseline-disabled-outlined",
        "button-baseline-disabled-text",
    ];
    let before = model["counts"].clone();
    let disabled_tree = ax_tree(tab).await?;
    for id in disabled_ids {
        ax_button(&disabled_tree, &model, id, true).await?;
        let g = geometry(tab, id).await?;
        check!(near(g.face[3], 40.), "{id} keeps its Baseline face height");
    }
    click(tab, disabled_ids[0]).await?;
    tab.settle().await?;
    check_eq!(
        button_model(tab).await?["counts"][disabled_ids[0]],
        before[disabled_ids[0]],
        "disabled Baseline pointer input dispatches no action"
    );

    let id = "button-baseline-command-filled";
    let g = geometry(tab, id).await?;
    focus_projected(tab, "button-baseline-command-elevated").await?;
    tab.press("Tab").await?;
    focused(tab, id).await?;
    let [red, green, blue, _] = palette_color(&model, "on_primary")?;
    let state_color = over(
        rgb(palette_color(&model, "primary")?),
        [red, green, blue, 26],
    );
    let focus_frame = capture(env, tab, "material-buttons-baseline-filled-focus.png").await?;
    check_eq!(
        face_pixel(&focus_frame, g.face)?,
        state_color,
        "keyboard focus paints a 10 percent On primary state layer"
    );
    let at_focus = corners(&export(tab).await?, &part(id, "face"))?;
    check!(
        round(at_focus),
        "keyboard focus does not change Baseline corners"
    );
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(canvas[0] + center(g.hit)[0], canvas[1] + center(g.hit)[1])
        .await?;
    tab.mouse_down().await?;
    pressed(tab, Some(id)).await?;
    let held_frame = capture(env, tab, "material-buttons-baseline-filled-held.png").await?;
    check_eq!(
        face_pixel(&held_frame, g.face)?,
        state_color,
        "holding the pointer paints a 10 percent On primary state layer"
    );
    let held = corners(&export(tab).await?, &part(id, "face"))?;
    check!(
        round(held) && held == at_focus,
        "a held Baseline press remains full-round"
    );
    check_eq!(
        button_model(tab).await?["counts"][id],
        before[id],
        "a held press has not activated the command"
    );
    for (kind, buttons) in [("mouseMoved", 1), ("mouseReleased", 0)] {
        tab.cdp(
            "Input.dispatchMouseEvent",
            json!({"type":kind,"x":canvas[0]+2.,"y":canvas[1]+2.,"button":"left","buttons":buttons,"clickCount":1}),
        )
        .await?;
    }
    pressed(tab, None).await?;
    let canceled = corners(&export(tab).await?, &part(id, "face"))?;
    check!(
        round(canceled) && canceled == at_focus,
        "cancel restores the same full-round Baseline face"
    );
    check_eq!(
        button_model(tab).await?["counts"][id],
        before[id],
        "canceling a Baseline press dispatches no action"
    );
    Ok(
        json!({"model":model,"normal":normal,"commands":examples,"disabled":disabled_ids,"press":{"before":at_focus,"held":held,"canceled":canceled}}),
    )
}

fn css_role(css: &Value, pair: &str, role: &str) -> Result<[u8; 4]> {
    rgba(&css["pairs"][pair][role]).with_context(|| format!("measured CSS {pair}.{role}"))
}

async fn expressive_forced(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[1],
        "Expressive buttons use measured forced-color pairs and preserve toggle state on restore",
    );
    route(tab, url, false, 1800).await?;
    let canvas_box = tab.canvas_box().await?;
    tab.mouse_move(canvas_box[0] + 1., canvas_box[1] + 1.)
        .await?;
    media_scheme(tab, true, false, Some("light")).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    let mut model = ready(tab, "d.visible && !d.baseline").await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let button_face = css_role(&css, "button", "background")?;
    let button_text = css_role(&css, "button", "foreground")?;
    let highlight = css_role(&css, "highlight", "background")?;
    let highlight_text = css_role(&css, "highlight", "foreground")?;
    let gray = rgba(&css["disabled_text"]["rgba"])?;
    check_eq!(canvas[3], 255, "the measured Canvas role is opaque");

    let page = rgb(canvas);
    let mut geometry_rows = Vec::new();
    let tree = ax_tree(tab).await?;
    for kind in EXPRESSIVE_COMMANDS {
        let id = format!("button-demo-command-{kind}");
        let g = geometry(tab, &id).await?;
        let export = export(tab).await?;
        let fill = if kind == "text" { canvas } else { button_face };
        let label = if kind == "text" {
            canvas_text
        } else {
            button_text
        };
        check_eq!(
            style_color(&export, &part(&id, "face"), "background")?,
            fill,
            "forced {kind} face exports its measured system role"
        );
        check_eq!(
            style_color(&export, &part(&id, "label"), "foreground")?,
            label,
            "forced {kind} label exports its paired role"
        );
        ax_button(&tree, &model, &id, false).await?;
        let image = capture(env, tab, &format!("material-buttons-forced-{kind}.png")).await?;
        check_eq!(
            face_pixel(&image, g.face)?,
            over(page, fill),
            "forced {kind} face paints measured CSS color with byte-space alpha"
        );
        check!(
            ink(&image, g.label, over(over(page, fill), label))? > 10,
            "forced {kind} label paints its measured foreground"
        );
        if kind == "outlined" {
            check_eq!(
                image.sample(g.face[0] + 0.5, center(g.face)[1])?,
                over(over(page, fill), button_text),
                "forced Outlined border uses ButtonText"
            );
        }
        geometry_rows.push(json!({"id":id,"geometry":g,"fill":fill,"label":label}));
    }

    let toggle_geometry = geometry(tab, TOGGLE).await?;
    let off_export = export(tab).await?;
    check_eq!(
        style_color(&off_export, &part(TOGGLE, "face"), "background")?,
        button_face,
        "off Expressive toggle uses ButtonFace"
    );
    check_eq!(
        style_color(&off_export, &part(TOGGLE, "label"), "foreground")?,
        button_text,
        "off Expressive toggle uses ButtonText"
    );
    let before = model["counts"][TOGGLE].as_u64().context("toggle count")?;
    let before_checked = model["checked"][TOGGLE].as_bool().context("toggle state")?;
    check!(!before_checked, "Expressive toggle starts off");
    let off = capture(env, tab, "material-buttons-forced-toggle-off.png").await?;
    check_eq!(
        face_pixel(&off, toggle_geometry.face)?,
        over(page, button_face),
        "off toggle paints ButtonFace"
    );
    focus_projected(tab, TOGGLE).await?;
    tab.press("Space").await?;
    model = ready(
        tab,
        &format!(
            "d.checked[{}] === true && d.counts[{}] === {}",
            js(TOGGLE),
            js(TOGGLE),
            before + 1
        ),
    )
    .await?;
    focused(tab, TOGGLE).await?;
    let toggle_tree = ax_tree(tab).await?;
    let toggle_name = model["names"][TOGGLE].as_str().context("toggle name")?;
    let toggle_ax = ax(&toggle_tree, "button", toggle_name)
        .or_else(|_| ax(&toggle_tree, "toggleButton", toggle_name))?;
    check_eq!(
        ax_property(toggle_ax, "pressed").and_then(Value::as_str),
        Some("true"),
        "Chrome AX exposes selected state"
    );
    let on_export = export(tab).await?;
    check_eq!(
        style_color(&on_export, &part(TOGGLE, "face"), "background")?,
        highlight,
        "on Expressive toggle uses Highlight"
    );
    check_eq!(
        style_color(&on_export, &part(TOGGLE, "label"), "foreground")?,
        highlight_text,
        "on Expressive toggle uses HighlightText"
    );
    let on_focus = capture(env, tab, "material-buttons-forced-toggle-focus.png").await?;
    let focus_pixels = ink(&on_focus, toggle_geometry.focus, rgb(canvas_text))?
        .saturating_sub(ink(&on_focus, toggle_geometry.face, rgb(canvas_text))?);
    check!(
        focus_pixels > 20,
        "focused toggle keeps an actual CanvasText ring"
    );
    focus_projected(tab, "button-demo-back").await?;
    let on = capture(env, tab, "material-buttons-forced-toggle-on.png").await?;
    check_eq!(
        face_pixel(&on, toggle_geometry.face)?,
        over(page, highlight),
        "on toggle paints Highlight with byte-space alpha"
    );
    check!(
        ink(
            &on,
            toggle_geometry.label,
            over(over(page, highlight), highlight_text)
        )? > 10,
        "selected label paints HighlightText"
    );
    focus_projected(tab, TOGGLE).await?;
    tab.press("Space").await?;
    model = ready(
        tab,
        &format!(
            "d.checked[{}] === false && d.counts[{}] === {}",
            js(TOGGLE),
            js(TOGGLE),
            before + 2
        ),
    )
    .await?;
    focused(tab, TOGGLE).await?;
    check_eq!(
        geometry(tab, TOGGLE).await?,
        toggle_geometry,
        "toggle state changes do not move its target"
    );
    let restored_face = style_color(&export(tab).await?, &part(TOGGLE, "face"), "background")?;
    check_eq!(
        restored_face,
        button_face,
        "turning the toggle off restores ButtonFace"
    );
    focus_projected(tab, "button-demo-back").await?;
    let returned = capture(env, tab, "material-buttons-forced-toggle-restored.png").await?;
    check_eq!(
        face_pixel(&returned, toggle_geometry.face)?,
        over(page, button_face),
        "off state returns to ButtonFace pixels"
    );

    let disabled_ids = ["button-demo-disabled", "button-demo-disabled-toggle"];
    let disabled_tree = ax_tree(tab).await?;
    for id in disabled_ids {
        ax_button(&disabled_tree, &model, id, true).await?;
        let g = geometry(tab, id).await?;
        let disabled_export = export(tab).await?;
        check_eq!(
            style_color(&disabled_export, &part(id, "face"), "background")?,
            canvas,
            "forced disabled face uses Canvas"
        );
        check_eq!(
            style_color(&disabled_export, &part(id, "label"), "foreground")?,
            gray,
            "forced disabled label uses measured GrayText"
        );
        let image = capture(env, tab, &format!("material-buttons-forced-{id}.png")).await?;
        check_eq!(
            face_pixel(&image, g.face)?,
            page,
            "disabled face paints Canvas"
        );
        check!(
            ink(&image, g.label, over(page, gray))? > 8,
            "disabled label paints measured GrayText"
        );
    }
    click(tab, disabled_ids[0]).await?;
    check_eq!(
        button_model(tab).await?["counts"][disabled_ids[0]],
        model["counts"][disabled_ids[0]],
        "disabled forced-color click dispatches no action"
    );

    focus_projected(tab, TOGGLE).await?;
    media_scheme(tab, false, false, Some("light")).await?;
    let normal = contrast(tab, "normal").await?;
    model = ready(
        tab,
        "d.visible && !d.baseline && d.checked['button-demo-toggle-filled'] === false",
    )
    .await?;
    focused(tab, TOGGLE).await?;
    check_eq!(
        model["counts"][TOGGLE],
        json!(before + 2),
        "normal restore keeps the two explicit toggle actions"
    );
    check_eq!(
        geometry(tab, TOGGLE).await?,
        toggle_geometry,
        "normal restore preserves toggle geometry"
    );
    focus_projected(tab, "button-demo-back").await?;
    let normal_image = capture(env, tab, "material-buttons-normal-restored.png").await?;
    let normal_page = rgb(palette_color(&model, "background")?);
    check_eq!(
        normal_image.sample(1., 1.)?,
        normal_page,
        "normal restore returns the authored page color"
    );
    check_eq!(
        face_pixel(&normal_image, toggle_geometry.face)?,
        over(normal_page, palette_color(&model, "surface_container")?),
        "normal restore returns the off Filled toggle palette"
    );
    Ok(
        json!({"css":css,"forced_appearance":appearance,"normal_appearance":normal,"commands":geometry_rows,"toggle":{"off_pixel":face_pixel(&off, toggle_geometry.face)?,"on_pixel":face_pixel(&on, toggle_geometry.face)?,"restored_pixel":face_pixel(&returned, toggle_geometry.face)?,"focus_pixels":focus_pixels,"before":before,"after":model["counts"][TOGGLE]},"disabled":disabled_ids,"normal_pixel":normal_page}),
    )
}

async fn reveal(tab: &Tab, id: &str) -> Result<Rect> {
    for _ in 0..32 {
        let view = bounds(tab, SCROLL).await?;
        let target = bounds(tab, id).await?;
        if contains(view, target) {
            return Ok(target);
        }
        let canvas = tab.canvas_box().await?;
        tab.mouse_move(canvas[0] + view[0] + 2., canvas[1] + view[1] + view[3] / 2.)
            .await?;
        let direction = if target[1] + target[3] > view[1] + view[3] {
            1.
        } else {
            -1.
        };
        tab.wheel(0., direction * 64.).await?;
        tab.settle().await?;
    }
    anyhow::bail!("trusted wheel could not reveal {id} inside {SCROLL}")
}

async fn tab_to(tab: &Tab, id: &str) -> Result<Vec<String>> {
    let mut visited = Vec::new();
    for _ in 0..32 {
        tab.press("Tab").await?;
        let current = state(tab).await?["focused"]
            .as_str()
            .context("current real keyboard focus ID")?
            .to_owned();
        visited.push(current.clone());
        if current == id {
            focused(tab, id).await?;
            return Ok(visited);
        }
    }
    anyhow::bail!("Tab did not reach {id}: {visited:?}")
}

async fn baseline_compact(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[2],
        "Baseline stays readable at 320 dp in dark RTL at 200 percent in normal and forced colors",
    );
    route(tab, url, true, 1160).await?;
    resize(tab, 320, 880).await?;
    for id in [THEME, RTL, LARGE_TEXT] {
        activate(tab, id).await?;
    }
    let mut model = ready(
        tab,
        "d.baseline && d.dark && d.rtl && d.text_scale === 2 && d.width === 320",
    )
    .await?;
    let theme = contrast(tab, "normal").await?;
    let initial = geometry(tab, BASELINE_WRAPPED).await?;
    check!(
        initial.label[3] > 40. && initial.face[3] >= initial.label[3],
        "the 200 percent Baseline long label wraps inside its face"
    );
    let icon = bounds(tab, &part(BASELINE_WRAPPED, "icon")).await?;
    check!(
        near(icon[2], 18.) && near(icon[3], 18.) && center(icon)[0] < center(initial.label)[0],
        "RTL places the 18 dp trailing icon at the physical left edge"
    );
    let visited = tab_to(tab, BASELINE_WRAPPED).await?;
    check!(
        !visited.contains(&BASELINE_DISABLED.to_owned()),
        "disabled Baseline action is skipped by Tab"
    );
    let normal_model = model.clone();
    let normal_scroller = bounds(tab, SCROLL).await?;
    let normal_geometry = geometry(tab, BASELINE_WRAPPED).await?;
    check!(
        contains(normal_scroller, normal_geometry.focus),
        "keyboard focus reveals the full Baseline focus ring"
    );
    let normal_image = capture(
        env,
        tab,
        "material-buttons-baseline-compact-dark-rtl-200.png",
    )
    .await?;
    let normal_ring = ink(
        &normal_image,
        normal_geometry.focus,
        rgb(palette_color(&model, "secondary")?),
    )?
    .saturating_sub(ink(
        &normal_image,
        normal_geometry.face,
        rgb(palette_color(&model, "secondary")?),
    )?);
    check!(
        normal_ring > 20,
        "normal Baseline focus ring paints outside the face"
    );
    let normal_state = button_model(tab).await?;

    media_scheme(tab, true, false, Some("dark")).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let button_face = css_role(&css, "button", "background")?;
    let button_text = css_role(&css, "button", "foreground")?;
    let gray = rgba(&css["disabled_text"]["rgba"])?;

    focus_projected(tab, BASELINE_WRAPPED).await?;
    focused(tab, BASELINE_WRAPPED).await?;
    let forced_scroller = bounds(tab, SCROLL).await?;
    let forced_geometry = geometry(tab, BASELINE_WRAPPED).await?;
    check!(
        contains(forced_scroller, forced_geometry.focus),
        "forced-color keyboard focus reveals the wrapped button ring"
    );
    check_eq!(
        forced_geometry,
        normal_geometry,
        "forced colors keep the focused Baseline geometry at the same pose"
    );
    let forced_export = export(tab).await?;
    check_eq!(
        style_color(
            &forced_export,
            &part(BASELINE_WRAPPED, "face"),
            "background"
        )?,
        button_face,
        "forced Baseline command uses ButtonFace"
    );
    check_eq!(
        style_color(
            &forced_export,
            &part(BASELINE_WRAPPED, "label"),
            "foreground"
        )?,
        button_text,
        "forced Baseline command uses ButtonText"
    );
    let forced_image = capture(
        env,
        tab,
        "material-buttons-baseline-compact-dark-rtl-200-forced.png",
    )
    .await?;
    let forced_ring = ink(&forced_image, forced_geometry.focus, rgb(canvas_text))?
        .saturating_sub(ink(&forced_image, forced_geometry.face, rgb(canvas_text))?);
    check!(
        forced_ring > 20,
        "forced Baseline focus ring paints CanvasText"
    );
    focus_projected(tab, "button-demo-back").await?;
    let forced_rest = geometry(tab, BASELINE_WRAPPED).await?;
    let rest_image = capture(
        env,
        tab,
        "material-buttons-baseline-compact-dark-rtl-200-forced-rest.png",
    )
    .await?;
    check_eq!(
        face_pixel(&rest_image, forced_rest.face)?,
        over(rgb(canvas), button_face),
        "forced Baseline face composites measured ButtonFace"
    );
    check!(
        ink(
            &rest_image,
            forced_rest.label,
            over(over(rgb(canvas), button_face), button_text)
        )? > 8,
        "forced Baseline wrapped label composites ButtonText"
    );
    focus_projected(tab, BASELINE_WRAPPED).await?;
    media_scheme(tab, false, false, Some("dark")).await?;
    let restored = contrast(tab, "normal").await?;
    model = ready(tab, "d.baseline && d.dark && d.rtl && d.text_scale === 2").await?;
    focused(tab, BASELINE_WRAPPED).await?;
    let restored_geometry = geometry(tab, BASELINE_WRAPPED).await?;
    check_eq!(
        restored_geometry,
        normal_geometry,
        "normal restore preserves the Baseline wrapped geometry"
    );
    check_eq!(
        model["checked"],
        normal_state["checked"],
        "normal restore preserves Baseline checked state"
    );
    let restored_image = capture(
        env,
        tab,
        "material-buttons-baseline-compact-dark-rtl-200-restored.png",
    )
    .await?;
    check_eq!(
        face_pixel(&restored_image, restored_geometry.face)?,
        face_pixel(&normal_image, normal_geometry.face)?,
        "normal Baseline paint returns at the same pose"
    );

    media_scheme(tab, true, false, Some("dark")).await?;
    model = ready(tab, "d.baseline && d.dark && d.rtl && d.text_scale === 2").await?;
    let disabled_rect = reveal(tab, BASELINE_DISABLED).await?;
    let disabled_geom = geometry(tab, BASELINE_DISABLED).await?;
    check!(
        contains(bounds(tab, SCROLL).await?, disabled_geom.hit),
        "forced disabled Baseline target is reachable by trusted wheel"
    );
    let disabled_export = export(tab).await?;
    check_eq!(
        style_color(
            &disabled_export,
            &part(BASELINE_DISABLED, "face"),
            "background"
        )?,
        canvas,
        "forced Baseline disabled face uses Canvas"
    );
    check_eq!(
        style_color(
            &disabled_export,
            &part(BASELINE_DISABLED, "label"),
            "foreground"
        )?,
        gray,
        "forced Baseline disabled ink uses measured GrayText"
    );
    let disabled_image = capture(
        env,
        tab,
        "material-buttons-baseline-compact-forced-disabled.png",
    )
    .await?;
    check_eq!(
        face_pixel(&disabled_image, disabled_geom.face)?,
        rgb(canvas),
        "forced disabled face pixels equal Canvas"
    );
    check!(
        ink(
            &disabled_image,
            disabled_geom.label,
            over(rgb(canvas), gray)
        )? > 8,
        "forced disabled label paints measured GrayText"
    );
    ax_button(&ax_tree(tab).await?, &model, BASELINE_DISABLED, true).await?;
    let disabled_count = model["counts"][BASELINE_DISABLED].clone();
    click(tab, BASELINE_DISABLED).await?;
    check_eq!(
        button_model(tab).await?["counts"][BASELINE_DISABLED],
        disabled_count,
        "forced disabled pointer input is inert"
    );
    Ok(
        json!({"normal":theme,"forced":appearance,"restored":restored,"css":css,"normal_geometry":normal_geometry,"forced_geometry":forced_geometry,"disabled":disabled_rect,"tab_order":visited,"normal_ring_pixels":normal_ring,"forced_ring_pixels":forced_ring,"normal_disabled_model":normal_model,"restored_pixel":face_pixel(&restored_image, restored_geometry.face)?}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    let baseline = baseline_wide(env, &tab, url).await?;
    let expressive = expressive_forced(env, &tab, url).await?;
    let compact = baseline_compact(env, &tab, url).await?;
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "Buttons qualification page errors: {errors:?}"
    );
    env.write_json(
        "browser-material-buttons-qualification.json",
        &json!({"browser":chrome.version,"baseline":baseline,"expressive":expressive,"compact":compact,"errors":errors}),
    )
}
