# q84 Snackbar native smoke replay

This runner captures a light and a dark Snackbar at 320 dp width, RTL, and 200% text. It checks the native source and binary manifests before launch. Page.screenshot, the CLI, and MCP must return identical PNG bytes. It also uses Tab and Enter on the message action, checks that focus returns to the opener, samples the Snackbar bounds during entry and exit, records zero-window checks, and confirms that both app processes were reaped.

The geometry samples are observations from the live native DOM. The screenshots show settled Snackbar states. The runner does not claim a fixed animation curve, an exact intermediate animation frame, spoken VoiceOver output, or physical display behavior. The launch helper leaves the reduced-motion environment setting unset. The system may still reduce motion.

Prepare config.json from config.example.json after the source and native binaries are frozen. Fill the exact source commit, tree, file count, source manifest path and digest, and binary manifest path and digest. The input check rejects dirty source trees. Keep the config and its digest with the evidence.

Run the checks from this directory:

    python3 -E -B snackbar_native.py --check-source --config /path/config.json --config-sha256 CONFIG_SHA256
    python3 -E -B snackbar_native.py --check-inputs --config /path/config.json --config-sha256 CONFIG_SHA256
    python3 -E -B snackbar_native.py --run --config /path/config.json --config-sha256 CONFIG_SHA256 --out /tmp/surface-md3-v0184-snackbar-native-run
    python3 -E -B snackbar_native.py --verify /tmp/surface-md3-v0184-snackbar-native-run --config /tmp/surface-md3-v0184-snackbar-native-run/config.json --config-sha256 CONFIG_SHA256 --evidence-sha256 OUTPUT_SHA256

The output keeps both source and binary manifests, the config, the report, and the two original PNGs. It does not copy the application binaries. The run writes only under the fresh output directory in /tmp.
