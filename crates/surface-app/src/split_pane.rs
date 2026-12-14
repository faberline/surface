//! Resizable two-pane split container with a draggable divider (issue #110).

use crate::{HorizontalDrag, HorizontalDragSession, VerticalDrag, VerticalDragSession, View};
use surface::{Color, Style};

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

    pub fn apply_horizontal(&mut self, _drag: HorizontalDrag) -> f32 {
        let _ = (&self.drag_start, &self.horizontal_session);
        todo!("SplitPaneState::apply_horizontal not yet implemented")
    }

    pub fn apply_vertical(&mut self, _drag: VerticalDrag) -> f32 {
        let _ = (&self.drag_start, &self.vertical_session);
        todo!("SplitPaneState::apply_vertical not yet implemented")
    }
}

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
    horizontal_drag: Option<(HorizontalDragSession, Box<dyn Fn(HorizontalDrag) -> M>)>,
    vertical_drag: Option<(VerticalDragSession, Box<dyn Fn(VerticalDrag) -> M>)>,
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
        let _ = (
            self.id,
            self.axis,
            self.primary_size,
            self.divider_thickness,
            self.divider_color,
            self.divider_label,
            self.style,
            self.first,
            self.second,
            self.horizontal_drag,
            self.vertical_drag,
        );
        todo!("SplitPane::build not yet implemented")
    }
}
