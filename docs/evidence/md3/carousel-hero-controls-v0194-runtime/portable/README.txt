Surface q94 v0.1.94 evidence

Exact source: d8a1466cb2f06cef326a08dc2ba7a82aa71093dd (tree 4f6a626fc1aea35505bc7988defcc88e39835fbd), sole parent fca0e96622d75d56705136e96a96775e043584eb (tree 2afa4f8ced0b907a42ec30f64de8ce35d6199815). Source manifest SHA-256: 18530a9a3a8a2d2ec09280f51288671112239042bac0bc8653a5bb63993bf178 (730 files). The source patch advances this exact parent to this source tree. q90 base pin: 499dd3979b2bf0a715bc04a290c626f85a9634c0 / 152995458477230601b6cdd53b2f4751e284094a.

This package contains the original stock and real-Metal logs, original GPU captures, the guarded headless Chrome reports and PNGs, and the repeated headless native reports and PNGs. It does not include compiled native binaries, the compiled WebAssembly output, Chrome's temporary profile, or an extracted source checkout. The stock and native manifests record hashes for those build outputs. The Git bundle contains the exact commit. The forward patch and source manifest let a reviewer verify the reconstruction from its parent.

The Browser evidence has 411 ordered Material steps and 34767 checks. The native evidence has 4 runs, 2 profiles, and 12 original screenshots. The Metal reader confirms 21 named tests on the recorded adapter. Readback does not prove spoken VoiceOver or physical-device input.

Offline integrity and semantic replay:
  python3 -E -B reproduction/readback_q94.py --root . --seal-sha256 <SHA256SUMS digest>

Source reconstruction in a throwaway checkout:
  git clone --no-checkout /path/to/package/source/source.bundle /tmp/surface-q94-replay
  git -C /tmp/surface-q94-replay checkout --detach fca0e96622d75d56705136e96a96775e043584eb
  git -C /tmp/surface-q94-replay apply --index /path/to/package/source/q94-forward.patch
  git -C /tmp/surface-q94-replay write-tree

The source manifest and resulting tree pin are in pins.json. Runtime replay scripts and their dependencies are under browser/tools and native/tools. Browser tools require Pillow as listed in requirements.txt. The archived Chrome profile is intentionally omitted.
