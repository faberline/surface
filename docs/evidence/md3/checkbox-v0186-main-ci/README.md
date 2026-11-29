# Surface v0.1.86 main verification

The original main workflow tested c12ff5dc82ee3a7cec6d07f445dc5768f87241c0 and source tree cc901f3106452523f57e8d3819b5983946b4f72b.
It passed 1611 Rust tests, three Wasm checks and all eight browser and
bridge suites. The Material suite passed 395 steps and 33242 checks.

The original artifact ZIP matched GitHub's recorded size and SHA-256.
This record retains the selected original Checkbox reports and PNGs.
The Chromium checks include forced colors and all three error states.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha 9ce8c8634274eb2ff470b18f1fecd9b8977627a2a7b02067037941bff76d3d8a --manifest-sha 0cc1e4aabbf22372fdbce73fe95f7eb87ca317dd827809f9ea65294e84ee5c9d

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46240710415)
