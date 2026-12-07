//! Opt-in Input chip reorder state.
use crate::{chip::ChipPresentation, shape::LayoutDirection, ChipContent, ChipOptions, Theme};
use std::{collections::HashSet, rc::Rc};
use surface::{Insets, Length, Node, Rect, Role, Style};
use surface_app::{
    CursorStyle, DisplayContrast, PointDrag, PointDragLayout, PointDragSession, View,
};

/// A named field and its chips in logical order. Empty fields need a visible size.
#[derive(Clone, Copy)]
pub struct ChipReorderField<'a> {
    pub id: &'a str,
    pub direction: LayoutDirection,
    pub members: &'a [&'a str],
}
/// The complete participating field set and its model revision.
#[derive(Clone, Copy)]
pub struct ChipReorderBinding<'a> {
    pub field_id: &'a str,
    pub revision: u64,
    pub fields: &'a [ChipReorderField<'a>],
}
/// Remove item from `from` and insert it before `before` in `to`; None appends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipReorderRequest {
    pub item: String,
    pub from: String,
    pub to: String,
    pub before: Option<String>,
}
#[derive(Clone, PartialEq)]
struct Field {
    id: String,
    direction: LayoutDirection,
    members: Vec<String>,
}
#[derive(Clone)]
struct Geometry {
    bounds: Rect,
    visible: Rect,
    chips: Vec<Rect>,
}
#[derive(Clone)]
struct Pointer {
    revision: u64,
    fields: Rc<Vec<Field>>,
    source: String,
    item: String,
    event: PointDrag,
    geometry: Option<Vec<Geometry>>,
}
/// Input emitted by a tracked chip body.
#[derive(Clone)]
pub struct ChipReorderInput(Pointer);
#[derive(Clone)]
struct Preview {
    target: String,
    marker: Rect,
}
/// One retained state for all participating fields.
#[derive(Default)]
pub struct ChipReorderState {
    session: PointDragSession,
    preview: Option<Preview>,
    active_item: Option<String>,
}

