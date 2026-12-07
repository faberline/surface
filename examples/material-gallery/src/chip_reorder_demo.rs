use surface::{Align, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, DisplayContrast, View};
use surface_material::{
    shape::LayoutDirection, typography, ButtonKind, ChipContent, ChipGridLayout, ChipOptions,
    ChipRemove, ChipReorderBinding, ChipReorderField, ChipReorderInput, ChipReorderRequest,
    ChipReorderState, ChoiceState, Theme,
};

use crate::{chip_demo::ChipDemoEvent, scroll_field_demo::control_row, Message};

const SHOW: &str = "chip-reorder-show";
const BACK: &str = "chip-reorder-back";
const FIELDS: [&str; 2] = ["chip-reorder-to", "chip-reorder-cc"];
const FIELD_NAMES: [&str; 2] = ["收件人", "副本"];
const PEOPLE: [&str; 4] = [
    "chip-reorder-chen",
    "chip-reorder-mei",
    "chip-reorder-lin",
    "chip-reorder-tan",
];
const NAMES: [&str; 4] = ["小陳", "小美", "林小姐", "小譚"];
const REMOVE: [&str; 4] = ["移除小陳", "移除小美", "移除林小姐", "移除小譚"];
const INITIAL_STATUS: &str = "可拖曳標籤，或使用移動按鈕。";

#[derive(Clone)]
pub enum ChipReorderDemoEvent {
    Show,
    Back,
    Direction,
    Large,
    Edit(usize),
    Remove(usize),
    Move {
        revision: u64,
        person: usize,
        field: usize,
        before: Option<usize>,
    },
    Drag(ChipReorderInput),
}

pub(crate) struct ChipReorderDemo {
    visible: bool,
    rtl: bool,
    large: bool,
    selected: Option<usize>,
    people: [Vec<usize>; 2],
    layouts: [ChipGridLayout; 2],
    drag: ChipReorderState,
    revision: u64,
    moves: usize,
    edits: usize,
    removals: usize,
    status: String,
}

impl Default for ChipReorderDemo {
    fn default() -> Self {
        Self {
            visible: false,
            rtl: false,
            large: false,
            selected: Some(0),
            people: [vec![0, 1, 2], vec![3]],
            layouts: std::array::from_fn(|_| ChipGridLayout::default()),
            drag: ChipReorderState::new(),
            revision: 0,
            moves: 0,
            edits: 0,
            removals: 0,
            status: INITIAL_STATUS.to_owned(),
        }
    }
}

