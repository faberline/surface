# Native headless Radio evidence

Run the exact Surface Gallery and DevTools binaries. The source, build and
config checks require their SHA-256 pins. Use wide light, wide dark, 320 dp
dark RTL at 200% text, and a wide generic forced-color preview.

The replay checks the labeled group, target size, disabled option, arrow
keys, and Tab and Space with an empty selection. It checks the selected mark
in each original screenshot. Two repeats use Page.screenshot, CLI and MCP.
The archive keeps and compares the output bytes from all three. The replay
samples visible windows and checks that it reaped each app process.

The forced-color preview uses a generic light palette. It does not change
macOS settings. Keyboard events enter the native Surface runtime through
DevTools. The replay does not play speech or use physical input.
