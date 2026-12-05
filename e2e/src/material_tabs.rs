//! WebGPU and Chrome accessibility proof for the Material tabs Gallery.

use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;

use super::material_list_corners::reduced_motion;
use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, near,
    projected, resize, Raster,
};
use super::{point, state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "tabs-demo-show";
const SHOW_ICON_ONLY: &str = "tabs-demo-icons-show";
const SHOW_FITTING: &str = "tabs-demo-fitting-show";
const BACK: &str = "tabs-demo-back";
const THEME: &str = "tabs-demo-theme";
const RTL: &str = "tabs-demo-rtl";
const LARGE: &str = "tabs-demo-large";
const SCROLLABLE: &str = "tabs-demo-scrollable";
const AUTOMATIC: &str = "tabs-demo-automatic";
const PRIMARY: &str = "tabs-demo-primary";
const SECONDARY: &str = "tabs-demo-secondary";
const OVERVIEW: &str = "tabs-demo-overview";
const LOCK: &str = "tabs-demo-lock";
const ACTIVITY: &str = "tabs-demo-activity";
const HISTORY: &str = "tabs-demo-history";
const UNREAD: &str = "tabs-demo-unread";
const FIXED: [(&str, &str); 6] = [
    (OVERVIEW, "總覽"),
    (LOCK, "鎖定"),
    (ACTIVITY, "最新活動"),
    ("tabs-demo-all", "全部"),
    ("tabs-demo-private", "私密"),
    (UNREAD, "尚未閱讀"),
];

type Rect = [f64; 4];
type Rgb = [u8; 3];

fn right(rect: Rect) -> f64 {
    rect[0] + rect[2]
}

fn bottom(rect: Rect) -> f64 {
    rect[1] + rect[3]
}

fn middle(rect: Rect) -> f64 {
    rect[0] + rect[2] / 2.
}

fn part(id: &str, role: &str) -> String {
    format!("{id}-{role}")
}

async fn demo(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["tabs_demo"].clone())
}

async fn select_state(tab: &Tab, primary: &str, count: u32) -> Result<Value> {
    until(
        tab,
        &format!(
            "s.tabs_demo.selected[0] === {} && s.tabs_demo.requests[0] === {count}",
            json!(primary)
        ),
    )
    .await?;
    // The projected focus targets are refreshed on the presentation frame.
    tab.settle().await?;
    let model = demo(tab).await?;
    check_eq!(
        model["selected"],
        json!([primary, UNREAD]),
        "only the requested tab can change"
    );
    check_eq!(
        model["requests"],
        json!([count, 0]),
        "one request per accepted change"
    );
    Ok(model)
}

async fn panel_links(tab: &Tab, selected: [&str; 2]) -> Result<Vec<Value>> {
    let tree = ax_tree(tab).await?;
    ax(&tree, "tablist", "工作區頁籤")?;
    ax(&tree, "tablist", "訊息頁籤")?;
    let mut ids = BTreeSet::new();
    let mut links = Vec::new();
    for (index, (id, name)) in FIXED.into_iter().enumerate() {
        let active = selected.contains(&id);
        let tab_ax = ax(&tree, "tab", name)?;
        check_eq!(
            ax_property(tab_ax, "selected"),
            Some(&json!(active)),
            "Chrome AX selection"
        );
        check_eq!(
            ax_property(tab_ax, "disabled") == Some(&json!(true)),
            matches!(index, 1 | 4),
            "Chrome AX disabled state"
        );
        let source = projected(id);
        let link = tab.eval(&format!(
            "(() => {{
                const source = {source};
                const target = document.getElementById(source?.getAttribute('aria-controls'));
                return {{
                    source: source?.id, target: target?.id,
                    role: target?.getAttribute('role'),
                    label: target?.getAttribute('aria-labelledby'),
                    hidden: target?.hidden,
                    empty: target ? !target.childNodes.length : false,
                    live: target?.getAttribute('data-surface-id'),
                    matches: target ? Array.from(document.querySelectorAll('[id]')).filter(e => e.id === target.id).length : 0
                }};
            }})()"
        )).await?;
        let target = link["target"]
            .as_str()
            .with_context(|| format!("real panel ID for {id}: {link}"))?;
        check!(
            ids.insert(target.to_owned()),
            "a distinct target for each tab"
        );
        check_eq!(link["matches"], json!(1), "ID occurs once in the document");
        check_eq!(link["role"], "tabpanel", "projected panel role");
        check_eq!(
            link["label"],
            link["source"],
            "panel points back to its tab"
        );
        check_eq!(
            link["hidden"],
            json!(!active),
            "only the active panel is visible"
        );
        check_eq!(
            ax(&tree, "tabpanel", name).is_ok(),
            active,
            "Chrome AX sees only the active named panel"
        );
        if active {
            check_eq!(
                link["live"],
                part(id, "panel"),
                "the active target is the real content"
            );
        } else {
            check_eq!(link["empty"], true, "inactive reference is empty");
        }
        links.push(link);
    }
    Ok(links)
}

fn ink(model: &Value, name: &str) -> Result<Rgb> {
    let [r, g, b, alpha]: [u8; 4] = serde_json::from_value(model["palette"][name].clone())?;
    check_eq!(alpha, 255, "opaque Material palette role");
    Ok([r, g, b])
}

async fn picture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-tabs-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn indicator(tab: &Tab, list: usize) -> Result<Rect> {
    let mut rect: Rect = serde_json::from_value(demo(tab).await?["indicators"][list].clone())?;
    let strip = bounds(tab, &part([PRIMARY, SECONDARY][list], "strip")).await?;
    rect[0] += strip[0];
    rect[1] += strip[1];
    Ok(rect)
}

async fn fixed_paint(env: &Env, tab: &Tab, dark: bool, capture: &str) -> Result<Value> {
    let model = demo(tab).await?;
    let top = bounds(tab, PRIMARY).await?;
    let low = bounds(tab, SECONDARY).await?;
    let cells = [
        bounds(tab, OVERVIEW).await?,
        bounds(tab, LOCK).await?,
        bounds(tab, ACTIVITY).await?,
    ];
    let unread = bounds(tab, UNREAD).await?;
    let marks = [indicator(tab, 0).await?, indicator(tab, 1).await?];
    let divider = bounds(tab, &part(PRIMARY, "divider")).await?;
    let secondary_divider = bounds(tab, &part(SECONDARY, "divider")).await?;
    let all = bounds(tab, "tabs-demo-all").await?;
    let icon_a = bounds(tab, &part(ACTIVITY, "icon")).await?;
    let label_a = bounds(tab, &part(ACTIVITY, "label")).await?;
    let overview = bounds(tab, &part(OVERVIEW, "label")).await?;
    check!(
        cells
            .iter()
            .all(|cell| near(cell[1], top[1]) && near(cell[2], top[2] / 3.)),
        "fixed cells form one equal row"
    );
    check!(
        near(top[3], 64.) && near(low[3], 48.),
        "primary stacked and secondary inline row heights"
    );
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    for (id, _) in &FIXED[..3] {
        let icon = bounds(tab, &part(id, "icon")).await?;
        check!(
            near(icon[2], 24.) && near(icon[3], 24.),
            "24 dp vector icon"
        );
    }
    for (id, _) in &FIXED[3..] {
        check!(
            crate::ime::find_node(&export, &part(id, "icon")).is_err(),
            "the secondary row uses text for every tab"
        );
    }
    check!(
        bottom(icon_a) <= label_a[1] + 0.75,
        "primary icon is above text"
    );
    check!(
        near(marks[0][2], (overview[2] - 4.).max(24.))
            && near(middle(marks[0]), middle(overview))
            && near(marks[0][3], 3.),
        "primary mark has a 2 dp inset on each side, 24 dp minimum width and 3 dp height"
    );
    check!(
        near(marks[1][2], unread[2]) && near(marks[1][3], 2.),
        "secondary mark uses full cell width and 2 dp height"
    );
    check!(
        near(bottom(marks[0]), divider[1]) && near(bottom(marks[1]), secondary_divider[1]),
        "each indicator ends immediately above its divider"
    );
    let raster = picture(env, tab, capture).await?;
    let primary = ink(&model, "primary")?;
    for rect in marks {
        check_eq!(
            raster.sample(middle(rect), rect[1] + 1.)?,
            primary,
            "primary-colored indicator PNG"
        );
    }
    let divider_color = ink(&model, "outline_variant")?;
    let surface_variant = ink(&model, "surface_variant")?;
    if !dark {
        check!(
            divider_color != surface_variant,
            "light palette distinguishes the divider role"
        );
    }
    let mut divider_samples = Vec::new();
    for (strip, bounds, cell, mark) in [
        (top, divider, cells[1], marks[0]),
        (low, secondary_divider, all, marks[1]),
    ] {
        check!(
            near(bounds[2], strip[2]) && near(bounds[3], 1.),
            "one 1 dp strip divider"
        );
        let point = [middle(cell), bounds[1] + 0.5];
        check_eq!(
            raster.sample(point[0], point[1])?,
            divider_color,
            "Outline variant divider PNG"
        );
        let selected_point = [middle(mark), bounds[1] + 0.5];
        check_eq!(
            raster.sample(selected_point[0], selected_point[1])?,
            divider_color,
            "the 1 dp divider remains visible below the selected indicator"
        );
        divider_samples
            .push(json!({"point": point, "selected_point": selected_point, "rect": bounds}));
    }
    check_eq!(
        raster.sample(middle(cells[1]), cells[1][1] + 4.)?,
        ink(&model, "surface")?,
        "surface PNG"
    );
    check!(
        raster.sample(marks[0][0] + 0.25, marks[0][1] + 0.25)? != primary,
        "curved top-left corner PNG"
    );
    if !dark {
        let ring = bounds(tab, &part(OVERVIEW, "focus-ring")).await?;
        let ring_bottom = bottom(ring);
        check!(
            near(marks[0][1] - ring_bottom, 2.),
            "selected focus ring clears the indicator by 2 dp"
        );
        check_eq!(
            raster.sample(middle(marks[0]), ring_bottom - 1.5)?,
            ink(&model, "secondary")?,
            "bottom edge of the keyboard focus ring"
        );
        let gap = raster.sample(middle(marks[0]), ring_bottom + 1.)?;
        check!(
            gap != primary && gap != ink(&model, "secondary")?,
            "focus and selection have a visible gap"
        );
        check_eq!(
            raster.sample(middle(ring), ring[1] + 1.5)?,
            ink(&model, "secondary")?,
            "keyboard focus PNG"
        );
    }
    Ok(
        json!({"capture": capture, "bars": [top, low], "cells": cells, "marks": marks, "divider": divider,
            "divider_samples":divider_samples,"outline_variant":divider_color,"surface_variant":surface_variant,
            "canvas":tab.canvas_box().await?,"dpr":tab.eval("devicePixelRatio").await?}),
    )
}

