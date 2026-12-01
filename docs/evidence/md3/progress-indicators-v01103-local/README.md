# Material 3 Progress Indicators local evidence

The tested source is `44ac910557361b189e428c8962bd477521c0a9ca`. Its tree is `70a409d0fcca068dd07558b21a75f32aa1799c8b`
and its parent is the published v0.1.102 commit `154a6a7ec7f2c6431c295b3e1e1819674053c47b`.
See `receipts.json`, the build logs, and `build/source.sha256`.

The stock Gallery ran without a window on macOS. Its six captures cover 90
specimens in light and dark, wide and compact RTL at 200% text. The saved
Page.screenshot, CLI and MCP images have the same bytes for each profile.
The Browser used Chrome WebGPU. Its 437 Material steps passed
36,782 checks. The Browser also covers 320 × 480
scrolling, 260 dp reflow, accessibility ranges and Tab exclusion.

Separate direct Metal captures cover known wavy and all unknown motion
forms with normal and reduced motion. The long sweep measures the 8 dp
flat circular band away from its caps. The unequal-width fixture measures
the independent active and track widths in flat linear and circular forms.
The short Gallery fixture routes wheel input through the runtime. It measures
scroll offsets and visible PNG pixels at 320 × 480 and 260 × 480, dark RTL
at 200% text, in both known and unknown modes.
These fixtures use controlled elapsed times. They do not measure OS speech,
physical touch, or an operating system animation frame rate.

The raw logs retain the exact commands used. Build the tested commit with
`CARGO_BUILD_JOBS=2 cap sh scripts/check.sh`, the devtools Gallery and E2E
builds, then `cap cargo xtask web build material-gallery --no-compress`.
The native and browser input flags are in the recorded receipts and
`verification/progress-audit/run-actual.sh`. It records the controller's
local paths. Change those paths to your checkout, interpreter, SDK and
output before launching. Preserve the source and binary hashes for replay.

```sh
shasum -a 256 -c SHA256SUMS
for reader in verification/progress-audit/browser/readers/verify_progress_*.py
do
    python3 -B "$reader" browser/artifacts
done
python3 -B verification/progress-audit/read-matrix-thickness.py native /tmp/surface-progress-thickness-replay
python3 -B verification/progress-audit/direct-motion/verify.py --out metal/motion/captures --guard metal/motion/run-guard.json
python3 -B verification/progress-audit/direct-thick-unknown/verify.py --out metal/long-ring/captures --guard metal/long-ring/run-guard.json
python3 -B verification/progress-audit/direct-unequal/verify.py --out metal/unequal/captures --guard metal/unequal/run-guard.json
python3 -B verification/progress-audit/direct-short/verify.py --out metal/short/captures --guard metal/short/run-guard.json
```

The screenshot readers use Pillow. Check the raw reports for the limits
on each capture. The actual GitHub push, PR, and main runs have separate
evidence.
