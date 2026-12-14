//! Structural HTML validation helper for component trees and composed pages.

use std::collections::HashSet;

use crate::host::Plain;
use crate::node::{Element, Node, Value};

/// Structural HTML or accessibility rule violation detected by [`validate_tree`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidationError {
    /// More than one element in the tree shares the same `id`.
    DuplicateId(String),
    /// A `<label for="...">` references an ID that does not exist in the tree.
    DanglingFor { target: String },
    /// An `aria-describedby` token references an ID that does not exist in the tree.
    DanglingAriaDescribedBy {
        element_tag: &'static str,
        target: String,
    },
    /// An `aria-labelledby` token references an ID that does not exist in the tree.
    DanglingAriaLabelledBy {
        element_tag: &'static str,
        target: String,
    },
    /// An interactive control is nested inside `<button>` or `<a>`.
    NestedInteractiveControl {
        ancestor_tag: &'static str,
        descendant_tag: &'static str,
    },
    /// Forbidden inline `<script>`, `<style>`, `style` attribute, or `on*` attribute.
    ForbiddenInlineCode {
        element_tag: &'static str,
        detail: String,
    },
}

/// Validate a [`Node<Plain>`] tree against Surface's HTML structural invariants.
///
/// Checks:
/// - No duplicate `id` attributes
/// - Every `<label for="...">`, `aria-describedby`, and `aria-labelledby` target exists
/// - No interactive control is nested inside `<button>` or `<a>`
/// - No `<script>`, `<style>`, `style` attribute, or `on*` event handler attribute
pub fn validate_tree(root: &Node<Plain>) -> Result<(), Vec<ValidationError>> {
    validate_nodes(std::slice::from_ref(root))
}

/// Validate a forest of [`Node<Plain>`] trees against Surface's HTML structural invariants.
pub fn validate_nodes(nodes: &[Node<Plain>]) -> Result<(), Vec<ValidationError>> {
    let mut ids = HashSet::new();
    let mut errors = Vec::new();
    let mut for_refs = Vec::new();
    let mut described_refs = Vec::new();
    let mut labelled_refs = Vec::new();

    for node in nodes {
        collect(
            node,
            None,
            &mut ids,
            &mut for_refs,
            &mut described_refs,
            &mut labelled_refs,
            &mut errors,
        );
    }

    for target in for_refs {
        if !ids.contains(&target) {
            errors.push(ValidationError::DanglingFor { target });
        }
    }
    for (element_tag, target) in described_refs {
        if !ids.contains(&target) {
            errors.push(ValidationError::DanglingAriaDescribedBy {
                element_tag,
                target,
            });
        }
    }
    for (element_tag, target) in labelled_refs {
        if !ids.contains(&target) {
            errors.push(ValidationError::DanglingAriaLabelledBy {
                element_tag,
                target,
            });
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn collect(
    node: &Node<Plain>,
    interactive_ancestor: Option<&'static str>,
    ids: &mut HashSet<String>,
    for_refs: &mut Vec<String>,
    described_refs: &mut Vec<(&'static str, String)>,
    labelled_refs: &mut Vec<(&'static str, String)>,
    errors: &mut Vec<ValidationError>,
) {
    match node {
        Node::Text(_) => {}
        Node::Slot(children) => {
            for child in children {
                collect(
                    child,
                    interactive_ancestor,
                    ids,
                    for_refs,
                    described_refs,
                    labelled_refs,
                    errors,
                );
            }
        }
        Node::Element(el) => {
            if matches!(el.tag, "script" | "style") {
                errors.push(ValidationError::ForbiddenInlineCode {
                    element_tag: el.tag,
                    detail: format!("<{}> element is forbidden", el.tag),
                });
            }

            if let Some(ancestor_tag) = interactive_ancestor {
                if is_interactive_element(el) {
                    errors.push(ValidationError::NestedInteractiveControl {
                        ancestor_tag,
                        descendant_tag: el.tag,
                    });
                }
            }

            for (name, value) in &el.attributes {
                let lower = name.to_ascii_lowercase();
                if lower == "style" || lower.starts_with("on") {
                    errors.push(ValidationError::ForbiddenInlineCode {
                        element_tag: el.tag,
                        detail: format!("attribute `{name}` is forbidden"),
                    });
                }

                if let Value::Text(text) = value {
                    match name.as_ref() {
                        "id" => {
                            if !ids.insert(text.to_string()) {
                                errors.push(ValidationError::DuplicateId(text.to_string()));
                            }
                        }
                        "for" if el.tag == "label" => {
                            for_refs.push(text.to_string());
                        }
                        "aria-describedby" => {
                            for token in text.split_ascii_whitespace() {
                                described_refs.push((el.tag, token.to_owned()));
                            }
                        }
                        "aria-labelledby" => {
                            for token in text.split_ascii_whitespace() {
                                labelled_refs.push((el.tag, token.to_owned()));
                            }
                        }
                        _ => {}
                    }
                }
            }

            let next_ancestor = if interactive_ancestor.is_some() {
                interactive_ancestor
            } else if matches!(el.tag, "button" | "a") {
                Some(el.tag)
            } else {
                None
            };

            for child in &el.children {
                collect(
                    child,
                    next_ancestor,
                    ids,
                    for_refs,
                    described_refs,
                    labelled_refs,
                    errors,
                );
            }
        }
    }
}

fn is_interactive_element(el: &Element<Plain>) -> bool {
    if matches!(
        el.tag,
        "a" | "button" | "input" | "select" | "textarea" | "details" | "summary" | "label"
    ) {
        return true;
    }
    el.attributes.iter().any(|(name, value)| {
        if name == "tabindex" {
            return true;
        }
        if name == "role" {
            if let Value::Text(role) = value {
                return matches!(
                    role.as_ref(),
                    "button" | "link" | "checkbox" | "radio" | "switch" | "textbox" | "tab"
                );
            }
        }
        false
    })
}
