# Surface v0.1.89 main verification

The original main workflow tested 9824615e6e6e3078c4da944f95a46ca64e9a30bc and source tree 2c4b7b146847d7b52fd487f1ec4cb81eb0892ed8.
It passed 1631 Rust tests, three Wasm checks and all eight browser and
bridge suites. The Material suite passed 401 steps and 33996 checks.

The evidence retains the original Tab badges reports and selected PNGs.
The downloaded ZIP matched the size and SHA-256 reported by GitHub.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha b79fcfcc3f0d8e241c1cc478854107d9cb690e53b5dd49ead42b31081b674b0c --manifest-sha 680ef9826026022a906d7571eac08d3635aa39e78eee55f15ea5e436ac70ab55

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46276686628)
