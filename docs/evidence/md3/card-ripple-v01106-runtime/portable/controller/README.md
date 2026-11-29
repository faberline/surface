# q106 Card press-ripple evidence helper

This helper stages evidence only after the exact q106 source, native build,
headless native replay, and guarded stock Browser replay pass. It does not run
builds or launch an app. The q105 package is checked by its own portable reader.
The archive stores the q105 source manifest and immutable index pointer. It does
not copy the q105 evidence archive. It checks package seal
`378e36f05f5e832aad072f94ccb1ec2a77484ddf98076559b6afc43616fb837c` and the immutable runtime URL supplied below.

Use Python 3.12 with Pillow 12.3.0. All helper inputs and package outputs must
stay under `/tmp`.

```sh
python3 -E -B card_evidence.py stage \
  --task-root /tmp/surface-md3-v01106-card-ripple.2b9g8Wci \
  --revision r4 \
  --q105-package /tmp/accepted-q105-package \
  --q105-package-sha256 378e36f05f5e832aad072f94ccb1ec2a77484ddf98076559b6afc43616fb837c \
  --q105-evidence-url https://github.com/faberline/surface/tree/b35eec9144f6fd14282a129f6c793c059cdbf21c/docs/evidence/md3/tabs-offscreen-v01105-runtime \
  --browser-config /tmp/surface-md3-v01106-browser.ecjpYbAj/config-r4.json \
  --native-config /tmp/surface-md3-v01106-card-ripple.2b9g8Wci/native-config-r4.json \
  --browser-run /tmp/surface-md3-v01106-browser.ecjpYbAj/run-r4 \
  --native-run /tmp/surface-md3-v01106-card-native.hgDZ8o5U/run-r4 \
  --original-run /tmp/surface-md3-v01106-browser.ecjpYbAj/run-r4 \
  --out /tmp/surface-md3-v01106-card-evidence-package
```

Read an archived package without its original source or executables:

```sh
python3 -E -B card_evidence.py verify --out /tmp/q106-package --seal <SHA256SUMS-sha256>
```

The stock Browser reader checks the exact 421-step run and independently reads
the six original PNGs and typed Card-ripple report. The native kit records two
independent launches per repeat: seven capture poses each, with CLI, Page and
MCP PNG parity, zero visible windows, focus, and process cleanup. The helper
checks both repeats and keeps all source logs and original images.
