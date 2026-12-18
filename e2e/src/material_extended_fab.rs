//! Extended floating action button through Chrome WebGPU and accessibility.

use super::material_time_input::ax_property;
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{fs::File, io::BufReader, time::Duration};

pub(super) const RIPPLE_STEPS: [&str; 1] = ["M424"];
pub(super) const MOTION_STEPS: [&str; 1] = ["M451"];
pub(super) const FORCED_STEPS: [&str; 2] = ["M458", "M459"];

const ACTION: &str = "extended-fab-action";
const FACE: &str = "extended-fab-action-face";
const ICON: &str = "extended-fab-action-icon";
const LABEL: &str = "extended-fab-action-label";
const FOCUS_RING: &str = "extended-fab-action-focus-ring";
const NAME: &str = "新增專案筆記";
const PAGE: &str = "extended-fab-page";
const ANCHOR: &str = "extended-fab-anchor";
const SCROLL: &str = "extended-fab-scroll";
const VISIBILITY: &str = "extended-fab-toggle-visibility";
const SIZES: [(&str, f64, f64, f64); 3] = [
    ("small", 56., 16., 24.),
    ("medium", 80., 20., 28.),
    ("large", 96., 28., 36.),
];
const PALETTES: [&str; 6] = [
    "tonal-primary",
    "tonal-secondary",
    "tonal-tertiary",
    "primary",
    "secondary",
    "tertiary",
];
type Rect = [f64; 4];
type Rgb = [u8; 3];

async fn data(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["extended_fab"].clone())
}

async fn ready(tab: &Tab, expression: &str) -> Result<()> {
    until(tab, &format!("(d => {expression})(s.extended_fab)")).await?;
    tab.settle().await
}

async fn select(tab: &Tab, control: &str, expression: &str) -> Result<()> {
    click(tab, &format!("extended-fab-{control}")).await?;
    ready(tab, expression).await
}

async fn choose(tab: &Tab, control: &str, field: &str, value: &str) -> Result<()> {
    select(
        tab,
        &format!("{control}-{value}"),
        &format!("d.{field} === {}", js(value)),
    )
    .await
}

async fn viewport(tab: &Tab, width: u32, height: u32) -> Result<()> {
    tab.viewport(width, height + 44).await?;
    tab.wait_for(&format!(
        "(() => {{ const v = JSON.parse(window.gallery.export_dom()).layout?.viewport;
                   return v?.width === {width} && v?.height === {height}; }})()"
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
        .context("four Extended FAB bounds")
}

async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.75
}

fn contains([x, y, w, h]: Rect, [a, b, c, d]: Rect) -> bool {
    a >= x - 0.75 && b >= y - 0.75 && a + c <= x + w + 0.75 && b + d <= y + h + 0.75
}

fn same_rect(a: Rect, b: Rect) -> bool {
    a.into_iter().zip(b).all(|(a, b)| near(a, b))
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

async fn theme(tab: &Tab, dark: bool) -> Result<()> {
    if (state(tab).await?["dark"] == true) != dark {
        click(tab, "extended-fab-theme").await?;
    }
    until(tab, &format!("s.dark === {dark}")).await?;
    tab.settle().await
}

async fn save_png(env: &Env, tab: &Tab, label: &str) -> Result<()> {
    tab.settle().await?;
    tab.screenshot(&env.artifact(&format!("material-extended-fab-{label}.png")))
        .await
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
        save_png(env, tab, label).await?;
        let path = env.artifact(&format!("material-extended-fab-{label}.png"));
        let decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        let mut reader = decoder.read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size().context("PNG buffer size")?];
        let frame = reader.next_frame(&mut pixels)?;
        let channels = match frame.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            other => bail!("unexpected Chrome PNG color type {other:?}"),
        };
        let viewport = tab
            .eval("innerWidth")
            .await?
            .as_f64()
            .context("viewport width")?;
        Ok(Self {
            pixels,
            scale: f64::from(frame.width) / viewport,
            frame,
            channels,
            canvas: tab.canvas_box().await?,
        })
    }

    fn sample(&self, x: f64, y: f64) -> Result<Rgb> {
        let x = ((x + self.canvas[0]) * self.scale).floor() as usize;
        let y = ((y + self.canvas[1]) * self.scale).floor() as usize;
        if x >= self.frame.width as usize || y >= self.frame.height as usize {
            bail!("Extended FAB sample outside the screenshot");
        }
        let offset = y * self.frame.line_size + x * self.channels;
        Ok(self.pixels[offset..offset + 3].try_into()?)
    }

    fn face_fill(&self, [x, y, width, _]: Rect) -> Result<Rgb> {
        self.sample(x + width / 2., y + 6.)
    }
}

fn focus_paint(image: &Image, [x, y, width, _]: Rect, ink: Rgb, visible: bool) -> Result<()> {
    let center = x + width / 2.;
    for offset in [-4.5, -3.5, -2.5] {
        let pixel = image.sample(center, y + offset)?;
        check!(
            (distance(pixel, ink) <= 12) == visible,
            "focus stroke at {offset} dp paints {pixel:?}, expected visible={visible} for {ink:?}"
        );
    }
    for offset in [-5.5, -1.5, -0.5] {
        check!(
            distance(image.sample(center, y + offset)?, ink) > 12,
            "focus stroke leaves its exterior and two dp gap clear at {offset} dp"
        );
    }
    Ok(())
}

