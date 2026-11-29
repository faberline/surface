# Material 3 Switch v0.1.87 verification

Candidate 963a73171e744d66b8777b81d6915f6bee76f1c0 runs on base c12ff5dc82ee3a7cec6d07f445dc5768f87241c0.

Headless Chrome WebGPU passed 397 Material steps and 33801 checks.
It checks browser forced colors, mouse and touch drag, one release
action, cancellation and right-to-left direction.

The native Gallery produced 10 captures. Page.screenshot, CLI and MCP
returned the same PNG bytes. The detached AppKit probe checks the
role, numeric value and enabled or disabled accessibility press
against the native NSSwitch. The runs recorded zero visible windows.

Live screen-reader speech and native system high contrast remain open.

Use Python 3.12 and the Pillow version in portable/browser/tools/requirements.txt.

    python3 -E -B portable/readback.py --root portable --seal 60e2e7ceb57307d4753037b618140c95bf305cc1a425b32e06f7c736e1cac4df
