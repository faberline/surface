# Surface v0.1.76 main verification

The original main workflow tested commit `ae5abd693da0d7965c2c6f75acc0a692067a26a8` and tree `b61630995f470772785605a944e3515a45b6d553`.
It passed 1591 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 374 steps and 30965 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha d4255fc9ddfe1a2b15c59face89cf3619014fd5097617581c022800efc689a52 --manifest-sha 9b069d09256dc60442d64f90f07cf704bcd6ae03ba787bbbf6b36f2f05ecf83b
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46182065821)
