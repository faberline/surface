# Surface v0.1.88 Tooltip motion Browser verification

This kit uses headless Chrome and checks for visible owned windows.
The stock run keeps all prior Material steps and adds M399 and M400.
It checks 399 steps, from M1 to M400 with M23 omitted.

Bind the exact clean 719-file source manifest and completed stock build.
Pass the config SHA-256 for each invocation. Run in a fresh /tmp folder.

    python3 -E -B bind_config.py --source SOURCE --source-manifest MANIFEST --build BUILD --output CONFIG
    python3 -E -B browser.py --check-inputs --config CONFIG --config-sha256 CONFIG_SHA
    python3 -E -B browser.py --run --config CONFIG --config-sha256 CONFIG_SHA --chrome CHROME --out RUN
    python3 -E -B browser.py --verify --config CONFIG --config-sha256 CONFIG_SHA --out RUN

The Tooltip reader checks the original entry, exit and cleared phase PNGs.
It also checks focus return, reversal and the compact dark RTL Reduce Motion
profile. The archived v0.1.90 evidence documents the original implementation.
This kit requires a new run on the v0.1.88 candidate.

[Previous Tooltip evidence](https://github.com/faberline/surface/tree/15fc5996b3ff82c1903f1f37e66eed9f5de10c3d/docs/evidence/md3/tooltip-motion-v0190-runtime)
