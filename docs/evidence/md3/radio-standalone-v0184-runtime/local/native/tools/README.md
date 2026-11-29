# Standalone v0.1.84 Radio native replay kit

This is a copy of the accepted q100 native Radio replay tools. The source-only
check passed for commit d24f4513875bcd4d90c64b18e2f0ffd6763edf5b, tree
c0561a2c520ffaeafe04ea7c9bdabcc3613e8712, with all 717 tracked files in the
manifest. This does not prove that the new source built or ran.

After the exact candidate build is complete, copy `config-source.json` to a new
config. Set `binary_manifest` to the native SHA256SUMS file for that build and
`binary_sha256` to its actual SHA-256. That manifest must list exactly
`surface-material-gallery` and `surface-devtools`. If the source changes, bind
the new reviewed commit, tree and complete source manifest before using it.
Compute the SHA-256 of the new config and run these commands only after the
controller reserves the native app lane:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-radio-v0184-native.zhsQsuZG/radio_native.py --check-inputs --config <config.json> --config-sha256 <config-sha256>
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-radio-v0184-native.zhsQsuZG/radio_native.py --run --config <config.json> --config-sha256 <config-sha256> --out /tmp/radio-v0184-native-run
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-radio-v0184-native.zhsQsuZG/radio_native.py --verify /tmp/radio-v0184-native-run --config <config.json> --config-sha256 <config-sha256> --evidence-sha256 <sha256-of-run-SHA256SUMS>
```

The planned run has two independent repeats in wide light, wide dark,
320 dp dark RTL at 200% text, and a wide generic forced-colors preview. It
checks names, group and selection semantics, 48 dp targets, disabled actions,
keyboard movement and selection, and actual selected-dot pixels. Twelve capture
poses save three matching original PNG files each, one per Page.screenshot,
CLI and MCP. It samples visible windows owned by each Gallery process and
checks the eight Gallery processes were reaped. The verifier checks source and
binary pins before and after the run, and seals the original files.

The native forced-colors preview uses a generic light palette and does not
supply a SelectedItem pair. This does not verify an actual macOS contrast
setting, physical input or spoken VoiceOver. Window checks sample the Gallery
process; they do not independently prove that all descendant processes exited.
