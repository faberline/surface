#!/bin/sh
set -eu

root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
cd "$root/surface"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_HOME=/tmp/surface-md3-recovery-cargo.n0G16w5v
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-surface-md3-snackbar-after-radio-v0185.okDyDfTh-surface
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
export SDKROOT=$(xcrun --sdk macosx --show-sdk-path)

revision=$1
test "$(git rev-parse HEAD)" = 42dc700f9471ba5b9e208901e004882ca20c2fff
test "$(git rev-parse HEAD^)" = 6a20ce81b0405fdedc24ff47460b94aeae29ccf9
test "$(git rev-parse 'HEAD^{tree}')" = 5576611b4683602aea281b6f68eb73c6f0bd91d4
source_manifest=$root/source-q84-$revision.sha256
out=$root/build-$revision
test -z "$(git --no-optional-locks status --porcelain)"
mkdir -p "$out"
shasum -a 256 -c "$source_manifest" > "$out/source-before.log"

if [ "$2" = focused ]; then
    cap cargo fmt --all --check > "$out/fmt.log" 2>&1
    cap cargo test --locked -p surface-material snackbar > "$out/snackbar-unit.log" 2>&1
    cap cargo check --locked -p surface-material-gallery -p surface-e2e > "$out/native-check.log" 2>&1
    cap cargo check --locked --target wasm32-unknown-unknown -p surface-material-gallery --lib > "$out/wasm-check.log" 2>&1
    exit 0
fi

test "$2" = stock
mkdir -p "$out/stock/debug" "$out/stock/web" "$out/native" "$out/gpu"
cap sh scripts/check.sh > "$out/check.log" 2>&1
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools > "$out/native.log" 2>&1
cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" "$out/native/"
cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$out/stock/debug/"
cap cargo xtask web build material-gallery --no-compress --out "$out/stock/web/release/material-gallery" > "$out/web.log" 2>&1
(cd "$out/native" && shasum -a 256 surface-devtools surface-material-gallery > SHA256SUMS)
SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap sh scripts/check-gpu.sh > "$out/gpu/offscreen.log" 2>&1
SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture > "$out/gpu/text-selection.log" 2>&1
shasum -a 256 -c "$source_manifest" > "$out/source-after.log"
cmp "$out/source-before.log" "$out/source-after.log"
test -z "$(git --no-optional-locks status --porcelain)"
(cd "$out" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$out/stock.sha256"
(cd "$out/gpu" && rg --files --hidden | LC_ALL=C sort | xargs shasum -a 256) > "$out/gpu.sha256"
source_hash=$(shasum -a 256 "$source_manifest" | awk '{print $1}')
printf '%s\n' "$(git rev-parse 'HEAD^{tree}')" "$source_hash" > "$out/BUILD-COMPLETE"
