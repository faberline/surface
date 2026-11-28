# Surface v0.1.75 main verification

The original main workflow tested commit `7827d91a1da5b7005ba413ae5742a5a56827d742` and tree `a47ceb4426cd8bc6eb02f1792748fdced9524793`.
It passed 1584 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 371 steps and 30597 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha b269960a6058e6e63eba82a446898842ac3fcfea79ba2acc702e583fd8cad3ac --manifest-sha a5abcab2d6b1ad43509b9da017d3047c8f8ed478fad8cc4f6d9f00fce8afd6fd
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46178351812)
