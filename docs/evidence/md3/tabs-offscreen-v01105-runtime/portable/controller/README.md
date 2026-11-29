# q105 Tabs accessibility evidence kit

This kit stages and checks evidence only after the exact q105 build and both
runtime replays pass. It does not build or launch the Gallery. It does not
change a Surface checkout.

## Source pins

- q105: `2937b0030d191330b88fbbf44952d74244e53193`, tree
  `4bc1dc327af4b8e3a6e7d124f519ec08586c0b23`.
- q105 source index: 726 files, SHA-256
  `1d4f52a28e1f08dcc373f84d6892af9622beb3ae449eef6b8e9886d978271dfc`.
- Accepted base q104: `851f454964026717000511489b2bc451f2026937`, tree
  `1d41341c96ec60eb2cbc9f21f5f1e02dc287894b`.
- q104 source index: 725 files, SHA-256
  `7c619048d378c5a54459d7e79475f314c3d34d22ee8ea6698ed54712beb7091b`.

The package stores the q104 source index, its verified package index and an
immutable evidence URL. It does not copy the large q104 archive. The q105 Git
bundle contains both source trees. Offline readback checks every source file,
then applies the q105 patch to q104 and checks the exact q105 tree.

The accepted q104 package input is
`/tmp/surface-md3-v01104-checkbox-proof.rIVXpzmn/package-r7`, sealed by
`ebf03994ae0cda9d0ceee662b02b38aef245da566d1fb9db08531090c3028560`.
Its immutable runtime proof is
`https://github.com/faberline/surface/tree/dad4ff5f618af6498a399b24259922a912a4ffa7/docs/evidence/md3/checkbox-errors-v01104-runtime`.
Its coverage proof is
`https://github.com/faberline/surface/tree/cb139ac7f0d0298a4b3046770354b71778bb495f/docs/evidence/md3/checkbox-errors-v01104-coverage`.

## Acceptance inputs

Stage waits for all of these inputs:

- The exact clean q105 source and 726-file index.
- The q104 package and its seal, with its recursive verifier passing.
- The exact stock build marker, source before/after receipts, E2E and native
  binary manifests, workspace check log, six focused Tabs tests, three Wasm
  checks and 18 Metal tests.
- The full 419-step stock Browser receipt, the original guarded process and
  window records, all original Browser reports and screenshots, and the M415 /
  M416 focus, clipping, panel relation and disabled proxy readback.
- Two native profiles, each replayed twice, with 24 original Page, CLI and MCP
  captures and zero visible windows.

Compiled binaries are omitted from the portable archive. Their exact manifests
and the completed build record remain. Browser AX metadata proves the browser
accessibility projection. The package does not claim spoken VoiceOver output.

## Stage after acceptance

Use the absolute Python path and a new package path. The browser and native
configs, run paths, and final q104 evidence URL must come from the accepted
q105 run. The package is created only after all readers pass.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B tabs_ax_evidence.py stage \
  --task-root /tmp/surface-md3-v01105-tabs-ax.qvfAVUPb \
  --revision r7 \
  --q104-package /tmp/surface-md3-v01104-checkbox-proof.rIVXpzmn/package-r7 \
  --q104-package-sha256 ebf03994ae0cda9d0ceee662b02b38aef245da566d1fb9db08531090c3028560 \
  --q104-evidence-url https://github.com/faberline/surface/tree/dad4ff5f618af6498a399b24259922a912a4ffa7/docs/evidence/md3/checkbox-errors-v01104-runtime \
  --browser-config <accepted-browser-config> \
  --browser-config-sha256 <accepted-browser-config-sha256> \
  --browser-run <accepted-browser-run> \
  --native-config <accepted-native-config> \
  --native-config-sha256 <accepted-native-config-sha256> \
  --native-run <accepted-native-run> \
  --out /tmp/surface-md3-v01105-tabs-ax-portable.<unique>/package
```

Offline readback uses the package index hash:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B tabs_ax_evidence.py verify \
  --out /tmp/surface-md3-v01105-tabs-ax-portable.<unique>/package \
  --seal <package-SHA256SUMS-sha256>
```

Current kit verification is static only. It has not staged or accepted q105
runtime evidence.
