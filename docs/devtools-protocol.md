# Devtools protocol wire types

The crate `surface-devtools-protocol` holds the wire types of the Surface
devtools protocol. It is data and serde only. It depends on `serde` and
`serde_json`, and on no other crate. The executor in `surface-app` and the
native transport in `surface-platform` use it, both behind `devtools`. The design is
in [observability.md](observability.md) and
[decision 0002](decisions/0002-devtools-protocol.md).

## Framing

Newline-delimited JSON. One value per line.

- Request: `{"v":1,"id":7,"method":"Trace.read","params":{}}`
- Reply, ok: `{"id":7,"ok":true,"result":{}}`
- Reply, error: `{"id":7,"ok":false,"error":{"code":"unknown_method","message":"..."}}`
- Event: `{"event":"Trace.record","seq":3,"params":{}}`

`params` is optional on input and defaults to `{}`.

A reply holds `result` when `ok` is true and `error` when `ok` is false.
A line with both, or with neither, is rejected on parse.

Request ids are integers from 0 to 2^53 - 1 (`MAX_ID`), so a JavaScript
client holds them exactly. The crate does not check the cap. Id 0 is a legal
id; it is also the id of the error reply when the request id cannot be read.

## Version

One integer major version, `VERSION = 1`. A request with another `v` gets
`unsupported_version`. Unknown fields in the envelope and in `params` are
ignored. An unknown method gets `unknown_method`.

`parse_request(line)` applies these rules in this order:

1. Not JSON, no integer `id`, no integer `v`, or a wrong envelope shape:
   `invalid_params`. When the id cannot be read, the reply id is 0.
2. `v` is not `VERSION`: `unsupported_version`.
3. The method is not in `METHODS`: `unknown_method`.

`METHODS` lists the methods the crate knows. Later issues add to it.

## Paint and DOM inspection extras

- `Paint.displayList {owner?: string}` returns the `surface.paint.v1` export
  of the last rendered frame (`schema`, `viewport`, `ops`), or `not_ready`
  (`"no current frame"`) before a frame is current. When `owner` is set, only
  ops whose `owner.id` matches are returned.
- `DOM.bindings {}` lists each bound node's `id`, active handler kinds
  (`activate`, `input`, `value`, `roving`, `dismiss`, `key`, `context`),
  `read_only`, and `stick` without exporting message values or closures.
- `DOM.scopes {}` returns `scopes` (outermost first, each with `id` and
  `restore`), `active` (innermost scope id or `null`), and `modal_outside`.
- `Layout.textLines {id?: string}` returns `nodes` (for all text nodes or one
  `id`), each with `id` and `lines` (`text_range: [start, end]` in UTF-8 bytes,
  `bounds: {x, y, width, height}`, and `baseline`). Requires a text measurer
  via `Runtime::execute_devtools_measured`; `Runtime::execute_devtools`
  returns `not_ready` (`"no measurer"`).
- `DOM.style {id: string}` returns `id`, `declared` (from `Runtime::dom`),
  `presented` (from the last rendered `PaintFrame::dom`), and `animating`
  (`declared != presented`), or `not_ready` (`"no current frame"`) before a
  frame is current and `missing_node` for an unknown `id`.
- `Input.dispatch {events: [InputEvent, ...]}` (or `{event: InputEvent}`)
  validates all events before mutating state (1..=256 events, finite
  coordinates, scroll deltas within ±100000, text <= 64 KiB, grapheme-boundary
  editor offsets) and runs them through `Runtime::dispatch`, returning
  `{"handled":[bool,...],"messages":n,"rejected_at":null}`.
- `Wait.idle {timeout_ms?}`, `Wait.node {id, state, timeout_ms?}`, and
  `Wait.text {id?, equals?, contains?, timeout_ms?}` wait non-blockingly in the
  host event loop (default 5000 ms, max 30000 ms), returning
  `{"waited_ms":t,"frames":n}` when satisfied or `timeout` with the last
  observed reason. Non-wait requests keep the 5 s host timeout; wait requests
  use `timeout_ms + 2 s` on the native transport and `timeout_ms + 3 s` in the
  CLI client.

## Error codes

`unsupported_version`, `unknown_method`, `invalid_params`, `unauthorized`,
`not_ready`, `missing_node`, `disabled`, `outside_modal`, `too_large`,
`timeout`, `action_failed`, `host_timeout`, `host_closed`, `render_failed`.

