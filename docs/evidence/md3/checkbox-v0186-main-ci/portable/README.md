# q86 first main-run receipt collector

This is a static template for the first main workflow run after PR #262 is squash-merged. It reads GitHub receipts and the original CI artifact. It does not start CI or write to GitHub.

Before use, copy `config-main.example.json` to a new config file. Fill the exact squash commit SHA, first main run ID, and its build and browser job IDs. Do not use a later retry. Keep `run_attempt` at 1.

The reader requires all of these facts to match:

- PR #262 is merged from head `2886285c995ae779c845036669a1dfcb375029e9` onto base `ea11da53f14ab6dcd93a412026879e1b9458e124`.
- The squash commit is the PR merge commit. It has the q86 tree `cc901f3106452523f57e8d3819b5983946b4f72b` and exactly one parent: the base.
- The run is the first push workflow for that exact main commit. Its original build and browser job IDs match the config.
- The original build and browser logs pass. Browser evidence has 395 ordered Material steps (M1–M396 except M23), 20 IME cases, eight suites, and the expected headless SwiftShader setup.
- The uploaded artifact ZIP digest and size match GitHub. The reader keeps and verifies original Badge, Radio, Snackbar, Checkbox forced-color, and Checkbox error-variant reports and PNGs.

Use Python 3.12 with Pillow. After the exact main run is terminal, seal the completed config and collect to a fresh `/tmp` directory:

```sh
python3.12 -E -B hosted-main.py --collect /tmp/surface-md3-v0186-main.<unique> --config config-main.json --config-sha <sha256-of-config>
```

Offline replay uses the same config digest and the collected folder's `SHA256SUMS` digest:

```sh
python3.12 -E -B hosted-main.py --verify /tmp/surface-md3-v0186-main.<unique> --config-sha <config-sha> --manifest-sha <package-SHA256SUMS-sha>
```

The template is not acceptance evidence. Do not collect before PR #262 is merged and the original main run is terminal.