fn distance(a: Rgb, b: Rgb) -> u16 {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

fn rgb(value: &Value) -> Result<Rgb> {
    let [r, g, b, _]: [u8; 4] = serde_json::from_value(value.clone()).context("RGBA role")?;
    Ok([r, g, b])
}

fn blend(under: Rgb, overlay: Rgb, opacity: f64) -> Rgb {
    std::array::from_fn(|index| {
        (f64::from(under[index]) * (1. - opacity) + f64::from(overlay[index]) * opacity).round()
            as u8
    })
}

fn measured_opacity(under: Rgb, overlay: Rgb, painted: Rgb) -> f64 {
    let (numerator, denominator) = under.into_iter().zip(overlay).zip(painted).fold(
        (0., 0.),
        |(numerator, denominator), ((under, over), pixel)| {
            let delta = f64::from(over) - f64::from(under);
            (
                numerator + (f64::from(pixel) - f64::from(under)) * delta,
                denominator + delta * delta,
            )
        },
    );
    if denominator > 0. {
        (numerator / denominator).clamp(0., 1.)
    } else {
        0.
    }
}

fn face_style(export: &Value) -> Result<&Value> {
    Ok(&find_node(export, FACE)?["style"])
}

fn corners(style: &Value) -> Result<[f64; 4]> {
    let values = &style["corners"];
    if values.is_null() {
        return Ok([style["radius"].as_f64().context("face radius")?; 4]);
    }
    let mut result = [0.; 4];
    for (radius, key) in
        result
            .iter_mut()
            .zip(["top_left", "top_right", "bottom_right", "bottom_left"])
    {
        *radius = values[key]
            .as_f64()
            .with_context(|| format!("face {key} radius"))?;
    }
    Ok(result)
}

fn ambient_blur(export: &Value) -> Result<f64> {
    find_node(export, FACE)?["box_shadows"][0]["blur"]
        .as_f64()
        .context("ambient Extended FAB shadow blur")
}

async fn check_anchor(tab: &Tab, face: Rect, rtl: bool, center: bool) -> Result<Rect> {
    let anchor = bounds(tab, ANCHOR).await?;
    let page = bounds(tab, PAGE).await?;
    let [x, y, w, h] = face;
    check!(
        contains(page, face) && near(y + h, page[1] + page[3] - 16.),
        "the face keeps its 16 dp bottom margin while its width changes"
    );
    let aligned = if center {
        near(x + w / 2., page[0] + page[2] / 2.)
    } else if rtl {
        near(x, page[0] + 16.)
    } else {
        near(x + w, page[0] + page[2] - 16.)
    };
    check!(
        aligned,
        "the physical face honors its logical horizontal anchor"
    );
    Ok(anchor)
}

async fn dimensions_and_palettes(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M95",
        "three Extended FAB sizes and six Material palettes paint their contours in both themes",
    );
    ready(tab, "d.size === 'small' && d.palette === 'tonal-primary' && d.expanded && d.expansion >= 0.999 && d.visibility_scale >= 0.999").await?;
    let mut sizes = Vec::new();
    for (label, height, radius, icon_size) in SIZES {
        choose(tab, "size", "size", label).await?;
        let face = bounds(tab, FACE).await?;
        let icon = bounds(tab, ICON).await?;
        let text = bounds(tab, LABEL).await?;
        let hit = bounds(tab, ACTION).await?;
        let export = dom(tab).await?;
        check!(
            near(face[3], height)
                && near(icon[2], icon_size)
                && near(icon[3], icon_size)
                && face[2] > face[3]
                && contains(hit, face)
                && contains(face, icon)
                && contains(face, text),
            "expanded {label} has the expected height, icon size and complete hit target"
        );
        check!(
            corners(face_style(&export)?)?
                .into_iter()
                .all(|corner| near(corner, radius)),
            "expanded {label} uses its Material corner radius"
        );
        let anchor = check_anchor(tab, face, false, false).await?;
        select(
            tab,
            "toggle-expand",
            "!d.requested_expanded && d.expansion <= 0.001",
        )
        .await?;
        let collapsed = bounds(tab, FACE).await?;
        check!(
            near(collapsed[2], height) && near(collapsed[3], height),
            "collapsed {label} is square at its Material size"
        );
        check_anchor(tab, collapsed, false, false).await?;
        select(
            tab,
            "toggle-expand",
            "d.requested_expanded && d.expansion >= 0.999",
        )
        .await?;
        sizes.push(json!({"size":label,"expanded":face,"collapsed":collapsed,"icon":icon,"text":text,"anchor":anchor}));
    }
    choose(tab, "size", "size", "small").await?;
    select(tab, "center", "d.center").await?;
    check_anchor(tab, bounds(tab, FACE).await?, false, true).await?;
    select(tab, "center", "!d.center").await?;

    let mut palettes = Vec::new();
    for dark in [false, true] {
        theme(tab, dark).await?;
        let mut fills = Vec::new();
        for palette in PALETTES {
            choose(tab, "color", "palette", palette).await?;
            tab.mouse_move(4., 58.).await?;
            tokio::time::sleep(Duration::from_millis(180)).await;
            let face = bounds(tab, FACE).await?;
            let [x, y, _, _] = face;
            let export = dom(tab).await?;
            let style = face_style(&export)?;
            let token = rgb(&style["background"])?;
            let ink = rgb(&find_node(&export, LABEL)?["style"]["foreground"])?;
            let icon_ink = rgb(&find_node(&export, ICON)?["fill_contour"]["color"])?;
            check_eq!(
                ink,
                icon_ink,
                "label and glyph share the palette's foreground role"
            );
            let image = Image::capture(
                env,
                tab,
                &format!("{palette}-{}", if dark { "dark" } else { "light" }),
            )
            .await?;
            let fill = image.face_fill(face)?;
            let corner = image.sample(x + 2., y + 2.)?;
            let inside = image.sample(x + 8., y + 8.)?;
            check!(
                distance(fill, token) <= 9
                    && distance(inside, token) <= 9
                    && distance(corner, token) > 14,
                "{palette} paints its fill inside the actual rounded contour"
            );
            check!(
                !fills.contains(&fill),
                "all six paints are distinct in this theme"
            );
            fills.push(fill);
            palettes
                .push(json!({"palette":palette,"dark":dark,"fill":fill,"ink":ink,"corner":corner}));
        }
    }
    theme(tab, false).await?;
    choose(tab, "color", "palette", "tonal-primary").await?;
    tab.mouse_move(4., 58.).await?;
    tab.settle().await?;
    let standard = ambient_blur(&dom(tab).await?)?;
    select(tab, "lowered", "d.lowered").await?;
    tab.mouse_move(4., 58.).await?;
    tab.settle().await?;
    let lowered = ambient_blur(&dom(tab).await?)?;
    let p = point(tab, ACTION).await?;
    tab.mouse_move(p.x, p.y).await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.hovered === {}",
        js(ACTION)
    ))
    .await?;
    tab.settle().await?;
    let lowered_hover = ambient_blur(&dom(tab).await?)?;
    check!(
        near(standard, 8.) && near(lowered, 3.) && near(lowered_hover, 6.),
        "standard rest and lowered rest/hover use Material elevations 3, 1 and 2"
    );
    save_png(env, tab, "lowered-hover").await?;
    select(tab, "lowered", "!d.lowered").await?;
    tab.mouse_move(4., 58.).await?;
    tab.settle().await?;
    Ok(
        json!({"sizes":sizes,"palettes":palettes,"ambient_blur_standard_and_lowered":[standard,lowered,lowered_hover]}),
    )
}

async fn action_semantics(tab: &Tab) -> Result<Value> {
    let action = projected(ACTION);
    tab.wait_for(&format!(
        "{action}?.getAttribute('role') === 'button' && {action}.getAttribute('aria-label') === {} && {action}.hasAttribute('data-surface-node') && {action}.getAttribute('data-surface-action') === 'press'",
        js(NAME)
    )).await?;
    for id in [FACE, ICON, LABEL] {
        tab.wait_for(&format!("{} === null", projected(id))).await?;
    }
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let matches: Vec<_> = tree["nodes"]
        .as_array()
        .context("Chrome AX nodes")?
        .iter()
        .filter(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == NAME
        })
        .collect();
    check_eq!(
        matches.len(),
        1,
        "Chrome exposes exactly one named Extended FAB button"
    );
    Ok(matches[0].clone())
}

async fn tab_to_action(tab: &Tab) -> Result<String> {
    let candidate = tab.eval(&format!(
        "(() => {{ const tabStops = [...document.querySelectorAll('#surface-accessibility [data-surface-node]')];
            const index = tabStops.indexOf({});
            return index > 0 ? tabStops[index - 1].dataset.surfaceId : null; }})()",
        projected(ACTION)
    )).await?;
    let previous = candidate
        .as_str()
        .context("visible Tab stop before the Extended FAB")?;
    focus(tab, previous).await?;
    tab.press("Tab").await?;
    focused(tab, ACTION).await?;
    Ok(previous.to_string())
}

async fn touch_tap(tab: &Tab, id: &str) -> Result<()> {
    let location = point(tab, id).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[{"x":location.x,"y":location.y,"id":1}]}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchEnd","touchPoints":[]}),
    )
    .await?;
    tab.settle().await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    Ok(())
}

