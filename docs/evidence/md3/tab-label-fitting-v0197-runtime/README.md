# Surface v0.1.97 Tab label fitting

This snapshot checks commit a512757ca3220862235cfd8fd1cf49be8b84e3d4 on the merged App Bar badge baseline. The source manifest pins all 735 tracked files. The exact source is the parent of this evidence commit.

The native Gallery replay checks long labels in wide light and compact dark RTL, both at 200% text. It records the full text and accessible name when the display uses an ellipsis. The Page.screenshot, CLI, and MCP captures match across both repeats. The watcher recorded zero visible windows.

The guarded Chrome WebGPU run checks all 417 Material steps. The archive includes the original report and PNGs for M417 and M418, the full run receipt and log digests, and verified native representative captures.

From this directory, run python3 -B snapshot/verify.py verify snapshot e7f1b7f297e74c732a6f8e1c07198ed86a4c074675fd0fbb8673a8bbc9e12dad. The reader requires Python 3 and Pillow. Use [the replay instructions](snapshot/REPRODUCE.md) for the exact source, build and headless runs.
