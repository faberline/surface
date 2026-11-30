# Surface v0.1.99 Tabs divider Outline variant

This evidence covers product commit 3361c50016bfb3ee5d520a0dd8f66280f9f3d66a. Primary and Secondary tab dividers use the Outline variant color role.

The headless native replay covers wide light and compact dark right-to-left layouts at 200% text. It checks both divider strips, separate keyboard focus and selection states, repeat parity, and Page.screenshot, CLI and MCP PNG parity. The headless WebGPU replay covers 420 Material steps including M421 in light and dark modes. The selected original images, readback results, and source and build manifests are in the snapshot.

The snapshot SHA-256 seal is f65343dc49f5f09dda0d2a7263d2af2771318148be3d09d3f8179a5c2ea84bfd. Run `python3 -B snapshot/verify.py snapshot f65343dc49f5f09dda0d2a7263d2af2771318148be3d09d3f8179a5c2ea84bfd`. See [source, build and replay commands](snapshot/REPRODUCE.md). GPU details and original logs remain in their separately verified evidence.
