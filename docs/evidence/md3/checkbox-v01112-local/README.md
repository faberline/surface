# Reproduce Checkbox evidence

Use a separate clean checkout at `c43fa92e6cd37e133f279405bfa1d4f3688ddcb6`.
That tested commit has tree `8a9e03d9927b221a5f0c51d61020298bad152d9a`
and parent `41d0836ab314ab1a945f0c83e301a46e27e83f5f`.
The evidence branch contains the tested commit in its history.

From the evidence directory, keep an absolute path for the test tools.

```sh
checkbox_evidence="$PWD"
(shasum -a 256 -c SHA256SUMS)
```

In the clean source checkout, set an external `CARGO_TARGET_DIR` and use
the repository's Rust build instructions. Save all new evidence outside
the checkout. Use Python 3.12 for the archived readers.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
checkbox_source="$PWD"
checkbox_output=$(mktemp -d /tmp/surface-checkbox-evidence.XXXXXXXX)
test "$(git rev-parse HEAD)" = c43fa92e6cd37e133f279405bfa1d4f3688ddcb6
shasum -a 256 -c "$checkbox_evidence/build/source.sha256"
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
checkbox_gallery="$CARGO_TARGET_DIR/debug/surface-material-gallery"
checkbox_cli="$CARGO_TARGET_DIR/debug/surface-devtools"
checkbox_gallery_sha=$(shasum -a 256 "$checkbox_gallery" | cut -d ' ' -f 1)
checkbox_cli_sha=$(shasum -a 256 "$checkbox_cli" | cut -d ' ' -f 1)

mkdir "$checkbox_output/verification"
cp -R "$checkbox_evidence/verification/." "$checkbox_output/verification/"
mkdir "$checkbox_output/verification/receipts"
for checkbox_replay in checkbox-qualification-run-native checkbox-audit/run-native-forced; do
    case "$checkbox_replay" in
        checkbox-qualification-run-native) checkbox_receipt=checkbox-normal-replay ;;
        checkbox-audit/run-native-forced) checkbox_receipt=checkbox-native-forced-replay ;;
    esac
    python3.12 -E -B "$checkbox_output/verification/$checkbox_replay.py" \
        --source "$checkbox_source" \
        --source-manifest "$checkbox_evidence/build/source.sha256" \
        --commit c43fa92e6cd37e133f279405bfa1d4f3688ddcb6 \
        --tree 8a9e03d9927b221a5f0c51d61020298bad152d9a \
        --parent 41d0836ab314ab1a945f0c83e301a46e27e83f5f \
        --manifest-sha256 3fd18963d2b17ea185e9e2d1a73618af2a421ae78a0c47d87a7a8abb55c639bf \
        --gallery "$checkbox_gallery" --gallery-sha256 "$checkbox_gallery_sha" \
        --cli "$checkbox_cli" --cli-sha256 "$checkbox_cli_sha" \
        --out "$checkbox_output/verification/receipts/$checkbox_receipt"
done
```

The browser emulates touch. Native Forced Colors use injected test colors.
The tests did not measure native OS color delivery or spoken screen-reader
output.

## Browser and Metal

On a supported Apple Metal Mac, use the same stock source. The exact
Chrome path and flags from the guarded run are in `browser/invocation.json`.

```sh
mkdir "$checkbox_output/web" "$checkbox_output/browser"
cap cargo xtask web build material-gallery --no-compress \
    --out "$checkbox_output/web/material-gallery"
"$CARGO_TARGET_DIR/debug/surface-e2e" \
    --chrome "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
    --chrome-arg --disable-updater-scheduler \
    --web-root "$checkbox_output/web" --artifacts "$checkbox_output/browser" material
python3.12 -E -B "$checkbox_evidence/verification/checkbox-audit/verify-browser.py" \
    --artifacts "$checkbox_output/browser" --adapter metal
cap sh scripts/check-gpu.sh
```

The stock Metal suite runs on a real adapter. The Rust runtime test checks
mark growth, reversal, and the Reduce Motion endpoint using its display list.

```sh
cap cargo test --locked -p surface-material --test material_checkbox \
    mark_grows_and_reverses_while_accessible_state_updates_and_reduced_motion_snaps
```
