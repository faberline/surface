//! Browser proof for tracking widths, wraps, and grapheme selection.

use anyhow::{Context, Result};
use png::ColorType;
use serde_json::{json, Value};
use std::{fs::File, io::BufReader, path::PathBuf};

use super::material_time_input::{ax, ax_property, ax_tree, bounds, contains, resize};
use super::{focus, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M441", "M442"];

const SHOW: &str = "typography-letter-spacing-show";
const MODE: &str = "typography-letter-spacing-mode";
const BODY_ZERO: &str = "typography-letter-spacing-body-large-zero";
const BODY_TRACKED: &str = "typography-letter-spacing-body-large-tracked";
const DISPLAY_ZERO: &str = "typography-letter-spacing-display-large-zero";
const DISPLAY_TRACKED: &str = "typography-letter-spacing-display-large-tracked";
const WRAP_ZERO: &str = "typography-letter-spacing-wrap-zero";
const WRAP_TRACKED: &str = "typography-letter-spacing-wrap-tracked";
const EDITOR: &str = "typography-letter-spacing-editor";
const EDITOR_NAME: &str = "可編輯混合文字範例";
const EDITOR_VALUE: &str = "Office cafe\u{301} 繁體中文";
const STEM: &str = "material-typography-letter-spacing";

type Rect = [f64; 4];
type Rgb = [u8; 3];

struct Raster {
    bytes: Vec<u8>,
    line_size: usize,
    channels: usize,
    width: u32,
    height: u32,
    scale: f64,
    canvas: Rect,
}

#[derive(Clone, Copy)]
struct Extent {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
    pixels: usize,
}

impl Extent {
    fn width(self) -> usize {
        self.right - self.left + 1
    }

    fn height(self) -> usize {
        self.bottom - self.top + 1
    }
}

impl Raster {
    async fn read(tab: &Tab, path: PathBuf) -> Result<Self> {
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut bytes = vec![0; reader.output_buffer_size().context("PNG buffer size")?];
        let frame = reader.next_frame(&mut bytes)?;
        let channels = match frame.color_type {
            ColorType::Rgb => 3,
            ColorType::Rgba => 4,
            other => anyhow::bail!("unexpected PNG color type {other:?}"),
        };
        let width = tab
            .eval("innerWidth")
            .await?
            .as_f64()
            .context("Chrome viewport width")?;
        let scale = f64::from(frame.width) / width;
        Ok(Self {
            bytes,
            line_size: frame.line_size,
            channels,
            width: frame.width,
            height: frame.height,
            scale,
            canvas: tab.canvas_box().await?,
        })
    }

    fn pixel(&self, x: f64, y: f64) -> Result<Rgb> {
        let x = ((self.canvas[0] + x) * self.scale).round() as usize;
        let y = ((self.canvas[1] + y) * self.scale).round() as usize;
        check!(
            x < self.width as usize && y < self.height as usize,
            "sample inside PNG"
        );
        let offset = y * self.line_size + x * self.channels;
        Ok([
            self.bytes[offset],
            self.bytes[offset + 1],
            self.bytes[offset + 2],
        ])
    }

    fn ink_extent(&self, rect: Rect, color: Rgb) -> Result<Extent> {
        let [x, y, w, h] = rect;
        let px = |value: f64| ((self.canvas[0] + value) * self.scale).round() as usize;
        let py = |value: f64| ((self.canvas[1] + value) * self.scale).round() as usize;
        let (x1, x2, y1, y2) = (px(x), px(x + w), py(y), py(y + h));
        check!(
            x1 < x2 && y1 < y2 && x2 <= self.width as usize && y2 <= self.height as usize,
            "ink region stays inside the original PNG: {rect:?}"
        );
        let mut extent = None::<(usize, usize, usize, usize, usize)>;
        for row in y1..y2 {
            let start = row * self.line_size;
            for (column, pixel) in self.bytes
                [start + x1 * self.channels..start + x2 * self.channels]
                .chunks_exact(self.channels)
                .enumerate()
            {
                if (0..3).all(|i| pixel[i].abs_diff(color[i]) <= 8) {
                    let x = x1 + column;
                    extent = Some(match extent {
                        Some((left, top, right, bottom, count)) => (
                            left.min(x),
                            top.min(row),
                            right.max(x),
                            bottom.max(row),
                            count + 1,
                        ),
                        None => (x, row, x, row, 1),
                    });
                }
            }
        }
        let (left, top, right, bottom, pixels) = extent.context("no matching ink in PNG region")?;
        Ok(Extent {
            left,
            top,
            right,
            bottom,
            pixels,
        })
    }

    fn changed_pixels(&self, other: &Self, rect: Rect) -> Result<usize> {
        check_eq!(
            (self.width, self.height, self.channels),
            (other.width, other.height, other.channels),
            "paired editor captures have equal raster shape"
        );
        let [x, y, w, h] = rect;
        let px = |value: f64| ((self.canvas[0] + value) * self.scale).round() as usize;
        let py = |value: f64| ((self.canvas[1] + value) * self.scale).round() as usize;
        let (x1, x2, y1, y2) = (px(x), px(x + w), py(y), py(y + h));
        check!(
            x1 < x2 && y1 < y2 && x2 <= self.width as usize && y2 <= self.height as usize,
            "editor comparison region stays inside the original PNG: {rect:?}"
        );
        let mut changed = 0;
        for row in y1..y2 {
            let start = row * self.line_size;
            let left = start + x1 * self.channels;
            let right = start + x2 * self.channels;
            let a = &self.bytes[left..right];
            let b = &other.bytes[left..right];
            changed += a
                .chunks_exact(self.channels)
                .zip(b.chunks_exact(self.channels))
                .filter(|(a, b)| a != b)
                .count();
        }
        Ok(changed)
    }
}

fn dom_node(export: &Value, id: &str) -> Result<Value> {
    export["dom"]["nodes"]
        .as_array()
        .context("Gallery exported DOM nodes")?
        .iter()
        .find(|node| node["stable_id"] == id)
        .cloned()
        .with_context(|| format!("Gallery node {id}"))
}

fn foreground(node: &Value) -> Result<Rgb> {
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(node["style"]["foreground"].clone())
        .context("opaque text foreground")?;
    check_eq!(a, 255, "specimen ink is opaque");
    Ok([r, g, b])
}

fn spacing(node: &Value, expected: f64) -> Result<()> {
    let actual = node["style"]["letter_spacing"].as_f64().unwrap_or(0.);
    check_eq!(actual, expected, "node carries the intended tracking value");
    Ok(())
}

async fn capture(env: &Env, tab: &Tab, suffix: &str) -> Result<(String, Raster)> {
    tab.settle().await?;
    let filename = format!("{STEM}-{suffix}.png");
    let path = env.artifact(&filename);
    tab.screenshot(&path).await?;
    Ok((filename, Raster::read(tab, path).await?))
}

async fn open(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1400).await?;
    super::click(tab, "section-3").await?;
    until(tab, "s.section === 3").await?;
    super::click(tab, SHOW).await?;
    until(
        tab,
        "s.typography_letter_spacing.visible && !s.typography_letter_spacing.compact",
    )
    .await?;
    Ok(())
}

