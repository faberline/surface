# Date pickers

Surface supports three Material 3 date pickers. The docked picker opens from a field. The single-date modal supports calendar and keyboard input. The range modal previews both endpoints before the user saves. [Google guidance](https://m3.material.io/components/date-pickers/guidelines) · [Component specifications](https://m3.material.io/components/date-pickers/specs) · [Docked field example](https://developer.android.com/develop/ui/compose/components/datepickers#docked-date-picker)

## Stitch screens

The audit covered all 12 date-picker screens in [Surface MD3](https://stitch.withgoogle.com/projects/6811023535439388917). The table includes the older singular route for the swipe example.

| Gallery screen | State checked |
| --- | --- |
| [Date Pickers](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12323685678853881183) | Single-date modal with a selected day. |
| [Calendar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812478111) | Light and dark modes distinguish today from the selected day. |
| [Calendar years](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812478286) | Dark year selection for the displayed month. |
| [Date input](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812478811) | February 30 shows an error and disables confirmation. |
| [Range calendar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812474890) | A range crossing a month boundary distinguishes the endpoints from the interior. |
| [Range input](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812475065) | An end before the start shows an error and disables saving. |
| [Docked calendar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561539424) | The single-date field opens the popup below or above the field. |
| [Docked month](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812478461) | The month list marks February. |
| [Docked year](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812478636) | The year list marks 2024. |
| [Compact docked calendar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6576915429813063442) | Narrow light and dark layouts. The last panel shows focus at the edge of a right-to-left calendar. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5282684443698634709) | Focus, selection, range and error in the supplied contrast palette. The December grid labels its November and January dates separately. |
| [Month swipe](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=3228095105585236984) | The frames show a completed swipe, a cancelled swipe and reduced motion. |

## Findings and verification

The compact Stitch page labeled September 27–30 as October 27–30 in all three panels. Correcting the accessible names alone preserved all pixels at 1280 × 960. The accessibility tree then exposed 35 distinct date names per panel. Across all panels, September 27 went from zero to three buttons and October 27 went from six to three. Surface already used the actual civil date. A regression test checks the distinct dates in its accessibility tree.

The Gallery placed the calendar button outside the date input. The updated field places the 48 × 48 dp button inside the trailing edge. Input and button each remain a separate Tab stop. Runtime tests cover left-to-right and right-to-left layouts, including caret positions at both ends of long text at 200% scale.

Opening the modal year list for February 2024 previously showed 1972–1986. The selected year began 572 dp below the visible area. Opening the list now moves Surface focus to 2024 and reveals the entire year button. A subsequent wheel scroll to 1972 stays in place. The runtime test also covers Down and Page Down after scrolling.

Chrome 158 rendered the release Gallery on Apple Metal 3 through WebGPU. The browser exposed the correct names and weekdays for all 31 October dates and the four September dates. In the 320 dp right-to-left calendar, the Left arrow moved focus to October 31 while October 15 remained selected. Enter committed October 31. The tests also exercised disabled dates, Escape, the month and year keyboard shortcuts, horizontal wheel input and emulated single-finger panning. The modal tests covered light and dark mode, invalid text input, a cross-month range and reversed endpoints. Physical touch and spoken screen-reader output were outside this run.

The docked calendar used to draw six weeks for every month. It now ends at the week that contains the month's last day. The panel height and its placement above or below the field follow the displayed month. The first weekday comes from the locale. For example, February 2026 fits four weeks when Sunday starts the week and five when Monday starts it. Google shows this resizing behavior in its desktop guidance. Its Android Compose example also supports a date field that applies the selected day directly. [Desktop guidance](https://m3.material.io/components/date-pickers/guidelines#a99e3c56-8604-406b-962a-ac498ab78fee) · [Android example](https://developer.android.com/develop/ui/compose/components/datepickers#docked-date-picker)

The desktop header used to have only one pair of arrows. The calendar now provides previous and next controls for both the month and the year. Each period also has a list. The six controls use one row at 360 dp and two rows at 320 dp. The runtime tests cover keyboard access at 128 dp, 48 dp targets, leap days and disabled arrows at year limits. The compact and system-color Stitch designs now show the same controls. Google publishes one date-picker specification for these behaviors. [Anatomy](https://m3.material.io/components/date-pickers/specs#e7cff1e8-94c1-47ef-8529-ec3e42844a7a) · [Desktop year controls](https://m3.material.io/components/date-pickers/guidelines#8a23e0ee-ec5c-42ba-8337-9ad2e00c97d3) · [Keyboard behavior](https://m3.material.io/components/date-pickers/accessibility#9e603068-ceb5-4e75-a3f8-ca57203ca79d)

## Tested builds

- On macOS, `sh scripts/check.sh` passed provenance, formatting, Clippy, workspace tests and all three wasm checks. The workspace test run reported 1,929 passed and 24 ignored. The separate `sh scripts/check-gpu.sh` run passed 21 tests on an Apple M1 Max Metal adapter.
- The five date-picker browser test groups passed all 25 cases and 1,290 checks (M112–M133 and M500–M502). They exercised modal and docked input, range validation, touch gestures and host contrast colors. The release Gallery WASM SHA-256 was `383bf134081d1e4bdd9347300af49edb197078442aa29c37689105e69ca35c2e`.
- Chrome exposed the full 48 × 48 dp target for every header control in 36 combinations of month, direction, text scale and viewport. Mouse clicks within 0.75 dp of the bottom-right corner activated all six controls in each direction. This catches an earlier 1 dp loss at the right edge of the header.
- On macOS, the headless native Gallery rendered through Metal. At 960 dp, four-, five- and six-week months measured 360, 408 and 456 dp high. At 320 dp in right-to-left mode they measured 392, 440 and 488 dp. The native test activated the month and year arrows and captured the resulting pixels. It used semantic input.

## Stitch readback

The audit updated 11 of the 12 original screens. Nine screens contained 11 Gallery images. Each embedded PNG matched its capture from the tested release. The other two updated screens were the compact calendar and the system-color board. The month-swipe storyboard was reviewed against the browser gesture tests.

All 11 original screen IDs returned the submitted HTML and PNG bytes. Re-rendering each downloaded HTML file also reproduced its downloaded preview byte for byte.

<details>
<summary>SHA-256 for each downloaded file</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| date-pickers | `f880494d2a0965e4dc56235b9e44c856a8b2810c44b86b40452ab2debebd4046` | `b5d7fafbbf6060f0f7498eff4f9519eb396b2e5382bd9914567dc663af38e425` |
| date-pickers/calendar | `06b38b3c70e2bd9773c6a85d53471b14514d45e6826cf5c1a7bf1744c9e52a6f` | `5e6e78e5ddb814de0043fc1ac795bfdc34ab97d0177aa1b28ea9329a991dc0cb` |
| date-pickers/calendar-years | `dc6265c08330c82057016435e29057e303092979e59c9e96e2115ac513dc77bc` | `1ad9d6799a78a0b3277da4f64658f9ec5dd964be935afcd6608a9127aa786d6e` |
| date-pickers/input | `0067d752dcd4b24fa0fbd397f3dd8729b2da8e374740ea02030664465289e2a0` | `c780c22744492f91899574482d79f8466572a438b8ea31cf5b6448aef09b4164` |
| date-pickers/range-calendar | `c67dfb71d883221758748c8d9967fbc1cf5742b465a8ee67e8dce51627d04284` | `6309985c0fd08a2ee6e9d58f05d8f7265dd8d6259467517ed91f120540d0d08e` |
| date-pickers/range-input | `8f65e7c88b75432aee0389a8307dca1e27f313abd58b015e343982a791d18270` | `9cd4a6ebff295d4526d9fd7646d9514457d2b26de13d698620e4d4a38fed62bf` |
| date-pickers/docked-calendar | `959300ca352e0c1240c1ca4c3e077635e151e9e5003ab0dbcf208367e7e53acc` | `b08099db0398761bc5e286b3c5c98ac2d5f10f3c09d55f0b0eda98a73c58e6f3` |
| date-pickers/docked-month | `96c1a01ef856c6ee999fb04bada670cc40b9a47bb4351cb9daafa60847942b41` | `db6724822791e8e13cb4cce73a67229099d369bd342525682338ed806cbddef8` |
| date-pickers/docked-year | `ad96f1d41ae415bc5ba4f9ae8f141cd47e05fd320b02c6818883d467c029a885` | `5904f2d95cbeb831e70a05efaf2508ee3c0f6bf05a5d7811c64252538f539277` |
| date-pickers/compact-docked-calendar | `ec092e58663537fff04f55b01caf0edfc0b4855b2c4f739d51c26d429d2e82cc` | `015fff86446cd8888f9e51348f7c5b28d2e7341f35bc8342971de39658087c6d` |
| date-pickers/qualification/system-colors | `db5c517e0f6396e14314a1d53764cb03f5ceb8f1a4e2e3d59bcb420ac458c146` | `a9cbdadaa4deaec59dbd84cd5c8d4d3e0628a6202656dd39399b299ee6287f39` |

</details>
