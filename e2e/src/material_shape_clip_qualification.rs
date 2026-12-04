//! Real Gallery logical corners and rounded descendant clipping.
use super::{
    material_badge::visible_click,
    material_list_corners::{freeze, leave_rows, reduced_motion, tick},
    material_time_input::{activate, bounds, focus_projected, focused, resize},
    material_web_contrast_png::CanvasPng,
    point, state, until,
};
use crate::{
    browser::{Chrome, Tab},
    check,
    check::step,
    check_eq, Env,
};
use anyhow::{Context, Result};
use serde_json::{json, Value};

pub(super) const STEPS: [&str; 2] = ["M523", "M524"];
const SHOW: &str = "shape-foundation-show";
const BACK: &str = "shape-foundation-back";
const SUBJECT: &str = "shape-foundation-motion";

fn node<'a>(dom: &'a Value, id: &str) -> Result<&'a Value> {
    dom["dom"]["nodes"]
        .as_array()
        .context("DOM nodes")?
        .iter()
        .find(|n| n["stable_id"] == id)
        .with_context(|| format!("shape node {id}"))
}
async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}
async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.shape_foundation)")).await?;
    tab.settle().await
}
async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1400).await?;
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    visible_click(tab, SHOW).await?;
    ready(
        tab,
        "d.visible && !d.selected && !d.rtl && d.text_scale === 1",
    )
    .await
}
async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<CanvasPng> {
    CanvasPng::capture_file(env, tab, &format!("material-shape-clip-{name}.png"), 2.).await
}
fn corners(node: &Value) -> Result<[f64; 4]> {
    let c = &node["style"]["corners"];
    Ok([
        c["top_left"].as_f64().context("top left")?,
        c["top_right"].as_f64().context("top right")?,
        c["bottom_right"].as_f64().context("bottom right")?,
        c["bottom_left"].as_f64().context("bottom left")?,
    ])
}
fn difference(a: &CanvasPng, b: &CanvasPng, [x, y, w, h]: [f64; 4]) -> Result<usize> {
    let mut count = 0;
    // Bottom corners contain raster image but no text or label.
    for dy in 3..28 {
        for dx in 2..28 {
            for xx in [x + f64::from(dx), x + w - f64::from(dx)] {
                let yy = y + h - f64::from(dy);
                if a.sample(xx, yy)? != b.sample(xx, yy)? {
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}
async fn wide(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M523",
        "Logical corners mirror and nested image and text use real rounded paint clips",
    );
    open(tab, url).await?;
    let snapshot = dom(tab).await?;
    let mut mappings = Vec::new();
    for (suffix, expected) in [
        ("start-ltr", [16., 0., 0., 16.]),
        ("end-ltr", [0., 16., 16., 0.]),
        ("start-rtl", [0., 16., 16., 0.]),
        ("end-rtl", [16., 0., 0., 16.]),
    ] {
        let id = format!("shape-foundation-{suffix}");
        check_eq!(
            corners(node(&snapshot, &id)?)?,
            expected,
            "logical corners {id}"
        );
        mappings.push(json!({"id":id,"corners":expected,"bounds":bounds(tab,&id).await?}));
    }
    let inner = bounds(tab, "shape-foundation-rounded-inner").await?;
    let outer = bounds(tab, "shape-foundation-rounded-outer").await?;
    let rect = bounds(tab, "shape-foundation-rect-clip").await?;
    check!(
        inner[0] >= outer[0]
            && inner[1] >= outer[1]
            && inner[0] + inner[2] <= outer[0] + outer[2]
            && inner[1] + inner[3] <= outer[1] + outer[3],
        "rounded inner is nested within outer"
    );
    check_eq!(
        node(&snapshot, "shape-foundation-rect-clip")?["style"]["clip"],
        true,
        "legacy comparator uses rectangular clip"
    );
    check!(
        node(&snapshot, "shape-foundation-text")?["text"]
            .as_str()
            .unwrap_or("")
            .contains("文字"),
        "nested text exists"
    );
    let image = capture(env, tab, "wide-clips").await?;
    let checker = [103, 80, 164];
    let rect_ink = image.count_color(rect, checker)?;
    let rounded_ink = image.count_color(inner, checker)?;
    check!(
        rect_ink > 32 && rounded_ink > 32,
        "real checker raster paints in both clip fixtures"
    );
    let points = [
        image.sample(inner[0] + 1., inner[1] + inner[3] - 1.)?,
        image.sample(inner[0] + inner[2] - 1., inner[1] + inner[3] - 1.)?,
        image.sample(rect[0] + 1., rect[1] + rect[3] - 1.)?,
        image.sample(rect[0] + rect[2] - 1., rect[1] + rect[3] - 1.)?,
    ];
    check!(
        points[0] != points[2] || points[1] != points[3],
        "rounded and rectangular clipping paint different corner pixels: {points:?}"
    );
    Ok(
        json!({"mappings":mappings,"inner":inner,"outer":outer,"rect":rect,"corner_pixels":points,"checker_pixels":[rounded_ink,rect_ink]}),
    )
}
async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M524",
        "Compact RTL corner motion retains focus and hit geometry; reduced motion snaps",
    );
    activate(tab, "shape-foundation-theme").await?;
    activate(tab, "shape-foundation-rtl").await?;
    activate(tab, "shape-foundation-scale").await?;
    ready(tab, "d.dark && d.rtl && d.text_scale === 2 && !d.selected").await?;
    resize(tab, 320, 1000).await?;
    leave_rows(tab).await?;
    for _ in 0..6 {
        if state(tab).await?["focused"] == SUBJECT {
            break;
        }
        tab.press("Tab").await?;
        tab.settle().await?;
    }
    focused(tab, SUBJECT).await?;
    freeze(tab).await?;
    let initial = dom(tab).await?;
    check_eq!(
        node(&initial, SUBJECT)?["role"],
        "Button",
        "one semantic action owns the corner"
    );
    check_eq!(
        node(&initial, SUBJECT)?["checked"],
        false,
        "initial controlled value"
    );
    let rect = bounds(tab, SUBJECT).await?;
    check!(
        rect[2] >= 48. && rect[3] >= 48.,
        "motion owner keeps minimum target geometry"
    );
    let start = capture(env, tab, "compact-start").await?;
    let p = point(tab, SUBJECT).await?;
    tab.click(p.x, p.y).await?;
    ready(tab, "d.selected").await?;
    check_eq!(
        state(tab).await?["focused"],
        json!(SUBJECT),
        "the pointer preserves runtime focus on the same control"
    );
    check_eq!(
        bounds(tab, SUBJECT).await?,
        rect,
        "pointer release keeps hit bounds"
    );
    tick(tab, 120).await?;
    let middle = capture(env, tab, "compact-intermediate").await?;
    let forward = difference(&start, &middle, rect)?;
    check!(
        forward > 10,
        "intermediate corner image differs from start: {forward}"
    );
    focus_projected(tab, SUBJECT).await?;
    tab.press("Enter").await?;
    ready(tab, "!d.selected").await?;
    focused(tab, SUBJECT).await?;
    tick(tab, 220).await?;
    let reversing = capture(env, tab, "compact-reversal").await?;
    let reversal = difference(&middle, &reversing, rect)?;
    check!(
        reversal > 10,
        "reversal changes the actual clipped image: {reversal}"
    );
    tick(tab, 900).await?;
    let settled = capture(env, tab, "compact-returned").await?;
    let returned = difference(&start, &settled, rect)?;
    check!(
        returned <= 10,
        "reversal settles at the starting outline: {returned}"
    );
    reduced_motion(tab, true).await?;
    tab.press("Enter").await?;
    ready(tab, "d.selected").await?;
    focused(tab, SUBJECT).await?;
    let snap = capture(env, tab, "compact-reduced-snap").await?;
    tick(tab, 1000).await?;
    let later = capture(env, tab, "compact-reduced-settled").await?;
    let snapped = difference(&snap, &later, rect)?;
    let changed = difference(&start, &snap, rect)?;
    check!(
        changed > 10 && snapped == 0,
        "reduced motion paints the changed endpoint immediately: {changed}, {snapped}"
    );
    let last = dom(tab).await?;
    check_eq!(
        node(&last, SUBJECT)?["checked"],
        true,
        "selected semantic value follows release"
    );
    check_eq!(
        bounds(tab, SUBJECT).await?,
        rect,
        "animation and clipping preserve hit bounds"
    );
    activate(tab, BACK).await?;
    ready(tab, "!d.visible").await?;
    focused(tab, SHOW).await?;
    Ok(
        json!({"bounds":rect,"forward_changed":forward,"reversal_changed":reversal,"returned_difference":returned,"snap_changed":changed,"snap_later_difference":snapped,"state":state(tab).await?["shape_foundation"]}),
    )
}
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1444, 2.).await?;
    reduced_motion(&tab, false).await?;
    tab.goto(url).await?;
    let result:Result<()>=async{
        let wide=wide(env,&tab,url).await?;
        let compact=compact(env,&tab).await?;
        let errors=tab.errors(); check!(errors.is_empty(),"Shape page errors: {errors:?}");
        env.write_json("browser-material-shape-clip-qualification.json",&json!({"browser":chrome.version,"steps":STEPS,"wide":wide,"compact":compact,"errors":errors}))
    }.await;
    if let Err(error) = &result {
        let _=env.write_json("material-shape-clip-failure.json",&json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),"dom":dom(&tab).await.ok()}));
        let _ = tab
            .screenshot(&env.artifact("material-shape-clip-failure.png"))
            .await;
    }
    result
}
