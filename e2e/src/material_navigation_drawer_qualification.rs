//! Navigation drawer qualification in a real WebGPU browser.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    click,
    material_list_corners::reduced_motion,
    material_time_input::{
        activate, ax, ax_property, ax_tree, bounds, focus_projected, focused, resize,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    material_web_contrast_png::{CanvasPng, Rgb},
    point, state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 3] = ["M509", "M510", "M511"];

const SHOW: &str = "drawer-demo-show";
const OPEN: &str = "drawer-demo-open";
const CLOSE: &str = "drawer-demo-close";
const PANEL: &str = "drawer-demo";
const NAV: &str = "drawer-demo-navigation";
const HOME: &str = "drawer-standard-home";
const ARCHIVE: &str = "drawer-standard-archive";
const INBOX: &str = "drawer-standard-inbox";
const STANDARD: &str = "drawer-standard";
const LAYOUT: &str = "drawer-standard-layout";
const CONTENT: &str = "drawer-standard-content";

type Rgba = [u8; 4];

fn rgba(value: &Value) -> Result<Rgba> {
    serde_json::from_value(value.clone()).context("measured CSS color")
}

fn rgb([r, g, b, _]: Rgba) -> Rgb {
    [r, g, b]
}

fn target(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

fn node_rgba(dom: &Value, id: &str, field: &str) -> Result<Rgba> {
    serde_json::from_value(find_node(dom, id)?["style"][field].clone())
        .with_context(|| format!("{id} {field} color"))
}

fn text_child<'a>(dom: &'a Value, id: &str) -> Result<&'a Value> {
    let nodes = dom["dom"]["nodes"]
        .as_array()
        .context("exported DOM nodes")?;
    let parent = nodes
        .iter()
        .position(|node| node["stable_id"] == id)
        .with_context(|| format!("missing exported node {id}"))?;
    nodes
        .iter()
        .find(|node| node["parent"] == parent && node["role"] == "Text")
        .with_context(|| format!("missing text child of {id}"))
}

fn text_bounds(dom: &Value, id: &str) -> Result<[f64; 4]> {
    let nodes = dom["dom"]["nodes"]
        .as_array()
        .context("exported DOM nodes")?;
    let parent = nodes
        .iter()
        .position(|node| node["stable_id"] == id)
        .with_context(|| format!("missing exported node {id}"))?;
    let index = nodes
        .iter()
        .position(|node| node["parent"] == parent && node["role"] == "Text")
        .with_context(|| format!("missing text child of {id}"))?;
    let bounds = dom["layout"]["nodes"]
        .as_array()
        .and_then(|layouts| layouts.iter().find(|entry| entry["id"] == index))
        .with_context(|| format!("missing text layout of {id}"))?["bounds"]
        .clone();
    ["x", "y", "width", "height"]
        .map(|field| bounds[field].as_f64().unwrap_or(f64::NAN))
        .into_iter()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| anyhow::anyhow!("invalid text bounds for {id}"))
}

async fn drawer(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["navigation_drawer"].clone())
}

async fn ready(tab: &Tab, expression: &str) -> Result<()> {
    until(tab, &format!("(d => {expression})(s.navigation_drawer)")).await?;
    tab.settle().await
}

async fn endpoint(tab: &Tab, open: bool) -> Result<()> {
    ready(
        tab,
        &format!(
            "d.open === {open} && !d.settling && d.progress === {}",
            u8::from(open)
        ),
    )
    .await
}

async fn canvas_size(tab: &Tab, width: u32, height: u32) -> Result<()> {
    resize(tab, width, height).await?;
    tab.wait_for(&format!(
        "(() => {{ const c=document.querySelector('canvas'); return c.width==={w} && c.height==={h}; }})()",
        w = width * 2,
        h = height * 2,
    ))
    .await?;
    Ok(())
}

async fn open_fixture(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1856).await?;
    click(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    click(tab, SHOW).await?;
    canvas_size(tab, 960, 760).await?;
    ready(tab, "!d.open && d.standard_mode === 'permanent'").await
}

