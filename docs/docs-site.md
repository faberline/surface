# Docs site

Status: **planned, not built** (2026-12-19). Tracked in
[issue 474](https://github.com/chrischeng-c4/surface/issues/474).
Items marked **Proposed** are choices that the owner has not approved yet.

## Goal and reader

The reader is a developer who uses Surface, or who decides whether to use it.
On the site, the reader can find each Material component, operate the real
component, see its states, and copy Rust code that compiles.

The site shows what the code does now. It does not show planned behavior.

## Three kinds of page

| Page | Content | Source |
| --- | --- | --- |
| Home | What Surface is, the HTML and WebGPU forms of a component, how to add the crates | Text written for the site, checked against the [README](../README.md) and [consuming](consuming.md) |
| Component overview | All families in groups, with the status of each track | [`material-coverage.json`](material-coverage.json) for the families and the status |
| Component page | One for each family, Button first | See below |

The status on a page comes from the three tracks in the JSON file:
`canvas_native`, `canvas_web` and `html`. The page also shows what the status
words mean (`statuses`) and what no run covers (`not_run`). Nobody writes a
status by hand.

A component page has these parts.

| Part | Source |
| --- | --- |
| HTML version | Builders in [`surface-material-html`](../crates/surface-material-html/src/lib.rs), run when the site is built. CSS and `surface-elements.js` from the same crate |
| WebGPU version | Components in [`surface-material`](../crates/surface-material/src/lib.rs), with the demo from [`examples/material-gallery`](../examples/material-gallery/src/lib.rs) |
| States and variants | The same Rust calls as the two versions |
| Rust code | Sample files that CI compiles |
| Usage and accessibility notes | Text for the site, checked against the family's spec in [`material-web/`](material-web.md) and the code |
| Status and links | `material-coverage.json` |

The JSON file has an `id` for each family. It has no display name and no
group.

**Proposed:** the site crate holds a table of name and group for each `id`. A
test fails when an `id` has no entry or an entry has no `id`. Every family
then has a page from the start. A family without a demo yet shows its status
and says that the demo is not built.
Alternative: add `name` and `group` to the JSON file. That keeps one list, but
puts site text in an evidence record.

## Where the site code lives

Today the gallery is one app. It has one state for all demos, its demo modules
are private, and its wasm library starts itself
([`lib.rs`](../examples/material-gallery/src/lib.rs)). Its
[page](../examples/material-gallery/web/index.html) is one full-window canvas.

**Proposed:** a new package, `examples/docs-site`. It holds the page
generator, the sample files and the wasm entry for the previews. It uses the
gallery as a library. The gallery needs two small changes for that:

- a public way to run one component demo alone;
- its `#[wasm_bindgen(start)]` behind a feature, so that the site's wasm module
  does not start the whole gallery.

Reason: the gallery and its browser tests stay as they are, and the site can
build many HTML pages.
Alternative: add a docs mode to the gallery. It needs no new package, but one
app then serves two purposes, and the gallery would also depend on
`surface-material-html`.

## HTML and WebGPU on one page

The two versions are side by side. On a narrow screen, the WebGPU version is
below the HTML version. The HTML version is normal HTML in the page. The WebGPU
version is a canvas that the site mounts with `surface_platform::mount`
([embedding](web-embed.md)).

**Proposed:** one canvas on each component page. It shows the live preview and,
below it, the states and variants.
Reason: each mounted app has its own GPU device and fonts
([embedding](web-embed.md), [architecture](architecture.md)). One canvas is one
device and one start result to handle.
Alternative: one canvas for each example. The layout matches the HTML side more
closely, and `mount` allows it, but the cost grows with each example.

## Controls

One set of controls drives both versions.

| Control | Values for Button | HTML version | WebGPU version |
| --- | --- | --- | --- |
| Variant | Elevated, Filled, Tonal, Outlined, Text | `ButtonAppearance` of the HTML crate | `ButtonAppearance` of the canvas crate |
| Size | Extra small, Small, Medium, Large, Extra large | `ButtonSize` of the HTML crate | `ButtonSize` of the canvas crate |
| Shape | Round, Square | `ButtonShape` of the HTML crate | `ButtonShape` of the canvas crate |
| Density | 0, -1, -2, -3 | `data-sm-density` on the preview container | `Theme::with_density` |
| Theme | Light, dark | CSS `color-scheme` on the preview container | `Theme::light()` or `Theme::dark()` |
| Disabled | On, off | `ButtonOptions::disabled` | `ButtonOptions::disabled` |

The HTML crate and the canvas crate have separate types with the same names
([HTML button](../crates/surface-material-html/src/button.rs),
[canvas button](../crates/surface-material/src/button.rs)). The site maps one
control value to both.

**Proposed:** the site build writes the HTML preview for each combination of
variant, size, shape and disabled: 5 × 5 × 2 × 2 = 100 for Button. A small page
script shows one of them and sets density and theme on the container. The same
script sends all six values to the wasm preview.
Reason: we keep this at 100 because one button is a few hundred bytes of markup
(an estimate, not measured), the browser builds no HTML strings and repeats no
class names of the crate, and the HTML side does not wait for wasm.
Alternative: render the HTML again in wasm on each change. It needs less
prepared markup, but the HTML controls then stop working when wasm does not
load.

## Code samples

Each sample is a `.rs` file in the site package. The package compiles it as a
module, and the generator reads the same file as text. The two previews call
the functions in these files. So the page shows the code that made the preview.

A test fails when a code block on a page is not the text of a sample file.

The CI workflow ([`ci.yml`](../.github/workflows/ci.yml)) compiles the whole
workspace for the native target. Its `wasm32` checks name each package. The
work must add the new package there.

## Staying in step with the coverage file

- The overview and the status on each page are built from
  `material-coverage.json`.
- A test fails when a family in the file has no page.
- `cargo xtask coverage` already checks the file itself
  ([`coverage.rs`](../xtask/src/coverage.rs)). The site does not repeat those
  checks.

## Without JavaScript and without WebGPU

| Case | What the reader gets |
| --- | --- |
| JavaScript off | All text, status, code, navigation and the HTML version with its states and variants. The controls do not work and the page says so. There is no canvas, and the page says why |
| No WebGPU | Everything except the canvas. The controls change the HTML version. A message takes the place of the canvas |

The page checks `navigator.gpu` before it loads wasm. It also handles the start
error from `HostConfig::with_on_start`, for a browser that has no adapter. There
is no WebGL2 fallback
([decision 0005](decisions/0005-webgpu-only-canvas.md)).

The pages must work with the keyboard, at a width of 390 px, and in the light
and dark themes.

## Run it locally (planned)

These commands **do not exist yet**.

```sh
cargo xtask docs-site build    # planned: HTML pages and wasm, in target/web/docs-site/
cargo xtask docs-site serve    # planned: serve that folder on 127.0.0.1
```

`cargo xtask web build` today copies the HTML templates of an app
([web build](web-build.md)). It does not generate pages, so the site needs its
own command. The command should reuse the same wasm steps. The requirements are
the same as for a [web build](web-build.md#requirements).

## Canvas, code and site

1. A visible change starts on the Claude Design canvas
   [Surface Design](https://claude.ai/artifact/9KWLe6EAppxzNHexgVgeTZ). The
   first boards are home, component overview and Button, on the page
   "Docs site".
2. The owner reviews the design.
3. Tests, then code.
4. The site shows the change because it runs the real components.

The canvas says what comes next. The site says what the code does now.

## Why not Storybook

Storybook is made for JavaScript components. Surface components are Rust: HTML
builders and canvas views. Storybook would need wrappers in JavaScript and a
Node build, and Surface's web build needs none ([web build](web-build.md)).

## Publishing

Not part of this work. To turn on GitHub Pages is a repository setting and a
separate decision of the owner.
