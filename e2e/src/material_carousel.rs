//! Material carousel through Chromium WebGPU and trusted keyboard, wheel and pointer input.

use super::material_time_input::{ax, ax_property, ax_tree};
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

const TRACK: &str = "carousel-track";
const PREV: &str = "carousel-hero-prev";
const NEXT: &str = "carousel-hero-next";
const SHOW_ALL: &str = "carousel-show-all";
const LIST_BACK: &str = "carousel-show-all-back";
const COUNT: usize = 6;
pub(super) const HERO_CONTROL_STEPS: [&str; 2] = ["M411", "M412"];
pub(super) const EMPHASIZED_STEPS: [&str; 2] = ["M431", "M432"];
pub(super) const ARTWORK_STEPS: [&str; 2] = ["M437", "M438"];
pub(super) const PAGINATION_STEPS: [&str; 2] = ["M435", "M436"];
type Rect = [f64; 4];

fn card(index: usize) -> String {
    format!("carousel-card-{index}")
}

async fn carousel(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["carousel"].clone())
}

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.carousel)")).await?;
    tab.settle().await
}

async fn selected(tab: &Tab, index: usize) -> Result<()> {
    ready(
        tab,
        &format!("d.active === {index} && !d.dragging && !d.settling"),
    )
    .await
}

async fn choice(tab: &Tab, kind: &str) -> Result<()> {
    click(tab, &format!("carousel-{kind}")).await?;
    ready(tab, &format!("d.variant === {} && !d.settling", js(kind))).await
}

fn projected(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

async fn focused(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await?;
    tab.wait_for(&format!("document.activeElement === {}", projected(id)))
        .await
}

async fn focus(tab: &Tab, id: &str) -> Result<()> {
    let element = projected(id);
    tab.wait_for(&format!("{element} !== null")).await?;
    tab.eval(&format!("{element}.focus()")).await?;
    focused(tab, id).await
}

async fn current(tab: &Tab) -> Result<usize> {
    Ok(carousel(tab).await?["active"]
        .as_u64()
        .context("active item")? as usize)
}

async fn offset(tab: &Tab) -> Result<f64> {
    carousel(tab).await?["offset"]
        .as_f64()
        .context("carousel offset")
}

async fn changes(tab: &Tab) -> Result<u64> {
    carousel(tab).await?["activations"]
        .as_u64()
        .context("card activation count")
}

async fn start_of_track(tab: &Tab) -> Result<()> {
    let active = current(tab).await?;
    focus(tab, &card(active)).await?;
    tab.press("Home").await?;
    selected(tab, 0).await?;
    focused(tab, &card(0)).await
}

async fn resize(tab: &Tab, width: u32, height: u32) -> Result<()> {
    tab.viewport(width, height + 44).await?;
    tab.wait_for(&format!(
        "(() => {{
            const viewport = JSON.parse(window.gallery.export_dom()).layout?.viewport;
            return viewport?.width === {width} && viewport?.height === {height}
        }})()"
    ))
    .await?;
    tab.settle().await
}

async fn bounds(tab: &Tab, id: &str) -> Result<Rect> {
    point(tab, id)
        .await?
        .b
        .as_slice()
        .try_into()
        .context("four carousel bounds")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.75
}

fn intersect([x, y, w, h]: Rect, [cx, cy, cw, ch]: Rect) -> Rect {
    let left = x.max(cx);
    let top = y.max(cy);
    [
        left,
        top,
        ((x + w).min(cx + cw) - left).max(0.),
        ((y + h).min(cy + ch) - top).max(0.),
    ]
}

fn center(rect: Rect, axis: usize) -> f64 {
    rect[axis] + rect[axis + 2] / 2.
}

async fn visible_card(tab: &Tab, index: usize) -> Result<Rect> {
    let rect = intersect(bounds(tab, TRACK).await?, bounds(tab, &card(index)).await?);
    check!(
        rect[2] > 0. && rect[3] > 0.,
        "card {index} is visible inside the track"
    );
    Ok(rect)
}

async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}

struct Image {
    pixels: Vec<u8>,
    frame: png::OutputInfo,
    channels: usize,
    scale: f64,
    canvas: Rect,
}

impl Image {
    async fn capture(env: &Env, tab: &Tab, label: &str) -> Result<Self> {
        tab.settle().await?;
        let path = env.artifact(&format!("material-carousel-{label}.png"));
        tab.screenshot(&path).await?;
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size().context("PNG buffer size")?];
        let frame = reader.next_frame(&mut pixels)?;
        let channels = match frame.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            other => bail!("unexpected Chrome PNG color type {other:?}"),
        };
        let width = tab
            .eval("innerWidth")
            .await?
            .as_f64()
            .context("window width")?;
        Ok(Self {
            pixels,
            channels,
            scale: f64::from(frame.width) / width,
            frame,
            canvas: tab.canvas_box().await?,
        })
    }

    fn sample(&self, x: f64, y: f64) -> Result<[u8; 3]> {
        let x = ((x + self.canvas[0]) * self.scale).floor() as usize;
        let y = ((y + self.canvas[1]) * self.scale).floor() as usize;
        if x >= self.frame.width as usize || y >= self.frame.height as usize {
            bail!("carousel probe is outside the screenshot");
        }
        let offset = y * self.frame.line_size + x * self.channels;
        Ok(self.pixels[offset..offset + 3].try_into()?)
    }

    fn card_fill(&self, rect: Rect) -> Result<[u8; 3]> {
        self.sample(center(rect, 0), rect[1] + rect[3] * 0.24)
    }
}

fn color_distance(a: [u8; 3], b: [u8; 3]) -> u16 {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

fn item_views(data: &Value, track: Rect) -> Result<Vec<(usize, Rect, Rect)>> {
    let items = data["items"].as_array().context("carousel items array")?;
    check_eq!(items.len(), COUNT, "six stable fixture items");
    let mut visible = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if item["visible"] != true {
            continue;
        }
        let bounds: Rect = serde_json::from_value(item["bounds"].clone()).context("card bounds")?;
        let clipped = intersect(track, bounds);
        check!(
            clipped[2] > 0. && clipped[3] > 0.,
            "visible card {index} intersects the track"
        );
        visible.push((index, bounds, clipped));
    }
    Ok(visible)
}

