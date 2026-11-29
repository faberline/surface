# Switch v0.1.87 main evidence

This collector reads the first GitHub Actions run for the exact squash commit
of PR #263. It checks the PR, the sole parent, the candidate tree, both jobs,
and the checkout printed by both jobs. It verifies the original ZIP against
GitHub's SHA-256 and size before copying the selected reports and screenshots.

Use Python 3.12 and install the pinned dependency in requirements.txt.
Bind the actual squash commit and the first run with bind-main.py. The
collector only reads GitHub. It does not restart workflows.

For a portable package, use the two SHA-256 values in the published evidence
index.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha CONFIG_SHA --manifest-sha PACKAGE_SHA

Offline verification checks the archive receipt, original logs, reports and
screenshots against the sealed package. The original ZIP stays on GitHub.
