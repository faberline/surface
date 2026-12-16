//! Host-generic HTML node tree returned by all Material HTML components.

use std::borrow::Cow;
use std::fmt;

use surface_material_tokens::{Density, MotionScheme, TargetMode};

use crate::button::SubmitAction;
use crate::host::Host;

/// HTML data attribute controlling the two-tier MD3 density scale (`"0"`, `"-1"`, `"-2"`, `"-3"`).
pub const DENSITY_ATTR: &str = "data-sm-density";
/// HTML data attribute controlling the M3 motion scheme (`"expressive"` or `"standard"`).
pub const MOTION_ATTR: &str = "data-sm-motion";
/// HTML data attribute controlling hit-target routing (`"auto"`, `"touch"`, or `"pointer"`).
pub const TARGET_ATTR: &str = "data-sm-target";

/// A node in an HTML component tree.
///
/// Text inside the tree is always raw (unescaped). Escaping happens once when
/// the tree is serialized to HTML or handed to a downstream host.
pub enum Node<H: Host> {
    Element(Element<H>),
    Text(Cow<'static, str>),
    Slot(H::Slot),
}

/// An HTML element with attributes, host events, and child nodes.
pub struct Element<H: Host> {
    pub tag: &'static str,
    pub attributes: Vec<(Cow<'static, str>, Value)>,
    pub events: Vec<(Event, H::Handler)>,
    pub children: Vec<Node<H>>,
}

/// Attribute value on an [`Element`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    Text(Cow<'static, str>),
    Flag(bool),
}

/// DOM event kinds attached to elements by components.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    Click,
    Input,
    Change,
    Submit,
    Close,
    Toggle,
    KeyDown,
}

impl<H: Host> Node<H> {
    pub fn element(element: Element<H>) -> Self {
        Self::Element(element)
    }

    pub fn text(text: impl Into<Cow<'static, str>>) -> Self {
        Self::Text(text.into())
    }

    pub fn slot(slot: H::Slot) -> Self {
        Self::Slot(slot)
    }
}

