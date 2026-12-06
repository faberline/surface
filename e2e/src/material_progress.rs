//! Flat and wavy Material progress indicators in the WebGPU Gallery.

use super::{click, point, state, until, Point};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::{fs::File, io::BufReader};

const INDICATORS: [(&str, &str); 4] = [
    ("progress-linear-flat", "下載專案檔案"),
    ("progress-linear-wavy", "同步離線文件"),
    ("progress-circular-flat", "載入搜尋結果"),
    ("progress-circular-wavy", "處理預覽圖片"),
];

pub(super) const CUSTOM_COLOR_STEPS: [&str; 2] = ["M425", "M426"];

type Rgb = [u8; 3];

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(p => p && ({condition}))(s.progress)")).await?;
    tab.settle().await
}

async fn progress(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["progress"].clone())
}

async fn set_value(tab: &Tab, percent: u8) -> Result<()> {
    click(tab, &format!("progress-value-{percent}")).await?;
    ready(tab, &format!("p.known && p.value === {percent} / 100")).await
}

fn ax_property<'a>(node: &'a Value, name: &str) -> Option<&'a Value> {
    node["properties"]
        .as_array()?
        .iter()
        .find(|item| item["name"] == name)
        .map(|item| &item["value"]["value"])
}

async fn semantics(tab: &Tab, value: Option<f64>) -> Result<Value> {
    let selectors =
        INDICATORS.map(|(id, _)| format!("#surface-accessibility [data-surface-id='{id}']"));
    let selectors = serde_json::to_string(&selectors)?;
    let value_js = serde_json::to_string(&value)?;
    tab.wait_for(&format!(
        "(() => {{
            const expected = {value_js};
            return {selectors}.every(selector => {{
                const node = document.querySelector(selector);
                const now = node?.getAttribute('aria-valuenow');
                return node?.getAttribute('role') === 'progressbar' &&
                    (expected === null ? now === null : now !== null && Number(now) === expected);
            }});
        }})()"
    ))
    .await?;
    let projected = tab
        .eval(&format!(
            "{selectors}.map(selector => {{
            const nodes = document.querySelectorAll(selector);
            const node = nodes[0];
            return {{
                count: nodes.length, label: node.getAttribute('aria-label'),
                now: node.getAttribute('aria-valuenow'), min: node.getAttribute('aria-valuemin'),
                max: node.getAttribute('aria-valuemax'), tab: node.getAttribute('tabindex'),
                action: node.getAttribute('data-surface-action'),
                controls: node.querySelectorAll('[tabindex], [data-surface-action]').length
            }};
        }})"
        ))
        .await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let ax = tree["nodes"].as_array().context("Chrome AX nodes")?;
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let mut result = Vec::new();
    for (index, (id, name)) in INDICATORS.into_iter().enumerate() {
        let attributes = &projected[index];
        let matching: Vec<_> = ax
            .iter()
            .filter(|node| {
                node["ignored"] == false
                    && node["role"]["value"] == "progressbar"
                    && node["name"]["value"] == name
            })
            .collect();
        check_eq!(
            matching.len(),
            1,
            format!("one Chrome progressbar named {name}")
        );
        let exposed = matching[0];
        let node = find_node(&dom, id)?;
        let range = &node["range"];
        check!(
            node["role"] == "Progress"
                && node["name"] == name
                && node["tab_index"].is_null()
                && attributes["count"] == 1
                && attributes["label"] == name
                && attributes["tab"].is_null()
                && attributes["action"].is_null()
                && attributes["controls"] == 0
                && ax_property(exposed, "focusable") != Some(&json!(true)),
            "one named, read-only progressbar with no actions for {id}: {attributes}"
        );
        let chrome_value = exposed["value"]["value"].as_f64();
        check_eq!(
            chrome_value,
            value,
            format!("Chrome progress value for {id}")
        );
        if let Some(value) = value {
            check!(
                range["min"].as_f64() == Some(0.)
                    && range["max"].as_f64() == Some(1.)
                    && range["value"].as_f64() == Some(value)
                    && attributes["min"] == "0"
                    && attributes["max"] == "1"
                    && ax_property(exposed, "valuemin").and_then(Value::as_f64) == Some(0.)
                    && ax_property(exposed, "valuemax").and_then(Value::as_f64) == Some(1.),
                "progress range 0..1 for {id}: {attributes} / {exposed}"
            );
        } else {
            // Chrome can supply implicit bounds. The absent value is what
            // distinguishes unknown progress in Chrome's accessibility tree.
            check!(
                range.is_null()
                    && exposed["value"].is_null()
                    && attributes["now"].is_null()
                    && attributes["min"].is_null()
                    && attributes["max"].is_null(),
                "changing {id} to unknown removes the old range: {attributes} / {exposed}"
            );
        }
        result.push(json!({"id":id,"name":name,"authored_range":range,
            "chrome_value":chrome_value,"projected":attributes}));
    }
    Ok(json!(result))
}

#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Rect {
    fn from_point(point: &Point) -> Self {
        Self {
            x: point.canvas[0] + point.b[0],
            y: point.canvas[1] + point.b[1],
            width: point.b[2],
            height: point.b[3],
        }
    }
}

async fn visible_box(tab: &Tab, id: &str) -> Result<Rect> {
    let p = point(tab, id).await?;
    let [x, y, width, height] = p.b[..].try_into().context("progress bounds")?;
    check!(
        width > 0.
            && height > 0.
            && x >= 0.
            && y >= 0.
            && x + width <= p.canvas[2] + 0.5
            && y + height <= p.canvas[3] + 0.5,
        "{id} fits the visible canvas: {:?} in {:?}",
        p.b,
        p.canvas
    );
    Ok(Rect::from_point(&p))
}

async fn boxes(tab: &Tab) -> Result<[Rect; 4]> {
    Ok([
        visible_box(tab, INDICATORS[0].0).await?,
        visible_box(tab, INDICATORS[1].0).await?,
        visible_box(tab, INDICATORS[2].0).await?,
        visible_box(tab, INDICATORS[3].0).await?,
    ])
}

struct Png {
    bytes: Vec<u8>,
    info: png::OutputInfo,
    channels: usize,
    scale: f64,
}

impl Png {
    async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Self> {
        tab.settle().await?;
        let path = env.artifact(&format!("material-progress-{name}.png"));
        tab.screenshot(&path).await?;
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut bytes = vec![0; reader.output_buffer_size().context("PNG output size")?];
        let info = reader.next_frame(&mut bytes)?;
        let channels = match info.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            other => bail!("unexpected Chrome PNG type {other:?}"),
        };
        let width = tab
            .eval("window.innerWidth")
            .await?
            .as_f64()
            .context("Chrome width")?;
        let scale = f64::from(info.width) / width;
        Ok(Self {
            bytes,
            info,
            channels,
            scale,
        })
    }

    fn pixel(&self, x: usize, y: usize) -> Result<Rgb> {
        if x >= self.info.width as usize || y >= self.info.height as usize {
            bail!("pixel ({x}, {y}) is outside Chrome's PNG");
        }
        let offset = y * self.info.line_size + x * self.channels;
        Ok(self.bytes[offset..offset + 3].try_into()?)
    }

    fn sample(&self, area: Rect, x: f64, y: f64) -> Result<Rgb> {
        self.pixel(
            ((area.x + x) * self.scale).floor() as usize,
            ((area.y + y) * self.scale).floor() as usize,
        )
    }

    fn changed(&self, after: &Self, area: Rect) -> Result<usize> {
        check_eq!(
            self.scale,
            after.scale,
            "PNG uses one pixel scale across frames"
        );
        let left = (area.x * self.scale).ceil() as usize;
        let top = (area.y * self.scale).ceil() as usize;
        let right = ((area.x + area.width) * self.scale).floor() as usize;
        let bottom = ((area.y + area.height) * self.scale).floor() as usize;
        let mut pixels = 0;
        for y in top..bottom {
            for x in left..right {
                if distance(self.pixel(x, y)?, after.pixel(x, y)?) > 3 {
                    pixels += 1;
                }
            }
        }
        Ok(pixels)
    }
}

