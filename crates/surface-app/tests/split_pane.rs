//! Resizable split pane tests (issue #110).

use surface::{Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    Application, CursorStyle, Event, HorizontalDrag, Runtime, SplitPane, SplitPaneState,
    VerticalDrag, View,
};

struct FixedMeasurer;

impl TextMeasurer for FixedMeasurer {
    fn measure(&mut self, text: &str, font_size: f32, _width: Option<f32>) -> (f32, f32) {
        (
            (text.chars().count() as f32 * 8.0).max(8.0),
            font_size * 1.5,
        )
    }
}

fn fill_style() -> Style {
    Style {
        width: Length::Percent(1.0),
        height: Length::Percent(1.0),
        ..Style::default()
    }
}

fn bounds_of<A: Application>(runtime: &Runtime<A>, id: &str) -> Rect {
    runtime
        .node_geometry(id)
        .unwrap_or_else(|| panic!("node `{id}` missing geometry"))
        .bounds
}

fn drag_horizontal<A: Application>(
    runtime: &mut Runtime<A>,
    divider_id: &str,
    dx: f32,
    cancel: bool,
) {
    let rect = bounds_of(runtime, divider_id);
    let sx = rect.x + rect.width * 0.5;
    let sy = rect.y + rect.height * 0.5;
    runtime
        .dispatch(Event::PointerDown { x: sx, y: sy })
        .unwrap();
    // Cross the drag threshold cleanly in two steps.
    let mid_x = sx + dx * 0.5;
    runtime
        .dispatch(Event::PointerMove { x: mid_x, y: sy })
        .unwrap();
    runtime
        .dispatch(Event::PointerMove { x: sx + dx, y: sy })
        .unwrap();
    if cancel {
        runtime.dispatch(Event::PointerLeave).unwrap();
    } else {
        runtime
            .dispatch(Event::PointerUp { x: sx + dx, y: sy })
            .unwrap();
    }
    runtime.render(900.0, 600.0, &mut FixedMeasurer).unwrap();
}

fn drag_vertical<A: Application>(runtime: &mut Runtime<A>, divider_id: &str, dy: f32) {
    let rect = bounds_of(runtime, divider_id);
    let sx = rect.x + rect.width * 0.5;
    let sy = rect.y + rect.height * 0.5;
    runtime
        .dispatch(Event::PointerDown { x: sx, y: sy })
        .unwrap();
    runtime
        .dispatch(Event::PointerMove {
            x: sx,
            y: sy + dy * 0.5,
        })
        .unwrap();
    runtime
        .dispatch(Event::PointerMove { x: sx, y: sy + dy })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x: sx, y: sy + dy })
        .unwrap();
    runtime.render(900.0, 600.0, &mut FixedMeasurer).unwrap();
}

#[derive(Clone)]
enum TwoColMsg {
    Resize(HorizontalDrag),
}

struct TwoColApp {
    split: SplitPaneState,
}

impl Application for TwoColApp {
    type Message = TwoColMsg;

    fn update(&mut self, message: Self::Message) {
        match message {
            TwoColMsg::Resize(drag) => {
                self.split.apply_horizontal(drag);
            }
        }
    }

    fn view(&self) -> View<Self::Message> {
        let left = View::new(
            Node::new(Role::Group, "Left")
                .id("left-pane")
                .styled(fill_style()),
        );
        let right = View::new(
            Node::new(Role::Group, "Right")
                .id("right-pane")
                .styled(fill_style()),
        );
        SplitPane::horizontal("main-split", &self.split, left, right, TwoColMsg::Resize)
            .divider_thickness(8.0)
            .style(fill_style())
            .build()
    }
}

#[test]
fn horizontal_split_drag_changes_column_width_with_min_max_and_cursor() {
    let mut runtime = Runtime::new(TwoColApp {
        split: SplitPaneState::new(220.0, 120.0, 400.0),
    })
    .unwrap();
    runtime.render(900.0, 600.0, &mut FixedMeasurer).unwrap();

    // Initial column width and resize cursor on divider hover
    assert!((bounds_of(&runtime, "left-pane").width - 220.0).abs() < 0.5);
    let div_rect = bounds_of(&runtime, "main-split-divider");
    assert_eq!(
        runtime.cursor_at(div_rect.x + div_rect.width * 0.5, div_rect.y + 50.0),
        CursorStyle::ResizeHorizontal
    );

    // Drag right by +80 px -> width becomes 300 px
    drag_horizontal(&mut runtime, "main-split-divider", 80.0, false);
    assert!((runtime.app().split.size() - 300.0).abs() < 0.5);
    assert!((bounds_of(&runtime, "left-pane").width - 300.0).abs() < 0.5);

    // Drag far right (+500 px) -> clamped at max_size = 400 px
    drag_horizontal(&mut runtime, "main-split-divider", 500.0, false);
    assert!((runtime.app().split.size() - 400.0).abs() < 0.5);
    assert!((bounds_of(&runtime, "left-pane").width - 400.0).abs() < 0.5);

    // Drag far left (-500 px) -> clamped at min_size = 120 px
    drag_horizontal(&mut runtime, "main-split-divider", -500.0, false);
    assert!((runtime.app().split.size() - 120.0).abs() < 0.5);
    assert!((bounds_of(&runtime, "left-pane").width - 120.0).abs() < 0.5);
}

