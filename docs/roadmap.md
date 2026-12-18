# Roadmap

The current target is the full Material and Chinese input framework in
[the completion contract](completion-contract.md), with `UI = f(state)`
on desktop GPU and browser WebGPU.

| Stage | Scope | State |
| --- | --- | --- |
| Foundation | Semantic MicroDOM, IDs, typed styles, layout cache, clips, hit testing, ordered display list | Implemented; see verification record |
| Shared app | Immutable views, messages, state updates, focus, pointer, keyboard, controlled text, scroll | Implemented with the input limits in README |
| Material controls | Generated light/dark roles, button/chip variants, selections, slider, tabs, menus, dialogs, plus Canvas `Banner`, `DataTable`, `Select`, Density `0..-3`, `TargetMode::Auto`, `MotionScheme::Expressive` default, and `menu_at` edge flip + typeahead | 40 families implemented. [`material-coverage.json`](material-coverage.json) gives a status per track (Canvas native, Canvas web, HTML). 37 families have pinned macOS Metal and Chrome/Apple WebGPU evidence. `Banner`, `DataTable` and `Select` have repo tests only. `cargo xtask coverage` fails when a row links to a missing file. Density/Expressive defaults and `menu_at` edge flip are in [md3-ux-contract.md](md3-ux-contract.md) and [material.md](material.md). Live OS settings, physical touch, screen-reader speech and Windows/Linux hosts are not proven |
| GPU and hosts | Native window, WASM canvas, shared text and rectangles, resize/DPI | Implemented; platform evidence is recorded separately |
| Editing and accessibility | Caret, selection, clipboard, IME, grapheme edits, platform accessibility bridges | Editing implemented; browser composition tested; native OS composition, mobile keyboards and accessibility bridges remain open |
| Component runtime (Surface) | Keyed component identity; component-internal state, such as an open menu or a caret position; effects with cleanup and batched scheduling used inside components | Planned; legacy hooks alone do not satisfy this stage |
| App runtime (Weave) | Async commands, timers, subscriptions and app-level effects; app-facing effects with cleanup and batched scheduling | Moved to Weave; unclear cases are discussed first |
| Material system | Theme tokens, color generation, typography, shapes, elevation, motion, ripples, complete component families | Implemented. The coverage file holds a record for each of the 11 foundations: color, shapes, state layers, focus, typography (Regular, Medium and Bold faces, with letter spacing in layout), elevation, motion, ripple, selection, disabled/error and adaptive sizing. The evidence is 519 Apple WebGPU cases and 55 native macOS screenshot triples. It does not prove live OS palette or Reduce Motion notifications, physical touch, identical shadows on every platform, every font or locale, or Windows/Linux hosts. Limits are in [material.md](material.md) |
| Material tokens (`surface-material-tokens`) | Plain-data Material 3 tokens (color, typography, shape, elevation, Expressive/Standard motion springs + CSS transitions, Density `0..-3`, `TargetMode`, 109 symbols, 40-family component metrics) shared across canvas and HTML tracks | Core implemented with canvas parity tests (native + `wasm32-unknown-unknown`); Density, Expressive default, and 40-family metrics specified for Phase 3A |
| Material HTML & Light-DOM Web Components (`surface-material-html`) | Semantic Light-DOM HTML components across all 40 Material 3 families, `@layer surface-material` CSS with Density/Expressive/TargetMode rules, and strict CSP-safe `surface-elements.js` custom elements | HTML builders for all 40 families with structural tests in the repo; the HTML track is `partial` in [`material-coverage.json`](material-coverage.json) (Chromium runs are not pinned; Safari and Firefox did not run). Shared UX contract in [material-web.md](material-web.md) and [md3-ux-contract.md](md3-ux-contract.md) for Phase 3C |
| Rich render and tooling | Images, transforms, damage, virtual lists, drag, Rust semantic driver, screenshots/traces, replay | Planned |
| DOM inspection | Current semantic tree, optional bounds/clips/paint order, interaction and editor state | JSON and typed exports; Rust and browser behavior checked |
| Adoption and release | Migrate Jet/Core consumers, qualify Windows/Linux/macOS and browsers, publish crates | Draft migration PRs published; full acceptance and release open |

Each later stage needs its own API contract and tests before a release can
claim support. Existing Core issue acceptance remains independent.

`surface-app` takes only bug fixes and what components need.

## Observability track

Decision: [0002-devtools-protocol](decisions/0002-devtools-protocol.md).
Design and items O1 to O18: [observability.md](observability.md).

The track makes a running app observable for AI agents and tests: trace,
screenshot, paint, input and wait, through a Surface-owned devtools
protocol. It starts after the desktop milestone S1 (#103 key handler,
done in PR #118; #48 native IME, open). Migration steps 13 and 9 come after
the first batch, O1 to O5. Web devtools waits for decision 0001 D-B to lift.

## Gaps to egui and iced

Order of the gaps between Surface and egui/iced. The order follows what the
infera desktop app, a real consumer, meets first. Only wave 1 is split into
issues now.

| Wave | Content | Existing issues | New in wave 1, or split later |
| --- | --- | --- | --- |
| 0 | Desktop slice S1 to S3 (in progress) | #103 (done, PR #118), #48, #105, #107, #108, #112, #116 (open) | none |
| O | Observability O1 to O18 | #68 (re-split); O1 to O8 (#125 to #132) landed; O9 to O17 (#154 to #162) use owner-approved defaults (#172); O18 (#163) stays blocked by D-B | see observability.md |
| 1 | Desktop app basics | Migration step 11 (docs), #110; #111 (system appearance) landed in PR #368 | 1. Layout completion: margin, per-side padding and border, `flex_shrink`, space-between, `align_self`. 2. App-level shortcuts. 3. Right click and context menu. 4. Cursor icons. 5. Scrollbar painting. 6. Design of async command, timer and subscription (moved to Weave). |
| 2 | Painting and text | #7, #8, #10, #11, #69, #106, #6 | Split later: opacity, image decoding, icons and vector paths, gradients |
| 3 | Large data and windows | #107, migration step 21 | Split later: virtual list, damage repaint, table, multiple windows, window options, native menus, component local state |
| 4 | Accessibility, platforms, release | #53, #54, #49, #50, #52, #112 | Split later: AccessKit, crates.io publishing, MSRV, CHANGELOG |

Migration steps 13 and 9 keep their place: after the first observability
batch (O1 to O5).
