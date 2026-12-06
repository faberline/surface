//! Material Badge paint, hit testing and accessibility in the WebGPU Gallery.

use super::{click, point, state, until, Point};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{fs::File, io::BufReader, path::Path};

const INBOX: &str = "badge-inbox";
const PREVIEW: &str = "badge-anchor-surface";
const NAVIGATION: &str = "badge-navigation";
const NAV_INBOX: &str = "badge-nav-1";
const SCROLL: &str = "badge-scroll";
const SCROLL_OWNER: &str = "badge-scroll-owner";
const APP_BAR_BADGE_SHOW: &str = "app-bar-badge-demo-show";
const APP_BAR: &str = "app-bar-badge-demo-bar";
const APP_BAR_INBOX: &str = "app-bar-badge-demo-inbox";
const APP_BAR_ACTIVITY: &str = "app-bar-badge-demo-activity";

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(badge => {condition})(s.badges)")).await?;
    tab.settle().await
}

fn selector(id: &str) -> String {
    format!("#surface-accessibility [data-surface-id=\"{id}\"]")
}

fn element(id: &str) -> String {
    format!("document.querySelector({})", js(selector(id)))
}

pub(super) async fn reveal(tab: &Tab, id: &str) -> Result<()> {
    let target = point(tab, id).await?;
    if target.b[1] < 8. || target.b[1] + target.b[3] > target.canvas[3] - 8. {
        let scale = tab.eval("devicePixelRatio").await?;
        // The page margin is outside the nested scrolling sample.
        tab.mouse_move(target.canvas[0] + 10., target.canvas[1] + 26.)
            .await?;
        tab.wheel(
            0.,
            (target.b[1] - 32.) * scale.as_f64().context("pixel ratio")?,
        )
        .await?;
    }
    tab.wait_for(&format!(
        "(() => {{
            const [x,y,w,h] = window.gallery.control_bounds({});
            const canvas = document.querySelector('canvas').getBoundingClientRect();
            return w > 0 && h > 0 && x >= -1 && y >= -1 &&
                x+w <= canvas.width+1 && y+h <= canvas.height+1;
        }})()",
        js(id)
    ))
    .await
}

pub(super) async fn visible_click(tab: &Tab, id: &str) -> Result<()> {
    reveal(tab, id).await?;
    click(tab, id).await
}

async fn kind(tab: &Tab, kind: &str) -> Result<()> {
    visible_click(tab, &format!("badge-show-{kind}")).await?;
    ready(tab, &format!("badge.kind === {}", js(kind))).await
}

/// A rectangle in page CSS coordinates, including the canvas offset.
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

    fn right(self) -> f64 {
        self.x + self.width
    }

    fn bottom(self) -> f64 {
        self.y + self.height
    }

    fn contains(self, x: f64, y: f64, inset: f64) -> bool {
        x >= self.x + inset
            && x < self.right() - inset
            && y >= self.y + inset
            && y < self.bottom() - inset
    }

    fn relative(self, anchor: Self) -> [f64; 4] {
        [
            self.x - anchor.x,
            self.y - anchor.y,
            self.width,
            self.height,
        ]
    }

    fn array(self) -> [f64; 4] {
        [self.x, self.y, self.width, self.height]
    }
}

#[derive(Default)]
struct Paint {
    bounds: Option<Rect>,
    inside: Option<(f64, f64)>,
    outside: Option<(f64, f64)>,
    pixels: usize,
}

struct Screenshot {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    channels: usize,
    scale: f64,
}

impl Screenshot {
    fn read(path: &Path, page_width: f64) -> Result<Self> {
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size().context("PNG size")?];
        let frame = reader.next_frame(&mut pixels)?;
        let channels = match frame.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            other => bail!("unexpected Chrome PNG type {other:?}"),
        };
        Ok(Self {
            pixels,
            width: frame.width as usize,
            height: frame.height as usize,
            channels,
            scale: f64::from(frame.width) / page_width,
        })
    }

    fn scan(&self, rect: Rect, color: [u8; 3], owner: Option<Rect>) -> Paint {
        let start_x = (rect.x * self.scale).ceil() as usize;
        let start_y = (rect.y * self.scale).ceil() as usize;
        let end_x = ((rect.right() * self.scale).floor() as usize).min(self.width);
        let end_y = ((rect.bottom() * self.scale).floor() as usize).min(self.height);
        let mut extents = [usize::MAX, usize::MAX, 0, 0];
        let mut paint = Paint::default();
        for y in start_y..end_y {
            for x in start_x..end_x {
                let offset = (y * self.width + x) * self.channels;
                let distance = self.pixels[offset..offset + 3]
                    .iter()
                    .zip(color)
                    .map(|(actual, expected)| u16::from(actual.abs_diff(expected)))
                    .sum::<u16>();
                if distance > 8 {
                    continue;
                }
                paint.pixels += 1;
                extents[0] = extents[0].min(x);
                extents[1] = extents[1].min(y);
                extents[2] = extents[2].max(x + 1);
                extents[3] = extents[3].max(y + 1);
                if let Some(owner) = owner {
                    let at = ((x as f64 + 0.5) / self.scale, (y as f64 + 0.5) / self.scale);
                    if owner.contains(at.0, at.1, 1.) {
                        paint.inside.get_or_insert(at);
                    } else if !owner.contains(at.0, at.1, -1.) {
                        paint.outside.get_or_insert(at);
                    }
                }
            }
        }
        if paint.pixels != 0 {
            let [x, y, right, bottom] = extents;
            paint.bounds = Some(Rect {
                x: x as f64 / self.scale,
                y: y as f64 / self.scale,
                width: (right - x) as f64 / self.scale,
                height: (bottom - y) as f64 / self.scale,
            });
        }
        paint
    }
}

