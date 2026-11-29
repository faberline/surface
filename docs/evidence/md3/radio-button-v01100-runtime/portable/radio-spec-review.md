# Material Radio button verification inputs

Google's published radio page pairs each radio with a visible label. A
group accepts one choice. An unselected group can accept its first choice
from the keyboard. The mark is 20 dp, its state layer is 40 dp, and its
target is at least 48 dp. A focused label remains part of the same target.

The Surface source exposes stable radio and group names, checked and
disabled states, the wrapped label, an explicit focus mark, and a
caller-owned selection callback. Arrow keys select the next enabled choice
and wrap. Space selects an eligible focused item. Shift+Tab reaches the
last eligible item if the application has no chosen value.

Reverify the current Surface build even though the Radio file and normal
Browser scenarios match the earlier examined versions. The shared
Surface runtime changed after the earlier recordings. Use original
headless native keyboard and screenshot receipts and the full stock
Browser run M282–M285 and M393. The native forced-color profile injects
a generic preference. It does not change macOS preferences or play speech.

[Official Radio specifications](https://m3.material.io/components/radio-button/specs)
· [Official Radio accessibility](https://m3.material.io/components/radio-button/accessibility)
· [Published Radio export](https://m3.material.io/_dsm/content/m3/2026-11-19_06-20-01/091d4b7c-1ab2-4050-963a-4e2558ee5d08.json)

The published export SHA-256 is
`412eed3c3dfc7a7479209f6dba63a34e85096a9cfeb30e88e858b3e8aa1e67ce`.
