#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
kit="$root/standard-fab-audit/direct-legacy"
source="$root/standard-fab-v01105-actual"
pin="$root/receipts/standard-fab-v01105-actual-preparation.json"
manifest="$root/receipts/standard-fab-v01105-actual-source.sha256"
fixture="$root/receipts/standard-fab-v01105-actual-direct-build"
temp="$kit/prepared-actual-01"
out="$root/receipts/standard-fab-v01105-actual-direct"
target=/tmp/cargo-target/surface-standard-fab-v01105-actual-direct
binary="$target/debug/standard-fab-native-probe"
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
gh=/opt/homebrew/bin/gh

commit=$(jq -er .candidate "$pin")
tree=$(jq -er .tree "$pin")
parent=$(jq -er .parent "$pin")
manifest_sha=$(jq -er .manifest_sha256 "$pin")
verify_source() {
    test "$(git -C "$source" rev-parse HEAD 'HEAD^{tree}' 'HEAD^')" = "$(printf '%s\n' "$commit" "$tree" "$parent")"
    test -z "$(git --no-optional-locks -C "$source" status --porcelain --untracked-files=all)"
    test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = "$manifest_sha"
    (cd "$source" && git ls-files -z | xargs -0 shasum -a 256 | LC_ALL=C sort -k2 | cmp "$manifest" -)
}
test "$(jq -er '.source_files == 793 and .material_steps == 447' "$pin")" = true
test "$("$gh" api repos/faberline/surface/git/ref/heads/main --jq .object.sha)" = "$parent"
test "$("$gh" api repos/faberline/surface/pulls/293 --jq 'select(.merged) | .merge_commit_sha')" = "$parent"
verify_source

case "${1:?use build or capture}" in
build)
    test ! -e "$fixture"
    "$python" -E -B "$kit/prepare.py" --source "$source" --commit "$commit" \
        --tree "$tree" --parent "$parent" --manifest "$manifest" --manifest-sha256 "$manifest_sha" --out "$temp"
    mv "$temp" "$fixture"
    cp "$fixture/Cargo.lock" "$fixture/seed.Cargo.lock"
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
    "$python" -E -B - "$source" "$fixture" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tomllib

source, fixture = map(Path, sys.argv[1:])

def inventory(path):
    return {
        tuple(item.get(key) for key in ("name", "version", "source", "checksum"))
        for item in tomllib.loads(path.read_text())["package"]
    }

workspace = inventory(source / "Cargo.lock")
normalized = inventory(fixture / "Cargo.lock")
probe = {item for item in normalized if item[0] == "standard-fab-native-probe"}
assert len(probe) == 1 and normalized - probe <= workspace
lock_sha = hashlib.sha256((fixture / "Cargo.lock").read_bytes()).hexdigest()
pin = fixture / "pins.json"
record = json.loads(pin.read_text())
record["seed_lock_sha256"] = record["cargo_lock_sha256"]
record["cargo_lock_sha256"] = lock_sha
record["normalized_dependencies_match_workspace"] = True
record["fixture_dependency_count"] = len(normalized - probe)
pin.write_text(json.dumps(record, indent=2) + "\n")
PY
    (cd "$fixture" && shasum -a 256 Cargo.toml Cargo.lock seed.Cargo.lock src/main.rs pins.json) > "$fixture/locks.sha256"
    cap cargo build --offline --locked --manifest-path "$fixture/Cargo.toml" > "$fixture/build.log" 2>&1
    shasum -a 256 "$binary" > "$fixture/binary.sha256"
    verify_source
    shasum -a 256 -c "$manifest" > "$fixture/source-after.log"
    ;;
capture)
    (cd "$fixture" && shasum -a 256 -c locks.sha256)
    test "$(jq -er '.commit,.tree,.parent,.source_manifest_sha256' "$fixture/pins.json")" = \
        "$(printf '%s\n' "$commit" "$tree" "$parent" "$manifest_sha")"
    test "$(jq -er .normalized_dependencies_match_workspace "$fixture/pins.json")" = true
    sha=$(awk '{print $1}' "$fixture/binary.sha256")
    "$python" -E -B "$kit/guard.py" --binary "$binary" --sha256 "$sha" --out "$out"
    "$python" -E -B "$kit/verify.py" --out "$out" --guard "$out-guard.json" > "$out-independent.json"
    verify_source
    jq '{status,adapter,cases:(.cases|length)}' "$out-independent.json"
    ;;
*)
    exit 2
    ;;
esac
