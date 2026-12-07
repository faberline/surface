//! Wide Material Expressive command submenu acceptance in the real gallery.

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, projected,
    resize,
};
use super::{state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

const SHOW: &str = "menu-demo-expressive-show";
const BACK: &str = "menu-demo-back";
const OPENER: &str = "menu-demo-opener";
const MENU: &str = "menu-demo-panel";
const SUBMENU: &str = "menu-demo-export-panel";
const SUBMENU_ROW: &str = "menu-demo-export";
const PDF: &str = "menu-demo-export-pdf";
const DISABLED: &str = "menu-demo-export-csv";
const OUTSIDE: &str = "menu-demo-list";
const CLOCK: &str = "__surfaceExpressiveMenuTestMs";

pub(super) const STEPS: [&str; 1] = ["M470"];

async fn route(tab: &Tab, url: &str) -> Result<()> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 2600).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, SHOW).await?;
    until(tab, "s.menu_demo.expressive === true").await?;
    focused(tab, BACK).await?;
    resize(tab, 960, 800).await
}

async fn open(tab: &Tab) -> Result<()> {
    focus_projected(tab, OPENER).await?;
    tab.press("Enter").await?;
    until(tab, "s.menu_demo.open").await?;
    focused(tab, SUBMENU_ROW).await
}

async fn open_child(tab: &Tab) -> Result<()> {
    tab.press("ArrowRight").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === 'menu-demo-export'",
    )
    .await?;
    focused(tab, PDF).await
}

async fn pointer_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await?;
    let item = projected(id);
    tab.wait_for(&format!(
        "document.activeElement === document.querySelector('canvas') || document.activeElement === {item}"
    ))
    .await
}

pub(super) async fn freeze_clock(tab: &Tab) -> Result<()> {
    tab.eval(&format!(
        r#"(() => {{
            const origin = performance.now();
            window.{CLOCK} = 0;
            Object.defineProperty(performance, "now", {{
                configurable: true,
                value: () => origin + window.{CLOCK}
            }});
            return true;
        }})()"#
    ))
    .await?;
    tab.settle().await
}

pub(super) async fn tick(tab: &Tab, ms: u32) -> Result<()> {
    tab.eval(&format!("window.{CLOCK} += {ms}; true")).await?;
    tab.settle().await
}

async fn motion(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["menu_demo"].clone())
}

async fn advance_progress(tab: &Tab, field: &str, target: f64) -> Result<()> {
    for _ in 0..125 {
        tick(tab, 16).await?;
        let value = motion(tab).await?;
        let progress = value[field]
            .as_f64()
            .with_context(|| format!("Expressive {field} paint progress"))?;
        if (target == 0.0 && progress == 0.0) || (target == 1.0 && progress == 1.0) {
            return Ok(());
        }
    }
    bail!("Expressive {field} did not reach progress {target}")
}

async fn capture_motion(
    tab: &Tab,
    env: &Env,
    name: &str,
    field: &str,
    opening: bool,
) -> Result<Value> {
    let mut sample = None;
    for _ in 0..125 {
        tick(tab, 16).await?;
        let value = motion(tab).await?;
        let progress = value[field]
            .as_f64()
            .with_context(|| format!("Expressive {field} paint progress"))?;
        if progress > 0.0 && progress < 1.0 {
            let at_ms = tab.eval(&format!("window.{CLOCK}")).await?;
            sample = Some((at_ms, value));
            break;
        }
    }
    let (at_ms, value) =
        sample.context("animation never exposed an intermediate paint progress")?;
    let screenshot = format!("material-menu-expressive-{name}.png");
    let path = env.artifact(&screenshot);
    tab.screenshot(&path).await?;
    let progress = value[field].as_f64().unwrap_or_default();
    check!(
        progress > 0.0 && progress < 1.0,
        "captured a visible submenu transition sample"
    );
    if opening && field == "submenu_progress" {
        check!(
            value["active_submenu"] == "menu-demo-export",
            "opening transition retains the Expressive child owner"
        );
    } else if opening {
        check!(
            value["open"] == true,
            "opening transition retains the parent menu"
        );
    }
    Ok(
        json!({"at_ms":at_ms,"progress_field":field,"progress":progress,"screenshot":screenshot,"state":value}),
    )
}

