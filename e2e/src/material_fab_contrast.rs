//! Standard FAB display-contrast pixels and input in the Gallery.
use super::material_time_input::{ax, ax_property, ax_tree, Raster};
use super::material_web_contrast;
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, Env};
use anyhow::{Context, Result};
use serde_json::{json, Value};

pub(super) const STEPS: [&str; 2] = ["M454", "M455"];
const ACTION: &str = "fab-demo-action";

fn rgb(value: &Value) -> Result<[u8; 3]> {
    let rgba: [u8; 4] = serde_json::from_value(value.clone()).context("system color")?;
    anyhow::ensure!(rgba[3] == 255, "system color is opaque");
    Ok([rgba[0], rgba[1], rgba[2]])
}

async fn legacy_diagnostic(env: &Env, tab: &Tab, compact: bool, reason: &str) -> Result<()> {
    let suffix = if compact { "compact" } else { "wide" };
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let inspect = state(tab).await?;
    let tree = ax_tree(tab).await?;
    let canvas = tab.canvas_box().await?;
    let screenshot = format!("fab-legacy-diagnostic-{suffix}.png");
    tab.screenshot(&env.artifact(&screenshot)).await?;
    env.write_json(
        &format!("fab-legacy-diagnostic-{suffix}.json"),
        &json!({
            "reason": reason, "dom": dom, "inspect": inspect, "ax": tree,
            "canvas": canvas, "screenshot": screenshot,
            "viewport": [tab.eval("innerWidth").await?, tab.eval("innerHeight").await?],
            "device_scale": tab.eval("devicePixelRatio").await?
        }),
    )
}

