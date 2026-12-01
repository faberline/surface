# Extended FAB v0.1.102 local preview

The tested source is 51c37ec81c77fa5f38135b95e8c2205cc1d18c4c and the tree is 0b06859fc2b1c0e470c82bf33ad619e2e66934fc. This preview uses the local Cards and Tabs candidate base. Its future release depends on those families landing first.

The workspace passed 1,713 Rust tests, provenance, format, Clippy and three WebAssembly checks. The 24 ignored tests did not run in that suite. Stock Native and Web outputs were built from the pinned source.

Native Metal stock captures cover two light and two compact dark RTL reduced-motion replays. Page.screenshot, CLI and MCP returned identical PNG bytes. The separate timed Metal probe shows the wide ripple reach the far edge after its early frame. In compact reduced motion, it paints an immediate steady press. Both preserve the sampled rounded corner. The window observer saw zero visible windows in 125 samples. The first timed run is retained with its original pre-reflow face sample.

Chrome WebGPU passed 429 ordered Material steps and 36,306 checks. The original selected captures include six palettes, both themes, focus and reduced motion, M424 ripple and M451 visibility. The independent helpers check the original pixels and reports.

## Check and replay

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/tools/verify_extended_fab_motion.py browser/captures
python3 -B browser/tools/verify_extended_fab_ripple.py browser/captures
```

Use the scripts and hash pins in build with the tested checkout. Their recorded original paths can be adapted for a clean scratch replay. The original WebGPU command and guard results are in browser. Native pins, guard scripts and the direct Runtime fixture source are in native. In a fresh scratch copy with only verify.py and run-01, run the native timed reader with Python 3 and Pillow to reproduce its pixel report.

[Previous Extended FAB qualification proof](https://github.com/faberline/surface/tree/4d9e1e7704a496e7d150cc108e337ef59eea4354/docs/evidence/md3/extended-fab-v0.1.15)
