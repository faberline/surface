//! Material app bars through Chromium WebGPU paint, wheel and keyboard input.

use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

const BAR: &str = "app-bar-demo-bar";
const TITLE: &str = "app-bar-demo-bar-title";
const SUBTITLE: &str = "app-bar-demo-bar-subtitle";
const LEADING: &str = "app-bar-demo-bar-leading";
const ACTIONS: &str = "app-bar-demo-bar-actions";
const LEADING_BUTTON: &str = "app-bar-demo-leading";
const ACTION: &str = "app-bar-demo-action";
const DISABLED: &str = "app-bar-demo-disabled";
const SCROLL: &str = "app-bar-demo-scroll";
const FIRST_ROW: &str = "app-bar-demo-row-0";
const SEARCH: &str = "app-bar-demo-search-entry";
const SEARCH_VIEW: &str = "app-bar-demo-search-view";
const SEARCH_INPUT: &str = "app-bar-demo-search-input";
const SEARCH_CLOSE: &str = "app-bar-demo-search-close";
const SEARCH_CLEAR: &str = "app-bar-demo-search-clear";
const SEARCH_RESULT: &str = "app-bar-demo-search-result";

async fn bar(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["app_bar"].clone())
}

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.app_bar)")).await?;
    tab.settle().await
}

async fn select(tab: &Tab, id: &str, condition: &str) -> Result<()> {
    click(tab, id).await?;
    ready(tab, condition).await
}

async fn choice(tab: &Tab, property: &str, option: &str) -> Result<()> {
    select(
        tab,
        &format!("app-bar-demo-{option}"),
        &format!("d.{property} === {}", js(option)),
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

type Rect = [f64; 4];

async fn bounds(tab: &Tab, id: &str) -> Result<Rect> {
    point(tab, id)
        .await?
        .b
        .as_slice()
        .try_into()
        .context("four control bounds")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.75
}

fn contains([x, y, w, h]: Rect, [cx, cy, cw, ch]: Rect) -> bool {
    cx >= x - 0.75 && cy >= y - 0.75 && cx + cw <= x + w + 0.75 && cy + ch <= y + h + 0.75
}

fn disjoint([x, y, w, h]: Rect, [cx, cy, cw, ch]: Rect) -> bool {
    x + w <= cx + 0.75 || cx + cw <= x + 0.75 || y + h <= cy + 0.75 || cy + ch <= y + 0.75
}

async fn expect_height(tab: &Tab, height: f64) -> Result<Rect> {
    let bounds = bounds(tab, BAR).await?;
    check!(
        near(bounds[3], height),
        "app bar height is {}, expected {height}",
        bounds[3]
    );
    Ok(bounds)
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

struct Image {
    pixels: Vec<u8>,
    info: png::OutputInfo,
    channels: usize,
    scale: f64,
    canvas: [f64; 4],
}

impl Image {
    async fn capture(env: &Env, tab: &Tab, label: &str) -> Result<Self> {
        tab.settle().await?;
        let path = env.artifact(&format!("material-app-bar-{label}.png"));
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
        let window_width = tab
            .eval("innerWidth")
            .await?
            .as_f64()
            .context("window width")?;
        let scale = f64::from(info.width) / window_width;
        let canvas = tab.canvas_box().await?;
        Ok(Self {
            pixels,
            info,
            channels,
            scale,
            canvas,
        })
    }

    fn pixel(&self, x: f64, y: f64) -> Result<[u8; 3]> {
        let x = ((x + self.canvas[0]) * self.scale).floor() as usize;
        let y = ((y + self.canvas[1]) * self.scale).floor() as usize;
        if x >= self.info.width as usize || y >= self.info.height as usize {
            bail!("WebGPU probe is outside the screenshot");
        }
        let offset = y * self.info.line_size + x * self.channels;
        Ok(self.pixels[offset..offset + 3].try_into()?)
    }

    fn ink_bounds(&self, rect: Rect, foreground: [u8; 3]) -> Result<(f64, f64)> {
        let [x, y, w, h] = rect;
        let mut first = None;
        let mut last = None;
        for column in x.ceil() as u32..(x + w).floor() as u32 {
            for row in y.ceil() as u32..(y + h).floor() as u32 {
                if similar(self.pixel(f64::from(column), f64::from(row))?, foreground) {
                    first.get_or_insert(column);
                    last = Some(column);
                }
            }
        }
        Ok((
            f64::from(first.context("no foreground pixels")?),
            f64::from(last.context("no foreground pixels")?),
        ))
    }
}

fn rgb(value: &Value) -> Result<[u8; 3]> {
    let [r, g, b, _]: [u8; 4] =
        serde_json::from_value(value.clone()).context("RGBA color token")?;
    Ok([r, g, b])
}

fn similar(a: [u8; 3], b: [u8; 3]) -> bool {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u16::from(a.abs_diff(b)))
        .sum::<u16>()
        <= 8
}

async fn surface(env: &Env, tab: &Tab, label: &str, token: &str) -> Result<[u8; 3]> {
    // The semantic tone changes before the short paint transition ends.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let [x, y, _, h] = bounds(tab, BAR).await?;
    let image = Image::capture(env, tab, label).await?;
    let pixel = image.pixel(x + 3., y + h - 4.)?;
    let expected = rgb(&bar(tab).await?[token])?;
    check!(
        similar(pixel, expected),
        "WebGPU bar color is {pixel:?}, expected {expected:?}"
    );
    Ok(pixel)
}

async fn variants(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M56",
        "all top app bar variants use the intended dimensions and surface colors",
    );
    ready(
        tab,
        "d.kind === 'small' && d.behavior === 'pinned' && d.collapse === 0",
    )
    .await?;
    let small = expect_height(tab, 64.).await?;
    let light = surface(env, tab, "small-light", "surface").await?;

    choice(tab, "kind", "medium").await?;
    let medium = expect_height(tab, 136.).await?;
    let medium_title = bounds(tab, TITLE).await?;
    let medium_subtitle = bounds(tab, SUBTITLE).await?;
    check!(
        contains(medium, medium_title)
            && contains(medium, medium_subtitle)
            && medium_title[1] + medium_title[3] <= medium_subtitle[1] + 0.75,
        "medium title and subtitle fit in separate lines"
    );
    Image::capture(env, tab, "medium-light").await?;
    click(tab, "app-bar-demo-subtitle").await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({}).length === 0",
        js(SUBTITLE)
    ))
    .await?;
    tab.settle().await?;
    let medium_only = expect_height(tab, 112.).await?;
    choice(tab, "kind", "large").await?;
    let large_only = expect_height(tab, 120.).await?;
    click(tab, "app-bar-demo-subtitle").await?;
    let large_title = bounds(tab, TITLE).await?;
    let large_subtitle = bounds(tab, SUBTITLE).await?;
    let large = expect_height(tab, 152.).await?;
    check!(
        contains(large, large_title)
            && contains(large, large_subtitle)
            && large_title[1] + large_title[3] <= large_subtitle[1] + 0.75,
        "large title and subtitle fit in separate lines"
    );
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    let dark = surface(env, tab, "large-dark", "surface").await?;
    check!(
        !similar(light, dark),
        "light and dark bars paint different colors"
    );
    click(tab, "theme").await?;
    until(tab, "!s.dark").await?;
    Ok(
        json!({"small":small,"medium":medium,"medium_title_only":medium_only,
        "large":large,"large_title_only":large_only,"light":light,"dark":dark}),
    )
}

