# Reproduce Menus in Surface v0.1.118

Use source revision bbc9ceef15543669b104124bda2d7f8b1ddcbcd8. The source manifest covers 816 tracked files.
Run from a checkout dedicated to this replay.

    git switch --detach bbc9ceef15543669b104124bda2d7f8b1ddcbcd8
    export PATH="$HOME/.cargo/bin:$PATH"
    export CARGO_BUILD_JOBS=2
    export CARGO_TARGET_DIR=/tmp/cargo-target/surface-menus-repro
    cap sh scripts/check.sh
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
      --features surface-material-gallery/devtools
    cap cargo xtask web build material-gallery --no-compress \
      --out "$CARGO_TARGET_DIR/web/release/material-gallery"

The Web build uses wasm32-unknown-unknown, wasm-bindgen 0.2.129, and
Binaryen 133. Set `SURFACE_CHROME` to Google Chrome. Run the full Material
suite on a machine with WebGPU.

    "$CARGO_TARGET_DIR/debug/surface-e2e" --chrome "$SURFACE_CHROME" \
      --web-root "$CARGO_TARGET_DIR/web/release" \
      --artifacts "$CARGO_TARGET_DIR/menus-browser" material

M267–M269 cover Baseline. M370–M375 cover the Expressive palettes,
groups, and choice rows. M470 adds a child menu, keyboard focus, descriptions,
reversible motion, and pointer activation. M471 covers system colors and
a 320 dp RTL viewport at 200% text. It verifies scrolling, the full
shortcut, hover and press paint, and a disabled command.

Follow the [headless Native Gallery guide](https://github.com/faberline/surface/blob/bbc9ceef15543669b104124bda2d7f8b1ddcbcd8/docs/devtools-protocol.md#headless-native-gallery)
for the private DevTools session. Start with 960 × 804 and
`--forced-colors radio-selected-pair`.

    export PATH="$CARGO_TARGET_DIR/debug:$PATH"
    surface-devtools action activate section-2
    surface-devtools action activate menu-demo-expressive-show
    surface-devtools action activate menu-demo-vibrant
    surface-devtools action activate menu-demo-opener
    surface-devtools action key right
    surface-devtools dom snapshot
    surface-devtools page screenshot --out menus-wide-submenu.png

Use 320 × 820 with `--forced-colors dark` for the compact replay. Activate
`menu-demo-theme`, `menu-demo-rtl`, `menu-demo-large-text`, and `menu-demo-bottom`
before opening the menu. Use Left Arrow to open the child in RTL. Use
Down Arrow to focus the disabled CSV row. Press Enter and check that it
sends no command. Press Escape twice to return to the trigger. Repeat the
menu capture with the PDF row showing the full shortcut.

Capture the same frame with `Page.screenshot` and the MCP `page_screenshot`
tool. Use a scale of 1 and the same maximum side as the CLI. Compare the
decoded PNG bytes. Run the repository's offscreen suite on Metal.

    cap sh scripts/check-gpu.sh

The native profiles inject system colors. Chrome uses browser
emulation. The accessibility tests inspect roles, states, names,
descriptions, and focus.
