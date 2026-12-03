# Reproduce Toolbars in Surface v0.1.122

Use the exact source and released base from the evidence record.

    git switch --detach c24979d2489e13a3dab8268490453b02302821ad
    git merge-base --is-ancestor 9436779853433dc671c24bf0a2d530e11b79d87f HEAD
    export PATH="$HOME/.cargo/bin:$PATH"
    export CARGO_BUILD_JOBS=2
    export CARGO_TARGET_DIR="$(mktemp -d)"
    cap sh scripts/check.sh
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
      --features surface-material-gallery/devtools
    cap cargo xtask web build material-gallery --no-compress \
      --out "$CARGO_TARGET_DIR/web/release/material-gallery"

Set `SURFACE_CHROME` to the installed Google Chrome executable. Run the full
Material registry with headless WebGPU.

    "$CARGO_TARGET_DIR/debug/surface-e2e" --chrome "$SURFACE_CHROME" \
      --web-root "$CARGO_TARGET_DIR/web/release" \
      --artifacts "$CARGO_TARGET_DIR/toolbars-browser" material

The registry runs 472 cases. M478, M479 and M480 check toolbar collapse,
motion and paired controls during touch input. The run uses browser input
emulation. It does not prove input on a physical touch screen.

For native captures, start the Gallery at 960 × 804 in light mode. Connect
the CLI and MCP page screenshot tools to the same headless session.
Capture the docked and floating toolbar layouts. Capture expanded, collapsed
and hidden states with and without the floating action button. At 320 × 900,
use dark mode, right-to-left text and 200% text size. Capture the paired
controls and check their spacing at the edge. Compare Page.screenshot, CLI
and MCP PNG files byte for byte.

Native keyboard actions check focus and activation. They do not prove physical
touch or wheel input. Run the offscreen Metal checks on a real Metal adapter.

    cap sh scripts/check-gpu.sh
