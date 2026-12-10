//! Where the text alternative of a node's raster image goes on the web.
//! Nothing here uses a browser type, so native tests can read each decision.

use surface::{Node, NodeId, Role};

/// How a group that shows image pixels reads its text alternative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImageText<'a> {
    /// The node is an image. The text is its label.
    Label(&'a str),
    /// The node keeps its role and name. The text starts its description.
    Description(&'a str),
}

impl<'a> ImageText<'a> {
    /// `role` is the ARIA role of the node without its image. `leaf` says
    /// that the node has no visible children.
    pub(super) fn of(node: &'a Node, role: Option<&str>, leaf: bool) -> Option<Self> {
        // A snapshot keeps the description without the pixels, so both are
        // required. Another role is named by its own label.
        let text = node
            .image_description_text()
            .filter(|_| node.role() == Role::Group && node.has_raster_image())?;
        Some(if leaf && matches!(role, None | Some("group")) {
            Self::Label(text)
        } else {
            Self::Description(text)
        })
    }

    /// The ARIA role of the node with its image.
    pub(super) fn role(image: Option<Self>, role: Option<&'static str>) -> Option<&'static str> {
        match image {
            Some(Self::Label(_)) => Some("img"),
            // A described container needs a role to carry its description.
            Some(Self::Description(_)) => role.or(Some("group")),
            None => role,
        }
    }

    /// The text that replaces the node's name as its label.
    pub(super) fn label(image: Option<Self>) -> Option<&'a str> {
        match image {
            Some(Self::Label(text)) => Some(text),
            _ => None,
        }
    }

    /// The text that a hidden element supplies to the node's description.
    pub(super) fn description(image: Option<Self>) -> Option<&'a str> {
        match image {
            Some(Self::Description(text)) => Some(text),
            _ => None,
        }
    }
}

/// The ID of the hidden element that holds a container's image description.
pub(super) fn description_id(id: NodeId) -> String {
    format!("surface-accessibility-image-{}", id.index())
}

/// The `aria-describedby` value: ID references in reading order.
///
/// A browser reads `aria-describedby` and ignores `aria-description` on the
/// same element. So the image description is one more referenced element,
/// not a second attribute. It comes before the authored references, as the
/// macOS adapter joins the same texts. The selected value of an adjustable
/// control stays first.
pub(super) fn described_by(
    value: Option<&str>,
    image: Option<&str>,
    authored: Option<&str>,
) -> Option<String> {
    let references: Vec<_> = [value, image, authored].into_iter().flatten().collect();
    (!references.is_empty()).then(|| references.join(" "))
}
