//! Showcase apps in a page that Surface does not own (S20–S32 of `smoke`).
//! The page is `examples/showcase/web/embed.html`: a host field, 700 px of
//! content, then two canvases with their own apps.

use anyhow::Result;
use serde_json::json;

use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

/// Counts live DOM listeners and observers, and watches GPU devices. It runs
/// before any page script.
const INSTRUMENT: &str = r#"(() => {
  const live = window.live = { listeners: [], observers: new Set(), devices: [], lost: [] };
  const capture = options => typeof options === 'object' && options ? !!options.capture : !!options;
  const add = EventTarget.prototype.addEventListener;
  const remove = EventTarget.prototype.removeEventListener;
  const same = (entry, target, type, callback, options) => entry.target === target
    && entry.type === type && entry.callback === callback && entry.capture === capture(options);
  EventTarget.prototype.addEventListener = function(type, callback, options) {
    const target = this ?? window;
    if (callback && !live.listeners.some(entry => same(entry, target, type, callback, options)))
      live.listeners.push({ target, type, callback, capture: capture(options) });
    return add.call(target, type, callback, options);
  };
  EventTarget.prototype.removeEventListener = function(type, callback, options) {
    const target = this ?? window;
    live.listeners = live.listeners.filter(entry => !same(entry, target, type, callback, options));
    return remove.call(target, type, callback, options);
  };
  for (const name of ['ResizeObserver', 'IntersectionObserver', 'MutationObserver']) {
    const { observe, disconnect } = window[name].prototype;
    window[name].prototype.observe = function(...args) { live.observers.add(this); return observe.apply(this, args); };
    window[name].prototype.disconnect = function() { live.observers.delete(this); return disconnect.call(this); };
  }
  if (window.GPUAdapter) {
    const request = GPUAdapter.prototype.requestDevice;
    GPUAdapter.prototype.requestDevice = async function(...args) {
      const device = await request.apply(this, args);
      live.devices.push(device);
      device.lost.then(info => live.lost.push(info.reason));
      return device;
    };
  }
  live.csp = [];
  document.addEventListener('securitypolicyviolation', event => live.csp.push(`${event.violatedDirective} ${event.blockedURI}`));
  live.listeners = [];
  live.report = () => JSON.stringify({
    listeners: live.listeners.map(entry => `${entry.target.id || entry.target.constructor.name}:${entry.type}`),
    observers: live.observers.size,
  });
})()"#;

async fn rect(tab: &Tab, selector: &str) -> Result<Vec<f64>> {
    tab.eval_f64s(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; }})()",
        js(selector)
    ))
    .await
}

/// Click a control of `window.host.<app>`, inside the canvas's 3 px border.
async fn click(tab: &Tab, app: &str, id: &str) -> Result<()> {
    let bounds = format!("window.host.{app}.control_bounds({})", js(id));
    tab.wait_for(&format!("{bounds}.length === 4")).await?;
    let control = tab.eval_f64s(&bounds).await?;
    let canvas = rect(tab, &format!("#{app}")).await?;
    tab.click(
        canvas[0] + 3.0 + control[0] + control[2] / 2.0,
        canvas[1] + 3.0 + control[1] + control[3] / 2.0,
    )
    .await
}

async fn painted(tab: &Tab, app: &str) -> Result<()> {
    tab.wait_for(&format!(
        "window.host?.{app}.is_mounted() && window.host.{app}.control_bounds('increment').length === 4"
    ))
    .await
}

async fn has(tab: &Tab, app: &str, text: &str) -> Result<()> {
    tab.wait_for(&format!(
        "window.host.{app}.inspect()?.includes({})",
        js(text)
    ))
    .await
}

/// The text input sits on the caret that the app paints.
async fn input_at_caret(tab: &Tab, app: &str, input: &str) -> Result<()> {
    tab.settle().await?;
    let caret = tab
        .eval_f64s(&format!("window.host.{app}.input_caret()"))
        .await?;
    check_eq!(caret.len(), 4, "a focused field has a caret");
    let canvas = rect(tab, &format!("#{app}")).await?;
    let input = rect(tab, input).await?;
    let dx = canvas[0] + 3.0 + caret[0] - input[0];
    let dy = canvas[1] + 3.0 + caret[1] - input[1];
    check!(
        dx.abs() < 1.0 && dy.abs() < 1.0,
        "the text input is {dx},{dy} away from the caret"
    );
    Ok(())
}

async fn scroll_to(tab: &Tab, y: f64) -> Result<()> {
    tab.eval(&format!("window.scrollTo(0, {y}); true")).await?;
    tab.settle().await
}

