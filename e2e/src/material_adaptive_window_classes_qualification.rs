//! Adaptive window class boundaries and short RTL fallback on the real browser.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    material_time_input::{activate, ax, ax_tree, bounds, focus_projected, focused, resize},
    state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M515", "M516"];

const SHOW: &str = "adaptive-window-classes-demo-show";
const BACK: &str = "adaptive-window-classes-demo-back";
const PAGE: &str = "surface-page";
const CONTENT: &str = "adaptive-window-classes-demo-content";
const TITLE: &str = "adaptive-window-classes-demo-title";
const WIDTH_LINE: &str = "adaptive-window-classes-demo-width";
const HEIGHT_LINE: &str = "adaptive-window-classes-demo-height";
const FALLBACK: &str = "adaptive-window-classes-demo-fallback";
const THEME: &str = "adaptive-window-classes-demo-theme";
const RTL: &str = "adaptive-window-classes-demo-rtl";
const LARGE: &str = "adaptive-window-classes-demo-large-text";
const STEM: &str = "material-adaptive-window-classes";

type Rect = [f64; 4];

async fn snapshot(env: &Env, tab: &Tab, name: &str) -> Result<Value> {
    tab.settle().await?;
    let path = env.artifact(&format!("{STEM}-{name}.png"));
    tab.screenshot(&path).await?;
    let filename = path
        .file_name()
        .and_then(|value| value.to_str())
        .context("snapshot name")?;
    Ok(json!({"image":filename,
        "viewport":tab.viewport_size().await?}))
}

fn visible_rect(rect: Rect, width: u32, height: u32) -> bool {
    rect[0] >= -0.5
        && rect[1] >= -0.5
        && rect[0] + rect[2] <= f64::from(width) + 0.5
        && rect[1] + rect[3] <= f64::from(height) + 0.5
}

async fn assert_page(
    tab: &Tab,
    width: u32,
    height: u32,
    width_class: &str,
    height_class: &str,
) -> Result<Rect> {
    let inspected = state(tab).await?;
    let page = &inspected["adaptive_window_classes"];
    check!(
        page["visible"] == true,
        "Adaptive window classes page stays open after resize"
    );
    check_eq!(
        page["document"],
        PAGE,
        "the page keeps its stable document ID"
    );
    check_eq!(
        page["back_id"],
        BACK,
        "the page retains its stable Back target"
    );
    check_eq!(
        page["viewport_dp"]["width"].as_f64(),
        Some(f64::from(width)),
        "inspect reports logical viewport width"
    );
    check_eq!(
        page["viewport_dp"]["height"].as_f64(),
        Some(f64::from(height)),
        "inspect reports logical viewport height"
    );
    check_eq!(
        page["width_class"],
        width_class,
        "inspect reports the actual width class"
    );
    check_eq!(
        page["height_class"],
        height_class,
        "inspect reports the actual height class"
    );
    let back = bounds(tab, BACK).await?;
    check!(
        visible_rect(back, width, height),
        "stable Back stays within the resized viewport: {back:?}"
    );
    focused(tab, BACK).await?;
    Ok(back)
}

async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 900).await?;
    activate(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    super::material_badge::reveal(tab, SHOW).await?;
    activate(tab, SHOW).await?;
    until(tab, "s.adaptive_window_classes.visible").await?;
    focused(tab, BACK).await
}

async fn width_and_height_boundaries(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[0],
        "Logical viewport width and height changes update Surface window classes without losing Back focus",
    );
    let mut widths = Vec::new();
    for (width, class) in [
        (599, "Compact"),
        (600, "Medium"),
        (839, "Medium"),
        (840, "Expanded"),
        (1199, "Expanded"),
        (1200, "Large"),
        (1599, "Large"),
        (1600, "Extra large"),
    ] {
        resize(tab, width, 760).await?;
        let back = assert_page(tab, width, 760, class, "Medium").await?;
        widths.push(json!({"width":width,"width_class":class,"height_class":"Medium","back":back}));
    }

    let mut heights = Vec::new();
    for (height, class) in [
        (479, "Compact"),
        (480, "Medium"),
        (899, "Medium"),
        (900, "Expanded"),
    ] {
        resize(tab, 960, height).await?;
        let back = assert_page(tab, 960, height, "Expanded", class).await?;
        heights.push(
            json!({"height":height,"width_class":"Expanded","height_class":class,"back":back}),
        );
    }
    let final_state = state(tab).await?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        find_node(&dom, PAGE)?["name"],
        "視窗大小類別",
        "exported page keeps its accessible name"
    );
    let capture = snapshot(env, tab, "boundary-960x900").await?;
    Ok(
        json!({"width_boundaries":widths,"height_boundaries":heights,
        "final_visible":final_state["adaptive_window_classes"]["visible"],"capture":capture}),
    )
}

fn scroll_offset_expression(id: &str) -> String {
    format!(
        "JSON.parse(window.gallery.export_dom()).dom.nodes.find(node => node.stable_id === {}).style.scroll_y",
        js(id)
    )
}

