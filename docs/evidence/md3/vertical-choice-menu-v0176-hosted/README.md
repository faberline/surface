# Vertical choice menu candidate verification

The source push checked `481e45064c69c152b5ffc1696c8eedb2cbbda7e5`.
The pull request checked `817bb492a1200cd05cd5731c8f54e13da98096db`.
Both contain the reviewed tree `b61630995f470772785605a944e3515a45b6d553`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and three original menu PNGs.
The menu retains focus while controlled check and radio values change.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46178406644)

```sh
python3 -E -B push/hosted.py --verify push --config-sha bd109233c29da80ad3379e644a6705b05a93f60e8acd3825207ffa0c2b545539 --manifest-sha 5536d86ea8c551bdf646c1954e28f12191c19d3aa24a640a4267caac9331d746
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46178412778)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 18c1d8abe868c757e27f12e2e849f350f8a4d6acc535f76f972a44b93b874a15 --manifest-sha 7528fc927dfe64d0f2c83badffbd00b76e40377d1cf92ef46544a6ceb4954bf0
```
