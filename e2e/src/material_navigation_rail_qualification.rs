//! Navigation Rail qualification through real Chrome and WebGPU.

use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::time::Duration;

use super::{
    click,
    material_list_corners::{freeze, reduced_motion, tick},
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, focus_projected, focused, resize,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    material_web_contrast_png::{intersection, CanvasPng, Rgb},
    point, state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M512", "M513", "M514"];

const INLINE: &str = "wide_navigation_rail";
const MODAL: &str = "modal_wide_navigation_rail";
const RAIL: &str = "wide-rail";
const TOGGLE: &str = "wide-rail-toggle";
const OPEN: &str = "modal-wide-rail-open";
const PANEL: &str = "modal-wide-rail";
const CLOSE: &str = "modal-wide-rail-close";
const NAV: &str = "modal-wide-rail-navigation";
const ARCHIVE: &str = "modal-wide-rail-archive";
const INBOX: &str = "modal-wide-rail-inbox";

type Rgba = [u8; 4];

fn rgba(value: &Value) -> Result<Rgba> {
    serde_json::from_value(value.clone()).context("measured RGBA color")
}

fn rgb([r, g, b, _]: Rgba) -> Rgb {
    [r, g, b]
}

fn element(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

fn node<'a>(dom: &'a Value, id: &str) -> Result<&'a Value> {
    find_node(dom, id).with_context(|| format!("rail DOM node {id}"))
}

fn style_color(dom: &Value, id: &str, field: &str) -> Result<Rgba> {
    rgba(&node(dom, id)?["style"][field]).with_context(|| format!("{id} {field}"))
}

fn text_child<'a>(dom: &'a Value, id: &str) -> Result<&'a Value> {
    let nodes = dom["dom"]["nodes"]
        .as_array()
        .context("exported DOM nodes")?;
    let root = nodes
        .iter()
        .position(|entry| entry["stable_id"] == id)
        .with_context(|| format!("missing rail item {id}"))?;
    for entry in nodes.iter().filter(|entry| entry["role"] == "Text") {
        let mut ancestor = entry["parent"].as_u64();
        while let Some(index) = ancestor {
            if index as usize == root {
                return Ok(entry);
            }
            ancestor = nodes
                .get(index as usize)
                .and_then(|node| node["parent"].as_u64());
        }
    }
    anyhow::bail!("missing label under {id}")
}

async fn data(tab: &Tab, family: &str) -> Result<Value> {
    Ok(state(tab).await?[family].clone())
}

async fn ready(tab: &Tab, family: &str, predicate: &str) -> Result<()> {
    until(tab, &format!("(r => {predicate})(s[{}])", js(family))).await?;
    tab.settle().await
}

async fn endpoint(tab: &Tab, open: bool) -> Result<()> {
    ready(
        tab,
        MODAL,
        &format!(
            "r.open === {open} && !r.settling && !r.swipe_settling && r.swipe === null && r.slide === {} && r.scrim === {}",
            u8::from(open),
            u8::from(open)
        ),
    )
    .await
}

async fn viewport(tab: &Tab, width: u32, height: u32, scale: u32) -> Result<()> {
    tab.cdp(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":width,"height":height+44,"deviceScaleFactor":scale,"mobile":false}),
    )
    .await?;
    tab.wait_for(&format!(
        "(() => {{ const c=document.querySelector('canvas'); const v=JSON.parse(window.gallery.export_dom()).layout?.viewport;
          return c.width==={pw} && c.height==={ph} && v?.width==={width} && v.height==={height}; }})()",
        pw = width * scale,
        ph = height * scale,
    ))
    .await?;
    tab.settle().await
}

async fn reveal(tab: &Tab, id: &str) -> Result<()> {
    let p = point(tab, id).await?;
    if p.b[1] < 8. || p.b[1] + p.b[3] > p.canvas[3] - 8. {
        let scale = tab.eval("devicePixelRatio").await?.as_f64().unwrap_or(1.);
        tab.mouse_move(p.canvas[0] + 10., p.canvas[1] + 26.).await?;
        tab.wheel(0., (p.b[1] - 32.) * scale).await?;
    }
    tab.wait_for(&format!(
        "(() => {{ const [x,y,w,h]=window.gallery.control_bounds({}); const c=document.querySelector('canvas').getBoundingClientRect();
        return w>0 && h>0 && x>=-1 && y>=-1 && x+w<=c.width+1 && y+h<=c.height+1; }})()",
        js(id)
    ))
    .await?;
    tab.settle().await
}