async fn centered(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M57",
        "center title stays centered with asymmetric actions, including RTL and keyboard",
    );
    choice(tab, "kind", "center").await?;
    let mut layouts = Vec::new();
    for rtl in [false, true] {
        if rtl {
            select(tab, "app-bar-demo-rtl", "d.rtl").await?;
        }
        let bar = expect_height(tab, 64.).await?;
        let title = bounds(tab, TITLE).await?;
        let leading = bounds(tab, LEADING).await?;
        let actions = bounds(tab, ACTIONS).await?;
        let lead_control = bounds(tab, LEADING_BUTTON).await?;
        let action = bounds(tab, ACTION).await?;
        let disabled = bounds(tab, DISABLED).await?;
        check!(
            action[2] + disabled[2] > lead_control[2] + 8.,
            "actual leading and action controls are asymmetric"
        );
        check!(
            if rtl {
                leading[0] > actions[0]
            } else {
                leading[0] < actions[0]
            },
            "the leading and trailing sides mirror in RTL"
        );
        check!(
            contains(bar, title) && disjoint(title, leading) && disjoint(title, actions),
            "center title does not overlap the icons"
        );
        let export = dom(tab).await?;
        let title_node = find_node(&export, TITLE)?;
        check_eq!(title_node["text"], json!("工作區總覽"), "sample title");
        let foreground = rgb(&title_node["style"]["foreground"])?;
        let image = Image::capture(env, tab, if rtl { "center-rtl" } else { "center-ltr" }).await?;
        let (first, last) = image.ink_bounds(title, foreground)?;
        let ink_center = (first + last) / 2.;
        check!(
            (ink_center - (bar[0] + bar[2] / 2.)).abs() <= 4.,
            "painted title centers on the whole bar: {ink_center}"
        );
        layouts.push(
            json!({"rtl":rtl,"title":title,"leading":leading,"actions":actions,"ink":[first,last]}),
        );
    }

    tab.wait_for(&format!(
        "{}?.getAttribute('aria-disabled') === 'true'",
        projected(DISABLED)
    ))
    .await?;
    let before = bar(tab).await?["actions"]
        .as_u64()
        .context("action count")?;
    click(tab, DISABLED).await?;
    tab.settle().await?;
    check_eq!(
        bar(tab).await?["actions"],
        json!(before),
        "disabled button ignores pointer press"
    );
    focus(tab, LEADING_BUTTON).await?;
    tab.press("Tab").await?;
    focused(tab, ACTION).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.actions === {}", before + 1)).await?;
    tab.press("Tab").await?;
    tab.settle().await?;
    check!(
        state(tab).await?["focused"] != DISABLED,
        "disabled action is omitted from Tab order"
    );
    select(tab, "app-bar-demo-rtl", "!d.rtl").await?;
    Ok(json!(layouts))
}

async fn wheel(tab: &Tab, dy: f64) -> Result<()> {
    let scroll = point(tab, SCROLL).await?;
    tab.mouse_move(scroll.x, scroll.y).await?;
    // At the emulated DPR, CDP wheel units are physical; the app uses dp.
    let scale = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("device scale")?;
    tab.wheel(0., dy * scale).await?;
    tab.settle().await
}

async fn offset(tab: &Tab, value: f64) -> Result<()> {
    ready(tab, &format!("Math.abs(d.body_offset - {value}) <= 0.75")).await
}

async fn relative_row(tab: &Tab) -> Result<f64> {
    Ok(bounds(tab, FIRST_ROW).await?[1] - bounds(tab, SCROLL).await?[1])
}

