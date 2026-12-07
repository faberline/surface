//! Command menu interactions and viewport behavior with trusted headless input.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_tree, bounds, contains, focus_projected, focused, projected, resize, Raster,
};
use super::{state, until};
use crate::browser::{Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "menu-demo-show";
const BACK: &str = "menu-demo-back";
const OPENER: &str = "menu-demo-opener";
const PANEL: &str = "menu-demo-panel";
const FIRST: &str = "menu-demo-inbox";
const DISABLED: &str = "menu-demo-archive";
const FIND: &str = "menu-demo-find";
const LAST: &str = "menu-demo-details";
const OUTSIDE: &str = "menu-demo-list";
const VERTICAL_SHOW: &str = "menu-demo-vertical-show";
const VERTICAL_GROUPS: [&str; 3] = [
    "menu-demo-file-group",
    "menu-demo-copy-group",
    "menu-demo-info-group",
];
const THUMB: &str = "menu-demo-panel-scroll-thumb";
const VERTICAL_VIEWPORT: &str = "menu-demo-panel-viewport";
pub(super) const VERTICAL_STEPS: [&str; 3] = ["M370", "M371", "M372"];

async fn route(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2040).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, SHOW).await?;
    focused(tab, BACK).await?;
    resize(tab, 960, 800).await
}

async fn open(tab: &Tab) -> Result<()> {
    focus_projected(tab, OPENER).await?;
    tab.press("Enter").await?;
    until(tab, "s.menu_demo.open").await?;
    focused(tab, FIRST).await
}

async fn canvas_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {id:?}")).await?;
    // A trusted canvas press hands keyboard input back to the canvas. Its
    // accessibility projection remains available for browser navigation.
    tab.wait_for(&format!(
        "document.activeElement === document.querySelector('canvas') && {} !== null",
        projected(id)
    ))
    .await
}

async fn point(tab: &Tab, id: &str, x_fraction: f64) -> Result<(f64, f64)> {
    let [x, y, width, height] = bounds(tab, id).await?;
    let [left, top, _, _] = tab.canvas_box().await?;
    Ok((left + x + width * x_fraction, top + y + height / 2.))
}