impl ChipReorderState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_dragging(&self) -> bool {
        self.active_item.is_some()
    }
    pub fn cancel(&mut self) -> bool {
        self.session = PointDragSession::new();
        let changed = self.active_item.take().is_some();
        self.preview = None;
        changed
    }
    /// Cancel any preview and validate a non-drag action against the current
    /// fields. The caller applies the resulting move, if any.
    pub fn request_move(
        &mut self,
        fields: &[ChipReorderField<'_>],
        item: &str,
        to: &str,
        before: Option<&str>,
    ) -> Option<ChipReorderRequest> {
        self.cancel();
        request(&owned(fields)?, item, to, before)
    }
    /// Forward events from the view. Apply a returned request atomically.
    pub fn update(
        &mut self,
        input: ChipReorderInput,
        revision: u64,
        fields: &[ChipReorderField<'_>],
    ) -> Option<ChipReorderRequest> {
        let p = input.0;
        let Some(current) = owned(fields) else {
            self.cancel();
            return None;
        };
        if p.revision != revision || *p.fields != current {
            self.cancel();
            return None;
        }
        let (position, end) = match p.event {
            PointDrag::Move { position, .. } => (position, false),
            PointDrag::End { position, .. } => (position, true),
            _ => {
                self.cancel();
                return None;
            }
        };
        let Some(g) = p.geometry else {
            self.cancel();
            return None;
        };
        current
            .iter()
            .find(|f| f.id == p.source && f.members.contains(&p.item))?;
        let destination = destination(&current, &g, position);
        if end {
            self.cancel();
            return destination.and_then(|(i, before, _)| {
                request(&current, &p.item, &current[i].id, before.as_deref())
            });
        }
        self.active_item = Some(p.item);
        let Some((i, _, marker)) = destination else {
            self.preview = None;
            return None;
        };
        self.preview = Some(Preview {
            target: current[i].id.clone(),
            marker: Rect::new(
                marker.x - g[i].bounds.x,
                marker.y - g[i].bounds.y,
                marker.width,
                marker.height,
            ),
        });
        None
    }
}

fn owned(fields: &[ChipReorderField<'_>]) -> Option<Vec<Field>> {
    let (mut ids, mut members) = (HashSet::new(), HashSet::new());
    fields
        .iter()
        .map(|f| {
            if f.id.is_empty() || !ids.insert(f.id) {
                return None;
            }
            let children = f
                .members
                .iter()
                .map(|id| {
                    if id.is_empty() || !members.insert(*id) {
                        None
                    } else {
                        Some((*id).to_owned())
                    }
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Field {
                id: f.id.to_owned(),
                direction: f.direction,
                members: children,
            })
        })
        .collect()
}
fn request(
    fields: &[Field],
    item: &str,
    to: &str,
    before: Option<&str>,
) -> Option<ChipReorderRequest> {
    let from = fields
        .iter()
        .find(|f| f.members.iter().any(|v| v == item))?;
    let target = fields.iter().find(|f| f.id == to)?;
    if before == Some(item) || before.is_some_and(|v| !target.members.iter().any(|id| id == v)) {
        return None;
    }
    let index = from.members.iter().position(|id| id == item)?;
    if from.id == target.id && from.members.get(index + 1).map(String::as_str) == before {
        return None;
    }
    Some(ChipReorderRequest {
        item: item.to_owned(),
        from: from.id.clone(),
        to: target.id.clone(),
        before: before.map(str::to_owned),
    })
}
fn measure(layout: &PointDragLayout, fields: &[Field]) -> Option<Vec<Geometry>> {
    let mut targets = layout.targets();
    fields
        .iter()
        .map(|f| {
            let (_, target) = targets.next()?;
            let target = target?;
            let chips = f
                .members
                .iter()
                .map(|_| targets.next()?.1.map(|v| v.bounds))
                .collect::<Option<Vec<_>>>()?;
            Some(Geometry {
                bounds: target.bounds,
                visible: target
                    .bounds
                    .intersect(target.clip)
                    .intersect(layout.viewport),
                chips,
            })
        })
        .collect()
}
fn destination(
    fields: &[Field],
    g: &[Geometry],
    point: (f32, f32),
) -> Option<(usize, Option<String>, Rect)> {
    let i = g.iter().position(|v| {
        v.visible.width > 0. && v.visible.height > 0. && v.visible.contains(point.0, point.1)
    })?;
    let field = &fields[i];
    let geom = &g[i];
    if geom.chips.is_empty() {
        return Some((
            i,
            None,
            Rect::new(
                geom.bounds.x + 4.,
                geom.bounds.y + geom.bounds.height / 2. - 1.5,
                (geom.bounds.width - 8.).max(0.),
                3.,
            ),
        ));
    }
    let center_y = |chip: &Rect| chip.y + chip.height / 2.;
    let row_y = geom
        .chips
        .iter()
        .map(center_y)
        .min_by(|a, b| (point.1 - *a).abs().total_cmp(&(point.1 - *b).abs()))?;
    let row: Vec<_> = geom
        .chips
        .iter()
        .enumerate()
        .filter_map(|(i, r)| ((center_y(r) - row_y).abs() < 1.).then_some(i))
        .collect();
    let rtl = field.direction == LayoutDirection::RightToLeft;
    let chosen = row.iter().copied().find(|&j| {
        let r = geom.chips[j];
        if rtl {
            point.0 > r.x + r.width / 2.
        } else {
            point.0 < r.x + r.width / 2.
        }
    });
    let last = *row.last()?;
    let index = chosen.unwrap_or(last + 1);
    let r = geom.chips[chosen.unwrap_or(last)];
    let edge = if chosen.is_some() == rtl {
        r.x + r.width
    } else {
        r.x
    };
    Some((
        i,
        field.members.get(index).cloned(),
        Rect::new(edge - 1.5, r.y, 3., r.height),
    ))
}

pub(crate) struct ChipDragBinding<M> {
    pub(crate) dragged: bool,
    session: PointDragSession,
    ids: Rc<[String]>,
    revision: u64,
    fields: Rc<Vec<Field>>,
    source: String,
    item: String,
    on_input: Rc<dyn Fn(ChipReorderInput) -> M>,
}
impl<M: Clone + 'static> ChipDragBinding<M> {
    pub(crate) fn bind(self, view: View<M>, tap: M) -> View<M> {
        let Self {
            dragged: _,
            session,
            ids,
            revision,
            fields,
            source,
            item,
            on_input,
        } = self;
        view.cursor(CursorStyle::Grab).on_point_drag_with_layout(
            session,
            ids,
            move |event, _, layout| {
                if matches!(event, PointDrag::Tap { .. }) {
                    return Some(tap.clone());
                }
                let geometry = measure(layout, &fields);
                Some(on_input(ChipReorderInput(Pointer {
                    revision,
                    fields: fields.clone(),
                    source: source.clone(),
                    item: item.clone(),
                    event,
                    geometry,
                })))
            },
        )
    }
}

impl Theme {
    /// Build a split Input chip with a tracked body and independent Remove.
    pub fn reorderable_input_chip<M: Clone + 'static>(
        &self,
        options: ChipOptions<'_>,
        content: ChipContent<'_, M>,
        state: &ChipReorderState,
        binding: ChipReorderBinding<'_>,
        on_input: impl Fn(ChipReorderInput) -> M + 'static,
    ) -> Option<View<M>> {
        self.reorderable_input_chip_with_display_contrast(
            options,
            content,
            state,
            binding,
            DisplayContrast::Normal,
            on_input,
        )
    }
    /// The same tracked chip using the host display contrast colors.
    pub fn reorderable_input_chip_with_display_contrast<M: Clone + 'static>(
        &self,
        options: ChipOptions<'_>,
        content: ChipContent<'_, M>,
        state: &ChipReorderState,
        binding: ChipReorderBinding<'_>,
        contrast: DisplayContrast,
        on_input: impl Fn(ChipReorderInput) -> M + 'static,
    ) -> Option<View<M>> {
        self.reorderable_chip(
            options,
            content,
            state,
            binding,
            (contrast, ChipPresentation::BASELINE_GRID),
            on_input,
        )
    }

    /// Paint an Expressive Input chip in the same reorder field. The model
    /// keeps ownership of each field, order, selection, and remove action.
    pub fn expressive_reorderable_input_chip_with_display_contrast<M: Clone + 'static>(
        &self,
        options: ChipOptions<'_>,
        content: ChipContent<'_, M>,
        state: &ChipReorderState,
        binding: ChipReorderBinding<'_>,
        contrast: DisplayContrast,
        on_input: impl Fn(ChipReorderInput) -> M + 'static,
    ) -> Option<View<M>> {
        self.reorderable_chip(
            options,
            content,
            state,
            binding,
            (contrast, ChipPresentation::EXPRESSIVE_GRID),
            on_input,
        )
    }

    fn reorderable_chip<M: Clone + 'static>(
        &self,
        options: ChipOptions<'_>,
        content: ChipContent<'_, M>,
        state: &ChipReorderState,
        binding: ChipReorderBinding<'_>,
        (contrast, presentation): (DisplayContrast, ChipPresentation),
        on_input: impl Fn(ChipReorderInput) -> M + 'static,
    ) -> Option<View<M>> {
        if options.disabled || !matches!(&content, ChipContent::Input { body: Some(_), .. }) {
            return None;
        }
        let fields = Rc::new(owned(binding.fields)?);
        let source = fields
            .iter()
            .find(|f| f.id == binding.field_id && f.members.iter().any(|id| id == options.id))?
            .id
            .clone();
        let ids: Rc<[String]> = fields
            .iter()
            .flat_map(|f| {
                std::iter::once(f.id.clone()).chain(f.members.iter().map(|id| format!("{id}-chip")))
            })
            .collect();
        let drag = ChipDragBinding {
            dragged: state.active_item.as_deref() == Some(options.id),
            session: state.session.clone(),
            ids,
            revision: binding.revision,
            fields,
            source,
            item: options.id.to_owned(),
            on_input: Rc::new(on_input),
        };
        match contrast {
            DisplayContrast::Forced(colors) => {
                let theme = Theme::from_forced_colors(
                    (colors.canvas.background, colors.canvas.foreground),
                    (colors.button.background, colors.button.foreground),
                    self.is_dark,
                );
                theme.build_chip(options, content, presentation, Some(colors), Some(drag))
            }
            _ => self.build_chip(options, content, presentation, None, Some(drag)),
        }
    }
    /// Add the passive insertion marker to the field wrapper with this ID.
    pub fn chip_reorder_overlay<M>(
        &self,
        state: &ChipReorderState,
        field_id: &str,
    ) -> Option<View<M>> {
        let preview = state
            .preview
            .as_ref()
            .filter(|preview| preview.target == field_id)?;
        Some(
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{field_id}-reorder-marker"))
                    .styled(placed(
                        Style::column().background(self.colors.primary),
                        preview.marker,
                    )),
            )
            .visual_overlay(),
        )
    }
}
fn placed(style: Style, rect: Rect) -> Style {
    style
        .width(Length::Px(rect.width))
        .height(Length::Px(rect.height))
        .absolute(Insets {
            left: Length::Px(rect.x),
            top: Length::Px(rect.y),
            right: Length::Auto,
            bottom: Length::Auto,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destination_tracks_wrapped_rows_rtl_and_empty_fields() {
        let fields = vec![
            Field {
                id: "a".into(),
                direction: LayoutDirection::LeftToRight,
                members: vec!["one".into(), "two".into(), "three".into()],
            },
            Field {
                id: "b".into(),
                direction: LayoutDirection::RightToLeft,
                members: vec!["four".into(), "five".into()],
            },
            Field {
                id: "c".into(),
                direction: LayoutDirection::LeftToRight,
                members: vec![],
            },
        ];
        let g = vec![
            Geometry {
                bounds: Rect::new(0., 0., 200., 128.),
                visible: Rect::new(0., 0., 200., 128.),
                chips: vec![
                    Rect::new(0., 8., 80., 48.),
                    Rect::new(88., 0., 80., 64.),
                    Rect::new(0., 72., 80., 48.),
                ],
            },
            Geometry {
                bounds: Rect::new(210., 0., 200., 48.),
                visible: Rect::new(210., 0., 200., 48.),
                chips: vec![Rect::new(330., 0., 80., 48.), Rect::new(242., 0., 80., 48.)],
            },
            Geometry {
                bounds: Rect::new(0., 120., 100., 48.),
                visible: Rect::new(0., 120., 100., 48.),
                chips: vec![],
            },
        ];
        assert_eq!(
            destination(&fields, &g, (25., 75.)).unwrap().1.as_deref(),
            Some("three")
        );
        assert_eq!(
            destination(&fields, &g, (25., 45.)).unwrap().1.as_deref(),
            Some("one")
        );
        assert_eq!(
            destination(&fields, &g, (150., 34.)).unwrap().1.as_deref(),
            Some("three")
        );
        assert_eq!(
            destination(&fields, &g, (390., 20.)).unwrap().1.as_deref(),
            Some("four")
        );
        assert_eq!(destination(&fields, &g, (250., 20.)).unwrap().1, None);
        assert_eq!(destination(&fields, &g, (20., 130.)).unwrap().1, None);
        assert!(destination(&fields, &g, (500., 500.)).is_none());
    }
}
