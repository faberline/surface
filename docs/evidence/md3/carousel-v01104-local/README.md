# Carousel v0.1.104 local preview

Exact tested commit 469065889f163f31c9b13e47c7c076e94f270ee7, tree b52e72c31dd0641d0a01f13b081bafcffc2000ba. This preview uses the provisional Progress Indicators base. Its release depends on the earlier families landing first.

The workspace passed 1,729 Rust tests, provenance, format, Clippy and three WebAssembly checks. Apple Metal ran 23 separate offscreen renderer, cache and text-selection tests. The manual clipboard test did not run. The first compile stopped because the Gallery kept two artwork access items private. The final source shares those items inside the Gallery crate.

Native Metal tested wide light Hero Center and compact dark RTL Full Screen at 200 percent. The artwork and pagination runners each replayed both profiles twice. Page.screenshot, CLI and MCP produced matching PNG bytes. The native receipts check the focus perimeter, action, page status, source crop, and both rounded and square clips.

Chrome WebGPU passed 441 ordered Material steps and 37,084 checks. M431/M432 cover settling and Reduced Motion. M435/M436 cover visible named pagination. M437/M438 cover rounded artwork, focus and input. Its guarded run recorded zero visible windows. The independent artwork reader verifies the current Primary focus pixels against the same Gallery run's verified theme sample. It uses the final Full Screen selection and accounts for the browser header in the 320 dp image. The original pixels and runner log are preserved.

## Check and reproduce

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/tools/readback.py browser/captures
```

Use Python 3 and Pillow for the independent capture reader. The source, build command, and recorded paths are in build. The two native runners and original receipts are in native. The browser command and input hashes are in browser/invocation.json. The replay commands record their original scratch paths; use a fresh path and new pins for another run.
