# Bottom Sheets local evidence

The preparation receipt and `build/source.sha256` pin the tested source.
`verification/build-desktop-stock.py` records the stock build and native/browser commands.
`verification/run-desktop-direct.sh` records the separate direct fixture commands.
These command scripts contain controller paths and need a fresh pinned checkout
and output paths before execution. Source-only hashes do not prove build provenance.

Replay saved pixel readers with Python and Pillow:

```sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/browser/readback.py browser/artifacts
python3 -B verification/verify-direct-motion.py --out direct --guard direct/guard.json --binary-sha256 BINARY_SHA256
```

Replay the sealed two-group offscreen Metal run with the exact source pins.
The command writes a fresh sibling receipt folder.
`gpu/` retains its raw log, capture, source pin, and inner checksum list.
`verification/gpu/` retains the shared runner and its window observer.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/trace-tools/run-surface-gpu.py --source /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/bottom-sheet-v01106-r2-actual --pin /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/receipts/bottom-sheet-v01106-r2-actual-preparation.json --manifest /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/receipts/bottom-sheet-v01106-r2-actual-source.sha256 --out /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/receipts/bottom-sheet-v01106-r2-actual-gpu-03-replay --target /private/tmp/cargo-target/surface-bottom-sheet-v01106-r2-actual
```

Use the binary SHA-256 recorded in `direct/guard.json`. Browser and direct
readers check saved pixels; they do not independently deliver input. The stock
native host uses reduced motion. The timed direct Metal capture is a separate
runtime path. Physical touch and spoken screen-reader output did not run.
