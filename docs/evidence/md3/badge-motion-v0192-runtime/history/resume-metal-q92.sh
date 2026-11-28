#!/bin/sh
set -eu

root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
cd "$root/surface"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_HOME=/tmp/surface-md3-recovery-cargo.n0G16w5v
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-surface-md3-v0192-badge-motion-integrated.HuQhsBYa-surface
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
export SDKROOT=$(xcrun --sdk macosx --show-sdk-path)

revision=$1
source_manifest=$root/source-q92-$revision.sha256
out=$root/build-$revision
test -z "$(git --no-optional-locks status --porcelain)"
test -f "$out/source-before.log"
test -s "$out/native.log"
test -s "$out/web.log"
test -x "$out/native/surface-material-gallery"
test -x "$out/native/surface-devtools"
test -x "$out/stock/debug/surface-e2e"
test -d "$out/stock/web/release/material-gallery"
test -f "$out/gpu/offscreen.log"
test ! -f "$out/BUILD-COMPLETE"
test ! -f "$out/offscreen-default-no-adapter.log"
cp "$out/gpu/offscreen.log" "$out/offscreen-default-no-adapter.log"


SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap sh scripts/check-gpu.sh > "$out/gpu/offscreen.log" 2>&1
SURFACE_GPU_EVIDENCE="$out/gpu/gpu-offscreen.png" cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture > "$out/gpu/text-selection.log" 2>&1
shasum -a 256 -c "$source_manifest" > "$out/source-after.log"
cmp "$out/source-before.log" "$out/source-after.log"
test -z "$(git --no-optional-locks status --porcelain)"
(cd "$out" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$out/stock.sha256"
(cd "$out/gpu" && rg --files --hidden | LC_ALL=C sort | xargs shasum -a 256) > "$out/gpu.sha256"
source_hash=$(shasum -a 256 "$source_manifest" | awk '{print $1}')
printf '%s\n' "$(git rev-parse 'HEAD^{tree}')" "$source_hash" > "$out/BUILD-COMPLETE"
