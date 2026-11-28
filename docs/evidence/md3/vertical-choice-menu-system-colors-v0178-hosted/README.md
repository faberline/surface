# Vertical choice menu system colors verification

The source push checked `86f3284f416bb928f58330457f7ff6353bc29217`.
The pull request checked `56493a895a9e04790ea93638765f504fc4a239a4`.
Both contain the reviewed tree `0de7289a17faab38a240c387a8534471fb9d8906`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original forced-color menu PNGs.
The selected menu rows use the resolved system color pair and retain focus, selection and keyboard behavior.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46186818645)

```sh
python3 -E -B push/hosted.py --verify push --config-sha ac907469915766dfb78fbf6ea35d5730842c4b4244a15ec06403a0e1a3a9e50c --manifest-sha 88e8216e0642d091e2b4e8970e233189e87698065571d81042c4783dd1f201d5
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46186825869)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 1482939fe3352129bcf7ed3b0e0f01ffd762f15f78e96f8a753e8aba6cd8a9df --manifest-sha 8680f4a4cff8e3b35d2010647f89f767cf96752ea10328307e5f1e3a933c8ae5
```
