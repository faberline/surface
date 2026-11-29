# Surface v0.1.90 Badge motion runtime checks

Candidate ce406bdba28599fda0e95f7e2fb5c0dc6f455b35 uses source tree 152995458477230601b6cdd53b2f4751e284094a on top of main 4f4b2d354f173a4e902c99110b8edcd961bc2e3f, which includes the macOS media viewer changes from #272.

Local validation passed 1667 Rust tests, three WebAssembly checks, and
20 Metal tests on an Apple M1 Max. The headless native Gallery verified
focus and acknowledgement in light and dark right-to-left layouts. Eight
original captures match across Page.screenshot, CLI and MCP. No window
became visible.

Headless Chrome WebGPU passed all 403 Material steps and 34068 checks.
M403 and M404 cover the decorative exit fade, reduced motion,
uninterrupted focus, and the updated accessible button name after clearing.
The package keeps a duplicate textbox failure from an earlier source
and labels it as historical. An earlier full runtime check belongs to the
prior PR head. The Badges family remains partial.

[Earlier runtime record](https://github.com/faberline/surface/tree/34a3879ff35a731a3796704c62a55dd10f0a16fb/docs/evidence/md3/badge-motion-v0190-runtime)

Read back the retained records using Python 3.12 and Pillow.

    python3 -E -B portable/readback.py --root portable --seal 3859590b15df61ec0e1c60c3d46c4d16504e4edd3840e1ce5757a6ab0c64b168
