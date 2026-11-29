# Material 3 Checkbox v0.1.86 verification

This record covers Checkbox forced colors and the unchecked, checked and
mixed error states. It uses candidate 2886285c995ae779c845036669a1dfcb375029e9 on base ea11da53f14ab6dcd93a412026879e1b9458e124.

Headless Chrome WebGPU passed 395 Material steps and 33242 checks.
The native Gallery exercised the light preview and all three error
states. It verified Page.screenshot, CLI and MCP screenshot parity.
The error screenshots include light and narrow dark RTL layouts.

The native runs used offscreen rendering. The browser used the
forced-colors media preference. Live VoiceOver speech and the macOS
system high-contrast setting remain open for Checkbox.

Use Python 3.12 and the Pillow version in portable/requirements.txt.

    python3 -E -B portable/readback.py --root portable --seal 1fe6a6ca7e183529087dda44c773a00acb0d6b1329a980bcbe0eeee871ab107d
