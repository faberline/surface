use std::collections::BTreeMap;

use surface::{ComputedDom, MicroDom, Rect};

use crate::{editing_runtime::EditingGeometry, Application, Runtime};

/// Laid-out bounds, clip, scroll geometry, and editor caret rectangle of a node
/// in logical viewport coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeGeometry {
    /// Node border-box bounds in logical viewport coordinates.
    pub bounds: Rect,
    /// Active clip rectangle applied to this node.
    pub clip: Rect,
    /// Logical viewport rectangle of the layout pass.
    pub viewport: Rect,
    /// Current scroll offset `(scroll_x, scroll_y)` when this node scrolls,
    /// otherwise `(0.0, 0.0)`.
    pub scroll_offset: (f32, f32),
    /// Total scrollable content size `(width, height)` from
    /// [`surface::scroll_extent`] when this node is a clipped/scrollable
    /// container, otherwise `None`.
    pub content_size: Option<(f32, f32)>,
    /// Visible caret rectangle in logical viewport coordinates when this node
    /// is an active text editor with a visible caret, otherwise `None`.
    pub caret: Option<Rect>,
}

/// Post-layout snapshot of the current frame, passed to
/// [`Application::layout_changed`] right after layout, scroll control, and text
/// editing geometry settle.
pub struct LayoutReport<'a> {
    dom: &'a MicroDom,
    computed: &'a ComputedDom,
    text_geometry: &'a BTreeMap<String, EditingGeometry>,
    focused: Option<&'a str>,
}

impl<'a> LayoutReport<'a> {
    pub(crate) fn new(
        dom: &'a MicroDom,
        computed: &'a ComputedDom,
        text_geometry: &'a BTreeMap<String, EditingGeometry>,
        focused: Option<&'a str>,
    ) -> Self {
        Self {
            dom,
            computed,
            text_geometry,
            focused,
        }
    }

    /// Logical viewport rectangle of this layout pass.
    pub fn viewport(&self) -> Rect {
        self.computed.viewport
    }

    /// Laid-out bounds, clip, scroll geometry, and editor caret for `id`.
    pub fn node(&self, id: &str) -> Option<NodeGeometry> {
        let node_id = self.dom.by_id(id)?;
        let node = self.dom.get(node_id).ok()?;
        let computed = self.computed.nodes.get(node_id.index())?;
        let style = node.style();
        let scrollable = style.clip || style.scroll_x != 0. || style.scroll_y != 0.;
        let content_size = scrollable
            .then(|| surface::scroll_extent(self.dom, self.computed, node_id))
            .flatten();
        let scroll_offset = if scrollable {
            (style.scroll_x, style.scroll_y)
        } else {
            (0., 0.)
        };
        let caret = self.caret(id);
        Some(NodeGeometry {
            bounds: computed.bounds,
            clip: computed.clip,
            viewport: self.computed.viewport,
            scroll_offset,
            content_size,
            caret,
        })
    }

    /// Visible caret rectangle in logical viewport coordinates for text editor
    /// `id`, if present and visible.
    pub fn caret(&self, id: &str) -> Option<Rect> {
        self.text_geometry.get(id)?.visible_caret()
    }

    /// Currently focused text editor's stable ID and visible caret rectangle,
    /// if a text editor has focus and a visible caret.
    pub fn focused_caret(&self) -> Option<(&'a str, Rect)> {
        let id = self.focused?;
        Some((id, self.caret(id)?))
    }
}

impl<A: Application> Runtime<A> {
    /// Laid-out bounds, clip, scroll geometry, and editor caret for `id` from
    /// the most recent completed layout pass, if present.
    pub fn node_geometry(&self, id: &str) -> Option<NodeGeometry> {
        let computed = self.computed.as_ref()?;
        LayoutReport::new(
            &self.dom,
            computed,
            &self.text_geometry,
            self.focused.as_deref(),
        )
        .node(id)
    }

    /// Visible caret rectangle in logical viewport coordinates for text editor
    /// `id` from the most recent completed layout pass, if present and visible.
    pub fn editor_caret(&self, id: &str) -> Option<Rect> {
        self.text_geometry.get(id)?.visible_caret()
    }

    pub(crate) fn report_layout_geometry(&mut self, computed: &ComputedDom) {
        let report = LayoutReport::new(
            &self.dom,
            computed,
            &self.text_geometry,
            self.focused.as_deref(),
        );
        if self.app.layout_changed(report) {
            self.viewport_rebuild_pending = true;
            self.animation_request_next = true;
        }
    }
}
