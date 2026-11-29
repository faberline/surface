# q98 App bar Badge evidence package

This package binds exact clean source `b662e348878545ca15a3d3f89b6a17cb9ed2d6e0` and tree `c4def34510d17dc06720d7a1c13a3f17daa88ec7` to one full stock Browser run, one focused M413/M414 Browser run, and native receipts.

The full Browser log has 413 ordered steps from M1 through M414, except M23. It keeps the original typed M413/M414 report and six PNGs, invocation and guard receipts, and the full run log.

The focused Browser evidence checks the wide light view and the 320 dp dark RTL view at 200% text. It checks original count, dot, cleared and icon pixels, owner names, and headless process cleanup. The native evidence checks two exact replays, Tab and Enter, target and icon geometry, owner state, focus retention, zero visible windows, and saved Page.screenshot, CLI and MCP PNG parity.

The build archive keeps the workspace check, native and Web build logs, three Wasm check commands, and both original Metal logs with 18 unique passing test names. It keeps manifests and source markers, but does not copy compiled build binaries.

`coverage-review.json` is separate from the runtime evidence. It leaves coverage pending and makes no completeness claim. The supplied original failure record is preserved.

Reconstruct source with the archived Git bundle and patch. The readback checks both runtime receipts without opening the original source or binary paths.

```sh
python3 -B readback.py --root . --seal <package-seal>
```