async fn keyboard(env: &Env, tab: &Tab) -> Result<Value> {
    for arrow in ["ArrowUp", "ArrowDown"] {
        focus_projected(tab, OPENER).await?;
        tab.press(arrow).await?;
        until(tab, "s.menu_demo.open").await?;
        focused(tab, FIRST).await?;
        tab.press("Escape").await?;
        focused(tab, OPENER).await?;
    }
    // Keep the pointer off the trigger while comparing the resting and open faces.
    tab.mouse_move(3., 48.).await?;
    focus_projected(tab, BACK).await?;
    let trigger = bounds(tab, OPENER).await?;
    let sample = [trigger[0] + trigger[2] * 0.3, trigger[1] + trigger[3] / 2.];
    let baseline = env.artifact("material-command-menu-trigger-rest.png");
    tab.screenshot(&baseline).await?;
    let resting = Raster::read(tab, baseline)
        .await?
        .sample(sample[0], sample[1])?;
    open(tab).await?;
    check_eq!(
        tab.eval(&format!(
            "{}?.getAttribute('aria-expanded')",
            projected(OPENER)
        ))
        .await?,
        "true",
        "opener remains expanded while its menu owns focus"
    );
    let tree = ax_tree(tab).await?;
    ax(&tree, "menu", "檔案動作")?;
    ax(&tree, "menuitem", "移到收件匣")?;
    check!(
        tree.iter()
            .any(|node| node["ignored"] == false && node["role"]["value"] == "separator"),
        "menu exposes the grouping separator"
    );
    tab.press("ArrowDown").await?;
    focused(tab, DISABLED).await?;
    check_eq!(
        tab.eval(&format!(
            "{}?.getAttribute('aria-disabled')",
            projected(DISABLED)
        ))
        .await?,
        "true",
        "the focused item still reports disabled"
    );
    for input in ["Enter", "Space"] {
        tab.press(input).await?;
        until(tab, "s.menu_demo.open && s.menu_demo.last === null").await?;
        focused(tab, DISABLED).await?;
    }
    let (x, y) = point(tab, DISABLED, 0.5).await?;
    tab.click(x, y).await?;
    until(tab, "s.menu_demo.open && s.menu_demo.last === null").await?;
    canvas_focus(tab, DISABLED).await?;
    tab.press("ArrowDown").await?;
    canvas_focus(tab, FIND).await?;
    focus_projected(tab, FIND).await?;
    focused(tab, FIND).await?;
    tab.press("End").await?;
    focused(tab, LAST).await?;
    tab.press("Home").await?;
    focused(tab, FIRST).await?;

    let panel = bounds(tab, PANEL).await?;
    let trigger = bounds(tab, OPENER).await?;
    check!(
        panel[1] >= trigger[1] + trigger[3],
        "the wide menu opens below its trigger"
    );
    check_eq!(panel[2], 240., "the preferred menu width is applied");
    let capture = env.artifact("material-command-menu-wide.png");
    tab.screenshot(&capture).await?;
    let raster = Raster::read(tab, capture).await?;
    check!(
        raster.sample(sample[0], sample[1])? != resting,
        "the expanded trigger retains a pressed layer while keyboard focus is in the menu"
    );
    let center = raster.sample(panel[0] + 3., panel[1] + panel[3] / 2.)?;
    let corner = raster.sample(panel[0], panel[1])?;
    check!(center != corner, "the rounded panel clips its top corner");

    tab.press("Enter").await?;
    until(
        tab,
        "!s.menu_demo.open && s.menu_demo.last === '移到收件匣'",
    )
    .await?;
    focused(tab, OPENER).await?;
    Ok(
        json!({"trigger":trigger,"panel":panel,"center_rgb":center,"corner_rgb":corner,"disabled_focus":true}),
    )
}

async fn dismissal(tab: &Tab) -> Result<Value> {
    open(tab).await?;
    tab.press("Tab").await?;
    until(tab, "!s.menu_demo.open").await?;
    focused(tab, OUTSIDE).await?;
    open(tab).await?;
    tab.press("Shift+Tab").await?;
    until(tab, "!s.menu_demo.open").await?;
    focused(tab, "menu-demo-bottom").await?;
    open(tab).await?;
    let [x, y, width, height] = bounds(tab, PANEL).await?;
    let target = bounds(tab, OUTSIDE).await?;
    let fraction = if target[0] + target[2] * 0.5 >= x + width {
        0.5
    } else {
        0.98
    };
    let [left, top, _, _] = tab.canvas_box().await?;
    let (click_x, click_y) = point(tab, OUTSIDE, fraction).await?;
    check!(
        click_x < left + x
            || click_x >= left + x + width
            || click_y < top + y
            || click_y >= top + y + height,
        "outside point clears the menu panel"
    );
    tab.click(click_x, click_y).await?;
    until(
        tab,
        "!s.menu_demo.open && s.menu_demo.outside_actions === 0",
    )
    .await?;
    canvas_focus(tab, OPENER).await?;
    tab.wait_for(&format!(
        "{}?.getAttribute('aria-expanded') === 'false'",
        projected(OPENER)
    ))
    .await
    .context("the opener exposes its collapsed state after pointer dismissal")?;
    Ok(
        json!({"tab_forward":OUTSIDE,"tab_backward":"menu-demo-bottom","outside_action_suppressed":true}),
    )
}

