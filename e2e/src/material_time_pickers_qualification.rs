//! Time picker system colors on the real Chrome WebGPU host.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, focus_projected, focused, projected, resize,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    material_web_contrast_png::{CanvasPng, Rgb},
    state, until,
};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M503", "M504", "M505"];

const INPUT_SHOW: &str = "time-input-demo-show";
const INPUT_BASELINE_SHOW: &str = "time-input-baseline-demo-show";
const INPUT_OPEN: &str = "time-input-demo-modal-open";
const INPUT: &str = "time-input-modal";
const DIAL_SHOW: &str = "time-dial-demo-show";
const DIAL_OPEN: &str = "time-dial-demo-open";
const DIAL: &str = "time-dial";
const SCROLL_SHOW: &str = "show-time-scroll-demo";
const SCROLL_OPEN: &str = "time-scroll-demo-open";
const SCROLL: &str = "time-scroll-modal";
const HOUR_WHEEL: &str = "time-scroll-modal-hour-wheel";
const MINUTE_WHEEL: &str = "time-scroll-modal-minute-wheel";

fn color(value: &Value) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).context("measured color bytes")
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn over(base: Rgb, foreground: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(base, foreground)
}

fn face_sample(image: &CanvasPng, rect: [f64; 4]) -> Result<Rgb> {
    // Sample a side band inside the rounded face, away from the centered label.
    image.sample(rect[0] + rect[2] * 0.15, rect[1] + rect[3] * 0.5)
}

fn css_role(palette: &Value, pair: &str, part: &str) -> Result<[u8; 4]> {
    let value = match pair {
        "canvas" | "button" | "highlight" => &palette["pairs"][pair][part],
        "field" if palette["field"].is_null() => &palette["pairs"]["canvas"][part],
        "field" => &palette["field"][part],
        "gray" => &palette["disabled_text"]["rgba"],
        _ => anyhow::bail!("unknown CSS role pair {pair}"),
    };
    color(value).with_context(|| format!("CSS {pair}.{part}"))
}

fn node_color(dom: &Value, id: &str, field: &str) -> Result<[u8; 4]> {
    let node = find_node(dom, id)?;
    let value = if field == "focus_color" {
        &node["focus_color"]
    } else if !node["style"][field].is_null() {
        &node["style"][field]
    } else if field == "foreground" {
        let child = node["first_child"]
            .as_u64()
            .context("colored component has a first child")?;
        &dom["dom"]["nodes"][child as usize]["style"][field]
    } else {
        &node["style"][field]
    };
    color(value).with_context(|| format!("{id} {field}"))
}

fn caption_ink(dom: &Value, id: &str) -> Result<[u8; 4]> {
    let mut node = find_node(dom, id)?;
    let nodes = &dom["dom"]["nodes"];
    while node["role"] != "Text" {
        let child = node["first_child"]
            .as_u64()
            .with_context(|| format!("{id} caption"))?;
        node = &nodes[child as usize];
    }
    color(&node["style"]["foreground"]).with_context(|| format!("{id} caption ink"))
}