fn distance(lhs: Rgb, rhs: Rgb) -> u16 {
    lhs.into_iter()
        .zip(rhs)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum()
}

fn palette(progress: &Value, key: &str) -> Result<Rgb> {
    let [red, green, blue, _]: [u8; 4] = serde_json::from_value(progress[key].clone())?;
    Ok([red, green, blue])
}

fn painted(observed: Rgb, expected: Rgb, what: &str) -> Result<()> {
    check!(
        distance(observed, expected) <= 12,
        "{what}: expected {expected:?}, observed {observed:?}"
    );
    Ok(())
}

fn flat_linear(png: &Png, area: Rect, active: Rgb, track: Rgb, rtl: bool) -> Result<Value> {
    check_eq!(area.height, 4., "flat linear height");
    let x = |logical: f64| if rtl { area.width - logical } else { logical };
    let center = |logical: f64| png.sample(area, x(logical), area.height / 2.);
    let base = png.sample(area, x(area.width * 0.30), -2.)?;
    let fill = center(area.width * 0.125)?;
    let gap = center(area.width * 0.25 + 2.)?;
    let rest = center(area.width * 0.65)?;
    let stop = center(area.width - 2.)?;
    let corner = png.sample(area, x(0.25), 0.25)?;
    painted(fill, active, "quarter linear active ink at logical start")?;
    painted(gap, base, "four-dp linear gap exposes background")?;
    painted(rest, track, "linear track ink")?;
    painted(stop, active, "primary stop at logical end")?;
    check!(
        distance(corner, base) < distance(corner, active),
        "outer corner of the active bar stays round: {corner:?}"
    );
    Ok(json!({"active":fill,"gap":gap,"track":rest,"stop":stop,"round_cap_corner":corner}))
}

fn flat_ring(png: &Png, area: Rect, active: Rgb, track: Rgb) -> Result<Value> {
    check_eq!(
        [area.width, area.height],
        [40., 40.],
        "flat circular diameter"
    );
    let fill = png.sample(area, 32.7, 7.3)?;
    let rest = png.sample(area, 2., 20.)?;
    let hole = png.sample(area, 20., 20.)?;
    let gap = png.sample(area, 37.6, 23.6)?;
    painted(fill, active, "clockwise circular quarter ink")?;
    painted(rest, track, "circular remainder track ink")?;
    painted(
        gap,
        hole,
        "circular gap exposes the same background as the hole",
    )?;
    check!(
        distance(hole, active) > 20 && distance(hole, track) > 20,
        "empty circular center: {hole:?}"
    );
    Ok(json!({"active":fill,"track":rest,"hole":hole,"gap":gap}))
}

fn spread(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - values.iter().copied().fold(f64::INFINITY, f64::min)
}

fn wavy_ink(png: &Png, linear: Rect, ring: Rect, active: Rgb, rtl: bool) -> Result<Value> {
    check_eq!(linear.height, 10., "wavy linear height");
    check_eq!(
        [ring.width, ring.height],
        [48., 48.],
        "wavy circular diameter"
    );
    let mut columns = Vec::new();
    for logical_x in (5..38).step_by(2) {
        let logical = f64::from(logical_x);
        let x = if rtl { linear.width - logical } else { logical };
        let mut ink = Vec::new();
        for half_y in 0..20 {
            let y = f64::from(half_y) / 2.;
            if distance(png.sample(linear, x, y)?, active) <= 12 {
                ink.push(y);
            }
        }
        if !ink.is_empty() {
            columns.push(ink.iter().sum::<f64>() / ink.len() as f64);
        }
    }
    let mut radii = Vec::new();
    for degree in (15..75).step_by(4) {
        let angle = f64::from(degree).to_radians();
        let mut ink = Vec::new();
        for half_r in 33..49 {
            let radius = f64::from(half_r) / 2.;
            let pixel = png.sample(ring, 24. + radius * angle.sin(), 24. - radius * angle.cos())?;
            if distance(pixel, active) <= 12 {
                ink.push(radius);
            }
        }
        if !ink.is_empty() {
            radii.push(ink.iter().sum::<f64>() / ink.len() as f64);
        }
    }
    let linear_spread = spread(&columns);
    let radial_spread = spread(&radii);
    check!(
        columns.len() >= 10 && linear_spread > 2.,
        "linear active wave bends across columns: {columns:?}"
    );
    check!(
        radii.len() >= 10 && radial_spread > 1.,
        "circular active wave bends across radii: {radii:?}"
    );
    Ok(
        json!({"linear_centers":columns,"linear_spread_dp":linear_spread,
        "circular_radii":radii,"circular_spread_dp":radial_spread}),
    )
}

async fn known(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M41",
        "known progress exposes a read-only range and paints a gap, stop, arc, and waves",
    );
    click(tab, "section-1").await?;
    click(tab, "progress-demo-show").await?;
    ready(tab, "p.known && p.value === 0.25 && !p.running && !p.rtl").await?;
    let quarter = semantics(tab, Some(0.25)).await?;
    let areas = boxes(tab).await?;
    check_eq!(areas[0].width, 240., "flat default width");
    check_eq!(areas[1].width, 240., "wavy default width");
    let reported = progress(tab).await?;
    let active = palette(&reported, "active_color")?;
    let track = palette(&reported, "track_color")?;
    let image = Png::capture(env, tab, "light-known-25").await?;
    let linear = flat_linear(&image, areas[0], active, track, false)?;
    let ring = flat_ring(&image, areas[2], active, track)?;
    let waves = wavy_ink(&image, areas[1], areas[3], active, false)?;

    set_value(tab, 0).await?;
    let zero = semantics(tab, Some(0.)).await?;
    let empty = Png::capture(env, tab, "light-known-0").await?;
    painted(empty.sample(areas[0], 120., 2.)?, track, "0% linear track")?;
    painted(
        empty.sample(areas[2], 32.7, 7.3)?,
        track,
        "0% circular track",
    )?;

    set_value(tab, 75).await?;
    let three_quarters = semantics(tab, Some(0.75)).await?;
    set_value(tab, 100).await?;
    let full = semantics(tab, Some(1.)).await?;
    let complete = Png::capture(env, tab, "light-known-100").await?;
    painted(
        complete.sample(areas[0], 216., 2.)?,
        active,
        "100% linear active",
    )?;
    painted(
        complete.sample(areas[2], 2., 20.)?,
        active,
        "100% circular active",
    )?;

    set_value(tab, 25).await?;
    click(tab, INDICATORS[0].0).await?;
    ready(tab, "p.value === 0.25 && p.known").await?;
    let mut reached = BTreeSet::new();
    for _ in 0..12 {
        tab.press("Tab").await?;
        tab.settle().await?;
        if let Some(focused) = state(tab).await?["focused"].as_str() {
            check!(
                INDICATORS.iter().all(|(id, _)| *id != focused),
                "progress node stole Tab focus: {focused}"
            );
            reached.insert(focused.to_owned());
        }
    }
    check!(
        reached.len() >= 5,
        "Tab visits the interactive preview controls: {reached:?}"
    );
    Ok(
        json!({"quarter_ax":quarter,"zero_ax":zero,"three_quarters_ax":three_quarters,
        "complete_ax":full,"linear_pixels":linear,"circular_pixels":ring,"wave_pixels":waves,
        "tab_controls":reached}),
    )
}