async fn layouts(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M73",
        "six carousel layouts paint visible cards and constrain them to the track",
    );
    let mut layouts = Vec::new();
    for kind in [
        "multi-browse",
        "uncontained",
        "mixed",
        "hero-start",
        "hero-center",
        "full-screen",
    ] {
        choice(tab, kind).await?;
        start_of_track(tab).await?;
        if kind == "hero-center" {
            tab.press("ArrowRight").await?;
            selected(tab, 1).await?;
            focused(tab, &card(1)).await?;
        }
        let track = bounds(tab, TRACK).await?;
        let data = carousel(tab).await?;
        let visible = item_views(&data, track)?;
        let active = current(tab).await?;
        let primary = visible
            .iter()
            .find(|(id, _, _)| *id == active)
            .context("active card has visible geometry")?
            .2;
        let export = dom(tab).await?;
        check_eq!(
            find_node(&export, TRACK)?["style"]["clip"],
            json!(true),
            "carousel track clips paint"
        );

        match kind {
            "multi-browse" | "mixed" => {
                check!(
                    visible.len() >= 2
                        && visible
                            .iter()
                            .any(|(_, _, rect)| (rect[2] - primary[2]).abs() > 4.),
                    "{kind} shows different card widths"
                );
            }
            "uncontained" => {
                check!(visible.len() >= 2, "uncontained shows multiple cards");
                let whole = visible
                    .iter()
                    .filter(|(_, _, slot)| {
                        slot[0] > track[0] + 0.75 && slot[0] + slot[2] < track[0] + track[2] - 0.75
                    })
                    .collect::<Vec<_>>();
                check!(
                    whole.len() >= 2 && whole.iter().all(|(_, _, slot)| near(slot[2], primary[2])),
                    "uncontained uses equal full item widths beside its clipped peek"
                );
            }
            "hero-start" | "hero-center" => {
                check!(
                    visible
                        .iter()
                        .any(|(id, _, rect)| *id != active && rect[2] > 2. && rect[2] < primary[2]),
                    "{kind} shows a smaller preview next to the hero"
                );
                if kind == "hero-center" {
                    check!(
                        near(center(primary, 0), center(track, 0)),
                        "middle hero centers in the track"
                    );
                } else {
                    check!(
                        primary[0] - track[0] <= 32.,
                        "start hero sits at the logical start"
                    );
                }
            }
            "full-screen" => {
                let preview = bounds(tab, "carousel-portrait-preview").await?;
                check!(
                    track[2] < track[3] && near(center(track, 0), center(preview, 0)),
                    "the complete vertical page fills a centered portrait preview"
                );
                check!(
                    near(primary[2], track[2]) && near(primary[3], track[3]),
                    "full-screen fits one complete card on its vertical page"
                );
                check_eq!(
                    visible.len(),
                    1,
                    "only one full-screen card is visible at a settled page"
                );
            }
            _ => bail!("unknown carousel fixture {kind}"),
        }

        let image = Image::capture(env, tab, &format!("layout-{kind}")).await?;
        let paint = image.card_fill(primary)?;
        let background = image.sample(center(track, 0), track[1] - 3.)?;
        check!(
            color_distance(paint, background) > 24,
            "visible {kind} card paints inside its track"
        );
        if kind != "full-screen" {
            let samples: BTreeSet<_> = visible
                .iter()
                .filter(|(_, _, part)| part[2] > 12.)
                .map(|(_, _, part)| image.card_fill(*part))
                .collect::<Result<_>>()?;
            check!(
                samples.len() >= 2,
                "{kind} shows distinct fitted card paint"
            );
            if kind == "uncontained" {
                let (_, _, clipped) = visible
                    .iter()
                    .find(|(_, _, part)| {
                        near(part[0] + part[2], track[0] + track[2])
                            && part[2] > 12.
                            && part[2] < primary[2] - 4.
                    })
                    .context("uncontained carousel exposes a clipped peek at the right edge")?;
                let edge = track[0] + track[2];
                let y = clipped[1] + clipped[3] * 0.24;
                let before = image.sample(edge - 3., y)?;
                let after = image.sample(edge - 3., track[1] - 3.)?;
                check!(
                    color_distance(before, after) > 24,
                    "WebGPU paints the clipped peek up to the right edge"
                );
            }
            if kind == "multi-browse" {
                let (_, _, clipped) = visible
                    .iter()
                    .max_by(|(_, _, a), (_, _, b)| (a[0] + a[2]).total_cmp(&(b[0] + b[2])))
                    .context("multi-browse has a trailing fitted card")?;
                let edge = clipped[0] + clipped[2];
                let y = clipped[1] + clipped[3] * 0.24;
                check!(
                    near(track[0] + track[2] - edge, 16.)
                        && color_distance(image.sample(edge - 3., y)?, image.sample(edge + 3., y)?)
                            > 24,
                    "multi-browse clips card paint before the 16 dp side space"
                );
            }
        }
        layouts.push(
            json!({"variant":kind,"track":track,"active":active,"items":visible,"paint":paint}),
        );
    }
    Ok(json!(layouts))
}

async fn wheel(tab: &Tab, index: usize, dx: f64, dy: f64) -> Result<()> {
    let visible = visible_card(tab, index).await?;
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(
        canvas[0] + center(visible, 0),
        canvas[1] + center(visible, 1),
    )
    .await?;
    // CDP uses physical wheel units under the emulated device scale.
    let scale = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("device scale")?;
    tab.wheel(dx * scale, dy * scale).await?;
    tab.settle().await
}

async fn pin_clock(tab: &Tab) -> Result<()> {
    tab.eval(
        "(() => {
        const start = Math.ceil(performance.now());
        window.carouselTestElapsed = 0;
        Object.defineProperty(performance, 'now', {
            configurable:true, value: () => start + window.carouselTestElapsed,
        });
    })()",
    )
    .await?;
    Ok(())
}

async fn advance(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.carouselTestElapsed = {ms}"))
        .await?;
    tab.settle().await
}

async fn resume_clock(tab: &Tab) -> Result<()> {
    // Resume real time at the reached timestamp so theme fades stay monotonic.
    tab.eval(
        "(() => {
        const reached = performance.now();
        delete performance.now;
        const now = performance.now.bind(performance);
        const offset = Math.max(0, reached - now());
        Object.defineProperty(performance, 'now', {
            configurable:true, value: () => now() + offset,
        });
    })()",
    )
    .await?;
    Ok(())
}

async fn wheel_journey(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M74",
        "wheel moves cards continuously, snaps only fitted variants, and clamps",
    );
    choice(tab, "uncontained").await?;
    start_of_track(tab).await?;
    tab.eval(
        "(() => {
        window.carouselWheelEvents = [];
        document.addEventListener('wheel', e => {
            if (e.target?.id === 'surface') {
                window.carouselWheelEvents.push({x:e.deltaX,y:e.deltaY,shift:e.shiftKey,trusted:e.isTrusted});
            }
        }, {capture:true,passive:true});
    })()",
    )
    .await?;
    let base = offset(tab).await?;
    let interior = bounds(tab, &card(1)).await?;
    let track = bounds(tab, TRACK).await?;
    let before = changes(tab).await?;
    let increments = [24., 38.];
    let mut samples = Vec::new();
    let mut sum = 0.;
    for dx in increments {
        wheel(tab, 0, dx, 0.).await?;
        sum += dx;
        ready(tab, &format!("Math.abs(d.offset - {}) <= 0.75", base + sum)).await?;
        let after = bounds(tab, &card(1)).await?;
        check!(
            near(interior[0] - after[0], sum)
                && near(interior[2], after[2])
                && bounds(tab, TRACK).await? == track,
            "wheel moves one continuous track without resizing cards"
        );
        samples.push(json!({"offset":offset(tab).await?,"interior":after}));
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    check!(
        near(offset(tab).await?, base + sum),
        "uncontained keeps its free-wheel position after idle"
    );
    Image::capture(env, tab, "uncontained-wheel").await?;
    let shift = crate::keys::key("Shift")?;
    tab.key_down(&shift).await?;
    wheel(tab, 0, 0., 35.).await?;
    tab.key_up(&shift).await?;
    ready(
        tab,
        &format!("Math.abs(d.offset - {}) <= 0.75", base + sum + 35.),
    )
    .await?;
    check!(
        tab.eval(
            "window.carouselWheelEvents.some(e => e.trusted && e.shift && e.x === 0 && e.y > 0)"
        )
        .await?
            == true,
        "Shift and a trusted vertical wheel delta move the horizontal track"
    );
    wheel(tab, 0, -900., 0.).await?;
    ready(tab, &format!("Math.abs(d.offset - {base}) <= 0.75")).await?;
    wheel(tab, 0, 9000., 0.).await?;
    ready(tab, &format!("d.offset > {}", base + sum)).await?;
    let end = offset(tab).await?;
    wheel(tab, COUNT - 1, 120., 0.).await?;
    check!(
        near(offset(tab).await?, end),
        "further wheel at the last card clamps the offset"
    );
    check_eq!(
        changes(tab).await?,
        before,
        "wheel does not activate a card"
    );

    choice(tab, "hero-start").await?;
    start_of_track(tab).await?;
    click(tab, NEXT).await?;
    selected(tab, 1).await?;
    let snap = offset(tab).await?;
    click(tab, PREV).await?;
    selected(tab, 0).await?;
    let origin = offset(tab).await?;
    check!(snap > origin + 20., "hero has a distinct next offset");
    let delta = (snap - origin) * 0.72;
    pin_clock(tab).await?;
    wheel(tab, 0, delta, 0.).await?;
    let held = offset(tab).await?;
    check!(
        held > origin + 2. && held < snap - 2.,
        "hero wheel paints an intermediate position before settling"
    );
    Image::capture(env, tab, "hero-wheel-intermediate").await?;
    advance(tab, 100).await?;
    advance(tab, 500).await?;
    selected(tab, 1).await?;
    check!(
        near(offset(tab).await?, snap),
        "hero wheel settles to the same target as Next"
    );
    let hero = offset(tab).await?;
    resume_clock(tab).await?;

    choice(tab, "full-screen").await?;
    start_of_track(tab).await?;
    let height = bounds(tab, TRACK).await?[3];
    wheel(tab, 0, 50., 0.).await?;
    selected(tab, 0).await?;
    let vertical_start = offset(tab).await?;
    wheel(tab, 0, 0., height * 0.72).await?;
    selected(tab, 1).await?;
    let vertical_end = offset(tab).await?;
    check!(
        vertical_end > vertical_start + 2.,
        "full-screen follows vertical wheel only"
    );
    resize(tab, 320, 580).await?;
    focus(tab, &card(1)).await?;
    tab.press("End").await?;
    selected(tab, COUNT - 1).await?;
    let y_before = bounds(tab, TRACK).await?[1];
    wheel(tab, COUNT - 1, 0., 150.).await?;
    selected(tab, COUNT - 1).await?;
    check!(
        bounds(tab, TRACK).await?[1] < y_before - 1.,
        "outward wheel at the final vertical item scrolls the surrounding page"
    );
    resize(tab, 960, 760).await?;
    let events = tab.eval("window.carouselWheelEvents").await?;
    let recorded = events.as_array().context("Chrome wheel events")?;
    check!(
        recorded
            .iter()
            .any(|e| e["trusted"] == true && e["x"].as_f64().is_some_and(|x| x > 0.))
            && recorded
                .iter()
                .any(|e| e["trusted"] == true && e["y"].as_f64().is_some_and(|y| y > 0.)),
        "Chrome sends trusted horizontal and vertical wheel events"
    );
    Ok(
        json!({"uncontained":samples,"uncontained_max_offset":end,"hero_held":held,
        "hero_settled":hero,"vertical":[vertical_start,vertical_end],"events":events}),
    )
}

