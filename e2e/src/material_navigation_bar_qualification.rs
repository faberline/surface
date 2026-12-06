//! Browser qualification for navigation bar motion, host colors and badges.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    material_flexible_navigation_bar::selection,
    material_list_corners::{freeze, reduced_motion, tick},
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, resize,
        Raster,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M506", "M507", "M508"];

const SHOW: &str = "navigation-bar-demo-show";
const SHOW_MEDIUM: &str = "navigation-bar-medium-demo-show";
const SHOW_BASELINE: &str = "navigation-bar-baseline-demo-show";
const BACK: &str = "navigation-bar-demo-back";
const BAR: &str = "navigation-bar-demo-bar";
const SCROLL: &str = "navigation-bar-demo-scroll";
const LAST_ENTRY: &str = "navigation-bar-demo-entry-2";
const HOME: &str = "navigation-bar-demo-home";
const EXPLORE: &str = "navigation-bar-demo-explore";
const SAVED: &str = "navigation-bar-demo-saved";
const UPDATES: &str = "navigation-bar-demo-updates";
const SETTINGS: &str = "navigation-bar-demo-settings";
const IDS: [&str; 5] = [HOME, EXPLORE, SAVED, UPDATES, SETTINGS];
const BADGE_SHOW: &str = "navigation-badges-demo-show";
const BADGE_BAR: &str = "navigation-badges-demo-bar";
const BADGE_HOME: &str = "navigation-badges-demo-home";
const BADGE_INBOX: &str = "navigation-badges-demo-inbox";
const BADGE_UPDATES: &str = "navigation-badges-demo-updates";
const BADGE_EXPLORE: &str = "navigation-badges-demo-explore";
const BADGE_SETTINGS: &str = "navigation-badges-demo-settings";
const BADGE_IDS: [&str; 5] = [
    BADGE_HOME,
    BADGE_INBOX,
    BADGE_UPDATES,
    BADGE_EXPLORE,
    BADGE_SETTINGS,
];
const BADGE_NAMES: [&str; 5] = [
    "首頁",
    "收件匣，1200 則未讀",
    "最新消息，有新內容",
    "探索路線，有新內容",
    "設定",
];
const STEM: &str = "browser-material-navigation-bar-qualification";
type Rgb = [u8; 3];

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn rgba(value: &Value, label: &str) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).with_context(|| format!("{label} is RGBA"))
}

fn color_style(dom: &Value, id: &str, property: &str) -> Result<[u8; 4]> {
    rgba(
        &find_node(dom, id)?["style"][property],
        &format!("{id}.{property}"),
    )
}

fn css_role(css: &Value, pair: &str, role: &str) -> Result<[u8; 4]> {
    rgba(&css["pairs"][pair][role], &format!("CSS {pair}.{role}"))
}