async fn scroll_y(tab: &Tab) -> Result<f64> {
    Ok(tab.eval_f64s("[window.scrollY]").await?[0])
}

const ACTIVE: &str = "document.activeElement.id || document.activeElement.localName";
const NO_SURFACE_DOM: &str = "document.querySelectorAll('[id^=surface-], [data-surface-system-colors], textarea').length === 0";

pub async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(900, 700, 2.0).await?;
    tab.cdp(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": INSTRUMENT }),
    )
    .await?;
    tab.goto(&format!("{url}embed.html")).await?;

    step("S20", "two apps mount on the page's own canvases");
    check!(
        tab.eval("!!navigator.gpu").await? == true,
        "navigator.gpu is missing"
    );
    check!(
        tab.eval("document.querySelector('#surface') === null")
            .await?
            == true,
        "the page has the default canvas id"
    );
    painted(&tab, "first").await?;
    painted(&tab, "second").await?;
    tab.wait_for("document.querySelector('#first-status').textContent.startsWith('Ready')")
        .await?;
    check_eq!(
        tab.eval_str("host.started.join()").await?,
        "ready",
        "start reports"
    );
    check_eq!(
        tab.eval_str("document.querySelector('#status').textContent")
            .await?,
        "This element belongs to the host page.",
        "the host's own #status"
    );
    check_eq!(
        tab.eval_str(ACTIVE).await?,
        "body",
        "focus after the mounts"
    );
    check_eq!(scroll_y(&tab).await?, 0.0, "page scroll after the mounts");
    check_eq!(
        tab.eval_f64s("[first.clientWidth, first.clientHeight, first.width, first.height]")
            .await?,
        vec![634.0, 914.0, 1268.0, 1828.0],
        "the page's CSS sets the canvas size"
    );
    let error = tab
        .eval_str(
            "(() => { try { host.showcase.mount_by_id('first'); return ''; } catch (e) { return String(e); } })()",
        )
        .await?;
    check!(
        error.contains("already shows"),
        "a second mount on a live canvas: {error:?}"
    );
    let error = tab
        .eval_str(
            "(() => { try { host.showcase.mount_by_id('none'); return ''; } catch (e) { return String(e); } })()",
        )
        .await?;
    check!(
        error.contains("missing canvas#none"),
        "a mount without a canvas: {error:?}"
    );

    step("S21", "pointer and text work in a scrolled page");
    // The top of the first canvas is out of view, so a plain focus() would
    // scroll the page.
    // The browser rounds scroll positions.
    let top = rect(&tab, "#first").await?[1].round();
    scroll_to(&tab, top + 20.0).await?;
    let before = env.artifact("browser-embed-before.png");
    tab.screenshot(&before).await?;
    click(&tab, "first", "increment").await?;
    has(&tab, "first", "count=1;").await?;
    click(&tab, "first", "name").await?;
    has(&tab, "first", "focused=name").await?;
    tab.insert_text("Ada").await?;
    has(&tab, "first", "name=Ada;").await?;
    check_eq!(
        scroll_y(&tab).await?,
        top + 20.0,
        "page scroll after the clicks"
    );
    let first_input = format!("#{}", tab.eval_str(ACTIVE).await?);
    check!(
        first_input.starts_with("#surface-text-input"),
        "focus is on {first_input}"
    );
    input_at_caret(&tab, "first", &first_input).await?;
    scroll_to(&tab, top - 60.0).await?;
    input_at_caret(&tab, "first", &first_input).await?;
    let after = env.artifact("browser-embed-after.png");
    tab.screenshot(&after).await?;
    check!(
        std::fs::read(&before)? != std::fs::read(&after)?,
        "the embedded canvas did not change"
    );

    step("S22", "the second app has its own state, input and ids");
    has(&tab, "second", "count=0;dark=false;name=;").await?;
    let second_top = (scroll_y(&tab).await? + rect(&tab, "#second").await?[1]).round();
    scroll_to(&tab, second_top - 40.0).await?;
    click(&tab, "second", "name").await?;
    has(&tab, "second", "focused=name").await?;
    tab.insert_text("Bob").await?;
    has(&tab, "second", "name=Bob;").await?;
    has(&tab, "first", "name=Ada;").await?;
    tab.wait_for("window.host.first.inspect().endsWith('focused=')")
        .await?;
    let second_input = format!("#{}", tab.eval_str(ACTIVE).await?);
    check!(
        second_input.starts_with("#surface-text-input") && second_input != first_input,
        "the apps use {first_input} and {second_input}"
    );
    input_at_caret(&tab, "second", &second_input).await?;
    let duplicates = tab
        .eval_str("(() => { const ids = [...document.querySelectorAll('[id]')].map(e => e.id); return ids.filter((id, i) => ids.indexOf(id) !== i).join(); })()")
        .await?;
    check_eq!(duplicates, "", "duplicate element ids");
    let dangling = tab
        .eval_str("[...document.querySelectorAll('[id^=surface-accessibility] *')].flatMap(e => ['aria-labelledby', 'aria-describedby', 'aria-controls', 'aria-owns'].flatMap(name => (e.getAttribute(name) ?? '').split(' ').filter(Boolean))).filter(id => !document.getElementById(id)).join()")
        .await?;
    check_eq!(dangling, "", "references to missing ids");

    step("S23", "keys in a host field stay in the host page");
    scroll_to(&tab, 0.0).await?;
    let field = rect(&tab, "#host-field").await?;
    tab.click(field[0] + 10.0, field[1] + field[3] / 2.0)
        .await?;
    tab.type_text("host").await?;
    // Frames of an app must not take the focus back.
    tab.eval("host.second.wake(); host.first.wake(); true")
        .await?;
    tab.settle().await?;
    tab.type_text("ed").await?;
    check_eq!(
        tab.eval_str("document.querySelector('#host-field').value")
            .await?,
        "hosted",
        "the host field"
    );
    check_eq!(tab.eval_str(ACTIVE).await?, "host-field", "focus");
    has(&tab, "first", "count=1;dark=false;name=Ada;").await?;
    has(&tab, "second", "count=0;dark=false;name=Bob;").await?;

    step("S24", "unmount one app; the other one keeps working");
    scroll_to(&tab, top - 60.0).await?;
    click(&tab, "first", "name").await?;
    has(&tab, "first", "focused=name").await?;
    tab.eval("host.first.unmount(); host.first.unmount(); true")
        .await?;
    check!(
        tab.eval("!host.first.is_mounted() && !host.first.has_state()")
            .await?
            == true,
        "unmount kept the app state"
    );
    check!(
        tab.eval(&format!(
            "document.querySelector({}) === null",
            js(&first_input)
        ))
        .await?
            == true,
        "unmount kept the text input"
    );
    check_eq!(
        tab.eval_str("document.querySelector('#first').getAttributeNames().filter(name => name !== 'style').join()")
            .await?,
        "id",
        "canvas attributes after unmount"
    );
    tab.wait_for("live.lost.length === 1 && live.lost[0] === 'destroyed'")
        .await?;
    // The page gets its wheel scroll back over the unmounted canvas.
    let before = scroll_y(&tab).await?;
    tab.wheel(0.0, 100.0).await?;
    tab.wait_for(&format!("window.scrollY > {before}")).await?;
    scroll_to(&tab, second_top - 40.0).await?;
    click(&tab, "second", "increment").await?;
    has(&tab, "second", "count=1;dark=false;name=Bob;").await?;

    step("S25", "mount again on the same canvas");
    tab.eval("host.first = host.mount(); true").await?;
    painted(&tab, "first").await?;
    scroll_to(&tab, top - 60.0).await?;
    has(&tab, "first", "count=0;dark=false;name=;").await?;
    click(&tab, "first", "increment").await?;
    has(&tab, "first", "count=1;").await?;
    click(&tab, "first", "name").await?;
    has(&tab, "first", "focused=name").await?;
    tab.insert_text("Eve").await?;
    has(&tab, "first", "name=Eve;").await?;

    step("S26", "the last unmount leaves nothing on the page");
    // One app ends from inside its own code, which must return first.
    tab.eval("host.first.unmount_from_app(); true").await?;
    tab.wait_for("!host.first.is_mounted() && !host.first.has_state()")
        .await?;
    tab.eval("host.second.unmount(); true").await?;
    tab.wait_for(NO_SURFACE_DOM).await?;
    tab.wait_for("live.lost.length === live.devices.length && live.lost.every(reason => reason === 'destroyed')")
        .await?;
    tab.settle().await?;
    let left = tab.eval_json("live.report()").await?;
    check_eq!(
        left,
        json!({ "listeners": [], "observers": 0 }),
        "listeners and observers after the last unmount"
    );

    step("S27", "a new event loop starts after the last one ended");
    let reports = "host.started.length";
    let before = tab.eval(reports).await?;
    for round in 1..=3 {
        tab.eval("host.first = host.mount(); true").await?;
        painted(&tab, "first").await?;
        click(&tab, "first", "increment").await?;
        has(&tab, "first", "count=1;").await?;
        tab.eval("host.first.unmount(); true").await?;
        tab.wait_for(NO_SURFACE_DOM).await?;
        // An unmount before the first frame also cleans up.
        tab.eval("host.mount().unmount(); host.showcase.mount_by_id('second').unmount(); true")
            .await?;
        tab.settle().await?;
        let left = tab.eval_json("live.report()").await?;
        check_eq!(
            left,
            json!({ "listeners": [], "observers": 0 }),
            format!("listeners and observers after round {round}")
        );
    }
    tab.wait_for("live.lost.length === live.devices.length")
        .await?;
    check_eq!(
        tab.eval(reports).await?.as_f64(),
        before.as_f64().map(|count| count + 3.0),
        "an app that unmounts before its first frame reports no start"
    );
    page_input(&tab, top, second_top).await?;
    check_eq!(
        tab.eval_str("live.csp.join()").await?,
        "",
        "violations of the page's Content-Security-Policy"
    );
    let errors = tab.errors();
    check!(errors.is_empty(), "page errors:\n{}", errors.join("\n"));
    no_webgpu(chrome, url).await
}

