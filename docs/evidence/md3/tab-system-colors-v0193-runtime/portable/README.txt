Surface q93 v0.1.93 evidence

Exact source: c93a8f805543bafb2ce193c4a11c8e1144585670 (tree 2afa4f8ced0b907a42ec30f64de8ce35d6199815), sole parent d82b9aa8c13f714e80974296fb6e363f59b12e18 (tree 5de3ba361ef02f423905eefbeaa0320267490df6). Source manifest SHA-256: 8c6b42ca7e72b579fd5a7e920f394f3fba8d53f71cb59b3627f7e7a5b4d36fd3 (730 files). The source patch advances this exact parent to this source tree. q90 base pin: 499dd3979b2bf0a715bc04a290c626f85a9634c0 / 152995458477230601b6cdd53b2f4751e284094a.

This package contains the original stock and real-Metal logs, original GPU captures, the guarded headless Chrome reports and PNGs, and the repeated headless native reports and PNGs. It does not include compiled native binaries, the compiled WebAssembly output, Chrome's temporary profile, or an extracted source checkout. The stock and native manifests record hashes for those build outputs. The Git bundle contains the exact commit. The forward patch and source manifest let a reviewer verify the reconstruction from its parent.

The Browser evidence has 409 ordered Material steps and 34663 checks. The native evidence has 4 runs, 2 profiles, and 12 original screenshots. The Metal reader confirms 21 named tests on the recorded adapter. Readback does not prove spoken VoiceOver or physical-device input.

Offline integrity and semantic replay:
  python3 -E -B reproduction/readback_q93.py --root . --seal-sha256 <SHA256SUMS digest>

Source reconstruction in a throwaway checkout:
  git clone --no-checkout /path/to/package/source/source.bundle /tmp/surface-q93-replay
  git -C /tmp/surface-q93-replay checkout --detach d82b9aa8c13f714e80974296fb6e363f59b12e18
  git -C /tmp/surface-q93-replay apply --index /path/to/package/source/q93-forward.patch
  git -C /tmp/surface-q93-replay write-tree

The source manifest and resulting tree pin are in pins.json. Runtime replay scripts and their dependencies are under browser/tools and native/tools. Browser tools require Pillow as listed in requirements.txt. The archived Chrome profile is intentionally omitted.
