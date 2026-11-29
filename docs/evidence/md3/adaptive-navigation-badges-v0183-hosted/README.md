# Material adaptive navigation Badge verification

The source push checked `02618b22ffb3ac421613b9e664225e1f42790e68`.
The pull request checked `f0fc66f7edbbad69049e9ce0a6fe465533b34694`.
Both contain the reviewed tree `aeceb044df4b3721be433a5e29fa01ee3a322d64`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original Badge PNGs.
The adaptive sample retains localized destination names, focus and badge state across bars and rails.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46212060453)

```sh
python3 -E -B push/hosted.py --verify push --config-sha 428d90d3c7b644ec1e5fba0daaa02334df3330dfb663ab236d3417dfc5f068b2 --manifest-sha c81e3739ff3ff5db1da6ea3e9c38a887f5b015d6e0203baeaaeca54f8b442338
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46212066603)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 8a5e69624166e7083fa4890c8496fc273c31df5f0f44d172219ff253b2bd33cf --manifest-sha ae5d58a7731631164c7e3272fce695537e8b4ecf56334a6121f165af029e4cec
```
