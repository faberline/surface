# Surface v0.1.94 Carousel Hero controls runtime evidence

This archive verifies source commit d8a1466cb2f06cef326a08dc2ba7a82aa71093dd, tree 4f6a626fc1aea35505bc7988defcc88e39835fbd, parent fca0e96622d75d56705136e96a96775e043584eb, and all 730 source files from the pinned manifest.

The stock check and 21 real Metal tests, including 2 text-selection GPU tests, are in the portable package. The native Hero replay covers two profiles twice. It records 12 original screenshots and zero visible windows. The browser run passed 411 ordered Material steps and 34767 checks. M411 and M412 cover HeroStart and HeroCenter carousel controls, including keyboard focus, disabled endpoints, RTL behavior, and settled item selection. The inherited Tab system-color checks remain in the Browser run.

The package keeps original reports and screenshots. Its independent q94 readback passed before staging and after copying into this archive. The portable SHA256SUMS digest is 030721703971e72db530a465c65e6c87fd603ad55debabacf917bb23573f56f7.

This archive records runtime evidence only. It does not close issue #32.
