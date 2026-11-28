# Vertical command menu candidate verification

The source push checked `50340ea6a3eac988f6c2b0833cbcf3ce8e82f845`.
The pull request checked `ec98bfb7f7323fd04a235cfbe7bdcb37171918d6`.
Both contain the reviewed tree `a47ceb4426cd8bc6eb02f1792748fdced9524793`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and three original menu PNGs.
The disabled row rejects trusted Enter and Space while it has focus.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46174087974)

```sh
python3 -E -B push/hosted.py --verify push --config-sha 28eb6e2fa892b0c25dff4dd2e5e9333cda426b708483db8283af755551a9fcba --manifest-sha 0b970e261cdf153afd416d8c58d417230d621893a02b1e63d4cb283c113d05e8
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46174094890)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 643f0f00772c5407dfc8bba29471724fefff9be6974c6252a2bf328320b1ef40 --manifest-sha 5df7fc730773199e845e18d08d47d3b94b477dc20e9bbc2b7ca368a87e7bb5d2
```
