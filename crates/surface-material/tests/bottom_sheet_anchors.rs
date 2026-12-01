use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, VerticalDrag, View};
use surface_material::{
    AnchoredBottomSheetMotion, BottomSheetAnchor, BottomSheetAnchors, BottomSheetContent,
    BottomSheetHeights, BottomSheetOptions, BottomSheetPresentation, Theme,
};

#[derive(Clone)]
enum Message {
    Open,
    Close,
    Toggle,
    Drag(VerticalDrag),
}
struct Demo {
    motion: AnchoredBottomSheetMotion,
    presentation: BottomSheetPresentation,
}
impl Application for Demo {
    type Message = Message;
    fn update(&mut self, message: Message) {
        match message {
            Message::Open => self.motion.set_state(BottomSheetAnchor::PartiallyExpanded),
            Message::Close => self.motion.set_state(BottomSheetAnchor::Closed),
            Message::Toggle => self.motion.set_state(BottomSheetAnchor::Expanded),
            Message::Drag(event) => self.motion.apply(event),
        }
        self.motion.advance(None, true);
    }
    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let body = View::new(
            Node::new(Role::Group, "").styled(Style::column().height(Length::Percent(1.))),
        )
        .children([theme.button("open", "Open", Message::Open)]);
        theme.bottom_sheet_with_anchors(
            BottomSheetOptions {
                id: "sheet",
                title: "Details",
                handle_label: "Expand details",
                close_label: "Close details",
                restore_focus_to: "open",
                presentation: self.presentation,
                heights: BottomSheetHeights::new(200., 500.),
            },
            &self.motion,
            BottomSheetContent {
                body,
                panel: theme.button("panel-action", "Apply", Message::Toggle),
                on_toggle: Message::Toggle,
                on_dismiss: Message::Close,
            },
            Message::Drag,
        )
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}
#[test]
fn partial_sheet_named_close_and_focus_restore_in_both_presentations() {
    for presentation in [
        BottomSheetPresentation::Standard,
        BottomSheetPresentation::Modal,
    ] {
        let anchors = BottomSheetAnchors::new(BottomSheetHeights::new(200., 500.), Some(350.));
        let mut runtime = Runtime::new(Demo {
            motion: AnchoredBottomSheetMotion::new(
                BottomSheetAnchor::Closed,
                anchors,
                presentation,
            ),
            presentation,
        })
        .unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        runtime.activate("open").unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        let id = runtime.dom().by_id("sheet").unwrap();
        assert!((runtime.computed().unwrap().nodes[id.index()].bounds.height - 350.).abs() < 0.1);
        let close = runtime
            .dom()
            .get(runtime.dom().by_id("sheet-close").unwrap())
            .unwrap();
        assert_eq!(close.name(), "Close details");
        runtime.activate("sheet-handle").unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        assert_eq!(runtime.app().motion.state(), BottomSheetAnchor::Expanded);
        runtime.activate("sheet-close").unwrap();
        assert_eq!(runtime.app().motion.state(), BottomSheetAnchor::Closed);
        assert_eq!(runtime.focused(), Some("open"));
        runtime.activate("open").unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        runtime.activate("sheet-handle").unwrap();
        runtime.dispatch(Event::Cancel).unwrap();
        assert_eq!(runtime.app().motion.state(), BottomSheetAnchor::Closed);
        assert_eq!(runtime.focused(), Some("open"));
    }
}
