# Earlier verification

The first full Rust run found three Slider Inset Gallery launches outside the
view. The current Gallery places its new Tabs launcher after existing entries.

The first 320 by 800 dp native capture included only part of the lower panel.
The final native and Chrome profiles use 320 by 960 dp and 200% text. A
separate short Chrome viewport checks the actual vertical gesture.

The first Browser pilot stopped at a missing projected panel link. The
review found that the extra wrapper separated the tab list and its panel.
The final implementation keeps them as siblings and moves the panel content
inside the semantic panel. A Rust regression test and the Browser test verify
the reciprocal link before and during the passive preview. Chrome also
verifies the new linked panel after release.

The first Reduce Motion check compared integer and float JSON zeros. The
next run selected and rendered the new compact page. The compact screenshot
shows that the former probe was below the new, shorter panel. The final test
measures the selected panel again before sampling its color.