async fn select_section(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1856).await?;
    reveal(tab, "section-1").await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    viewport(tab, 960, 1856, 2).await
}

async fn mode(tab: &Tab, family: &str, control: &str, predicate: &str) -> Result<()> {
    let id = match control {
        "theme" => "theme".to_owned(),
        "rtl" => {
            if family == INLINE {
                "wide-rail-direction".to_owned()
            } else {
                "modal-wide-rail-direction".to_owned()
            }
        }
        "scale" => {
            if family == INLINE {
                "wide-rail-scale".to_owned()
            } else {
                "modal-wide-rail-scale".to_owned()
            }
        }
        "retain" => "modal-wide-rail-retain".to_owned(),
        _ => anyhow::bail!("unknown rail control {control}"),
    };
    reveal(tab, &id).await?;
    click(tab, &id).await?;
    if control == "theme" {
        until(tab, predicate).await?;
        tab.settle().await
    } else {
        ready(tab, family, predicate).await
    }
}

async fn forced_palette(tab: &Tab, scheme: &str) -> Result<(Value, Value)> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    let palette = palette_with_disabled(tab, &appearance).await?;
    Ok((appearance, palette))
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<CanvasPng> {
    capture_scale(env, tab, name, 2.).await
}

async fn capture_scale(env: &Env, tab: &Tab, name: &str, scale: f64) -> Result<CanvasPng> {
    CanvasPng::capture_file(
        env,
        tab,
        &format!("material-navigation-rail-qualification-{name}.png"),
        scale,
    )
    .await
}

async fn highlight_pixels(
    tab: &Tab,
    image: &CanvasPng,
    id: &str,
    canvas: Rgba,
    highlight: Rgba,
) -> Result<([f64; 4], Rgb, usize)> {
    let rect = bounds(tab, id).await?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let viewport = &dom["layout"]["viewport"];
    let visible = intersection(
        rect,
        [
            viewport["x"].as_f64().context("viewport x")?,
            viewport["y"].as_f64().context("viewport y")?,
            viewport["width"].as_f64().context("viewport width")?,
            viewport["height"].as_f64().context("viewport height")?,
        ],
    );
    check!(
        visible[2] > 0. && visible[3] > 0.,
        "{id} intersects the visible viewport"
    );
    let expected = Blend::ByteSpace.over(rgb(canvas), highlight);
    let count = image.count_color(visible, expected)?;
    check!(
        count >= 32,
        "{id} paints Highlight over Canvas: {count} pixels"
    );
    Ok((visible, expected, count))
}

