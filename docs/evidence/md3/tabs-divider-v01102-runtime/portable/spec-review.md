# Tabs divider color

The Material 3 Tabs spec assigns Outline variant to the divider in both
Primary and Secondary tabs. Surface used the Surface variant role. The
candidate changes the paint role and keeps the one dp divider geometry.

The M286 Browser check samples both dividers in light and dark themes.
It uses the rendered Outline variant in each theme. The light palette has
different Outline variant and Surface variant values. The default dark
palette can assign the same color to both roles. `read-divider.py` reads the same four samples from
the original PNGs. The candidate still needs build and runtime evidence.

[Tabs specification](https://m3.material.io/components/tabs/specs) · [Published data](https://m3.material.io/_dsm/content/m3/2026-11-19_06-20-01/f37f47ba-8e67-4f1e-98a3-3bea94879e52.json)

Published data SHA-256
`3b7a96ed176b32c403e78ec3d2b2d5d8dde459d889c406d9a6178f286079cba9`.