async fn compact(env: &Env, tab: &Tab) -> Result<Value> {
    for control in ["menu-demo-theme", "menu-demo-rtl", "menu-demo-large-text"] {
        activate(tab, control).await?;
    }
    resize(tab, 320, 240).await?;
    let [cx, cy, _, _] = tab.canvas_box().await?;
    let visible = [0., 0., 320., 240.];
    super::material_fab::touch_enabled(tab, true).await?;
    for _ in 0..10 {
        if contains(visible, bounds(tab, OPENER).await?) {
            break;
        }
        swipe_y(tab, cx + 160., cy + 210., cy + 132.).await?;
    }
    check!(
        contains(visible, bounds(tab, OPENER).await?),
        "the top launcher can be revealed by touch at 320 by 240 and 200% text"
    );
    let at = point(tab, OPENER, 0.5).await?;
    super::material_fab::touch(tab, "touchStart", Some(at)).await?;
    super::material_fab::touch(tab, "touchEnd", None).await?;
    until(tab, "s.menu_demo.open").await?;
    tab.press("Escape").await?;
    until(tab, "!s.menu_demo.open").await?;
    super::material_fab::touch_enabled(tab, false).await?;
    resize(tab, 960, 820).await?;
    activate(tab, "menu-demo-bottom").await?;
    resize(tab, 320, 480).await?;
    open(tab).await?;
    let panel = bounds(tab, PANEL).await?;
    let trigger = bounds(tab, OPENER).await?;
    check!(
        contains([8., 8., 304., 464.], panel),
        "the compact RTL panel is inside the safe viewport"
    );
    check!(
        panel[1] + panel[3] <= trigger[1],
        "the bottom trigger opens above at 320 dp"
    );
    let rename = bounds(tab, "menu-demo-rename").await?;
    check!(rename[3] > 48., "200 percent text wraps in a taller row");
    tab.press("End").await?;
    focused(tab, LAST).await?;
    let last = bounds(tab, LAST).await?;
    check!(
        contains(panel, last),
        "keyboard scroll reveals the final command"
    );
    tab.screenshot(&env.artifact("material-command-menu-compact.png"))
        .await?;
    tab.press("Escape").await?;
    until(tab, "!s.menu_demo.open").await?;
    focused(tab, OPENER).await?;
    let scroll_id = "menu-demo-preview-scroll";
    let status_id = "menu-demo-last";
    let scroller = bounds(tab, scroll_id).await?;
    let status_before = bounds(tab, status_id).await?;
    check!(
        scroller[1] + scroller[3] + 8. <= trigger[1],
        "the content clip respects the fixed trigger clearance"
    );
    check!(
        !contains(scroller, status_before),
        "the 200 percent command status needs scrolling in the short viewport"
    );
    let (x, y) = point(tab, scroll_id, 0.5).await?;
    tab.mouse_move(x, y).await?;
    tab.wheel(0., 800.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({status_id:?})[1] < {}",
        status_before[1]
    ))
    .await?;
    tab.settle().await?;
    let status_after = bounds(tab, status_id).await?;
    check!(
        contains(scroller, status_after),
        "the wheel reveals the whole status above the launcher: {status_after:?}"
    );
    check_eq!(
        bounds(tab, OPENER).await?,
        trigger,
        "the launcher keeps its bounds while the page scrolls"
    );
    tab.screenshot(&env.artifact("material-command-menu-compact-footer.png"))
        .await?;
    touch_last_command(tab, PANEL).await?;
    Ok(
        json!({"trigger":trigger,"panel":panel,"last":last,"wrapped_height":rename[3],
          "scroller":scroller,"status_before":status_before,"status_after":status_after,
          "state":state(tab).await?["menu_demo"]}),
    )
}

async fn swipe_y(tab: &Tab, x: f64, start: f64, end: f64) -> Result<()> {
    use super::material_fab::touch;
    touch(tab, "touchStart", Some((x, start))).await?;
    for fraction in [0.25, 0.5, 0.75, 1.] {
        touch(
            tab,
            "touchMove",
            Some((x, start + (end - start) * fraction)),
        )
        .await?;
    }
    touch(tab, "touchEnd", None).await
}