## Capabilities

`Devtools.capabilities` returns `version`, `domains`, `methods`, `limits`
(`request_bytes` 1 MiB, `response_bytes` 16 MiB, `ring_size` 4096) and
`schemas` (`surface.dom.v1`, `surface.trace.v1`, `surface.paint.v1`).
`Capabilities::current()` describes the crate. A host may narrow it.

## Cell grids in DOM results

`DOM.snapshot` and `DOM.query` add one optional field, `cell_grid`, to a node
that has a [`CellGrid`](decisions/0003-terminal-cell-grid.md). In a snapshot
it is `result.dom.nodes[i].cell_grid`. In a query it is
`result.matches[i].node.cell_grid`. A node without a grid has no such field,
and its JSON is the same as before. The protocol version and the schema name
do not change.

```json
"cell_grid": {
  "columns": 10,
  "rows": 3,
  "text": "$ ls\n中文 a\n",
  "cursor": { "column": 5, "row": 1, "shape": "Block" }
}
```

| Field | Contents |
| --- | --- |
| `columns`, `rows` | The size of the grid in cells |
| `text` | `CellGrid::text`: the rows from the top, joined with `\n` |
| `cursor` | `column`, `row` and `shape`, or `null` when the grid shows no cursor |

- Each row loses its trailing spaces. An empty row is an empty line, so the
  text has `rows - 1` newlines when no cell holds a newline character.
- A wide character (`CellFlags::WIDE`) appears once. The cell after it adds
  nothing: a glyph in that cell is not in the text. A position in a row of
  `text` is therefore not a column number.
- A cell with `'\0'` is a space.
- `cursor.column` and `cursor.row` count cells from zero, as the application
  set them. They are not checked against the size of the grid, so the cursor
  can be outside it. `shape` is `Block`, `HollowBlock`, `Bar` or
  `Underline`.
- There are no colors, flags or cells.

**The text can contain private content**, such as everything on a terminal
screen. It is only in these two devtools results, and so also in
`ui_snapshot` and `ui_query` of the
[application bridge](application-bridge.md). Both need the `devtools`
feature, which is off by default. `Runtime::export_dom`, `Runtime::snapshot`,
trace records and paint exports do not contain it.

Who can read it depends on the transport:

- The devtools socket and the native application bridge need the token from
  their session file.
- The web application bridge has no token. Each web build with the
  `devtools` feature installs `window.__jet_bridge`, and any script on that
  page can call it and read the text. A web build for real users must not
  turn on `devtools` when a grid can show private content.

A 250 by 70 screen of CJK text gives a snapshot reply of about 30 KB. The
16 MiB response cap is a limit of the devtools socket only. There, a very
large grid can pass it, and the reply is then `too_large`. The application
bridge has no response cap, native or web.

## Trace record (`surface.trace.v1`)

