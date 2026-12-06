//! M474: trusted touch ownership and top app bar visibility.

use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};
use anyhow::{Context, Result};
use serde_json::{json, Value};

const SCROLL: &str = "app-bar-demo-scroll";
const BAR: &str = "app-bar-demo-bar";
const ACTION: &str = "app-bar-demo-action";
const HIDE: &str = "app-bar-demo-hide-on-scroll";
const DIRECTION: &str = "app-bar-demo-rtl";

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.app_bar)")).await?;
    tab.settle().await
}

async fn app(tab: &Tab) -> Result<Value> {
    Ok(state(tab).await?["app_bar"].clone())
}

fn number(value: &Value, key: &str) -> Result<f64> {
    value[key]
        .as_f64()
        .with_context(|| format!("missing {key}"))
}

async fn touch(tab: &Tab, kind: &str, at: Option<(f64, f64)>) -> Result<()> {
    let points = at.map_or_else(|| json!([]), |(x, y)| json!([{ "id": 1, "x": x, "y": y }]));
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type": kind, "touchPoints": points}),
    )
    .await?;
    tab.settle().await
}

fn projected(id: &str) -> String {
    format!(
        "document.querySelector({})",
        js(format!("#surface-accessibility [data-surface-id=\"{id}\"]"))
    )
}

