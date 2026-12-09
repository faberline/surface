//! The text alternative of a node's raster image.
use surface::{DomSnapshot, MicroDom, Node, RasterImage, Role};

fn pixels() -> RasterImage {
    RasterImage::new(1, 1, vec![7, 8, 9, 255]).unwrap()
}

#[test]
fn a_description_is_kept_as_given_and_is_cloned() {
    let plain = Node::new(Role::Group, "image").raster_image(pixels());
    assert!(plain.has_raster_image());
    assert_eq!(plain.image_description_text(), None);

    let described = plain.clone().image_description("藍色玻璃瓶").unwrap();
    assert_eq!(described.image_description_text(), Some("藍色玻璃瓶"));
    assert!(described.has_raster_image());
    assert_eq!(described.clone(), described);
    assert_ne!(described, plain);

    let padded = plain.image_description("  中文  ").unwrap();
    assert_eq!(padded.image_description_text(), Some("  中文  "));
}

#[test]
fn a_node_without_pixels_can_hold_a_description() {
    let node = Node::new(Role::Group, "image")
        .image_description("A dog waiting by a door")
        .unwrap();
    assert!(!node.has_raster_image());
    assert_eq!(
        node.image_description_text(),
        Some("A dog waiting by a door")
    );
}

#[test]
fn a_blank_description_is_rejected() {
    for text in ["", " ", "\t\n", "\u{3000}"] {
        let error = Node::new(Role::Group, "image")
            .image_description(text)
            .unwrap_err();
        assert_eq!(error.to_string(), "image description must not be blank");

        let mut json = serde_json::to_value(Node::new(Role::Group, "image")).unwrap();
        json["image_description"] = serde_json::json!(text);
        assert!(serde_json::from_value::<Node>(json).is_err(), "{text:?}");
    }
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
            .image_description("藍色瓶子")
            .unwrap(),
    )
    .unwrap();
    let json = serde_json::to_string(&dom.snapshot()).unwrap();
    assert!(json.contains("image_description"));
    assert!(!json.contains("7,8,9,255"));

    let restored: DomSnapshot = serde_json::from_str(&json).unwrap();
    let restored = MicroDom::from_snapshot(restored).unwrap();
    let node = restored.iter().nth(1).unwrap().1;
    assert_eq!(node.image_description_text(), Some("藍色瓶子"));
    // An accessibility adapter must not take this for an image on screen.
    assert!(!node.has_raster_image());
    assert_eq!(serde_json::to_string(&restored.snapshot()).unwrap(), json);
}
