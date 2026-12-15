//! Ordered, serializable drawing commands shared by every GPU backend.
#[cfg(test)]
mod menu_corner_tests;
mod press_ripple;
mod scopes;
mod text_selection;

pub use text_selection::{TextSelectionColors, TextSelectionPaint, TextSelectionRegion};

use crate::shadow::has_area;
use crate::{
    Color, ComputedDom, Corners, ImageHandle, MicroDom, Node, NodeId, PathFill, Rect, Role,
    TextStyle,
};
use scopes::{Boundary, Scope};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, ops::Range};
#[derive(Clone, Debug, Default)]
pub struct TextDecoration {
    pub selection: Vec<Rect>,
    pub underline: Vec<Rect>,
    pub caret: Option<Rect>,
    pub scroll: (f32, f32),
    pub multiline: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct InteractionState {
    pub hovered: Option<NodeId>,
    pub pressed: Option<NodeId>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PaintOp {
    Quad {
        rect: Rect,
        clip: Rect,
        radius: f32,
        color: Color,
    },
    Stroke {
        rect: Rect,
        clip: Rect,
        radius: f32,
        width: f32,
        color: Color,
    },
    Text {
        rect: Rect,
        clip: Rect,
        text: String,
        font_size: f32,
        color: Color,
    },
    EditableText {
        rect: Rect,
        clip: Rect,
        text: String,
        font_size: f32,
        color: Color,
        scroll: (f32, f32),
        multiline: bool,
    },
    /// A filled rectangle with a radius per corner.
    Shape {
        rect: Rect,
        clip: Rect,
        corners: Corners,
        color: Color,
    },
    /// An inside stroke that follows a per-corner shape.
    ShapeStroke {
        rect: Rect,
        clip: Rect,
        corners: Corners,
        width: f32,
        color: Color,
    },
    /// Text whose style is more than a size. Size-only text keeps the
    /// `Text` and `EditableText` forms above.
    StyledText {
        rect: Rect,
        clip: Rect,
        text: String,
        style: TextStyle,
        color: Color,
        scroll: (f32, f32),
        multiline: bool,
        editable: bool,
    },
    /// An opaque image reference (handle id, not pixel data).
    Image {
        handle: ImageHandle,
        rect: Rect,
        clip: Rect,
        radius: f32,
    },
}
impl PaintOp {
    pub fn rect(&self) -> Rect {
        match self {
            Self::Quad { rect, .. }
            | Self::Stroke { rect, .. }
            | Self::Text { rect, .. }
            | Self::EditableText { rect, .. }
            | Self::Shape { rect, .. }
            | Self::ShapeStroke { rect, .. }
            | Self::StyledText { rect, .. }
            | Self::Image { rect, .. } => *rect,
        }
    }

    pub fn clip(&self) -> Rect {
        match self {
            Self::Quad { clip, .. }
            | Self::Stroke { clip, .. }
            | Self::Text { clip, .. }
            | Self::EditableText { clip, .. }
            | Self::Shape { clip, .. }
            | Self::ShapeStroke { clip, .. }
            | Self::StyledText { clip, .. }
            | Self::Image { clip, .. } => *clip,
        }
    }
}

/// The outline of one node. A uniform shape keeps the plain radius ops.
#[derive(Clone, Copy)]
enum Outline {
    Radius(f32),
    Corners(Corners),
}
impl Outline {
    fn from_corners(corners: Corners) -> Self {
        corners
            .uniform()
            .map_or(Self::Corners(corners), Self::Radius)
    }

    fn resolve(radius: f32, corners: Option<Corners>, bounds: Rect) -> Self {
        // Preserve the legacy radius in the paint command.
        corners.map_or(Self::Radius(radius), |corners| {
            Self::from_corners(corners.resolve(bounds.width, bounds.height))
        })
    }
    fn fill(self, rect: Rect, clip: Rect, color: Color) -> PaintOp {
        match self {
            Self::Radius(radius) => PaintOp::Quad {
                rect,
                clip,
                radius,
                color,
            },
            Self::Corners(corners) => PaintOp::Shape {
                rect,
                clip,
                corners,
                color,
            },
        }
    }
    fn stroke(self, rect: Rect, clip: Rect, width: f32, color: Color) -> PaintOp {
        match self {
            Self::Radius(radius) => PaintOp::Stroke {
                rect,
                clip,
                radius,
                width,
                color,
            },
            Self::Corners(corners) => PaintOp::ShapeStroke {
                rect,
                clip,
                corners,
                width,
                color,
            },
        }
    }
}
/// Physical horizontal alignment of each visual line in a static text run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
}

/// Static text or a wrapped styled editor with explicit alignment. The
/// original run retains its bounds, clip, wrapping and style.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AlignedTextPaint {
    run: PaintOp,
    alignment: TextAlignment,
}

impl AlignedTextPaint {
    pub fn run(&self) -> &PaintOp {
        &self.run
    }

    pub fn alignment(&self) -> TextAlignment {
        self.alignment
    }
}

/// Map an isolated paint group from a source rectangle to a destination.
///
/// All geometry uses logical pixels, in the same coordinates as the display
/// list. The source crops the original group paint. The destination is masked
/// to the independent rounded `clip`. The radius is capped at half the clip's
/// shorter side. Opacity applies once to the whole transformed group.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaintTransform {
    pub source: Rect,
    pub destination: Rect,
    pub clip: Rect,
    pub radius: f32,
    pub opacity: f32,
}

impl PaintTransform {
    /// All rectangles must have finite edges and positive area. Opacity must
    /// be in `0..=1` and radius must be finite and nonnegative.
    pub fn is_valid(self) -> bool {
        let valid_rect = |rect: Rect| {
            let far_x = rect.x + rect.width;
            let far_y = rect.y + rect.height;
            rect.x.is_finite()
                && rect.y.is_finite()
                && far_x.is_finite()
                && far_y.is_finite()
                && far_x > rect.x
                && far_y > rect.y
        };
        valid_rect(self.source)
            && valid_rect(self.destination)
            && valid_rect(self.clip)
            && self.radius.is_finite()
            && self.radius >= 0.
            && (0. ..=1.).contains(&self.opacity)
    }
}

