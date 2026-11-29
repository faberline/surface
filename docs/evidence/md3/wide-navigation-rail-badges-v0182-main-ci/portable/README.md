# Surface PR #258 main CI receipt

This read-only collector is for the first push workflow run after PR #258 merges.

The controller must provide an exact `config-main.json` after merge. It must include the PR head and base, merge commit and q82 tree, 716-file source-manifest SHA, run attempt, and exact build and browser job IDs. The collector confirms the PR is merged, the main commit has the expected sole parent, and this is the first workflow run for that main commit.

The q82 source pins are fixed: tree `6f6ac718805d6a0526d07459d8e3de9c05008ea0`, 716 files, manifest SHA `d20b709ec510a19886da2947259d989f25603d90242c8eaf8e48f9ac36fedfec`. The collector checks the original run and uploaded ZIP, required jobs, eight ordered Linux suites, 387 Material steps, 20 IME cases, and M387/M388 Badge evidence with original screenshots.

Collect: `python3 hosted-main.py --collect /tmp/<new-package> --config config-main.json --config-sha <sha>`.

Read back: `python3 hosted-main.py --verify PACKAGE --config-sha <sha> --manifest-sha <sha>`.

It never starts or reruns a workflow. A failed run is archived with its actual terminal result and no passing claim.
