# Material Divider composition verification

The source push checked `bfdc86bb7bdc1b8d68d230f3a40ee7105bf9ed8a`.
The pull request checked `4dde37ca623696c521740c19b6008a881a548362`.
Both contain the reviewed tree `efdd0133b8b0a055bf0e7e422620bf72c9d83602`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original Divider PNGs.
The dividers preserve List and dialog semantics, keyboard focus, and pixel geometry across themes.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46191680313)

```sh
python3 -E -B push/hosted.py --verify push --config-sha 8075cb7832f5c3c068a125d36a68de8f9e80ab478beb9892b16d895ef015c2f9 --manifest-sha 4d402706cd82ccb1e6d461be7ed787da6241dc807fd33c8ef059a15f5dcaa7f8
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46191685704)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha aaec1776147e4d804a90649ec8d78a0b3561f7ae55418c025ce0ceedb1f7ce0a --manifest-sha 2382505b16b483ccee2a2350b44965d8998d2ae9f149471a1ac21e557882ef41
```