async fn keyboard(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M75",
        "keyboard moves card focus; explicit Enter and Show All select once",
    );
    choice(tab, "hero-start").await?;
    start_of_track(tab).await?;
    let before = changes(tab).await?;
    tab.press("ArrowRight").await?;
    selected(tab, 1).await?;
    focused(tab, &card(1)).await?;
    tab.press("End").await?;
    selected(tab, COUNT - 1).await?;
    focused(tab, &card(COUNT - 1)).await?;
    check_eq!(
        changes(tab).await?,
        before,
        "arrow and End move focus without selecting"
    );
    tab.press("ArrowRight").await?;
    selected(tab, COUNT - 1).await?;
    focused(tab, &card(COUNT - 1)).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.activations === {}", before + 1)).await?;
    tab.press("Home").await?;
    selected(tab, 0).await?;
    focused(tab, &card(0)).await?;
    tab.press("ArrowLeft").await?;
    selected(tab, 0).await?;
    focused(tab, &card(0)).await?;

    tab.press("ArrowUp").await?;
    focused(tab, "carousel-large-text").await?;
    tab.press("Tab").await?;
    focused(tab, &card(0)).await?;
    resize(tab, 320, 580).await?;
    for index in 1..COUNT {
        tab.press("Tab").await?;
        focused(tab, &card(index)).await?;
        selected(tab, index).await?;
        visible_card(tab, index).await?;
    }
    tab.press("Tab").await?;
    focused(tab, PREV).await?;
    tab.press("Shift+Tab").await?;
    focused(tab, &card(COUNT - 1)).await?;
    for index in (0..COUNT - 1).rev() {
        tab.press("Shift+Tab").await?;
        focused(tab, &card(index)).await?;
        selected(tab, index).await?;
    }
    tab.press("Shift+Tab").await?;
    focused(tab, "carousel-large-text").await?;
    tab.press("Tab").await?;
    focused(tab, &card(0)).await?;
    tab.press("ArrowDown").await?;
    focused(tab, SHOW_ALL).await?;
    check_eq!(
        changes(tab).await?,
        before + 1,
        "traversal and carousel exits do not activate items"
    );
    resize(tab, 960, 760).await?;
    tab.press("Enter").await?;
    ready(tab, "d.show_all").await?;
    focused(tab, LIST_BACK).await?;
    Image::capture(env, tab, "show-all").await?;
    let export = dom(tab).await?;
    for id in 0..COUNT {
        find_node(&export, &format!("carousel-list-{id}"))?;
    }
    tab.press("Enter").await?;
    ready(tab, "!d.show_all").await?;
    focused(tab, SHOW_ALL).await?;
    tab.press("Enter").await?;
    ready(tab, "d.show_all").await?;
    focus(tab, "carousel-list-3").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        &format!(
            "!d.show_all && d.active === 3 && d.activations === {}",
            before + 2
        ),
    )
    .await?;
    focused(tab, SHOW_ALL).await?;
    Image::capture(env, tab, "selected-from-list").await?;

    choice(tab, "full-screen").await?;
    start_of_track(tab).await?;
    tab.press("ArrowDown").await?;
    selected(tab, 1).await?;
    focused(tab, &card(1)).await?;
    tab.press("ArrowUp").await?;
    selected(tab, 0).await?;
    focused(tab, &card(0)).await?;
    check_eq!(
        changes(tab).await?,
        before + 2,
        "vertical keyboard navigation does not activate"
    );
    Ok(json!({"last":COUNT-1,"list_selection":3,"focus_return":SHOW_ALL,"activations":before+2}))
}

fn trusted_events_script() -> &'static str {
    "(() => {
        window.carouselInputEvents = [];
        for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
            document.addEventListener(kind, e => {
                if (e.target?.id === 'surface') {
                    window.carouselInputEvents.push({kind,device:e.pointerType,trusted:e.isTrusted});
                }
            }, {capture:true,passive:true});
        }
    })()"
}

async fn touch(tab: &Tab, kind: &str, point: Option<(f64, f64)>) -> Result<()> {
    let points = point.map_or_else(|| json!([]), |(x, y)| json!([{"x":x,"y":y,"id":1}]));
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":kind,"touchPoints":points}),
    )
    .await?;
    tab.settle().await
}

async fn mouse(tab: &Tab, kind: &str, (x, y): (f64, f64), buttons: u8) -> Result<()> {
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":kind,"x":x,"y":y,"button":"left","buttons":buttons,"clickCount":1}),
    )
    .await?;
    tab.settle().await
}

async fn drag_points(tab: &Tab, index: usize, negative: bool) -> Result<((f64, f64), (f64, f64))> {
    let track = bounds(tab, TRACK).await?;
    let slot = visible_card(tab, index).await?;
    let canvas = tab.canvas_box().await?;
    let origin_x = if negative {
        slot[0] + slot[2] - 12.
    } else {
        slot[0] + 12.
    };
    let span = if negative {
        origin_x - track[0] - 10.
    } else {
        track[0] + track[2] - origin_x - 10.
    };
    let distance = (slot[2] * 0.76).min(span);
    check!(
        distance >= 32.,
        "drag crosses a useful distance inside the carousel"
    );
    let y = canvas[1] + center(slot, 1);
    let start = (canvas[0] + origin_x, y);
    let end = (start.0 + if negative { -distance } else { distance }, y);
    Ok((start, end))
}

