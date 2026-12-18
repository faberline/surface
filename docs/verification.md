# Framework verification

## Native coverage scope

The [coverage check](../scripts/check-coverage.py) runs the same native
tests twice, with the same packages and features. Each metric has its own
required minimum across the selected packages.

| Metric | Minimum | Measurement |
|---|---:|---|
| Functions | 100% | LLVM functions executed at least once, including mapped closures. |
| Lines | 95% | Executed lines divided by all mapped lines. |
| Branches | 95% | Covered branch outcomes divided by LLVM's reported branch count. |
| Conditions | 95% | Source conditions observed with both true and false outcomes divided by the number of mapped conditions. |

The project compiler supplies functions and lines. A pinned nightly supplies
branch records. A condition is one LLVM branch region identified by its file
and start and end coordinates. Observations across generic instantiations at
one source location count together. A condition observed only one way gets
no credit. For example, exercising `a && b` with only `false && _` and
`true && true` still leaves the false outcome of `b` untested.
Only compiler-mapped decisions are measurable. This check does not measure
MC/DC or prove that the tests assert the right result.

The check compares integer counts before rounding. Missing reports, different
file sets, empty aggregate denominators and any unmet minimum fail the job.
The `surface-native-coverage` artifact keeps the stable LLVM summary
(`llvm.json`), the nightly export (`llvm-branches.json`) and the combined
`scope.json`. Read the `gate` field in `scope.json` for the four results.
The `totals` field preserves the stable export. Each measured file lists its counts and
`conditions.gaps` with source spans and missing outcomes. Labels for test
helpers and files with inline tests do not change the denominator.

The `build-and-behavior` job checks ten headless packages. Native
coverage leaves out the platform and GPU packages, browser JavaScript,
shaders and hardware presentation. Keep browser, native window and physical
adapter results separate. Run `sh scripts/check-gpu.sh` on a real adapter.

To reproduce CI, use Rust 1.96.1 and `cargo-llvm-cov` 0.9.4. Run these
commands from the workspace root.

```sh
export RUSTUP_TOOLCHAIN=1.96.1 CARGO_BUILD_JOBS=2
rustup component add llvm-tools-preview --toolchain 1.96.1
rustup toolchain install nightly-2026-11-15 --profile minimal --component llvm-tools-preview --no-self-update
python3 -B scripts/test_coverage_gate.py
cap python3 -B scripts/check-coverage.py --locked \
  -p surface -p ui-runtime -p surface-app -p surface-element -p surface-driver \
  -p surface-devtools -p surface-devtools-protocol -p surface-material-tokens \
  -p surface-material-html -p surface-material \
  --features ui-runtime/debug,surface-app/devtools,surface-app/bridge
```

Read the results under `$RUNNER_TEMP/coverage` in CI or `$CARGO_TARGET_DIR/coverage`
locally. The default local folder is `target/coverage`.

### Interaction checks