async fn expect_scroll(tab: &Tab, initial: f64, expected: f64) -> Result<Value> {
    offset(tab, expected).await?;
    let relative = relative_row(tab).await?;
    check!(
        near(initial - relative, expected),
        "real row layout moves by {expected} dp"
    );
    let export = dom(tab).await?;
    let node = find_node(&export, SCROLL)?;
    let exported = node["style"]["scroll_y"]
        .as_f64()
        .context("exported scroll offset")?;
    check!(
        near(exported, expected),
        "DOM scroll offset is {exported}, expected {expected}"
    );
    Ok(
        json!({"body_offset":exported,"row_relative_y":relative,"collapse":bar(tab).await?["collapse"]}),
    )
}

async fn scroll_modes(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M58",
        "pinned and enter-always bars forward exactly the unused wheel delta",
    );
    choice(tab, "kind", "large").await?;
    wheel(tab, -900.).await?;
    offset(tab, 0.).await?;
    let expanded = expect_height(tab, 152.).await?;
    let initial = relative_row(tab).await?;
    let normal = surface(env, tab, "pinned-top", "surface").await?;
    wheel(tab, 80.).await?;
    let pinned = expect_scroll(tab, initial, 80.).await?;
    check_eq!(
        bar(tab).await?["collapse"],
        json!(0.0),
        "pinned bar does not collapse"
    );
    expect_height(tab, 152.).await?;
    ready(tab, "d.scrolled").await?;
    let raised = surface(env, tab, "pinned-scrolled", "scrolled_surface").await?;
    check!(
        !similar(normal, raised),
        "scroll changes the painted tonal surface"
    );
    wheel(tab, -600.).await?;
    expect_scroll(tab, initial, 0.).await?;
    ready(tab, "!d.scrolled").await?;

    choice(tab, "behavior", "enter-always").await?;
    let initial = relative_row(tab).await?;
    let collapse_range = expanded[3] - 64.;
    wheel(tab, collapse_range + 84.).await?;
    ready(tab, "d.collapse === 1").await?;
    let entered = expect_scroll(tab, initial, 84.).await?;
    let collapsed = expect_height(tab, 64.).await?;
    let title = bounds(tab, TITLE).await?;
    let subtitle = bounds(tab, SUBTITLE).await?;
    check!(
        contains(collapsed, title) && contains(collapsed, subtitle) && disjoint(title, subtitle),
        "collapsed bar keeps its title and subtitle in view"
    );
    Image::capture(env, tab, "enter-always-collapsed").await?;
    wheel(tab, -24.).await?;
    ready(tab, "d.collapse > 0 && d.collapse < 1").await?;
    let entering = expect_scroll(tab, initial, 84.).await?;
    expect_height(tab, collapsed[3] + 24.).await?;
    wheel(tab, -900.).await?;
    expect_scroll(tab, initial, 0.).await?;
    ready(tab, "d.collapse === 0").await?;

    step(
        "M59",
        "exit-until-collapsed drains content before expanding and forwards the remainder",
    );
    choice(tab, "behavior", "exit-until-collapsed").await?;
    let initial = relative_row(tab).await?;
    wheel(tab, collapse_range + 84.).await?;
    ready(tab, "d.collapse === 1").await?;
    expect_scroll(tab, initial, 84.).await?;
    wheel(tab, -30.).await?;
    let body_first = expect_scroll(tab, initial, 54.).await?;
    check_eq!(
        bar(tab).await?["collapse"],
        json!(1.0),
        "bar stays collapsed while the body can scroll back"
    );
    expect_height(tab, 64.).await?;
    wheel(tab, -80.).await?;
    let remainder = expect_scroll(tab, initial, 0.).await?;
    ready(tab, "d.collapse > 0 && d.collapse < 1").await?;
    expect_height(tab, 90.).await?;
    Image::capture(env, tab, "exit-until-collapsed-return").await?;
    wheel(tab, -600.).await?;
    expect_scroll(tab, initial, 0.).await?;
    ready(tab, "d.collapse === 0").await?;
    expect_height(tab, 152.).await?;
    Ok(
        json!({"normal":normal,"raised":raised,"pinned":pinned,"enter_always":[entered,entering],
        "exit_until_collapsed":[body_first,remainder]}),
    )
}

async fn open_search(tab: &Tab) -> Result<()> {
    focus(tab, SEARCH).await?;
    tab.press("Enter").await?;
    ready(tab, "d.search_open").await?;
    until(tab, &format!("s.focused === {}", js(SEARCH_INPUT))).await?;
    tab.wait_for(&format!(
        "document.activeElement?.id === 'surface-text-input' && {}?.getAttribute('aria-modal') === 'true' && {} === null",
        projected(SEARCH_VIEW), projected(SEARCH)
    )).await
}