fn css_contrast(a: Rgb, b: Rgb) -> f64 {
    fn luminance(color: Rgb) -> f64 {
        let [r, g, b] = color.map(|channel| {
            let value = f64::from(channel) / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn expected_focus(
    canvas_text: [u8; 4],
    face_background: [u8; 4],
    face_foreground: [u8; 4],
) -> [u8; 4] {
    let needs_edge = canvas_text[3] != 255
        || face_background[3] != 255
        || css_contrast(rgb(canvas_text), rgb(face_background)) < 3.;
    if needs_edge {
        face_foreground
    } else {
        canvas_text
    }
}

async fn force(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    palette_with_disabled(tab, &appearance).await
}

async fn media_full(tab: &Tab, forced: bool, scheme: &str, reduce: bool) -> Result<()> {
    let forced = if forced { "active" } else { "none" };
    let motion = if reduce { "reduce" } else { "no-preference" };
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[
            {"name":"forced-colors","value":forced},
            {"name":"prefers-contrast","value":"no-preference"},
            {"name":"prefers-reduced-motion","value":motion},
            {"name":"prefers-color-scheme","value":scheme}
        ]}),
    )
    .await?;
    tab.wait_for(&format!(
        "matchMedia('(forced-colors: {forced})').matches &&
         matchMedia('(prefers-reduced-motion: {motion})').matches &&
         matchMedia('(prefers-color-scheme: {scheme})').matches"
    ))
    .await?;
    tab.settle().await?;
    Ok(())
}

async fn ready(tab: &Tab, key: &str, predicate: &str) -> Result<Value> {
    until(tab, &format!("(d => {predicate})(s.{key})")).await?;
    tab.settle().await?;
    Ok(state(tab).await?[key].clone())
}

async fn open_page(tab: &Tab, url: &str, width: u32, height: u32, show: &str) -> Result<()> {
    tab.viewport(960, 1444).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1400).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, show).await?;
    resize(tab, width, height).await?;
    Ok(())
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<CanvasPng> {
    CanvasPng::capture_file(
        env,
        tab,
        &format!("browser-material-time-pickers-{name}.png"),
        2.,
    )
    .await
}

async fn expect_style(tab: &Tab, id: &str, field: &str, expected: [u8; 4]) -> Result<()> {
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_color(&dom, id, field)?,
        expected,
        format!("{id} uses its measured {field} CSS role")
    );
    Ok(())
}

async fn checked(tab: &Tab, id: &str, expected: bool) -> Result<String> {
    let name = tab
        .eval_str(&format!("{}?.getAttribute('aria-label')", projected(id)))
        .await?;
    let tree = ax_tree(tab).await?;
    let item = ax(&tree, "radio", &name)?;
    check_eq!(
        ax_property(item, "checked"),
        Some(&json!(expected.to_string())),
        format!("Chrome exposes the checked state of {id}")
    );
    Ok(name)
}