async fn touch_last_command(tab: &Tab, viewport: &str) -> Result<()> {
    use super::material_fab::{touch, touch_enabled};

    resize(tab, 320, 240).await?;
    open(tab).await?;
    let before = state(tab).await?["menu_demo"]["commands_executed"]
        .as_u64()
        .context("command count before touch scrolling")?;
    let area = bounds(tab, viewport).await?;
    let first = bounds(tab, FIRST).await?;
    let [cx, cy, _, _] = tab.canvas_box().await?;
    let x = cx + area[0] + area[2] * 0.6;
    let end = cy + area[1] + 3.;
    touch_enabled(tab, true).await?;
    for attempt in 0..12 {
        let y = if attempt == 0 {
            cy + first[1] + first[3] * 0.85
        } else {
            cy + area[1] + area[3] * 0.85
        };
        swipe_y(tab, x, y, end).await?;
        tab.settle().await?;
        let menu = &state(tab).await?["menu_demo"];
        check!(
            menu["open"] == true && menu["commands_executed"] == before,
            "a finger swipe scrolls the menu without activating a command"
        );
        if attempt == 0 {
            check!(
                bounds(tab, FIRST).await?[1] < first[1] - 8.,
                "a swipe starting inside the focused command moves the menu content"
            );
        }
        if contains(area, bounds(tab, LAST).await?) {
            break;
        }
    }
    check!(
        contains(area, bounds(tab, LAST).await?),
        "touch scrolling reveals the complete last command at 320 by 240"
    );
    touch(tab, "touchStart", Some(point(tab, LAST, 0.5).await?)).await?;
    touch(tab, "touchEnd", None).await?;
    until(tab, &format!("!s.menu_demo.open && s.menu_demo.commands_executed === {} && s.menu_demo.last === '顯示詳細資料'", before + 1)).await?;
    touch_enabled(tab, false).await
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 2084, 2.).await?;
    let mut report = json!({"browser":chrome.version});
    let result: Result<()> = async {
        step("M267", "named command menu keeps a disabled command focusable and rejects its activation");
        route(&tab, url).await.context("M267 route")?;
        report["adapter"] = tab.eval("(async()=>{const a=await navigator.gpu?.requestAdapter();if(!a)return null;const {isFallbackAdapter,vendor,architecture}=a.info;return {isFallbackAdapter,vendor,architecture};})()").await?;
        check!(report["adapter"]["isFallbackAdapter"].is_boolean(),
            "WebGPU adapter reports fallback status: {}", report["adapter"]);
        report["keyboard"] = keyboard(env, &tab).await.context("M267")?;
        step("M268", "Tab leaves the menu in both directions and outside clicks dismiss without activating the page");
        report["dismissal"] = dismissal(&tab).await.context("M268")?;
        step("M269", "short dark RTL menu flips above, wraps 200 percent text and keeps the bottom launcher clear of scrolling content");
        report["compact"] = compact(env, &tab).await.context("M269")?;
        check!(tab.errors().is_empty(), "no page errors: {:?}", tab.errors());
        Ok(())
    }.await;
    report["errors"] = json!(tab.errors());
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["state_at_failure"] = state(&tab).await.unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact("material-command-menu-failure.png"))
            .await;
    }
    env.write_json("browser-material-command-menu.json", &report)?;
    result
}

async fn vertical_groups(tab: &Tab, gap: f64) -> Result<[[f64; 4]; 3]> {
    let [first, second, third] = VERTICAL_GROUPS;
    tab.wait_for(&format!(
        "(() => {{ const [a,b,c] = [{first:?},{second:?},{third:?}].map(id => window.gallery.control_bounds(id));
            return a && b && c && Math.abs(b[1]-a[1]-a[3]-{gap}) < 0.2
                && Math.abs(c[1]-b[1]-b[3]-{gap}) < 0.2; }})()"
    )).await?;
    Ok([
        bounds(tab, first).await?,
        bounds(tab, second).await?,
        bounds(tab, third).await?,
    ])
}

