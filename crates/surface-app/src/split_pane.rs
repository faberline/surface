//! Resizable two-pane split container with a draggable divider (issue #110).

use crate::{
    CursorStyle, HorizontalDrag, HorizontalDragSession, VerticalDrag, VerticalDragSession, View,
};
use surface::{Color, Direction, Length, Node, Role, Style};

/// Orientation of a [`SplitPane`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitAxis {
    /// Side-by-side panes separated by a vertical divider.
    Horizontal,
    /// Stacked panes separated by a horizontal divider.
    Vertical,
}

/// Persistent size and drag-session state for a [`SplitPane`].
#[derive(Clone, Debug)]
pub struct SplitPaneState {
    primary_size: f32,
    min_size: f32,
    max_size: f32,
    drag_start: Option<f32>,
    horizontal_session: HorizontalDragSession,
    vertical_session: VerticalDragSession,
}

impl SplitPaneState {
    /// Create split-pane state with `initial_size` clamped to `[min_size, max_size]`.
    pub fn new(initial_size: f32, min_size: f32, max_size: f32) -> Self {
        let min_size = min_size.max(0.0);
        let max_size = max_size.max(min_size);
        Self {
            primary_size: initial_size.clamp(min_size, max_size),
            min_size,
            max_size,
            drag_start: None,
            horizontal_session: HorizontalDragSession::new(),
            vertical_session: VerticalDragSession::new(),
        }
    }

    pub fn size(&self) -> f32 {
        self.primary_size
    }

    pub fn min_size(&self) -> f32 {
        self.min_size
    }

    pub fn max_size(&self) -> f32 {
        self.max_size
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_start.is_some()
    }

    pub fn set_size(&mut self, size: f32) -> f32 {
        self.primary_size = size.clamp(self.min_size, self.max_size);
        self.primary_size
    }

    pub fn set_limits(&mut self, min_size: f32, max_size: f32) {
        self.min_size = min_size.max(0.0);
        self.max_size = max_size.max(self.min_size);
        self.primary_size = self.primary_size.clamp(self.min_size, self.max_size);
    }

    pub fn horizontal_session(&self) -> HorizontalDragSession {
        self.horizontal_session.clone()
    }

    pub fn vertical_session(&self) -> VerticalDragSession {
        self.vertical_session.clone()
    }

    fn apply_delta(&mut self, delta: f32, finish: bool) -> f32 {
        let start = *self.drag_start.get_or_insert(self.primary_size);
        self.primary_size = (start + delta).clamp(self.min_size, self.max_size);
        if finish {
            self.drag_start = None;
        }
        self.primary_size
    }

    fn cancel_drag(&mut self) -> f32 {
        if let Some(start) = self.drag_start.take() {
            self.primary_size = start.clamp(self.min_size, self.max_size);
        }
        self.primary_size
    }

    pub fn apply_horizontal(&mut self, drag: HorizontalDrag) -> f32 {
        match drag {
            HorizontalDrag::Move { delta_x } => self.apply_delta(delta_x, false),
            HorizontalDrag::End { delta_x, .. } => self.apply_delta(delta_x, true),
            HorizontalDrag::Cancel => self.cancel_drag(),
        }
    }

    pub fn apply_vertical(&mut self, drag: VerticalDrag) -> f32 {
        match drag {
            VerticalDrag::Move { delta_y } => self.apply_delta(delta_y, false),
            VerticalDrag::End { delta_y, .. } => self.apply_delta(delta_y, true),
            VerticalDrag::Cancel => self.cancel_drag(),
        }
    }
}

type HorizontalSplitHandler<M> = (HorizontalDragSession, Box<dyn Fn(HorizontalDrag) -> M>);
type VerticalSplitHandler<M> = (VerticalDragSession, Box<dyn Fn(VerticalDrag) -> M>);

/// Builder for a resizable two-pane split container.
pub struct SplitPane<M> {
    id: String,
    axis: SplitAxis,
    primary_size: f32,
    divider_thickness: f32,
    divider_color: Option<Color>,
    divider_label: String,
    style: Style,
    first: View<M>,
    second: View<M>,
    horizontal_drag: Option<HorizontalSplitHandler<M>>,
    vertical_drag: Option<VerticalSplitHandler<M>>,
}

