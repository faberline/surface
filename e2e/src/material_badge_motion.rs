//! Optional Badge acknowledgement motion in the WebGPU Gallery.

use super::{click, material_badge::visible_click, state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};
use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{ax_tree, focus_projected, focused, resize, Raster};

pub(super) const STEPS: [&str; 2] = ["M403", "M404"];
const OWNER: &str = "badge-motion-owner";
const FACE: &str = "badge-motion-face";

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.badge_motion)")).await?;
    tab.settle().await
}

async fn pin_clock(tab: &Tab) -> Result<()> {
    tab.eval(
        "(() => {
          const start = Math.ceil(performance.now());
          window.badgeMotionElapsed = 0;
          Object.defineProperty(performance, 'now', {
            configurable: true, value: () => start + window.badgeMotionElapsed,
          });
        })()",
    )
    .await?;
    Ok(())
}

async fn advance(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.badgeMotionElapsed = {ms}"))
        .await?;
    tab.settle().await
}

async fn face_bounds(tab: &Tab) -> Result<[f64; 4]> {
    let exported = tab.eval_json("window.gallery.export_dom()").await?;
    let nodes = exported["dom"]["nodes"].as_array().context("DOM nodes")?;
    let index = nodes
        .iter()
        .position(|node| node["stable_id"] == FACE)
        .context("Badge face layout identity")?;
    let layout = exported["layout"]["nodes"]
        .as_array()
        .context("layout nodes")?
        .get(index)
        .context("Badge face geometry")?;
    Ok([
        layout["bounds"]["x"].as_f64().context("face x")?,
        layout["bounds"]["y"].as_f64().context("face y")?,
        layout["bounds"]["width"].as_f64().context("face width")?,
        layout["bounds"]["height"].as_f64().context("face height")?,
    ])
}

async fn face_present(tab: &Tab) -> Result<bool> {
    let exported = tab.eval_json("window.gallery.export_dom()").await?;
    Ok(exported["dom"]["nodes"]
        .as_array()
        .context("DOM nodes")?
        .iter()
        .any(|node| node["stable_id"] == FACE))
}

async fn capture(env: &Env, tab: &Tab, label: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-badge-motion-{label}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

fn changed(before: &Raster, after: &Raster, [x, y, w, h]: [f64; 4]) -> Result<usize> {
    let mut changed = 0;
    for row in 0..h.ceil() as u32 {
        for column in 0..w.ceil() as u32 {
            let x = x + f64::from(column) + 0.5;
            let y = y + f64::from(row) + 0.5;
            if before.sample(x, y)? != after.sample(x, y)? {
                changed += 1;
            }
        }
    }
    Ok(changed)
}

async fn owner_ax_name(tab: &Tab) -> Result<String> {
    let expected = state(tab).await?["badge_motion"]["name"]
        .as_str()
        .context("expected owner name")?
        .to_owned();
    let tree = ax_tree(tab).await?;
    check_eq!(
        tab.eval(&format!(
            "{} === null",
            super::material_time_input::projected(FACE)
        ))
        .await?,
        true,
        "the badge face stays decorative"
    );
    tree.iter()
        .find(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == json!(expected)
        })
        .and_then(|node| node["name"]["value"].as_str())
        .map(str::to_owned)
        .context("Badge owner in Chrome accessibility tree")
}

async fn setup(tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 640, 620).await?;
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    visible_click(tab, "badge-motion-demo-show").await?;
    ready(tab, "d.visible && !d.acknowledged").await?;
    Ok(())
}