fn distance(actual: Rgb, expected: Rgb) -> u16 {
    actual
        .into_iter()
        .zip(expected)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

fn over(backdrop: Rgb, color: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(backdrop, color)
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("{STEM}-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn route(tab: &Tab, url: &str, show: &str, width: u32, height: u32) -> Result<()> {
    tab.viewport(960, 1844).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1800).await?;
    activate(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    activate(tab, show).await?;
    if show == BADGE_SHOW {
        until(tab, "s.navigation_badges.visible").await?;
    } else {
        until(tab, "s.navigation_bar.visible").await?;
    }
    resize(tab, width, height).await?;
    Ok(())
}

async fn geometry(tab: &Tab, width: f64) -> Result<Value> {
    let bar = bounds(tab, BAR).await?;
    let scroll = bounds(tab, SCROLL).await?;
    check!(
        (scroll[1] + scroll[3] - bar[1]).abs() <= 1.,
        "page content ends at the anchored bar"
    );
    let mut cells = Vec::with_capacity(IDS.len());
    for (index, id) in IDS.into_iter().enumerate() {
        let hit = bounds(tab, id).await?;
        let indicator = bounds(tab, &format!("{id}-indicator")).await?;
        let fill = bounds(tab, &format!("{id}-indicator-fill")).await?;
        check_eq!(hit[2], 112., "medium destination uses a stable 112 dp cell");
        check!(contains(bar, hit), "{id} stays inside the navigation bar");
        check!(
            contains(hit, indicator),
            "{id} indicator stays inside its cell"
        );
        let expected_x = bar[0] + (width - 112. * IDS.len() as f64) / 2. + 112. * index as f64;
        check!(
            (hit[0] - expected_x).abs() <= 1.,
            "{id} stays centered in fixed visual order: {hit:?}"
        );
        cells.push(json!({"id":id,"hit":hit,"indicator":indicator,"fill":fill}));
    }
    Ok(json!({"bar":bar,"scroll":scroll,"cells":cells}))
}

async fn input_audit(tab: &Tab) -> Result<()> {
    tab.eval(
        "(() => { window.navBarPointers=[]; if(window.navBarPointerAudit)return;
         window.navBarPointerAudit=true; for(const type of ['pointerdown','pointerup','pointercancel'])
         document.addEventListener(type,e=>{if(e.target?.id==='surface')
         window.navBarPointers.push({type:e.type,pointerType:e.pointerType,trusted:e.isTrusted})},true); })()",
    )
    .await?;
    Ok(())
}

async fn mouse(tab: &Tab, phase: &str, x: f64, y: f64, buttons: u8) -> Result<()> {
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":phase,"x":x,"y":y,"buttons":buttons,"button":"left","clickCount":1}),
    )
    .await?;
    Ok(())
}

async fn touch_cancel(tab: &Tab, id: &str) -> Result<()> {
    let rect = bounds(tab, id).await?;
    let canvas = tab.canvas_box().await?;
    let x = canvas[0] + rect[0] + rect[2] / 2.;
    let y = canvas[1] + rect[1] + rect[3] / 2.;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[{"x":x,"y":y,"id":1}]}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false,"maxTouchPoints":1}),
    )
    .await?;
    Ok(())
}

