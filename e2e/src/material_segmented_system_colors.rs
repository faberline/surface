//! Clearable and multi-select Baseline segmented buttons with host colors.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    material_list_corners::reduced_motion,
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, near,
        projected, resize, Raster,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    state, until,
};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M496", "M497"];

const SHOW: &str = "segmented-demo-show";
const SHOW_CLEARABLE: &str = "segmented-clearable-demo-show";
const THEME: &str = "segmented-demo-theme";
const RTL: &str = "segmented-demo-rtl";
const LARGE_TEXT: &str = "segmented-demo-large-text";
const CLEAR_GROUP: &str = "segments-clearable";
const CLEAR_ALL: &str = "segment-clear-all";
const CLEAR_MINE: &str = "segment-clear-mine";
const CLEAR_ARCHIVED: &str = "segment-clear-archived";
const FILTER_GROUP: &str = "segments-filters";
const FILTER_NEW: &str = "segment-new";
const FILTER_SAVED: &str = "segment-saved";
const FILTER_LOCAL: &str = "segment-local";
const FILTER_SHARED: &str = "segment-shared";
const FILTER_ARCHIVED: &str = "segment-archived";
const FILTER_ITEMS: [(&str, &str, bool); 5] = [
    (FILTER_NEW, "最新", false),
    (FILTER_SAVED, "已儲存", false),
    (FILTER_LOCAL, "離線", true),
    (FILTER_SHARED, "已分享", false),
    (FILTER_ARCHIVED, "封存", false),
];
const CLEAR_ITEMS: [(&str, &str, bool); 3] = [
    (CLEAR_ALL, "全部", false),
    (CLEAR_MINE, "我的", false),
    (CLEAR_ARCHIVED, "封存", false),
];
const CLEAR_NAME: &str = "可清除的單選";
const FILTER_NAME: &str = "篩選條件";

type Rect = [f64; 4];
type Rgb = [u8; 3];

fn part(id: &str, suffix: &str) -> String {
    format!("{id}-{suffix}")
}

fn center([x, y, width, height]: Rect) -> [f64; 2] {
    [x + width / 2., y + height / 2.]
}

fn rgba(value: &Value) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).context("system color is RGBA bytes")
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn over(backdrop: Rgb, color: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(backdrop, color)
}

fn focused_face(backdrop: Rgb, fill: [u8; 4], [red, green, blue, alpha]: [u8; 4]) -> Rgb {
    let focus_alpha = (u16::from(alpha) * 26 / 255) as u8;
    over(over(backdrop, fill), [red, green, blue, focus_alpha])
}

