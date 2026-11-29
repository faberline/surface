# Surface PR #259 first main CI receipt

This read-only collector is for the first push workflow run on `main` after PR #259 merges. It does not start or rerun a workflow.

The controller will provide an exact `config-main.json` after the merge commit and run IDs are verified. It must contain the q83 PR head and its actual merge parent, the main commit SHA, the run attempt, and both job IDs. The collector checks that the PR is merged, that the main commit has one parent, and that the recorded run is the first main push for that commit.

The source pins are fixed: tree `aeceb044df4b3721be433a5e29fa01ee3a322d64`, 717 files, manifest SHA `b9827cb30b943903dacd4f3851d13792a49c1761db3a5879a5ed5c4d31a88557`. The original report and screenshots are read with the q83 adaptive Badge checker. The package keeps the exact GitHub run, jobs, logs, artifact receipt, and the self-contained verifier files before any readback runs.

Use the local Python 3.12 environment with Pillow 12.3.0. Collect: `/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B hosted-main.py --collect /tmp/<unique-package> --config config-main.json --config-sha <sha>`.

Offline readback: `/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B hosted-main.py --verify PACKAGE --config-sha <sha> --manifest-sha <sha>`.

A failed terminal run is stored with its actual conclusion and no passing claim.
