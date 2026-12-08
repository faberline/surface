//! Material toolbars through Chrome WebGPU and trusted keyboard, pointer, wheel and touch input.

use super::material_list_corners::{freeze, reduced_motion, tick};
use super::material_time_input::{ax, ax_tree};
use super::material_web_contrast::{contrast, media_scheme, CSS_WITNESS};
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::fs::File;
use std::io::BufReader;

const BAR: &str = "toolbar-demo-bar";
const LAYOUT: &str = "toolbar-demo-bar-layout";
const WORKSPACE: &str = "toolbar-demo-workspace";
const LEAD: &str = "toolbar-demo-lead";
const CORE: &str = "toolbar-demo-core";
const DISABLED: &str = "toolbar-demo-disabled";
const EXTRA: &str = "toolbar-demo-extra";
const OVERFLOW: &str = "toolbar-demo-overflow";
const MENU: &str = "toolbar-demo-overflow-menu";
const MENU_ACTION: &str = "toolbar-demo-overflow-action";
const FAB: &str = "toolbar-demo-action-fab";
const SCROLL: &str = "toolbar-demo-scroll";
const FIRST_ROW: &str = "toolbar-demo-row-0";
const BODY_ACTION: &str = "toolbar-demo-body-action";
const PREVIEW: &str = "toolbar-demo-preview";
const KEEP_VISIBLE: &str = "toolbar-demo-keep-visible";

type Rect = [f64; 4];

async fn toolbar(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["toolbar"].clone())
}

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.toolbar)")).await?;
    tab.settle().await
}

async fn select(tab: &Tab, id: &str, condition: &str) -> Result<()> {
    click(tab, id).await?;
    ready(tab, condition).await
}

async fn choice(tab: &Tab, property: &str, value: &str) -> Result<()> {
    select(
        tab,
        &format!("toolbar-demo-{value}"),
        &format!("d.{property} === {}", js(value)),
    )
    .await
}

async fn dom(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.export_dom()").await
}

fn projected(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

async fn model_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await
}

async fn focused(tab: &Tab, id: &str) -> Result<()> {
    model_focus(tab, id).await?;
    tab.wait_for(&format!("document.activeElement === {}", projected(id)))
        .await
}

async fn focus(tab: &Tab, id: &str) -> Result<()> {
    let element = projected(id);
    tab.wait_for(&format!("{element} !== null")).await?;
    tab.eval(&format!("{element}.focus()")).await?;
    focused(tab, id).await
}

async fn resize(tab: &Tab, width: u32, height: u32) -> Result<()> {
    tab.viewport(width, height + 44).await?;
    tab.wait_for(&format!(
        "(() => {{
            const v = JSON.parse(window.gallery.export_dom()).layout?.viewport;
            return v?.width === {width} && v?.height === {height}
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
        .context("four toolbar control bounds")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.75
}

fn contains([x, y, w, h]: Rect, [cx, cy, cw, ch]: Rect) -> bool {
    cx >= x - 0.75 && cy >= y - 0.75 && cx + cw <= x + w + 0.75 && cy + ch <= y + h + 0.75
}

fn same_rect(a: Rect, b: Rect) -> bool {
    a.into_iter().zip(b).all(|(a, b)| near(a, b))
}

async fn absent(tab: &Tab, id: &str) -> Result<()> {
    tab.wait_for(&format!(
        "window.gallery.control_bounds({}).length === 0",
        js(id)
    ))
    .await
}

struct Image {
    pixels: Vec<u8>,
    info: png::OutputInfo,
    channels: usize,
    scale: f64,
    canvas: Rect,
}

impl Image {
    async fn capture(env: &Env, tab: &Tab, label: &str) -> Result<Self> {
        tab.settle().await?;
        let path = env.artifact(&format!("material-toolbar-{label}.png"));
        tab.screenshot(&path).await?;
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size().context("PNG buffer size")?];
        let info = reader.next_frame(&mut pixels)?;
        let channels = match info.color_type {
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
            scale: f64::from(info.width) / width,
            info,
            canvas: tab.canvas_box().await?,
        })
    }

    fn pixel(&self, x: f64, y: f64) -> Result<[u8; 3]> {
        let x = ((x + self.canvas[0]) * self.scale).floor() as usize;
        let y = ((y + self.canvas[1]) * self.scale).floor() as usize;
        if x >= self.info.width as usize || y >= self.info.height as usize {
            bail!("toolbar probe is outside the screenshot");
        }
        let offset = y * self.info.line_size + x * self.channels;
        Ok(self.pixels[offset..offset + 3].try_into()?)
    }
}

fn color(value: &Value) -> Result<[u8; 3]> {
    let [r, g, b, _]: [u8; 4] =
        serde_json::from_value(value.clone()).context("toolbar color token")?;
    Ok([r, g, b])
}

fn similar(a: [u8; 3], b: [u8; 3]) -> bool {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum::<u16>()
        <= 8
}

async fn paint(env: &Env, tab: &Tab, tag: &str) -> Result<[u8; 3]> {
    let [x, y, w, _] = bounds(tab, BAR).await?;
    let expected = color(&toolbar(tab).await?["container"])?;
    let image = Image::capture(env, tab, tag).await?;
    let pixel = image.pixel(x + w / 2., y + 2.)?;
    check!(
        similar(pixel, expected),
        "WebGPU toolbar surface is {pixel:?}, expected {expected:?}"
    );
    Ok(pixel)
}

async fn surface_bounds(tab: &Tab, kind: &str) -> Result<Rect> {
    let bar = bounds(tab, BAR).await?;
    let layout = bounds(tab, LAYOUT).await?;
    let workspace = bounds(tab, WORKSPACE).await?;
    let [x, y, w, h] = workspace;
    check!(
        contains(workspace, layout) && contains(layout, bar),
        "toolbar fits its layout in the workspace"
    );
    let preferences = toolbar(tab).await?;
    if kind == "docked" {
        check!(
            near(bar[0], x) && near(bar[2], w),
            "docked toolbar spans the workspace"
        );
        check!(
            preferences["edge"] == "bottom" && near(bar[1] + bar[3], y + h),
            "docked toolbar is attached to the bottom edge"
        );
    } else if kind == "horizontal" {
        check!(
            bar[3] >= 64. && near(bar[0] + bar[2] / 2., x + w / 2.),
            "floating horizontal toolbar has 64 dp cross size and centered position"
        );
        let inset = if preferences["edge"] == "top" {
            bar[1] - y
        } else {
            y + h - bar[1] - bar[3]
        };
        check!(near(inset, 16.), "floating horizontal inset is {inset} dp");
    } else {
        check!(
            bar[2] >= 64. && near(bar[1] + bar[3] / 2., y + h / 2.),
            "floating vertical toolbar has 64 dp cross size and centered position"
        );
        let rtl = preferences["rtl"] == true;
        let right = (preferences["edge"] == "end") ^ rtl;
        let inset = if right {
            x + w - bar[0] - bar[2]
        } else {
            bar[0] - x
        };
        check!(
            near(inset, 24.),
            "logical edge maps to a 24 dp inset, got {inset}"
        );
    }
    Ok(bar)
}

