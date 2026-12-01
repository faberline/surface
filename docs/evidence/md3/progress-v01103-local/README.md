# Progress Indicators v0.1.103 local preview

The exact source is 5bb98fb15a6b3ea7a540da5eb2f35d97949a8aa8, with tree fdb24a7103bcf169ac85380bd3ac69ae8b3d271d. This preview uses provisional family bases. Release qualification still depends on their separate merges and releases.

The workspace passed 1,719 Rust tests, provenance, format, Clippy and three WebAssembly checks. Apple Metal ran 23 additional offscreen renderer, cache and text-selection tests. The manual clipboard test did not run.

Chrome WebGPU passed 435 Material steps and 36,658 checks. M41–M44 exercise default shapes, value changes, motion and compact layout. M425–M430 verify custom active and track colors, fixed and adjustable widths and known and unknown modes. The independent Chrome reader finds 1,325 track-colored pixels in the explicit flat unknown sample and zero in its default-track counterpart. Both have the same 211 active pixels.

The stock native Gallery verified light and compact dark RTL at 200 percent. Page.screenshot, CLI and MCP produced matching PNGs. The independent reader checked 12 semantic nodes and the painted samples. A separate direct Runtime Metal probe sampled both themes at 0 and 900 ms. The default track remains transparent and the explicit track rotates. Reduced motion holds the same frame. The direct probe observed zero visible windows in 64 samples.

## Check the local evidence

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/tools/readback.py browser/captures
python3 -B native/direct/verify.py
```

The readers use Python 3 and Pillow. The build and replay recipes are in build and the original Chrome input hashes are in browser/invocation.json. The source is sealed in build/source.sha256. The stock and direct Native routines are in native. Recreate the scratch paths or update their local paths and confirm their hashes for a new run. The corrected circular fallback follows the [pinned AndroidX implementation](https://android.googlesource.com/platform/frameworks/support/+/0abc125fc7a12e92321007f6a0bc859fad405495/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/ProgressIndicator.kt#632).
