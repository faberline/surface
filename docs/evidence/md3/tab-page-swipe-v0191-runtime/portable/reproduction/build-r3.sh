#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
cd "$root/../surface"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_HOME=/tmp/surface-md3-recovery-cargo.n0G16w5v
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-md3-v0191-coverage-successor
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
export SDKROOT=$(xcrun --sdk macosx --show-sdk-path)

revision=$1
source_manifest=$root/source-q91-$revision.sha256
out=$root/build-$revision
test "$revision" = r3
test "$(git rev-parse HEAD^)" = 499dd3979b2bf0a715bc04a290c626f85a9634c0
test "$(git rev-parse HEAD)" = 500b1df2898fee796f5c20ee5f44a4be5fae03a4
test "$(git rev-parse 'HEAD^{tree}')" = 6162449f6007de6730816c235f895d662fe36f23
test "$(shasum -a 256 "$source_manifest" | cut -d' ' -f1)" = e8630156dc0cacf8a49025615cbd4034caeda95f69a06093831fee341f71b4d8
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
mkdir -p "$out"
shasum -a 256 -c "$source_manifest" > "$out/source-before.log"

if [ "$2" = focused ]; then
    cap cargo fmt --all --check > "$out/fmt.log" 2>&1
    cap cargo test --locked -p surface-material --test tab_bar \
      > "$out/tab-bar-tests.log" 2>&1
    cap cargo test --locked -p surface-material --lib tab_bar::page_swipe::tests > "$out/tab-page-swipe-tests.log" 2>&1
    cap cargo test --locked -p surface-material-gallery --lib slider_inset_demo::tests > "$out/gallery-launch-tests.log" 2>&1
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
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
(cd "$out" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$out/stock.sha256"
(cd "$out/gpu" && rg --files --hidden | LC_ALL=C sort | xargs shasum -a 256) > "$out/gpu.sha256"
source_hash=$(shasum -a 256 "$source_manifest" | awk '{print $1}')
printf '%s\n' "$(git rev-parse 'HEAD^{tree}')" "$source_hash" > "$out/BUILD-COMPLETE"
