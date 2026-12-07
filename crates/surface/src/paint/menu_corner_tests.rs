use super::*;
use crate::{LayoutEngine, Length, Style, TextMeasurer};

struct Fonts;
impl TextMeasurer for Fonts {
    fn measure(&mut self, _: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (size, size)
    }
}

fn panel(dom: &mut MicroDom, parent: NodeId, grouped: bool) -> (NodeId, NodeId) {
    let mut menu = Node::new(Role::Menu, "Commands")
        .styled(
            Style::column()
                .width(Length::Px(80.))
                .height(Length::Px(40.))
                .radius(16.)
                .background(Color::rgb(100, 110, 120)),
        )
        .clip_descendants_to_presented_corners();
    if grouped {
        menu = menu.inactive_menu_corners(Corners::all(8.));
    }
    let id = dom.append(parent, menu).unwrap();
    let item = dom.append(id, Node::new(Role::MenuItem, "Open")).unwrap();
    let icon = dom.append(item, Node::new(Role::Group, "Artwork")).unwrap();
    (id, icon)
}

#[test]
fn panel_under_mouse_precedes_focus_within_its_own_popup_scope() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let scope = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "").menu_panel_corner_scope(),
        )
        .unwrap();
    let (main, main_item) = panel(&mut dom, scope, true);
    let (child, child_item) = panel(&mut dom, scope, true);
    let (plain, _) = panel(&mut dom, scope, false);
    let independent = dom
        .append(scope, Node::new(Role::Group, "").menu_panel_corner_scope())
        .unwrap();
    let (other, other_item) = panel(&mut dom, independent, true);

    let layout = LayoutEngine::default()
        .compute(&dom, 300., 400., &mut Fonts)
        .unwrap();
    let check = |dom: &MicroDom, hover, focus, expected| {
        let display = ExtendedDisplayList::compile_with_interaction(
            dom,
            &layout,
            focus,
            &BTreeMap::new(),
            InteractionState {
                hovered: hover,
                pressed: None,
            },
        );
        for (id, radius) in [main, child, plain, other].into_iter().zip(expected) {
            let bounds = layout.nodes[id.index()].bounds;
            assert!(
                display.ops().iter().any(|op| matches!(op,
                ExtendedPaintOp::Legacy(PaintOp::Quad { rect, radius: r, .. })
                if *rect == bounds && *r == radius)),
                "panel {id:?} needs {radius}dp"
            );
            assert!(
                display.ops().iter().any(|op| matches!(op,
                ExtendedPaintOp::BeginRoundedClip { rect, radius: r, .. }
                if *rect == bounds && *r == radius)),
                "clip for {id:?} needs {radius}dp"
            );
        }
    };
    check(&dom, Some(main_item), Some(child_item), [16., 8., 16., 16.]);
    check(&dom, Some(child_item), Some(main_item), [8., 16., 16., 16.]);
    check(&dom, None, Some(child_item), [8., 16., 16., 16.]);
    check(
        &dom,
        Some(other_item),
        Some(child_item),
        [8., 16., 16., 16.],
    );
    check(&dom, Some(other_item), None, [16., 16., 16., 16.]);
    dom.set_mouse_hover_visible(false);
    dom.set_keyboard_focus_visible(false);
    check(&dom, Some(main_item), Some(child_item), [8., 16., 16., 16.]);
}