fn distance(actual: Rgb, expected: Rgb) -> u16 {
    actual
        .into_iter()
        .zip(expected)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

fn css_role(css: &Value, pair: &str, role: &str) -> Result<[u8; 4]> {
    rgba(&css["pairs"][pair][role]).with_context(|| format!("CSS {pair}.{role}"))
}

fn style_color(dom: &Value, id: &str, field: &str) -> Result<[u8; 4]> {
    rgba(&find_node(dom, id)?["style"][field]).with_context(|| format!("{id} style {field}"))
}

async fn model(tab: &Tab, condition: &str) -> Result<Value> {
    until(tab, &format!("(d => {condition})(s.segmented_demo)")).await?;
    tab.settle().await?;
    Ok(state(tab).await?["segmented_demo"].clone())
}

async fn capture(tab: &Tab, env: &Env, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(name);
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn launch_if_projected(tab: &Tab, id: &str) -> Result<()> {
    let expression = format!("{} !== null", projected(id));
    tab.mouse_move(450., 500.).await?;
    for _ in 0..16 {
        if tab.eval(&expression).await? == json!(true) {
            return Ok(());
        }
        tab.wheel(0., 520.).await?;
        tab.settle().await?;
    }
    anyhow::bail!(
        "Gallery launcher {id} did not enter the projected view after trusted wheel input"
    )
}

async fn home(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2200).await?;
    reduced_motion(tab, true).await?;
    until(tab, "s.section === 0 && !s.segmented_demo.visible").await?;
    Ok(())
}

async fn open_clearable(tab: &Tab, url: &str) -> Result<Value> {
    home(tab, url).await?;
    launch_if_projected(tab, SHOW_CLEARABLE).await?;
    activate(tab, SHOW_CLEARABLE).await?;
    let initial = model(
        tab,
        "d.visible && d.clearable_route && d.clearable === null && d.activations === 0",
    )
    .await?;
    resize(tab, 960, 880).await?;
    Ok(initial)
}

async fn open_filters(tab: &Tab, url: &str) -> Result<Value> {
    home(tab, url).await?;
    activate(tab, SHOW).await?;
    let initial = model(
        tab,
        "d.visible && !d.clearable_route && !d.dark && !d.rtl && d.text_scale === 1",
    )
    .await?;
    resize(tab, 960, 880).await?;
    Ok(initial)
}

async fn css_colors(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    for pair in ["canvas", "highlight"] {
        css_role(&css, pair, "background")?;
        css_role(&css, pair, "foreground")?;
    }
    rgba(&css["disabled_text"]["rgba"])?;
    Ok(css)
}

fn checked_state(
    tree: &[Value],
    role: &str,
    items: &[(&str, &str, bool)],
    selected: &[&str],
) -> Result<Value> {
    let mut rows = Vec::new();
    for (id, name, disabled) in items {
        let node = ax(tree, role, name)?;
        let checked = selected.contains(id);
        check_eq!(
            ax_property(node, "checked"),
            Some(&json!(if checked { "true" } else { "false" })),
            "{id} Chrome AX checked state"
        );
        check_eq!(
            ax_property(node, "disabled") == Some(&json!(true)),
            *disabled,
            "{id} Chrome AX disabled state"
        );
        rows.push(json!({"id":id,"name":name,"checked":checked,"disabled":disabled}));
    }
    Ok(json!(rows))
}

fn label_ink(image: &Raster, rect: Rect, expected: Rgb) -> Result<usize> {
    Ok(image
        .colors(rect)?
        .into_iter()
        .filter(|(color, _)| distance(*color, expected) <= 36)
        .map(|(_, count)| count)
        .sum())
}

async fn seam_pixels(
    tab: &Tab,
    image: &Raster,
    group: &str,
    count: usize,
    expected: Rgb,
) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for index in 0..count {
        let seam = bounds(tab, &part(group, &format!("seam-{index}"))).await?;
        let [x, y] = center(seam);
        let actual = image.sample(x, y)?;
        check!(
            distance(actual, expected) <= 5,
            "{group} seam {index} paints CanvasText"
        );
        rows.push(json!({"rect":seam,"pixel":actual}));
    }
    Ok(rows)
}

async fn visible_seam_pixels(
    tab: &Tab,
    image: &Raster,
    group: &str,
    count: usize,
    port: Rect,
    expected: Rgb,
) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut visible_count = 0;
    for index in 0..count {
        let seam = bounds(tab, &part(group, &format!("seam-{index}"))).await?;
        if contains(port, seam) {
            let [x, y] = center(seam);
            let actual = image.sample(x, y)?;
            check!(
                distance(actual, expected) <= 5,
                "visible {group} seam {index} paints CanvasText"
            );
            rows.push(json!({"rect":seam,"pixel":actual,"visible":true}));
            visible_count += 1;
        } else {
            rows.push(json!({"rect":seam,"visible":false}));
        }
    }
    check!(
        visible_count > 0,
        "at least one forced-color seam is visible in the compact viewport"
    );
    Ok(rows)
}