/// The wheel, touch, Tab and the canvas size, on two fresh apps.
async fn page_input(tab: &Tab, top: f64, second_top: f64) -> Result<()> {
    tab.eval("host.first = host.mount(); host.second = host.showcase.mount_by_id('second'); true")
        .await?;
    painted(tab, "first").await?;
    painted(tab, "second").await?;

    step(
        "S28",
        "the page scrolls with input that the app does not use",
    );
    // The top of the canvas is out of view and the list is in view.
    let at = top + 200.0;
    scroll_to(tab, at).await?;
    let list_y = "host.first.control_bounds('scroll-first')[1]";
    let list = tab
        .eval_f64s("host.first.control_bounds('scroll-fixture')")
        .await?;
    let canvas = rect(tab, "#first").await?;
    let x = canvas[0] + 3.0 + list[0] + list[2] / 2.0;
    let y = canvas[1] + 3.0 + list[1] + 20.0;
    check!(y < 600.0, "the list is out of view at {y}");
    let start = tab.eval_f64s(&format!("[{list_y}]")).await?[0];
    tab.mouse_move(x, y).await?;
    tab.wheel(0.0, 60.0).await?;
    tab.wait_for(&format!("{list_y} < {start}")).await?;
    tab.settle().await?;
    check_eq!(scroll_y(tab).await?, at, "page scroll while the list moves");
    // Reach the end of the list. The next wheel belongs to the page.
    tab.wheel(0.0, 2000.0).await?;
    tab.settle().await?;
    check_eq!(
        scroll_y(tab).await?,
        at,
        "page scroll while the list reaches its end"
    );
    // A browser keeps one wheel gesture with its first target.
    tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    tab.wheel(0.0, 80.0).await?;
    tab.wait_for(&format!("window.scrollY > {at}")).await?;
    scroll_to(tab, at).await?;
    tab.mouse_move(canvas[0] + 600.0, canvas[1] + 300.0).await?;
    tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    tab.wheel(0.0, 80.0).await?;
    tab.wait_for(&format!("window.scrollY > {at}")).await?;
    has(tab, "first", "count=0;").await?;

    step(
        "S29",
        "a touch scrolls the page, or the list that it starts on",
    );
    scroll_to(tab, at).await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({ "enabled": true }),
    )
    .await?;
    let before = tab.eval_f64s(&format!("[{list_y}]")).await?[0];
    swipe(tab, canvas[0] + 600.0, canvas[1] + 500.0, 150.0).await?;
    tab.wait_for(&format!("window.scrollY > {at}")).await?;
    scroll_to(tab, at).await?;
    // The list is at its end, so this swipe goes back down.
    swipe(tab, x, y, -60.0).await?;
    tab.wait_for(&format!("{list_y} > {before}")).await?;
    check_eq!(
        scroll_y(tab).await?,
        at,
        "page scroll while a touch moves the list"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({ "enabled": false }),
    )
    .await?;

    step("S30", "Tab enters an app, walks its controls and leaves it");
    let order = tab_walk(tab, "host-field", "Tab", "last-field").await?;
    let first: Vec<_> = order
        .iter()
        .filter(|stop| stop.starts_with("first:"))
        .collect();
    let second: Vec<_> = order
        .iter()
        .filter(|stop| stop.starts_with("second:"))
        .collect();
    check!(
        first.len() > 3 && first.iter().any(|stop| *stop == "first:name"),
        "Tab stops: {order:?}"
    );
    check_eq!(first.len(), second.len(), "Tab stops of the two apps");
    check_eq!(
        first.len() + second.len(),
        order.len(),
        format!("stops outside the apps: {order:?}")
    );
    let mut back = tab_walk(tab, "last-field", "Shift+Tab", "host-field").await?;
    back.reverse();
    check_eq!(back, order, "Shift+Tab walks the same stops");

    step(
        "S31",
        "the app follows the CSS size and the device pixel ratio",
    );
    tab.eval("first.style.width = '500px'; first.style.height = '460px'; true")
        .await?;
    tab.wait_for("first.width === 988 && first.height === 908")
        .await?;
    scroll_to(tab, top - 60.0).await?;
    click(tab, "first", "increment").await?;
    has(tab, "first", "count=1;").await?;
    // Let the click's frames end, so only the ratio change can redraw the app.
    tab.settle().await?;
    tab.settle().await?;
    // An emulated ratio change alone sends the page no media query or resize
    // event. Browser zoom does. The new viewport width makes Chrome send them.
    tab.cdp(
        "Emulation.setDeviceMetricsOverride",
        json!({ "width": 901, "height": 700, "deviceScaleFactor": 1, "mobile": false }),
    )
    .await?;
    tab.wait_for("first.width === 494 && first.height === 454")
        .await?;
    click(tab, "first", "increment").await?;
    has(tab, "first", "count=2;").await?;
    check!(second_top > top, "the second app is below the first one");
    Ok(())
}

