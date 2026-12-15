# Trace recorder (`surface.trace.v1`)

Item O1 of [observability.md](observability.md). Issue #125.

`Runtime` can record a bounded, ordered trace of what it did for each
frame. The trace is plain Rust data with a JSON-lines export. It is for AI
agents and tests. There is no protocol, transport or host change yet.

## Feature

The recorder is behind the `surface-app` feature `devtools`, off by
default. It adds no dependency.

- Feature off: `Runtime` has no trace field and no hook code.
- Feature on, no recorder attached: each hook is one `Option` branch. It
  does not allocate.
- Recorder attached: the ring is allocated when the recorder is created.
  Writing a record does not allocate, except for the `describe` text and
  error messages.

`crates/surface-app/tests/trace_alloc.rs` proves the last two rules with a
counting global allocator. 100 click and render cycles allocate exactly
`CYCLE_ALLOCS` times, with and without the feature, and with a recorder
attached.

## API

```rust
use surface_app::trace::Recorder;

// The host supplies the clock in milliseconds. surface-app never reads time.
let recorder = Recorder::new(Box::new(move || now_ms()));
runtime.attach_trace(recorder);          // start
let read = runtime.trace().unwrap();     // borrow
for record in read.records_after(Some(last_seq)) { /* ... */ }
let text = read.export_jsonl();          // all held records
let recorder = runtime.detach_trace();   // stop; keeps the records
```

- `Recorder::new` keeps 4096 records (`DEFAULT_CAPACITY`).
  `Recorder::with_capacity` sets another size. When the ring is full, the
  oldest record is dropped.
- `records_after(None)` reads everything held. `records_after(Some(n))`
  reads records with `seq > n`. A cursor older than the ring returns what
  is left.
- `Recorder::record_present(t_ms, dur_ms)` is for the host. The native
  host calls it whenever a recorder is attached, whether via
  `SURFACE_TRACE` or via `Trace.start` over the devtools protocol.
- Over the devtools protocol (`Trace.start`, `Trace.read`, `Trace.stop`),
  the host installs a clock factory via `Runtime::set_trace_clock`.
  `Trace.start {capacity?}` attaches a new ring (default 4096, max 65536)
  and fails with `action_failed` if one is already running. `Trace.read
  {after_seq?, limit?}` returns `records` (default limit 1000, max 10000),
  `next_after_seq`, `more`, and `dropped`, returning `too_large` with a
  fitting limit hint if the encoded array exceeds the response cap minus
  64 KiB. `Trace.stop` detaches and discards the ring.

## Records

Each record has `seq`, `frame`, `kind`, `t_ms`, `dur_ms` and `data`.

- `seq` starts at 0 and rises by one per record, also across a wrap.
- `frame` is the frame id. It moves on after the `Paint` record of a
  `render`. Input, message, update and rebuild records belong to the frame
  that the next `render` finishes.
- `t_ms` is the start time and `dur_ms` the duration, from the recorder's
  clock. Both are always finite. A non-finite `t_ms` repeats the previous
  record's `t_ms` (0.0 for the first record). A non-finite or negative
  `dur_ms` becomes 0.0, for example when the clock runs backwards.

| Kind | Written by | `data` |
| --- | --- | --- |
| `Input` | `dispatch`, `key`, `activate` | `event`, `id`, `x`, `y` |
| `Message` | `flush`, before `Application::update` | `ordinal`, `text`, `source` |
| `Update` | `flush`, around `Application::update` | `{}` |
| `Rebuild` | the view rebuild | `nodes` |
| `Layout` | `render`, layout and reveal (see below) | `nodes` |
| `Paint` | `render`, motion and display list | `ops` |
| `Present` | the host | `{}` |
| `Error` | an `AppError` from an input call, `flush` or `render`; a host error (see Host trace file) | `message` |
| `Log` | drained from `LogSink` when `install_logger` / `SURFACE_LOG=<level>` is active | `level`, `target`, `message` |

The `Layout` span starts before the text-editing layout pass
(`layout_editing`). It includes the reveal step, which scrolls the focused
node's scroll ancestors so the node is visible, and the relayout after it. It ends before motion and the display list,
which are in the `Paint` span.

### Input

`event` is the `Event` variant name, `"Key"` for `Runtime::key` and
`"ActivateId"` for `Runtime::activate`. `id` is the stable id the input
names (`ImeFor`, `SetValue`, `ActivateId`), else `null`. `x` and `y` are
set for pointer and scroll events. Typed text is not recorded.

A call nested in another input call writes no `Input` record. For example,
a roving group that activates on arrow keys writes one `Edit` record.

### Message

- `ordinal` counts messages in the frame from 0.
- `text` is `Application::describe(&message)`. The default returns `None`.
  `describe` is called only while a recorder is attached. It adds no trait
  bound on `Application::Message`.
- `source` is the binding that produced the message: `{"id", "handler"}`.
  `handler` is `press`, `input`, `value`, `key` or `dismiss`. It is `null`
  for a message from `Runtime::apply` or posted through `Queue`, including
  posts from inside `update`.
- `dur_ms` is always 0. The record marks when the message was taken from
  the queue. The time spent in `Application::update` is in the `Update`
  record that follows it.

Known limits:

- `Runtime::set_value` and `Runtime::cut_selection` called directly by the
  host write no `Input` record of their own. `cut_selection` goes through
  `dispatch`, so it writes an `Edit` record. A direct `set_value` writes its
  message with no source, and its errors are not recorded.
- During a slider drag the source is the focused slider. For `Cancel` and an
  outside click, the source is the open modal panel.
- `Runtime::set_reduced_motion` writes no record. A trace does not show
  when reduced motion was turned on or off.

## JSON lines

`Recorder::export_jsonl` writes one record per line, with a fixed field
order. Strings are escaped by `serde_json`. The export never contains
`null` times: `t_ms` and `dur_ms` are guarded when the record is written
(see Records).

```json
{"seq":2,"frame":0,"kind":"Message","t_ms":4.0,"dur_ms":0.0,"data":{"ordinal":0,"text":"Bump","source":{"id":"ok","handler":"press"}}}
```

The full pinned fixture is `CLICK_JSONL` in
`crates/surface-app/tests/trace.rs`.

## Host trace file

Item O5, issue #129. The native host can write the trace to a file. It
needs the `surface-platform` feature `devtools` (which turns on
`surface-app/devtools`). The environment variable alone does nothing in a
build without that feature.

```sh
SURFACE_TRACE=/path/to/trace.jsonl cargo run -p surface-material-gallery --features devtools -- --smoke
```

- `SURFACE_TRACE` unset or empty: no recorder, no file.
- Set: the host attaches a `Recorder` with its own clock and writes JSON
  lines. The file is created with `create_new` and mode 0600 (Unix). A file
  that exists is an error naming the path; it is not overwritten. The run
  fails before the window opens.
- The host writes new records after each presented frame, on a host error
  and when the loop exits. The file is not limited to the ring size.
- `Present` spans from just before `renderer.render` to just after
  `frame.present()`. It covers CPU time only, not GPU time. It has the
  frame id of the `Paint` that came before it.
- A host error writes an `Error` record. If the runtime already recorded
  the same message, no second record is written.
- `t_ms` of all records, including `Present`, is milliseconds since the
  file was created.
- wasm32 compiles with the feature and writes nothing.

## Not in this item

- Wire types and the protocol crate (O4).
- Reading the trace over a transport (O9), the `log` facade (O16) and
  replay (O15).
