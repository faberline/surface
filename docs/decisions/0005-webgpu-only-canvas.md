# 0005: WebGPU-only canvas on the web

Status: Accepted (aligned with [0004](0004-weave-and-surface.md), 2026-12-12)
Date: 2026-12-15
Issue: #60

Surface's web canvas host (`surface-platform` + `surface-wgpu` on `wasm32`) stays
**WebGPU-only**. Surface does not ship a `wgpu` WebGL2 fallback backend.

## Context

Issue #60 asked whether browsers without WebGPU should get a WebGL2 fallback via
`wgpu`'s `webgl` feature (either in one WASM binary with runtime detection or as
two packages chosen by the HTML shell), or whether Surface's canvas target stays
WebGPU-only.

Since #60 was opened, [decision 0004](0004-weave-and-surface.md) split Surface
on the web into two tracks:

- **Track 1 (MD3 + Light-DOM Web Components)**: `surface-material-html`,
  `surface-elements.js`, and server-rendered HTML. Requires zero WASM and zero
  WebGPU, and works in every browser.
- **Track 2 (MD3 + Canvas)**: `surface-platform`, `surface-wgpu`, and
  `surface-material` over WASM + WebGPU for high-performance interactive apps
  such as whiteboards, design canvases, and terminals.

Decision 0004 also fixed the consequence for Track 2:

> An embedded canvas needs WebGPU and has no server-rendered content. The page
> must supply its own fallback.

## Options considered

1. **WebGPU-only (chosen).** Track 2 canvas apps require WebGPU. Pages that need
   universal browser coverage use Track 1 HTML components or render a
   host-supplied fallback when WebGPU is absent.
2. **One WASM binary with runtime WebGPU/WebGL2 detection (rejected).** Enabling
   `wgpu`'s `webgl` backend compiles a second graphics backend (`glow` + GLSL
   translation) into every canvas bundle, increases WASM download size, forces
   lower WebGL2 device limits (no compute shaders, stricter texture/uniform
   limits), and doubles browser E2E test matrices.
3. **Two WASM packages chosen by the HTML shell (rejected).** Doubles build,
   manifest, and CI maintenance in `cargo xtask web build` and still requires
   testing and supporting WebGL2 shader and limit divergence across all
   `surface-wgpu` features.

## Decision

1. **`surface-wgpu` and `surface-platform` do not enable `wgpu/webgl`.** The
   canvas web target remains WebGPU-only.
2. **Capability detection happens before and during mount:**
   - Standalone HTML shells (such as `examples/showcase/web/index.html`) check
     `if (!navigator.gpu)` before calling `init()` so unsupported browsers avoid
     fetching and instantiating the WASM payload and show a clear status
     message.
   - Embedded hosts using `surface_platform::mount` (see
     [web-embed.md](../web-embed.md)) register `HostConfig::with_on_start`. When
     `navigator.gpu` or a WebGPU adapter is unavailable, Surface delivers
     `Err(HostError)` to `with_on_start` without panicking and sets
     `MountedApp::is_mounted()` to `false`.
3. **Host-supplied fallback:** On a missing WebGPU capability or adapter error,
   the embedding page keeps control of the DOM and renders its own fallback (for
   example, a Track 1 HTML view or a browser-requirements notice).

## Consequences

- `surface-wgpu` keeps a single GPU shader and pipeline path across desktop and
  web.
- No extra WebGL2 WASM size penalty or second browser-backend E2E suite is
  added.
- Any future reconsideration of WebGL2 requires a new decision record with
  measured `cargo xtask web build` package sizes and a required-mode WebGL2
  browser smoke journey.