async fn interaction(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M96",
        "real pointer and touch, keyboard and accessibility share one action with Material states",
    );
    let ax = action_semantics(tab).await?;
    let before = data(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    let face = bounds(tab, FACE).await?;
    let export = dom(tab).await?;
    let fill = rgb(&face_style(&export)?["background"])?;
    let ink = rgb(&find_node(&export, LABEL)?["style"]["foreground"])?;
    let rest = Image::capture(env, tab, "rest").await?;
    let ring_color = rgb(&state(tab).await?["button_demo"]["palette"]["secondary"])?;
    focus_paint(&rest, face, ring_color, false)?;
    let target = point(tab, ACTION).await?;
    tab.mouse_move(target.x, target.y).await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.hovered === {}",
        js(ACTION)
    ))
    .await?;
    tab.settle().await?;
    let hover = Image::capture(env, tab, "hover").await?;
    focus_paint(&hover, face, ring_color, false)?;
    let hover_fill = hover.face_fill(face)?;
    let hover_alpha = measured_opacity(fill, ink, hover_fill);
    check!(
        distance(hover_fill, blend(fill, ink, 20. / 255.)) <= 9
            && (hover_alpha - 20. / 255.).abs() <= 0.015,
        "the actual Canvas paint uses the 8% hover state layer"
    );
    let mut shadow = Vec::new();
    for gap in [4., 6., 8.] {
        let x = face[0] + face[2] / 2.;
        let y = face[1] + face[3] + gap;
        shadow.push((rest.sample(x, y)?, hover.sample(x, y)?));
    }
    check!(
        shadow
            .iter()
            .any(|&(rest, raised)| distance(rest, raised) > 3
                && rest
                    .iter()
                    .zip(raised)
                    .all(|(&before, after)| after <= before)),
        "the actual hover shadow darkens the area beyond rest elevation"
    );
    tab.mouse_down().await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(ACTION)
    ))
    .await?;
    ready(tab, &format!("d.actions === {before}")).await?;
    pin_clock(tab).await?;
    advance(tab, 300).await?;
    let pressed = Image::capture(env, tab, "pressed").await?;
    focus_paint(&pressed, face, ring_color, false)?;
    let pressed_fill = pressed.face_fill(face)?;
    let pressed_alpha = measured_opacity(fill, ink, pressed_fill);
    check!(
        distance(pressed_fill, blend(fill, ink, 26. / 255.)) <= 9
            && (pressed_alpha - 26. / 255.).abs() <= 0.015,
        "the actual held ripple reaches the 10% pressed tint and waits for release"
    );
    tab.mouse_up().await?;
    ready(tab, &format!("d.actions === {}", before + 1)).await?;
    tab.mouse_move(4., 58.).await?;
    advance(tab, 700).await?;

    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    let pointer_idle = Image::capture(env, tab, "mouse-released-away").await?;
    focus_paint(&pointer_idle, face, ring_color, false)?;
    check_eq!(
        pointer_idle.face_fill(face)?,
        rest.face_fill(face)?,
        "logical pointer focus leaves the face at rest once the ripple ends"
    );

    // The same logical target can receive a fresh request from the accessibility projection.
    tab.eval("document.getElementById('surface').focus()")
        .await?;
    focus(tab, ACTION).await?;
    let assistive = Image::capture(env, tab, "same-target-assistive-focus").await?;
    focus_paint(&assistive, face, ring_color, true)?;
    ready(tab, &format!("d.actions === {}", before + 1)).await?;

    let previous = tab_to_action(tab).await?;
    check_eq!(
        previous,
        "extended-fab-large-text",
        "the first Tab stop after the header is the primary action"
    );
    let ring = bounds(tab, FOCUS_RING).await?;
    check!(
        near(ring[0], face[0] - 5.)
            && near(ring[1], face[1] - 5.)
            && near(ring[2], face[2] + 10.)
            && near(ring[3], face[3] + 10.),
        "the keyboard focus ring has a 2 dp gap and 3 dp stroke"
    );
    let image = Image::capture(env, tab, "keyboard-focus").await?;
    focus_paint(&image, face, ring_color, true)?;
    let x = face[0] + face[2] / 2.;
    let ring_fill = image.sample(x, face[1] - 3.5)?;
    let gap_fill = image.sample(x, face[1] - 1.)?;
    let focus_fill = image.face_fill(face)?;
    let focused_alpha = measured_opacity(fill, ink, focus_fill);
    check!(
        distance(ring_fill, ring_color) <= 12 && distance(gap_fill, ring_color) > 12,
        "actual paint distinguishes the external indicator from its gap"
    );
    check!(
        distance(focus_fill, blend(fill, ink, 26. / 255.)) <= 9
            && (focused_alpha - 26. / 255.).abs() <= 0.015,
        "keyboard focus paints the 10% Canvas state layer"
    );

    restore_clock(tab).await?;

    for (index, key) in ["Enter", "Space"].into_iter().enumerate() {
        tab.press(key).await?;
        ready(tab, &format!("d.actions === {}", before + 2 + index as u64)).await?;
        focused(tab, ACTION).await?;
    }
    tab.eval(&format!("{}.click()", projected(ACTION))).await?;
    ready(tab, &format!("d.actions === {}", before + 4)).await?;
    tab.eval("(() => { window.fabTrustedTouch = false; document.addEventListener('pointerdown',
        e => { if (e.target?.id === 'surface' && e.pointerType === 'touch' && e.isTrusted) window.fabTrustedTouch = true; },
        {capture:true,passive:true}); })()").await?;
    touch_tap(tab, ACTION).await?;
    ready(tab, &format!("d.actions === {}", before + 5)).await?;
    tab.wait_for("window.fabTrustedTouch").await?;
    until(tab, &format!("s.focused === {}", js(ACTION))).await?;
    let touch = Image::capture(env, tab, "touch-after-keyboard").await?;
    focus_paint(&touch, face, ring_color, false)?;
    tab.eval(&format!("{}.click()", projected(ACTION))).await?;
    ready(tab, &format!("d.actions === {}", before + 6)).await?;
    let assistive = Image::capture(env, tab, "same-target-assistive-activation").await?;
    focus_paint(&assistive, face, ring_color, true)?;
    Ok(
        json!({"ax":ax,"tab_previous":previous,"actions":before+6,"hover_alpha":hover_alpha,
        "pressed_alpha":pressed_alpha,"focused_alpha":focused_alpha,"hover_fill":hover_fill,
        "pressed_fill":pressed_fill,"focused_fill":focus_fill,"shadow":shadow,"focus_ring":ring,"focus_ink":ring_fill}),
    )
}

async fn reduce_motion(tab: &Tab, reduced: bool) -> Result<()> {
    let value = if reduced { "reduce" } else { "no-preference" };
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":value}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "matchMedia({}).matches",
        js(format!("(prefers-reduced-motion: {value})"))
    ))
    .await?;
    ready(tab, &format!("d.reduced_motion === {reduced}")).await
}

async fn pin_clock(tab: &Tab) -> Result<()> {
    tab.eval("(() => { const start = performance.now(); window.extendedFabTime = 0;
        Object.defineProperty(performance,'now',{configurable:true,value:() => start + window.extendedFabTime}); })()").await?;
    Ok(())
}

async fn advance(tab: &Tab, time: u32) -> Result<()> {
    tab.eval(&format!("window.extendedFabTime = {time}"))
        .await?;
    tab.settle().await
}

async fn restore_clock(tab: &Tab) -> Result<()> {
    tab.eval("delete performance.now").await?;
    tab.settle().await
}

async fn wheel(tab: &Tab, dy: f64) -> Result<()> {
    let area = point(tab, SCROLL).await?;
    tab.mouse_move(area.x, area.y).await?;
    let scale = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("wheel scale")?;
    tab.wheel(0., dy * scale).await?;
    tab.settle().await
}

async fn expect_scroll(tab: &Tab, offset: f64) -> Result<()> {
    ready(tab, &format!("Math.abs(d.scroll_y - {offset}) <= 0.75")).await?;
    let export = dom(tab).await?;
    let actual = find_node(&export, SCROLL)?["style"]["scroll_y"]
        .as_f64()
        .context("body scroll offset")?;
    check!(
        near(actual, offset),
        "the body consumes the actual wheel travel"
    );
    Ok(())
}

fn check_motion_channels(model: &Value, expected: [(&str, f64); 2]) -> Result<()> {
    for (name, value) in expected {
        let actual = model[name]
            .as_f64()
            .with_context(|| format!("motion channel {name}"))?;
        check!(
            (actual - value).abs() <= 0.0006,
            "authored Extended FAB motion channel {name} is {actual}, expected {value}"
        );
    }
    Ok(())
}

