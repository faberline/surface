# Material 3 Cards v0.1.101 candidate hosted evidence

This archive contains original GitHub Actions logs, run metadata, selected raw reports and PNGs.
It does not contain the original artifact ZIP. Its GitHub SHA-256 digest and size are in each receipt.
Each selected packet was checked against its complete source SHA256SUMS before staging.

- [push attempt 1](https://github.com/faberline/surface/actions/runs/46603331948) checked `7876e838c08a060147aa41fcf03abac2a9e1fad1`. Original artifact SHA-256: `3197cdf89f36b809444cfb48e9643179d0c6989e6b879e4baeda3563231b5343`.
- [pull-request attempt 1](https://github.com/faberline/surface/actions/runs/46603364459) checked `60a27d126a2cd4accd798efbef2907111da21f35`. Original artifact SHA-256: `22ab67017ca4669d0b69b60575396c85518b94acabeec5062679e76ccc587a38`.

Replay the independent Card, Tabs and typography readers from this folder. Python 3 and Pillow are required.

```sh
shasum -a 256 -c SHA256SUMS
shasum -a 256 -c verification/reader.sha256
python3 -B verification/verify_family.py --config verification/full-config.json --config-sha256 5b492c77fc9c756b54530fa7ee03e85f644454ada8876d2433539738d2ec5cdb --artifacts push/selected-artifacts --output /tmp/cards-v01101-push-replay.json
python3 -B verification/verify_family.py --config verification/full-config.json --config-sha256 5b492c77fc9c756b54530fa7ee03e85f644454ada8876d2433539738d2ec5cdb --artifacts pull-request/selected-artifacts --output /tmp/cards-v01101-pull-request-replay.json
```

The replay receipts inside each phase folder were produced from the staged raw files.
