//! Forced system colors and input qualification for the three date pickers.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    click,
    material_list_corners::{distance, reduced_motion},
    material_time_input::{ax, ax_property, ax_tree, bounds, near, projected, resize, Raster},
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M500", "M501", "M502"];

const MODAL: &str = "date-picker-demo-modal";
const MODAL_OPEN: &str = "date-picker-demo-open";
const MODAL_INPUT: &str = "date-picker-demo-modal-input";
const DOCKED: &str = "docked-date-picker-demo-picker";
const DOCKED_SHOW: &str = "docked-date-picker-demo-show";
const DOCKED_TRIGGER: &str = "docked-date-picker-demo-picker-calendar-trigger";
const RANGE: &str = "date-range-picker-demo-modal";
const RANGE_OPEN: &str = "date-range-picker-demo-open";
const RANGE_START: &str = "2024-02-24";
const RANGE_END: &str = "2024-03-05";

type Rect = [f64; 4];
type Rgb = [u8; 3];

fn focused_highlight(canvas: [u8; 4], fill: [u8; 4], mut ink: [u8; 4]) -> Rgb {
    // The focused destination paints a 10% layer over the selected fill.
    ink[3] = (u16::from(ink[3]) * 26 / 255) as u8;
    let fill = Blend::ByteSpace.over(rgb(canvas), fill);
    Blend::ByteSpace.over(fill, ink)
}

fn part(root: &str, suffix: &str) -> String {
    format!("{root}-{suffix}")
}

fn date_id(root: &str, date: &str) -> String {
    part(root, &format!("day-{date}"))
}

fn center([x, y, w, h]: Rect) -> [f64; 2] {
    [x + w / 2., y + h / 2.]
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn rgba(value: &Value) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).context("measured RGBA color")
}

fn style_color(dom: &Value, id: &str, field: &str) -> Result<[u8; 4]> {
    rgba(&find_node(dom, id)?["style"][field]).with_context(|| format!("{id} style {field}"))
}

fn css_role(css: &Value, pair: &str, role: &str) -> Result<[u8; 4]> {
    let color = if pair == "field" && !css["field"].is_null() {
        &css["field"][role]
    } else {
        let pair = if pair == "field" { "canvas" } else { pair };
        &css["pairs"][pair][role]
    };
    rgba(color).with_context(|| format!("CSS {pair}.{role}"))
}

fn ax_bool_property(node: &Value, key: &str) -> Option<bool> {
    match ax_property(node, key)? {
        Value::Bool(value) => Some(*value),
        Value::String(value) if value == "true" => Some(true),
        Value::String(value) if value == "false" => Some(false),
        _ => None,
    }
}