async fn system_item(
    env: &Env,
    tab: &Tab,
    item: &str,
    selected: bool,
    collapsed: bool,
    palette: &Value,
    capture_name: &str,
) -> Result<Value> {
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let canvas = rgba(&palette["pairs"]["canvas"]["background"])?;
    let canvas_text = rgba(&palette["pairs"]["canvas"]["foreground"])?;
    let highlight = rgba(&palette["pairs"]["highlight"]["background"])?;
    let highlight_text = rgba(&palette["pairs"]["highlight"]["foreground"])?;
    let gray = rgba(&palette["disabled_text"]["rgba"])?;
    let indicator = format!("{item}-indicator");
    let fill = format!("{indicator}-fill");
    let expected_fill = if selected { highlight } else { [0, 0, 0, 0] };
    check_eq!(
        style_color(&dom, &fill, "background")?,
        expected_fill,
        "{fill} uses the selected system fill"
    );
    let text = text_child(&dom, item)?;
    let expected_label = if item.ends_with("archive") {
        gray
    } else if selected && !collapsed {
        highlight_text
    } else {
        canvas_text
    };
    check_eq!(
        rgba(&text["style"]["foreground"])?,
        expected_label,
        "{item} uses the correct label role"
    );
    if item.ends_with("archive") {
        let cue = format!("{item}-disabled-cue");
        let image = capture(env, tab, capture_name).await?;
        let cue_bounds = bounds(tab, &cue).await?;
        check!(
            image.count_color(cue_bounds, rgb(canvas_text))? >= 3,
            "{cue} paints CanvasText dashes"
        );
        check_eq!(
            rgba(&text["style"]["foreground"])?,
            gray,
            "disabled rail label uses GrayText"
        );
        return Ok(json!({"label":expected_label,"cue":cue_bounds,"canvas":canvas}));
    }
    let image = capture(env, tab, capture_name).await?;
    let indicator_bounds = bounds(tab, &indicator).await?;
    let measured = if selected {
        let (visible, color, count) =
            highlight_pixels(tab, &image, &indicator, canvas, highlight).await?;
        Some(json!({"visible":visible,"color":color,"pixels":count}))
    } else {
        None
    };
    Ok(json!({"label":expected_label,"indicator":indicator_bounds,"highlight":measured}))
}

fn edge_pixels(image: &CanvasPng, [x, y, w, h]: [f64; 4], inset: f64) -> Result<[Rgb; 4]> {
    Ok([
        image.sample(x + inset, y + h / 2.)?,
        image.sample(x + w - inset, y + h / 2.)?,
        image.sample(x + w / 2., y + inset)?,
        image.sample(x + w / 2., y + h - inset)?,
    ])
}

async fn input_focus(
    env: &Env,
    tab: &Tab,
    variant: &str,
    home: &str,
    next: &str,
    ring: Rgb,
) -> Result<()> {
    reveal(tab, home).await?;
    focus_projected(tab, home).await?;
    tab.press("Tab").await?;
    focused(tab, next).await?;
    let rect = bounds(tab, next).await?;
    let [x, y, _, h] = rect;
    let y = y + h / 2.;
    let keyboard = capture(env, tab, &format!("{variant}-keyboard")).await?;
    check_eq!(
        keyboard.sample(x + 0.5, y)?,
        ring,
        "{variant} focus begins at the destination edge"
    );
    check_eq!(
        edge_pixels(&keyboard, rect, 2.)?,
        [ring; 4],
        "{variant} paints keyboard focus on all four sides of the destination"
    );
    check!(
        keyboard.sample(x + 3.5, y)? != ring,
        "{variant} focus is bounded to 3 dp"
    );
    reduced_motion(tab, true).await?;
    tab.press("Enter").await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-current') === 'page'",
        element(next)
    ))
    .await?;
    let selected_focus = capture(env, tab, &format!("{variant}-selected-keyboard")).await?;
    let rect = bounds(tab, next).await?;
    check_eq!(
        edge_pixels(&selected_focus, rect, 2.5)?,
        [ring; 4],
        "{variant} selected fill leaves the complete 3 dp focus stroke visible"
    );
    reduced_motion(tab, false).await?;
    tab.press("ArrowUp").await?;
    focused(tab, home).await?;
    focus_projected(tab, next).await?;
    let assistive = capture(env, tab, &format!("{variant}-assistive")).await?;
    check_eq!(
        edge_pixels(&assistive, rect, 1.5)?,
        [ring; 4],
        "{variant} paints assistive focus on all four sides"
    );
    click(tab, next).await?;
    tab.mouse_move(3., 3.).await?;
    until(tab, &format!("s.focused === {}", js(next))).await?;
    let pointer = capture(env, tab, &format!("{variant}-pointer")).await?;
    check!(
        !edge_pixels(&pointer, rect, 1.5)?.contains(&ring),
        "{variant} pointer selection keeps logical focus and clears the visible stroke"
    );
    if variant == "collapsed" {
        focus_projected(tab, home).await?;
        tab.press("Tab").await?;
        focused(tab, next).await?;
        let p = point(tab, next).await?;
        tab.cdp(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":true,"maxTouchPoints":1}),
        )
        .await?;
        touch(tab, "touchStart", Some((p.x, p.y))).await?;
        touch(tab, "touchEnd", None).await?;
        until(tab, &format!("s.focused === {}", js(next))).await?;
        let tapped = capture(env, tab, "collapsed-touch").await?;
        check!(
            !edge_pixels(&tapped, rect, 1.5)?.contains(&ring),
            "touch clears the previous keyboard focus stroke"
        );
        tab.cdp(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":false}),
        )
        .await?;
    }
    Ok(())
}

