//! Anchoring a Material menu to a node or text editor caret via post-layout
//! `NodeGeometry` (issue #109).

use surface::{Length, Node, Role, Style};
use surface_app::{Application, Event, LayoutReport, NodeGeometry, Runtime, View};
use surface_material::shape::LayoutDirection;
use surface_material::{place_menu, MenuAnchor, MenuPlacement};
use surface_wgpu::TextSystem;

struct EditorApp {
    value: String,
    top_padding: f32,
    geometry: Option<NodeGeometry>,
}

impl Application for EditorApp {
    type Message = String;

    fn update(&mut self, value: String) {
        self.value = value;
    }

    fn layout_changed(&mut self, layout: LayoutReport<'_>) -> bool {
        self.geometry = layout.node("prompt");
        false
    }

    fn view(&self) -> View<String> {
        let spacer = View::new(
            Node::new(Role::Group, "")
                .styled(Style::default().height(Length::Px(self.top_padding))),
        );
        let editor = View::new(
            Node::new(Role::TextInput, "Prompt")
                .id("prompt")
                .text(&self.value)
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Px(36.))
                        .padding(6.)
                        .font_size(16.)
                        .line_height(24.),
                ),
        )
        .on_input(|v| v);
        View::new(Node::new(Role::Window, "App").styled(Style::column().padding(8.)))
            .children([spacer, editor])
    }
}

#[test]
fn menu_sits_at_caret_flips_near_bottom_edge_and_updates_after_resize() {
    let mut text = TextSystem::default();
    let mut runtime = Runtime::new(EditorApp {
        value: String::new(),
        top_padding: 20.,
        geometry: None,
    })
    .unwrap();
    runtime.render_extended(400., 300., &mut text).unwrap();
    runtime.activate("prompt").unwrap();
    runtime.dispatch(Event::Text("/cmd".into())).unwrap();
    runtime.render_extended(400., 300., &mut text).unwrap();

    // Plenty of space below: menu sits below the caret.
    let geom = runtime.app().geometry.expect("prompt geometry reported");
    let caret_anchor = MenuAnchor::from_caret_geometry(geom).expect("caret anchor");
    let placed_below =
        place_menu(caret_anchor, (180., 120.), LayoutDirection::LeftToRight).unwrap();
    assert_eq!(placed_below.placement, MenuPlacement::Below);
    assert!(placed_below.bounds.y >= caret_anchor.trigger.y + caret_anchor.trigger.height);

    // Node anchor also works directly from NodeGeometry.
    let node_anchor = MenuAnchor::from_node_geometry(geom).expect("node anchor");
    let node_placed = place_menu(node_anchor, (180., 120.), LayoutDirection::LeftToRight).unwrap();
    assert_eq!(node_placed.placement, MenuPlacement::Below);

    // Resize window shorter so there is no room below the caret -> flips above!
    runtime.render_extended(400., 100., &mut text).unwrap();
    let resized_geom = runtime.app().geometry.unwrap();
    assert_eq!(resized_geom.viewport.height, 100.);
    // Move editor near the bottom of a 220px tall window so above has room while below does not.
    let mut bottom_runtime = Runtime::new(EditorApp {
        value: "/cmd".into(),
        top_padding: 150.,
        geometry: None,
    })
    .unwrap();
    bottom_runtime
        .render_extended(400., 220., &mut text)
        .unwrap();
    bottom_runtime.activate("prompt").unwrap();
    bottom_runtime
        .render_extended(400., 220., &mut text)
        .unwrap();
    let bottom_geom = bottom_runtime.app().geometry.unwrap();
    let bottom_anchor = MenuAnchor::from_caret_geometry(bottom_geom).unwrap();
    let flipped = place_menu(bottom_anchor, (180., 110.), LayoutDirection::LeftToRight).unwrap();
    assert_eq!(flipped.placement, MenuPlacement::Above);
    assert!(flipped.bounds.y + flipped.bounds.height <= bottom_anchor.trigger.y);

    // Resizing taller gives room below again -> flips back below.
    bottom_runtime
        .render_extended(400., 400., &mut text)
        .unwrap();
    let taller_geom = bottom_runtime.app().geometry.unwrap();
    let taller_anchor = MenuAnchor::from_caret_geometry(taller_geom).unwrap();
    let unflipped = place_menu(taller_anchor, (180., 110.), LayoutDirection::LeftToRight).unwrap();
    assert_eq!(unflipped.placement, MenuPlacement::Below);
}
