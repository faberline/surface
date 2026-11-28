# Earlier focused run

This run used product source `37e988babcf40dc37af519bc3bf23fc13a26ccaa`.
It passed focus return after Escape. Its attempt to move focus away and
programmatically set it back during exit left focus on the body action.
The retained diagnostic shows the focus and motion state at the timeout.

The accepted journey uses Enter from the restored trigger. That checks
the keyboard action that reopens a rich tooltip during exit.
