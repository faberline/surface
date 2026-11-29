# Surface PR #258 hosted CI receipts

This read-only collector follows the first push and first pull-request run for the q82 wide navigation Badge change.

The two configs pin the run IDs, attempt 1, both job IDs, commit lineage, q82 tree, and 716-file source-manifest SHA. Run `python3 hosted.py --collect /tmp/<new-package> --config config-push.json --config-sha <sha>` and repeat for `config-pr.json`. Collection stops while an attempt is active. It never starts or reruns a workflow.

For a successful run, the collector checks both exact jobs and required steps, eight ordered Linux suites, 387 ordered Material steps, and all 20 IME cases. It hashes the downloaded original artifact ZIP and checks the recorded size. It archives the original wide-rail Badge report and four PNGs. The bundled q82 reader checks M387/M388 state, accessibility, geometry, and original pixels. It preserves raw build and browser logs and GitHub run records.

For a failed terminal run, the collector saves the real run, jobs, and logs as a failure receipt. It makes no passing claim and does not require an artifact that GitHub did not upload.

Offline readback: `python3 hosted.py --verify PACKAGE --config-sha <sha> --manifest-sha <sha>`.