async fn vertical_paint(
    env: &Env,
    tab: &Tab,
    photo: &str,
    group: [f64; 4],
    thumb: Option<[f64; 4]>,
) -> Result<Value> {
    tab.settle().await?;
    let fixture = state(tab).await?;
    let [red, green, blue, alpha]: [u8; 4] =
        serde_json::from_value(fixture["menu_demo"]["palette"][0].clone())
            .context("vertical menu exposes its group paint token")?;
    check_eq!(alpha, 255, "the palette uses opaque group paint");
    let path = env.artifact(&format!("material-vertical-menu-{photo}.png"));
    tab.screenshot(&path).await?;
    let raster = Raster::read(tab, path).await?;
    let [x, y, width, height] = group;
    let fill = raster.sample(x + width / 2., y + height / 2.)?;
    let inset = if fixture["menu_demo"]["rtl"] == true {
        width - 2.
    } else {
        2.
    };
    let edge = raster.sample(x + inset, y + height / 2.)?;
    check_eq!(
        edge,
        [red, green, blue],
        "the group paints its Material palette"
    );
    let thumb_color = if let Some([x, y, width, height]) = thumb {
        let [red, green, blue, _]: [u8; 4] =
            serde_json::from_value(fixture["menu_demo"]["palette"][1].clone())
                .context("Vibrant menu exposes its scrollbar paint token")?;
        let ink = raster.sample(x + width / 2., y + height / 2.)?;
        check_eq!(
            ink,
            [red, green, blue],
            "the scrollbar paints its contrasted token"
        );
        Some(ink)
    } else {
        None
    };
    Ok(json!({
        "group": group,
        "color": edge,
        "center": fill,
        "thumb_color": thumb_color,
        "commands_at_capture": fixture["menu_demo"]["commands_executed"],
    }))
}

async fn vertical_standard(env: &Env, tab: &Tab) -> Result<Value> {
    open(tab).await?;
    let boxes = vertical_groups(tab, 2.).await?;
    let tree = ax_tree(tab).await?;
    ax(&tree, "menu", "檔案動作")?;
    for (id, label) in VERTICAL_GROUPS.into_iter().zip(["檔案", "整理", "資訊"]) {
        ax(&tree, "group", label)?;
        check_eq!(
            tab.eval(&format!(
                "{}?.contains({})",
                projected(PANEL),
                projected(id)
            ))
            .await?,
            json!(true),
            "the named group belongs to the menu's accessibility projection"
        );
    }
    tab.press("ArrowDown").await?;
    focused(tab, DISABLED).await?;
    tab.press("Enter").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.commands_executed === 0",
    )
    .await?;
    tab.press("ArrowDown").await?;
    focused(tab, FIND).await?;
    tab.press("ArrowDown").await?;
    focused(tab, "menu-demo-rename").await?;
    let paint = vertical_paint(env, tab, "standard", boxes[0], None).await?;
    check_eq!(
        tab.eval(&format!(
            "window.gallery.control_bounds({THUMB:?}).length === 0"
        ))
        .await?,
        json!(true),
        "a fitting menu needs no scrollbar"
    );
    tab.press("End").await?;
    focused(tab, LAST).await?;
    tab.press("Enter").await?;
    until(
        tab,
        "!s.menu_demo.open && s.menu_demo.commands_executed === 1 && s.menu_demo.last === '顯示詳細資料'",
    )
    .await?;
    focused(tab, OPENER).await?;
    Ok(json!({"groups":boxes,"paint":paint,"last":"顯示詳細資料"}))
}

