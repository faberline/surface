//! Card descendant clipping through Chromium WebGPU and trusted input.

use super::{accessibility_button, ax_boolean, bounds, contains, distance, dom, focus, focused};
use super::{ready, resize, rgb, select, wheel_at, Image, Rect};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::material::{click, state, until};
use crate::{check, check_eq, Env};
use anyhow::Result;
use serde_json::{json, Value};

pub(in crate::material) const ARTWORK_STEPS: [&str; 2] = ["M439", "M440"];

const PAGE: &str = "card-artwork-demo-page";
const SCROLL: &str = "card-artwork-demo-scroll";
const FILLED: &str = "card-artwork-filled";
const ELEVATED: &str = "card-artwork-elevated";
const OUTLINED: &str = "card-artwork-outlined";
const INDEPENDENT: &str = "card-artwork-filled-independent-action";
const ELEVATED_NAME: &str = "紐西蘭上空，開啟地球影像";
const OUTLINED_NAME: &str = "藍色彈珠，選取卡片";
const PROBE_YELLOW: [u8; 3] = [250, 205, 41];
const FEEDBACK_COLUMNS: [f64; 4] = [0.25, 0.40, 0.55, 0.70];
const FEEDBACK_ROWS: [f64; 4] = [0.28, 0.42, 0.57, 0.72];

async fn open(tab: &Tab, compact: bool) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    select(tab, "card-artwork-fixture-toggle", "d.artwork_open").await?;
    if compact {
        select(tab, "card-artwork-direction", "d.artwork_fixture.rtl").await?;
        select(
            tab,
            "card-artwork-large-text",
            "d.artwork_fixture.text_scale === 2",
        )
        .await?;
        click(tab, "card-artwork-theme").await?;
        until(tab, "s.dark").await?;
        resize(tab, 320, 960).await?;
    }
    super::super::material_list_corners::reduced_motion(tab, true).await?;
    tab.mouse_move(1., 1.).await?;
    tab.settle().await
}

fn capture_samples(image: &Image, points: &[[f64; 2]]) -> Result<Vec<[u8; 3]>> {
    points.iter().map(|&[x, y]| image.pixel(x, y)).collect()
}

fn raster(image: &Image, profile: &str, phase: &str, points: &[[f64; 2]]) -> Result<Value> {
    let pixels = capture_samples(image, points)?;
    let samples: Vec<_> = points
        .iter()
        .zip(pixels)
        .map(|(point, rgb)| json!({"point":point,"rgb":rgb}))
        .collect();
    Ok(
        json!({"png":format!("material-card-artwork-{profile}-{phase}.png"),
        "canvas":image.canvas,"samples":samples}),
    )
}

fn image_point([x, y, w, h]: Rect) -> [f64; 2] {
    [x + w * 0.54, y + h * 0.67]
}

async fn reveal_card(tab: &Tab, id: &str, clip: Rect) -> Result<(Rect, Rect)> {
    let initial = bounds(tab, id).await?;
    if !contains(clip, initial) {
        let [x, y, w, h] = clip;
        let center_y = y + h / 2.;
        let card_center_y = initial[1] + initial[3] / 2.;
        wheel_at(tab, x + w / 2., center_y, card_center_y - center_y).await?;
    }
    tab.mouse_move(1., 1.).await?;
    tab.settle().await?;
    let frame = bounds(tab, id).await?;
    check!(
        contains(clip, frame),
        "wheel reveals all of {id}: {frame:?} in {clip:?}"
    );
    Ok((initial, frame))
}

async fn appearance(env: &Env, tab: &Tab, label: &str, clip: Rect) -> Result<Vec<Value>> {
    let background = rgb(&find_node(&dom(tab).await?, PAGE)?["style"]["background"])?;
    let mut pictures = Vec::new();
    for card in [FILLED, ELEVATED, OUTLINED] {
        let (before_scroll, frame) = reveal_card(tab, card, clip).await?;
        let phase = format!("{card}-rest");
        let rest = Image::capture(env, tab, &format!("artwork-{label}-{phase}")).await?;
        let [x, y, w, h] = frame;
        let media = bounds(tab, &format!("{card}-media")).await?;
        let [media_x, media_y, media_w, media_h] = media;
        check!(
            (media_x - x).abs() <= 1.
                && media_x + media_w > x + w + 4.
                && media_y >= y - 1.
                && media_y + media_h <= y + h,
            "{card} art extends beyond the right edge: {media:?} vs {frame:?}"
        );
        if card == OUTLINED {
            check!(
                media_y >= y + 12.,
                "the outlined selection mark has space above its artwork"
            );
        } else {
            check!(
                media_y <= y + 1.,
                "{card} artwork reaches the rounded top corner"
            );
        }
        let points = [
            image_point(media),
            [x + w - 1., y + 1.],
            [x + w + 4., media_y + 1.],
        ];
        let pixels = capture_samples(&rest, &points)?;
        check!(
            distance(pixels[0], background) >= 12,
            "{card} still shows its artwork"
        );
        check!(
            distance(pixels[1], background) <= 10 && distance(pixels[2], background) <= 10,
            "{card} corner and artwork overflow reveal page background: {pixels:?}"
        );
        if card == FILLED {
            check!(
                distance(pixels[0], PROBE_YELLOW) <= 6,
                "opaque probe yellow survives at {:?}: {:?}",
                points[0],
                pixels[0]
            );
        }
        pictures.push(
            json!({"card":card,"before_scroll":before_scroll,"bounds":frame,
            "media_bounds":media,"background":background,"raster":raster(&rest,label,&phase,&points)?}),
        );
    }
    Ok(pictures)
}