async fn unknown(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M42",
        "switching to unknown progress removes stale ranges on all four indicators",
    );
    click(tab, "progress-mode-unknown").await?;
    ready(tab, "!p.known && !p.running").await?;
    let unknown = semantics(tab, None).await?;
    let areas = boxes(tab).await?;
    let still = Png::capture(env, tab, "light-unknown-static").await?;
    let reported = progress(tab).await?;
    let active = palette(&reported, "active_color")?;
    let mut counts = Vec::new();
    for (area, (id, _)) in areas.into_iter().zip(INDICATORS) {
        let mut ink = 0;
        for y in 0..(area.height as u32) {
            for x in 0..(area.width as u32) {
                if distance(
                    still.sample(area, f64::from(x) + 0.5, f64::from(y) + 0.5)?,
                    active,
                ) <= 12
                {
                    ink += 1;
                }
            }
        }
        check!(
            ink >= 10,
            "unknown {id} has a visible still frame: {ink} active pixels"
        );
        counts.push(ink);
    }
    Ok(json!({"ax":unknown,"css_pixel_ink_counts":counts}))
}

async fn media(tab: &Tab, preference: &str) -> Result<()> {
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[
            {"name":"prefers-reduced-motion","value":preference}
        ]}),
    )
    .await?;
    tab.wait_for(&format!(
        "matchMedia({}).matches",
        js(format!("(prefers-reduced-motion: {preference})"))
    ))
    .await?;
    tab.settle().await
}

async fn pin_clock(tab: &Tab) -> Result<()> {
    // Keep UI input, requestAnimationFrame and WebGPU real. Two fixed clock
    // points avoid a slow screenshot landing on the same animation cycle.
    tab.eval(
        "(() => {
            const start = performance.now();
            window.progressTestElapsed = 0;
            Object.defineProperty(performance, 'now', {
                configurable:true, value:() => start + window.progressTestElapsed,
            });
        })()",
    )
    .await?;
    Ok(())
}

async fn advance(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.progressTestElapsed = {ms}"))
        .await?;
    tab.settle().await
}

fn movement(before: &Png, after: &Png, areas: [Rect; 4]) -> Result<[usize; 4]> {
    Ok([
        before.changed(after, areas[0])?,
        before.changed(after, areas[1])?,
        before.changed(after, areas[2])?,
        before.changed(after, areas[3])?,
    ])
}

async fn motion(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M43",
        "browser frames animate all unknown indicators and Reduce Motion freezes them",
    );
    media(tab, "no-preference").await?;
    click(tab, "progress-motion").await?;
    ready(tab, "p.running && !p.reduced_motion && p.elapsed_ms > 80").await?;
    let start = progress(tab).await?["elapsed_ms"]
        .as_f64()
        .context("animation clock")?;
    ready(tab, &format!("p.elapsed_ms > {}", start + 100.)).await?;
    let end = progress(tab).await?["elapsed_ms"]
        .as_f64()
        .context("advancing animation clock")?;
    click(tab, "progress-motion").await?;
    ready(tab, "!p.running").await?;

    pin_clock(tab).await?;
    click(tab, "progress-motion").await?;
    ready(tab, "p.running && p.elapsed_ms === 0").await?;
    let areas = boxes(tab).await?;
    advance(tab, 320).await?;
    ready(tab, "Math.abs(p.elapsed_ms - 320) < 0.01").await?;
    let first = Png::capture(env, tab, "unknown-live-320ms").await?;
    advance(tab, 840).await?;
    ready(tab, "Math.abs(p.elapsed_ms - 840) < 0.01").await?;
    let second = Png::capture(env, tab, "unknown-live-840ms").await?;
    let live_pixels = movement(&first, &second, areas)?;
    check!(
        live_pixels.iter().all(|changed| *changed > 12),
        "each unknown indicator repaints across live frames: {live_pixels:?}"
    );

    click(tab, "progress-mode-known").await?;
    ready(tab, "p.known && p.value === 0.25 && p.elapsed_ms === 0").await?;
    advance(tab, 1000).await?;
    ready(tab, "Math.abs(p.elapsed_ms - 160) < 0.01").await?;
    let known_first = Png::capture(env, tab, "known-live-160ms").await?;
    advance(tab, 1300).await?;
    ready(tab, "Math.abs(p.elapsed_ms - 460) < 0.01").await?;
    let known_second = Png::capture(env, tab, "known-live-460ms").await?;
    let known_pixels = movement(&known_first, &known_second, areas)?;
    check!(
        known_pixels[0] == 0
            && known_pixels[2] == 0
            && known_pixels[1] > 12
            && known_pixels[3] > 12,
        "known flat ink is stable and both expressive waves move: {known_pixels:?}"
    );

    media(tab, "reduce").await?;
    ready(tab, "p.running && p.reduced_motion").await?;
    let known_reduced_a = Png::capture(env, tab, "known-reduced-motion").await?;
    advance(tab, 1820).await?;
    let known_reduced_b = Png::capture(env, tab, "known-reduced-motion-later").await?;
    let known_reduced = movement(&known_reduced_a, &known_reduced_b, areas)?;
    check_eq!(
        known_reduced,
        [0; 4],
        "known indicators stay still with Reduce Motion"
    );

    click(tab, "progress-mode-unknown").await?;
    ready(tab, "!p.known && p.running && p.reduced_motion").await?;
    let reduced_a = Png::capture(env, tab, "unknown-reduced-motion").await?;
    advance(tab, 2340).await?;
    let reduced_b = Png::capture(env, tab, "unknown-reduced-motion-later").await?;
    let reduced_pixels = movement(&reduced_a, &reduced_b, areas)?;
    check_eq!(
        reduced_pixels,
        [0; 4],
        "unknown indicators stay still with Reduce Motion"
    );

    media(tab, "no-preference").await?;
    ready(tab, "!p.reduced_motion").await?;
    click(tab, "progress-motion").await?;
    ready(tab, "!p.running").await?;
    tab.eval("delete performance.now").await?;

    Ok(
        json!({"live_clock_interval_ms":[start,end],"unknown_live_changed_pixels":live_pixels,
        "known_live_changed_pixels":known_pixels,"unknown_reduced_changed_pixels":reduced_pixels,
        "known_reduced_changed_pixels":known_reduced}),
    )
}

