# Reproduce q98 runtime checks

The snapshot reader needs Python 3 and Pillow 12.3.0 (the verified glyph reader uses `get_flattened_data`). Full replay needs macOS, Xcode Command Line Tools, cap, Rust, the wasm32-unknown-unknown target, Python 3 with Pillow, Chrome, and a real GPU adapter. Set all absolute paths to fresh locations under a temporary directory. Use the clean source commit in `pins.json` and the snapshot's `source.sha256` as the source manifest. The commands below do not claim to reproduce the original binary hashes.

```sh
export Q98_SOURCE=ABSOLUTE_SOURCE Q98_MANIFEST=ABSOLUTE_SOURCE_MANIFEST Q98_BUILD=ABSOLUTE_FRESH_BUILD
export CARGO_TARGET_DIR=ABSOLUTE_ISOLATED_CARGO_TARGET TOOLS=ABSOLUTE_SNAPSHOT_REPRODUCTION
export NATIVE_CONFIG=ABSOLUTE_FRESH_NATIVE_CONFIG NATIVE_SOURCE_MANIFEST=ABSOLUTE_FRESH_NATIVE_MANIFEST NATIVE_RUN=ABSOLUTE_FRESH_NATIVE_RUN
export BROWSER_KIT=ABSOLUTE_FRESH_BROWSER_KIT BROWSER_RUN=ABSOLUTE_FRESH_BROWSER_RUN CHROME=ABSOLUTE_CHROME_EXECUTABLE
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" CARGO_BUILD_JOBS=2 CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
cd "$Q98_SOURCE"
test "$(git rev-parse HEAD)" = 363959af00b80b168d9af00d22d2596380038906
test "$(git rev-parse 'HEAD^{tree}')" = fdadf8b98685d67e55b2bf7f9cd5bc5bca460c6c
test "$(git show -s --format=%P HEAD)" = 213daa7679c1faadeaee8697f6f24b635f29717f
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
test "$(shasum -a 256 "$Q98_MANIFEST" | awk '{print $1}')" = 19df088b9157dc04fe292884ac2791c3e61c43b8ad024ef33f99f308254a4a63
shasum -a 256 -c "$Q98_MANIFEST"
cap sh -x scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
mkdir -p "$Q98_BUILD/native" "$Q98_BUILD/stock/debug" "$Q98_BUILD/stock/web"
cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" "$Q98_BUILD/native/"
cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$Q98_BUILD/stock/debug/"
cap cargo xtask web build material-gallery --no-compress --out "$Q98_BUILD/stock/web/release/material-gallery"
(cd "$Q98_BUILD/native" && shasum -a 256 surface-devtools surface-material-gallery > SHA256SUMS)
(cd "$Q98_BUILD" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$Q98_BUILD/stock.sha256"
printf '%s\n%s\n' fdadf8b98685d67e55b2bf7f9cd5bc5bca460c6c 19df088b9157dc04fe292884ac2791c3e61c43b8ad024ef33f99f308254a4a63 > "$Q98_BUILD/BUILD-COMPLETE"
BINARY_SHA=$(shasum -a 256 "$Q98_BUILD/native/SHA256SUMS" | awk '{print $1}')
python3 -B "$TOOLS/native/create-config.py" --source "$Q98_SOURCE" --source-commit 363959af00b80b168d9af00d22d2596380038906 --source-tree fdadf8b98685d67e55b2bf7f9cd5bc5bca460c6c --source-manifest-out "$NATIVE_SOURCE_MANIFEST" --binary-manifest "$Q98_BUILD/native/SHA256SUMS" --binary-sha256 "$BINARY_SHA" --out "$NATIVE_CONFIG"
sh "$TOOLS/native/replay-native.sh" check-inputs "$NATIVE_CONFIG"
sh "$TOOLS/native/replay-native.sh" run "$NATIVE_CONFIG" "$NATIVE_RUN"
NATIVE_SHA=$(shasum -a 256 "$NATIVE_RUN/SHA256SUMS" | awk '{print $1}')
sh "$TOOLS/native/replay-native.sh" verify "$NATIVE_CONFIG" "$NATIVE_RUN" "$NATIVE_SHA"
cp -R "$TOOLS/browser" "$BROWSER_KIT"
python3 -B "$BROWSER_KIT/create-config.py" --out "$BROWSER_KIT/config.json"
CONFIG_SHA=$(shasum -a 256 "$BROWSER_KIT/config.json" | awk '{print $1}')
python3 -E -B "$BROWSER_KIT/browser.py" --config "$BROWSER_KIT/config.json" --config-sha256 "$CONFIG_SHA" --check-inputs
python3 -E -B "$BROWSER_KIT/browser.py" --config "$BROWSER_KIT/config.json" --config-sha256 "$CONFIG_SHA" --run --chrome "$CHROME" --out "$BROWSER_RUN"
python3 -E -B "$BROWSER_KIT/browser.py" --config "$BROWSER_KIT/config.json" --config-sha256 "$CONFIG_SHA" --verify --out "$BROWSER_RUN"
```

Every command must pass before the next. Native verifies its own source and binary inputs before and after the run. The Browser tools require all paths under the system temporary directory. These scripts target the same macOS window-observation mechanism as the original run. The ordinary project check does not run ignored GPU tests.
