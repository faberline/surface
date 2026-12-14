use surface::{
    Color, DisplayList, ImageHandle, LayoutEngine, LayoutError, Length, MicroDom, Node, PaintOp,
    Rect, Role, Style, TextMeasurer, Transform2D,
};

struct Fixed;

impl TextMeasurer for Fixed {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size)
    }
}

#[test]
fn style_transform_applies_to_computed_bounds_and_clip() {
    let mut dom = MicroDom::new(
        Node::new(Role::Window, "Root").styled(
            Style::column()
                .width(Length::Px(400.))
                .height(Length::Px(300.)),
        ),
    );
    let root = dom.root();
    let clip_box = dom
        .append(
            root,
            Node::new(Role::Group, "Clip").styled(
                Style::column()
                    .width(Length::Px(200.))
                    .height(Length::Px(150.))
                    .clip(true),
            ),
        )
        .unwrap();
    let moved = dom
        .append(
            clip_box,
            Node::new(Role::Group, "Moved").styled(
                Style::column()
                    .width(Length::Px(80.))
                    .height(Length::Px(40.))
                    .background(Color::rgb(10, 20, 30))
                    .transform(Transform2D::translate(30., 15.)),
            ),
        )
        .unwrap();
    let scaled = dom
        .append(
            root,
            Node::new(Role::Group, "Scaled").styled(
                Style::column()
                    .width(Length::Px(50.))
                    .height(Length::Px(20.))
                    .transform(Transform2D::scale(2., 3.)),
            ),
        )
        .unwrap();

    let mut engine = LayoutEngine::default();
    let computed = engine.compute(&dom, 400., 300., &mut Fixed).unwrap();

    let moved_node = &computed.nodes[moved.index()];
    assert_eq!(moved_node.bounds, Rect::new(30., 15., 80., 40.));
    assert_eq!(moved_node.clip, Rect::new(30., 15., 200., 150.));

    let scaled_node = &computed.nodes[scaled.index()];
    assert_eq!(scaled_node.bounds.width, 100.);
    assert_eq!(scaled_node.bounds.height, 60.);

    // Invalid transform (negative scale) fails layout cleanly.
    let bad = MicroDom::new(
        Node::new(Role::Window, "Bad")
            .styled(Style::column().transform(Transform2D::scale(-1., 1.))),
    );
    let bad_root = bad.root();
    let err = LayoutEngine::default()
        .compute(&bad, 400., 300., &mut Fixed)
        .unwrap_err();
    assert!(matches!(err, LayoutError::InvalidStyle(i) if i == bad_root.index()));
}

#[test]
fn image_handle_emits_paint_op_image_with_opaque_id_only() {
    let mut dom = MicroDom::new(
        Node::new(Role::Window, "Root").styled(
            Style::column()
                .width(Length::Px(320.))
                .height(Length::Px(240.)),
        ),
    );
    let root = dom.root();
    let img = dom
        .append(
            root,
            Node::new(Role::Group, "Photo")
                .image_handle(ImageHandle(42))
                .styled(
                    Style::column()
                        .width(Length::Px(120.))
                        .height(Length::Px(80.))
                        .radius(8.),
                ),
        )
        .unwrap();
    assert_eq!(
        dom.get(img).unwrap().image_handle_id(),
        Some(ImageHandle(42))
    );

    let mut engine = LayoutEngine::default();
    let computed = engine.compute(&dom, 320., 240., &mut Fixed).unwrap();
    let list = DisplayList::compile(&dom, &computed, None);

    let image_op = list
        .ops
        .iter()
        .find(|op| matches!(op, PaintOp::Image { .. }))
        .expect("DisplayList must contain PaintOp::Image");
    assert_eq!(
        *image_op,
        PaintOp::Image {
            handle: ImageHandle(42),
            rect: Rect::new(0., 0., 120., 80.),
            clip: Rect::new(0., 0., 320., 240.),
            radius: 8.,
        }
    );

    let json = serde_json::to_string(&list).unwrap();
    let round_trip: DisplayList = serde_json::from_str(&json).unwrap();
    assert_eq!(list, round_trip);
}

#[test]
fn existing_schema_v1_snapshots_without_transform_or_image_handle_still_load() {
    let legacy_style_json = r#"{"width":"Auto","height":"Auto","min_width":0.0,"min_height":0.0,"max_width":"Auto","max_height":"Auto","direction":"Column","align":"Stretch","justify":"Start","position":"Flow","inset":{"left":"Auto","top":"Auto","right":"Auto","bottom":"Auto"},"gap":0.0,"padding":0.0,"grow":0.0,"wrap":false,"clip":false,"scroll_x":0.0,"scroll_y":0.0,"z_index":0,"background":[0,0,0,0],"foreground":[255,255,255,255],"radius":0.0,"font_size":14.0,"border_width":0.0,"border_color":[0,0,0,0],"state_layer":[0,0,0,0]}"#;
    let style: Style = serde_json::from_str(legacy_style_json).unwrap();
    assert_eq!(style.transform, None);
    let re_serialized = serde_json::to_string(&style).unwrap();
    assert!(
        !re_serialized.contains("transform"),
        "default transform must be omitted from JSON: {re_serialized}"
    );

    let dom = MicroDom::new(Node::new(Role::Window, "Legacy"));
    let root = dom.root();
    let node_json = serde_json::to_string(dom.get(root).unwrap()).unwrap();
    assert!(
        !node_json.contains("image_handle"),
        "unset image_handle must be omitted from JSON: {node_json}"
    );
    let loaded: Node = serde_json::from_str(&node_json).unwrap();
    assert_eq!(loaded.image_handle_id(), None);
}
