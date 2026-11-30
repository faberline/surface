# Tabs divider replay

The source is commit `3361c50016bfb3ee5d520a0dd8f66280f9f3d66a`, tree `8e54430883cffefb856ba46cc4ff5d570f5abe83`, with parent `15f53bb689386eb4eba4a23007c0a9a41cb6fea6`. `source.sha256` lists all 735 tracked files. Its SHA-256 is `dda98282360bb93961f156f1f59d5d95f1512c335cd97ffcec07ee8c6139b5ad`.

Use a clean checkout of this commit and check the manifest. Use Rust and WebAssembly prerequisites from the repository. Keep `CARGO_BUILD_JOBS=2` and use an isolated target directory. Run `cap sh -x scripts/check.sh`. Then use `cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools` and `cap cargo xtask web build material-gallery --no-compress --out <BUILD>/stock/web/release/material-gallery`. Create the stock layout and bind the results:

```sh
mkdir -p <BUILD>/native <BUILD>/stock/debug <BUILD>/stock/web
cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" <BUILD>/native/
cp "$CARGO_TARGET_DIR/debug/surface-e2e" <BUILD>/stock/debug/
(cd <BUILD>/native && shasum -a 256 surface-devtools surface-material-gallery > SHA256SUMS)
(cd <BUILD> && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > <BUILD>/stock.sha256
printf '%s\n%s\n' 8e54430883cffefb856ba46cc4ff5d570f5abe83 dda98282360bb93961f156f1f59d5d95f1512c335cd97ffcec07ee8c6139b5ad > <BUILD>/BUILD-COMPLETE
```

Compute `<MARKER_SHA256>`, `<STOCK_SHA256>`, and `<NATIVE_SHA256>` from `BUILD-COMPLETE`, `stock.sha256`, and `native/SHA256SUMS`, respectively. The new build may have different binary hashes from the original.

Use the q99 native witness tools as `<NATIVE_TOOLS>` and a clean local output directory. The input tool builds a native config with the source manifest, build marker, stock manifest, and binary manifest digests. Run:

```sh
python3 -B <NATIVE_TOOLS>/create-config-q99.py --source <SOURCE> --source-manifest <SOURCE_MANIFEST> --build <BUILD> --build-complete-sha256 <MARKER_SHA256> --stock-manifest-sha256 <STOCK_SHA256> --binary-manifest-sha256 <NATIVE_SHA256> --out <NATIVE_CONFIG>
python3 -B <NATIVE_TOOLS>/tabs_divider_native.py --run --config <NATIVE_CONFIG> --config-sha256 <CONFIG_SHA256> --out <NEW_NATIVE_RUN>
python3 -B <NATIVE_TOOLS>/tabs_divider_native.py --verify --config <NATIVE_CONFIG> --config-sha256 <CONFIG_SHA256> --out <NEW_NATIVE_RUN> --evidence-sha256 <RUN_SEAL>
```

Copy `reproduction/browser` to a fresh `<BROWSER_TOOLS>` under the system temporary directory. Set `Q99_SOURCE=<SOURCE>`, `Q99_MANIFEST=<SOURCE_MANIFEST>` and `Q99_BUILD=<BUILD>` to absolute paths. The config builder binds those paths and checks the exact source and build. Run and verify headlessly:

```sh
python3 -B <BROWSER_TOOLS>/create-config.py --out <BROWSER_TOOLS>/config.json
python3 -B <BROWSER_TOOLS>/browser.py --config <BROWSER_CONFIG> --config-sha256 <CONFIG_SHA256> --run --out <NEW_BROWSER_RUN>
python3 -B <BROWSER_TOOLS>/browser.py --config <BROWSER_CONFIG> --config-sha256 <CONFIG_SHA256> --verify --out <NEW_BROWSER_RUN>
```

The copied reproduction tools use caller-supplied paths. Their typography reader checks the q99 Regular 400 and Bold 700 specimens. The original readback mistakenly expected the later Medium 500 fixture; the saved recovery receipt records both reader hashes. The compact package also includes the independent M421 reader and six representative native PNGs. Check them with `python3 -B verify.py <SNAPSHOT> <SAVED_SEAL>`. This offline check does not replay input, observe windows, or replace the original runtime verifiers.
