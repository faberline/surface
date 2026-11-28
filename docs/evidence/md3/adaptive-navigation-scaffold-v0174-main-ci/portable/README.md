# q74 original main-push evidence collector

This read-only collector is for the first original successful push workflow on main after PR #250 merges. It does not select the latest run. A human must provide the exact main merge commit, original run ID, build job ID, and browser job ID in main-config.json.

The fixed source pins are PR #250 head 0b84d56fe9990e15908165157d8d9bc6f7709223, reviewed main parent 160df74d7c26d2fd5ee25aff4133e423f492b505, tree 2532449d43fdce54448a5535cb6fcd5cb5ff6a79, and branch codex/md3-adaptive-navigation-scaffold-v0174. The collector checks that the configured main commit has the exact tree and sole reviewed parent, that PR #250 is merged to that commit, and that the original attempt-1 main push and both exact jobs succeeded.

It checks the original build and browser logs, eight ordered suites, 368 Material steps, 20 IME steps, successful Rust results, and the SwiftShader WebGPU adapter. It checks the original ZIP digest and byte size before extraction. It keeps the original metadata and logs, the two adaptive-navigation reports, four adaptive screenshots, and independent pixel reader in the sealed package. It removes the full ZIP after collection. Offline verification checks the receipt and every retained file. It cannot recompute the omitted ZIP.

Use Python 3.12 with Pillow. Copy main-config.example.json to a new reviewed main-config.json only after the exact successful original main run and job IDs are known. Keep the reviewed config and its SHA outside the package.

Check the helper files before use:

    shasum -a 256 -c TEMPLATES.sha256

Run the static preflight before hosted evidence is available:

    python3 -E -B hosted-main.py --preflight

Collection and offline readback:

    py=/path/to/python3.12
    config=/path/to/reviewed-main-config.json
    config_sha=REVIEWED_CONFIG_SHA256
    package=/tmp/surface-md3-v0174-main-original
    "$py" -E -B hosted-main.py --collect "$package" --config "$config" --config-sha "$config_sha"
    "$py" -E -B "$package/hosted-main.py" --verify "$package" --config-sha "$config_sha" --manifest-sha REVIEWED_PACKAGE_SHA256

The commands use only the saved reviewed config values. The collector makes no GitHub changes, starts no workflows, builds no app, and launches no browser.