async fn input_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "Baseline and Expressive Input use measured system fields, error ink, and period state",
    );
    open_page(tab, url, 960, 820, INPUT_BASELINE_SHOW).await?;
    let baseline = ready(tab, "time_input", "d.visible && d.variant === 'Baseline'").await?;
    let palette = force(tab, "light").await?;
    activate(tab, INPUT_OPEN).await?;
    ready(
        tab,
        "time_input",
        "d.modal !== null && d.format === 'TwelveHour'",
    )
    .await?;
    let hour = format!("{INPUT}-hour-input");
    let minute = format!("{INPUT}-minute-input");
    focused(tab, &hour).await?;

    let canvas = css_role(&palette, "canvas", "background")?;
    let canvas_text = css_role(&palette, "canvas", "foreground")?;
    let field = css_role(&palette, "field", "background")?;
    let field_text = css_role(&palette, "field", "foreground")?;
    let highlight = css_role(&palette, "highlight", "background")?;
    let highlight_text = css_role(&palette, "highlight", "foreground")?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    for id in [&hour, &minute] {
        check_eq!(
            node_color(&dom, id, "background")?,
            field,
            format!("{id} uses Field")
        );
        check_eq!(
            node_color(&dom, id, "foreground")?,
            field_text,
            format!("{id} uses FieldText")
        );
        check_eq!(
            node_color(&dom, id, "border_color")?,
            canvas_text,
            format!("{id} edge uses CanvasText")
        );
        check_eq!(
            node_color(&dom, id, "focus_color")?,
            expected_focus(canvas_text, field, field_text),
            format!("{id} focus uses the measured system edge role")
        );
    }
    let period = format!("{INPUT}-am");
    let pm = format!("{INPUT}-pm");
    let am_paint = format!("{period}-paint");
    let pm_paint = format!("{pm}-paint");
    check_eq!(
        node_color(&dom, &am_paint, "background")?,
        highlight,
        "selected AM uses Highlight"
    );
    check_eq!(
        caption_ink(&dom, &am_paint)?,
        highlight_text,
        "selected AM uses HighlightText"
    );
    check_eq!(
        node_color(&dom, &pm_paint, "background")?,
        css_role(&palette, "button", "background")?,
        "unselected PM uses ButtonFace"
    );
    check_eq!(
        caption_ink(&dom, &pm_paint)?,
        css_role(&palette, "button", "foreground")?,
        "unselected PM uses ButtonText"
    );
    let am_name = checked(tab, &period, true).await?;
    checked(tab, &pm, false).await?;

    let image = capture(env, tab, "input-baseline-forced").await?;
    let panel = bounds(tab, INPUT).await?;
    let actual_canvas = image.sample(panel[0] + 4., panel[1] + panel[3] / 2.)?;
    check_eq!(
        actual_canvas,
        rgb(canvas),
        "Canvas pixels match the measured CSS Canvas"
    );
    let field_bounds = bounds(tab, &hour).await?;
    let field_pixel = image.sample(field_bounds[0] + field_bounds[2] - 5., field_bounds[1] + 6.)?;
    check_eq!(
        field_pixel,
        over(actual_canvas, field),
        "Baseline editor paints Field"
    );
    let period_bounds = bounds(tab, &am_paint).await?;
    check_eq!(
        image.sample(
            period_bounds[0] + period_bounds[2] - 6.,
            period_bounds[1] + 6.
        )?,
        over(actual_canvas, highlight),
        "selected AM paints Highlight"
    );

    focus_projected(tab, &minute).await?;
    focused(tab, &minute).await?;
    tab.shortcut("a").await?;
    tab.insert_text("60").await?;
    ready(tab, "time_input", "d.modal.raw_minute === '60'").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "time_input",
        "d.modal.minute_error === 'OutOfRange' && d.modal.candidate === null && d.modal_commits === 0",
    )
    .await?;
    let helper = format!("{INPUT}-minute-error");
    let indicator = format!("{helper}-indicator");
    expect_style(tab, &helper, "foreground", canvas_text).await?;
    expect_style(tab, &indicator, "border_color", canvas_text).await?;
    let error_image = capture(env, tab, "input-baseline-error-forced").await?;
    let indicator_rect = bounds(tab, &indicator).await?;
    check!(
        error_image.count_color(indicator_rect, rgb(canvas_text))? > 0,
        "the actual error indicator paints CanvasText pixels"
    );
    check_eq!(
        state(tab).await?["time_input"]["modal_committed"],
        json!("09:07"),
        "invalid forced-color input does not commit"
    );
    activate(tab, &format!("{INPUT}-cancel")).await?;
    ready(tab, "time_input", "d.modal === null").await?;
    activate(tab, "time-input-demo-format").await?;
    ready(tab, "time_input", "d.format === 'TwentyFourHour'").await?;
    activate(tab, INPUT_OPEN).await?;
    ready(
        tab,
        "time_input",
        "d.modal !== null && d.format === 'TwentyFourHour'",
    )
    .await?;
    check_eq!(
        tab.eval(&format!(
            "{} === null",
            projected(&format!("{INPUT}-period"))
        ))
        .await?,
        json!(true),
        "24-hour Baseline Input has no period group"
    );
    activate(tab, &format!("{INPUT}-cancel")).await?;

    open_page(tab, url, 960, 820, INPUT_SHOW).await?;
    let expressive = ready(tab, "time_input", "d.visible && d.modal === null").await?;
    let expressive_palette = force(tab, "light").await?;
    let expressive_hour = "time-input-inline-hour-input";
    let inline_present = tab
        .eval(&format!("{} !== null", projected(expressive_hour)))
        .await?;
    check_eq!(
        inline_present,
        json!(true),
        "Expressive Input exposes the inline editor before modal open"
    );
    let expressive_field = css_role(&expressive_palette, "field", "background")?;
    let expressive_canvas = css_role(&expressive_palette, "canvas", "background")?;
    expect_style(tab, expressive_hour, "background", expressive_field).await?;
    let expressive_image = capture(env, tab, "input-expressive-forced").await?;
    let inline_bounds = bounds(tab, expressive_hour).await?;
    check_eq!(
        expressive_image.sample(
            inline_bounds[0] + inline_bounds[2] - 5.,
            inline_bounds[1] + 6.
        )?,
        over(rgb(expressive_canvas), expressive_field),
        "Expressive inline editor paints the measured Field fill"
    );
    activate(tab, INPUT_OPEN).await?;
    ready(
        tab,
        "time_input",
        "d.modal !== null && d.format === 'TwelveHour'",
    )
    .await?;
    let expressive_modal_hour = format!("{INPUT}-hour-input");
    focused(tab, &expressive_modal_hour).await?;
    expect_style(
        tab,
        &expressive_modal_hour,
        "background",
        css_role(&expressive_palette, "field", "background")?,
    )
    .await?;
    expect_style(
        tab,
        &expressive_modal_hour,
        "foreground",
        css_role(&expressive_palette, "field", "foreground")?,
    )
    .await?;
    let inline_present = tab
        .eval(&format!("{} !== null", projected(expressive_hour)))
        .await?;
    check_eq!(
        inline_present,
        json!(false),
        "the modal focus scope hides the inline editor from browser accessibility"
    );
    activate(tab, &format!("{INPUT}-cancel")).await?;
    Ok(
        json!({"baseline":baseline,"expressive":expressive,"palette":palette,
        "period_name":am_name,"baseline_canvas_pixel":actual_canvas,"baseline_field_pixel":field_pixel,
        "error_indicator":indicator_rect,"expressive_inline_pixel":inline_bounds,
        "captures":["browser-material-time-pickers-input-baseline-forced.png",
        "browser-material-time-pickers-input-baseline-error-forced.png",
        "browser-material-time-pickers-input-expressive-forced.png"]}),
    )
}

