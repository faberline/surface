# Switch v0.1.113 local evidence

`receipt.json` pins the exact candidate and the Native, WebGPU, and Metal
results. `SHA256SUMS` records the hash of each file.

Check the archive and replay the saved Browser pixels from this directory:

```sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/switch-audit/verify-browser.py --artifacts browser/artifacts --adapter metal
```

The Browser verifier imports `gallery_transport.py` from
`verification/carousel-audit/matrix/tools`. Keep that directory in place.
The Browser runner source and its checksums are in `verification/browser-runner`.

The Native reader needs a clean checkout of the pinned source and the built
Gallery and CLI. The build commands are in `build/raw/commands.jsonl`.
Set `SOURCE` to the checkout and `STOCK` to its stock build root.
The reader imports the screenshot transport code
from `verification/carousel-audit/matrix/tools`; keep that directory in place.

```sh
python3 -B verification/switch-audit/verify-native-evidence.py \
  --normal-receipt native/raw --normal-gallery "$STOCK/native/surface-material-gallery" \
  --normal-cli "$STOCK/native/surface-devtools" --normal-source "$SOURCE" \
  --normal-manifest build/source.sha256 --normal-commit 9200f0b79baec43ec9bfc9b581bd2325cd3832ac \
  --normal-tree 19752d994640492ce57d5c2a158bc20d41c2ee34 \
  --normal-parent d02cf91d0faafaf73d95542dd29b604b37ff1b7f \
  --normal-manifest-sha256 3f203e32ee493b7c7a4a022e61605a84ff244b08ef9cab5a0743f4c0cbd5ce26 \
  --forced-receipt forced/raw --forced-gallery "$STOCK/native/surface-material-gallery" \
  --forced-cli "$STOCK/native/surface-devtools" --forced-source "$SOURCE" \
  --forced-manifest build/source.sha256 --forced-commit 9200f0b79baec43ec9bfc9b581bd2325cd3832ac \
  --forced-tree 19752d994640492ce57d5c2a158bc20d41c2ee34 \
  --forced-parent d02cf91d0faafaf73d95542dd29b604b37ff1b7f \
  --forced-manifest-sha256 3f203e32ee493b7c7a4a022e61605a84ff244b08ef9cab5a0743f4c0cbd5ce26 \
  --require-identical-source
```

The reader checks the original screenshot bytes and process records.

## Capture fresh Native PNGs

From this directory, copy the tools to a fresh work directory. The replay
helpers capture each state through Page.screenshot, CLI, and MCP, then compare
the original PNG bytes.

```sh
CAPTURE=$(mktemp -d /tmp/surface-switch.XXXXXXXX)
cp -R verification "$CAPTURE/tools"
mkdir "$CAPTURE/tools/receipts"
GALLERY="$STOCK/native/surface-material-gallery"
CLI="$STOCK/native/surface-devtools"
GALLERY_SHA=$(shasum -a 256 "$GALLERY" | cut -d ' ' -f 1)
CLI_SHA=$(shasum -a 256 "$CLI" | cut -d ' ' -f 1)
for TOOL in switch-qualification-run-native switch-audit/run-native-forced; do
    case "$TOOL" in
        switch-qualification-run-native) RECEIPT=switch-normal-replay ;;
        switch-audit/run-native-forced) RECEIPT=switch-native-forced-replay ;;
    esac
    python3.12 -B "$CAPTURE/tools/$TOOL.py" \
        --source "$SOURCE" --source-manifest "$PWD/build/source.sha256" \
        --commit 9200f0b79baec43ec9bfc9b581bd2325cd3832ac \
        --tree 19752d994640492ce57d5c2a158bc20d41c2ee34 \
        --parent d02cf91d0faafaf73d95542dd29b604b37ff1b7f \
        --manifest-sha256 3f203e32ee493b7c7a4a022e61605a84ff244b08ef9cab5a0743f4c0cbd5ce26 \
        --gallery "$GALLERY" --gallery-sha256 "$GALLERY_SHA" \
        --cli "$CLI" --cli-sha256 "$CLI_SHA" \
        --out "$CAPTURE/tools/receipts/$RECEIPT"
done
```

## Replay the Metal fixture

Copy `motion/build` to a temporary directory. Set the four Surface path
dependencies in its `Cargo.toml` to the crates in the pinned checkout.
Use the repository's Rust build settings, then run:

```sh
cap cargo metadata --offline --format-version 1 --manifest-path "$MOTION/Cargo.toml"
cap cargo build --offline --locked --manifest-path "$MOTION/Cargo.toml"
"$CARGO_TARGET_DIR/debug/surface-switch-motion-v01113-probe" "$CAPTURE/switch-motion"
cap sh "$SOURCE/scripts/check-gpu.sh"
```

The forced Native replay uses injected palettes. Browser touch uses emulated
input. The tests did not check OS palette delivery, physical touch, or spoken
screen-reader output.
