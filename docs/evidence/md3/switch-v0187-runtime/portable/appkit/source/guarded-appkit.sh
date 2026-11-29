#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
test "$#" = 3
source=$(CDPATH='' cd -- "$1" && pwd -P)
pin=$2
tree=$3
case "$source" in /tmp/*|/private/tmp/*) ;; *) exit 2 ;; esac
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_HOME=/tmp/surface-md3-recovery-cargo.n0G16w5v
export CARGO_TARGET_DIR="/tmp/cargo-target/surface-surface-md3-v0187-switch-family.UAj7gguK-appkit-probe"
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
export SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
cd "$root"
test "$(git -C "$source" rev-parse HEAD)" = "$pin"
test "$(git -C "$source" rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git -C "$source" --no-optional-locks status --porcelain)"
diff -r "$source/third-party/accesskit-macos" vendor/accesskit-macos
diff -r vendor/accesskit-macos/src probe/accesskit-macos/src
(cd "$root" && shasum -a 256 -c SHA256SUMS) >/dev/null
out=$(mktemp -d "$root/run.XXXXXXXX")
printf '%s\n' "$out" > "$root/latest-run"
sw_vers -productVersion > "$out/macos-version"
rustc --version > "$out/rust-version"
(
  cd probe/accesskit-macos
  cap cargo test --locked --manifest-path Cargo.toml --test switch_accessibility \
    --no-run --message-format=json
) > "$out/build.jsonl" 2> "$out/build.log"
"$py" -E -B "$root/observe.py" "$out/build.jsonl" "$CARGO_TARGET_DIR" "$out"
(cd "$out" && rg --files --hidden -g "!SHA256SUMS" | LC_ALL=C sort | xargs shasum -a 256) > "$out/SHA256SUMS"
shasum -a 256 "$out/SHA256SUMS"