fn assert_rgb(actual: Rgb, expected: Rgb, tolerance: u16, label: &str) -> Result<()> {
    check!(
        distance(actual, expected) <= tolerance,
        "{label}: actual {actual:?}, expected {expected:?}"
    );
    Ok(())
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-date-pickers-qualification-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn wait_state(tab: &Tab, demo: &str, expression: &str) -> Result<Value> {
    until(tab, &format!("(d => {expression})(s.{demo})")).await?;
    tab.settle().await?;
    Ok(state(tab).await?[demo].clone())
}

async fn open_route(
    tab: &Tab,
    url: &str,
    show: &str,
    demo: &str,
    width: u32,
    height: u32,
) -> Result<()> {
    tab.viewport(width.max(1100), 1444).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, width.max(1100), 1400).await?;
    click(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    focus(tab, show).await?;
    tab.press("Enter").await?;
    wait_state(tab, demo, "d.visible").await?;
    resize(tab, width, height).await?;
    Ok(())
}

async fn focus(tab: &Tab, id: &str) -> Result<()> {
    let target = projected(id);
    tab.wait_for(&format!("{target} !== null")).await?;
    tab.eval(&format!("{target}.focus()")).await?;
    focused_control(tab, id).await
}

async fn focused_control(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await?;
    let target = if id == MODAL_INPUT || id.ends_with("-input") {
        "document.getElementById('surface-text-input')".to_owned()
    } else {
        projected(id)
    };
    tab.wait_for(&format!(
        "{target} !== null && document.activeElement === {target}"
    ))
    .await?;
    tab.settle().await
}

async fn replace_input(tab: &Tab, value: &str) -> Result<()> {
    tab.shortcut("a").await?;
    tab.insert_text(value).await?;
    Ok(())
}

async fn css_palette(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    palette_with_disabled(tab, &appearance).await
}

async fn modal_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "Modal calendar and year browsing keep a typed error provisional until trusted release",
    );
    open_route(tab, url, "date-picker-demo-show", "date_picker", 1100, 880).await?;
    reduced_motion(tab, true).await?;
    focus(tab, MODAL_OPEN).await?;
    tab.press("Enter").await?;
    let opened = wait_state(tab, "date_picker", "d.session?.mode === 'Calendar'").await?;
    focused_control(tab, &date_id(MODAL, "2024-02-28")).await?;
    let calendar_tree = ax_tree(tab).await?;
    let grid = ax(&calendar_tree, "grid", "2024年2月")?;
    let selected = ax(&calendar_tree, "gridcell", "2024年2月28日 星期三")?;
    let unavailable = ax(&calendar_tree, "gridcell", "2024年2月27日 星期二")?;
    check_eq!(
        ax_bool_property(selected, "selected"),
        Some(true),
        "committed date starts as the selected calendar cell"
    );
    check_eq!(
        ax_bool_property(unavailable, "disabled"),
        Some(true),
        "the unavailable date is disabled in Chrome AX"
    );
    capture(env, tab, "modal-calendar").await?;

    click(tab, &part(MODAL, "month")).await?;
    let years = wait_state(tab, "date_picker", "d.session?.mode === 'Year'").await?;
    let month_id = part(MODAL, "month");
    check_eq!(
        state(tab).await?["focused"],
        json!(month_id),
        "pointer selection moves runtime focus to the month control"
    );
    focus(tab, &month_id).await?;
    let year_id = part(MODAL, "year-2024");
    for _ in 0..5 {
        if state(tab).await?["focused"] == year_id {
            break;
        }
        tab.press("Tab").await?;
        tab.settle().await?;
    }
    focused_control(tab, &year_id).await?;
    tab.press("Enter").await?;
    let returned = wait_state(
        tab,
        "date_picker",
        "d.session?.mode === 'Calendar' && d.session?.draft === '2024-02-28'",
    )
    .await?;
    check_eq!(
        returned["committed"],
        json!("2024-02-28"),
        "year browsing does not change the caller's committed date"
    );

    click(tab, &part(MODAL, "mode")).await?;
    wait_state(tab, "date_picker", "d.session?.mode === 'Input'").await?;
    click(tab, MODAL_INPUT).await?;
    focused_control(tab, MODAL_INPUT).await?;
    replace_input(tab, "2024/02/30").await?;
    tab.press("Enter").await?;
    let invalid = wait_state(
        tab,
        "date_picker",
        "d.session?.error === 'InvalidDate' && d.commits === 0",
    )
    .await?;
    let input_tree = ax_tree(tab).await?;
    let textbox = ax(&input_tree, "textbox", "日期")?;
    let invalid_hint = textbox["description"]["value"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    check!(
        invalid_hint.contains("這個日期不存在"),
        "Chrome describes the typed calendar error: {invalid_hint}"
    );
    replace_input(tab, "2024/03/06").await?;
    tab.press("Tab").await?;
    wait_state(
        tab,
        "date_picker",
        "d.session?.error === null && d.session?.draft === '2024-03-06' && d.commits === 0",
    )
    .await?;
    let confirm = part(MODAL, "confirm");
    focus(tab, &confirm).await?;
    let hit = bounds(tab, &confirm).await?;
    let [x, y] = center(hit);
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(canvas[0] + x, canvas[1] + y).await?;
    tab.mouse_down().await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(&confirm)
    ))
    .await?;
    let held = wait_state(tab, "date_picker", "d.session !== null && d.commits === 0").await?;
    check_eq!(
        held["committed"],
        invalid["committed"],
        "mouse down does not commit the corrected typed date"
    );
    tab.mouse_up().await?;
    let accepted = wait_state(
        tab,
        "date_picker",
        "d.session === null && d.committed === '2024-03-06' && d.commits === 1",
    )
    .await?;
    check_eq!(
        state(tab).await?["focused"],
        json!(MODAL_OPEN),
        "pointer commit restores the logical opener focus"
    );

    // A trusted touch cancellation on Cancel leaves the active session intact.
    focus(tab, MODAL_OPEN).await?;
    tab.press("Enter").await?;
    wait_state(tab, "date_picker", "d.session?.mode === 'Calendar'").await?;
    let cancel = part(MODAL, "cancel");
    let cancel_bounds = bounds(tab, &cancel).await?;
    let [cx, cy] = center(cancel_bounds);
    let canvas = tab.canvas_box().await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[{"id":1,"x":canvas[0]+cx,"y":canvas[1]+cy}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(&cancel)
    ))
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    tab.wait_for("JSON.parse(window.gallery.export_dom()).interaction.pressed === null")
        .await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    let canceled = wait_state(
        tab,
        "date_picker",
        "d.session?.mode === 'Calendar' && d.commits === 1 && d.committed === '2024-03-06'",
    )
    .await?;
    tab.press("Escape").await?;
    let dismissed = wait_state(tab, "date_picker", "d.session === null && d.commits === 1").await?;
    Ok(
        json!({"opened":opened,"grid":grid["name"],"selected":selected["name"],
        "year_browse":years["session"],"year_return":returned["session"],
        "invalid":{"state":invalid["session"],"description":invalid_hint},
        "held":held["session"],"accepted":accepted,"touch_cancel":canceled["session"],"dismissed":dismissed}),
    )
}

