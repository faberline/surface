# Material 3 App bar Badge runtime evidence

Surface commit `b662e348878545ca15a3d3f89b6a17cb9ed2d6e0`, tree `c4def34510d17dc06720d7a1c13a3f17daa88ec7`,
adds the Gallery App bar sample. The actions keep their 48 dp targets. Their
24 dp artwork carries a dot or a count. The owner supplies the complete
localized name and clears its own status.

The stock headless Chrome WebGPU run passed 413 Material
steps and 34,923 checks. M413 and M414 verify pointer and keyboard
acknowledgement, owner names, colors and original light and compact dark RTL
screenshots at 200% text. Four native runs reproduced 12 captures. Each
capture has identical PNG bytes from Page.screenshot, CLI and MCP.

The earlier M413 pilot found that the count covered too much of the Inbox
artwork. The Gallery offsets the count 8 dp farther toward the trailing edge.
The portable record retains the original failed pilot log.

Use Python 3.12 and Pillow to read back the exact native, Browser and build record.

```sh
python3 -E -B portable/readback.py --root portable --seal 99987236e503447c580c9bd7948eb84b5789f5a6d95ca2fc19e3ad397137c256
```

[Material Badges specification](https://m3.material.io/components/badges/specs)
