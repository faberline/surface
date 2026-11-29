#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
cd /tmp/surface-q91-tabs-order-scratch
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_HOME=/tmp/surface-md3-recovery-cargo.n0G16w5v
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-surface-q91-tabs-order-scratch
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
export SDKROOT=$(xcrun --sdk macosx --show-sdk-path)

source_manifest=/tmp/surface-q91-foreground-source.sha256
out=/tmp/surface-q91-foreground-build
test "$(git rev-parse HEAD^)" = 499dd3979b2bf0a715bc04a290c626f85a9634c0
test "$(git rev-parse HEAD)" = a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9
test "$(git rev-parse 'HEAD^{tree}')" = dea43b705fb118653a7341e104104cfc5536095f
test "$(shasum -a 256 "$source_manifest" | cut -d' ' -f1)" = 6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
mkdir -p "$out"
shasum -a 256 -c "$source_manifest" > "$out/source-before.log"

if [ "$1" = focused ]; then
    cap cargo fmt --all --check > "$out/fmt.log" 2>&1
    cap cargo test --locked -p surface-material --test tab_bar \
      > "$out/tab-bar-tests.log" 2>&1
    cap cargo test --locked -p surface-material --lib tab_bar::page_swipe::tests > "$out/tab-page-swipe-tests.log" 2>&1
    cap cargo test --locked -p surface-material-gallery --lib slider_inset_demo::tests > "$out/gallery-launch-tests.log" 2>&1
    cap cargo check --locked -p surface-material-gallery -p surface-e2e > "$out/native-check.log" 2>&1
    cap cargo check --locked --target wasm32-unknown-unknown -p surface-material-gallery --lib > "$out/wasm-check.log" 2>&1
    exit 0
fi

case "$1" in
stock)
mkdir -p "$out/stock/debug" "$out/stock/web" "$out/native" "$out/gpu"
cap sh scripts/check.sh > "$out/check.log" 2>&1
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools > "$out/native.log" 2>&1
cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" "$out/native/"
cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$out/stock/debug/"
cap cargo xtask web build material-gallery --no-compress --out "$out/stock/web/release/material-gallery" > "$out/web.log" 2>&1
(cd "$out/native" && shasum -a 256 surface-devtools surface-material-gallery > SHA256SUMS)
(cd "$out" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$out/stock.sha256"
;;
metal)
test -s "$out/stock-complete"
SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap sh scripts/check-gpu.sh > "$out/gpu/offscreen.log" 2>&1
SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture > "$out/gpu/text-selection.log" 2>&1
(cd "$out/gpu" && rg --files --hidden | LC_ALL=C sort | xargs shasum -a 256) > "$out/gpu.sha256"
;;
*) exit 2 ;;
esac
shasum -a 256 -c "$source_manifest" > "$out/source-$1-after.log"
cmp "$out/source-before.log" "$out/source-$1-after.log"
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
source_hash=$(shasum -a 256 "$source_manifest" | awk '{print $1}')
printf '%s\n' "$(git rev-parse 'HEAD^{tree}')" "$source_hash" > "$out/$1-complete"
if test -s "$out/stock-complete" && test -s "$out/metal-complete"; then
    cmp "$out/stock-complete" "$out/metal-complete"
    cp "$out/stock-complete" "$out/BUILD-COMPLETE"
fi
