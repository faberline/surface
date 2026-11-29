# q90 hosted proof inputs

Prepared inputs only. No hosted run has been accepted. Synthetic checks are not receipts.

The binder requires the exact candidate, its clean checkout on `codex/md3-badge-motion-v0190-reanchored`, PR first line `Refs #30`, the merged PR #265, and published v0.1.89 at the exact base. It selects the first original push and PR attempts. It refuses incomplete metadata. Use actual future PR and job IDs only.

After the PR exists and both original attempts finish, run:

```sh
python3 /tmp/surface-md3-v0190-hosted-prep.Hu6dhdvw/bind_attempts.py --pr-number ACTUAL_PR --issue-number 30 --source ACTUAL_CLEAN_CHECKOUT --source-manifest /tmp/surface-md3-v0190-hosted-prep.Hu6dhdvw/main/source-q90.sha256 --output /tmp/UNUSED_Q90_CONFIG_DIR
```

Confirm the source path is the clean committed checkout on the named branch. The binder prints the config digests. For each config, run `attempts/hosted.py --collect UNUSED_OUTPUT --config CONFIG --source-manifest main/source-q90.sha256 --config-sha CONFIG_SHA`. Verify later using `--verify PACKAGE --config-sha CONFIG_SHA --manifest-sha SHA256SUMS_SHA`. All paths above are relative to this kit unless absolute.

After the exact squash merge and its first main CI attempt finish, fill the actual main config. Run `main/hosted-main.py --collect UNUSED_OUTPUT --config CONFIG --config-sha CONFIG_SHA`; use the matching `--verify` form for offline readback. The config schema is in `main/hosted-main.py`. A main binder is not included.

The collector retains all inherited readers and checks 403 ordered Material cases (M1–M404 excluding M23), eight suites, and 20 IME cases. It requires the badge motion report and all six source PNGs. Its proof key is `badge_motion`. Native motion evidence is separate. The old M351 failure is historical and stays at `/tmp/surface-md3-v0190-badge-motion-proof-r2-AMNQcz4H/package-r2/browser/history/r2-failed`; it is not acceptance evidence.

Real PR/run/job IDs, original artifacts, successful CI logs, the q89 release tag, and the eventual main merge identity remain required. No collection has run.
