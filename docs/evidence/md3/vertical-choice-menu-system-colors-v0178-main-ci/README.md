# Surface v0.1.78 main verification

The original main workflow tested commit `da121d8a016d670662cd1e44d8255123e217affd` and tree `0de7289a17faab38a240c387a8534471fb9d8906`.
It passed 1600 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 379 steps and 31274 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 0fa54e82543893aaf4ce8f27e7277955cbea93261149f4eb93961468aec3bdeb --manifest-sha 82e5466a3a49761862cab2b0f3197c025ec52709dfe26414c0c0648ed11dd8c8
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46191665735)
