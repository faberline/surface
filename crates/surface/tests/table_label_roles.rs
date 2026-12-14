use surface::*;

const NEW_ROLES: [(Role, &str); 6] = [
    (Role::Table, "Table"),
    (Role::Row, "Row"),
    (Role::Cell, "Cell"),
    (Role::ColumnHeader, "ColumnHeader"),
    (Role::Label, "Label"),
    (Role::Main, "Main"),
];

#[test]
fn table_and_label_roles_are_not_focusable_by_default() {
    for (role, name) in NEW_ROLES {
        let node = Node::new(role, name);
        assert_eq!(node.role(), role);
        assert!(
            !node.is_focusable(),
            "{name} should not be focusable by default"
        );
        assert!(
            !node.is_tab_stop(),
            "{name} should not be a tab stop by default"
        );

        let explicit = Node::new(role, name).tab_index(0);
        assert!(
            explicit.is_focusable(),
            "{name} with tab_index(0) should be focusable"
        );
        assert!(
            explicit.is_tab_stop(),
            "{name} with tab_index(0) should be a tab stop"
        );

        let disabled = Node::new(role, name).tab_index(0).disabled(true);
        assert!(
            !disabled.is_focusable(),
            "disabled {name} should not be focusable"
        );
    }
}

#[test]
fn table_and_label_roles_roundtrip_snapshot_json() {
    let mut dom = MicroDom::new(Node::new(Role::Main, "Content").id("main"));
    let main = dom.root();
    dom.append(main, Node::new(Role::Label, "Users").id("caption"))
        .unwrap();
    let table = dom
        .append(main, Node::new(Role::Table, "Users table").id("table"))
        .unwrap();
    let header_row = dom
        .append(table, Node::new(Role::Row, "Header").id("header-row"))
        .unwrap();
    dom.append(
        header_row,
        Node::new(Role::ColumnHeader, "Name").id("col-name"),
    )
    .unwrap();
    let data_row = dom
        .append(table, Node::new(Role::Row, "Row 1").id("data-row"))
        .unwrap();
    dom.append(data_row, Node::new(Role::Cell, "Ada").id("cell-ada"))
        .unwrap();

    for (role, _) in NEW_ROLES {
        assert_eq!(
            dom.by_role_name(
                role,
                dom.get(dom.iter().find(|(_, n)| n.role() == role).unwrap().0)
                    .unwrap()
                    .name()
            )
            .len(),
            1
        );
    }

    let snapshot = dom.snapshot();
    let json = serde_json::to_string(&snapshot).unwrap();
    let restored: DomSnapshot = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, snapshot);

    let restored_dom = MicroDom::from_snapshot(restored).unwrap();
    for (id, expected_role) in [
        ("main", Role::Main),
        ("caption", Role::Label),
        ("table", Role::Table),
        ("header-row", Role::Row),
        ("col-name", Role::ColumnHeader),
        ("data-row", Role::Row),
        ("cell-ada", Role::Cell),
    ] {
        let node_id = restored_dom.by_id(id).unwrap();
        assert_eq!(restored_dom.get(node_id).unwrap().role(), expected_role);
    }
}
