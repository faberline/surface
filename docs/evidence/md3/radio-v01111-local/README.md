# Reproduce Radio Buttons evidence

Use a separate clean checkout at `f85687dd4c135b323a12af4d36e2ea84c63f72e1`.
That tested commit has tree `f605ee07d1807e421a19a32281a1dff0f96e05cd`
and parent `1a63eaf0bf8ae1c6200522f400fc5711f0b69e64`.
The evidence branch contains the tested commit in its history.

From the evidence directory, keep an absolute path for the test tools.

```sh
radio_evidence="$PWD"
(shasum -a 256 -c SHA256SUMS)
```

In the clean source checkout, set an external `CARGO_TARGET_DIR` and use
the repository's Rust build instructions. Save all new evidence outside
the checkout. Use Python 3.12 for the archived readers.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
radio_source="$PWD"
radio_output=$(mktemp -d /tmp/surface-radio-evidence.XXXXXXXX)
test "$(git rev-parse HEAD)" = f85687dd4c135b323a12af4d36e2ea84c63f72e1
shasum -a 256 -c "$radio_evidence/build/source.sha256"
cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools \
    -p surface-e2e --features surface-material-gallery/devtools
```

## Native Gallery

The normal replay and the Forced Colors replay use the stock binaries.
Each replay requests the original PNG from the native `Page.screenshot`
API, the CLI `page screenshot` command, and the MCP `page_screenshot`
tool. It checks that the three PNGs are identical.

```sh
radio_gallery="$CARGO_TARGET_DIR/debug/surface-material-gallery"
radio_cli="$CARGO_TARGET_DIR/debug/surface-devtools"
radio_gallery_sha=$(shasum -a 256 "$radio_gallery" | cut -d ' ' -f 1)
radio_cli_sha=$(shasum -a 256 "$radio_cli" | cut -d ' ' -f 1)

for radio_replay in radio-qualification-run-native radio-audit/run-native-forced; do
    python3.12 -E -B "$radio_evidence/verification/$radio_replay.py" \
        --source "$radio_source" \
        --source-manifest "$radio_evidence/build/source.sha256" \
        --commit f85687dd4c135b323a12af4d36e2ea84c63f72e1 \
        --tree f605ee07d1807e421a19a32281a1dff0f96e05cd \
        --parent 1a63eaf0bf8ae1c6200522f400fc5711f0b69e64 \
        --manifest-sha256 7cad89a766368ae3eba76175f651dd4de4f7d63c947d8fdd4d92941e9a177185 \
        --gallery "$radio_gallery" --gallery-sha256 "$radio_gallery_sha" \
        --cli "$radio_cli" --cli-sha256 "$radio_cli_sha" \
        --out "$radio_output/${radio_replay##*/}"
done

python3.12 -E -B "$radio_evidence/verification/radio-audit/verify-native-actual.py" \
    --source "$radio_source" --manifest "$radio_evidence/build/source.sha256" \
    --native-receipt "$radio_output/radio-qualification-run-native" \
    --forced-receipt "$radio_output/run-native-forced"
```

The browser emulates touch. Native Forced Colors use injected test colors.
The tests did not measure native OS color delivery or spoken screen-reader
output.

## Browser and Metal

On a supported Apple Metal Mac, use the same stock source. The exact
Chrome path and flags from the guarded run are in `browser/invocation.json`.

```sh
mkdir "$radio_output/web" "$radio_output/browser"
cap cargo xtask web build material-gallery --no-compress \
    --out "$radio_output/web/material-gallery"
"$CARGO_TARGET_DIR/debug/surface-e2e" \
    --chrome "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
    --chrome-arg --disable-updater-scheduler \
    --web-root "$radio_output/web" --artifacts "$radio_output/browser" material
python3.12 -E -B "$radio_evidence/verification/browser-runner/verify-radio-browser.py" \
    --artifacts "$radio_output/browser"
cap sh scripts/check-gpu.sh
```

The stock Metal suite runs on a real adapter. The separate Radio motion
fixture source and its build receipt are in `motion/build`. Its five
original PNGs and the independent pixel report are in `motion`.