impl ChipReorderDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.cancel();
        self.visible = false;
    }

    pub(crate) fn cancel(&mut self) -> bool {
        self.drag.cancel()
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large {
            2.
        } else {
            1.
        }
    }

    fn direction(&self) -> LayoutDirection {
        if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        }
    }

    fn members(&self) -> [Vec<&'static str>; 2] {
        self.people
            .each_ref()
            .map(|people| people.iter().map(|&i| PEOPLE[i]).collect())
    }

    fn fields<'a>(&self, members: &'a [Vec<&'static str>; 2]) -> [ChipReorderField<'a>; 2] {
        std::array::from_fn(|i| ChipReorderField {
            id: FIELDS[i],
            direction: self.direction(),
            members: &members[i],
        })
    }

    fn locate(&self, person: usize) -> Option<(usize, usize)> {
        self.people.iter().enumerate().find_map(|(field, people)| {
            people
                .iter()
                .position(|&item| item == person)
                .map(|index| (field, index))
        })
    }

    pub(crate) fn update(&mut self, event: ChipReorderDemoEvent) {
        use ChipReorderDemoEvent::*;
        if !self.visible && !matches!(event, Show) {
            return;
        }
        match event {
            Show => self.visible = true,
            Back => self.leave(),
            Direction => {
                self.cancel();
                self.rtl = !self.rtl;
            }
            Large => {
                self.cancel();
                self.large = !self.large;
            }
            Edit(person) => {
                if self.locate(person).is_some() {
                    self.selected = Some(person);
                    self.edits += 1;
                    self.status = format!("已選取{}", NAMES[person]);
                }
            }
            Remove(person) => {
                if let Some((field, index)) = self.locate(person) {
                    self.cancel();
                    self.people[field].remove(index);
                    self.revision += 1;
                    self.removals += 1;
                    if self.selected == Some(person) {
                        self.selected = self.people[field]
                            .iter()
                            .chain(&self.people[1 - field])
                            .copied()
                            .next();
                    }
                    self.status = format!("已移除{}", NAMES[person]);
                }
            }
            Move {
                revision,
                person,
                field,
                before,
            } => {
                if revision != self.revision {
                    return;
                }
                let members = self.members();
                let fields = self.fields(&members);
                if let Some(request) = self.drag.request_move(
                    &fields,
                    PEOPLE[person],
                    FIELDS[field],
                    before.map(|index| PEOPLE[index]),
                ) {
                    self.accept(request);
                }
            }
            Drag(input) => {
                let members = self.members();
                let fields = self.fields(&members);
                if let Some(request) = self.drag.update(input, self.revision, &fields) {
                    self.accept(request);
                }
            }
        }
    }

    fn accept(&mut self, request: ChipReorderRequest) {
        let (Some(person), Some(from), Some(to)) = (
            PEOPLE.iter().position(|id| *id == request.item),
            FIELDS.iter().position(|id| *id == request.from),
            FIELDS.iter().position(|id| *id == request.to),
        ) else {
            return;
        };
        let Some((field, index)) = self.locate(person) else {
            return;
        };
        if from != field {
            return;
        }
        let insert = match request.before.as_deref() {
            Some(id) => {
                let Some(slot) = self.people[to].iter().position(|&i| PEOPLE[i] == id) else {
                    return;
                };
                slot
            }
            None => self.people[to].len(),
        };
        let slot = if from == to && index < insert {
            insert - 1
        } else {
            insert
        };
        if from == to && index == slot {
            return;
        }
        self.people[from].remove(index);
        self.people[to].insert(slot, person);
        self.selected = Some(person);
        self.revision += 1;
        self.moves += 1;
        self.status = format!(
            "已將{}移至{}第 {} 項",
            NAMES[person],
            FIELD_NAMES[to],
            slot + 1
        );
    }

    fn content_width(width: f32) -> f32 {
        (width - 24.).max(96.)
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>, width: f32) -> AnimationUpdate {
        let mut update = AnimationUpdate::default();
        if self.visible {
            let members = self.members();
            let scale = self.text_scale();
            for (layout, members) in self.layouts.iter_mut().zip(&members) {
                let next = layout.advance(frame, Self::content_width(width), scale, members);
                update.rebuild |= next.rebuild;
                update.request_next |= next.request_next;
            }
        }
        update
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "排序輸入標籤",
                ButtonKind::Outlined,
                false,
                event(ChipReorderDemoEvent::Show),
            )
            .on_press_then_focus(event(ChipReorderDemoEvent::Show), BACK)
            .accessible_activation()
    }

    fn move_controls(&self, theme: &Theme) -> View<Message> {
        let person = self.selected;
        let location = person.and_then(|person| self.locate(person));
        let (field, index) = location.unwrap_or((0, 0));
        let order = &self.people[field];
        let earlier = index
            .checked_sub(1)
            .and_then(|index| order.get(index).copied());
        let later = (index + 1 < order.len()).then(|| order.get(index + 2).copied());
        let control = |id, label, target, before, enabled: bool| {
            let person = person.unwrap_or(0);
            let message = event(ChipReorderDemoEvent::Move {
                revision: self.revision,
                person,
                field: target,
                before,
            });
            theme
                .button_with(id, label, ButtonKind::Outlined, !enabled, message.clone())
                .on_press_then_focus(message, PEOPLE[person])
                .accessible_activation()
        };
        control_row(vec![
            control(
                "chip-reorder-earlier",
                "往前移",
                field,
                earlier,
                location.is_some() && earlier.is_some(),
            ),
            control(
                "chip-reorder-later",
                "往後移",
                field,
                later.flatten(),
                location.is_some() && later.is_some(),
            ),
            control(
                "chip-reorder-move-field",
                if field == 0 {
                    "移到副本"
                } else {
                    "移到收件人"
                },
                1 - field,
                None,
                location.is_some(),
            ),
        ])
    }

    fn field(
        &self,
        theme: &Theme,
        field: usize,
        fields: &[ChipReorderField<'_>; 2],
        width: f32,
        contrast: DisplayContrast,
        expressive: bool,
    ) -> View<Message> {
        let name = FIELD_NAMES[field];
        let field_id = FIELDS[field];
        let scale = self.text_scale();
        let direction = self.direction();
        let width = Self::content_width(width);
        let rows = self.layouts[field].rows(width, scale, fields[field].members);
        let children = rows.into_iter().map(|row| {
            row.filter_map(|index| {
                let item = self.people[field][index];
                let options = ChipOptions {
                    id: PEOPLE[item],
                    label: NAMES[item],
                    accessible_name: None,
                    direction,
                    text_scale: scale,
                    max_width: width,
                    disabled: false,
                };
                let content = ChipContent::Input {
                    leading: None,
                    selected: self.selected == Some(item),
                    body: Some(event(ChipReorderDemoEvent::Edit(item))),
                    remove: ChipRemove {
                        accessible_name: REMOVE[item],
                        message: event(ChipReorderDemoEvent::Remove(item)),
                    },
                };
                let binding = ChipReorderBinding {
                    field_id,
                    revision: self.revision,
                    fields,
                };
                let on_input = |message| event(ChipReorderDemoEvent::Drag(message));
                let chip = if expressive {
                    theme.expressive_reorderable_input_chip_with_display_contrast(
                        options, content, &self.drag, binding, contrast, on_input,
                    )
                } else {
                    theme.reorderable_input_chip_with_display_contrast(
                        options, content, &self.drag, binding, contrast, on_input,
                    )
                }?;
                let recovery = self.people[field]
                    .get(index + 1)
                    .or_else(|| index.checked_sub(1).and_then(|i| self.people[field].get(i)))
                    .map_or(BACK, |&neighbor| PEOPLE[neighbor]);
                Some(chip.restore_focus_in_subtree_on_removal(recovery))
            })
            .collect::<Vec<_>>()
        });
        let grid = theme.chip_grid(&format!("{field_id}-grid"), name, direction, children);
        let mut style = Style::column()
            .width(Length::Percent(1.))
            .gap(4.)
            .padding(10.)
            .corners(surface::Corners::all(10.))
            .border(1., theme.colors.outline_variant)
            .background(theme.colors.surface_container_low);
        style.min_height = 96.;
        View::new(Node::new(Role::Group, name).id(field_id).styled(style)).children(
            [theme.heading(&format!("{field_id}-label"), name), grid]
                .into_iter()
                .chain(theme.chip_reorder_overlay(&self.drag, field_id)),
        )
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        width: f32,
        contrast: DisplayContrast,
        expressive: bool,
    ) -> View<Message> {
        use ChipReorderDemoEvent::*;
        let toggle = |id, label, selected, message| {
            theme
                .segmented_button(
                    id,
                    label,
                    ChoiceState {
                        selected,
                        disabled: false,
                    },
                    message,
                )
                .accessible_activation()
        };
        let controls = control_row(vec![
            theme
                .tonal_button(BACK, "返回標籤", event(Back))
                .on_press_then_focus(event(Back), SHOW)
                .accessible_activation(),
            toggle("chip-reorder-theme", "深色", dark, Message::Theme),
            toggle("chip-reorder-rtl", "右起", self.rtl, event(Direction)),
            toggle("chip-reorder-large", "大字", self.large, event(Large)),
        ]);
        let status = View::new(
            Node::new(Role::Status, "")
                .id("chip-reorder-status")
                .text(self.status.as_str())
                .shrink_to_fit_width()
                .styled(
                    Style::column()
                        .with_text_style(typography::BODY_MEDIUM)
                        .foreground(theme.colors.on_surface),
                ),
        );
        let members = self.members();
        let fields = self.fields(&members);
        let mut scroll_style = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Px(0.))
            .grow(1.)
            .gap(10.)
            .padding(4.)
            .clip(true);
        scroll_style.max_width = Length::Px(728.);
        scroll_style.min_height = 160.;
        let scroll = View::new(
            Node::new(Role::Group, "輸入標籤欄位")
                .id("chip-reorder-scroll")
                .styled(scroll_style),
        )
        .accessibility_scroll_pages()
        .children(
            (0..FIELDS.len())
                .map(|field| self.field(theme, field, &fields, width, contrast, expressive)),
        );
        let style = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Percent(1.))
            .align(Align::Start)
            .gap(8.)
            .padding(16.)
            .clip(true)
            .background(theme.background)
            .foreground(theme.on_background);
        View::new(
            Node::new(Role::Window, "輸入標籤排序")
                .id("chip-reorder-page")
                .styled(style),
        )
        .accessibility_scroll_pages()
        .children([
            theme.heading("chip-reorder-title", "輸入標籤排序"),
            controls,
            self.move_controls(theme),
            status,
            scroll,
        ])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        let [to, cc] = self.members();
        serde_json::json!({
            "visible": self.visible, "rtl": self.rtl, "text_scale": self.text_scale(),
            "fields": { "to": to, "cc": cc },
            "selected": self.selected.map(|item| PEOPLE[item]),
            "moves": self.moves, "edits": self.edits, "removals": self.removals,
            "dragging": self.drag.is_dragging(),
        })
    }
}

