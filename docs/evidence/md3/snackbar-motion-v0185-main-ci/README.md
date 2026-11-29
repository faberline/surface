# Surface v0.1.85 main verification

The original main workflow tested commit `ea11da53f14ab6dcd93a412026879e1b9458e124` and tree `5576611b4683602aea281b6f68eb73c6f0bd91d4`.
It passed 1610 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 392 steps and 32918 checks.

The original ZIP matched GitHub's size and SHA-256. The portable record contains
original logs, Radio and Snackbar reports and PNGs from the tested headless WebGPU run.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 2eb7a1defcb246eebd2f819779f02b3e38477339af110e2c341a4f2c3baa26a7 --manifest-sha f0144d52feaa43c47ad97a754e6e752068a8d207dea7f76900e4af565f1622fd
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46229984379)
