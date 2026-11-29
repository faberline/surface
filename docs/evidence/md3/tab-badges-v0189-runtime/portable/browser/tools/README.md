# Surface v0.1.89 Tabs badges Browser verification

This kit runs Surface Material checks in headless Chrome and watches
for owned windows. The run covers 401 ordered steps, from M1 to M402
with M23 omitted. Tabs badge checks use M401 and M402 independently of
Tooltip motion.

Use the exact 719-file source manifest and a finished stock build.

    python3 -E -B bind_config.py --source SOURCE --source-manifest MANIFEST --build BUILD --output CONFIG
    python3 -E -B browser.py --check-inputs --config CONFIG --config-sha256 CONFIG_SHA
    python3 -E -B browser.py --run --config CONFIG --config-sha256 CONFIG_SHA --chrome CHROME --out RUN
    python3 -E -B browser.py --verify --config CONFIG --config-sha256 CONFIG_SHA --out RUN

Tabs badge evidence covers optional badge paint, accessible names,
explicit keyboard selection, clearing and a dark right-to-left view
at 200% text. The earlier archived result records the source of this port.
The v0.1.89 draft requires its own run.

[Previous Tabs badge evidence](https://github.com/faberline/surface/tree/9d074b361b0be7f6095f5a03133f01ea3e2a70b2/docs/evidence/md3/tab-badges-v0191-runtime)
