# Earlier Tab badge checks

At 320 by 580 dp the original native screenshot showed part of the secondary
row at the current scroll position. The final replay uses 320 by 800 dp to
include the whole row and count.

The first browser check read the accessibility tree before the new name
arrived. The current check waits for the projected label and then reads
Chrome's accessibility tree. Clicking the canvas keeps physical browser focus
on the canvas. The current test checks the tab's logical focus and sends
Tab and Enter to the linked panel. The keyboard-only route checks the
browser's projected focus as well.
