use surface::{Node, Role};

#[test]
fn toolbar_metadata_is_optional_and_keeps_the_base_role() {
    let plain = Node::new(Role::Group, "Editing");
    let old = serde_json::to_value(&plain).unwrap();
    assert!(old.get("toolbar_vertical").is_none());
    let restored: Node = serde_json::from_value(old).unwrap();
    assert_eq!(restored, plain);
    assert_eq!(restored.toolbar_is_vertical(), None);

    for vertical in [true, false] {
        let toolbar = plain.clone().toolbar_semantics(vertical);
        let wire = serde_json::to_value(&toolbar).unwrap();
        assert_eq!(wire["role"], "Group");
        assert_eq!(wire["toolbar_vertical"], vertical);
        let restored: Node = serde_json::from_value(wire).unwrap();
        assert_eq!(restored.toolbar_is_vertical(), Some(vertical));
        assert_eq!(restored, toolbar);
    }
    let button = Node::new(Role::Button, "Undo");
    assert_eq!(button.clone().toolbar_semantics(true), button);
}