/// The effect applied to one isolated range in the final paint order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
pub enum PaintGroupEffect {
    Opacity(f32),
    Transform(PaintTransform),
}

impl PaintGroupEffect {
    fn is_valid(self) -> bool {
        match self {
            Self::Opacity(opacity) => (0. ..=1.).contains(&opacity),
            Self::Transform(transform) => transform.is_valid(),
        }
    }
}

/// Inline styled spans painted inside one text node (#106).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextPaint {
    pub rect: Rect,
    pub clip: Rect,
    pub spans: Vec<crate::TextSpan>,
    pub style: TextStyle,
    pub default_color: Color,
}

/// Ordered drawing commands that retain vector fills and live raster images.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ExtendedPaintOp {
    Legacy(PaintOp),
    FillPath(crate::PathFill),
    AlignedText(AlignedTextPaint),
    /// The two-color paint for one editable text selection.
    TextSelection(TextSelectionPaint),
    /// Inline styled text spans (#106).
    RichText(RichTextPaint),
    /// A live resource. Use a screenshot to export its rendered pixels.
    /// Serializing an extended list that contains this operation returns an error.
    #[serde(skip)]
    Raster(crate::RasterPaint),
    /// A live character grid. Serializing an extended list that contains
    /// this operation returns an error.
    #[serde(skip)]
    CellGrid(crate::CellGridPaint),
    /// Start an isolated group. Its complete paint is composited once with
    /// an opacity between zero and one. End it with `EndOpacityGroup`.
    /// Group ranges cannot nest.
    BeginOpacityGroup {
        opacity: f32,
    },
    EndOpacityGroup,
    /// Start a transformed isolated group. End it with `EndOpacityGroup`.
    /// Group ranges cannot nest.
    BeginTransformGroup {
        transform: PaintTransform,
    },
    /// Start an isolated paint scope clipped to a rounded rectangle in
    /// logical coordinates. The separate rectangular clip limits it to the
    /// visible canvas without reshaping the rounded contour.
    BeginRoundedClip {
        rect: Rect,
        clip: Rect,
        radius: f32,
    },
    /// End the most recent rounded clip scope.
    EndRoundedClip,
    /// Start an isolated paint scope whose descendant content alpha fades from
    /// 0 at each configured edge of `rect` to 1 over the logical pixel widths in
    /// `fade`. `clip` limits compositing to the visible rectangular intersection.
    BeginEdgeFade {
        rect: Rect,
        clip: Rect,
        fade: crate::EdgeFade,
    },
    /// End the most recent edge fade scope.
    EndEdgeFade,
}

trait CompileOp: From<PaintOp> {
    const PRESS_RIPPLE: bool = false;
    const SCOPES: bool = false;

    fn push_fill(path: crate::PathFill, push: impl FnMut(Self));

    fn with_aligned_text(run: PaintOp, _alignment: TextAlignment) -> Self {
        run.into()
    }

    fn with_text_selection(
        run: PaintOp,
        _colors: TextSelectionColors,
        _selected: Vec<Rect>,
        alignment: Option<TextAlignment>,
    ) -> Self {
        match alignment {
            Some(alignment) => Self::with_aligned_text(run, alignment),
            None => run.into(),
        }
    }

    fn push_raster(
        _image: &crate::RasterImage,
        _rect: Rect,
        _clip: Rect,
        _corners: Corners,
        _push: impl FnMut(Self),
    ) {
    }

    fn push_cell_grid(_grid: &crate::CellGrid, _rect: Rect, _clip: Rect, _push: impl FnMut(Self)) {}

    fn push_rich_text(_paint: RichTextPaint, _push: impl FnMut(Self)) {}

    fn begin_scope(_scope: Scope) -> Option<Self> {
        None
    }

    fn end_scope(_scope: Scope) -> Option<Self> {
        None
    }
}

impl CompileOp for PaintOp {
    fn push_fill(path: crate::PathFill, push: impl FnMut(Self)) {
        path.legacy_ops(push);
    }
}

impl From<PaintOp> for ExtendedPaintOp {
    fn from(op: PaintOp) -> Self {
        Self::Legacy(op)
    }
}

impl CompileOp for ExtendedPaintOp {
    const PRESS_RIPPLE: bool = true;
    const SCOPES: bool = true;

    fn push_fill(path: crate::PathFill, mut push: impl FnMut(Self)) {
        push(Self::FillPath(path));
    }

    fn with_aligned_text(run: PaintOp, alignment: TextAlignment) -> Self {
        Self::AlignedText(AlignedTextPaint { run, alignment })
    }

    fn with_text_selection(
        run: PaintOp,
        colors: TextSelectionColors,
        selected: Vec<Rect>,
        alignment: Option<TextAlignment>,
    ) -> Self {
        Self::TextSelection(TextSelectionPaint::new(run, colors, selected, alignment))
    }

    fn push_raster(
        image: &crate::RasterImage,
        rect: Rect,
        clip: Rect,
        corners: Corners,
        mut push: impl FnMut(Self),
    ) {
        if let Some(paint) = crate::RasterPaint::new(image.clone(), rect, clip, corners) {
            push(Self::Raster(paint));
        }
    }

    fn push_cell_grid(grid: &crate::CellGrid, rect: Rect, clip: Rect, mut push: impl FnMut(Self)) {
        if let Some(paint) = crate::CellGridPaint::new(grid.clone(), rect, clip) {
            push(Self::CellGrid(paint));
        }
    }

    fn push_rich_text(paint: RichTextPaint, mut push: impl FnMut(Self)) {
        push(Self::RichText(paint));
    }

