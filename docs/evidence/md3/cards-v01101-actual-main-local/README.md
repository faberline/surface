# Surface Material 3 Cards v0.1.101 local evidence

Tested source: `875db56a767a8671150f932ae738d5aff75a027e`. Tree: `5851385615c4dd928da32e88dbb755b65b1e5dbc`. Parent: `57f1d2812bba59a97606f2f675560fe30ba3c4c4`.

This offline archive preserves the workspace, native, Browser, and Metal receipts. The separate native renderer suite passed 19 tests and 2 cache tests. The separate text-selection suite passed 2 tests. The direct native timed probe records run-02. Remote archive verification is pending.

## Reproduce from the exact source checkout

Run `sh scripts/check.sh` for the workspace check. Run `cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools` for the native build. Run `cap cargo xtask web build material-gallery --no-compress --out <output>` for the wasm build. Run `sh scripts/check-gpu.sh` for the renderer suite and `cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture` for text selection. The scripts and readers in this archive record the native and Browser replay setup. They use the sealed run inputs and selected original screenshots.

The corrected offline Tabs, Cards, ripple, and typography readers are in `browser/offline-r2/`. Recheck their archived screenshots with Python 3 and Pillow:

```sh
cd browser/offline-r2
python3 -B verify_family.py --config full-config-offline-r2.json --config-sha256 5b492c77fc9c756b54530fa7ee03e85f644454ada8876d2433539738d2ec5cdb --artifacts ../run-01/artifacts --output /tmp/cards-v01101-family-readback.json
```

## Limits

Physical device touch, live screen-reader speech, and clipboard behavior did not run. Screenshots are software captures. They do not prove physical touch or spoken output. The public stage omits redundant screenshots and private process identifiers.
