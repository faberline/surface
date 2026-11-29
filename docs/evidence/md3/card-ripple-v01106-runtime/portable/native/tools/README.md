# Material Card native screenshot replay

This replay uses the published Card verifier from Surface v0.1.12, with original
PNG retention for all three screenshot transports and an exact build stamp.
The two profiles use headless Metal for settled surfaces and keyboard. The
headless Gallery uses Reduce Motion and has no held pointer method. Animated
press evidence comes from real headless Chrome input. Live VoiceOver speech is
outside this run.

```sh
sh run.sh /tmp/Q106_ROOT REVISION /tmp/NEW_OUTPUT
```

The source SHA must match the build. The wide profile captures every variant in
both themes. The compact profile exercises dark mode, RTL, 200% text and
keyboard focus. The tool compares both independent replays and retains seven
original images per transport in each. The runner checks CoreGraphics windows
and reaps all four Gallery processes. No app has run from this kit yet.

[Original published Card verifier](https://github.com/faberline/surface/tree/d23c6994a20fb7210d4f5ddbe60cea719a0cb8d2/docs/evidence/md3/cards-v0.1.12/native)
