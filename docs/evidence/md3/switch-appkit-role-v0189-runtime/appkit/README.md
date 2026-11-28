# Detached AppKit Switch verification

Surface and NSSwitch both use the AXButton role and the AXSwitch subrole
on macOS 27.2.1. Both report numeric off and on values. Surface sends one
Click for the enabled Press action. It rejects the disabled Press action.

The process exited with eight samples of zero owned visible windows.
This run checks AppKit properties and actions. Native VoiceOver speech
and a real system contrast preference change remain open.

Restore the product source from the parent runtime page.
Run `shasum -a 256 -c SHA256SUMS` inside tool and results.
In a scratch copy of tool, set the checkout path in guarded-appkit.sh to
the restored product checkout. Run `sh guarded-appkit.sh`. This builds
the detached test with the pinned Cargo.lock and observes its windows.

[Apple NSSwitch](https://developer.apple.com/documentation/appkit/nsswitch)