async fn artwork_press(env: &Env, tab: &Tab, label: &str, clip: Rect) -> Result<Value> {
    let (_, card) = reveal_card(tab, ELEVATED, clip).await?;
    let media = bounds(tab, &format!("{ELEVATED}-media")).await?;
    let [x, y, w, _] = card;
    let point = [x + w / 2., y + 44.];
    let corner = [x + w - 1., y + 1.];
    let [media_x, media_y, media_w, media_h] = media;
    let points: Vec<_> = FEEDBACK_ROWS
        .into_iter()
        .flat_map(|row| {
            FEEDBACK_COLUMNS
                .into_iter()
                .map(move |column| [media_x + media_w * column, media_y + media_h * row])
        })
        .chain(std::iter::once(corner))
        .collect();
    let rest = Image::capture(env, tab, &format!("artwork-{label}-state-rest")).await?;
    let [cx, cy, _, _] = tab.canvas_box().await?;
    tab.mouse_move(cx + point[0], cy + point[1]).await?;
    tab.settle().await?;
    let hover = Image::capture(env, tab, &format!("artwork-{label}-state-hover")).await?;
    tab.mouse_down().await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(ELEVATED)
    ))
    .await?;
    let press = Image::capture(env, tab, &format!("artwork-{label}-state-press")).await?;
    // A photograph can match the state layer's ink at a single point. Compare
    // the same interior grid in all three captures, away from the card edge.
    let rest_pixels = capture_samples(&rest, &points)?;
    let hover_pixels = capture_samples(&hover, &points)?;
    let press_pixels = capture_samples(&press, &points)?;
    let artwork_count = points.len() - 1;
    let changes = (0..artwork_count)
        .filter(|&i| {
            distance(rest_pixels[i], hover_pixels[i]) >= 4
                && distance(hover_pixels[i], press_pixels[i]) >= 4
        })
        .count();
    check!(
        changes >= 8,
        "hover and press visibly paint over the Elevated card's art at {changes}/{artwork_count} probes"
    );
    // Hover raises the shadow outside the contour. Use the same elevation
    // before and during press to check that the rounded surface stays cut out.
    let rest_corner = rest_pixels[artwork_count];
    let press_corner = press_pixels[artwork_count];
    check!(
        distance(rest_corner, press_corner) <= 4,
        "press keeps the rounded corner open: {rest_corner:?} → {press_corner:?}"
    );
    check_eq!(
        state(tab).await?["cards"]["artwork_fixture"]["elevated_actions"],
        json!(0),
        "held press does not activate the Elevated card"
    );
    tab.mouse_up().await?;
    ready(tab, "d.artwork_fixture.elevated_actions === 1").await?;
    Ok(
        json!({"bounds":card,"media_bounds":media,"changed_artwork_samples":changes,
        "rest":raster(&rest,label,"state-rest",&points)?,
        "hover":raster(&hover,label,"state-hover",&points)?,"press":raster(&press,label,"state-press",&points)?}),
    )
}

