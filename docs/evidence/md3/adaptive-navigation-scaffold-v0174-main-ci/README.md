# Surface v0.1.74 main verification

The original main workflow checked commit `84e4193e2ed5782779dc7e71b328edc47a02329a` and tree `2532449d43fdce54448a5535cb6fcd5cb5ff6a79`.
It passed 1,580 Rust tests, three Wasm checks and 31,107 browser and bridge checks.
The Material suite ran 368 ordered steps and 30,449 checks.

The original GitHub artifact ZIP matched its download digest and byte count.
The portable package preserves the receipts, original logs and four representative WebGPU PNGs.

Re-run the portable readback with Python 3.12 and Pillow.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 6118d8141daf9930d8ce3e319a774a719cf0776d185c7935632b5232a467e4cd --manifest-sha a7a6e7df7516ae8a57abe26c86474218edf7dc5a0dc216c8e96a5ab6feeb0bd7
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46170011572)
