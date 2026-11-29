# Extended FAB native replay

The headless Gallery replays both themes, all three sizes, the six palettes,
and the 320 dp dark right-to-left view with 200% text. The same executable
handles the stable action, focus recovery and disabled rejection. It checks
zero visible windows, waits for each child to exit, and repeats the PNGs
through Page.screenshot, CLI and MCP.

The launch sets Reduce Motion. The Chrome test owns moving ripple evidence.
The native replay verifies settled captures with Reduce Motion enabled.

Retrieval source is the four reviewed Extended FAB tools at Surface evidence
commit 4d9e1e7704a496e7d150cc108e337ef59eea4354. The current driver adds
an exited-process check and binds the exact new source and binary manifests.

    sh run.sh /tmp/surface-md3-v01107-extended-fab-ripple.KP0FwOXr r1 /tmp/surface-md3-q107-native-candidate-r1

Supply the actual built revision. Recheck TEMPLATES.sha256 before starting.