async fn medium_motion(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, SHOW_MEDIUM, 839, 760).await?;
    input_audit(tab).await?;
    until(
        tab,
        "s.navigation_bar.horizontal && s.navigation_bar.preview_width === 839 && s.navigation_bar.count === 5",
    )
    .await?;
    reduced_motion(tab, false).await?;
    freeze(tab).await?;
    selection(tab, HOME, "首頁", 0).await?;
    let initial = geometry(tab, 839.).await?;

    focus_projected(tab, SAVED).await?;
    focused(tab, SAVED).await?;
    selection(tab, HOME, "首頁", 0).await?;
    touch_cancel(tab, SAVED).await?;
    selection(tab, HOME, "首頁", 0).await?;
    let cancel_events = tab.eval("window.navBarPointers").await?;
    check!(
        cancel_events.as_array().is_some_and(|events| events
            .iter()
            .any(|e| e["type"] == "pointercancel"
                && e["pointerType"] == "touch"
                && e["trusted"] == true)),
        "the cancellation is a trusted touch pointercancel"
    );
    let after_cancel = geometry(tab, 839.).await?;
    check_eq!(
        initial["scroll"],
        after_cancel["scroll"],
        "cancel keeps content geometry"
    );
    for (before, after) in initial["cells"]
        .as_array()
        .unwrap()
        .iter()
        .zip(after_cancel["cells"].as_array().unwrap())
    {
        check_eq!(
            before["hit"],
            after["hit"],
            "cancel keeps cell width and position"
        );
    }

    focus_projected(tab, SAVED).await?;
    tab.press("Enter").await?;
    selection(tab, SAVED, "收藏", 1).await?;
    tick(tab, 48).await?;
    until(
        tab,
        "s.navigation_bar.indicator_progress > 0.01 && s.navigation_bar.indicator_progress < 0.99",
    )
    .await?;
    let progress = state(tab).await?["navigation_bar"]["indicator_progress"]
        .as_f64()
        .context("moving navigation indicator progress")?;
    let mid = bounds(tab, &format!("{SAVED}-indicator-fill")).await?;
    let mid_lane = bounds(tab, &format!("{SAVED}-indicator")).await?;
    check!(
        mid[2] > 0. && mid[2] < mid_lane[2] && (mid[2] / mid_lane[2] - progress).abs() < 0.18,
        "the stable fill node grows with the measured indicator motion: {mid:?}, p={progress}"
    );
    let during = geometry(tab, 839.).await?;
    check_eq!(
        initial["scroll"],
        during["scroll"],
        "motion keeps content geometry"
    );
    for (before, after) in initial["cells"]
        .as_array()
        .unwrap()
        .iter()
        .zip(during["cells"].as_array().unwrap())
    {
        check_eq!(
            before["hit"],
            after["hit"],
            "selection animation preserves hit geometry"
        );
    }
    tick(tab, 800).await?;
    until(tab, "s.navigation_bar.indicator_progress === 1").await?;
    let settled = geometry(tab, 839.).await?;
    check_eq!(
        initial["scroll"],
        settled["scroll"],
        "selection keeps content geometry"
    );
    for (before, after) in initial["cells"]
        .as_array()
        .unwrap()
        .iter()
        .zip(settled["cells"].as_array().unwrap())
    {
        check_eq!(
            before["hit"],
            after["hit"],
            "settled selection preserves hit geometry"
        );
    }
    let saved_indicator = bounds(tab, &format!("{SAVED}-indicator")).await?;
    let saved_fill = bounds(tab, &format!("{SAVED}-indicator-fill")).await?;
    check!(
        (saved_fill[2] - saved_indicator[2]).abs() <= 1.,
        "the selected endpoint fills its stable indicator lane"
    );

    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let fill_color = color_style(&dom, &format!("{SAVED}-indicator-fill"), "background")?;
    let ink = rgba(
        &state(tab).await?["navigation_bar"]["palette"]["on_secondary_container"],
        "selected state-layer ink",
    )?;
    let bar = tab.canvas_box().await?;
    let sample = [
        saved_fill[0] + saved_fill[2] - 8.,
        saved_fill[1] + saved_fill[3] / 2.,
    ];
    focus_projected(tab, BACK).await?;
    focused(tab, BACK).await?;
    tab.mouse_move(bar[0] + 2., bar[1] + 2.).await?;
    let baseline = capture(env, tab, "medium-paint-before-press").await?;
    let before = baseline.sample(sample[0], sample[1])?;
    mouse(
        tab,
        "mouseMoved",
        bar[0] + saved_indicator[0] + saved_indicator[2] / 2.,
        bar[1] + saved_indicator[1] + saved_indicator[3] / 2.,
        0,
    )
    .await?;
    mouse(
        tab,
        "mousePressed",
        bar[0] + saved_indicator[0] + saved_indicator[2] / 2.,
        bar[1] + saved_indicator[1] + saved_indicator[3] / 2.,
        1,
    )
    .await?;
    let contact = capture(env, tab, "medium-paint-contact").await?;
    let initial_pixel = contact.sample(sample[0], sample[1])?;
    check!(
        distance(initial_pixel, before) <= 9,
        "the far end keeps its rest color at the start of the ripple"
    );
    tick(tab, 1150).await?;
    let pressed = capture(env, tab, "medium-paint-pressed").await?;
    let actual = pressed.sample(sample[0], sample[1])?;
    let expected = over(rgb(fill_color), [ink[0], ink[1], ink[2], 26]);
    check!(
        distance(actual, expected) <= 9 && actual != before,
        "pressed state layer paints above the moving indicator fill: {actual:?}, expected {expected:?}, before {before:?}"
    );
    let pointers = tab.eval("window.navBarPointers").await?;
    check!(
        pointers
            .as_array()
            .is_some_and(|events| events.iter().any(|e| e["type"] == "pointerdown"
                && e["pointerType"] == "mouse"
                && e["trusted"] == true)),
        "the pointer paint sample follows a trusted mouse press"
    );
    check_eq!(
        state(tab).await?["navigation_bar"]["activations"],
        1,
        "pointer down alone does not activate a navigation destination"
    );
    mouse(
        tab,
        "mouseReleased",
        bar[0] + saved_indicator[0] + saved_indicator[2] / 2.,
        bar[1] + saved_indicator[1] + saved_indicator[3] / 2.,
        0,
    )
    .await?;
    until(tab, "s.navigation_bar.activations === 2").await?;
    selection(tab, SAVED, "收藏", 2).await?;
    Ok(
        json!({"initial":initial,"after_cancel":after_cancel,"mid_progress":progress,
        "mid_fill":mid,"settled":settled,"pressed_pixel":actual,"expected_overlay":expected,
        "before_press":before,"initial_pixel":initial_pixel,"trusted_pointer":pointers}),
    )
}