async fn screenshot(env: &Env, tab: &Tab, name: &str) -> Result<Screenshot> {
    tab.settle().await?;
    let path = env.artifact(name);
    tab.screenshot(&path).await?;
    let width = tab.eval("window.innerWidth").await?;
    Screenshot::read(&path, width.as_f64().context("browser page width")?)
}

async fn colors(tab: &Tab) -> Result<([u8; 3], [u8; 3])> {
    let state = state(tab).await?;
    Ok((
        opaque_rgb(&state["badges"]["error"])?,
        opaque_rgb(&state["badges"]["on_error"])?,
    ))
}

fn opaque_rgb(value: &Value) -> Result<[u8; 3]> {
    let [red, green, blue, alpha]: [u8; 4] = serde_json::from_value(value.clone())?;
    check_eq!(alpha, 255, "opaque paint token");
    Ok([red, green, blue])
}

fn dot_size(paint: Rect) -> Result<()> {
    check!(
        (paint.width - 6.).abs() <= 1. && (paint.height - 6.).abs() <= 1.,
        "dot paints 6 dp, got {} by {}",
        paint.width,
        paint.height
    );
    Ok(())
}

fn full_badge(image: &Screenshot, fill: Rect, ink: [u8; 3]) -> Result<()> {
    check!(fill.height >= 15., "content badge paints at least 16 dp");
    check!(
        image.scan(fill, ink, None).pixels >= 4,
        "badge contains visible on-error text pixels"
    );
    Ok(())
}

async fn light(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M32",
        "Badge paints both sizes without changing the anchor geometry",
    );
    visible_click(tab, "section-3").await?;
    until(tab, "s.section === 3 && !s.dark").await?;
    kind(tab, "hidden").await?;
    reveal(tab, PREVIEW).await?;
    let preview = Rect::from_point(&point(tab, PREVIEW).await?);
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    let baseline = owner.relative(preview);
    check_eq!(baseline[2..], [48., 48.], "the primary anchor is 48 dp");
    let (fill, ink) = colors(tab).await?;
    let image = screenshot(env, tab, "material-badge-light-hidden.png").await?;
    check_eq!(
        image.scan(preview, fill, None).pixels,
        0,
        "hidden decoration paints no error-colored pixels"
    );

    kind(tab, "dot").await?;
    reveal(tab, PREVIEW).await?;
    let preview = Rect::from_point(&point(tab, PREVIEW).await?);
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    check_eq!(
        owner.relative(preview),
        baseline,
        "dot keeps anchor geometry"
    );
    let image = screenshot(env, tab, "material-badge-light-ltr-dot.png").await?;
    let dot = image
        .scan(preview, fill, Some(owner))
        .bounds
        .context("anchored dot is missing from the WebGPU PNG")?;
    dot_size(dot)?;
    check!(
        (dot.right() - (owner.right() - 12.)).abs() <= 1. && (dot.y - owner.y - 12.).abs() <= 1.,
        "dot meets the top-end corner of the centered 24 dp artwork"
    );

    reveal(tab, "badge-standalone-dot").await?;
    reveal(tab, "badge-standalone-label").await?;
    let solo_dot = Rect::from_point(&point(tab, "badge-standalone-dot").await?);
    let solo_label = Rect::from_point(&point(tab, "badge-standalone-label").await?);
    check_eq!(
        [solo_dot.width, solo_dot.height],
        [6., 6.],
        "standalone dot layout"
    );
    check_eq!(
        solo_label.height,
        16.,
        "default content badge layout height"
    );
    let image = screenshot(env, tab, "material-badge-light-standalone.png").await?;
    dot_size(
        image
            .scan(solo_dot, fill, None)
            .bounds
            .context("standalone dot")?,
    )?;
    let pill = image
        .scan(solo_label, fill, None)
        .bounds
        .context("standalone label")?;
    full_badge(&image, pill, ink)?;
    let dot_node = element("badge-standalone-dot");
    let label_node = element("badge-standalone-label");
    tab.wait_for(&format!(
        "{dot_node}?.textContent === '有新訊息' && !{dot_node}.hasAttribute('tabindex') &&
         {label_node}?.textContent === '有新內容' && !{label_node}.hasAttribute('tabindex')"
    ))
    .await?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let nodes = tree["nodes"].as_array().context("Chrome AX nodes")?;
    for name in ["有新訊息", "有新內容"] {
        check!(
            nodes.iter().any(|node| node["ignored"] == false
                && node["role"]["value"] == "StaticText"
                && node["name"]["value"] == name),
            "Chrome exposes the standalone badge as static text: {name}"
        );
    }
    check!(
        !nodes
            .iter()
            .any(|node| node["ignored"] == false && node["name"]["value"] == "新"),
        "standalone badge artwork adds no duplicate spoken label"
    );
    Ok(json!({"anchor":baseline, "dot":dot.relative(owner),
        "standalone_label":pill.relative(solo_label), "color":fill}))
}

async fn visible_text(tab: &Tab, text: &str, preview: Rect) -> Result<()> {
    let [offset_x, offset_y, _, _] = tab.canvas_box().await?;
    tab.wait_for(&format!(
        "(() => {{
            const snapshot = JSON.parse(window.gallery.export_dom());
            return snapshot.dom.nodes.some((node, index) => {{
                if (node.text !== {}) return false;
                const rect = snapshot.layout.nodes[index]?.bounds;
                return rect?.x + {offset_x} >= {} - 1 && rect?.y + {offset_y} >= {} - 1 &&
                    rect?.x + {offset_x} + rect.width <= {} + 1 &&
                    rect?.y + {offset_y} + rect.height <= {} + 1;
            }});
        }})()",
        js(text),
        preview.x,
        preview.y,
        preview.right(),
        preview.bottom()
    ))
    .await
}