async fn viewport(tab: &Tab, width: u32, height: u32) -> Result<()> {
    tab.viewport(width, height + 44).await?;
    tab.wait_for(&format!(
        "(() => {{
            const viewport = JSON.parse(window.gallery.export_dom()).layout.viewport;
            return viewport.width === {width} && viewport.height === {height};
        }})()"
    ))
    .await?;
    tab.settle().await
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M44",
        "dark RTL at 320 dp with 200% text adapts further at 260 dp",
    );
    // Capture final theme colors and control states after the motion exercise.
    media(tab, "reduce").await?;
    ready(tab, "p.reduced_motion").await?;
    click(tab, "progress-mode-known").await?;
    click(tab, "theme").await?;
    click(tab, "progress-rtl").await?;
    click(tab, "progress-scale").await?;
    until(tab, "s.dark").await?;
    ready(
        tab,
        "p.known && p.value === 0.25 && p.rtl && p.text_scale === 2",
    )
    .await?;
    viewport(tab, 320, 680).await?;
    let areas = boxes(tab).await?;
    let report = progress(tab).await?;
    let active = palette(&report, "active_color")?;
    let track = palette(&report, "track_color")?;
    let image = Png::capture(env, tab, "dark-rtl-320-200").await?;
    let linear = flat_linear(&image, areas[0], active, track, true)?;
    let ring = flat_ring(&image, areas[2], active, track)?;
    let wave = wavy_ink(&image, areas[1], areas[3], active, true)?;
    let roles = semantics(tab, Some(0.25)).await?;
    viewport(tab, 260, 860).await?;
    let narrow_flat = visible_box(tab, INDICATORS[0].0).await?;
    let narrow_wave = visible_box(tab, INDICATORS[1].0).await?;
    check!(
        narrow_flat.width < areas[0].width && narrow_wave.width < areas[1].width,
        "both lines adapt to the 260 dp window"
    );
    let image = Png::capture(env, tab, "dark-rtl-260-200-linear").await?;
    let narrow_linear = flat_linear(&image, narrow_flat, active, track, true)?;
    viewport(tab, 320, 480).await?;
    let id = INDICATORS[3].0;
    let below = point(tab, id).await?;
    check!(
        below.b[1] + below.b[3] > 480.,
        "short viewport needs scroll"
    );
    tab.mouse_move(below.canvas[0] + 6., below.canvas[1] + 150.)
        .await?;
    let scale = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("pixel scale")?;
    tab.wheel(0., below.b[1] * scale).await?;
    tab.wait_for(&format!(
        "(() => {{
            const [,y,,h] = window.gallery.control_bounds({});
            return h > 0 && y >= 0 && y + h <= 480;
        }})()",
        js(id),
    ))
    .await?;
    let revealed = point(tab, id).await?;
    let image = Png::capture(env, tab, "dark-rtl-320-480-scrolled").await?;
    let revealed_ink = image.sample(Rect::from_point(&revealed), 38.4, 9.6)?;
    painted(
        revealed_ink,
        active,
        "wheel reveals the wavy ring in a short window",
    )?;
    Ok(
        json!({"linear_pixels":linear,"circular_pixels":ring,"wave_pixels":wave,
        "ax":roles,"text_scale":report["text_scale"],
        "linear_320_width":areas[0].width,"linear_260_width":narrow_flat.width,
        "linear_260_pixels":narrow_linear,
        "short_viewport_scroll":{"before":below.b,"revealed":revealed.b,"active":revealed_ink}}),
    )
}

async fn journey(env: &Env, chrome: &Chrome, tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    tab.cdp("Accessibility.enable", json!({})).await?;
    let adapter = tab
        .eval(
            "(async () => {
            const adapter = await navigator.gpu.requestAdapter();
            if (!adapter) return null;
            const {vendor, architecture, isFallbackAdapter} = adapter.info;
            return {vendor, architecture, isFallbackAdapter};
        })()",
        )
        .await?;
    check!(!adapter.is_null(), "WebGPU adapter is available");
    let known = known(env, tab).await?;
    let unknown = unknown(env, tab).await?;
    let motion = motion(env, tab).await?;
    let compact = compact(env, tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "progress page errors: {errors:?}");
    env.write_json(
        "browser-material-progress.json",
        &json!({
            "browser":chrome.version,"adapter":adapter,"known":known,"unknown":unknown,
            "motion":motion,"compact":compact,"errors":errors
        }),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 844, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, &tab).await;
    if let Err(error) = &result {
        let dump = tab
            .eval(
                "(() => ({state:JSON.parse(window.gallery.inspect()),
               dom:JSON.parse(window.gallery.export_dom())}))()",
            )
            .await
            .unwrap_or_else(|err| json!({"dump_error":err.to_string()}));
        let _ = env.write_json(
            "material-progress-failure.json",
            &json!({"error":error.to_string(),"dump":dump}),
        );
        let _ = tab
            .screenshot(&env.artifact("material-progress-failure.png"))
            .await;
    }
    result
}

const CUSTOM: &str = "progress-linear-custom";
const CUSTOM_NAME: &str = "上傳報告";
const CUSTOM_LIGHT: (Rgb, Rgb) = ([0, 96, 80], [178, 223, 219]);
const CUSTOM_DARK: (Rgb, Rgb) = ([131, 215, 196], [34, 86, 77]);

async fn custom_semantics(tab: &Tab, value: Option<f64>) -> Result<Value> {
    let expected = serde_json::to_string(&value)?;
    tab.wait_for(&format!(
        "(() => {{ const n=document.querySelector(\"#surface-accessibility [data-surface-id='progress-linear-custom']\");
          const v=n?.getAttribute('aria-valuenow'); return n?.getAttribute('role') === 'progressbar' &&
          ({expected} === null ? v === null : v !== null && Number(v) === {expected}); }})()"
    )).await?;
    let projected = tab.eval("(() => { const nodes=document.querySelectorAll(\"#surface-accessibility [data-surface-id='progress-linear-custom']\"); const n=nodes[0]; return {count:nodes.length,label:n.getAttribute('aria-label'),now:n.getAttribute('aria-valuenow'),min:n.getAttribute('aria-valuemin'),max:n.getAttribute('aria-valuemax'),tab:n.getAttribute('tabindex'),action:n.getAttribute('data-surface-action'),controls:n.querySelectorAll('[tabindex], [data-surface-action]').length}; })()").await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let ax: Vec<_> = tree["nodes"]
        .as_array()
        .context("Chrome AX nodes")?
        .iter()
        .filter(|n| {
            n["ignored"] == false
                && n["role"]["value"] == "progressbar"
                && n["name"]["value"] == CUSTOM_NAME
        })
        .collect();
    check_eq!(ax.len(), 1, "one custom named Chrome progressbar");
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let node = find_node(&dom, CUSTOM)?;
    let range = &node["range"];
    check!(
        node["role"] == "Progress"
            && node["name"] == CUSTOM_NAME
            && node["tab_index"].is_null()
            && projected["count"] == 1
            && projected["label"] == CUSTOM_NAME
            && projected["tab"].is_null()
            && projected["action"].is_null()
            && projected["controls"] == 0
            && ax_property(ax[0], "focusable") != Some(&json!(true)),
        "custom role and read-only name"
    );
    check_eq!(
        ax[0]["value"]["value"].as_f64(),
        value,
        "custom Chrome value"
    );
    if let Some(v) = value {
        check!(
            range["min"].as_f64() == Some(0.)
                && range["max"].as_f64() == Some(1.)
                && range["value"].as_f64() == Some(v)
                && projected["min"] == "0"
                && projected["max"] == "1"
                && ax_property(ax[0], "valuemin").and_then(Value::as_f64) == Some(0.)
                && ax_property(ax[0], "valuemax").and_then(Value::as_f64) == Some(1.),
            "custom range differs"
        );
    } else {
        check!(
            range.is_null()
                && projected["now"].is_null()
                && projected["min"].is_null()
                && projected["max"].is_null()
                && ax[0]["value"].is_null(),
            "unknown custom range persists"
        );
    }
    Ok(
        json!({"id":CUSTOM,"name":node["name"],"dom_role":node["role"],"dom_tab_index":node["tab_index"],
            "authored_range":range,"chrome_role":ax[0]["role"]["value"],"chrome_name":ax[0]["name"]["value"],
            "chrome_value":ax[0]["value"]["value"],"chrome_min":ax_property(ax[0], "valuemin"),
            "chrome_max":ax_property(ax[0], "valuemax"),"chrome_focusable":ax_property(ax[0], "focusable"),"projected":projected}),
    )
}