async fn outside_point(tab: &Tab) -> Result<(f64, f64)> {
    let list = bounds(tab, OUTSIDE).await?;
    let menu = bounds(tab, MENU).await?;
    let child = bounds(tab, SUBMENU).await?;
    let [left, top, _, _] = tab.canvas_box().await?;
    for fraction in [0.5, 0.1, 0.9] {
        let x = left + list[0] + list[2] * fraction;
        let y = top + list[1] + list[3] * 0.5;
        let point = [x - left, y - top, 0., 0.];
        let inside = [menu, child].into_iter().any(|panel| {
            point[0] >= panel[0]
                && point[0] < panel[0] + panel[2]
                && point[1] >= panel[1]
                && point[1] < panel[1] + panel[3]
        });
        if !inside {
            return Ok((x, y));
        }
    }
    bail!("the list has no tested point outside both Expressive menu panels")
}

async fn journey(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        STEPS[0],
        "wide Expressive submenu keeps child content, motion, focus, and one activation",
    );
    freeze_clock(tab).await?;
    open(tab).await?;
    until(tab, "s.menu_demo.menu_progress === 0").await?;
    let menu_opening_motion =
        capture_motion(tab, env, "wide-menu-opening", "menu_progress", true).await?;
    advance_progress(tab, "menu_progress", 1.0).await?;
    check_eq!(
        state(tab).await?["menu_demo"]["expressive"],
        json!(true),
        "the selected gallery menu is Expressive"
    );

    tab.press("ArrowRight").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === 'menu-demo-export' && s.menu_demo.submenu_progress === 0",
    )
    .await?;
    focused(tab, PDF).await?;
    let closed_child_ax = ax_tree(tab).await?;
    let parent_item = ax(&closed_child_ax, "menuitem", "匯出選項")?;
    check_eq!(
        ax_property(parent_item, "expanded"),
        Some(&json!(true)),
        "the opened Expressive child reports its expanded parent row"
    );
    let child_open_ax = ax_tree(tab).await?;
    ax(&child_open_ax, "menu", "匯出選項")?;
    check!(
        ax(&child_open_ax, "menu", "檔案動作").is_ok(),
        "the Expressive parent menu keeps its accessible name"
    );
    let pdf_ax = ax(&child_open_ax, "menuitem", "匯出 PDF")?;
    check!(
        pdf_ax["description"]["value"]
            .as_str()
            .is_some_and(|description| description.contains("保留文件版面")),
        "Chrome exposes the PDF supporting text as its description"
    );
    let disabled_ax = ax(&child_open_ax, "menuitem", "匯出 CSV")?;
    check_eq!(
        ax_property(disabled_ax, "disabled"),
        Some(&json!(true)),
        "the Expressive CSV child exposes its disabled state"
    );
    check!(
        child_open_ax
            .iter()
            .any(|node| { node["ignored"] == false && node["role"]["value"] == "separator" }),
        "the named parent group separator remains semantic"
    );
    let detail = tab
        .eval(&format!(
            r#"(() => {{
              const item = {pdf};
              const described = (item?.getAttribute('aria-describedby') ?? '').split(/\s+/).filter(Boolean);
              const description = document.querySelector('[data-surface-id="menu-demo-export-pdf-description"]');
              const trailing = document.querySelector('[data-surface-id="menu-demo-export-pdf-trailing-label"]');
              return {{
                item: item?.textContent?.replace(/\s+/g, ' ').trim(),
                description: description?.textContent?.replace(/\s+/g, ' ').trim(),
                description_referenced: !!description && described.includes(description.id),
                trailing: trailing?.textContent?.replace(/\s+/g, ' ').trim()
              }};
            }})()"#,
            pdf = projected(PDF)
        ))
        .await?;
    check_eq!(
        detail["description"],
        json!("保留文件版面"),
        "the PDF detail subnode retains its visible supporting text"
    );
    check_eq!(
        detail["description_referenced"],
        json!(true),
        "the PDF item references its supporting text"
    );
    check_eq!(
        detail["trailing"],
        json!("Cmd+E"),
        "the PDF item retains its trailing shortcut label"
    );

    let parent_box = bounds(tab, MENU).await?;
    let child_box = bounds(tab, SUBMENU).await?;
    let pdf_box = bounds(tab, PDF).await?;
    let parent_label = bounds(tab, "menu-demo-export-label").await?;
    let pdf_label = bounds(tab, "menu-demo-export-pdf-label").await?;
    let pdf_support = bounds(tab, "menu-demo-export-pdf-description").await?;
    check!(
        parent_label[3] == 20. && pdf_label[3] == 20. && pdf_support[3] == 16.,
        "single-line Expressive commands use a 20 dp label and a 16 dp description: {parent_label:?}, {pdf_label:?}, {pdf_support:?}"
    );
    let canvas = tab.canvas_box().await?;
    check!(
        contains([0., 0., canvas[2], canvas[3]], parent_box),
        "the wide Expressive parent panel stays within the Canvas"
    );
    check!(
        contains([0., 0., canvas[2], canvas[3]], child_box) && contains(child_box, pdf_box),
        "the visible Expressive child and PDF row stay inside the Canvas and child panel"
    );
    check!(
        child_box[0] < parent_box[0]
            || child_box[1] < parent_box[1]
            || child_box[0] + child_box[2] > parent_box[0] + parent_box[2]
            || child_box[1] + child_box[3] > parent_box[1] + parent_box[3],
        "the child panel extends beyond the parent panel without clipping its rows"
    );

    let opening_motion = capture_motion(tab, env, "wide-opening", "submenu_progress", true).await?;
    advance_progress(tab, "submenu_progress", 1.0).await?;
    let open_path = env.artifact("material-menu-expressive-wide-open.png");
    tab.screenshot(&open_path).await?;
    let opened = ax_tree(tab).await?;
    check_eq!(
        ax_property(ax(&opened, "menuitem", "匯出選項")?, "expanded"),
        Some(&json!(true)),
        "the settled open child remains expanded"
    );

    let disabled_before = state(tab).await?["menu_demo"]["commands_executed"].clone();
    tab.press("ArrowDown").await?;
    focused(tab, DISABLED).await?;
    tab.press("Enter").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === 'menu-demo-export'",
    )
    .await?;
    focused(tab, DISABLED).await?;
    check_eq!(
        state(tab).await?["menu_demo"]["commands_executed"],
        disabled_before,
        "the disabled child does not run by keyboard"
    );

    tab.press("Escape").await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === null",
    )
    .await?;
    let child_closing_motion =
        capture_motion(tab, env, "wide-child-closing", "submenu_progress", false).await?;
    focused(tab, SUBMENU_ROW).await?;
    tab.wait_for(&format!("{} === null", projected(PDF)))
        .await?;
    let closing_progress = motion(tab).await?["submenu_progress"].clone();
    open_child(tab).await?;
    check_eq!(
        motion(tab).await?["submenu_progress"],
        closing_progress,
        "reopening the child reverses from the visible pose at the same animation time"
    );
    advance_progress(tab, "submenu_progress", 1.0).await?;
    tab.press("Escape").await?;
    until(tab, "s.menu_demo.active_submenu === null").await?;
    advance_progress(tab, "submenu_progress", 0.0).await?;
    focused(tab, SUBMENU_ROW).await?;
    let returned = ax_tree(tab).await?;
    check_eq!(
        ax_property(ax(&returned, "menuitem", "匯出選項")?, "expanded"),
        Some(&json!(false)),
        "Escape closes one Expressive layer and returns focus to its parent row"
    );

    tab.press("Escape").await?;
    until(tab, "!s.menu_demo.open").await?;
    let menu_closing_motion =
        capture_motion(tab, env, "wide-menu-closing", "menu_progress", false).await?;
    advance_progress(tab, "menu_progress", 0.0).await?;
    focused(tab, OPENER).await?;

    open(tab).await?;
    advance_progress(tab, "menu_progress", 1.0).await?;
    let [left, top, _, _] = tab.canvas_box().await?;
    let parent_row = bounds(tab, SUBMENU_ROW).await?;
    tab.click(
        left + parent_row[0] + parent_row[2] * 0.5,
        top + parent_row[1] + parent_row[3] * 0.5,
    )
    .await?;
    until(
        tab,
        "s.menu_demo.open && s.menu_demo.active_submenu === 'menu-demo-export'",
    )
    .await?;
    pointer_focus(tab, PDF).await?;
    advance_progress(tab, "submenu_progress", 1.0).await?;
    let count = state(tab).await?["menu_demo"]["commands_executed"]
        .as_u64()
        .context("Expressive command action counter")?;
    let row = bounds(tab, PDF).await?;
    tab.click(left + row[0] + row[2] * 0.5, top + row[1] + row[3] * 0.5)
        .await?;
    until(
        tab,
        &format!(
            "!s.menu_demo.open && s.menu_demo.commands_executed === {} && s.menu_demo.submenu_exported",
            count + 1
        ),
    )
    .await?;
    pointer_focus(tab, OPENER).await?;
    check_eq!(
        state(tab).await?["menu_demo"]["commands_executed"],
        json!(count + 1),
        "one trusted pointer activation runs the PDF command exactly once"
    );
    advance_progress(tab, "submenu_progress", 0.0).await?;
    advance_progress(tab, "menu_progress", 0.0).await?;
    pointer_focus(tab, OPENER).await?;

    open(tab).await?;
    advance_progress(tab, "menu_progress", 1.0).await?;
    open_child(tab).await?;
    advance_progress(tab, "submenu_progress", 1.0).await?;
    tab.press("Tab").await?;
    until(tab, "!s.menu_demo.open && s.focused === 'menu-demo-list'").await?;
    advance_progress(tab, "submenu_progress", 0.0).await?;
    advance_progress(tab, "menu_progress", 0.0).await?;
    focused(tab, OUTSIDE).await?;
    open(tab).await?;
    advance_progress(tab, "menu_progress", 1.0).await?;
    open_child(tab).await?;
    advance_progress(tab, "submenu_progress", 1.0).await?;
    let (x, y) = outside_point(tab).await?;
    tab.click(x, y).await?;
    until(
        tab,
        "!s.menu_demo.open && s.menu_demo.outside_actions === 0",
    )
    .await?;
    advance_progress(tab, "submenu_progress", 0.0).await?;
    advance_progress(tab, "menu_progress", 0.0).await?;
    pointer_focus(tab, OPENER).await?;

    tab.cdp(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    )
    .await?;
    tab.wait_for("matchMedia('(prefers-reduced-motion: reduce)').matches")
        .await?;
    open(tab).await?;
    until(tab, "s.menu_demo.menu_progress === 1").await?;
    open_child(tab).await?;
    until(tab, "s.menu_demo.submenu_progress === 1").await?;
    tab.press("Escape").await?;
    until(
        tab,
        "s.menu_demo.active_submenu === null && s.menu_demo.submenu_progress === 0",
    )
    .await?;
    focused(tab, SUBMENU_ROW).await?;
    tab.press("Escape").await?;
    until(tab, "!s.menu_demo.open && s.menu_demo.menu_progress === 0").await?;
    focused(tab, OPENER).await?;

    let report = json!({
        "browser": {"viewport": [960, 800], "device_pixel_ratio": tab.eval("window.devicePixelRatio").await?},
        "expressive": true,
        "parent": parent_box,
        "child": child_box,
        "pdf": pdf_box,
        "detail": detail,
        "opening_motion": opening_motion,
        "menu_opening_motion": menu_opening_motion,
        "child_closing_motion": child_closing_motion,
        "child_reverses_from_intermediate_pose": true,
        "reduced_motion_settles": true,
        "menu_closing_motion": menu_closing_motion,
        "screenshots": ["material-menu-expressive-wide-open.png"],
        "disabled_keyboard_action": false,
        "pointer_export_actions": 1,
        "escape_focus_return": [SUBMENU_ROW, OPENER],
        "tab_exit": OUTSIDE,
        "outside_action": 0,
        "state": state(tab).await?["menu_demo"],
    });
    Ok(report)
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 800, 2.0).await?;
    route(&tab, url).await?;
    let report = match journey(env, &tab).await {
        Ok(report) => report,
        Err(error) => {
            let _ = tab
                .screenshot(&env.artifact("material-menu-expressive-failure.png"))
                .await;
            let _ = env.write_json(
                "browser-material-menus-expressive-failure.json",
                &json!({
                    "error": format!("{error:#}"),
                    "state": state(&tab).await.unwrap_or(Value::Null),
                    "ax": ax_tree(&tab).await.unwrap_or_default(),
                    "page_errors": tab.errors(),
                }),
            );
            return Err(error);
        }
    };
    check!(
        tab.errors().is_empty(),
        "browser errors: {:?}",
        tab.errors()
    );
    env.write_json("browser-material-menus-expressive.json", &report)?;
    Ok(())
}
