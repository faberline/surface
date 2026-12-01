#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
kit="$root/bottom-sheet-audit"
source="$root/bottom-sheet-v01106-r2-actual"
pin="$root/receipts/bottom-sheet-v01106-r2-actual-preparation.json"
manifest="$root/receipts/bottom-sheet-v01106-r2-actual-source.sha256"
fixture="$root/receipts/bottom-sheet-v01106-r2-actual-direct-build-03"
out="$root/receipts/bottom-sheet-v01106-r2-actual-direct-03"
target=/tmp/cargo-target/surface-bottom-sheet-v01106-r2-actual-direct-build-03
binary="$target/debug/surface-bottom-sheet-motion-probe"
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
gh=/opt/homebrew/bin/gh

commit=$(jq -er .candidate "$pin")
tree=$(jq -er .tree "$pin")
parent=$(jq -er .parent "$pin")
manifest_sha=$(jq -er .manifest_sha256 "$pin")
standard_pr=$(jq -er .standard_pr "$pin")
fixture_source="$kit/direct-preview-07-build/src/main.rs"
fixture_sha=1990cf7965bafc2060e5af65e0ba1d2724c7eefa2505e357da704065ad84057c
reference="$kit/browser/emphasized-reference.json"
reference_sha=963124997f9448e97f228c19820a7bd96548aa4cfe8dd315d4ecc2a09d00d699

sha() { shasum -a 256 "$1" | awk '{print $1}'; }
verify_source() {
    test "$(git --no-optional-locks -C "$source" rev-parse HEAD 'HEAD^{tree}' 'HEAD^')" = \
        "$(printf '%s\n' "$commit" "$tree" "$parent")"
    test "$(git --no-optional-locks -C "$source" branch --show-current)" = codex/bottom-sheets-v01106-r2
    test -z "$(git --no-optional-locks -C "$source" status --porcelain --untracked-files=all)"
    test "$(sha "$manifest")" = "$manifest_sha"
    (cd "$source" && git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 | cmp "$manifest" -)
    (cd "$source" && shasum -a 256 -c "$manifest")
}

test "$(jq -er '.source_files == 798 and .material_steps == 453 and .standard_main_commit == .parent' "$pin")" = true
test "$("$gh" api repos/faberline/surface/git/ref/heads/main --jq .object.sha)" = "$parent"
test "$("$gh" api "repos/faberline/surface/pulls/$standard_pr" --jq 'select(.merged and .base.ref == "main" and .head.ref == "codex/standard-fab-v01105") | .merge_commit_sha')" = "$parent"
test "$commit" = 1d9611914e5316f65ec0e66b19532b784dcaa38d
test "$tree" = 0bb17d43568a3974438fdee6d0e24624962ab17a
test "$parent" = 1db887ccc747c57a1982aaf15f9886c44f71d144
test "$(jq -er .runtime "$pin")" = NOT_RUN
test "$(sha "$fixture_source")" = "$fixture_sha"
test "$(sha "$reference")" = "$reference_sha"
verify_source > /dev/null

case "${1:?use build or capture}" in
build)
    test ! -e "$fixture"
    test ! -e "$binary"
    mkdir -m 700 "$fixture"
    mkdir "$fixture/src"
    cp "$fixture_source" "$fixture/src/main.rs"
    cp "$reference" "$fixture/emphasized-reference.json"
    cp "$manifest" "$fixture/source.sha256"
    cp "$source/Cargo.lock" "$fixture/seed.Cargo.lock"
    cp "$fixture/seed.Cargo.lock" "$fixture/Cargo.lock"
    verify_source > "$fixture/source-before.log"
    cat > "$fixture/Cargo.toml" <<EOF
[package]
name = "surface-bottom-sheet-motion-probe"
version = "0.1.0"
edition = "2021"

