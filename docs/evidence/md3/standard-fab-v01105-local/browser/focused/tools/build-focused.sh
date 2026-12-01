#!/bin/sh
set -eu
KIT=/tmp/surface-md3-recovery/standard-fab-v01105-focused-kit
SRC="$KIT/diagnostic-source"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_HOME=/tmp/surface-md3-recovery/cargo-home
export CARGO_TARGET_DIR=/tmp/cargo-target/standard-fab-v01105-focused
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
export SDKROOT
"/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3" "$KIT/guard-build.py"
cd "$SRC"
cap cargo build --locked --manifest-path "$SRC/Cargo.toml" -p surface-e2e
"/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3" "$KIT/bind-runner.py"