async fn accessible_anchor(tab: &Tab, count: u64, selected: bool) -> Result<()> {
    let name = if count == 0 {
        "收件匣".to_owned()
    } else {
        format!("收件匣，{count} 則未讀")
    };
    let anchor = element(INBOX);
    tab.wait_for(&format!(
        "{anchor}?.getAttribute('role') === 'button' &&
         {anchor}.getAttribute('aria-label') === {} &&
         {anchor}.getAttribute('aria-pressed') === {}",
        js(&name),
        js(selected.to_string())
    ))
    .await?;
    let document = tab.cdp("DOM.getDocument", json!({"depth":0})).await?;
    let owner = tab
        .cdp(
            "DOM.querySelector",
            json!({"nodeId":document["root"]["nodeId"],"selector":selector(INBOX)}),
        )
        .await?;
    let described = tab
        .cdp("DOM.describeNode", json!({"nodeId":owner["nodeId"]}))
        .await?;
    let backend = described["node"]["backendNodeId"]
        .as_u64()
        .context("Inbox backend DOM ID")?;
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    let nodes = tree["nodes"].as_array().context("Chrome AX nodes")?;
    let matching: Vec<_> = nodes
        .iter()
        .filter(|node| {
            node["ignored"] == false && node["backendDOMNodeId"].as_u64() == Some(backend)
        })
        .collect();
    check_eq!(
        matching.len(),
        1,
        "the primary Inbox has one accessible owner"
    );
    let node = matching[0];
    check_eq!(
        node["role"]["value"],
        "button",
        "the owner retains its button role"
    );
    check_eq!(
        node["name"]["value"],
        name,
        "the owner announces its current unread status"
    );
    let properties = node["properties"]
        .as_array()
        .context("Inbox AX properties")?;
    check!(
        properties
            .iter()
            .any(|prop| prop["name"] == "focusable" && prop["value"]["value"] == true),
        "the owner stays keyboard focusable"
    );
    check!(
        !nodes
            .iter()
            .any(|node| node["ignored"] == false && node["name"]["value"] == "999+"),
        "visual count abbreviation adds no accessible node"
    );
    Ok(())
}

async fn interaction(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M33",
        "Badge updates the accessible count without adding a hit or tab target",
    );
    kind(tab, "count").await?;
    reveal(tab, PREVIEW).await?;
    let (fill, ink) = colors(tab).await?;
    let preview = Rect::from_point(&point(tab, PREVIEW).await?);
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    accessible_anchor(tab, 999, false).await?;
    visible_text(tab, "999", preview).await?;
    let image = screenshot(env, tab, "material-badge-light-ltr-count.png").await?;
    let paint = image.scan(preview, fill, Some(owner));
    let painted = paint.bounds.context("label pixels are missing")?;
    full_badge(&image, painted, ink)?;
    check!(
        (painted.x - owner.x - 24.).abs() <= 1. && (painted.bottom() - owner.y - 26.).abs() <= 1.,
        "the count badge overlaps the artwork by 12 dp horizontally and 14 dp vertically"
    );
    let inside = paint
        .inside
        .context("badge does not overlap the Inbox target")?;
    tab.click(inside.0, inside.1).await?;
    ready(
        tab,
        "badge.count === 0 && badge.kind === 'hidden' && badge.presses === 1 && badge.selected",
    )
    .await?;
    until(tab, "s.focused === 'badge-inbox'").await?;
    accessible_anchor(tab, 0, true).await?;
    let cleared = screenshot(env, tab, "material-badge-light-acknowledged.png").await?;
    check_eq!(
        cleared.scan(preview, fill, None).pixels,
        0,
        "opening Inbox clears its badge"
    );
    kind(tab, "count").await?;
    ready(
        tab,
        "badge.count === 999 && badge.navigation_unread === 999",
    )
    .await?;
    visible_click(tab, "badge-add-unread").await?;
    ready(
        tab,
        "badge.count === 1000 && badge.navigation_unread === 1000 && badge.presses === 1",
    )
    .await?;
    reveal(tab, PREVIEW).await?;
    let preview = Rect::from_point(&point(tab, PREVIEW).await?);
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    accessible_anchor(tab, 1000, true).await?;
    visible_text(tab, "999+", preview).await?;

    let image = screenshot(env, tab, "material-badge-light-overflow.png").await?;
    let overflow = image.scan(preview, fill, Some(owner));
    full_badge(&image, overflow.bounds.context("overflow pill")?, ink)?;
    let outside = overflow
        .outside
        .context("overflow does not protrude beyond the owner")?;
    tab.click(outside.0, outside.1).await?;
    tab.settle().await?;
    let after_outside = state(tab).await?;
    check_eq!(
        after_outside["badges"]["presses"],
        1,
        "paint outside is not a hit target"
    );
    check_eq!(
        after_outside["badges"]["count"],
        1000,
        "outside press leaves count"
    );

    let anchor = element(INBOX);
    tab.eval(&format!("{anchor}.focus()")).await?;
    until(tab, "s.focused === 'badge-inbox'").await?;
    tab.wait_for(&format!("document.activeElement === {anchor}"))
        .await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "badge.count === 0 && badge.kind === 'hidden' && badge.presses === 2 && !badge.selected",
    )
    .await?;
    until(tab, "s.focused === 'badge-inbox'").await?;
    tab.wait_for(&format!("document.activeElement === {anchor}"))
        .await?;
    accessible_anchor(tab, 0, false).await?;
    tab.press("Tab").await?;
    until(tab, "s.focused !== 'badge-inbox' && s.focused !== null").await?;
    tab.press("Shift+Tab").await?;
    until(tab, "s.focused === 'badge-inbox'").await?;
    check_eq!(
        state(tab).await?["badges"]["presses"],
        2,
        "keyboard focus does not activate the anchor"
    );
    Ok(
        json!({"count":0,"overflow_count":1000,"painted_overflow":"999+","presses":2,"inside":inside,"outside":outside}),
    )
}