async fn fixed(env: &Env, tab: &Tab) -> Result<Value> {
    reduced_motion(tab, true).await?;
    for id in [THEME, RTL, LARGE, SCROLLABLE, AUTOMATIC, OVERVIEW] {
        tab.press("Tab").await?;
        focused(tab, id).await?;
    }
    select_state(tab, OVERVIEW, 0).await?;
    let before = panel_links(tab, [OVERVIEW, UNREAD]).await?;
    let light = fixed_paint(env, tab, false, "fixed-light").await?;
    let overview_panel = part(OVERVIEW, "panel");
    for id in [&*overview_panel, UNREAD, "tabs-demo-read-message"] {
        tab.press("Tab").await?;
        focused(tab, id).await?;
    }
    tab.press("Enter").await?;
    until(tab, "s.tabs_demo.opened === 1").await?;
    focused(tab, "tabs-demo-read-message").await?;
    for id in [UNREAD, &*overview_panel, OVERVIEW] {
        tab.press("Shift+Tab").await?;
        focused(tab, id).await?;
    }
    for key in ["ArrowRight", "ArrowDown"] {
        tab.press(key).await?;
        focused(tab, ACTIVITY).await?;
    }
    select_state(tab, OVERVIEW, 0).await?;
    tab.press("Enter").await?;
    select_state(tab, ACTIVITY, 1).await?;
    focused(tab, ACTIVITY).await?;
    let after = panel_links(tab, [ACTIVITY, UNREAD]).await?;
    for (old, new) in before.iter().zip(&after) {
        check_eq!(old["source"], new["source"], "tab ID survives selection");
        check_eq!(
            old["target"],
            new["target"],
            "panel ID survives lazy mounting"
        );
    }
    let locked = point(tab, LOCK).await?;
    tab.click(locked.x, locked.y).await?;
    select_state(tab, ACTIVITY, 1).await?;
    focus_projected(tab, ACTIVITY).await?;
    for (key, id) in [
        ("Home", OVERVIEW),
        ("End", ACTIVITY),
        ("ArrowRight", OVERVIEW),
    ] {
        tab.press(key).await?;
        focused(tab, id).await?;
    }
    tab.press("Space").await?;
    select_state(tab, OVERVIEW, 2).await?;
    tab.press("Space").await?;
    select_state(tab, OVERVIEW, 2).await?;
    activate(tab, THEME).await?;
    until(tab, "s.dark").await?;
    let dark = fixed_paint(env, tab, true, "fixed-dark").await?;
    Ok(json!({"light":light, "dark":dark, "before":before, "after":after}))
}

async fn automatic(env: &Env, tab: &Tab) -> Result<Value> {
    reduced_motion(tab, false).await?;
    activate(tab, AUTOMATIC).await?;
    until(tab, "s.tabs_demo.automatic").await?;
    tab.press("Tab").await?;
    focused(tab, OVERVIEW).await?;
    let before = indicator(tab, 0).await?;
    tab.eval(
        "window.tabMotionTrace = [];
         const track = () => {
            const rect = JSON.parse(window.gallery.inspect()).tabs_demo.indicators[0];
            window.tabMotionTrace.push(rect);
            if (window.tabMotionTrace.length < 50) requestAnimationFrame(track);
         };
         requestAnimationFrame(track);",
    )
    .await?;
    tab.wait_for("window.tabMotionTrace.length >= 2").await?;
    tab.press("ArrowRight").await?;
    focused(tab, ACTIVITY).await?;
    select_state(tab, ACTIVITY, 3).await?;
    tab.wait_for("window.tabMotionTrace.length === 50").await?;
    let samples: Vec<Rect> = serde_json::from_value(tab.eval("window.tabMotionTrace").await?)?;
    let after = indicator(tab, 0).await?;
    let target = bounds(tab, ACTIVITY).await?;
    check!(
        near(middle(after), middle(target)),
        "motion ends at the accepted tab"
    );
    let start_x = middle(samples[0]);
    let end_x = middle(samples[samples.len() - 1]);
    check!(end_x > start_x + 24., "selection moves the indicator");
    check!(
        samples
            .iter()
            .any(|rect| middle(*rect) > start_x + 8. && middle(*rect) < end_x - 8.),
        "motion presents an in-between frame"
    );
    check!(
        samples
            .iter()
            .all(|rect| near(bottom(*rect), bottom(samples[0])) && near(rect[3], 3.)),
        "motion keeps the 3 dp mark pinned"
    );

    reduced_motion(tab, true).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, OVERVIEW).await?;
    select_state(tab, OVERVIEW, 4).await?;
    let snapped = indicator(tab, 0).await?;
    check!(
        near(middle(snapped), middle(before)),
        "Reduce Motion snaps to accepted selection"
    );
    let hit = point(tab, OVERVIEW).await?;
    let (x, y) = (hit.b[0] + 12., hit.b[1] + 8.);
    tab.mouse_move(hit.x, hit.y).await?;
    tab.mouse_down().await?;
    let photo = picture(env, tab, "dark-pressed").await?;
    let pressed = photo.sample(x, y)?;
    let model = select_state(tab, OVERVIEW, 4).await?;
    let base = ink(&model, "surface")?;
    let source = ink(&model, "primary")?;
    let target = core::array::from_fn::<_, 3, _>(|i| {
        (u16::from(base[i]) * 229 + u16::from(source[i]) * 26).div_euclid(255) as u8
    });
    check!(
        pressed
            .iter()
            .zip(target)
            .all(|(actual, expected)| actual.abs_diff(expected) <= 2),
        "selected tab presses with 10 percent Primary ink"
    );
    tab.mouse_up().await?;
    select_state(tab, OVERVIEW, 4).await?;
    Ok(
        json!({"before":before, "after":after, "samples":samples, "snapped":snapped, "pressed_ink":pressed}),
    )
}

async fn touch(tab: &Tab, kind: &str, point: Option<(f64, f64)>) -> Result<()> {
    let points = point
        .map(|(x, y)| vec![json!({"x":x,"y":y,"id":1})])
        .unwrap_or_default();
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":kind,"touchPoints":points}),
    )
    .await?;
    Ok(())
}

