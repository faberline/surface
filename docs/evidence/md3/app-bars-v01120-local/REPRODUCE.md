# Reproduce App Bars in Surface v0.1.120

Use source revision `11eef713f3ad733efb167ce84ac5f7f0f2c12964` and a checkout dedicated to the replay.
Check `source.sha256` from that checkout.

    git switch --detach 11eef713f3ad733efb167ce84ac5f7f0f2c12964
    export PATH="$HOME/.cargo/bin:$PATH"
    export CARGO_BUILD_JOBS=2
    export CARGO_TARGET_DIR="$(mktemp -d)"
    cap sh scripts/check.sh
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
      --features surface-material-gallery/devtools
    cap cargo xtask web build material-gallery --no-compress \
      --out "$CARGO_TARGET_DIR/web/release/material-gallery"

Set `SURFACE_CHROME` to the installed Google Chrome executable. The
Material suite uses headless Chrome with WebGPU.

    "$CARGO_TARGET_DIR/debug/surface-e2e" --chrome "$SURFACE_CHROME" \
      --web-root "$CARGO_TARGET_DIR/web/release" \
      --artifacts "$CARGO_TARGET_DIR/app-bars-browser" material

M56–M62 cover the bar layouts, wheel scroll, search input, actions and
keyboard focus. M473 measures the Search View while it opens and closes.
M474 uses trusted touch events to hide and reveal the bar and to cancel
a contact. M475 measures title alignment and paint in the wide and
320 dp dark RTL views at 200% text.

Follow the [headless native Gallery guide](https://github.com/faberline/surface/blob/11eef713f3ad733efb167ce84ac5f7f0f2c12964/docs/devtools-protocol.md#headless-native-gallery).
Use a 960 × 804 viewport. Activate `section-1` and `app-bar-demo-show`.
Select `app-bar-demo-small` or `app-bar-demo-center`.

    surface-devtools dom snapshot
    surface-devtools page screenshot --scale 1 --max-side 1200 --out app-bar.png

Start a new headless Gallery at 320 × 820. Activate `theme`,
`app-bar-demo-rtl`, and `app-bar-demo-scale`. Choose
`app-bar-demo-large`, then activate `app-bar-demo-long-title` and
`app-bar-demo-center-title`. Take a screenshot. Choose
`app-bar-demo-search` and take another. Tab to
`app-bar-demo-search-entry` and press Enter.

    surface-devtools action fill app-bar-demo-search-input '設計'
    surface-devtools dom snapshot
    surface-devtools page screenshot --scale 1 --max-side 1200 --out app-bar-search.png
    surface-devtools action key escape

Check that focus returns to `app-bar-demo-search-entry`. Capture the same
settled state with Page.screenshot, the CLI and MCP `page_screenshot`.
Use the same scale and size limit on all three paths. Compare the PNG
bytes. Use Chrome to replay wheel and touch behavior.

Run the offscreen suite on a Metal adapter on macOS.

    RUST_TEST_THREADS=1 cap sh scripts/check-gpu.sh