#[test]
fn horizontal_split_cancel_restores_pre_drag_width() {
    let mut state = SplitPaneState::new(240.0, 100.0, 500.0);
    assert!((state.apply_horizontal(HorizontalDrag::Move { delta_x: 60.0 }) - 300.0).abs() < 0.01);
    assert!(state.is_dragging());
    assert!((state.apply_horizontal(HorizontalDrag::Cancel) - 240.0).abs() < 0.01);
    assert!(!state.is_dragging());
}

#[derive(Clone)]
enum ThreeColMsg {
    ResizeProjects(HorizontalDrag),
    ResizeChat(HorizontalDrag),
}

struct ThreeColApp {
    projects: SplitPaneState,
    chat: SplitPaneState,
}

impl Application for ThreeColApp {
    type Message = ThreeColMsg;

    fn update(&mut self, message: Self::Message) {
        match message {
            ThreeColMsg::ResizeProjects(d) => {
                self.projects.apply_horizontal(d);
            }
            ThreeColMsg::ResizeChat(d) => {
                self.chat.apply_horizontal(d);
            }
        }
    }

    fn view(&self) -> View<Self::Message> {
        let projects = View::new(
            Node::new(Role::Group, "Projects")
                .id("col-projects")
                .styled(fill_style()),
        );
        let chat = View::new(
            Node::new(Role::Group, "Chat")
                .id("col-chat")
                .styled(fill_style()),
        );
        let draft = View::new(
            Node::new(Role::Group, "Draft")
                .id("col-draft")
                .styled(fill_style()),
        );
        let inner = SplitPane::horizontal(
            "chat-split",
            &self.chat,
            chat,
            draft,
            ThreeColMsg::ResizeChat,
        )
        .style(fill_style())
        .build();
        SplitPane::horizontal(
            "projects-split",
            &self.projects,
            projects,
            inner,
            ThreeColMsg::ResizeProjects,
        )
        .style(fill_style())
        .build()
    }
}

#[test]
fn nested_three_column_split_resizes_independently() {
    let mut runtime = Runtime::new(ThreeColApp {
        projects: SplitPaneState::new(180.0, 120.0, 300.0),
        chat: SplitPaneState::new(320.0, 200.0, 480.0),
    })
    .unwrap();
    runtime.render(900.0, 600.0, &mut FixedMeasurer).unwrap();

    drag_horizontal(&mut runtime, "projects-split-divider", 40.0, false);
    assert!((bounds_of(&runtime, "col-projects").width - 220.0).abs() < 0.5);
    assert!((bounds_of(&runtime, "col-chat").width - 320.0).abs() < 0.5);

    drag_horizontal(&mut runtime, "chat-split-divider", -50.0, false);
    assert!((bounds_of(&runtime, "col-projects").width - 220.0).abs() < 0.5);
    assert!((bounds_of(&runtime, "col-chat").width - 270.0).abs() < 0.5);
}

#[derive(Clone)]
enum VertMsg {
    Resize(VerticalDrag),
}

struct VertApp {
    split: SplitPaneState,
}

impl Application for VertApp {
    type Message = VertMsg;

    fn update(&mut self, message: Self::Message) {
        match message {
            VertMsg::Resize(d) => {
                self.split.apply_vertical(d);
            }
        }
    }

    fn view(&self) -> View<Self::Message> {
        let top = View::new(
            Node::new(Role::Group, "Top")
                .id("top-pane")
                .styled(fill_style()),
        );
        let bottom = View::new(
            Node::new(Role::Group, "Bottom")
                .id("bottom-pane")
                .styled(fill_style()),
        );
        SplitPane::vertical("vert-split", &self.split, top, bottom, VertMsg::Resize)
            .divider_thickness(6.0)
            .style(fill_style())
            .build()
    }
}

#[test]
fn vertical_split_drag_changes_height_and_shows_vertical_resize_cursor() {
    let mut runtime = Runtime::new(VertApp {
        split: SplitPaneState::new(200.0, 100.0, 420.0),
    })
    .unwrap();
    runtime.render(900.0, 600.0, &mut FixedMeasurer).unwrap();

    let div_rect = bounds_of(&runtime, "vert-split-divider");
    assert_eq!(
        runtime.cursor_at(div_rect.x + 50.0, div_rect.y + div_rect.height * 0.5),
        CursorStyle::ResizeVertical
    );

    drag_vertical(&mut runtime, "vert-split-divider", 75.0);
    assert!((runtime.app().split.size() - 275.0).abs() < 0.5);
    assert!((bounds_of(&runtime, "top-pane").height - 275.0).abs() < 0.5);
}