async fn gestures(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M76",
        "trusted mouse and touch drag without card activation; canceled touch rolls back",
    );
    choice(tab, "uncontained").await?;
    start_of_track(tab).await?;
    let baseline = offset(tab).await?;
    let action_count = changes(tab).await?;
    tab.eval(trusted_events_script()).await?;
    let (start, end) = drag_points(tab, 0, true).await?;
    tab.mouse_move(start.0, start.1).await?;
    tab.mouse_down().await?;
    let halfway = ((start.0 + end.0) / 2., start.1);
    mouse(tab, "mouseMoved", halfway, 1).await?;
    ready(tab, "d.dragging").await?;
    let first = offset(tab).await?;
    mouse(tab, "mouseMoved", end, 1).await?;
    let last = offset(tab).await?;
    check!(
        last > first
            && near(first - baseline, (start.0 - end.0) / 2.)
            && near(last - baseline, start.0 - end.0),
        "held mouse follows both horizontal positions without a page jump"
    );
    Image::capture(env, tab, "mouse-drag-held").await?;
    mouse(tab, "mouseReleased", end, 0).await?;
    ready(tab, "!d.dragging && !d.settling").await?;
    check!(
        offset(tab).await? > baseline + 30.,
        "mouse release keeps the carousel moved"
    );

    start_of_track(tab).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    let (start, end) = drag_points(tab, 0, true).await?;
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some(end)).await?;
    ready(tab, "d.dragging").await?;
    let touch_held = offset(tab).await?;
    check!(
        near(touch_held - baseline, start.0 - end.0),
        "trusted touch follows the held pointer"
    );
    Image::capture(env, tab, "touch-drag-held").await?;
    touch(tab, "touchCancel", None).await?;
    selected(tab, 0).await?;
    check!(
        near(offset(tab).await?, baseline),
        "touch cancellation restores the original offset"
    );
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some(end)).await?;
    ready(tab, "d.dragging").await?;
    touch(tab, "touchEnd", None).await?;
    ready(tab, "!d.dragging && !d.settling").await?;
    check!(
        offset(tab).await? > baseline + 30.,
        "touch release keeps the carousel moved"
    );
    check_eq!(
        changes(tab).await?,
        action_count,
        "neither drag nor canceled touch activates a card"
    );
    let events = tab.eval("window.carouselInputEvents").await?;
    let observed = events.as_array().context("trusted Chrome event log")?;
    for device in ["mouse", "touch"] {
        for kind in ["pointerdown", "pointermove", "pointerup"]
            .into_iter()
            .chain((device == "touch").then_some("pointercancel"))
        {
            check!(
                observed
                    .iter()
                    .any(|e| e["kind"] == kind && e["device"] == device && e["trusted"] == true),
                "Chrome delivered trusted {device} {kind}"
            );
        }
    }
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    Ok(json!({"mouse":[first,last],"touch_held":touch_held,"events":events}))
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M77",
        "320 dp dark RTL stays readable at 200% and honors Reduce Motion",
    );
    choice(tab, "hero-start").await?;
    click(tab, "carousel-direction").await?;
    ready(tab, "d.rtl").await?;
    click(tab, "carousel-large-text").await?;
    ready(tab, "d.text_scale === 2").await?;
    click(tab, "carousel-theme").await?;
    until(tab, "s.dark").await?;
    tokio::time::sleep(Duration::from_millis(250)).await;
    resize(tab, 320, 580).await?;
    start_of_track(tab).await?;
    let scroll = bounds(tab, "carousel-demo-scroll").await?;
    let mut chips = Vec::new();
    for kind in [
        "multi-browse",
        "uncontained",
        "mixed",
        "hero-start",
        "hero-center",
        "full-screen",
    ] {
        let chip = bounds(tab, &format!("carousel-{kind}")).await?;
        check!(
            chip.into_iter()
                .zip(intersect(scroll, chip))
                .all(|(actual, visible)| near(actual, visible)),
            "{kind} chip is fully visible at 320 dp and 200% text"
        );
        chips.push(chip);
    }
    let track = bounds(tab, TRACK).await?;
    let first = visible_card(tab, 0).await?;
    check!(
        first[0] + first[2] >= track[0] + track[2] - 24.,
        "RTL starts at the physical right edge"
    );
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    )
    .await?;
    tab.wait_for("matchMedia('(prefers-reduced-motion: reduce)').matches")
        .await?;
    pin_clock(tab).await?;
    let before = offset(tab).await?;
    let actions = changes(tab).await?;
    tab.press("ArrowLeft").await?;
    selected(tab, 1).await?;
    focused(tab, &card(1)).await?;
    ready(tab, "d.reduced_motion").await?;
    let after = offset(tab).await?;
    check!(
        after > before,
        "physical Left advances logical offset even with a frozen clock"
    );
    check_eq!(
        changes(tab).await?,
        actions,
        "RTL keyboard navigation only moves focus"
    );
    let second = visible_card(tab, 1).await?;
    let image = Image::capture(env, tab, "compact-dark-rtl").await?;
    check!(
        color_distance(
            image.card_fill(second)?,
            image.sample(center(track, 0), track[1] - 3.)?
        ) > 24,
        "compact focused card paints at the settled anchor"
    );
    let export = dom(tab).await?;
    let label = &find_node(&export, &card(1))?["name"];
    let label = label.as_str().context("compact card accessible name")?;
    check!(
        label.chars().any(|c| matches!(c, '\u{4e00}'..='\u{9fff}')),
        "compact card keeps its Chinese name"
    );
    tab.press("ArrowRight").await?;
    selected(tab, 0).await?;
    focused(tab, &card(0)).await?;
    check!(
        near(offset(tab).await?, before),
        "physical Right returns to the RTL start anchor"
    );
    let delta = (after - before) * 0.36;
    wheel(tab, 0, -delta, 0.).await?;
    let one = offset(tab).await?;
    wheel(tab, 0, -delta, 0.).await?;
    let two = offset(tab).await?;
    check!(
        near(one, before + delta) && near(two, before + 2. * delta),
        "negative X wheel moves continuously toward the next RTL item"
    );
    advance(tab, 89).await?;
    check!(
        near(offset(tab).await?, two),
        "Reduce Motion preserves the idle wheel debounce"
    );
    advance(tab, 90).await?;
    selected(tab, 1).await?;
    check!(
        near(offset(tab).await?, after) && changes(tab).await? == actions,
        "after idle, the RTL wheel settles immediately without activating a card"
    );
    resume_clock(tab).await?;
    Ok(
        json!({"track":track,"first":first,"second":second,"offsets":[before,after],
        "wheel_offsets":[one,two,offset(tab).await?],"chips":chips,"label":label}),
    )
}

async fn open_gallery(tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "carousel-demo-show").await?;
    ready(tab, "d.open").await
}

async fn journey(env: &Env, chrome: &Chrome, url: &str, tab: &Tab) -> Result<()> {
    open_gallery(tab).await?;
    let layouts = layouts(env, tab).await?;
    let wheel = wheel_journey(env, tab).await?;
    let keyboard = keyboard(env, tab).await?;
    let drag = gestures(env, tab).await?;
    // Measure the compact entry layout before a selection adds a status row.
    tab.goto(url).await?;
    open_gallery(tab).await?;
    let compact = compact(env, tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "carousel page errors: {errors:?}");
    env.write_json(
        "browser-material-carousel.json",
        &json!({
            "browser":chrome.version,"layouts":layouts,"wheel":wheel,
            "keyboard":keyboard,"drag":drag,"compact":compact,"errors":errors
        }),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, url, &tab).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-carousel-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-carousel-failure.png"))
            .await;
    }
    result
}