async fn selection_motion(env: &Env, tab: &Tab, variant: &str) -> Result<()> {
    let home = "wide-rail-home";
    let inbox = "wide-rail-inbox";
    reduced_motion(tab, true).await?;
    activate(tab, home).await?;
    reduced_motion(tab, false).await?;
    focus_projected(tab, inbox).await?;
    freeze(tab).await?;
    tab.press("Enter").await?;
    ready(tab, INLINE, "r.selected === 'wide-rail-inbox'").await?;
    tick(tab, 46).await?;
    let full = bounds(tab, "wide-rail-inbox-indicator").await?;
    let early = bounds(tab, "wide-rail-inbox-indicator-fill").await?;
    check!(
        early[2] > 0. && early[2] < full[2],
        "{variant} fill has an intermediate width at 46 ms: {early:?}, {full:?}"
    );
    let progress = early[2] / full[2];
    let expected_start = full[0] + 28. * (1. - progress);
    check!(
        (early[0] - expected_start).abs() <= 1.5,
        "{variant} grows from the icon center: {early:?}, {full:?}"
    );
    let chase = capture(env, tab, &format!("{variant}-selection-46ms")).await?;
    let y = full[1] + full[3] / 2.;
    let far_x = full[0] + full[2] - 7.;
    tick(tab, 700).await?;
    let settled = bounds(tab, "wide-rail-inbox-indicator-fill").await?;
    check_eq!(
        settled,
        full,
        "{variant} settled fill reaches the pill edges"
    );
    let complete = capture(env, tab, &format!("{variant}-selection-settled")).await?;
    check!(
        chase.sample(far_x, y)? != complete.sample(far_x, y)?,
        "{variant} far edge fills after the selection starts"
    );
    reduced_motion(tab, true).await?;
    activate(tab, home).await?;
    check_eq!(
        bounds(tab, "wide-rail-home-indicator-fill").await?,
        bounds(tab, "wide-rail-home-indicator").await?,
        "{variant} reduced motion reaches its selected endpoint immediately"
    );
    tab.eval("delete performance.now").await?;
    Ok(())
}

async fn normal_interaction(env: &Env, tab: &Tab) -> Result<()> {
    let normal = contrast(tab, "normal").await?;
    let ring = rgb(rgba(&normal["theme"]["focus"])?);
    let home = bounds(tab, "rail-home").await?;
    let search = bounds(tab, "rail-search").await?;
    check_eq!(
        [home[2], home[3]],
        [80., 56.],
        "the Baseline labeled destination uses the full rail width"
    );
    check_eq!(
        search[1] - home[1] - home[3],
        4.,
        "Baseline destinations are separated by 4 dp"
    );
    input_focus(env, tab, "baseline", "rail-home", "rail-search", ring).await?;
    for variant in ["collapsed", "expanded"] {
        if variant == "expanded" {
            reveal(tab, TOGGLE).await?;
            activate(tab, TOGGLE).await?;
            ready(tab, INLINE, "r.expanded && !r.settling && r.rail === 1").await?;
        }
        input_focus(env, tab, variant, "wide-rail-home", "wide-rail-inbox", ring).await?;
        selection_motion(env, tab, variant).await?;
    }
    Ok(())
}

