# q107 R3 Extended FAB ripple evidence helper

This helper stages evidence only after the exact q107 R3 source, build, native
replays, and guarded stock Browser replay pass. It does not run a build or launch
an app. It verifies the accepted q106 package with its portable reader. The q107
archive stores only q106's source manifest and index pointer, not its full archive.

Use Python 3.12 with Pillow 12.3.0. Keep all helper inputs and package outputs
under `/tmp`.

```sh
python3.12 -E -B extended_fab_evidence.py stage \
  --task-root /tmp/surface-md3-v01107-extended-fab-ripple.KP0FwOXr \
  --revision r3 --controller-revision r3 \
  --q106-package /tmp/surface-md3-v01106-card-portable.dCJGDkdZ/package-r4 \
  --q106-package-sha256 e90c2ddb9926e67577b67a7b1b929993bb7bd4a3bcc60fd48437d3a8dedbbb17 \
  --q106-evidence-url https://github.com/faberline/surface/tree/3cab95486ceeee764e0763f1f25351149e170665/docs/evidence/md3/card-ripple-v01106-runtime \
  --browser-config /tmp/surface-md3-v01107-browser-ripple.PJmO6UhQ/config-r3.json \
  --browser-run /tmp/surface-md3-v01107-browser-ripple.PJmO6UhQ/run-r3 \
  --native-run /tmp/surface-md3-v01107-extended-fab-native.GS1TMCGU/run-r3 \
  --original-run /tmp/surface-md3-v01107-browser-ripple.PJmO6UhQ/run-r3 \
  --out /tmp/surface-md3-v01107-extended-fab-portable-r3-fixed-rm5oamr8/package-r3-final
```

Read a saved package without its original source tree or build binaries:

```sh
python3.12 -E -B extended_fab_evidence.py verify --out /tmp/surface-md3-v01107-extended-fab-portable-r3-fixed-rm5oamr8/package-r3-final --seal <package-SHA256SUMS-sha256>
```

Readback checks the exact 422-step stock run, the inherited Card proof, the M423
Extended FAB report, six original ripple PNGs, actual native capture receipts,
source replay, focused tests, stock build receipts and both original Metal logs.
The native replay records 18 capture poses per run and proves transport equality
in each report. It stores the canonical PNG only. The q106 base is a sealed
source/index pointer plus the helper's recursive readback result.
