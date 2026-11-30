# Surface v0.1.92 Badge short-label runtime evidence

The tested commit is 44defd0e44c6da6b0e5d28a44a9a5939d6edf0ff. Its tree is 5de3ba361ef02f423905eefbeaa0320267490df6 and its parent is b5a454c87ae9823584d4c24b03c0f6e3f75595c0. The package contains the source bundle and verifies all 730 source files.

The check script passed 1,673 Rust tests and three Wasm checks. The offscreen Apple M1 Max tests passed 21 real Metal tests, including intermediate Badge fade pixels and retained owner focus.

The two native profiles ran twice. They captured eight original PNGs with no visible windows. Page.screenshot, the CLI, and MCP returned the same PNG bytes. Tab and Enter cleared the Badge while the owner kept its focus and position.

Chrome WebGPU passed 407 ordered Material steps and 34481 checks. Steps M407 and M408 cover the visible short label, full accessible owner name, and forced system colors in compact dark RTL.

Live VoiceOver speech, physical touch, and native Gallery motion remain open for the Badge family.

Readback and reconstruction commands are in [portable/README.txt](portable/README.txt). The SHA-256 of portable/SHA256SUMS is 79a149088973eef47ccde0822cad67ca69f6196bea631850276493fe1e8e3b4c.
