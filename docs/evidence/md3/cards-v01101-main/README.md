# Material 3 Cards v0.1.101 main hosted evidence

This archive contains original GitHub Actions logs, run metadata, selected raw reports and PNGs.
It does not contain the original artifact ZIP. Its GitHub SHA-256 digest and size are in each receipt.
Each selected packet was checked against its complete source SHA256SUMS before staging.

- [main-push attempt 1](https://github.com/faberline/surface/actions/runs/46610337342) checked `771148fb6fc797f83896b1c8654a71a86102ff69`. Original artifact SHA-256: `445ec47568de4d7d59e234ec2699d97ea9b25c319cf24caa3edb8acc3531c9d5`.

Replay the independent Card, Tabs and typography readers from this folder. Python 3 and Pillow are required.

```sh
shasum -a 256 -c SHA256SUMS
shasum -a 256 -c verification/reader.sha256
python3 -B verification/verify_family.py --config verification/full-config.json --config-sha256 5b492c77fc9c756b54530fa7ee03e85f644454ada8876d2433539738d2ec5cdb --artifacts main-push/selected-artifacts --output /tmp/cards-v01101-main-push-replay.json
```

The replay receipts inside each phase folder were produced from the staged raw files.
