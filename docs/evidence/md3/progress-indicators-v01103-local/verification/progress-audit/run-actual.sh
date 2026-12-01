#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
audit="$root/progress-audit"
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
action=${1:?build, browser, native, motion-build, motion, thickness-build, thickness, unequal-build, unequal, short-build, or short}
pin="$root/receipts/${2:?preparation receipt filename}"
name=${3:?new evidence directory name}
case "$name" in ''|*[!a-z0-9-]*) exit 2;; esac
case "$pin" in "$root/receipts/"*/*) exit 2;; esac
source="$root/progress-v01103-actual"
manifest="$root/receipts/progress-v01103-actual-source.sha256"
output="$root/receipts/$name"
build_receipt="$root/receipts/progress-v01103-actual-build-02"
build="$build_receipt/build"

commit=$(jq -er '.candidate | select(test("^[0-9a-f]{40}$"))' "$pin")
tree=$(jq -er '.tree | select(test("^[0-9a-f]{40}$"))' "$pin")
parent=$(jq -er '.parent | select(test("^[0-9a-f]{40}$"))' "$pin")
manifest_sha=$(jq -er '.manifest_sha256 | select(test("^[0-9a-f]{64}$"))' "$pin")
test "$(jq -er '.source_files' "$pin")" = 789
test "$(jq -er '.material_steps' "$pin")" = 437
test "$(jq -er '.runtime' "$pin")" = NOT_RUN
test "$parent" = "$(/opt/homebrew/bin/gh api repos/faberline/surface/pulls/290 --jq 'select(.merged and .head.sha == "cf7680b9ffef07e49ce9089b0cd9f235dc465b54") | .merge_commit_sha')"
test "$parent" = "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/heads/main --jq .object.sha)"
test "$(git -C "$source" rev-parse "$parent^{tree}")" = 8fda935502f9aae202f70ce2600305556c3c82fc

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"

verify_source() {
    test "$(git -C "$source" rev-parse HEAD)" = "$commit"
    test "$(git -C "$source" rev-parse 'HEAD^{tree}')" = "$tree"
    test "$(git -C "$source" show -s --format=%P HEAD)" = "$parent"
    test -z "$(git --no-optional-locks -C "$source" status --porcelain --untracked-files=all)"
    test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = "$manifest_sha"
    (
        cd "$source"
        git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 | cmp "$manifest" -
        shasum -a 256 -c "$manifest"
    )
}

rust_env() {
    export CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/cargo-home-surface-md3
    export CARGO_TARGET_DIR="$1"
    export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
    export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
    export DEVELOPER_DIR=/Library/Developer/CommandLineTools
    SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
    export SDKROOT
}

case "$action" in
build)
    test "$output" = "$build_receipt"
    mkdir "$output"
    verify_source > "$output/source-before.log"
    base=/tmp/cargo-target/surface-progress-v01103-actual
    rust_env "$base"
    stock="$base/run-actual-$(printf '%s' "$commit" | cut -c 1-12)"
    mkdir -p "$base"
    mkdir "$stock"
    ln -s "$stock" "$build"
    cd "$source"
    cap sh scripts/check.sh > "$output/check.log" 2>&1
    mkdir -p "$build/native" "$build/stock/debug" "$build/stock/web/release"
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
        --features surface-material-gallery/devtools > "$output/native-build.log" 2>&1
    cp "$base/debug/surface-material-gallery" "$base/debug/surface-devtools" "$build/native/"
    cp "$base/debug/surface-e2e" "$build/stock/debug/"
    cap cargo xtask web build material-gallery --no-compress \
        --out "$build/stock/web/release/material-gallery" > "$output/web-build.log" 2>&1
    verify_source > "$output/source-after.log"
    (cd "$build/native" && shasum -a 256 surface-devtools surface-material-gallery) > "$build/native/SHA256SUMS"
    (cd "$build" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$build/stock.sha256"
    printf '%s\n%s\n' "$tree" "$manifest_sha" > "$build/BUILD-COMPLETE"
    mkdir "$output/build-pins"
    cp "$build/BUILD-COMPLETE" "$build/stock.sha256" "$output/build-pins/"
    cp "$build/native/SHA256SUMS" "$output/build-pins/native.sha256"
    cp "$pin" "$output/preparation.json"
    printf 'Progress stock build passed for %s\n' "$commit"
    ;;
browser)
    wrapper="$audit/browser-actual"
    "$python" -E -B "$audit/pin-browser.py" "$pin" "$wrapper"
    exec "$python" -E -B "$wrapper/run_browser.py" \
        --source "$source" --commit "$commit" --manifest "$manifest" \
        --build-root "$build" --e2e "$build/stock/debug/surface-e2e" \
        --gallery "$build/native/surface-material-gallery" --devtools "$build/native/surface-devtools" \
        --web-root "$build/stock/web/release" --out "$output"
    ;;
native)
    verify_source > /dev/null
    cmp "$build/BUILD-COMPLETE" "$build_receipt/build-pins/BUILD-COMPLETE"
    test "$(cat "$build/BUILD-COMPLETE")" = "$(printf '%s\n%s\n' "$tree" "$manifest_sha")"
    native_manifest="$build_receipt/build-pins/native.sha256"
    gallery_sha=$(awk '$2=="surface-material-gallery" {print $1}' "$native_manifest")
    cli_sha=$(awk '$2=="surface-devtools" {print $1}' "$native_manifest")
    (cd "$build/native" && shasum -a 256 -c "$native_manifest")
    exec "$python" -E -B "$audit/matrix/matrix.py" \
        --source "$source" --commit "$commit" --tree "$tree" --parent "$parent" \
        --source-manifest "$manifest" --manifest-sha256 "$manifest_sha" \
        --gallery "$build/native/surface-material-gallery" --gallery-sha256 "$gallery_sha" \
        --cli "$build/native/surface-devtools" --cli-sha256 "$cli_sha" --out "$output"
    ;;
motion-build|thickness-build|unequal-build|short-build|motion|thickness|unequal|short)
    case "$action" in
        motion*) fixture="$audit/direct-motion"; target=/tmp/cargo-target/surface-progress-v01103-actual-direct-motion;;
        thickness*) fixture="$audit/direct-thick-unknown"; target=/tmp/cargo-target/surface-progress-v01103-actual-direct-thick-unknown;;
        unequal*) fixture="$audit/direct-unequal"; target=/tmp/cargo-target/surface-progress-v01103-actual-direct-unequal;;
        short*) fixture="$audit/direct-short"; target=/tmp/cargo-target/surface-progress-v01103-actual-direct-short;;
    esac
    prepared="$fixture/prepared-actual"
    case "$action" in
    *-build)
        mkdir "$output"
        verify_source > "$output/source-before.log"
        "$python" -E -B "$fixture/prepare.py" \
            --source "$source" --commit "$commit" --tree "$tree" --parent "$parent" \
            --manifest "$manifest" --manifest-sha256 "$manifest_sha" --out "$prepared" \
            > "$output/prepare.log"
        rust_env "$target"
        cap cargo build --locked --manifest-path "$prepared/Cargo.toml" > "$output/build.log" 2>&1
        verify_source > "$output/source-after.log"
        binary="$target/debug/progress-native-flat-track"
        shasum -a 256 "$binary" > "$prepared/binary.sha256"
        cp "$prepared/pins.json" "$prepared/binary.sha256" "$output/"
        ;;
    *)
        verify_source > /dev/null
        jq -e --arg commit "$commit" --arg tree "$tree" --arg parent "$parent" \
            --arg manifest "$manifest_sha" '.commit == $commit and .tree == $tree and
            .parent == $parent and .source_manifest_sha256 == $manifest' "$prepared/pins.json" > /dev/null
        "$python" -E -B "$fixture/guard.py" \
            --binary "$target/debug/progress-native-flat-track" \
            --sha256 "$(awk '{print $1}' "$prepared/binary.sha256")" --out "$output"
        "$python" -E -B "$fixture/verify.py" --out "$output" --guard "$output-guard.json" \
            > "$output-independent.json"
        verify_source > "$output-source-after.log"
        ;;
    esac
    ;;
*)
    exit 2
    ;;
esac