[dependencies]
surface-app = { path = "$source/crates/surface-app" }
surface-material-gallery = { path = "$source/examples/material-gallery" }
surface-wgpu = { path = "$source/crates/surface-wgpu" }
wgpu = "24.0.5"
png = "0.17"
pollster = "0.4"
serde_json = "1"
EOF
    export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
    export CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/cargo-home-surface-md3
    export CARGO_TARGET_DIR="$target" CARGO_BUILD_BUILD_DIR="$target/build"
    export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
    export DEVELOPER_DIR=/Library/Developer/CommandLineTools
    SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
    export SDKROOT
    cd "$source"
    cap cargo metadata --offline --format-version 1 --manifest-path "$fixture/Cargo.toml" \
        > "$fixture/metadata.json" 2> "$fixture/metadata.log"
    "$python" -E -B - "$fixture" "$commit" "$tree" "$parent" "$manifest_sha" "$fixture_sha" "$reference_sha" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tomllib

fixture = Path(sys.argv[1])
commit, tree, parent, manifest_sha, fixture_sha, reference_sha = sys.argv[2:]

def packages(name):
    data = tomllib.loads((fixture / name).read_text())
    return {
        tuple(item.get(key) for key in ("name", "version", "source", "checksum"))
        for item in data["package"]
    }

seed = packages("seed.Cargo.lock")
normalized = packages("Cargo.lock")
local = ("surface-bottom-sheet-motion-probe", "0.1.0", None, None)
assert local in normalized and local not in seed
assert normalized - {local} <= seed
pins = {
    "scope": "v0.1.106 R2 exact Bottom Sheets candidate direct Runtime replay",
    "commit": commit,
    "tree": tree,
    "parent": parent,
    "manifest_sha256": manifest_sha,
    "fixture_source_sha256": fixture_sha,
    "reference_sha256": reference_sha,
    "normalized_dependencies_match_workspace": True,
    "dependencies_pinned": len(normalized) - 1,
    "cargo_lock_sha256": hashlib.sha256((fixture / "Cargo.lock").read_bytes()).hexdigest(),
}
(fixture / "pins.json").write_text(json.dumps(pins, indent=2) + "\n")
PY
    (cd "$fixture" && shasum -a 256 seed.Cargo.lock Cargo.lock Cargo.toml src/main.rs pins.json emphasized-reference.json source.sha256) \
        > "$fixture/locks.sha256"
    cap cargo build --offline --locked --manifest-path "$fixture/Cargo.toml" > "$fixture/build.log" 2>&1
    shasum -a 256 "$binary" > "$fixture/binary.sha256"
    verify_source > "$fixture/source-after.log"
    ;;
capture)
    test -s "$fixture/build.log"
    test -s "$fixture/source-after.log"
    test ! -e "$out-independent.json"
    (cd "$fixture" && shasum -a 256 -c locks.sha256 && shasum -a 256 -c binary.sha256)
    test "$(jq -er '.commit,.tree,.parent,.manifest_sha256,.fixture_source_sha256,.reference_sha256' "$fixture/pins.json")" = \
        "$(printf '%s\n' "$commit" "$tree" "$parent" "$manifest_sha" "$fixture_sha" "$reference_sha")"
    test "$(jq -er .normalized_dependencies_match_workspace "$fixture/pins.json")" = true
    binary_sha=$(awk 'NR==1 {print $1}' "$fixture/binary.sha256")
    "$python" -E -B "$kit/guard-direct-motion.py" --binary "$binary" --binary-sha256 "$binary_sha" \
        --reference "$fixture/emphasized-reference.json" --reference-sha256 "$reference_sha" --out "$out"
    "$python" -E -B "$kit/verify-direct-motion.py" --out "$out" --guard "$out-guard.json" \
        --binary-sha256 "$binary_sha" > "$out-independent.json"
    verify_source > /dev/null
    jq '{status,guard,frames:(.independent_png_pixels.png_sha256|length)}' "$out-independent.json"
    ;;
*)
    exit 2
    ;;
esac
