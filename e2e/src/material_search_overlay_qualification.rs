//! Search's additional forced-color and trusted-touch qualification.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_list_corners::{freeze, tick};
use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, focused, near, projected, resize,
};
use super::material_web_contrast::{contrast, media, media_scheme, palette_with_disabled};
use super::material_web_contrast_png::{CanvasPng, Rect, Rgb};
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "search-overlay-demo-show";
const SECTION: &str = "section-1";
const OPENER: &str = "search-overlay-demo-opener";
const OPENER_LABEL: &str = "search-overlay-demo-opener-label";
const ANCHOR: &str = "search-overlay-demo-anchor";
const DIALOG: &str = "search-overlay-demo-dialog";
const BAR: &str = "search-overlay-demo-bar";
const RESULTS: &str = "search-overlay-demo-results";
const INPUT: &str = "search-overlay-demo-input";
const BACK: &str = "search-overlay-demo-back";
const CLEAR: &str = "search-overlay-demo-clear";
const STATUS: &str = "search-overlay-demo-status";
const DESIGN: &str = "search-doc-design";
const ARCHIVE: &str = "search-doc-archive";
const REVIEW: &str = "search-doc-review";
const ARCHIVE_HEADLINE: &str = "search-doc-archive-headline";
const ARCHIVE_SUPPORTING: &str = "search-doc-archive-supporting";
const EDITOR: &str = "document.getElementById('surface-text-input')";

type Rgba = [u8; 4];
pub(super) const STEPS: [&str; 1] = ["M472"];

fn rgba(value: &Value, label: &str) -> Result<Rgba> {
    serde_json::from_value(value.clone()).with_context(|| format!("{label} is RGBA"))
}

fn rgb(value: &Value, label: &str) -> Result<Rgb> {
    let [red, green, blue, alpha] = rgba(value, label)?;
    check_eq!(alpha, 255, "{label} is opaque");
    Ok([red, green, blue])
}

fn blend(under: Rgb, over: Rgb, alpha: u8) -> Rgb {
    std::array::from_fn(|index| {
        ((u16::from(under[index]) * u16::from(255 - alpha)
            + u16::from(over[index]) * u16::from(alpha)
            + 127)
            / 255) as u8
    })
}

fn color_distance(left: Rgb, right: Rgb) -> u16 {
    left.into_iter()
        .zip(right)
        .map(|(left, right)| u16::from(left.abs_diff(right)))
        .sum()
}

async fn interaction(tab: &Tab) -> Result<Value> {
    tab.eval("JSON.parse(window.gallery.export_dom()).interaction")
        .await
}

async fn wait_ms(tab: &Tab, ms: u16) -> Result<()> {
    tab.eval(&format!(
        "new Promise(resolve => setTimeout(resolve, {ms}))"
    ))
    .await?;
    tab.settle().await
}

async fn tab_focus(tab: &Tab, id: &str) -> Result<()> {
    for _ in 0..32 {
        tab.press("Tab").await?;
        if interaction(tab).await?["focused"] == id {
            focused(tab, id).await?;
            return Ok(());
        }
    }
    anyhow::bail!("Tab did not reach Search opener {id}")
}

async fn node(tab: &Tab, id: &str) -> Result<Value> {
    tab.eval(&format!(
        "JSON.parse(window.gallery.export_dom()).dom.nodes.find(n => n.stable_id === {})",
        js(id)
    ))
    .await
}

async fn edit_focus(tab: &Tab) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(INPUT))).await?;
    tab.wait_for(&format!(
        "document.activeElement === {EDITOR} && {EDITOR}.getAttribute('aria-label') === '搜尋文件'"
    ))
    .await?;
    tab.settle().await
}

async fn route(tab: &Tab, url: &str) -> Result<()> {
    tab.viewport(960, 1844).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1800).await?;
    activate(tab, SECTION).await?;
    until(tab, "s.section === 1").await?;
    activate(tab, SHOW).await?;
    tab.wait_for(&format!("{} !== null", projected(OPENER)))
        .await
}

async fn set_query(tab: &Tab, query: &str) -> Result<()> {
    edit_focus(tab).await?;
    tab.shortcut("a").await?;
    if query.is_empty() {
        tab.press("Backspace").await?;
    } else {
        tab.insert_text(query).await?;
    }
    until(tab, &format!("s.search_overlay.query === {}", js(query))).await?;
    tab.settle().await
}

async fn media_touch(tab: &Tab, enabled: bool) -> Result<()> {
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":enabled,"maxTouchPoints":1}),
    )
    .await?;
    Ok(())
}

async fn dispatch_touch(tab: &Tab, kind: &str, position: Option<(f64, f64)>) -> Result<()> {
    let points = position
        .map(|(x, y)| json!([{"x":x,"y":y,"id":1}]))
        .unwrap_or_else(|| json!([]));
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":kind,"touchPoints":points}),
    )
    .await?;
    Ok(())
}

