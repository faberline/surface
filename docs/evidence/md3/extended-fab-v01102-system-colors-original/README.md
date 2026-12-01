# Material 3 Extended FAB v0.1.102 candidate hosted evidence

This archive contains original GitHub Actions logs, run metadata, selected raw reports and PNGs.
It does not contain the original artifact ZIP. Its GitHub SHA-256 digest and size are in each receipt.
Each selected packet was checked against its complete source SHA256SUMS before staging.

- [push attempt 1](https://github.com/faberline/surface/actions/runs/46647992503) checked `cf7680b9ffef07e49ce9089b0cd9f235dc465b54`. Original artifact SHA-256: `97072e7d3afca2edd8b5aed1307d5f7de141de0be1bebbef390e56ea9a29042c`.
- [pull-request attempt 1](https://github.com/faberline/surface/actions/runs/46647999510) checked `6d770a1be0c766d1fa511a932bc1e4025e803e1d`. Original artifact SHA-256: `fe4555614d9ce6397cb91c0ba71250b093d0bb51d1345534114c91b19217eb33`.

Replay the Cards, Tabs, typography, Extended FAB motion, ripple, and forced-color readers from this folder. Python 3 and Pillow are required.

```sh
shasum -a 256 -c SHA256SUMS
shasum -a 256 -c verification/reader.sha256
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_family.py --config verification/full-config.json --config-sha256 47bb682c9710b4acac222b0272e184d1010760801aaa274ddbf0dbe82245d7e2 --artifacts push/selected-artifacts --output push/reader-replay-check.json
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_extended_fab_motion.py push/selected-artifacts
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_extended_fab_ripple.py push/selected-artifacts
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_forced_readback.py push/selected-artifacts push/forced-replay.json
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_family.py --config verification/full-config.json --config-sha256 47bb682c9710b4acac222b0272e184d1010760801aaa274ddbf0dbe82245d7e2 --artifacts pull-request/selected-artifacts --output pull-request/reader-replay-check.json
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_extended_fab_motion.py pull-request/selected-artifacts
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_extended_fab_ripple.py pull-request/selected-artifacts
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B verification/verify_forced_readback.py pull-request/selected-artifacts pull-request/forced-replay.json
```

The replay receipts inside each phase folder were produced from the staged raw files.
