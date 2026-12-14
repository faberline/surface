//! Fixed-row-height virtual list for large collections (#271).
//!
//! Builds only the rows that intersect the visible viewport plus an optional
//! overscan margin, keeping the `MicroDom` and Taffy tree size proportional to
//! the viewport rather than to the total collection length.

use crate::{Key, KeyPress, VerticalScrollResponse, View};
use std::ops::Range;
use std::rc::Rc;
use surface::{Insets, Length, Node, Role, Style};

/// Layout and windowing parameters for a fixed-height virtual list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirtualListOptions {
    /// Total number of items in the backing collection.
    pub item_count: usize,
    /// Fixed height of each row in logical pixels.
    pub row_height: f32,
    /// Height of the visible list viewport in logical pixels.
    pub viewport_height: f32,
    /// Extra rows built above and below the viewport to absorb small scrolls.
    pub overscan: usize,
}

impl VirtualListOptions {
    pub fn new(item_count: usize, row_height: f32, viewport_height: f32) -> Self {
        Self {
            item_count,
            row_height,
            viewport_height,
            overscan: 2,
        }
    }

    pub fn with_overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    fn safe_row_height(self) -> f32 {
        if self.row_height.is_finite() && self.row_height > 0. {
            self.row_height
        } else {
            1.
        }
    }

    fn safe_viewport_height(self) -> f32 {
        if self.viewport_height.is_finite() && self.viewport_height >= 0. {
            self.viewport_height
        } else {
            0.
        }
    }

    /// Total content height of all items in logical pixels.
    pub fn total_height(self) -> f32 {
        self.item_count as f32 * self.safe_row_height()
    }

    /// Largest valid vertical scroll offset in logical pixels.
    pub fn max_scroll(self) -> f32 {
        (self.total_height() - self.safe_viewport_height()).max(0.)
    }

    /// Number of whole rows that fit in one viewport page (at least 1).
    pub fn page_rows(self) -> usize {
        ((self.safe_viewport_height() / self.safe_row_height()).floor() as usize).max(1)
    }
}

/// The half-open row slice and surrounding virtual heights for one render.
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualWindow {
    /// Indices of rows to build for this frame.
    pub range: Range<usize>,
    /// Virtual height of unbuilt rows above `range.start`.
    pub top_spacer: f32,
    /// Virtual height of unbuilt rows below `range.end`.
    pub bottom_spacer: f32,
    /// Total virtual height of the entire collection.
    pub total_height: f32,
}

/// Events emitted by [`VirtualList`] from wheel scroll and keyboard roving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VirtualListEvent {
    /// Vertical scroll offset updated by wheel or trackpad input.
    Scrolled(f32),
    /// Keyboard navigation moved roving focus (possibly past the built range).
    FocusMoved { index: usize, scroll_offset: f32 },
}

/// Application-owned scroll and roving-focus state for a [`VirtualList`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VirtualListState {
    scroll_offset: f32,
    focused: Option<usize>,
}

