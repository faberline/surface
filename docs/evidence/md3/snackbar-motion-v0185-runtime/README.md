# Material 3 Snackbar motion after Radio

Source 42dc700f9471ba5b9e208901e004882ca20c2fff follows Radio commit 6a20ce81b0405fdedc24ff47460b94aeae29ccf9. The stock headless Chrome
WebGPU run passed 392 Material steps and 32918 checks. Radio kept M391.
Snackbar used M392 and M393. Raw PNGs show the outgoing Snackbar while its
controls and status have left the accessibility tree. The run also checks
focus return and Reduce Motion.

Two native replays captured four light and dark views at 320 dp, right to
left, with 200% text. Page.screenshot, CLI and MCP return matching PNGs
for each capture. Each run records the window samples and exited processes.
Native motion evidence records sampled geometry and settled screenshots.

Use Python 3.12 and Pillow to read back the package.

    python3 -E -B portable/readback.py --root portable --seal 1b28274fc417b129cb531229b6227bb157140cfcda2a0911ee2aa6f0608fa1c1
