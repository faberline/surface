# Surface Tabs v0.1.100 local evidence

The tested source is the parent of this evidence commit,
`2bfaef4e8bbd7020f3efc4060ae8e7f38fe9425f`.
Its tree is `d614479e8fdbda87155d45cbaa5befad95777da6`.
The 785 tracked source paths and the built outputs have separate manifests in
[build](build). The local checks cover 1,697 Rust tests, three WebAssembly
checks, provenance, formatting, and Clippy.

## Executed coverage

- Chrome WebGPU passed 423 ordered Material steps and 35,975 checks.
  The replay covered the Primary and Secondary variants, fixed and scrollable
  layouts, text and icons, optional badges, the tab and panel relationship,
  pointer and touch input, focus and selection, page swipe, clipped labels,
  Forced Colors, Increased contrast, and both themes. The [browser evidence](browser)
  includes original sampled screenshots, logs, and the window observation.
- The stock native Gallery completed two light and two compact dark RTL runs
  at 200% text. Page.screenshot, CLI, and MCP returned the same bytes.
  The separate [native Runtime fixture](native/runtime-fixture) used injected
  logical pointer events and actual Metal paint. It checked disabled and
  enabled selection, keyboard focus, named panels, and Increased contrast.
  All 95 CoreGraphics samples showed zero windows. Device touch, OS contrast
  notifications, and spoken assistive output were outside the headless runs.
- The actual [offscreen Metal runs](metal) passed 17 renderer tests, two
  raster-cache tests and two text-selection tests. The manual clipboard test
  did not run. This packet records local execution.

## Check the recorded evidence

From this directory, run the integrity check and the independent readers.
The browser reader uses Python 3 and Pillow.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/verification/readback.py --baseline browser/baseline browser/captures
python3 -B native/runtime-fixture/verify.py
```

The browser reader checks M417–M418, M422, M441–M442 and the Regular,
Medium, and Bold samples. It compares the tracked tab label pixels with
the archived pre-tracking baseline. M421 divider samples and their report
are in [browser/captures](browser/captures). The stock native source and
transport logs are in [native/captures](native/captures).

## Reproduce

Check out the tested parent in a clean scratch directory and use the
repository Rust build settings. The original paths, flags, inputs and
SHA-256 pins are in [build/tools](build/tools), [native/tools](native/tools),
[browser/tools](browser/tools), and [the browser invocation](browser/invocation.json).
Use fresh output directories and adjust the checkout and executable paths
for the local machine. The native guards use macOS CoreGraphics and the
native renderer requires Metal.

```sh
cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress --out /tmp/surface-tabs-replay/web/material-gallery
"$CARGO_TARGET_DIR/debug/surface-e2e" --web-root /tmp/surface-tabs-replay/web --artifacts /tmp/surface-tabs-replay/artifacts material
cap sh scripts/check-gpu.sh
cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture
```

[The prior tracked proof](https://github.com/faberline/surface/tree/7dcd227fd73a73d7c8757ab9c9017b757bc1bc71/docs/evidence/md3/tabs-tracked-preview) and
[the original completion preview](https://github.com/faberline/surface/tree/fbebe7c666277cf2807820058ced0dcc25ad9f6e/docs/evidence/md3/tabs-completion-preview)
record the earlier source, previews and detail for both layouts. The
[Stitch receipt](STITCH-GATE-SANITIZED.json) records scope and readback
hashes from before implementation.