async fn compact(env: &Env, tab: &Tab, light: &Value) -> Result<Value> {
    step(
        "M34",
        "Badge mirrors and keeps CJK glyphs clear at 320 dp and 200% text",
    );
    visible_click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    visible_click(tab, "badge-direction").await?;
    ready(tab, "badge.rtl").await?;
    visible_click(tab, "badge-scale").await?;
    ready(tab, "badge.text_scale === 2").await?;
    kind(tab, "dot").await?;
    tab.viewport(320, 564).await?;
    tab.wait_for(
        "(() => {
        const canvas = document.querySelector('canvas');
        const layout = JSON.parse(window.gallery.export_dom()).layout.viewport;
        return layout.width === 320 && canvas.width === 320 * devicePixelRatio;
    })()",
    )
    .await?;
    reveal(tab, PREVIEW).await?;
    let preview = Rect::from_point(&point(tab, PREVIEW).await?);
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    let (fill, ink) = colors(tab).await?;
    let image = screenshot(env, tab, "material-badge-dark-rtl-dot-200.png").await?;
    let dot = image
        .scan(preview, fill, Some(owner))
        .bounds
        .context("dark RTL dot")?;
    dot_size(dot)?;
    let relative = dot.relative(owner);
    let ltr: [f64; 4] = serde_json::from_value(light["dot"].clone())?;
    check!(
        (relative[0] + relative[2] + ltr[0] - owner.width).abs() <= 1.,
        "RTL mirrors dot pixels across the anchor: {relative:?}"
    );

    kind(tab, "label").await?;
    reveal(tab, PREVIEW).await?;
    let preview = Rect::from_point(&point(tab, PREVIEW).await?);
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    visible_text(tab, "新", preview).await?;
    let image = screenshot(env, tab, "material-badge-dark-rtl-label-200.png").await?;
    let label = image
        .scan(preview, fill, Some(owner))
        .bounds
        .context("dark RTL label")?;
    full_badge(&image, label, ink)?;
    check!(label.height > 16., "content badge grows at 200% text");
    check!(
        label.x >= preview.x
            && label.right() <= preview.right()
            && label.y >= preview.y
            && label.bottom() <= preview.bottom(),
        "label clears the preview edges"
    );
    check_eq!(owner.width, 48., "large-text anchor width");
    check_eq!(owner.height, 48., "large-text anchor height");
    Ok(json!({"dot":relative,"label":label.relative(owner),"fill":fill,"ink":ink}))
}

async fn navigation_artwork(env: &Env, tab: &Tab) -> Result<Value> {
    reveal(tab, NAVIGATION).await?;
    let container = Rect::from_point(&point(tab, NAVIGATION).await?);
    let owner = Rect::from_point(&point(tab, NAV_INBOX).await?);
    visible_text(tab, "999+", container).await?;
    let artwork = tab.eval(&format!(
        "(() => {{
            const snapshot = JSON.parse(window.gallery.export_dom());
            const nodes = snapshot.dom.nodes;
            const owner = nodes.findIndex(node => node.stable_id === {});
            const index = nodes.findIndex(node => {{
                if (!node.fill_contour) return false;
                for (let parent = node.parent; Number.isInteger(parent); parent = nodes[parent].parent) {{
                    if (parent === owner) return true;
                }}
                return false;
            }});
            if (index < 0) return null;
            const contour = nodes[index].fill_contour;
            const bounds = snapshot.layout.nodes[index].bounds;
            // Rasterize the same even-odd geometry independently as the
            // unobstructed ink reference for the actual WebGPU PNG.
            const scale = devicePixelRatio;
            const reference = new OffscreenCanvas(
                Math.round(bounds.width * scale), Math.round(bounds.height * scale)
            );
            const context = reference.getContext('2d');
            context.scale(scale, scale);
            const path = new Path2D();
            path.moveTo(...contour.points[0]);
            for (const point of contour.points.slice(1)) path.lineTo(...point);
            path.closePath();
            context.fill(path, 'evenodd');
            const rgba = context.getImageData(0, 0, reference.width, reference.height).data;
            let referencePixels = 0;
            for (let i = 3; i < rgba.length; i += 4) {{
                if (rgba[i] >= 247) referencePixels++;
            }}
            return {{bounds, color: contour.color, referencePixels}};
        }})()",
        js(NAV_INBOX)
    )).await?;
    let bounds = &artwork["bounds"];
    let component = |key: &str| {
        bounds[key]
            .as_f64()
            .with_context(|| format!("Inbox artwork {key}"))
    };
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    let icon = Rect {
        x: canvas_x + component("x")?,
        y: canvas_y + component("y")?,
        width: component("width")?,
        height: component("height")?,
    };
    check_eq!(
        [icon.width, icon.height],
        [24., 24.],
        "destination preserves its vector slot"
    );
    let image = screenshot(env, tab, "material-badge-dark-rtl-nav-overflow-200.png").await?;
    let (fill, glyph) = colors(tab).await?;
    let badge = image
        .scan(owner, fill, None)
        .bounds
        .context("overflow badge paint inside Inbox")?;
    full_badge(&image, badge, glyph)?;
    let overlap = (badge.bottom() - icon.y).max(0.);
    check!(
        overlap <= 4.5,
        "the enlarged badge overlaps the navigation icon by at most 4 dp (0.5 dp raster tolerance), got {overlap} dp"
    );
    let visible_top = icon.y.max(badge.bottom());
    let exposed_artwork = Rect {
        y: visible_top,
        height: (icon.bottom() - visible_top).max(0.),
        ..icon
    };
    let pixels = image
        .scan(exposed_artwork, opaque_rgb(&artwork["color"])?, None)
        .pixels;
    let reference = artwork["referencePixels"]
        .as_u64()
        .context("unobstructed Inbox reference ink")? as usize;
    check!(
        reference > 32 && pixels * 5 >= reference * 4,
        "the enlarged count leaves at least 80% of the Inbox ink below it, got {pixels}/{reference} pixels"
    );
    Ok(
        json!({"visible_ink_pixels":pixels,"reference_ink_pixels":reference,"badge_overlap_dp":overlap}),
    )
}

