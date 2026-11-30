# Surface v0.1.98 Snackbar main CI

This is the first GitHub Actions run on the exact squash of [PR #285](https://github.com/faberline/surface/pull/285). It records the source tree, original logs, original ZIP, and the reports and PNGs used to verify the Snackbar changes.

- Squash commit `15f53bb689386eb4eba4a23007c0a9a41cb6fea6`
- Source tree `c79a21dd04e560b2150947e5b14e2b5e87fbea05`
- [Original main run](https://github.com/faberline/surface/actions/runs/46489519725)
- [Native and Chrome replay instructions](https://github.com/faberline/surface/tree/590bf24831d39d52d766a50082b961edbff29ff1/docs/evidence/md3/snackbar-keyboard-v0198-runtime)

The original packet has SHA-256 seal `68b1e36fa1bd33d44cbe6ae5356318b5f70cb8979365e44d13099fd6f8ed78d6`. Verify it from this directory with `python3 -B tools/verify-seal.py original-main`. The collector and independent feature readers are in `tools`.