async fn colors_and_layout(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "Rail destinations preserve input focus, selection motion, and host system colors",
    );
    normal_interaction(env, tab).await?;
    select_section(tab, url).await?;
    let (appearance, palette) = forced_palette(tab, "light").await?;
    let inline = data(tab, INLINE).await?;
    check_eq!(inline["mode"], "collapsed", "inline rail starts collapsed");
    let home = "wide-rail-home";
    reveal(tab, home).await?;
    focus_projected(tab, TOGGLE).await?;
    tab.mouse_move(3., 3.).await?;
    let collapsed = system_item(env, tab, home, true, true, &palette, "wide-collapsed").await?;
    let archived = system_item(
        env,
        tab,
        "wide-rail-archive",
        false,
        true,
        &palette,
        "wide-archive",
    )
    .await?;
    focus_projected(tab, home).await?;
    let focus = bounds(tab, home).await?;
    let focused_image = capture(env, tab, "wide-collapsed-focused").await?;
    let canvas_text = rgba(&palette["pairs"]["canvas"]["foreground"])?;
    let focus_pixel = focused_image.sample(focus[0] + 2., focus[1] + focus[3] / 2.)?;
    check_eq!(
        edge_pixels(&focused_image, focus, 2.)?,
        [rgb(canvas_text); 4],
        "collapsed rail focus paints CanvasText over the selected fill on all four sides"
    );
    let canvas = rgba(&palette["pairs"]["canvas"]["background"])?;
    let highlight = rgba(&palette["pairs"]["highlight"]["background"])?;
    let mut focus_layer = rgba(&palette["pairs"]["highlight"]["foreground"])?;
    focus_layer[3] = 26;
    let selected_fill = Blend::ByteSpace.over(rgb(canvas), highlight);
    let focused_fill = Blend::ByteSpace.over(selected_fill, focus_layer);
    let pill = bounds(tab, "wide-rail-home-indicator").await?;
    for x in [pill[0] + 7., pill[0] + pill[2] - 7.] {
        check_eq!(
            focused_image.sample(x, pill[1] + pill[3] / 2.)?,
            focused_fill,
            "selected keyboard focus overlays Highlight with 10% HighlightText"
        );
    }

    reveal(tab, TOGGLE).await?;
    click(tab, TOGGLE).await?;
    ready(tab, INLINE, "r.expanded && !r.settling && r.rail === 1").await?;
    let expanded = system_item(env, tab, home, true, false, &palette, "wide-expanded").await?;
    let expanded_bounds = bounds(tab, RAIL).await?;
    check!(
        expanded_bounds[2] >= 220.,
        "expanded inline rail reaches its measured width"
    );

    mode(tab, MODAL, "retain", "r.retain_inline").await?;
    reveal(tab, "modal-wide-rail-inline-home").await?;
    let inline_selected = system_item(
        env,
        tab,
        "modal-wide-rail-inline-home",
        true,
        true,
        &palette,
        "modal-inline-collapsed-selected",
    )
    .await?;
    let inline_disabled = system_item(
        env,
        tab,
        "modal-wide-rail-inline-archive",
        false,
        true,
        &palette,
        "modal-inline-collapsed-disabled",
    )
    .await?;
    reveal(tab, OPEN).await?;
    activate(tab, OPEN).await?;
    ready(tab, MODAL, "r.open && r.retain_inline && !r.settling").await?;
    focused(tab, CLOSE).await?;
    let dialog_tree = ax_tree(tab).await?;
    let dialog = ax(&dialog_tree, "dialog", "模態導覽列")?;
    check_eq!(
        ax_property(dialog, "modal"),
        Some(&json!(true)),
        "Chrome exposes a modal dialog"
    );
    let modal_home_ax = ax(&dialog_tree, "button", "首頁")?;
    let modal_archive_ax = ax(&dialog_tree, "button", "封存")?;
    check_eq!(
        tab.eval("document.querySelector(\"#surface-accessibility [data-surface-id='modal-wide-rail-home']\")?.getAttribute('aria-current')")
            .await?,
        json!("page"),
        "the named modal rail accessibility button marks the current page"
    );
    check_eq!(
        ax_property(modal_archive_ax, "disabled"),
        Some(&json!(true)),
        "Chrome exposes the disabled rail destination"
    );
    let modal_home = "modal-wide-rail-home";
    focus_projected(tab, INBOX).await?;
    focused(tab, INBOX).await?;
    let modal_selected = system_item(
        env,
        tab,
        modal_home,
        true,
        false,
        &palette,
        "modal-expanded-selected",
    )
    .await?;
    let modal_disabled = system_item(
        env,
        tab,
        ARCHIVE,
        false,
        false,
        &palette,
        "modal-expanded-disabled",
    )
    .await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-current')==='page' && {}?.getAttribute('aria-disabled')==='true'",
        element(modal_home),
        element(ARCHIVE)
    ))
    .await?;
    let modal_image = capture(env, tab, "modal-forced").await?;
    check_eq!(
        edge_pixels(&modal_image, bounds(tab, INBOX).await?, 2.)?,
        [rgb(canvas_text); 4],
        "expanded modal rail focus paints CanvasText on all four sides"
    );
    let (selected_visible, selected_color, selected_pixels) = highlight_pixels(
        tab,
        &modal_image,
        "modal-wide-rail-home-indicator",
        rgba(&palette["pairs"]["canvas"]["background"])?,
        rgba(&palette["pairs"]["highlight"]["background"])?,
    )
    .await?;
    tab.press("Escape").await?;
    ready(tab, MODAL, "!r.open").await?;
    focused(tab, OPEN).await?;
    media_scheme(tab, false, false, Some("light")).await?;
    contrast(tab, "normal").await?;
    Ok(
        json!({"appearance":appearance,"collapsed":collapsed,"expanded":expanded,
        "disabled":archived,"inline_selected":inline_selected,"inline_disabled":inline_disabled,
        "modal_selected":modal_selected,"modal_disabled":modal_disabled,
        "selected_highlight":{"visible":selected_visible,"color":selected_color,"pixels":selected_pixels},"focus_pixel":focus_pixel,"modal_ax":dialog,
        "modal_selected_ax":modal_home_ax,
        "inline_width":expanded_bounds[2],"normal_restored":true}),
    )
}

