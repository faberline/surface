# Standalone Material 3 Radio button review

The Radio family pairs each option with visible text. A group accepts one
selection. Surface uses a 20 dp mark, a 40 dp state layer and a 48 dp target.
The label is part of that target. The group exposes names, a checked state,
a disabled state and one Tab stop. Arrow keys select the next enabled choice.
Space selects an eligible focused choice. The application owns the value.

The new default Gallery route selects the paired host colors when the host
provides them. Browser steps M282 through M285 cover the normal group. M391
covers Forced Colors and returns to normal. Native profiles cover wide light,
wide dark, compact dark RTL at 200% text and a generic contrast preview.
The native preview uses a generic palette. It cannot exercise a live macOS
contrast change or spoken VoiceOver.

This specification review uses the existing Radio publication data. Execute
the candidate again on `6b457797089cc5092d23ebde2709028e436b9317` to qualify it.

[Google Radio specifications](https://m3.material.io/components/radio-button/specs)
· [Google Radio accessibility](https://m3.material.io/components/radio-button/accessibility)
· [Published Radio data](https://m3.material.io/_dsm/content/m3/2026-11-19_06-20-01/091d4b7c-1ab2-4050-963a-4e2558ee5d08.json)

Published data SHA-256 `412eed3c3dfc7a7479209f6dba63a34e85096a9cfeb30e88e858b3e8aa1e67ce`.
