# Material wide navigation rail Badge verification

The source push checked `dfaa933aaccdbb6e1a2281d146777b59646697e6`.
The pull request checked `9f0fd609bad4498edfb2ed9cf3df2834fb848755`.
Both contain the reviewed tree `6f6ac718805d6a0526d07459d8e3de9c05008ea0`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original Badge PNGs.
The rail sample verifies its collapsed and expanded forms, localized owner names, acknowledgement and 200% text.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46207055723)

```sh
python3 -E -B push/hosted.py --verify push --config-sha 6c65091489699d6b1184461a23a3503b33c79d94d8558d877307a8e2e0c3728b --manifest-sha 6a3d186f4b29b491c81af429caf59f28511b0c6e64a3f5e2f9e0497130ec6c0f
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46207060669)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 2e47dccefc747305b20a8b80640e1cb5f3e1b09346c8d2fcf6c5c3069fe4919a --manifest-sha 051dbe758480307f464bd859f2e8b1a30bb417ed554d84f28bdb3426a847275e
```
