# Material 3 Tooltip v0.1.88 runtime evidence

Candidate 1fe803066feeebcdb8fd720b5dd0db5e6063015f uses q87 base 87d3d45f5628acffb97d92fa5620c83c1e8c38ac.

Headless Chrome WebGPU passed 399 Material steps and 33911 checks. It includes M399 and M400 for plain and rich Tooltip motion. The original report and six original WebGPU PNGs are checked by the portable reader.

Headless native Metal produced 30 captures across two repeats. The three screenshot transports returned identical PNG bytes. The run observed 0 visible windows. The build archive contains 18 named Metal test receipts. Compiled executables and Wasm are omitted.

The evidence records local source and runtime checks. It does not claim live screen-reader speech or physical touch behavior.

Use Python 3.12 and the pinned Pillow dependency.

    python3.12 -E -B portable/readback.py --root portable --seal 9e900498c60c15646134dab8d219c8b405170bb41bb4934e8637f62326bc4e98
