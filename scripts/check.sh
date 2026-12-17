#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
cap cargo xtask provenance
cap cargo xtask coverage
cap cargo fmt --all --check
cap cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cap cargo test --locked --workspace --all-features
# The same text stack without the bundled fonts (`bundled-fonts` off).
cap cargo clippy --locked -p surface-wgpu -p surface-platform --no-default-features --all-targets -- -D warnings
cap cargo test --locked -p surface-wgpu -p surface-platform --no-default-features
cap cargo check --locked --target wasm32-unknown-unknown -p surface-showcase --no-default-features --lib
cap cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib
# Jet builds ui-runtime for wasm32 with and without `debug`. The consumer
# contract test pins the surface and ui-runtime API that Jet and Core use.
cap cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract
cap cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract
cap cargo check --locked --target wasm32-unknown-unknown -p surface-element --lib
# Browser checks for surface-elements.js and the HTML slider, wavy progress and
# time input (issue #446). Needs Chrome: set CHROME, or install the macOS app.
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
if [ -x "$chrome" ]; then
  CHROME="$chrome" node scripts/elements-js-probe.mjs
else
  echo "elements-js-probe: did not run (no Chrome; set CHROME)"
fi
