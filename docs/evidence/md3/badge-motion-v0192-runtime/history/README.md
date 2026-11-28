# Apple Metal and Chrome checks

The first workspace execution completed the source, Native and Wasm builds.
The Metal step returned NoAdapter with the default permissions. The same
pinned build and source passed the 16 offscreen and two text selection cases
when the test process had access to Metal. The final sealed logs record those
18 successful cases. This folder preserves the initial diagnostic and the
exact resume command.

The first full Chrome pass stopped at M264 because the new Badge Gallery
entry placed the Divider launcher below the fold. The PNG shows the
launcher was out of view. The final browser test scrolls the launcher into
view before both Divider journeys. Both revisions used identical runtime and Gallery code. The focused replay
passed all seven Divider and Badge steps after the repair.
