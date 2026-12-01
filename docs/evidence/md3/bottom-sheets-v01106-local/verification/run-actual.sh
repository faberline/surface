#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
kit="$root/bottom-sheet-audit"
action=${1:?build, native, or browser}
name=${2:?new receipt directory name}
case "$name" in ''|*[!a-z0-9-]*) exit 2;; esac
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
source="$root/bottom-sheet-v01106-actual"
manifest="$root/receipts/bottom-sheet-v01106-actual-source.sha256"
pin="$root/receipts/bottom-sheet-v01106-actual-preparation.json"
standard_pin="$root/receipts/standard-fab-v01105-hosted-pins.json"
out="$root/receipts/$name"
build_receipt="$root/receipts/bottom-sheet-v01106-actual-build"
build="$build_receipt/build"
commit=$(jq -er .candidate "$pin")
tree=$(jq -er .tree "$pin")
parent=$(jq -er .parent "$pin")
manifest_sha=$(jq -er .manifest_sha256 "$pin")
standard_pr=$(jq -er .standard_pr "$pin")
standard_base=$(jq -er .base "$standard_pin")

verify_source() {
    test "$(git -C "$source" rev-parse HEAD 'HEAD^{tree}' 'HEAD^')" = "$(printf '%s\n' "$commit" "$tree" "$parent")"
    test "$(git -C "$source" branch --show-current)" = codex/bottom-sheets-v01106
    test -z "$(git --no-optional-locks -C "$source" status --porcelain --untracked-files=all)"
    test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = "$manifest_sha"
    (cd "$source" && git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 | cmp "$manifest" -)
    (cd "$source" && shasum -a 256 -c "$manifest")
}

test "$(jq -er '.material_steps == 451 and .source_files == 798 and .runtime == "NOT_RUN" and .standard_main_commit == .parent' "$pin")" = true
test "$(jq -er --argjson pr "$standard_pr" --arg base "$standard_base" --arg tested "$(jq -er .standard_candidate "$pin")" '.repo == "faberline/surface" and .branch == "codex/standard-fab-v01105" and .pr == $pr and .base == $base and .tested_head == $tested' "$standard_pin")" = true
test "$(jq -er .pr "$standard_pin")" = "$standard_pr"
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/heads/main --jq .object.sha)" = "$parent"
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/pulls/"$standard_pr" --jq 'select(.merged and .base.ref == "main" and .head.ref == "codex/standard-fab-v01105") | .merge_commit_sha')" = "$parent"
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/pulls/"$standard_pr" --jq .base.sha)" = "$standard_base"
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/pulls/"$standard_pr" --jq .head.sha)" = "$(jq -er .submitted_head "$standard_pin")"
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/pulls/"$standard_pr" --jq '.body | split("\n")[0]')" = 'Refs #16'
latest=$(/opt/homebrew/bin/gh api repos/faberline/surface/releases/latest --jq .tag_name)
case "$latest" in
    v0.1.104)
        test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/tags/v0.1.104 --jq .object.sha)" = "$standard_base"
        test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/commits/"$parent" --jq '.parents[0].sha')" = "$standard_base"
        ;;
    v0.1.105)
        test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/tags/v0.1.105 --jq .object.sha)" = "$parent"
        ;;
    *) printf 'Unexpected latest release before Bottom Sheets run: %s\n' "$latest" >&2; exit 1 ;;
esac

verify_source > /dev/null

