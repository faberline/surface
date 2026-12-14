# 0004: Weave and Surface

Status: Accepted (decided by the owner 2026-12-12)
Date: 2026-12-12

Weave (`faberline/weave`) is a Rust web framework with server rendering and
islands. Surface is a Rust component library. This record says how the two
fit together.

## Decisions

1. **Weave is the framework. Surface is the component library.** They
   integrate closely, but each one also works alone.
2. **Dependencies go one way.** Weave may depend on Surface. Surface never
   names or depends on Weave. Glue code lives in the Weave repository.
3. **Surface has three targets. Material components are the core of each.**
   - Desktop: a native GPU window.
   - Web (Track 1 — **MD3 + Light-DOM Web Components**): `surface-material-html`,
     `surface-elements.js`, and Weave SSR. Targets SEO, public sites, and
     light/admin web apps. Uses zero Shadow DOM and requires zero WASM.
   - Web (Track 2 — **MD3 + Canvas (WASM + WebGPU)**): `surface-platform`,
     `surface-wgpu`, and `surface-material`. Targets high-performance
     interactive apps such as whiteboards, design canvases, and terminals.
   Both web tracks share `surface-material-tokens` as the single source of
   truth for Material 3 colors, typography, shapes, elevation, motion, and
   symbol paths. See [material-web.md](../material-web.md) and
   [web-components.md](../material-web/web-components.md).
4. **Weave on the desktop comes after Weave v1.0.** Until then, Surface's
   own desktop host is the desktop path.
5. **The first step is a small proof of the wasm target:** one Weave page
   that embeds one Surface canvas. Surface accepts a canvas from the page,
   can be unmounted, and uses the same `wasm-bindgen` version as Weave.

## Effect on decision 0001

D-B in [0001](0001-positioning.md) limits the web host to migration steps
9-15 and bug fixes until D1 reports.

D-B covers only the canvas web host. It does not block the HTML components.
The owner accepted this on 2026-12-12, as question 1 of pull request 378.

For the canvas web host, this record loosens D-B for embedding
only: canvas and status selection, mount and unmount, several apps on one
page, and correct input in a page that Surface does not own. Other new
features of the canvas web host stay limited by D-B. D-A and D-C do not change.

## Consequences

- `surface-platform` gets `mount` and `MountedApp`. Existing functions keep
  their behavior. See [embedding](../web-embed.md).
- The `wasm-bindgen` pin must move together with Weave's pin. Cargo cannot
  unify two exact pins.
- An embedded canvas needs WebGPU and has no server-rendered content. The
  page must supply its own fallback.