async fn swipe(tab: &Tab, x: f64, y: f64, up: f64) -> Result<()> {
    let touch =
        |kind: &str, points: serde_json::Value| json!({ "type": kind, "touchPoints": points });
    tab.cdp(
        "Input.dispatchTouchEvent",
        touch("touchStart", json!([{ "x": x, "y": y }])),
    )
    .await?;
    for step in 1..=10 {
        let y = y - up * f64::from(step) / 10.0;
        tab.cdp(
            "Input.dispatchTouchEvent",
            touch("touchMove", json!([{ "x": x, "y": y }])),
        )
        .await?;
        tab.settle().await?;
    }
    tab.cdp("Input.dispatchTouchEvent", touch("touchEnd", json!([])))
        .await?;
    Ok(())
}

/// Press `key` from one host field until the focus is on the other one. Each
/// stop is the app and its focused control, or the host element.
async fn tab_walk(tab: &Tab, from: &str, key: &str, to: &str) -> Result<Vec<String>> {
    tab.eval(&format!(
        "document.getElementById({}).focus(); true",
        js(from)
    ))
    .await?;
    tab.settle().await?;
    let mut stops = Vec::new();
    for _ in 0..40 {
        tab.press(key).await?;
        tab.settle().await?;
        if tab.eval_str(ACTIVE).await? == to {
            return Ok(stops);
        }
        stops.push(
            tab.eval_str("(() => { for (const app of ['first', 'second']) { const id = host[app].inspect().split('focused=')[1]; if (id) return `${app}:${id}`; } return 'none:' + (document.activeElement.id || document.activeElement.localName); })()")
                .await?,
        );
    }
    anyhow::bail!("{key} never reached #{to}: {stops:?}")
}

