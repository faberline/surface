# Reproduce Surface Chips v0.1.116

Use the exact source commit `9ce9ebd0c426468151ca18f0d8ec950d3bd59f6c`.
The source file manifest in this archive binds 808 files. Run these commands
from the repository root.

```sh
git switch --detach 9ce9ebd0c426468151ca18f0d8ec950d3bd59f6c
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-chips-v01116
cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
  --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress \
  --out "$CARGO_TARGET_DIR/web/release/material-gallery"
```

The release build uses Rust's `wasm32-unknown-unknown` target, wasm-bindgen
0.2.129, and Binaryen wasm-opt 133. Use Chrome with a WebGPU adapter.

```sh
"$CARGO_TARGET_DIR/debug/surface-e2e" \
  --chrome "$SURFACE_CHROME" --web-root "$CARGO_TARGET_DIR/web/release" \
  --artifacts "$CARGO_TARGET_DIR/chips-browser-evidence" material
```

M290–M293 cover the seven appearances, grid and action roles, and measured
compact layout. M467 covers the forced colors. M468 covers moving within a
field, moving to another field, cancellation, keyboard and emulated touch,
and keyboard reveal at 320 × 440 with 200% text.

For Native, follow the headless Gallery session setup in the linked protocol
guide. Start at 960 × 804 for light and 320 × 960 for dark RTL with 200% text.
Use the same shell that exports `SURFACE_DEVTOOLS_SESSION` for the Gallery.
Run the compact actions only in the 320 × 960 session.

```sh
export PATH="$CARGO_TARGET_DIR/debug:$PATH"
surface-devtools action activate chip-demo-show
surface-devtools action activate chip-reorder-show
```

```sh
surface-devtools action activate chip-reorder-theme
surface-devtools action activate chip-reorder-rtl
surface-devtools action activate chip-reorder-large
```

Repeat `surface-devtools action key tab` and check focus with
`surface-devtools dom snapshot`. In the wide session, stop at
`chip-reorder-later` and send `surface-devtools action key enter`.
Check that `chip-reorder-chen` has moved down one position and has focus.
Repeat Tab up to `chip-reorder-move-field` in each session. Send Enter and
check that Chen moved to the Cc field with focus. The independent Remove
target is `chip-reorder-chen-remove`.

```sh
surface-devtools page screenshot --max-side 960 --out chips.png
cap sh scripts/check-gpu.sh
```

Capture the same Native state through the `Page.screenshot` protocol and MCP
and compare the decoded PNG bytes with the CLI output. The Gallery option
`--forced-colors field-pair` injects distinct Canvas and Button pairs for paint
checks. The Browser forced color and touch tests use Chrome emulation.

Run the offline check from this archive directory. Set `SURFACE_SOURCE` to
the exact source checkout. The check reads the six original M468 files.

```sh
python3 verification/verify_reorder.py --receipt-root browser \
  --sha256-allowlist verification/m468-originals.sha256 \
  --source-receipt verification/source.json --source-root "$SURFACE_SOURCE"
```

[Native DevTools protocol](https://github.com/faberline/surface/blob/9ce9ebd0c426468151ca18f0d8ec950d3bd59f6c/docs/devtools-protocol.md#headless-native-gallery)