async fn keyboard(env: &Env, tab: &Tab, label: &str, clip: Rect) -> Result<Value> {
    // The accessibility projection follows the scroll clip. Inspect each
    // named action after its Card is in view on narrow screens.
    reveal_card(tab, ELEVATED, clip).await?;
    let elevated_ax = accessibility_button(tab, ELEVATED_NAME).await?;
    reveal_card(tab, FILLED, clip).await?;
    let action_ax = accessibility_button(tab, "查看色彩").await?;
    let (_, outline) = reveal_card(tab, OUTLINED, clip).await?;
    let outlined_ax = accessibility_button(tab, OUTLINED_NAME).await?;
    check!(
        ax_boolean(&outlined_ax, "pressed", true),
        "Chrome AX reports the selected card"
    );
    let [x, y, w, _] = outline;
    let points: Vec<_> = (-5..5).map(|dy| [x + w / 2., y + f64::from(dy)]).collect();
    let rest = Image::capture(env, tab, &format!("artwork-{label}-before-focus")).await?;
    focus(tab, OUTLINED).await?;
    let on = Image::capture(env, tab, &format!("artwork-{label}-focus")).await?;
    check_eq!(
        bounds(tab, OUTLINED).await?,
        outline,
        "focusing a visible card keeps its raster coordinates"
    );
    let focused_ax = accessibility_button(tab, OUTLINED_NAME).await?;
    check!(
        ax_boolean(&focused_ax, "focused", true),
        "Chrome AX reports card focus"
    );
    let appearance = &state(tab).await?["display_contrast"]["theme"];
    let ring = rgb(&appearance["focus"])?;
    let stroke = rgb(&appearance["on_surface"])?;
    check!(
        distance(on.pixel(x + w / 2., y - 3.5)?, ring) <= 4
            && distance(on.pixel(x + w / 2., y - 1.)?, ring) > 25,
        "an exterior Secondary focus ring stays separate from the artwork"
    );
    check!(
        distance(on.pixel(x + w / 2., y + 0.5)?, stroke) <= 4
            && distance(rest.pixel(x + w / 2., y + 0.5)?, stroke) > 20,
        "keyboard focus also paints the Outlined card's own OnSurface stroke"
    );
    let before = capture_samples(&rest, &points)?;
    let after = capture_samples(&on, &points)?;
    check!(
        before
            .into_iter()
            .zip(after)
            .any(|(a, b)| distance(a, b) >= 20),
        "keyboard focus paints a visible card edge over artwork"
    );
    check!(
        state(tab).await?["cards"]["artwork_fixture"]["outlined_selected"] == true,
        "moving focus does not toggle the Outlined card"
    );
    tab.press("Space").await?;
    ready(tab, "!d.artwork_fixture.outlined_selected").await?;
    check!(
        ax_boolean(
            &accessibility_button(tab, OUTLINED_NAME).await?,
            "pressed",
            false
        ),
        "Chrome AX reports the cleared selection"
    );
    reveal_card(tab, FILLED, clip).await?;
    focus(tab, INDEPENDENT).await?;
    tab.press("Enter").await?;
    ready(tab, "d.artwork_fixture.filled_actions === 1").await?;
    focused(tab, INDEPENDENT).await?;
    let end = state(tab).await?["cards"]["artwork_fixture"].clone();
    check_eq!(
        end["elevated_actions"],
        json!(1),
        "the independent action does not activate the Elevated card"
    );
    check_eq!(
        end["outlined_selected"],
        json!(false),
        "the independent action does not toggle the Outlined card"
    );
    Ok(
        json!({"initial_ax":[outlined_ax,elevated_ax,action_ax],"focused_ax":focused_ax,
        "before":raster(&rest,label,"before-focus",&points)?,"focus":raster(&on,label,"focus",&points)?,"end":end}),
    )
}

async fn profile(env: &Env, tab: &Tab, compact: bool) -> Result<Value> {
    open(tab, compact).await?;
    let label = if compact {
        "compact-dark-rtl-200"
    } else {
        "wide-light"
    };
    let clip = bounds(tab, SCROLL).await?;
    let dpr = tab.eval("devicePixelRatio").await?;
    check_eq!(dpr.as_f64(), Some(2.), "artwork profile uses DPR 2");
    let pictures = appearance(env, tab, label, clip).await?;
    if compact {
        let before: Rect = serde_json::from_value(pictures[2]["before_scroll"].clone())?;
        check!(
            !contains(clip, before),
            "compact scrolling reveals the Outlined card"
        );
    }
    let pointer = artwork_press(env, tab, label, clip).await?;
    let keyboard = keyboard(env, tab, label, clip).await?;
    Ok(
        json!({"profile":label,"dpr":dpr,"clip":clip,"pictures":pictures,"pointer":pointer,"keyboard":keyboard}),
    )
}

pub(in crate::material) async fn run_artwork(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    step(
        ARTWORK_STEPS[0],
        "Card variants mask oversized artwork and keep focus and press visible",
    );
    let wide = profile(env, &tab, false).await?;
    tab.goto(url).await?;
    step(
        ARTWORK_STEPS[1],
        "dark RTL Card artwork remains usable at 320 dp and 200% text",
    );
    let compact = profile(env, &tab, true).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "card artwork page errors: {errors:?}");
    env.write_json(
        "browser-material-card-artwork.json",
        &json!({"browser":chrome.version,
        "steps":ARTWORK_STEPS,"profiles":[wide,compact],"errors":errors}),
    )
}
