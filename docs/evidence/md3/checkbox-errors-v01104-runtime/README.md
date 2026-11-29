# Material 3 Checkbox error runtime

The Gallery exercises the unchecked, checked and mixed error states.
Each state has a related help message and a visible Material Error color.
The 320 dp dark right-to-left view keeps the controls and messages
reachable at 200% text.

The native replays captured eight views. Page.screenshot, CLI and MCP
returned matching PNGs for each view. Headless WebGPU passed
419 Material steps and 35,458 checks.
The record keeps the original images, browser reports and source pins.
Spoken VoiceOver feedback remains unverified.

Use Python 3.12 and Pillow to read back the proof.

    python3 -E -B portable/checkbox_evidence.py verify --out portable --seal ebf03994ae0cda9d0ceee662b02b38aef245da566d1fb9db08531090c3028560
