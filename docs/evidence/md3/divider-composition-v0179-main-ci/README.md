# Surface v0.1.79 main verification

The original main workflow tested commit `4601b370b3de5694292e45af5074ef999a35ef4d` and tree `efdd0133b8b0a055bf0e7e422620bf72c9d83602`.
It passed 1601 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 381 steps and 31752 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 7035072f65b1384ac28af368f593f9c46880b684c0ee316106183afa75bed073 --manifest-sha 9065d1b956f0c10ff8bbe223e41358136ca3d877e35391832c5456e3784894c9
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46196046262)