async fn clearable(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "Clearable radio segments start empty, select and clear by keyboard, and use measured system colors",
    );
    let initial = open_clearable(tab, url).await?;
    let clearable = initial["clearable"].clone();
    check_eq!(
        clearable,
        Value::Null,
        "clearable group begins without a selection"
    );
    check_eq!(
        initial["activations"],
        json!(0),
        "clearable group begins without actions"
    );

    let before_tree = ax_tree(tab).await?;
    ax(&before_tree, "radiogroup", CLEAR_NAME)?;
    let initial_ax = checked_state(&before_tree, "radio", &CLEAR_ITEMS, &[])?;

    let css = css_colors(tab, "light").await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let highlight = css_role(&css, "highlight", "background")?;
    let highlight_text = css_role(&css, "highlight", "foreground")?;
    let backdrop = rgb(canvas);

    focus_projected(tab, CLEAR_ALL).await?;
    tab.press("Enter").await?;
    let selected_all = model(
        tab,
        "d.clearable === 'segment-clear-all' && d.activations === 1",
    )
    .await?;
    focused(tab, CLEAR_ALL).await?;
    let selected_tree = ax_tree(tab).await?;
    let selected_ax = checked_state(&selected_tree, "radio", &CLEAR_ITEMS, &[CLEAR_ALL])?;
    let selected_rect = bounds(tab, &part(CLEAR_ALL, "face")).await?;
    let selected_label = bounds(tab, &part(CLEAR_ALL, "label")).await?;
    let selected_image =
        capture(tab, env, "material-segmented-system-clearable-selected.png").await?;
    let selected_pixel = selected_image.sample(
        selected_rect[0] + selected_rect[2] / 2.,
        selected_rect[1] + 2.,
    )?;
    let selected_expected = focused_face(backdrop, highlight, highlight_text);
    check!(
        distance(selected_pixel, selected_expected) <= 7,
        "checked clearable radio face composites Highlight with focus: {selected_expected:?}, got {selected_pixel:?}"
    );
    check!(
        label_ink(
            &selected_image,
            selected_label,
            over(rgb(highlight), highlight_text)
        )? > 0,
        "checked clearable radio label paints measured HighlightText"
    );

    tab.press("Enter").await?;
    let cleared = model(tab, "d.clearable === null && d.activations === 2").await?;
    focused(tab, CLEAR_ALL).await?;
    let cleared_tree = ax_tree(tab).await?;
    let cleared_ax = checked_state(&cleared_tree, "radio", &CLEAR_ITEMS, &[])?;
    check_eq!(
        cleared["clearable"],
        Value::Null,
        "Enter clears the selected radio"
    );

    focus_projected(tab, CLEAR_MINE).await?;
    tab.press("Enter").await?;
    let selected = model(
        tab,
        "d.clearable === 'segment-clear-mine' && d.activations === 3",
    )
    .await?;
    focused(tab, CLEAR_MINE).await?;
    let mine_rect = bounds(tab, &part(CLEAR_MINE, "face")).await?;
    let mine_label = bounds(tab, &part(CLEAR_MINE, "label")).await?;
    let focused_rect = bounds(tab, &part(CLEAR_MINE, "focus")).await?;
    let forced_image = capture(tab, env, "material-segmented-system-clearable-forced.png").await?;
    let mine_pixel = forced_image.sample(mine_rect[0] + mine_rect[2] / 2., mine_rect[1] + 2.)?;
    check!(
        distance(mine_pixel, selected_expected) <= 7,
        "focused clearable segment pixels composite Highlight and the measured focus ink"
    );
    check!(
        label_ink(
            &forced_image,
            mine_label,
            over(rgb(highlight), highlight_text)
        )? > 0,
        "selected clearable label paints measured HighlightText"
    );
    check!(
        forced_image
            .colors(focused_rect)?
            .get(&rgb(canvas_text))
            .copied()
            .unwrap_or(0)
            > 8,
        "keyboard focus paints CanvasText around the selected radio"
    );
    let forced_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&forced_dom, &part(CLEAR_MINE, "face"), "background")?,
        highlight,
        "selected clearable segment exports Highlight"
    );
    check_eq!(
        style_color(&forced_dom, &part(CLEAR_MINE, "label"), "foreground")?,
        highlight_text,
        "selected clearable label exports HighlightText"
    );
    check_eq!(
        style_color(&forced_dom, &part(CLEAR_ALL, "face"), "background")?,
        canvas,
        "unselected clearable segment exports Canvas"
    );
    let all_rect = bounds(tab, &part(CLEAR_ALL, "face")).await?;
    let all_label = bounds(tab, &part(CLEAR_ALL, "label")).await?;
    let unselected_pixel = forced_image.sample(all_rect[0] + all_rect[2] / 2., all_rect[1] + 2.)?;
    check!(
        distance(unselected_pixel, rgb(canvas)) <= 7,
        "unselected clearable segment pixels paint Canvas"
    );
    check!(
        label_ink(&forced_image, all_label, rgb(canvas_text))? > 0,
        "unselected clearable label paints CanvasText"
    );
    let seam_rows = seam_pixels(tab, &forced_image, CLEAR_GROUP, 2, rgb(canvas_text)).await?;
    let selected_tree = ax_tree(tab).await?;
    let selected_mine_ax = checked_state(&selected_tree, "radio", &CLEAR_ITEMS, &[CLEAR_MINE])?;

    let group_rect = bounds(tab, CLEAR_GROUP).await?;
    let selected_geometry = [group_rect, mine_rect, focused_rect];
    let before_normal = state(tab).await?;
    media_scheme(tab, false, false, Some("light")).await?;
    let normal = contrast(tab, "normal").await?;
    let restored = model(
        tab,
        "d.clearable === 'segment-clear-mine' && d.activations === 3",
    )
    .await?;
    focused(tab, CLEAR_MINE).await?;
    let normal_geometry = [
        bounds(tab, CLEAR_GROUP).await?,
        bounds(tab, &part(CLEAR_MINE, "face")).await?,
        bounds(tab, &part(CLEAR_MINE, "focus")).await?,
    ];
    for (forced, after) in selected_geometry.iter().zip(normal_geometry.iter()) {
        check!(
            forced.iter().zip(after).all(|(a, b)| near(*a, *b)),
            "normal restore preserves clearable geometry"
        );
    }
    let normal_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let normal_image =
        capture(tab, env, "material-segmented-system-clearable-restored.png").await?;
    let normal_pixel = normal_image.sample(mine_rect[0] + mine_rect[2] / 2., mine_rect[1] + 2.)?;
    check_eq!(
        style_color(&normal_dom, &part(CLEAR_MINE, "face"), "background")?,
        rgba(&restored["palette"]["selection"])?,
        "normal restore returns the authored selected face"
    );
    check!(
        distance(
            normal_pixel,
            focused_face(
                rgb(rgba(&restored["palette"]["background"])?),
                rgba(&restored["palette"]["selection"])?,
                rgba(&restored["palette"]["selection_ink"])?,
            ),
        ) <= 8,
        "normal restore repaints the selected segment"
    );
    Ok(
        json!({"initial":initial,"unselected_ax":initial_ax,"selected_all":selected_all,
        "selected_all_ax":selected_ax,"cleared":cleared,"cleared_ax":cleared_ax,"selected":selected,
        "selected_mine_ax":selected_mine_ax,"css":css,"seams":seam_rows,"selected_pixel":selected_pixel,
        "mine_pixel":mine_pixel,"unselected_pixel":unselected_pixel,"focus_pixels":forced_image.colors(focused_rect)?.get(&rgb(canvas_text)).copied().unwrap_or(0),
        "normal":normal,"restored":restored,"normal_pixel":normal_pixel,"before_normal":before_normal,"geometry":normal_geometry}),
    )
}