async fn vertical_vibrant(env: &Env, tab: &Tab) -> Result<Value> {
    activate(tab, "menu-demo-vibrant").await?;
    activate(tab, "menu-demo-groups").await?;
    until(tab, "s.menu_demo.vibrant && !s.menu_demo.grouped").await?;
    open(tab).await?;
    let group = bounds(tab, VERTICAL_GROUPS[0]).await?;
    check!(
        contains(group, bounds(tab, FIRST).await?) && contains(group, bounds(tab, LAST).await?),
        "one group contains all commands"
    );
    let mut paint = vertical_paint(env, tab, "vibrant", group, None).await?;
    let face = bounds(tab, "menu-demo-copy-face").await?;
    // Both probes sit above the label ink. The pointer lands at the first probe.
    let near = [face[0] + face[2] * 0.18, face[1] + 10.];
    let far = [face[0] + face[2] * 0.85, near[1]];
    let resting = Raster::read(tab, env.artifact("material-vertical-menu-vibrant.png")).await?;
    let base = resting.sample(far[0], far[1])?;
    check_eq!(
        resting.sample(near[0], near[1])?,
        base,
        "both padding probes start on the same group surface"
    );
    let [cx, cy, _, _] = tab.canvas_box().await?;
    super::material_menus_expressive::freeze_clock(tab).await?;
    tab.mouse_move(cx + near[0], cy + near[1]).await?;
    tab.mouse_down().await?;
    // Present the contact at time zero before advancing its animation.
    super::material_menus_expressive::tick(tab, 0).await?;
    for (time, frame, covered) in [(45, "early", false), (300, "held", true)] {
        super::material_menus_expressive::tick(tab, time).await?;
        let path = env.artifact(&format!("material-vertical-menu-{frame}-press.png"));
        tab.screenshot(&path).await?;
        let raster = Raster::read(tab, path).await?;
        let start = raster.sample(near[0], near[1])?;
        let end = raster.sample(far[0], far[1])?;
        check!(
            start != base,
            "the contact point paints during {frame}: {start:?}, resting {base:?}"
        );
        check!(if covered { end == start } else { end == base },
            "the far padding changes only after the wave arrives at {frame}: {start:?}, {end:?}, resting {base:?}");
    }
    tab.mouse_up().await?;
    tab.eval("delete performance.now").await?;
    until(
        tab,
        "!s.menu_demo.open && s.menu_demo.commands_executed === 2 && s.menu_demo.last === '建立副本'",
    )
    .await?;
    canvas_focus(tab, OPENER)
        .await
        .context("the trusted click returns focus to the trigger through the canvas")?;
    let after = state(tab).await?;
    paint["pointer_command"] = json!({
        "before_count": paint["commands_at_capture"],
        "after_count": after["menu_demo"]["commands_executed"],
        "focus": after["focused"],
        "last": after["menu_demo"]["last"],
    });
    open(tab)
        .await
        .context("the projected trigger keeps focus when it reopens from the canvas")?;
    paint["reopen_focus"] = state(tab).await?["focused"].clone();
    tab.press("Tab").await?;
    until(tab, "!s.menu_demo.open").await?;
    focused(tab, OUTSIDE).await?;
    paint["tab_focus"] = state(tab).await?["focused"].clone();

    // An actual focus change to the surrounding page must still leave Surface.
    tab.eval(
        "(() => { const button = document.createElement('button');
            button.id = 'menu-demo-host-focus'; button.textContent = 'Host action';
            document.body.append(button); button.focus(); })()",
    )
    .await?;
    until(tab, "s.focused === null").await?;
    let host_focus = tab.eval("document.activeElement.id").await?;
    check_eq!(
        host_focus,
        "menu-demo-host-focus",
        "the surrounding page keeps its focus"
    );
    paint["external_focus"] = json!({
        "element": host_focus,
        "surface_focus": state(tab).await?["focused"],
    });
    tab.eval("document.getElementById('menu-demo-host-focus').remove()")
        .await?;
    Ok(paint)
}

