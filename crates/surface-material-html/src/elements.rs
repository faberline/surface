//! Zero-dependency Light-DOM Custom Elements ES module asset and content hash.

use crate::css::fnv1a_64_hex;

/// Zero-dependency Light-DOM Custom Elements ES module (`surface-elements.js`).
///
/// Progressively enhances `<surface-button>`, `<surface-text-field>`, and
/// `<surface-card>` without Shadow DOM, inline styles, or `eval`.
pub const ELEMENTS_JS: &str = include_str!("../assets/js/surface-elements.js");

const ELEMENTS_JS_HASH_BYTES: [u8; 16] = fnv1a_64_hex(ELEMENTS_JS.as_bytes());

/// Deterministic 16-character lowercase hex content hash of [`ELEMENTS_JS`].
pub const ELEMENTS_JS_HASH: &str = match std::str::from_utf8(&ELEMENTS_JS_HASH_BYTES) {
    Ok(s) => s,
    Err(_) => unreachable!(),
};
