//! Baseline FAB elevation witnessed from original Chromium screenshots.
use super::material_fab::{advance, pin_clock, touch, touch_enabled};
use super::material_time_input::{ax, ax_property, ax_tree, Raster};
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, ime::find_node, Env};
use anyhow::{Context, Result};
use serde_json::{json, Value};

pub(super) const STEPS: [&str; 2] = ["M433", "M434"];
const ENABLED: &str = "baseline-fab-enabled";
const DISABLED: &str = "baseline-fab-disabled";
type Rgb = [u8; 3];

fn rgb_distance(a: Rgb, b: Rgb) -> u16 {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

async fn focus_ink(tab: &Tab) -> Result<Rgb> {
    let [r, g, b, a]: [u8; 4] =
        serde_json::from_value(state(tab).await?["button_demo"]["palette"]["secondary"].clone())
            .context("FAB Secondary focus ink")?;
    anyhow::ensure!(a == 255, "FAB Secondary is opaque");
    Ok([r, g, b])
}

async fn snapshot(
    env: &Env,
    tab: &Tab,
    variant: &str,
    state_name: &str,
    id: &str,
) -> Result<Value> {
    tab.settle().await?;
    let p = point(tab, id).await?;
    let b = &p.b;
    check!(
        (b[2] - 56.).abs() < 0.75 && (b[3] - 56.).abs() < 0.75,
        "baseline FAB retains its 56 dp hit target"
    );
    let name = format!("material-baseline-fab-{variant}-{state_name}.png");
    let path = env.artifact(&name);
    tab.screenshot(&path).await?;
    let image = Raster::read(tab, path).await?;
    let focus_probe = {
        let x = b[0] + b[2] / 2.;
        let stroke_point = [x, b[1] - 4.];
        let gap_point = [x, b[1] - 1.];
        json!({
            "secondary": focus_ink(tab).await?,
            "stroke_point": stroke_point,
            "stroke_rgb": image.sample(stroke_point[0], stroke_point[1])?,
            "gap_point": gap_point,
            "gap_rgb": image.sample(gap_point[0], gap_point[1])?
        })
    };
    let center = [b[0] + b[2] / 2., b[1] + b[3] / 2.];
    let fill = image.sample(center[0] + 16., center[1])?;
    let mut ink_bounds = [15, 15, -15, -15];
    for row in -14..=14 {
        for col in -14..=14 {
            let ink = image.sample(center[0] + f64::from(col), center[1] + f64::from(row))?;
            if rgb_distance(ink, fill) > 100 {
                ink_bounds[0] = ink_bounds[0].min(col);
                ink_bounds[1] = ink_bounds[1].min(row);
                ink_bounds[2] = ink_bounds[2].max(col);
                ink_bounds[3] = ink_bounds[3].max(row);
            }
        }
    }
    let glyph_size = [
        ink_bounds[2] - ink_bounds[0] + 1,
        ink_bounds[3] - ink_bounds[1] + 1,
    ];
    // The bottom-center scan is outside the face. The remote sample is the
    // same horizontal surface, well away from either FAB.
    let mut samples = Vec::new();
    for dy in 7..=16 {
        let x = b[0] + b[2] / 2.;
        let y = b[1] + b[3] + f64::from(dy);
        samples.push(json!({"point": [x,y], "rgb": image.sample(x,y)?}));
    }
    let background_point = [b[0] + b[2] / 2., b[1] + b[3] + 20.];
    let background = image.sample(background_point[0], background_point[1])?;
    let score: u64 = samples
        .iter()
        .map(|v| {
            let c = v["rgb"].as_array().unwrap();
            (0..3)
                .map(|i| (c[i].as_i64().unwrap() - i64::from(background[i])).unsigned_abs())
                .sum::<u64>()
        })
        .sum();
    Ok(
        json!({"png":name,"bounds":b,"canvas":tab.canvas_box().await?,"samples":samples,"background_point":background_point,"background":background,"score":score,"glyph_size":glyph_size,"fill":fill,"focus_probe":focus_probe}),
    )
}

async fn wave(env: &Env, tab: &Tab, id: &str) -> Result<()> {
    let p = point(tab, id).await?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let child = find_node(&dom, id)?["first_child"]
        .as_u64()
        .context("FAB face")? as usize;
    let frame = &dom["layout"]["nodes"][child]["bounds"];
    let x = frame["x"].as_f64().context("face x")?;
    let y = frame["y"].as_f64().context("face y")?;
    let width = frame["width"].as_f64().context("face width")?;
    let probes = [
        [x + 7., y + width / 2.],
        [x + width - 7., y + width / 2.],
        [x + 1., y + 1.],
    ];
    let mut phases = Vec::new();
    tab.mouse_move(4., 52.).await?;
    pin_clock(tab).await?;
    touch_enabled(tab, true).await?;
    for (label, ms) in [("rest", 0), ("early", 196), ("held", 450), ("cancel", 850)] {
        if label == "early" {
            // On Small, start inside the 48 dp target and outside the 40 dp face.
            let start = if width == 40. { x - 1. } else { x + 6. };
            touch(
                tab,
                "touchStart",
                Some((p.canvas[0] + start, p.canvas[1] + y + width / 2.)),
            )
            .await?;
            // A touch ripple starts 150 ms after the first pressed frame.
            tab.settle().await?;
        } else if label == "cancel" {
            touch(tab, "touchCancel", None).await?;
        }
        advance(tab, ms).await?;
        let file = env.artifact(&format!("material-baseline-{id}-wave-{label}.png"));
        tab.screenshot(&file).await?;
        let image = Raster::read(tab, file).await?;
        phases.push([
            image.sample(probes[0][0], probes[0][1])?,
            image.sample(probes[1][0], probes[1][1])?,
            image.sample(probes[2][0], probes[2][1])?,
        ]);
    }
    touch_enabled(tab, false).await?;
    tab.eval("delete performance.now").await?;
    let [rest, early, held, cancel] = phases.as_slice() else {
        anyhow::bail!("missing FAB ripple frames");
    };
    check!(
        rgb_distance(early[0], rest[0]) >= 8 && rgb_distance(early[1], rest[1]) <= 4,
        "off-center touch paints the nearby part of the face first"
    );
    check!(
        rgb_distance(held[0], held[1]) <= 3 && rgb_distance(held[1], rest[1]) >= 15,
        "held ripple covers both ends of the face"
    );
    check!(
        rgb_distance(held[2], rest[2]) <= 4 && rgb_distance(early[2], rest[2]) <= 4,
        "rounded corners clip the expanding FAB ripple"
    );
    check!(
        rgb_distance(cancel[0], rest[0]) <= 3 && rgb_distance(cancel[1], rest[1]) <= 3,
        "cancelling the touch clears its pulse"
    );
    Ok(())
}

async fn variant(env: &Env, tab: &Tab, name: &str, dark: bool) -> Result<Value> {
    if dark {
        click(tab, "fab-demo-theme").await?;
        click(tab, "fab-demo-rtl").await?;
        click(tab, "fab-demo-large-text").await?;
        tab.viewport(320, 924).await?;
        tab.wait_for("JSON.parse(window.gallery.export_dom()).layout?.viewport?.width === 320")
            .await?;
        until(
            tab,
            "s.dark && s.expressive_fab.rtl && s.expressive_fab.text_scale === 2",
        )
        .await?;
    }
    let initial = state(tab).await?["expressive_fab"]["baseline_actions"]
        .as_u64()
        .context("baseline action count")?;
    tab.mouse_move(4., 52.).await?;
    let rest = snapshot(env, tab, name, "rest", ENABLED).await?;
    let p = point(tab, ENABLED).await?;
    tab.mouse_move(p.x, p.y).await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.hovered === {}",
        js(ENABLED)
    ))
    .await?;
    let hover = snapshot(env, tab, name, "hover", ENABLED).await?;
    tab.mouse_down().await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(ENABLED)
    ))
    .await?;
    let press = snapshot(env, tab, name, "press", ENABLED).await?;
    tab.mouse_up().await?;
    until(
        tab,
        &format!("s.expressive_fab.baseline_actions === {}", initial + 1),
    )
    .await?;
    tab.mouse_move(4., 52.).await?;
    until(tab, &format!("s.focused === {}", js(ENABLED))).await?;
    let pointer = snapshot(env, tab, name, "pointer-away", ENABLED).await?;
    until(tab, "!s.expressive_fab.tooltip_shown").await?;
    let proxy = format!(
        "document.querySelector({})",
        js(format!(
            "#surface-accessibility [data-surface-id=\"{ENABLED}\"]"
        ))
    );
    tab.eval("document.getElementById('surface').focus()")
        .await?;
    tab.eval(&format!("{proxy}.focus()")).await?;
    until(tab, &format!("s.focused === {}", js(ENABLED))).await?;
    let focus = snapshot(env, tab, name, "focus", ENABLED).await?;
    tab.press("Enter").await?;
    until(
        tab,
        &format!("s.expressive_fab.baseline_actions === {}", initial + 2),
    )
    .await?;
    until(tab, &format!("s.focused === {}", js(ENABLED))).await?;
    let predecessor = "fab-demo-large-text";
    tab.eval(&format!(
        "document.querySelector('[data-surface-id={predecessor}]').focus()"
    ))
    .await?;
    tab.press("Tab").await?;
    until(tab, &format!("s.focused === {}", js(ENABLED))).await?;
    let keyboard = snapshot(env, tab, name, "keyboard", ENABLED).await?;
    until(tab, "s.expressive_fab.tooltip_shown").await?;
    let disabled = snapshot(env, tab, name, "disabled", DISABLED).await?;
    let before = state(tab).await?["expressive_fab"]["baseline_actions"]
        .as_u64()
        .context("baseline actions")?;
    let semantics = tab.eval_json(&format!("JSON.stringify({{name:{proxy}?.getAttribute('aria-label'),role:{proxy}?.getAttribute('role'),tag:{proxy}?.tagName,focused:document.activeElement === {proxy}}})")).await?;
    let tree = ax_tree(tab).await?;
    let enabled_ax = ax(&tree, "button", "Add baseline")?;
    let disabled_ax = ax(&tree, "button", "Add disabled baseline")?;
    check!(
        ax_property(enabled_ax, "focused") == Some(&json!(true))
            && ax_property(enabled_ax, "disabled") != Some(&json!(true)),
        "Chrome exposes the named enabled action with focus"
    );
    check!(
        ax_property(disabled_ax, "disabled") == Some(&json!(true))
            && ax_property(disabled_ax, "focused") != Some(&json!(true)),
        "Chrome exposes the disabled action without focus"
    );
    let accessibility = json!({"enabled": enabled_ax, "disabled": disabled_ax});
    let d = point(tab, DISABLED).await?;
    tab.mouse_move(d.x, d.y).await?;
    tab.mouse_down().await?;
    tab.mouse_up().await?;
    check!(
        state(tab).await?["expressive_fab"]["baseline_actions"] == before,
        "disabled FAB does not activate"
    );
    check!(
        semantics["name"] == "Add baseline" && semantics["focused"] == true,
        "named baseline FAB retains focus"
    );
    check!(
        rest["score"].as_u64().unwrap_or(0) > 0 && hover["score"].as_u64() > rest["score"].as_u64(),
        "outside-face PNG pixels show rest shadow and larger hover shadow"
    );
    let focused_probe = &focus["focus_probe"];
    let resting_probe = &rest["focus_probe"];
    let focused_stroke: Rgb = serde_json::from_value(focused_probe["stroke_rgb"].clone())?;
    let resting_stroke: Rgb = serde_json::from_value(resting_probe["stroke_rgb"].clone())?;
    let secondary: Rgb = serde_json::from_value(focused_probe["secondary"].clone())?;
    let focused_gap: Rgb = serde_json::from_value(focused_probe["gap_rgb"].clone())?;
    let resting_gap: Rgb = serde_json::from_value(resting_probe["gap_rgb"].clone())?;
    check!(
        rgb_distance(focused_stroke, secondary) <= 16
            && rgb_distance(focused_stroke, resting_stroke) >= 40,
        "focused PNG paints the Secondary outline above the face"
    );
    check!(
        focused_probe["stroke_point"] == resting_probe["stroke_point"]
            && focused_probe["gap_point"] == resting_probe["gap_point"]
            && rgb_distance(focused_gap, resting_gap) <= 8,
        "focused PNG keeps the exterior 2 dp gap clear"
    );
    let stroke = |frame: &Value| -> Result<Rgb> {
        Ok(serde_json::from_value(
            frame["focus_probe"]["stroke_rgb"].clone(),
        )?)
    };
    check!(
        rgb_distance(stroke(&pointer)?, resting_stroke) <= 8
            && rgb_distance(stroke(&keyboard)?, secondary) <= 16,
        "trusted mouse release leaves no ring, while Tab paints Secondary"
    );
    touch_enabled(tab, true).await?;
    touch(tab, "touchStart", Some((p.x, p.y))).await?;
    touch(tab, "touchEnd", None).await?;
    touch_enabled(tab, false).await?;
    until(
        tab,
        &format!("s.expressive_fab.baseline_actions === {}", before + 1),
    )
    .await?;
    let tap = snapshot(env, tab, name, "touch", ENABLED).await?;
    check!(
        rgb_distance(stroke(&tap)?, secondary) > 30,
        "touch leaves the outer focus ring clear"
    );
    tab.mouse_move(4., 52.).await?;
    tab.mouse_move(p.x, p.y).await?;
    until(tab, "s.expressive_fab.tooltip_shown").await?;
    let rest_score = rest["score"].as_i64().context("rest score")?;
    for item in [&focus, &press] {
        let score = item["score"].as_i64().context("state score")?;
        check!(
            (score - rest_score).abs() <= (rest_score / 20).max(4),
            "focus and press retain rest shadow paint"
        );
    }
    check!(
        disabled["score"] == 0,
        "disabled baseline has no outside-face shadow"
    );
    Ok(
        json!({"variant":name,"rest":rest,"hover":hover,"press":press,"focus":focus,"keyboard":keyboard,"pointer":pointer,"touch":tap,"disabled":disabled,"semantics":semantics,"accessibility":accessibility,
            "viewport":[tab.eval("innerWidth").await?,tab.eval("innerHeight").await?],
            "device_scale":tab.eval("devicePixelRatio").await?,"actions":before}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    click(&tab, "section-1").await?;
    until(&tab, "s.section === 1").await?;
    wave(env, &tab, "fab-small").await?;
    click(&tab, "fab-demo-show").await?;
    until(&tab, "s.expressive_fab.open").await?;
    click(&tab, "fab-demo-baseline").await?;
    until(&tab, "s.expressive_fab.baseline").await?;
    step(
        STEPS[0],
        "baseline FAB outside-face shadows and retained action in wide light mode",
    );
    wave(env, &tab, ENABLED).await?;
    let wide = variant(env, &tab, "wide-light", false).await?;
    step(
        STEPS[1],
        "baseline FAB outside-face shadows and retained action in compact dark RTL mode",
    );
    let compact = variant(env, &tab, "compact-dark-rtl", true).await?;
    for axis in 0..2 {
        let regular = wide["rest"]["glyph_size"][axis]
            .as_i64()
            .context("100 percent icon")?;
        let large_text = compact["rest"]["glyph_size"][axis]
            .as_i64()
            .context("200 percent icon")?;
        check!(
            regular > 4 && regular.abs_diff(large_text) <= 1,
            "the single-icon FAB keeps its icon size at 200 percent text"
        );
    }
    env.write_json(
        "browser-material-baseline-fab.json",
        &json!({"browser":chrome.version,"wide":wide,"compact":compact}),
    )
}
