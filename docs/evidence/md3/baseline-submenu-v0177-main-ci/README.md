# Surface v0.1.77 main verification

The original main workflow tested commit `dace9161355a468d51881a5306e29b952dafe15d` and tree `957b77b0c35e535f9c8191277bfc20673d937c60`.
It passed 1598 Rust tests, three Wasm checks and eight browser and bridge suites.
The Material suite passed 378 steps and 31141 checks.

The original ZIP matched the size and digest provided by GitHub.
The portable record contains original logs, receipts and representative PNGs.

Use Python 3.12 and Pillow to read back the record.

```sh
python3 -E -B portable/hosted-main.py --verify portable --config-sha 49a282f25bc9557bd1f9d4b4e99990b5f9e41a2b0061c2382b48e79dd361f542 --manifest-sha 281ce1a35a17efad48e1c32b2e8dc474e723b26f0645259d534d699dff4a867a
```

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46186802758)
