# Local text dependencies

Surface uses local copies of the following crates. Direct workspace paths
let Surface share one text buffer between layout, editing and Glyphon.

| Crate | Version | Upstream commit | crates.io archive SHA-256 | License |
| --- | --- | --- | --- | --- |
| cosmic-text | 0.12.1 | `58c2ccd1fb3daf0abc792f9dd52b5766b7125ccd` | `59fd57d82eb4bfe7ffa9b1cec0c05e2fd378155b47f255a67983cb4afe0e80c2` | MIT OR Apache-2.0 |
| glyphon | 0.8.0 | `651f2543a14b37335f3e47ea6d7736702de564d4` | `bc83cc30ed66a0a9e77b7974c91360a13cad5e7ab65aa51e299c383749a018ab` | MIT OR Apache-2.0 OR Zlib |

Only the crate sources, manifests, readmes and license files are copied. The
Glyphon manifest points its cosmic-text dependency to the adjacent copy.
Both manifests omit targets for excluded upstream samples and benchmarks.
The local Glyphon source has formatting changes. It re-exports the two
registry Glyphon 0.8.0 error types so public Surface error payloads keep their
original Rust type identities. The local cosmic-text
patch adds paragraph-wide tracking in logical pixels. It measures spacing
while choosing line breaks and uses the same glyph placement for paint, caret,
selection and hit testing. It keeps grapheme groups together, preserves
cursive joins, and omits gaps at line edges. The zero-spacing path keeps the
original fitting and shaping rules.

For cursive scripts, whole-word spacing suppression follows [CSS Text 3
section 7.2.1](https://www.w3.org/TR/css-text-3/#cursive-script). The
[Unicode ArabicShaping data](https://www.unicode.org/Public/UCD/latest/ucd/ArabicShaping.txt)
lists positional joining scripts, including Phags-pa and Chorasmian.
Negative tracking is limited per paragraph to the negative of the smallest
positive glyph advance. This is a renderer limit; the requested style value
is unchanged.