    fn begin_scope(scope: Scope) -> Option<Self> {
        Some(match scope {
            Scope::Effect(PaintGroupEffect::Opacity(opacity)) => {
                Self::BeginOpacityGroup { opacity }
            }
            Scope::Effect(PaintGroupEffect::Transform(transform)) => {
                Self::BeginTransformGroup { transform }
            }
            Scope::Rounded { rect, clip, radius } => Self::BeginRoundedClip { rect, clip, radius },
            Scope::EdgeFade { rect, clip, fade } => Self::BeginEdgeFade { rect, clip, fade },
        })
    }

    fn end_scope(scope: Scope) -> Option<Self> {
        Some(match scope {
            Scope::Effect(_) => Self::EndOpacityGroup,
            Scope::Rounded { .. } => Self::EndRoundedClip,
            Scope::EdgeFade { .. } => Self::EndEdgeFade,
        })
    }
}

/// The ops of one compile and, for an attributed compile, their owners.
struct Ops<'a, Op> {
    ops: Vec<Op>,
    owners: Option<&'a mut Vec<NodeId>>,
}
impl<Op: CompileOp> Ops<'_, Op> {
    fn push(&mut self, owner: NodeId, op: PaintOp) {
        self.push_owned(owner, op.into());
    }
    fn push_fill(&mut self, owner: NodeId, path: crate::PathFill) {
        Op::push_fill(path, |op| self.push_owned(owner, op));
    }
    fn push_owned(&mut self, owner: NodeId, op: Op) {
        self.ops.push(op);
        if let Some(owners) = self.owners.as_deref_mut() {
            owners.push(owner);
        }
    }
}

struct FocusPaint {
    rect: Rect,
    clip: Rect,
    color: Color,
    stroke: Option<(Outline, f32)>,
}

impl FocusPaint {
    fn push<Op: CompileOp>(self, owner: NodeId, ops: &mut Ops<'_, Op>) {
        if let Some((outline, width)) = self.stroke {
            ops.push(
                owner,
                outline.stroke(self.rect, self.clip, width, self.color),
            );
        } else {
            // Legacy nodes keep the four square edge quads.
            let r = self.rect;
            for rect in [
                Rect::new(r.x, r.y, r.width, 2.),
                Rect::new(r.x, r.y + r.height - 2., r.width, 2.),
                Rect::new(r.x, r.y, 2., r.height),
                Rect::new(r.x + r.width - 2., r.y, 2., r.height),
            ] {
                ops.push(
                    owner,
                    PaintOp::Quad {
                        rect,
                        clip: self.clip,
                        radius: 0.,
                        color: self.color,
                    },
                );
            }
        }
    }
}

struct FeedbackPaint {
    owner: NodeId,
    wave: Option<PathFill>,
    state: Option<PaintOp>,
    focus: Option<FocusPaint>,
}

impl FeedbackPaint {
    fn push<Op: CompileOp>(self, ops: &mut Ops<'_, Op>) {
        if let Some(state) = self.state {
            ops.push(self.owner, state);
        }
        if let Some(wave) = self.wave {
            ops.push_fill(self.owner, wave);
        }
        if let Some(focus) = self.focus {
            focus.push(self.owner, ops);
        }
    }
}

fn raster_checkpoint(
    dom: &MicroDom,
    owner: NodeId,
    name: &str,
    remaining_paint_order: &[NodeId],
    passive_group: bool,
) -> Option<NodeId> {
    let id = dom.by_id(name)?;
    let node = dom.get(id).ok()?;
    if node.role() != Role::Group
        || node.is_focusable()
        || node.text_value().is_some()
        || (!passive_group && node.raster.is_none())
        || (passive_group && node.raster.is_some())
        || dom.children(id).next().is_some()
        || !remaining_paint_order.contains(&id)
    {
        return None;
    }
    let mut parent = node.parent();
    while let Some(ancestor) = parent {
        if ancestor == owner {
            return Some(id);
        }
        parent = dom.get(ancestor).ok()?.parent();
    }
    None
}

fn state_ink(color: Color, opacity: u8) -> Color {
    Color(
        color.0,
        color.1,
        color.2,
        (u16::from(color.3) * u16::from(opacity) / 255) as u8,
    )
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DisplayList {
    pub viewport: Rect,
    pub ops: Vec<PaintOp>,
}
impl DisplayList {
    pub fn compile(dom: &MicroDom, computed: &ComputedDom, focused: Option<NodeId>) -> Self {
        Self::compile_with_text(dom, computed, focused, &BTreeMap::new())
    }
    pub fn compile_with_text(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
    ) -> Self {
        Self::compile_with_interaction(
            dom,
            computed,
            focused,
            decorations,
            InteractionState::default(),
        )
    }
    pub fn compile_with_interaction(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
    ) -> Self {
        Self {
            viewport: computed.viewport,
            ops: compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                None,
                CompileOptions::default(),
            ),
        }
    }
    /// The list `compile_with_interaction` returns, plus the node that
    /// produced each op: `owners.len() == ops.len()` and `owners[i]` owns
    /// `ops[i]`. For devtools and tests; the other `compile*` functions do
    /// not build the owner list.
    pub fn compile_attributed(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
    ) -> (Self, Vec<NodeId>) {
        let mut owners = Vec::new();
        let list = Self {
            viewport: computed.viewport,
            ops: compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                Some(&mut owners),
                CompileOptions::default(),
            ),
        };
        (list, owners)
    }
    /// Compile a display list with optional painted scrollbars on overflowing
    /// scroll containers. Existing `compile*` entry points keep their signatures
    /// and omit scrollbars.
    pub fn compile_with_scrollbars(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        scrollbars: &crate::ScrollbarPaint,
    ) -> Self {
        Self {
            viewport: computed.viewport,
            ops: compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                None,
                CompileOptions {
                    scrollbars: (!scrollbars.bars.is_empty()).then_some(scrollbars),
                    ..CompileOptions::default()
                },
            ),
        }
    }
    /// The list `compile_with_scrollbars` returns, plus the node that produced
    /// each op. Scrollbar quads are owned by their scroller node.
    pub fn compile_attributed_with_scrollbars(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        scrollbars: &crate::ScrollbarPaint,
    ) -> (Self, Vec<NodeId>) {
        let mut owners = Vec::new();
        let list = Self {
            viewport: computed.viewport,
            ops: compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                Some(&mut owners),
                CompileOptions {
                    scrollbars: (!scrollbars.bars.is_empty()).then_some(scrollbars),
                    ..CompileOptions::default()
                },
            ),
        };
        (list, owners)
    }
    /// The visible rectangles of the ops that differ from `previous`.
    pub fn damage(&self, previous: &DisplayList) -> Vec<Rect> {
        if self.viewport != previous.viewport {
            return vec![self.viewport];
        }
        let mut damage: Vec<Rect> = Vec::new();
        let n = self.ops.len().max(previous.ops.len());
        for i in 0..n {
            let a = self.ops.get(i);
            let b = previous.ops.get(i);
            if a == b {
                continue;
            }
            for op in [a, b].into_iter().flatten() {
                let visible = op.rect().intersect(op.clip());
                if visible.width > 0. && visible.height > 0. && !damage.contains(&visible) {
                    damage.push(visible);
                }
            }
        }
        damage
    }
}