async fn search(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M60",
        "search owns focus, accepts actual text and a result, and restores its entry",
    );
    choice(tab, "kind", "search").await?;
    let entry = bounds(tab, SEARCH).await?;
    check!(
        contains(bounds(tab, BAR).await?, entry),
        "search entry fits the bar"
    );
    open_search(tab).await?;
    let initial = dom(tab).await?;
    check_eq!(
        find_node(&initial, SEARCH_RESULT)?["name"],
        json!("設計紀錄"),
        "initial search result"
    );
    tab.insert_text("找不到").await?;
    ready(tab, "d.query === '找不到'").await?;
    let empty = dom(tab).await?;
    check!(
        find_node(&empty, SEARCH_RESULT).is_err()
            && find_node(&empty, "app-bar-demo-search-empty").is_ok(),
        "a real input query can leave no matched results"
    );
    focus(tab, SEARCH_CLEAR).await?;
    tab.press("Enter").await?;
    ready(tab, "d.query === ''").await?;
    until(tab, &format!("s.focused === {}", js(SEARCH_INPUT))).await?;
    tab.wait_for("document.activeElement?.id === 'surface-text-input'")
        .await?;
    let query = "設計";
    tab.insert_text(query).await?;
    ready(tab, &format!("d.search_open && d.query === {}", js(query))).await?;
    let found = dom(tab).await?;
    check!(
        find_node(&found, SEARCH_RESULT).is_ok()
            && find_node(&found, "app-bar-demo-search-result-tests").is_err(),
        "only the matching result stays in the view"
    );
    Image::capture(env, tab, "search-input").await?;
    tab.press("Escape").await?;
    ready(tab, "!d.search_open").await?;
    focused(tab, SEARCH).await?;

    open_search(tab).await?;
    let before = bar(tab).await?["search_selections"]
        .as_u64()
        .context("search selection count")?;
    focus(tab, SEARCH_RESULT).await?;
    tab.press("Enter").await?;
    ready(tab, &format!("d.search_selections === {}", before + 1)).await?;
    ready(tab, "!d.search_open && d.selected === '設計紀錄'").await?;
    focused(tab, SEARCH).await?;
    open_search(tab).await?;
    focus(tab, SEARCH_CLOSE).await?;
    tab.press("Enter").await?;
    ready(tab, "!d.search_open").await?;
    focused(tab, SEARCH).await?;
    Ok(json!({"entry":entry,"query":query,"after_selection":bar(tab).await?}))
}

async fn search_feedback(env: &Env, tab: &Tab, entry: Rect) -> Result<()> {
    let [x, y, w, h] = entry;
    let cy = y + h / 2.;
    let canvas = tab.canvas_box().await?;
    focus(tab, LEADING_BUTTON).await?;
    tab.mouse_move(canvas[0] + 10., canvas[1] + 120.).await?;
    let rest = Image::capture(env, tab, "search-resting-feedback").await?;
    let near_contact = (x + 8., cy);
    let far = (x + w - 32., cy);
    let resting_fill = rest.pixel(far.0, far.1)?;
    check_eq!(
        rest.pixel(near_contact.0, near_contact.1)?,
        resting_fill,
        "both probes start in the field"
    );
    tab.mouse_move(canvas[0] + x + 10., canvas[1] + cy).await?;
    tab.mouse_down().await?;
    tab.settle().await?;
    tab.eval("window.__appBarTime = 2030").await?;
    let early = Image::capture(env, tab, "search-local-ripple").await?;
    check!(
        early.pixel(near_contact.0, near_contact.1)? != resting_fill
            && early.pixel(far.0, far.1)? == resting_fill,
        "the early ripple starts at the pointer and leaves the far end clear"
    );
    tab.eval("window.__appBarTime = 2400").await?;
    let held = Image::capture(env, tab, "search-held-feedback").await?;
    check!(
        held.pixel(near_contact.0, near_contact.1)? == held.pixel(far.0, far.1)?
            && held.pixel(far.0, far.1)? != resting_fill,
        "the held ripple reaches the far side"
    );
    tab.mouse_move(canvas[0] + 10., canvas[1] + 120.).await?;
    tab.mouse_up().await?;
    tab.settle().await?;
    tab.eval("window.__appBarTime = 2800").await?;
    let cancelled = Image::capture(env, tab, "search-cancelled-feedback").await?;
    check_eq!(
        bar(tab).await?["search_open"],
        false,
        "leaving the target cancels opening"
    );
    check_eq!(
        cancelled.pixel(far.0, far.1)?,
        resting_fill,
        "the cancelled ripple settles"
    );
    focus(tab, LEADING_BUTTON).await?;
    tab.press("Tab").await?;
    focused(tab, SEARCH).await?;
    let focus_image = Image::capture(env, tab, "search-keyboard-feedback").await?;
    let ring = focus_image.pixel(x - 3.5, cy)?;
    for offset in [1., 2.5, 3.5, 4.5, 6.] {
        let base = rest.pixel(x - offset, cy)?;
        check_eq!(
            cancelled.pixel(x - offset, cy)?,
            base,
            "pointer cancellation clears the outline at {offset}"
        );
        let ink = focus_image.pixel(x - offset, cy)?;
        if (2. ..5.).contains(&offset) {
            check!(
                ink == ring && !similar(ink, base),
                "keyboard focus paints a 3dp ring at {offset}"
            );
        } else {
            check_eq!(
                ink,
                base,
                "focus leaves the gap and outer surface intact at {offset}"
            );
        }
    }
    Ok(())
}

