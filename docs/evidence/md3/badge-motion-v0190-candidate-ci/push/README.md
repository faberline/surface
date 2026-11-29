# q90 hosted proof after #272

Static prep only. No current-run receipt exists here. Candidate `ce406bdba28599fda0e95f7e2fb5c0dc6f455b35` follows main `4f4b2d354f173a4e902c99110b8edcd961bc2e3f`; v0.1.89 remains at `9824615e6e6e3078c4da944f95a46ca64e9a30bc`. PR #273 uses `Refs #30`. The original old-head CI and public old runtime remain historical.

After actual first push and PR attempt 1 are terminal, bind with:

```sh
python3.12 -B /tmp/surface-md3-v0190-after-272.LyRT5r0E/hosted-control/hosted/bind_attempts.py --pr-number 273 --issue-number 30 --source /tmp/surface-md3-v0190-after-272.LyRT5r0E/surface --source-manifest /tmp/surface-md3-v0190-after-272.LyRT5r0E/source-q90-after-272.sha256 --output /tmp/UNUSED_CONFIG_DIR
```

Use printed config digests. For each of push and PR: `python3.12 -B hosted/attempts/hosted.py --collect /tmp/UNUSED_PACKAGE --config CONFIG --source-manifest /tmp/surface-md3-v0190-after-272.LyRT5r0E/source-q90-after-272.sha256 --config-sha CONFIG_SHA`. For offline readback use `--verify PACKAGE --config-sha CONFIG_SHA --manifest-sha SHA256SUMS_SHA`. Paths beginning `hosted/` are relative to this kit's parent directory. No reruns substitute for first original attempts.

Exact new local runtime package and source-bound portable readback are required first. They do not exist in this kit. The dedicated evidence branch is `codex/evidence-md3-badge-motion-v0190-after-272`; use a fresh docs checkout at `/tmp/surface-md3-v0190-after-272.LyRT5r0E/docs`, parented to the reviewed base, and archive exact fresh runtime there. Preserve the prior public archive unchanged. The copied release controller retains strict original run and artifact checks. It expects a new runtime commit on that branch, then the candidate packages. Do not run its write steps until reviewed and authorized by the controller.

After candidate archives and a guarded merge, `controller/bind-main.py --controller CONTROLLER_DIR --candidate-pr-config CANDIDATE_PR_CONFIG --output /tmp/UNUSED_MAIN_CONFIG` selects the first exact original main workflow. Use `hosted/main/hosted-main.py --collect /tmp/UNUSED_MAIN_PACKAGE --config CONFIG --config-sha CONFIG_SHA`, then offline verify as above. Controller `release.sh` needs this exact verified package. All real job IDs, synthetic checkout, main squash, runtime seal and main run remain unknown. Static fixtures are not acceptance evidence.

Both collectors preserve eight suites, 20 IME cases, 403 ordered Material steps, selected original ZIP digest/inventory, and inherited Tooltip/Tab Badge and M403/M404 Badge motion readers. Release notes also describe separately merged PR #272. q90 local/runtime, first-original hosted and main CI proof remain required. No force-color or native animated-frame claim is added.
