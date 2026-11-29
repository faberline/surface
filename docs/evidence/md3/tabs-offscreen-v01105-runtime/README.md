# Web offscreen Tabs runtime

At 320 dp in dark right-to-left mode with 200% text, the selected
Gallery route keeps the hidden tab's name and panel link. Browser
focus and press each reveal the tab. A disabled tab keeps its state
and stays inert.

The headless WebGPU suite passed 419 Material steps
and 35,550 checks. Two native repeats produced 24
original Page.screenshot, CLI and MCP PNGs. The package retains the
typed browser focus and press receipts, original images and checksums.

Use Python 3.12 and Pillow to read it back.

    python3 -E -B portable/tabs_ax_evidence.py verify --out portable --seal 378e36f05f5e832aad072f94ccb1ec2a77484ddf98076559b6afc43616fb837c
