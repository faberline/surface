# Using Surface from another repository

Surface crates are not published on crates.io yet. Depend on them by Git
revision (`rev`) or tag from `https://github.com/faberline/surface`.

## Toolchain and pins

- **Workspace version:** see `[workspace.package]` in the
  [root manifest](../Cargo.toml) at the revision you use. For a released
  source snapshot, see the [GitHub releases](https://github.com/faberline/surface/releases).
- **Tested toolchain:** Rust `1.96.1` via rustup (no `rust-version` MSRV is
  enforced yet).
- **One revision per consumer:** pin every Surface crate in your workspace to
  the exact same Git `rev`.
- **Native pins:** `wgpu = "24.0.5"`, `winit = "0.30.13"`, `taffy = "0.7.7"`,
  and workspace-vendored `third-party/glyphon`, `third-party/cosmic-text`,
  `third-party/accesskit-macos`, and `third-party/accesskit-winit`. A consumer
  that also depends on `wgpu` or `winit` directly should match these versions
  to avoid duplicate crate graphs.
- **WebAssembly pin:** `surface-platform` pins `wasm-bindgen = "=0.2.130"`.
  Host web frameworks (such as `faberline/weave`) that embed a Surface canvas
  must pin the same exact `wasm-bindgen` version.

## Upgrading to v0.1.138

Custom hosts should forward both key presses and key releases. Call
`Runtime::key_released` or `Runtime::try_release_key` when a key goes up.
Space activates a control on release if it still has focus in the same
scope. A view that manages its own selection can opt into
`View::translate_command_keys()` for Command shortcuts under an input method.

For a reactive adapter, keep a view's effects alive while its bindings are
installed. Check `ViewLifetime::is_alive()` after replacing the view before
disposing its scope. See [input and rendering](architecture.md).

When serving the HTML components, deploy the generated Material CSS and
the custom element script from the same revision. The stylesheet includes
the package version, so its content hash changes on upgrade. Use the asset
URLs reported by the new build.

## Which crates to add

Pick the set that matches your target (see
[0004: Weave and Surface](decisions/0004-weave-and-surface.md)):

| Target | Crates | Notes |
| --- | --- | --- |
| **Desktop GPU app** | `surface`, `surface-app`, `surface-material`, `surface-platform`, `surface-wgpu` | `bundled-fonts` is on by default on `surface-platform`; set `default-features = false` if you register your own fonts. Optional `macos-accessibility` enables the macOS AccessKit bridge; optional `devtools` enables the DevTools bridge. |
| **Web Track 1 (SSR HTML + Light-DOM Web Components)** | `surface-material-tokens`, `surface-material-html` | Zero WASM, zero Shadow DOM. Renders semantic HTML, `@layer surface-material` CSS, and `surface-elements.js`. See [material-web.md](material-web.md). |
| **Web Track 2 (WASM + WebGPU canvas)** | `surface`, `surface-app`, `surface-material`, `surface-platform`, `surface-wgpu` | Requires `wasm32-unknown-unknown` and `wasm-bindgen = "=0.2.130"`. See [web-embed.md](web-embed.md) to mount inside an existing page. |
| **Semantic core / layout only** | `surface`, `ui-runtime` | No `wgpu`, `winit`, or platform dependency. |

### Example `Cargo.toml` (desktop app)

```toml
[dependencies]
surface = { git = "https://github.com/faberline/surface", rev = "<commit>" }
surface-app = { git = "https://github.com/faberline/surface", rev = "<commit>" }
surface-material = { git = "https://github.com/faberline/surface", rev = "<commit>" }
surface-platform = { git = "https://github.com/faberline/surface", rev = "<commit>" }
```

## API stability

Surface is pre-1.0. No semver stability guarantee applies until step
8 of [docs/migration.md](migration.md) lands. Until then:

- **`surface` and `ui-runtime` (imported Core/Jet surface):** pinned by
  `crates/ui-runtime/tests/consumer_contract.rs`. Changes stay additive until
  the migration in `docs/migration.md` completes.
- **`surface-app`, `surface-material`, `surface-platform`, `surface-wgpu`:**
  active pre-1.0 APIs. Changes are kept additive where practical, but minor
  revisions may adjust types or options. `surface-app` takes bug fixes and
  what components need; app-level async commands, timers, and subscriptions
  belong in `faberline/weave` per
  [decision 0004](decisions/0004-weave-and-surface.md).
- **`surface-material-tokens` and `surface-material-html`:** pre-1.0 APIs
  sharing one Material 3 token source across canvas and HTML targets.
