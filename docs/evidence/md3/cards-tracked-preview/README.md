# Cards preview with rounded artwork and press ripple

The current source is `5687f87e69c03c8bf7bc7f71de6fc62abba57428`.
The source of the native and Web Gallery captures is
`bdcedc003236bdf2c0f2564e6ad717905dd4bd11`. The only source difference
is one renderer test. Both native binaries, the E2E runner and all four
Web Gallery files match byte for byte across the two builds.

- The current repository check passed 1,708 Rust tests, format, Clippy,
  provenance, and three Wasm checks.
- The native Gallery ran twice in wide light and twice in compact dark
  right to left at 200% text. Page.screenshot, CLI and MCP captures match.
  They show the rounded artwork and the independent, press and toggle
  actions. The window monitor observed no visible windows.
- Chrome WebGPU passed 427 ordered Material steps and 36,179 checks.
  Independent readers checked the actual screenshots for Card ripple
  spread, reduced motion, rounded clipping, hover and press paint, and
  keyboard focus. They also checked the named Chrome accessibility nodes.
- The current Metal run passed 21 offscreen tests. The renderer fixture
  verifies the full frame with radius zero and the retained content and
  clipped corner with a 24 dp radius. The 8-bit intermediate can round
  translucent RGB by one value. Alpha must match exactly.

The earlier logs record the registry expectation failure and the strict
pixel comparison failure. The pixel difference covers 238 pixels inside
one translucent test rectangle. The successful Metal run preserves the
rendering and checks both edge geometries.

This package is local preview evidence for the future release candidate.
Use Python 3 with Pillow for the screenshot readers.

```sh
shasum -a 256 -c SHA256SUMS
python3 browser/tools/verify_card_ripple.py browser/captures
python3 native/tools/verify_q111_capture.py native/tools/config.json native/captures
```

The stock build recipe is in `build/build.sh`. The renderer matrix runs
with `sh scripts/check-gpu.sh` in a checkout of the current source.
