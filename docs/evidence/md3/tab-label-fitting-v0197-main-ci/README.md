# Surface v0.1.97 Tab label fitting main CI

This is the first GitHub Actions run on the exact squash of [PR #284](https://github.com/faberline/surface/pull/284). It records the source tree, original logs, original ZIP, and the reports and PNGs used to verify the Tab label changes.

- Squash commit `213daa7679c1faadeaee8697f6f24b635f29717f`
- Source tree `e0e3c860a027a2eaac399b486a345725925ccac5`
- [Original main run](https://github.com/faberline/surface/actions/runs/46466920292)
- [Native and Chrome replay instructions](https://github.com/faberline/surface/tree/f762586de425e47c95599518a6a880fe9612ab65/docs/evidence/md3/tab-label-fitting-v0197-runtime)

The original packet has SHA-256 seal `065d24aa23d4211ae55085414cd7743c523a42749fcc04ca6e08dfadc18851e8`. Verify it from this directory with `python3 -B tools/verify-seal.py original-main`. The collector and independent feature readers are in `tools`.