async fn vertical_overflow(env: &Env, tab: &Tab) -> Result<Value> {
    for control in [
        "menu-demo-groups",
        "menu-demo-theme",
        "menu-demo-rtl",
        "menu-demo-large-text",
    ] {
        activate(tab, control).await?;
    }
    focus_projected(tab, BACK).await?;
    resize(tab, 320, 500).await?;
    let body = [0., 0., 320., 500.];
    let start = bounds(tab, OUTSIDE).await?;
    check!(
        !contains(body, start),
        "the long settings initially clip the outside action"
    );
    let before = state(tab).await?["menu_demo"]["outside_actions"]
        .as_u64()
        .context("outside activation count")?;
    let [cx, cy, _, _] = tab.canvas_box().await?;
    super::material_fab::touch_enabled(tab, true).await?;
    for _ in 0..8 {
        if contains(body, bounds(tab, OUTSIDE).await?) {
            break;
        }
        swipe_y(
            tab,
            cx + body[0] + body[2] / 2.,
            cy + body[1] + body[3] - 10.,
            cy + body[1] + 10.,
        )
        .await?;
        tab.settle().await?;
    }
    check!(
        contains(body, bounds(tab, OUTSIDE).await?),
        "a touch swipe reveals the entire outside action at 320 by 500"
    );
    check!(
        contains(body, bounds(tab, OPENER).await?),
        "the top launcher is reachable beside the exposed outside action"
    );
    check_eq!(
        state(tab).await?["menu_demo"]["outside_actions"],
        before,
        "swiping does not activate a control"
    );
    let at = point(tab, OUTSIDE, 0.5).await?;
    super::material_fab::touch(tab, "touchStart", Some(at)).await?;
    super::material_fab::touch(tab, "touchEnd", None).await?;
    until(
        tab,
        &format!("s.menu_demo.outside_actions === {}", before + 1),
    )
    .await?;
    super::material_fab::touch_enabled(tab, false).await?;
    resize(tab, 960, 1120).await?;
    activate(tab, "menu-demo-bottom").await?;
    until(
        tab,
        "s.dark && s.menu_demo.grouped && s.menu_demo.vibrant &&
          s.menu_demo.rtl && s.menu_demo.text_scale === 2 && s.menu_demo.bottom_anchor",
    )
    .await?;
    open(tab).await?;
    vertical_groups(tab, 2.).await?;
    resize(tab, 320, 480).await?;
    focused(tab, FIRST).await?;
    let groups = vertical_groups(tab, 0.).await?;
    let panel = bounds(tab, PANEL).await?;
    let viewport = bounds(tab, VERTICAL_VIEWPORT).await?;
    let content = bounds(tab, "menu-demo-panel-content").await?;
    let trigger = bounds(tab, OPENER).await?;
    let top_thumb = bounds(tab, THUMB).await?;
    let scroll_y = format!(
        "JSON.parse(window.gallery.export_dom()).dom.nodes
            .find(node => node.stable_id === {VERTICAL_VIEWPORT:?})?.style.scroll_y"
    );
    let scroll_before = tab
        .eval(&scroll_y)
        .await?
        .as_f64()
        .context("read the menu scroll offset")?;
    check!(
        contains([8., 8., 304., 464.], panel) && panel[1] + panel[3] <= trigger[1],
        "the short RTL popup flips above its trigger and stays inside the viewport"
    );
    check!(
        contains(panel, top_thumb) && top_thumb[0] < panel[0] + panel[2] / 2.,
        "the overflow thumb is inside the logical trailing edge"
    );
    let rename = bounds(tab, "menu-demo-rename").await?;
    check!(
        rename[3] > 48.,
        "large Chinese label wraps instead of truncating"
    );
    tab.press("End").await?;
    focused(tab, LAST).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({THUMB:?})?.[1] > {}",
        top_thumb[1]
    ))
    .await?;
    let bottom_thumb = bounds(tab, THUMB).await?;
    let last = bounds(tab, LAST).await?;
    let scroll_after = tab
        .eval(&scroll_y)
        .await?
        .as_f64()
        .context("read the revealed scroll offset")?;
    let thumb_height = ((viewport[3] - 8.) * viewport[3] / content[3]).max(16.);
    check!(
        contains(viewport, last)
            && contains(panel, bottom_thumb)
            && [top_thumb, bottom_thumb]
                .iter()
                .all(|thumb| (thumb[3] - thumb_height).abs() <= 1.)
            && scroll_after > scroll_before,
        "keyboard reveal scrolls the menu and moves the proportionally sized thumb"
    );
    let paint = vertical_paint(
        env,
        tab,
        "dark-rtl",
        bounds(tab, VERTICAL_GROUPS[2]).await?,
        Some(bottom_thumb),
    )
    .await?;
    check_eq!(
        bounds(tab, OPENER).await?,
        trigger,
        "scrolling only moves content inside the menu"
    );
    resize(tab, 960, 1120).await?;
    focused(tab, LAST).await?;
    let restored_groups = vertical_groups(tab, 2.)
        .await
        .context("the expanded window restores the normal group gaps")?;
    let [trigger_x, trigger_y, trigger_width, _] = bounds(tab, OPENER).await?;
    let restored_panel = bounds(tab, PANEL).await?;
    let [panel_x, panel_y, panel_width, panel_height] = restored_panel;
    check!(
        contains([8., 8., 944., 1104.], restored_panel)
            && (panel_x + panel_width - trigger_x - trigger_width).abs() <= 1.
            && (trigger_y - panel_y - panel_height - 4.).abs() <= 1.,
        "the expanded popup moves with its RTL bottom trigger"
    );
    tab.wait_for(&format!("({scroll_y}) === 0")).await?;
    let restored_scroll = tab.eval(&scroll_y).await?;
    check!(
        contains(
            bounds(tab, VERTICAL_VIEWPORT).await?,
            bounds(tab, LAST).await?
        ),
        "the last focused item stays visible after restoring the group gaps"
    );
    let restored_thumb = tab
        .eval(&format!(
            "Array.from(window.gallery.control_bounds({THUMB:?}))"
        ))
        .await?;
    check_eq!(
        restored_thumb,
        json!([]),
        "the scrollbar leaves once the menu fits again"
    );
    tab.press("Escape").await?;
    until(tab, "!s.menu_demo.open").await?;
    focused(tab, OPENER).await?;
    touch_last_command(tab, VERTICAL_VIEWPORT).await?;
    Ok(
        json!({"panel":panel,"viewport":viewport,"content":content,"rename":rename,
              "trigger":trigger,"groups":groups,"last":last,
              "scroll":[scroll_before,scroll_after],"thumb_top":top_thumb,
              "thumb_bottom":bottom_thumb,"paint":paint,"restored_groups":restored_groups,
              "restored_panel":restored_panel,"restored_scroll":restored_scroll,
              "restored_thumb":restored_thumb}),
    )
}

