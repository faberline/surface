//! The built-in Material Symbols icons.

use std::sync::OnceLock;

use crate::VectorIcon;

mod data;

pub use data::MaterialSymbol;

static OUTLINED: [OnceLock<VectorIcon>; data::COUNT] = [const { OnceLock::new() }; data::COUNT];
static FILLED: [OnceLock<VectorIcon>; data::COUNT] = [const { OnceLock::new() }; data::COUNT];

impl MaterialSymbol {
    /// Every built-in symbol, in the order of its name.
    pub const ALL: [Self; data::COUNT] = data::ALL;

    /// The Material Symbols name, such as `arrow_back`.
    pub fn name(self) -> &'static str {
        data::NAMES[self as usize]
    }

    /// The symbol with this Material Symbols name, such as `arrow_back`.
    pub fn from_name(name: &str) -> Option<Self> {
        let index = data::NAMES.binary_search(&name).ok()?;
        Some(Self::ALL[index])
    }

    /// The Outlined icon: weight 400, grade 0, optical size 24, no fill.
    /// The icon is built on first use and then shared.
    pub fn icon(self) -> &'static VectorIcon {
        let index = self as usize;
        OUTLINED[index].get_or_init(|| build(data::OUTLINED[index]))
    }

    /// The filled icon, for a selected or active state. A symbol that has
    /// no separate filled drawing, such as `close`, returns its outline.
    pub fn filled(self) -> &'static VectorIcon {
        let index = self as usize;
        match data::FILLED[index] {
            Some(path) => FILLED[index].get_or_init(|| build(path)),
            None => self.icon(),
        }
    }

    #[cfg(test)]
    pub(crate) fn raw_outlined(self) -> &'static str {
        data::OUTLINED[self as usize]
    }

    #[cfg(test)]
    pub(crate) fn raw_filled(self) -> Option<&'static str> {
        data::FILLED[self as usize]
    }
}

fn build(path: &str) -> VectorIcon {
    VectorIcon::from_svg_path_in_view_box(path, VectorIcon::MATERIAL_SYMBOLS_VIEW_BOX)
        .expect("built-in symbol paths are checked by tests")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg_path::SvgPath;

    #[test]
    fn names_are_sorted_and_round_trip() {
        assert!(data::NAMES.windows(2).all(|pair| pair[0] < pair[1]));
        for (index, symbol) in MaterialSymbol::ALL.into_iter().enumerate() {
            assert_eq!(symbol as usize, index);
            assert_eq!(MaterialSymbol::from_name(symbol.name()), Some(symbol));
        }
        assert_eq!(MaterialSymbol::Search.name(), "search");
        assert_eq!(MaterialSymbol::ArrowBack.name(), "arrow_back");
        assert_eq!(MaterialSymbol::from_name("Search"), None);
    }

    #[test]
    fn every_symbol_builds_in_both_styles() {
        for symbol in MaterialSymbol::ALL {
            let name = symbol.name();
            for path in [
                Some(data::OUTLINED[symbol as usize]),
                data::FILLED[symbol as usize],
            ] {
                let Some(path) = path else { continue };
                assert!(
                    VectorIcon::from_svg_path_in_view_box(
                        path,
                        VectorIcon::MATERIAL_SYMBOLS_VIEW_BOX
                    )
                    .is_some(),
                    "{name}"
                );
            }
            // The cached icons are shared.
            assert!(std::ptr::eq(symbol.icon(), symbol.icon()));
            assert_eq!(
                std::ptr::eq(symbol.icon(), symbol.filled()),
                data::FILLED[symbol as usize].is_none(),
                "{name}"
            );
        }
        assert_ne!(
            MaterialSymbol::Favorite.icon(),
            MaterialSymbol::Favorite.filled()
        );
    }

    /// Surface fills with the even-odd rule and SVG fills with the non-zero
    /// rule. A built-in symbol must look the same under both.
    #[test]
    fn every_symbol_fills_the_same_with_even_odd_and_non_zero() {
        for symbol in MaterialSymbol::ALL {
            for path in [
                Some(data::OUTLINED[symbol as usize]),
                data::FILLED[symbol as usize],
            ] {
                let Some(path) = path else { continue };
                let contours = SvgPath::parse(path).unwrap().flatten(0.5);
                // Sample between the half-unit grid that the paths use.
                for row in 0..96 {
                    for column in 0..96 {
                        let x = f64::from(column) * 10. + 5.123;
                        let y = f64::from(row) * 10. - 960. + 5.217;
                        let winding = winding(&contours, [x, y]);
                        assert_eq!(
                            winding != 0,
                            winding % 2 != 0,
                            "{} at {x}, {y}: winding {winding}",
                            symbol.name()
                        );
                    }
                }
            }
        }
    }

    fn winding(contours: &[Vec<[f64; 2]>], [x, y]: [f64; 2]) -> i32 {
        let mut winding = 0;
        for contour in contours {
            for (index, a) in contour.iter().enumerate() {
                let b = contour[(index + 1) % contour.len()];
                if (a[1] <= y) != (b[1] <= y) {
                    let cross = a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                    if cross > x {
                        winding += if b[1] > a[1] { 1 } else { -1 };
                    }
                }
            }
        }
        winding
    }
}