async fn targets(tab: &Tab, bar: Rect, vertical: bool) -> Result<()> {
    let axis = usize::from(vertical);
    let model = toolbar(tab).await?;
    let rtl = model["rtl"] == true;
    let docked = model["kind"] == "docked";
    let mut previous: Option<Rect> = None;
    for id in [LEAD, CORE, DISABLED, EXTRA, OVERFLOW] {
        let target = bounds(tab, id).await?;
        check!(
            contains(bar, target) && target[2] >= 48. && target[3] >= 48.,
            "{id} keeps its 48 dp target inside the toolbar"
        );
        if let Some(before) = previous {
            let gap = if rtl && !vertical {
                before[axis] - target[axis] - target[axis + 2]
            } else {
                target[axis] - before[axis] - before[axis + 2]
            };
            let expected = if docked { 32. } else { 4. };
            check!(
                near(gap, expected),
                "{id} is {expected} dp from its neighbor, got {gap}"
            );
        }
        previous = Some(target);
    }
    Ok(())
}

async fn variants(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M63",
        "docked and floating toolbar layouts paint both Material palettes",
    );
    ready(
        tab,
        "d.kind === 'docked' && d.palette === 'standard' && d.edge === 'bottom' && !d.fab",
    )
    .await?;
    let mut result = Vec::new();
    for kind in ["docked", "horizontal", "vertical"] {
        choice(tab, "kind", kind).await?;
        choice(
            tab,
            "edge",
            if kind == "vertical" { "end" } else { "bottom" },
        )
        .await?;
        let mut colors = Vec::new();
        for palette in ["standard", "vibrant"] {
            choice(tab, "palette", palette).await?;
            let bar = surface_bounds(tab, kind).await?;
            targets(tab, bar, kind == "vertical").await?;
            let sample = paint(env, tab, &format!("{kind}-{palette}")).await?;
            colors.push(sample);
            result.push(json!({"kind":kind,"palette":palette,"bounds":bar,"surface":sample}));
        }
        check!(
            !similar(colors[0], colors[1]),
            "{kind} paints distinct toolbar palettes"
        );
        let tree = ax_tree(tab).await?;
        ax(&tree, "toolbar", "編輯工具列")?;
        if kind == "vertical" {
            check_eq!(
                tab.eval(&format!(
                    "{}?.getAttribute('aria-orientation')",
                    projected(BAR)
                ))
                .await?,
                json!("vertical"),
                "vertical toolbar exposes its axis"
            );
        }
        if kind == "docked" {
            absent(tab, "toolbar-demo-top").await?;
            continue;
        }
        let first_body = bounds(tab, SCROLL).await?;
        choice(
            tab,
            "edge",
            if kind == "vertical" { "start" } else { "top" },
        )
        .await?;
        surface_bounds(tab, kind).await?;
        if kind != "docked" {
            check!(
                same_rect(first_body, bounds(tab, SCROLL).await?),
                "floating placement preserves the body viewport"
            );
        }
    }
    Ok(json!(result))
}

async fn press_feedback(env: &Env, tab: &Tab) -> Result<()> {
    let [x, y, _, _] = bounds(tab, LEAD).await?;
    let [cx, cy, _, _] = tab.canvas_box().await?;
    focus(tab, EXTRA).await?;
    tab.mouse_move(cx + 3., cy + 3.).await?;
    reduced_motion(tab, false).await?;
    freeze(tab).await?;
    let rest = Image::capture(env, tab, "action-rest").await?;
    let background = rest.pixel(x + 12., y + 31.)?;
    let actions = toolbar(tab).await?["actions"].clone();
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":"mousePressed","button":"left","buttons":1,"clickCount":1,
               "x":cx+x+12.,"y":cy+y+31.}),
    )
    .await?;
    tab.settle().await?;
    tick(tab, 45).await?;
    let early = Image::capture(env, tab, "action-pressed-45").await?;
    check!(
        early.pixel(x + 12., y + 31.)? != background,
        "the contact point darkens in the first 45 ms"
    );
    check_eq!(
        early.pixel(x + 35., y + 31.)?,
        background,
        "the far side is still clear during early growth"
    );
    tick(tab, 320).await?;
    let held = Image::capture(env, tab, "action-pressed-320").await?;
    let pressed = held.pixel(x + 12., y + 31.)?;
    check!(
        pressed != background && held.pixel(x + 35., y + 31.)? == pressed,
        "the held wave now covers both sides of the face"
    );
    check_eq!(
        held.pixel(x + 0.5, y + 24.)?,
        background,
        "pressing the action leaves its exterior clear"
    );
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseMoved","buttons":1,"x":cx+3.,"y":cy+3.}),
    )
    .await?;
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseReleased","button":"left","buttons":0,
               "clickCount":1,"x":cx+3.,"y":cy+3.}),
    )
    .await?;
    tick(tab, 780).await?;
    check_eq!(
        toolbar(tab).await?["actions"],
        actions,
        "dragging off cancels activation"
    );
    let after = Image::capture(env, tab, "action-cancelled").await?;
    check_eq!(
        after.pixel(x + 12., y + 31.)?,
        background,
        "cancel restores the face"
    );

    click(tab, LEAD).await?;
    model_focus(tab, LEAD).await?;
    tab.mouse_move(cx + 3., cy + 3.).await?;
    tick(tab, 1180).await?;
    let pointer = Image::capture(env, tab, "action-pointer-away").await?;
    check_eq!(
        pointer.pixel(x + 0.5, y + 24.)?,
        background,
        "a pointer-focused toolbar action has no keyboard ring"
    );
    focus(tab, LEAD).await?;
    tick(tab, 1540).await?;
    let key = Image::capture(env, tab, "action-accessible-focus").await?;
    let outline = key.pixel(x - 0.5, y + 24.)?;
    check!(
        outline != background && outline == key.pixel(x + 1.5, y + 24.)?,
        "the accessible focus ring spans the outer 3 dp"
    );
    check!(
        key.pixel(x + 2.5, y + 24.)? == background
            && key.pixel(x + 3.5, y + 24.)? == background
            && key.pixel(x + 5.5, y + 24.)? == pressed,
        "a 2 dp gap separates the focus ring from the 10 percent focus layer"
    );
    Ok(())
}

