# Standalone Radio v0.1.84 main verification

Set the checkout and the first main run and job IDs from the verified squash
merge of PR #261. Use a new config and a new output under `/tmp`. This tool
reads the original GitHub run and its artifact after the first attempt ends.
It checks main ancestry, all eight suite runs, 390 Material steps, the
SwiftShader adapter, the original Radio reports and selected original PNGs.

```sh
python3 -E -B hosted-main.py --collect /tmp/NEW_PACKAGE \
  --config /tmp/EXACT_MAIN_CONFIG.json --config-sha EXACT_CONFIG_SHA256
python3 -E -B /tmp/NEW_PACKAGE/hosted-main.py --verify /tmp/NEW_PACKAGE \
  --config-sha EXACT_CONFIG_SHA256 --manifest-sha PACKAGE_MANIFEST_SHA256
```

Python 3.12 and Pillow are required. No candidate, main or release state
changes when this tool runs. Collect a terminal failure as a failure record.