async fn forced_compact(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, SHOW, 960, 900).await?;
    for control in ["theme", "rtl", "large-text"] {
        activate(tab, &format!("navigation-bar-demo-{control}")).await?;
    }
    until(
        tab,
        "s.dark && s.navigation_bar.rtl && s.navigation_bar.text_scale === 2",
    )
    .await?;
    resize(tab, 320, 480).await?;
    until(
        tab,
        "s.navigation_bar.preview_width === 320 && !s.navigation_bar.horizontal",
    )
    .await?;
    focus_projected(tab, BACK).await?;
    focused(tab, BACK).await?;
    let normal_before = capture(env, tab, "compact-normal-before-forced").await?;
    let normal_bar = bounds(tab, BAR).await?;
    let normal_home_fill = bounds(tab, &format!("{HOME}-indicator-fill")).await?;
    let normal_focus = bounds(tab, BACK).await?;
    let normal_points = [
        [normal_bar[0] + 3., normal_bar[1] + 3.],
        [
            normal_home_fill[0] + normal_home_fill[2] * 0.78,
            normal_home_fill[1] + normal_home_fill[3] * 0.62,
        ],
        [normal_focus[0] + 1., normal_focus[1] + normal_focus[3] / 2.],
    ];
    let normal_pixels = [
        normal_before.sample(normal_points[0][0], normal_points[0][1])?,
        normal_before.sample(normal_points[1][0], normal_points[1][1])?,
        normal_before.sample(normal_points[2][0], normal_points[2][1])?,
    ];

    media_scheme(tab, true, false, Some("dark")).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let highlight = css_role(&css, "highlight", "background")?;
    let highlight_text = css_role(&css, "highlight", "foreground")?;
    let gray_text = rgba(&css["disabled_text"]["rgba"], "GrayText")?;
    let model = state(tab).await?;
    check_eq!(
        model["navigation_bar"]["selected"],
        HOME,
        "Home remains selected"
    );
    focused(tab, BACK).await?;
    let bar_bounds = bounds(tab, BAR).await?;
    check!(
        bar_bounds[2] == 320. && bar_bounds[3] >= 64.,
        "compact bar uses the viewport width"
    );
    let home_fill = bounds(tab, &format!("{HOME}-indicator-fill")).await?;
    let explore = bounds(tab, EXPLORE).await?;
    let disabled_cue = bounds(tab, &format!("{EXPLORE}-disabled-cue")).await?;
    check!(
        home_fill[2] > 0.,
        "selected destination has a visible Highlight lane"
    );
    check!(
        contains(explore, disabled_cue),
        "disabled cue stays inside its destination"
    );

    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        color_style(&dom, BAR, "background")?,
        canvas,
        "the bar face uses the actual Canvas color"
    );
    check_eq!(
        color_style(&dom, &format!("{HOME}-indicator-fill"), "background")?,
        highlight,
        "selected indicator uses the actual Highlight color"
    );
    check_eq!(
        color_style(&dom, &format!("{HOME}-label"), "foreground")?,
        canvas_text,
        "the compact selected label below the indicator uses CanvasText"
    );
    let explore_ink = color_style(&dom, &format!("{EXPLORE}-label"), "foreground")?;
    check_eq!(
        explore_ink,
        if gray_text[3] == 0 {
            canvas_text
        } else {
            gray_text
        },
        "disabled label uses measured GrayText or its CanvasText fallback"
    );
    let cue = find_node(&dom, &format!("{EXPLORE}-disabled-cue"))?;
    let mut dash_index = cue["first_child"].as_u64();
    for _ in 0..3 {
        let index = dash_index.context("disabled cue contains three painted dashes")?;
        let dash = &dom["dom"]["nodes"][index as usize];
        check_eq!(
            rgba(&dash["style"]["background"], "disabled dash ink")?,
            canvas_text,
            "disabled dash uses non-color CanvasText ink"
        );
        dash_index = dash["next_sibling"].as_u64();
    }
    check!(
        dash_index.is_none(),
        "disabled cue contains exactly three dashes"
    );

    let forced_image = capture(env, tab, "compact-forced").await?;
    let fill_point = [home_fill[0] + 5., home_fill[1] + home_fill[3] / 2.];
    let forced_focus = bounds(tab, BACK).await?;
    let focus_point = [forced_focus[0] + 1., forced_focus[1] + forced_focus[3] / 2.];
    let forced_pixels = [
        forced_image.sample(fill_point[0], fill_point[1])?,
        forced_image.sample(bar_bounds[0] + 3., bar_bounds[1] + 3.)?,
        forced_image.sample(focus_point[0], focus_point[1])?,
    ];
    let measured_fill = over(rgb(canvas), highlight);
    check!(
        distance(forced_pixels[0], measured_fill) <= 6,
        "the indicator composites Highlight over Canvas: {:?}, expected {measured_fill:?}",
        forced_pixels[0]
    );
    check!(
        distance(forced_pixels[1], rgb(canvas)) <= 6,
        "the bar surface paints measured Canvas"
    );
    check!(
        distance(forced_pixels[2], rgb(canvas_text)) <= 8,
        "external Back focus uses CanvasText while Home stays current"
    );
    let selected_ink = forced_image.colors(bounds(tab, &format!("{HOME}-label")).await?)?;
    check!(
        selected_ink
            .keys()
            .any(|color| distance(*color, rgb(canvas_text)) <= 8),
        "the compact selected label paints measured CanvasText"
    );
    let icon_area = [
        home_fill[0] + (home_fill[2] - 24.) / 2.,
        home_fill[1] + (home_fill[3] - 24.) / 2.,
        24.,
        24.,
    ];
    check!(
        forced_image
            .colors(icon_area)?
            .keys()
            .any(|color| distance(*color, rgb(highlight_text)) <= 8),
        "the selected icon inside the Highlight indicator paints measured HighlightText"
    );
    let disabled_label_pixels =
        forced_image.colors(bounds(tab, &format!("{EXPLORE}-label")).await?)?;
    let disabled_ink = if gray_text[3] == 0 {
        canvas_text
    } else {
        gray_text
    };
    check!(
        disabled_label_pixels
            .keys()
            .any(|color| distance(*color, rgb(disabled_ink)) <= 8),
        "disabled label paints measured GrayText or CanvasText fallback"
    );
    let dash_pixels = forced_image.colors(disabled_cue)?;
    check!(
        dash_pixels
            .keys()
            .any(|color| distance(*color, rgb(canvas_text)) <= 8),
        "the disabled destination paints its dashed CanvasText cue"
    );
    let tree = ax_tree(tab).await?;
    let navigation = ax(&tree, "navigation", "主要導覽")?.clone();
    let selected_ax = ax(&tree, "button", "首頁")?.clone();
    let disabled_ax = ax(&tree, "button", "探索路線")?.clone();
    let back_ax = ax(&tree, "button", "返回")?.clone();
    let selected_projection = format!("#surface-accessibility [data-surface-id='{HOME}']");
    let current = tab
        .eval(&format!(
            "document.querySelector({})?.getAttribute('aria-current')",
            js(&selected_projection)
        ))
        .await?;
    check_eq!(
        current,
        json!("page"),
        "the named browser accessibility button exposes the current page"
    );
    check_eq!(
        ax_property(&disabled_ax, "disabled"),
        Some(&json!(true)),
        "Chrome exposes disabled Explore"
    );
    check_eq!(
        ax_property(&back_ax, "focused"),
        Some(&json!(true)),
        "Chrome exposes focus on the external Back control"
    );

    media_scheme(tab, false, false, Some("dark")).await?;
    contrast(tab, "normal").await?;
    focused(tab, BACK).await?;
    selection(tab, HOME, "首頁", 0).await?;
    let restored = capture(env, tab, "compact-normal-restored").await?;
    check_eq!(
        [
            restored.sample(normal_points[0][0], normal_points[0][1])?,
            restored.sample(normal_points[1][0], normal_points[1][1])?,
            restored.sample(normal_points[2][0], normal_points[2][1])?,
        ],
        normal_pixels,
        "normal WebGPU pixels restore at the same selection, focus and viewport"
    );

    let mut before_cells = Vec::with_capacity(IDS.len());
    for id in IDS {
        before_cells.push(bounds(tab, id).await?);
    }
    focus_projected(tab, SAVED).await?;
    tab.press("Enter").await?;
    selection(tab, SAVED, "收藏", 1).await?;
    focus_projected(tab, BACK).await?;
    let before_entry = bounds(tab, LAST_ENTRY).await?;
    let scroller = bounds(tab, SCROLL).await?;
    let canvas_box = tab.canvas_box().await?;
    tab.mouse_move(
        canvas_box[0] + scroller[0] + scroller[2] / 2.,
        canvas_box[1] + scroller[1] + scroller[3] / 2.,
    )
    .await?;
    tab.wheel(0., 800.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({LAST_ENTRY:?})[1] < {}",
        before_entry[1]
    ))
    .await?;
    check_eq!(
        bounds(tab, BAR).await?,
        bar_bounds,
        "page wheel leaves the bar fixed"
    );
    for (before, id) in before_cells.iter().zip(IDS) {
        check_eq!(
            *before,
            bounds(tab, id).await?,
            "page wheel leaves {id} fixed"
        );
    }
    focused(tab, BACK).await?;
    selection(tab, SAVED, "收藏", 1).await?;
    let after_entry = bounds(tab, LAST_ENTRY).await?;
    check!(
        after_entry[1] < before_entry[1],
        "real wheel scrolls page content"
    );
    activate(tab, SAVED).await?;
    selection(tab, SAVED, "收藏", 2).await?;
    tab.wait_for(&format!(
        "Math.abs(window.gallery.control_bounds({LAST_ENTRY:?})[1] - {}) <= 0.5",
        before_entry[1]
    ))
    .await?;
    let reselected_entry = bounds(tab, LAST_ENTRY).await?;
    Ok(
        json!({"css":css,"canvas":canvas,"canvas_text":canvas_text,"highlight":highlight,
        "highlight_text":highlight_text,"gray_text":gray_text,"navigation_ax":navigation,
        "selected_ax":selected_ax,"aria_current":current,"disabled_ax":disabled_ax,"back_ax":back_ax,
        "forced_pixels":forced_pixels,"normal_pixels_before":normal_pixels,
        "normal_pixels_restored":[restored.sample(normal_points[0][0],normal_points[0][1])?,
            restored.sample(normal_points[1][0],normal_points[1][1])?,restored.sample(normal_points[2][0],normal_points[2][1])?],
        "scroll_before":before_entry,"scroll_after":after_entry,"scroll_after_reselect":reselected_entry,"external_focus":BACK,
        "screenshot":format!("{STEM}-compact-forced.png")}),
    )
}

