#!/bin/sh
set -eu

source=/tmp/surface-md3-recovery/cards-v01101-on-tabs-actual-main
kit=/tmp/surface-md3-recovery/cards-v01101-actual-main-prebuild
expected_commit=$1
expected_tree=$2
cd "$source"
test "$(git rev-parse HEAD)" = "$expected_commit"
test "$(git rev-parse 'HEAD^{tree}')" = "$expected_tree"
test -z "$(git --no-optional-locks status --porcelain)"
test ! -e "$kit/build"

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/surface-md3-recovery/cargo-home
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-cards-v01101-on-tabs-actual-main
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
export SDKROOT

git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 > "$kit/source.sha256"
shasum -a 256 -c "$kit/source.sha256" > "$kit/source-before.log"
cap sh scripts/check.sh > "$kit/check.log" 2>&1
mkdir -p "$kit/build/native" "$kit/build/stock/debug" "$kit/build/stock/web/release"
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools > "$kit/native-build.log" 2>&1
cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" "$kit/build/native/"
cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$kit/build/stock/debug/"
cap cargo xtask web build material-gallery --no-compress --out "$kit/build/stock/web/release/material-gallery" > "$kit/web-build.log" 2>&1
shasum -a 256 -c "$kit/source.sha256" > "$kit/source-after.log"
test "$(git rev-parse HEAD)" = "$expected_commit"
test -z "$(git --no-optional-locks status --porcelain)"
(cd "$kit/build/native" && shasum -a 256 surface-devtools surface-material-gallery) > "$kit/build/native/SHA256SUMS"
(cd "$kit/build" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$kit/build/stock.sha256"
printf '%s\n' "$expected_tree" "$(shasum -a 256 "$kit/source.sha256" | awk '{print $1}')" > "$kit/build/BUILD-COMPLETE"
