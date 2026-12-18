//! Zero-JS SSR Editorial Atlas HTML primitives (`SuiteBar`, `SpecGrid`, `PolicyBox`).
//!
//! All primitives build host-generic [`Node<H>`] trees whose text and attribute
//! values are escaped in a single pass by [`crate::render::render_node`], and
//! validate link destinations through [`Href::new`] to reject unsafe schemes.

use crate::host::{Host, Plain};
use crate::href::Href;
use crate::node::{Element, Node};
use crate::render::render_node;

/// CSS rules for the Editorial Atlas primitives, scoped to `.vc-*` classes and
/// driven by `--vc-*` CSS custom properties. Strictly CSP-safe.
pub const ATLAS_CSS: &str = r#"/* Editorial Atlas SSR primitives (.vc-*) */
:where(.vc-suite-bar, .vc-spec-grid, .vc-policy-box) {
  --vc-surface: #ffffff;
  --vc-surface-muted: #f7f5f0;
  --vc-ink: #1a1917;
  --vc-ink-muted: #5a574f;
  --vc-border: #dcd7cc;
  --vc-accent: #1d4ed8;
  --vc-accent-ink: #ffffff;
  --vc-warning-bg: #fff7ed;
  --vc-warning-border: #c2410c;
  --vc-warning-ink: #7c2d12;
  --vc-radius: 6px;
  --vc-gap: 0.75rem;
  box-sizing: border-box;
  color: var(--vc-ink);
}

.vc-suite-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: var(--vc-gap);
  padding: 0.625rem 1rem;
  background: var(--vc-surface);
  border-bottom: 1px solid var(--vc-border);
}

.vc-suite-bar__list {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.375rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.vc-suite-bar__item {
  margin: 0;
  padding: 0;
}

.vc-suite-bar__link,
.vc-suite-bar__lang {
  display: inline-flex;
  align-items: center;
  padding: 0.375rem 0.75rem;
  border-radius: var(--vc-radius);
  color: var(--vc-ink);
  text-decoration: none;
  font-weight: 500;
  line-height: 1.3;
  transition: background-color 140ms ease, color 140ms ease;
}

.vc-suite-bar__link:hover,
.vc-suite-bar__lang:hover {
  background: var(--vc-surface-muted);
}

.vc-suite-bar__link:focus-visible,
.vc-suite-bar__lang:focus-visible {
  outline: 2px solid var(--vc-accent);
  outline-offset: 2px;
}

.vc-suite-bar__link--active {
  background: var(--vc-accent);
  color: var(--vc-accent-ink);
}

.vc-suite-bar__link--active:hover {
  background: var(--vc-accent);
  color: var(--vc-accent-ink);
}

.vc-suite-bar__lang {
  border: 1px solid var(--vc-border);
  font-size: 0.875rem;
}

.vc-spec-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
  gap: var(--vc-gap);
  margin: 0;
  padding: 0;
}

.vc-spec-grid__row {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  padding: 0.75rem 0.875rem;
  background: var(--vc-surface-muted);
  border: 1px solid var(--vc-border);
  border-radius: var(--vc-radius);
}

.vc-spec-grid__row--warning {
  background: var(--vc-warning-bg);
  border-color: var(--vc-warning-border);
  color: var(--vc-warning-ink);
}

.vc-spec-grid__term {
  margin: 0;
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--vc-ink-muted);
}

.vc-spec-grid__row--warning .vc-spec-grid__term {
  color: var(--vc-warning-ink);
}

.vc-spec-grid__detail {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 500;
  line-height: 1.4;
}

.vc-policy-box {
  padding: 1rem 1.125rem;
  background: var(--vc-surface-muted);
  border: 1px solid var(--vc-border);
  border-inline-start: 4px solid var(--vc-accent);
  border-radius: var(--vc-radius);
}

.vc-policy-box__header {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5rem;
  margin-bottom: 0.5rem;
}

