# v0.1.87 combined Switch Browser kit

This kit retains the guarded q86 stock Browser run and its independent Radio, Snackbar, and Checkbox readers. It adds Switch forced-colors at M397 and thumb drag at M398. The expected full suite has 397 ordered steps: M1 through M398, except M23.

The source and build pins are dynamic. Bind the clean, accepted combined source and its completed stock build. Do not reuse a config from an earlier candidate. The binder checks all 718 source files, source tree, clean Git status, stock manifest, executable stock runner, and build marker. It does not build or start an app.

## Bind the exact source and stock build

Use Python 3.12.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B bind_config.py \
  --source <clean-rebased-source> \
  --source-manifest <718-file-manifest> \
  --build <completed-stock-build> \
  --output /tmp/surface-md3-v0187-switch-browser.<batch>/config.json
```

Read the binder output and pin its config digest. Then run input checking, stock replay, and independent readback into a new output directory.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B browser.py \
  --check-inputs --config <config.json> --config-sha256 <config-sha256>

/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B browser.py \
  --run --config <config.json> --config-sha256 <config-sha256> \
  --chrome '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' \
  --out /tmp/surface-md3-v0187-switch-browser.<batch>/run-stock

/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B browser.py \
  --verify --config <config.json> --config-sha256 <config-sha256> \
  --out /tmp/surface-md3-v0187-switch-browser.<batch>/run-stock
```

The verifier requires the original q86 Radio, Snackbar, and Checkbox reports and PNGs, plus `browser-material-switch-forced.json`, `browser-material-switch-thumb-drag.json`, and their original Switch captures. It checks the guarded Chrome receipt, step order, typed state, accessibility data, and pixels from the saved PNGs. It does not start an app during verification.

No runtime evidence is created by preparing this kit. It does not claim spoken VoiceOver, physical display behavior, or live native system contrast.