async fn reveal_progress_group(tab: &Tab, ids: &[&str], height: u32) -> Result<()> {
    let mut top = f64::INFINITY;
    let mut bottom = f64::NEG_INFINITY;
    let mut canvas = None;
    for id in ids {
        let measured = point(tab, id).await?;
        top = top.min(measured.b[1]);
        bottom = bottom.max(measured.b[1] + measured.b[3]);
        canvas.get_or_insert(measured.canvas);
    }
    let canvas = canvas.context("progress reveal group is not empty")?;
    check!(
        (canvas[3] - f64::from(height)).abs() <= 0.75,
        "progress reveal keeps the selected viewport height"
    );
    check!(
        bottom - top <= f64::from(height),
        "progress reveal group fits the viewport"
    );
    let delta = (top + bottom) / 2. - canvas[3] / 2.;
    if delta.abs() > 0.5 {
        tab.mouse_move(canvas[0] + 6., canvas[1] + 150.).await?;
        let dpr = tab
            .eval("devicePixelRatio")
            .await?
            .as_f64()
            .context("DPR")?;
        tab.wheel(0., delta * dpr).await?;
    }
    tab.settle().await?;
    for id in ids {
        visible_box(tab, id).await?;
    }
    Ok(())
}

async fn reveal_custom(tab: &Tab, height: u32) -> Result<Value> {
    reveal_progress_group(tab, &[CUSTOM], height).await?;
    tab.settle().await?;
    let snapshot = tab.eval_json("window.gallery.export_dom()").await?;
    let nodes = snapshot["dom"]["nodes"]
        .as_array()
        .context("exported DOM")?;
    let i = nodes
        .iter()
        .position(|n| n["stable_id"] == CUSTOM)
        .context("custom layout index")?;
    Ok(snapshot["layout"]["nodes"][i].clone())
}

fn custom_pixels(png: &Png, area: Rect, (active, track): (Rgb, Rgb)) -> Result<Value> {
    let left = (area.x * png.scale).ceil() as usize;
    let top = (area.y * png.scale).ceil() as usize;
    let right = ((area.x + area.width) * png.scale).floor() as usize;
    let bottom = ((area.y + area.height) * png.scale).floor() as usize;
    check!(
        left < right
            && top < bottom
            && right <= png.info.width as usize
            && bottom <= png.info.height as usize,
        "custom PNG bounds"
    );
    let mut counts = [0usize; 2];
    let mut samples = [None, None];
    for y in top..bottom {
        for x in left..right {
            let rgb = png.pixel(x, y)?;
            for (index, expected) in [active, track].into_iter().enumerate() {
                if distance(rgb, expected) <= 12 {
                    counts[index] += 1;
                    samples[index].get_or_insert(json!({"pixel":[x,y],"rgb":rgb}));
                }
            }
        }
    }
    check!(
        counts[0] > 20 && counts[1] > 20,
        "both custom colors paint: {counts:?}"
    );
    let backing = png.sample(area, area.width / 2., -2.)?;
    let luminance = |rgb: Rgb| {
        rgb.into_iter()
            .zip([0.2126, 0.7152, 0.0722])
            .map(|(channel, weight)| {
                let value = f64::from(channel) / 255.;
                let linear = if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                };
                linear * weight
            })
            .sum::<f64>()
    };
    let (a, b) = (luminance(active), luminance(backing));
    let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
    check!(
        contrast >= 3.,
        "active {active:?} on {backing:?}: {contrast}"
    );
    Ok(
        json!({"bounds_px":[left,top,right,bottom],"tolerance_rgb_distance":12,
        "active":{"rgb":active,"count":counts[0],"sample":samples[0]},
        "track":{"rgb":track,"count":counts[1],"sample":samples[1]},
        "backing":backing,"contrast":contrast}),
    )
}

async fn custom_profile(env: &Env, chrome: &Chrome, url: &str, compact: bool) -> Result<Value> {
    let tab = chrome.page(960, 844, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    tab.cdp("Accessibility.enable", json!({})).await?;
    click(&tab, "section-1").await?;
    click(&tab, "progress-demo-show").await?;
    media(&tab, "no-preference").await?;
    ready(&tab, "p.known && p.value === 0.25 && !p.running && !p.rtl").await?;
    if compact {
        media(&tab, "reduce").await?;
        click(&tab, "progress-mode-unknown").await?;
        click(&tab, "theme").await?;
        click(&tab, "progress-rtl").await?;
        click(&tab, "progress-scale").await?;
        until(&tab, "s.dark").await?;
        ready(
            &tab,
            "!p.known && !p.running && p.rtl && p.text_scale === 2 && p.reduced_motion",
        )
        .await?;
        viewport(&tab, 320, 680).await?;
    }
    let layout = reveal_custom(&tab, if compact { 680 } else { 800 }).await?;
    let ax = custom_semantics(&tab, if compact { None } else { Some(0.25) }).await?;
    let canvas = tab.canvas_box().await?;
    let area = visible_box(&tab, CUSTOM).await?;
    let bounds = &layout["bounds"];
    let clip = &layout["clip"];
    let number = |v: &Value, key: &str| v[key].as_f64().with_context(|| format!("custom {key}"));
    let (x, y, width, height) = (
        number(bounds, "x")?,
        number(bounds, "y")?,
        number(bounds, "width")?,
        number(bounds, "height")?,
    );
    let (cx, cy, cw, ch) = (
        number(clip, "x")?,
        number(clip, "y")?,
        number(clip, "width")?,
        number(clip, "height")?,
    );
    check!(
        x >= cx - 0.5 && y >= cy - 0.5 && x + width <= cx + cw + 0.5 && y + height <= cy + ch + 0.5,
        "custom bar must be inside its actual clip"
    );
    let image = Png::capture(
        env,
        &tab,
        if compact {
            "custom-dark-rtl-unknown"
        } else {
            "custom-light-known"
        },
    )
    .await?;
    let colors = if compact { CUSTOM_DARK } else { CUSTOM_LIGHT };
    let pixels = custom_pixels(&image, area, colors)?;
    let snapshot = state(&tab).await?;
    let current = &snapshot["progress"];
    let observed = json!({"dark":snapshot["dark"],"rtl":current["rtl"],"text_scale":current["text_scale"],
        "reduced_motion":current["reduced_motion"],"running":current["running"],"known":current["known"],"value":current["value"]});
    check!(
        snapshot["dark"] == compact
            && current["rtl"] == compact
            && current["text_scale"].as_f64() == Some(if compact { 2. } else { 1. })
            && current["reduced_motion"] == compact
            && current["running"] == false
            && current["known"] == !compact
            && current["value"] == 0.25,
        "custom captured state differs"
    );
    let errors = tab.errors();
    check!(errors.is_empty(), "custom Progress page errors: {errors:?}");
    let viewport: Value = tab.eval("[innerWidth, innerHeight]").await?;
    check!(
        image.info.width as f64 == viewport[0].as_f64().context("viewport width")? * image.scale
            && image.info.height as f64
                == viewport[1].as_f64().context("viewport height")? * image.scale
            && image.scale == 2.,
        "custom PNG scale and dimensions"
    );
    let scheme = if compact { "dark" } else { "light" };
    super::material_web_contrast::media_scheme(&tab, true, false, Some(scheme)).await?;
    super::material_web_contrast::contrast(&tab, "forced").await?;
    let current = progress(&tab).await?;
    let forced = Png::capture(env, &tab, &format!("custom-forced-{scheme}")).await?;
    let forced_pixels = custom_pixels(
        &forced,
        visible_box(&tab, CUSTOM).await?,
        (
            palette(&current, "active_color")?,
            palette(&current, "track_color")?,
        ),
    )?;
    Ok(
        json!({"file":if compact {"material-progress-custom-dark-rtl-unknown.png"} else {"material-progress-custom-light-known.png"},
        "canvas":canvas,"viewport":viewport,"dpr":image.scale,"png_size":[image.info.width,image.info.height],
        "layout":layout,"absolute_bounds":[area.x,area.y,area.width,area.height],"observed":observed,"ax":ax,"pixels":pixels,"forced_pixels":forced_pixels,"errors":errors}),
    )
}

pub(super) async fn run_custom_colors(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        CUSTOM_COLOR_STEPS[0],
        "custom linear colors paint with a named known range",
    );
    let known = custom_profile(env, chrome, url, false).await?;
    step(
        CUSTOM_COLOR_STEPS[1],
        "custom unknown progress keeps its colors in compact dark RTL with reduced motion",
    );
    let unknown = custom_profile(env, chrome, url, true).await?;
    env.write_json(
        "browser-material-progress-custom-colors.json",
        &json!({
            "browser":chrome.version,"steps":CUSTOM_COLOR_STEPS,"errors":[known["errors"].clone(),unknown["errors"].clone()],"known":known,"unknown":unknown
        }),
    )
}