impl<M: 'static> SplitPane<M> {
    pub fn horizontal(
        id: impl Into<String>,
        state: &SplitPaneState,
        first: View<M>,
        second: View<M>,
        on_drag: impl Fn(HorizontalDrag) -> M + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            axis: SplitAxis::Horizontal,
            primary_size: state.size(),
            divider_thickness: 6.0,
            divider_color: None,
            divider_label: "Resize pane".to_owned(),
            style: Style::default(),
            first,
            second,
            horizontal_drag: Some((state.horizontal_session(), Box::new(on_drag))),
            vertical_drag: None,
        }
    }

    pub fn vertical(
        id: impl Into<String>,
        state: &SplitPaneState,
        first: View<M>,
        second: View<M>,
        on_drag: impl Fn(VerticalDrag) -> M + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            axis: SplitAxis::Vertical,
            primary_size: state.size(),
            divider_thickness: 6.0,
            divider_color: None,
            divider_label: "Resize pane".to_owned(),
            style: Style::default(),
            first,
            second,
            horizontal_drag: None,
            vertical_drag: Some((state.vertical_session(), Box::new(on_drag))),
        }
    }

    pub fn divider_thickness(mut self, px: f32) -> Self {
        self.divider_thickness = px.max(1.0);
        self
    }

    pub fn divider_color(mut self, color: Color) -> Self {
        self.divider_color = Some(color);
        self
    }

    pub fn divider_label(mut self, label: impl Into<String>) -> Self {
        self.divider_label = label.into();
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn build(self) -> View<M> {
        let mut root_style = self.style;
        root_style.direction = match self.axis {
            SplitAxis::Horizontal => Direction::Row,
            SplitAxis::Vertical => Direction::Column,
        };

        let (first_style, mut divider_style, second_style, cursor) = match self.axis {
            SplitAxis::Horizontal => (
                Style {
                    width: Length::Px(self.primary_size),
                    min_width: self.primary_size,
                    max_width: Length::Px(self.primary_size),
                    height: Length::Percent(1.0),
                    clip: true,
                    ..Style::default()
                },
                Style {
                    width: Length::Px(self.divider_thickness),
                    min_width: self.divider_thickness,
                    max_width: Length::Px(self.divider_thickness),
                    height: Length::Percent(1.0),
                    ..Style::default()
                },
                Style {
                    grow: 1.0,
                    min_width: 0.0,
                    height: Length::Percent(1.0),
                    clip: true,
                    ..Style::default()
                },
                CursorStyle::ResizeHorizontal,
            ),
            SplitAxis::Vertical => (
                Style {
                    width: Length::Percent(1.0),
                    height: Length::Px(self.primary_size),
                    min_height: self.primary_size,
                    max_height: Length::Px(self.primary_size),
                    clip: true,
                    ..Style::default()
                },
                Style {
                    width: Length::Percent(1.0),
                    height: Length::Px(self.divider_thickness),
                    min_height: self.divider_thickness,
                    max_height: Length::Px(self.divider_thickness),
                    ..Style::default()
                },
                Style {
                    width: Length::Percent(1.0),
                    grow: 1.0,
                    min_height: 0.0,
                    clip: true,
                    ..Style::default()
                },
                CursorStyle::ResizeVertical,
            ),
        };
        if let Some(color) = self.divider_color {
            divider_style.background = color;
        }

        let first_slot = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-first", self.id))
                .styled(first_style),
        )
        .children([self.first]);

        let mut divider = View::new(
            Node::new(Role::Separator, self.divider_label)
                .id(format!("{}-divider", self.id))
                .styled(divider_style),
        )
        .cursor(cursor);

        if let Some((session, on_drag)) = self.horizontal_drag {
            divider = divider.on_horizontal_drag(session, on_drag);
        }
        if let Some((session, on_drag)) = self.vertical_drag {
            divider = divider.on_vertical_drag(session, on_drag);
        }

        let second_slot = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-second", self.id))
                .styled(second_style),
        )
        .children([self.second]);

        View::new(Node::new(Role::Group, "").id(self.id).styled(root_style)).children([
            first_slot,
            divider,
            second_slot,
        ])
    }
}
