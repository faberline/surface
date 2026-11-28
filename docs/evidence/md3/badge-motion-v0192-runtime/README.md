# Material 3 Badge acknowledgement motion

Source commit  has tree  and 721 files.

The optional BadgeMotion fades the old badge after acknowledgement.
The owner's accessible name changes immediately. The same control keeps
its focus and hit target. The badge contributes no extra focus stop.
The fade can reverse. Reduce Motion removes the badge immediately.

The original run produced 8 native PNGs with byte parity across
Page.screenshot, CLI and MCP. It exercised wide light and 320 dp dark RTL with
200% text. Chrome WebGPU passed 401 Material steps. The runtime folder includes
paint phase captures, original outputs, and the full workspace and Metal logs.

Use Python 3.12 and Pillow 12.3.0 to read back the record.



Restore the tested source from .

[Published Material Badge review](source-review.md)
· [Metal test history](history/README.md)