async fn baseline_and_badges(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    reduced_motion(tab, true).await?;
    check_eq!(
        tab.eval("matchMedia('(prefers-reduced-motion: reduce)').matches")
            .await?,
        true,
        "Baseline endpoint check uses browser Reduce Motion"
    );
    route(tab, url, SHOW_BASELINE, 480, 760).await?;
    until(
        tab,
        "s.navigation_bar.baseline && s.navigation_bar.indicator_progress === 1",
    )
    .await?;
    selection(tab, HOME, "首頁", 0).await?;
    let home_fill = bounds(tab, &format!("{HOME}-indicator-fill")).await?;
    check!(
        home_fill[2] > 0.,
        "Baseline selected endpoint paints its full indicator"
    );
    let [_, cell_y, _, cell_height] = bounds(tab, HOME).await?;
    let [_, pill_y, pill_width, pill_height] = bounds(tab, &format!("{HOME}-indicator")).await?;
    check_eq!(
        [pill_y - cell_y, pill_width, pill_height, cell_height],
        [12., 64., 32., 80.],
        "Baseline padding and size"
    );
    focus_projected(tab, HOME).await?;
    for id in [SAVED, UPDATES, SETTINGS] {
        tab.press("Tab").await?;
        focused(tab, id).await?;
        selection(tab, HOME, "首頁", 0).await?;
    }
    focus_projected(tab, SAVED).await?;
    tab.press("Enter").await?;
    selection(tab, SAVED, "收藏", 1).await?;
    until(tab, "s.navigation_bar.indicator_progress === 1").await?;
    let saved_indicator = bounds(tab, &format!("{SAVED}-indicator")).await?;
    let saved_fill = bounds(tab, &format!("{SAVED}-indicator-fill")).await?;
    check!(
        saved_fill[2] > 0. && (saved_fill[2] - saved_indicator[2]).abs() <= 1.,
        "Reduce Motion snaps the Baseline selection to its endpoint"
    );
    capture(env, tab, "baseline-reduced-motion-endpoint").await?;
    let cell = bounds(tab, SAVED).await?;
    let sample = [cell[0] + 1., cell[1] + cell[3] / 2.];
    let ink = rgb(rgba(
        &state(tab).await?["navigation_bar"]["palette"]["secondary"],
        "focus ink",
    )?);
    let keyboard = capture(env, tab, "baseline-keyboard-focus").await?;
    check_eq!(
        keyboard.sample(sample[0], sample[1])?,
        ink,
        "keyboard focus paints the cell stroke"
    );
    let canvas = tab.canvas_box().await?;
    let x = canvas[0] + cell[0] + cell[2] / 2.;
    let y = canvas[1] + cell[1] + cell[3] / 2.;
    mouse(tab, "mouseMoved", x, y, 0).await?;
    mouse(tab, "mousePressed", x, y, 1).await?;
    mouse(tab, "mouseReleased", x, y, 0).await?;
    tab.mouse_move(canvas[0] + 2., canvas[1] + 2.).await?;
    selection(tab, SAVED, "收藏", 2).await?;
    until(tab, &format!("s.focused === {}", js(SAVED))).await?;
    let pointer = capture(env, tab, "baseline-pointer-focus").await?;
    let pointer_pixel = pointer.sample(sample[0], sample[1])?;
    check!(
        distance(pointer_pixel, ink) > 12,
        "pointer focus kept the keyboard stroke"
    );
    let baseline = json!({"home_fill":home_fill,"saved_fill":saved_fill,
        "selected":state(tab).await?["navigation_bar"]["selected"],
        "progress":state(tab).await?["navigation_bar"]["indicator_progress"],
        "keyboard_stroke":ink,"pointer_pixel":pointer_pixel,
        "screenshot":format!("{STEM}-baseline-reduced-motion-endpoint.png")});

    route(tab, url, BADGE_SHOW, 839, 760).await?;
    until(
        tab,
        "s.navigation_badges.horizontal && s.navigation_badges.preview_width === 839 && s.navigation_badges.selected === 'navigation-badges-demo-inbox'",
    )
    .await?;
    let bar = bounds(tab, BADGE_BAR).await?;
    let inbox = bounds(tab, BADGE_INBOX).await?;
    for (index, id) in BADGE_IDS.into_iter().enumerate() {
        let cell = bounds(tab, id).await?;
        check_eq!(cell[2], 112., "badged Medium cell has stable width");
        let expected_x = bar[0] + (839. - 112. * BADGE_IDS.len() as f64) / 2. + index as f64 * 112.;
        check!(
            (cell[0] - expected_x).abs() <= 1.,
            "{id} is centered in the fixed horizontal track"
        );
    }
    let badge_data = state(tab).await?["navigation_badges"].clone();
    check_eq!(
        badge_data["accessible_names"][1],
        BADGE_NAMES[1],
        "count badge keeps its full name"
    );
    check_eq!(
        badge_data["badges"][1],
        "999+",
        "1200 count uses the abbreviated visible badge"
    );
    let tree = ax_tree(tab).await?;
    let navigation = ax(&tree, "navigation", "導覽列徽章範例")?;
    let inbox_ax = ax(&tree, "button", BADGE_NAMES[1])?;
    check!(
        navigation["childIds"]
            .as_array()
            .is_some_and(|children| children.contains(&inbox_ax["nodeId"])),
        "full badge name belongs to the real navigation landmark"
    );
    let image = capture(env, tab, "badged-medium-full-name").await?;
    let error = rgba(&badge_data["error_color"], "badge Error")?;
    let on_error = rgba(&badge_data["on_error_color"], "badge On Error")?;
    let colors = image.colors(inbox)?;
    check!(
        colors.keys().any(|color| distance(*color, rgb(error)) <= 8),
        "visible count badge paints in its measured Inbox owner"
    );
    check!(
        colors
            .keys()
            .any(|color| distance(*color, rgb(on_error)) <= 8),
        "abbreviated count paints On Error ink"
    );
    let error_pixels: usize = colors
        .iter()
        .filter(|(color, _)| distance(**color, rgb(error)) <= 8)
        .map(|(_, n)| *n)
        .sum();
    let on_error_pixels: usize = colors
        .iter()
        .filter(|(color, _)| distance(**color, rgb(on_error)) <= 8)
        .map(|(_, n)| *n)
        .sum();
    check!(
        error_pixels > 16 && on_error_pixels > 2,
        "count badge fill and ink are visible in real pixels"
    );
    let report = json!({"baseline":baseline,"badged_medium":{"bar":bar,"inbox":inbox,
        "fixed_width":112,"visible_name":BADGE_NAMES[1],"badge":badge_data["badges"][1],
        "error_pixels":error_pixels,"on_error_pixels":on_error_pixels,"navigation":navigation,"inbox_ax":inbox_ax,
        "screenshot":format!("{STEM}-badged-medium-full-name.png")}});
    Ok(report)
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1844, 2.).await?;
    step(STEPS[0], "Medium navigation preserves focus, cancellation, cell geometry and moving indicator paint order");
    let medium = medium_motion(env, &tab, url).await?;
    step(STEPS[1], "Compact forced colors preserve Canvas and Highlight roles, disabled dashes, external focus and sticky scroll");
    let forced = forced_compact(env, &tab, url).await?;
    step(STEPS[2], "Baseline endpoints snap under Reduce Motion and badged Medium keeps fixed cells and the full accessible count name");
    let baseline_badges = baseline_and_badges(env, &tab, url).await?;
    let proof = json!({"browser":chrome.version,"steps":STEPS,"medium":medium,
        "compact_forced":forced,"baseline_badges":baseline_badges,"errors":tab.errors()});
    env.write_json(&format!("{STEM}.json"), &proof)?;
    check!(tab.errors().is_empty(), "page errors: {:?}", tab.errors());
    Ok(())
}
