# Reproduce Dialogs in Surface v0.1.117

Use source revision 91124ab65b12c9f19747be369ce8d8db1c6f9a30. The source
manifest lists all 809 tracked files. Run the commands from the source root.

    git switch --detach 91124ab65b12c9f19747be369ce8d8db1c6f9a30
    export PATH="$HOME/.cargo/bin:$PATH"
    export CARGO_BUILD_JOBS=2
    export CARGO_TARGET_DIR=/tmp/cargo-target/surface-dialogs-repro
    cap sh scripts/check.sh
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
      --features surface-material-gallery/devtools
    cap cargo xtask web build material-gallery --no-compress \
      --out "$CARGO_TARGET_DIR/web/release/material-gallery"

The Web build uses wasm32-unknown-unknown, wasm-bindgen 0.2.129, and
Binaryen 133. Set SURFACE_CHROME to the Chrome executable. Run the full
Material WebGPU suite.

    "$CARGO_TARGET_DIR/debug/surface-e2e" --chrome "$SURFACE_CHROME" \
      --web-root "$CARGO_TARGET_DIR/web/release" \
      --artifacts "$CARGO_TARGET_DIR/dialogs-browser" material

M256–M263 cover the dialog layouts, modality, editing, focus, and motion.
M469 adds real Canvas and Button role paint in forced colors. It checks the
320 dp Full-screen editor at 200% text. It scrolls to the last line of the
discard warning and checks both pinned actions. It saves once, opens a new
draft, and discards it.

Follow the [headless Native Gallery guide](https://github.com/faberline/surface/blob/91124ab65b12c9f19747be369ce8d8db1c6f9a30/docs/devtools-protocol.md#headless-native-gallery)
to create the private DevTools session. Use a 960 × 804 viewport with
--forced-colors field-pair. Use 320 × 820 with --forced-colors dark for the
compact run.

    export PATH="$CARGO_TARGET_DIR/debug:$PATH"
    surface-devtools action activate section-2
    surface-devtools action activate dialog-demo-show
    surface-devtools action activate dialog-demo-basic-open
    surface-devtools page screenshot --out dialogs-wide-basic.png

Use dialog-demo-alert-open for the Alert and dialog-demo-edit-open for the
editor. In the compact run, activate dialog-demo-rtl and
dialog-demo-large-text before opening the editor. Fill dialog-demo-editor,
press Escape to open the discard confirmation, and press Escape again.
Check that focus returns to the editor and that the draft remains. Open the
confirmation with the Close action and choose Keep editing. Check that
focus returns to Close and that the same draft remains.

Capture the same Native state through Page.screenshot, CLI, and the
MCP page_screenshot tool. Compare the decoded PNG bytes. Run the offscreen
Metal checks on a real adapter.

    cap sh scripts/check-gpu.sh

The Native profiles inject system color pairs. Chrome emulates forced
colors. The accessibility reports record names, descriptions, and focus.
