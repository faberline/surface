# q100 evidence reproduction

Use the exact source and stock build at
`/tmp/surface-md3-recovery/q100-on-q99-merged-main` and
`/tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime`.

The input configs are already bound and checked:

```sh
python3 -E -B /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/browser/browser.py \
  --check-inputs \
  --config /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/browser/config.json \
  --config-sha256 594ec09aeb115d9a0cb7e5ced09e382e23243d80813b2002e473f4f1332e4643

sh /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/replay-native.sh \
  check-inputs /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/config.json
```

After the controller completes the Browser and Native runs, verify each
original result before packaging:

```sh
python3 -E -B /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/browser/browser.py \
  --verify \
  --config /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/browser/config.json \
  --config-sha256 594ec09aeb115d9a0cb7e5ced09e382e23243d80813b2002e473f4f1332e4643 \
  --out /tmp/surface-md3-recovery/q100-on-q99-merged-main-browser-run-01

sh /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/replay-native.sh \
  verify-archive \
  /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/config.json \
  <NATIVE_RUN_DIRECTORY> <NATIVE_EVIDENCE_SHA256SUMS_DIGEST>
```

Then create a fresh packet directory:

```sh
python3 -E -B /tmp/surface-md3-recovery/q100-merged-main-packet-tools/stage.py \
  --browser-run /tmp/surface-md3-recovery/q100-on-q99-merged-main-browser-run-01 \
  --native-run <NATIVE_RUN_DIRECTORY> \
  --native-evidence-sha256 <NATIVE_EVIDENCE_SHA256SUMS_DIGEST> \
  --out /tmp/surface-md3-recovery/q100-merged-main-packet-tools/snapshot

python3 -E -B /tmp/surface-md3-recovery/q100-merged-main-packet-tools/snapshot/verify.py \
  /tmp/surface-md3-recovery/q100-merged-main-packet-tools/snapshot <PRINTED_PACKET_SHA256SUMS_DIGEST>
```

The stage command rechecks source identity and all 737 source hashes, the
exact stock manifest, Browser config and full Browser receipt, original PNG
readbacks, Native config, and the complete sealed Native run. It copies the
Native evidence folder intact. It stores selected Browser reports and PNGs,
the Browser runner and window records, and the repository build logs. The
offline packet reader rechecks its seal and source commit object, Browser
pixel proofs, and Native archive proof. It does not run a browser, launch the
Gallery, or verify a GitHub archive.