async fn navigation_and_scroll(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M35",
        "Navigation and clipped anchors preserve selection and paint scope",
    );
    kind(tab, "count").await?;
    let home = element("badge-nav-0");
    let inbox = element(NAV_INBOX);
    let archive = element("badge-nav-2");
    reveal(tab, NAV_INBOX).await?;
    tab.wait_for(&format!("{home}?.getAttribute('aria-current') === 'page' &&
         {inbox}?.getAttribute('role') === 'button' && {archive}?.getAttribute('aria-disabled') === 'true'"))
        .await?;
    tab.wait_for(&format!(
        "{inbox}?.getAttribute('aria-label') === '收件匣，1000 則未讀'"
    ))
    .await?;
    let nav_artwork = navigation_artwork(env, tab).await?;
    visible_click(tab, NAV_INBOX).await?;
    ready(tab, "badge.nav === 1 && badge.navigation_unread === 0").await?;
    until(tab, "s.focused === 'badge-nav-1'").await?;
    tab.wait_for(&format!(
        "{inbox}?.getAttribute('aria-current') === 'page' &&
        !{home}?.hasAttribute('aria-current') && !{archive}?.hasAttribute('aria-current')"
    ))
    .await?;
    tab.wait_for(&format!("{inbox}?.getAttribute('aria-label') === '收件匣'"))
        .await?;
    let owner = Rect::from_point(&point(tab, NAV_INBOX).await?);
    let (fill, _) = colors(tab).await?;
    let cleared = screenshot(env, tab, "material-badge-dark-rtl-nav-cleared-200.png").await?;
    check_eq!(
        cleared.scan(owner, fill, None).pixels,
        0,
        "selecting the destination clears its count"
    );
    kind(tab, "dot").await?;
    ready(tab, "badge.nav === 1").await?;
    reveal(tab, NAV_INBOX).await?;
    tab.wait_for(&format!("{inbox}?.getAttribute('aria-current') === 'page'"))
        .await?;

    reveal(tab, SCROLL).await?;
    let region = point(tab, SCROLL).await?;
    let viewport = Rect::from_point(&region);
    let owner = Rect::from_point(&point(tab, SCROLL_OWNER).await?);
    let (fill, _) = colors(tab).await?;
    let image = screenshot(env, tab, "material-badge-scroll-visible.png").await?;
    let before = image
        .scan(viewport, fill, Some(owner))
        .bounds
        .context("visible scroll badge")?;
    check!(
        before.x >= viewport.x && before.right() <= viewport.right(),
        "fitted badge stays inside the scrolling region"
    );
    let scale = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("pixel ratio")?;
    tab.mouse_move(region.x, region.y).await?;
    tab.wheel(0., 96. * scale).await?;
    tab.wait_for(&format!(
        "(() => {{
            const owner = window.gallery.control_bounds({});
            const clip = window.gallery.control_bounds({});
            return owner[1] + owner[3] <= clip[1];
        }})()",
        js(SCROLL_OWNER),
        js(SCROLL)
    ))
    .await?;
    let image = screenshot(env, tab, "material-badge-scroll-hidden.png").await?;
    let viewport = Rect::from_point(&point(tab, SCROLL).await?);
    check_eq!(
        image.scan(viewport, fill, None).pixels,
        0,
        "clipped owner leaves no badge paint"
    );
    tab.wheel(0., -96. * scale).await?;
    tab.wait_for(&format!(
        "(() => {{
            const owner = window.gallery.control_bounds({});
            const clip = window.gallery.control_bounds({});
            return Math.abs(owner[1] - clip[1]) <= 1;
        }})()",
        js(SCROLL_OWNER),
        js(SCROLL)
    ))
    .await?;
    let image = screenshot(env, tab, "material-badge-scroll-restored.png").await?;
    let viewport = Rect::from_point(&point(tab, SCROLL).await?);
    let after = image
        .scan(viewport, fill, None)
        .bounds
        .context("restored scroll badge")?;
    check!(
        (after.width - before.width).abs() <= 1. && (after.height - before.height).abs() <= 1.,
        "returning the owner restores the fitted badge size"
    );
    ready(tab, "badge.nav === 1").await?;
    Ok(json!({"nav":1,"nav_artwork":nav_artwork,
        "badge_initially_visible":true,"clipped_paint":false,"restored":true}))
}

