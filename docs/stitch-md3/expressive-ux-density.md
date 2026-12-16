# MD3 Expressive UX, Density Matrix & 40-Family Canvas Parity

Phase 2 Stitch visual boards in [Surface Design](https://stitch.withgoogle.com/projects/6811023535439388917) specify the shared Material Design 3 (M3 Expressive default) interaction states, two-tier `-4dp` density scale, `TargetMode::Auto` hit-target rules, and the Canvas `surface-material` 40-family parity additions (`Banner`, `DataTable`, `Select`, and viewport-flipped `Menu` with 500 ms typeahead) documented in [the MD3 UX contract](../md3-ux-contract.md).

## Stitch screens

| Screen | Project | Screen ID | What it shows |
| --- | --- | --- | --- |
| [MD3 Expressive UX States & Density Matrix (0 / -1 / -2 / -3)](https://stitch.withgoogle.com/projects/6811023535439388917) | `projects/6811023535439388917` | `98646a268d4e47cb9908638ad271fb88` | M3 Expressive interaction state matrix (Rest, Hover `8%`, Keyboard `:focus-visible` `3px` secondary ring + `2px` offset, Pressed `10%` + Expressive corner shape morphing via Spatial Fast spring `800 / 0.6`, Dragged `16%`, Disabled `38%` content / `12%` container, and Error) alongside a 4-column Density comparison (`0` Standard, `-1` Comfortable, `-2` Compact, `-3` Dense at `-4dp` steps) contrasting fine-pointer compact bounds against `48 × 48 dp` coarse-touch hit-target expansion guides. |
| [Surface Canvas 40-Family Parity — Banner, DataTable, Select & Viewport-Flipped Menu](https://stitch.withgoogle.com/projects/6811023535439388917) | `projects/6811023535439388917` | `0c0eb3ee7d7e4b48b615b33d5e259596` | Canvas `surface-material` parity additions: MD3 Banner variants (Info, Warning, Error with 1–2 actions and dismiss), density-aware sortable `DataTable` with indeterminate (`Mixed`) select-all checkbox, Outlined and Filled `Select` (Exposed Dropdown Menu), and a point-anchored `Menu` (`Theme::menu_at`) demonstrating automatic upward/inward viewport collision flip within the `8dp` safe inset and a 500 ms typeahead match highlight. |

## Stitch resources

| Screen | HTML resource | PNG resource |
| --- | --- | --- |
| `98646a268d4e47cb9908638ad271fb88` | `projects/6811023535439388917/files/0df35539d55d4528906a876ba2862de6` | `projects/6811023535439388917/files/3ca0df86b7aa4a4abfd1c4959554e363` |
| `0c0eb3ee7d7e4b48b615b33d5e259596` | `projects/6811023535439388917/files/8791f2a1b7ab41ddbd106512e9b78bc4` | `projects/6811023535439388917/files/2b8086eae18d4c528377d8b6ffd1f9cf` |

## Cross-references

- [MD3 UI & UX Contract](../md3-ux-contract.md)
- [Material components (Canvas)](../material.md)
- [Context menu (Canvas)](../context-menu.md)
- [Material Web Kit boards](material-web-kit.md)
