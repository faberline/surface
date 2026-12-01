# Material 3 Extended FAB v0.1.102 main hosted evidence

This archive contains original GitHub Actions logs, run metadata, selected raw reports and PNGs.
It does not contain the original artifact ZIP. Its GitHub SHA-256 digest and size are in each receipt.
Each selected packet was checked against its complete source SHA256SUMS before staging.

- [main-push attempt 1](https://github.com/faberline/surface/actions/runs/46655402912) checked `154a6a7ec7f2c6431c295b3e1e1819674053c47b`. Original artifact SHA-256: `49b7f2d7a0d85151873c2341c146b6d70ea3e41b0e948caa8afd9a7e07a17241`.

Replay the Cards, Tabs, typography, Extended FAB motion, ripple, and forced-color readers from this folder. Python 3 and Pillow are required.

```sh
shasum -a 256 -c SHA256SUMS
shasum -a 256 -c verification/reader.sha256
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_family.py --config verification/full-config.json --config-sha256 47bb682c9710b4acac222b0272e184d1010760801aaa274ddbf0dbe82245d7e2 --artifacts main-push/selected-artifacts --output main-push/reader-replay-check.json
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_extended_fab_motion.py main-push/selected-artifacts
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_extended_fab_ripple.py main-push/selected-artifacts
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_forced_readback.py main-push/selected-artifacts main-push/forced-replay.json
```

The replay receipts inside each phase folder were produced from the staged raw files.