async fn forced_actions(env: &Env, tab: &Tab) -> Result<()> {
    for scheme in ["light", "dark"] {
        media_scheme(tab, true, false, Some(scheme)).await?;
        contrast(tab, "forced").await?;
        until(
            tab,
            &format!("s.display_contrast.theme.is_dark === {}", scheme == "dark"),
        )
        .await?;
        let css = tab.eval(CSS_WITNESS).await?;
        let disabled = color(&css["disabled_text"]["rgba"])?;
        let selected = color(&css["selected_item"]["background"])?;
        for palette in ["standard", "vibrant"] {
            choice(tab, "palette", palette).await?;
            if toolbar(tab).await?["selected"] == false {
                focus(tab, CORE).await?;
                tab.press("Enter").await?;
                ready(tab, "d.selected").await?;
            }
            focus(tab, EXTRA).await?;
            let image = Image::capture(env, tab, &format!("forced-{scheme}-{palette}")).await?;
            let [x, y, w, h] = bounds(tab, DISABLED).await?;
            let mut exact = 0;
            for dx in -12..12 {
                for dy in -12..12 {
                    let pixel =
                        image.pixel(x + w / 2. + f64::from(dx), y + h / 2. + f64::from(dy))?;
                    if pixel == disabled {
                        exact += 1;
                    }
                }
            }
            check!(exact >= 8, "{scheme} {palette} disabled glyph uses host GrayText {disabled:?} ({exact} samples)");
            let [x, y, w, h] = bounds(tab, CORE).await?;
            check_eq!(
                image.pixel(x + w / 2., y + h / 2. + 14.)?,
                selected,
                "the checked toolbar action uses the host SelectedItem background"
            );
        }
    }
    Ok(())
}

async fn navigation(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M64",
        "arrow navigation mirrors horizontal RTL and skips the disabled action",
    );
    choice(tab, "kind", "horizontal").await?;
    choice(tab, "edge", "bottom").await?;
    choice(tab, "palette", "standard").await?;
    let mut paths = Vec::new();
    for (kind, rtl, forward, backward) in [
        ("horizontal", false, "ArrowRight", "ArrowLeft"),
        ("horizontal", true, "ArrowLeft", "ArrowRight"),
        ("vertical", true, "ArrowDown", "ArrowUp"),
    ] {
        choice(tab, "kind", kind).await?;
        choice(
            tab,
            "edge",
            if kind == "vertical" { "end" } else { "bottom" },
        )
        .await?;
        if toolbar(tab).await?["rtl"] != rtl {
            select(tab, "toolbar-demo-rtl", &format!("d.rtl === {rtl}")).await?;
        }
        let bar = surface_bounds(tab, kind).await?;
        targets(tab, bar, kind == "vertical").await?;
        tab.wait_for(&format!(
            "{}?.getAttribute('aria-disabled') === 'true'",
            projected(DISABLED)
        ))
        .await?;
        focus(tab, LEAD).await?;
        for id in [CORE, EXTRA, OVERFLOW, LEAD] {
            tab.press(forward).await?;
            focused(tab, id).await?;
        }
        tab.press(backward).await?;
        focused(tab, OVERFLOW).await?;
        tab.press("Home").await?;
        focused(tab, LEAD).await?;
        tab.press("End").await?;
        focused(tab, OVERFLOW).await?;
        let before = toolbar(tab).await?["actions"].clone();
        click(tab, DISABLED).await?;
        tab.settle().await?;
        check_eq!(
            toolbar(tab).await?["actions"],
            before,
            "disabled toolbar action ignores pointer input"
        );
        paths.push(json!({"kind":kind,"rtl":rtl,"next":forward,"previous":backward,"bounds":bar}));
    }
    focus(tab, CORE).await?;
    let initial = toolbar(tab).await?["selected"]
        .as_bool()
        .context("pin state")?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.selected === {}", !initial)).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-pressed') === '{}'",
        projected(CORE),
        !initial
    ))
    .await?;
    if initial {
        tab.press("Enter").await?;
        ready(tab, "d.selected").await?;
    }
    let [x, y, w, h] = bounds(tab, CORE).await?;
    focus(tab, EXTRA).await?;
    let image = Image::capture(env, tab, "selected").await?;
    let pixel = image.pixel(x + w / 2., y + h / 2. + 14.)?;
    let selected = color(&toolbar(tab).await?["selected_container"])?;
    check!(
        similar(pixel, selected),
        "selected button paints its token: {pixel:?}, expected {selected:?}"
    );
    focus(tab, CORE).await?;
    tab.press("Space").await?;
    ready(tab, "!d.selected").await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-pressed') === 'false'",
        projected(CORE)
    ))
    .await?;
    select(tab, "toolbar-demo-rtl", "!d.rtl").await?;
    Ok(json!({"paths":paths,"selected_surface":pixel}))
}

async fn open_menu(tab: &Tab) -> Result<()> {
    focus(tab, OVERFLOW).await?;
    tab.press("Enter").await?;
    ready(tab, "d.overflow_open").await?;
    let export = dom(tab).await?;
    check_eq!(
        find_node(&export, MENU)?["name"],
        json!("其他動作"),
        "overflow menu label"
    );
    check_eq!(
        find_node(&export, MENU_ACTION)?["name"],
        json!("重新整理"),
        "first overflow action label"
    );
    focused(tab, MENU_ACTION).await
}

