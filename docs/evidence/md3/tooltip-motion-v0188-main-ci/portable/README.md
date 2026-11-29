# q88 Tooltip first main-run collector

This read-only collector is ready for the first original `main` push after q88 merges. It checks the merged PR, the original q88 candidate commit, the squash commit on main, and the first main workflow run. It does not start or retry CI.

The candidate pins are branch `codex/md3-tooltip-v0188`, commit `1fe803066feeebcdb8fd720b5dd0db5e6063015f`, tree `a018a7f7334d7bf08def1f888a78c1ca1eed4c2c`, and q87 main base `87d3d45f5628acffb97d92fa5620c83c1e8c38ac`. The 719-file source manifest is `source-q88-r1.sha256`, SHA-256 `8f29ef65011959d0b80594fc401459b084e6fe947f1fe8b09f337f9a330ab6a7`.

The q88 PR number, squash commit, and first main run and job IDs are not known yet. Copy `config-main.example.json` to a new config after merge. Fill those values from the merged PR and the first original main push. Keep `run_attempt` at 1. The collector checks that the candidate has the q88 tree and direct q87 base. It checks that the main squash has the same tree and sole q87 base parent.

The collector checks the Rust log, all eight suites, 399 ordered Material steps, 20 IME cases, and the Chrome version. It checks the original artifact ZIP digest and byte size against GitHub before extracting evidence. It includes inherited family reports and images, the Tooltip report, and all six Tooltip PNGs. The Tooltip reader checks motion states, accessibility identity, focus return, and original screenshot pixels. Each package includes the exact q88 source manifest.

Use Python 3.12 with Pillow. After the first main run is complete, collect it into a new `/tmp` path:

```sh
python3.12 hosted-main.py --collect /tmp/surface-md3-v0188-main-first-run \
  --config /path/to/config-main.json --config-sha ACTUAL_CONFIG_SHA256
```

Then verify the sealed package offline:

```sh
python3.12 hosted-main.py --verify /tmp/surface-md3-v0188-main-first-run \
  --config-sha ACTUAL_CONFIG_SHA256 --manifest-sha PACKAGE_SHA256SUMS_SHA256
```

The files prefixed `historical-` are retained q87 references. The q88 collector does not use them.

This kit has no hosted run receipt or runtime evidence yet.
