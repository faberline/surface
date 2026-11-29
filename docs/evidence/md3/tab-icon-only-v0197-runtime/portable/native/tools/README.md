# q97 icon-only Tabs native replay kit

This kit replays the Material Gallery icon-only Tabs route through the native
headless host. It does not build the Gallery. After the q97 source candidate is
committed, copy `config-template.json` to `config.json` and fill its exact
source commit, tree, tracked file count, native binary manifest path, and
manifest SHA-256. The source must be clean. The manifest must list exactly
`surface-material-gallery` and `surface-devtools`.

## Profiles

- `wide-light`: 960 × 800, light theme, LTR, 100% text, fixed tabs.
- `compact-dark-rtl-200`: 320 × 960, dark theme, RTL, 200% text, scrollable tabs.

Each profile runs twice. Keyboard Tab opens the Material section and the icon
Tabs route. Further Tab and Arrow key actions focus named tabs. Enter selects
Activity. The replay checks the Chinese tablist and tab names, both panel links,
empty visible-label nodes, 24 dp icons, 48 dp targets, the disabled Lock tab,
skipping Lock during arrow navigation, selected state, and the active Activity
panel. The compact profile also checks mirrored physical order.

Each screenshot must match byte-for-byte across the Gallery's `Page.screenshot`
method, its CLI, and its MCP tool. Repeats must also match. The kit records a
keyboard event transcript and a redacted Gallery log for each run. It samples
CoreGraphics for visible Gallery windows. A passing run needs zero visible
windows and reaped Gallery processes.

## Run after native inputs are ready

Copy and complete the config, then run:

```sh
./replay-native.sh check-source ./config.json
./replay-native.sh check-inputs ./config.json
./replay-native.sh run ./config.json /tmp/surface-md3-v0197-tabs-run-01
```

The output directory must be new. To verify a live run:

```sh
EVIDENCE_SHA=$(shasum -a 256 /tmp/surface-md3-v0197-tabs-run-01/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify ./config.json /tmp/surface-md3-v0197-tabs-run-01 "$EVIDENCE_SHA"
```

To verify an archived evidence folder without opening the original source or
binary paths:

```sh
EVIDENCE_SHA=$(shasum -a 256 /path/to/archive/run/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify-archive /path/to/archive/config.json /path/to/archive/run "$EVIDENCE_SHA"
```

Archive verification checks the config seal, report pins, exact relative file
inventory, all PNG and log checksums, transport receipts, and repeat equality.
The archive step must verify the reconstructed source bundle and native binary
manifest SHA separately. `SHA256SUMS` records every PNG, event transcript,
Gallery log, and report.

This kit does not prove browser WebGPU behavior or spoken VoiceOver output.
Native keyboard actions use real Tab, Arrow, and Enter events through the
Gallery's local DevTools transport.