async fn touch(tab: &Tab, phase: &str, point: Option<(f64, f64)>) -> Result<()> {
    let points: Vec<_> = point
        .into_iter()
        .map(|(x, y)| json!({"id":1,"x":x,"y":y}))
        .collect();
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":phase,"touchPoints":points}),
    )
    .await?;
    Ok(())
}

async fn compact_touch(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[1],
        "320 dp RTL rail keeps vertical touch scrolling separate from horizontal dismissal",
    );
    if state(tab).await?["dark"] != true {
        mode(tab, MODAL, "theme", "s.dark === true").await?;
    }
    let current = data(tab, MODAL).await?;
    if current["rtl"] != true {
        mode(tab, MODAL, "rtl", "r.rtl === true").await?;
    }
    if current["text_scale"].as_f64() != Some(2.) {
        mode(tab, MODAL, "scale", "r.text_scale === 2").await?;
    }
    if data(tab, MODAL).await?["retain_inline"] != false {
        mode(tab, MODAL, "retain", "!r.retain_inline").await?;
    }
    media_scheme(tab, false, false, Some("dark")).await?;
    contrast(tab, "normal").await?;
    reveal(tab, OPEN).await?;
    click(tab, OPEN).await?;
    endpoint(tab, true).await?;
    viewport(tab, 320, 240, 1).await?;
    let panel = point(tab, PANEL).await?;
    check_eq!(
        panel.b,
        [0., 0., 320., 240.],
        "compact modal uses the actual 320 dp canvas"
    );
    let nav = point(tab, NAV).await?;
    let before = data(tab, MODAL).await?;
    tab.eval(
        "(() => { window.railQualificationEvents=[]; if(window.railQualificationListener)return;
        window.railQualificationListener=true; for(const type of ['pointerdown','pointermove','pointerup','pointercancel'])
        document.addEventListener(type,e=>{if(e.target?.id==='surface') window.railQualificationEvents.push({type,device:e.pointerType,trusted:e.isTrusted});},{capture:true,passive:true}); })()",
    )
    .await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    let vertical = (nav.x, nav.y);
    touch(tab, "touchStart", Some(vertical)).await?;
    touch(tab, "touchMove", Some((vertical.0, vertical.1 - 70.))).await?;
    touch(tab, "touchEnd", None).await?;
    ready(tab, MODAL, "r.scroll > 0").await?;
    let scrolled = data(tab, MODAL).await?;
    for key in ["selected", "actions", "dismissals"] {
        check_eq!(
            scrolled[key],
            before[key],
            format!("vertical touch preserves {key}")
        );
    }

    let p = point(tab, PANEL).await?;
    let start = (p.canvas[0] + 60., nav.y);
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start.0 + 80., start.1))).await?;
    ready(
        tab,
        MODAL,
        "r.open && r.swipe !== null && r.swipe > .7 && r.swipe < .8",
    )
    .await?;
    let cancelled_panel = point(tab, PANEL).await?;
    let cancel_image = capture_scale(env, tab, "compact-rtl-swipe-preview-cancel", 1.).await?;
    touch(tab, "touchCancel", None).await?;
    endpoint(tab, true).await?;
    check_eq!(
        counts(&data(tab, MODAL).await?)?,
        counts(&before)?,
        "cancelled horizontal touch preserves route state"
    );

    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start.0 + 230., start.1))).await?;
    ready(tab, MODAL, "r.open && r.swipe !== null && r.swipe < .4").await?;
    tokio::time::sleep(Duration::from_millis(140)).await;
    touch(tab, "touchEnd", None).await?;
    ready(tab, MODAL, "!r.open && !r.settling").await?;
    check_eq!(
        state(tab).await?["focused"],
        json!(OPEN),
        "touch dismissal restores the runtime focus to the opener"
    );
    let closed = data(tab, MODAL).await?;
    check_eq!(
        closed["selected"],
        before["selected"],
        "swipe does not change selection"
    );
    check_eq!(
        closed["actions"],
        before["actions"],
        "swipe does not activate a destination"
    );
    check_eq!(
        closed["dismissals"],
        before["dismissals"].as_u64().unwrap_or(0) + 1,
        "accepted swipe dismisses once"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    let events = tab.eval("window.railQualificationEvents").await?;
    check!(
        events.as_array().is_some_and(|items| items
            .iter()
            .any(|e| e["type"] == "pointerdown" && e["device"] == "touch" && e["trusted"] == true)
            && items.iter().any(|e| e["type"] == "pointermove"
                && e["device"] == "touch"
                && e["trusted"] == true)
            && items.iter().any(|e| e["type"] == "pointercancel"
                && e["device"] == "touch"
                && e["trusted"] == true)),
        "Chrome delivered trusted touch input and cancellation"
    );
    let image = capture_scale(env, tab, "compact-rtl-200-after-dismiss", 1.).await?;
    Ok(
        json!({"panel":panel.b,"before":before,"scrolled":scrolled,"closed":closed,
        "cancelled_panel":cancelled_panel.b,"cancel_png":cancel_image.dimensions(),
        "events":events,"canvas_png":image.dimensions(),"focus":OPEN}),
    )
}