/// A display list that retains filled vector contours and live raster images.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExtendedDisplayList {
    viewport: Rect,
    ops: Vec<ExtendedPaintOp>,
}

impl ExtendedDisplayList {
    pub fn new(viewport: Rect, ops: Vec<ExtendedPaintOp>) -> Self {
        Self { viewport, ops }
    }

    pub fn viewport(&self) -> Rect {
        self.viewport
    }

    pub fn ops(&self) -> &[ExtendedPaintOp] {
        &self.ops
    }

    /// Append legacy operations without changing their paint order.
    pub fn extend_legacy(&mut self, ops: impl IntoIterator<Item = PaintOp>) {
        self.ops
            .extend(ops.into_iter().map(ExtendedPaintOp::Legacy));
    }

    pub fn compile_with_interaction(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
    ) -> Self {
        Self::new(
            computed.viewport,
            compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                None,
                CompileOptions::default(),
            ),
        )
    }

    pub fn compile_attributed(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
    ) -> (Self, Vec<NodeId>) {
        let mut owners = Vec::new();
        let ops = compile_into(
            dom,
            computed,
            focused,
            decorations,
            interaction,
            Some(&mut owners),
            CompileOptions::default(),
        );
        (Self::new(computed.viewport, ops), owners)
    }

    /// Compile a frame with paired background and foreground colors for
    /// editable selection, without allocating an attribution list.
    /// The backend must support [ExtendedPaintOp::TextSelection].
    pub fn compile_with_selection_colors(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        colors: TextSelectionColors,
    ) -> Self {
        Self::new(
            computed.viewport,
            compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                None,
                CompileOptions {
                    selection_colors: Some(colors),
                    ..CompileOptions::default()
                },
            ),
        )
    }

    /// Compile attributed paint with a paired background and foreground for
    /// editable selection. The backend must support [ExtendedPaintOp::TextSelection].
    /// Ordinary compile methods keep their original selection paint.
    pub fn compile_attributed_with_selection_colors(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        colors: TextSelectionColors,
    ) -> (Self, Vec<NodeId>) {
        let mut owners = Vec::new();
        let ops = compile_into(
            dom,
            computed,
            focused,
            decorations,
            interaction,
            Some(&mut owners),
            CompileOptions {
                selection_colors: Some(colors),
                ..CompileOptions::default()
            },
        );
        (Self::new(computed.viewport, ops), owners)
    }

    /// Compile isolated opacity over nonempty, disjoint ranges of nodes in
    /// the final paint order. The ranges must be in order. Invalid ranges
    /// leave the entire frame ungrouped.
    #[doc(hidden)]
    pub fn compile_with_opacity_groups(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        selection_colors: Option<TextSelectionColors>,
        groups: &[(Range<usize>, f32)],
    ) -> Self {
        let groups: Vec<_> = groups
            .iter()
            .map(|(range, opacity)| (range.clone(), PaintGroupEffect::Opacity(*opacity)))
            .collect();
        Self::compile_with_paint_groups(
            dom,
            computed,
            focused,
            decorations,
            interaction,
            selection_colors,
            &groups,
        )
    }

    /// Compile isolated effects over disjoint, ordered ranges of painted
    /// nodes. A range must be nonempty and lie inside the final paint order.
    /// Invalid inputs leave the entire frame ungrouped.
    #[doc(hidden)]
    pub fn compile_with_paint_groups(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        selection_colors: Option<TextSelectionColors>,
        groups: &[(Range<usize>, PaintGroupEffect)],
    ) -> Self {
        let mut previous_end = 0;
        let valid = groups.iter().all(|(range, effect)| {
            let valid = range.start >= previous_end
                && range.start < range.end
                && range.end <= computed.paint_order.len()
                && effect.is_valid();
            previous_end = range.end;
            valid
        });
        let paint_groups = if valid { groups } else { &[] };
        Self::new(
            computed.viewport,
            compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                None,
                CompileOptions {
                    selection_colors,
                    paint_groups,
                    scrollbars: None,
                },
            ),
        )
    }

    /// Compile an extended display list with optional painted scrollbars,
    /// selection colors, and isolated paint groups.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn compile_with_paint_groups_and_scrollbars(
        dom: &MicroDom,
        computed: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        selection_colors: Option<TextSelectionColors>,
        groups: &[(Range<usize>, PaintGroupEffect)],
        scrollbars: &crate::ScrollbarPaint,
    ) -> Self {
        let mut previous_end = 0;
        let valid = groups.iter().all(|(range, effect)| {
            let valid = range.start >= previous_end
                && range.start < range.end
                && range.end <= computed.paint_order.len()
                && effect.is_valid();
            previous_end = range.end;
            valid
        });
        let paint_groups = if valid { groups } else { &[] };
        Self::new(
            computed.viewport,
            compile_into(
                dom,
                computed,
                focused,
                decorations,
                interaction,
                None,
                CompileOptions {
                    selection_colors,
                    paint_groups,
                    scrollbars: (!scrollbars.bars.is_empty()).then_some(scrollbars),
                },
            ),
        )
    }

    pub fn into_ops(self) -> Vec<ExtendedPaintOp> {
        self.ops
    }
}

