# Surface v0.1.80 main verification

The original main workflow tested commit `15fe1b69f9e09de612f47a95fb5a5a61bbf55337` and tree `08d94b8d63b42e7a34dab1f7ee16354ce58e2dda`.
It passed 1602 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 383 steps and 31830 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 461ef48385216c4e2a48d0107900755235b393085f9c4110b351ed1bce4fab89 --manifest-sha f39921e71c17bd71f5c3f0db18d74ed99ff9a10b534d8dcbeb93b70c65a86eb7
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46201303827)
