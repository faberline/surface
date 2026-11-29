# Surface v0.1.81 main verification

The original main workflow tested commit `1aae265b61eff02644060cb386d9102fe42312f1` and tree `7003aaa98b356de153c57cdcfc195cc0f7ef476d`.
It passed 1603 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 385 steps and 32193 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha f496e072dc74a0ac531c6cd72b9974d8a46123357de64db86ff47ec5a91200a4 --manifest-sha aa228340421c737ecbd48177ea2196f9f142df175246d62cae6dacfba84e0920
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46206997868)
