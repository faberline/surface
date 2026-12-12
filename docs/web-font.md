# Browser CJK font

## Choice

The browser (wasm32) build bundles subsets of Noto Sans CJK TC Regular and
Bold. Native builds keep the full fonts. `scripts/subset-font.py` generates
the committed browser assets in `crates/surface-wgpu/assets/`.

`TextSystem::default()` picks the assets for the target:

- `wasm32`: `NotoSansCJKtc-Subset.otf` and `NotoSansCJKtc-Bold-Subset.otf`
- other targets: `NotoSansCJKtc-Regular.otf` and `NotoSansCJKtc-Bold.otf`

The font database borrows the embedded bytes. Both fonts load during
`TextSystem::default()`.

## Building without bundled fonts

`surface-wgpu` and `surface-platform` have a default-on `bundled-fonts`
feature. Without it the build embeds no font bytes:

```toml
surface-platform = { git = "https://github.com/faberline/surface", default-features = false }
```

Cargo turns a feature on if any dependency in the graph asks for it. Set
`default-features = false` on every direct dependency on either crate, and
check with `cargo tree -e features -i surface-wgpu`.

Pass each font file's bytes with `HostConfig::with_font`, with
`run_headless_runtime_with_fonts`, or with `renderer.text.add_font` before
the first frame. Register the default font first:

- The first face with normal style and stretch names the default family.
  Text without a family, a family that no face carries, and therefore the
  Material theme's text use it. Its other faces supply the other weights.
- Every other face is reached with `FontFamily::Named` and as glyph
  fallback, so a CJK font added after a Latin one draws the Chinese text.
  A weight that only the fallback font has is not picked for it: register
  the CJK font first when its Medium and Bold faces matter.

Without any usable font nothing panics and nothing is drawn. Each hard line
is a row of the line height and no width. The rules are in the `TextSystem`
documentation.

System fonts are not loaded, with or without the feature, so a frame does
not depend on the machine. An app that wants an installed font reads the
file and passes its bytes.

## Sizes

| File | Bytes |
| --- | ---: |
| `NotoSansCJKtc-Regular.otf` (full) | 16,435,884 |
| `NotoSansCJKtc-Bold.otf` (full) | 17,000,768 |
| `NotoSansCJKtc-Subset.otf` (browser Regular) | 3,615,900 |
| `NotoSansCJKtc-Bold-Subset.otf` (browser Bold) | 3,721,984 |

Historical Regular-only sizes used
`cargo build --release --target wasm32-unknown-unknown -p surface-showcase --lib`
with the same toolchain for both builds:

| Build | Raw `.wasm` bytes |
| --- | ---: |
| before (HEAD, full font copied) | 21,405,505 |
| after (subset, no copy) | 8,586,142 |

The `.wasm` shrinks by 12,819,363 bytes. The xtask web build (`cargo xtask
web build`) uses `wasm-opt -Oz` and reports different absolute sizes, so these
numbers are not comparable with it.

## Character set

The subset keeps:

- printable ASCII (`U+0020` to `U+007E`);
- the Big5 characters with lead bytes `0xA1` to `0xC6` (the common-use
  Traditional Chinese set, plus the Big5 symbol block);
- the characters in `crates/surface-wgpu/assets/subset-extra.txt`
  (`简体汉语✓−×`, used by the tests and the browser IME check).

Bopomofo `ㄅ` to `ㄩ` is in the set. The script requests 6,000 characters.
Both generated fonts map the same 5,997 Unicode characters to glyphs.

## Regenerate

```sh
python3 -m pip install fonttools==4.68.0
python3 scripts/subset-font.py
python3 -m pip install fonttools==4.66.1
python3 scripts/subset-font.py --bold
cap cargo xtask provenance
```

The expected sizes are 3,615,900 bytes for Regular and 3,721,984 bytes for
Bold. When a generated asset changes, update its `sha256` and `bytes` in
`docs/provenance.json` in the same change.

## Limit

Characters outside the set draw as missing glyphs, but only in the browser
build. For example `龘` (U+9F98) is in the full font and not in the subset.
Native builds still draw it. Add a character to `subset-extra.txt` and
regenerate both subsets when a browser page needs it.

## Checks

- `subset_font_keeps_the_chinese_text_the_tests_use` and
  `subset_font_is_a_real_subset` in `crates/surface-wgpu/tests/it.rs`.
- `chinese_font_and_shaped_editing_geometry_have_real_glyphs` still passes.
- `cargo check --target wasm32-unknown-unknown` for the showcase and the
  material gallery passes.

The browser IME test (`cargo xtask web e2e ime`) was not run. It needs Chrome
and a built package, so a person or browser CI must run it. A successful wasm
check is not browser proof.
