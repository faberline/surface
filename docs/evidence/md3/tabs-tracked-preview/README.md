# Tabs preview with rendered letter spacing

Source `cf0c9a4c1dbbf29bda0ab4683a705f55bec99935`.
Tree `845fc7f55c0dee5b9f8fa3c5df0f77e242b6b432`.
The native binaries and Web Gallery used for the captures were built from this source.
The branch is a preview for the release candidate.

- The repository check passed with 1,697 Rust tests, formatting, Clippy,
  provenance checks, and three Wasm checks. The 22 ignored GPU tests did
  not run in that check.
- The native Gallery ran in two profiles and two repeats without windows.
  Page.screenshot, CLI and MCP yielded identical captures. The selected
  Activity label grew from 56 dp to 57 dp in both profiles.
- A separate native Runtime fixture on the same tracked source exercised
  pointer selection and disabled-tab rejection in Increased contrast.
  Its independent PNG readback measured 13.25:1 in wide light and 16.33:1
  in compact dark. The fixture uses direct Metal capture and injected
  Runtime input. Its replay instructions are in `native/runtime-fixture`.
- Chrome WebGPU passed 423 ordered Material steps and 35,975 checks.
  Independent readback verified the actual clipped-tab links and focus reveal,
  both increased-contrast scenes, and the typing and selection specimens
  in M441 and M442. At double text size the two Tabs label widths grew
  from 56 to 57 dp and from 168 to 169 dp. Their original PNG ink spans
  grew by one and two device pixels respectively.

The prior [Tabs preview](https://github.com/faberline/surface/tree/fbebe7c666277cf2807820058ced0dcc25ad9f6e/docs/evidence/md3/tabs-completion-preview)
has the captures before the tracked text renderer. Use its
`browser/captures` and `native/stock/captures` as the baseline.

From this directory, verify the original hashes and rerun the pixel readers.
Use Python 3 with Pillow for the pixel readers.

```sh
shasum -a 256 -c SHA256SUMS
python3 browser/tools/verify_pixels.py browser/captures
python3 browser/tools/verify_clipped_tabs.py browser/captures
python3 browser/tools/verify-tracked-labels.py "$BASELINE/browser/captures" browser/captures
python3 native/verify-native-label.py "$BASELINE/native/stock/captures" native/captures
python3 native/runtime-fixture/verify.py
```

The stock build recipe is in `build/build.sh`. The browser and native
receipts include the exact run inputs used for these captures.