async fn scroll_morph(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M97",
        "real wheel moves the body, morphing reverses smoothly, and Reduce Motion keeps one anchored action",
    );
    reduce_motion(tab, false).await?;
    focus(tab, ACTION).await?;
    ready(
        tab,
        "d.requested_expanded && d.expansion >= 0.999 && d.label_opacity >= 0.999",
    )
    .await?;
    let expanded = bounds(tab, FACE).await?;
    let note_before = bounds(tab, "extended-fab-note-0").await?;
    expect_scroll(tab, 0.).await?;
    pin_clock(tab).await?;
    wheel(tab, 20.).await?;
    expect_scroll(tab, 20.).await?;
    ready(tab, "d.requested_expanded && d.expansion >= 0.999").await?;
    wheel(tab, 20.).await?;
    expect_scroll(tab, 40.).await?;
    ready(tab, "!d.requested_expanded && d.expansion >= 0.999").await?;
    check!(
        same_rect(expanded, bounds(tab, FACE).await?),
        "the morph begins at the same position and width"
    );
    check!(
        near(
            note_before[1] - bounds(tab, "extended-fab-note-0").await?[1],
            40.
        ),
        "painted note geometry moved by all 40 dp of scroll demand"
    );

    advance(tab, 80).await?;
    ready(
        tab,
        "d.expansion > 0.02 && d.expansion < 0.98 && d.label_opacity > 0 && d.label_opacity < 0.99",
    )
    .await?;
    let partial = bounds(tab, FACE).await?;
    let partial_state = data(tab).await?;
    check_motion_channels(
        &partial_state,
        [("expansion", 0.3642985509), ("label_opacity", 0.1595314335)],
    )?;
    check!(
        near(partial[2], 56. + (expanded[2] - 56.) * 0.3642985509),
        "actual width follows the exact shrink curve"
    );
    check!(
        partial[2] < expanded[2] - 3. && partial[2] > 58.,
        "the intermediate width is painted between endpoints"
    );
    check_anchor(tab, partial, false, false).await?;
    focused(tab, ACTION).await?;
    action_semantics(tab).await?;
    save_png(env, tab, "wheel-morph-middle").await?;

    wheel(tab, -6.).await?;
    expect_scroll(tab, 34.).await?;
    ready(tab, "d.requested_expanded").await?;
    check!(
        same_rect(partial, bounds(tab, FACE).await?),
        "wheel reversal preserves the current anchored geometry at the same clock time"
    );
    advance(tab, 160).await?;
    let growing = bounds(tab, FACE).await?;
    check_motion_channels(
        &data(tab).await?,
        [("expansion", 0.7684148833), ("label_opacity", 0.1595314335)],
    )?;
    check!(
        growing[2] > partial[2] + 1.0 && growing[2] < expanded[2],
        "the reversed morph grows toward its original width"
    );
    check_anchor(tab, growing, false, false).await?;
    advance(tab, 700).await?;
    ready(tab, "d.expansion >= 0.999 && d.label_opacity >= 0.999").await?;
    check!(
        same_rect(expanded, bounds(tab, FACE).await?),
        "the reversed morph settles at the initial face"
    );
    focused(tab, ACTION).await?;

    reduce_motion(tab, true).await?;
    wheel(tab, 60.).await?;
    expect_scroll(tab, 94.).await?;
    ready(
        tab,
        "!d.requested_expanded && d.expansion === 0 && d.label_opacity === 0",
    )
    .await?;
    let collapsed = bounds(tab, FACE).await?;
    check!(
        near(collapsed[2], 56.) && near(collapsed[3], 56.),
        "Reduce Motion reaches the compact square at the frozen frame time"
    );
    check_anchor(tab, collapsed, false, false).await?;
    focused(tab, ACTION).await?;
    action_semantics(tab).await?;
    let actions = data(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    tab.press("Space").await?;
    ready(tab, &format!("d.actions === {}", actions + 1)).await?;
    save_png(env, tab, "wheel-reduced-collapsed").await?;
    wheel(tab, -60.).await?;
    expect_scroll(tab, 34.).await?;
    ready(
        tab,
        "d.requested_expanded && d.expansion === 1 && d.label_opacity === 1",
    )
    .await?;
    check!(
        same_rect(expanded, bounds(tab, FACE).await?),
        "Reduce Motion restores the full face at the same frozen frame time"
    );
    restore_clock(tab).await?;
    reduce_motion(tab, false).await?;
    Ok(
        json!({"expanded":expanded,"partial":partial,"partial_state":partial_state,
        "reversing":growing,"collapsed":collapsed,"body_offsets":[0,20,40,34,94,34],"compact_keyboard_action":actions+1}),
    )
}

fn clearance([left, top, width, height]: Rect, radii: [f64; 4], x: f64, y: f64) -> f64 {
    let [l, t, r, b] = [x - left, y - top, left + width - x, top + height - y];
    let mut edge = l.min(t).min(r).min(b);
    for ((horizontal, vertical), radius) in [(l, t), (r, t), (r, b), (l, b)].into_iter().zip(radii)
    {
        let radius = radius.min(width.min(height) / 2.);
        if horizontal < radius && vertical < radius {
            edge = edge.min(radius - (radius - horizontal).hypot(radius - vertical));
        }
    }
    edge
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M98",
        "the 320 dp dark RTL Extended FAB mirrors its icon and paints all six 200% glyphs inside the rounded face",
    );
    choose(tab, "size", "size", "large").await?;
    theme(tab, true).await?;
    select(tab, "rtl", "d.rtl").await?;
    select(tab, "large-text", "d.text_scale === 2").await?;
    viewport(tab, 320, 720).await?;
    let face = bounds(tab, FACE).await?;
    let label = bounds(tab, LABEL).await?;
    let icon = bounds(tab, ICON).await?;
    let hit = bounds(tab, ACTION).await?;
    check!(
        contains([0., 0., 320., 720.], hit)
            && contains(hit, face)
            && contains(face, label)
            && contains(face, icon)
            && hit[2] >= 48.
            && hit[3] >= 48.,
        "the compact face, icon and label fit inside a complete pointer target"
    );
    check!(
        icon[0] >= label[0] + label[2] + 1.
            && near(icon[1] + icon[3] / 2., label[1] + label[3] / 2.),
        "the leading icon moves to the right of the Chinese label in RTL"
    );
    check_anchor(tab, face, true, false).await?;
    let export = dom(tab).await?;
    let radii = corners(face_style(&export)?)?;
    let node = find_node(&export, LABEL)?;
    check_eq!(
        node["text"],
        json!(NAME),
        "the compact action keeps the complete Chinese label"
    );
    let label_style = &node["style"];
    let glyph_width = label_style["font_size"].as_f64().context("glyph width")? * 2.;
    let line_height = label_style["line_height"]
        .as_f64()
        .context("glyph line height")?
        * 2.;
    let columns = ((label[2] + 0.75) / glyph_width).floor() as usize;
    check!(
        columns == 3 && near(label[3], line_height * 2.),
        "all six glyphs fit on two complete lines of three"
    );
    let ink = rgb(&label_style["foreground"])?;
    let image = Image::capture(env, tab, "compact-dark-rtl-200").await?;
    let mut glyph_ink = [[0; 3]; 2];
    let mut minimum = f64::INFINITY;
    for (line, cells) in glyph_ink.iter_mut().enumerate() {
        for (column, count) in cells.iter_mut().enumerate() {
            let x0 = label[0] + glyph_width * column as f64;
            let y0 = label[1] + line_height * line as f64;
            for y in 0..line_height.floor() as u32 {
                for x in 0..glyph_width.floor() as u32 {
                    let x = x0 + f64::from(x) + 0.5;
                    let y = y0 + f64::from(y) + 0.5;
                    if distance(image.sample(x, y)?, ink) <= 24 {
                        *count += 1;
                        minimum = minimum.min(clearance(face, radii, x, y));
                    }
                }
            }
            check!(
                *count > 20,
                "compact line {}, column {} paints a full-scale CJK glyph",
                line + 1,
                column + 1
            );
        }
    }
    check!(
        minimum >= 0.75,
        "all compact glyph ink stays inside the rounded face, clearance {minimum:.2} dp"
    );
    action_semantics(tab).await?;
    let before = data(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    let ring_color = rgb(&state(tab).await?["button_demo"]["palette"]["secondary"])?;
    tab_to_action(tab).await?;
    let keyboard = Image::capture(env, tab, "compact-dark-rtl-200-keyboard").await?;
    focus_paint(&keyboard, face, ring_color, true)?;
    touch_tap(tab, ACTION).await?;
    ready(tab, &format!("d.actions === {}", before + 1)).await?;
    let touch = Image::capture(env, tab, "compact-dark-rtl-200-touch").await?;
    focus_paint(&touch, face, ring_color, false)?;
    Ok(
        json!({"face":face,"label":label,"icon":icon,"hit":hit,"glyph_ink":glyph_ink,
        "minimum_ink_clearance":minimum,"actions":before+1}),
    )
}