/// Without WebGPU the app reports an error instead of a panic.
async fn no_webgpu(chrome: &Chrome, url: &str) -> Result<()> {
    step("S32", "a start without WebGPU reports an error");
    for (name, source) in [
        (
            "no navigator.gpu",
            "Object.defineProperty(Navigator.prototype, 'gpu', { get: () => undefined });",
        ),
        (
            "no adapter",
            "window.request = GPU.prototype.requestAdapter; GPU.prototype.requestAdapter = async () => null;",
        ),
    ] {
        let tab = chrome.page(900, 700, 2.0).await?;
        tab.cdp(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": source }),
        )
        .await?;
        tab.goto(&format!("{url}embed.html")).await?;
        tab.wait_for("window.host?.started.length === 1").await?;
        let report = tab.eval_str("host.started[0]").await?;
        check!(
            report != "ready" && !report.is_empty(),
            "{name}: the app reported {report:?}"
        );
        tab.wait_for("!host.first.is_mounted() && !host.first.has_state()")
            .await?;
        tab.eval("host.first.unmount(); host.second.unmount(); true")
            .await?;
        tab.wait_for(NO_SURFACE_DOM).await?;
        let errors = tab.errors().join("\n");
        check!(
            !errors.contains("panicked") && !errors.contains("unreachable"),
            "{name}: the app panicked:\n{errors}"
        );
        if name == "no adapter" {
            tab.eval("GPU.prototype.requestAdapter = window.request; host.first = host.mount(); true")
                .await?;
            painted(&tab, "first").await?;
            tab.wait_for("host.started[1] === 'ready'").await?;
        }
    }
    Ok(())
}