.vc-policy-box__title {
  margin: 0;
  font-size: 1rem;
  font-weight: 600;
  line-height: 1.3;
}

.vc-policy-box__verified {
  font-size: 0.8125rem;
  color: var(--vc-ink-muted);
  white-space: nowrap;
}

.vc-policy-box__body {
  margin: 0;
  line-height: 1.5;
}

.vc-policy-box__rules {
  margin: 0.625rem 0 0;
  padding-inline-start: 1.25rem;
  line-height: 1.5;
}

.vc-policy-box__rule + .vc-policy-box__rule {
  margin-top: 0.25rem;
}

@media (prefers-reduced-motion: reduce) {
  .vc-suite-bar__link,
  .vc-suite-bar__lang {
    transition: none;
  }
}
"#;

/// Return the scoped `.vc-*` CSS rules for Editorial Atlas SSR primitives.
pub fn atlas_css() -> &'static str {
    ATLAS_CSS
}

/// A navigation item inside [`SuiteBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SuiteBarItem<'a> {
    pub label: &'a str,
    pub href: &'a str,
    pub active: bool,
}

impl<'a> SuiteBarItem<'a> {
    pub fn new(label: &'a str, href: &'a str, active: bool) -> Self {
        Self {
            label,
            href,
            active,
        }
    }
}

/// Optional language toggle link rendered in [`SuiteBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SuiteBarLangToggle<'a> {
    pub label: &'a str,
    pub href: &'a str,
    pub hreflang: Option<&'a str>,
}

impl<'a> SuiteBarLangToggle<'a> {
    pub fn new(label: &'a str, href: &'a str, hreflang: Option<&'a str>) -> Self {
        Self {
            label,
            href,
            hreflang,
        }
    }
}

/// Accessible global brand/navigation bar (`<nav class="vc-suite-bar" aria-label="...">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteBar<'a> {
    pub aria_label: &'a str,
    pub items: Vec<SuiteBarItem<'a>>,
    pub lang_toggle: Option<SuiteBarLangToggle<'a>>,
}

impl<'a> SuiteBar<'a> {
    pub fn new(aria_label: &'a str) -> Self {
        Self {
            aria_label,
            items: Vec::new(),
            lang_toggle: None,
        }
    }

    pub fn item(mut self, label: &'a str, href: &'a str, active: bool) -> Self {
        self.items.push(SuiteBarItem::new(label, href, active));
        self
    }

    pub fn push_item(mut self, item: SuiteBarItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SuiteBarItem<'a>>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn lang_toggle(mut self, label: &'a str, href: &'a str, hreflang: Option<&'a str>) -> Self {
        self.lang_toggle = Some(SuiteBarLangToggle::new(label, href, hreflang));
        self
    }

    pub fn with_lang_toggle(mut self, toggle: SuiteBarLangToggle<'a>) -> Self {
        self.lang_toggle = Some(toggle);
        self
    }

