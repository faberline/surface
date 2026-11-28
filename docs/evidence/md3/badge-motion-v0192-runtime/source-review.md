# Badge acknowledgement motion

The published Material 3 Badge guidance includes an example of a badge
disappearing after the user acknowledges it. The export has no timing or
easing value for that example. Review the shared Material motion guidance
before choosing a preset.

The existing Surface badge and navigation builders should keep their defaults.
An optional retained state can animate the badge paint. The application should
clear its localized status at once. An exiting badge remains decorative.
Reduce Motion should settle immediately. Preserve the owner's size, ID and
focus while the paint leaves.

Verify a real keyboard acknowledgement, a pointer acknowledgement and a fast
reopen. Read the original paint at rest, during exit and after release.
Check normal and Reduce Motion in headless Chrome. Reproduce the settled
native PNG through Page.screenshot, CLI and MCP.

[Material 3 Badge guidance](https://m3.material.io/components/badges/guidelines)
· [Published data](https://m3.material.io/_dsm/content/m3/2026-11-19_06-20-01/e18a73ff-b00d-46e7-af20-ab9dd24bf579.json)

Published data SHA-256
`743661fc055b3f95cb9227abe6b2abc15676e495035b1cd972137da16967a707`.

The published page shows Small dot and Large with a short label. The current
BadgeContent::Count already abbreviates values above 999. The older label API
accepts a longer first line. The general anchor keeps the pinned AndroidX
placement. The navigation builders reserve more of the icon's visible ink.

[Official Badge specs](https://m3.material.io/components/badges/specs)
· [Official accessibility guidance](https://m3.material.io/components/badges/accessibility)