async fn journey(env: &Env, tab: &Tab) -> Result<()> {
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
    let light = light(env, tab).await?;
    let interaction = interaction(env, tab).await?;
    let compact = compact(env, tab, &light).await?;
    let navigation_and_scroll = navigation_and_scroll(env, tab).await?;
    check!(
        tab.errors().is_empty(),
        "Badge page errors: {:?}",
        tab.errors()
    );
    env.write_json(
        "browser-material-badge.json",
        &json!({"adapter":adapter,"light":light,"interaction":interaction,"compact":compact,
            "navigation_and_scroll":navigation_and_scroll,"state":state(tab).await?["badges"]}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, &tab).await;
    if result.is_err() {
        let dump = tab.eval("({state: JSON.parse(window.gallery.inspect()),
            dom: JSON.parse(window.gallery.export_dom()), focus: document.activeElement?.outerHTML})")
            .await.unwrap_or_else(|error| json!({"error": error.to_string()}));
        let _ = env.write_json("material-badge-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-badge-failure.png"))
            .await;
    }
    result
}

pub(super) const SHORT_LABEL_STEPS: [&str; 2] = ["M407", "M408"];
const SHORT_LABEL: &str = "本週新訊";
const FULL_NOTICE: &str = "收件匣，本週新訊與提醒";

async fn short_face(tab: &Tab) -> Result<Rect> {
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    let dom = export["dom"]["nodes"].as_array().context("Badge DOM")?;
    let matched: Vec<_> = dom
        .iter()
        .enumerate()
        .filter(|(_, node)| node["text"] == SHORT_LABEL)
        .collect();
    check_eq!(
        matched.len(),
        1,
        "the Badge paints exactly one four-character label"
    );
    check!(
        dom.iter().all(|node| node["text"] != "本週新訊與提醒"),
        "the full unread status is not authored as visible label text"
    );
    let index = matched.first().context("visible short Badge label")?.0;
    let b = &export["layout"]["nodes"][index]["bounds"];
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    let num = |key: &str| b[key].as_f64().with_context(|| format!("badge {key}"));
    Ok(Rect {
        x: num("x")? + canvas_x,
        y: num("y")? + canvas_y,
        width: num("width")?,
        height: num("height")?,
    })
}

async fn short_label_paint(env: &Env, tab: &Tab, profile: &str) -> Result<Value> {
    reveal(tab, PREVIEW).await?;
    tab.settle().await?;
    let owner = Rect::from_point(&point(tab, INBOX).await?);
    let rect = short_face(tab).await?;
    check!(
        rect.width > 16. && rect.height >= 15.,
        "the large Badge expands in width"
    );
    let (fill, ink) = colors(tab).await?;
    let filename = format!("material-badge-short-label-{profile}.png");
    let image = screenshot(env, tab, &filename).await?;
    let fill_paint = image.scan(rect, fill, None);
    let edge = rect.height / 2.;
    let ink_probe = Rect {
        x: rect.x + edge,
        y: rect.y + 1.,
        width: rect.width - 2. * edge,
        height: rect.height - 2.,
    };
    check!(
        ink_probe.width > 0. && ink_probe.height > 0.,
        "the Badge has a text area"
    );
    let ink_paint = image.scan(ink_probe, ink, None);
    let rtl = state(tab).await?["badges"]["rtl"] == true;
    let midpoint = owner.x + owner.width / 2.;
    check!(
        if rtl {
            rect.x < midpoint
        } else {
            rect.right() > midpoint
        },
        "the rendered label extends toward logical end"
    );
    check!(
        fill_paint.pixels > 48,
        "the four-character Badge background paints"
    );
    check!(
        ink_paint.pixels > 12,
        "the four-character Badge has visible text"
    );
    let tree = super::material_time_input::ax_tree(tab).await?;
    super::material_time_input::ax(&tree, "button", FULL_NOTICE)?;
    check!(
        tree.iter()
            .all(|node| node["ignored"] == true || node["name"]["value"] != SHORT_LABEL),
        "only the owner exposes the status"
    );
    Ok(json!({
        "file": filename,
        "fill": fill,
        "ink": ink,
        "fill_pixels": fill_paint.pixels,
        "ink_pixels": ink_paint.pixels,
        "face": [rect.x, rect.y, rect.width, rect.height],
        "ink_probe": [ink_probe.x, ink_probe.y, ink_probe.width, ink_probe.height],
        "rtl": rtl,
        "viewport": [tab.eval("innerWidth").await?, tab.eval("innerHeight").await?],
        "device_pixel_ratio": tab.eval("devicePixelRatio").await?,
        "owner": [owner.x, owner.y, owner.width, owner.height],
        "accessible_name": FULL_NOTICE,
        "label": SHORT_LABEL,
    }))
}

