# Session Record and Replay (`surface.replay.v1`)

`surface-app` (feature `devtools`, off by default) can record a deterministic
session of inputs, time, reduced-motion changes, and frames to a JSONL file and
replay it headlessly against a fresh `Application` instance using
`surface::testing::FixedMetrics`.

## Format

Each line is a JSON object:

1. **Header** (line 1):
   ```json
   {"schema":"surface.replay.v1","viewport":{"width":320.0,"height":240.0},"scale":1.0,"app":"DemoApp","measurer":"fixed-metrics-v1","redacted":false}
   ```
2. **Steps** (lines 2..N-1):
   ```json
   {"t_ms":16.0,"step":{"type":"event","event":{"type":"PointerDown","x":40.0,"y":16.0}}}
   ```
   Supported step types: `event` (`surface_devtools_protocol::InputEvent`),
   `key`, `activate`, `reduced_motion`, and `frame`.
3. **End** (last line):
   ```json
   {"type":"end","hash":"<FNV-1a 64 hex>","complete":true,"dom":"<export_dom() text>"}
   ```
   `hash` is the FNV-1a 64-bit hash over the newline-terminated header and step
   lines. Any edited, removed, or reordered step fails with
   `ReplayError::Edited`.

## Usage in tests

```rust
use surface::testing::FixedMetrics;
use surface_app::replay::{run, ReplayRecorder};
use surface_app::Runtime;

let mut rt = Runtime::new(MyApp::new())?;
rt.attach_replay(ReplayRecorder::new("MyApp", (320., 240.), 1.0));
// ... drive rt ...
let rec = rt.detach_replay().unwrap();
let jsonl = rec.finish(&rt)?;

let mut metrics = FixedMetrics;
let export = run(MyApp::new(), &jsonl, &mut metrics)?;
```

## Privacy and secrets

Replay files hold typed text (`Event::Text`, `Event::InputValue`, character key
presses) and the final `export_dom()` snapshot.

- `ReplayRecorder::save_to_file` creates files with `create_new(true)` and
  Unix permissions `0600`.
- Call `ReplayRecorder::with_redact(true)` to replace text payloads and omit
  the final DOM text; redacted recordings mark `"redacted": true` in the header
  and return `ReplayError::Redacted` on exact replay.
- Any session that observed `Runtime::wake` or `Runtime::apply` is marked
  `"complete": false` and fails with `ReplayError::Incomplete` unless
  `ReplayOptions { allow_incomplete: true }` is passed.
