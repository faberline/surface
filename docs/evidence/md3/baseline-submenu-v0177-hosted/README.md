# Baseline submenu candidate verification

The source push checked `49328d59f434ad33d92cf84925c7832be9092098`.
The pull request checked `06f87ad9281611ffb8a598aa15643cab4a484daf`.
Both contain the reviewed tree `957b77b0c35e535f9c8191277bfc20673d937c60`.

The original Linux workflows use SwiftShader for headless Chrome WebGPU.
The verifier checks Rust and WebAssembly results, the browser cases and original submenu PNGs.
The submenu tests verify keyboard, pointer, focus, and compact right-to-left placement.
The evidence keeps the verified ZIP download receipts and selected original contents.

Read back each package with Python 3.12 and Pillow.

[Original push workflow](https://github.com/faberline/surface/actions/runs/46182090735)

```sh
python3 -E -B push/hosted.py --verify push --config-sha e416a8bde0ebdb5c6d8180eca9c34cd596900e77d405e7dee59266557e80bd9f --manifest-sha 51ce5f89224d6289e100538fb0cbd85aba9c99e3956f7afb2d10762c26fd224c
```

[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46182096275)

```sh
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 353a5a1423b7b05fb3efe9d8d6905e81aeaea2fd7b412f3efa35ac0c24026a5f --manifest-sha bde6d0d81e59aa9caf7e6afa9eecdf9ebb0d12dd96ee888a32c4b6fe6f326b33
```
