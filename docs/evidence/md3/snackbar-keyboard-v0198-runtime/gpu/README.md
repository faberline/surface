# Native Metal regression tests

These runs used Surface commit 363959af00b80b168d9af00d22d2596380038906 on an Apple M1 Max. The Metal backend ran 21 tests without opening the Gallery. The test logs include the adapter, selected tests, and original results.

Set CARGO_BUILD_JOBS=2 and a separate CARGO_TARGET_DIR. Set SURFACE_GPU_EVIDENCE to an unused PNG path. Run cap sh scripts/check-gpu.sh and cap cargo test --locked -p surface-wgpu --test text_selection_gpu -- --ignored --nocapture. Verify the accompanying logs and frames with shasum -a 256 -c SHA256SUMS.
