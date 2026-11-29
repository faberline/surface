# Material 3 Extended FAB press ripple runtime

An enabled Extended FAB paints a ripple inside its rounded face. The
browser checks the wave as it grows, cancellation of a touch press and
the static pressed tint under Reduce Motion. Keyboard focus retains its
shape and activation behavior.

Headless WebGPU passed 422 Material steps and
35,638 checks. Native replays preserved 36 PNGs and
verified matching Page.screenshot, CLI and MCP bytes for each capture.
The native images show settled layout and focus.

Use Python 3.12 and Pillow to read the proof.

    python3 -E -B portable/extended_fab_evidence.py verify --out portable --seal 4faaa7f5ee288525c094d0c7318d9bb7ce6e862216ba22cc43972943f6f4fe4f

[Google Extended FAB reference](https://github.com/material-components/material-components-android/blob/01531388117b6d3c77161ae5f72341eb42bad995/docs/components/ExtendedFloatingActionButton.md)
