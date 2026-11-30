Surface q92 v0.1.92 evidence

Exact source: 44defd0e44c6da6b0e5d28a44a9a5939d6edf0ff (tree 5de3ba361ef02f423905eefbeaa0320267490df6), sole parent b5a454c87ae9823584d4c24b03c0f6e3f75595c0 (tree dea43b705fb118653a7341e104104cfc5536095f). Source manifest SHA-256: 3ccefea132e5e46e7a760f69c805af1b310218275ec93e906f2af3473b117be8 (730 files). The source patch advances this exact parent to this source tree. q90 base pin: 499dd3979b2bf0a715bc04a290c626f85a9634c0 / 152995458477230601b6cdd53b2f4751e284094a.

This package contains the original stock and real-Metal logs, original GPU captures, the guarded headless Chrome reports and PNGs, and the repeated headless native reports and PNGs. It does not include compiled native binaries, the compiled WebAssembly output, Chrome's temporary profile, or an extracted source checkout. The stock and native manifests record hashes for those build outputs. The Git bundle contains the exact commit. The forward patch and source manifest let a reviewer verify the reconstruction from its parent.

The Browser evidence has 407 ordered Material steps and 34481 checks. The native evidence has 4 runs, 2 profiles, and 8 original screenshots. The Metal reader confirms 21 named tests on the recorded adapter. Readback does not prove spoken VoiceOver or physical-device input.

Offline integrity and semantic replay:
  python3 -E -B reproduction/readback_q92.py --root . --seal-sha256 <SHA256SUMS digest>

Source reconstruction in a throwaway checkout:
  git clone --no-checkout /path/to/package/source/source.bundle /tmp/surface-q92-replay
  git -C /tmp/surface-q92-replay checkout --detach b5a454c87ae9823584d4c24b03c0f6e3f75595c0
  git -C /tmp/surface-q92-replay apply --index /path/to/package/source/q92-forward.patch
  git -C /tmp/surface-q92-replay write-tree

The source manifest and resulting tree pin are in pins.json. Runtime replay scripts and their dependencies are under browser/tools and native/tools. Browser tools require Pillow as listed in requirements.txt. The archived Chrome profile is intentionally omitted.
