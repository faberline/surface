# Tabs v0.1.100 candidate GitHub checks

The submitted tree is `803be4b2f6c3722aef3494e5fdb46ea5aa9e1d06`. This archive keeps matching original
attempt-one job logs, GitHub metadata, test reports and selected PNGs.
The original artifact ZIP digest and artifact ID are in receipts.json.
The independent runner checks the complete original ZIP before selecting files.

- [push attempt 1](https://github.com/faberline/surface/actions/runs/46591917524/attempts/1) checked `646b843c78e416699e73a448a9dd28b3d4608e6a`.
- [pull-request attempt 1](https://github.com/faberline/surface/actions/runs/46591926790/attempts/1) checked `376eee2e3f6b06eae5ec286816e762688beafc36`.

Run the integrity check and selected screenshot readers from this directory.
The readers use Python 3 and Pillow.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/readback.py push/selected-artifacts
python3 -B verification/readback.py pull-request/selected-artifacts
```

The pre-tracking reference, local Metal evidence, screenshots and replay commands
are in [the separate local proof](https://github.com/faberline/surface/tree/24bb6735d846675b7f7f17d3d6511e17c6e3627c/docs/evidence/md3/tabs-v01100-local).
