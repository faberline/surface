#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
mode=${1:?Use focused, stock, or trace.}
revision=${2:?Expected source commit.}
tree=${3:?Expected source tree.}
parent=${4:?Expected sole parent.}
manifest=${5:?Exact source manifest.}
seal=${6:?Expected source manifest SHA-256.}
out=${7:?Fresh output directory.}
cd "${SOURCE:?Set SOURCE to the exact checked out source directory.}"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?Set a separate Cargo target path under /tmp/cargo-target.}"
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Library/Developer/CommandLineTools}"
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
focused)
    cap cargo fmt --all --check > "$out/fmt.log" 2>&1
    cap cargo test --locked -p surface-material --test app_bar --test badge --test badged_anchor > "$out/app-bar-badge-tests.log" 2>&1
    cap cargo test --locked -p surface-material-gallery --lib > "$out/gallery-tests.log" 2>&1
    cap cargo test --locked -p surface-e2e --bin surface-e2e \
        material::tests::text_field_label_motion_steps_are_required_by_the_material_case -- --exact \
        > "$out/material-registry.log" 2>&1
    cap cargo check --locked -p surface-material-gallery -p surface-e2e > "$out/native-check.log" 2>&1
    cap cargo check --locked --target wasm32-unknown-unknown -p surface-material-gallery --lib > "$out/wasm-check.log" 2>&1
    ;;
stock)
    test -s "$out/focused-complete"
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
trace)
    test -s "$out/stock-complete"
    cap sh -x scripts/check.sh > "$out/check-command-trace.log" 2>&1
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