async fn hero_actions(tab: &Tab) -> Result<[bool; 2]> {
    use super::material_time_input::{ax, ax_property, ax_tree};

    let tree = ax_tree(tab).await?;
    let previous = ax(&tree, "button", "上一張")?;
    let next = ax(&tree, "button", "下一張")?;
    let disabled = |button| ax_property(button, "disabled") == Some(&json!(true));
    Ok([disabled(previous), disabled(next)])
}

async fn focus_next_hero_action(tab: &Tab) -> Result<()> {
    tab.press("ArrowDown").await?;
    focused(tab, SHOW_ALL).await?;
    tab.press("Shift+Tab").await?;
    focused(tab, NEXT).await
}

async fn hero_focus_paint(env: &Env, tab: &Tab, label: &str) -> Result<Value> {
    use super::material_time_input::Raster;

    let [x, y, w, h] = bounds(tab, NEXT).await?;
    check!(w >= 48. && h >= 40., "Next has a standard button face");
    let sample = [x + w / 3., y - 4., w / 3., 6.];
    let before = env.artifact(&format!("material-carousel-hero-{label}-unfocused.png"));
    tab.screenshot(&before).await?;
    let base = Raster::read(tab, before).await?.colors(sample)?;

    focus_next_hero_action(tab).await?;
    tab.settle().await?;
    let after = env.artifact(&format!("material-carousel-hero-{label}-focused.png"));
    tab.screenshot(&after).await?;
    let focused = Raster::read(tab, after).await?.colors(sample)?;
    check!(
        focused != base,
        "keyboard focus changes the actual outline pixels"
    );
    Ok(json!({
        "canvas":tab.canvas_box().await?,"sample":sample,"button":[x,y,w,h],
        "viewport":[tab.eval("innerWidth").await?,tab.eval("innerHeight").await?],
        "dpr":tab.eval("devicePixelRatio").await?,
    }))
}

async fn hero_controls_light(env: &Env, tab: &Tab) -> Result<Value> {
    use super::material_time_input::{ax, ax_tree};

    let tree = ax_tree(tab).await?;
    for label in ["上一張", "下一張"] {
        check!(
            ax(&tree, "button", label).is_err(),
            "Multi Browse has no Hero actions"
        );
    }
    choice(tab, "hero-start").await?;
    start_of_track(tab).await?;
    let prev = bounds(tab, PREV).await?;
    let next = bounds(tab, NEXT).await?;
    let track = bounds(tab, TRACK).await?;
    check!(
        center(prev, 0) < center(next, 0),
        "left-to-right action order"
    );
    check!(
        prev[1] >= track[1] + track[3],
        "controls follow the Hero viewport"
    );
    check_eq!(
        hero_actions(tab).await?,
        [true, false],
        "only Next at the start"
    );
    let paint = hero_focus_paint(env, tab, "light-ltr").await?;
    let initial = offset(tab).await?;
    let actions = changes(tab).await?;
    tab.press("Enter").await?;
    selected(tab, 1).await?;
    focused(tab, NEXT).await?;
    check!(offset(tab).await? > initial, "Enter advances one Hero card");
    check_eq!(
        hero_actions(tab).await?,
        [false, false],
        "both actions between ends"
    );
    click(tab, PREV).await?;
    selected(tab, 0).await?;
    check!(
        near(offset(tab).await?, initial),
        "pointer Previous returns to start"
    );

    focus(tab, &card(0)).await?;
    tab.press("End").await?;
    selected(tab, COUNT - 1).await?;
    check_eq!(
        hero_actions(tab).await?,
        [false, true],
        "only Previous at the end"
    );
    click(tab, NEXT).await?;
    selected(tab, COUNT - 1).await?;
    focus(tab, &card(COUNT - 1)).await?;
    tab.press("ArrowLeft").await?;
    selected(tab, COUNT - 2).await?;
    focus(tab, NEXT).await?;
    tab.press("Enter").await?;
    selected(tab, COUNT - 1).await?;
    focused(tab, PREV).await?;
    check_eq!(
        changes(tab).await?,
        actions,
        "the controls never activate a card"
    );
    Ok(json!({"paint":paint,"focus_at_end":PREV,"active_at_end":COUNT-1}))
}

async fn hero_controls_compact(env: &Env, tab: &Tab) -> Result<Value> {
    choice(tab, "hero-center").await?;
    click(tab, "carousel-direction").await?;
    click(tab, "carousel-large-text").await?;
    click(tab, "carousel-theme").await?;
    until(tab, "s.dark").await?;
    ready(tab, "d.rtl && d.text_scale === 2").await?;
    resize(tab, 320, 760).await?;
    start_of_track(tab).await?;
    let prev = bounds(tab, PREV).await?;
    let next = bounds(tab, NEXT).await?;
    let scroll = bounds(tab, "carousel-demo-scroll").await?;
    for face in [prev, next] {
        check!(
            face.into_iter()
                .zip(intersect(scroll, face))
                .all(|(a, b)| near(a, b)),
            "the compact action is fully visible at 200% text"
        );
    }
    check!(
        center(next, 0) < center(prev, 0),
        "right-to-left action order"
    );
    let paint = hero_focus_paint(env, tab, "compact-dark-rtl").await?;
    super::material_list_corners::reduced_motion(tab, true).await?;
    ready(tab, "d.reduced_motion").await?;
    pin_clock(tab).await?;
    let before = offset(tab).await?;
    let activations = changes(tab).await?;
    tab.press("Enter").await?;
    selected(tab, 1).await?;
    focused(tab, NEXT).await?;
    let after = offset(tab).await?;
    check!(
        after > before,
        "logical Next advances in RTL on a frozen clock"
    );
    click(tab, PREV).await?;
    selected(tab, 0).await?;
    check!(
        near(offset(tab).await?, before),
        "logical Previous returns in RTL"
    );
    check_eq!(
        changes(tab).await?,
        activations,
        "no item activation in the compact view"
    );
    resume_clock(tab).await?;
    Ok(json!({"paint":paint,"offsets":[before,after],"focus_after_next":NEXT}))
}

pub(super) async fn run_hero_controls(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let light = chrome.page(960, 804, 2.).await?;
    light.goto(url).await?;
    open_gallery(&light).await?;
    step(
        HERO_CONTROL_STEPS[0],
        "Hero Start owns its named, focusable navigation actions",
    );
    let wide = hero_controls_light(env, &light).await?;

    let dark = chrome.page(960, 804, 2.).await?;
    dark.goto(url).await?;
    open_gallery(&dark).await?;
    step(
        HERO_CONTROL_STEPS[1],
        "Hero Center mirrors its actions at 320 dp and 200% text",
    );
    let compact = hero_controls_compact(env, &dark).await?;
    let errors = [light.errors(), dark.errors()];
    check!(
        errors.iter().all(|log| log.is_empty()),
        "no Hero action page errors"
    );
    env.write_json(
        "browser-material-hero-controls.json",
        &json!({
            "browser":chrome.version,"wide":wide,"compact":compact,"errors":errors
        }),
    )
}

