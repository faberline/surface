# q99 first main workflow proof

This scratch kit is prepared for PR #286. It is not bound to a main commit or run. Wait for the controller to provide the exact squash SHA and original first main run ID. The binder verifies the merged PR, candidate tree, exact squash parent, and earliest matching first-attempt inventory. It makes only read-only GitHub requests.

The candidate is `16735db64b0ba795cfdb6b87ca8858c2d97bb6a6`, tree `1a8a98cf750458d85a63a70fab175d9269816d75`, based on `15f53bb689386eb4eba4a23007c0a9a41cb6fea6`. `source.sha256` contains 735 paths, SHA-256 `3bacb4e6aaf538ed80f2c9c71aefe45d3faa0dab620a3adfce00bc13aa5b3051`.

```sh
K=/tmp/surface-md3-recovery/q99-main-hosted
PY=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"$PY" -E -B "$K/bind-main.py" --manifest "$K/source.sha256" --squash <CONTROLLER_SQUASH> --run-id <CONTROLLER_FIRST_MAIN_RUN> --out "$K/binding-main"
```

After the exact attempt succeeds:

```sh
"$PY" -E -B "$K/collect-main.py" "$K/binding-main/config.json" "$K/source.sha256" "$K/collected-main"
"$PY" -E -B "$K/verify-seal.py" "$K/collected-main"
```

The collector preserves the original build and Browser job logs and artifact ZIP. It verifies exact metadata, digest, Rust and three Wasm steps, eight E2E suites, 420 ordered Material steps, and independently reads M421 divider/focus pixels and inherited M413–M420 evidence. A failed or incomplete attempt is not accepted. The original source and screenshot inputs remain untouched.
