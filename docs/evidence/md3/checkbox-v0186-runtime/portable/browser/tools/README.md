# v0.1.86 combined Checkbox Browser kit

This kit uses the guarded q85 stock Browser runner. It keeps the existing
adaptive-navigation, Radio, and Snackbar checks. It adds Checkbox forced
colors at M394 and Checkbox Error variants at M395 and M396. The full suite
must contain 395 ordered steps: M1 through M396, except M23.

The source and build pins are dynamic. Rebase the combined source onto the
accepted q85 main first. Then finish the exact stock build and create a fresh
config from that clean source and build. Do not reuse a config from an older
candidate.

## Create the source and build pins

Use Python 3.12. The source manifest must contain 718 files. The binder checks
the clean source tree, every manifest hash, the stock manifest, the executable
stock runner, and the build marker. It does not build or start an app.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B bind_config.py \
  --source <clean-rebased-source> \
  --source-manifest <combined-718-file-manifest> \
  --build <completed-stock-build> \
  --output /tmp/surface-md3-v0186-combined-checkbox-browser.<batch>/config-r1.json
```

## Check and run the guarded stock Browser suite

Use a new run directory under `/tmp`. The Browser runner uses headless Chrome,
the owned-window guard, and a private temporary profile. It preserves the
original reports and PNGs. The Checkbox readers inspect the genuine M394 and
M395/M396 outputs. They do not use preset paint samples.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B browser.py \
  --check-inputs --config <config-r1.json> --config-sha256 <config-sha256>

/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B browser.py \
  --run --config <config-r1.json> --config-sha256 <config-sha256> \
  --chrome '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' \
  --out /tmp/surface-md3-v0186-combined-checkbox-browser.<batch>/run-r1

/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B browser.py \
  --verify --config <config-r1.json> --config-sha256 <config-sha256> \
  --out /tmp/surface-md3-v0186-combined-checkbox-browser.<batch>/run-r1
```

The verified stock receipt is `verified-checkbox-batch-stock.json`. The
Checkbox Error reader expects the original report steps `M395` and `M396`.
It checks all three variants in the original light and compact dark RTL PNGs.
No Browser run or renderer result has been created by preparing this kit.

The kit does not claim spoken VoiceOver, a physical display, or an OS-level
contrast preference.
