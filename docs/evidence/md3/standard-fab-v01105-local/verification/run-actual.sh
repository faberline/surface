#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
kit="$root/standard-fab-audit"
action=${1:?build, native, or browser}
name=${2:?new receipt directory name}
case "$name" in ''|*[!a-z0-9-]*) exit 2;; esac
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
source="$root/standard-fab-v01105-actual"
manifest="$root/receipts/standard-fab-v01105-actual-source.sha256"
pin="$root/receipts/standard-fab-v01105-actual-preparation.json"
out="$root/receipts/$name"
build_receipt="$root/receipts/standard-fab-v01105-actual-build"
build="$build_receipt/build"
commit=$(jq -er .candidate "$pin")
tree=$(jq -er .tree "$pin")
parent=$(jq -er .parent "$pin")
manifest_sha=$(jq -er .manifest_sha256 "$pin")

verify_source() {
    test "$(git -C "$source" rev-parse HEAD 'HEAD^{tree}' 'HEAD^')" = "$(printf '%s\n' "$commit" "$tree" "$parent")"
    test "$(git -C "$source" branch --show-current)" = codex/standard-fab-v01105
    test -z "$(git --no-optional-locks -C "$source" status --porcelain --untracked-files=all)"
    test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = "$manifest_sha"
    (cd "$source" && git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 | cmp "$manifest" -)
    (cd "$source" && shasum -a 256 -c "$manifest")
}

test "$(jq -er '.material_steps == 447 and .source_files == 793 and .runtime == "NOT_RUN"' "$pin")" = true
verify_source > /dev/null
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/heads/main --jq .object.sha)" = "$parent"
test "$(/opt/homebrew/bin/gh api repos/faberline/surface/pulls/293 --jq 'select(.merged and .base.ref == "main" and .head.ref == "codex/carousel-v01104-r2") | .merge_commit_sha')" = "$parent"
latest=$(/opt/homebrew/bin/gh api repos/faberline/surface/releases/latest --jq .tag_name)
case "$latest" in
    v0.1.103)
        test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/tags/v0.1.103 --jq .object.sha)" = b80c9a1b893b55edec72f19a9f443e9344191198
        ;;
    v0.1.104)
        test "$(/opt/homebrew/bin/gh api repos/faberline/surface/git/ref/tags/v0.1.104 --jq .object.sha)" = "$parent"
        ;;
    *) printf 'Unexpected latest release before Standard FAB run: %s\n' "$latest" >&2; exit 1 ;;
esac

case "$action" in
build)
    test "$out" = "$build_receipt"
    test ! -e "$out"
    mkdir "$out"
    verify_source > "$out/source-before.log"
    export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
    export CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/cargo-home-surface-md3
    export CARGO_TARGET_DIR=/tmp/cargo-target/surface-standard-fab-v01105-actual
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
    printf 'Standard FAB stock build passed for %s\n' "$commit"
    ;;
native)
    verify_source > /dev/null
    cmp "$build/BUILD-COMPLETE" "$build_receipt/build-pins/BUILD-COMPLETE"
    test "$(cat "$build/BUILD-COMPLETE")" = "$(printf '%s\n%s\n' "$tree" "$manifest_sha")"
    binaries="$build_receipt/build-pins/native.sha256"
    (cd "$build/native" && shasum -a 256 -c "$binaries")
    exec "$python" -E -B "$kit/matrix/run.py" \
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
    generator="$kit/browser/prepare-standard-fab-runner.py"
    if [ ! -f "$generator" ]; then
        printf 'Browser mode requires %s to pin the exact 447-step Standard FAB runner.\n' "$generator" >&2
        exit 3
    fi
    "$python" -E -B "$generator" --receipt "$pin" \
        --receipt-sha256 "$(shasum -a 256 "$pin" | awk '{print $1}')" \
        --source "$source" --manifest "$manifest" --out "$runner"
    exec "$python" -E -B "$runner/run_browser.py" \
        --source "$source" --commit "$commit" --manifest "$manifest" --build-root "$build" \
        --e2e "$build/stock/debug/surface-e2e" --gallery "$build/native/surface-material-gallery" \
        --devtools "$build/native/surface-devtools" --web-root "$build/stock/web/release" --out "$out"
    ;;
*)
    exit 2
    ;;
esac