async fn docked_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[1],
        "Docked date field, calendar and month/year lists use measured system colors",
    );
    open_route(tab, url, DOCKED_SHOW, "docked_date_picker", 1100, 880).await?;
    let palette = css_palette(tab, "dark").await?;
    let canvas = css_role(&palette, "canvas", "background")?;
    let canvas_text = css_role(&palette, "canvas", "foreground")?;
    let highlight = css_role(&palette, "highlight", "background")?;
    let highlight_text = css_role(&palette, "highlight", "foreground")?;
    let gray = rgba(&palette["disabled_text"]["rgba"])?;
    let field_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let field = part(DOCKED, "input");
    check_eq!(
        style_color(&field_dom, &field, "background")?,
        canvas,
        "docked date field uses Canvas"
    );
    check_eq!(
        style_color(&field_dom, &field, "foreground")?,
        canvas_text,
        "docked date field text uses CanvasText"
    );
    check_eq!(
        style_color(&field_dom, &field, "border_color")?,
        canvas_text,
        "docked date field edge uses CanvasText"
    );

    focus(tab, DOCKED_TRIGGER).await?;
    tab.press("Enter").await?;
    let calendar = wait_state(
        tab,
        "docked_date_picker",
        "d.mode === 'Calendar' && d.committed === '2024-02-28'",
    )
    .await?;
    focused_control(tab, &date_id(DOCKED, "2024-02-28")).await?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let selected_face = part(&date_id(DOCKED, "2024-02-28"), "face");
    check_eq!(
        style_color(&dom, &selected_face, "background")?,
        highlight,
        "selected docked date uses Highlight"
    );
    let selected_image = capture(env, tab, "docked-calendar-forced").await?;
    let selected_rect = bounds(tab, &selected_face).await?;
    let selected_colors = selected_image.colors(selected_rect)?;
    check!(
        selected_colors.contains_key(&rgb(highlight_text)),
        "selected docked date raster contains HighlightText"
    );
    assert_rgb(
        selected_image.sample(
            selected_rect[0] + selected_rect[2] / 2.,
            selected_rect[1] + 4.,
        )?,
        focused_highlight(canvas, highlight, highlight_text),
        8,
        "selected date face paints Highlight and focused ink",
    )?;
    let selected_ax = ax(&ax_tree(tab).await?, "gridcell", "2024年2月28日 星期三")?.clone();
    check_eq!(
        ax_bool_property(&selected_ax, "selected"),
        Some(true),
        "Chrome AX names the selected docked date"
    );
    let unavailable_rect = bounds(tab, &date_id(DOCKED, "2024-02-27")).await?;
    check!(
        selected_image
            .colors(unavailable_rect)?
            .contains_key(&rgb(gray)),
        "unavailable docked date raster contains GrayText"
    );

    let month_control = part(DOCKED, "month");
    focus(tab, &month_control).await?;
    tab.press("Enter").await?;
    let month_state = wait_state(tab, "docked_date_picker", "d.mode === 'Month'").await?;
    let month_id = part(DOCKED, "month-02");
    check_eq!(
        state(tab).await?["focused"],
        json!(month_id),
        "opening the Month view focuses the active month"
    );
    focused_control(tab, &month_id).await?;
    let month_tree = ax_tree(tab).await?;
    let month_ax = ax(&month_tree, "button", "2月")?.clone();
    check_eq!(
        ax_bool_property(&month_ax, "pressed"),
        Some(true),
        "February is the active month option"
    );
    let month_row = bounds(tab, &month_id).await?;
    let month_image = capture(env, tab, "docked-month-forced").await?;
    check!(
        month_image
            .colors(month_row)?
            .contains_key(&rgb(canvas_text)),
        "month list raster contains CanvasText"
    );
    check_eq!(
        style_color(
            &tab.eval_json("window.gallery.export_dom()").await?,
            &part(DOCKED, "popup"),
            "background"
        )?,
        canvas,
        "month list popup uses Canvas"
    );
    tab.press("Enter").await?;
    wait_state(tab, "docked_date_picker", "d.mode === 'Calendar'").await?;
    focused_control(tab, &month_control).await?;

    let year_control = part(DOCKED, "year");
    focus(tab, &year_control).await?;
    tab.press("Enter").await?;
    let year_state = wait_state(tab, "docked_date_picker", "d.mode === 'Year'").await?;
    let year_id = part(DOCKED, "year-2024");
    check_eq!(
        state(tab).await?["focused"],
        json!(year_id),
        "opening the Year view focuses the active year"
    );
    focused_control(tab, &year_id).await?;
    let year_ax = ax(&ax_tree(tab).await?, "button", "2024")?.clone();
    check_eq!(
        ax_bool_property(&year_ax, "pressed"),
        Some(true),
        "2024 is the active year option"
    );
    let year_row = bounds(tab, &year_id).await?;
    let year_image = capture(env, tab, "docked-year-forced").await?;
    check!(
        year_image.colors(year_row)?.contains_key(&rgb(canvas_text)),
        "year list raster contains CanvasText"
    );
    let popup = style_color(
        &tab.eval_json("window.gallery.export_dom()").await?,
        &part(DOCKED, "popup"),
        "background",
    )?;
    check_eq!(popup, canvas, "year list popup uses Canvas");
    tab.press("Enter").await?;
    wait_state(tab, "docked_date_picker", "d.mode === 'Calendar'").await?;
    focused_control(tab, &year_control).await?;
    tab.press("Escape").await?;
    let closed = wait_state(
        tab,
        "docked_date_picker",
        "d.mode === null && d.commits === 0",
    )
    .await?;
    focused_control(tab, DOCKED_TRIGGER).await?;
    Ok(
        json!({"palette":palette,"field":field_dom,"calendar":calendar,"selected_ax":selected_ax,
        "month":month_state["mode"],"month_ax":month_ax,"year":year_state["mode"],"year_ax":year_ax,
        "selected_face":selected_face,"selected_face_colors":selected_colors.into_iter().collect::<Vec<_>>(),
        "month_canvas_text_pixels":month_image.colors(month_row)?.get(&rgb(canvas_text)),
        "year_canvas_text_pixels":year_image.colors(year_row)?.get(&rgb(canvas_text)),
        "closed":closed}),
    )
}

