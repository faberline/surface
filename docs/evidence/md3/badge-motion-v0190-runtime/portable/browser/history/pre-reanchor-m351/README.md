# Text field focus diagnostic

One complete Badge candidate browser test stopped at M351 after Chrome returned two textboxes with the same name. It kept the failing count and screenshot. The initial report lacks the browser accessibility node IDs.

A fresh full run on the same source and web build passed. The diagnostic runner then ran M351–M353 eleven times against the exact same Web Gallery. The targeted runs passed 575 checks each. None found a duplicate. The observer collected 1458 Chrome samples, with zero visible windows and no remaining test processes.

The diagnostic patch keeps the count assertion. If it sees a duplicate, it records node IDs, host textarea focus and visibility, projected nodes, and aria-owns before and after two animation frames. The original failure remains in the record. Its cause is unknown.
