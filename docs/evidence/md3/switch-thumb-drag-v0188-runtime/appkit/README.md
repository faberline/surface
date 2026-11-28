# Detached AppKit Switch verification

The test uses the unchanged AccessKit adapter from the pinned Surface source.
It exercises off and on values and enabled and disabled Press behavior.
The enabled Press sends one Click. The disabled Press sends none.
The test process exits. Eight CoreGraphics samples report zero owned windows.

The first comparison expected the same role from Surface and Apple's NSSwitch.
It reached the native comparator after the adapter assertions passed.
The original diagnostic reports that NSSwitch uses AXButton.

The second run measures both off and on values. On macOS 27.2.1, the Surface
adapter gives AXCheckBox and the native NSSwitch gives AXButton. Both give the
AXSwitch subrole and numeric values 0 and 1. The role discrepancy remains open.
The detached probe checks accessibility attributes and actions. It does not
measure VoiceOver speech or a system contrast preference change.

To reproduce, restore the pinned Surface source from the parent runtime record.
Verify the files with shasum -a 256 -c SHA256SUMS inside tool and results.
In a scratch copy of tool, bind the checkout path in guarded-appkit.sh to the
restored checkout and run sh guarded-appkit.sh. It builds a detached test binary
with the archived Cargo.lock. The observer checks that binary's owned windows.

[Apple NSSwitch](https://developer.apple.com/documentation/appkit/nsswitch)
· [NSAccessibilitySwitch protocol](https://developer.apple.com/documentation/appkit/nsaccessibilityswitch)