    /// Build a host-generic [`Node<H>`] tree for this [`SuiteBar`].
    ///
    /// Returns `None` if `aria_label` is blank, `items` is empty, any item or
    /// language toggle has a blank label or an unsafe/invalid URL per [`Href::new`],
    /// or `hreflang` is `Some` and blank.
    pub fn to_node<H: Host>(&self) -> Option<Node<H>> {
        if self.aria_label.trim().is_empty() || self.items.is_empty() {
            return None;
        }

        let mut list = Element::new("ul").attr("class", "vc-suite-bar__list");
        for item in &self.items {
            if item.label.trim().is_empty() {
                return None;
            }
            let safe_href = Href::new(item.href)?;
            let class = if item.active {
                "vc-suite-bar__link vc-suite-bar__link--active"
            } else {
                "vc-suite-bar__link"
            };
            let mut link = Element::new("a")
                .attr("class", class)
                .attr("href", safe_href.into_string());
            if item.active {
                link.push_attr("aria-current", "page");
            }
            link.push_child(Node::text(item.label.to_owned()));

            list.push_child(Node::element(
                Element::new("li")
                    .attr("class", "vc-suite-bar__item")
                    .child(Node::element(link)),
            ));
        }

        let mut nav = Element::new("nav")
            .attr("class", "vc-suite-bar")
            .attr("aria-label", self.aria_label.to_owned())
            .child(Node::element(list));

        if let Some(toggle) = &self.lang_toggle {
            if toggle.label.trim().is_empty() {
                return None;
            }
            let safe_href = Href::new(toggle.href)?;
            let mut lang_link = Element::new("a")
                .attr("class", "vc-suite-bar__lang")
                .attr("href", safe_href.into_string());
            if let Some(hreflang) = toggle.hreflang {
                if hreflang.trim().is_empty() {
                    return None;
                }
                lang_link.push_attr("hreflang", hreflang.to_owned());
            }
            lang_link.push_child(Node::text(toggle.label.to_owned()));
            nav.push_child(Node::element(lang_link));
        }

        Some(Node::element(nav))
    }

    /// Serialize this [`SuiteBar`] directly into an escaped HTML string.
    pub fn render(&self) -> Option<String> {
        self.to_node::<Plain>().map(|node| render_node(&node))
    }
}

/// Functional helper to build a [`SuiteBar`] [`Node<H>`].
pub fn suite_bar<H: Host>(bar: &SuiteBar<'_>) -> Option<Node<H>> {
    bar.to_node()
}

/// A single key-value entry inside [`SpecGrid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpecItem<'a> {
    pub term: &'a str,
    pub detail: &'a str,
    pub warning: bool,
}

impl<'a> SpecItem<'a> {
    pub fn new(term: &'a str, detail: &'a str) -> Self {
        Self {
            term,
            detail,
            warning: false,
        }
    }

    pub fn warning(term: &'a str, detail: &'a str) -> Self {
        Self {
            term,
            detail,
            warning: true,
        }
    }

    pub fn with_warning(mut self, warning: bool) -> Self {
        self.warning = warning;
        self
    }
}

/// Semantic `<dl class="vc-spec-grid">` key-value decision specification grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpecGrid<'a> {
    pub aria_label: Option<&'a str>,
    pub items: Vec<SpecItem<'a>>,
}

impl<'a> SpecGrid<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }

    pub fn item(mut self, term: &'a str, detail: &'a str) -> Self {
        self.items.push(SpecItem::new(term, detail));
        self
    }

    pub fn warning_item(mut self, term: &'a str, detail: &'a str) -> Self {
        self.items.push(SpecItem::warning(term, detail));
        self
    }

    pub fn push(mut self, item: SpecItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SpecItem<'a>>) -> Self {
        self.items.extend(items);
        self
    }

    /// Build a host-generic [`Node<H>`] tree for this [`SpecGrid`].
    ///
    /// Returns `None` if `items` is empty, `aria_label` is `Some` and blank,
    /// or any item has a blank `term` or `detail`.
    pub fn to_node<H: Host>(&self) -> Option<Node<H>> {
        if self.items.is_empty() {
            return None;
        }
        let mut dl = Element::new("dl").attr("class", "vc-spec-grid");
        if let Some(label) = self.aria_label {
            if label.trim().is_empty() {
                return None;
            }
            dl.push_attr("aria-label", label.to_owned());
        }

        for item in &self.items {
            if item.term.trim().is_empty() || item.detail.trim().is_empty() {
                return None;
            }
            let mut row = if item.warning {
                Element::new("div")
                    .attr("class", "vc-spec-grid__row vc-spec-grid__row--warning")
                    .attr("data-vc-tone", "warning")
            } else {
                Element::new("div").attr("class", "vc-spec-grid__row")
            };
            row.push_child(Node::element(
                Element::new("dt")
                    .attr("class", "vc-spec-grid__term")
                    .child(Node::text(item.term.to_owned())),
            ));
            row.push_child(Node::element(
                Element::new("dd")
                    .attr("class", "vc-spec-grid__detail")
                    .child(Node::text(item.detail.to_owned())),
            ));
            dl.push_child(Node::element(row));
        }

        Some(Node::element(dl))
    }

    /// Serialize this [`SpecGrid`] directly into an escaped HTML string.
    pub fn render(&self) -> Option<String> {
        self.to_node::<Plain>().map(|node| render_node(&node))
    }
}

