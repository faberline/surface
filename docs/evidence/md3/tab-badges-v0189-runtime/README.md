# Surface v0.1.89 Tabs badge runtime checks

Candidate commit `de4de63dbdce648b0e12bee05e3e3846b41ee36c` adds optional
badges to Tabs on top of Tooltip merge `2c4836bb077a97d2374c6ec07e351d02a2c04742`.
The source tree is `2c4b7b146847d7b52fd487f1ec4cb81eb0892ed8`.

Local validation passed 1,657 Rust tests, three WebAssembly checks, and
18 Metal tests on an Apple M1 Max. The headless Gallery recorded 12 originals
through Page.screenshot, CLI, and MCP. Headless Chrome WebGPU passed all 401
Material steps and 33,996 checks. M401 and M402 cover badge updates, keyboard
focus, and clearing the unread state.

The compact 200% text profile still wraps long fixed-tab labels across four
lines. The Tabs family remains partial. Hosted candidate and main checks are
pending for this release.

Read back the retained records using Python 3.12 and Pillow.

    python3 -E -B portable/readback.py --root portable --seal 00e58e29531efddb0c17a19fbdb0768030b01b0ea1fc050cfdb6c07026f18294