async fn compact_docked_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    open_route(tab, url, DOCKED_SHOW, "docked_date_picker", 1100, 880).await?;
    click(tab, "docked-date-picker-demo-theme").await?;
    until(tab, "s.dark").await?;
    click(tab, "docked-date-picker-demo-rtl").await?;
    until(tab, "s.dark && s.docked_date_picker.rtl").await?;
    resize(tab, 320, 720).await?;
    focus(tab, DOCKED_TRIGGER).await?;
    tab.press("Enter").await?;
    wait_state(
        tab,
        "docked_date_picker",
        "d.mode === 'Calendar' && d.commits === 0",
    )
    .await?;
    focused_control(tab, &date_id(DOCKED, "2024-02-28")).await?;
    tab.press("ArrowLeft").await?;
    focused_control(tab, &date_id(DOCKED, "2024-02-29")).await?;
    tab.press("ArrowLeft").await?;
    let edge_id = date_id(DOCKED, "2024-03-02");
    focused_control(tab, &edge_id).await?;
    let edge = bounds(tab, &edge_id).await?;
    let grid_id = part(DOCKED, "grid-scroll");
    let grid = bounds(tab, &grid_id).await?;
    let popup = bounds(tab, &part(DOCKED, "popup")).await?;
    check!(
        edge[2] >= 47.5 && edge[3] >= 47.5
            && edge[0] >= grid[0] - 0.5 && edge[0] + edge[2] <= grid[0] + grid[2] + 0.5
            && edge[1] >= grid[1] - 0.5 && edge[1] + edge[3] <= grid[1] + grid[3] + 0.5
            && edge[1] >= popup[1] - 0.5 && edge[1] + edge[3] <= popup[1] + popup[3] + 0.5,
        "focused edge date keeps its full 48 dp target inside the scroll clip: {edge:?}, {grid:?}, {popup:?}"
    );
    tab.press("ArrowRight").await?;
    focused_control(tab, &date_id(DOCKED, "2024-02-29")).await?;
    wait_state(
        tab,
        "docked_date_picker",
        "d.mode === 'Calendar' && d.committed === '2024-02-28' && d.commits === 0",
    )
    .await?;

    let coordinate = format!(
        "JSON.parse(window.gallery.export_dom()).dom.nodes.find(n => n.stable_id === {}).style.scroll_x",
        js(&grid_id),
    );
    let canvas = tab.canvas_box().await?;
    let grid = bounds(tab, &grid_id).await?;
    let popup = bounds(tab, &part(DOCKED, "popup")).await?;
    let y = canvas[1] + (grid[1].max(popup[1]) + (grid[1] + grid[3]).min(popup[1] + popup[3])) / 2.;
    let left = canvas[0] + grid[0] + grid[2] * 0.25;
    let right = canvas[0] + grid[0] + grid[2] * 0.75;
    tab.mouse_move(right, y).await?;
    tab.wheel(160., 0.).await?;
    tab.wait_for(&format!("{coordinate} >= 15.5")).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.eval("window.dockedTouch = []; for (const kind of ['pointerdown','pointermove','pointerup']) document.addEventListener(kind, e => { if (e.target?.id === 'surface' && e.pointerType === 'touch') window.dockedTouch.push({kind, trusted:e.isTrusted}); }, {capture:true,passive:true})").await?;
    let mut offsets = Vec::new();
    for (start, end, offset) in [(left, right, 0), (right, left, 16)] {
        tab.cdp(
            "Input.dispatchTouchEvent",
            json!({"type":"touchStart","touchPoints":[{"x":start,"y":y,"id":1}]}),
        )
        .await?;
        tab.cdp(
            "Input.dispatchTouchEvent",
            json!({"type":"touchMove","touchPoints":[{"x":end,"y":y,"id":1}]}),
        )
        .await?;
        tab.cdp(
            "Input.dispatchTouchEvent",
            json!({"type":"touchEnd","touchPoints":[]}),
        )
        .await?;
        tab.settle().await?;
        tab.wait_for(&format!("Math.abs({coordinate} - {offset}) < 0.5"))
            .await?;
        offsets.push(tab.eval(&coordinate).await?);
        wait_state(
            tab,
            "docked_date_picker",
            "d.mode === 'Calendar' && d.committed === '2024-02-28' && d.commits === 0",
        )
        .await?;
    }
    let events = tab.eval_json("JSON.stringify(window.dockedTouch)").await?;
    for kind in ["pointerdown", "pointermove", "pointerup"] {
        check!(
            events.as_array().is_some_and(|rows| rows
                .iter()
                .any(|event| event["kind"] == kind && event["trusted"] == true)),
            "trusted touch event {kind}"
        );
    }
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    capture(env, tab, "docked-compact-rtl").await?;
    tab.press("Escape").await?;
    wait_state(
        tab,
        "docked_date_picker",
        "d.mode === null && d.commits === 0",
    )
    .await?;
    until(tab, &format!("s.focused === {}", js(DOCKED_TRIGGER))).await?;
    let trigger = projected(DOCKED_TRIGGER);
    tab.wait_for(&format!(
        "{trigger} !== null && (document.activeElement === {trigger} || document.activeElement?.id === 'surface')"
    ))
    .await?;
    let focus_host = tab
        .eval("document.activeElement?.dataset.surfaceId ?? document.activeElement?.id")
        .await?;
    tab.press("Enter").await?;
    wait_state(
        tab,
        "docked_date_picker",
        "d.mode === 'Calendar' && d.commits === 0",
    )
    .await?;
    tab.press("Escape").await?;
    wait_state(
        tab,
        "docked_date_picker",
        "d.mode === null && d.commits === 0",
    )
    .await?;
    until(tab, &format!("s.focused === {}", js(DOCKED_TRIGGER))).await?;
    Ok(
        json!({"focused_edge":edge,"grid":grid,"popup":popup,"touch_offsets":offsets,
            "touch_events":events,"opener_focus_host":focus_host}),
    )
}