impl<H: Host> Element<H> {
    pub fn new(tag: &'static str) -> Self {
        Self {
            tag,
            attributes: Vec::new(),
            events: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn attr(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.push_attr(name, value);
        self
    }

    pub fn opt_attr(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: Option<impl Into<Cow<'static, str>>>,
    ) -> Self {
        if let Some(value) = value {
            self.push_attr(name, value);
        }
        self
    }

    pub fn flag(mut self, name: impl Into<Cow<'static, str>>, value: bool) -> Self {
        self.push_flag(name, value);
        self
    }

    pub fn event(mut self, event: Event, handler: H::Handler) -> Self {
        self.push_event(event, handler);
        self
    }

    pub fn child(mut self, child: Node<H>) -> Self {
        self.push_child(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Node<H>>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn text(mut self, text: impl Into<Cow<'static, str>>) -> Self {
        self.children.push(Node::Text(text.into()));
        self
    }

    pub fn push_attr(
        &mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) {
        self.attributes
            .push((name.into(), Value::Text(value.into())));
    }

    pub fn push_flag(&mut self, name: impl Into<Cow<'static, str>>, value: bool) {
        self.attributes.push((name.into(), Value::Flag(value)));
    }

    pub fn push_event(&mut self, event: Event, handler: H::Handler) {
        self.events.push((event, handler));
    }

    pub fn push_child(&mut self, child: Node<H>) {
        self.children.push(child);
    }

    /// Set `data-sm-density="0|-1|-2|-3"` on this element (container or component).
    pub fn density(mut self, density: Density) -> Self {
        self.push_attr(DENSITY_ATTR, density.as_str());
        self
    }

    /// Set `data-sm-motion="expressive|standard"` on this element.
    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.push_attr(MOTION_ATTR, motion.as_str());
        self
    }

    /// Set `data-sm-target="auto|touch|pointer"` on this element.
    pub fn target_mode(mut self, mode: TargetMode) -> Self {
        self.push_attr(TARGET_ATTR, mode.as_str());
        self
    }

    pub(crate) fn push_density(&mut self, density: Option<Density>) {
        if let Some(d) = density {
            self.push_attr(DENSITY_ATTR, d.as_str());
        }
    }

    /// Push caller-supplied `data-*` attributes, rejecting any attribute whose
    /// name does not start with `data-` or contains invalid characters.
    pub(crate) fn push_data_attrs(
        &mut self,
        attrs: impl IntoIterator<Item = (Cow<'static, str>, Cow<'static, str>)>,
    ) -> Option<()> {
        for (name, value) in attrs {
            if !is_valid_data_attr_name(&name) {
                return None;
            }
            self.push_attr(name, value);
        }
        Some(())
    }

    pub fn into_node(self) -> Node<H> {
        Node::Element(self)
    }
}

pub(crate) fn apply_submit_attrs<H: Host>(el: &mut Element<H>, submit: SubmitAction) -> Option<()> {
    if let Some(name) = submit.name {
        if !name.is_empty() {
            el.push_attr("name", name);
        }
    }
    if let Some(value) = submit.value {
        el.push_attr("value", value);
    }
    if let Some(form) = submit.form {
        if !is_valid_id(&form) {
            return None;
        }
        el.push_attr("form", form);
    }
    Some(())
}

pub(crate) fn is_valid_id(id: &str) -> bool {
    !id.is_empty() && !id.chars().any(char::is_whitespace)
}

pub(crate) fn is_valid_data_attr_name(name: &str) -> bool {
    let Some(suffix) = name.strip_prefix("data-") else {
        return false;
    };
    !suffix.is_empty()
        && suffix
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

impl<H: Host> fmt::Debug for Node<H>
where
    H::Slot: fmt::Debug,
    H::Handler: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Element(el) => f.debug_tuple("Element").field(el).finish(),
            Self::Text(text) => f.debug_tuple("Text").field(text).finish(),
            Self::Slot(slot) => f.debug_tuple("Slot").field(slot).finish(),
        }
    }
}

impl<H: Host> Clone for Node<H>
where
    H::Slot: Clone,
    H::Handler: Clone,
{
    fn clone(&self) -> Self {
        match self {
            Self::Element(el) => Self::Element(el.clone()),
            Self::Text(text) => Self::Text(text.clone()),
            Self::Slot(slot) => Self::Slot(slot.clone()),
        }
    }
}

impl<H: Host> PartialEq for Node<H>
where
    H::Slot: PartialEq,
    H::Handler: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Element(a), Self::Element(b)) => a == b,
            (Self::Text(a), Self::Text(b)) => a == b,
            (Self::Slot(a), Self::Slot(b)) => a == b,
            _ => false,
        }
    }
}

impl<H: Host> Eq for Node<H>
where
    H::Slot: Eq,
    H::Handler: Eq,
{
}

impl<H: Host> fmt::Debug for Element<H>
where
    H::Slot: fmt::Debug,
    H::Handler: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Element")
            .field("tag", &self.tag)
            .field("attributes", &self.attributes)
            .field("events", &self.events)
            .field("children", &self.children)
            .finish()
    }
}

impl<H: Host> Clone for Element<H>
where
    H::Slot: Clone,
    H::Handler: Clone,
{
    fn clone(&self) -> Self {
        Self {
            tag: self.tag,
            attributes: self.attributes.clone(),
            events: self.events.clone(),
            children: self.children.clone(),
        }
    }
}

impl<H: Host> PartialEq for Element<H>
where
    H::Slot: PartialEq,
    H::Handler: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.tag == other.tag
            && self.attributes == other.attributes
            && self.events == other.events
            && self.children == other.children
    }
}

impl<H: Host> Eq for Element<H>
where
    H::Slot: Eq,
    H::Handler: Eq,
{
}
