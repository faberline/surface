# App bar Badge native replay kit

This kit replays the recovered App bar Badge Gallery route through the native
headless host. It does not build the Gallery or launch an app during setup.
The replay checks the exact source commit, source tree, tracked file count,
binary manifest path and hash, and both executable hashes supplied in that
manifest. It does not infer release pins.

## Replay scope

The route is opened by selecting the Actions section through the native
semantic action. The replay then uses real Tab and Enter actions to open the
App bar Badge route and acknowledge both actions.

The two profiles are:

- `wide-light`: 960 × 800, light, left-to-right, 100% text.
- `compact-dark-rtl-200`: 320 × 960, dark, right-to-left, 200% text.

The replay checks localized owner names, the `999+` count and the separate
6 dp dot, 24 dp icons, 48 dp targets, mirrored app bar placement, focus after
each acknowledgement, and independent owner state. It captures the initial,
Inbox-cleared and both-cleared states. Each state is saved from `Page.screenshot`,
CLI and MCP, and all three PNG files must match byte-for-byte. Both exact
repeats must also match. CoreGraphics must report zero visible windows while
each Gallery process runs.

The event transcript records each semantic, Tab and Enter action. Gallery
stdout and stderr are stored only after sensitive values and local paths are
redacted. The original process log stays in a private temporary directory and
is removed when the process ends.

## Bind the release candidate

Create the config only after the source candidate and native build are ready.
Supply every pin explicitly. The source must be clean and committed. The
manifest must list exactly `surface-material-gallery` and `surface-devtools`.
Both binaries must be in the manifest directory.

Before replay, run:

```sh
python3 create-config.py --source /absolute/source \
  --source-commit FULL_COMMIT --source-tree FULL_TREE --source-files COUNT \
  --binary-manifest /absolute/native/SHA256SUMS \
  --binary-sha256 FULL_MANIFEST_SHA256 --out ./config.json
./replay-native.sh check-source ./config.json
./replay-native.sh check-inputs ./config.json
```

Choose a new output directory for the run:

```sh
./replay-native.sh run ./config.json /tmp/surface-md3-v0198-appbar-badge-run-01
```

The run seals every screenshot, event transcript, redacted Gallery log, and
report file in `SHA256SUMS`. Verify it with:

```sh
EVIDENCE_SHA=$(shasum -a 256 /tmp/surface-md3-v0198-appbar-badge-run-01/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify ./config.json /tmp/surface-md3-v0198-appbar-badge-run-01 "$EVIDENCE_SHA"
```

For an archived receipt, use the archived `config.json` and the same verifier:

```sh
EVIDENCE_SHA=$(shasum -a 256 /path/to/archive/run/SHA256SUMS | awk '{print $1}')
./replay-native.sh verify-archive /path/to/archive/config.json /path/to/archive/run "$EVIDENCE_SHA"
```

`verify-archive` needs no original source or binary paths. It checks the sealed
relative inventory, report pins, image checksums, transport parity and repeat
equality. The archive process must separately verify the reconstructed source
bundle and native binary manifest SHA-256.

This kit does not prove Browser or WebGPU behavior, spoken VoiceOver output,
or native pointer and touch input. It does not prove the native binaries were
built from the pinned source. Keep the build record with the release evidence.
