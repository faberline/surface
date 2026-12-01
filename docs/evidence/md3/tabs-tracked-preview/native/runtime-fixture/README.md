# Tracked Tabs native contrast witness

This is a direct native GPU capture from a scratch `Runtime<Gallery>` fixture.
The source is `/tmp/surface-md3-recovery/tabs-with-letter-spacing-preview`,
commit `cf0c9a4c1dbbf29bda0ab4683a705f55bec99935`, tree
`845fc7f55c0dee5b9f8fa3c5df0f77e242b6b432`, parent
`97146421b1dba7d3410078eca041ba6469765136`. The 785 tracked source files have
manifest SHA256 `f3d8a9edbd98780d145b98737b069088e64d63a13bfc95d17f0ac8e615bc4f83`.
The source was clean at preparation. The package includes the file manifest,
fixture source, resolved Cargo lock, guard, logs, report and six original PNGs.

The fixture requests Increased contrast. It sends logical pointer events to
Runtime and checks disabled and enabled Tabs, selected panel, and manual
keyboard focus in wide light and compact dark RTL at 200%. The process used
Metal and had zero visible windows in all 96 CoreGraphics samples. This is
one scratch run. It is not proof of OS pointer delivery, OS contrast settings,
stock binary identity, Page/CLI/MCP parity, Web projection, or spoken output.

Verify this packet without GPU or absolute paths:

```sh
python3 -B verify.py
```

To reproduce, use a clean checkout at the source path above. Copy the package
fixture files to a fresh scratch directory and retain its Cargo lock. The
source checkout's local cosmic-text and Glyphon paths are required. The build
used a copy-on-write copy of the completed tracked Tabs target, followed by:

```sh
cd /tmp/surface-md3-recovery/tabs-tracked-native-contrast
env PATH=/Users/chrischeng/.cargo/bin:/Users/chrischeng/.local/bin:/opt/homebrew/bin:/usr/bin:/bin CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/surface-md3-recovery/cargo-home CARGO_TARGET_DIR=/tmp/cargo-target/surface-tabs-tracked-native-contrast CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cap cargo build --offline --manifest-path Cargo.toml
```

The successful launch was `python3 -B guard.py` with unsandboxed CoreGraphics
access. The guard uses a fixed executable path and requires a fresh `run-01`
directory. Inspect and adapt those paths in a fresh scratch copy. Do not
overwrite these original captures. A replay requires controller GPU clearance.
