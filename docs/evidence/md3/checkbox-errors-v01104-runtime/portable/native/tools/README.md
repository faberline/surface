# q104 Checkbox Error native replay draft

This kit has not run the app. It accepts reviewed source and binary pins in a
config file. The example pins q104 source commit 47e2fc538179ec974b2a68ce9d1d6e6be4d82901,
tree fb3abea8333da52320e3fcebe35f7a53657dc2bc, and its 725-file manifest.
Update every source pin when testing a rebased candidate. Set the native binary
manifest and its SHA-256 only after the exact source build has completed.

The proposed run uses two independent processes each for wide light and 320 dp
dark RTL at 200%. It opens the error examples with Tab and Space. It checks the
three named and linked error states, 48 dp target and 18 dp art, focus, and a
Space change. It saves separate original CLI, Page.screenshot, and MCP PNG
bytes for each pose. Offline readback checks byte identity, matching repeats,
original pixel colors, sampled zero owned windows, and reaped children. Error
and On Error colors come from the live rendered node styles and mark contours.
They are not an independent proof of the system palette setting.

Copy config.example.json to a new config, update binary_manifest and
binary_sha256, and compute the config SHA-256. Then, after the controller has
finished the build and reserved the app lane:

```sh
python3 -B /tmp/surface-md3-v01104-native.7j1WRE2A/checkbox_native.py --check-inputs --config <config.json> --config-sha256 <config-sha256>
python3 -B /tmp/surface-md3-v01104-native.7j1WRE2A/checkbox_native.py --run --config <config.json> --config-sha256 <config-sha256> --out /tmp/q104-checkbox-native-run
python3 -B /tmp/surface-md3-v01104-native.7j1WRE2A/checkbox_native.py --verify /tmp/q104-checkbox-native-run --config <config.json> --config-sha256 <config-sha256> --evidence-sha256 <printed-seal>
```

The first real run must establish whether all three rows and help fit in the
compact viewport and whether native screenshots have exact solid color pixels.
If not, stop and review the fixture or probe; do not treat a skipped check as a
pass. These are DOM and headless pixel checks. They do not prove spoken
VoiceOver, physical input, or an actual OS contrast preference.
