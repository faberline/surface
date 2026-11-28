# Material Bold type verification

The source push checked `f485278e74b598493dc9d143c057871c235f0b36`.
The pull request checked `32914a953f2b9a60e61567838686f2097525dc03`.
Both contain the reviewed tree `08d94b8d63b42e7a34dab1f7ee16354ce58e2dda`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original glyph-weight PNGs.
The typography sample compares real English and Traditional Chinese Regular and Bold faces across themes.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46196169536)

```sh
python3 -E -B push/hosted.py --verify push --config-sha da1f310ef397c63285dfe583410470ce0d2af5c38d71a86c3fe5c1ed0119d950 --manifest-sha 6449ff52c603e52517dc0c0d9e46a5d5f47acabac588897f391ce78bda99e98f
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46196177195)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 1dd6952c2d816f8cfedfdc774c4d13fc3523ba8da8cf62ed638942e41d2f299e --manifest-sha 6452f31a4d82fa723e6123c29c5a112dde5087dac5e95ffbf37374b351475e62
```