async fn paired(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M65",
        "overflow restores focus and optional FAB has its own target and collapsed state",
    );
    choice(tab, "kind", "horizontal").await?;
    choice(tab, "edge", "bottom").await?;
    open_menu(tab).await?;
    Image::capture(env, tab, "overflow").await?;
    tab.press("Escape").await?;
    ready(tab, "!d.overflow_open").await?;
    focused(tab, OVERFLOW).await?;
    open_menu(tab).await?;
    let before = toolbar(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    tab.press("Enter").await?;
    ready(
        tab,
        &format!("!d.overflow_open && d.actions === {}", before + 1),
    )
    .await?;
    focused(tab, OVERFLOW).await?;
    select(tab, "toolbar-demo-fab", "d.fab").await?;
    let bar = bounds(tab, BAR).await?;
    let fab = bounds(tab, FAB).await?;
    check!(
        near(fab[2], 56.) && near(fab[3], 56.),
        "paired FAB is 56 dp"
    );
    check!(
        near(fab[0] - bar[0] - bar[2], 8.) && near(fab[1] + fab[3] / 2., bar[1] + bar[3] / 2.),
        "FAB attaches to the trailing side with an 8 dp gap"
    );
    focus(tab, LEAD).await?;
    for id in [CORE, EXTRA, OVERFLOW, FAB] {
        tab.press("Tab").await?;
        focused(tab, id).await?;
    }
    for id in [OVERFLOW, EXTRA, CORE, LEAD] {
        tab.press("Shift+Tab").await?;
        focused(tab, id).await?;
    }
    focus(tab, FAB).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.actions === {}", before + 2)).await?;
    Image::capture(env, tab, "fab-expanded").await?;

    select(tab, PREVIEW, "d.visibility === 'collapsed'").await?;
    absent(tab, BAR).await?;
    let collapsed_fab = bounds(tab, FAB).await?;
    check!(
        near(collapsed_fab[2], 56.) && near(collapsed_fab[3], 56.),
        "paired collapse keeps only the FAB"
    );
    Image::capture(env, tab, "fab-collapsed").await?;
    select(tab, PREVIEW, "d.visibility === 'hidden'").await?;
    absent(tab, FAB).await?;
    select(tab, PREVIEW, "d.visibility === 'expanded'").await?;
    bounds(tab, BAR).await?;
    select(tab, "toolbar-demo-fab", "!d.fab").await?;
    absent(tab, FAB).await?;
    Ok(json!({"bar":bar,"fab":fab,"collapsed_fab":collapsed_fab}))
}

async fn wheel(tab: &Tab, dy: f64) -> Result<()> {
    let pane = point(tab, SCROLL).await?;
    tab.mouse_move(pane.x, pane.y).await?;
    // CDP wheel sends physical units at the emulated device scale.
    let scale = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("device scale")?;
    tab.wheel(0., dy * scale).await?;
    tab.settle().await
}

async fn reveal_body_control(tab: &Tab, id: &str) -> Result<()> {
    let control = bounds(tab, id).await?;
    let clip = bounds(tab, SCROLL).await?;
    if !contains(clip, control) {
        let control_center = control[1] + control[3] / 2.;
        let clip_center = clip[1] + clip[3] / 2.;
        wheel(tab, control_center - clip_center).await?;
    }
    check!(
        contains(bounds(tab, SCROLL).await?, bounds(tab, id).await?),
        "scrolling in the compact page reveals {id}"
    );
    Ok(())
}

async fn row_offset(tab: &Tab) -> Result<f64> {
    Ok(bounds(tab, FIRST_ROW).await?[1] - bounds(tab, SCROLL).await?[1])
}

async fn expect_offset(tab: &Tab, start: f64, offset: f64) -> Result<()> {
    ready(
        tab,
        &format!("Math.abs(d.scrolled_offset - {offset}) < 0.75"),
    )
    .await?;
    let model = dom(tab).await?;
    let y = find_node(&model, SCROLL)?["style"]["scroll_y"]
        .as_f64()
        .context("DOM scroll offset")?;
    check!(
        near(y, offset) && near(start - row_offset(tab).await?, offset),
        "toolbar leaves the complete {offset} dp motion to the rendered body"
    );
    Ok(())
}

async fn visibility(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M66",
        "real wheel travels 40 dp before hiding or collapsing; focus keeps actions visible",
    );
    choice(tab, "kind", "horizontal").await?;
    choice(tab, "edge", "bottom").await?;
    wheel(tab, -900.).await?;
    choice(tab, "behavior", "hide-on-scroll").await?;
    if toolbar(tab).await?["keep_visible"] == true {
        select(tab, KEEP_VISIBLE, "!d.keep_visible").await?;
    }
    ready(tab, "d.visibility === 'expanded'").await?;
    let start = row_offset(tab).await?;
    wheel(tab, 24.).await?;
    expect_offset(tab, start, 24.).await?;
    ready(tab, "d.visibility === 'expanded'").await?;
    wheel(tab, 15.).await?;
    expect_offset(tab, start, 39.).await?;
    ready(tab, "d.visibility === 'expanded'").await?;
    wheel(tab, 1.).await?;
    expect_offset(tab, start, 40.).await?;
    ready(tab, "d.visibility === 'hidden'").await?;
    absent(tab, BAR).await?;
    Image::capture(env, tab, "wheel-hidden").await?;
    wheel(tab, -1.).await?;
    expect_offset(tab, start, 39.).await?;
    ready(tab, "d.visibility === 'expanded'").await?;
    bounds(tab, BAR).await?;
    Image::capture(env, tab, "wheel-restored").await?;

    wheel(tab, -900.).await?;
    choice(tab, "behavior", "collapse-on-scroll").await?;
    let start = row_offset(tab).await?;
    wheel(tab, 48.).await?;
    expect_offset(tab, start, 48.).await?;
    ready(tab, "d.visibility === 'collapsed'").await?;
    for id in [LEAD, DISABLED, EXTRA, OVERFLOW] {
        absent(tab, id).await?;
    }
    let collapsed = bounds(tab, BAR).await?;
    check!(
        contains(collapsed, bounds(tab, CORE).await?),
        "the unpaired collapsed toolbar keeps its core action"
    );
    Image::capture(env, tab, "wheel-collapsed").await?;
    wheel(tab, -1.).await?;
    expect_offset(tab, start, 47.).await?;
    ready(tab, "d.visibility === 'expanded'").await?;

    wheel(tab, -900.).await?;
    choice(tab, "behavior", "hide-on-scroll").await?;
    focus(tab, CORE).await?;
    let start = row_offset(tab).await?;
    wheel(tab, 80.).await?;
    expect_offset(tab, start, 80.).await?;
    ready(tab, "d.visibility === 'expanded'").await?;
    focused(tab, CORE).await?;
    wheel(tab, -900.).await?;
    select(tab, KEEP_VISIBLE, "d.keep_visible").await?;
    wheel(tab, 80.).await?;
    expect_offset(tab, start, 80.).await?;
    ready(tab, "d.visibility === 'expanded'").await?;
    bounds(tab, BAR).await?;
    wheel(tab, -900.).await?;
    select(tab, KEEP_VISIBLE, "!d.keep_visible").await?;
    choice(tab, "behavior", "pinned").await?;
    Ok(
        json!({"hide_offsets":[24,39,40,39],"collapse_offsets":[48,47],"collapsed":collapsed,
        "focused_scroll":80,"explicit_keep_visible_scroll":80}),
    )
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M67",
        "320 dp dark RTL keeps 200% controls and toolbar actions inside the viewport",
    );
    choice(tab, "kind", "vertical").await?;
    choice(tab, "edge", "end").await?;
    choice(tab, "palette", "vibrant").await?;
    select(tab, "toolbar-demo-rtl", "d.rtl").await?;
    select(tab, "toolbar-demo-scale", "d.text_scale === 2").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    resize(tab, 320, 580).await?;
    let bar = surface_bounds(tab, "vertical").await?;
    targets(tab, bar, true).await?;
    let body_viewport = bounds(tab, SCROLL).await?;
    check!(
        bar[0] + bar[2] <= body_viewport[0] - 7.25,
        "compact settings and content clear the RTL floating toolbar"
    );
    let sample = paint(env, tab, "compact-dark-rtl").await?;
    let export = dom(tab).await?;
    check_eq!(
        find_node(&export, CORE)?["name"],
        json!("釘選"),
        "scaled compact core name"
    );
    check_eq!(
        find_node(&export, DISABLED)?["name"],
        json!("尚未開放"),
        "scaled compact disabled name"
    );
    open_menu(tab).await?;
    let view = bounds(tab, MENU).await?;
    let viewport = tab.canvas_box().await?;
    check!(
        contains([0., 0., viewport[2], viewport[3]], view),
        "scaled overflow fits the canvas"
    );
    check!(
        contains(view, bounds(tab, MENU_ACTION).await?),
        "scaled menu action stays inside its menu"
    );
    Image::capture(env, tab, "compact-dark-overflow").await?;
    tab.press("Escape").await?;
    ready(tab, "!d.overflow_open").await?;
    focused(tab, OVERFLOW).await?;
    reveal_body_control(tab, BODY_ACTION).await?;
    let before = toolbar(tab).await?["body_actions"]
        .as_u64()
        .context("body action count")?;
    focus(tab, BODY_ACTION).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.body_actions === {}", before + 1)).await?;
    Image::capture(env, tab, "compact-dark-scrolled").await?;
    Ok(
        json!({"bar":bar,"body_viewport":body_viewport,"overflow":view,
        "surface":sample,"body_actions":before+1}),
    )
}

