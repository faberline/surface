//! Raw SVG path strings for the 109 built-in Material Symbols icons.
//!
//! Path data comes from Material Symbols Outlined (24 px, weight 400, grade 0)
//! in the `0 -960 960 960` SVG view box.

mod data;

pub use data::MaterialSymbol;

/// Number of built-in Material Symbols icons.
pub const COUNT: usize = data::COUNT;

/// Numeric SVG `viewBox` (`[min_x, min_y, width, height]`) for all built-in Material Symbols.
pub const VIEW_BOX: [f32; 4] = [0., -960., 960., 960.];

/// String SVG `viewBox` attribute value for all built-in Material Symbols.
pub const VIEW_BOX_STR: &str = "0 -960 960 960";

/// Sorted Material Symbols snake_case names, indexed by `MaterialSymbol as usize`.
pub const NAMES: [&str; COUNT] = data::NAMES;

/// Outlined SVG path strings, indexed by `MaterialSymbol as usize`.
pub const OUTLINED: [&str; COUNT] = data::OUTLINED;

/// Filled SVG path strings (`None` when identical to [`OUTLINED`]), indexed by `MaterialSymbol as usize`.
pub const FILLED: [Option<&str>; COUNT] = data::FILLED;

impl MaterialSymbol {
    /// Every built-in symbol, in the sorted order of its name.
    pub const ALL: [Self; COUNT] = data::ALL;

    /// The Material Symbols snake_case name, such as `arrow_back`.
    pub const fn name(self) -> &'static str {
        data::NAMES[self as usize]
    }

    /// Look up a symbol by its exact Material Symbols name, such as `arrow_back`.
    pub fn from_name(name: &str) -> Option<Self> {
        let index = data::NAMES.binary_search(&name).ok()?;
        Some(Self::ALL[index])
    }

    /// The Outlined SVG path data (`d` attribute) in [`VIEW_BOX`].
    pub const fn outlined_path(self) -> &'static str {
        data::OUTLINED[self as usize]
    }

    /// The distinct Filled SVG path data (`d` attribute), or `None` when the
    /// filled form is identical to the outlined form.
    pub const fn filled_path(self) -> Option<&'static str> {
        data::FILLED[self as usize]
    }

    /// The Filled SVG path data when a distinct filled glyph exists, otherwise
    /// the Outlined path data.
    pub const fn filled_or_outlined_path(self) -> &'static str {
        match data::FILLED[self as usize] {
            Some(path) => path,
            None => data::OUTLINED[self as usize],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_sorted_and_round_trip() {
        assert_eq!(COUNT, 109);
        assert!(NAMES.windows(2).all(|pair| pair[0] < pair[1]));
        for (index, symbol) in MaterialSymbol::ALL.into_iter().enumerate() {
            assert_eq!(symbol as usize, index);
            assert_eq!(MaterialSymbol::from_name(symbol.name()), Some(symbol));
            assert!(!symbol.outlined_path().is_empty());
            assert!(!symbol.filled_or_outlined_path().is_empty());
        }
        assert_eq!(MaterialSymbol::Search.name(), "search");
        assert_eq!(MaterialSymbol::ArrowBack.name(), "arrow_back");
        assert_eq!(MaterialSymbol::from_name("Search"), None);
        assert!(MaterialSymbol::Favorite.filled_path().is_some());
        assert!(MaterialSymbol::Close.filled_path().is_none());
        assert_eq!(
            MaterialSymbol::Close.filled_or_outlined_path(),
            MaterialSymbol::Close.outlined_path()
        );
    }
}