#[derive(Default)]
struct CompileOptions<'a> {
    selection_colors: Option<TextSelectionColors>,
    paint_groups: &'a [(Range<usize>, PaintGroupEffect)],
    scrollbars: Option<&'a crate::ScrollbarPaint>,
}

fn scale_scrollbar_alpha(base: u8, alpha: u8) -> u8 {
    ((u16::from(base) * u16::from(alpha) + 127) / 255) as u8
}

fn node_depth(dom: &MicroDom, mut id: NodeId) -> usize {
    let mut depth = 0;
    while let Some(parent) = dom.get(id).ok().and_then(crate::Node::parent) {
        depth += 1;
        id = parent;
    }
    depth
}

/// Schedule each active scroller to paint right after its last non-fixed
/// descendant in `computed.paint_order` (`emit_at = last_index + 1`), ordered
/// innermost-first when multiple scrollers end at the same index.
fn scrollbar_schedule(
    dom: &MicroDom,
    computed: &ComputedDom,
    scrollbars: &crate::ScrollbarPaint,
) -> Vec<(usize, NodeId)> {
    let mut last_seen: BTreeMap<NodeId, usize> = BTreeMap::new();
    for (index, &id) in computed.paint_order.iter().enumerate() {
        let mut current = Some(id);
        while let Some(node_id) = current {
            if scrollbars.bars.contains_key(&node_id) {
                last_seen.insert(node_id, index);
            }
            let Ok(node) = dom.get(node_id) else {
                break;
            };
            if node.style().position == crate::Position::Fixed {
                break;
            }
            current = node.parent();
        }
    }
    let mut schedule: Vec<(usize, usize, NodeId)> = last_seen
        .into_iter()
        .map(|(id, last_index)| (last_index + 1, node_depth(dom, id), id))
        .collect();
    // Ascending emit index, then descending depth (inner scroller before outer).
    schedule.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
    schedule
        .into_iter()
        .map(|(emit_at, _, id)| (emit_at, id))
        .collect()
}

fn emit_scrollbar<Op: CompileOp>(
    ops: &mut Ops<'_, Op>,
    dom: &MicroDom,
    computed: &ComputedDom,
    scroller: NodeId,
    scrollbars: &crate::ScrollbarPaint,
) {
    let Some(entry) = scrollbars.bars.get(&scroller) else {
        return;
    };
    if entry.alpha == 0 {
        return;
    }
    let Some(layout) = crate::scrollbar_layout(dom, computed, scroller, scrollbars.metrics) else {
        return;
    };
    let Ok(node) = dom.get(scroller) else {
        return;
    };
    let g = &computed.nodes[scroller.index()];
    let clip = g.bounds.intersect(g.clip);
    if !has_area(clip) {
        return;
    }
    let fg = node.style().foreground;
    let track_alpha = scale_scrollbar_alpha(0x1F, entry.alpha);
    let thumb_base = match entry.thumb_state {
        crate::ScrollbarThumbState::Idle => 0x80,
        crate::ScrollbarThumbState::Hover => 0xB0,
        crate::ScrollbarThumbState::Drag => 0xCC,
    };
    let thumb_alpha = scale_scrollbar_alpha(thumb_base, entry.alpha);
    let radius = scrollbars.metrics.thickness / 2.;
    for bar in [layout.vertical, layout.horizontal].into_iter().flatten() {
        if track_alpha > 0 {
            ops.push(
                scroller,
                PaintOp::Quad {
                    rect: bar.track,
                    clip,
                    radius,
                    color: Color(fg.0, fg.1, fg.2, track_alpha),
                },
            );
        }
        if thumb_alpha > 0 {
            ops.push(
                scroller,
                PaintOp::Quad {
                    rect: bar.thumb,
                    clip,
                    radius,
                    color: Color(fg.0, fg.1, fg.2, thumb_alpha),
                },
            );
        }
    }
}

fn emit_boundary<Op: CompileOp>(ops: &mut Ops<'_, Op>, boundary: Boundary) {
    let op = if boundary.opens {
        Op::begin_scope(boundary.scope)
    } else {
        Op::end_scope(boundary.scope)
    };
    if let Some(op) = op {
        ops.push_owned(boundary.owner, op);
    }
}

fn is_display_none(dom: &MicroDom, id: NodeId) -> bool {
    let mut current = Some(id);
    while let Some(node_id) = current {
        let Ok(node) = dom.get(node_id) else {
            break;
        };
        if node.style().display == crate::Display::None {
            return true;
        }
        current = node.parent();
    }
    false
}

fn push_border_edges<Op: CompileOp>(
    ops: &mut Ops<'_, Op>,
    owner: NodeId,
    bounds: Rect,
    clip: Rect,
    edges: crate::Edges,
    color: Color,
) {
    let Rect {
        x,
        y,
        width: w,
        height: h,
    } = bounds;
    if w <= 0. || h <= 0. {
        return;
    }
    let top = edges.top.min(h);
    if top > 0. {
        ops.push(
            owner,
            PaintOp::Quad {
                rect: Rect::new(x, y, w, top),
                clip,
                radius: 0.,
                color,
            },
        );
    }
    let bottom = edges.bottom.min((h - top).max(0.));
    if bottom > 0. {
        ops.push(
            owner,
            PaintOp::Quad {
                rect: Rect::new(x, y + h - bottom, w, bottom),
                clip,
                radius: 0.,
                color,
            },
        );
    }
    let mid_y = y + top;
    let mid_h = (h - top - bottom).max(0.);
    if mid_h > 0. {
        let left = edges.left.min(w);
        if left > 0. {
            ops.push(
                owner,
                PaintOp::Quad {
                    rect: Rect::new(x, mid_y, left, mid_h),
                    clip,
                    radius: 0.,
                    color,
                },
            );
        }
        let right = edges.right.min((w - left).max(0.));
        if right > 0. {
            ops.push(
                owner,
                PaintOp::Quad {
                    rect: Rect::new(x + w - right, mid_y, right, mid_h),
                    clip,
                    radius: 0.,
                    color,
                },
            );
        }
    }
}

