# Native timed Card probe evidence

Candidate: `122d8da4545443770125b8cca67f5ab4b32aa859`, tree `23b918ca54ecb9511c92ed440a943fae546be6f3`. The first route attempt is preserved under `failure-01/` and failed because control `card-demo-show` was missing. The later `run-02/` completed on actual Metal. Its report and independent pixel reader are preserved. The guard recorded no visible windows.

`src/main.rs`, `Cargo.toml`, `Cargo.lock`, and `guard.py` describe the probe. The checked output is in `run-02/`; `verified.json` records independent readback hashes. This is a local preview probe. It does not claim hosted CI or release status.
