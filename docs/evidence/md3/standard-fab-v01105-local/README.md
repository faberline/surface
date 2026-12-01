# Material 3 Standard FAB local evidence

The complete source manifest and stock build receipts are under `build/`.
Run the tools against that exact checkout. The run files name their original
absolute paths. Set local checkout and output paths before replaying a run.

```sh
CARGO_BUILD_JOBS=2 cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress
CARGO_BUILD_JOBS=2 sh scripts/check-gpu.sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/browser/readback.py browser/artifacts
python3 -B verification/direct-legacy/verify.py --out direct --guard direct/guard.json
```

The stock Native report covers 72 Expressive profiles and two fixed
baseline specimens. Saved representative captures retain all three transports.
The direct directory retains the original 48 legacy Metal cases. The GPU
directory records the separately executed offscreen GPU tests. The Browser
reader requires Pillow. Physical touch and spoken screen-reader output did not run.