/// The one compile loop. `owners`, when present, gets the owner of each
/// op pushed.
fn compile_into<Op: CompileOp>(
    dom: &MicroDom,
    computed: &ComputedDom,
    focused: Option<NodeId>,
    decorations: &BTreeMap<NodeId, TextDecoration>,
    interaction: InteractionState,
    owners: Option<&mut Vec<NodeId>>,
    options: CompileOptions<'_>,
) -> Vec<Op> {
    let mut ops = Ops {
        ops: Vec::new(),
        owners,
    };
    let mut deferred: Option<(NodeId, FeedbackPaint)> = None;
    let boundaries = if Op::SCOPES {
        scopes::boundaries(dom, computed, options.paint_groups, focused, interaction)
    } else {
        Vec::new()
    };
    let mut pending = boundaries.into_iter().peekable();
    let scrollbar_events = options
        .scrollbars
        .map(|s| scrollbar_schedule(dom, computed, s))
        .unwrap_or_default();
    let mut pending_scrollbars = scrollbar_events.into_iter().peekable();
    for (index, id) in computed.paint_order.iter().enumerate() {
        while let Some(boundary) = pending.next_if(|boundary| {
            boundary.index == index
                && !boundary.opens
                && !matches!(boundary.scope, scopes::Scope::Effect(_))
        }) {
            emit_boundary(&mut ops, boundary);
        }
        if let Some(scrollbars) = options.scrollbars {
            while let Some((_, scroller)) =
                pending_scrollbars.next_if(|(emit_at, _)| *emit_at == index)
            {
                emit_scrollbar(&mut ops, dom, computed, scroller, scrollbars);
            }
        }
        while let Some(boundary) = pending.next_if(|boundary| boundary.index == index) {
            emit_boundary(&mut ops, boundary);
        }
        if is_display_none(dom, *id) {
            continue;
        }
        let n = dom.get(*id).expect("computed node belongs to DOM");
        let menu_corners = n.inactive_menu_paint_corners(dom, *id, focused, interaction.hovered);
        let focused = n.painted_focus(dom, focused);
        let interaction = n.painted_interaction(dom, interaction);
        let authored = &computed.nodes[id.index()];
        let presented;
        let g = if let Some(bounds) = n.presented_text_paint_bounds.as_deref().copied() {
            presented = crate::layout::ComputedNode {
                bounds,
                ..authored.clone()
            };
            &presented
        } else {
            authored
        };
        let s = n.style();
        let visible = has_area(g.bounds.intersect(g.clip));
        let corners = menu_corners
            .or_else(|| n.presented_interaction_corners(*id, focused, interaction))
            .or(s.corners);
        let outline = Outline::resolve(s.radius, corners, g.bounds);
        let (background, shadows) = n.presented_scroll_surface(dom).unwrap_or_else(|| {
            (
                s.background,
                n.presented_box_shadow_layers(*id, focused, interaction),
            )
        });
        for shadow in shadows {
            shadow.contours(
                g.bounds,
                corners.unwrap_or(Corners::all(s.radius)),
                g.clip,
                |rect, corners, color, stroke| {
                    let outline = Outline::from_corners(corners);
                    let op = match stroke {
                        Some(width) => outline.stroke(rect, g.clip, width, color),
                        None => outline.fill(rect, g.clip, color),
                    };
                    ops.push(*id, op);
                },
            );
        }
        if visible && background.3 > 0 {
            ops.push(*id, outline.fill(g.bounds, g.clip, background));
        }
        let foreground = n.presented_interaction_foreground(dom, focused, interaction);
        if let Some(path) = n
            .fill_contour
            .as_ref()
            .and_then(|fill| fill.resolve(g.bounds, g.clip, foreground))
        {
            ops.push_fill(*id, path);
        }
        if let Some(image) = n.raster.as_ref().filter(|_| visible) {
            Op::push_raster(
                image,
                g.bounds,
                g.clip,
                corners.unwrap_or(Corners::all(s.radius)),
                |op| {
                    ops.push_owned(*id, op);
                },
            );
        }
        if let Some(handle) = n
            .image_handle_id()
            .filter(|_| visible && has_area(g.bounds))
        {
            ops.push(
                *id,
                PaintOp::Image {
                    handle,
                    rect: g.bounds,
                    clip: g.clip,
                    radius: s.radius,
                },
            );
        }
        if let Some(grid) = n.cell_grid.as_deref().filter(|_| visible) {
            Op::push_cell_grid(grid, g.bounds, g.clip, |op| {
                ops.push_owned(*id, op);
            });
        }
        if let Some(spans) = n.spans().filter(|spans| visible && !spans.is_empty()) {
            let inset = s.padding;
            let text_rect = Rect::new(
                g.bounds.x + inset,
                g.bounds.y + inset,
                (g.bounds.width - inset * 2.).max(0.),
                (g.bounds.height - inset * 2.).max(0.),
            );
            Op::push_rich_text(
                RichTextPaint {
                    rect: text_rect,
                    clip: g.clip,
                    spans: spans.to_vec(),
                    style: s.text_style(),
                    default_color: foreground.unwrap_or(s.foreground),
                },
                |op| {
                    ops.push_owned(*id, op);
                },
            );
        }
        // A clipped checkpoint has no raster draw. It still fixes the order
        // between the owner, the remaining copy and the checkbox.
        if deferred
            .as_ref()
            .is_some_and(|(checkpoint, _)| checkpoint == id)
        {
            if let Some((_, feedback)) = deferred.take() {
                feedback.push(&mut ops);
            }
        }
        if !visible {
            continue;
        }
        if let Some(edges) = s.border_edges {
            if s.border_color.3 > 0 {
                let has_radius = corners.map_or(s.radius > 0., |c| c != Corners::ZERO);
                if let Some(width) = edges.uniform().filter(|w| *w > 0. && has_radius) {
                    ops.push(*id, outline.stroke(g.bounds, g.clip, width, s.border_color));
                } else {
                    push_border_edges(&mut ops, *id, g.bounds, g.clip, edges, s.border_color);
                }
            }
        } else if s.border_width > 0. && s.border_color.3 > 0 {
            ops.push(
                *id,
                outline.stroke(g.bounds, g.clip, s.border_width, s.border_color),
            );
        }
        let ripple = n
            .press_ripple
            .as_deref()
            .filter(|_| dom.press_ripple_paint_target(*id) == Some(*id))
            .or_else(|| {
                let parent = n.parent()?;
                let ripple = dom.get(parent).ok()?.press_ripple.as_deref()?;
                (dom.press_ripple_paint_target(parent) == Some(*id)).then_some(ripple)
            });
        let press_ink = n.resolved_press_state_layer_ink();
        let open_menu_press_layer = press_ink.3 > 0
            && (n.paints_open_menu_press_layer()
                || n.parent()
                    .and_then(|id| dom.get(id).ok())
                    .is_some_and(Node::paints_open_menu_press_layer));
        let active_wave = ripple.and_then(|ripple| {
            (Op::PRESS_RIPPLE && !n.is_disabled() && !open_menu_press_layer).then_some((
                ripple.presented?,
                ripple.after.as_deref(),
                ripple.after_group,
            ))
        });
        // Opt-in Group checkpoints also place static hover, focus and reduced-motion
        // feedback above the moving fill. Raster checkpoint behavior is unchanged.
        let group_checkpoint = ripple
            .filter(|r| r.after_group && deferred.is_none())
            .and_then(|r| {
                let limit = pending
                    .peek()
                    .map_or(computed.paint_order.len(), |boundary| boundary.index);
                raster_checkpoint(
                    dom,
                    *id,
                    r.after.as_deref()?,
                    &computed.paint_order[index + 1..limit],
                    true,
                )
            });
        let mut deferred_state = None;
        let [hover_alpha, focus_alpha, press_alpha] = n.resolved_state_layer_alphas();
        if (s.state_layer.3 > 0 || press_ink.3 > 0) && !n.is_disabled() {
            let parent_only = n.uses_parent_state_layer();
            let (mut ink, mut opacity, mut target) = if open_menu_press_layer {
                (press_ink, press_alpha, None)
            } else {
                let target = if parent_only { n.parent() } else { Some(*id) };
                (s.state_layer, 0, target)
            };
            while let Some(ancestor) = target {
                if interaction.pressed == Some(ancestor) {
                    // The held wave provides the pressed ink, including on
                    // its first transparent frame. Avoid doubling it with
                    // the hovered or focused fill during the same contact.
                    ink = press_ink;
                    opacity = if active_wave.is_some() {
                        0
                    } else {
                        press_alpha
                    };
                    break;
                }
                if focus_alpha > 0 && focused == Some(ancestor) {
                    opacity = focus_alpha;
                } else if opacity == 0 && interaction.hovered == Some(ancestor) {
                    opacity = hover_alpha;
                }
                if parent_only {
                    break;
                }
                target = dom.get(ancestor).ok().and_then(|n| n.parent());
            }
            if opacity > 0 && ink.3 > 0 {
                let state = outline.fill(g.bounds, g.clip, state_ink(ink, opacity));
                if group_checkpoint.is_some() {
                    deferred_state = Some(state);
                } else {
                    ops.push(*id, state);
                }
            }
        }
        let focus_color = n
            .focus_outline_color()
            .filter(|_| n.paints_focus_outline(dom, *id, focused));
        let focus = focus_color.map(|color| {
            let width = n.resolved_focus_outline_width();
            let radius = n.resolved_focus_outline_radius();
            let outline = radius.map_or(outline, |radius| {
                Outline::from_corners(Corners::all(radius).resolve(g.bounds.width, g.bounds.height))
            });
            FocusPaint {
                rect: g.bounds,
                clip: g.clip,
                color,
                stroke: (corners.is_some() || width.is_some() || radius.is_some())
                    .then_some((outline, width.unwrap_or(2.))),
            }
        });
        if let Some((wave, after, after_group)) = active_wave {
            let mut ink = state_ink(press_ink, press_alpha);
            ink.3 = (f32::from(ink.3) * wave.opacity).round() as u8;
            let wave = press_ripple::contour(
                wave,
                g.bounds,
                g.clip,
                corners.unwrap_or(Corners::all(s.radius)),
                ink,
            );
            let feedback = FeedbackPaint {
                owner: *id,
                wave,
                state: deferred_state,
                focus,
            };
            let checkpoint = after.filter(|_| deferred.is_none()).and_then(|name| {
                // Deferred feedback belongs in its owner's isolated range.
                // Do not move it across a later begin or end marker.
                let limit = pending
                    .peek()
                    .map_or(computed.paint_order.len(), |boundary| boundary.index);
                raster_checkpoint(
                    dom,
                    *id,
                    name,
                    &computed.paint_order[index + 1..limit],
                    after_group,
                )
            });
            if let Some(checkpoint) = checkpoint {
                deferred = Some((checkpoint, feedback));
            } else {
                feedback.push(&mut ops);
            }
        } else if let (Some(checkpoint), Some(state)) = (group_checkpoint, deferred_state) {
            deferred = Some((
                checkpoint,
                FeedbackPaint {
                    owner: *id,
                    wave: None,
                    state: Some(state),
                    focus,
                },
            ));
        } else if let Some(focus) = focus {
            focus.push(*id, &mut ops);
        }
        let placeholder = n.text_input_placeholder();
        let text_run = placeholder.map(|(text, ink, _)| (text, ink)).or_else(|| {
            n.text_value()
                .map(|text| (text, foreground.unwrap_or(s.foreground)))
        });
        if let Some((text, text_color)) = text_run {
            let padded = if s.padding_edges.is_none() && s.border_edges.is_none() {
                g.bounds.inset(s.padding)
            } else {
                let pad = s.effective_padding();
                let border = s.border_edges.unwrap_or(crate::Edges::ZERO);
                g.bounds.inset_edges(crate::Edges::new(
                    pad.left + border.left,
                    pad.top + border.top,
                    pad.right + border.right,
                    pad.bottom + border.bottom,
                ))
            };
            let mut rect = padded.inset_horizontal(n.presented_text_input_horizontal_inset);
            if let Some(viewport) = n.presented_text_input_viewport.as_deref().copied() {
                rect = padded.intersect(Rect::new(
                    padded.x + viewport.x,
                    padded.y + viewport.y,
                    viewport.width,
                    viewport.height,
                ));
            } else if let Some((offset, width)) = n.presented_text_input_horizontal_bounds {
                let offset = offset.min(padded.width);
                rect.x = padded.x + offset;
                rect.width = width.min(padded.width - offset);
            }
            let top_inset = n.presented_text_input_top_inset.min(rect.height);
            rect.y += top_inset;
            rect.height -= top_inset;
            let clip = g.clip.intersect(rect);
            let decoration = decorations.get(id);
            let editable = n.role() == Role::TextInput;
            let selection_colors = options.selection_colors.filter(|_| editable);
            if let (None, Some(d)) = (selection_colors, decoration) {
                for r in &d.selection {
                    ops.push(
                        *id,
                        PaintOp::Quad {
                            rect: *r,
                            clip,
                            radius: 0.,
                            color: Color(103, 80, 164, 80),
                        },
                    );
                }
            }
            let mut text_style = s.text_style();
            if placeholder.is_some() && n.uses_default_font_for_placeholder() {
                text_style.family = crate::FontFamily::Default;
            }
            let (scroll_x, scroll_y) = decoration.map(|d| d.scroll).unwrap_or_default();
            let scroll = if let Some((_, _, use_horizontal_offset)) = placeholder {
                // A cleared field can retain scroll from its previous value.
                // Retain positive scroll only when it was measured for the hint.
                let x = if use_horizontal_offset {
                    scroll_x
                } else {
                    scroll_x.min(0.)
                };
                (x, scroll_y.min(0.))
            } else {
                (scroll_x, scroll_y)
            };
            let run = if !text_style.is_legacy() {
                let (scroll, multiline) = if editable {
                    (scroll, decoration.is_some_and(|d| d.multiline))
                } else {
                    ((0., 0.), true)
                };
                PaintOp::StyledText {
                    rect,
                    clip,
                    text: text.to_owned(),
                    style: text_style,
                    color: text_color,
                    scroll,
                    multiline,
                    editable,
                }
            } else if editable {
                PaintOp::EditableText {
                    rect,
                    clip,
                    text: text.to_owned(),
                    font_size: s.font_size,
                    color: text_color,
                    scroll,
                    multiline: decoration.is_some_and(|d| d.multiline),
                }
            } else {
                PaintOp::Text {
                    rect,
                    clip,
                    text: text.to_owned(),
                    font_size: s.font_size,
                    color: foreground.unwrap_or(s.foreground),
                }
            };
            let alignment = if matches!(
                run,
                PaintOp::StyledText {
                    editable: true,
                    multiline: true,
                    ..
                }
            ) {
                n.presented_text_input_alignment
            } else {
                n.read_only_text_alignment()
            };
            let selection = selection_colors
                .zip(decoration)
                .and_then(|(colors, decoration)| {
                    let selected = text_selection::visible_selection(clip, &decoration.selection);
                    (!selected.is_empty()).then_some((colors, selected))
                });
            let run = match (alignment, selection) {
                (alignment, Some((colors, selected))) => {
                    Op::with_text_selection(run, colors, selected, alignment)
                }
                (Some(alignment), None) => Op::with_aligned_text(run, alignment),
                (None, None) => run.into(),
            };
            ops.push_owned(*id, run);
            if let Some(d) = decoration {
                for r in &d.underline {
                    let mut paint = |rect, color| {
                        ops.push(
                            *id,
                            PaintOp::Quad {
                                rect,
                                clip,
                                radius: 0.,
                                color,
                            },
                        );
                    };
                    if selection_colors.is_some_and(|colors| {
                        text_selection::split_selected_underline(
                            *r,
                            clip,
                            &d.selection,
                            |part, selected| {
                                paint(
                                    part,
                                    if selected {
                                        colors.foreground
                                    } else {
                                        s.foreground
                                    },
                                );
                            },
                        )
                    }) {
                        continue;
                    }
                    paint(*r, s.foreground);
                }
                if let Some(caret) = d.caret {
                    ops.push(
                        *id,
                        PaintOp::Quad {
                            rect: caret,
                            clip,
                            radius: 0.,
                            color: if !editable || selection_colors.is_some() {
                                s.foreground
                            } else {
                                n.resolved_text_input_caret_color()
                            },
                        },
                    );
                }
            }
        }
    }
    let end = computed.paint_order.len();
    while let Some(boundary) = pending.next_if(|boundary| {
        boundary.index == end
            && !boundary.opens
            && !matches!(boundary.scope, scopes::Scope::Effect(_))
    }) {
        emit_boundary(&mut ops, boundary);
    }
    if let Some(scrollbars) = options.scrollbars {
        for (_, scroller) in pending_scrollbars {
            emit_scrollbar(&mut ops, dom, computed, scroller, scrollbars);
        }
    }
    for boundary in pending {
        debug_assert_eq!(boundary.index, end);
        emit_boundary(&mut ops, boundary);
    }
    ops.ops
}