async fn inbox_contour(tab: &Tab) -> Result<Value> {
    tab.eval(
        "(() => {
            const nodes = JSON.parse(window.gallery.export_dom()).dom.nodes;
            const row = nodes.find(n => n.stable_id === 'drawer-standard-inbox');
            function contour(node) {
                if (node.fill_contour) return node.fill_contour.points;
                for (let i = node.first_child; Number.isInteger(i) && i >= 0; i = nodes[i].next_sibling) {
                    const points = contour(nodes[i]);
                    if (points) return points;
                }
            }
            return contour(row);
        })()",
    )
    .await
}

async fn inactive_states(env: &Env, tab: &Tab) -> Result<()> {
    let palette = &state(tab).await?["button_demo"]["palette"];
    let ink = rgba(&palette["on_surface"])?;
    let focus_ink = rgb(rgba(&palette["secondary"])?);
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let surface = rgb(node_rgba(&dom, STANDARD, "background")?);
    let label = text_bounds(&dom, INBOX)?;
    let row = point(tab, INBOX).await?;
    let [x, y, w, h] = bounds(tab, INBOX).await?;
    reduced_motion(tab, true).await?;
    for (phase, alpha, layer_role) in [
        ("hover", 20, "on_surface"),
        ("focus", 26, "on_surface"),
        ("press", 26, "on_secondary_container"),
    ] {
        match phase {
            "hover" => tab.mouse_move(row.x, row.y).await?,
            "focus" => {
                tab.mouse_move(row.canvas[0] + 1., row.canvas[1] + 1.)
                    .await?;
                focus_projected(tab, INBOX).await?;
            }
            _ => {
                tab.cdp(
                    "Emulation.setTouchEmulationEnabled",
                    json!({"enabled":true,"maxTouchPoints":1}),
                )
                .await?;
                touch(tab, "touchStart", Some((row.x, row.y))).await?;
            }
        }
        let image = CanvasPng::capture_file(
            env,
            tab,
            &format!("material-navigation-drawer-inactive-{phase}.png"),
            2.,
        )
        .await?;
        let actual = image.sample(x + w - 42., y + h / 2.)?;
        let mut layer = rgba(&palette[layer_role])?;
        layer[3] = alpha;
        let expected = Blend::ByteSpace.over(surface, layer);
        check!(
            actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1),
            "{phase} row layer: {actual:?} versus {expected:?}"
        );
        check!(
            image.count_color(label, rgb(ink))? > 3,
            "{phase} label paints OnSurface"
        );
        if phase == "focus" {
            for offset in [0.5, 1.5, 2.5] {
                check_eq!(
                    image.sample(x + w / 2., y + offset)?,
                    focus_ink,
                    "three-dp focus ring inside the row"
                );
            }
            for offset in [-0.5, 3.5] {
                check!(
                    image.sample(x + w / 2., y + offset)? != focus_ink,
                    "focus ring ends at its specified edges"
                );
            }
        }
    }
    touch(tab, "touchCancel", None).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    reduced_motion(tab, false).await?;
    ready(tab, "d.standard_selected === 'home'").await
}

