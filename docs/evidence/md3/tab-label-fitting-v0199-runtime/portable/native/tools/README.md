# q99 Tab label fitting native replay kit

This kit replays the Material Tabs fitting Gallery route through the native
headless host. It does not build or launch the Gallery until the controller
starts verification. The source and binary pins are supplied later through
`pin-q99.py`.

The replay uses two profiles: 960 × 800 light at 100% text, and 320 × 960
dark, right-to-left at 200% text. It opens section 0 by its semantic action,
then uses real Tab and Enter actions to open the fitting route. It checks each
named tab target at 48 dp and each measured label box at no more than 81 dp.
It uses End and Enter to select the History tab, checks its named panel, and
checks that focus stays on History. It does not require every scrollable tab
to be visible before focus moves to it.

Each profile runs twice. Each initial and selected state is captured through
Page.screenshot, CLI, and MCP. The PNG files must match byte for byte. The
replay records zero visible windows, action transcripts, and redacted process
logs. The archive verifier checks only sealed relative files and does not need
the original source tree or native binaries. The archive process must verify
those source and binary pins separately.

When the candidate commit and native build are ready, use the product-side
pin script to write exact browser and native configs:

```sh
python3 /tmp/surface-md3-v0199-tab-labels.UbDVqihF/pin-q99.py <revision> \
  --output /tmp/surface-md3-v0199-tab-labels.UbDVqihF/pins-browser.json \
  --native-output /tmp/surface-md3-v0199-tab-labels-native.tWL6i3rh/config.json
```

Then run:

```sh
./replay-native.sh check-inputs ./config.json
./replay-native.sh run ./config.json /tmp/surface-md3-v0199-tab-labels-replay
EVIDENCE_SHA=$(shasum -a 256 /tmp/surface-md3-v0199-tab-labels-replay/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify ./config.json /tmp/surface-md3-v0199-tab-labels-replay "$EVIDENCE_SHA"
```

For an archived receipt, use its archived config and the same evidence folder:

```sh
EVIDENCE_SHA=$(shasum -a 256 /path/to/archive/run/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify-archive /path/to/archive/config.json /path/to/archive/run "$EVIDENCE_SHA"
```

This native kit does not prove Browser or WebGPU behavior, or spoken VoiceOver
output.
