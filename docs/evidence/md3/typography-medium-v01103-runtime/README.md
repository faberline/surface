# Material 3 Medium typography runtime

The exact source pins are in portable/pins.json. The native and WebGPU
renderers use three bundled Noto Sans CJK TC weights. The Gallery compares
the same English and Traditional Chinese text in wide light and 320 dp
dark views. Real PNG readback verifies all three weights.

The native replay produced four captures and checked all three screenshot
paths for each. Headless Chrome WebGPU passed 417 Material steps and 35,292
checks. The package preserves the original reports and window observations.

Use Python 3.12 and Pillow to read back the archive.

    python3 -E -B portable/medium-evidence.py verify --out portable --seal 43ce6cbc7965618f1d81100fb08eaaefcd4749bee0d6a4036737da21f7a81129