async fn emphasized_profile(env: &Env, tab: &Tab, compact: bool) -> Result<Value> {
    let label = if compact {
        "compact-dark-rtl"
    } else {
        "wide-light-ltr"
    };
    if compact {
        choice(tab, "hero-center").await?;
        click(tab, "carousel-direction").await?;
        click(tab, "carousel-large-text").await?;
        click(tab, "carousel-theme").await?;
        until(tab, "s.dark").await?;
        ready(tab, "d.rtl && d.text_scale === 2").await?;
        resize(tab, 320, 760).await?;
    } else {
        choice(tab, "hero-start").await?;
    }
    super::material_list_corners::reduced_motion(tab, false).await?;
    ready(tab, "!d.reduced_motion").await?;
    start_of_track(tab).await?;
    let start = offset(tab).await?;
    click(tab, NEXT).await?;
    selected(tab, 1).await?;
    let end = offset(tab).await?;
    check!(
        end > start + 20.,
        "next carousel snap has distinct geometry"
    );
    start_of_track(tab).await?;
    check!(
        near(offset(tab).await?, start),
        "Home reveals the original snap"
    );
    focus_next_hero_action(tab).await?;

    let track = bounds(tab, TRACK).await?;
    let sample_y = track[1] + track[3] * 0.37;
    let sample_x = [0.18, 0.35, 0.5, 0.65, 0.82].map(|at| track[0] + track[2] * at);
    let activation_count = changes(tab).await?;
    let initial = Image::capture(env, tab, &format!("emphasized-{label}-start")).await?;
    pin_clock(tab).await?;
    tab.press("Enter").await?;
    ready(tab, "d.settling").await?;
    check!(
        near(offset(tab).await?, start),
        "the frozen start frame preserves its offset"
    );
    focused(tab, NEXT).await?;

    // Samples from the two official Material cubic segments. The reference
    // values were computed by independently inverting the curve's time axis.
    let samples = [
        (30, 0.093480),
        (50, 0.400007),
        (90, 0.840469),
        (150, 0.950612),
    ];
    let mut frames = Vec::new();
    let mut paint = Vec::new();
    for (ms, expected) in samples {
        advance(tab, ms).await?;
        let position = offset(tab).await?;
        let expected_position = start + (end - start) * expected;
        check!(
            (position - expected_position).abs() <= 0.6,
            "{label} at {ms} ms follows the exact Emphasized path: {position} vs {expected_position}"
        );
        if ms == 50 {
            let moving = Image::capture(env, tab, &format!("emphasized-{label}-moving")).await?;
            for x in sample_x {
                paint.push([initial.sample(x, sample_y)?, moving.sample(x, sample_y)?]);
            }
            check!(
                paint.iter().any(|[a, b]| color_distance(*a, *b) > 20),
                "moving carousel changes actual paint within the unchanged track"
            );
        }
        check_eq!(
            bounds(tab, TRACK).await?,
            track,
            "carousel track stays in place"
        );
        frames.push(json!({"ms":ms,"offset":position}));
    }

    advance(tab, 300).await?;
    selected(tab, 1).await?;
    focused(tab, NEXT).await?;
    check!(
        near(offset(tab).await?, end),
        "ordinary motion reaches the next snap"
    );
    Image::capture(env, tab, &format!("emphasized-{label}-end")).await?;
    resume_clock(tab).await?;

    start_of_track(tab).await?;
    focus_next_hero_action(tab).await?;
    super::material_list_corners::reduced_motion(tab, true).await?;
    ready(tab, "d.reduced_motion").await?;
    pin_clock(tab).await?;
    tab.press("Enter").await?;
    selected(tab, 1).await?;
    focused(tab, NEXT).await?;
    check!(
        near(offset(tab).await?, end),
        "Reduce Motion settles on a frozen clock"
    );
    check_eq!(
        changes(tab).await?,
        activation_count,
        "navigation never activates a card"
    );
    Image::capture(env, tab, &format!("emphasized-{label}-reduced")).await?;
    resume_clock(tab).await?;
    Ok(json!({
        "profile":label,"anchors":[start,end],"track":track,"sample_x":sample_x,"sample_y":sample_y,
        "frames":frames,"paint":paint,"focus":NEXT,"reduced_snap":end,
        "canvas":tab.canvas_box().await?,"dpr":tab.eval("devicePixelRatio").await?,
    }))
}

pub(super) async fn run_emphasized(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let mut profiles = Vec::new();
    for (compact, tag) in [(false, EMPHASIZED_STEPS[0]), (true, EMPHASIZED_STEPS[1])] {
        let tab = chrome.page(960, 804, 2.).await?;
        tab.goto(url).await?;
        open_gallery(&tab).await?;
        step(
            tag,
            "Hero carousel uses the exact Emphasized path and respects Reduce Motion",
        );
        let evidence = emphasized_profile(env, &tab, compact).await?;
        check!(tab.errors().is_empty(), "no carousel path page errors");
        profiles.push(evidence);
    }
    env.write_json(
        "browser-material-carousel-emphasized.json",
        &json!({"browser":chrome.version,"profiles":profiles}),
    )
}

const PAGINATION: &str = "carousel-pagination";
const PAGINATION_COUNT: usize = 12;

fn dot(index: usize) -> String {
    format!("{PAGINATION}-dot-{}", card(index))
}

async fn dot_row(tab: &Tab, width: f64, row_size: usize, rtl: bool) -> Result<(Rect, Vec<Rect>)> {
    let group = bounds(tab, PAGINATION).await?;
    check!(near(group[2], width), "dot group fits its viewport");
    let mut dots = Vec::with_capacity(PAGINATION_COUNT);
    for index in 0..PAGINATION_COUNT {
        let rect = bounds(tab, &dot(index)).await?;
        let clipped = intersect(rect, group);
        check!(
            near(rect[2], 48.)
                && near(rect[3], 48.)
                && rect
                    .into_iter()
                    .zip(clipped)
                    .all(|(full, clip)| near(full, clip)),
            "dot {index} has an unclipped 48 dp target"
        );
        dots.push(rect);
    }
    let mut last_y = f64::NEG_INFINITY;
    for row in dots.chunks(row_size) {
        let y = row[0][1];
        check!(
            y > last_y && row.iter().all(|rect| near(rect[1], y)),
            "each dot row has its own vertical position"
        );
        last_y = y;
        let span = (center(row[0], 0) + center(row[row.len() - 1], 0)) / 2.;
        check!(near(span, center(group, 0)), "each dot row is centered");
        for pair in row.windows(2) {
            let delta = pair[1][0] - pair[0][0];
            check!(
                near(delta, if rtl { -48. } else { 48. }),
                "dots follow locale order without overlapping"
            );
        }
    }
    Ok((group, dots))
}

async fn current_dot(tab: &Tab, index: usize) -> Result<()> {
    tab.wait_for(&format!(
        "{item}?.getAttribute('aria-current') === 'page' &&
         {group}?.querySelectorAll('[aria-current=page]').length === 1",
        item = projected(&dot(index)),
        group = projected(PAGINATION),
    ))
    .await
}

fn dot_pixels(image: &Image, rect: Rect) -> Result<Value> {
    let [x, y] = [center(rect, 0), center(rect, 1)];
    let mut focus = Vec::new();
    for dy in 1..=8 {
        let point = [x, rect[1] + f64::from(dy)];
        focus.push(json!({"point": point, "rgb": image.sample(point[0], point[1])?}));
    }
    Ok(json!({
        "bounds": rect,
        "center": image.sample(x, y)?,
        "outline": image.sample(x + 3., y)?,
        "surface": image.sample(x + 12., y)?,
        "focus_probes": focus,
    }))
}