async fn scrolling(env: &Env, tab: &Tab) -> Result<Value> {
    activate(tab, AUTOMATIC).await?;
    activate(tab, SCROLLABLE).await?;
    resize(tab, 320, 760).await?;
    activate(tab, LARGE).await?;
    until(
        tab,
        "s.tabs_demo.scrollable && !s.tabs_demo.automatic && s.tabs_demo.text_scale === 2",
    )
    .await?;
    let scroll_id = part(PRIMARY, "scroll");
    let strip_id = part(PRIMARY, "strip");
    let viewport = bounds(tab, &scroll_id).await?;
    let before = bounds(tab, &strip_id).await?;
    let first = bounds(tab, OVERVIEW).await?;
    let last = bounds(tab, HISTORY).await?;
    check!(near(first[0] - viewport[0], 52.), "LTR start edge padding");
    check!(last[0] >= right(viewport), "viewport clips the far tab");
    check!(
        first[2] >= 90. && first[3] >= 48.,
        "scrollable minimum target"
    );
    let hit = point(tab, &scroll_id).await?;
    tab.mouse_move(hit.x, hit.y).await?;
    tab.wheel(10000., 0.).await?;
    tab.settle().await?;
    let wheel_end = bounds(tab, &strip_id).await?;
    let last = bounds(tab, HISTORY).await?;
    check!(
        wheel_end[0] < before[0] - 48.,
        "real horizontal wheel pans the strip"
    );
    check!(
        near(right(viewport) - right(last), 52.),
        "LTR end edge padding"
    );
    select_state(tab, OVERVIEW, 4).await?;
    tab.wheel(-10000., 0.).await?;
    tab.settle().await?;
    check!(
        near(bounds(tab, &strip_id).await?[0], before[0]),
        "wheel clamps at logical start"
    );

    activate(tab, RTL).await?;
    until(tab, "s.tabs_demo.rtl").await?;
    tab.settle().await?;
    let first = bounds(tab, OVERVIEW).await?;
    let rtl_start = bounds(tab, &strip_id).await?;
    check!(
        near(right(viewport) - right(first), 52.),
        "RTL start edge padding"
    );
    let start = (hit.canvas[0] + viewport[0] + viewport[2] * 0.28, hit.y);
    let end = (hit.canvas[0] + viewport[0] + viewport[2] * 0.85, hit.y);
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some(end)).await?;
    touch(tab, "touchEnd", None).await?;
    tab.settle().await?;
    let dragged = bounds(tab, &strip_id).await?;
    check!(
        dragged[0] > rtl_start[0] + 30.,
        "trusted touch pans the RTL strip"
    );
    select_state(tab, OVERVIEW, 4).await?;

    focus_projected(tab, AUTOMATIC).await?;
    tab.press("Tab").await?;
    focused(tab, OVERVIEW).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, ACTIVITY).await?;
    tab.press("End").await?;
    focused(tab, HISTORY).await?;
    let revealed = bounds(tab, HISTORY).await?;
    let label = bounds(tab, &part(HISTORY, "label")).await?;
    check!(
        contains(viewport, revealed) && contains(revealed, label),
        "focus scrolls the complete 200 percent label into view"
    );
    select_state(tab, OVERVIEW, 4).await?;
    tab.press("Enter").await?;
    let model = select_state(tab, HISTORY, 5).await?;
    focused(tab, HISTORY).await?;
    let mark = indicator(tab, 0).await?;
    let frame = picture(env, tab, "rtl-320").await?;
    check_eq!(
        frame.sample(middle(mark), mark[1] + 1.)?,
        ink(&model, "primary")?,
        "RTL mark paints on the revealed tab"
    );
    Ok(
        json!({"start":before, "wheel_end":wheel_end, "rtl_start":rtl_start, "dragged":dragged, "revealed":revealed, "label":label, "mark":mark}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    let mut report = json!({"browser":chrome.version});
    let result: Result<()> = async {
        step(
            "M286",
            "fixed M3 tabs, linked AX panels, keyboard and both palettes",
        );
        tab.goto(url).await?;
        crate::smoke::ready(&tab, "gallery").await?;
        report["adapter"] = tab
            .eval(
                "(async () => {
                const a = await navigator.gpu?.requestAdapter();
                if (!a) return null;
                const {vendor, architecture, isFallbackAdapter} = a.info;
                return {vendor, architecture, isFallbackAdapter};
            })()",
            )
            .await?;
        check!(
            report["adapter"].is_object(),
            "Chrome has a real WebGPU adapter"
        );
        activate(&tab, SHOW).await?;
        until(&tab, "s.tabs_demo.visible && !s.tabs_demo.scrollable").await?;
        focused(&tab, BACK).await?;
        resize(&tab, 960, 800).await?;
        report["fixed"] = fixed(env, &tab).await?;
        step(
            "M287",
            "automatic activation, measured motion, Reduce Motion and press paint",
        );
        report["automatic"] = automatic(env, &tab).await?;
        step(
            "M288",
            "scrollable LTR and RTL strip, wheel, touch and 200 percent focus reveal",
        );
        report["scroll"] = scrolling(env, &tab).await?;
        step(
            "M289",
            "restore Gallery focus when closing the tabs demonstration",
        );
        activate(&tab, BACK).await?;
        until(&tab, "!s.tabs_demo.visible && s.section === 0").await?;
        focused(&tab, SHOW).await?;
        check!(tab.errors().is_empty(), "tab journey has no browser errors");
        Ok(())
    }
    .await;
    if let Err(error) = &result {
        report["error"] = json!(format!("{error:#}"));
        report["debug"] = state(&tab).await.unwrap_or(Value::Null);
        report["active"] = tab
            .eval("document.activeElement?.getAttribute('data-surface-id')")
            .await
            .unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact("material-tabs-failure.png"))
            .await;
    }
    report["page_errors"] = json!(tab.errors());
    env.write_json("material-tabs.json", &report)?;
    result
}

const SHOW_BADGES: &str = "tabs-demo-badges-show";
const ALL: &str = "tabs-demo-all";
const ACTIVITY_STATUS: &str = "最新活動，有更新";
const ALL_STATUS: &str = "全部，7 則新訊息";
pub(super) const BADGE_STEPS: [&str; 2] = ["M401", "M402"];

async fn open_badges(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    activate(tab, SHOW_BADGES).await?;
    until(tab, "s.tabs_demo.visible && s.tabs_demo.badged").await?;
    focused(tab, BACK).await?;
    Ok(())
}

async fn badge_link(tab: &Tab, id: &str) -> Result<Value> {
    tab.eval(&format!(
        "(() => {{
           const tab = {};
           return [tab?.id, tab?.getAttribute('aria-controls')];
        }})()",
        projected(id)
    ))
    .await
}

async fn badge_paint(
    env: &Env,
    tab: &Tab,
    name: &str,
    owner: &str,
    status: &str,
    rtl: bool,
) -> Result<Value> {
    let id = part(owner, "badge");
    let badge = bounds(tab, &id).await?;
    let cell = bounds(tab, owner).await?;
    let label = bounds(tab, &part(owner, "label")).await?;
    let canvas = tab.canvas_box().await?;
    check!(
        contains([0., 0., canvas[2], canvas[3]], badge) && contains(cell, badge),
        "the badge fits the visible tab target"
    );
    let icon = bounds(tab, &part(owner, "icon")).await?;
    if owner == ACTIVITY {
        check!(
            near(cell[3], 64.),
            "primary badge fits the standard 64 dp icon and label row"
        );
        check!(
            near(bottom(badge) - icon[1], 6.) && bottom(badge) < label[1] + 1.,
            "the stacked badge overlaps the icon by 6 dp and leaves the text clear"
        );
        check!(near(badge[2], 6.) && near(badge[3], 6.), "the dot is 6 dp");
    } else {
        let icon_gap = if rtl {
            icon[0] - right(label)
        } else {
            label[0] - right(icon)
        };
        check!(
            near(icon_gap, 8.),
            "secondary icon leaves 8 dp to its label"
        );
        let gap = if rtl {
            label[0] - right(badge)
        } else {
            badge[0] - right(label)
        };
        check!(
            (gap - 4.).abs() <= 1.,
            "the inline badge leaves 4 dp before pixel rounding"
        );
        check!(
            badge[3] >= if rtl { 24. } else { 16. },
            "the count fits its text scale"
        );
    }
    let tree = ax_tree(tab).await?;
    let entry = ax(&tree, "tab", status)?;
    let named = tree
        .iter()
        .filter(|node| node["ignored"] == false && node["name"]["value"] == status)
        .count();
    check_eq!(named, 1, "the notification has one accessible owner");
    check_eq!(
        tab.eval(&format!("{} === null", projected(&id))).await?,
        true,
        "the decorative badge supplies no own accessible target"
    );
    let frame = picture(env, tab, name).await?;
    let expected = ink(&demo(tab).await?, "error")?;
    let sample = [
        if owner == ACTIVITY {
            middle(badge)
        } else {
            badge[0] + 2.5
        },
        badge[1] + badge[3] / 2.,
    ];
    let paint = frame.sample(sample[0], sample[1])?;
    check_eq!(
        paint,
        expected,
        "the real WebGPU badge uses the Material error role"
    );
    Ok(
        json!({"owner":owner,"badge":badge,"cell":cell,"label":label,"canvas":canvas,
        "sample":sample,"paint":paint,"expected":expected,"accessible_name":entry["name"]["value"],
        "screenshot":format!("material-tabs-{name}.png")}),
    )
}

async fn cleared_badge(tab: &Tab, owner: &str, name: &str, before: &Value) -> Result<()> {
    let id = part(owner, "badge");
    tab.wait_for(&format!(
        "window.gallery.control_bounds({})?.length !== 4",
        crate::browser::js(&id)
    ))
    .await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-label') === {}",
        projected(owner),
        crate::browser::js(name)
    ))
    .await
    .context("updated Tab name reached the browser accessibility projection")?;
    tab.settle().await?;
    let tree = ax_tree(tab).await?;
    let entry = ax(&tree, "tab", name)?;
    check_eq!(
        ax_property(entry, "selected"),
        Some(&json!(true)),
        "the selected tab keeps its role"
    );
    check_eq!(
        badge_link(tab, owner).await?,
        *before,
        "clearing the badge preserves the tab and linked panel identities"
    );
    until(tab, &format!("s.focused === {}", crate::browser::js(owner))).await
}