async fn focus(tab: &Tab, id: &str) -> Result<()> {
    let element = projected(id);
    tab.wait_for(&format!("{element} !== null")).await?;
    tab.eval(&format!("{element}.focus()")).await?;
    until(tab, &format!("s.focused === {}", js(id))).await
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<()> {
    tab.screenshot(&env.artifact(name)).await
}

async fn run_profile(env: &Env, tab: &Tab) -> Result<Value> {
    step(
        "M474",
        "trusted touch hides and reveals the top bar before scrolling content",
    );
    tab.viewport(960, 804).await?;
    tab.wait_for("(() => {const v=JSON.parse(window.gallery.export_dom()).layout?.viewport;return v?.width===960 && v?.height===760})()").await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "app-bar-demo-show").await?;
    ready(tab, "d.kind === 'small'").await?;
    click(tab, HIDE).await?;
    ready(tab, "d.hide_on_scroll && d.full_bar_height > 0 && d.visible_fraction === 1 && d.body_offset === 0").await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    tab.eval(r#"(() => {
        window.appBarTouchTrace = [];
        for (const kind of ['pointerdown','pointermove','pointerup','pointercancel']) {
            document.addEventListener(kind, e => {
                if (e.target?.id === 'surface') window.appBarTouchTrace.push({kind,device:e.pointerType,trusted:e.isTrusted});
            }, {capture:true,passive:true});
        }
    })()"#).await?;
    let before = app(tab).await?;
    let height = number(&before, "full_bar_height")?;
    let scroll = point(tab, SCROLL).await?;
    let x = scroll.canvas[0] + scroll.b[0] + scroll.b[2] * 0.5;
    let y = scroll.canvas[1] + scroll.b[1] + scroll.b[3] * 0.75;
    check!(
        y - (height + 85.) > scroll.canvas[1] + scroll.b[1],
        "results viewport has enough room for one touch drag"
    );
    let initial_bar = point(tab, BAR).await?.b;
    capture(env, tab, "material-app-bar-touch-start.png").await?;

    // Cancel from a genuine intermediate pose; no endpoint settle is allowed.
    touch(tab, "touchStart", Some((x, y))).await?;
    touch(tab, "touchMove", Some((x, y - height * 0.35))).await?;
    ready(tab, "d.visible_fraction > 0.1 && d.visible_fraction < 0.95").await?;
    let cancelled_preview = app(tab).await?;
    touch(tab, "touchCancel", None).await?;
    ready(tab, "d.visible_fraction === 1 && d.body_offset === 0").await?;
    let after_cancel = app(tab).await?;
    check_eq!(
        after_cancel["actions"],
        before["actions"],
        "cancel does not activate a bar action"
    );

    focus(tab, ACTION).await?;
    touch(tab, "touchStart", Some((x, y))).await?;
    touch(tab, "touchMove", Some((x, y - height * 0.5))).await?;
    ready(tab, "d.visible_fraction > 0.1 && d.visible_fraction < 0.9").await?;
    let half = app(tab).await?;
    until(tab, &format!("s.focused === {}", js(HIDE))).await?;
    check_eq!(
        tab.eval(&format!("{} === null", projected(ACTION))).await?,
        true,
        "partly clipped action leaves the web accessibility tree"
    );
    check!(
        number(&half, "body_offset")?.abs() < 1.,
        "the bar hides before content moves"
    );
    capture(env, tab, "material-app-bar-touch-partial.png").await?;
    touch(tab, "touchMove", Some((x, y - height - 65.))).await?;
    ready(tab, "d.visible_fraction === 0 && d.body_offset > 10").await?;
    let hidden = app(tab).await?;
    let hidden_offset = number(&hidden, "body_offset")?;
    until(tab, &format!("s.focused === {}", js(HIDE))).await?;
    check_eq!(
        tab.eval(&format!("{} === null", projected(ACTION))).await?,
        true,
        "hidden action is absent from projected accessibility"
    );
    capture(env, tab, "material-app-bar-touch-hidden.png").await?;
    touch(tab, "touchMove", Some((x, y - height - 45.))).await?;
    ready(tab, "d.visible_fraction > 0 && d.visible_fraction < 1").await?;
    let reversed = app(tab).await?;
    check!(
        (number(&reversed, "body_offset")? - hidden_offset).abs() < 1.,
        "reversal reveals before it moves content at a nonzero offset"
    );
    touch(tab, "touchEnd", None).await?;
    until(
        tab,
        "s.app_bar.visible_fraction === 0 || s.app_bar.visible_fraction === 1",
    )
    .await?;
    tab.settle().await?;
    let settled = app(tab).await?;
    let endpoint = number(&settled, "visible_fraction")?;
    check!(
        endpoint == 0. || endpoint == 1.,
        "release settles at a complete endpoint"
    );

    // Return to fully hidden and click a real control that occupies the old
    // bar rectangle. The prior action must stay inert underneath it.
    if endpoint != 0. {
        let scroll = point(tab, SCROLL).await?;
        let (sx, sy) = (scroll.x, scroll.y);
        touch(tab, "touchStart", Some((sx, sy))).await?;
        touch(tab, "touchMove", Some((sx, sy - height - 20.))).await?;
        touch(tab, "touchEnd", None).await?;
        ready(tab, "d.visible_fraction === 0").await?;
    }
    let old_action_count = app(tab).await?["actions"].clone();
    let underlying = point(tab, DIRECTION).await?;
    let old_left = scroll.canvas[0] + initial_bar[0];
    let old_top = scroll.canvas[1] + initial_bar[1];
    check!(
        underlying.x >= old_left
            && underlying.x <= old_left + initial_bar[2]
            && underlying.y >= old_top
            && underlying.y <= old_top + initial_bar[3],
        "underlying control occupies the former bar area"
    );
    click(tab, DIRECTION).await?;
    ready(tab, "d.rtl").await?;
    check_eq!(
        app(tab).await?["actions"],
        old_action_count,
        "underlying click does not hit the old bar action"
    );

    // Disabling hide returns to the pinned mode; ordinary wheel still scrolls.
    click(tab, HIDE).await?;
    ready(
        tab,
        "!d.hide_on_scroll && d.behavior === 'pinned' && d.visible_fraction === 1",
    )
    .await?;
    let pinned_before = app(tab).await?;
    let scroll = point(tab, SCROLL).await?;
    tab.mouse_move(scroll.x, scroll.y).await?;
    let dpr = tab
        .eval("devicePixelRatio")
        .await?
        .as_f64()
        .context("device scale")?;
    tab.wheel(0., 60. * dpr).await?;
    let old_offset = number(&pinned_before, "body_offset")?;
    ready(tab, &format!("d.body_offset > {}", old_offset + 1.)).await?;
    let pinned_after = app(tab).await?;
    check_eq!(
        pinned_after["visible_fraction"],
        json!(1.0),
        "pinned bar remains visible during wheel scrolling"
    );
    capture(env, tab, "material-app-bar-touch-pinned.png").await?;
    let trace = tab.eval("window.appBarTouchTrace").await?;
    for kind in ["pointerdown", "pointermove", "pointerup", "pointercancel"] {
        check!(
            trace.as_array().is_some_and(|events| events
                .iter()
                .any(|e| e["kind"] == kind && e["device"] == "touch" && e["trusted"] == true)),
            "CDP delivered trusted touch {kind}"
        );
    }
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    Ok(
        json!({"viewport":[960,760],"height":height,"cancel_preview":cancelled_preview,"after_cancel":after_cancel,"half":half,"hidden":hidden,"reversed":reversed,"settled":settled,"pinned_before":pinned_before,"pinned_after":pinned_after,"trusted_events":trace}),
    )
}

/// Open a fresh Gallery page so this profile does not depend on another test's state.
pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 804, 2.).await?;
    tab.goto(url).await?;
    crate::smoke::ready(&tab, "gallery").await?;
    let result = run_profile(env, &tab).await;
    match result {
        Ok(profile) => {
            let errors = tab.errors();
            check!(errors.is_empty(), "app bar touch page errors: {errors:?}");
            env.write_json(
                "material-app-bar-touch.json",
                &json!({"profile":profile,"errors":errors}),
            )
        }
        Err(error) => {
            let dump = json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),"trace":tab.eval("window.appBarTouchTrace").await.ok(),"errors":tab.errors()});
            let _ = env.write_json("material-app-bar-touch-failure.json", &dump);
            let _ = capture(env, &tab, "material-app-bar-touch-failure.png").await;
            Err(error)
        }
    }
}
