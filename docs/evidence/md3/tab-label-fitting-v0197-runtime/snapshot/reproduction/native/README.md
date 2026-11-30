# Tab label fitting native replay kit

This kit replays the Material Tabs fitting Gallery route through the native
headless host. It does not build or launch the Gallery during setup. The
source commit, tree, tracked file count, native manifest path and manifest hash
must be supplied explicitly. The checker verifies the source tree and exact
binary files listed in that manifest. It does not infer release pins.

The replay uses two profiles: 960 × 800 light, left-to-right, at 200% text,
and 320 × 960 dark, right-to-left, at 200% text. It opens section 0 by its semantic action,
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

When the candidate commit and native build are ready, provide every pin to the
config creator. The source must be clean and committed. The manifest must list
exactly `surface-material-gallery` and `surface-devtools` in its own directory.

```sh
python3 create-config.py --source /absolute/source \
  --source-commit FULL_COMMIT --source-tree FULL_TREE --source-files COUNT \
  --binary-manifest /absolute/native/SHA256SUMS \
  --binary-sha256 FULL_MANIFEST_SHA256 --out ./config.json
```

Then run:

```sh
./replay-native.sh check-source ./config.json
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
output. The manifest check verifies binary hashes. It does not prove the
binaries were built from the pinned source. Keep the build provenance record.