async fn normal(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M403",
        "Badge acknowledgement fades, clears its name at once, and reverses on quick reopen",
    );
    setup(tab).await?;
    pin_clock(tab).await?;
    focus_projected(tab, OWNER).await?;
    let owner_before = super::material_time_input::bounds(tab, OWNER).await?;
    let face_before = face_bounds(tab).await?;
    check!(
        (face_before[0] - owner_before[0] - 24.).abs() <= 0.5
            && (face_before[1] + face_before[3] - owner_before[1] - 26.).abs() <= 0.5,
        "animated count anchors to the centered 24 dp artwork"
    );
    let canvas = tab.canvas_box().await?;
    let full = capture(env, tab, "light-full").await?;
    tab.press("Enter").await?;
    ready(tab, "d.acknowledged && d.opacity === 1").await?;
    focused(tab, OWNER).await?;
    check_eq!(
        super::material_time_input::bounds(tab, OWNER).await?,
        owner_before,
        "acknowledgement keeps owner geometry"
    );
    check_eq!(
        owner_ax_name(tab).await?,
        "收件匣".to_owned(),
        "owner name clears immediately"
    );
    advance(tab, 36).await?;
    ready(tab, "d.opacity > 0 && d.opacity < 1").await?;
    let middle_bounds = face_bounds(tab).await?;
    check_eq!(middle_bounds, face_before, "fading keeps the badge bounds");
    let middle = capture(env, tab, "light-exit-mid").await?;
    let middle_delta = changed(&full, &middle, face_before)?;
    check!(
        middle_delta > 0,
        "WebGPU pixels change during Badge fade: {middle_delta}"
    );
    advance(tab, 68).await?;
    ready(tab, "d.opacity > 0 && d.opacity < 1").await?;
    let at_reopen = state(tab).await?["badge_motion"]["opacity"]
        .as_f64()
        .context("opacity")?;
    tab.press("Enter").await?;
    ready(
        tab,
        &format!("!d.acknowledged && d.opacity >= {}", at_reopen - 0.001),
    )
    .await?;
    check_eq!(
        owner_ax_name(tab).await?,
        "收件匣，7 則未讀".to_owned(),
        "reopen restores the accessible count"
    );
    focused(tab, OWNER).await?;
    advance(tab, 800).await?;
    ready(tab, "!d.acknowledged && d.opacity === 1").await?;
    let reopened = capture(env, tab, "light-reopened").await?;
    check!(
        changed(&full, &reopened, face_before)? <= 2,
        "reopened Badge returns to its original paint"
    );
    // A trusted pointer activation uses the same owner action and clears the AX name immediately.
    click(tab, OWNER).await?;
    ready(tab, "d.acknowledged").await?;
    check_eq!(
        owner_ax_name(tab).await?,
        "收件匣".to_owned(),
        "pointer acknowledgement clears the name"
    );
    advance(tab, 1600).await?;
    ready(tab, "d.opacity === 0").await?;
    check!(
        !face_present(tab).await?,
        "the decorative face leaves the DOM after the fade"
    );
    let cleared = capture(env, tab, "light-cleared").await?;
    let cleared_delta = changed(&reopened, &cleared, face_before)?;
    check!(
        cleared_delta > 0,
        "acknowledgement removes the painted badge"
    );
    tab.eval("delete performance.now").await?;
    Ok(
        json!({"owner":owner_before,"badge":face_before,"canvas":canvas,
        "mid_fade_changed_pixels":middle_delta,"cleared_changed_pixels":cleared_delta,
        "reopened_pixels_match":changed(&full,&reopened,face_before)? <= 2,
        "normal_exit_removed_face":!face_present(tab).await?,"pointer_acknowledged":true}),
    )
}

async fn reduced(env: &Env, url: &str, tab: &Tab) -> Result<Value> {
    step(
        "M404",
        "Dark RTL Badge clears immediately with reduced motion at 320 dp and 200% text",
    );
    tab.goto(url).await?;
    setup(tab).await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    click(tab, "badge-motion-direction").await?;
    until(tab, "s.badges.rtl").await?;
    click(tab, "badge-motion-scale").await?;
    until(tab, "s.badges.text_scale === 2").await?;
    resize(tab, 320, 580).await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    )
    .await?;
    tab.wait_for("matchMedia('(prefers-reduced-motion: reduce)').matches")
        .await?;
    pin_clock(tab).await?;
    ready(tab, "!d.acknowledged && d.opacity === 1").await?;
    focus_projected(tab, OWNER).await?;
    let before = face_bounds(tab).await?;
    let canvas = tab.canvas_box().await?;
    let image = capture(env, tab, "dark-rtl-200-full").await?;
    tab.press("Enter").await?;
    ready(tab, "d.acknowledged && d.opacity === 0").await?;
    check_eq!(
        owner_ax_name(tab).await?,
        "收件匣".to_owned(),
        "reduced-motion owner name clears immediately"
    );
    focused(tab, OWNER).await?;
    tab.settle().await?;
    let after = capture(env, tab, "dark-rtl-200-cleared").await?;
    let delta = changed(&image, &after, before)?;
    check!(delta > 0, "reduced motion removes badge pixels at once");
    tab.eval("delete performance.now").await?;
    Ok(
        json!({"viewport":[320,580],"direction":"rtl","text_scale":2,"reduced_motion":true,
        "badge":before,"canvas":canvas,"cleared_changed_pixels":delta}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(640, 664, 2.).await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"no-preference"}]}),
    )
    .await?;
    tab.goto(url).await?;
    let normal = normal(env, &tab).await?;
    let reduced = reduced(env, url, &tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "Badge motion page errors: {errors:?}");
    env.write_json(
        "browser-material-badge-motion.json",
        &json!({
            "browser":chrome.version,"steps":STEPS,"normal":normal,"reduced":reduced,"errors":errors
        }),
    )
}