async fn filters(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[1],
        "Compact dark RTL multi-select segments keep Canvas, Highlight, GrayText, seams and focus through touch cancel and restore",
    );
    let initial = open_filters(tab, url).await?;
    for setting in [THEME, RTL, LARGE_TEXT] {
        activate(tab, setting).await?;
    }
    resize(tab, 320, 880).await?;
    model(
        tab,
        "d.dark && d.rtl && d.text_scale === 2 && d.width === 320 && d.filters.length === 0",
    )
    .await?;

    focus_projected(tab, FILTER_NEW).await?;
    tab.press("Space").await?;
    let selected_new_model = model(
        tab,
        "d.filters.join() === 'segment-new' && d.activations === 1",
    )
    .await?;
    focused(tab, FILTER_NEW).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, FILTER_SAVED).await?;
    tab.press("ArrowLeft").await?;
    focused(tab, FILTER_SHARED).await?;
    tab.press("Space").await?;
    let current_model = model(
        tab,
        "d.filters.length === 2 && d.filters.includes('segment-new') && d.filters.includes('segment-shared') && d.activations === 2",
    )
    .await?;
    focused(tab, FILTER_SHARED).await?;

    let new_rect = bounds(tab, &part(FILTER_NEW, "face")).await?;
    let saved_rect = bounds(tab, &part(FILTER_SAVED, "face")).await?;
    let local_rect = bounds(tab, &part(FILTER_LOCAL, "face")).await?;
    let shared_rect = bounds(tab, &part(FILTER_SHARED, "face")).await?;
    let archived_rect = bounds(tab, &part(FILTER_ARCHIVED, "face")).await?;
    let first_hit = bounds(tab, FILTER_NEW).await?;
    let last_hit = bounds(tab, FILTER_ARCHIVED).await?;
    check!(
        first_hit[0] > last_hit[0] && near(first_hit[1], last_hit[1]),
        "the 320 dp row mirrors its logical ends in RTL"
    );
    for id in [
        FILTER_NEW,
        FILTER_SAVED,
        FILTER_LOCAL,
        FILTER_SHARED,
        FILTER_ARCHIVED,
    ] {
        check!(
            bounds(tab, id).await?[2] >= 48. && bounds(tab, id).await?[3] >= 48.,
            "{id} retains a 48 dp target at 200 percent"
        );
    }
    check!(
        new_rect[3] >= 40. && shared_rect[3] >= 40.,
        "scaled segment faces remain full height"
    );

    let normal_model = current_model.clone();
    let canvas_box = tab.canvas_box().await?;
    tab.mouse_move(canvas_box[0] + 3., canvas_box[1] + 3.)
        .await?;
    let _normal_before = capture(
        tab,
        env,
        "material-segmented-system-filters-normal-before.png",
    )
    .await?;
    let normal_bytes =
        std::fs::read(env.artifact("material-segmented-system-filters-normal-before.png"))?;
    let normal_geometry = [
        bounds(tab, FILTER_GROUP).await?,
        bounds(tab, &part(FILTER_NEW, "face")).await?,
        bounds(tab, &part(FILTER_SHARED, "focus")).await?,
    ];

    let tree = ax_tree(tab).await?;
    ax(&tree, "group", FILTER_NAME)?;
    let radio_states = checked_state(
        &tree,
        "checkbox",
        &FILTER_ITEMS,
        &[FILTER_NEW, FILTER_SHARED],
    )?;
    let css = css_colors(tab, "dark").await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let highlight = css_role(&css, "highlight", "background")?;
    let highlight_text = css_role(&css, "highlight", "foreground")?;
    let gray = rgba(&css["disabled_text"]["rgba"])?;
    let forced_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&forced_dom, &part(FILTER_NEW, "face"), "background")?,
        highlight,
        "selected multi segment exports Highlight"
    );
    check_eq!(
        style_color(&forced_dom, &part(FILTER_SHARED, "label"), "foreground")?,
        highlight_text,
        "selected multi label exports HighlightText"
    );
    check_eq!(
        style_color(&forced_dom, &part(FILTER_SAVED, "face"), "background")?,
        canvas,
        "unselected multi segment exports Canvas"
    );
    check_eq!(
        style_color(&forced_dom, &part(FILTER_LOCAL, "label"), "foreground")?,
        gray,
        "disabled multi segment exports GrayText"
    );
    let forced_geometry = [
        bounds(tab, FILTER_GROUP).await?,
        bounds(tab, &part(FILTER_NEW, "face")).await?,
        bounds(tab, &part(FILTER_SHARED, "focus")).await?,
    ];
    check!(
        forced_geometry
            .iter()
            .zip(normal_geometry.iter())
            .all(|(a, b)| a.iter().zip(b).all(|(x, y)| near(*x, *y))),
        "forced colors preserve the compact geometry"
    );

    let forced_image = capture(tab, env, "material-segmented-system-filters-forced.png").await?;
    let new_pixel = forced_image.sample(new_rect[0] + new_rect[2] / 2., new_rect[1] + 2.)?;
    let saved_pixel =
        forced_image.sample(saved_rect[0] + saved_rect[2] / 2., saved_rect[1] + 2.)?;
    let local_pixel =
        forced_image.sample(local_rect[0] + local_rect[2] / 2., local_rect[1] + 2.)?;
    check!(
        distance(new_pixel, over(rgb(canvas), highlight)) <= 7,
        "selected filter pixels composite Highlight"
    );
    check!(
        distance(saved_pixel, rgb(canvas)) <= 7,
        "unselected filter pixels paint Canvas"
    );
    check!(
        distance(local_pixel, rgb(canvas)) <= 7,
        "disabled filter face paints Canvas"
    );
    check!(
        label_ink(
            &forced_image,
            bounds(tab, &part(FILTER_SHARED, "label")).await?,
            over(rgb(highlight), highlight_text)
        )? > 0,
        "selected filter label paints HighlightText"
    );
    check!(
        label_ink(
            &forced_image,
            bounds(tab, &part(FILTER_SAVED, "label")).await?,
            rgb(canvas_text)
        )? > 0,
        "unselected filter label paints CanvasText"
    );
    check!(
        label_ink(
            &forced_image,
            bounds(tab, &part(FILTER_LOCAL, "label")).await?,
            over(rgb(canvas), gray)
        )? > 0,
        "disabled filter label paints GrayText"
    );
    let focus_rect = bounds(tab, &part(FILTER_SHARED, "focus")).await?;
    check!(
        forced_image
            .colors(focus_rect)?
            .get(&rgb(canvas_text))
            .copied()
            .unwrap_or(0)
            > 8,
        "multi-select focus ring paints CanvasText"
    );
    let seams = visible_seam_pixels(
        tab,
        &forced_image,
        FILTER_GROUP,
        4,
        bounds(tab, FILTER_GROUP).await?,
        rgb(canvas_text),
    )
    .await?;

    let disabled_count = current_model["activations"].clone();
    click_disabled_check(tab, &current_model, disabled_count).await?;

    // Make sure this proof includes a real horizontal touch gesture. At 240 dp,
    // the same 200 percent row must scroll, then restore its exact offset on cancel.
    // The narrower layout wraps the controls above the row, so allow vertical room.
    resize(tab, 240, 1450).await?;
    let _scroll_model = model(tab, "d.width === 240 && d.rtl && d.filters.length === 2").await?;
    focus_projected(tab, FILTER_NEW).await?;
    focused(tab, FILTER_NEW).await?;
    let port = bounds(tab, FILTER_GROUP).await?;
    let track_start = bounds(tab, &part(FILTER_GROUP, "track")).await?;
    let touch_hit = bounds(tab, FILTER_SAVED).await?;
    check!(
        track_start[2] > port[2] && contains(port, touch_hit),
        "touch cancellation starts with an overflowing RTL row and visible target"
    );
    let canvas = tab.canvas_box().await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.eval("window.segmentedTrustedTouch = false; document.addEventListener('pointerdown', event => {
        if (event.target?.id === 'surface' && event.pointerType === 'touch') window.segmentedTrustedTouch = event.isTrusted;
    }, {capture:true,passive:true})").await?;
    let [touch_x, touch_y] = center(touch_hit);
    let touch = json!({"x":canvas[0]+touch_x,"y":canvas[1]+touch_y,"id":1});
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[touch]}),
    )
    .await?;
    until(
        tab,
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === 'segment-saved'",
    )
    .await?;
    tab.cdp("Input.dispatchTouchEvent", json!({"type":"touchMove","touchPoints":[{"x":canvas[0]+touch_x+30.,"y":canvas[1]+touch_y,"id":1}]})).await?;
    tab.settle().await?;
    let track_moved = bounds(tab, &part(FILTER_GROUP, "track")).await?;
    check!(
        track_moved[0] > track_start[0] + 8.,
        "trusted RTL touch pans the row before cancel"
    );
    check_eq!(
        tab.eval("window.segmentedTrustedTouch").await?,
        json!(true),
        "Chrome delivered trusted touch input to the segmented row"
    );
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    until(
        tab,
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === null",
    )
    .await?;
    let track_canceled = bounds(tab, &part(FILTER_GROUP, "track")).await?;
    check!(
        near(track_canceled[0], track_start[0]) && near(track_canceled[1], track_start[1]),
        "trusted touch cancel restores the exact RTL scroll offset"
    );
    tab.settle().await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    let canceled_model = model(
        tab,
        "d.width === 240 && d.filters.length === 2 && d.activations === 2",
    )
    .await?;
    check_eq!(
        canceled_model["filters"],
        normal_model["filters"],
        "touch cancel preserves both checked filters"
    );

    resize(tab, 320, 880).await?;
    focus_projected(tab, FILTER_SHARED).await?;
    focused(tab, FILTER_SHARED).await?;
    let restored_before_contrast = model(
        tab,
        "d.width === 320 && d.filters.length === 2 && d.activations === 2",
    )
    .await?;
    let geometry_before_restore = [
        bounds(tab, FILTER_GROUP).await?,
        bounds(tab, &part(FILTER_NEW, "face")).await?,
        bounds(tab, &part(FILTER_SHARED, "focus")).await?,
    ];
    check!(
        geometry_before_restore
            .iter()
            .zip(normal_geometry.iter())
            .all(|(after, before)| after.iter().zip(before).all(|(a, b)| near(*a, *b))),
        "touch cancel returns the same compact layout pose"
    );
    media_scheme(tab, false, false, Some("dark")).await?;
    let normal = contrast(tab, "normal").await?;
    let restored = model(
        tab,
        "d.width === 320 && d.filters.length === 2 && d.activations === 2",
    )
    .await?;
    focused(tab, FILTER_SHARED).await?;
    let canvas_box = tab.canvas_box().await?;
    tab.mouse_move(canvas_box[0] + 3., canvas_box[1] + 3.)
        .await?;
    let normal_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&normal_dom, &part(FILTER_NEW, "face"), "background")?,
        rgba(&restored["palette"]["selection"])?,
        "normal restore returns the authored selected filter face"
    );
    capture(
        tab,
        env,
        "material-segmented-system-filters-normal-restored.png",
    )
    .await?;
    check_eq!(
        std::fs::read(env.artifact("material-segmented-system-filters-normal-restored.png"))?,
        normal_bytes,
        "normal restore returns the same normal-palette pixels at the same pose"
    );
    Ok(
        json!({"initial":initial,"selected_new":selected_new_model,"selected":restored_before_contrast,"css":css,"normal":normal,
        "ax":radio_states,"seams":seams,"faces":{"new":new_rect,"saved":saved_rect,"local":local_rect,"shared":shared_rect,"archived":archived_rect},
        "pixels":{"new":new_pixel,"saved":saved_pixel,"local":local_pixel},"touch":{"port":port,"start":track_start,"moved":track_moved,"canceled":track_canceled},
        "geometry":geometry_before_restore,"restored":restored,"normal_before":normal_model}),
    )
}