pub(super) async fn run_badges(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    step(
        BADGE_STEPS[0],
        "optional Tab dot and count paint with one name and controlled keyboard selection",
    );
    open_badges(&tab, url).await?;
    resize(&tab, 960, 800).await?;
    let light_dot = badge_paint(
        env,
        &tab,
        "badge-dot-light",
        ACTIVITY,
        ACTIVITY_STATUS,
        false,
    )
    .await?;
    let light_count = badge_paint(env, &tab, "badge-count-light", ALL, ALL_STATUS, false).await?;
    let activity_link = badge_link(&tab, ACTIVITY).await?;
    focus_projected(&tab, OVERVIEW).await?;
    tab.press("ArrowRight").await?;
    focused(&tab, ACTIVITY).await?;
    check_eq!(
        demo(&tab).await?["badge_pending"],
        json!([true, true]),
        "moving focus does not clear notifications"
    );
    tab.press("Enter").await?;
    until(
        &tab,
        "s.tabs_demo.selected[0] === 'tabs-demo-activity' && !s.tabs_demo.badge_pending[0]",
    )
    .await?;
    cleared_badge(&tab, ACTIVITY, "最新活動", &activity_link).await?;
    focused(&tab, ACTIVITY).await?;
    check_eq!(
        demo(&tab).await?["requests"],
        json!([1, 0]),
        "one selection changes the owning panel"
    );
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "light Tab badge route has no Chrome errors"
    );

    let compact = chrome.page(960, 1844, 2.).await?;
    step(
        BADGE_STEPS[1],
        "dark 320 dp RTL with 200% text keeps a badge and accepts one pointer selection",
    );
    open_badges(&compact, url).await?;
    activate(&compact, THEME).await?;
    until(&compact, "s.dark").await?;
    activate(&compact, RTL).await?;
    activate(&compact, LARGE).await?;
    until(&compact, "s.tabs_demo.rtl && s.tabs_demo.text_scale === 2").await?;
    resize(&compact, 320, 800).await?;
    let dark_count = badge_paint(
        env,
        &compact,
        "badge-count-dark-rtl-200",
        ALL,
        ALL_STATUS,
        true,
    )
    .await?;
    let all_link = badge_link(&compact, ALL).await?;
    super::click(&compact, &part(ALL, "badge")).await?;
    until(
        &compact,
        "s.tabs_demo.selected[1] === 'tabs-demo-all' && !s.tabs_demo.badge_pending[1]",
    )
    .await?;
    cleared_badge(&compact, ALL, "全部", &all_link).await?;
    // Trusted pointer input keeps browser focus on the canvas. The shared
    // runtime still owns keyboard traversal from the selected tab.
    compact.press("Tab").await?;
    until(&compact, "s.focused === 'tabs-demo-read-message'").await?;
    compact.press("Enter").await?;
    until(&compact, "s.tabs_demo.opened === 1").await?;
    check_eq!(
        demo(&compact).await?["requests"],
        json!([0, 1]),
        "a press on the decorative badge belongs to the tab"
    );
    let errors = compact.errors();
    check!(
        errors.is_empty(),
        "compact Tab badge route has no Chrome errors"
    );
    env.write_json(
        "browser-material-tabs-badges.json",
        &json!({"browser":chrome.version,"steps":BADGE_STEPS,"light":{"dot":light_dot,
        "count":light_count,"cleared":ACTIVITY,"selection_requests":1},
        "compact":{"width":320,"text_scale":2,"rtl":true,"count":dark_count,"cleared":ALL,
        "selection_requests":1,"content_activations":1},"errors":errors}),
    )
}

pub(super) const SWIPE_STEPS: [&str; 2] = ["M405", "M406"];
const SHOW_SWIPE: &str = "tabs-demo-swipe-show";

async fn open_swipe(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    super::material_badge::reveal(tab, SHOW_SWIPE).await?;
    activate(tab, SHOW_SWIPE).await?;
    until(tab, "s.tabs_demo.visible && s.tabs_demo.swipeable").await?;
    tab.settle().await
}

async fn page_swipe_frame(
    env: &Env,
    tab: &Tab,
    label: &str,
    viewport: Rect,
    expected: [&str; 2],
) -> Result<Value> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-tab-page-swipe-{label}.png"));
    tab.screenshot(&path).await?;
    let raster = Raster::read(tab, path).await?;
    let model = demo(tab).await?;
    let canvas = tab.canvas_box().await?;
    let points =
        [0.15, 0.85].map(|fraction| [viewport[0] + viewport[2] * fraction, bottom(viewport) - 15.]);
    let [left, right] = points.map(|[x, y]| raster.sample(x, y));
    let actual = [left?, right?];
    let colors = [ink(&model, expected[0])?, ink(&model, expected[1])?];
    for (pixel, expected) in actual.into_iter().zip(colors) {
        check!(
            pixel
                .iter()
                .zip(expected)
                .all(|(actual, expected)| actual.abs_diff(expected) <= 2),
            "rendered panel color {pixel:?} differs from {expected:?} in {label} at {viewport:?}"
        );
    }
    Ok(json!({
        "bounds": viewport, "canvas": canvas, "points": points,
        "samples": actual, "roles": expected, "expected": colors,
        "screenshot": format!("material-tab-page-swipe-{label}.png"),
    }))
}

async fn vertical_page_pan(tab: &Tab) -> Result<Value> {
    resize(tab, 960, 350).await?;
    let area = part(PRIMARY, "page-viewport");
    let hit = point(tab, &area).await?;
    let rect = bounds(tab, &area).await?;
    let start_y = hit.canvas[1] + (bottom(rect) - 6.).min(hit.canvas[3] - 12.);
    check!(
        start_y - hit.canvas[1] > rect[1] + 40.,
        "the short viewport has a visible vertical pan start"
    );
    touch(tab, "touchStart", Some((hit.x, start_y))).await?;
    touch(tab, "touchMove", Some((hit.x, start_y - 64.))).await?;
    touch(tab, "touchEnd", None).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({})[1] < {}",
        crate::browser::js(&area),
        rect[1] - 30.,
    ))
    .await?;
    select_state(tab, OVERVIEW, 0).await?;
    let after = bounds(tab, &area).await?[1];
    resize(tab, 960, 800).await?;
    Ok(json!({"start_y":rect[1], "end_y":after}))
}

async fn primary_page_swipe(env: &Env, tab: &Tab) -> Result<Value> {
    let id = part(PRIMARY, "page-viewport");
    let hit = point(tab, &id).await?;
    let rect = bounds(tab, &id).await?;
    let start_x = hit.canvas[0] + rect[0] + rect[2] * 0.8;
    let end_x = hit.canvas[0] + rect[0] + rect[2] * 0.35;
    tab.mouse_move(start_x, hit.y).await?;
    tab.mouse_down().await?;
    tab.mouse_move(end_x, hit.y).await?;
    until(
        tab,
        "s.tabs_demo.swipe_previews[0] === 'tabs-demo-activity'",
    )
    .await?;
    select_state(tab, OVERVIEW, 0).await?;
    panel_links(tab, [OVERVIEW, UNREAD])
        .await
        .context("selected panel remains linked during the passive preview")?;
    let preview = page_swipe_frame(
        env,
        tab,
        "light-preview",
        rect,
        ["primary_container", "tertiary_container"],
    )
    .await?;
    tab.mouse_up().await?;
    select_state(tab, ACTIVITY, 1).await?;
    until(
        tab,
        "s.tabs_demo.swipe_offsets[0] === 0 && s.tabs_demo.swipe_previews[0] === null",
    )
    .await?;
    panel_links(tab, [ACTIVITY, UNREAD])
        .await
        .context("linked panels after Primary release")?;
    let arrived = page_swipe_frame(
        env,
        tab,
        "light-arrived",
        rect,
        ["tertiary_container", "tertiary_container"],
    )
    .await?;

    tab.mouse_move(start_x, hit.y).await?;
    tab.mouse_down().await?;
    tab.mouse_move(end_x, hit.y).await?;
    tab.mouse_up().await?;
    select_state(tab, ACTIVITY, 1).await?;
    check_eq!(
        demo(tab).await?["swipe_previews"][0],
        Value::Null,
        "no next page past the end"
    );

    let start = (end_x, hit.y);
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start_x, hit.y))).await?;
    until(
        tab,
        "s.tabs_demo.swipe_previews[0] === 'tabs-demo-overview'",
    )
    .await?;
    touch(tab, "touchCancel", None).await?;
    until(tab, "s.tabs_demo.swipe_offsets[0] === 0").await?;
    select_state(tab, ACTIVITY, 1).await?;
    Ok(json!({"preview":preview, "arrived":arrived, "cancelled":true, "end_limit":true}))
}

