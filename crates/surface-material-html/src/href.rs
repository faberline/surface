//! Validated URL type for link components.

use std::fmt;

/// A validated hyperlink destination.
///
/// [`Href::new`] strips ASCII control characters, tabs, and newlines (mirroring
/// browser URL normalization) and accepts only relative URLs or the safe
/// schemes `http`, `https`, `mailto`, and `tel`. Unsafe schemes such as
/// `javascript:`, `data:`, and `vbscript:` are rejected.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Href(String);

impl Href {
    /// Validate and normalize a URL string for use in an `href` attribute.
    ///
    /// Returns `None` if the normalized URL is empty or uses a disallowed scheme.
    pub fn new(raw: &str) -> Option<Self> {
        // Strip all ASCII C0 control characters (including \t, \n, \r) and DEL,
        // then trim leading and trailing ASCII spaces.
        let cleaned: String = raw
            .chars()
            .filter(|&c| {
                let code = c as u32;
                !(code <= 0x1F || code == 0x7F)
            })
            .collect();
        let trimmed = cleaned.trim_matches(' ');
        if trimmed.is_empty() {
            return None;
        }

        // Locate any scheme delimiter `:` appearing before `/`, `?`, or `#`.
        let mut colon_pos = None;
        for (idx, ch) in trimmed.char_indices() {
            match ch {
                ':' => {
                    colon_pos = Some(idx);
                    break;
                }
                '/' | '?' | '#' => break,
                _ => {}
            }
        }

        if let Some(idx) = colon_pos {
            let scheme = &trimmed[..idx];
            let after_colon = &trimmed[idx + 1..];
            if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") {
                // Require `//` authority prefix and non-empty remainder.
                if !after_colon.starts_with("//") || after_colon.len() <= 2 {
                    return None;
                }
            } else if scheme.eq_ignore_ascii_case("mailto") || scheme.eq_ignore_ascii_case("tel") {
                if after_colon.is_empty() {
                    return None;
                }
            } else {
                return None;
            }
        }

        Some(Self(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

impl AsRef<str> for Href {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Href {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
