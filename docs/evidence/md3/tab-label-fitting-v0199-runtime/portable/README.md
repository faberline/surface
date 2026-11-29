# q99 Tab label fitting evidence package

This package binds exact clean source `04503d5a7a2ff4e7fb23ad50f5ae079c08db37ba` and tree `52661e9c676066aebfa6bba29fdab1083c4427ce` to one full stock Browser run, one focused M415/M416 Browser run, and native receipts.

The full Browser log has 415 ordered steps from M1 through M416, except M23. It keeps the original typed M415/M416 report and two PNGs, invocation and guard receipts, and the full run log.

The focused Browser evidence checks the 960 dp light and 320 dp dark RTL views at 200% text. It checks label bounds, selected text pixels, and headless process cleanup. The Native evidence checks fixed and compact scrollable fitting, 48 dp targets, 81 dp label bounds, Tab and End plus Enter selection, linked panel and retained focus, two exact replays, zero visible windows, and Page.screenshot, CLI and MCP PNG parity.

The build archive keeps the workspace check, native and Web build logs, three Wasm check commands, and both original Metal logs with 18 unique passing test names. It keeps manifests and source markers, but does not copy compiled build binaries.

`coverage-review.json` is separate from the runtime evidence. It leaves coverage pending and makes no completeness claim. The supplied original failure record is preserved.

Reconstruct source with the archived Git bundle and patch. The readback checks both runtime receipts without opening the original source or binary paths.

```sh
python3 -B readback.py --root . --seal <package-seal>
```
