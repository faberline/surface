# Surface v0.1.98 Snackbar keyboard feedback

The evidence covers the exact product commit 363959af00b80b168d9af00d22d2596380038906. It adds keyboard access and dismissal for action Snackbar messages and keeps passive feedback available after the Snackbar expires.

The native replay checks light and dark 320 dp right-to-left layouts at 200% text size. Page.screenshot, CLI and MCP capture the same original PNG bytes. The WebGPU replay ran all 419 Material steps. Steps M419 and M420 check keyboard routing, focus return, expiry and persistent feedback. The original reports and representative images are in the snapshot.

The snapshot seal is bafbec085aa75705b526a32ed3660d8071977ee262cbbc81a1c4fbed7efd7fb4. Run python3 -B snapshot/verify.py verify snapshot bafbec085aa75705b526a32ed3660d8071977ee262cbbc81a1c4fbed7efd7fb4. [Source, build and replay commands](snapshot/REPRODUCE.md)