async fn click_disabled_check(tab: &Tab, model: &Value, count: Value) -> Result<()> {
    let tree = ax_tree(tab).await?;
    let disabled = ax(&tree, "checkbox", "離線")?;
    check_eq!(
        ax_property(disabled, "disabled"),
        Some(&json!(true)),
        "disabled filter remains unavailable to keyboard and activation"
    );
    let before = model["filters"].clone();
    let activations = count;
    let rect = bounds(tab, FILTER_LOCAL).await?;
    let canvas = tab.canvas_box().await?;
    let [x, y] = center(rect);
    tab.click(canvas[0] + x, canvas[1] + y).await?;
    let after = state(tab).await?["segmented_demo"].clone();
    check_eq!(
        after["filters"],
        before,
        "disabled filter activation changes no selection"
    );
    check_eq!(
        after["activations"],
        activations,
        "disabled filter activation runs no action"
    );
    Ok(())
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 924, 2.).await?;
    let mut report = json!({"browser":chrome.version});
    let result: Result<()> = async {
        report["clearable"] = clearable(env, &tab, url).await?;
        report["filters"] = filters(env, &tab, url).await?;
        report["page_errors"] = json!(tab.errors());
        check!(
            tab.errors().is_empty(),
            "segmented system-color page errors: {:?}",
            tab.errors()
        );
        Ok(())
    }
    .await;
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["failure_state"] = json!(state(&tab).await.ok());
        report["failure_frame"] = json!(tab.eval_json("window.gallery.export_dom()").await.ok());
        let _ = tab
            .screenshot(&env.artifact("material-segmented-system-colors-failure.png"))
            .await;
    }
    env.write_json("browser-material-segmented-system-colors.json", &report)?;
    result
}
