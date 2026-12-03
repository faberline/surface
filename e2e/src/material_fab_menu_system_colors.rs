//! FAB Menu system colors in floating and Web presentations.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    click,
    material_time_input::{bounds, contains, focused, near, resize, Raster},
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M494", "M495"];

const TRIGGER: &str = "fab-menu-demo-trigger";
const FACE: &str = "fab-menu-demo-trigger-face";
const ICON: &str = "fab-menu-demo-trigger-icon";
const PANEL: &str = "fab-menu-demo-menu";
const LIST: &str = "fab-menu-demo-list";
const ITEMS: [&str; 6] = [
    "fab-menu-demo-item-0",
    "fab-menu-demo-item-1",
    "fab-menu-demo-item-2",
    "fab-menu-demo-item-3",
    "fab-menu-demo-item-4",
    "fab-menu-demo-item-5",
];
const LABELS: [&str; 6] = [
    "筆記",
    "任務",
    "會議紀錄",
    "匯入專案參考資料",
    "提醒",
    "工作區捷徑",
];
const MENU_NAME: &str = "動作選單";
const CLOSE_NAME: &str = "關閉動作選單";
const OPEN_NAME: &str = "新增項目";

type Rect = [f64; 4];
type Rgb = [u8; 3];

fn item_part(index: usize, part: &str) -> String {
    format!("{}-{part}", ITEMS[index])
}

fn target(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

fn rgba(value: &Value) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).context("measured CSS RGBA color")
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn over(base: Rgb, color: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(base, color)
}

fn css_role(css: &Value, pair: &str, role: &str) -> Result<[u8; 4]> {
    rgba(&css["pairs"][pair][role]).with_context(|| format!("measured CSS {pair}.{role}"))
}

fn node_style(dom: &Value, id: &str, field: &str) -> Result<[u8; 4]> {
    rgba(&find_node(dom, id)?["style"][field]).with_context(|| format!("{id} style {field}"))
}

fn contour_color(dom: &Value, id: &str) -> Result<[u8; 4]> {
    rgba(&find_node(dom, id)?["fill_contour"]["color"])
        .with_context(|| format!("{id} contour color"))
}

fn web_item_label<'a>(dom: &'a Value, id: &str) -> Result<(&'a Value, Rect)> {
    let nodes = dom["dom"]["nodes"].as_array().context("menu DOM nodes")?;
    let parent = nodes
        .iter()
        .position(|node| node["stable_id"] == id)
        .with_context(|| format!("missing menu item {id}"))?;
    let (index, label) = nodes
        .iter()
        .enumerate()
        .find(|(_, node)| {
            node["parent"] == parent && node["role"] == "Text" && node["text"].is_string()
        })
        .with_context(|| format!("missing text child of menu item {id}"))?;
    let layout = dom["layout"]["nodes"]
        .as_array()
        .and_then(|nodes| nodes.iter().find(|node| node["id"] == index))
        .with_context(|| format!("missing text layout for menu item {id}"))?;
    let b = &layout["bounds"];
    let get = |field: &str| {
        b[field]
            .as_f64()
            .with_context(|| format!("missing {id} text {field}"))
    };
    Ok((label, [get("x")?, get("y")?, get("width")?, get("height")?]))
}

async fn data(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["fab_menu"].clone())
}

async fn ready(tab: &Tab, predicate: &str) -> Result<Value> {
    until(tab, &format!("(d => {predicate})(s.fab_menu)")).await?;
    tab.settle().await?;
    data(tab).await
}

async fn resize_page(tab: &Tab, width: u32, height: u32) -> Result<()> {
    resize(tab, width, height).await
}

async fn open_fixture(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize_page(tab, 1100, 880).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "fab-menu-demo-show").await?;
    // `is_open` means the FAB Menu demo is present in the Gallery scene.
    // `open` means the menu itself is expanded.
    until(tab, "s.fab_menu.is_open").await?;
    tab.settle().await
}