async fn unavailable(tab: &Tab) -> Result<()> {
    let control = projected(ACTION);
    tab.wait_for(&format!("!{control} || ({control}.getAttribute('aria-disabled') === 'true' && !{control}.hasAttribute('data-surface-action'))")).await
}

async fn variants_and_visibility(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M99",
        "text-only stays legible, and disabled or exiting actions yield focus and block activation",
    );
    select(tab, "text-only", "d.text_only && d.expanded").await?;
    let text_face = bounds(tab, FACE).await?;
    select(tab, "toggle-expand", "!d.requested_expanded && d.expanded").await?;
    check!(
        same_rect(text_face, bounds(tab, FACE).await?)
            && contains(text_face, bounds(tab, LABEL).await?),
        "the collapsed request keeps text-only visible at full width"
    );
    tab.wait_for(&format!(
        "window.gallery.control_bounds({}).length === 0",
        js(ICON)
    ))
    .await?;
    action_semantics(tab).await?;
    save_png(env, tab, "text-only").await?;
    select(tab, "toggle-expand", "d.requested_expanded").await?;
    select(tab, "text-only", "!d.text_only").await?;
    ready(tab, "d.expansion >= 0.999").await?;

    let actions = data(tab).await?["actions"]
        .as_u64()
        .context("initial action count")?;
    let preceding = tab_to_action(tab).await?;
    select(tab, "disable", "d.disabled").await?;
    unavailable(tab).await?;
    focus(tab, &preceding).await?;
    tab.press("Tab").await?;
    focused(tab, VISIBILITY).await?;
    click(tab, ACTION).await?;
    ready(tab, &format!("d.disabled && d.actions === {actions}")).await?;
    save_png(env, tab, "disabled").await?;
    select(tab, "disable", "!d.disabled").await?;
    action_semantics(tab).await?;

    select(tab, "hide-on-press", "d.hide_on_press").await?;
    reduce_motion(tab, false).await?;
    focus(tab, ACTION).await?;
    let shown = bounds(tab, FACE).await?;
    pin_clock(tab).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("!d.visible && d.actions === {}", actions + 1)).await?;
    focused(tab, VISIBILITY).await?;
    unavailable(tab).await?;
    advance(tab, 100).await?;
    ready(tab,"d.visibility_scale > 0.4 && d.visibility_scale < 0.99 && d.visibility_opacity > 0 && d.visibility_opacity < 0.99").await?;
    let exiting = bounds(tab, FACE).await?;
    let exit_state = data(tab).await?;
    check_motion_channels(
        &exit_state,
        [
            ("visibility_scale", 0.9352449988),
            ("visibility_opacity", 0.6771891708),
        ],
    )?;
    let scale = exit_state["visibility_scale"]
        .as_f64()
        .context("exit scale")?;
    check!(
        exiting[2] < shown[2] - 1.
            && exiting[3] < shown[3] - 1.
            && near(exiting[2], shown[2] * scale)
            && near(exiting[3], shown[3] * scale),
        "the exiting face visibly shrinks by the sampled motion scale"
    );
    let exit_slot = bounds(tab, ACTION).await?;
    check!(
        contains(exit_slot, exiting),
        "the exit paint stays within the anchored allocation"
    );
    check_anchor(tab, exit_slot, false, false).await?;
    save_png(env, tab, "visibility-exit").await?;
    click(tab, FACE).await?;
    ready(tab, &format!("!d.visible && d.actions === {}", actions + 1)).await?;
    advance(tab, 320).await?;
    ready(
        tab,
        "d.visibility_opacity === 0 && d.visibility_scale <= 0.401",
    )
    .await?;
    unavailable(tab).await?;

    click(tab, VISIBILITY).await?;
    ready(tab, "d.visible").await?;
    advance(tab, 550).await?;
    ready(tab,"d.visibility_scale > 0.4 && d.visibility_scale < 0.999 && d.visibility_opacity > 0 && d.visibility_opacity < 0.999").await?;
    let entering = bounds(tab, FACE).await?;
    let entry = data(tab).await?;
    check_motion_channels(
        &entry,
        [
            ("visibility_scale", 0.9626929992),
            ("visibility_opacity", 0.9378216654),
        ],
    )?;
    save_png(env, tab, "visibility-entry").await?;
    advance(tab, 900).await?;
    ready(
        tab,
        "d.visibility_scale >= 0.999 && d.visibility_opacity >= 0.999",
    )
    .await?;
    check!(
        same_rect(shown, bounds(tab, FACE).await?),
        "the shown action returns to the same anchored face"
    );
    restore_clock(tab).await?;
    select(tab, "hide-on-press", "!d.hide_on_press").await?;
    action_semantics(tab).await?;
    tab_to_action(tab).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.visible && d.actions === {}", actions + 2)).await?;
    Ok(
        json!({"text_face":text_face,"shown":shown,"exit_face":exiting,"exit_state":exit_state,
        "entry_face":entering,"entry_state":entry,"hide_focus":VISIBILITY,"actions":actions+2}),
    )
}

async fn open(tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    viewport(tab, 1100, 880).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "extended-fab-demo-show").await?;
    ready(tab, "d.open && d.visibility_scale >= 0.999").await
}

async fn journey(env: &Env, chrome: &Chrome, url: &str, tab: &Tab) -> Result<()> {
    open(tab).await?;
    let appearance = dimensions_and_palettes(env, tab).await?;
    let state = interaction(env, tab).await?;
    tab.goto(url).await?;
    open(tab).await?;
    let motion = scroll_morph(env, tab).await?;
    tab.goto(url).await?;
    open(tab).await?;
    let compact = compact(env, tab).await?;
    tab.goto(url).await?;
    open(tab).await?;
    let visibility = variants_and_visibility(env, tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "Extended FAB page errors: {errors:?}");
    env.write_json(
        "browser-material-extended-fab.json",
        &json!({"browser":chrome.version,
        "appearance":appearance,"interaction":state,"movement":motion,"compact":compact,
        "visibility":visibility,"errors":errors}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, url, &tab).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-extended-fab-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-extended-fab-failure.png"))
            .await;
    }
    result
}

async fn visibility_frame(
    env: &Env,
    tab: &Tab,
    label: &str,
    full: Rect,
    scale: f64,
    opacity: f64,
) -> Result<Value> {
    let model = data(tab).await?;
    check_motion_channels(
        &model,
        [("visibility_scale", scale), ("visibility_opacity", opacity)],
    )?;
    let face = bounds(tab, FACE).await?;
    let slot = bounds(tab, ACTION).await?;
    check!(
        near(face[2], full[2] * scale) && near(face[3], full[3] * scale) && contains(slot, face),
        "{label} keeps the scaled face inside the anchored action"
    );
    check_anchor(tab, slot, true, false).await?;
    let image = Image::capture(env, tab, label).await?;
    let probe = [face[0] + face[2] / 2., face[1] + 6.];
    let pixel = image.sample(probe[0], probe[1])?;
    let report = json!({
        "face":face, "scale":model["visibility_scale"], "opacity":model["visibility_opacity"],
        "probe":probe, "pixel":pixel, "image":format!("material-extended-fab-{label}.png")
    });
    Ok(report)
}

