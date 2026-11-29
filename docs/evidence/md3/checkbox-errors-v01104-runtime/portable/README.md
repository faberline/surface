# q104 Checkbox Error portable evidence

This helper only reads completed receipts. It does not build, start the app, or
write to the Surface checkout. It refuses to create a package until every
source, build, native, and stock Browser check passes.

Pinned source:

- q104: `851f454964026717000511489b2bc451f2026937`, tree
  `1d41341c96ec60eb2cbc9f21f5f1e02dc287894b`.
- Accepted q103 parent: `616b4f9b330ce436a2c687d8e4775ad443f1337a`, tree
  `1180c5c0aa50b50b2f6e127bcff49c7e9823826c`.
- Pinned integration commit between them: `f3607433f7c82dfbbf2eaeb5ae0280c08ab99e30`, tree
  `264736988ab5ea1aa171e25011c45e93782c3455`.
- q104 source manifest: 725 files,
  `7c619048d378c5a54459d7e79475f314c3d34d22ee8ea6698ed54712beb7091b`.
- Accepted q103 proof package seal:
  `43ce6cbc7965618f1d81100fb08eaaefcd4749bee0d6a4036737da21f7a81129`.
- Controller manifest:
  `f4f54e163cb384a8aaba49b700ce349c7cc90389d7b2ce27788a0b4ff01830eb`.

The archive includes the full accepted q103 proof package. It also includes a
q104 Git bundle and forward patch. Offline readback checks the integration
commit ancestry and that the patch from q103 recreates the exact q104 tree.

The expected accepted receipts are the two focused Checkbox tests, three
workspace Wasm checks, 18 named Metal tests, two native profiles repeated in
four fresh processes, eight capture poses, 24 original capture files across
Page.screenshot, CLI and MCP, and 12 zero-window samples. The package also
keeps the original stock Browser receipt `verified-checkbox-errors-stock.json`.
The Browser receipt must contain 419 ordered Material steps, M1–M420 except
M23, and the M419/M420 Checkbox Error proof. Its typed reader checks the three
variants and reads the original PNG pixels again. The native evidence checks
headless pixels and sampled windows. These receipts do not prove spoken
VoiceOver or a system contrast preference.

Use Python 3.12 and Pillow 12.3.0. Do not stage until the controller confirms
that exact runtime acceptance is complete. Then use the final config hashes
and run paths from the accepted q104 session:

```sh
python3 -E -B checkbox_evidence.py stage \
  --source-root /tmp/surface-md3-v01104-checkbox-errors.O3Xv7kQQ \
  --q103-package /tmp/surface-md3-q103-medium-proof.Ks5ZNIyf/package-r6 \
  --native-config <accepted-native-config> \
  --native-config-sha256 <accepted-native-config-sha256> \
  --browser-config <accepted-browser-config> \
  --browser-config-sha256 <accepted-browser-config-sha256> \
  --native-run <accepted-native-run> \
  --browser-run <accepted-browser-run> \
  --out /tmp/surface-md3-v01104-checkbox-proof.<batch>/package-r6
```

Offline package readback:

```sh
python3 -E -B checkbox_evidence.py verify \
  --out /tmp/surface-md3-v01104-checkbox-proof.<batch>/package-r6 \
  --seal <package-SHA256SUMS-sha256>
```

Before acceptance, only static syntax and CLI help checks are appropriate.