async fn pagination_profile(env: &Env, tab: &Tab, compact: bool) -> Result<Value> {
    click(tab, "carousel-show-pagination").await?;
    ready(tab, "d.pagination && d.variant === 'hero-center'").await?;
    if compact {
        resize(tab, 320, 680).await?;
        click(tab, "carousel-theme").await?;
        click(tab, "carousel-direction").await?;
        click(tab, "carousel-large-text").await?;
        until(
            tab,
            "s.dark && s.carousel.rtl && s.carousel.text_scale === 2",
        )
        .await?;
        choice(tab, "full-screen").await?;
        super::material_list_corners::reduced_motion(tab, true).await?;
        ready(tab, "d.reduced_motion").await?;
        tab.wait_for(&format!(
            "{} === null && {} === null",
            projected(PREV),
            projected(NEXT)
        ))
        .await?;
    } else {
        bounds(tab, PREV).await?;
        bounds(tab, NEXT).await?;
    }
    selected(tab, 0).await?;
    current_dot(tab, 0).await?;

    let name = if compact {
        "compact-dark-rtl-full-screen"
    } else {
        "wide-light-hero"
    };
    let track = bounds(tab, TRACK).await?;
    let width = track[2];
    if compact {
        check!(
            near(width, 290.) && width < track[3],
            "pagination follows the portrait preview at 320 by 680"
        );
    } else {
        check!(near(width, 960.), "desktop Hero pagination spans its track");
    }
    let row_size = if compact { 6 } else { PAGINATION_COUNT };
    let (group, dots) = dot_row(tab, width, row_size, compact).await?;
    check!(
        near(group[0], track[0]) && near(group[0] + group[2], track[0] + track[2]),
        "both pagination edges align with their own track"
    );
    let last_index = PAGINATION_COUNT - 1;
    let last = dot(last_index);
    let start = Image::capture(env, tab, &format!("pagination-{name}-initial")).await?;
    let first_pixels = dot_pixels(&start, dots[0])?;
    let last_pixels = dot_pixels(&start, dots[last_index])?;
    check!(
        first_pixels["center"] != first_pixels["surface"]
            && last_pixels["center"] == last_pixels["surface"]
            && last_pixels["outline"] != last_pixels["surface"],
        "the current dot is filled and the other dot has a visible outline"
    );

    let initial_activations = changes(tab).await?;
    let target = point(tab, &last).await?;
    tab.mouse_move(target.x, target.y).await?;
    let hovered = Image::capture(env, tab, &format!("pagination-{name}-hover")).await?;
    let hover_surface = dot_pixels(&hovered, dots[last_index])?["surface"].clone();
    tab.mouse_down().await?;
    let pressed = Image::capture(env, tab, &format!("pagination-{name}-press")).await?;
    let press_surface = dot_pixels(&pressed, dots[last_index])?["surface"].clone();
    check!(
        hover_surface != last_pixels["surface"] && press_surface != hover_surface,
        "the real pointer paints distinct hover and pressed layers"
    );
    current_dot(tab, 0).await?;
    tab.mouse_up().await?;
    selected(tab, last_index).await?;
    current_dot(tab, last_index).await?;
    visible_card(tab, last_index).await?;
    tab.mouse_move(8., 52.).await?;
    let landed = Image::capture(env, tab, &format!("pagination-{name}-landed")).await?;
    let landed_first = dot_pixels(&landed, dots[0])?;
    let landed_last = dot_pixels(&landed, dots[last_index])?;
    check!(
        landed_last["center"] == first_pixels["center"]
            && landed_first["center"] == landed_first["surface"],
        "a direct jump moves the painted current dot"
    );

    let second = dot(1);
    let third = dot(2);
    let fifth = dot(4);
    focus(tab, &second).await?;
    let keyboard = Image::capture(env, tab, &format!("pagination-{name}-focus")).await?;
    let keyboard_pixels = dot_pixels(&keyboard, dots[1])?;
    let probes = keyboard_pixels["focus_probes"]
        .as_array()
        .context("dot focus probes")?;
    check!(
        probes
            .iter()
            .any(|sample| sample["rgb"] == landed_last["center"]),
        "keyboard focus paints a visible primary ring around an unselected dot"
    );
    current_dot(tab, last_index).await?;
    tab.press("Enter").await?;
    selected(tab, 1).await?;
    current_dot(tab, 1).await?;
    focused(tab, &second).await?;

    tab.press("Tab").await?;
    focused(tab, &third).await?;
    tab.press("Tab").await?;
    focused(tab, &fifth).await?;
    current_dot(tab, 1).await?;
    tab.press("Space").await?;
    selected(tab, 4).await?;
    current_dot(tab, 4).await?;
    focused(tab, &fifth).await?;

    let tree = ax_tree(tab).await?;
    let group_ax = ax(&tree, "group", "選擇輪播項目")?;
    let disabled_ax = tree
        .iter()
        .find(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == "沙丘，第 4 張，共 12 張"
                && ax_property(node, "disabled") == Some(&json!(true))
        })
        .context("named disabled pagination button in Chrome AX")?;
    let focus_ax = tree
        .iter()
        .find(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == "湖畔，第 5 張，共 12 張"
                && ax_property(node, "focused") == Some(&json!(true))
        })
        .context("named focused pagination button in Chrome AX")?;

    click(tab, &dot(3)).await?;
    selected(tab, 4).await?;
    current_dot(tab, 4).await?;
    check_eq!(
        changes(tab).await?,
        initial_activations,
        "dots never activate cards"
    );
    click(tab, &card(4)).await?;
    check_eq!(
        changes(tab).await?,
        initial_activations + 1,
        "the card keeps its own action"
    );
    tab.press("Shift+Tab").await?;
    focused(tab, &card(2)).await?;
    selected(tab, 2).await?;
    tab.press("Tab").await?;
    focused(tab, &card(4)).await?;
    selected(tab, 4).await?;
    check_eq!(
        changes(tab).await?,
        initial_activations + 1,
        "both directions of Tab skip the disabled fourth card without activation"
    );

    Ok(json!({
        "profile": name, "width": width, "group": group, "dots": dots,
        "initial": [first_pixels, last_pixels], "hover": hover_surface, "press": press_surface,
        "landed": [landed_first, landed_last],
        "focus": keyboard_pixels, "ax": [group_ax, disabled_ax, focus_ax],
        "canvas": tab.canvas_box().await?, "dpr": tab.eval("devicePixelRatio").await?,
    }))
}

pub(super) async fn run_pagination(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let mut profiles = Vec::new();
    for (compact, tag) in [(false, PAGINATION_STEPS[0]), (true, PAGINATION_STEPS[1])] {
        let tab = chrome.page(960, 804, 2.).await?;
        tab.goto(url).await?;
        open_gallery(&tab).await?;
        step(
            tag,
            "Carousel pagination uses visible, named direct navigation",
        );
        profiles.push(pagination_profile(env, &tab, compact).await?);
        check!(
            tab.errors().is_empty(),
            "no carousel pagination page errors"
        );
    }
    env.write_json(
        "browser-material-carousel-pagination.json",
        &json!({"browser":chrome.version,"profiles":profiles}),
    )
}

// Each point is in current canvas coordinates. The report records both the
// points and the original PNG, so a separate reader can repeat the checks.
fn artwork_probes(image: &Image, rect: Rect, points: &[[f64; 2]]) -> Result<Value> {
    let mut samples = Vec::new();
    for point in points {
        samples.push(json!({"point":point,"rgb":image.sample(point[0],point[1])?}));
    }
    Ok(json!({"bounds":rect,"canvas":image.canvas,"samples":samples}))
}

fn changed_samples(a: &Value, b: &Value) -> Result<usize> {
    let a = a["samples"].as_array().context("first pixel samples")?;
    let b = b["samples"].as_array().context("second pixel samples")?;
    check_eq!(a.len(), b.len(), "same number of pixel samples");
    Ok(a.iter()
        .zip(b)
        .filter(|(x, y)| x["rgb"] != y["rgb"])
        .count())
}

fn focus_points([x, y, w, _]: Rect) -> Vec<[f64; 2]> {
    [2.5, 3.5, 4.5, 0.5, 1.5, 5.5]
        .into_iter()
        .flat_map(|dy| (2..=6).map(move |i| [x + w * f64::from(i) / 8., y - dy]))
        .collect()
}

fn face_points([x, y, w, h]: Rect) -> Vec<[f64; 2]> {
    (0..5)
        .flat_map(|dy| {
            (0..5).map(move |dx| [x + w * 0.4 + f64::from(dx), y + h * 0.4 + f64::from(dy)])
        })
        .collect()
}

