# Surface v0.1.90 Badge motion runtime checks

Candidate 7394bff906317ea827e4a245a520e335342c49e4 uses source tree b7cabdec9ea915905c2975b646a0fb85aca51134 on top of Tabs badge merge 9824615e6e6e3078c4da944f95a46ca64e9a30bc.

Local validation passed 1,659 Rust tests, three WebAssembly checks, and
18 Metal tests on an Apple M1 Max. The headless native Gallery verified
focus and acknowledgement in light and dark right-to-left layouts. Eight
original captures match across Page.screenshot, CLI and MCP. No window
became visible.

Headless Chrome WebGPU passed all 403 Material steps and 34068 checks.
M403 and M404 cover the decorative exit fade, reduced motion,
uninterrupted focus, and the updated accessible button name after clearing.
The package keeps a duplicate textbox failure from the earlier source
and labels it as historical. The Badges family remains partial.

Read back the retained records using Python 3.12 and Pillow.

    python3 -E -B portable/readback.py --root portable --seal 7334f80367de0c19baeebb13dd1633f17bd6f16b705c34a0167d19aeb747e73b