`TraceRecord` has the fields `seq`, `frame`, `kind`, `t_ms`, `dur_ms`, `data`,
in this order. `kind` is one of `Input`, `Message`, `Update`, `Rebuild`,
`Layout`, `Paint`, `Present`, `Error`. `t_ms` and `dur_ms` are finite numbers. The recorder must never emit NaN or
infinity: `serde_json` writes them as `null`, and the read side rejects
`null` for these fields, so one bad value would make the whole line
unreadable. The same rule holds in the recorder (#125). The trace recorder (#125) exports the
same lines; its fixture must be checked against this one.

## Input mirror

`InputEvent`, `EditKey` and `ImeEvent` mirror the input events of
`surface_app::Event`. They are tagged with `"type"` in snake case. `Text(String)`
and `Ime(ImeEvent)` become struct variants (`{"type":"text","text":"a"}`),
because an internally tagged enum cannot hold a bare string. The crate has no
conversion to `Event`; that needs `surface-app` and comes with the executor.

## Native transport

A native app built with the `devtools` feature serves the protocol on a
loopback socket when `SURFACE_DEVTOOLS_SESSION=<path>` is set (#131). The
code is `crates/surface-platform/src/devtools/native_protocol.rs`. It is
native only; there is no web transport yet. Without the feature nothing
listens and `surface-platform` does not depend on this crate.

- The listener binds `127.0.0.1:0` only. Each start makes a new 32-byte
  random token.
- The session file is created with `create_new` and mode 0600. An existing
  file is never overwritten: the app fails to start and the file is kept.
  On a normal exit the app removes the file if it still holds its own token
  and pid. It holds one JSON object:
  `{"protocol":"surface-devtools","version":1,"endpoint":"127.0.0.1:<port>","token":"<64 hex>","pid":<pid>,"application":"<title>"}`.
- The jet bridge (`SURFACE_BRIDGE_SESSION`) is separate. Both may be set at
  once; each has its own listener, token and session file.
- A connection carries many requests. Each request is one line of the
  envelope above with one more field, `"token"`. A wrong or missing token
  gets `unauthorized` and the connection closes. The token is checked before
  anything else runs.
- Requests on one connection run in order. Each runs on the window event
  loop. The host runs its own methods and forwards other requests to
  `Runtime::execute_devtools`. The host draws first, so queries
  see current geometry, and draws again after a mutating method
  (`surface_devtools_protocol::is_mutating`: `Action.*` and `Input.*`). Before
  the renderer exists the reply is `not_ready`. The host waits at most 5 s
  for the event loop, then replies `host_timeout`.
- Request cap 1 MiB per line. A longer line gets `too_large` with id 0, then
  the connection closes, because the stream cannot be resynced.
- Response cap 16 MiB per line. A larger reply is replaced by `too_large`
  with the request id, and the connection stays usable.
- Not JSON or no integer id: `invalid_params` (id 0 when the id cannot be
  read). Version and method checks are the executor's.
- A connection with no complete line for 60 s is closed. At most 8
  connections are open at once.

Example with a shell (`jq` reads the session file):

```sh
token=$(jq -r .token "$SURFACE_DEVTOOLS_SESSION")
port=$(jq -r .endpoint "$SURFACE_DEVTOOLS_SESSION" | cut -d: -f2)
printf '{"v":1,"id":1,"method":"Devtools.capabilities","token":"%s"}\n' "$token" | nc 127.0.0.1 "$port"
```

The e2e suite `devtools-native` (`cargo xtask web e2e devtools-native`)
starts the native gallery with both session files and checks this over raw
TCP.

## Log facade (`SURFACE_LOG` & `Trace.read` `kinds` filter)

When a native app is launched with `SURFACE_LOG=<level>` (for example `debug`
or `warn`, with the `devtools` feature enabled), `surface-platform` installs
`surface_app::trace::LogSink` as the process-wide `log` logger. Log records
from Surface and the application are drained into the active trace ring as
`kind: "Log"` records (`data: {"level", "target", "message"}`). Clients can
filter `Trace.read` with `params.kinds` (for example `["Log"]`) or via the CLI
flag `surface-devtools trace read --kind Log`. Without `SURFACE_LOG`, no logger
is installed and log calls add zero allocations.

## Push trace subscription (`Trace.subscribe`, `Trace.unsubscribe`, `trace follow`)

Clients can subscribe to live trace records on a persistent native TCP
connection without polling:

- `Trace.subscribe` (`params: {after_seq?: u64, kinds?: [string]}`) replies
  with `{"subscribed": true, "next_seq": n}` and then streams newline-delimited
  events on the same connection:
  - `{"event":"Trace.record","seq":n,"params":<TraceRecord>}`
  - `{"event":"Trace.dropped","seq":n,"params":{"count":k}}` (when `after_seq`
    is older than the ring, or with `"reason":"slow_consumer"` if the
    1024-event outbound queue overflows and closes the slow connection)
  - `{"event":"Trace.stopped","seq":n,"params":{}}` (when `Trace.stop` runs)
  - `{"event":"Trace.closed","seq":n,"params":{}}` (when the app exits)
- `Trace.unsubscribe` ends the subscription on the connection.
- At most 4 of the 8 connections may be subscribed at once. Subscribed
  connections are exempt from the 60 s idle close.
- CLI: `surface-devtools trace follow [--after-seq n] [--kind K] [--count n] [--timeout-ms t]`.
  MCP stays request/reply only.

## Native screenshots

`Page.screenshot` returns a PNG of the last frame the native host presented.
It uses the logical layout of the window or headless viewport and includes
live raster images. DOM and `surface.paint.v1` exports omit raster pixels.
Check `Devtools.capabilities` for screenshot support.

```json
{"v":1,"id":8,"method":"Page.screenshot","params":{"max_side":1200},"token":"<session token>"}
```

`scale` is output pixels per logical unit. It defaults to the window
scale, or 1 in headless mode. `max_side` limits the longer edge. It
defaults to 4096 and accepts 1 through 8192. The result contains
`format` (`"png"`), `width`,
`height`, the effective `scale`, and `data_base64`.

A window without a drawable frame returns `not_ready`. A failed render
or PNG encoding returns `render_failed`. If the PNG would exceed the
response cap, the reply uses `too_large` and suggests a smaller
`max_side`. The application returns the PNG in the reply. It writes no
screenshot file.

### Headless native Gallery

Launch the Gallery with `--headless` to test without a window.
It uses the native GPU, a fixed logical viewport, and Reduce Motion.
The authenticated session supports semantic input, DOM snapshots, and
PNG capture. Each request first runs `Application::wake`, so background
output is visible without input. OS input and platform accessibility need a windowed test.

Set `CARGO_TARGET_DIR` as required by the local Rust build instructions.
Build the Gallery and the client, then run them from the same shell.

```sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools \
    --features surface-material-gallery/devtools --bins
surface_session_dir=$(mktemp -d /tmp/surface-headless.XXXXXXXX)
export SURFACE_DEVTOOLS_SESSION="$surface_session_dir/session.json"
"$CARGO_TARGET_DIR/debug/surface-material-gallery" --headless --width 320 --height 480 &
surface_gallery_pid=$!
trap 'kill "$surface_gallery_pid" 2>/dev/null || true' EXIT
for attempt in $(seq 1 100); do
    test -s "$SURFACE_DEVTOOLS_SESSION" && break
    sleep 0.1
done
"$CARGO_TARGET_DIR/debug/surface-devtools" page screenshot \
    --out "$surface_session_dir/gallery.png"
```

The same session works with `surface-devtools mcp` and its
`page_screenshot` tool.

Run `cap cargo xtask web e2e devtools-headless` to check semantic input
and compare PNGs from the raw API, CLI and MCP.

## Client: `surface-devtools`

The crate `surface-devtools` (`crates/surface-devtools`, #132) is a CLI and
an MCP server in one binary. It uses the protocol crate and small
dependencies for JSON, base64 and file output. It speaks the native
transport above.

```sh
cap cargo build --locked -p surface-devtools
export SURFACE_DEVTOOLS_SESSION=/path/to/session.json   # or --session <file>
surface-devtools capabilities
surface-devtools dom snapshot
surface-devtools dom query --role Button --name Save
surface-devtools action activate <id>
surface-devtools action fill <id> <text>
surface-devtools action set-value <id> <number>
surface-devtools action key tab [--extend] [--by-word]
surface-devtools page screenshot --max-side 1200 --out surface.png
surface-devtools mcp
```

- A screenshot command with `--out` writes a private PNG to a new
  file and returns the metadata. If the file exists, the command fails.
  Omit `--out` to print the JSON result with `data_base64`.
- Output is the JSON `result` on stdout. Exit codes: 0 ok; 1 protocol error,
  with the error code on stderr; 2 usage error; 3 session, app or
  connection failure.
- Stale session: a pid that is not running, or a refused connection, gives
  a message that names the session file and says the app is not running.
  The client never sends a request again. A request that may have reached
  the app and got no reply is reported, not retried.
- The token goes only to a loopback address from the session file. Any
  other endpoint is refused before a connection is made.
- `mcp` serves MCP over stdio (hand-written JSON-RPC: `initialize`,
  `tools/list`, `tools/call`, one JSON message per line). There is one tool
  per method in `Devtools.capabilities` of the connected app, named in snake
  case (`DOM.snapshot` is `dom_snapshot`, `Action.setValue` is
  `action_set_value`). Descriptions come from the capabilities. A tool call
  is forwarded only when its method is listed there. A protocol error is a
  tool result with `isError: true`.
- The MCP tool `page_screenshot` accepts optional `scale` and `max_side`.
  It returns an `image/png` content block followed by a text block with
  the image metadata.
- The command layer uses a small `Connection` trait. Native TCP is the only
  implementation; a web transport is out of scope until decision 0001 D-B
  lifts.

`METHODS` and `parse_request` in the protocol crate do not yet list
`DOM.snapshot`, `DOM.query` and `Action.*`, which the executor serves. The
client does not use that list: it works from `Devtools.capabilities` at run
time.

The e2e suite `devtools-native` drives the app through this binary and
checks raw, CLI and MCP screenshots. `cargo xtask web e2e` builds it first.