async fn compact_pair(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M68",
        "320 dp horizontal toolbar and FAB fit inside the margins at 200% RTL",
    );
    reveal_body_control(tab, "toolbar-demo-horizontal").await?;
    choice(tab, "kind", "horizontal").await?;
    reveal_body_control(tab, "toolbar-demo-fab").await?;
    select(tab, "toolbar-demo-fab", "d.fab").await?;
    let [x, y, width, height] = bounds(tab, WORKSPACE).await?;
    let layout = bounds(tab, LAYOUT).await?;
    check!(
        contains([x + 16., y + 16., width - 32., height - 32.], layout)
            && near(layout[1] + layout[3], y + height - 16.),
        "compact toolbar and FAB stay inside the floating margins"
    );
    let bar = bounds(tab, BAR).await?;
    let fab = bounds(tab, FAB).await?;
    check!(
        contains(layout, bar) && contains(layout, fab) && near(fab[2], 56.) && near(fab[3], 56.),
        "compact floating layout contains a full 56 dp FAB"
    );
    let inline_gap = (bar[0] - fab[0] - fab[2]).max(fab[0] - bar[0] - bar[2]);
    check!(
        near(inline_gap, 8.) && near(bar[1] + bar[3] / 2., fab[1] + fab[3] / 2.),
        "compact toolbar and its paired FAB share a row with an 8 dp gap"
    );
    check!(near(bar[3], 64.), "the compact toolbar keeps a single row");
    for id in [LEAD, CORE, DISABLED, OVERFLOW] {
        let target = bounds(tab, id).await?;
        check!(
            contains(bar, target)
                && near(target[1] + target[3] / 2., bar[1] + bar[3] / 2.)
                && target[2] >= 48.
                && target[3] >= 48.,
            "{id} has a complete target in the compact row"
        );
    }
    absent(tab, EXTRA).await?;
    focus(tab, OVERFLOW).await?;
    tab.press("Enter").await?;
    ready(tab, "d.overflow_open").await?;
    let moved = "toolbar-demo-overflow-share";
    focus(tab, moved).await?;
    let actions = toolbar(tab).await?["actions"]
        .as_u64()
        .context("compact share count")?;
    tab.press("Enter").await?;
    ready(
        tab,
        &format!("!d.overflow_open && d.actions === {}", actions + 1),
    )
    .await?;
    focused(tab, OVERFLOW).await?;
    let body = bounds(tab, SCROLL).await?;
    check!(
        body[1] + body[3] <= layout[1] - 7.25,
        "paired toolbar clears the compact body"
    );
    let before = toolbar(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    focus(tab, FAB).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.actions === {}", before + 1)).await?;
    Image::capture(env, tab, "compact-dark-horizontal-fab").await?;
    reveal_body_control(tab, "toolbar-demo-vertical").await?;
    choice(tab, "kind", "vertical").await?;
    resize(tab, 320, 240).await?;
    for id in [CORE, OVERFLOW, FAB] {
        let target = bounds(tab, id).await?;
        check!(
            contains([0., 0., 320., 240.], target) && target[2] >= 48. && target[3] >= 48.,
            "{id} is fully visible in the short vertical layout"
        );
    }
    for id in [LEAD, EXTRA, DISABLED] {
        absent(tab, id).await?;
    }
    open_menu(tab).await?;
    for id in [
        "toolbar-demo-overflow-back",
        "toolbar-demo-overflow-share",
        "toolbar-demo-overflow-disabled",
    ] {
        check!(
            contains([0., 0., 320., 240.], bounds(tab, id).await?),
            "{id} is reachable inside short-screen overflow"
        );
    }
    tab.press("Escape").await?;
    focused(tab, OVERFLOW).await?;
    Ok(json!({"bar":bar,"fab":fab,"layout":layout,"body_viewport":body}))
}

