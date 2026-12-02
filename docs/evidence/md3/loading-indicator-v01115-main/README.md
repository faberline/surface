# Loading Indicator GitHub checks

Each run records its original GitHub workflow, checkout, source hashes, and test counts.
The original workflow logs and ZIP are linked by the run ID and identified by SHA-256.
Run the offline reader for either phase's original component files:

    python3 -B verification/verify_loading.py --artifacts PHASE/artifacts --sha256sums PHASE/component-originals.sha256

The Linux CI browser uses SwiftShader. Native Metal and emulated input are recorded in the local evidence.
