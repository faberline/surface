# Tabs v0.1.100 updated local browser replay

The corrected test runner came from commit 672c0c54dd4e001ed28072a0df7541bfb079da88, tree 12145dbb3f686b9a26fd8946d7c4fdbe5b2f1e6d. It enters the Primary tab list through the adjacent Activation control and Tab before checking the arrow key and contrast change. The 26 affected Rust tests, native check, and Gallery WebAssembly check passed. The four Web app outputs match the original tested bytes.

The guarded Chrome WebGPU run passed 423 ordered steps and 35,979 checks. It exercised M422 in light and dark and recorded zero visible windows. The independent reader checks raw pixels, the clipped-tab focus and relationship, typography and the original pre-tracking baseline.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/verification/readback.py --baseline browser/baseline browser/captures
```

The exact build and build checks are in build/build.sh. The browser command and input hashes are in browser/invocation.json. The launch scripts in browser/launch-tools use the same stock assets after source verification.

- [Native and original stock application evidence](https://github.com/faberline/surface/tree/24bb6735d846675b7f7f17d3d6511e17c6e3627c/docs/evidence/md3/tabs-v01100-local)
- [Original GitHub PR failure](https://github.com/faberline/surface/tree/5ebe7a4a9c2628f6d1f5f3f6a7eae52db5e24199/docs/evidence/md3/tabs-v01100-original-failure)