async fn touch(tab: &Tab, phase: &str, point: Option<(f64, f64)>) -> Result<()> {
    let touches = point
        .map(|(x, y)| json!([{"id":1,"x":x,"y":y}]))
        .unwrap_or_else(|| json!([]));
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":phase,"touchPoints":touches}),
    )
    .await?;
    Ok(())
}

async fn touch_mode(tab: &Tab, enabled: bool) -> Result<()> {
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":enabled,"maxTouchPoints":1}),
    )
    .await?;
    Ok(())
}

async fn motion_trace(tab: &Tab) -> Result<()> {
    tab.eval(
        r#"(() => {
        window.toolbarTouchTrace = [];
        for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
            document.addEventListener(kind, e => {
                if (e.target?.id === 'surface') window.toolbarTouchTrace.push({
                    kind, device:e.pointerType, trusted:e.isTrusted
                });
            }, {capture:true,passive:true});
        }
    })()"#,
    )
    .await?;
    Ok(())
}

async fn body_offset(tab: &Tab) -> Result<f64> {
    find_node(&dom(tab).await?, SCROLL)?["style"]["scroll_y"]
        .as_f64()
        .context("exported DOM body scroll offset")
}

async fn touch_motion(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M478",
        "trusted body touch crosses the hide threshold, clips the live bar, and restores on cancel",
    );
    resize(tab, 960, 760).await?;
    choice(tab, "kind", "horizontal").await?;
    choice(tab, "edge", "bottom").await?;
    choice(tab, "behavior", "hide-on-scroll").await?;
    if toolbar(tab).await?["keep_visible"] == true {
        select(tab, KEEP_VISIBLE, "!d.keep_visible").await?;
    }
    wheel(tab, -900.).await?;
    ready(
        tab,
        "d.visibility === 'expanded' && d.scrolled_offset === 0",
    )
    .await?;
    focus(tab, BODY_ACTION).await?;
    motion_trace(tab).await?;
    touch_mode(tab, true).await?;

    let scroll = point(tab, SCROLL).await?;
    let clip = scroll.b;
    let start = (
        scroll.canvas[0] + clip[0] + clip[2] / 2.,
        scroll.canvas[1] + clip[1] + clip[3] * 0.72,
    );
    let initial = toolbar(tab).await?;
    let initial_bar = bounds(tab, BAR).await?;
    let probe = [initial_bar[0] + initial_bar[2] / 2., initial_bar[1] + 8.];
    let initial_image = Image::capture(env, tab, "touch-motion-full").await?;
    let initial_pixel = initial_image.pixel(probe[0], probe[1])?;
    let initial_offset = body_offset(tab).await?;
    super::material_list_corners::freeze(tab).await?;
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start.0, start.1 - 39.))).await?;
    until(tab, "s.toolbar.touch_active && s.toolbar.scrolled_offset === 39 && s.toolbar.visibility === 'expanded'").await?;
    check!(
        near(body_offset(tab).await?, initial_offset + 39.),
        "39 dp trusted touch scroll stays below the 40 dp hide threshold"
    );
    touch(tab, "touchMove", Some((start.0, start.1 - 41.))).await?;
    until(tab, "s.toolbar.touch_active && s.toolbar.scrolled_offset === 41 && s.toolbar.visibility === 'hidden'").await?;
    check!(
        near(body_offset(tab).await?, initial_offset + 41.),
        "the DOM body records the same 41 dp touch movement"
    );
    touch(tab, "touchMove", Some((start.0, start.1 - 72.))).await?;
    until(
        tab,
        "s.toolbar.touch_active && s.toolbar.scrolled_offset === 72",
    )
    .await?;
    super::material_list_corners::tick(tab, 52).await?;
    let midway = toolbar(tab).await?;
    let progress = midway["slide_progress"]
        .as_f64()
        .context("toolbar slide progress")?;
    check!(
        progress > 0.1 && progress < 0.9,
        "the frozen clock holds an in-flight toolbar clip at progress {progress}"
    );
    let clip_bounds = bounds(tab, "toolbar-demo-bar-visibility").await?;
    check!(
        clip_bounds[3] < initial_bar[3] && clip_bounds[1] > probe[1],
        "the lower-edge clip moves below the original top of the toolbar"
    );
    let partial_image = Image::capture(env, tab, "touch-motion-partial").await?;
    let partial_pixel = partial_image.pixel(probe[0], probe[1])?;
    let bar_color = color(&initial["container"])?;
    check!(
        similar(initial_pixel, bar_color) && !similar(partial_pixel, initial_pixel),
        "the partial visibility wrapper clips the WebGPU toolbar pixel"
    );
    let action = projected(CORE);
    let unavailable = tab.eval(&format!(
        "(() => {{const action={action}; return !action || (action.tabIndex < 0 && action.getAttribute('data-surface-action') === null);}})()"
    )).await?;
    check!(
        unavailable == true,
        "a clipped toolbar action leaves browser focus and activation"
    );
    touch(tab, "touchMove", Some((start.0, start.1 - 39.))).await?;
    until(tab, "s.toolbar.touch_active && s.toolbar.scrolled_offset === 39 && s.toolbar.visibility === 'expanded'").await?;
    super::material_list_corners::tick(tab, 116).await?;
    let reversed = toolbar(tab).await?;
    check!(
        reversed["slide_progress"]
            .as_f64()
            .context("reversed slide progress")?
            > progress,
        "reversing the active touch restores the toolbar before release"
    );
    touch(tab, "touchCancel", None).await?;
    until(
        tab,
        "!s.toolbar.touch_active && s.toolbar.visibility === 'expanded' && s.toolbar.scrolled_offset === 0",
    )
    .await?;
    check!(
        near(body_offset(tab).await?, initial_offset),
        "touch cancellation restores the prior body offset"
    );
    let canceled_offset = body_offset(tab).await?;
    bounds(tab, BAR).await?;
    let cancel_trace = tab.eval("window.toolbarTouchTrace").await?;
    let events = cancel_trace.as_array().context("toolbar touch trace")?;
    for kind in ["pointerdown", "pointermove", "pointercancel"] {
        check!(
            events.iter().any(|event| {
                event["kind"] == kind && event["device"] == "touch" && event["trusted"] == true
            }),
            "Chrome delivered trusted touch {kind}"
        );
    }

    // Complete a separate touch after cancellation and check stable absence.
    super::material_list_corners::freeze(tab).await?;
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start.0, start.1 - 72.))).await?;
    until(tab, "s.toolbar.touch_active && s.toolbar.scrolled_offset === 72 && s.toolbar.visibility === 'hidden'").await?;
    super::material_list_corners::tick(tab, 300).await?;
    touch(tab, "touchEnd", None).await?;
    super::material_list_corners::tick(tab, 500).await?;
    until(
        tab,
        "!s.toolbar.touch_active && s.toolbar.slide_progress === 0",
    )
    .await?;
    tab.settle().await?;
    absent(tab, BAR).await?;
    absent(tab, FAB).await?;
    let trace = tab.eval("window.toolbarTouchTrace").await?;
    touch_mode(tab, false).await?;
    Ok(
        json!({"start":start,"initial_bar":initial_bar,"clip":clip_bounds,"probe":probe,
        "progress":progress,"initial_pixel":initial_pixel,"partial_pixel":partial_pixel,"bar_color":bar_color,
        "cancel_body_offset":canceled_offset,"release_body_offset":body_offset(tab).await?,"trusted_trace":trace}),
    )
}

