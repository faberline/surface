# Material 3 Carousel local evidence

The source, tree, parent and complete source hash list are in the build
receipts. Build that source with the repository Rust instructions.

```sh
CARGO_BUILD_JOBS=2 cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress
```

The native matrix uses one headless Gallery at a time. Each layout keeps
two scenes with Page.screenshot, CLI and MCP PNGs. The Browser invocation
and the original guard records show the exact executable and input hashes.
The direct Metal fixture runs both Full Screen axes and saves the offscreen
frames. The optional GPU report records its exact command and case counts.

The saved scripts refer to the controller's local source and build paths.
Set paths to the frozen checkout, tools and a fresh output before replay.
`verification/run-actual.sh` is the original kit reference and has earlier source paths.
Use the recorded R2 invocation and fresh source and build pins for replay.
The direct source, prepared lockfile and fixture guard are also included.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/browser/readers/readback.py browser/artifacts
python3 -B verification/direct-horizontal/verify.py --out direct --guard direct/carousel-v01104-r2-actual-direct-guard.json
```

The browser reader requires Pillow. Physical touch hardware and live
screen-reader speech did not run.