async fn artwork_frame(
    env: &Env,
    tab: &Tab,
    name: &str,
    id: &str,
    f: fn(Rect) -> Vec<[f64; 2]>,
) -> Result<Value> {
    let image = Image::capture(env, tab, name).await?;
    let rect = bounds(tab, id).await?;
    let mut result = artwork_probes(&image, rect, &f(rect))?;
    result["png"] = json!(format!("material-carousel-{name}.png"));
    Ok(result)
}

async fn rounded_photo(env: &Env, tab: &Tab, name: &str) -> Result<Value> {
    let image = Image::capture(env, tab, name).await?;
    let rect = bounds(tab, &card(1)).await?;
    let track = bounds(tab, TRACK).await?;
    let [x, y, w, h] = rect;
    check!(
        w >= 48. && h >= 48. && x >= track[0] && x + w <= track[0] + track[2],
        "photo card is wholly within the viewport"
    );
    let points = [
        [x + 1., y + 1.],
        [x + w * 0.5, y - 2.],
        [x + 18., y + 18.],
        [x + w * 0.5, y + h * 0.5],
    ];
    let values = points
        .map(|p| image.sample(p[0], p[1]))
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    check!(
        color_distance(values[0], values[1]) <= 12,
        "rounded corner exposes the surrounding background"
    );
    check!(
        color_distance(values[0], values[2]) >= 18 || color_distance(values[0], values[3]) >= 18,
        "inside the outline shows real photo pixels"
    );
    let mut result = artwork_probes(&image, rect, &points)?;
    result["track"] = json!(track);
    result["png"] = json!(format!("material-carousel-{name}.png"));
    Ok(result)
}

async fn artwork_profile(env: &Env, tab: &Tab, compact: bool) -> Result<Value> {
    click(tab, "carousel-artwork-toggle").await?;
    ready(tab, "d.artwork").await?;
    choice(tab, "hero-center").await?;
    if compact {
        click(tab, "carousel-theme").await?;
        click(tab, "carousel-direction").await?;
        click(tab, "carousel-large-text").await?;
        until(
            tab,
            "s.dark && s.carousel.rtl && s.carousel.text_scale === 2",
        )
        .await?;
        resize(tab, 320, 680).await?;
    }
    start_of_track(tab).await?;
    tab.press(if compact { "ArrowLeft" } else { "ArrowRight" })
        .await?;
    selected(tab, 1).await?;
    let id = card(1);
    let tree = ax_tree(tab).await?;
    ax(&tree, "button", "海灣，第 2 張，共 6 張")?;
    focus(tab, "carousel-theme").await?;
    tab.mouse_move(8., 52.).await?;
    let profile = if compact {
        "artwork-compact"
    } else {
        "artwork-wide"
    };
    let rounded = rounded_photo(env, tab, &format!("{profile}-rounded")).await?;
    let before = artwork_frame(
        env,
        tab,
        &format!("{profile}-before-focus"),
        &id,
        focus_points,
    )
    .await?;
    focus(tab, &id).await?;
    let after = artwork_frame(env, tab, &format!("{profile}-focus"), &id, focus_points).await?;
    let export = dom(tab).await?;
    let nodes = export["dom"]["nodes"].as_array().context("carousel DOM")?;
    let owner = nodes
        .iter()
        .position(|node| node["stable_id"] == id)
        .context("photo owner")?;
    let ring = nodes
        .iter()
        .find(|node| node["parent"] == owner && node["focus_outline_width"] == 3.)
        .context("3 dp outer focus decoration")?;
    let ink = ring["focus_color"].as_array().context("focus ink")?;
    let ink = json!(&ink[..3]);
    let points = after["samples"].as_array().context("photo ring samples")?;
    check!(
        before["bounds"] == after["bounds"]
            && changed_samples(&before, &after)? >= 15
            && points[..15].iter().all(|point| point["rgb"] == ink)
            && points[15..].iter().all(|point| point["rgb"] != ink),
        "photo focus paints three full dp beyond the two dp clear gap"
    );
    let mut interaction = Value::Null;
    if !compact {
        focus(tab, "carousel-theme").await?;
        let rest = artwork_frame(env, tab, "artwork-wide-rest", &id, face_points).await?;
        let p = point(tab, &id).await?;
        tab.mouse_move(p.x, p.y).await?;
        let hover = artwork_frame(env, tab, "artwork-wide-hover", &id, face_points).await?;
        let actions = changes(tab).await?;
        tab.mouse_down().await?;
        let press = artwork_frame(env, tab, "artwork-wide-press", &id, face_points).await?;
        check!(
            rest["bounds"] == hover["bounds"]
                && hover["bounds"] == press["bounds"]
                && changed_samples(&rest, &hover)? >= 3
                && changed_samples(&hover, &press)? >= 3,
            "hover and press change pixels over the artwork"
        );
        tab.mouse_up().await?;
        ready(tab, &format!("d.activations === {}", actions + 1)).await?;
        tab.mouse_move(8., 52.).await?;
        until(tab, &format!("s.focused === {}", js(&id))).await?;
        let pointer = artwork_frame(env, tab, "artwork-pointer-away", &id, focus_points).await?;
        check!(
            pointer["samples"]
                .as_array()
                .context("pointer focus samples")?
                .iter()
                .all(|point| point["rgb"] != ink),
            "pointer activation keeps logical focus without the keyboard ring"
        );
        interaction = json!({"rest":rest,"hover":hover,"press":press,"actions_before":actions,"actions_after":changes(tab).await?});
    }
    let mut full = Value::Null;
    if compact {
        choice(tab, "full-screen").await?;
        start_of_track(tab).await?;
        focus(tab, "carousel-theme").await?;
        tab.mouse_move(8., 52.).await?;
        let image = Image::capture(env, tab, "artwork-compact-full-screen").await?;
        let rect = bounds(tab, &card(0)).await?;
        let track = bounds(tab, TRACK).await?;
        check!(
            near(rect[0], track[0]) && near(rect[2], track[2]),
            "full-screen artwork fills track width"
        );
        // The probe's caption covers its top-left corner. Sample the opposite
        // corner so the check observes the raster itself.
        let [x, y, _, h] = rect;
        let points = [
            [x + 1., y + h - 2.],
            [x + 10., y + h - 2.],
            [x + 1., y + h - 10.],
            [x + 1., y + h + 2.],
        ];
        let pixels = points
            .map(|p| image.sample(p[0], p[1]))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        check!(
            color_distance(pixels[0], pixels[1]) <= 12
                && color_distance(pixels[0], pixels[2]) <= 12
                && color_distance(pixels[0], pixels[3]) >= 16,
            "square full-bleed corner is filled by raster pixels"
        );
        full = artwork_probes(&image, rect, &points)?;
        full["track"] = json!(track);
        full["png"] = json!("material-carousel-artwork-compact-full-screen.png");
    }
    Ok(
        json!({"profile":profile,"rounded":rounded,"focus_before":before,"focus_after":after,"interaction":interaction,"full_screen":full,"ax_name":"海灣，第 2 張，共 6 張","state":carousel(tab).await?,"dpr":tab.eval("devicePixelRatio").await?}),
    )
}

pub(super) async fn run_artwork(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let mut profiles = Vec::new();
    for (compact, tag) in [(false, ARTWORK_STEPS[0]), (true, ARTWORK_STEPS[1])] {
        let tab = chrome.page(960, 804, 2.).await?;
        tab.goto(url).await?;
        open_gallery(&tab).await?;
        step(
            tag,
            "Carousel rounds passive artwork and paints feedback above it",
        );
        profiles.push(artwork_profile(env, &tab, compact).await?);
        check!(tab.errors().is_empty(), "no artwork carousel page errors");
    }
    env.write_json(
        "browser-material-carousel-artwork.json",
        &json!({"browser":chrome.version,"steps":ARTWORK_STEPS,"profiles":profiles}),
    )
}
