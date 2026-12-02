# Reproduce Search in Surface v0.1.119

Use source revision `a145cf7f20e4d096c74f703534e9f6451af00fef`. The source manifest covers 817 files.
Run in a checkout dedicated to the replay.

    git switch --detach a145cf7f20e4d096c74f703534e9f6451af00fef
    export PATH="$HOME/.cargo/bin:$PATH"
    export CARGO_BUILD_JOBS=2
    export CARGO_TARGET_DIR="$(mktemp -d)"
    cap sh scripts/check.sh
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
      --features surface-material-gallery/devtools
    cap cargo xtask web build material-gallery --no-compress \
      --out "$CARGO_TARGET_DIR/web/release/material-gallery"

Set `SURFACE_CHROME` to an installed Google Chrome binary. The full
Material suite uses headless Chrome with WebGPU.

    "$CARGO_TARGET_DIR/debug/surface-e2e" --chrome "$SURFACE_CHROME" \
      --web-root "$CARGO_TARGET_DIR/web/release" \
      --artifacts "$CARGO_TARGET_DIR/search-browser" material

M248–M255 exercise both layouts and styles, keyboard and pointer input,
the 599–600 dp breakpoint, focus, editor selection, forced colors and
motion. M472 checks collapsed bar states, host colors, status
announcements, and trusted touch input in Chrome.

Follow the [headless Native Gallery guide](https://github.com/faberline/surface/blob/a145cf7f20e4d096c74f703534e9f6451af00fef/docs/devtools-protocol.md#headless-native-gallery).
Use a 960 × 804 viewport and `--forced-colors field-pair` for the first run.

    export PATH="$CARGO_TARGET_DIR/debug:$PATH"
    surface-devtools action activate section-1
    surface-devtools action activate search-overlay-demo-show
    surface-devtools action activate search-overlay-demo-opener
    surface-devtools action fill search-overlay-demo-input '設計'
    surface-devtools dom snapshot
    surface-devtools page screenshot --max-side 1200 --out search-wide.png

For the 320 × 820 replay, choose `--forced-colors dark`. Activate
`search-overlay-demo-theme`, `search-overlay-demo-style`,
`search-overlay-demo-rtl` and `search-overlay-demo-large-text` before
opening Search. Move through the result rows with Tab. Press Shift+Tab
to return to the editor and Escape to close Search. Check that focus
returns to the opener.

Use `Page.screenshot`, the CLI and MCP `page_screenshot` without
advancing the selected frame. Use a scale of 1 and a 1200-pixel maximum
side for each capture. The decoded PNG files should match.

Run the offscreen suite on a Metal adapter on macOS.

    cap sh scripts/check-gpu.sh

The native runs use injected palettes. Chrome emulates forced colors
and sends trusted browser input. Accessibility evidence records names,
roles, state, focus and live status.