async fn range_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[2],
        "320 dp dark RTL range calendar and inputs retain true system-color edges and the caller range",
    );
    open_route(
        tab,
        url,
        "date-range-picker-demo-show",
        "date_range_picker",
        960,
        880,
    )
    .await?;
    for setting in ["theme", "rtl", "large-text"] {
        click(tab, &format!("date-range-picker-demo-{setting}")).await?;
    }
    resize(tab, 320, 720).await?;
    until(
        tab,
        "s.dark && s.date_range_picker.rtl && s.date_range_picker.text_scale === 2",
    )
    .await?;
    reduced_motion(tab, true).await?;
    focus(tab, RANGE_OPEN).await?;
    tab.press("Enter").await?;
    let opened = wait_state(
        tab,
        "date_range_picker",
        "d.session?.mode === 'Calendar' && d.commits === 0 &&
         d.session?.candidate?.[0] === '2024-02-24' && d.session?.candidate?.[1] === '2024-03-05'",
    )
    .await?;
    check_eq!(
        opened["committed"],
        json!([RANGE_START, RANGE_END]),
        "the full-screen picker opens with the caller's explicit range"
    );
    let palette = css_palette(tab, "dark").await?;
    let canvas = css_role(&palette, "canvas", "background")?;
    let canvas_text = css_role(&palette, "canvas", "foreground")?;
    let highlight = css_role(&palette, "highlight", "background")?;
    let highlight_text = css_role(&palette, "highlight", "foreground")?;
    let field = css_role(&palette, "field", "background")?;
    let field_text = css_role(&palette, "field", "foreground")?;
    let panel = bounds(tab, RANGE).await?;
    check!(
        near(panel[0], 0.) && near(panel[1], 0.) && near(panel[2], 320.) && near(panel[3], 720.),
        "range picker fills the compact viewport: {panel:?}"
    );
    let start = date_id(RANGE, RANGE_START);
    let start_face = part(&start, "face");
    let start_target = bounds(tab, &start).await?;
    check!(
        near(start_target[2], 48.) && near(start_target[3], 48.),
        "RTL endpoint remains a 48 dp target"
    );
    let month = part(RANGE, "month-2024-02");
    let band_id = part(&month, "week-3-band");
    let band = bounds(tab, &band_id).await?;
    let band_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&band_dom, &band_id, "background")?,
        canvas,
        "range band uses Canvas"
    );
    check!(
        highlight[3] < 255,
        "this palette requires the opaque contrast edge"
    );
    check_eq!(
        style_color(&band_dom, &band_id, "border_color")?,
        canvas_text,
        "translucent Highlight uses the opaque CanvasText range edge"
    );
    check_eq!(
        style_color(&band_dom, &start_face, "background")?,
        highlight,
        "range endpoint face uses Highlight"
    );
    let endpoint_image = capture(env, tab, "range-compact-forced-endpoint").await?;
    let endpoint_rect = bounds(tab, &start_face).await?;
    check!(
        endpoint_image
            .colors(endpoint_rect)?
            .contains_key(&rgb(highlight_text)),
        "range endpoint raster contains HighlightText"
    );

    focus(tab, &start).await?;
    focused_control(tab, &start).await?;
    let focus_image = capture(env, tab, "range-compact-forced-focus").await?;
    let start_rect = bounds(tab, &start).await?;
    check!(
        focus_image
            .colors(start_rect)?
            .get(&rgb(canvas_text))
            .copied()
            .unwrap_or(0)
            > 2,
        "focused range endpoint raster includes CanvasText"
    );
    // The endpoint face covers most of this half-width band in RTL.
    let band_probe = [band[0] + 2., band[1] + 5.];
    assert_rgb(
        focus_image.sample(band_probe[0], band_probe[1])?,
        rgb(canvas),
        8,
        "range band interior paints Canvas",
    )?;
    let endpoint_probe = [start_rect[0] + start_rect[2] / 2., start_rect[1] + 10.];
    assert_rgb(
        focus_image.sample(endpoint_probe[0], endpoint_probe[1])?,
        focused_highlight(canvas, highlight, highlight_text),
        8,
        "range endpoint paints Highlight and focused ink",
    )?;
    click(tab, &part(RANGE, "mode")).await?;
    let input_state = wait_state(tab, "date_range_picker", "d.session?.mode === 'Input'").await?;
    check_eq!(
        input_state["session"]["candidate"],
        opened["session"]["candidate"],
        "switching to range input preserves the caller's draft"
    );
    let start_input = part(RANGE, "start-input");
    let end_input = part(RANGE, "end-input");
    let input_dom = tab.eval_json("window.gallery.export_dom()").await?;
    for id in [&start_input, &end_input] {
        check_eq!(
            style_color(&input_dom, id, "background")?,
            field,
            "{id} uses Field"
        );
        check_eq!(
            style_color(&input_dom, id, "foreground")?,
            field_text,
            "{id} uses FieldText"
        );
        check_eq!(
            style_color(&input_dom, id, "border_color")?,
            canvas_text,
            "{id} edge uses CanvasText"
        );
    }
    tab.press("Escape").await?;
    let closed = wait_state(
        tab,
        "date_range_picker",
        "d.session === null && d.commits === 0",
    )
    .await?;
    check_eq!(
        closed["committed"],
        json!([RANGE_START, RANGE_END]),
        "Escape preserves the explicit caller date range"
    );
    Ok(
        json!({"opened":opened,"palette":palette,"panel":panel,"start":start_target,
        "band":band,"band_probe":band_probe,"endpoint_probe":endpoint_probe,
        "focus_pixels":focus_image.colors(start_rect)?.get(&rgb(canvas_text)),
        "input":input_state["session"],"closed":closed}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    let result: Result<()> = async {
        let modal = modal_case(env, &tab, url).await?;
        let docked = docked_case(env, &tab, url).await?;
        let compact_docked = compact_docked_case(env, &tab, url).await?;
        let range = range_case(env, &tab, url).await?;
        check!(tab.errors().is_empty(), "Date Picker page errors: {:?}", tab.errors());
        env.write_json("browser-material-date-pickers-qualification.json", &json!({"browser":chrome.version,"modal":modal,"docked":docked,"compact_docked":compact_docked,"range":range,"errors":tab.errors()}))?;
        Ok(())
    }.await;
    if let Err(error) = &result {
        let _ = env.write_json("material-date-pickers-qualification-failure.json", &json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),"dom":tab.eval_json("window.gallery.export_dom()").await.ok()}));
        let _ = tab
            .screenshot(&env.artifact("material-date-pickers-qualification-failure.png"))
            .await;
    }
    result
}
