use surface::{Props, Style};

/// Result of resolving an element's style without parsing CSS in Surface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolved {
    pub style: Style,
    pub dropped: Vec<String>,
}

impl Resolved {
    pub fn new(style: Style) -> Self {
        Self {
            style,
            dropped: Vec::new(),
        }
    }

    pub fn with_dropped(mut self, dropped: Vec<String>) -> Self {
        self.dropped = dropped;
        self
    }
}

/// Resolves an intrinsic element's tag and props into a `surface::Style`.
pub trait StyleResolver {
    fn resolve(&mut self, tag: &str, props: &Props) -> Resolved;
}

/// Default resolver that performs no CSS parsing.
///
/// Always returns `Style::default()` and records any non-empty inline `style`
/// prop string as dropped.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultResolver;

impl StyleResolver for DefaultResolver {
    fn resolve(&mut self, _tag: &str, props: &Props) -> Resolved {
        let dropped = props
            .style()
            .filter(|s| !s.trim().is_empty())
            .map(|s| vec![s.to_owned()])
            .unwrap_or_default();
        Resolved {
            style: Style::default(),
            dropped,
        }
    }
}