async fn trusted_tap(tab: &Tab, id: &str, results: Rect) -> Result<()> {
    let target = point(tab, id).await?;
    check!(
        (target.canvas[0] + results[0]..target.canvas[0] + results[0] + results[2])
            .contains(&target.x)
            && (target.canvas[1] + results[1]..target.canvas[1] + results[1] + results[3])
                .contains(&target.y),
        "touch target {id} is visible inside the results viewport: {:?}",
        target.b
    );
    dispatch_touch(tab, "touchStart", Some((target.x, target.y))).await?;
    tab.settle().await?;
    dispatch_touch(tab, "touchEnd", None).await?;
    tab.settle().await
}

async fn trusted_scroll(tab: &Tab, results: Rect, start: Rect) -> Result<()> {
    let view = tab.canvas_box().await?;
    let x = view[0] + start[0] + start[2] / 2.;
    let results_top = view[1] + results[1];
    let results_bottom = results_top + results[3];
    let visible_top = (view[1] + start[1]).max(results_top);
    let visible_bottom = (view[1] + start[1] + start[3]).min(results_bottom);
    let start_y = (visible_top + visible_bottom) / 2.;
    check!(
        x >= view[0] + results[0]
            && x <= view[0] + results[0] + results[2]
            && visible_bottom > visible_top,
        "touch drag begins inside the visible portion of the result: {start:?} in {results:?}"
    );
    let end_y = (results_top + 12.).max(start_y - 112.);
    check!(
        start_y - end_y > 20.,
        "the touch drag fits inside the results viewport"
    );
    dispatch_touch(tab, "touchStart", Some((x, start_y))).await?;
    tab.settle().await?;
    dispatch_touch(tab, "touchMove", Some((x, (start_y + end_y) * 0.5))).await?;
    tab.settle().await?;
    dispatch_touch(tab, "touchMove", Some((x, end_y))).await?;
    tab.settle().await
}

async fn browser_editor(tab: &Tab) -> Result<Value> {
    tab.eval(&format!(
        "(() => {{const e={EDITOR}; return {{same:e===window.__searchQualificationEditor,value:e.value,start:e.selectionStart,end:e.selectionEnd,direction:e.selectionDirection}}}})()"
    ))
    .await
}

async fn search_status(tab: &Tab, expected: &str, expect_announcement: bool) -> Result<Value> {
    let status = projected(STATUS);
    let value = js(expected);
    let expression = format!(
        r#"(() => {{
          const current = {status};
          const region = document.querySelector('#surface-accessibility [aria-live="polite"]');
          return current?.getAttribute('role') === 'status' &&
            current.textContent.trim() === {value} && region &&
            (!{expect_announcement} || region.textContent.includes({value})) ? {{
            text: current.textContent, role: current.getAttribute('role'),
            projection_live: current.getAttribute('aria-live'),
            live_text: region.textContent, live: region.getAttribute('aria-live')
          }} : null;
        }})()"#
    );
    tab.wait_for(&format!("Boolean({expression})")).await?;
    let status = tab.eval(&expression).await?;
    check!(
        status["projection_live"] == "off" && status["live"] == "polite",
        "the result count uses the polite live region without a duplicate live announcement"
    );
    Ok(status)
}

