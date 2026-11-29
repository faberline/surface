#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
mode=$2
browser=$(cat "$root/browser-stock-path")
pilot=$(cat "$root/browser-pilot-path")
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
build=$root/build-$revision
source_manifest=$root/source-q104-$revision.sha256
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'

if [ "$mode" = pilot ]; then
  export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
  export CARGO_BUILD_JOBS=2
  export CARGO_HOME=/tmp/surface-md3-recovery-cargo.n0G16w5v
  export CARGO_TARGET_DIR=/tmp/cargo-target/surface-surface-md3-v01104-checkbox-errors.O3Xv7kQQ-surface-pilot
  if [ ! -e "$CARGO_TARGET_DIR" ]; then
    cp -cR /tmp/cargo-target/surface-surface-md3-v01104-checkbox-errors.O3Xv7kQQ-surface "$CARGO_TARGET_DIR"
  fi
  export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
  export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
  export DEVELOPER_DIR=/Library/Developer/CommandLineTools
  export SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
  source_sha=$(shasum -a 256 "$source_manifest" | awk '{print $1}')
  stock_sha=$(shasum -a 256 "$build/stock.sha256" | awk '{print $1}')
  commit=$(git -C "$root/surface" rev-parse HEAD)
  tree=$(git -C "$root/surface" rev-parse 'HEAD^{tree}')
  sh "$pilot/run-checkbox-error-pilot.sh" "$root/surface" "$source_manifest" "$source_sha" \
    "$commit" "$tree" "$build/stock/web/release" "$stock_sha" "$CARGO_TARGET_DIR" \
    "$chrome" "$browser" > "$root/pilot-$revision.log" 2>&1
  replay=$(cat "$pilot/latest-run")
  jq -c '{status,steps,checks,browser,headless_window,checkbox_errors}' "$replay/pilot-receipt.json"
  exit 0
fi

test "$mode" = stock
config=$browser/config-$revision.json
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" \
  --check-inputs
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" \
  --run --chrome "$chrome" --out "$browser/run-$revision" > "$browser/run-$revision.log" 2>&1
jq -c '{material_steps,checks,browser,chrome_samples,checkbox_errors}' \
  "$browser/run-$revision/verified-checkbox-errors-stock.json"