impl VirtualListState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scroll_offset(&self) -> f32 {
        self.scroll_offset
    }

    pub fn focused(&self) -> Option<usize> {
        self.focused
    }

    pub fn set_focused(&mut self, index: Option<usize>, options: VirtualListOptions) {
        self.focused = index.and_then(|i| {
            if options.item_count == 0 {
                None
            } else {
                Some(i.min(options.item_count - 1))
            }
        });
    }

    /// Clamp scroll offset and focused index after the collection or viewport
    /// size changes.
    pub fn clamp(&mut self, options: VirtualListOptions) {
        if !self.scroll_offset.is_finite() {
            self.scroll_offset = 0.;
        }
        self.scroll_offset = self.scroll_offset.clamp(0., options.max_scroll());
        self.set_focused(self.focused, options);
    }

    /// Compute the visible + overscan row range for the current scroll offset.
    pub fn window(&self, options: VirtualListOptions) -> VirtualWindow {
        let row_h = options.safe_row_height();
        let view_h = options.safe_viewport_height();
        let total_height = options.total_height();
        if options.item_count == 0 {
            return VirtualWindow {
                range: 0..0,
                top_spacer: 0.,
                bottom_spacer: 0.,
                total_height: 0.,
            };
        }
        let offset = self.scroll_offset.clamp(0., options.max_scroll());
        let first_visible = ((offset / row_h).floor() as usize).min(options.item_count - 1);
        let visible_rows = (view_h / row_h).ceil() as usize + 1;
        let start = first_visible.saturating_sub(options.overscan);
        let end = (first_visible + visible_rows + options.overscan).min(options.item_count);
        VirtualWindow {
            range: start..end,
            top_spacer: start as f32 * row_h,
            bottom_spacer: (options.item_count - end) as f32 * row_h,
            total_height,
        }
    }

    /// Scroll minimally so `index` is visible inside the viewport.
    pub fn scroll_to(&mut self, index: usize, options: VirtualListOptions) {
        if options.item_count == 0 {
            self.scroll_offset = 0.;
            return;
        }
        let idx = index.min(options.item_count - 1);
        let row_h = options.safe_row_height();
        let view_h = options.safe_viewport_height();
        let row_top = idx as f32 * row_h;
        let row_bottom = row_top + row_h;
        let current = self.scroll_offset.clamp(0., options.max_scroll());
        let next = if row_top < current {
            row_top
        } else if row_bottom > current + view_h {
            row_bottom - view_h
        } else {
            current
        };
        self.scroll_offset = next.clamp(0., options.max_scroll());
    }

    /// Adjust the vertical scroll offset by `delta` logical pixels.
    pub fn scroll_by(&mut self, delta: f32, options: VirtualListOptions) {
        if !delta.is_finite() {
            return;
        }
        self.scroll_offset = (self.scroll_offset + delta).clamp(0., options.max_scroll());
    }

    /// Handle arrow, Home, End, PageUp, and PageDown navigation across the full
    /// collection (including rows outside the currently built window).
    pub fn handle_key(&mut self, press: &KeyPress, options: VirtualListOptions) -> Option<usize> {
        if options.item_count == 0
            || press.modifiers.control
            || press.modifiers.alt
            || press.modifiers.meta
        {
            return None;
        }
        let last = options.item_count - 1;
        let page = options.page_rows();
        let next = match press.key {
            Key::ArrowDown => match self.focused {
                Some(i) => (i + 1).min(last),
                None => 0,
            },
            Key::ArrowUp => match self.focused {
                Some(i) => i.saturating_sub(1),
                None => last,
            },
            Key::PageDown => match self.focused {
                Some(i) => (i + page).min(last),
                None => page.min(last),
            },
            Key::PageUp => match self.focused {
                Some(i) => i.saturating_sub(page),
                None => 0,
            },
            Key::Home => 0,
            Key::End => last,
            _ => return None,
        };
        self.focused = Some(next);
        self.scroll_to(next, options);
        Some(next)
    }

    /// Apply a [`VirtualListEvent`] produced by [`VirtualList`].
    pub fn apply(&mut self, event: VirtualListEvent, options: VirtualListOptions) {
        match event {
            VirtualListEvent::Scrolled(offset) => {
                self.scroll_offset = offset.clamp(0., options.max_scroll());
            }
            VirtualListEvent::FocusMoved {
                index,
                scroll_offset,
            } => {
                self.set_focused(Some(index), options);
                self.scroll_offset = scroll_offset.clamp(0., options.max_scroll());
            }
        }
    }
}

/// Builder for a fixed-row-height virtualized list view.
pub struct VirtualList<M, F> {
    id: String,
    label: String,
    state: VirtualListState,
    options: VirtualListOptions,
    on_event: Rc<F>,
    _marker: std::marker::PhantomData<fn() -> M>,
}

impl<M: 'static, F: Fn(VirtualListEvent) -> M + 'static> VirtualList<M, F> {
    pub fn new(
        id: impl Into<String>,
        state: &VirtualListState,
        options: VirtualListOptions,
        on_event: F,
    ) -> Self {
        Self {
            id: id.into(),
            label: "List".to_owned(),
            state: *state,
            options,
            on_event: Rc::new(on_event),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Build the clipped list container holding only the visible + overscan rows.
    pub fn render(self, mut render_row: impl FnMut(usize, bool) -> View<M>) -> View<M> {
        let mut state = self.state;
        state.clamp(self.options);
        let window = state.window(self.options);
        let top_offset = window.top_spacer - state.scroll_offset;

        let rows: Vec<View<M>> = window
            .range
            .map(|index| render_row(index, state.focused == Some(index)))
            .collect();

        let inner = View::new(Node::new(Role::Group, "").styled(Style::column().absolute(
            Insets {
                left: Length::Px(0.),
                right: Length::Px(0.),
                top: Length::Px(top_offset),
                bottom: Length::Auto,
            },
        )))
        .children(rows);

        let on_scroll_event = self.on_event.clone();
        let scroll_options = self.options;
        let current_offset = state.scroll_offset;
        let on_key_event = self.on_event;
        let key_options = self.options;
        let key_state = state;

        View::new(
            Node::new(Role::List, &self.label)
                .id(self.id)
                .tab_index(0)
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Px(self.options.safe_viewport_height()))
                        .clip(true),
                ),
        )
        .on_vertical_scroll(move |scroll| {
            let next = (current_offset + scroll.delta).clamp(0., scroll_options.max_scroll());
            let consumed = next - current_offset;
            if consumed == 0. {
                return None;
            }
            Some(VerticalScrollResponse {
                consumed,
                message: (on_scroll_event)(VirtualListEvent::Scrolled(next)),
            })
        })
        .on_key(move |press| {
            let mut next_state = key_state;
            let index = next_state.handle_key(press, key_options)?;
            Some((on_key_event)(VirtualListEvent::FocusMoved {
                index,
                scroll_offset: next_state.scroll_offset(),
            }))
        })
        .children([inner])
    }
}