pub(super) async fn run_short_labels(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1444, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    step(
        SHORT_LABEL_STEPS[0],
        "four visible CJK characters preserve the full owner status",
    );
    visible_click(&tab, "section-3").await?;
    until(&tab, "s.section === 3 && !s.dark").await?;
    kind(&tab, "material-label").await?;
    let light = short_label_paint(env, &tab, "light").await?;
    super::material_time_input::focus_projected(&tab, INBOX).await?;
    tab.press("Enter").await?;
    ready(&tab, "badge.kind === 'hidden'").await?;
    super::material_time_input::focused(&tab, INBOX).await?;
    let tree = super::material_time_input::ax_tree(&tab).await?;
    super::material_time_input::ax(&tree, "button", "收件匣")?;

    step(
        SHORT_LABEL_STEPS[1],
        "compact dark RTL short Badge uses the actual forced Canvas color pair",
    );
    super::material_time_input::activate(&tab, "theme").await?;
    until(&tab, "s.dark").await?;
    kind(&tab, "material-label").await?;
    visible_click(&tab, "badge-direction").await?;
    visible_click(&tab, "badge-scale").await?;
    ready(&tab, "badge.rtl && badge.text_scale === 2").await?;
    super::material_time_input::resize(&tab, 320, 800).await?;
    let compact = short_label_paint(env, &tab, "dark-rtl-200").await?;
    super::material_web_contrast::media(&tab, true, false).await?;
    let forced_state = super::material_web_contrast::contrast(&tab, "forced").await?;
    let css = super::material_web_contrast::palette(&tab, &forced_state).await?;
    let forced = short_label_paint(env, &tab, "forced-rtl-200").await?;
    check_eq!(
        forced["fill"],
        json!(opaque_rgb(&css["pairs"]["canvas"]["foreground"])?),
        "badge background uses system CanvasText"
    );
    check_eq!(
        forced["ink"],
        json!(opaque_rgb(&css["pairs"]["canvas"]["background"])?),
        "badge text uses system Canvas"
    );
    super::material_web_contrast::media(&tab, false, false).await?;
    super::material_web_contrast::contrast(&tab, "normal").await?;
    let restored = short_label_paint(env, &tab, "restored-rtl-200").await?;
    check_eq!(restored["fill"], compact["fill"], "restores authored fill");
    check_eq!(restored["ink"], compact["ink"], "restores authored ink");
    let errors = tab.errors();
    check!(errors.is_empty(), "no page errors");
    env.write_json(
        "browser-material-badge-short-label.json",
        &json!({
            "browser": chrome.version, "steps": SHORT_LABEL_STEPS, "errors": errors,
            "light": light, "compact": compact, "forced": forced, "restored": restored,
            "owner_focus_restored": true, "system_canvas": css["pairs"]["canvas"],
        }),
    )?;
    Ok(())
}

pub(super) const APP_BAR_BADGE_STEPS: [&str; 2] = ["M415", "M416"];

async fn open_app_bar_badges(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    visible_click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    reveal(tab, APP_BAR_BADGE_SHOW).await?;
    tab.eval(&format!("{}?.focus()", element(APP_BAR_BADGE_SHOW)))
        .await?;
    tab.press("Enter").await?;
    until(
        tab,
        &format!(
            "s.app_bar_badges.visible && s.focused === {}",
            js(APP_BAR_ACTIVITY)
        ),
    )
    .await
}

async fn app_bar_count_text(tab: &Tab) -> Result<Rect> {
    let snap = tab.eval_json("window.gallery.export_dom()").await?;
    let nodes = snap["dom"]["nodes"].as_array().context("App bar DOM")?;
    let matches: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n["text"] == "999+")
        .collect();
    check_eq!(
        matches.len(),
        1,
        "the capped count occupies one visible text node"
    );
    let bounds = &snap["layout"]["nodes"][matches[0].0]["bounds"];
    let [canvas_x, canvas_y, _, _] = tab.canvas_box().await?;
    let number = |key: &str| bounds[key].as_f64().with_context(|| format!("count {key}"));
    Ok(Rect {
        x: canvas_x + number("x")?,
        y: canvas_y + number("y")?,
        width: number("width")?,
        height: number("height")?,
    })
}

fn badge_at_trailing_edge(badge: Rect, icon: Rect, rtl: bool) -> bool {
    let center = icon.x + icon.width / 2.;
    badge.y <= icon.y + 2.
        && if rtl {
            badge.x < center
        } else {
            badge.right() > center
        }
}