For [#435](https://github.com/faberline/surface/issues/435), compare the same
input sequence before and after a change in state or layout. A focus test
should check which control owns focus and which rectangles are visible.
For an invalid field, include its description when the field and description
fit together. If they do not, keep the field visible.

Drive wheel, touch and pointer events through the runtime. Include a frame
between events and a sequence without that frame. Check the final scroll
offset, the control that receives the input and whether a release commits
the action. In a replacement view, verify that a new control cannot inherit
an old contact. For a layout change, compare the measured positions with
the bounds used by the next input event.

An unchanged line count can conceal a missed outcome. When reviewing a
test, change one relevant decision in an isolated copy. Confirm the test
fails for the expected reason and passes again with the original code.

## Real-device verification (reach cu-agent)

Surface owns the UI framework and decides what to verify. Generic macOS
computer-use tools (window listing, accessibility tree reads, window capture,
OCR, and input) live in [`faberline/reach`](https://github.com/faberline/reach)
(`cu-agent`, `docs/AGENT-CLI.md`).

- Real-device verification invokes `cu-agent` as an external test tool. No
  Surface crate depends on `reach`.
- A missing macOS computer-use capability is tracked as a `faberline/reach`
  issue, not added to Surface.
- Real input injection requires explicit owner approval.
- The external local `SurfaceQualRunner.app` (not tracked in this repository)
  retires once `reach` covers the remaining foreground pointer and IME input
  checks (see issue #99).

## macOS media viewer

Run the example on a Mac with a Metal adapter. Give it a local movie
that AVPlayer can play.

```sh
cap cargo run --locked -p surface-platform --example media_viewer -- /absolute/path/movie.mp4
```

- Click **Open movie** to open the macOS file picker. Click **Cancel** and
  check that the selected movie stays the same. Open a different movie and
  check that the title and file list update.
- Click **Play** over the movie. Check that the picture and elapsed time
  advance. Click **Pause** in the playback controls and check that both stop.
- Drag the seek slider while paused and while playing. Check that the
  picture and elapsed time move to the chosen position.
- Use a movie with sound. Move the volume slider. Mute and unmute the
  movie, then check that the sound returns at the set volume.
- Check the minimum window size and titlebar. Enter and leave fullscreen
  with the playback control and with Cmd+Shift+F.
- Resize the window and drag the sidebar divider. Choose **Verification →
  Change Sidebar Width** and check that the menu action moves the divider.
  Move the window to a display with a different scale factor and check
  that the movie and playback controls stay aligned.
- Choose **Verification → Scroll Video Slot**. Check that the movie stays
  aligned and crops at the scroll edge. Choose it again to restore the
  slot. Choose **Verification → Toggle Video Slot** to hide and show it.
- Check zoom input over the movie. Pinch and hold Command while scrolling.
  Check ordinary scrolling in the viewport during the slot scroll test.
- Package the example in a macOS app bundle with movie document types
  declared in its Info.plist. In Finder, choose Open With for one movie
  while the app is closed. Repeat with a different movie while it runs.
  Drop a movie onto the Dock icon and then onto the window. Check the path
  and, for the window drop, the point in logical pixels.
- Choose **Verification → Toggle Quit Guard**. Check that Cmd+Q and menu
  Quit each call the close hook and leave the window open. Turn off the
  guard and quit. Check that app cleanup runs once.
- Run `sh scripts/check-gpu.sh` on the Mac. The raster tests cover
  default eviction and reuse of 70 thumbnails with 128 entries and 32 MiB.
  Use a window capture to check native video. The offscreen capture tests
  check pixels that Surface renders.

Refs #266, #267, #268, #269, and #270.

### Mac run on 2026-11-29

The test used macOS 27.2.1, Apple M1 Max, Metal, and a 2× display.

- The Surface example showed moving video through a partly transparent
  playback control. It received the playback click and a Command-wheel event
  over its video slot.
- The example handled a split drag, scroll, and slot hide and show. A
  window resize stopped at the configured minimum of 650 × 360 points.
- A temporary display mode change took the same window from 2× to 1× and
  back to 2×. The 920 × 640-point window kept the 718 × 588-point video
  frame and clip. The captures showed the playback control over moving
  video at each scale. The display returned to its original mode.
- Launch Services opened files on launch and while the app was running,
  including a Unicode path. A pointer drag from Finder delivered a movie
  at the expected window point (400, 250). A drop on the app's Dock icon
  opened a second movie. An AppKit test double also delivered two paths in
  order through the native window at (137, 88).
- A native menu item changed the sidebar width. Cmd+Q and menu Quit both
  reached the close hook and honored a veto. After the veto was cleared,
  menu Quit ran app cleanup once.
- The View menu opened fullscreen. In a signed test app, two AppKit
  Cmd+Shift+F events reached the Surface shortcut handler. The window
  entered fullscreen and then returned to 920 × 640 points.
- The workspace check passed 1,665 tests, native checks, and WebAssembly
  checks. The wheel regression test verifies that a declining handler can
  leave the pointer without losing a queued scroll on the same parent.
- The GPU script passed all 18 tests on Metal. The two separate GPU
  text-selection tests also passed.

Finder Open With opened the expected movie in the running app. The
cold-start run used Launch Services and delivered the file before the
first window. The physical trackpad pinch did not run. The headless
tests verified the pinch handler and node-local coordinates.

### Finder run on 2026-11-30

On macOS 27.2.1, Finder Open With launched the signed media viewer example
with a test movie. Finder opened a different test movie while the app was
still running. The same process logged both file-open events and selected
the full path that Finder sent each time.

## Offscreen capture

`Renderer::capture(list, width, height, scale)` renders a display list into an
offscreen texture of the renderer's own format and returns a `Capture` with
tightly packed RGBA8 bytes. It removes the 256-byte row padding and swaps BGRA
to RGBA when the renderer was built for a BGRA format, as the host prefers on
macOS. A side above `MAX_CAPTURE_SIDE` (8192) or the device limit returns
`RenderError::CaptureTooLarge`; `Capture::check_size` checks it without a GPU.
The library does not encode PNG. The GPU test
`gpu_offscreen_capture_reads_rgba_in_both_formats` saves `gpu-capture.png`
through the test-only `png` dev-dependency. Refs #126.

## Native DevTools screenshot

Run this on a Mac with a usable Metal adapter. The native Gallery journey
compares pixels to the expected Material colors, checks that theme changes
appear in the next PNG, and checks the scaled dimensions. It compares the
bytes from the raw API, CLI and MCP on the same frame. The CLI test also
checks the private file mode and an existing destination.

```sh
cap sh scripts/check-gpu.sh
cap cargo xtask web e2e devtools-native bridge-native bridge-native-compact bridge-web
```

The suite writes the native and scaled captures to its artifact directory.
See the [protocol and commands](devtools-protocol.md#native-screenshots).

## Native close smoke (real device only)

Recorded on 2026-11-13, on macOS (Darwin 25.5.0, Apple Silicon, Metal). This
check opens a real window. It cannot run in CI, so CI is not evidence for it.
Refs #104.

```text
cap cargo run --locked -p surface-showcase -- --smoke-close
Surface close smoke: run_with_wake returned Ok; app Drop ran 1 time(s); window and gpu dropped before app state: true
```

What the smoke does: it runs the showcase inside a wrapper app. After 1.5 s
a thread calls the `WakeHandle`. The app's `wake` then calls
`Queue::close()`. The process exits non-zero if any of these fail:

- `run_with_wake` returns `Ok`. This proves `about_to_wait` calls
  `event_loop.exit()`, which no headless test reaches.
- The app's `Drop` runs exactly once.
- The window and gpu are gone before the app `Drop` runs. The host checks a
  `Weak<Window>` after it drops its `Arc`, and the app reads the result
  from the hidden `surface_platform::WINDOW_RELEASED`. A run with no window
  fails, so the check cannot pass vacuously.
- A 10 s watchdog fails the run if the loop does not exit.

What it does not show:

- The `CloseRequested` + `Allow` → `event_loop.exit()` path (`HostStep::Exit`
  in `lib.rs`) is still not covered natively. It needs the reach check under
  #99.
- The `Err`-path drop order has no test.
- It does not press Cmd+Q, use the app menu Quit, log out or shut down.
  Reading the winit 0.30.13 source says Cmd+Q and Quit skip
  `close_requested` and the app `Drop`. See the follow-up issue linked from
  the pull request.
- It does not prove the window leaves the screen at once on macOS. Check
  that by eye.

Manual steps for the owner (not run by this session):

1. `cap cargo run --locked -p surface-showcase`, then press Cmd+Q. Expect
   the process to end with no `Drop` side effect. Use a test app that writes
   a file in `Drop` to see it.
2. Same, with the app menu Surface > Quit.
3. Same, with a log out or a shutdown.

## Motion, shapes and typography combined

Recorded on 2026-11-05, on macOS / Apple M1 Max (Metal) and Rust 1.96.1.
The three sections below this one (Motion, Shapes, Typography) were each
recorded with only that feature present. Their test counts and wording
describe those separate runs. This section records the combined tree.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, 116 Rust tests passed and 4 GPU tests ignored, native compilation and both example WASM libraries |
| `./scripts/check-gpu.sh` | PASS on Apple M1 Max / Metal: `gpu_offscreen_paints_clips_rounding_text_and_order`, `gpu_offscreen_per_corner_shapes`, `gpu_offscreen_bottom_corners_are_not_swapped` and `gpu_offscreen_motion_animates_color_and_corners` all ran with 0 ignored, and each printed a `GPU evidence: AdapterInfo` line |

No existing test assertion changed when the features were combined.
`Style` now holds `corners`, `transition` and four text fields. All six are
omitted from JSON at their defaults. The per-feature JSON tests run against
the combined `Style`, so a style that uses none of them exports as before.

Two new tests in `crates/surface-app/tests/features.rs` run all three
features in one `Runtime`. A node has `corners`, a `radius` that changes, a
styled label and a color `transition`. They check that:

- the blended display copy keeps the corner shape and paints a `Shape` op
  whose color is part-way between the two targets;
- the label paints as `StyledText` with its size, line height and weight,
  and its color blends too;
- layout keeps the target style and the 32 pixel line height while colors
  blend, so the bounds do not move.

The Material components now carry a shape token, a state change transition
and a type role together. Their `corners` are blended too. See
[Material motion](material.md#motion).

What this does not show:

- The GPU tests draw per-corner shapes, the older rounded, clipped and
  text scene, and a part-way color and corner transition (see the Motion
  section). No GPU run drew `StyledText`.
- No browser run was made for the combined tree. The WASM check proves
  compilation only.
- The headless clock tests do not measure frame pacing.
- No screenshot of the combined Material components was taken.

## Motion

Recorded on 2026-11-04, on macOS / Apple M1 Max and Rust 1.96.1. This is
a partial motion checkpoint. It does not complete the Material motion
foundation. See [Material components](material.md#motion) for the gaps.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, 62 Rust tests (1 GPU test ignored), native compilation and both example WASM libraries |
| `./scripts/check-gpu.sh` | PASS on Apple M1 Max / Metal. This is the existing offscreen paint test. It does not draw a transition. |

17 of the 62 tests cover motion: 5 for easing, validity, JSON and layout in
`surface`, 10 for the runtime in `surface-app`, and 2 for the Material
tokens and component adoption.

The runtime tests use a headless clock. They call `Runtime::set_time` with
chosen millisecond values and read the display list from `render()`. They
prove the blending, retargeting, reduced-motion and export rules. They do
not prove frame pacing. No test measures how often a native window or a
browser asks for and presents frames.

Corner motion was added later on 2026-11-05. Corners now blend, and `FULL`
resolves against the node size on each frame. Eleven runtime tests (C1 to C11)
in `crates/surface-app/tests/motion.rs` check this with the headless clock.
One GPU test, `gpu_offscreen_motion_animates_color_and_corners`, drives a
`Runtime` with the real offscreen renderer. It ran on Apple M1 Max / Metal
with 0 ignored and printed a `GPU evidence: AdapterInfo` line. At t=100 ms
the center pixel was within 3 per channel of (128, 0, 128). The corner
probes matched radius 20, between the start (0) and end (40) radii. With
`SURFACE_GPU_EVIDENCE` set, it also writes `gpu-motion-midpoint.png`.

Not verified:

- The native redraw loop (`needs_frame` then `request_redraw`) and the
  native clock were compiled, not run in a window.
- The browser clock, the `requestAnimationFrame` loop and the
  `prefers-reduced-motion` change listener passed the WASM compile check.
  They were not run in a browser.
- `SURFACE_REDUCED_MOTION=1` on native was not exercised by a test.
- No browser or native window screenshot shows a part-way transition.
- Linux and Windows hosts are unchecked.

## Shapes: per-corner radii and Material shape tokens

Recorded on 2026-11-04, on macOS / Apple M1 Max (Metal), Rust 1.96.1.
This covers `surface::Corners`, the `PaintOp::Shape` and
`PaintOp::ShapeStroke` commands, the per-corner shader and the
`surface_material::shape` tokens.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, workspace tests, WASM compilation of both example libraries |
| `./scripts/check-gpu.sh` | PASS on Apple M1 Max / Metal at the time of this section: the two GPU tests that existed then ran and passed. The script now runs 4 tests; see the first table in this file |

New Rust cases: 11 in `crates/surface/tests/it/shape.rs` (constructors,
resolve clamping, validation, JSON, legacy fallback, paint ops, state layer,
focus ring on legacy and corner nodes, parent clip) and 3 in `crates/surface-material/tests/shape.rs`
(token values, component mapping, a rendered top-rounded text field).

`gpu_offscreen_per_corner_shapes` renders a filled shape with two diagonal
rounded corners and a stroked shape with the other two. It reads back pixels.
It checks that rounded corners are empty, square corners are filled, and
that the interior and stroke edges are the expected color. The older
`gpu_offscreen_paints_clips_rounding_text_and_order` test is unchanged and
still passes, so uniform radii keep their pixels. `check-gpu.sh` now runs
every ignored test whose name contains `gpu_offscreen`. With
`SURFACE_GPU_EVIDENCE` set, the new test also writes `gpu-shapes.png`
next to `gpu-offscreen.png` under `artifacts/`.

These results do not show:

- Browser WebGPU behavior. The shader change was run on native Metal only.
  `scripts/browser-material.mjs` was not re-run for this change.
- Any adapter other than the Apple M1 Max.
- Rounded clipping. Children and text are still clipped by the rectangular
  parent clip.
- RTL mirroring of the `start` and `end` tokens.

## Typography and Material type scale

Recorded on 2026-11-04, on macOS / Apple M1 Max and Rust 1.96.1. This
covers text styles, line height, weights and the Material type scale.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, workspace all-feature tests (56 run, 1 GPU test excluded) and the WASM check for both examples |
| `./scripts/check-gpu.sh` | PASS on Apple M1 Max / Metal: the existing offscreen test, explicitly run |

The new Rust tests cover:

- `TextStyle` defaults, and `Style` JSON that omits the new fields at their
  defaults and round-trips.
- Layout rejection of an invalid weight, line height or letter spacing.
- A size-only `TextMeasurer` still compiling and measuring as before, with
  the line height rescaling its height.
- Layout measuring with each node's own text style.
- Paint keeping the old `Text` ops for size-only styles and emitting
  `StyledText` for any other style.
- Editing caret height following the styled line height.
- `TextSystem` applying line height, weight and family. The weight test loads
  a patched copy of the bundled font, built in memory, whose glyphs are
  twice as wide, and checks the measured width. The family test measures the
  same text in Tuffy and in Noto Sans CJK TC and requires different widths.
  It also checks that a named family picks the nearest weight inside its own
  family, that an unknown name measures like the default family, and that
  Han text in a Tuffy request still falls back to a face that has the glyphs.
- All 30 type scale constants against the androidx values, and the theme's
  component adoption of those roles.

Existing tests needed no assertion changes for the Material adoption.

What this does not show:

- The GPU test is the existing one. It does not paint `StyledText` or a
  weighted face, so styled text on a GPU is unverified.
- No browser run was made. The WASM check proves compilation only.
- Letter spacing is not rendered, and Medium and Bold render with the
  regular face. See [Material components](material.md#typography).
- Measured widths show that a named family reaches a different face. No
  screenshot was taken of Tuffy text or of a mix of the two typefaces.
- The default family treats the bundled Tuffy as a regular face even though
  it declares weight 500. The test does not judge whether that is the right
  look. It pins that every default-family weight measures the same until a
  heavier face is added.
- Native and browser screenshots of the new type scale were not taken.

The behavior of weight and family matching was read from the cosmic-text
0.12.1 source and checked with a throwaway shaping run before the fix. In
that run `Family::Name("Tuffy")` at weight 400 shaped with Noto Sans CJK TC.
At weights 500 and 700 the same request shaped with Tuffy. That is why the
text system resolves the exact face weight itself.

## Material controls and current DOM export

Recorded on 2026-11-04, on macOS / Apple M1 Max, Rust 1.96.1 and
Chrome 157.0.8103.38. This is a partial Material checkpoint.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, 38 Rust cases, native compilation and both example WASM libraries |
| `./scripts/check-gpu.sh` | PASS on Metal: rounded stroke edge/interior, filled shapes, text, clipping and paint order |
| `cap cargo run --locked -p surface-material-gallery -- --smoke` | PASS: two native GPU frames |
| `./scripts/build-web.sh` and `./scripts/build-gallery.sh` | PASS: both browser packages built |
| `node scripts/browser-smoke.mjs` | PASS: original pointer/keyboard/theme/resize/scroll journey, no errors |
| `node scripts/browser-ime.mjs` | PASS: 40 composition/input events; current DOM export before and after Chinese commit; no errors |
| `node scripts/browser-material.mjs` | PASS: choices, disabled skip, manual groups, slider pointer/keys, button release, chips, both themes, dialogs/menus, mobile panel sizing and DOM export; no errors |

The 38-case run excludes one GPU test. That test was then explicitly run
and passed. Generated evidence is under `artifacts/`: `dom-export.json`,
`material-dom-export.json`, the browser JSON logs and gallery screenshots.
The export test also checks current tree links, deterministic reads,
controlled preedit/commit isolation and missing geometry after invalidation.
The dialog browser test repeats forward and reverse Tab cycles. It checks
both Rust focus and the actual canvas/textarea focus. Returning from an
input keeps keyboard focus on the canvas. Internal focus transfers do not
clear the runtime focus.

Linux hosted CI also passed at implementation commit
`7a57f4c65ad93569b735a86e6e5160f67792ea1d` in
[run 41773509204](https://github.com/faberline/surface/actions/runs/41773509204).
It ran format, Clippy with warnings denied, workspace all-feature tests
and WASM checks for both examples. The push run 41773481274 passed too.

The native gallery smoke proves window presentation, not every component
interaction. The own-window macOS Zhuyin prototype failed to produce a
preedit event. Native composition and its candidate popup remain unverified.
No Material family or full native editing acceptance is claimed.

## Chinese editing update

Recorded on 2026-11-04 on the same macOS environment below.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, 28 Rust tests, native and WASM compilation |
| `./scripts/check-gpu.sh` | PASS: explicitly executed on Apple M1 Max / Metal |
| `cap cargo run --locked -p surface-showcase -- --smoke` | PASS: two presented native GPU frames |
| `node scripts/browser-smoke.mjs` | PASS: original pointer/keyboard/theme/resize/scroll journey; no errors |
| `node scripts/browser-ime.mjs` | PASS: Chrome 157.0.8103.38 composition, replacement, focus cancellation, grapheme deletion, undo/redo, and caret host placement; 40 events, no errors |

Native paste, caret movement, deletion and undo were observed in a visible
macOS window. Native OS composition and the candidate popup remain unverified.
See [text input](text-input.md) for the exact limits. This update does not
complete the full Material catalog or Core/Jet migration.

## Initial framework

Recorded on 2026-11-03, Asia/Taipei. This is evidence for the initial
standalone framework, not production acceptance of the Core/Jet backlog.

Environment: macOS on Apple M1 Max, Rust 1.96.1, wgpu 24.0.5,
glyphon 0.8.0, Taffy 0.7.7, wasm-bindgen CLI 0.2.129, Chrome 156.0.8078.80.

| Check | Observed result |
| --- | --- |
| `./scripts/check.sh` | PASS: format, Clippy with warnings denied, 19 Rust behavior tests, native compilation, WASM compilation |
| `./scripts/build-web.sh` | PASS: WASM binary and matching browser bindings generated |
| `./scripts/check-gpu.sh` | PASS: one explicitly executed GPU test on Apple M1 Max / Metal |
| `cap cargo run --locked -p surface-showcase -- --smoke` | PASS: real native window presented two GPU frames and exited successfully |
| `node scripts/browser-smoke.mjs` | PASS: real WASM/WebGPU journey, no page or console errors |

The ordinary Rust run deliberately excludes the GPU test. That test was
then run explicitly and passed. It verifies color pixels, rounded corners,
clipping, visible font rasterization, and rectangle/text paint order.
GPU access is required. A restricted-process run returned `NoAdapter`;
the run with OS GPU access passed. No missing adapter was treated as a skip.

The browser used a real Apple `metal-3` adapter, with
`isFallbackAdapter=false`. The browser smoke run uses a fresh headless
profile and the `--enable-unsafe-webgpu` test flag. It tested:

- Counter updates through pointer and keyboard input.
- Tab focus and disabled-control behavior.
- Controlled text input and backspace.
- Light/dark theme state.
- Device scale factor 2, with the canvas buffer matching its CSS size times
  the device scale. UI coordinates and pointer coordinates agree.
- Resize from 1000×900 to 480×600, followed by a successful control click.
- Wheel input that changed the actual semantic node position.

The final browser state was
`count=3;dark=true;name=Chri;nodes=18;focused=increment`.
Local generated evidence lives under `artifacts/`. The screenshot in
[`images/showcase.png`](images/showcase.png) is from that browser run.

## Re-run the browser tests

The browser and bridge tests are Rust, in [`e2e/`](../e2e). They drive
Chrome through jet-bridge's CDP client; there is no Node or Python step.
One command builds every input and runs every suite:

```sh
cap cargo xtask web e2e
```

The suites are `smoke`, `ime`, `material`, `bridge-native`,
`bridge-native-compact`, `bridge-web`, `devtools-native` and
`devtools-headless`. Name some to run only those. `devtools-headless`
checks PNG output without a window. `devtools-native` opens the native
gallery window and speaks the devtools protocol over raw TCP. See
[devtools-protocol.md](devtools-protocol.md#native-transport).

For a failed bridge CLI command, read the suite's `*-stderr.log` under
the artifacts directory. The native bridge test
`large_snapshot_reaches_a_slow_reader_as_one_complete_line` checks that
a 3 MiB response reaches a slow client with its final newline intact.
On macOS an accepted socket can inherit the listener's nonblocking mode.
The bridge uses blocking I/O with timeouts for each connected client.

`--no-build` reuses the last build. `SURFACE_CHROME` selects Chrome and
`SURFACE_CHROME_ARGS` adds browser flags. Each browser suite starts its own
local HTTP server on a free port; `--url` tests an already running server
instead. Each case prints its step IDs and check count. The run fails when
a case fails, skips a step, runs no check, or when no case runs.

The rows above that name `node scripts/*.mjs` or `scripts/bridge-e2e.py`
record runs of the earlier scripts, which these suites replace (#62).

## Remaining qualification

Windows/Linux native GPU runtime, other browsers, full IME editing,
screen readers, performance/load and release packaging remain open.
Core and Jet have draft migration PRs with local evidence. Hosted
consumer acceptance is separate. Linux builds and Rust behavior passed
at the input checkpoint below. This does not prove a Linux GPU/window journey.

The pinned dependency `block 0.1.6` reports a Rust future-compatibility
warning through the native graphics stack. Current Rust 1.96.1 checks pass.
Upgrade the graphics stack before claiming support for later toolchains.

## Hosted CI

Surface is public. [Run 41762321151](https://github.com/faberline/surface/actions/runs/41762321151)
passed at `1754a2e96e487ea693be558041abdf21ffc63d27`: Linux format,
Clippy, workspace all-feature tests and WASM check. This is the input
checkpoint, before the Material/export changes above. Later commits need
their own run.

[Run 42172139938](https://github.com/faberline/surface/actions/runs/42172139938)
passed at `b3c49177a442ab85a84effd0037bbc810435de5d`, which tag `v0.1.0`
points at. It ran the provenance check, format, Clippy, workspace
all-feature tests (117 passed, 0 failed, 4 ignored) and the wasm32 checks.
The wasm32 checks cover both examples, and `ui-runtime` with all features
and with no default features. The 4 ignored GPU tests did not run.

### Historical startup block

[Initial run 41668157876](https://github.com/faberline/surface/actions/runs/41668157876)
ended with `failure` before executing any job step. GitHub's check
annotation states:

> The job was not started because recent account payments have failed or your spending limit needs to be increased.

That initial run remains a failed, unrun gate. The later successful run
above supplies separate evidence at its exact head.

## Headless driver (`surface-driver`)

The unpublished `crates/surface-driver` dev crate drives any `surface_app::Application`
in-process with deterministic `surface::testing::FixedMetrics`, virtual-time and
real-time (`Runtime::wake`) waits, semantic selectors, typed actions, and non-overwriting
evidence bundles (without `winit` or `surface-platform`). Run `cargo test --locked -p surface-driver`
for CPU journeys; enable `--features gpu` and run `sh scripts/check-gpu.sh` on a real adapter
for the optional offscreen PNG screenshot step.
