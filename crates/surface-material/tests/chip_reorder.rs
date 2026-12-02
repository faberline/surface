use surface_material::{shape::LayoutDirection, ChipReorderField, ChipReorderState};

#[test]
fn move_requests_validate_field_membership_and_noops() {
    let first = ["a", "b"];
    let empty: [&str; 0] = [];
    let fields = [
        ChipReorderField {
            id: "first",
            direction: LayoutDirection::LeftToRight,
            members: &first,
        },
        ChipReorderField {
            id: "empty",
            direction: LayoutDirection::RightToLeft,
            members: &empty,
        },
    ];
    let mut state = ChipReorderState::new();
    assert!(state
        .request_move(&fields, "a", "first", Some("b"))
        .is_none());
    assert!(state
        .request_move(&fields, "a", "first", Some("missing"))
        .is_none());
    let moved = state.request_move(&fields, "a", "empty", None).unwrap();
    assert_eq!(
        (
            moved.item.as_str(),
            moved.from.as_str(),
            moved.to.as_str(),
            moved.before
        ),
        ("a", "first", "empty", None)
    );
    assert!(!state.is_dragging());
}
