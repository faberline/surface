# q88 Tooltip hosted CI collector

This collector reads original GitHub CI attempts. It does not start or change CI.
It is prepared for branch `codex/md3-tooltip-v0188`, the 719-file product tree
`a018a7f7334d7bf08def1f888a78c1ca1eed4c2c`, 399 ordered Material steps, 20 IME
cases, and all eight existing hosted suites.

The q88 head, q87 main base, source manifest digest, PR number, synthetic merge
commit, and workflow run/job IDs are not known yet. The example configs contain
explicit placeholders. Fill them only from the actual candidate, original first
push and PR attempts, and the live GitHub checkout. The PR checkout must have
parents `[base, head]` and the exact q88 tree. Give `--source-manifest` the exact
719-file manifest. The package stores that manifest for later replay.

Use Python 3.12 with Pillow installed. When exact first-attempt values are ready:

```sh
python3.12 hosted.py --collect /tmp/surface-md3-v0188-push-receipt \
  --config /path/to/config-push.json --source-manifest /path/to/source-q88.sha256 \
  --config-sha ACTUAL_CONFIG_SHA256

python3.12 hosted.py --verify /tmp/surface-md3-v0188-push-receipt \
  --config-sha ACTUAL_CONFIG_SHA256 --manifest-sha PACKAGE_SHA256SUMS_SHA256
```

Use a separate fresh output path for the PR attempt. The collector accepts only
attempt 1. It records a terminal failure as a failure. On success, it checks the
original uploaded ZIP digest and size before saving selected reports and images.

The Browser readback checks inherited Badge, Radio, Snackbar, Checkbox and Switch
evidence. It also checks `browser-material-tooltip-motion.json` and the six
original Tooltip PNGs. The Tooltip reader checks M399/M400 state, motion, AX
identity, focus return, and pixels from the original WebGPU screenshots.

This is a static tool kit. It has collected no runtime or hosted CI evidence.