async fn wide(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[0],
        "Wide permanent and dismissible drawers keep layout, focus, and routing clear",
    );
    ready(tab, "d.standard_mode === 'permanent' && d.standard_open").await?;
    let drawer_rect = bounds(tab, STANDARD).await?;
    let layout = bounds(tab, LAYOUT).await?;
    let content = bounds(tab, CONTENT).await?;
    check_eq!(drawer_rect[2], 360., "wide standard drawer width");
    check!(
        drawer_rect[0] >= layout[0]
            && drawer_rect[0] + drawer_rect[2] <= content[0] + 1.
            && content[0] + content[2] <= layout[0] + layout[2] + 1.
            && (drawer_rect[3] - layout[3]).abs() <= 1.,
        "permanent drawer and page use separate space: {drawer_rect:?}, {content:?}, {layout:?}"
    );

    let before = drawer(tab).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-current')==='page' && {}?.getAttribute('aria-disabled')==='true'",
        target(HOME),
        target(ARCHIVE)
    ))
    .await?;
    click(tab, ARCHIVE).await?;
    check_eq!(
        drawer(tab).await?["standard_actions"],
        before["standard_actions"],
        "disabled destination does not route"
    );
    let inactive_icon = inbox_contour(tab).await?;
    check!(
        inactive_icon
            .as_array()
            .is_some_and(|points| !points.is_empty()),
        "inactive Inbox icon has a contour"
    );
    inactive_states(env, tab).await?;
    activate(tab, HOME).await?;
    tab.press("ArrowDown").await?;
    focused(tab, INBOX).await?;
    check_eq!(
        drawer(tab).await?["standard_selected"],
        "home",
        "arrow movement does not change the selected page"
    );
    tab.press("Enter").await?;
    ready(tab, "d.standard_selected === 'inbox'").await?;
    let selected_icon = inbox_contour(tab).await?;
    check!(
        selected_icon
            .as_array()
            .is_some_and(|points| !points.is_empty())
            && selected_icon != inactive_icon,
        "selecting Inbox changes its outline to a different filled silhouette"
    );
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-current')==='page' && !{}?.hasAttribute('aria-current')",
        target(INBOX),
        target(HOME)
    ))
    .await?;

    click(tab, "drawer-demo-dismissible").await?;
    ready(tab, "d.standard_mode === 'dismissible' && d.standard_open").await?;
    let expanded = bounds(tab, CONTENT).await?;
    activate(tab, "drawer-demo-standard-toggle").await?;
    ready(tab, "d.standard_mode === 'dismissible' && !d.standard_open").await?;
    focused(tab, "drawer-demo-standard-toggle").await?;
    let collapsed = bounds(tab, CONTENT).await?;
    check!(
        collapsed[2] >= expanded[2] + 350.,
        "dismissible drawer returns its width to content: {expanded:?} -> {collapsed:?}"
    );
    click(tab, "drawer-demo-standard-toggle").await?;
    ready(tab, "d.standard_open").await?;
    let image =
        CanvasPng::capture_file(env, tab, "material-navigation-drawer-wide.png", 2.).await?;
    Ok(
        json!({"drawer":drawer_rect,"layout":layout,"content_open":expanded,
        "content_closed":collapsed,"raster":image.dimensions(),"state":drawer(tab).await?}),
    )
}

async fn touch(tab: &Tab, phase: &str, coords: Option<(f64, f64)>) -> Result<()> {
    let touch_points: Vec<_> = coords
        .into_iter()
        .map(|(x, y)| json!({"id":1,"x":x,"y":y}))
        .collect();
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":phase,"touchPoints":touch_points}),
    )
    .await?;
    Ok(())
}