async fn search_motion(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M473",
        "app bar Search moves between measured bounds and preserves input and focus",
    );
    choice(tab, "kind", "search").await?;
    for width in [420, 700, 960] {
        resize(tab, width, 760).await?;
        let [lead_x, _, lead_w, _] = bounds(tab, LEADING).await?;
        let [actions_x, ..] = bounds(tab, ACTIONS).await?;
        let start = lead_x + lead_w + 8.;
        let end = actions_x - 8.;
        let available = end - start;
        let entry = bounds(tab, SEARCH).await?;
        let expected_width = available.min((available / 2.).max(312.));
        check!(
            near(entry[2], expected_width) && near(entry[0] + entry[2] / 2., (start + end) / 2.),
            "{width}dp Search centers in its available space: {entry:?} {start}..{end}"
        );
    }
    let anchor = bounds(tab, SEARCH).await?;
    tab.eval(r#"(() => {
        const origin = performance.now();
        window.__appBarTime = 0;
        Object.defineProperty(performance, "now", {configurable:true, value:()=>origin + window.__appBarTime});
        return true;
    })()"#).await?;
    tab.settle().await?;
    open_search(tab).await?;
    let editor = bounds(tab, SEARCH_INPUT).await?;
    check!(
        editor[2] > 0. && editor[3] >= 48.,
        "empty Search editor has a usable 48dp height: {editor:?}"
    );
    let start = bounds(tab, SEARCH_VIEW).await?;
    check_eq!(
        start,
        anchor,
        "entry starts at the measured Search container"
    );
    Image::capture(env, tab, "search-motion-start").await?;
    tab.eval("window.__appBarTime = 64").await?;
    ready(tab, "d.search_progress > 0 && d.search_progress < 1").await?;
    let entering = bounds(tab, SEARCH_VIEW).await?;
    tab.insert_text("設計").await?;
    ready(tab, "d.query === '設計'").await?;
    let entering_image = Image::capture(env, tab, "search-motion-entering").await?;
    tab.eval("window.__appBarTime = 1000").await?;
    ready(tab, "d.search_progress === 1").await?;
    let full = bounds(tab, SEARCH_VIEW).await?;
    let canvas = tab.canvas_box().await?;
    check_eq!(
        full,
        [0., 0., canvas[2], canvas[3]],
        "Search reaches the full viewport"
    );
    check!(
        entering[3] > start[3] && entering[3] < full[3],
        "entry has a strict intermediate height: {start:?} {entering:?} {full:?}"
    );
    check!(
        find_node(&dom(tab).await?, SEARCH_RESULT).is_ok(),
        "typed query retains its matching result"
    );
    let full_image = Image::capture(env, tab, "search-motion-full").await?;
    let mut covered_samples = 0;
    for row in ((entering[1] + entering[3]).ceil() as usize + 8..full[3] as usize - 8).step_by(12) {
        let column = full[2] * 0.75;
        let row = row as f64;
        if !similar(
            entering_image.pixel(column, row)?,
            full_image.pixel(column, row)?,
        ) {
            covered_samples += 1;
        }
    }
    check!(
        covered_samples > 0,
        "the full Search View paints over content that the moving panel leaves visible"
    );
    tab.press("Escape").await?;
    ready(tab, "!d.search_open").await?;
    focused(tab, SEARCH).await?;
    tab.eval("window.__appBarTime = 1064").await?;
    ready(tab, "d.search_progress > 0 && d.search_progress < 1").await?;
    let exit = bounds(tab, SEARCH_VIEW).await?;
    check!(
        exit[3] > start[3] && exit[3] < full[3],
        "exit has a strict intermediate height: {exit:?}"
    );
    check_eq!(
        tab.eval(&format!("{} === null", projected(SEARCH_VIEW)))
            .await?,
        true,
        "exit has no live dialog in accessibility tree"
    );
    Image::capture(env, tab, "search-motion-exit").await?;
    tab.eval("window.__appBarTime = 2000").await?;
    ready(tab, "d.search_progress === 0").await?;
    search_feedback(env, tab, anchor).await?;
    tab.eval("delete performance.now").await?;
    Ok(
        json!({"anchor":anchor,"start":start,"entering":entering,"full":full,"exit":exit,"query":"設計","covered_pixel_samples":covered_samples}),
    )
}

async fn compact_choice(tab: &Tab, property: &str, option: &str) -> Result<()> {
    let id = format!("app-bar-demo-{option}");
    let control = bounds(tab, &id).await?;
    let clip = bounds(tab, SCROLL).await?;
    if !contains(clip, control) {
        let control_center = control[1] + control[3] / 2.;
        let clip_center = clip[1] + clip[3] / 2.;
        wheel(tab, control_center - clip_center).await?;
    }
    check!(
        contains(bounds(tab, SCROLL).await?, bounds(tab, &id).await?),
        "the compact scroll view reveals {id}"
    );
    choice(tab, property, option).await
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M61",
        "320 dp dark RTL app bars fit controls and paint text at 200%",
    );
    select(tab, "app-bar-demo-scale", "d.text_scale === 2").await?;
    select(tab, "app-bar-demo-rtl", "d.rtl").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    resize(tab, 320, 580).await?;
    compact_choice(tab, "behavior", "pinned").await?;
    let mut layouts = Vec::new();
    for kind in ["small", "center", "medium", "large"] {
        compact_choice(tab, "kind", kind).await?;
        let bar = bounds(tab, BAR).await?;
        let title = bounds(tab, TITLE).await?;
        let leading = bounds(tab, LEADING_BUTTON).await?;
        let action = bounds(tab, ACTION).await?;
        check!(
            find_node(&dom(tab).await?, DISABLED).is_err(),
            "{kind} reserves compact space for its enabled actions"
        );
        for item in [title, leading, action] {
            check!(
                item[2] > 0. && item[3] > 0. && contains(bar, item),
                "{kind} control fits 320 dp: {item:?}"
            );
        }
        for control in [leading, action] {
            check!(
                control[2] >= 48. && control[3] >= 48.,
                "{kind} icon retains a 48 dp target"
            );
            check!(
                disjoint(title, control),
                "{kind} text and icon do not overlap"
            );
        }
        let export = dom(tab).await?;
        let title_node = find_node(&export, TITLE)?;
        let authored_height = title_node["style"]["line_height"]
            .as_f64()
            .context("title line height")?;
        check!(
            title[3] >= authored_height * 2. - 0.75,
            "{kind} provides vertical space for 200% title"
        );
        let max_lines = if matches!(kind, "small" | "center") {
            1.
        } else {
            2.
        };
        check!(
            title[3] <= max_lines * authored_height * 2. + 0.75,
            "{kind} title fits the permitted line count at 200%: {title:?}"
        );
        let image = Image::capture(env, tab, &format!("compact-dark-{kind}")).await?;
        let ink = image.ink_bounds(title, rgb(&title_node["style"]["foreground"])?)?;
        check!(
            ink.0 >= title[0] - 0.75 && ink.1 <= title[0] + title[2] + 0.75,
            "{kind} paints scaled CJK inside its title"
        );
        let subtitle = if matches!(kind, "medium" | "large") {
            let subtitle = bounds(tab, SUBTITLE).await?;
            check!(
                contains(bar, subtitle) && disjoint(title, subtitle),
                "scaled {kind} subtitle fits its own row"
            );
            Some(subtitle)
        } else {
            None
        };
        layouts.push(
            json!({"kind":kind,"bar":bar,"title":title,"subtitle":subtitle,"ink":[ink.0,ink.1]}),
        );
    }
    compact_choice(tab, "kind", "search").await?;
    check!(
        contains(bounds(tab, BAR).await?, bounds(tab, SEARCH).await?),
        "scaled search entry fits"
    );
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    )
    .await?;
    tab.wait_for("matchMedia('(prefers-reduced-motion: reduce)').matches")
        .await?;
    open_search(tab).await?;
    ready(tab, "d.search_progress === 1").await?;
    let view = bounds(tab, SEARCH_VIEW).await?;
    let canvas = tab.canvas_box().await?;
    check_eq!(
        view,
        [0., 0., canvas[2], canvas[3]],
        "Reduce Motion reaches the exact full viewport in RTL at 200%"
    );
    for id in [SEARCH_INPUT, SEARCH_CLOSE, SEARCH_RESULT] {
        check!(
            contains(view, bounds(tab, id).await?),
            "{id} fits the scaled search modal"
        );
    }
    Image::capture(env, tab, "compact-dark-search").await?;
    tab.press("Escape").await?;
    ready(tab, "!d.search_open").await?;
    focused(tab, SEARCH).await?;
    ready(tab, "d.search_progress === 0").await?;
    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"no-preference"}]}),
    )
    .await?;
    Ok(json!({"variants":layouts,"search_view":view,"reduced_motion_endpoints":true}))
}

