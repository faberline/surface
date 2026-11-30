# Reproduce q97 checks

Offline snapshot readback needs Python 3 and Pillow. Full replay needs macOS, Xcode Command Line Tools, cap, Rust, the wasm32-unknown-unknown target, Chrome, and a real GPU adapter. The source checkout must be clean at the commit in `pins.json`. The manifest is `source.sha256`. Use absolute fresh paths under a temporary directory and an isolated Cargo target. Set each placeholder before running.

```sh
export Q97_SOURCE=ABSOLUTE_SOURCE Q97_MANIFEST=ABSOLUTE_SNAPSHOT_SOURCE_MANIFEST
export Q97_WORK=ABSOLUTE_TEMP_WORK Q97_FOCUSED=ABSOLUTE_FRESH_FOCUSED_OUTPUT
export Q97_BUILD=ABSOLUTE_FRESH_BUILD_OUTPUT CARGO_TARGET_DIR=ABSOLUTE_ISOLATED_CARGO_TARGET
export TOOLS=ABSOLUTE_SNAPSHOT_REPRODUCTION_DIR
export NATIVE_CONFIG=ABSOLUTE_FRESH_NATIVE_CONFIG NATIVE_RUN=ABSOLUTE_FRESH_NATIVE_RUN
export BROWSER_KIT=ABSOLUTE_FRESH_BROWSER_KIT BROWSER_RUN=ABSOLUTE_FRESH_BROWSER_RUN
export CHROME=ABSOLUTE_CHROME_EXECUTABLE
export COMMIT=a512757ca3220862235cfd8fd1cf49be8b84e3d4 TREE=e8497ae03dcf1414bfd88236e322387bca936194
export PARENT=e33a4b7b57a2cfdaba1d80034738976ab4e12997 SOURCE_SHA=734d8af6f97de49ee7223c099f3341f446845e845368eb6c75a2a473a9f06e5d
sh "$TOOLS/check-focused.sh" "$Q97_SOURCE" "$Q97_FOCUSED" "$Q97_MANIFEST" "$COMMIT" "$TREE" "$PARENT" "$SOURCE_SHA"
sh "$TOOLS/build-stock.sh" stock "$COMMIT" "$TREE" "$PARENT" "$Q97_MANIFEST" "$SOURCE_SHA" "$Q97_BUILD"
BINARY_SHA=$(shasum -a 256 "$Q97_BUILD/native/SHA256SUMS" | awk '{print $1}')
python3 -B "$TOOLS/native/create-config.py" --source "$Q97_SOURCE" --source-commit "$COMMIT" --source-tree "$TREE" --source-files 735 --binary-manifest "$Q97_BUILD/native/SHA256SUMS" --binary-sha256 "$BINARY_SHA" --out "$NATIVE_CONFIG"
sh "$TOOLS/native/replay-native.sh" check-source "$NATIVE_CONFIG"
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

Each command must pass before the next. The Browser run is headless. Native proof separately watches for visible windows. Browser and native verifier tools bind binary manifests and source pins. Offline readback checks original PNGs and recorded state; it does not replay keyboard, accessibility, or process observations.
