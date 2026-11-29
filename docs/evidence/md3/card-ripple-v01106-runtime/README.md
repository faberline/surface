# Material 3 Card press ripple runtime

An enabled whole-card action paints a ripple inside its rounded face.
The wide light profile checks the beginning and spread of an off-center
press. The 320 dp dark right-to-left profile checks the static pressed
tint with Reduce Motion.

Headless WebGPU passed 421 Material steps and
35,596 checks. The two native replays produced
42 original PNGs across Page.screenshot,
CLI and MCP. The native record covers settled layout and focus.

Use Python 3.12 and Pillow to read the proof.

    python3 -E -B portable/card_evidence.py verify --out portable --seal e90c2ddb9926e67577b67a7b1b929993bb7bd4a3bcc60fd48437d3a8dedbbb17
