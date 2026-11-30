#!/bin/sh
set -eu
root=${Q97_WORK:?Set Q97_WORK to a temporary working directory}
mode=${1:?Use stock.}
revision=${2:?Expected source commit.}
tree=${3:?Expected source tree.}
parent=${4:?Expected sole parent.}
manifest=${5:?Exact source manifest.}
seal=${6:?Expected source manifest SHA-256.}
out=${7:?Fresh output directory.}
cd "${Q97_SOURCE:?Set Q97_SOURCE}"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
: "${CARGO_TARGET_DIR:?Set an isolated Cargo target}"
export CARGO_TARGET_DIR
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
export SDKROOT

test "$(git rev-parse HEAD)" = "$revision"
test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git show -s --format=%P HEAD)" = "$parent"
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = "$seal"
test "$(git ls-files | wc -l | tr -d ' ')" = "$(wc -l < "$manifest" | tr -d ' ')"
mkdir -p "$out"
shasum -a 256 -c "$manifest" > "$out/source-$mode-before.log"

case "$mode" in
stock)
    test -s "${Q97_FOCUSED:?Set Q97_FOCUSED}/focused-complete"
    test "$(sed -n '1p' "${Q97_FOCUSED:?Set Q97_FOCUSED}/focused-complete")" = "$revision"
    mkdir -p "$out/stock/debug" "$out/stock/web" "$out/native" "$out/gpu"
    cap sh -x scripts/check.sh > "$out/check.log" 2>&1
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
        --features surface-material-gallery/devtools > "$out/native.log" 2>&1
    cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" "$out/native/"
    cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$out/stock/debug/"
    cap cargo xtask web build material-gallery --no-compress --out "$out/stock/web/release/material-gallery" > "$out/web.log" 2>&1
    (cd "$out/native" && shasum -a 256 surface-devtools surface-material-gallery > SHA256SUMS)
    SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap sh scripts/check-gpu.sh > "$out/gpu/offscreen.log" 2>&1
    SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap cargo test --locked -p surface-wgpu \
        --test text_selection_gpu -- --ignored --nocapture > "$out/gpu/text-selection.log" 2>&1
    (cd "$out" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$out/stock.sha256"
    (cd "$out/gpu" && rg --files --hidden | LC_ALL=C sort | xargs shasum -a 256) > "$out/gpu.sha256"
    ;;
*) exit 2 ;;
esac

shasum -a 256 -c "$manifest" > "$out/source-$mode-after.log"
cmp "$out/source-$mode-before.log" "$out/source-$mode-after.log"
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
printf '%s\n' "$tree" "$seal" > "$out/$mode-complete"
if [ "$mode" = stock ]; then
    cp "$out/stock-complete" "$out/BUILD-COMPLETE"
fi