async fn opener_profile(env: &Env, tab: &Tab, profile: &str, rtl: bool) -> Result<Value> {
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[
            {"name":"forced-colors","value":"none"},
            {"name":"prefers-reduced-motion","value":"no-preference"},
            {"name":"prefers-color-scheme","value":if rtl { "dark" } else { "light" }}
        ]}),
    )
    .await?;
    tab.wait_for("matchMedia('(prefers-reduced-motion: no-preference)').matches")
        .await?;
    tab.settle().await?;
    let icon_id = format!("{OPENER}-icon");
    let opener = bounds(tab, OPENER).await?;
    let icon = bounds(tab, &icon_id).await?;
    let label = bounds(tab, OPENER_LABEL).await?;
    let anchor = bounds(tab, ANCHOR).await?;
    check_eq!(
        opener[3],
        56.,
        "collapsed Search opener keeps its 56 dp hit height"
    );
    check_eq!(anchor[3], 56., "Search anchor keeps its 56 dp height");
    check!(
        (icon[2] - 24.).abs() <= 0.25 && (icon[3] - 24.).abs() <= 0.25,
        "the stable Search vector is 24 dp: {icon:?}"
    );
    if rtl {
        check!(
            (opener[0] + opener[2] - icon[0] - icon[2] - 16.).abs() <= 0.75
                && label[0] + label[2] <= icon[0],
            "the Search icon sits at the RTL logical start before the label"
        );
    } else {
        check!(
            (icon[0] - opener[0] - 16.).abs() <= 0.75 && icon[0] + icon[2] <= label[0],
            "the Search icon sits at the LTR logical start before the label"
        );
    }
    let gap = if rtl {
        icon[0] - label[0] - label[2]
    } else {
        label[0] - icon[0] - icon[2]
    };
    check!(
        near(gap, 16.),
        "resting Search leaves 16 dp from the vector to the text: {gap}"
    );
    let opener_node = node(tab, OPENER).await?;
    let icon_ink = rgb(
        &opener_node["style"]["state_layer"],
        "Search opener state-layer ink",
    )?;
    check_eq!(
        opener_node["state_layer_alphas"],
        json!([20, 20, 26]),
        "Search opener uses the specified hover, focus, and press layer alphas"
    );
    let colors = &state(tab).await?["display_contrast"]["theme"];
    check_eq!(
        icon_ink,
        rgb(&colors["on_surface"], "OnSurface")?,
        "the leading Search icon and its state layer use OnSurface"
    );
    let rest = CanvasPng::capture(env, tab, &format!("search-opener-{profile}-rest")).await?;
    let icon_pixels = rest.count_color(icon, icon_ink)?;
    check!(
        icon_pixels > 0,
        "the Search vector paints its semantic ink: {icon_pixels} pixels"
    );
    let background = rgb(
        &opener_node["style"]["background"],
        "Search opener background",
    )?;
    let state_layer = rgb(
        &opener_node["style"]["state_layer"],
        "Search opener state layer",
    )?;
    let layer_sample = [opener[0] + opener[2] * 0.5, opener[1] + 8.];
    let normal_pixel = rest.sample(layer_sample[0], layer_sample[1])?;

    let canvas = tab.canvas_box().await?;
    let center = point(tab, OPENER).await?;
    tab.mouse_move(center.x, center.y).await?;
    wait_ms(tab, 180).await?;
    let hover = CanvasPng::capture(env, tab, &format!("search-opener-{profile}-hover")).await?;
    let hovered = interaction(tab).await?;
    check_eq!(
        hovered["hovered"],
        OPENER,
        "real pointer input hovers the whole Search opener"
    );
    let hover_pixel = hover.sample(layer_sample[0], layer_sample[1])?;
    let expected_hover = blend(background, state_layer, 20);
    check!(
        color_distance(hover_pixel, expected_hover) <= 5,
        "hover paints the 8 percent state layer: got {hover_pixel:?}, expected {expected_hover:?}"
    );

    tab.mouse_move(canvas[0] + 2., canvas[1] + 2.).await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.hovered !== {}",
        js(OPENER)
    ))
    .await?;
    tab_focus(tab, OPENER).await?;
    wait_ms(tab, 180).await?;
    let focused_png =
        CanvasPng::capture(env, tab, &format!("search-opener-{profile}-focus")).await?;
    let focus_state = interaction(tab).await?;
    check_eq!(
        focus_state["focused"],
        OPENER,
        "Tab moves keyboard focus to Search opener"
    );
    let focus_pixel = focused_png.sample(layer_sample[0], layer_sample[1])?;
    let expected_focus = blend(background, state_layer, 20);
    check!(
        color_distance(focus_pixel, expected_focus) <= 5,
        "keyboard focus paints the 8 percent state layer: got {focus_pixel:?}, expected {expected_focus:?}"
    );
    let mid_x = opener[0] + opener[2] * 0.5;
    let focus_edge = rgb(&colors["focus"], "focus indicator")?;
    for offset in [2.5, 3.5, 4.5] {
        check_eq!(
            focused_png.sample(mid_x, opener[1] - offset)?,
            focus_edge,
            "the three exterior dp paint the keyboard focus stroke"
        );
    }
    for offset in [0.5, 1.5, 5.5] {
        check_eq!(
            focused_png.sample(mid_x, opener[1] - offset)?,
            rest.sample(mid_x, opener[1] - offset)?,
            "the keyboard stroke keeps two clear dp next to the face"
        );
    }

    let press_at = [opener[0] + opener[2] * 0.30, opener[1] + 10.];
    let far = [opener[0] + opener[2] * 0.80, press_at[1]];
    freeze(tab).await?;
    tab.mouse_move(canvas[0] + press_at[0], canvas[1] + press_at[1])
        .await?;
    tab.mouse_down().await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(OPENER)
    ))
    .await?;
    let first =
        CanvasPng::capture(env, tab, &format!("search-opener-{profile}-held-first")).await?;
    tick(tab, 46).await?;
    let held = CanvasPng::capture(env, tab, &format!("search-opener-{profile}-held")).await?;
    let held_state = interaction(tab).await?;
    check_eq!(
        held_state["pressed"],
        OPENER,
        "one real mouse contact holds the opener"
    );
    let first_near = first.sample(press_at[0], press_at[1])?;
    let first_far = first.sample(far[0], far[1])?;
    let held_near = held.sample(press_at[0], press_at[1])?;
    let held_far = held.sample(far[0], far[1])?;
    check!(
        color_distance(held_near, first_near) > color_distance(held_far, first_far) + 5,
        "the first press wave changes the contact region before the far side: near {first_near:?}->{held_near:?}, far {first_far:?}->{held_far:?}"
    );
    check_eq!(
        state(tab).await?["search_overlay"]["open"],
        false,
        "holding the pointer does not open Search before release"
    );
    tab.eval("delete performance.now").await?;
    tab.mouse_up().await?;
    until(
        tab,
        "s.search_overlay.open && s.search_overlay.motion.progress === 1 && !s.search_overlay.motion.moving",
    )
    .await?;
    edit_focus(tab).await?;

    click(tab, BACK).await?;
    until(tab, "s.focused === 'search-overlay-demo-opener' && !s.search_overlay.open && !s.search_overlay.motion.moving").await?;
    tab.mouse_move(canvas[0] + 2., canvas[1] + 2.).await?;
    wait_ms(tab, 220).await?;
    let returned =
        CanvasPng::capture(env, tab, &format!("search-opener-{profile}-pointer-return")).await?;
    check_eq!(
        returned.sample(mid_x, opener[1] - 3.5)?,
        rest.sample(mid_x, opener[1] - 3.5)?,
        "a pointer dismissal restores logical opener focus without an exterior stroke"
    );
    check_eq!(
        returned.sample(layer_sample[0], layer_sample[1])?,
        normal_pixel,
        "after the pointer leaves, the opener rests without the keyboard tint"
    );
    activate(tab, OPENER).await?;
    until(
        tab,
        "s.search_overlay.open && s.search_overlay.motion.progress === 1",
    )
    .await?;
    edit_focus(tab).await?;

    Ok(json!({
        "profile":profile,"rtl":rtl,"opener":opener,"anchor":anchor,"icon":icon,"label":label,
        "semantic_icon_ink":icon_ink,"icon_ink_pixels":icon_pixels,"background":background,
        "state_layer":state_layer,"state_layer_alphas":opener_node["state_layer_alphas"],
        "rest_pixel":normal_pixel,"layer_sample":layer_sample,
        "hover":{"pixel":hover_pixel,"expected":expected_hover},
        "keyboard_focus":{"pixel":focus_pixel,"expected":expected_focus,"outline_pixel":focus_edge},
        "held_press":{"clock_ms":46,"point":press_at,"far_point":far,
                      "first_near":first_near,"first_far":first_far,
                      "early_near":held_near,"early_far":held_far},
        "captures":{"rest":rest.dimensions(),"hover":hover.dimensions(),
            "focus":focused_png.dimensions(),"held":held.dimensions()}
    }))
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 844, 2.).await?;
    step(
        STEPS[0],
        "compact dark RTL Search resolves system color roles and keeps query, focus, and touch behavior",
    );

    let run: Result<Value> = async {
        media_scheme(&tab, false, false, Some("light")).await?;
        route(&tab, url).await?;
        until(
            &tab,
            "!s.dark && !s.search_overlay.rtl && s.search_overlay.text_scale === 1",
        )
        .await?;
        let opener_wide = opener_profile(env, &tab, "wide-light", false).await?;
        tab.press("Escape").await?;
        until(
            &tab,
            "!s.search_overlay.open && s.search_overlay.motion.progress === 0 && !s.search_overlay.motion.moving",
        )
        .await?;
        for setting in ["theme", "rtl", "large-text"] {
            activate(&tab, &format!("search-overlay-demo-{setting}")).await?;
        }
        until(
            &tab,
            "s.dark && s.search_overlay.rtl && s.search_overlay.text_scale === 2",
        )
        .await?;
        // Keep the closed 200% page tall enough for its stacked settings and
        // Search bar. The open modal then has to reflow to the short viewport.
        resize(&tab, 320, 820).await?;
        let opener_compact = opener_profile(env, &tab, "compact-dark-rtl-200", true).await?;
        resize(&tab, 320, 400).await?;
        set_query(&tab, "設計").await?;
        let anchor_before = bounds(&tab, ANCHOR).await?;
        let opener_before = bounds(&tab, OPENER).await?;
        tab.eval(&format!("window.__searchQualificationEditor={EDITOR}; true"))
            .await?;
        let editor_before = browser_editor(&tab).await?;
        let dialog_before = bounds(&tab, DIALOG).await?;
        let bar_before = bounds(&tab, BAR).await?;
        let input_before = bounds(&tab, INPUT).await?;
        let back_before = bounds(&tab, BACK).await?;
        let clear_before = bounds(&tab, CLEAR).await?;
        let results_before = bounds(&tab, RESULTS).await?;

        let tree_before = ax_tree(&tab).await?;
        let modal_before = ax(&tree_before, "dialog", "搜尋工作區")?.clone();
        check_eq!(
            ax_property(&modal_before, "modal"),
            Some(&json!(true)),
            "Search remains modal before the palette transition"
        );
        let editor_ax_before = ax(&tree_before, "textbox", "搜尋文件")?.clone();
        check_eq!(
            ax_property(&editor_ax_before, "focused"),
            Some(&json!(true)),
            "the named Search editor owns focus"
        );
        let disabled_before = ax(&tree_before, "button", "設計封存")?.clone();
        check_eq!(
            ax_property(&disabled_before, "disabled"),
            Some(&json!(true)),
            "the caller-owned disabled result remains disabled in Chrome AX"
        );
        let status_before = search_status(&tab, "找到 4 筆文件", true).await?;

        let normal_theme_before = contrast(&tab, "normal").await?;
        let normal = CanvasPng::capture(env, &tab, "search-qualification-m472-normal-before").await?;
        let normal_samples = json!({
            "panel_edge":normal.sample(dialog_before[0]+0.5, dialog_before[1]+dialog_before[3]*0.5)?,
            "panel_interior":normal.sample(dialog_before[0]+3.5, dialog_before[1]+dialog_before[3]*0.5)?,
            "field":normal.sample(bar_before[0]+bar_before[2]*0.5, bar_before[1]+bar_before[3]*0.5)?,
            "back_face":normal.sample(back_before[0]+10., back_before[1]+back_before[3]*0.5)?,
            "clear_face":normal.sample(clear_before[0]+10., clear_before[1]+clear_before[3]*0.5)?
        });

        media_scheme(&tab, true, false, Some("dark")).await?;
        let forced_theme = contrast(&tab, "forced").await?;
        let css = palette_with_disabled(&tab, &forced_theme).await?;
        let canvas_bg = rgb(&css["pairs"]["canvas"]["background"], "Canvas")?;
        let canvas_fg = rgb(&css["pairs"]["canvas"]["foreground"], "CanvasText")?;
        let button_bg = rgb(&css["pairs"]["button"]["background"], "ButtonFace")?;
        let button_fg = rgb(&css["pairs"]["button"]["foreground"], "ButtonText")?;
        let gray_text = rgb(&css["disabled_text"]["rgba"], "GrayText")?;
        let field_source = if css["field"].is_object() {
            "Field/FieldText"
        } else {
            "Canvas/CanvasText fallback"
        };
        let (field_bg, field_fg) = if css["field"].is_object() {
            (
                rgb(&css["field"]["background"], "Field")?,
                rgb(&css["field"]["foreground"], "FieldText")?,
            )
        } else {
            (canvas_bg, canvas_fg)
        };

        edit_focus(&tab).await?;
        check_eq!(
            state(&tab).await?["search_overlay"]["query"],
            "設計",
            "the nonempty caller query survives entering forced colors"
        );
        check_eq!(
            browser_editor(&tab).await?,
            editor_before,
            "the same native editor, value, and selection survive entering forced colors"
        );
        check_eq!(bounds(&tab, DIALOG).await?, dialog_before, "modal geometry stays fixed");
        check_eq!(bounds(&tab, ANCHOR).await?, anchor_before, "resting anchor stays fixed");
        check_eq!(bounds(&tab, OPENER).await?, opener_before, "opener geometry stays fixed");
        check_eq!(bounds(&tab, BAR).await?, bar_before, "pinned Search row stays fixed");
        check_eq!(bounds(&tab, INPUT).await?, input_before, "editor geometry stays fixed");
        check_eq!(bounds(&tab, BACK).await?, back_before, "Back target stays fixed");
        check_eq!(bounds(&tab, CLEAR).await?, clear_before, "Clear target stays fixed");
        check_eq!(bounds(&tab, RESULTS).await?, results_before, "results viewport stays fixed");

        let forced = CanvasPng::capture(env, &tab, "search-qualification-m472-forced").await?;
        let [dialog_x, dialog_y, _dialog_w, dialog_h] = dialog_before;
        let panel_edge = forced.sample(dialog_x + 0.5, dialog_y + dialog_h * 0.5)?;
        let panel_inside = forced.sample(dialog_x + 3.5, dialog_y + dialog_h * 0.5)?;
        check_eq!(panel_edge, canvas_fg, "the real modal border paints CanvasText");
        check_eq!(panel_inside, canvas_bg, "the real modal face paints Canvas");

        let input_node = node(&tab, INPUT).await?;
        check_eq!(
            rgb(&input_node["style"]["foreground"], "Search field ink")?,
            field_fg,
            "the focused Search editor uses FieldText or the documented Canvas fallback"
        );
        let field_pixel = forced.sample(
            bar_before[0] + bar_before[2] * 0.5,
            bar_before[1] + bar_before[3] * 0.5,
        )?;
        check_eq!(field_pixel, field_bg, "the visible Search face uses Field or Canvas");
        let field_ink = forced.count_color(input_before, field_fg)?;
        check!(field_ink > 0, "the actual query paints FieldText: {field_ink} pixels");

        let button_samples = |image: &CanvasPng, rect: Rect| -> Result<Value> {
            let [x, y, width, height] = rect;
            let face = image.sample(x + 10., y + height * 0.5)?;
            let edge = image.sample(x + width * 0.5, y + 5.5)?;
            let glyphs = image.count_color([x + 12., y + 12., width - 24., height - 24.], button_fg)?;
            check_eq!(face, button_bg, "actual ButtonFace pixel");
            check_eq!(edge, button_fg, "actual ButtonText button border");
            check!(glyphs > 0, "actual button glyphs use ButtonText: {glyphs} pixels");
            Ok(json!({"face":face,"border":edge,"button_text_pixels":glyphs}))
        };
        check!(
            back_before[2] == 48. && back_before[3] == 48.
                && clear_before[2] == 48. && clear_before[3] == 48.,
            "the Back and Clear targets remain 48 dp"
        );
        let back_paint = button_samples(&forced, back_before)?;
        let clear_paint = button_samples(&forced, clear_before)?;

        let archive = node(&tab, ARCHIVE).await?;
        let archive_headline = node(&tab, ARCHIVE_HEADLINE).await?;
        let archive_support = node(&tab, ARCHIVE_SUPPORTING).await?;
        check_eq!(archive["disabled"], true, "the archived result remains disabled");
        check!(
            archive_headline["text_alignment"] == "Right" && archive_support["text_alignment"] == "Right",
            "the compact RTL result aligns both pieces of copy to its logical start"
        );
        for (label, actual) in [
            ("disabled headline", &archive_headline),
            ("disabled supporting text", &archive_support),
        ] {
            check_eq!(
                rgb(&actual["style"]["foreground"], label)?,
                gray_text,
                "disabled result text uses the browser's actual GrayText"
            );
        }
        let headline_bounds = bounds(&tab, ARCHIVE_HEADLINE).await?;
        let support_bounds = bounds(&tab, ARCHIVE_SUPPORTING).await?;
        let headline_gray = forced.count_color(headline_bounds, gray_text)?;
        let support_gray = forced.count_color(support_bounds, gray_text)?;
        check!(headline_gray > 0, "disabled headline visibly uses GrayText: {headline_gray}");
        check!(support_gray > 0, "disabled supporting text visibly uses GrayText: {support_gray}");

        let [input_x, input_y, input_w, input_h] = input_before;
        let caret = tab.eval_f64s(&format!(
            "(() => {{const c={EDITOR}.getBoundingClientRect(),s=document.querySelector('canvas').getBoundingClientRect();return [c.x-s.x,c.y-s.y,c.width,c.height]}})()"
        )).await?;
        let [caret_x, caret_y, _, caret_h]: [f64; 4] = caret
            .try_into()
            .map_err(|values| anyhow::anyhow!("expected native editor caret bounds: {values:?}"))?;
        let focus_x = input_x + input_w - 0.75;
        let focus_y = input_y + input_h * 0.5;
        let ring = forced.sample(focus_x, focus_y)?;
        let caret_ink = forced.sample(caret_x + 0.25, caret_y + caret_h * 0.5)?;
        let caret_gap = forced.sample((caret_x + focus_x) * 0.5, caret_y + caret_h * 0.5)?;
        check_eq!(ring, field_fg, "the visible focus edge uses FieldText against Field");
        check_eq!(caret_ink, field_fg, "the visible editor caret uses FieldText");
        check_eq!(caret_gap, field_bg, "a visible field-color gap separates caret and focus");
        check!(
            (focus_x - caret_x).abs() >= 4.,
            "focus and caret occupy separate positions"
        );

        let tree_forced = ax_tree(&tab).await?;
        let modal_forced = ax(&tree_forced, "dialog", "搜尋工作區")?;
        check_eq!(
            ax_property(modal_forced, "modal"),
            Some(&json!(true)),
            "forced colors keep Search modal"
        );
        let editor_forced = ax(&tree_forced, "textbox", "搜尋文件")?;
        check_eq!(
            ax_property(editor_forced, "focused"),
            Some(&json!(true)),
            "forced colors keep focus in the same editor"
        );
        // The browser may remount its live region after a palette change.
        // The unchanged count remains readable without a new announcement.
        let status_forced = search_status(&tab, "找到 4 筆文件", false).await?;
        check_eq!(
            state(&tab).await?["search_overlay"]["query"],
            "設計",
            "forced colors keep the nonempty query"
        );

        media(&tab, false, false).await?;
        let normal_theme = contrast(&tab, "normal").await?;
        check_eq!(
            normal_theme["theme"],
            normal_theme_before["theme"],
            "leaving forced colors restores the original dark theme"
        );
        edit_focus(&tab).await?;
        check_eq!(
            browser_editor(&tab).await?,
            editor_before,
            "normal restoration keeps the same editor and native selection"
        );
        check_eq!(state(&tab).await?["search_overlay"]["query"], "設計", "query restores");
        check_eq!(bounds(&tab, DIALOG).await?, dialog_before, "normal restore keeps modal bounds");
        check_eq!(bounds(&tab, ANCHOR).await?, anchor_before, "normal restore keeps anchor bounds");
        check_eq!(bounds(&tab, OPENER).await?, opener_before, "normal restore keeps opener bounds");
        let restored = CanvasPng::capture(env, &tab, "search-qualification-m472-normal-restored").await?;
        let normal_restored_samples = json!({
            "panel_edge":restored.sample(dialog_before[0]+0.5, dialog_before[1]+dialog_before[3]*0.5)?,
            "panel_interior":restored.sample(dialog_before[0]+3.5, dialog_before[1]+dialog_before[3]*0.5)?,
            "field":restored.sample(bar_before[0]+bar_before[2]*0.5, bar_before[1]+bar_before[3]*0.5)?,
            "back_face":restored.sample(back_before[0]+10., back_before[1]+back_before[3]*0.5)?,
            "clear_face":restored.sample(clear_before[0]+10., clear_before[1]+clear_before[3]*0.5)?
        });
        check_eq!(normal_restored_samples, normal_samples, "normal pixels restore exactly");

        // Empty the query only for the touch-scroll path, then restore the
        // same nonempty query before testing disabled and enabled results.
        set_query(&tab, "").await?;
        let status_recent = search_status(&tab, "近期文件，共 12 筆", true).await?;
        let scroll_before = bounds(&tab, DESIGN).await?;
        let results_rect = bounds(&tab, RESULTS).await?;
        let disabled_drag_start = bounds(&tab, ARCHIVE).await?;
        check!(
            disabled_drag_start[0] + disabled_drag_start[2] * 0.5
                > results_rect[0]
            && disabled_drag_start[0] + disabled_drag_start[2] * 0.5
                < results_rect[0] + results_rect[2]
            && disabled_drag_start[1] + disabled_drag_start[3] * 0.5
                > results_rect[1]
            && disabled_drag_start[1] + disabled_drag_start[3] * 0.5
                < results_rect[1] + results_rect[3],
            "the disabled result center is visible inside the results viewport"
        );
        let bar_before_scroll = bounds(&tab, BAR).await?;
        let back_before_scroll = bounds(&tab, BACK).await?;
        tab.eval(
            "(() => {
                window.__searchQualificationContacts=[];
                const canvas = document.querySelector('canvas');
                for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
                    canvas.addEventListener(kind, event => {
                        if (event.pointerType === 'touch') window.__searchQualificationContacts.push({
                            kind, trusted: event.isTrusted, x: event.clientX, y: event.clientY
                        });
                    }, {capture:true, passive:true});
                }
                return true;
            })()",
        )
        .await?;
        media_touch(&tab, true).await?;
        trusted_scroll(&tab, results_rect, disabled_drag_start).await?;
        let scroll_held = bounds(&tab, DESIGN).await?;
        check!(
            scroll_held[1] < scroll_before[1] - 20.,
            "trusted touch scroll moves the caller's results: {scroll_before:?} -> {scroll_held:?}"
        );
        dispatch_touch(&tab, "touchCancel", None).await?;
        tab.settle().await?;
        check_eq!(bounds(&tab, DESIGN).await?, scroll_before, "touch cancellation restores the result offset");
        edit_focus(&tab).await?;
        let review_drag_start = bounds(&tab, REVIEW).await?;
        trusted_scroll(&tab, results_rect, review_drag_start).await?;
        let scroll_released_at = bounds(&tab, DESIGN).await?;
        dispatch_touch(&tab, "touchEnd", None).await?;
        tab.settle().await?;
        let scroll_after = bounds(&tab, DESIGN).await?;
        check!(
            scroll_after[1] < scroll_before[1] - 20. && scroll_after == scroll_released_at,
            "touch release preserves the enabled Review result drag: {scroll_after:?}"
        );
        check_eq!(bounds(&tab, BAR).await?, bar_before_scroll, "the search bar stays pinned");
        check_eq!(bounds(&tab, BACK).await?, back_before_scroll, "the back control stays pinned");
        edit_focus(&tab).await?;
        check_eq!(
            state(&tab).await?["search_overlay"]["open"],
            true,
            "scrolling results keeps the modal open"
        );
        check_eq!(
            state(&tab).await?["search_overlay"]["selected"],
            Value::Null,
            "scrolling results does not select a document"
        );

        set_query(&tab, "設計").await?;
        until(&tab, "s.search_overlay.result_ids.length === 4").await?;
        tab.press("ArrowDown").await?;
        until(&tab, &format!("s.focused === {}", js(DESIGN))).await?;
        let tap_viewport = bounds(&tab, RESULTS).await?;
        trusted_tap(&tab, ARCHIVE, tap_viewport).await?;
        check_eq!(
            state(&tab).await?["search_overlay"]["open"],
            true,
            "trusted touch on the disabled result keeps Search open"
        );
        check_eq!(
            state(&tab).await?["search_overlay"]["selected"],
            Value::Null,
            "trusted touch cannot select the disabled result"
        );
        check_eq!(
            state(&tab).await?["search_overlay"]["query"],
            "設計",
            "disabled touch preserves the query"
        );
        trusted_tap(&tab, DESIGN, tap_viewport).await?;
        until(
            &tab,
            "!s.search_overlay.open && s.search_overlay.selected === 'search-doc-design'",
        )
        .await?;
        check_eq!(
            state(&tab).await?["search_overlay"]["query"],
            "設計",
            "enabled touch selection preserves the editor query"
        );
        media_touch(&tab, false).await?;
        let contacts = tab.eval("window.__searchQualificationContacts").await?;
        let contacts_log = contacts.as_array().context("trusted touch event log")?;
        let contact_count = |kind: &str| contacts_log.iter().filter(|event| event["kind"] == kind).count();
        check!(
            contacts_log.iter().all(|event| event["trusted"] == true)
                && contact_count("pointerdown") == 4
                && contact_count("pointermove") >= 4
                && contact_count("pointercancel") == 1
                && contact_count("pointerup") == 3,
            "disabled and enabled row drags and two taps deliver trusted touch events: {contacts}"
        );

        let report = json!({
            "step":"M472",
            "profile":{"width_dp":320,"height_dp":400,"scheme":"dark","direction":"rtl","text_scale":2},
            "collapsed_opener":{"wide_light":opener_wide,"compact_dark_rtl_200":opener_compact},
            "query":"設計",
            "role_source":{"field":field_source,"gray_text":"GrayText","button":"ButtonFace/ButtonText","panel":"Canvas/CanvasText"},
            "browser_palette":css,
            "forced_paint":{"panel_edge":panel_edge,"panel_inside":panel_inside,"field":field_pixel,
                "field_text_pixels":field_ink,"back":back_paint,"clear":clear_paint,
                "gray_headline_pixels":headline_gray,"gray_supporting_pixels":support_gray,
                "focus":{"ring":ring,"caret":caret_ink,"gap":caret_gap,"separation_dp":(focus_x-caret_x).abs()}},
            "normal_before":normal_samples,"normal_restored":normal_restored_samples,
            "modal":{"before":modal_before,"forced":modal_forced,
                "status":{"normal":status_before,"forced":status_forced,"recent":status_recent},
                "editor_before":editor_ax_before,"editor_forced":editor_forced,"disabled":disabled_before},
            "geometry":{"anchor":anchor_before,"opener":opener_before,"dialog":dialog_before,
                "bar":bar_before,"input":input_before,"back":back_before,"clear":clear_before,
                "results":results_before},
            "touch":{"design_before_scroll":scroll_before,"design_while_held":scroll_held,
                "design_after_scroll":scroll_after,"cancellation_restores_scroll":true,"bar_pinned":true,
                "disabled_drag_start":disabled_drag_start,"review_drag_start":review_drag_start,
                "contacts":contacts,"disabled_result_rejected":true,"design_selected":true},
            "captures":{"normal_before":normal.dimensions(),"forced":forced.dimensions(),"normal_restored":restored.dimensions()}
        });
        std::fs::write(
            env.artifact("material-search-qualification-m472.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        Ok(report)
    }
    .await;

    if let Err(error) = run {
        let live = tab
            .eval(
                "[...document.querySelectorAll('[aria-live]')].map(n=>({\
                    role:n.getAttribute('role'),live:n.getAttribute('aria-live'),text:n.textContent}))",
            )
            .await
            .unwrap_or_default();
        let _ = env.write_json(
            "material-search-qualification-m472-failure.json",
            &json!({"error":format!("{error:#}"),"live":live,"state":state(&tab).await.unwrap_or_default(),
                "contacts":tab.eval("window.__searchQualificationContacts").await.unwrap_or_default(),
                "ax":ax_tree(&tab).await.unwrap_or_default(),"page_errors":tab.errors()}),
        );
        let _ = tab
            .screenshot(&env.artifact("material-search-qualification-m472-failure.png"))
            .await;
        media_touch(&tab, false).await.ok();
        media(&tab, false, false).await.ok();
        return Err(error.context("M472 Search system colors and trusted touch"));
    }
    Ok(())
}