case "$action" in
build)
    test "$out" = "$build_receipt"
    test ! -e "$out"
    mkdir "$out"
    verify_source > "$out/source-before.log"
    export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
    export CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/cargo-home-surface-md3
    export CARGO_TARGET_DIR=/tmp/cargo-target/surface-bottom-sheet-v01106-actual
    export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
    export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
    export DEVELOPER_DIR=/Library/Developer/CommandLineTools
    SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
    export SDKROOT
    stock="$CARGO_TARGET_DIR/actual-stock-01"
    mkdir -p "$CARGO_TARGET_DIR"
    test ! -e "$stock"
    test ! -e "$build"
    mkdir "$stock"
    ln -s "$stock" "$build"
    cd "$source"
    cap sh scripts/check.sh > "$out/check.log" 2>&1
    mkdir -p "$stock/native" "$stock/stock/debug" "$stock/stock/web/release"
    cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
        --features surface-material-gallery/devtools > "$out/native-build.log" 2>&1
    cp "$CARGO_TARGET_DIR/debug/surface-material-gallery" "$CARGO_TARGET_DIR/debug/surface-devtools" "$stock/native/"
    cp "$CARGO_TARGET_DIR/debug/surface-e2e" "$stock/stock/debug/"
    cap cargo xtask web build material-gallery --no-compress \
        --out "$stock/stock/web/release/material-gallery" > "$out/web-build.log" 2>&1
    verify_source > "$out/source-after.log"
    (cd "$stock/native" && shasum -a 256 surface-material-gallery surface-devtools) > "$stock/native/SHA256SUMS"
    (cd "$stock" && rg --files --hidden stock | LC_ALL=C sort | xargs shasum -a 256) > "$stock/stock.sha256"
    printf '%s\n%s\n' "$tree" "$manifest_sha" > "$stock/BUILD-COMPLETE"
    mkdir "$out/build-pins"
    cp "$stock/BUILD-COMPLETE" "$stock/stock.sha256" "$out/build-pins/"
    cp "$stock/native/SHA256SUMS" "$out/build-pins/native.sha256"
    printf 'Bottom Sheets stock build passed for %s\n' "$commit"
    ;;
native)
    verify_source > /dev/null
    cmp "$build/BUILD-COMPLETE" "$build_receipt/build-pins/BUILD-COMPLETE"
    test "$(cat "$build/BUILD-COMPLETE")" = "$(printf '%s\n%s\n' "$tree" "$manifest_sha")"
    binaries="$build_receipt/build-pins/native.sha256"
    (cd "$build/native" && shasum -a 256 -c "$binaries")
    mkdir -p "$kit/matrix"
    exec "$python" -E -B "$kit/run-native.py" \
        --source "$source" --commit "$commit" --tree "$tree" --parent "$parent" \
        --source-manifest "$manifest" --manifest-sha256 "$manifest_sha" \
        --gallery "$build/native/surface-material-gallery" \
        --gallery-sha256 "$(awk '$2=="surface-material-gallery" {print $1}' "$binaries")" \
        --cli "$build/native/surface-devtools" \
        --cli-sha256 "$(awk '$2=="surface-devtools" {print $1}' "$binaries")" \
        --out "$kit/matrix/$name"
    ;;
browser)
    verify_source > /dev/null
    cmp "$build/BUILD-COMPLETE" "$build_receipt/build-pins/BUILD-COMPLETE"
    test "$(cat "$build/BUILD-COMPLETE")" = "$(printf '%s\n%s\n' "$tree" "$manifest_sha")"
    runner="$kit/browser/runner-actual-01"
    generator="$kit/browser/prepare-bottom-sheet-runner.py"
    if [ ! -f "$generator" ]; then
        printf 'Browser mode requires %s to pin the exact 451-step Bottom Sheets runner.\n' "$generator" >&2
        exit 3
    fi
    "$python" -E -B "$generator" --receipt "$pin" \
        --receipt-sha256 "$(shasum -a 256 "$pin" | awk '{print $1}')" \
        --source "$source" --manifest "$manifest" --out "$runner"
    exec "$python" -E -B "$runner/run_browser.py" \
        --source "$source" --commit "$commit" --tree "$tree" --parent "$parent" \
        --manifest "$manifest" --manifest-sha256 "$manifest_sha" --build-root "$build" \
        --e2e "$build/stock/debug/surface-e2e" --gallery "$build/native/surface-material-gallery" \
        --devtools "$build/native/surface-devtools" --web-root "$build/stock/web/release" --out "$out"
    ;;
*)
    exit 2
    ;;
esac
