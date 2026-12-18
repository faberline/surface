//! Real Gallery typography-family roles and compact text editing.
use super::{
    click, focus,
    material_badge::visible_click,
    material_time_input::{activate, bounds, contains, focused, resize, Raster},
    point, state, until,
};
use crate::{
    browser::{js, Chrome, Tab},
    check,
    check::step,
    check_eq, Env,
};
use anyhow::{Context, Result};
use serde_json::{json, Value};

pub(super) const STEPS: [&str; 2] = ["M521", "M522"];
const SHOW: &str = "typography-family-demo-show";
const BACK: &str = "typography-family-demo-back";
const FAMILIES: &str = "typography-family-demo-families";
const EDITOR: &str = "typography-family-demo-editor";
const SCROLL: &str = "typography-family-demo-scroll";
const ARABIC: &str = "typography-family-demo-arabic";
const TEXT: &str = "Aa 繁體中文 简体中文";

// Values follow androidx TypeScaleTokens.kt (see crates/surface-material/src/typography.rs).
// (role, size, line height, base tracking/weight, emphasized tracking/weight, Brand)
type RoleTokens = (&'static str, f64, f64, f64, u64, f64, u64, bool);
const ROLES: [RoleTokens; 15] = [
    ("display-large", 57., 64., -0.25, 400, -0.25, 500, true),
    ("display-medium", 45., 52., 0., 400, 0., 500, true),
    ("display-small", 36., 44., 0., 400, 0., 500, true),
    ("headline-large", 32., 40., 0., 400, 0., 500, true),
    ("headline-medium", 28., 36., 0., 400, 0., 500, true),
    ("headline-small", 24., 32., 0., 400, 0., 500, true),
    ("title-large", 22., 28., 0., 400, 0., 500, true),
    ("title-medium", 16., 24., 0.15, 500, 0.15, 700, false),
    ("title-small", 14., 20., 0.1, 500, 0.1, 700, false),
    ("body-large", 16., 24., 0.5, 400, 0.5, 500, false),
    ("body-medium", 14., 20., 0.25, 400, 0.25, 500, false),
    ("body-small", 12., 16., 0.4, 400, 0.4, 500, false),
    ("label-large", 14., 20., 0.1, 500, 0.1, 700, false),
    ("label-medium", 12., 16., 0.5, 500, 0.5, 700, false),
    ("label-small", 11., 16., 0.5, 500, 0.5, 700, false),
];
fn node<'a>(dom: &'a Value, id: &str) -> Result<&'a Value> {
    dom["dom"]["nodes"]
        .as_array()
        .context("Gallery nodes")?
        .iter()
        .find(|n| n["stable_id"] == id)
        .with_context(|| format!("Gallery node {id}"))
}
async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}
async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.typography_family)")).await?;
    tab.settle().await
}
fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 0.0001
}
fn check_roles(snapshot: &Value, opted: bool) -> Result<Value> {
    let mut report = Vec::new();
    for (role, size, line, tracking, weight, em_tracking, em_weight, brand) in ROLES {
        for (suffix, spacing, w) in [
            ("base", tracking, weight),
            ("emphasized", em_tracking, em_weight),
        ] {
            let id = format!("typography-family-{role}-{suffix}");
            let n = node(snapshot, &id)?;
            let style = &n["style"];
            check_eq!(n["text"].as_str(), Some(TEXT), "actual role sample {id}");
            check!(
                near(style["font_size"].as_f64().context("size")?, size),
                "{id} font size"
            );
            check!(
                near(style["line_height"].as_f64().context("line height")?, line),
                "{id} line height"
            );
            check!(
                near(style["letter_spacing"].as_f64().unwrap_or(0.), spacing),
                "{id} letter spacing"
            );
            check_eq!(
                style["font_weight"].as_u64().unwrap_or(400),
                w,
                "role weight {id}"
            );
            let family = if opted {
                json!({"Named":if brand {"Tuffy"} else {"Noto Sans CJK TC"}})
            } else {
                Value::Null
            };
            check_eq!(&style["font_family"], &family, "role family {id}");
            report.push(json!({"id":id,"size":size,"line":line,"spacing":spacing,"weight":w,"family":family}));
        }
    }
    Ok(json!(report))
}
async fn capture(env: &Env, tab: &Tab, suffix: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-typography-family-{suffix}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}
fn ink(image: &Raster, rect: [f64; 4], node: &Value) -> Result<usize> {
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(node["style"]["foreground"].clone())?;
    check_eq!(a, 255, "text ink is opaque");
    Ok(image
        .colors(rect)?
        .iter()
        .filter(|(c, _)| c.iter().zip([r, g, b]).all(|(x, y)| x.abs_diff(y) <= 8))
        .map(|(_, n)| *n)
        .sum())
}
async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1200).await?;
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    visible_click(tab, SHOW).await?;
    ready(
        tab,
        "d.visible && !d.families && !d.rtl && d.text_scale === 1",
    )
    .await
}
async fn normal(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        "M521",
        "All Material role metrics keep their values with independent Brand and Plain requests",
    );
    open(tab, url).await?;
    let original = dom(tab).await?;
    let default_roles = check_roles(&original, false)?;
    let id = "typography-family-display-large-base";
    let rect = bounds(tab, id).await?;
    check!(
        contains([0., 0., 960., 1200.], rect),
        "representative default sample is visible: {rect:?}"
    );
    let initial = capture(env, tab, "light-default").await?;
    let default_ink = ink(&initial, rect, node(&original, id)?)?;
    check!(default_ink > 20, "default sample paints visible ink");
    activate(tab, FAMILIES).await?;
    ready(
        tab,
        "d.families && d.brand === 'Tuffy' && d.plain === 'Noto Sans CJK TC'",
    )
    .await?;
    focused(tab, FAMILIES).await?;
    let selected = dom(tab).await?;
    let selected_roles = check_roles(&selected, true)?;
    let rect2 = bounds(tab, id).await?;
    check!(
        contains([0., 0., 960., 1200.], rect2),
        "representative selected sample is visible"
    );
    let image = capture(env, tab, "light-opt-in").await?;
    let selected_ink = ink(&image, rect2, node(&selected, id)?)?;
    check!(
        selected_ink > 20,
        "selected family sample paints visible ink"
    );
    Ok(
        json!({"default_roles":default_roles,"selected_roles":selected_roles,"sample_bounds":[rect,rect2],"ink":[default_ink,selected_ink]}),
    )
}
async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M522",
        "Compact dark RTL type preserves editing, focus and bounded scrolling",
    );
    activate(tab, "typography-family-demo-theme").await?;
    activate(tab, "typography-family-demo-rtl").await?;
    activate(tab, "typography-family-demo-scale").await?;
    ready(tab, "d.dark && d.rtl && d.text_scale === 2 && d.families").await?;
    resize(tab, 320, 1000).await?;
    let initial = dom(tab).await?;
    let arabic = node(&initial, ARABIC)?;
    check_eq!(
        arabic["text"].as_str(),
        Some("القراءة واضحة · Surface 123"),
        "Arabic joining sample remains present"
    );
    let arabic_bounds = bounds(tab, ARABIC).await?;
    check!(
        contains([0., 0., 320., 1000.], arabic_bounds),
        "Arabic sample is inside the compact viewport: {arabic_bounds:?}"
    );
    let image = capture(env, tab, "compact-dark-rtl-200").await?;
    let arabic_ink = ink(&image, arabic_bounds, arabic)?;
    check!(arabic_ink > 5, "Arabic and Latin sample paints visible ink");
    click(tab, EDITOR).await?;
    focus(tab, EDITOR, "surface-text-input").await?;
    tab.shortcut("a").await?;
    let value = "繁體中文 cafe\u{301}";
    tab.insert_text(value).await?;
    ready(tab, &format!("d.editor === {}", js(value))).await?;
    focus(tab, EDITOR, "surface-text-input").await?;
    let edited = dom(tab).await?;
    check_eq!(
        edited["text_inputs"][EDITOR]["value"].as_str(),
        Some(value),
        "browser editor preserves CJK and combining text"
    );
    capture(env, tab, "compact-editor").await?;
    let scroll_before = node(&edited, SCROLL)?["style"]["scroll_y"]
        .as_f64()
        .unwrap_or(0.);
    let p = point(tab, SCROLL).await?;
    tab.mouse_move(p.x, p.y).await?;
    tab.wheel(0., 400.).await?;
    tab.settle().await?;
    let scrolled = dom(tab).await?;
    let scroll_after = node(&scrolled, SCROLL)?["style"]["scroll_y"]
        .as_f64()
        .unwrap_or(0.);
    check!(
        scroll_after > scroll_before,
        "wheel moves the bounded role viewport: {scroll_before} -> {scroll_after}"
    );
    check_eq!(
        node(&scrolled, SCROLL)?["style"]["clip"],
        true,
        "role viewport clips its content"
    );
    let retained = state(tab).await?;
    check_eq!(
        retained["typography_family"]["editor"].as_str(),
        Some(value),
        "scroll retains draft"
    );
    capture(env, tab, "compact-scrolled").await?;
    activate(tab, BACK).await?;
    ready(tab, "!d.visible").await?;
    focused(tab, SHOW).await?;
    Ok(
        json!({"viewport":[320,1000],"arabic_bounds":arabic_bounds,"arabic_ink":arabic_ink,"editor":value,"scroll":[scroll_before,scroll_after]}),
    )
}
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1244, 2.).await?;
    let normal = normal(env, &tab, url).await?;
    let compact = compact(env, &tab).await?;
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "Typography family page errors: {errors:?}"
    );
    env.write_json("browser-material-typography-family-qualification.json",&json!({"browser":chrome.version,"steps":STEPS,"normal":normal,"compact":compact,"errors":errors}))
}