fn event(message: ChipReorderDemoEvent) -> Message {
    Message::ChipDemo(ChipDemoEvent::Reorder(message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gallery;
    use surface::{Rect, TextMeasurer};
    use surface_app::{Event, Runtime};

    struct Fonts;

    impl TextMeasurer for Fonts {
        fn measure(&mut self, text: &str, size: f32, max: Option<f32>) -> (f32, f32) {
            let width = text.chars().count() as f32 * size * 0.6;
            (width.min(max.unwrap_or(width)), size * 1.5)
        }
    }

    fn draw(runtime: &mut Runtime<Gallery>) {
        runtime.render(960., 804., &mut Fonts).unwrap();
    }

    fn bounds(runtime: &Runtime<Gallery>, id: &str) -> Rect {
        runtime.computed().unwrap().nodes[runtime.dom().by_id(id).unwrap().index()].bounds
    }

    fn center(runtime: &Runtime<Gallery>, id: &str) -> (f32, f32) {
        let rect = bounds(runtime, id);
        (rect.x + rect.width / 2., rect.y + rect.height / 2.)
    }

    #[test]
    fn gallery_drag_keeps_order_during_preview_then_moves_between_fields() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        runtime
            .apply(Message::ChipDemo(ChipDemoEvent::Show))
            .unwrap();
        runtime.apply(event(ChipReorderDemoEvent::Show)).unwrap();
        draw(&mut runtime);

        assert_eq!(
            bounds(&runtime, "chip-reorder-page"),
            Rect::new(0., 0., 960., 804.)
        );
        assert_eq!(bounds(&runtime, "chip-reorder-scroll").width, 728.);

        let (x, y) = center(&runtime, PEOPLE[0]);
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        runtime.dispatch(Event::PointerUp { x, y }).unwrap();
        draw(&mut runtime);
        assert_eq!(runtime.focused(), Some(PEOPLE[0]));
        let original = bounds(&runtime, PEOPLE[0]);

        let (to_x, to_y) = center(&runtime, PEOPLE[3]);
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        runtime
            .dispatch(Event::PointerMove { x: to_x, y: to_y })
            .unwrap();
        draw(&mut runtime);
        let marker = "chip-reorder-cc-reorder-marker";
        assert!(bounds(&runtime, marker).height > 0.);
        assert_eq!(bounds(&runtime, PEOPLE[0]), original);
        assert_eq!(runtime.focused(), Some(PEOPLE[0]));
        assert!(runtime.cancel_point_drag().unwrap());
        draw(&mut runtime);
        assert!(runtime.dom().by_id(marker).is_none());
        assert_eq!(bounds(&runtime, PEOPLE[0]), original);

        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        runtime
            .dispatch(Event::PointerMove { x: to_x, y: to_y })
            .unwrap();
        draw(&mut runtime);
        runtime
            .dispatch(Event::PointerUp { x: to_x, y: to_y })
            .unwrap();
        draw(&mut runtime);
        let moved = bounds(&runtime, PEOPLE[0]);
        let cc = bounds(&runtime, FIELDS[1]);
        assert_eq!(moved.intersect(cc), moved);
        assert!(runtime.dom().by_id(marker).is_none());
        assert_eq!(runtime.focused(), Some(PEOPLE[0]));

        let remove = format!("{}-remove", PEOPLE[0]);
        let remove_bounds = bounds(&runtime, &remove);
        assert!(remove_bounds.width >= 48. && remove_bounds.height >= 48.);
        assert_eq!(moved.intersect(remove_bounds).width, 0.);
    }

    #[test]
    fn short_reorder_viewport_can_scroll_to_chips_at_double_text_size() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        runtime
            .apply(Message::ChipDemo(ChipDemoEvent::Show))
            .unwrap();
        runtime.apply(event(ChipReorderDemoEvent::Show)).unwrap();
        runtime
            .apply(event(ChipReorderDemoEvent::Direction))
            .unwrap();
        runtime.apply(event(ChipReorderDemoEvent::Large)).unwrap();
        runtime.render(320., 440., &mut Fonts).unwrap();
        assert!(bounds(&runtime, "chip-reorder-scroll").height >= 160.);
        for _ in 0..24 {
            if runtime.focused() == Some(PEOPLE[0]) {
                break;
            }
            runtime
                .dispatch(Event::FocusNext { reverse: false })
                .unwrap();
            runtime.render(320., 440., &mut Fonts).unwrap();
        }
        assert_eq!(runtime.focused(), Some(PEOPLE[0]));
        let item =
            &runtime.computed().unwrap().nodes[runtime.dom().by_id(PEOPLE[0]).unwrap().index()];
        assert_eq!(item.bounds.intersect(item.clip), item.bounds);
    }
}
