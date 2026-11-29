# Surface v0.1.88 main verification

The original main workflow tested 2c4836bb077a97d2374c6ec07e351d02a2c04742 and source tree a018a7f7334d7bf08def1f888a78c1ca1eed4c2c.
It passed 1623 Rust tests, three Wasm checks and all eight browser and
bridge suites. The Material suite passed 399 steps and 33911 checks.

The evidence retains the original Tooltip reports and selected PNGs.
The downloaded ZIP matched the size and SHA-256 reported by GitHub.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha f56825fd4a314aa953fc52fc88e06320922ff0c3da67f0024ac3e506d0100eb7 --manifest-sha 41ceb1510124f9d474780ad5965ec8fb2ce3f8f6c3e34d73f87d57e00d823e77

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46263951669)