async fn dial_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[1],
        "Dial face, selected value, and AM state paint measured CSS system colors",
    );
    open_page(tab, url, 960, 820, DIAL_SHOW).await?;
    let initial = ready(tab, "time_dial", "d.visible && d.draft === null").await?;
    let palette = force(tab, "dark").await?;
    activate(tab, DIAL_OPEN).await?;
    let draft = ready(
        tab,
        "time_dial",
        "d.draft?.mode === 'Dial' && d.draft.stage === 'Hour'",
    )
    .await?;
    let hour = "time-dial-hour-selector";
    let minute = "time-dial-minute-selector";
    focused(tab, hour).await?;
    let canvas = css_role(&palette, "canvas", "background")?;
    let canvas_text = css_role(&palette, "canvas", "foreground")?;
    let field = css_role(&palette, "field", "background")?;
    let field_text = css_role(&palette, "field", "foreground")?;
    let highlight = css_role(&palette, "highlight", "background")?;
    let highlight_text = css_role(&palette, "highlight", "foreground")?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_color(&dom, "time-dial-dial-face", "background")?,
        canvas,
        "dial face uses Canvas"
    );
    check_eq!(
        node_color(&dom, "time-dial-dial-face", "border_color")?,
        canvas_text,
        "dial face edge uses CanvasText"
    );
    check_eq!(
        node_color(&dom, hour, "background")?,
        highlight,
        "active Hour selector uses Highlight"
    );
    check_eq!(
        caption_ink(&dom, hour)?,
        highlight_text,
        "active Hour selector uses HighlightText"
    );
    check_eq!(
        node_color(&dom, minute, "background")?,
        field,
        "inactive Minute selector uses Field"
    );
    check_eq!(
        caption_ink(&dom, minute)?,
        field_text,
        "inactive Minute selector uses FieldText"
    );
    check_eq!(
        node_color(&dom, hour, "border_color")?,
        canvas_text,
        "active dial edge uses CanvasText"
    );
    check_eq!(
        node_color(&dom, hour, "focus_color")?,
        expected_focus(canvas_text, highlight, highlight_text),
        "dial focus follows the measured system edge rule"
    );

    let am = "time-dial-am";
    let pm = "time-dial-pm";
    check_eq!(
        node_color(&dom, am, "background")?,
        highlight,
        "selected AM uses Highlight"
    );
    check_eq!(
        caption_ink(&dom, am)?,
        highlight_text,
        "selected AM uses HighlightText"
    );
    check_eq!(
        node_color(&dom, pm, "background")?,
        css_role(&palette, "button", "background")?,
        "unselected PM uses ButtonFace"
    );
    check_eq!(
        caption_ink(&dom, pm)?,
        css_role(&palette, "button", "foreground")?,
        "unselected PM uses ButtonText"
    );
    let am_name = checked(tab, am, true).await?;
    checked(tab, pm, false).await?;
    checked(tab, "time-dial-dial-hour-9", true).await?;

    let image = capture(env, tab, "dial-dark-forced").await?;
    let panel = bounds(tab, DIAL).await?;
    let actual_canvas = image.sample(panel[0] + 4., panel[1] + panel[3] / 2.)?;
    check_eq!(
        actual_canvas,
        rgb(canvas),
        "Dial capture contains measured Canvas pixels"
    );
    let hour_rect = bounds(tab, hour).await?;
    let mut hour_focus_layer = highlight_text;
    hour_focus_layer[3] = 26;
    check_eq!(
        face_sample(&image, hour_rect)?,
        over(over(actual_canvas, highlight), hour_focus_layer),
        "focused Hour paints the selected Highlight face with its focus layer"
    );
    let minute_rect = bounds(tab, minute).await?;
    check_eq!(
        face_sample(&image, minute_rect)?,
        over(actual_canvas, field),
        "inactive Minute paints Field"
    );
    let am_rect = bounds(tab, am).await?;
    check_eq!(
        face_sample(&image, am_rect)?,
        over(actual_canvas, highlight),
        "selected AM paints Highlight"
    );

    activate(tab, "time-dial-cancel").await?;
    ready(tab, "time_dial", "d.draft === null").await?;
    activate(tab, "time-dial-demo-format").await?;
    ready(tab, "time_dial", "d.clock === 'TwentyFourHour'").await?;
    activate(tab, DIAL_OPEN).await?;
    let twenty_four = ready(
        tab,
        "time_dial",
        "d.draft?.mode === 'Dial' && d.clock === 'TwentyFourHour'",
    )
    .await?;
    check_eq!(
        tab.eval(&format!("{} === null", projected("time-dial-period")))
            .await?,
        json!(true),
        "24-hour Dial omits the period group"
    );
    checked(tab, "time-dial-dial-hour-9", true).await?;
    activate(tab, "time-dial-cancel").await?;
    Ok(
        json!({"initial":initial,"draft":draft,"palette":palette,"am_name":am_name,
        "canvas_pixel":actual_canvas,"hour_rect":hour_rect,"minute_rect":minute_rect,
        "twenty_four_hour":twenty_four,"capture":"browser-material-time-pickers-dial-dark-forced.png"}),
    )
}

