//! The decisions of the web adapter for `Node::image_description`.
//! These tests read the attribute values the adapter writes. They run
//! natively. No browser runs, so they do not show what a screen reader says.
#[path = "../src/web_accessibility/descriptions.rs"]
mod descriptions;
#[path = "../src/web_accessibility/image.rs"]
mod image;

use descriptions::DescriptionRelations;
use image::ImageText;
use std::collections::BTreeSet;
use surface::{Length, Node, RasterImage, Role, Style, TextMeasurer};
use surface_app::{Application, Runtime, View};

const ALT: &str = "A map of the harbour";

fn pixels() -> RasterImage {
    RasterImage::new(1, 1, vec![0, 0, 0, 255]).unwrap()
}

/// The `role` and `aria-label` attributes of the element, then the text of
/// the hidden element that `aria-describedby` names first. `role` is the
/// role the adapter gives the node without its image.
fn attributes<'a>(
    node: &'a Node,
    role: Option<&'static str>,
    leaf: bool,
) -> (Option<&'static str>, &'a str, Option<&'a str>) {
    let image = ImageText::of(node, role, leaf);
    (
        ImageText::role(image, role),
        ImageText::label(image).unwrap_or(node.name()),
        ImageText::description(image),
    )
}

#[test]
fn a_described_group_is_an_image_or_a_described_container() {
    let image = |name| {
        Node::new(Role::Group, name)
            .raster_image(pixels())
            .image_description(ALT)
    };
    // A group without children is an image. The text replaces its name.
    assert_eq!(attributes(&image(""), None, true), (Some("img"), ALT, None));
    assert_eq!(
        attributes(&image("Preview"), Some("group"), true),
        (Some("img"), ALT, None)
    );
    // A group with children keeps its role and name. The text is described.
    assert_eq!(
        attributes(&image("Card"), Some("group"), false),
        (Some("group"), "Card", Some(ALT))
    );
    // A container without a name needs a role to carry the description.
    assert_eq!(
        attributes(&image(""), None, false),
        (Some("group"), "", Some(ALT))
    );
    // A group with other semantics keeps them, with or without children.
    for leaf in [true, false] {
        assert_eq!(
            attributes(
                &image("Tools").toolbar_semantics(false),
                Some("toolbar"),
                leaf
            ),
            (Some("toolbar"), "Tools", Some(ALT))
        );
    }
}

#[test]
fn an_image_without_a_description_is_not_exposed_as_an_image() {
    let plain = |name| Node::new(Role::Group, name).raster_image(pixels());
    for leaf in [true, false] {
        // Pixels alone are decorative: no image role and no description.
        assert_eq!(attributes(&plain(""), None, leaf), (None, "", None));
        assert_eq!(
            attributes(&plain("Plain"), Some("group"), leaf),
            (Some("group"), "Plain", None)
        );
        // A blank description is the same as none.
        for blank in ["", " \t\n", "\u{3000}"] {
            assert_eq!(
                attributes(&plain("").image_description(blank), None, leaf),
                (None, "", None),
                "{blank:?}"
            );
        }
        // A description without pixels is not an image on screen.
        assert_eq!(
            attributes(
                &Node::new(Role::Group, "No pixels").image_description(ALT),
                Some("group"),
                leaf
            ),
            (Some("group"), "No pixels", None)
        );
    }
}

#[test]
fn a_control_with_pixels_ignores_the_image_description() {
    for (role, aria) in [
        (Role::Button, "button"),
        (Role::Checkbox, "checkbox"),
        (Role::ListItem, "listitem"),
    ] {
        let control = Node::new(role, "Avatar")
            .raster_image(pixels())
            .image_description("A portrait");
        for leaf in [true, false] {
            // The control's own label names it.
            assert_eq!(
                attributes(&control, Some(aria), leaf),
                (Some(aria), "Avatar", None),
                "{aria}"
            );
        }
    }
}

struct Gallery;