async fn choose(tab: &Tab, suffix: &str, value: &str, state_expr: &str) -> Result<Value> {
    click(tab, &format!("fab-menu-demo-{suffix}-{value}")).await?;
    ready(tab, state_expr).await
}

async fn presentation(tab: &Tab, value: &str) -> Result<Value> {
    click(tab, &format!("fab-menu-demo-{value}")).await?;
    ready(tab, &format!("d.presentation === {}", js(value))).await
}

async fn theme(tab: &Tab, dark: bool) -> Result<()> {
    if (state(tab).await?["dark"] == true) != dark {
        click(tab, "fab-menu-demo-theme").await?;
    }
    until(tab, &format!("s.dark === {dark}")).await?;
    tab.settle().await
}

async fn item_count(tab: &Tab, count: usize) -> Result<Value> {
    let suffix = if count == 2 { "two" } else { "six" };
    choose(tab, "count", suffix, &format!("d.count === {count}")).await
}

async fn expanded(tab: &Tab, open: bool, web: bool) -> Result<()> {
    let extra = if web {
        format!(
            " && {}?.getAttribute('aria-haspopup') === 'menu'",
            target(TRIGGER)
        )
    } else {
        String::new()
    };
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-expanded') === '{open}'{extra}",
        target(TRIGGER)
    ))
    .await
}

async fn focus(tab: &Tab, id: &str) -> Result<()> {
    let node = target(id);
    tab.wait_for(&format!("{node} !== null")).await?;
    tab.eval(&format!("{node}.focus()")).await?;
    focused(tab, id).await
}

async fn ax(tab: &Tab, role: &str, name: &str) -> Result<Value> {
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let nodes = tree["nodes"].as_array().context("Chrome AX nodes")?;
    let matches: Vec<_> = nodes
        .iter()
        .filter(|node| {
            node["ignored"] == false
                && node["role"]["value"] == role
                && node["name"]["value"] == name
        })
        .collect();
    check_eq!(matches.len(), 1, "Chrome AX exposes named {role} {name}");
    Ok(matches[0].clone())
}

fn ax_property<'a>(node: &'a Value, name: &str) -> Option<&'a Value> {
    node["properties"]
        .as_array()?
        .iter()
        .find(|property| property["name"] == name)
        .map(|property| &property["value"]["value"])
}

async fn measure_css(tab: &Tab, scheme: &str) -> Result<(Value, Value)> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    let css = palette_with_disabled(tab, &appearance).await?;
    Ok((appearance, css))
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-fab-menu-system-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

fn ink_count(image: &Raster, rect: Rect, color: Rgb) -> Result<usize> {
    Ok(image
        .colors(rect)?
        .into_iter()
        .filter(|(actual, _)| {
            actual
                .iter()
                .zip(color)
                .map(|(a, b)| u16::from(a.abs_diff(b)))
                .sum::<u16>()
                <= 36
        })
        .map(|(_, count)| count)
        .sum())
}