async fn circular_semantics(tab: &Tab, id: &str, name: &str, value: Option<f64>) -> Result<Value> {
    let expected = serde_json::to_string(&value)?;
    tab.wait_for(&format!(
        "(() => {{ const n=document.querySelector(\"#surface-accessibility [data-surface-id='{id}']\");
          const v=n?.getAttribute('aria-valuenow'); return n?.getAttribute('role') === 'progressbar' &&
          ({expected} === null ? v === null : v !== null && Number(v) === {expected}); }})()"
    )).await?;
    let selector = js(format!("#surface-accessibility [data-surface-id='{id}']"));
    let projected = tab.eval(&format!("(() => {{ const nodes=document.querySelectorAll({selector}); const n=nodes[0]; return {{count:nodes.length,label:n.getAttribute('aria-label'),now:n.getAttribute('aria-valuenow'),min:n.getAttribute('aria-valuemin'),max:n.getAttribute('aria-valuemax'),tab:n.getAttribute('tabindex'),action:n.getAttribute('data-surface-action'),controls:n.querySelectorAll('[tabindex], [data-surface-action]').length}}; }})()")).await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let ax: Vec<_> = tree["nodes"]
        .as_array()
        .context("Chrome AX nodes")?
        .iter()
        .filter(|n| {
            n["ignored"] == false
                && n["role"]["value"] == "progressbar"
                && n["name"]["value"] == name
        })
        .collect();
    check_eq!(ax.len(), 1, "one custom named Chrome progressbar");
    let dom = tab.eval_json("window.gallery.export_dom()").await?;
    let node = find_node(&dom, id)?;
    let range = &node["range"];
    check!(
        node["role"] == "Progress"
            && node["name"] == name
            && node["tab_index"].is_null()
            && projected["count"] == 1
            && projected["label"] == name
            && projected["tab"].is_null()
            && projected["action"].is_null()
            && projected["controls"] == 0
            && ax_property(ax[0], "focusable") != Some(&json!(true)),
        "custom role and read-only name"
    );
    check_eq!(
        ax[0]["value"]["value"].as_f64(),
        value,
        "custom Chrome value"
    );
    if let Some(v) = value {
        check!(
            range["min"].as_f64() == Some(0.)
                && range["max"].as_f64() == Some(1.)
                && range["value"].as_f64() == Some(v)
                && projected["min"] == "0"
                && projected["max"] == "1"
                && ax_property(ax[0], "valuemin").and_then(Value::as_f64) == Some(0.)
                && ax_property(ax[0], "valuemax").and_then(Value::as_f64) == Some(1.),
            "custom range differs"
        );
    } else {
        check!(
            range.is_null()
                && projected["now"].is_null()
                && projected["min"].is_null()
                && projected["max"].is_null()
                && ax[0]["value"].is_null(),
            "unknown custom range persists"
        );
    }
    Ok(
        json!({"id":id,"name":node["name"],"dom_role":node["role"],"dom_tab_index":node["tab_index"],
            "authored_range":range,"chrome_role":ax[0]["role"]["value"],"chrome_name":ax[0]["name"]["value"],
            "chrome_value":ax[0]["value"]["value"],"chrome_min":ax_property(ax[0], "valuemin"),
            "chrome_max":ax_property(ax[0], "valuemax"),"chrome_focusable":ax_property(ax[0], "focusable"),"projected":projected}),
    )
}

async fn reveal_circular(tab: &Tab, ids: &[&str], height: u32) -> Result<()> {
    reveal_progress_group(tab, ids, height).await
}

pub(super) const CIRCULAR_COLOR_STEPS: [&str; 2] = ["M427", "M428"];

fn circular_color_pixels(
    png: &Png,
    area: Rect,
    active: Rgb,
    track: Rgb,
    has_track: bool,
) -> Result<Value> {
    let left = (area.x * png.scale).ceil() as usize;
    let top = (area.y * png.scale).ceil() as usize;
    let right = ((area.x + area.width) * png.scale).floor() as usize;
    let bottom = ((area.y + area.height) * png.scale).floor() as usize;
    check!(
        left < right
            && top < bottom
            && right <= png.info.width as usize
            && bottom <= png.info.height as usize,
        "circular sample bounds"
    );
    let mut counts = [0usize; 2];
    let mut samples = [None, None];
    for y in top..bottom {
        for x in left..right {
            let rgb = png.pixel(x, y)?;
            for (i, expected) in [active, track].into_iter().enumerate() {
                if distance(rgb, expected) <= 12 {
                    counts[i] += 1;
                    samples[i].get_or_insert(json!({"pixel":[x,y],"rgb":rgb}));
                }
            }
        }
    }
    check!(
        counts[0] > 20
            && if has_track {
                counts[1] > 20
            } else {
                counts[1] == 0
            },
        "circular active and track pixels: {counts:?}"
    );
    Ok(
        json!({"bounds_px":[left,top,right,bottom],"tolerance_rgb_distance":12,"active":{"rgb":active,"count":counts[0],"sample":samples[0]},"track":{"rgb":track,"count":counts[1],"sample":samples[1]},"track_expected":has_track}),
    )
}

