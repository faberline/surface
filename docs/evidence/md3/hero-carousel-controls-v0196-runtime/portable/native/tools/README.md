# q96 Hero Carousel native replay kit

This kit replays the Material Gallery Hero Carousel route through the native
headless host. It does not build the Gallery. The controller must first bind
`config.json` to the exact committed candidate source and native binary
manifest.

The source path is the q96 integrated checkout. The source commit, tree, and
tracked file count are deliberate placeholders. Fill them only after the
candidate is committed and clean. Do not use a dirty source tree. The binary
manifest must list exactly `surface-material-gallery` and `surface-devtools`.

## Profiles

- `wide-light`: 960 × 800, light theme, LTR, 100% text, HeroStart.
- `compact-dark-rtl-200`: 320 × 960, dark theme, RTL, 200% text, HeroCenter.

Each profile runs twice. Route setup activates the Actions section through
the native semantic transport. Then the replay uses Tab and Enter to open
the Carousel and operate it. It checks both disabled endpoints, named control focus,
focus transfer, one-item movement, no card activation, and physical control
order. Each retained PNG must match byte-for-byte across Page.screenshot,
CLI, and MCP. The two repeats must also produce identical PNG bytes.

The run stores one event transcript and one redacted Gallery process log for
each profile and repeat. It samples CoreGraphics for visible windows while
the Gallery runs. A successful report requires zero visible windows and
reaped Gallery processes.

## Run after the controller starts native verification

Copy this template to a new `config.json` in this directory. Fill in the
committed source pins and the completed native binary manifest path and
SHA-256. Then run:

```sh
./replay-native.sh check-source ./config.json
./replay-native.sh check-inputs ./config.json
./replay-native.sh run ./config.json /tmp/surface-md3-v0196-hero-carousel-run-01
```

The run output path must not exist. Seal the completed output with:

```sh
shasum -a 256 /tmp/surface-md3-v0196-hero-carousel-run-01/SHA256SUMS
EVIDENCE_SHA=$(shasum -a 256 /tmp/surface-md3-v0196-hero-carousel-run-01/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify ./config.json /tmp/surface-md3-v0196-hero-carousel-run-01 "$EVIDENCE_SHA"
```

`verify` checks the live source and binary inputs again. After an evidence
archive has moved to another machine, use the archived `config.json` and run:

```sh
EVIDENCE_SHA=$(shasum -a 256 /path/to/archive/run/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify-archive /path/to/archive/config.json /path/to/archive/run "$EVIDENCE_SHA"
```

`verify-archive` checks the config seal, report pins, exact relative file
inventory, PNG checksums, transport receipts, and repeat equality. It does
not open the original source path or native binary paths. The archive stage
must verify its reconstructed source bundle and the native binary manifest
SHA-256 separately. `SHA256SUMS` inside each run lists every screenshot,
Gallery log, replay transcript, and report file.

The kit does not prove browser WebGPU behavior, physical pointer/touch input,
or spoken VoiceOver output. The native route uses real Tab and Enter key
actions through the Gallery's local DevTools transport.