async fn contextual(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M62",
        "context actions replace the app bar and return focus to the selected row",
    );
    const ROW: &str = "app-bar-demo-context";
    resize(tab, 960, 760).await?;
    choice(tab, "kind", "small").await?;
    wheel(tab, -500.).await?;
    offset(tab, 0.).await?;
    let mut callbacks = Vec::new();
    for control in ["app-bar-demo-context-close", "app-bar-demo-context-action"] {
        focus(tab, ROW).await?;
        tab.press("Enter").await?;
        ready(tab, "d.contextual").await?;
        let export = dom(tab).await?;
        check_eq!(
            find_node(&export, TITLE)?["text"],
            json!("已選取 1 項"),
            "selected row changes the app bar title"
        );
        check!(
            find_node(&export, ACTION).is_err(),
            "normal actions leave the context bar"
        );
        if callbacks.is_empty() {
            Image::capture(env, tab, "contextual-selection").await?;
        }
        focus(tab, control).await?;
        tab.press("Enter").await?;
        ready(tab, "!d.contextual").await?;
        focused(tab, ROW).await?;
        let restored = dom(tab).await?;
        check_eq!(
            find_node(&restored, TITLE)?["text"],
            json!("工作區總覽"),
            "normal title returns"
        );
        check!(
            find_node(&restored, ACTION).is_ok(),
            "normal actions return"
        );
        callbacks.push(control);
    }
    Ok(json!({"callbacks":callbacks,"focus":ROW}))
}

async fn journey(env: &Env, chrome: &Chrome, tab: &Tab) -> Result<()> {
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    focus(tab, "app-bar-demo-show").await?;
    tab.press("Enter").await?;
    focused(tab, LEADING_BUTTON).await?;
    let export = dom(tab).await?;
    check_eq!(
        find_node(&export, LEADING_BUTTON)?["name"],
        json!("返回元件總覽"),
        "leading navigation names its destination"
    );
    tab.press("Enter").await?;
    focused(tab, "app-bar-demo-show").await?;
    tab.press("Enter").await?;
    focused(tab, LEADING_BUTTON).await?;
    let variants = variants(env, tab).await?;
    let centered = centered(env, tab).await?;
    let scroll = scroll_modes(env, tab).await?;
    let search = search(env, tab).await?;
    let compact = compact(env, tab).await?;
    let contextual = contextual(env, tab).await?;
    let errors = tab.errors();
    check!(errors.is_empty(), "app bar page errors: {errors:?}");
    env.write_json(
        "browser-material-app-bar.json",
        &json!({
            "browser":chrome.version,"variants":variants,"centered":centered,
        "scroll":scroll,"search":search,"compact":compact,"contextual":contextual,"errors":errors,
        }),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = journey(env, chrome, &tab).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-app-bar-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-app-bar-failure.png"))
            .await;
    }
    result
}

/// Independent Search motion case. Its step is registered at the end of the material suite.
pub(super) async fn run_search_motion(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = async {
        crate::smoke::ready(&tab, "gallery").await?;
        resize(&tab, 960, 760).await?;
        click(&tab, "section-1").await?;
        until(&tab, "s.section === 1").await?;
        click(&tab, "app-bar-demo-show").await?;
        let mut motion = search_motion(env, &tab).await?;
        let adapter = tab.eval("(async()=>{const a=await navigator.gpu?.requestAdapter(); if(!a)return null; const {isFallbackAdapter,vendor,architecture}=a.info; return {isFallbackAdapter,vendor,architecture};})()").await?;
        check!(adapter["isFallbackAdapter"].is_boolean(), "Chrome reports the WebGPU adapter");
        motion["adapter"] = adapter;
        check!(
            tab.errors().is_empty(),
            "search motion page errors: {:?}",
            tab.errors()
        );
        env.write_json("browser-material-app-bar-search-motion.json", &motion)
    }
    .await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"active":tab.eval("document.activeElement?.outerHTML").await.ok(),
            "errors":tab.errors()});
        let _ = env.write_json("material-app-bar-search-motion-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-app-bar-search-motion-failure.png"))
            .await;
    }
    result
}