async fn scroll_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[2],
        "Compact dark RTL Scroll keeps system-color lanes and snaps a trusted wheel draft",
    );
    open_page(tab, url, 960, 820, SCROLL_SHOW).await?;
    for setting in ["theme", "direction", "scale"] {
        activate(tab, &format!("time-scroll-demo-{setting}")).await?;
    }
    until(
        tab,
        "s.dark && s.time_scroll.rtl && s.time_scroll.text_scale === 2",
    )
    .await?;
    resize(tab, 320, 760).await?;
    let initial = ready(tab, "time_scroll", "d.visible && d.modal === null").await?;
    let palette = force(tab, "dark").await?;
    activate(tab, SCROLL_OPEN).await?;
    let modal = ready(
        tab,
        "time_scroll",
        "d.modal?.mode === 'Scroll' && d.modal.fits && d.modal.candidate === '09:07'",
    )
    .await?;
    focused(tab, HOUR_WHEEL).await?;

    let canvas = css_role(&palette, "canvas", "background")?;
    let canvas_text = css_role(&palette, "canvas", "foreground")?;
    let highlight = css_role(&palette, "highlight", "background")?;
    let highlight_text = css_role(&palette, "highlight", "foreground")?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    for id in [HOUR_WHEEL, MINUTE_WHEEL] {
        check_eq!(
            node_color(&dom, id, "background")?,
            canvas,
            format!("{id} uses Canvas")
        );
        check_eq!(
            node_color(&dom, id, "border_color")?,
            canvas_text,
            format!("{id} edge uses CanvasText")
        );
    }
    let lane = "time-scroll-modal-hour-wheel-lane";
    check_eq!(
        node_color(&dom, lane, "background")?,
        highlight,
        "selected wheel lane uses Highlight"
    );

    let image = capture(env, tab, "scroll-compact-dark-rtl-forced").await?;
    let panel = bounds(tab, SCROLL).await?;
    let actual_canvas = image.sample(panel[0] + 4., panel[1] + panel[3] / 2.)?;
    check_eq!(
        actual_canvas,
        rgb(canvas),
        "compact capture contains measured Canvas pixels"
    );
    let wheel_rect = bounds(tab, HOUR_WHEEL).await?;
    let row = wheel_rect[3] / 3.;
    let wheel_blank_point = [wheel_rect[0] + 12., wheel_rect[1] + row / 2.];
    let mut wheel_focus_layer = canvas_text;
    wheel_focus_layer[3] = 26;
    let focused_canvas = over(rgb(canvas), wheel_focus_layer);
    check_eq!(
        image.sample(wheel_blank_point[0], wheel_blank_point[1])?,
        focused_canvas,
        "focused wheel blank area paints Canvas with the focus state layer"
    );
    let minute_rect = bounds(tab, MINUTE_WHEEL).await?;
    let minute_blank_point = [minute_rect[0] + 12., minute_rect[1] + minute_rect[3] / 6.];
    check_eq!(
        image.sample(minute_blank_point[0], minute_blank_point[1])?,
        rgb(canvas),
        "unfocused wheel blank area paints Canvas"
    );
    let lane_rect = bounds(tab, lane).await?;
    let lane_point = [
        lane_rect[0] + lane_rect[2] - 5.,
        lane_rect[1] + lane_rect[3] / 2.,
    ];
    let lane_background = over(focused_canvas, highlight);
    check_eq!(
        image.sample(lane_point[0], lane_point[1])?,
        lane_background,
        "the selected lane composites Highlight over the focused wheel"
    );
    check!(
        image.count_color(lane_rect, over(lane_background, highlight_text))? > 0,
        "the selected wheel label paints measured HighlightText pixels"
    );

    media_full(tab, true, "dark", false).await?;
    let reduced_before = tab
        .eval("matchMedia('(prefers-reduced-motion: reduce)').matches")
        .await?;
    check_eq!(
        reduced_before,
        json!(false),
        "wheel begins with motion enabled"
    );
    super::material_time_scroll::freeze(tab).await?;
    tab.eval(
        "(() => { window.timeQualificationWheels = [];
          document.getElementById('surface').addEventListener('wheel', event => {
            window.timeQualificationWheels.push({trusted:event.isTrusted, x:event.clientX, y:event.clientY, dy:event.deltaY});
          }, {capture:true,passive:true}); })()",
    )
    .await?;
    super::material_time_scroll::wheel_by_rows(tab, HOUR_WHEEL, 1.1).await?;
    let preview = ready(
        tab,
        "time_scroll",
        "d.modal.hour.preview === 10 && d.modal.hour.accepted === 9 && !d.modal.hour.settling && d.modal.candidate === '09:07' && d.commits === 0",
    )
    .await?;
    media_full(tab, true, "dark", true).await?;
    super::material_time_scroll::advance(tab, 112).await?;
    let snapped = ready(
        tab,
        "time_scroll",
        "d.modal.hour.preview === null && !d.modal.hour.settling && d.modal.hour.accepted === 10 && d.modal.candidate === '10:07' && d.saved === '09:07' && d.commits === 0",
    )
    .await?;
    let wheel_events = tab.eval("window.timeQualificationWheels").await?;
    check!(
        wheel_events
            .as_array()
            .is_some_and(|events| events.iter().any(|event| event["trusted"] == true
                && event["dy"].as_f64().is_some_and(|delta| delta > 0.))),
        "the wheel draft follows a trusted browser wheel event"
    );
    let forced_rect = bounds(tab, SCROLL).await?;
    media_full(tab, false, "dark", true).await?;
    contrast(tab, "normal").await?;
    let restored = ready(
        tab,
        "time_scroll",
        "d.modal.hour.accepted === 10 && d.modal.candidate === '10:07' && d.saved === '09:07' && d.commits === 0",
    )
    .await?;
    let normal_rect = bounds(tab, SCROLL).await?;
    check_eq!(
        forced_rect,
        normal_rect,
        "normal palette restoration keeps the same modal geometry"
    );
    let normal_image = capture(env, tab, "scroll-compact-dark-rtl-restored").await?;
    check_eq!(
        image.dimensions(),
        normal_image.dimensions(),
        "same 320 dp Canvas is captured after restoration"
    );
    activate(tab, "time-scroll-modal-confirm").await?;
    let committed = ready(
        tab,
        "time_scroll",
        "d.modal === null && d.saved === '10:07' && d.commits === 1 && d.inline_commits === 0",
    )
    .await?;
    Ok(
        json!({"initial":initial,"modal":modal,"palette":palette,"wheel_rect":wheel_rect,
        "wheel_blank_point":wheel_blank_point,"lane_rect":lane_rect,"wheel_preview":preview,"snapped":snapped,
        "trusted_wheels":wheel_events,"restored":restored,"committed":committed,
        "capture":"browser-material-time-pickers-scroll-compact-dark-rtl-forced.png"}),
    )
}

