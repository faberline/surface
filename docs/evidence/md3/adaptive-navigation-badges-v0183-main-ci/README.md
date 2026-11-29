# Surface v0.1.83 main verification

The original main workflow tested commit `6b457797089cc5092d23ebde2709028e436b9317` and tree `aeceb044df4b3721be433a5e29fa01ee3a322d64`.
It passed 1607 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 389 steps and 32700 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 256db8500395a42f46cbabb681dd086805bdaa2d1227db43ce70aaed5cf110e7 --manifest-sha 17c7d06e5d0e1216b01f96a9c0ba39aec63691942f4f14c0ac7384aad2948f37
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46216189063)
