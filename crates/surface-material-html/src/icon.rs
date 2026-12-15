//! Inline SVG icon nodes backed by `surface_material_tokens::MaterialSymbol`
//! or caller-supplied SVG paths.

use std::borrow::Cow;

use surface_material_tokens::symbols::{MaterialSymbol, VIEW_BOX_STR};

use crate::host::Host;
use crate::node::{Element, Node};

/// Source of an inline Material icon's SVG path data (`0 -960 960 960` viewBox).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum IconSource {
    /// Built-in Material Symbols Outlined glyph.
    Symbol(MaterialSymbol),
    /// Built-in Material Symbols Filled glyph (falls back to outlined when identical).
    SymbolFilled(MaterialSymbol),
    /// Caller-supplied SVG `<path d="...">` string in the `0 -960 960 960` viewBox.
    Path(Cow<'static, str>),
}

impl IconSource {
    /// Create a custom icon from raw SVG path `d` commands.
    pub fn custom_path(path: impl Into<Cow<'static, str>>) -> Self {
        Self::Path(path.into())
    }

    /// Resolve the SVG path `d` string for this icon.
    pub fn path(&self) -> &str {
        match self {
            Self::Symbol(sym) => sym.outlined_path(),
            Self::SymbolFilled(sym) => sym.filled_or_outlined_path(),
            Self::Path(path) => path.as_ref(),
        }
    }

    fn path_cow(&self) -> Cow<'static, str> {
        match self {
            Self::Symbol(sym) => Cow::Borrowed(sym.outlined_path()),
            Self::SymbolFilled(sym) => Cow::Borrowed(sym.filled_or_outlined_path()),
            Self::Path(path) => path.clone(),
        }
    }
}

impl From<MaterialSymbol> for IconSource {
    fn from(symbol: MaterialSymbol) -> Self {
        Self::Symbol(symbol)
    }
}

/// Build an inline decorative `<svg>` [`Element`] for an [`IconSource`].
///
/// Emits `viewBox="0 -960 960 960" fill="currentColor" aria-hidden="true" focusable="false"`.
pub fn icon_element<H: Host>(source: &IconSource, class: Option<&'static str>) -> Element<H> {
    let mut svg = Element::new("svg");
    if let Some(class) = class {
        svg.push_attr("class", class);
    }
    svg.push_attr("viewBox", VIEW_BOX_STR);
    svg.push_attr("fill", "currentColor");
    svg.push_flag("aria-hidden", true);
    svg.push_attr("focusable", "false");
    svg.push_child(
        Element::new("path")
            .attr("d", source.path_cow())
            .into_node(),
    );
    svg
}

/// Build an inline decorative `<svg>` [`Node`] for an [`IconSource`].
pub fn icon_node<H: Host>(source: &IconSource, class: Option<&'static str>) -> Node<H> {
    icon_element(source, class).into_node()
}
