# Embed a Surface canvas in a web page

This page is about Surface's wasm target, which draws into a WebGPU canvas.
It is not the only way that Surface is meant to appear on the web: see
[decision 0004](decisions/0004-weave-and-surface.md) and
[decision 0005](decisions/0005-webgpu-only-canvas.md) (WebGPU-only canvas).

A Surface canvas can run in a page that other code owns. The page supplies the
canvas. Surface draws into it, and removes everything it added when the page
unmounts it.

## Mount and unmount

```rust
use std::{cell::RefCell, rc::Rc};
use surface_app::Runtime;
use surface_platform::{mount, HostConfig, HostError, MountedApp};

fn start(canvas: web_sys::HtmlCanvasElement) -> Result<MountedApp, HostError> {
    let config = HostConfig::new(Default::default())
        .with_canvas(canvas)
        .without_status()
        .with_on_start(|result| match result {
            Ok(()) => { /* The first frame is drawn. Hide the placeholder. */ }
            Err(error) => { /* No WebGPU, for example. Show a fallback. */ }
        });
    mount(config, |_wake| {
        let runtime =
            Runtime::new(MyApp::default()).map_err(|e| HostError::new(e.to_string()))?;
        Ok(Rc::new(RefCell::new(runtime)))
    })
}

// When the page removes the canvas:
// app.unmount();
```

| API (wasm32 only) | Use |
| --- | --- |
| `HostConfig::with_canvas(HtmlCanvasElement)` | Draw into this element. |
| `HostConfig::with_canvas_id(id)` | Find the canvas by id. The default is `surface`. |
| `HostConfig::with_status_id(id)` | Write "Ready" and error texts there. The default is `status`. A missing element is not an error. |
| `HostConfig::without_status()` | Write no status text. Use it when the page has its own `#status`. |
| `HostConfig::with_on_start(handler)` | Get `Ok(())` after the first frame, or the `HostError` that stopped the start. |
| `mount(config, build) -> Result<MountedApp, HostError>` | Start the app. |
| `MountedApp::unmount(&self)` | Stop the app. A second call does nothing. |
| `MountedApp::is_mounted(&self) -> bool` | False after `unmount`, after the app closed itself, and after a failure. |

`mount` returns an error when the canvas is missing or already shows a
Surface app. It returns before the first frame. The `with_on_start` handler
then runs once. It gets an error, not a panic, when the browser has no
WebGPU or no adapter, and `is_mounted()` becomes false. It does not run when
`mount` itself returned an error, or after `unmount`. A failure after the
first frame goes to the console and the status element.

`build` receives a `WakeHandle`. See
[out-of-band updates](architecture.md#out-of-band-updates-and-wake).

`unmount` is synchronous. You can call it before the first frame and more
than once. No app message or start handler runs after it. One exception: a
call from inside the app's own `update` takes effect when that code returns.

`unmount` removes the listeners, the observers, the text input and the
accessibility elements. It drops the app state and destroys the GPU device.
It gives the canvas its old attributes back and leaves it in the page.
Dropping the `MountedApp` without `unmount` leaves the app running. If you
keep your own `Rc` of the `Runtime`, the app state lives as long as that.
You can mount again on the same canvas.

`run`, `run_with_wake` and `run_with_host_config` work as before. They are
for a page that belongs to the app: they focus the canvas and return no
handle.

[`examples/showcase/web/embed.html`](../examples/showcase/web/embed.html) is
a page with two apps. After `cargo xtask web build showcase`, run
`cargo xtask web serve showcase` and open `/embed.html`.

## What the page must do

- Give the canvas a CSS size. Surface follows it and sets the drawing buffer
  for the device pixel ratio. Without a CSS size, `Options::width` and
  `Options::height` apply.
- Put no padding on the canvas. A border is fine.
- Call `unmount` before or when you remove the canvas. Surface does not
  watch for its removal.
- Initialize the wasm module and call `mount` yourself. No Surface library
  crate has a `#[wasm_bindgen(start)]`.
- With a Content-Security-Policy, allow `'wasm-unsafe-eval'` in `script-src`
  and `'unsafe-inline'` in `style-src-attr`. Surface adds no `<style>` or
  `<script>` element and no inline event handler.
- Use the same `wasm-bindgen` version as Surface, now 0.2.130.

## Input in a host page

- `mount` does not take the focus. A click on the canvas does.
- Surface listens for keys only on its canvas, its text input and its
  accessibility elements. Keys in other fields stay in the page.
- **Wheel.** Surface keeps a wheel event that scrolls something in the app
  or reaches a wheel handler. The page gets all others, also at the end of
  an app's scroll range.
- **Touch.** A touch that starts on a slider, a drag control or a scroll
  region with `View::vertical_touch_scroll` (or another touch scroll option)
  belongs to the app. Any other touch can scroll the page. That includes a
  scroll region without such an option.
- **Tab.** Tab into the canvas focuses the app's first control, and
  Shift+Tab the last one. Tab after the last control, or Shift+Tab before
  the first one, goes on to the page. A modal in the app keeps the focus.
- Browser shortcuts with Ctrl, Alt or Cmd, and the function keys, keep
  their browser action while the canvas has the focus.
- The hidden text input follows the caret when the page or a scroll
  container scrolls, so an IME opens its window at the caret.
- Focus changes inside Surface do not scroll the page.

## Limits

- **One event loop per wasm module.** winit 0.30 allows one live loop and
  fails with `RecreationAttempt` for a second one. All apps of one module
  therefore share a loop, which starts with the first app and ends with the
  last one. Separate modules have separate loops.
- **Some canvas listeners stay until the last app unmounts.** winit removes
  its own canvas listeners only when the loop ends. If one app unmounts
  while another one runs, those listeners stay on the old canvas. They do
  nothing and do not block the page's scroll or focus.
- **A touch that the app takes stays there.** At the end of a region the
  same touch does not go on to scroll the page.
- **No shadow root.** Surface finds the focus through the document, and adds
  its text input and accessibility elements to `body`. A canvas in a shadow
  root is not supported.
- **Modal content.** A modal `<dialog>` or `inert` makes elements outside it
  unusable. A canvas inside a modal dialog therefore gets no text input.
- **Transformed body.** A CSS `transform` or `filter` on `body` moves the
  hidden text input away from the caret.
- **One devtools bridge per page.** With the `devtools` feature, the first
  app owns `window.__jet_bridge`. Later apps of the same module run without
  a bridge.

## Tests

Steps S20-S32 of `cargo xtask web e2e smoke` cover this page. They count the
DOM listeners and observers that remain after the last unmount, and check
that the browser reports each GPU device as destroyed. The page has a
Content-Security-Policy, and the steps fail on any violation.
