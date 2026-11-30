# Surface v0.1.95 icon-only Tabs runtime evidence

Source commit 54ba3014c7d43030665f4b5f11ccc0e9a225bf96 has tree 0e147d08a8524d49f88f89df0582ad1bb283a46b and sole parent 226323bf4423a2995cd18c113b8d6a9d0200c082, the actual squash from PR #277.

The stock Rust, Wasm, and Metal logs are in the package. In four headless native runs, the Gallery exercised fixed light and scrollable dark right-to-left tabs. The three screenshot transports produced matching results. The Chrome WebGPU run passed 413 ordered Material steps and 34981 checks. M413 and M414 cover named icon-only tabs, controlled selection, keyboard focus and the original PNG pixels.

The archive contains the exact source, source commit object, build receipts, raw Browser and native reports, and replay tools. Check the original pixels and pins with `python3 -B portable/verify-package.py --verify-package portable 7bdcf8e0be84416834e53d3c35b3b58b24225caf92274686d987d5b043022229`. Python requires Pillow.

The portable manifest SHA-256 is 7bdcf8e0be84416834e53d3c35b3b58b24225caf92274686d987d5b043022229. The archive records this batch for issue #44.
