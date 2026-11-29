# Surface v0.1.82 main verification

The original main workflow tested commit `2f635bf68293bd0d35b574731c58930a43c8e1aa` and tree `6f6ac718805d6a0526d07459d8e3de9c05008ea0`.
It passed 1606 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 387 steps and 32479 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 0e812220a3b8728745862388e3fcabbcdacc6691a79dfccf84c698a0784b574d --manifest-sha 52db48b02c5e139137330c912d1d875aef773446a076df3ea30645f1ba3b4cca
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46212030944)