async fn secondary_page_swipe(env: &Env, tab: &Tab) -> Result<Value> {
    activate(tab, THEME).await?;
    until(tab, "s.dark").await?;
    activate(tab, RTL).await?;
    activate(tab, LARGE).await?;
    until(tab, "s.tabs_demo.rtl && s.tabs_demo.text_scale === 2").await?;
    reduced_motion(tab, true).await?;
    tab.settle().await?;
    resize(tab, 320, 960).await?;
    let id = part(SECONDARY, "page-viewport");
    let hit = point(tab, &id).await?;
    let rect = bounds(tab, &id).await?;
    let start_x = hit.canvas[0] + rect[0] + rect[2] * 0.73;
    let end_x = hit.canvas[0] + rect[0] + rect[2] * 0.27;
    let y = hit.canvas[1] + rect[1] + rect[3] - 16.;

    touch(tab, "touchStart", Some((start_x, y - 54.))).await?;
    touch(tab, "touchMove", Some((start_x - 10., y))).await?;
    touch(tab, "touchEnd", None).await?;
    check_eq!(
        demo(tab).await?["requests"],
        json!([0, 0]),
        "vertical gesture leaves tabs intact"
    );

    touch(tab, "touchStart", Some((start_x, y))).await?;
    touch(tab, "touchMove", Some((end_x, y))).await?;
    tab.settle().await?;
    let before_release = demo(tab).await?;
    check_eq!(
        before_release["requests"],
        json!([0, 0]),
        "no selection during the drag"
    );
    check_eq!(
        before_release["swipe_previews"],
        json!([null, null]),
        "Reduced Motion has no preview"
    );
    check!(
        [0, 1]
            .into_iter()
            .all(|index| before_release["swipe_offsets"][index].as_f64() == Some(0.)),
        "Reduced Motion has no travel"
    );
    touch(tab, "touchEnd", None).await?;
    until(
        tab,
        "s.tabs_demo.selected[1] === 'tabs-demo-all' && s.tabs_demo.requests[1] === 1",
    )
    .await?;
    tab.settle().await?;
    let after_release = demo(tab).await?;
    check_eq!(
        after_release["requests"],
        json!([0, 1]),
        "one accepted RTL release"
    );
    check!(
        [0, 1]
            .into_iter()
            .all(|index| after_release["swipe_offsets"][index].as_f64() == Some(0.)),
        "the accepted panel snaps"
    );
    panel_links(tab, [OVERVIEW, ALL]).await?;
    let arrived_rect = bounds(tab, &id).await?;
    let arrived = page_swipe_frame(
        env,
        tab,
        "dark-rtl-200-arrived",
        arrived_rect,
        ["primary_container", "primary_container"],
    )
    .await?;

    focus_projected(tab, ALL).await?;
    tab.press("Tab").await?;
    focused(tab, "tabs-demo-read-message").await?;
    tab.press("Enter").await?;
    until(tab, "s.tabs_demo.opened === 1").await?;
    Ok(json!({"arrived":arrived, "selection":after_release["selected"], "keyboard_action":true}))
}

pub(super) async fn run_page_swipe(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    open_swipe(&tab, url).await?;
    resize(&tab, 960, 800).await?;
    step(
        SWIPE_STEPS[0],
        "fixed Primary page follows a trusted drag and shows a passive preview",
    );
    panel_links(&tab, [OVERVIEW, UNREAD])
        .await
        .context("initial linked panels")?;
    let primary_result = primary_page_swipe(env, &tab).await;
    if primary_result.is_err() {
        let _ = tab
            .screenshot(&env.artifact("material-tab-page-swipe-primary-failure.png"))
            .await;
        let _ = env.write_json(
            "material-tab-page-swipe-primary-state.json",
            &demo(&tab).await.unwrap_or(Value::Null),
        );
    }
    let mut primary = primary_result?;

    // Complete the primary swipe's animation frame waits before opening
    // another page, which puts the primary page in the background.
    let pan_tab = chrome.page(960, 1844, 2.).await?;
    open_swipe(&pan_tab, url).await?;
    let vertical_pan = vertical_page_pan(&pan_tab).await.context("vertical pan")?;
    primary["vertical_pan"] = vertical_pan;

    let compact = chrome.page(960, 1844, 2.).await?;
    open_swipe(&compact, url).await?;
    step(
        SWIPE_STEPS[1],
        "fixed Secondary RTL swipe skips disabled content and honors Reduce Motion",
    );
    let secondary_result = secondary_page_swipe(env, &compact).await;
    if secondary_result.is_err() {
        let _ = compact
            .screenshot(&env.artifact("material-tab-page-swipe-secondary-failure.png"))
            .await;
        let _ = env.write_json(
            "material-tab-page-swipe-secondary-state.json",
            &demo(&compact).await.unwrap_or(Value::Null),
        );
    }
    let secondary = secondary_result?;
    let mut primary_errors = tab.errors();
    primary_errors.extend(pan_tab.errors());
    let errors = [primary_errors, compact.errors()];
    check!(
        errors.iter().all(|errors| errors.is_empty()),
        "no page errors"
    );
    env.write_json(
        "browser-material-tab-page-swipe.json",
        &json!({
            "steps": SWIPE_STEPS,
            "primary": primary,
            "secondary": secondary,
            "browser": chrome.version,
            "errors": errors,
        }),
    )?;
    Ok(())
}

pub(super) const SYSTEM_COLOR_STEPS: [&str; 2] = ["M409", "M410"];
pub(super) const ICON_ONLY_STEPS: [&str; 2] = ["M413", "M414"];
pub(super) const LABEL_FITTING_STEPS: [&str; 2] = ["M417", "M418"];

fn system_rgb(color: &Value) -> Result<Rgb> {
    let [r, g, b, alpha]: [u8; 4] = serde_json::from_value(color.clone())?;
    check_eq!(alpha, 255, "opaque resolved system ink");
    Ok([r, g, b])
}

async fn system_color_tabs(env: &Env, tab: &Tab, profile: &str) -> Result<Value> {
    use super::material_web_contrast::{contrast, media, palette_with_disabled};

    let normal = demo(tab).await?["palette"].clone();
    let tab_bounds = bounds(tab, LOCK).await?;
    focus_projected(tab, OVERVIEW).await?;
    focused(tab, OVERVIEW).await?;
    media(tab, true, false).await?;
    let system_appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &system_appearance).await?;
    let gray = system_rgb(&css["disabled_text"]["rgba"])?;
    let foreground = system_rgb(&css["pairs"]["canvas"]["foreground"])?;
    let background = system_rgb(&css["pairs"]["canvas"]["background"])?;
    focused(tab, OVERVIEW).await?;
    let tree = ax_tree(tab).await?;
    for name in ["鎖定", "私密"] {
        let disabled = ax(&tree, "tab", name)?;
        check_eq!(
            ax_property(disabled, "disabled"),
            Some(&json!(true)),
            "disabled Tab semantics survive Forced Colors"
        );
    }
    ax(&tree, "tabpanel", "總覽")?;
    let selected_tab = ax(&tree, "tab", "總覽")?;
    check_eq!(
        ax_property(selected_tab, "selected"),
        Some(&json!(true)),
        "the current tab stays selected"
    );

    let frame = picture(env, tab, &format!("system-colors-{profile}")).await?;
    let mut disabled_samples = Vec::new();
    for id in [LOCK, "tabs-demo-private"] {
        let label = bounds(tab, &part(id, "label")).await?;
        let pixels = frame.colors(label)?.get(&gray).copied().unwrap_or_default();
        check!(pixels > 8, "{id} visibly paints system GrayText");
        disabled_samples.push(json!({"id":id,"label":label,"pixels":pixels}));
    }
    let ring = bounds(tab, &part(OVERVIEW, "focus-ring")).await?;
    let ring_at = [middle(ring), ring[1] + 1.5];
    let focus_ink = frame.sample(ring_at[0], ring_at[1])?;
    check_eq!(focus_ink, foreground, "focus outline paints CanvasText");
    let mark = indicator(tab, 0).await?;
    let mark_at = [middle(mark), mark[1] + mark[3] / 2.];
    let mark_ink = frame.sample(mark_at[0], mark_at[1])?;
    check_eq!(
        mark_ink,
        foreground,
        "the active underline paints CanvasText"
    );
    let body = bounds(tab, "tabs-demo-overview-panel").await?;
    let body_at = [right(body) - 6., bottom(body) - 6.];
    let body_surface = frame.sample(body_at[0], body_at[1])?;
    check_eq!(body_surface, background, "the linked panel paints Canvas");
    let panel_label = bounds(tab, "tabs-demo-overview-panel-text").await?;
    let panel_ink = frame
        .colors(panel_label)?
        .get(&foreground)
        .copied()
        .unwrap_or_default();
    check!(panel_ink > 8, "the linked panel label paints CanvasText");
    check_eq!(
        bounds(tab, LOCK).await?,
        tab_bounds,
        "system colors preserve hit bounds"
    );

    super::click(tab, LOCK).await?;
    select_state(tab, OVERVIEW, 0).await?;
    media(tab, false, false).await?;
    contrast(tab, "normal").await?;
    check_eq!(
        demo(tab).await?["palette"],
        normal,
        "restores the authored palette"
    );
    Ok(json!({
        "file": format!("material-tabs-system-colors-{profile}.png"),
        "canvas":tab.canvas_box().await?,
        "viewport":[tab.eval("innerWidth").await?,tab.eval("innerHeight").await?],
        "dpr":tab.eval("devicePixelRatio").await?,
        "gray_text": gray, "canvas_foreground": foreground, "canvas_background": background,
        "disabled": disabled_samples, "focus": ring_at, "underline": mark_at,
        "panel": body_at, "panel_label": panel_label, "panel_label_pixels": panel_ink,
    }))
}