async fn circular_profile(env: &Env, chrome: &Chrome, url: &str, compact: bool) -> Result<Value> {
    let tab = chrome.page(960, 844, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    tab.cdp("Accessibility.enable", json!({})).await?;
    click(&tab, "section-1").await?;
    click(&tab, "progress-demo-show").await?;
    media(&tab, "no-preference").await?;
    ready(&tab, "p.known && p.value === 0.25 && !p.running && !p.rtl").await?;
    if compact {
        media(&tab, "reduce").await?;
        click(&tab, "progress-mode-unknown").await?;
        click(&tab, "theme").await?;
        click(&tab, "progress-rtl").await?;
        click(&tab, "progress-scale").await?;
        until(&tab, "s.dark").await?;
        ready(
            &tab,
            "!p.known && !p.running && p.rtl && p.text_scale === 2 && p.reduced_motion",
        )
        .await?;
        viewport(&tab, 320, 680).await?;
    }
    let specimens = [
        ("progress-circular-custom", "準備備份", true, true, true),
        (
            "progress-circular-custom-flat",
            "下載應用程式更新",
            true,
            true,
            false,
        ),
        (
            "progress-circular-active-only",
            "儲存相簿",
            true,
            false,
            false,
        ),
        (
            "progress-circular-track-only",
            "讀取離線快取",
            false,
            true,
            true,
        ),
    ];
    let specimen_ids = specimens
        .iter()
        .map(|specimen| specimen.0)
        .collect::<Vec<_>>();
    reveal_circular(&tab, &specimen_ids, if compact { 680 } else { 800 }).await?;
    let current = progress(&tab).await?;
    let theme_active = palette(&current, "active_color")?;
    let theme_track = palette(&current, "track_color")?;
    let canvas = tab.canvas_box().await?;
    let image = Png::capture(
        env,
        &tab,
        if compact {
            "circular-custom-dark-rtl-unknown"
        } else {
            "circular-custom-light-known"
        },
    )
    .await?;
    let mut receipts = Vec::new();
    let (authored_active, authored_track) = if compact { CUSTOM_DARK } else { CUSTOM_LIGHT };
    for (id, name, custom_active, custom_track, wavy) in specimens {
        let area = visible_box(&tab, id).await?;
        let ax =
            circular_semantics(&tab, id, name, if compact { None } else { Some(0.25) }).await?;
        let active = if custom_active {
            authored_active
        } else {
            theme_active
        };
        let track = if custom_track {
            authored_track
        } else {
            theme_track
        };
        let has_track = !compact || wavy || custom_track;
        let pixels = circular_color_pixels(&image, area, active, track, has_track)?;
        receipts.push(json!({"id":id,"name":name,"wavy":wavy,"custom_active":custom_active,"custom_track":custom_track,"absolute_bounds":[area.x,area.y,area.width,area.height],"ax":ax,"pixels":pixels}));
    }
    let snapshot = state(&tab).await?;
    let p = &snapshot["progress"];
    check!(
        snapshot["dark"] == compact
            && p["rtl"] == compact
            && p["text_scale"].as_f64() == Some(if compact { 2. } else { 1. })
            && p["reduced_motion"] == compact
            && p["running"] == false
            && p["known"] == !compact
            && p["value"] == 0.25,
        "circular captured state differs"
    );
    let errors = tab.errors();
    check!(
        errors.is_empty(),
        "circular custom Browser errors: {errors:?}"
    );
    let viewport: Value = tab.eval("[innerWidth, innerHeight]").await?;
    check!(
        image.scale == 2.
            && image.info.width as f64 == viewport[0].as_f64().context("width")? * image.scale
            && image.info.height as f64 == viewport[1].as_f64().context("height")? * image.scale,
        "circular PNG dimensions differ"
    );
    Ok(
        json!({"file":if compact {"material-progress-circular-custom-dark-rtl-unknown.png"} else {"material-progress-circular-custom-light-known.png"},"canvas":canvas,"viewport":viewport,"dpr":image.scale,"png_size":[image.info.width,image.info.height],"theme_active":theme_active,"theme_track":theme_track,"observed":{"dark":snapshot["dark"],"rtl":p["rtl"],"text_scale":p["text_scale"],"reduced_motion":p["reduced_motion"],"running":p["running"],"known":p["known"],"value":p["value"]},"specimens":receipts,"errors":errors}),
    )
}

pub(super) async fn run_circular_colors(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        CIRCULAR_COLOR_STEPS[0],
        "custom and fallback circular colors paint in known light progress",
    );
    let known = circular_profile(env, chrome, url, false).await?;
    step(
        CIRCULAR_COLOR_STEPS[1],
        "compact RTL unknown circular colors preserve transparent flat track and reduced motion",
    );
    let unknown = circular_profile(env, chrome, url, true).await?;
    env.write_json("browser-material-progress-circular-colors.json", &json!({"browser":chrome.version,"steps":CIRCULAR_COLOR_STEPS,"errors":[known["errors"].clone(),unknown["errors"].clone()],"known":known,"unknown":unknown}))
}

pub(super) const THICKNESS_STEPS: [&str; 2] = ["M429", "M430"];

async fn reveal_thickness(tab: &Tab, id: &str, height: u32) -> Result<()> {
    let p = point(tab, id).await?;
    let [_, y, _, h] = p.b[..].try_into().context("thickness bounds")?;
    if y < 0. || y + h > f64::from(height) {
        let dpr = tab
            .eval("devicePixelRatio")
            .await?
            .as_f64()
            .context("DPR")?;
        tab.mouse_move(p.canvas[0] + 6., p.canvas[1] + 150.).await?;
        tab.wheel(0., (y - 120.) * dpr).await?;
    }
    tab.wait_for(&format!("(() => {{ const r=window.gallery.control_bounds('{}'); return r.length===4 && r[2]>0 && r[3]>0 && r[0]>=0 && r[1]>=0 && r[0]+r[2]<=innerWidth && r[1]+r[3]<={height}; }})()", id)).await?;
    tab.settle().await
}

fn flat_track_width(
    image: &Png,
    area: Rect,
    track: Rgb,
    rtl: bool,
    expected: usize,
) -> Result<Value> {
    let x = ((area.x + area.width * if rtl { 0.2 } else { 0.8 }) * image.scale).floor() as usize;
    let top = (area.y * image.scale).ceil() as usize;
    let bottom = ((area.y + area.height) * image.scale).floor() as usize;
    let mut hits = Vec::new();
    for y in top..bottom {
        let rgb = image.pixel(x, y)?;
        if distance(rgb, track) <= 12 {
            hits.push(y);
        }
    }
    check_eq!(hits.len(), expected, "flat original PNG track width");
    Ok(
        json!({"x":x,"bounds_y":[top,bottom],"pixel_rows":hits,"expected_rows":expected,"track_rgb":track,"tolerance_rgb_distance":12}),
    )
}

