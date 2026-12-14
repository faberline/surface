# Material Web Kit (11 Families & Light-DOM Web Components)

`surface-material-html` implements 11 Material 3 HTML component families and zero-dependency Light-DOM Custom Elements (`<surface-*>`) sharing tokens with the canvas library via `surface-material-tokens`.

Canvas component audits remain in the [Surface Design](https://stitch.withgoogle.com/projects/6811023535439388917) Stitch project (332 instances across 37 families). The HTML + Light-DOM Web Components boards live in the [Weave Design](https://stitch.withgoogle.com/projects/7181128358703087547) Stitch project.

## Stitch screens

| Screen | Project | Screen ID | What it shows |
| --- | --- | --- | --- |
| [Surface Material HTML — 11 Families & Light-DOM Web Components](https://stitch.withgoogle.com/projects/7181128358703087547) | `projects/7181128358703087547` | `94279ab0fad84688933b44b71a5fc081` | All 11 implemented HTML component families (`<surface-button>`, `<surface-text-field>`, `<surface-card>`, `<surface-checkbox>`, Switch/Radio/Select, `<surface-dialog>`, `<surface-menu>`, `<surface-tabs>`, `<surface-table>`, Top App Bar / Rail / `<surface-drawer>`, Chip / Badge / Banner / `<surface-snackbar>`) using seed `#6750A4`. |
| [Weave + Surface Showcase (`/demo-platform/console`)](https://stitch.withgoogle.com/projects/7181128358703087547) | `projects/7181128358703087547` | `cfd9599db11b4301a4b33fe8d7c92cb8` | Full Weave + `weave-surface` App Scaffold combining Top App Bar, Navigation Rail, Info Banner, Primary Tabs, Sortable Data Table, Feedback Card, Filter Chips, and Snackbar under `/demo-platform` with seed `#006A6A`. |

## Stitch resources

| Screen | HTML resource | PNG resource |
| --- | --- | --- |
| `94279ab0fad84688933b44b71a5fc081` | `projects/7181128358703087547/files/684ad9fbc76b47c1879ba8585db97974` | `projects/7181128358703087547/files/cd01f7d12a4c473a9492934dcbdedb78` |
| `cfd9599db11b4301a4b33fe8d7c92cb8` | `projects/7181128358703087547/files/abe804be50704f14a153675ff625dc12` | `projects/7181128358703087547/files/958a13dcf1be478fa5a6749aa9d352c8` |

## Verification

- `surface-material-tokens` parity tests verified all 49 color roles, 30 typography styles, 15 shapes, 6 elevations, motion curves, and 109 Material Symbols against `surface-material` (1,025 tests passed).
- `surface-material-html` unit and structural validation tests verified all 11 families, escaping, URL sanitization, WCAG 4.5:1 / 3:1 contrast, and CSS freshness (25 tests passed).
- Headless Chromium E2E tests in `weave` (`examples/surface-showcase`, 6/6 passed) verified `/feedback` (JS-off and JS-on, strict CSP, a11y tree, 320 px / 200% text) and `/demo-platform/console` (all 11 families + Light-DOM Web Components interactions + `#[server]` + True Hydration + zero CSP/console errors).
- Safari, Firefox, real screen reader, and live OS contrast settings did not run.
