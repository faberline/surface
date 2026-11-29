# Surface v0.1.87 main verification

The original main workflow tested 87d3d45f5628acffb97d92fa5620c83c1e8c38ac and source tree 6590fcf377706f76f186b38839ee97d4fc1b20a2.
It passed 1618 Rust tests, three Wasm checks and all eight browser and
bridge suites. The Material suite passed 397 steps and 33801 checks.

The original artifact ZIP matched GitHub's recorded size and SHA-256.
This record retains the selected original Switch reports and PNGs.
The Chromium checks include forced colors and thumb dragging.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha 0e8576225d0ffabf6e95a03f6ab4c5383fb1472e0a3085eb47698035a4b86dde --manifest-sha 1ff43beb93eae35ba4101442ea4a5bc5e4bdc040b2dc86e1c78e23204c3ed505

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46251731012)