// Flat indeterminate arcs have no track. At dark palette boundaries the GPU
// can blend an active-edge pixel into the track-color tolerance. Only count
// track-colored pixels with no active-color neighbor within one device pixel.
fn thickness_transparent_track(image: &Png, area: Rect, active: Rgb, track: Rgb) -> Result<Value> {
    let left = (area.x * image.scale).ceil() as usize;
    let top = (area.y * image.scale).ceil() as usize;
    let right = ((area.x + area.width) * image.scale).floor() as usize;
    let bottom = ((area.y + area.height) * image.scale).floor() as usize;
    check!(
        left < right
            && top < bottom
            && right <= image.info.width as usize
            && bottom <= image.info.height as usize,
        "thickness transparent track bounds"
    );
    let mut counts = [0usize; 2];
    let mut samples = [None, None];
    let mut track_pixels = Vec::new();
    for y in top..bottom {
        for x in left..right {
            let rgb = image.pixel(x, y)?;
            for (i, expected) in [active, track].into_iter().enumerate() {
                if distance(rgb, expected) <= 12 {
                    counts[i] += 1;
                    samples[i].get_or_insert(json!({"pixel":[x,y],"rgb":rgb}));
                    if i == 1 {
                        track_pixels.push((x, y));
                    }
                }
            }
        }
    }
    let mut independent = 0usize;
    for (x, y) in track_pixels {
        let mut near_active = false;
        for ny in y.saturating_sub(1).max(top)..=(y + 1).min(bottom - 1) {
            for nx in x.saturating_sub(1).max(left)..=(x + 1).min(right - 1) {
                if distance(image.pixel(nx, ny)?, active) <= 12 {
                    near_active = true;
                }
            }
        }
        if !near_active {
            independent += 1;
        }
    }
    check!(
        counts[0] > 20 && independent == 0,
        "flat unknown track has independent pixels: raw={counts:?}, independent={independent}"
    );
    Ok(
        json!({"bounds_px":[left,top,right,bottom],"tolerance_rgb_distance":12,"active":{"rgb":active,"count":counts[0],"sample":samples[0]},"track":{"rgb":track,"count":counts[1],"sample":samples[1]},"track_expected":false,"active_edge_radius_px":1,"independent_track_count":independent}),
    )
}

async fn thickness_profile(env: &Env, chrome: &Chrome, url: &str, compact: bool) -> Result<Value> {
    let tab = chrome.page(960, 844, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    tab.cdp("Accessibility.enable", json!({})).await?;
    click(&tab, "section-1").await?;
    click(&tab, "progress-demo-show").await?;
    media(&tab, "no-preference").await?;
    ready(&tab, "p.known && p.value === 0.25 && !p.running && !p.rtl").await?;
    if compact {
        media(&tab, "reduce").await?;
        click(&tab, "progress-mode-unknown").await?;
        click(&tab, "theme").await?;
        click(&tab, "progress-rtl").await?;
        click(&tab, "progress-scale").await?;
        until(&tab, "s.dark").await?;
        ready(
            &tab,
            "!p.known && !p.running && p.rtl && p.text_scale === 2 && p.reduced_motion",
        )
        .await?;
        viewport(&tab, 320, 680).await?;
    }
    let cases = [
        (
            "progress-thickness-linear-default",
            "下載原始照片",
            "linear-default",
            false,
            false,
            4.,
        ),
        (
            "progress-thickness-linear-eight",
            "匯出影片",
            "linear-eight",
            false,
            false,
            8.,
        ),
        (
            "progress-thickness-linear-wave",
            "上傳測試結果",
            "linear-wave",
            false,
            true,
            8.,
        ),
        (
            "progress-thickness-circular-default",
            "讀取專案索引",
            "circular-default",
            true,
            false,
            4.,
        ),
        (
            "progress-thickness-circular-eight",
            "建立縮圖",
            "circular-eight",
            true,
            false,
            8.,
        ),
        (
            "progress-thickness-circular-wave",
            "轉換錄音檔",
            "circular-wave",
            true,
            true,
            8.,
        ),
    ];
    let current_palette = progress(&tab).await?;
    let active = palette(&current_palette, "active_color")?;
    let track = palette(&current_palette, "track_color")?;
    let mut receipts = Vec::new();
    for (id, name, suffix, circular, wavy, thickness) in cases {
        reveal_thickness(&tab, id, if compact { 680 } else { 800 }).await?;
        let ax =
            circular_semantics(&tab, id, name, if compact { None } else { Some(0.25) }).await?;
        let area = visible_box(&tab, id).await?;
        let expected_height = if circular {
            let default_diameter = if wavy { 48. } else { 40. };
            default_diameter + thickness - 4.
        } else if wavy {
            14.
        } else {
            thickness
        };
        check!(
            (area.height - expected_height).abs() < 0.01
                && (!circular || (area.width - expected_height).abs() < 0.01),
            "thickness sample dimensions differ"
        );
        let capture = format!(
            "thickness-{}-{suffix}",
            if compact {
                "dark-rtl-unknown"
            } else {
                "light-known"
            }
        );
        let canvas = tab.canvas_box().await?;
        let viewport: Value = tab.eval("[innerWidth, innerHeight]").await?;
        let image = Png::capture(env, &tab, &capture).await?;
        check!(
            image.scale == 2.
                && image.info.width as f64 == viewport[0].as_f64().context("width")? * image.scale
                && image.info.height as f64
                    == viewport[1].as_f64().context("height")? * image.scale,
            "thickness PNG dimensions differ"
        );
        let pixel = if !circular && !wavy {
            flat_track_width(&image, area, track, compact, (thickness * 2.) as usize)?
        } else if compact && circular && !wavy {
            thickness_transparent_track(&image, area, active, track)?
        } else {
            circular_color_pixels(&image, area, active, track, true)?
        };
        receipts.push(json!({"id":id,"name":name,"shape":if wavy {"wavy"} else {"flat"},"circular":circular,"thickness":thickness,"file":format!("material-progress-{capture}.png"),"absolute_bounds":[area.x,area.y,area.width,area.height],"png_size":[image.info.width,image.info.height],"dpr":image.scale,"canvas":canvas,"viewport":viewport,"ax":ax,"pixels":pixel}));
    }
    let snapshot = state(&tab).await?;
    let progress = &snapshot["progress"];
    check!(
        snapshot["dark"] == compact
            && progress["rtl"] == compact
            && progress["text_scale"].as_f64() == Some(if compact { 2. } else { 1. })
            && progress["reduced_motion"] == compact
            && progress["known"] == !compact
            && progress["running"] == false
            && progress["value"] == 0.25,
        "thickness state differs"
    );
    let errors = tab.errors();
    check!(errors.is_empty(), "thickness page errors: {errors:?}");
    Ok(
        json!({"observed":{"dark":snapshot["dark"],"rtl":progress["rtl"],"text_scale":progress["text_scale"],"reduced_motion":progress["reduced_motion"],"known":progress["known"],"running":progress["running"],"value":progress["value"]},"active":active,"track":track,"specimens":receipts,"errors":errors}),
    )
}

pub(super) async fn run_thickness(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    step(
        THICKNESS_STEPS[0],
        "default and 8 dp progress strokes paint in known light mode",
    );
    let known = thickness_profile(env, chrome, url, false).await?;
    step(
        THICKNESS_STEPS[1],
        "compact RTL unknown strokes stay visible with reduced motion",
    );
    let unknown = thickness_profile(env, chrome, url, true).await?;
    env.write_json("browser-material-progress-thickness.json", &json!({"browser":chrome.version,"steps":THICKNESS_STEPS,"errors":[known["errors"].clone(),unknown["errors"].clone()],"known":known,"unknown":unknown}))
}
