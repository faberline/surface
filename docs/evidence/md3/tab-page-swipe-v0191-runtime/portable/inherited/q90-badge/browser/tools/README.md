# Surface v0.1.90 Badge motion Browser verification

The stock run uses headless Chrome and watches for owned windows.
It covers 403 Material steps, from M1 to M404 with M23 omitted.
Badge motion uses M403 and M404. Tabs badge steps stay M401 and M402.

Use a clean source checkout, its exact 721-file manifest and a
finished stock build.

    python3 -E -B bind_config.py --source SOURCE --source-manifest MANIFEST --build BUILD --output CONFIG
    python3 -E -B browser.py --check-inputs --config CONFIG --config-sha256 CONFIG_SHA
    python3 -E -B browser.py --run --config CONFIG --config-sha256 CONFIG_SHA --chrome CHROME --out RUN
    python3 -E -B browser.py --verify --config CONFIG --config-sha256 CONFIG_SHA --out RUN

The Badge reader compares the genuine fade and cleared PNGs with the
original typed report. It checks acknowledgement, focus and a compact
dark right-to-left profile with Reduce Motion.

[Previous Badge motion evidence](https://github.com/faberline/surface/tree/c934176a06cc7c3363b2af9368799542aa9d21e8/docs/evidence/md3/badge-motion-v0192-runtime)
