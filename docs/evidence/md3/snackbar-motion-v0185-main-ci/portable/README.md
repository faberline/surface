# Surface v0.1.85 original hosted checks

Fill the actual first workflow and job IDs after #260 is updated. Use the
original synthetic merge commit for the PR event and the final squash commit
for the main event. GitHub's logs must match the selected checkout. The source
and checkout tree pins in the examples already describe the tested candidate.

Use hosted.py for push and PR. Use hosted-main.py for the first main push.
Both read back 392 ordered Material steps, 20 IME steps, eight suites and
original PNGs and reports for Radio and Snackbar. The logs must show headless
Linux Chromium with the SwiftShader WebGPU adapter.

Use Python 3.12 and Pillow with -E -B. Collect only after that original
attempt completes. The commands only read GitHub and write to a fresh /tmp
path. A terminal failed workflow is preserved as a failure outcome.
