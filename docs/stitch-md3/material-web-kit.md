# Material Web Kit (40 MD3 Families, Light-DOM Web Components & Weave Dual-Track)

`surface-material-html` has HTML builders for all 40 Material 3 families (11 core families were the first stage) and zero-dependency Light-DOM Custom Elements (`<surface-*>`) sharing tokens with the canvas library via `surface-material-tokens`, with Phase 1 specs and Phase 2 Stitch visual boards expanded to all 40 Material 3 (M3 Expressive default) families and the `weave-surface` dual-track (`html` + `desktop`) bridge.

Canvas component audits remain in the [Surface Design](https://stitch.withgoogle.com/projects/6811023535439388917) Stitch project. The HTML + Light-DOM Web Components and Weave Dual-Track boards live in the [Weave Design](https://stitch.withgoogle.com/projects/7181128358703087547) Stitch project.

## Stitch screens

| Screen | Project | Screen ID | What it shows |
| --- | --- | --- | --- |
| [Surface Material HTML — 11 Families & Light-DOM Web Components](https://stitch.withgoogle.com/projects/7181128358703087547) | `projects/7181128358703087547` | `94279ab0fad84688933b44b71a5fc081` | All 11 implemented HTML component families (`<surface-button>`, `<surface-text-field>`, `<surface-card>`, `<surface-checkbox>`, Switch/Radio/Select, `<surface-dialog>`, `<surface-menu>`, `<surface-tabs>`, `<surface-table>`, Top App Bar / Rail / `<surface-drawer>`, Chip / Badge / Banner / `<surface-snackbar>`) using seed `#6750A4`. |
| [Weave + Surface Showcase (`/demo-platform/console`)](https://stitch.withgoogle.com/projects/7181128358703087547) | `projects/7181128358703087547` | `cfd9599db11b4301a4b33fe8d7c92cb8` | Full Weave + `weave-surface` App Scaffold combining Top App Bar, Navigation Rail, Info Banner, Primary Tabs, Sortable Data Table, Feedback Card, Filter Chips, and Snackbar under `/demo-platform` with seed `#006A6A`. |
| [Surface Material HTML — Full 40-Family & Light-DOM `<surface-*>` Web Components Kit](https://stitch.withgoogle.com/projects/7181128358703087547) | `projects/7181128358703087547` | `bdf871fe225e412283178dd132787453` | Full 40-family MD3 (M3 Expressive) HTML & `<surface-*>` extension kit with seed `#6750A4`: Icon Buttons (Standard/Filled/Tonal/Outlined + toggle), Segmented Buttons & Connected Button Groups (Expressive pressed corner morph), Split Button, FAB / Extended FAB / FAB Menu, continuous & discrete Slider with value bubble, Scroll Field, Search Bar & Expandable Search View combobox, Bottom Sheet & Side Sheet, Carousel, Divider, 1/2/3-line Lists, Plain & Rich Tooltips, Bottom Navigation Bar, Docked & Floating Toolbars, Linear/Circular Progress & Expressive Loading Indicator, Date / DateRange / Docked Calendar Pickers, and Time Dial / Input Pickers. |
| [Weave Dual-Track MD3 Showcase — Web SSR Console (`html`) + Native Desktop App (`desktop`)](https://stitch.withgoogle.com/projects/7181128358703087547) | `projects/7181128358703087547` | `3b57f9c21fd047feb5fac55b5869e475` | Dual-track `weave-surface` showcase with seed `#006A6A` spanning Web (`html` feature SSR console) and Native Desktop (`desktop` feature compact app), featuring a live Density switcher (`0 \| -1 \| -2 \| -3`), Motion switcher (`Expressive \| Standard \| Reduced`), Anchored Menu with 500 ms typeahead, and Sortable Data Table. |

## Stitch resources

| Screen | HTML resource | PNG resource |
| --- | --- | --- |
| `94279ab0fad84688933b44b71a5fc081` | `projects/7181128358703087547/files/684ad9fbc76b47c1879ba8585db97974` | `projects/7181128358703087547/files/cd01f7d12a4c473a9492934dcbdedb78` |
| `cfd9599db11b4301a4b33fe8d7c92cb8` | `projects/7181128358703087547/files/abe804be50704f14a153675ff625dc12` | `projects/7181128358703087547/files/958a13dcf1be478fa5a6749aa9d352c8` |
| `bdf871fe225e412283178dd132787453` | `projects/7181128358703087547/files/25bc4f37b7a64d498c65cb5cbb6e2b98` | `projects/7181128358703087547/files/7810b189763c458f90f97ea8553f3990` |
| `3b57f9c21fd047feb5fac55b5869e475` | `projects/7181128358703087547/files/af62c7b8c6944de58b981134458302e5` | `projects/7181128358703087547/files/c1cc4610d1ad44e4a6d1c8ff98cb6fed` |

## Verification

- `surface-material-tokens` parity tests verified all 49 color roles, 30 typography styles, 15 shapes, 6 elevations, motion curves, and 109 Material Symbols against `surface-material` (1,025 tests passed).
- `surface-material-html` unit and structural validation tests verified the 11 core families, escaping, URL sanitization, WCAG 4.5:1 / 3:1 contrast, and CSS freshness (25 tests passed when the 11 core families were built; the 40-family tests are in `crates/surface-material-html/tests/extended_40_families.rs`).
- Headless Chromium E2E tests in `weave` (`examples/surface-showcase`, 6/6 passed) verified `/feedback` (JS-off and JS-on, strict CSP, a11y tree, 320 px / 200% text) and `/demo-platform/console` (the 11 core families + Light-DOM Web Components interactions + `#[server]` + True Hydration + zero CSP/console errors).
- Safari, Firefox, real screen reader, and live OS contrast settings did not run.
