//! Renderer-neutral UI surface primitives.
//!
//! `surface` is deliberately below any renderer or framework runtime. It
//! owns the UI element tree shape that Jet WASM TSX/Vue/etc. adapters produce,
//! plus a serializable snapshot form that native desktop readers, renderers, tests,
//! and parity comparators can inspect without a browser or toolkit-private tree.

mod callback;
mod component;
mod element;
mod props;
mod snapshot;
mod surface_node;

pub use callback::Callback;
pub use component::{Component, ComponentFn};
pub use element::Element;
pub use props::Props;
pub use snapshot::SurfaceSnapshot;
pub use surface_node::{SurfaceNode, SurfaceNodeKind, SurfaceProps, SurfaceRect};

mod adjustable;
mod cell_grid;
mod edge_fade;
mod fill_contour;
mod geometry;
mod layout;
mod microdom;
mod motion;
mod paint;
mod path_geometry;
mod raster;
mod scroll_extent;
mod scrollbar;
mod shadow;
mod shape;
mod style;
mod text_input;
mod text_layout;
mod typography;
pub use adjustable::AdjustableValue;
pub use cell_grid::{
    Cell, CellCursor, CellCursorShape, CellFlags, CellGrid, CellGridFit, CellGridPaint, CellMetrics,
};
pub use edge_fade::EdgeFade;
pub use fill_contour::{FillContour, PathFill};
pub use geometry::Rect;
pub use layout::{
    ComputedDom, ComputedNode, LayoutEngine, LayoutError, MeasuredGroupLayout, TextMeasurer,
};
pub use microdom::{
    ChoiceRole, DomError, DomSnapshot, GridRole, ImageHandle, MicroDom, Node, NodeId,
    OverlayBoundary, OverlayHorizontalEdge, RangeValue, Role,
};
pub use motion::{Easing, Transition};
#[doc(hidden)]
pub use paint::PaintGroupEffect;
pub use paint::{
    AlignedTextPaint, DisplayList, ExtendedDisplayList, ExtendedPaintOp, InteractionState, PaintOp,
    PaintTransform, RichTextPaint, TextAlignment, TextDecoration, TextSelectionColors,
    TextSelectionPaint, TextSelectionRegion,
};
pub use raster::{RasterImage, RasterPaint};
pub use scroll_extent::scroll_extent;
pub use scrollbar::{
    drag_offset, page_offset, scrollbar_layout, Bar, ScrollbarLayout, ScrollbarMetrics,
    ScrollbarPaint, ScrollbarPaintEntry, ScrollbarThumbState,
};
pub use shadow::BoxShadow;
pub use shape::Corners;
pub use style::{
    Align, Color, Direction, Display, Edges, Insets, Length, Position, Style, Transform2D,
};
pub use text_input::{EnterKeyHint, InputMode, PasswordMode, TextInputHints};
pub use text_layout::{TextCluster, TextLayout};
pub use typography::{FontFamily, TextScaling, TextSpan, TextStyle};

#[cfg(feature = "testing")]
pub mod testing;
