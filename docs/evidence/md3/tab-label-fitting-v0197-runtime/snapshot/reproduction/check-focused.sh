#!/bin/sh
set -eu
source=${1:?Source}
out=${2:?Fresh output folder}
manifest=${3:?Exact source manifest}
commit=${4:?Exact source commit}
tree=${5:?Exact source tree}
parent=${6:?Exact sole parent}
seal=${7:?Expected manifest SHA-256}
root=${Q97_WORK:?Set Q97_WORK}
cd "$source"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
: "${CARGO_TARGET_DIR:?Set an isolated Cargo target}"
export CARGO_TARGET_DIR
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
export SDKROOT
test "$(git rev-parse HEAD)" = "$commit"
test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git show -s --format=%P HEAD)" = "$parent"
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = "$seal"
test "$(git ls-files | wc -l | tr -d ' ')" = "$(wc -l < "$manifest" | tr -d ' ')"
mkdir "$out"
shasum -a 256 -c "$manifest" > "$out/source-before.log"
cap cargo fmt --all --check > "$out/fmt.log" 2>&1
cap cargo test --locked -p surface-material --test tab_bar > "$out/tab-bar.log" 2>&1
cap cargo test --locked -p surface-material-gallery --lib > "$out/gallery.log" 2>&1
cap cargo test --locked -p surface-e2e --bin surface-e2e material::tests::text_field_label_motion_steps_are_required_by_the_material_case -- --exact > "$out/registry.log" 2>&1
cap cargo check --locked -p surface-material-gallery -p surface-e2e > "$out/native-check.log" 2>&1
cap cargo check --locked --target wasm32-unknown-unknown -p surface-material-gallery --lib > "$out/wasm-check.log" 2>&1
shasum -a 256 -c "$manifest" > "$out/source-after.log"
cmp "$out/source-before.log" "$out/source-after.log"
test -z "$(git --no-optional-locks status --porcelain --untracked-files=all)"
printf '%s\n' "$commit" "$tree" "$seal" > "$out/focused-complete"
rg 'test result:' "$out/tab-bar.log" "$out/gallery.log" "$out/registry.log"
