#!/bin/sh
set -eu
root=/tmp/surface-md3-recovery
source="$root/standard-fab-v01105-candidate-r2"
kit="$root/standard-fab-v01105-r2-runtime"
prior="$root/standard-fab-v01105-prebuild/build"
head=07676fb031e9d535583abba1a24cc738ea6a0e86
tree=cf896899fc3e9665c26af96360ba558b08038dfb
tested=fe6792084e71984a4921e5a02e69ad92a65680c0
cd "$source"
test "$(git rev-parse HEAD)" = "$head"
test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git --no-optional-locks status --porcelain)"
git diff --name-only "$tested" "$head" > "$kit/changes-from-tested-product.txt"
test "$(cat "$kit/changes-from-tested-product.txt")" = e2e/src/material_fab_contrast.rs
git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 > "$kit/source.sha256"
shasum -a 256 -c "$kit/source.sha256" > "$kit/source-before.log"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2 CARGO_HOME="$root/cargo-home"
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-standard-fab-v01105-candidate-r2
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
export SDKROOT
cap cargo fmt --all --check > "$kit/fmt.log" 2>&1
cap cargo test --locked -p surface-e2e > "$kit/e2e-unit.log" 2>&1
cap cargo check --locked -p surface-e2e --all-targets > "$kit/native-check.log" 2>&1
cap cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib > "$kit/wasm-check.log" 2>&1
cap cargo build --locked -p surface-e2e > "$kit/e2e-build.log" 2>&1
mkdir -p "$kit/build/stock/debug" "$kit/build/stock/web"
(cd "$prior" && shasum -a 256 -c stock.sha256 > "$kit/prior-stock-verify.log")
cp -R "$prior/stock/web/release" "$kit/build/stock/web/"
cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$kit/build/stock/debug/"
(cd "$kit/build" && rg '/web/' "$prior/stock.sha256" | shasum -a 256 -c - > "$kit/copied-product-web-verify.log")
shasum -a 256 -c "$kit/source.sha256" > "$kit/source-after.log"
test -z "$(git --no-optional-locks status --porcelain)"
(cd "$kit/build" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$kit/build/stock.sha256"
printf '%s\n' "$tree" "$(shasum -a 256 "$kit/source.sha256" | awk '{print $1}')" > "$kit/build/BUILD-COMPLETE"