async fn compact_short_rtl(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[1],
        "320 dp short RTL page keeps a focused Back action while its named explanation scrolls",
    );
    activate(tab, THEME).await?;
    until(tab, "s.dark === true").await?;
    activate(tab, RTL).await?;
    until(tab, "s.adaptive_window_classes.rtl === true").await?;
    activate(tab, LARGE).await?;
    until(tab, "s.adaptive_window_classes.text_scale === 2").await?;
    resize(tab, 320, 420).await?;

    let inspected = state(tab).await?;
    let page = &inspected["adaptive_window_classes"];
    check!(
        inspected["dark"] == true && page["rtl"] == true && page["text_scale"].as_f64() == Some(2.),
        "compact page uses dark mode, RTL and 200 percent text"
    );
    let back = bounds(tab, BACK).await?;
    check!(
        visible_rect(back, 320, 420) && back[2] >= 48. && back[3] >= 48.,
        "Back remains a visible 48 dp target at 320 by 420: {back:?}"
    );
    check!(
        back[0] > 160.,
        "RTL controls place Back at the physical right edge: {back:?}"
    );
    let content = bounds(tab, CONTENT).await?;
    check!(
        content[2] >= 260. && content[3] >= 48. && visible_rect(content, 320, 420),
        "the named explanation has a useful clipped scroll area: {content:?}"
    );

    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        find_node(&dom, PAGE)?["name"],
        "視窗大小類別",
        "named document is in the exported DOM"
    );
    check_eq!(
        find_node(&dom, CONTENT)?["name"],
        "視窗類別說明",
        "scroll area keeps its accessible name"
    );
    for (id, excerpt) in [
        (TITLE, "視窗大小類別"),
        (WIDTH_LINE, "寬度類別：Compact"),
        (HEIGHT_LINE, "高度類別：Compact"),
        (FALLBACK, "短視窗備用配置"),
    ] {
        let line = find_node(&dom, id)?;
        check!(
            line["text"].as_str().unwrap_or_default().contains(excerpt),
            "exported label {id} contains its localized text"
        );
    }
    tab.cdp("Accessibility.enable", json!({})).await?;
    let tree = ax_tree(tab).await?;
    let document = ax(&tree, "group", "視窗大小類別")?;
    let explanation = ax(&tree, "group", "視窗類別說明")?;
    let back_ax = ax(&tree, "button", "返回")?;
    focus_projected(tab, BACK).await?;
    focused(tab, BACK).await?;

    let before = tab
        .eval(&scroll_offset_expression(CONTENT))
        .await?
        .as_f64()
        .context("read the adaptive explanation scroll offset")?;
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(
        canvas[0] + content[0] + content[2] / 2.,
        canvas[1] + content[1] + content[3] / 2.,
    )
    .await?;
    tab.eval(
        "(() => { window.adaptiveWindowQualificationEvents=[];
          if(window.adaptiveWindowQualificationListener)return;
          window.adaptiveWindowQualificationListener=true;
          document.addEventListener('wheel',e=>window.adaptiveWindowQualificationEvents.push(
            {type:'wheel',trusted:e.isTrusted,target:e.target?.id,deltaY:e.deltaY}),{capture:true,passive:true});
          document.addEventListener('keydown',e=>window.adaptiveWindowQualificationEvents.push(
            {type:'key',trusted:e.isTrusted,key:e.key}),true); })()",
    )
    .await?;
    tab.wheel(0., 160.).await?;
    let offset = scroll_offset_expression(CONTENT);
    tab.wait_for(&format!("{offset} > {}", before + 8.)).await?;
    let after = tab
        .eval(&offset)
        .await?
        .as_f64()
        .context("read the scrolled adaptive explanation offset")?;
    focused(tab, BACK).await?;
    let back_after_scroll = bounds(tab, BACK).await?;
    check_eq!(
        back_after_scroll,
        back,
        "wheel scroll leaves the fixed Back target in place"
    );
    check!(
        visible_rect(back_after_scroll, 320, 420),
        "Back stays visible after wheel scrolling"
    );
    let scroll_capture = snapshot(env, tab, "compact-dark-rtl-200-scrolled").await?;
    let events = tab.eval("window.adaptiveWindowQualificationEvents").await?;
    check!(
        events
            .as_array()
            .is_some_and(|items| items.iter().any(|event| event["type"] == "wheel"
                && event["trusted"] == true
                && event["target"] == "surface")),
        "Chrome delivered trusted wheel input to the Surface canvas"
    );

    tab.press("Enter").await?;
    until(
        tab,
        "!s.adaptive_window_classes.visible && s.focused === 'adaptive-window-classes-demo-show'",
    )
    .await?;
    focused(tab, SHOW).await?;
    let trusted_enter = tab.eval("window.adaptiveWindowQualificationEvents").await?;
    check!(
        trusted_enter.as_array().is_some_and(|items| items
            .iter()
            .any(|event| event["type"] == "key"
                && event["trusted"] == true
                && event["key"] == "Enter")),
        "Chrome delivered trusted Enter to the focused Back action"
    );

    Ok(
        json!({"viewport":[320,420],"classes":{"width":"Compact","height":"Compact"},
        "settings":{"dark":true,"rtl":true,"text_scale":2},"back":back,
        "scroll_bounds":content,"scroll_offsets":[before,after],"trusted_events":trusted_enter,
        "named_document":document["role"],"named_scroll_area":explanation["role"],
        "named_back":back_ax["role"],"captures":[scroll_capture],
        "focus_restored":SHOW}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 944, 2.).await?;
    let result = async {
        open(&tab, url).await?;
        tab.cdp("Accessibility.enable", json!({})).await?;
        let boundaries = width_and_height_boundaries(env, &tab).await?;
        let compact = compact_short_rtl(env, &tab).await?;
        check!(
            tab.errors().is_empty(),
            "adaptive window class browser errors: {:?}",
            tab.errors()
        );
        env.write_json(
            &format!("{STEM}.json"),
            &json!({
                "browser":chrome.version,"boundaries":boundaries,"compact":compact
            }),
        )
    }
    .await;
    if let Err(error) = &result {
        let _ = env.write_json(&format!("{STEM}-failure.json"), &json!({
            "error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":tab.eval_json("window.gallery.export_dom()").await.ok(),
            "active":tab.eval("document.activeElement?.outerHTML").await.ok(),"errors":tab.errors()
        }));
        let _ = tab
            .screenshot(&env.artifact(&format!("{STEM}-failure.png")))
            .await;
    }
    result
}