pub(super) async fn run_vertical(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 2444, 2.).await?;
    let mut report = json!({"browser":chrome.version});
    let result: Result<()> = async {
        step(VERTICAL_STEPS[0], "Standard uses three named groups and two gaps with real keyboard navigation");
        tab.goto(url).await?;
        crate::smoke::ready(&tab, "gallery").await?;
        resize(&tab, 960, 2400).await?;
        activate(&tab, "section-2").await?;
        until(&tab, "s.section === 2").await?;
        activate(&tab, VERTICAL_SHOW).await?;
        focused(&tab, BACK).await?;
        resize(&tab, 960, 1120).await?;
        report["adapter"] = tab.eval("(async()=>{const a=await navigator.gpu?.requestAdapter();if(!a)return null;const {isFallbackAdapter,vendor,architecture}=a.info;return {isFallbackAdapter,vendor,architecture};})()").await?;
        check!(report["adapter"]["isFallbackAdapter"].is_boolean(), "WebGPU reports fallback status");
        report["standard"] = vertical_standard(env, &tab).await?;
        step(VERTICAL_STEPS[1], "Vibrant paints one group, takes a trusted click and returns Tab focus to the page");
        report["vibrant"] = vertical_vibrant(env, &tab).await?;
        step(VERTICAL_STEPS[2], "short dark RTL removes gaps and shows a scrollbar that follows trusted keys");
        report["overflow"] = vertical_overflow(env, &tab).await?;
        check!(tab.errors().is_empty(), "no page errors: {:?}", tab.errors());
        Ok(())
    }.await;
    report["errors"] = json!(tab.errors());
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["state_at_failure"] = state(&tab).await.unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact("material-vertical-menu-failure.png"))
            .await;
    }
    env.write_json("browser-material-vertical-menu.json", &report)?;
    result
}