pub(super) async fn run_system_colors(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let light = chrome.page(960, 1844, 2.).await?;
    light.goto(url).await?;
    crate::smoke::ready(&light, "gallery").await?;
    super::material_badge::reveal(&light, SHOW).await?;
    activate(&light, SHOW).await?;
    until(&light, "s.tabs_demo.visible").await?;
    resize(&light, 960, 800).await?;
    step(
        SYSTEM_COLOR_STEPS[0],
        "fixed and scrollable Tabs use system disabled text, focus and selection paint",
    );
    let plain = system_color_tabs(env, &light, "wide-light").await?;
    activate(&light, SCROLLABLE).await?;
    until(&light, "s.tabs_demo.scrollable").await?;
    let scrollable = system_color_tabs(env, &light, "scrollable-light").await?;

    let compact = chrome.page(960, 1844, 2.).await?;
    open_badges(&compact, url).await?;
    activate(&compact, THEME).await?;
    until(&compact, "s.dark").await?;
    activate(&compact, RTL).await?;
    activate(&compact, LARGE).await?;
    until(&compact, "s.tabs_demo.rtl && s.tabs_demo.text_scale === 2").await?;
    resize(&compact, 320, 960).await?;
    step(
        SYSTEM_COLOR_STEPS[1],
        "badged compact dark RTL Tabs preserve system ink, focus and content",
    );
    let badged = system_color_tabs(env, &compact, "compact-dark-rtl-200").await?;
    let errors = light.errors();
    let compact_errors = compact.errors();
    check!(
        errors.is_empty() && compact_errors.is_empty(),
        "no Browser errors"
    );
    env.write_json(
        "browser-material-tab-system-colors.json",
        &json!({
            "browser":chrome.version, "steps":SYSTEM_COLOR_STEPS, "errors":errors,
            "compact_errors":compact_errors,
            "plain":plain, "scrollable":scrollable, "badged":badged,
        }),
    )?;
    Ok(())
}

async fn open_icon_only(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    super::material_badge::reveal(tab, SHOW_ICON_ONLY).await?;
    activate(tab, SHOW_ICON_ONLY).await?;
    until(tab, "s.tabs_demo.visible").await?;
    reduced_motion(tab, true).await
}

async fn icon_only_paint(env: &Env, tab: &Tab, id: &str, profile: &str) -> Result<Value> {
    let cell = bounds(tab, id).await?;
    let icon = bounds(tab, &part(id, "icon")).await?;
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    check!(
        crate::ime::find_node(&export, &part(id, "label")).is_err(),
        "an icon-only tab has no visible label node"
    );
    check!(
        near(icon[2], 24.) && near(icon[3], 24.) && contains(cell, icon),
        "24 dp artwork fits inside its action"
    );
    check!(
        cell[2] >= 47.25 && cell[3] >= 47.25,
        "the visible tab has a 48 dp minimum action"
    );
    let model = demo(tab).await?;
    let primary = ink(&model, "primary")?;
    let focus_ink = ink(&model, "secondary")?;
    let mark = indicator(tab, 0).await?;
    let mark_at = [middle(mark), mark[1] + mark[3] / 2.];
    let ring = bounds(tab, &part(id, "focus-ring")).await?;
    let ring_at = [middle(ring), ring[1] + 1.5];
    let frame = picture(env, tab, profile).await?;
    let icon_pixels = frame
        .colors(icon)?
        .get(&primary)
        .copied()
        .unwrap_or_default();
    check!(icon_pixels > 20, "selected Tab paints its vector icon");
    check_eq!(
        frame.sample(mark_at[0], mark_at[1])?,
        primary,
        "selected underline paint"
    );
    check_eq!(
        frame.sample(ring_at[0], ring_at[1])?,
        focus_ink,
        "keyboard focus outline paint"
    );
    Ok(json!({
        "file": format!("material-tabs-{profile}.png"),
        "canvas":tab.canvas_box().await?,
        "viewport":[tab.eval("innerWidth").await?,tab.eval("innerHeight").await?],
        "dpr":tab.eval("devicePixelRatio").await?,
        "cell":cell, "icon":icon, "icon_pixels":icon_pixels, "primary":primary,
        "indicator":mark_at, "focus":ring_at, "focus_ink":focus_ink,
        "selected":model["selected"], "panels":model["panels"], "requests":model["requests"],
    }))
}

pub(super) async fn run_icon_only(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        ICON_ONLY_STEPS[0],
        "fixed icon-only Tabs keep names, selection and keyboard focus",
    );
    let light = chrome.page(960, 1844, 2.).await?;
    open_icon_only(&light, url).await?;
    resize(&light, 960, 800).await?;
    select_state(&light, OVERVIEW, 0).await?;
    panel_links(&light, [OVERVIEW, UNREAD]).await?;
    super::click(&light, LOCK).await?;
    select_state(&light, OVERVIEW, 0).await?;
    focus_projected(&light, AUTOMATIC).await?;
    light.press("Tab").await?;
    focused(&light, OVERVIEW).await?;
    light.press("ArrowRight").await?;
    focused(&light, ACTIVITY).await?;
    select_state(&light, OVERVIEW, 0).await?;
    light.press("Enter").await?;
    select_state(&light, ACTIVITY, 1).await?;
    let fixed_links = panel_links(&light, [ACTIVITY, UNREAD]).await?;
    let fixed = icon_only_paint(env, &light, ACTIVITY, "icon-only-fixed-light").await?;
    super::click(&light, OVERVIEW).await?;
    select_state(&light, OVERVIEW, 2).await?;

    step(
        ICON_ONLY_STEPS[1],
        "compact dark RTL icon-only Tabs reveal focus and paint the active item",
    );
    let compact = chrome.page(960, 1844, 2.).await?;
    open_icon_only(&compact, url).await?;
    for control in [THEME, RTL, LARGE, SCROLLABLE] {
        activate(&compact, control).await?;
    }
    until(
        &compact,
        "s.dark && s.tabs_demo.rtl && s.tabs_demo.text_scale === 2 && s.tabs_demo.scrollable",
    )
    .await?;
    resize(&compact, 320, 960).await?;
    focus_projected(&compact, AUTOMATIC).await?;
    compact.press("Tab").await?;
    focused(&compact, OVERVIEW).await?;
    compact.press("Home").await?;
    focused(&compact, OVERVIEW).await?;
    let viewport = bounds(&compact, &part(PRIMARY, "scroll")).await?;
    let first = bounds(&compact, OVERVIEW).await?;
    let clipped = bounds(&compact, HISTORY).await?;
    check!(
        contains(viewport, first) && !contains(viewport, clipped),
        "manual entry reveals the first RTL tab and clips the last: {viewport:?}, {first:?}, {clipped:?}"
    );
    compact.press("End").await?;
    focused(&compact, HISTORY).await?;
    compact.settle().await?;
    let revealed = bounds(&compact, HISTORY).await?;
    check!(
        contains(viewport, revealed),
        "focus reveals the complete RTL Tab"
    );
    select_state(&compact, OVERVIEW, 0).await?;
    compact.press("Enter").await?;
    select_state(&compact, HISTORY, 1).await?;
    focused(&compact, HISTORY).await?;
    let tree = ax_tree(&compact).await?;
    let last = ax(&tree, "tab", "搜尋歷史記錄")?;
    check_eq!(
        ax_property(last, "selected"),
        Some(&json!(true)),
        "the revealed tab is selected in Chrome"
    );
    ax(&tree, "tabpanel", "搜尋歷史記錄")?;
    let scroll = icon_only_paint(env, &compact, HISTORY, "icon-only-scroll-dark-rtl-200").await?;
    let errors = [light.errors(), compact.errors()];
    check!(
        errors.iter().all(Vec::is_empty),
        "no icon-only Tabs page errors"
    );
    env.write_json(
        "browser-material-tab-icon-only.json",
        &json!({
            "browser":chrome.version, "steps":ICON_ONLY_STEPS, "errors":errors, "fixed":fixed,
            "fixed_links":fixed_links, "scroll":scroll, "rtl_clip":viewport,
            "rtl_first":first, "rtl_clipped":clipped, "rtl_revealed":revealed,
        }),
    )
}

async fn fitted_label_geometry(tab: &Tab) -> Result<Vec<Value>> {
    let mut labels = Vec::new();
    for id in [
        OVERVIEW,
        LOCK,
        ACTIVITY,
        "tabs-demo-people",
        HISTORY,
        "tabs-demo-all",
        "tabs-demo-private",
        UNREAD,
        "tabs-demo-mentions",
        "tabs-demo-archived",
    ] {
        let target = bounds(tab, id).await?;
        let label = bounds(tab, &part(id, "label")).await?;
        check!(
            target[2] >= 48. && target[3] >= 48.,
            "tab target at least 48 dp"
        );
        check!(
            label[3] > 0. && label[3] <= 81.,
            "full label uses at most two 40 dp lines"
        );
        check!(
            contains(target, label),
            "the full label stays within its tab: {id}"
        );
        labels.push(json!({"id":id,"tab":target,"label":label}));
    }
    Ok(labels)
}