async fn compact_reduced_motion(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    step(
        "M479",
        "compact dark RTL toolbar snaps to hidden and keeps clipped actions inert",
    );
    let page = chrome.page(960, 804, 2.).await?;
    let tab = &page;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "toolbar-demo-show").await?;
    choice(tab, "kind", "vertical").await?;
    choice(tab, "edge", "end").await?;
    if toolbar(tab).await?["rtl"] != true {
        select(tab, "toolbar-demo-rtl", "d.rtl").await?;
    }
    if toolbar(tab).await?["text_scale"].as_f64() != Some(2.) {
        select(tab, "toolbar-demo-scale", "d.text_scale === 2").await?;
    }
    if toolbar(tab).await?["palette"] != "vibrant" {
        choice(tab, "palette", "vibrant").await?;
    }
    if state(tab).await?["dark"] != true {
        click(tab, "theme").await?;
        until(tab, "s.dark").await?;
    }
    choice(tab, "behavior", "hide-on-scroll").await?;
    resize(tab, 320, 580).await?;
    if toolbar(tab).await?["keep_visible"] == true {
        select(tab, KEEP_VISIBLE, "!d.keep_visible").await?;
    }
    wheel(tab, -900.).await?;
    ready(
        tab,
        "d.visibility === 'expanded' && d.slide_progress === 1 && d.scrolled_offset === 0",
    )
    .await?;
    let workspace = bounds(tab, WORKSPACE).await?;
    let bar = surface_bounds(tab, "vertical").await?;
    check!(
        near(bar[0], workspace[0] + 24.),
        "RTL maps the end toolbar to the physical left edge in the compact viewport"
    );
    targets(tab, bar, true).await?;
    focus(tab, "toolbar-demo-back").await?;
    let start_offset = body_offset(tab).await?;
    let scroll = point(tab, SCROLL).await?;
    let start = (
        scroll.canvas[0] + scroll.b[0] + scroll.b[2] / 2.,
        scroll.canvas[1] + scroll.b[1] + scroll.b[3] * 0.72,
    );
    let core = bounds(tab, CORE).await?;
    let before_actions = toolbar(tab).await?["actions"].clone();
    motion_trace(tab).await?;
    touch_mode(tab, true).await?;
    super::material_list_corners::reduced_motion(tab, true).await?;
    super::material_list_corners::freeze(tab).await?;
    touch(tab, "touchStart", Some(start)).await?;
    touch(tab, "touchMove", Some((start.0, start.1 - 64.))).await?;
    until(tab, "s.toolbar.touch_active && s.toolbar.visibility === 'hidden' && s.toolbar.slide_progress === 0").await?;
    let hidden_offset = body_offset(tab).await?;
    super::material_list_corners::tick(tab, 300).await?;
    check_eq!(
        toolbar(tab).await?["slide_progress"].as_f64(),
        Some(0.),
        "Reduce Motion snaps the active toolbar transition to hidden"
    );
    touch(tab, "touchEnd", None).await?;
    let [cx, cy, cw, ch] = core;
    tab.click(
        scroll.canvas[0] + cx + cw / 2.,
        scroll.canvas[1] + cy + ch / 2.,
    )
    .await?;
    check_eq!(
        toolbar(tab).await?["actions"],
        before_actions,
        "a fully clipped RTL action cannot activate"
    );
    until(
        tab,
        "!s.toolbar.touch_active && s.toolbar.slide_progress === 0",
    )
    .await?;
    absent(tab, BAR).await?;
    absent(tab, FAB).await?;
    check!(
        near(hidden_offset, start_offset + 64.),
        "compact browser DOM and inspector report the same 64 dp body scroll"
    );
    check!(
        near(
            toolbar(tab).await?["scrolled_offset"]
                .as_f64()
                .context("inspector body scroll")?,
            hidden_offset
        ),
        "the Gallery inspector agrees with the exported DOM scroll offset"
    );
    let clip = bounds(tab, "toolbar-demo-bar-visibility").await?;
    let screenshot = Image::capture(env, tab, "compact-rtl-reduced-hidden").await?;
    super::material_list_corners::reduced_motion(tab, false).await?;
    touch_mode(tab, false).await?;
    Ok(
        json!({"viewport":[320,580],"workspace":workspace,"bar_before":bar,
        "core_before":core,"hidden_offset":hidden_offset,"clip":clip,
        "hidden_pixel_probe":screenshot.pixel(core[0]+core[2]/2.,core[1]+core[3]/2.)?}),
    )
}

