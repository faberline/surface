#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
export SURFACE_GPU_EVIDENCE="${SURFACE_GPU_EVIDENCE:-$PWD/artifacts/gpu-offscreen.png}"
mkdir -p "$(dirname "$SURFACE_GPU_EVIDENCE")"
# Every ignored test in this package needs an adapter. Run all targets,
# including rich text and selection, regardless of the test name.
cap cargo test --locked -p surface-wgpu --lib --tests -- --ignored --nocapture --test-threads=1
# Without the bundled fonts: nothing is drawn until the caller adds a font.
cap cargo test --locked -p surface-wgpu --no-default-features --test lean_fonts gpu_offscreen -- --ignored --nocapture
# In-process headless driver GPU screenshot journey (O14).
cap cargo test --locked -p surface-driver --features gpu --test journey gpu_journey_screenshot -- --ignored --nocapture
