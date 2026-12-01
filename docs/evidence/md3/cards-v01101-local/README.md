# Surface Cards v0.1.101 local preview evidence

This is a local preview for candidate `122d8da4545443770125b8cca67f5ab4b32aa859`, tree `23b918ca54ecb9511c92ed440a943fae546be6f3`. It is provisional on an unmerged Tabs anchor. It does not claim hosted CI, push, merge, or release.

The exact source contract is `build/source.sha256`. It covers the 789 tracked paths at the candidate. The native and Web builds passed. `sh scripts/check.sh` passed with 1,708 tests and 24 ignored at that time. Separate actual Metal runs passed 19 renderer integration tests, 2 cache tests, and 2 text-selection tests. The manual clipboard test did not run.

The native Gallery ran in two profiles and two repeats. Its 103-file run has Page.screenshot, CLI, and MCP captures with image parity. Chrome WebGPU passed 427 ordered steps and 36,179 checks. Offline readers cover M423/M453 Card ripple and M439/M440 Card artwork. The selected browser captures and JSON reports are in `browser/captures/`.

The native timed probe preserves its first failed route attempt in `native/timed-probe/failure-01/` and a later successful actual Metal run in `native/timed-probe/run-02/`. The first failure remains a failure in this record.

## Reproduction

`build/build.sh` records the exact candidate stock build command. `build/run-local.sh` and `build/run-local.py` record native and Browser replay setup. Use `native/tools/config.json` and `native/tools/verify_q111_capture.py` for the native packet.

For offline Browser checks, use Python 3 with Pillow from this directory:

```sh
python3 -B browser/tools/verify_card_artwork_cli.py browser/captures
python3 -B browser/tools/verify_card_ripple.py browser/captures
```

Both readers passed against the selected staged captures. The native reader passed against the staged 103-file capture set. The exact Browser invocation, guard ledger, observer and captures are in `browser/`.

The Metal logs, terminal window guards and original representative captures are in `metal/`. Test sources for the actual Metal suites are in `metal/test-source/`.

Earlier Card preview: [tracked Cards preview at 0a731f6](https://github.com/faberline/surface/tree/0a731f6fc6b628df9a4fb9b474528e12b6b33588/docs/evidence/md3/cards-tracked-preview).

Verify the archive from this directory with `shasum -a 256 -c SHA256SUMS`.