pub(super) async fn run_exact_visibility(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        MOTION_STEPS[0],
        "320 dp dark RTL Extended FAB paints exact entry and exit frames and respects reduced motion",
    );
    let tab = chrome.page(1100, 924, 2.).await?;
    tab.goto(url).await?;
    open(&tab).await?;
    choose(&tab, "size", "size", "large").await?;
    theme(&tab, true).await?;
    select(&tab, "rtl", "d.rtl").await?;
    select(&tab, "large-text", "d.text_scale === 2").await?;
    select(&tab, "hide-on-press", "d.hide_on_press").await?;
    viewport(&tab, 320, 720).await?;
    reduce_motion(&tab, false).await?;
    focus(&tab, ACTION).await?;
    let full = bounds(&tab, FACE).await?;
    check!(
        near(full[2], 288.) && near(full[3], 132.),
        "compact dark 200% face uses the full measured label"
    );
    let actions = data(&tab).await?["actions"]
        .as_u64()
        .context("compact action count")?;
    pin_clock(&tab).await?;
    tab.press("Enter").await?;
    ready(
        &tab,
        &format!("!d.visible && d.actions === {}", actions + 1),
    )
    .await?;
    focused(&tab, VISIBILITY).await?;
    unavailable(&tab).await?;

    advance(&tab, 100).await?;
    let exit = visibility_frame(
        env,
        &tab,
        "exact-compact-exit-100",
        full,
        0.9352449988,
        0.6771891708,
    )
    .await?;
    advance(&tab, 150).await?;
    let separated = data(&tab).await?;
    check_motion_channels(
        &separated,
        [
            ("visibility_scale", 0.8474270726),
            ("visibility_opacity", 0.),
        ],
    )?;
    advance(&tab, 250).await?;
    check_motion_channels(
        &data(&tab).await?,
        [("visibility_scale", 0.4), ("visibility_opacity", 0.)],
    )?;
    let blank = Image::capture(env, &tab, "exact-compact-hidden").await?;
    unavailable(&tab).await?;
    focused(&tab, VISIBILITY).await?;
    tab.press("Enter").await?;
    ready(&tab, "d.visible").await?;

    advance(&tab, 350).await?;
    let entry = visibility_frame(
        env,
        &tab,
        "exact-compact-entry-100",
        full,
        0.7814208695,
        0.6357014491,
    )
    .await?;
    advance(&tab, 750).await?;
    ready(
        &tab,
        "d.visibility_scale === 1 && d.visibility_opacity === 1",
    )
    .await?;
    let full_image = Image::capture(env, &tab, "exact-compact-shown").await?;
    let opaque = full_image.face_fill(full)?;
    check!(
        same_rect(full, bounds(&tab, FACE).await?),
        "entry returns to the original full-size face"
    );
    for sample in [&exit, &entry] {
        let [x, y]: [f64; 2] = serde_json::from_value(sample["probe"].clone())?;
        let samples: Rgb = serde_json::from_value(sample["pixel"].clone())?;
        let under = blank.sample(x, y)?;
        check!(
            distance(samples, under) >= 12 && distance(samples, opaque) >= 12,
            "original WebGPU pixels show an intermediate opacity, sampled {samples:?}, page {under:?}, full face {opaque:?}"
        );
    }
    action_semantics(&tab).await?;
    focus(&tab, ACTION).await?;

    reduce_motion(&tab, true).await?;
    tab.press("Enter").await?;
    ready(&tab, "!d.visible && d.reduced_motion && d.visibility_opacity === 0 && d.visibility_scale <= 0.401").await?;
    focused(&tab, VISIBILITY).await?;
    unavailable(&tab).await?;
    tab.press("Enter").await?;
    ready(
        &tab,
        "d.visible && d.visibility_opacity === 1 && d.visibility_scale === 1",
    )
    .await?;
    check_eq!(
        data(&tab).await?["actions"],
        actions + 2,
        "each keyboard activation produces one action"
    );
    check!(
        tab.errors().is_empty(),
        "exact Extended FAB page errors: {:?}",
        tab.errors()
    );
    env.write_json(
        "browser-material-extended-fab-exact-visibility.json",
        &json!({
            "browser":chrome.version, "steps":MOTION_STEPS, "full":full, "opaque":opaque,
            "exit":exit, "entry":entry, "separated":separated, "after_reduce":data(&tab).await?,
            "hide_focus":VISIBILITY,"actions":actions+2
        }),
    )
}

