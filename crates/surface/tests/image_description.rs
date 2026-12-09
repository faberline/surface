//! The text alternative of a node's raster image.
use surface::{DomSnapshot, MicroDom, Node, RasterImage, Role};

const BLANK: [&str; 4] = ["", " ", "\t\n", "\u{3000}"];

fn pixels() -> RasterImage {
    RasterImage::new(1, 1, vec![7, 8, 9, 255]).unwrap()
}

#[test]
fn a_description_is_kept_as_given_and_is_cloned() {
    let plain = Node::new(Role::Group, "image").raster_image(pixels());
    assert!(plain.has_raster_image());
    assert_eq!(plain.image_description_text(), None);

    let described = plain.clone().image_description("藍色玻璃瓶");
    assert_eq!(described.image_description_text(), Some("藍色玻璃瓶"));
    assert!(described.has_raster_image());
    assert_eq!(described.clone(), described);
    assert_ne!(described, plain);

    let padded = plain.image_description("  中文  ");
    assert_eq!(padded.image_description_text(), Some("  中文  "));
}

#[test]
fn a_node_without_pixels_can_hold_a_description() {
    let node = Node::new(Role::Group, "image").image_description("A dog waiting by a door");
    assert!(!node.has_raster_image());
    assert_eq!(
        node.image_description_text(),
        Some("A dog waiting by a door")
    );
}

#[test]
fn a_dynamic_text_needs_no_branch() {
    // The builder returns the node, so a text that is only known at run
    // time fits in one chain. An absent text is a blank text.
    let view = |alt: Option<&str>| {
        Node::new(Role::Group, "image")
            .raster_image(pixels())
            .image_description(alt.unwrap_or_default())
            .id("preview")
    };
    assert_eq!(
        view(Some("藍色瓶子")).image_description_text(),
        Some("藍色瓶子")
    );
    assert_eq!(view(None).image_description_text(), None);
    assert_eq!(
        view(None)
            .image_description(String::from("A map"))
            .image_description_text(),
        Some("A map")
    );
}

#[test]
fn a_blank_description_sets_no_text_alternative() {
    let plain = Node::new(Role::Group, "image").raster_image(pixels());
    for text in BLANK {
        let node = plain.clone().image_description(text);
        assert_eq!(node.image_description_text(), None, "{text:?}");
        assert_eq!(node, plain, "{text:?}");

        // The last call wins: a blank text removes an earlier description.
        let cleared = plain
            .clone()
            .image_description("A dog")
            .image_description(text);
        assert_eq!(cleared, plain, "{text:?}");
    }
}

#[test]
fn a_blank_description_is_never_serialized_and_is_read_as_none() {
    let plain = Node::new(Role::Group, "image");
    let plain_json = serde_json::to_value(&plain).unwrap();
    for text in BLANK {
        let json = serde_json::to_value(plain.clone().image_description(text)).unwrap();
        assert_eq!(json, plain_json, "{text:?}");
        assert!(json.get("image_description").is_none(), "{text:?}");

        // A snapshot written by other code can hold a blank text. Reading it
        // keeps the rule that a stored description is never blank.
        let mut foreign = plain_json.clone();
        foreign["image_description"] = serde_json::json!(text);
        let decoded: Node = serde_json::from_value(foreign).unwrap();
        assert_eq!(decoded.image_description_text(), None, "{text:?}");
        assert_eq!(decoded, plain, "{text:?}");
    }

    let mut null = plain_json.clone();
    null["image_description"] = serde_json::Value::Null;
    assert_eq!(serde_json::from_value::<Node>(null).unwrap(), plain);
}

#[test]
fn a_node_without_a_description_serializes_as_before() {
    let node = Node::new(Role::Group, "preview")
        .id("preview")
        .raster_image(pixels());
    let json = serde_json::to_string(&node).unwrap();
    assert!(!json.contains("image_description"));
    assert_eq!(
        json,
        serde_json::to_string(&Node::new(Role::Group, "preview").id("preview")).unwrap()
    );

    let decoded: Node = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.image_description_text(), None);
    assert!(!decoded.has_raster_image());
}

#[test]
fn a_snapshot_keeps_the_description_but_not_the_pixels() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "window"));
    dom.append(
        dom.root(),
        Node::new(Role::Group, "preview")
            .raster_image(pixels())
            .image_description("藍色瓶子"),
    )
    .unwrap();
    let json = serde_json::to_string(&dom.snapshot()).unwrap();
    assert!(json.contains(r#""image_description":"藍色瓶子""#));
    assert!(!json.contains("7,8,9,255"));

    let restored: DomSnapshot = serde_json::from_str(&json).unwrap();
    let restored = MicroDom::from_snapshot(restored).unwrap();
    let node = restored.iter().nth(1).unwrap().1;
    assert_eq!(node.image_description_text(), Some("藍色瓶子"));
    // An accessibility adapter must not take this for an image on screen.
    assert!(!node.has_raster_image());
    assert_eq!(serde_json::to_string(&restored.snapshot()).unwrap(), json);
}