/// Verify the title variants on a fresh Gallery page.
pub(super) async fn run_title_variants(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    let result = title_variants(env, &tab).await;
    if let Err(error) = &result {
        let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),
            "dom":dom(&tab).await.ok(),"errors":tab.errors()});
        let _ = env.write_json("material-app-bar-title-variants-failure.json", &dump);
        let _ = tab
            .screenshot(&env.artifact("material-app-bar-title-variants-failure.png"))
            .await;
    }
    result
}

async fn title_ink(env: &Env, tab: &Tab, id: &str, label: &str) -> Result<Value> {
    let rect = bounds(tab, id).await?;
    let export = dom(tab).await?;
    let node = find_node(&export, id)?;
    let foreground = rgb(&node["style"]["foreground"])?;
    let line_height = node["style"]["line_height"]
        .as_f64()
        .context("text line height")?;
    let image = Image::capture(env, tab, label).await?;
    check!(image.scale >= 1.9, "title evidence uses a 2x screenshot");
    let [x, y, w, h] = rect;
    let mut edges = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    // Test each physical pixel rather than only one point per logical pixel.
    for px in (x * image.scale).ceil() as usize..((x + w) * image.scale).floor() as usize {
        for py in (y * image.scale).ceil() as usize..((y + h) * image.scale).floor() as usize {
            let (x, y) = (px as f64 / image.scale, py as f64 / image.scale);
            if similar(image.pixel(x, y)?, foreground) {
                edges[0] = edges[0].min(x);
                edges[1] = edges[1].min(y);
                edges[2] = edges[2].max(x);
                edges[3] = edges[3].max(y);
            }
        }
    }
    check!(
        edges.iter().all(|v| v.is_finite()),
        "{id} has visible foreground ink"
    );
    Ok(json!({"bounds":rect,"ink":edges,"line_height":line_height}))
}

fn measured(value: &Value, key: &str) -> Result<Rect> {
    serde_json::from_value(value[key].clone()).with_context(|| format!("{key} rectangle"))
}

