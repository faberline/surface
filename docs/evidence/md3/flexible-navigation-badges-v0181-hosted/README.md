# Material flexible navigation Badge verification

The source push checked `4203ba1ec681eff3f0a56e87aee47b2596584157`.
The pull request checked `8dfadae34375f2f702dfe5aed2e5bca99182f6a8`.
Both contain the reviewed tree `7003aaa98b356de153c57cdcfc195cc0f7ef476d`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original Badge PNGs.
The Badge sample verifies the 599 to 600 dp transition, localized owner names, acknowledgement and 200% text.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Passing push workflow](https://github.com/faberline/surface/actions/runs/46201360828/attempts/1)

```sh
python3 -E -B push/hosted.py --verify push --config-sha 633c9914faeb98d93c00613dea06b0830b779724576f1ca593d93bddd643ad4d --manifest-sha 5f706af976ed4ae58cf4b688642ba3867d6c778b0a5f49f2cae71b9904ab425a
```

The first pull request browser run missed the intermediate Tabs animation frame in M287.
The retry checked the same source and passed. Both original Browser logs are in the record.

The diagnostic folder preserves the original failure-time PNG and the typed Tabs report.

[Original failed pull request attempt](https://github.com/faberline/surface/actions/runs/46201366821/attempts/1)

[Passing pull request workflow](https://github.com/faberline/surface/actions/runs/46201366821/attempts/2)

```sh
python3 -E -B pull_request/hosted-retry.py --verify pull_request --config-sha da335c4d42f4968bbe6ed851157cf02133ad475a40b0e6c3e737a5e6374704c1 --manifest-sha a211d4ca3c8fd35275a84f3bd8202ec51fc7c514efa15cd6a26a7717b75d13da
```