async fn journey(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let input_tab = chrome.page(960, 864, 2.).await?;
    let input = input_case(env, &input_tab, url).await?;
    check!(
        input_tab.errors().is_empty(),
        "Time Input browser errors: {:?}",
        input_tab.errors()
    );

    let dial_tab = chrome.page(960, 864, 2.).await?;
    let dial = dial_case(env, &dial_tab, url).await?;
    check!(
        dial_tab.errors().is_empty(),
        "Time Dial browser errors: {:?}",
        dial_tab.errors()
    );

    let scroll_tab = chrome.page(960, 864, 2.).await?;
    let scroll = scroll_case(env, &scroll_tab, url).await;
    if let Err(error) = &scroll {
        let _ = env.write_json(
            "browser-material-time-pickers-wheel-failure.json",
            &json!({"error":format!("{error:#}"),"state":state(&scroll_tab).await.ok(),
                "wheel_events":scroll_tab.eval("window.timeQualificationWheels ?? []").await.ok()}),
        );
    }
    let scroll = scroll?;
    check!(
        scroll_tab.errors().is_empty(),
        "Time Scroll browser errors: {:?}",
        scroll_tab.errors()
    );
    env.write_json(
        "browser-material-time-pickers-qualification.json",
        &json!({"browser":chrome.version,"input":input,"dial":dial,"scroll":scroll,
            "errors":{"input":input_tab.errors(),"dial":dial_tab.errors(),"scroll":scroll_tab.errors()}}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let result = journey(env, chrome, url).await;
    if let Err(error) = &result {
        let tab = chrome.page(960, 864, 2.).await?;
        let _ = env.write_json(
            "browser-material-time-pickers-qualification-failure.json",
            &json!({"error":format!("{error:#}"),"errors":tab.errors()}),
        );
    }
    result
}