async fn fitted_label_picture(env: &Env, tab: &Tab, id: &str, name: &str) -> Result<Value> {
    let label = bounds(tab, &part(id, "label")).await?;
    let primary = ink(&demo(tab).await?, "primary")?;
    let raster = picture(env, tab, name).await?;
    let pixels = raster
        .colors(label)?
        .get(&primary)
        .copied()
        .unwrap_or_default();
    check!(
        pixels > 50,
        "original screenshot shows the full selected label in Primary ink"
    );
    Ok(
        json!({"id":id,"file":format!("material-tabs-{name}.png"),"pixels":pixels,"color":primary,
        "label":label,"canvas":tab.canvas_box().await?,"dpr":tab.eval("devicePixelRatio").await?}),
    )
}

async fn fitted_active_panel(tab: &Tab, id: &str, name: &str) -> Result<()> {
    let tree = ax_tree(tab).await?;
    let selected = ax(&tree, "tab", name)?;
    check_eq!(
        ax_property(selected, "selected"),
        Some(&json!(true)),
        "the revealed tab is selected in Chrome AX"
    );
    ax(&tree, "tabpanel", name)?;
    let projected = projected(id);
    let linked = tab
        .eval(&format!(
            "(() => {{
                const tab = {projected};
                const panel = document.getElementById(tab?.getAttribute('aria-controls'));
                return !!tab && !!panel && !panel.hidden &&
                    panel.getAttribute('role') === 'tabpanel' &&
                    panel.getAttribute('aria-labelledby') === tab.id;
            }})()"
        ))
        .await?;
    check_eq!(linked, true, "the revealed tab and active panel link back");
    Ok(())
}

pub(super) async fn run_label_fitting(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    super::material_badge::reveal(&tab, SHOW_FITTING).await?;
    activate(&tab, SHOW_FITTING).await?;
    until(
        &tab,
        "s.tabs_demo.visible && Array.isArray(s.tabs_demo.fitting)",
    )
    .await?;
    resize(&tab, 960, 800).await?;
    reduced_motion(&tab, true).await?;
    activate(&tab, LARGE).await?;
    until(&tab, "s.tabs_demo.text_scale === 2 && s.tabs_demo.fitting.every(row => !row.scrollable && !row.icon_only)").await?;

    step(
        LABEL_FITTING_STEPS[0],
        "wide fixed tabs retain full labels at 200% text",
    );
    let wide = fitted_label_geometry(&tab).await?;
    let wide_picture = fitted_label_picture(env, &tab, OVERVIEW, "fitting-wide-light-200").await?;
    panel_links(&tab, [OVERVIEW, UNREAD]).await?;

    activate(&tab, THEME).await?;
    until(&tab, "s.dark").await?;
    activate(&tab, RTL).await?;
    until(&tab, "s.tabs_demo.rtl").await?;
    focus_projected(&tab, OVERVIEW).await?;
    resize(&tab, 320, 960).await?;
    until(
        &tab,
        "s.tabs_demo.fitting.every(row => row.scrollable && !row.icon_only)",
    )
    .await?;

    step(
        LABEL_FITTING_STEPS[1],
        "narrow dark RTL switches to scrolling without losing focus or labels",
    );
    focused(&tab, OVERVIEW).await?;
    // Check the revealed tabs and active panel links before using the clipped proxies.
    fitted_active_panel(&tab, OVERVIEW, "總覽").await?;
    fitted_active_panel(&tab, UNREAD, "尚未閱讀").await?;
    let compact = fitted_label_geometry(&tab).await?;
    tab.press("End").await?;
    focused(&tab, HISTORY).await?;
    select_state(&tab, OVERVIEW, 0).await?;
    tab.press("Enter").await?;
    select_state(&tab, HISTORY, 1).await?;
    fitted_active_panel(&tab, HISTORY, "搜尋歷史記錄").await?;
    // This is the original accessibility proxy, while the tab is still
    // outside the strip. Its panel relation must exist before reveal.
    let tree = ax_tree(&tab).await?;
    ax(&tree, "tab", "總覽")?;
    let disabled_ax = ax(&tree, "tab", "鎖定")?;
    check_eq!(
        ax_property(disabled_ax, "disabled"),
        Some(&json!(true)),
        "disabled tab remains exposed"
    );
    let disabled_proxy = tab.eval(&format!(
        "(() => {{ const t = {}; return {{disabled:t?.getAttribute('aria-disabled'), tabindex:t?.getAttribute('tabindex'), action:t?.getAttribute('data-surface-action')}}; }})()",
        projected(LOCK)
    )).await?;
    check_eq!(
        disabled_proxy["disabled"],
        "true",
        "disabled proxy is marked disabled"
    );
    check!(
        disabled_proxy["tabindex"].is_null() && disabled_proxy["action"].is_null(),
        "disabled proxy offers no focus or press"
    );
    let offscreen_relation = tab.eval(&format!(
        "(() => {{ const t = {}; const p = document.getElementById(t?.getAttribute('aria-controls')); return {{role:t?.getAttribute('role'), id:t?.id, panel:p?.id, reverse:p?.getAttribute('aria-labelledby')}}; }})()",
        projected(OVERVIEW)
    )).await?;
    check_eq!(
        offscreen_relation["role"],
        "tab",
        "clipped proxy keeps tab role"
    );
    check!(
        offscreen_relation["id"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "clipped proxy has ID"
    );
    check!(
        offscreen_relation["panel"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "clipped proxy has panel ID"
    );
    check_eq!(
        offscreen_relation["reverse"],
        offscreen_relation["id"],
        "panel references original tab"
    );
    let clip_before = bounds(&tab, &part(PRIMARY, "scroll")).await?;
    let overview_before = bounds(&tab, OVERVIEW).await?;
    check!(
        right(overview_before) <= clip_before[0] || overview_before[0] >= right(clip_before),
        "overview is horizontally clipped before proxy focus"
    );
    focus_projected(&tab, OVERVIEW).await?;
    select_state(&tab, HISTORY, 1).await?;
    let overview_after = bounds(&tab, OVERVIEW).await?;
    check!(
        overview_after[0] >= clip_before[0] - 1.
            && right(overview_after) <= right(clip_before) + 1.,
        "proxy focus reveals overview"
    );
    focus_projected(&tab, HISTORY).await?;
    let overview_again = bounds(&tab, OVERVIEW).await?;
    check!(
        right(overview_again) <= clip_before[0] || overview_again[0] >= right(clip_before),
        "overview clipped again before proxy press"
    );
    tab.eval(&format!("{}.click()", projected(OVERVIEW)))
        .await?;
    select_state(&tab, OVERVIEW, 2).await?;
    focused(&tab, OVERVIEW).await?;
    let overview_selected = bounds(&tab, OVERVIEW).await?;
    check!(
        overview_selected[0] >= clip_before[0] - 1.
            && right(overview_selected) <= right(clip_before) + 1.,
        "proxy press reveals the selected overview tab"
    );
    fitted_active_panel(&tab, OVERVIEW, "總覽").await?;
    let revealed_overview = fitted_label_picture(
        env,
        &tab,
        OVERVIEW,
        "fitting-revealed-overview-dark-rtl-200",
    )
    .await?;
    focus_projected(&tab, HISTORY).await?;
    tab.press("Enter").await?;
    select_state(&tab, HISTORY, 3).await?;
    panel_links(&tab, [HISTORY, UNREAD]).await?;
    let clip = bounds(&tab, &part(PRIMARY, "scroll")).await?;
    let revealed = bounds(&tab, HISTORY).await?;
    check!(
        revealed[0] >= clip[0] - 1. && right(revealed) <= right(clip) + 1.,
        "keyboard reveals the full label and its target"
    );
    let compact_picture =
        fitted_label_picture(env, &tab, HISTORY, "fitting-compact-dark-rtl-200").await?;
    tab.press("Home").await?;
    focused(&tab, OVERVIEW).await?;
    let tree = ax_tree(&tab).await?;
    let overview = ax(&tree, "tab", "總覽")?;
    check_eq!(
        ax_property(overview, "selected"),
        Some(&json!(false)),
        "Home reveals the named first tab without a selection request"
    );
    select_state(&tab, HISTORY, 3).await?;
    tab.press("End").await?;
    focused(&tab, HISTORY).await?;
    fitted_active_panel(&tab, HISTORY, "搜尋歷史記錄").await?;
    resize(&tab, 960, 800).await?;
    until(
        &tab,
        "s.tabs_demo.fitting.every(row => !row.scrollable && !row.icon_only)",
    )
    .await?;
    let final_state = select_state(&tab, HISTORY, 3).await?;
    focused(&tab, HISTORY).await?;
    panel_links(&tab, [HISTORY, UNREAD]).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "no adaptive tab Browser errors");
    env.write_json(
        "browser-material-tab-label-fitting.json",
        &json!({
            "browser":chrome.version,"steps":LABEL_FITTING_STEPS,"wide":wide,"compact":compact,
            "wide_picture":wide_picture,"compact_picture":compact_picture,"offscreen_relation":offscreen_relation,"errors":errors,
            "offscreen_navigation": {
                "viewport": clip_before, "before_focus": overview_before, "after_focus": overview_after,
                "before_press": overview_again, "after_press": overview_selected,
                "disabled_proxy": disabled_proxy, "selected_overview_picture": revealed_overview,
                "final_selected": final_state["selected"][0], "final_requests": final_state["requests"][0],
            },
        }),
    )
}

/// Recheck both fixed divider paints on a fresh Gallery page.
pub(super) const DIVIDER_STEPS: [&str; 1] = ["M421"];

async fn resize_for_paint(tab: &Tab, width: u32, height: u32) -> Result<()> {
    if let Err(error) = resize(tab, width, height).await {
        let observed = tab
            .eval(
                "(() => {
                    const canvas = document.querySelector('canvas');
                    return {
                        browser: [innerWidth, innerHeight, devicePixelRatio],
                        canvas: [canvas.clientWidth, canvas.clientHeight],
                        backing: [canvas.width, canvas.height],
                        gallery: JSON.parse(window.gallery.export_dom()).layout?.viewport,
                    };
                })()",
            )
            .await
            .unwrap_or_else(|error| json!({ "observation_error": error.to_string() }));
        return Err(error).with_context(|| {
            format!("waiting for the {width} by {height} Tabs canvas; observed {observed}")
        });
    }
    Ok(())
}