fn counts(state: &Value) -> Result<(u64, u64)> {
    Ok((
        state["actions"].as_u64().context("rail actions")?,
        state["dismissals"].as_u64().context("rail dismissals")?,
    ))
}

async fn portable_back(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[2],
        "Gallery portable Back progress previews, cancels, and commits without claiming an OS callback",
    );
    viewport(tab, 960, 760, 2).await?;
    if data(tab, MODAL).await?["rtl"] != false {
        mode(tab, MODAL, "rtl", "!r.rtl").await?;
    }
    if data(tab, MODAL).await?["text_scale"].as_f64() != Some(1.) {
        mode(tab, MODAL, "scale", "r.text_scale === 1").await?;
    }
    if state(tab).await?["dark"] == true {
        mode(tab, MODAL, "theme", "s.dark === false").await?;
    }
    media_scheme(tab, false, false, Some("light")).await?;
    contrast(tab, "normal").await?;
    if data(tab, MODAL).await?["back_sample"] != true {
        reveal(tab, "modal-wide-rail-host-sample").await?;
        click(tab, "modal-wide-rail-host-sample").await?;
        ready(tab, MODAL, "r.back_sample && !r.retain_inline").await?;
    }
    reveal(tab, OPEN).await?;
    activate(tab, OPEN).await?;
    endpoint(tab, true).await?;
    focused(tab, CLOSE).await?;
    let before = data(tab, MODAL).await?;
    let ax_before = ax_tree(tab).await?;
    let dialog_before = ax(&ax_before, "dialog", "模態導覽列")?;

    activate(tab, "modal-wide-rail-back-preview").await?;
    ready(
        tab,
        MODAL,
        "r.open && !r.swipe_settling && Math.abs(r.swipe - .35) < .01",
    )
    .await?;
    let preview = point(tab, PANEL).await?;
    check_eq!(
        data(tab, MODAL).await?["dismissals"],
        before["dismissals"],
        "preview does not dismiss"
    );
    check!(
        preview.b[0] < -40. && preview.b[0] > -360.,
        "portable Back progress moves the real panel partway off its logical start: {:?}",
        preview.b
    );
    let preview_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let scrim_alpha = style_color(&preview_dom, "modal-wide-rail-layer", "background")?[3];
    check!(
        (f64::from(scrim_alpha) - 82. * 0.35).abs() <= 1.,
        "portable progress paints the matching real scrim alpha: {scrim_alpha}"
    );
    let preview_image = capture(env, tab, "portable-back-preview").await?;
    let ax_preview = ax_tree(tab).await?;
    let dialog_preview = ax(&ax_preview, "dialog", "模態導覽列")?;
    check_eq!(
        ax_property(dialog_preview, "modal"),
        Some(&json!(true)),
        "Back preview retains modal semantics"
    );

    activate(tab, "modal-wide-rail-back-cancel").await?;
    endpoint(tab, true).await?;
    check_eq!(
        counts(&data(tab, MODAL).await?)?,
        counts(&before)?,
        "Back cancel restores the open endpoint"
    );
    activate(tab, "modal-wide-rail-back-preview").await?;
    ready(tab, MODAL, "r.open && Math.abs(r.swipe - .35) < .01").await?;
    activate(tab, "modal-wide-rail-back-apply").await?;
    ready(tab, MODAL, "!r.open && !r.settling && !r.swipe_settling").await?;
    focused(tab, OPEN).await?;
    let after = data(tab, MODAL).await?;
    let (actions, dismissals) = counts(&before)?;
    check_eq!(
        counts(&after)?,
        (actions, dismissals + 1),
        "Back apply commits one dismissal"
    );
    check_eq!(
        after["selected"],
        before["selected"],
        "Back apply preserves selection"
    );
    let final_image = capture(env, tab, "portable-back-applied").await?;
    Ok(
        json!({"dialog_before":dialog_before,"dialog_preview":dialog_preview,
        "preview_bounds":preview.b,"scrim_alpha":scrim_alpha,"preview_png":preview_image.dimensions(),
        "before":before,"after":after,"final_png":final_image.dimensions(),"focus":OPEN}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    let result = async {
        select_section(&tab, url).await?;
        tab.cdp("Accessibility.enable", json!({})).await?;
        let colors = colors_and_layout(env, &tab, url).await?;
        let compact = compact_touch(env, &tab).await?;
        let back = portable_back(env, &tab).await?;
        check!(tab.errors().is_empty(), "rail qualification browser errors: {:?}", tab.errors());
        env.write_json("browser-material-navigation-rail-qualification.json", &json!({
            "browser":chrome.version,"colors_and_layout":colors,"compact_touch":compact,"portable_back":back
        }))
    }.await;
    if let Err(error) = &result {
        let _ = env.write_json("material-navigation-rail-qualification-failure.json", &json!({
            "error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":tab.eval_json("window.gallery.export_dom()").await.ok(),
            "active":tab.eval("document.activeElement?.outerHTML").await.ok(),"errors":tab.errors()
        }));
        let _ = tab
            .screenshot(&env.artifact("material-navigation-rail-qualification-failure.png"))
            .await;
    }
    result
}