pub(super) async fn run_ripple(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        RIPPLE_STEPS[0],
        "Extended FAB ripple stays inside its rounded face, cancels cleanly and respects Reduce Motion",
    );
    let tab = chrome.page(320, 764, 2.).await?;
    tab.goto(url).await?;
    open(&tab).await?;
    choose(&tab, "size", "size", "large").await?;
    theme(&tab, true).await?;
    select(&tab, "rtl", "d.rtl").await?;
    select(&tab, "large-text", "d.text_scale === 2").await?;
    viewport(&tab, 320, 720).await?;
    reduce_motion(&tab, false).await?;
    tab.mouse_move(4., 58.).await?;
    pin_clock(&tab).await?;
    advance(&tab, 0).await?;

    let face = bounds(&tab, FACE).await?;
    let export = dom(&tab).await?;
    let style = face_style(&export)?;
    let fill = rgb(&style["background"])?;
    let ink = rgb(&find_node(&export, LABEL)?["style"]["foreground"])?;
    let near = [face[0] + 8., face[1] + face[3] / 2.];
    let far = [face[0] + face[2] - 8., face[1] + face[3] / 2.];
    let corner = [face[0] + 1., face[1] + 1.];
    let label = bounds(&tab, LABEL).await?;
    let icon = bounds(&tab, ICON).await?;
    let rest = Image::capture(env, &tab, "ripple-compact-dark-rtl-200-baseline").await?;
    let before = [
        rest.sample(near[0], near[1])?,
        rest.sample(far[0], far[1])?,
        rest.sample(corner[0], corner[1])?,
    ];
    check!(
        distance(before[0], fill) <= 9 && distance(before[1], fill) <= 9,
        "the near and far probes start on the clear face fill"
    );
    check!(
        !contains(label, [near[0], near[1], 0., 0.]) && !contains(icon, [near[0], near[1], 0., 0.]),
        "the ripple contact probe stays clear of the label and icon"
    );

    tab.eval(
        "(() => { window.extendedFabRippleEvents = []; const canvas = document.getElementById('surface');\
         for (const type of ['pointerdown','pointerup','pointercancel']) canvas.addEventListener(type, event => {\
           if (event.isTrusted) window.extendedFabRippleEvents.push({phase:type,device:event.pointerType});\
         }, {capture:true,passive:true}); })()",
    )
    .await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    let canvas = tab.canvas_box().await?;
    let actions = data(&tab).await?["actions"]
        .as_u64()
        .context("Extended FAB actions before canceled touch")?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[{"x":canvas[0]+near[0],"y":canvas[1]+near[1],"id":1}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(ACTION)
    ))
    .await?;
    // Draw the first pressed frame before advancing the ripple clock.
    advance(&tab, 0).await?;
    // A touch ripple starts 150 ms after that frame.
    advance(&tab, 196).await?;
    let early = Image::capture(env, &tab, "ripple-compact-dark-rtl-200-early").await?;
    let early_pixels = [
        early.sample(near[0], near[1])?,
        early.sample(far[0], far[1])?,
        early.sample(corner[0], corner[1])?,
    ];
    check!(
        distance(early_pixels[0], before[0]) >= 5
            && distance(early_pixels[1], before[1]) <= 4
            && distance(early_pixels[2], before[2]) <= 4,
        "the early ripple changes only its near probe and stays inside the rounded corner"
    );
    advance(&tab, 450).await?;
    let held = Image::capture(env, &tab, "ripple-compact-dark-rtl-200-held").await?;
    let held_pixels = [
        held.sample(near[0], near[1])?,
        held.sample(far[0], far[1])?,
        held.sample(corner[0], corner[1])?,
    ];
    check!(
        distance(held_pixels[1], before[1]) >= 5 && distance(held_pixels[2], before[2]) <= 4,
        "the held ripple reaches the far probe but stays clipped at the rounded corner"
    );
    check_eq!(
        data(&tab).await?["actions"],
        json!(actions),
        "held touch does not activate the action"
    );
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    until(
        &tab,
        &format!(
            "JSON.parse(window.gallery.export_dom()).interaction.pressed !== {} && s.extended_fab.actions === {actions}",
            js(ACTION)
        ),
    )
    .await?;
    until(&tab, &format!("s.focused === {}", js(ACTION))).await?;
    // Remove the focus tint before comparing the cancelled face to its resting paint.
    focus(&tab, "extended-fab-theme").await?;
    let cancelled = Image::capture(env, &tab, "ripple-compact-dark-rtl-200-cancelled").await?;
    let cancelled_probe = cancelled.sample(near[0], near[1])?;
    check!(
        distance(cancelled_probe, before[0]) <= 4
            && distance(cancelled.sample(far[0], far[1])?, before[1]) <= 4
            && distance(cancelled.sample(corner[0], corner[1])?, before[2]) <= 4,
        "cancellation restores clear paint after focus moves away"
    );
    let events = tab
        .eval_json("JSON.stringify(window.extendedFabRippleEvents)")
        .await?;
    check_eq!(
        events,
        json!([
            {"phase":"pointerdown","device":"touch"},
            {"phase":"pointercancel","device":"touch"}
        ]),
        "trusted touch cancellation clears the held press without activating"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    restore_clock(&tab).await?;

    reduce_motion(&tab, true).await?;
    let reduced_before =
        Image::capture(env, &tab, "ripple-compact-dark-rtl-200-reduced-baseline").await?;
    let reduced_base = [
        reduced_before.sample(near[0], near[1])?,
        reduced_before.sample(far[0], far[1])?,
    ];
    check!(
        distance(reduced_base[0], before[0]) <= 4 && distance(reduced_base[1], before[1]) <= 4,
        "Reduce Motion starts from the clear face"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[{"x":canvas[0]+near[0],"y":canvas[1]+near[1],"id":1}]}),
    )
    .await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(ACTION)
    ))
    .await?;
    let reduced = Image::capture(env, &tab, "ripple-compact-dark-rtl-200-reduced-pressed").await?;
    let reduced_pixels = [
        reduced.sample(near[0], near[1])?,
        reduced.sample(far[0], far[1])?,
    ];
    check!(
        distance(reduced_pixels[0], blend(fill, ink, 26. / 255.)) <= 10
            && distance(reduced_pixels[1], blend(fill, ink, 26. / 255.)) <= 10,
        "Reduce Motion keeps a static 10% pressed layer across the face"
    );
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    until(
        &tab,
        &format!(
            "JSON.parse(window.gallery.export_dom()).interaction.pressed !== {} && s.extended_fab.actions === {actions}",
            js(ACTION)
        ),
    )
    .await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    reduce_motion(&tab, false).await?;
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "Extended FAB ripple page errors: {errors:?}"
    );
    let report = json!({
        "browser":chrome.version,
        "profile":"compact-dark-rtl-200",
        "face":face,
        "label":label,
        "icon":icon,
        "canvas":canvas,
        "device_pixel_ratio":tab.eval("devicePixelRatio").await?,
        "probes":{"near":near,"far":far,"corner":corner},
        "baseline":before,
        "early":early_pixels,
        "held":held_pixels,
        "cancel_events":events,
        "cancelled_probe":cancelled_probe,
        "reduced_baseline":reduced_base,
        "reduced_pressed":reduced_pixels,
        "reduced_motion":true,
        "actions_before_and_after_cancel":actions,
        "images":[
            "material-extended-fab-ripple-compact-dark-rtl-200-baseline.png",
            "material-extended-fab-ripple-compact-dark-rtl-200-early.png",
            "material-extended-fab-ripple-compact-dark-rtl-200-held.png",
            "material-extended-fab-ripple-compact-dark-rtl-200-cancelled.png",
            "material-extended-fab-ripple-compact-dark-rtl-200-reduced-baseline.png",
            "material-extended-fab-ripple-compact-dark-rtl-200-reduced-pressed.png"
        ],
        "errors":errors
    });
    env.write_json("browser-material-extended-fab-ripple.json", &report)
}

fn system_rgba(value: &Value, role: &str) -> Result<[u8; 4]> {
    let color: [u8; 4] = serde_json::from_value(value.clone())
        .with_context(|| format!("{role} browser system color"))?;
    check_eq!(color[3], 255, format!("{role} is opaque"));
    Ok(color)
}

async fn forced_scheme(tab: &Tab, css: &Value, dark: bool) -> Result<Value> {
    let media = tab
        .eval("matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'")
        .await?;
    let expected = if dark { "dark" } else { "light" };
    check_eq!(media, expected, "browser media selects {expected} colors");
    let canvas = &css["pairs"]["canvas"];
    let background = system_rgba(&canvas["background"], "CSS Canvas")?;
    let foreground = system_rgba(&canvas["foreground"], "CSS CanvasText")?;
    let brightness =
        |[r, g, b, _]: [u8; 4]| 2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b);
    check!(
        brightness(background) != brightness(foreground)
            && (brightness(background) < brightness(foreground)) == dark,
        "the measured CSS Canvas and CanvasText pair has {expected} polarity: {background:?} and {foreground:?}"
    );
    Ok(media)
}

async fn forced_wide(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        FORCED_STEPS[0],
        "wide light Extended FAB uses host ButtonFace and ButtonText with a separate CanvasText focus edge",
    );
    open(tab).await?;
    super::material_web_contrast::media_scheme(tab, true, false, Some("light")).await?;
    let forced = super::material_web_contrast::contrast(tab, "forced").await?;
    let css = super::material_web_contrast::palette_with_disabled(tab, &forced).await?;
    let media_scheme = forced_scheme(tab, &css, false).await?;
    let face = bounds(tab, FACE).await?;
    let icon = bounds(tab, ICON).await?;
    let label = bounds(tab, LABEL).await?;
    let action = bounds(tab, ACTION).await?;
    check!(
        contains(action, face) && contains(face, icon) && contains(face, label),
        "wide button keeps its complete hit and content geometry"
    );
    let button_face = system_rgba(
        &forced["system_colors"]["button"]["background"],
        "ButtonFace",
    )?;
    let button_text = system_rgba(
        &forced["system_colors"]["button"]["foreground"],
        "ButtonText",
    )?;
    let canvas_text = system_rgba(
        &forced["system_colors"]["canvas"]["foreground"],
        "CanvasText",
    )?;
    let export = dom(tab).await?;
    check_eq!(
        rgb(&face_style(&export)?["background"])?,
        button_face[..3],
        "face exports the browser ButtonFace RGB"
    );
    check_eq!(
        rgb(&find_node(&export, LABEL)?["style"]["foreground"])?,
        button_text[..3],
        "label exports the browser ButtonText RGB"
    );
    let before = data(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    focus(tab, ACTION).await?;
    let ring_bounds = bounds(tab, FOCUS_RING).await?;
    let focused_export = dom(tab).await?;
    let ring = find_node(&focused_export, FOCUS_RING)?;
    check_eq!(
        face_style(&focused_export)?["border_width"],
        json!(2.),
        "face has an explicit two dp edge"
    );
    check_eq!(
        face_style(&focused_export)?["border_color"],
        json!(button_text),
        "enabled edge uses exact ButtonText"
    );
    check!(
        near(ring_bounds[0], face[0] - 5.)
            && near(ring_bounds[1], face[1] - 5.)
            && near(ring_bounds[2], face[2] + 10.)
            && near(ring_bounds[3], face[3] + 10.),
        "focus ring keeps a two dp clear gap outside the face edge"
    );
    let image = Image::capture(env, tab, "forced-wide-light-focused").await?;
    focus_paint(&image, face, canvas_text[..3].try_into()?, true)?;
    tab.press("Enter").await?;
    until(tab, &format!("s.extended_fab.actions === {}", before + 1)).await?;
    let actions = data(tab).await?["actions"].clone();
    check_eq!(
        actions,
        json!(before + 1),
        "keyboard Enter activates the enabled FAB once"
    );
    Ok(
        json!({"preference":forced,"css_witness":css,"media_scheme":media_scheme,
        "geometry":{"face":face,"icon":icon,"label":label,"action":action},
        "button_face":button_face,"button_text":button_text,"canvas_text":canvas_text,
        "focus_ring":ring,"actions_after_enter":actions,
        "capture":"material-extended-fab-forced-wide-light-focused.png"}),
    )
}