pub(super) async fn run_divider(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        DIVIDER_STEPS[0],
        "Primary and Secondary divider pixels use Outline variant in light and dark",
    );
    let tab = chrome.page(960, 1844, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    activate(&tab, SHOW).await?;
    until(&tab, "s.tabs_demo.visible && !s.tabs_demo.scrollable").await?;
    resize_for_paint(&tab, 960, 800).await?;
    focus_projected(&tab, AUTOMATIC).await?;
    tab.press("Tab").await?;
    focused(&tab, OVERVIEW).await?;
    tab.settle().await?;
    let light = fixed_paint(env, &tab, false, "divider-light").await?;
    activate(&tab, THEME).await?;
    until(&tab, "s.dark").await?;
    let dark = fixed_paint(env, &tab, true, "divider-dark").await?;
    check!(
        tab.errors().is_empty(),
        "divider page has no browser errors"
    );
    env.write_json("material-tabs-divider.json", &json!({"browser":chrome.version,"steps":DIVIDER_STEPS,"light":light,"dark":dark,"errors":tab.errors()}))
}

pub(super) const INCREASED_CONTRAST_STEPS: [&str; 1] = ["M422"];

async fn increased_contrast_tabs(
    env: &Env,
    chrome: &Chrome,
    url: &str,
    compact: bool,
) -> Result<Value> {
    use super::material_web_contrast::{contrast, media};

    let profile = if compact {
        "compact-dark-rtl-200"
    } else {
        "wide-light"
    };
    let tab = chrome.page(960, 1844, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    activate(&tab, SHOW).await?;
    until(&tab, "s.tabs_demo.visible").await?;
    if compact {
        for control in [THEME, RTL, LARGE, SCROLLABLE] {
            activate(&tab, control).await?;
        }
        until(
            &tab,
            "s.dark && s.tabs_demo.rtl && s.tabs_demo.text_scale === 2 && s.tabs_demo.scrollable",
        )
        .await?;
        resize_for_paint(&tab, 320, 960).await?;
    } else {
        resize_for_paint(&tab, 960, 800).await?;
    }
    reduced_motion(&tab, true).await?;

    focus_projected(&tab, AUTOMATIC).await?;
    tab.press("Tab").await?;
    focused(&tab, OVERVIEW)
        .await
        .with_context(|| format!("{profile}: enter Primary tabs from the activation control"))?;
    tab.press(if compact { "ArrowLeft" } else { "ArrowRight" })
        .await?;
    focused(&tab, ACTIVITY).await?;
    select_state(&tab, OVERVIEW, 0).await?;

    let locked = bounds(&tab, LOCK).await?;
    let ring = bounds(&tab, &part(ACTIVITY, "focus-ring")).await?;
    let mark = indicator(&tab, 0).await?;
    let focus_at = [middle(ring), ring[1] + 1.5];
    let mark_at = [middle(mark), mark[1] + 1.];
    let surface_at = [middle(locked), locked[1] + 4.];
    let standard = picture(env, &tab, &format!("contrast-normal-{profile}")).await?;
    let normal = demo(&tab).await?;

    media(&tab, false, true).await?;
    let increased = contrast(&tab, "increased").await?;
    check_eq!(
        increased["theme"]["is_dark"],
        json!(compact),
        "theme stays light or dark"
    );
    check!(increased["system_colors"].is_null(), "no forced palette");
    focused(&tab, ACTIVITY).await?;
    select_state(&tab, OVERVIEW, 0).await?;
    check_eq!(
        bounds(&tab, LOCK).await?,
        locked,
        "disabled hit geometry stays stable"
    );
    check_eq!(
        bounds(&tab, &part(ACTIVITY, "focus-ring")).await?,
        ring,
        "focus geometry stays stable"
    );
    check_eq!(
        indicator(&tab, 0).await?,
        mark,
        "selection geometry stays stable"
    );
    let links = panel_links(&tab, [OVERVIEW, UNREAD]).await?;
    let model = demo(&tab).await?;
    let focused_ink = ink(&model, "secondary")?;
    let selected_ink = ink(&model, "primary")?;
    let frame = picture(env, &tab, &format!("contrast-increased-{profile}")).await?;
    let surface_before = standard.sample(surface_at[0], surface_at[1])?;
    let surface_increased = frame.sample(surface_at[0], surface_at[1])?;
    check_eq!(
        surface_before,
        ink(&normal, "surface")?,
        "standard tab surface pixels"
    );
    check_eq!(
        surface_increased,
        ink(&model, "surface")?,
        "increased tab surface pixels"
    );
    let focus_before = standard.sample(focus_at[0], focus_at[1])?;
    let mark_before = standard.sample(mark_at[0], mark_at[1])?;
    check_eq!(
        focus_before,
        ink(&normal, "secondary")?,
        "standard focus pixels"
    );
    check_eq!(
        mark_before,
        ink(&normal, "primary")?,
        "standard selection pixels"
    );
    check_eq!(
        frame.sample(focus_at[0], focus_at[1])?,
        focused_ink,
        "increased focus pixels"
    );
    check_eq!(
        frame.sample(mark_at[0], mark_at[1])?,
        selected_ink,
        "increased selection pixels"
    );
    check!(
        focus_before != focused_ink && mark_before != selected_ink,
        "preference updates both painted roles"
    );

    tab.press("Enter").await?;
    let entered = select_state(&tab, ACTIVITY, 1).await?;
    fitted_active_panel(&tab, ACTIVITY, "最新活動").await?;
    let viewport = bounds(&tab, &part(PRIMARY, "scroll")).await?;
    for id in [LOCK, OVERVIEW] {
        let cell = bounds(&tab, id).await?;
        check!(
            middle(cell) > viewport[0] && middle(cell) < right(viewport),
            "pointer can reach the visible tab center: {id}"
        );
    }
    super::click(&tab, LOCK).await?;
    let blocked = select_state(&tab, ACTIVITY, 1).await?;
    super::click(&tab, OVERVIEW).await?;
    let clicked = select_state(&tab, OVERVIEW, 2).await?;
    fitted_active_panel(&tab, OVERVIEW, "總覽").await?;
    media(&tab, false, false).await?;
    contrast(&tab, "normal").await?;
    select_state(&tab, OVERVIEW, 2).await?;
    check_eq!(
        demo(&tab).await?["palette"],
        normal["palette"],
        "leaving Increased restores theme roles"
    );
    check!(tab.errors().is_empty(), "no Tabs contrast browser errors");

    Ok(json!({
        "profile": profile, "links_at_increased": links,
        "focus": {"point":focus_at, "normal":focus_before, "increased":focused_ink},
        "selection": {"point":mark_at, "normal":mark_before, "increased":selected_ink},
        "surface": {"point":surface_at, "normal":surface_before, "increased":surface_increased},
        "activation": {
            "entered": [entered["selected"][0].clone(), entered["requests"][0].clone()],
            "blocked": [blocked["selected"][0].clone(), blocked["requests"][0].clone()],
            "clicked": [clicked["selected"][0].clone(), clicked["requests"][0].clone()]
        },
        "normal_file": format!("material-tabs-contrast-normal-{profile}.png"),
        "increased_file": format!("material-tabs-contrast-increased-{profile}.png"),
        "canvas": tab.canvas_box().await?, "dpr": tab.eval("devicePixelRatio").await?,
        "viewport": [tab.eval("innerWidth").await?, tab.eval("innerHeight").await?],
    }))
}

pub(super) async fn run_increased_contrast(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        INCREASED_CONTRAST_STEPS[0],
        "Increased contrast updates Tabs paint and keeps keyboard focus, selection and geometry",
    );
    let light = increased_contrast_tabs(env, chrome, url, false).await?;
    let dark = increased_contrast_tabs(env, chrome, url, true).await?;
    env.write_json(
        "material-tabs-increased-contrast.json",
        &json!({"browser":chrome.version,"steps":INCREASED_CONTRAST_STEPS,"light":light,"dark":dark}),
    )
}