async fn collapse_motion(env: &Env, chrome: &Chrome, url: &str) -> Result<Value> {
    step(
        "M480",
        "touch scroll visibly collapses actions while the paired FAB stays focused and live",
    );
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    resize(&tab, 960, 760).await?;
    click(&tab, "section-1").await?;
    until(&tab, "s.section === 1").await?;
    click(&tab, "toolbar-demo-show").await?;
    choice(&tab, "kind", "horizontal").await?;
    choice(&tab, "edge", "bottom").await?;
    choice(&tab, "behavior", "collapse-on-scroll").await?;
    select(&tab, "toolbar-demo-fab", "d.fab").await?;
    if toolbar(&tab).await?["keep_visible"] == true {
        select(&tab, KEEP_VISIBLE, "!d.keep_visible").await?;
    }
    reveal_body_control(&tab, BODY_ACTION).await?;
    wheel(&tab, -900.).await?;
    ready(
        &tab,
        "d.visibility === 'expanded' && d.scrolled_offset === 0",
    )
    .await?;
    focus(&tab, BODY_ACTION).await?;
    let expanded = bounds(&tab, BAR).await?;
    let expanded_clip = bounds(&tab, "toolbar-demo-bar-visibility").await?;
    let fab = bounds(&tab, FAB).await?;
    let full_image = Image::capture(env, &tab, "touch-collapse-full").await?;
    let bar_color = color(&toolbar(&tab).await?["container"])?;
    touch_mode(&tab, true).await?;
    motion_trace(&tab).await?;
    super::material_list_corners::freeze(&tab).await?;
    let body = point(&tab, SCROLL).await?;
    let start = (
        body.canvas[0] + body.b[0] + body.b[2] / 2.,
        body.canvas[1] + body.b[1] + body.b[3] * 0.72,
    );
    touch(&tab, "touchStart", Some(start)).await?;
    touch(&tab, "touchMove", Some((start.0, start.1 - 80.))).await?;
    until(
        &tab,
        "s.toolbar.touch_active && s.toolbar.visibility === 'collapsed'",
    )
    .await?;
    touch(&tab, "touchEnd", None).await?;
    super::material_list_corners::tick(&tab, 52).await?;
    let held = toolbar(&tab).await?;
    let progress = held["expansion_progress"]
        .as_f64()
        .context("toolbar expansion progress")?;
    check!(
        progress > 0.1 && progress < 0.9,
        "the collapsed toolbar holds a live intermediate expansion value {progress}"
    );
    focus(&tab, FAB).await?;
    let partial = bounds(&tab, "toolbar-demo-bar-visibility").await?;
    check!(
        !same_rect(expanded_clip, partial),
        "the browser reports a changed toolbar visibility clip during collapse"
    );
    let removed_width = partial[0].min(expanded[0] + expanded[2]) - expanded[0];
    check!(
        removed_width > 24.,
        "the partial toolbar leaves a measurable gap inside its former leading edge"
    );
    let sample = [
        expanded[0] + removed_width / 2.,
        expanded[1] + expanded[3] / 2.,
    ];
    let outside = [expanded[0] - 12., sample[1]];
    let full_pixel = full_image.pixel(sample[0], sample[1])?;
    check!(
        similar(full_pixel, bar_color),
        "the removed part starts inside the toolbar surface"
    );
    focused(&tab, FAB).await?;
    let fab_mid = bounds(&tab, FAB).await?;
    check!(
        near(fab_mid[2], fab[2]) && near(fab_mid[3], fab[3]),
        "the FAB keeps its full two-axis size during collapse"
    );
    let partial_image = Image::capture(env, &tab, "touch-collapse-partial").await?;
    let partial_pixel = partial_image.pixel(sample[0], sample[1])?;
    let outside_pixel = partial_image.pixel(outside[0], outside[1])?;
    check!(
        similar(partial_pixel, outside_pixel) && !similar(partial_pixel, full_pixel),
        "the removed part paints the background from the same scrolled frame"
    );
    let before_action = toolbar(&tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    tab.press("Enter").await?;
    ready(&tab, &format!("d.actions === {}", before_action + 1)).await?;
    focused(&tab, FAB).await?;
    check!(
        near(bounds(&tab, FAB).await?[2], fab[2]) && near(bounds(&tab, FAB).await?[3], fab[3]),
        "the paired FAB keeps its full two-axis size during collapse"
    );
    super::material_list_corners::tick(&tab, 500).await?;
    until(
        &tab,
        "!s.toolbar.touch_active && s.toolbar.expansion_progress === 0",
    )
    .await?;
    absent(&tab, BAR).await?;
    for id in [LEAD, CORE, DISABLED, EXTRA, OVERFLOW] {
        absent(&tab, id).await?;
    }
    check!(
        near(bounds(&tab, FAB).await?[2], fab[2]) && near(bounds(&tab, FAB).await?[3], fab[3]),
        "the FAB is the only toolbar action at the collapsed endpoint"
    );
    let trace = tab.eval("window.toolbarTouchTrace").await?;
    touch_mode(&tab, false).await?;
    Ok(
        json!({"expanded":expanded,"expanded_clip":expanded_clip,"partial_clip":partial,
        "fab":fab,"fab_mid":fab_mid,"progress":progress,"sample":sample,"outside":outside,
        "full_pixel":full_pixel,"partial_pixel":partial_pixel,"outside_pixel":outside_pixel,
        "focus_after_action":FAB,
        "trusted_trace":trace}),
    )
}

async fn open_wide_toolbar(tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "toolbar-demo-show").await?;
    until(
        tab,
        "window.gallery.control_bounds('toolbar-demo-bar').length === 4",
    )
    .await?;
    tab.settle().await
}

async fn journey(env: &Env, chrome: &Chrome, tab: &Tab, url: &str) -> Result<()> {
    open_wide_toolbar(tab).await?;
    let variants = variants(env, tab).await?;
    let navigation = navigation(env, tab).await?;
    let paired = paired(env, tab).await?;
    let visibility = visibility(env, tab).await?;
    let compact = compact(env, tab).await?;
    let compact_pair = compact_pair(env, tab).await?;

    // Finish animation checks before a new page backgrounds the main tab.
    {
        let feedback = chrome.page(960, 804, 2.).await?;
        feedback.goto(url).await?;
        open_wide_toolbar(&feedback).await?;
        choice(&feedback, "kind", "horizontal").await?;
        press_feedback(env, &feedback).await?;
    }
    let colors = chrome.page(960, 804, 2.).await?;
    colors.goto(url).await?;
    open_wide_toolbar(&colors).await?;
    forced_actions(env, &colors).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "toolbar page errors: {errors:?}");
    env.write_json(
        "browser-material-toolbar.json",
        &json!({
            "browser":chrome.version,"variants":variants,"navigation":navigation,
            "paired":paired,"visibility":visibility,"compact":compact,"compact_pair":compact_pair,
            "errors":errors
        }),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, &tab, url).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-toolbar-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-toolbar-failure.png"))
            .await;
    }
    result
}

pub(super) async fn run_touch_motion(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    open_wide_toolbar(&tab).await?;
    let touch = touch_motion(env, &tab).await?;
    let reduced = compact_reduced_motion(env, chrome, url).await?;
    let collapse = collapse_motion(env, chrome, url).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "toolbar motion page errors: {errors:?}");
    env.write_json(
        "browser-material-toolbar-motion.json",
        &json!({
            "browser": chrome.version,
            "touch_motion": touch,
            "reduced_motion": reduced,
            "collapse_motion": collapse,
            "errors": errors,
        }),
    )
}