async fn variant(env: &Env, tab: &Tab, compact: bool) -> Result<Value> {
    if compact {
        click(tab, "fab-demo-theme").await?;
        click(tab, "fab-demo-rtl").await?;
        click(tab, "fab-demo-large-text").await?;
        tab.viewport(320, 924).await?;
        until(
            tab,
            "s.dark && s.expressive_fab.rtl && s.expressive_fab.text_scale === 2",
        )
        .await?;
        tab.wait_for("JSON.parse(window.gallery.export_dom()).layout?.viewport?.width === 320")
            .await?;
    }
    let scheme = if compact { "dark" } else { "light" };
    material_web_contrast::media_scheme(tab, false, false, Some(scheme)).await?;
    let normal = material_web_contrast::contrast(tab, "normal").await?;
    let before_bounds = point(tab, ACTION).await?.b;
    let canvas = tab.canvas_box().await?;
    let viewport = [
        tab.eval("innerWidth").await?,
        tab.eval("innerHeight").await?,
    ];
    let device_scale = tab.eval("devicePixelRatio").await?;
    let normal_media = tab.eval_json("JSON.stringify({forced:matchMedia('(forced-colors: active)').matches,more:matchMedia('(prefers-contrast: more)').matches,light:matchMedia('(prefers-color-scheme: light)').matches,dark:matchMedia('(prefers-color-scheme: dark)').matches})").await?;
    let proxy = format!(
        "document.querySelector({})",
        js(format!(
            "#surface-accessibility [data-surface-id=\"{ACTION}\"]"
        ))
    );
    tab.eval(&format!("{proxy}.focus()")).await?;
    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    tab.wait_for(&format!("document.activeElement === {proxy}"))
        .await?;
    tab.mouse_move(4., 52.).await?;
    tab.settle().await?;
    let normal_path = env.artifact(if compact {
        "fab-increased-dark-normal.png"
    } else {
        "fab-increased-light-normal.png"
    });
    tab.screenshot(&normal_path).await?;
    let normal_image = Raster::read(tab, normal_path).await?;
    let b = &before_bounds;
    let samples = [
        [b[0] + b[2] / 2., b[1] + b[3] / 2.],
        [b[0] + 10., b[1] + b[3] / 2.],
        [b[0] + b[2] / 2., b[1] - 4.],
    ];
    let mut normal_pixels = Vec::new();
    for sample in samples {
        normal_pixels.push(normal_image.sample(sample[0], sample[1])?);
    }
    material_web_contrast::media_scheme(tab, false, true, Some(scheme)).await?;
    let increased = material_web_contrast::contrast(tab, "increased").await?;
    let increased_media = tab.eval_json("JSON.stringify({forced:matchMedia('(forced-colors: active)').matches,more:matchMedia('(prefers-contrast: more)').matches,light:matchMedia('(prefers-color-scheme: light)').matches,dark:matchMedia('(prefers-color-scheme: dark)').matches})").await?;
    check!(
        normal["theme"]["is_dark"] == increased["theme"]["is_dark"]
            && increased["theme"]["is_dark"] == compact,
        "increased contrast preserves the authored light or dark theme"
    );
    check!(
        increased["system_colors"].is_null(),
        "increased contrast has no forced palette"
    );
    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    tab.wait_for(&format!("document.activeElement === {proxy}"))
        .await?;
    check!(
        point(tab, ACTION).await?.b == before_bounds,
        "increased contrast preserves FAB geometry"
    );
    let increased_path = env.artifact(if compact {
        "fab-increased-dark.png"
    } else {
        "fab-increased-light.png"
    });
    tab.screenshot(&increased_path).await?;
    let increased_image = Raster::read(tab, increased_path).await?;
    let mut increased_pixels = Vec::new();
    for sample in samples {
        increased_pixels.push(increased_image.sample(sample[0], sample[1])?);
    }
    check!(
        normal_pixels[0] != increased_pixels[0],
        "increased contrast changes icon pixels"
    );
    check!(
        normal_pixels[1] != increased_pixels[1],
        "increased contrast changes face pixels"
    );
    check!(
        normal_pixels[2] != increased_pixels[2],
        "increased contrast changes focus pixels"
    );
    let count = state(tab).await?["expressive_fab"]["actions"]
        .as_u64()
        .context("action count")?;
    tab.press("Enter").await?;
    until(tab, &format!("s.expressive_fab.actions === {}", count + 1)).await?;
    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    let increased_action_after = state(tab).await?["expressive_fab"]["actions"].clone();
    material_web_contrast::media_scheme(tab, true, false, Some(scheme)).await?;
    let forced = material_web_contrast::contrast(tab, "forced").await?;
    let forced_media = tab.eval_json("JSON.stringify({forced:matchMedia('(forced-colors: active)').matches,more:matchMedia('(prefers-contrast: more)').matches,light:matchMedia('(prefers-color-scheme: light)').matches,dark:matchMedia('(prefers-color-scheme: dark)').matches})").await?;
    let css = material_web_contrast::palette_with_disabled(tab, &forced).await?;
    let face = rgb(&css["pairs"]["button"]["background"])?;
    let ink = rgb(&css["pairs"]["button"]["foreground"])?;
    let canvas_ink = rgb(&css["pairs"]["canvas"]["foreground"])?;
    let after_bounds = point(tab, ACTION).await?.b;
    check!(
        before_bounds == after_bounds,
        "forced colors preserve FAB hit geometry"
    );
    let theme_proxy = format!(
        "document.querySelector({})",
        js("#surface-accessibility [data-surface-id=\"fab-demo-theme\"]")
    );
    tab.eval(&format!("{theme_proxy}.focus()")).await?;
    until(tab, "s.focused !== 'fab-demo-action'").await?;
    tab.mouse_move(4., 52.).await?;
    tab.settle().await?;
    let name = if compact {
        "material-fab-contrast-compact.png"
    } else {
        "material-fab-contrast-wide.png"
    };
    let rest_name = if compact {
        "material-fab-contrast-compact-rest.png"
    } else {
        "material-fab-contrast-wide-rest.png"
    };
    let rest_path = env.artifact(rest_name);
    tab.screenshot(&rest_path).await?;
    let rest = Raster::read(tab, rest_path).await?;
    let b = &after_bounds;
    let pixels = rest.colors([b[0], b[1], b[2], b[3]])?;
    check!(
        pixels.get(&face).copied().unwrap_or(0) > 100,
        "FAB face paints the system ButtonFace"
    );
    check!(
        pixels.get(&ink).copied().unwrap_or(0) > 10,
        "FAB paints system ButtonText pixels"
    );
    tab.eval(&format!("{proxy}.focus()")).await?;
    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    tab.wait_for(&format!("document.activeElement === {proxy}"))
        .await?;
    tab.settle().await?;
    let path = env.artifact(name);
    tab.screenshot(&path).await?;
    let image = Raster::read(tab, path).await?;
    let ring = image.sample(b[0] + b[2] / 2., b[1] - 4.)?;
    check!(
        ring == canvas_ink,
        "focused FAB paints CanvasText outside the face"
    );
    let initial = state(tab).await?["expressive_fab"]["actions"]
        .as_u64()
        .context("action count")?;
    tab.press("Enter").await?;
    until(
        tab,
        &format!("s.expressive_fab.actions === {}", initial + 1),
    )
    .await?;
    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    let forced_action_after = state(tab).await?["expressive_fab"]["actions"].clone();
    click(tab, "fab-demo-baseline").await?;
    until(tab, "s.expressive_fab.baseline").await?;
    let legacy = "baseline-fab-enabled";
    let disabled = "baseline-fab-disabled";
    let presentation = r#"(() => {
        const root = document.querySelector('#surface-accessibility');
        return ['baseline-fab-enabled', 'baseline-fab-disabled'].every(id => {
            const node = root?.querySelector(`[data-surface-id="${id}"]`);
            const bounds = window.gallery.control_bounds(id);
            return node && node.isConnected && bounds.length === 4 && bounds[2] > 0 && bounds[3] > 0;
        });
    })()"#;
    if let Err(error) = tab.wait_for(presentation).await {
        let _ = legacy_diagnostic(
            env,
            tab,
            compact,
            &format!("legacy presentation: {error:#}"),
        )
        .await;
        return Err(error.context("waiting for both legacy FAB controls"));
    }
    tab.settle().await?;
    let legacy_before = point(tab, legacy).await?.b;
    let d = point(tab, disabled).await?;
    let tree = ax_tree(tab).await?;
    let disabled_ax = match ax(&tree, "button", "Add disabled baseline") {
        Ok(node) => node,
        Err(error) => {
            let _ =
                legacy_diagnostic(env, tab, compact, &format!("legacy Chrome AX: {error:#}")).await;
            return Err(error);
        }
    };
    check!(
        ax_property(disabled_ax, "disabled") == Some(&json!(true)),
        "Chrome exposes the forced disabled FAB as disabled"
    );
    let baseline_count = state(tab).await?["expressive_fab"]["baseline_actions"]
        .as_u64()
        .context("baseline action count")?;
    tab.mouse_move(d.x, d.y).await?;
    tab.mouse_down().await?;
    tab.mouse_up().await?;
    let baseline_after = state(tab).await?["expressive_fab"]["baseline_actions"].clone();
    check!(
        baseline_after == baseline_count,
        "forced disabled FAB rejects pointer activation"
    );
    let legacy_proxy = format!(
        "document.querySelector({})",
        js(format!(
            "#surface-accessibility [data-surface-id=\"{legacy}\"]"
        ))
    );
    tab.eval(&format!("{legacy_proxy}.focus()")).await?;
    until(tab, &format!("s.focused === {}", js(legacy))).await?;
    tab.settle().await?;
    let legacy_bounds = point(tab, legacy).await?.b;
    let legacy_path = env.artifact(if compact {
        "fab-legacy-forced-dark.png"
    } else {
        "fab-legacy-forced-light.png"
    });
    tab.screenshot(&legacy_path).await?;
    let legacy_image = Raster::read(tab, legacy_path).await?;
    let canvas_rgb = rgb(&css["pairs"]["canvas"]["background"])?;
    let mut edge_sample = Value::Null;
    if face == canvas_rgb {
        let edge = legacy_image.sample(
            legacy_bounds[0] + legacy_bounds[2] / 2.,
            legacy_bounds[1] + 1.,
        )?;
        edge_sample = json!({"point":[legacy_bounds[0] + legacy_bounds[2] / 2., legacy_bounds[1] + 1.], "rgb":edge});
        check!(
            edge == ink || edge == canvas_ink,
            "legacy forced FAB paints a contrasting edge when ButtonFace equals Canvas"
        );
    }
    let legacy_ring = legacy_image.sample(
        legacy_bounds[0] + legacy_bounds[2] / 2.,
        legacy_bounds[1] - 4.,
    )?;
    check!(
        legacy_ring == canvas_ink,
        "legacy forced FAB paints CanvasText focus"
    );
    let mut gray_sample = Value::Null;
    if !css["disabled_text"].is_null() {
        let gray = rgb(&css["disabled_text"]["rgba"])?;
        let disabled_pixels = legacy_image.colors([d.b[0], d.b[1], d.b[2], d.b[3]])?;
        let gray_count = disabled_pixels.get(&gray).copied().unwrap_or(0);
        gray_sample = json!({"rgb":gray, "count":gray_count, "bounds":d.b});
        check!(gray_count > 0, "legacy disabled FAB paints GrayText");
    }
    click(tab, "fab-demo-baseline").await?;
    until(tab, "!s.expressive_fab.baseline").await?;
    Ok(
        json!({"screenshot":name,"bounds":after_bounds,"canvas":canvas,"viewport":viewport,"device_scale":device_scale,
            "scheme":scheme,"normal_media":normal_media,"increased_media":increased_media,"forced_media":forced_media,
            "normal":normal,"increased":increased,"forced":forced,"increased_action_before":count,"increased_action_after":increased_action_after,
            "forced_action_before":initial,"forced_action_after":forced_action_after,"baseline_action_before":baseline_count,"baseline_action_after":baseline_after,
            "button_face":face,"button_text":ink,"ring":ring,"css":css,"normal_pixels":normal_pixels,"increased_pixels":increased_pixels,
            "disabled_ax":disabled_ax,"legacy_bounds_before":legacy_before,"legacy_bounds":legacy_bounds,"disabled_bounds":d.b,
            "legacy_ring":legacy_ring,"edge_sample":edge_sample,"gray_sample":gray_sample}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    click(&tab, "section-1").await?;
    until(&tab, "s.section === 1").await?;
    click(&tab, "fab-demo-show").await?;
    until(&tab, "s.expressive_fab.open").await?;
    step(
        STEPS[0],
        "FAB forced-color paint and activation in wide light mode",
    );
    let wide = variant(env, &tab, false).await?;
    material_web_contrast::media(&tab, false, false).await?;
    material_web_contrast::contrast(&tab, "normal").await?;
    step(
        STEPS[1],
        "FAB forced-color paint and activation in compact dark RTL mode",
    );
    let compact = variant(env, &tab, true).await?;
    env.write_json(
        "browser-material-fab-contrast.json",
        &json!({"browser":chrome.version,"wide":wide,"compact":compact}),
    )
}
