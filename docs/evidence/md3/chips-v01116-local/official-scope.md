# Material 3 Chips scope

Google identifies four chip types. Surface provides flat Assist, Filter, Input,
and Suggestion, plus elevated Assist, Filter, and Suggestion. The split Input
form gives the chip body and its Remove action independent hit and focus areas.
The remove-only form keeps one action. Selection, removal, and field order
belong to the caller. Review the [Google component specifications](https://m3.material.io/components/chips/specs)
and the [Google Compose variants](https://developer.android.com/develop/ui/compose/components/chip).

Google describes changing the order of input chips in one field and moving
them between fields. The Gallery exposes both moves through pointer drag.
Independent named Move commands provide the same operations for keyboard and
single-pointer use. The captured pointer passes the drag threshold before a
move preview. Invalid destinations, Escape, and canceled contact preserve the
order. The dragged source face uses the component state layer and elevation.
See the [Google usage guidelines](https://m3.material.io/components/chips/guidelines),
[Google accessibility guidance](https://m3.material.io/components/chips/accessibility),
and [Google InputChip elevation API](https://developer.android.com/reference/kotlin/androidx/compose/material3/InputChipDefaults).

Local browser captures retrieved the actual rendered Google pages on
2026-12-02. The filed [Chips acceptance issue](https://github.com/faberline/surface/issues/34)
requires matching native and WebGPU runtime evidence for the adopted variants.
The family Gallery covers the editable contact action and removal while an
integrating app controls any text-field editor it opens. Headless measurements
cover focus and accessibility structure. Spoken output requires a separate
live screen-reader run.