async fn compact_touch(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[1],
        "Compact dark RTL drawer scrolls with vertical touch and tracks an RTL close gesture",
    );
    click(tab, "drawer-demo-rtl").await?;
    ready(tab, "d.rtl").await?;
    click(tab, "drawer-demo-scale").await?;
    ready(tab, "d.text_scale === 2").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    canvas_size(tab, 320, 560).await?;
    click(tab, OPEN).await?;
    endpoint(tab, true).await?;
    let p = point(tab, PANEL).await?;
    check_eq!(p.b, [0., 0., 320., 560.], "compact modal fills viewport");
    let navigation = point(tab, NAV).await?;
    let start = (navigation.x + 90., navigation.y + 80.);
    let before = drawer(tab).await?;
    tab.eval(
        "(() => { window.drawerQualificationEvents=[]; if(window.drawerQualificationListener)return;
        window.drawerQualificationListener=true; for(const type of ['pointerdown','pointermove','pointerup','pointercancel'])
        document.addEventListener(type,e=>{if(e.target?.id==='surface') window.drawerQualificationEvents.push({type,device:e.pointerType,trusted:e.isTrusted});},{capture:true,passive:true}); })()",
    ).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start.0, start.1 - 100.))).await?;
    ready(
        tab,
        &format!(
            "d.open && d.scroll > {}",
            before["scroll"].as_f64().unwrap_or(0.)
        ),
    )
    .await?;
    touch(tab, "touchEnd", None).await?;
    tab.settle().await?;
    let scrolled = drawer(tab).await?;
    check!(
        scrolled["scroll"].as_f64().unwrap_or(0.) > before["scroll"].as_f64().unwrap_or(0.),
        "vertical touch changes the actual navigation scroll offset"
    );
    for key in ["selected", "actions", "dismissals"] {
        check_eq!(
            scrolled[key],
            before[key],
            format!("vertical scroll preserves {key}")
        );
    }

    let nav = point(tab, NAV).await?;
    let origin = (
        nav.canvas[0] + 60.,
        nav.canvas[1] + nav.b[1] + nav.b[3] / 2.,
    );
    let cancel = (origin.0 + 80., origin.1);
    touch(tab, "touchStart", Some(origin)).await?;
    touch(tab, "touchMove", Some(cancel)).await?;
    ready(tab, "d.open && d.progress > 0.6 && d.progress < 0.8").await?;
    tokio::time::sleep(std::time::Duration::from_millis(140)).await;
    touch(tab, "touchEnd", None).await?;
    endpoint(tab, true).await?;
    let after_cancel = drawer(tab).await?;
    for key in ["selected", "actions", "dismissals"] {
        check_eq!(
            after_cancel[key],
            before[key],
            format!("short RTL drag preserves {key}")
        );
    }

    let accepted = (origin.0 + 240., origin.1);
    let state_before_close = drawer(tab).await?;
    touch(tab, "touchStart", Some(origin)).await?;
    touch(tab, "touchMove", Some(accepted)).await?;
    ready(tab, "d.open && d.progress < 0.3").await?;
    tokio::time::sleep(std::time::Duration::from_millis(140)).await;
    touch(tab, "touchEnd", None).await?;
    endpoint(tab, false).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    until(tab, &format!("s.focused === {}", js(OPEN))).await?;
    check_eq!(
        drawer(tab).await?["dismissals"],
        state_before_close["dismissals"].as_u64().unwrap_or(0) + 1,
        "accepted RTL close restores logical opener focus and records one dismissal"
    );

    // A touch close restores Surface's logical focus, while Chrome can keep
    // the canvas as document.activeElement. Prove that keyboard input still
    // reaches that restored opener and can close it again.
    tab.press("Enter").await?;
    endpoint(tab, true).await?;
    let keyboard_open = drawer(tab).await?;
    check_eq!(
        keyboard_open["open"],
        json!(true),
        "Enter on the restored logical opener reopens the drawer"
    );
    tab.press("Escape").await?;
    endpoint(tab, false).await?;
    until(tab, &format!("s.focused === {}", js(OPEN))).await?;
    check_eq!(
        drawer(tab).await?["dismissals"],
        state_before_close["dismissals"].as_u64().unwrap_or(0) + 2,
        "Escape on the reopened drawer restores logical opener focus and records a dismissal"
    );
    let events = tab.eval("window.drawerQualificationEvents").await?;
    check!(
        events.as_array().is_some_and(|items| items
            .iter()
            .any(|e| e["type"] == "pointerdown" && e["device"] == "touch" && e["trusted"] == true)
            && items.iter().any(|e| e["type"] == "pointermove"
                && e["device"] == "touch"
                && e["trusted"] == true)
            && items.iter().any(|e| e["type"] == "pointerup"
                && e["device"] == "touch"
                && e["trusted"] == true)),
        "Chrome delivered trusted touch pointer events"
    );
    let image =
        CanvasPng::capture_file(env, tab, "material-navigation-drawer-compact-rtl.png", 2.).await?;
    Ok(
        json!({"before":before,"scrolled":scrolled,"closed":drawer(tab).await?,
        "touch_events":events,"raster":image.dimensions()}),
    )
}