async fn app_bar_badge_profile(env: &Env, tab: &Tab, profile: &str, rtl: bool) -> Result<Value> {
    use super::material_time_input::{ax, ax_tree, focus_projected, focused};

    let model = state(tab).await?["app_bar_badges"].clone();
    let inbox_name = model["inbox_name"].as_str().context("Inbox owner name")?;
    let activity_name = model["activity_name"]
        .as_str()
        .context("Activity owner name")?;
    check!(
        inbox_name.contains("1,234"),
        "the Inbox exposes the full localized count"
    );
    check_eq!(
        model["count_label"],
        "999+",
        "the owner and visible cap are separate values"
    );
    let tree = ax_tree(tab).await?;
    ax(&tree, "button", inbox_name)?;
    ax(&tree, "button", activity_name)?;
    check!(
        tree.iter()
            .all(|node| node["ignored"] == true || node["name"]["value"] != "999+"),
        "the badge has no separate named Chrome accessibility node"
    );

    let bar = Rect::from_point(&point(tab, APP_BAR).await?);
    let inbox = Rect::from_point(&point(tab, APP_BAR_INBOX).await?);
    let activity = Rect::from_point(&point(tab, APP_BAR_ACTIVITY).await?);
    let icon = Rect::from_point(&point(tab, &format!("{APP_BAR_INBOX}-icon")).await?);
    let activity_icon = Rect::from_point(&point(tab, &format!("{APP_BAR_ACTIVITY}-icon")).await?);
    for target in [inbox, activity] {
        check_eq!(
            [target.width, target.height],
            [48., 48.],
            "the App bar action keeps a 48 dp target"
        );
    }
    for art in [icon, activity_icon] {
        check_eq!(
            [art.width, art.height],
            [24., 24.],
            "the App bar artwork stays 24 dp"
        );
    }
    let count_text = app_bar_count_text(tab).await?;
    check!(
        count_text.x >= bar.x + 4. && count_text.right() <= bar.right() - 4.,
        "the whole capped text remains inside the App bar"
    );
    let count_area = Rect {
        x: count_text.x - 4.,
        y: count_text.y - 4.,
        width: count_text.width + 8.,
        height: count_text.height + 8.,
    };
    let fill = opaque_rgb(&model["error"])?;
    let ink = opaque_rgb(&model["on_error"])?;
    let icon_color = opaque_rgb(&model["on_surface_variant"])?;
    let pending_name = format!("material-app-bar-badges-{profile}-pending.png");
    let pending = screenshot(env, tab, &pending_name).await?;
    let paint = pending.scan(count_area, fill, None);
    let count = paint.bounds.context("visible count background")?;
    let text_pixels = pending.scan(count_text, ink, None).pixels;
    check!(
        paint.pixels > 48 && text_pixels > 12 && badge_at_trailing_edge(count, icon, rtl),
        "the real capped count and its ink paint at the icon's upper trailing edge"
    );
    let with_badge = pending.scan(icon, icon_color, None).pixels;

    focus_projected(tab, APP_BAR_INBOX).await?;
    tab.press("Enter").await?;
    until(tab, "!s.app_bar_badges.inbox_pending && s.app_bar_badges.inbox_acks === 1 && s.app_bar_badges.activity_pending").await?;
    focused(tab, APP_BAR_INBOX).await?;
    let cleared = state(tab).await?["app_bar_badges"]["inbox_name"]
        .as_str()
        .context("cleared Inbox name")?
        .to_owned();
    let tree = ax_tree(tab).await?;
    ax(&tree, "button", &cleared)?;
    check!(
        ax(&tree, "button", inbox_name).is_err(),
        "acknowledgement clears the old owner name"
    );
    ax(&tree, "button", activity_name)?;
    let dot_name = format!("material-app-bar-badges-{profile}-dot.png");
    let dot_image = screenshot(env, tab, &dot_name).await?;
    let dot = dot_image
        .scan(bar, fill, None)
        .bounds
        .context("remaining Activity dot")?;
    dot_size(dot)?;
    check!(
        badge_at_trailing_edge(dot, activity_icon, rtl),
        "the visible dot follows its own icon"
    );

    click(tab, APP_BAR_ACTIVITY).await?;
    until(tab, "!s.app_bar_badges.activity_pending && s.app_bar_badges.activity_acks === 1 && s.app_bar_badges.inbox_acks === 1").await?;
    let clear_name = format!("material-app-bar-badges-{profile}-cleared.png");
    let clear = screenshot(env, tab, &clear_name).await?;
    check_eq!(
        clear.scan(bar, fill, None).pixels,
        0,
        "both badges clear on their own actions"
    );
    let original_ink = clear.scan(icon, icon_color, None).pixels;
    check!(
        original_ink > 20 && with_badge * 5 >= original_ink * 4,
        "the count preserves at least 80 percent of the Inbox icon paint"
    );
    for (id, before) in [(APP_BAR_INBOX, inbox), (APP_BAR_ACTIVITY, activity)] {
        check_eq!(
            Rect::from_point(&point(tab, id).await?).array(),
            before.array(),
            "acknowledgement preserves the original action geometry"
        );
    }
    Ok(json!({
        "files":[pending_name,dot_name,clear_name],"bar":bar.array(),"count_area":count_area.array(),
        "count_text":count_text.array(),"count":count.array(),"dot":dot.array(),"icon":icon.array(),
        "fill":fill,"ink":ink,"icon_color":icon_color,"count_fill_pixels":paint.pixels,
        "count_ink_pixels":text_pixels,"before_icon_pixels":with_badge,"after_icon_pixels":original_ink,
        "inbox_name":inbox_name,"cleared_name":cleared,"rtl":rtl,
        "viewport":[tab.eval("innerWidth").await?,tab.eval("innerHeight").await?],
        "dpr":tab.eval("devicePixelRatio").await?,
    }))
}

pub(super) async fn run_app_bar_badges(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    use super::material_time_input::resize;

    let light = chrome.page(960, 1844, 2.).await?;
    open_app_bar_badges(&light, url).await?;
    resize(&light, 960, 800).await?;
    step(
        APP_BAR_BADGE_STEPS[0],
        "App bar badges keep the real icon and one named owner per action",
    );
    let wide = app_bar_badge_profile(env, &light, "light", false).await?;

    let dark = chrome.page(960, 1844, 2.).await?;
    open_app_bar_badges(&dark, url).await?;
    for button in [
        "app-bar-badge-demo-theme",
        "app-bar-badge-demo-rtl",
        "app-bar-badge-demo-large",
    ] {
        visible_click(&dark, button).await?;
    }
    until(
        &dark,
        "s.dark && s.app_bar_badges.rtl && s.app_bar_badges.large_text",
    )
    .await?;
    resize(&dark, 320, 960).await?;
    step(
        APP_BAR_BADGE_STEPS[1],
        "320 dp dark RTL at 200% retains both badge actions and independent focus",
    );
    let compact = app_bar_badge_profile(env, &dark, "dark-rtl-200", true).await?;
    let errors = [light.errors(), dark.errors()];
    check!(
        errors.iter().all(|log| log.is_empty()),
        "no App bar Badge page errors"
    );
    env.write_json("browser-material-app-bar-badges.json", &json!({
        "browser":chrome.version,"steps":APP_BAR_BADGE_STEPS,"wide":wide,"compact":compact,"errors":errors,
    }))
}