fn color_distance(a: Rgb, b: Rgb) -> u16 {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

fn face_probe(rect: Rect) -> [f64; 2] {
    [rect[0] + rect[2] * 0.25, rect[1] + rect[3] * 0.78]
}

async fn face_pixel(image: &Raster, face: Rect) -> Result<Rgb> {
    let [x, y] = face_probe(face);
    image.sample(x, y)
}

async fn floating_system_colors(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[0],
        "Native FAB Menu uses measured ButtonFace, Highlight, Canvas, GrayText and CanvasText",
    );
    open_fixture(tab, url).await?;
    presentation(tab, "floating").await?;
    theme(tab, false).await?;
    item_count(tab, 6).await?;
    choose(tab, "size", "large", "d.size === 'large'").await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    )
    .await?;
    until(tab, "s.fab_menu.reduced_motion === true").await?;
    contrast(tab, "normal").await?;
    let normal_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let normal_fill = node_style(&normal_dom, FACE, "background")?;
    let normal_page = node_style(&normal_dom, "fab-menu-demo-page", "background")?;

    let (_, css) = measure_css(tab, "light").await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let button_face = css_role(&css, "button", "background")?;
    let button_text = css_role(&css, "button", "foreground")?;
    let highlight = css_role(&css, "highlight", "background")?;
    let highlight_text = css_role(&css, "highlight", "foreground")?;
    let gray = rgba(&css["disabled_text"]["rgba"])?;
    let page = rgb(canvas);

    let closed = bounds(tab, FACE).await?;
    let closed_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_style(&closed_dom, FACE, "background")?,
        button_face,
        "closed native FAB uses measured ButtonFace"
    );
    check_eq!(
        contour_color(&closed_dom, ICON)?,
        button_text,
        "closed native FAB icon uses measured ButtonText"
    );
    let closed_image = capture(env, tab, "floating-closed").await?;
    let closed_pixel = face_pixel(&closed_image, closed).await?;
    check!(
        color_distance(closed_pixel, over(page, button_face)) <= 8,
        "closed FAB pixel uses measured ButtonFace over Canvas"
    );

    click(tab, TRIGGER).await?;
    ready(tab, "d.open && d.presentation === 'floating'").await?;
    expanded(tab, true, false).await?;
    tab.mouse_move(2., 2.).await?;
    tab.settle().await?;
    let opened = bounds(tab, FACE).await?;
    check!(
        !near(closed[2], opened[2]) && opened[2] >= 55.,
        "open close face reaches the stable native close size"
    );
    let open_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_style(&open_dom, FACE, "background")?,
        highlight,
        "native close face uses measured Highlight"
    );
    check_eq!(
        contour_color(&open_dom, ICON)?,
        highlight_text,
        "native close icon uses measured HighlightText"
    );

    let pill = bounds(tab, &item_part(0, "face")).await?;
    let pill_style = node_style(&open_dom, &item_part(0, "face"), "background")?;
    check_eq!(
        pill_style,
        button_face,
        "enabled native pill uses ButtonFace"
    );
    check_eq!(
        node_style(&open_dom, &item_part(0, "label"), "foreground")?,
        button_text,
        "enabled native pill label uses ButtonText"
    );
    let disabled_id = ITEMS[2];
    let disabled_face = item_part(2, "face");
    let disabled_label = item_part(2, "label");
    check_eq!(
        node_style(&open_dom, &disabled_face, "background")?,
        canvas,
        "disabled native pill uses Canvas"
    );
    check_eq!(
        node_style(&open_dom, &disabled_label, "foreground")?,
        gray,
        "disabled native pill label uses measured GrayText"
    );

    focus(tab, ITEMS[0]).await?;
    let focused = bounds(tab, &item_part(0, "focus-ring")).await?;
    check!(
        contains(bounds(tab, LIST).await?, focused),
        "native focus ring stays within its clipped list"
    );
    let forced_image = capture(env, tab, "floating-open-forced").await?;
    let close_pixel = face_pixel(&forced_image, opened).await?;
    check!(
        color_distance(close_pixel, over(page, highlight)) <= 10,
        "native close face paints Highlight {highlight:?} over {page:?}, got {close_pixel:?} at {opened:?}"
    );
    let pill_pixel = face_pixel(&forced_image, pill).await?;
    check!(
        color_distance(pill_pixel, over(page, pill_style)) <= 8,
        "native enabled pill pixels use measured ButtonFace"
    );
    let label_ink = ink_count(
        &forced_image,
        bounds(tab, &item_part(0, "label")).await?,
        over(page, button_text),
    )?;
    check!(
        label_ink > 0,
        "native pill label paints measured ButtonText"
    );
    let focus_ink = ink_count(&forced_image, focused, rgb(canvas_text))?;
    check!(focus_ink > 0, "native keyboard focus paints CanvasText");
    let focused_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_style(&focused_dom, &item_part(0, "focus-ring"), "border_color")?,
        canvas_text,
        "native keyboard focus uses measured CanvasText"
    );
    let disabled_image = capture(env, tab, "floating-disabled-forced").await?;
    check!(
        color_distance(
            face_pixel(&disabled_image, bounds(tab, &disabled_face).await?).await?,
            rgb(canvas),
        ) <= 8,
        "disabled native face paints Canvas"
    );
    check!(
        ink_count(
            &disabled_image,
            bounds(tab, &disabled_label).await?,
            over(page, gray),
        )? > 0,
        "disabled native label paints measured GrayText"
    );

    let ax_trigger = ax(tab, "button", CLOSE_NAME).await?;
    check_eq!(
        ax_property(&ax_trigger, "expanded"),
        Some(&json!(true)),
        "Chrome AX reports the floating trigger expanded"
    );
    let ax_menu = ax(tab, "group", MENU_NAME).await?;
    let ax_disabled = ax(tab, "button", LABELS[2]).await?;
    check_eq!(
        ax_property(&ax_disabled, "disabled"),
        Some(&json!(true)),
        "Chrome AX reports the disabled native pill"
    );
    let before = data(tab).await?["actions"].clone();
    click(tab, disabled_id).await?;
    check_eq!(
        data(tab).await?["actions"],
        before,
        "disabled native pill activation is inert"
    );
    click(tab, ITEMS[0]).await?;
    ready(tab, "!d.open").await?;
    let after = data(tab).await?;
    check_eq!(
        after["actions"][0],
        before[0].as_u64().unwrap_or(0) + 1,
        "enabled native pill activation runs exactly once and closes the menu"
    );
    let closed_again = bounds(tab, FACE).await?;
    check!(
        near(closed_again[2], closed[2]) && near(closed_again[3], closed[3]),
        "native close restores the original face dimensions"
    );

    media_scheme(tab, false, false, Some("light")).await?;
    let normal = contrast(tab, "normal").await?;
    let restored = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_style(&restored, FACE, "background")?,
        normal_fill,
        "normal mode restores the authored closed FAB palette"
    );
    check!(
        near(bounds(tab, FACE).await?[2], closed[2]),
        "normal restore keeps the closed FAB dimensions"
    );
    focus(tab, "fab-menu-demo-back").await?;
    tab.mouse_move(2., 2.).await?;
    let normal_image = capture(env, tab, "floating-normal-restored").await?;
    check!(
        color_distance(
            face_pixel(&normal_image, bounds(tab, FACE).await?).await?,
            over(rgb(normal_page), normal_fill),
        ) <= 10,
        "normal restore repaints the closed FAB with its authored palette"
    );
    Ok(
        json!({"css":css,"closed":closed,"opened":opened,"restored":closed_again,
        "closed_pixel":closed_pixel,"close_pixel":close_pixel,"pill_pixel":pill_pixel,"pill_label_ink":label_ink,
        "focus_ink":focus_ink,"trigger_ax":ax_trigger,"menu_ax":ax_menu,"disabled_ax":ax_disabled,
        "actions_before":before,"actions_after":after["actions"],"normal":normal}),
    )
}