impl Application for Gallery {
    type Message = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> View<()> {
        let image = |name, id| {
            Node::new(Role::Group, name)
                .id(id)
                .styled(Style::row().height(Length::Px(48.)))
                .raster_image(pixels())
        };
        let text = |id, content| View::new(Node::new(Role::Text, "").id(id).text(content));
        let open = |id| {
            View::new(
                Node::new(Role::Button, "Open")
                    .id(id)
                    .styled(Style::row().width(Length::Px(80.)).height(Length::Px(24.))),
            )
        };
        View::new(Node::new(Role::Window, "Gallery").styled(Style::column())).children([
            View::new(
                image("Card", "card")
                    .image_description(ALT)
                    .described_by_texts(["caption", "credit"]),
            )
            .children([open("open-card")]),
            View::new(image("Bare card", "bare").image_description(ALT))
                .children([open("open-bare")]),
            View::new(
                image("Preview", "leaf")
                    .image_description(ALT)
                    .described_by_texts(["caption"]),
            ),
            View::new(image("Plain card", "plain").described_by_texts(["caption"]))
                .children([open("open-plain")]),
            text("caption", "Drawn in 1890."),
            text("credit", "City archive."),
        ])
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size / 2., size)
    }
}

#[test]
fn a_container_reads_the_image_description_before_its_own_description() {
    let mut runtime = Runtime::new(Gallery).unwrap();
    runtime.render(320., 480., &mut Metrics).unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    let visible: BTreeSet<_> = runtime
        .dom()
        .iter()
        .filter_map(|(id, _)| {
            let node = frame.node(id)?;
            let rect = node.layout.bounds.intersect(node.layout.clip);
            (rect.width > 0. && rect.height > 0.).then_some(id)
        })
        .collect();
    let relations = DescriptionRelations::collect(&frame, &visible);
    assert!(relations.clipped_text.is_empty());

    let by_id = |key| runtime.dom().by_id(key).unwrap();
    let text_id = |key| {
        let id = by_id(key);
        assert!(visible.contains(&id), "{key}");
        assert!(relations.text_targets.contains(&id), "{key}");
        format!("surface-accessibility-text-{}", id.index())
    };
    // The `aria-describedby` value of a node, as the adapter composes it.
    let described_by = |key| {
        let id = by_id(key);
        assert!(visible.contains(&id), "{key}");
        let node = frame.node(id).unwrap().node;
        let leaf = !frame.children(id).any(|child| visible.contains(&child));
        let image = ImageText::of(node, Some("group"), leaf);
        let hidden = ImageText::description(image).map(|_| image::description_id(id));
        image::described_by(
            None,
            hidden.as_deref(),
            relations.described_by(id).as_deref(),
        )
    };

    // Both texts are one description: the image first, then the authored
    // texts in their order. This is the order of the macOS adapter.
    let card = format!("surface-accessibility-image-{}", by_id("card").index());
    assert_eq!(
        described_by("card"),
        Some(format!(
            "{card} {} {}",
            text_id("caption"),
            text_id("credit")
        ))
    );
    // The image description alone is still a referenced element.
    assert_eq!(
        described_by("bare"),
        Some(format!(
            "surface-accessibility-image-{}",
            by_id("bare").index()
        ))
    );
    // An image has the text as its label. Only the authored text describes it.
    assert_eq!(described_by("leaf"), Some(text_id("caption")));
    // Without an image description nothing is added.
    assert_eq!(described_by("plain"), Some(text_id("caption")));
}

#[test]
fn the_selected_value_stays_first_in_the_description() {
    assert_eq!(
        image::described_by(Some("value"), Some("image"), Some("hint other")).as_deref(),
        Some("value image hint other")
    );
    assert_eq!(
        image::described_by(Some("value"), None, Some("hint")).as_deref(),
        Some("value hint")
    );
    assert_eq!(
        image::described_by(None, Some("image"), None).as_deref(),
        Some("image")
    );
    assert_eq!(image::described_by(None, None, None), None);
}
