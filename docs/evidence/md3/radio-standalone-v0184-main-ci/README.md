# Surface v0.1.84 main verification

The original main workflow tested commit `6a20ce81b0405fdedc24ff47460b94aeae29ccf9` and tree `c0561a2c520ffaeafe04ea7c9bdabcc3613e8712`.
It passed 1608 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 390 steps and 32861 checks.

The original ZIP matched GitHub's size and SHA-256. The portable record contains
original logs, Radio reports and original PNGs from the tested headless WebGPU run.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 4fb41d82ef23f007a1f4fa13341843eba4e329da49fc3e9afab341f9f66d293b --manifest-sha 5579b161447bb6d10a1321ff9b8569ca9f1285e36322fad7ec9ec9c348b86776
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46220703471)
