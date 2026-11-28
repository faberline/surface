# Material 3 Tooltip motion

The run tested commit `e285c6a9899ef2eea5b2d604ccdbb0e21a21bb7b`, tree `e66ff6b5de445a0558e2c1e25539d93204cd500b` and 719 files.

Plain and rich tooltips scale and fade using Material motion. Escape retires the
accessible tooltip and its action before the visual exit ends. Rich focus
returns to its trigger. Reduce Motion skips the transition.

The workspace check passed 1,649 Rust tests
and three Wasm checks. Apple Metal passed 18 offscreen tests. Chrome WebGPU
passed 397 Material steps and 33,745
checks. The reader checked actual PNG pixels during entry, rest, exit and
dismissal. The compact dark RTL route also checked a live Reduce Motion change.

Native Gallery reproduced 30 PNGs across Page.screenshot,
CLI and MCP in two headless runs. It checked light, dark, and 320 dp at 200% text.
All 6 Gallery processes exited. It observed zero visible windows.
Native headless uses Reduced Motion. Native spoken output and physical touch
remain open. See the [earlier focus diagnostic](history/README.md).

Read back the record with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 22a2657a1f6b35aeb293f832a16ade07246b0a100914e2a0f6cdd735b2478a83
```

Restore the exact tested source from `portable/source/source.bundle`.

[Google Compose Tooltip guide](https://developer.android.com/develop/ui/compose/components/tooltip)