async fn title_variants(env: &Env, tab: &Tab) -> Result<()> {
    step(
        "M475",
        "app bar title variants render aligned text without cast shadows",
    );
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 760).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "app-bar-demo-show").await?;
    select(tab, "app-bar-demo-subtitle", "d.subtitle").await?;
    let mut short = Vec::new();
    for kind in ["small", "center"] {
        choice(tab, "kind", kind).await?;
        ready(tab, "d.subtitle && !d.scrolled").await?;
        let bar_rect = bounds(tab, BAR).await?;
        let title = bounds(tab, TITLE).await?;
        let subtitle = bounds(tab, SUBTITLE).await?;
        check!(
            contains(bar_rect, title) && contains(bar_rect, subtitle) && disjoint(title, subtitle),
            "{kind} fits title and subtitle on separate lines"
        );
        let mut tones = Vec::new();
        for scrolled in [false, true] {
            if scrolled {
                wheel(tab, 80.).await?;
                ready(tab, "d.scrolled").await?;
            }
            let pixel = surface(
                env,
                tab,
                &format!("variants-{kind}-{scrolled}"),
                if scrolled {
                    "scrolled_surface"
                } else {
                    "surface"
                },
            )
            .await?;
            let export = dom(tab).await?;
            let shadows = &find_node(&export, BAR)?["box_shadows"];
            check!(
                shadows.as_array().is_none_or(Vec::is_empty),
                "{kind} scrolled={scrolled} has no cast shadow: {shadows}"
            );
            tones.push(pixel);
        }
        check!(
            !similar(tones[0], tones[1]),
            "{kind} paints distinct normal and scrolled fills"
        );
        wheel(tab, -900.).await?;
        ready(tab, "!d.scrolled").await?;
        short.push(json!({"kind":kind,"title":title,"subtitle":subtitle,"fills":tones}));
    }
    let mut flexible = Vec::new();
    for kind in ["medium", "large"] {
        choice(tab, "kind", kind).await?;
        ready(tab, "d.subtitle && !d.center_title").await?;
        let mut alignments = Vec::new();
        for centered in [false, true] {
            if centered {
                select(tab, "app-bar-demo-center-title", "d.center_title").await?;
            }
            let bar_rect = bounds(tab, BAR).await?;
            let title = title_ink(
                env,
                tab,
                TITLE,
                &format!("variants-{kind}-{centered}-title"),
            )
            .await?;
            let subtitle = title_ink(
                env,
                tab,
                SUBTITLE,
                &format!("variants-{kind}-{centered}-subtitle"),
            )
            .await?;
            for item in [&title, &subtitle] {
                let ink = measured(item, "ink")?;
                let ink_center = (ink[0] + ink[2]) / 2.;
                if centered {
                    check!(
                        (ink_center - (bar_rect[0] + bar_rect[2] / 2.)).abs() <= 4.,
                        "{kind} centered ink aligns to the bar: {ink:?}"
                    );
                } else {
                    check!(
                        ink_center < bar_rect[0] + bar_rect[2] * 0.4,
                        "{kind} start ink stays near leading edge: {ink:?}"
                    );
                }
            }
            alignments.push(json!({"centered":centered,"title":title,"subtitle":subtitle}));
        }
        select(tab, "app-bar-demo-center-title", "!d.center_title").await?;
        flexible.push(json!({"kind":kind,"alignments":alignments}));
    }
    select(tab, "app-bar-demo-scale", "d.text_scale === 2").await?;
    select(tab, "app-bar-demo-rtl", "d.rtl").await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    resize(tab, 320, 580).await?;
    compact_choice(tab, "kind", "medium").await?;
    let long_control = bounds(tab, "app-bar-demo-long-title").await?;
    let clip = bounds(tab, SCROLL).await?;
    if !contains(clip, long_control) {
        wheel(
            tab,
            long_control[1] + long_control[3] / 2. - clip[1] - clip[3] / 2.,
        )
        .await?;
    }
    select(tab, "app-bar-demo-long-title", "d.long_title").await?;
    let mut compact = Vec::new();
    for kind in ["medium", "large"] {
        compact_choice(tab, "kind", kind).await?;
        let bar_rect = bounds(tab, BAR).await?;
        let title = title_ink(env, tab, TITLE, &format!("variants-compact-{kind}")).await?;
        let title_bounds = measured(&title, "bounds")?;
        let line_height = title["line_height"].as_f64().context("line height")?;
        let ink = measured(&title, "ink")?;
        let scaled_line = line_height * 2.;
        check!(
            contains(bar_rect, title_bounds)
                && title_bounds[3] <= scaled_line * 2. + 0.75
                && ink[3] - ink[1] > scaled_line,
            "{kind} paints its long title in two lines at 200%: {title:?}"
        );
        for id in [LEADING_BUTTON, ACTION] {
            let control = bounds(tab, id).await?;
            check!(
                contains(bar_rect, control) && control[2] >= 48. && control[3] >= 48.,
                "{id} retains a visible 48dp target"
            );
        }
        compact.push(json!({"kind":kind,"title":title}));
    }
    compact_choice(tab, "kind", "search").await?;
    let center_control = bounds(tab, "app-bar-demo-center-title").await?;
    let clip = bounds(tab, SCROLL).await?;
    if !contains(clip, center_control) {
        wheel(
            tab,
            center_control[1] + center_control[3] / 2. - clip[1] - clip[3] / 2.,
        )
        .await?;
    }
    select(tab, "app-bar-demo-center-title", "d.center_title").await?;
    let entry = bounds(tab, SEARCH).await?;
    let bar_rect = bounds(tab, BAR).await?;
    for id in [LEADING_BUTTON, ACTION] {
        let control = bounds(tab, id).await?;
        check!(
            contains(bar_rect, control) && control[2] >= 48. && control[3] >= 48.,
            "{id} retains its 48dp Search bar target"
        );
    }
    let export = dom(tab).await?;
    check!(
        find_node(&export, DISABLED).is_err(),
        "compact centered Search omits the disabled sample action"
    );
    let trigger = find_node(&export, SEARCH)?;
    let label = find_node(&export, "app-bar-demo-search-entry-label")?;
    check_eq!(
        trigger["name"],
        json!("搜尋工作區"),
        "Search retains its full accessible name"
    );
    check_eq!(
        label["text"],
        json!("搜尋"),
        "compact Search displays its short label"
    );
    let nodes = export["dom"]["nodes"].as_array().context("DOM nodes")?;
    let index = nodes
        .iter()
        .position(|n| n["stable_id"] == "app-bar-demo-search-entry-label")
        .context("Search label index")?;
    let layout = &export["layout"]["nodes"][index];
    let clip = &layout["clip"];
    let clip_rect = ["x", "y", "width", "height"].map(|key| clip[key].as_f64().unwrap_or(f64::NAN));
    let tree = tab.cdp("Accessibility.getFullAXTree", json!({})).await?;
    check!(
        tree["nodes"].as_array().is_some_and(|nodes| nodes
            .iter()
            .any(|node| node["ignored"] == false
                && node["role"]["value"] == "button"
                && node["name"]["value"] == "搜尋工作區")),
        "Chrome accessibility tree exposes the full Search button name"
    );
    let search = title_ink(
        env,
        tab,
        "app-bar-demo-search-entry-label",
        "variants-compact-search",
    )
    .await?;
    let search_bounds = measured(&search, "bounds")?;
    let search_line = search["line_height"]
        .as_f64()
        .context("search line height")?;
    check!(
        contains(entry, search_bounds)
            && contains(clip_rect, search_bounds)
            && search_bounds[3] <= search_line * 2.5,
        "centered Search title stays on one line in the entry"
    );
    let ink = measured(&search, "ink")?;
    let midpoint = search_bounds[0] + search_bounds[2] / 2.;
    let image = Image::capture(env, tab, "variants-compact-search-full-ink").await?;
    let foreground = rgb(&label["style"]["foreground"])?;
    let left = image.ink_bounds(
        [
            search_bounds[0],
            search_bounds[1],
            midpoint - search_bounds[0],
            search_bounds[3],
        ],
        foreground,
    )?;
    let right = image.ink_bounds(
        [
            midpoint,
            search_bounds[1],
            search_bounds[0] + search_bounds[2] - midpoint,
            search_bounds[3],
        ],
        foreground,
    )?;
    check!(
        left.1 < right.0,
        "both short-label characters paint visible ink"
    );
    check!(
        ((ink[0] + ink[2]) / 2. - (entry[0] + entry[2] / 2.)).abs() <= 4.,
        "Search title ink is centered inside entry"
    );
    check!(
        tab.errors().is_empty(),
        "app bar title page errors: {:?}",
        tab.errors()
    );
    env.write_json("browser-material-app-bar-title-variants.json", &json!({"short":short,"flexible":flexible,"compact":compact,"search":search,"search_entry":entry,"search_clip":clip_rect,"search_accessible_name":"搜尋工作區","search_ink_halves":[left,right],"dark":true}))
}
