#!/bin/sh
set -eu
root=/tmp/surface-md3-recovery
source="$root/tabs-v01100-candidate-r4"
kit="$root/tabs-v01100-r4-runtime"
head=646b843c78e416699e73a448a9dd28b3d4608e6a
tree=803be4b2f6c3722aef3494e5fdb46ea5aa9e1d06
tested=2bfaef4e8bbd7020f3efc4060ae8e7f38fe9425f
cd "$source"
test "$(git rev-parse HEAD)" = "$head"
test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git --no-optional-locks status --porcelain)"

git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 > "$kit/source.sha256"
git diff --name-only "$tested" "$head" > "$kit/changes-from-tested-product.txt"
test "$(wc -l < "$kit/changes-from-tested-product.txt" | tr -d ' ')" = 3
rg -x 'docs/material-coverage.json|e2e/src/browser.rs|e2e/src/material_tabs.rs' "$kit/changes-from-tested-product.txt" > /dev/null
shasum -a 256 -c "$kit/source.sha256" > "$kit/source-before.log"

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2 CARGO_HOME="$root/cargo-home"
export CARGO_TARGET_DIR=/tmp/cargo-target/surface-tabs-v01100-candidate-r4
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
prior="$root/tabs-v01100-r3-runtime/build"
(cd "$prior" && shasum -a 256 -c stock.sha256 > "$kit/prior-stock-verify.log")
cp -R "$prior/stock/web/release" "$kit/build/stock/web/"
cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$kit/build/stock/debug/"
(cd "$kit/build" && rg '/web/' "$prior/stock.sha256" | shasum -a 256 -c - > "$kit/copied-product-web-verify.log")
shasum -a 256 -c "$kit/source.sha256" > "$kit/source-after.log"
test -z "$(git --no-optional-locks status --porcelain)"
(cd "$kit/build" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$kit/build/stock.sha256"
printf '%s\n' "$tree" "$(shasum -a 256 "$kit/source.sha256" | awk '{print $1}')" > "$kit/build/BUILD-COMPLETE"
