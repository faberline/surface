use surface::{Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    Application, Event, Key, KeyPress, Modifiers, Runtime, View, VirtualList, VirtualListEvent,
    VirtualListOptions, VirtualListState,
};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size)
    }
}

#[derive(Clone, Debug)]
enum Msg {
    List(VirtualListEvent),
    ScrollTo(usize),
    SetCount(usize),
}

struct VirtualListApp {
    options: VirtualListOptions,
    state: VirtualListState,
}

impl VirtualListApp {
    fn new(item_count: usize, row_height: f32, viewport_height: f32, overscan: usize) -> Self {
        Self {
            options: VirtualListOptions::new(item_count, row_height, viewport_height)
                .with_overscan(overscan),
            state: VirtualListState::new(),
        }
    }
}

impl Application for VirtualListApp {
    type Message = Msg;

    fn update(&mut self, message: Self::Message) {
        match message {
            Msg::List(event) => {
                self.state.apply(event, self.options);
            }
            Msg::ScrollTo(index) => {
                self.state.scroll_to(index, self.options);
            }
            Msg::SetCount(count) => {
                self.options.item_count = count;
                self.state.clamp(self.options);
            }
        }
    }

    fn view(&self) -> View<Self::Message> {
        let list = VirtualList::new("media-list", &self.state, self.options, Msg::List).render(
            |index, focused| {
                let label = if focused {
                    format!("* item-{index}")
                } else {
                    format!("item-{index}")
                };
                View::new(
                    Node::new(Role::ListItem, &label)
                        .id(format!("row-{index}"))
                        .styled(
                            Style::row()
                                .width(Length::Percent(1.))
                                .height(Length::Px(self.options.row_height)),
                        ),
                )
            },
        );
        View::new(
            Node::new(Role::Window, "Virtual List").styled(
                Style::column()
                    .width(Length::Px(600.))
                    .height(Length::Px(600.)),
            ),
        )
        .children([list])
    }
}

fn row_rect(rt: &Runtime<VirtualListApp>, id: &str) -> Option<Rect> {
    let node_id = rt.dom().by_id(id)?;
    rt.computed().map(|c| c.nodes[node_id.index()].bounds)
}

#[test]
fn virtual_list_10k_rows_keeps_node_count_proportional_to_viewport() {
    let mut rt_1k = Runtime::new(VirtualListApp::new(1_000, 40., 400., 2)).unwrap();
    let mut rt_10k = Runtime::new(VirtualListApp::new(10_000, 40., 400., 2)).unwrap();
    let _ = rt_1k.render(600., 600., &mut Metrics).unwrap();
    let _ = rt_10k.render(600., 600., &mut Metrics).unwrap();

    let count_1k = rt_1k.dom().len();
    let count_10k = rt_10k.dom().len();
    assert!(
        count_10k < 40,
        "10,000-row virtual list built {count_10k} nodes; expected proportional to viewport"
    );
    assert_eq!(
        count_1k, count_10k,
        "node count must not grow with collection size"
    );
    let list_rect = row_rect(&rt_10k, "media-list").expect("media-list must be laid out");
    assert!((list_rect.width - 600.).abs() < 0.5, "got {list_rect:?}");
    let row0 = row_rect(&rt_10k, "row-0").expect("row-0 must be built");
    assert!((row0.width - 600.).abs() < 0.5, "got {row0:?}");
    assert!(row_rect(&rt_10k, "row-9999").is_none());
}

#[test]
fn scroll_to_index_outside_built_range_shows_that_row() {
    let mut rt = Runtime::new(VirtualListApp::new(10_000, 40., 400., 2)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();

    assert!(row_rect(&rt, "row-7500").is_none());

    rt.apply(Msg::ScrollTo(7500)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();

    let rect = row_rect(&rt, "row-7500").expect("row-7500 must be built after scroll_to");
    assert!(
        rect.y >= 0. && rect.y + rect.height <= 400. + 0.5,
        "row-7500 should be visible inside 400 px viewport, got {rect:?}"
    );
    assert!(row_rect(&rt, "row-0").is_none());

    // Jump to last item and back to first item.
    rt.apply(Msg::ScrollTo(9999)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();
    let last = row_rect(&rt, "row-9999").expect("row-9999 must be built after scroll_to");
    assert!(
        last.y >= 0. && last.y + last.height <= 400. + 0.5,
        "row-9999 should be visible inside 400 px viewport, got {last:?}"
    );

    rt.apply(Msg::ScrollTo(0)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();
    let first = row_rect(&rt, "row-0").expect("row-0 must be built after scroll_to(0)");
    assert!((first.y - 0.).abs() < 0.5, "got {first:?}");
}

#[test]
fn arrow_key_navigation_moves_past_built_range() {
    let mut rt = Runtime::new(VirtualListApp::new(10_000, 40., 200., 1)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();

    // Focus the list container via Tab.
    rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert_eq!(rt.focused(), Some("media-list"));

    // Initial built range is 0..7, so row 12 is unbuilt.
    assert!(row_rect(&rt, "row-12").is_none());

    // Press ArrowDown 13 times (None -> 0 -> 1 -> ... -> 12).
    for _ in 0..13 {
        let press = KeyPress::new(Key::ArrowDown, Modifiers::default());
        assert!(rt.key(&press).unwrap());
        let _ = rt.render(600., 600., &mut Metrics).unwrap();
    }
    assert_eq!(rt.app().state.focused(), Some(12));
    let row12 =
        row_rect(&rt, "row-12").expect("row-12 must be built after ArrowDown past initial range");
    assert!(
        row12.y >= 0. && row12.y + row12.height <= 200. + 0.5,
        "row-12 must be visible in 200 px viewport, got {row12:?}"
    );

    // End jumps to the final unbuilt row 9999.
    assert!(rt
        .key(&KeyPress::new(Key::End, Modifiers::default()))
        .unwrap());
    let _ = rt.render(600., 600., &mut Metrics).unwrap();
    assert_eq!(rt.app().state.focused(), Some(9999));
    assert!(row_rect(&rt, "row-9999").is_some());

    // ArrowUp moves to 9998.
    assert!(rt
        .key(&KeyPress::new(Key::ArrowUp, Modifiers::default()))
        .unwrap());
    let _ = rt.render(600., 600., &mut Metrics).unwrap();
    assert_eq!(rt.app().state.focused(), Some(9998));

    // PageUp moves up by one viewport page (5 rows -> 9993).
    assert!(rt
        .key(&KeyPress::new(Key::PageUp, Modifiers::default()))
        .unwrap());
    let _ = rt.render(600., 600., &mut Metrics).unwrap();
    assert_eq!(rt.app().state.focused(), Some(9993));

    // Home jumps back to row 0.
    assert!(rt
        .key(&KeyPress::new(Key::Home, Modifiers::default()))
        .unwrap());
    let _ = rt.render(600., 600., &mut Metrics).unwrap();
    assert_eq!(rt.app().state.focused(), Some(0));
    assert!(row_rect(&rt, "row-0").is_some());
}

#[test]
fn shrinking_collection_clamps_focus_and_scroll_offset() {
    let mut rt = Runtime::new(VirtualListApp::new(10_000, 40., 400., 2)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();

    rt.apply(Msg::ScrollTo(9000)).unwrap();
    rt.apply(Msg::SetCount(5)).unwrap();
    let _ = rt.render(600., 600., &mut Metrics).unwrap();

    assert_eq!(rt.app().state.scroll_offset(), 0.);
    assert!(row_rect(&rt, "row-0").is_some());
    assert!(row_rect(&rt, "row-4").is_some());
    assert!(row_rect(&rt, "row-5").is_none());
}