async fn web_system_colors(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(
        STEPS[1],
        "Anchored FAB Menu keeps forced Canvas roles and returns to its normal palette at compact dark RTL 200 percent",
    );
    open_fixture(tab, url).await?;
    presentation(tab, "web").await?;
    theme(tab, true).await?;
    click(tab, "fab-menu-demo-rtl").await?;
    until(tab, "s.fab_menu.rtl").await?;
    click(tab, "fab-menu-demo-large-text").await?;
    until(tab, "s.fab_menu.text_scale === 2").await?;
    choose(tab, "size", "large", "d.size === 'large'").await?;
    item_count(tab, 6).await?;
    resize_page(tab, 320, 360).await?;

    contrast(tab, "normal").await?;
    focus(tab, TRIGGER).await?;
    tab.press("Enter").await?;
    ready(tab, "d.open && d.presentation === 'web'").await?;
    expanded(tab, true, true).await?;
    focused(tab, ITEMS[0]).await?;
    let normal_open_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let normal_fill = node_style(&normal_open_dom, PANEL, "background")?;
    let normal_page = node_style(&normal_open_dom, "fab-menu-demo-page", "background")?;

    let (_, css) = measure_css(tab, "dark").await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let highlight = css_role(&css, "highlight", "background")?;
    let highlight_text = css_role(&css, "highlight", "foreground")?;
    let gray = rgba(&css["disabled_text"]["rgba"])?;
    ready(tab, "d.open && d.presentation === 'web'").await?;
    expanded(tab, true, true).await?;
    focused(tab, ITEMS[0]).await?;
    let trigger = bounds(tab, FACE).await?;
    let popup = bounds(tab, PANEL).await?;
    let scroll_list = bounds(tab, PANEL).await?;
    check!(
        contains([0., 0., 320., 360.], popup),
        "forced compact Web popup stays inside the viewport"
    );
    let forced_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_style(&forced_dom, FACE, "background")?,
        highlight,
        "open Web trigger uses measured Highlight"
    );
    check_eq!(
        contour_color(&forced_dom, ICON)?,
        highlight_text,
        "open Web trigger icon uses measured HighlightText"
    );
    check_eq!(
        node_style(&forced_dom, PANEL, "background")?,
        canvas,
        "Web popup uses measured Canvas"
    );
    check_eq!(
        node_style(&forced_dom, PANEL, "border_color")?,
        canvas_text,
        "Web popup edge uses measured CanvasText"
    );
    for i in [0, 1, 3, 4, 5] {
        check_eq!(
            rgba(&web_item_label(&forced_dom, ITEMS[i])?.0["style"]["foreground"])?,
            canvas_text,
            "Web menu item {i} uses CanvasText"
        );
    }
    check_eq!(
        rgba(&web_item_label(&forced_dom, ITEMS[2])?.0["style"]["foreground"])?,
        gray,
        "disabled Web item uses measured GrayText"
    );

    let ax_trigger = ax(tab, "button", OPEN_NAME).await?;
    check_eq!(
        ax_property(&ax_trigger, "expanded"),
        Some(&json!(true)),
        "Chrome AX reports Web menu expanded"
    );
    check_eq!(
        ax_property(&ax_trigger, "hasPopup"),
        Some(&json!("menu")),
        "Chrome AX reports a menu popup"
    );
    let ax_menu = ax(tab, "menu", MENU_NAME).await?;
    let ax_item = ax(tab, "menuitem", LABELS[0]).await?;
    let ax_disabled = ax(tab, "menuitem", LABELS[2]).await?;
    check_eq!(
        ax_property(&ax_disabled, "disabled"),
        Some(&json!(true)),
        "Chrome AX reports disabled Web item"
    );

    focus(tab, ITEMS[0]).await?;
    tab.press("ArrowDown").await?;
    focused(tab, ITEMS[1]).await?;
    tab.press("ArrowDown").await?;
    focused(tab, ITEMS[3]).await?;
    let focused_row = bounds(tab, ITEMS[3]).await?;
    check!(
        contains(scroll_list, focused_row) && focused_row[3] >= 48.,
        "keyboard navigation skips disabled item and keeps the focused target in the popup"
    );
    let forced_image = capture(env, tab, "web-compact-forced").await?;
    let focused_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let panel_pixel = forced_image.sample(popup[0] + popup[2] / 2., popup[1] + 5.)?;
    check!(
        color_distance(panel_pixel, rgb(canvas)) <= 8,
        "forced popup pixel paints measured Canvas"
    );
    check!(
        ink_count(
            &forced_image,
            web_item_label(&focused_dom, ITEMS[3])?.1,
            rgb(canvas_text)
        )? > 0,
        "focused Web label paints CanvasText"
    );
    let trigger_pixel = forced_image.sample(
        trigger[0] + trigger[2] * 0.25,
        trigger[1] + trigger[3] * 0.2,
    )?;
    check!(
        color_distance(trigger_pixel, over(rgb(canvas), highlight)) <= 10,
        "open trigger pixels composite Highlight over Canvas"
    );

    let counts_before = data(tab).await?["actions"].clone();
    click(tab, ITEMS[2]).await?;
    check_eq!(
        data(tab).await?["actions"],
        counts_before,
        "disabled Web item activation is inert"
    );
    ready(tab, "d.open").await?;
    let pointer_focus = state(tab).await?["focused"].clone();
    check!(
        pointer_focus == json!(PANEL) || pointer_focus == json!(ITEMS[3]),
        "pointer focus stays in the overlay and skips the disabled item"
    );
    focus(tab, ITEMS[3]).await?;
    tab.mouse_move(2., 2.).await?;
    let open_geometry = [bounds(tab, FACE).await?, bounds(tab, PANEL).await?];

    media_scheme(tab, false, false, Some("dark")).await?;
    let normal = contrast(tab, "normal").await?;
    let normal_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        node_style(&normal_dom, PANEL, "background")?,
        normal_fill,
        "normal restore returns the authored Web popup surface"
    );
    let normal_trigger = bounds(tab, FACE).await?;
    let normal_popup = bounds(tab, PANEL).await?;
    check!(
        normal_trigger
            .iter()
            .zip(open_geometry[0])
            .all(|(a, b)| near(*a, b))
            && normal_popup
                .iter()
                .zip(open_geometry[1])
                .all(|(a, b)| near(*a, b)),
        "normal restore keeps the open compact geometry"
    );
    focused(tab, ITEMS[3]).await?;
    let normal_image = capture(env, tab, "web-compact-normal-restored").await?;
    let normal_panel_pixel = normal_image.sample(popup[0] + popup[2] / 2., popup[1] + 5.)?;
    check!(
        color_distance(normal_panel_pixel, over(rgb(normal_page), normal_fill),) <= 8
            && color_distance(normal_panel_pixel, panel_pixel) > 8,
        "normal restore repaints the same popup pose with its authored surface"
    );
    tab.press("Escape").await?;
    until(tab, "!s.fab_menu.open").await?;
    focused(tab, TRIGGER).await?;
    expanded(tab, false, true).await?;
    Ok(
        json!({"css":css,"trigger":trigger,"popup":popup,"focused_row":focused_row,
        "trigger_pixel":trigger_pixel,"panel_pixel":panel_pixel,"normal_panel_pixel":normal_panel_pixel,
        "trigger_ax":ax_trigger,"menu_ax":ax_menu,"item_ax":ax_item,"disabled_ax":ax_disabled,
        "actions":counts_before,"normal":normal,"restored_geometry":open_geometry}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    let result = async {
        let floating = floating_system_colors(env, &tab, url).await?;
        let web = web_system_colors(env, &tab, url).await?;
        let errors = tab.errors();
        check!(
            errors.is_empty(),
            "FAB Menu system-color page errors: {errors:?}"
        );
        env.write_json(
            "browser-material-fab-menu-system-colors.json",
            &json!({"browser":chrome.version,"M494":floating,"M495":web,"errors":errors}),
        )
    }
    .await;
    if let Err(error) = &result {
        let _ = env.write_json(
            "material-fab-menu-system-failure.json",
            &json!({
                "error":format!("{error:#}"),
                "state":data(&tab).await.ok(),
                "frame":tab.eval_json("window.gallery.export_dom()").await.ok()
            }),
        );
        let _ = tab
            .screenshot(&env.artifact("material-fab-menu-system-failure.png"))
            .await;
    }
    result
}
