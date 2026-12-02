# Reproduce Lists in Surface v0.1.121

Check out the exact source listed in the evidence. Run the commands from
that checkout.

    git switch --detach 7d07983a1b630be790c24a3b44c507e11f9f7416
    export PATH="$HOME/.cargo/bin:$PATH"
    export CARGO_BUILD_JOBS=2
    export CARGO_TARGET_DIR="$(mktemp -d)"
    cap sh scripts/check.sh
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
      --features surface-material-gallery/devtools
    cap cargo xtask web build material-gallery --no-compress \
      --out "$CARGO_TARGET_DIR/web/release/material-gallery"

Set SURFACE_CHROME to the installed Google Chrome executable. This command
runs the Material registry with headless WebGPU.

    "$CARGO_TARGET_DIR/debug/surface-e2e" --chrome "$SURFACE_CHROME" \
      --web-root "$CARGO_TARGET_DIR/web/release" \
      --artifacts "$CARGO_TARGET_DIR/lists-browser" material

M161–M200 cover the List styles, roles, motion, media, expansion, selection,
and reordering. M476 checks the resolved Canvas, Button, Highlight and
GrayText colors, 320 dp RTL at 200% text, and the restored Material colors.
M477 checks the actual press wave, cancellation and keyboard focus on
separate row actions, the disclosure and its child, and a reorder command.
It also checks that the reorder grip still drags the row.

For the native light run, start the Gallery with these options. Follow the
[headless Gallery instructions](https://github.com/faberline/surface/blob/7d07983a1b630be790c24a3b44c507e11f9f7416/docs/devtools-protocol.md#headless-native-gallery)
to connect the CLI to the same session.

    "$CARGO_TARGET_DIR/debug/surface-material-gallery" --headless \
      --width 960 --height 804 --forced-colors field-pair
    surface-devtools action activate section-2
    surface-devtools action activate lists-demo-show
    surface-devtools action activate lists-demo-segmented
    surface-devtools action activate lists-demo-multi
    surface-devtools dom snapshot
    surface-devtools page screenshot --scale 1 --max-side 1200 --out lists-multiple.png

Start a separate native run at 320 × 900 with the dark forced palette.
Activate the Lists view. Set lists-demo-rtl, lists-demo-large-text and
lists-demo-segmented. Open lists-demo-select. Tab into the list to reach
the selected C row. Press Up to skip disabled B and reach A. Press Down
twice to reach the long D row. Press Enter to select D. Capture the same
state over Page.screenshot, the CLI and MCP page_screenshot. Press Tab
to leave the list and capture the state with focus outside it. Compare
the three PNG files from each state byte for byte.

The native forced palette is a test fixture. The Chrome run reads the
browser's system color roles after enabling forced colors. Native logical
keys check focus and activation. The browser cases send trusted mouse and
emulated touch input. Run offscreen Metal on a real adapter as a separate
check.

    cap sh scripts/check-gpu.sh