async fn wide(env: &Env, tab: &Tab) -> Result<Value> {
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    let samples = [
        ("body-zero", BODY_ZERO, 0.),
        ("body-tracked", BODY_TRACKED, 0.5),
        ("display-zero", DISPLAY_ZERO, 0.),
        ("display-tracked", DISPLAY_TRACKED, -0.2),
    ];
    let (capture, raster) = capture(env, tab, "wide-light").await?;
    let mut records = serde_json::Map::new();
    let mut extents = std::collections::BTreeMap::new();
    for (name, id, expected_spacing) in samples {
        let node = dom_node(&export, id)?;
        let text = node["text"].as_str().context("specimen text")?;
        let rect = bounds(tab, id).await?;
        let ink = raster.ink_extent(rect, foreground(&node)?)?;
        spacing(&node, expected_spacing)?;
        records.insert(
            name.to_owned(),
            json!({"id":id,"text":text,"bounds":rect,"letter_spacing":expected_spacing,
                "foreground":foreground(&node)?,"ink":{"left_px":ink.left,"top_px":ink.top,"right_px":ink.right,
                    "bottom_px":ink.bottom,"width_px":ink.width(),"height_px":ink.height(),
                    "pixels":ink.pixels}}),
        );
        extents.insert(name, ink);
    }
    check!(
        extents["body-tracked"].width() > extents["body-zero"].width() + 1,
        "+0.5 Body Large paint is wider than its matched unspaced text: {:?} vs {:?}",
        extents["body-tracked"].width(),
        extents["body-zero"].width()
    );
    check!(
        extents["display-tracked"].width() + 1 < extents["display-zero"].width(),
        "−0.2 Display Large paint is narrower than its matched unspaced text: {:?} vs {:?}",
        extents["display-tracked"].width(),
        extents["display-zero"].width()
    );
    Ok(
        json!({"capture":capture,"dpr":tab.eval("devicePixelRatio").await?,
        "samples":records,"body_wider":true,"display_narrower":true}),
    )
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    super::click(tab, MODE).await?;
    until(
        tab,
        "s.typography_letter_spacing.visible && s.typography_letter_spacing.compact &&
         s.typography_letter_spacing.text_scale === 2 && s.typography_letter_spacing.editor === 'Office café 繁體中文'",
    )
    .await?;
    resize(tab, 320, 1600).await?;
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    let page = dom_node(&export, "surface-page")?;
    let background: [u8; 4] = serde_json::from_value(page["style"]["background"].clone())?;
    check!(
        background[3] == 255 && background[..3].iter().all(|v| *v <= 40),
        "compact page has an opaque dark surface: {background:?}"
    );
    let zero_node = dom_node(&export, WRAP_ZERO)?;
    let ink_color = foreground(&zero_node)?;
    let luminance = |rgb: Rgb| -> f64 {
        let linear = |v: u8| {
            let c = f64::from(v) / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
    };
    let contrast = (luminance(ink_color) + 0.05)
        / (luminance([background[0], background[1], background[2]]) + 0.05);
    check!(
        contrast >= 4.5,
        "compact text has dark-surface contrast: {contrast}"
    );
    let tracked_node = dom_node(&export, WRAP_TRACKED)?;
    check_eq!(
        zero_node["text"].as_str(),
        Some("Spacing sets lines"),
        "zero wrap sample"
    );
    check_eq!(
        tracked_node["text"].as_str(),
        Some("Spacing sets lines"),
        "tracked wrap sample"
    );
    spacing(&zero_node, 0.)?;
    spacing(&tracked_node, 0.5)?;
    let zero_bounds = bounds(tab, WRAP_ZERO).await?;
    let tracked_bounds = bounds(tab, WRAP_TRACKED).await?;
    check!(
        contains([0., 0., 320., 1600.], zero_bounds)
            && contains([0., 0., 320., 1600.], tracked_bounds),
        "both wrap rows remain visible in the 320 dp compact viewport"
    );
    check_eq!(zero_bounds[2], 272., "zero wrap width");
    check_eq!(tracked_bounds[2], 272., "tracked wrap width");
    let (capture, raster) = capture(env, tab, "compact-dark-320-200").await?;
    let pixel = raster.pixel(2., 2.)?;
    check!(
        (0..3).all(|i| pixel[i].abs_diff(background[i]) <= 2),
        "original PNG paints the exported dark page surface: {pixel:?} vs {background:?}"
    );
    let zero_ink = raster.ink_extent(zero_bounds, ink_color)?;
    let tracked_ink = raster.ink_extent(tracked_bounds, foreground(&tracked_node)?)?;
    check!(
        tracked_ink.height() > zero_ink.height() + 2,
        "+1 scaled spacing unit wraps the same text to more painted rows: {} vs {} px",
        tracked_ink.height(),
        zero_ink.height()
    );

    super::click(tab, EDITOR).await?;
    focus(tab, EDITOR, "surface-text-input").await?;
    let before_name = format!("{STEM}-compact-editor-before-selection.png");
    let before_path = env.artifact(&before_name);
    tab.screenshot(&before_path).await?;
    let before = Raster::read(tab, before_path).await?;
    let editor_bounds = bounds(tab, EDITOR).await?;
    tab.press("Home").await?;
    for _ in 0..11 {
        tab.press("ArrowRight").await?;
    }
    tab.press("Shift+ArrowLeft").await?;
    tab.wait_for(&format!(
        "(() => {{ const e=document.getElementById('surface-text-input'); return e?.value === {} &&
         e.selectionStart === 10 && e.selectionEnd === 12 && e.selectionDirection === 'backward'; }})()",
        js(EDITOR_VALUE)
    ))
    .await?;
    let selection_state = tab
        .eval(&format!(
            r#"(() => {{ const e=document.getElementById('surface-text-input');
            const d=JSON.parse(window.gallery.export_dom()).text_inputs[{}];
            return {{value:e.value,web:[e.selectionStart,e.selectionEnd,e.selectionDirection],
                runtime:[d.selection_anchor,d.selection_cursor],focused:document.activeElement===e}}; }})()"#,
            js(EDITOR)
        ))
        .await?;
    check_eq!(
        selection_state["runtime"],
        json!([13, 10]),
        "Runtime byte offsets select the decomposed e-acute grapheme"
    );
    check_eq!(
        selection_state["focused"],
        true,
        "the named editor owns trusted keyboard input"
    );
    let tree = ax_tree(tab).await?;
    let textbox = ax(&tree, "textbox", EDITOR_NAME)?;
    check_eq!(
        ax_property(textbox, "focused"),
        Some(&json!(true)),
        "Chrome sees the focused named text input"
    );
    let selected_name = format!("{STEM}-compact-editor-selection.png");
    let selected_path = env.artifact(&selected_name);
    tab.screenshot(&selected_path).await?;
    let selected = Raster::read(tab, selected_path).await?;
    let visible_selection = before.changed_pixels(&selected, editor_bounds)?;
    check!(
        visible_selection > 8,
        "the trusted grapheme selection changes original editor pixels: {visible_selection}"
    );
    tab.press("ArrowRight").await?;
    tab.wait_for(
        "document.getElementById('surface-text-input')?.selectionStart === 12 &&
        document.getElementById('surface-text-input')?.selectionEnd === 12",
    )
    .await?;
    let caret_name = format!("{STEM}-compact-editor-caret.png");
    let caret_path = env.artifact(&caret_name);
    tab.screenshot(&caret_path).await?;
    let caret = Raster::read(tab, caret_path).await?;
    let visible_caret = selected.changed_pixels(&caret, editor_bounds)?;
    check!(
        visible_caret > 2,
        "trusted collapse visibly paints the tracked caret: {visible_caret}"
    );
    Ok(
        json!({"capture":capture,"background":background,"foreground":ink_color,"wrap":{"zero":{"bounds":zero_bounds,
        "ink_height_px":zero_ink.height(),"ink_pixels":zero_ink.pixels},
        "tracked":{"bounds":tracked_bounds,"ink_height_px":tracked_ink.height(),
        "ink_pixels":tracked_ink.pixels},"tracked_has_more_rows":true},
        "editor":{"id":EDITOR,"label":EDITOR_NAME,"value":EDITOR_VALUE,
        "utf16_selection":[10,12],"utf8_selection_bytes":[10,13],
        "runtime_selection":selection_state["runtime"],"chrome_ax":textbox,
        "selection_changed_pixels":visible_selection,"caret_changed_pixels":visible_caret,
        "captures":[before_name,selected_name,caret_name]}}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 1444, 2.).await?;
    open(&tab, url).await?;
    step(
        STEPS[0],
        "positive and negative tracking changes actual PNG ink extents",
    );
    let light = wide(env, &tab).await?;
    step(
        STEPS[1],
        "compact tracking wraps and keeps grapheme selection and caret visible",
    );
    let dark = compact(env, &tab).await?;
    env.write_json(
        "browser-material-typography-letter-spacing.json",
        &json!({"browser":chrome.version,"steps":STEPS,"light":light,"compact_dark":dark}),
    )?;
    Ok(())
}