async fn forced_colors(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[2],
        "Forced colors use measured system roles for selected, disabled, focused, and modal drawer paint",
    );
    canvas_size(tab, 960, 760).await?;
    click(tab, "drawer-demo-scale").await?;
    ready(tab, "d.text_scale === 1").await?;
    click(tab, "drawer-demo-rtl").await?;
    ready(tab, "!d.rtl").await?;
    let normal_image = CanvasPng::capture_file(
        env,
        tab,
        "material-navigation-drawer-normal-before-forced.png",
        2.,
    )
    .await?;
    media_scheme(tab, true, false, Some("light")).await?;
    let appearance = contrast(tab, "forced").await?;
    let palette = palette_with_disabled(tab, &appearance).await?;
    let canvas = rgba(&palette["pairs"]["canvas"]["background"])?;
    let canvas_text = rgba(&palette["pairs"]["canvas"]["foreground"])?;
    let highlight = rgba(&palette["pairs"]["highlight"]["background"])?;
    let highlight_text = rgba(&palette["pairs"]["highlight"]["foreground"])?;
    let gray = rgba(&palette["disabled_text"]["rgba"])?;

    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_rgba(&dom, INBOX, "background")?,
        highlight,
        "selected row uses Highlight"
    );
    check_eq!(
        serde_json::from_value::<Rgba>(text_child(&dom, INBOX)?["style"]["foreground"].clone())?,
        highlight_text,
        "selected row uses HighlightText"
    );
    check_eq!(
        serde_json::from_value::<Rgba>(text_child(&dom, ARCHIVE)?["style"]["foreground"].clone())?,
        gray,
        "disabled label uses measured GrayText"
    );
    let disabled_label = text_bounds(&dom, ARCHIVE)?;
    let cue = format!("{ARCHIVE}-disabled-cue");
    let cue_id = dom["dom"]["nodes"]
        .as_array()
        .context("exported DOM nodes")?
        .iter()
        .position(|node| node["stable_id"] == cue)
        .context("disabled cue node index")?;
    let dash = dom["dom"]["nodes"]
        .as_array()
        .context("exported DOM nodes")?
        .iter()
        .find(|node| node["parent"] == cue_id)
        .context("disabled cue dash node")?;
    check_eq!(
        serde_json::from_value::<Rgba>(dash["style"]["background"].clone())?,
        canvas_text,
        "disabled cue dash uses CanvasText"
    );
    check_eq!(
        node_rgba(&dom, "drawer-standard", "background")?,
        canvas,
        "drawer panel uses Canvas"
    );
    check_eq!(
        serde_json::from_value::<Rgba>(find_node(&dom, INBOX)?["focus_color"].clone())?,
        canvas_text,
        "focus ring uses CanvasText"
    );

    super::material_time_input::focus_projected(tab, INBOX).await?;
    focused(tab, INBOX).await?;
    let tree = ax_tree(tab).await?;
    let selected_ax = ax(&tree, "button", "收件匣")?;
    let archive_ax = ax(&tree, "button", "封存")?;
    let current = tab
        .eval(&format!("{}?.getAttribute('aria-current')", target(INBOX)))
        .await?;
    check_eq!(
        current,
        json!("page"),
        "current state on the named browser accessibility button"
    );
    check_eq!(
        ax_property(archive_ax, "disabled"),
        Some(&json!(true)),
        "disabled destination in Chrome AX"
    );
    let image =
        CanvasPng::capture_file(env, tab, "material-navigation-drawer-forced-wide.png", 2.).await?;
    let home_bounds = bounds(tab, INBOX).await?;
    let selected_pixel = image.sample(
        home_bounds[0] + home_bounds[2] - 18.,
        home_bounds[1] + home_bounds[3] / 2.,
    )?;
    check_eq!(
        selected_pixel,
        Blend::ByteSpace.over(rgb(canvas), highlight),
        "selected row composites Highlight over Canvas"
    );
    let focus_pixel = image.sample(home_bounds[0] + 1., home_bounds[1] + home_bounds[3] / 2.)?;
    check_eq!(
        focus_pixel,
        rgb(canvas_text),
        "the focused row paints its CanvasText outline"
    );
    let cue_bounds = bounds(tab, &cue).await?;
    check!(
        image.count_color(disabled_label, rgb(gray))? > 0,
        "disabled destination paints measured GrayText pixels"
    );
    check!(
        image.count_color(cue_bounds, rgb(canvas_text))? >= 3,
        "disabled cue paints CanvasText dashes"
    );

    click(tab, OPEN).await?;
    endpoint(tab, true).await?;
    let modal_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_rgba(&modal_dom, PANEL, "background")?,
        canvas,
        "modal surface uses Canvas"
    );
    let modal_tree = ax_tree(tab).await?;
    let dialog = ax(&modal_tree, "dialog", "導覽抽屜")?;
    check_eq!(
        ax_property(dialog, "modal"),
        Some(&json!(true)),
        "modal drawer is exposed as modal"
    );
    let modal_image =
        CanvasPng::capture_file(env, tab, "material-navigation-drawer-forced-modal.png", 2.)
            .await?;
    let panel = bounds(tab, PANEL).await?;
    let panel_pixel = modal_image.sample(panel[0] + panel[2] - 20., panel[1] + panel[3] - 60.)?;
    check_eq!(
        panel_pixel,
        rgb(canvas),
        "modal panel paints measured Canvas pixels"
    );
    click(tab, CLOSE).await?;
    endpoint(tab, false).await?;

    media_scheme(tab, false, false, Some("light")).await?;
    contrast(tab, "normal").await?;
    let restored =
        CanvasPng::capture_file(env, tab, "material-navigation-drawer-restored.png", 2.).await?;
    check_eq!(
        restored.dimensions(),
        image.dimensions(),
        "normal restore keeps Canvas size"
    );
    let sample = [
        home_bounds[0] + home_bounds[2] - 18.,
        home_bounds[1] + home_bounds[3] / 2.,
    ];
    check_eq!(
        restored.sample(sample[0], sample[1])?,
        normal_image.sample(sample[0], sample[1])?,
        "normal color mode restores the selected-row pixel at the same pose"
    );
    Ok(
        json!({"palette":palette,"selected_pixel":selected_pixel,"disabled_cue_bounds":cue_bounds,
        "dialog_ax":dialog,"modal_pixel":panel_pixel,"focus_pixel":focus_pixel,
        "focus":INBOX,"selected_ax":selected_ax,"aria_current":current,"disabled_ax":archive_ax,
        "restored":restored.dimensions()}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    let result = async {
        open_fixture(&tab, url).await?;
        let wide = wide(env, &tab).await?;
        let compact = compact_touch(env, &tab).await?;
        let forced = forced_colors(env, &tab).await?;
        check!(
            tab.errors().is_empty(),
            "drawer qualification page errors: {:?}",
            tab.errors()
        );
        env.write_json(
            "browser-material-navigation-drawer-qualification.json",
            &json!({
                "browser":chrome.version,"wide":wide,"compact":compact,"forced":forced
            }),
        )
    }
    .await;
    if let Err(error) = &result {
        let _ = env.write_json("material-navigation-drawer-qualification-failure.json", &json!({
            "error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":tab.eval_json("window.gallery.export_dom()").await.ok(),
            "active":tab.eval("document.activeElement?.outerHTML").await.ok(),"errors":tab.errors()
        }));
        let _ = tab
            .screenshot(&env.artifact("material-navigation-drawer-qualification-failure.png"))
            .await;
    }
    result
}
