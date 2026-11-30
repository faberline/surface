# q100 native typography qualification

This kit reads the exact q100 candidate. It does not build or run it during setup.
It does not prove Browser behavior or font-face identity.

The source gate checks commit 7376bcf2ba3ca8b95f2697d1e156de41191dadc8,
tree 05cf479c301c2943817bfb1125cdd1f21af7d478, parent
39149874144ba4a739e14a611232ce99156addde, 737 files, and the exact
`../source.sha256` inventory with seal `0b6ce1ecc8058709e5104c176797406266c5cb9e63d299010ff6c7d03b6a92d6`:

    python3 -E -B /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/create-config.py --check-source

After the controller completes and checks the stock build, bind the source
and both native executable hashes:

    python3 -E -B /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/create-config.py \
      --bind-build \
      --build /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/build \
      --out /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/config.json
    sh /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/replay-native.sh check-inputs \
      /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/config.json

Run two fresh headless repeats. The runner selects section-3, opens
font-weight-demo-show, and checks focus on font-weight-demo-back.
It captures light 960 x 800 and dark 320 x 720. It records semantic and
layout receipts, zero-window samples, process cleanup, and original PNGs
from Page.screenshot, CLI, and MCP.

It counts pixels inside each measured specimen node. It uses the Browser
fixture's rounded raster crop and per-channel RGB tolerance of +/-8. It requires
the count order Regular 400 < Medium 500 < Bold 700. The independent reader
recomputes each count from the original PNG and checks all image hashes and
inventories.

Choose a new output directory for each run:

    sh /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/replay-native.sh run \
      /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/config.json \
      /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/run-01

The runner prints the evidence seal. Verify with that exact seal:

    EVIDENCE_SHA=PASTE_THE_PRINTED_SHA256SUMS_DIGEST
    sh /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/replay-native.sh verify \
      /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/config.json \
      /tmp/surface-md3-recovery/q100-on-q99-merged-main-runtime/native-reader/run-01 \
      "$EVIDENCE_SHA"

Use the copied config.json and same evidence seal for verify-archive.
The archive reader checks the sealed source and build manifests, live receipts,
semantic and layout data, foreground counts, PNGs, window samples, and repeat
parity. It does not launch the Gallery.