/// Functional helper to build a [`SpecGrid`] [`Node<H>`].
pub fn spec_grid<H: Host>(grid: &SpecGrid<'_>) -> Option<Node<H>> {
    grid.to_node()
}

/// Semantic `<aside class="vc-policy-box">` practical booking/queue rule callout
/// with a verified date stamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyBox<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub verified_date: &'a str,
    pub verified_label: &'a str,
    pub rules: Vec<&'a str>,
}

impl<'a> PolicyBox<'a> {
    pub fn new(title: &'a str, body: &'a str, verified_date: &'a str) -> Self {
        Self {
            title,
            body,
            verified_date,
            verified_label: "Verified",
            rules: Vec::new(),
        }
    }

    pub fn verified_label(mut self, label: &'a str) -> Self {
        self.verified_label = label;
        self
    }

    pub fn rule(mut self, rule: &'a str) -> Self {
        self.rules.push(rule);
        self
    }

    pub fn rules(mut self, rules: impl IntoIterator<Item = &'a str>) -> Self {
        self.rules.extend(rules);
        self
    }

    /// Build a host-generic [`Node<H>`] tree for this [`PolicyBox`].
    ///
    /// Returns `None` if `title`, `body`, `verified_date`, `verified_label`,
    /// or any entry in `rules` is blank.
    pub fn to_node<H: Host>(&self) -> Option<Node<H>> {
        if self.title.trim().is_empty()
            || self.body.trim().is_empty()
            || self.verified_date.trim().is_empty()
            || self.verified_label.trim().is_empty()
        {
            return None;
        }

        let header = Element::new("header")
            .attr("class", "vc-policy-box__header")
            .child(Node::element(
                Element::new("h3")
                    .attr("class", "vc-policy-box__title")
                    .child(Node::text(self.title.to_owned())),
            ))
            .child(Node::element(
                Element::new("time")
                    .attr("class", "vc-policy-box__verified")
                    .attr("datetime", self.verified_date.to_owned())
                    .child(Node::text(format!(
                        "{}: {}",
                        self.verified_label, self.verified_date
                    ))),
            ));

        let mut aside = Element::new("aside")
            .attr("class", "vc-policy-box")
            .attr("aria-label", self.title.to_owned())
            .child(Node::element(header))
            .child(Node::element(
                Element::new("p")
                    .attr("class", "vc-policy-box__body")
                    .child(Node::text(self.body.to_owned())),
            ));

        if !self.rules.is_empty() {
            let mut list = Element::new("ul").attr("class", "vc-policy-box__rules");
            for rule in &self.rules {
                if rule.trim().is_empty() {
                    return None;
                }
                list.push_child(Node::element(
                    Element::new("li")
                        .attr("class", "vc-policy-box__rule")
                        .child(Node::text((*rule).to_owned())),
                ));
            }
            aside.push_child(Node::element(list));
        }

        Some(Node::element(aside))
    }

    /// Serialize this [`PolicyBox`] directly into an escaped HTML string.
    pub fn render(&self) -> Option<String> {
        self.to_node::<Plain>().map(|node| render_node(&node))
    }
}

/// Functional helper to build a [`PolicyBox`] [`Node<H>`].
pub fn policy_box<H: Host>(policy: &PolicyBox<'_>) -> Option<Node<H>> {
    policy.to_node()
}
