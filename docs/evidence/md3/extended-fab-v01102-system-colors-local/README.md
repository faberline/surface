# Material 3 Extended FAB v0.1.102 local verification

The tested source is `49824333b6b6599396daed8699bbe04ff8ed93bb`.
Its tree is `6ae36c13953da90c3bd8cb1c411b7ad5fcf8ad00`. The source
manifest covers 789 files.

- The workspace passed 1,714 Rust tests, provenance, formatting, Clippy
  and three WebAssembly checks. The default run recorded 24 ignored tests.
- Headless Chrome 158.0.8127.37 with WebGPU passed 431 Material steps
  and 36,430 checks. The window monitor saw one Chrome launch, 2,105
  samples, zero visible test windows and zero remaining test processes.
- Native Metal ran the wide light and compact dark RTL profiles twice.
  Page.screenshot, the CLI and MCP produced identical PNG bytes for each
  capture. The original frames and window counts are in `native/raw/`.
- The timed ripple fixture passed on Apple M1 Max Metal. The separate
  offscreen and text selection suites passed 21 and 2 Metal tests.

The native captures used the authored palettes. Chrome supplied the
system color pairs. Physical touch, spoken screen-reader output and
manual clipboard did not run.

## Verify the recorded evidence

Run these commands in this directory. The Browser readers need Python 3
with Pillow. They read the original PNGs and Chrome reports.

```sh
shasum -a 256 -c SHA256SUMS
(cd native/raw && shasum -a 256 -c SHA256SUMS)
sh verification/replay-browser.sh /tmp/surface-extended-fab-replay
```

`browser/runner.log` is the complete original Material log. The guard
summaries retain the counts and the original receipt hashes. The
archive contains the captures used by the seven independent readers.

## Reproduce the runtime

Use the tested source commit above. Run the following from the root of
that checkout. Use the pinned source manifest in `build/source.sha256`
to check the checkout before you build.

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-extended-fab-replay
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress --out "$CARGO_TARGET_DIR/web/release/material-gallery"
"$CARGO_TARGET_DIR/debug/surface-e2e" --chrome-arg --disable-updater-scheduler --web-root "$CARGO_TARGET_DIR/web/release" --artifacts /tmp/surface-extended-fab-browser material
cap sh scripts/check-gpu.sh
cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture
```

The original Browser and native adapters are in `runtime-tools/`.
The native adapter runs Page.screenshot, CLI and MCP on the sealed
Gallery build. `runtime-tools/fresh-runtime/README.md` gives the flags.
The timed fixture source, input seal and raw Metal frames are in `timed/`.
