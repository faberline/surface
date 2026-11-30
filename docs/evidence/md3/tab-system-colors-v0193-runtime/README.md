# Surface v0.1.93 Tab system colors runtime evidence

This archive verifies source commit c93a8f805543bafb2ce193c4a11c8e1144585670, tree 2afa4f8ced0b907a42ec30f64de8ce35d6199815, parent d82b9aa8c13f714e80974296fb6e363f59b12e18, and all 730 source files from the pinned manifest.

The stock check and 21 real Metal tests, including 2 text-selection GPU tests, are in the portable package. The native replay covers two profiles twice. It records 12 original screenshots and zero visible windows. The browser run passed 409 ordered Material steps and 34663 checks. M409 and M410 cover forced system colors on fixed and scrollable light tabs, plus compact dark RTL tabs with badges and 200% text.

The package keeps original reports and screenshots. Its independent q93 readback passed before staging and after copying into this archive. The portable SHA256SUMS digest is b60717d6d5983ffaae11fbfab4c2e2546fa0dbb8cbe5ca25b750d5cd4ebd3897.

These captures cover the Tab system color path in issue #44.
