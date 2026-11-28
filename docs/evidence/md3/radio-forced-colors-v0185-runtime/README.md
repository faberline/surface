# Material 3 Radio forced colors

Surface commit `9613aea17633488a9d0876adbdd9b80e8760acf3` uses tree `bfbc63f0101f8e5d56b2c8085974f0fe44d237a3`.
The manifest covers 718 files. The new Radio builder uses the
resolved host selected-item pair and disabled text ink when available.
The caller still controls selection and uses the same option geometry.

Chrome changed the live forced-colors setting while a radio kept focus.
The real arrow key selected the next option. The Browser reader decoded
the checked, unchecked, focused and disabled paint and retained their Chrome
accessibility states. The focused replay passed 627 checks.
The initial run found a wrong field in the test's reference palette reader.

The complete headless Chrome suite passed 392 ordered Material
steps and 32,918 checks. The workspace, three Wasm checks and
the separate Metal tests passed. Two native replays returned 10
original PNGs with Page.screenshot, CLI and MCP byte parity. All
8 processes exited. The observer checked
26 samples with zero visible windows.

Native replay covers light, dark, 320 dp RTL at 200% text, and the existing
generic forced-color preview. The Browser proof checks the selected-item pair.
Live screen-reader speech remains open.

Use Python 3.12 and Pillow 12.3.0 to read back the portable evidence.

```sh
python3 -E -B portable/readback.py --root portable --seal 56ef3758be52037edb13be424e517563360c54c5901f1eaa4ccd7aa9414b24da
```

Restore `portable/source/q85-source.bundle` on branch `codex/md3-radio-system-pair-v0185`.
Record the rebuilt source and binary paths in the native and Browser configs.

```sh
cap sh scripts/check.sh
cap sh scripts/check-gpu.sh
cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web e2e --artifacts "$evidence" material
```
