# q89 Tab badges original push and PR collector

This collector reads original GitHub runs for PR #265 (`Refs #44`). It pins
head `de4de63dbdce648b0e12bee05e3e3846b41ee36c`, base
`2c4836bb077a97d2374c6ec07e351d02a2c04742`, the exact q89 tree and source
manifest, and original attempt-1 push `46269471618` and PR `46269498798`.
The job IDs and synthetic PR checkout must come from the exact original runs.
The preceding v0.1.88 release and first-run ordering are checked by the binder.

After both attempts are terminal, use the binder in the parent README, then
for each reviewed config and fresh output (example is push):

```
python3.12 hosted.py --collect /tmp/surface-q89-push-original \
  --config /path/to/config-push.json \
  --source-manifest /tmp/surface-md3-v0189-q89-reanchor.EL8IcOat/source-q89.sha256 \
  --config-sha CONFIG_SHA256
python3.12 hosted.py --verify /tmp/surface-q89-push-original \
  --config-sha CONFIG_SHA256 --manifest-sha PACKAGE_SHA256SUMS_SHA256
```

It checks exact run/checkout/jobs, eight suites, 401 ordered Material steps,
20 IME cases, original ZIP SHA and size, inherited evidence and Tab badge
report and PNGs. The portable result's `.proof.tab_badges` is required by the
release controller. A failed original run is archived without a pass claim.
This kit has not collected either run.