async fn forced_compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        FORCED_STEPS[1],
        "320 dp dark RTL at 200% keeps forced button, focus and disabled colors visible",
    );
    let url = tab
        .eval("location.href")
        .await?
        .as_str()
        .context("gallery URL")?
        .to_string();
    tab.goto(&url).await?;
    super::material_web_contrast::media_scheme(tab, true, false, Some("dark")).await?;
    open(tab).await?;
    theme(tab, true).await?;
    select(tab, "rtl", "d.rtl").await?;
    select(tab, "large-text", "d.text_scale === 2").await?;
    select(tab, "text-only", "d.text_only").await?;
    viewport(tab, 320, 640).await?;
    super::material_web_contrast::media_scheme(tab, true, false, Some("dark")).await?;
    let forced = super::material_web_contrast::contrast(tab, "forced").await?;
    let css = super::material_web_contrast::palette_with_disabled(tab, &forced).await?;
    let media_scheme = forced_scheme(tab, &css, true).await?;
    let face = bounds(tab, FACE).await?;
    let label = bounds(tab, LABEL).await?;
    let action = bounds(tab, ACTION).await?;
    let export = dom(tab).await?;
    let button_face = system_rgba(
        &forced["system_colors"]["button"]["background"],
        "ButtonFace",
    )?;
    let button_text = system_rgba(
        &forced["system_colors"]["button"]["foreground"],
        "ButtonText",
    )?;
    check_eq!(
        rgb(&face_style(&export)?["background"])?,
        button_face[..3],
        "compact face uses ButtonFace"
    );
    check_eq!(
        rgb(&find_node(&export, LABEL)?["style"]["foreground"])?,
        button_text[..3],
        "compact text-only label uses ButtonText"
    );
    check!(
        face[2] > 0.
            && face[0] >= 16.
            && face[0] + face[2] <= 304.
            && contains(action, face)
            && contains(face, label),
        "compact RTL text-only face stays inside the viewport"
    );
    focus(tab, ACTION).await?;
    let _ = bounds(tab, FOCUS_RING).await?;
    let ax = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let button = ax["nodes"]
        .as_array()
        .context("Chrome AX tree")?
        .iter()
        .find(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == NAME
        })
        .context("named enabled button")?;
    let focus_dom = dom(tab).await?;
    let focus_style = find_node(&focus_dom, FOCUS_RING)?["style"].clone();
    let canvas_text = system_rgba(
        &forced["system_colors"]["canvas"]["foreground"],
        "CanvasText",
    )?;
    let image = Image::capture(env, tab, "forced-compact-dark-rtl-200-text-only-focused").await?;
    focus_paint(&image, face, canvas_text[..3].try_into()?, true)?;
    select(tab, "disable", "d.disabled").await?;
    let disabled_face = bounds(tab, FACE).await?;
    let disabled_export = dom(tab).await?;
    let disabled = system_rgba(&forced["system_colors"]["disabled_text"], "GrayText")?;
    check_eq!(
        rgb(&find_node(&disabled_export, LABEL)?["style"]["foreground"])?,
        disabled[..3],
        "disabled text uses GrayText ink"
    );
    check_eq!(
        face_style(&disabled_export)?["border_color"],
        json!(disabled),
        "disabled edge uses exact GrayText"
    );
    check_eq!(
        face_style(&disabled_export)?["border_width"],
        json!(2.),
        "disabled edge keeps its explicit two dp width"
    );
    let element = projected(ACTION);
    tab.wait_for(&format!(
        "{element}?.getAttribute('aria-disabled') === 'true' || {element}?.disabled === true"
    ))
    .await?;
    let disabled_ax = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let disabled_node = disabled_ax["nodes"]
        .as_array()
        .context("Chrome AX tree")?
        .iter()
        .find(|node| {
            node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == NAME
        })
        .context("named disabled button")?;
    check_eq!(
        ax_property(disabled_node, "disabled"),
        Some(&json!(true)),
        "disabled state reaches Chrome accessibility"
    );
    let before = data(tab).await?["actions"].clone();
    let location = point(tab, ACTION).await?;
    tab.click(location.x, location.y).await?;
    tab.press("Enter").await?;
    check_eq!(
        data(tab).await?["actions"],
        before,
        "disabled pointer and keyboard do not activate"
    );
    check_eq!(
        dom(tab).await?["interaction"]["pressed"],
        Value::Null,
        "disabled pointer input does not start a ripple"
    );
    let focus_after = state(tab).await?["focused"] == ACTION;
    check!(
        !focus_after,
        "disabled button does not retain keyboard focus"
    );
    save_png(env, tab, "forced-compact-dark-rtl-200-text-only-disabled").await?;
    Ok(
        json!({"preference":forced,"css_witness":css,"media_scheme":media_scheme,"geometry":{"enabled_face":face,"disabled_face":disabled_face,"label":label,"action":action},
        "button_face":button_face,"button_text":button_text,"gray_text":disabled,
        "accessibility":{"enabled":button,"disabled":disabled_node},"actions_unchanged":before,
        "focus_style":focus_style,"focus_after_disabled_activation":focus_after,
        "captures":["material-extended-fab-forced-compact-dark-rtl-200-text-only-focused.png","material-extended-fab-forced-compact-dark-rtl-200-text-only-disabled.png"]}),
    )
}

pub(super) async fn run_forced_colors(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    tab.goto(url).await?;
    super::material_web_contrast::media(&tab, false, false).await?;
    let result: Result<Value> = async {
        let wide = forced_wide(env, &tab).await?;
        let compact = forced_compact(env, &tab).await?;
        super::material_web_contrast::media(&tab, false, true).await?;
        let increased = super::material_web_contrast::contrast(&tab, "increased").await?;
        check_eq!(increased["mode"], "increased", "prefers-contrast more selects increased contrast");
        select(&tab, "disable", "!d.disabled").await?;
        focus(&tab, ACTION).await?;
        let _ = bounds(&tab, FOCUS_RING).await?;
        let increased_dom = dom(&tab).await?;
        let increased_focus = find_node(&increased_dom, FOCUS_RING)?["style"].clone();
        let image = Image::capture(env, &tab, "increased-compact-dark-rtl-200-focused").await?;
        focus_paint(&image, bounds(&tab, FACE).await?, rgb(&increased["theme"]["on_surface"])?, true)?;
        super::material_web_contrast::media(&tab, false, false).await?;
        let restored = super::material_web_contrast::contrast(&tab, "normal").await?;
        check!(tab.errors().is_empty(), "forced-color FAB has no browser errors: {:?}", tab.errors());
        Ok(json!({"wide":wide,"compact":compact,"increased_contrast":{"preference":increased,"ring":increased_focus,
                "capture":"material-extended-fab-increased-compact-dark-rtl-200-focused.png"},
            "restored":restored["mode"]}))
    }.await;
    let errors = tab.errors();
    let report = match &result {
        Ok(proof) => {
            json!({"browser":chrome.version,"forced_colors":proof,"errors":errors,"passed":errors.is_empty()})
        }
        Err(error) => {
            json!({"browser":chrome.version,"failure":format!("{error:#}"),"errors":errors,"passed":false,
            "state_at_failure":state(&tab).await.unwrap_or(Value::Null),"dom_at_failure":dom(&tab).await.unwrap_or(Value::Null)})
        }
    };
    env.write_json("browser-material-extended-fab-forced.json", &report)?;
    result.map(|_| ())
}
