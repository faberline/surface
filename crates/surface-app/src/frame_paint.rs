use crate::{controls::descendant, DisplayContrast, SubtreeTransformPainter};
use std::{collections::BTreeMap, ops::Range};
use surface::{
    ComputedDom, DisplayList, ExtendedDisplayList, InteractionState, MicroDom, NodeId,
    PaintGroupEffect, PaintTransform, Rect, ScrollbarPaint, TextDecoration, TextSelectionColors,
};

pub(crate) fn selection_colors(contrast: DisplayContrast) -> Option<TextSelectionColors> {
    let DisplayContrast::Forced(colors) = contrast else {
        return None;
    };
    Some(TextSelectionColors {
        background: colors.highlight.background,
        foreground: colors.highlight.foreground,
    })
}

pub(crate) fn group_effect(
    viewport: Rect,
    opacity: Option<f32>,
    transform: Option<PaintTransform>,
) -> Option<PaintGroupEffect> {
    let mut opacity = opacity
        .filter(|value| value.is_finite())
        .unwrap_or(1.)
        .clamp(0., 1.);
    if let Some(mut transform) = transform.filter(|value| value.is_valid()) {
        opacity *= transform.opacity;
        let neutral_geometry = transform.source == transform.destination
            && transform.radius == 0.
            && transform.source.intersect(viewport) == viewport
            && transform.clip.intersect(viewport) == viewport;
        if !neutral_geometry {
            transform.opacity = opacity;
            return Some(PaintGroupEffect::Transform(transform));
        }
    }
    (opacity < 1.).then_some(PaintGroupEffect::Opacity(opacity))
}

pub(crate) fn subtree_range(
    dom: &MicroDom,
    layout: &ComputedDom,
    root: NodeId,
) -> Option<Range<usize>> {
    let mut indexes = layout
        .paint_order
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(index, id)| descendant(dom, id, root).then_some(index));
    let start = indexes.next()?;
    let mut end = start + 1;
    for index in indexes {
        if index != end {
            return None;
        }
        end += 1;
    }
    Some(start..end)
}

pub(crate) fn extend_subtree_groups(
    dom: &MicroDom,
    layout: &ComputedDom,
    transforms: &[(NodeId, SubtreeTransformPainter)],
    groups: &mut Vec<(Range<usize>, PaintGroupEffect)>,
) {
    for (root, paint) in transforms {
        let bounds = layout
            .nodes
            .get(root.index())
            .map_or(layout.viewport, |node| node.bounds);
        let Some(effect) = group_effect(layout.viewport, None, paint(bounds)) else {
            continue;
        };
        let Some(range) = subtree_range(dom, layout, *root) else {
            continue;
        };
        let overlaps = groups
            .iter()
            .any(|(other, _)| range.start < other.end && other.start < range.end);
        if !overlaps {
            groups.push((range, effect));
        }
    }
    if !transforms.is_empty() {
        groups.sort_unstable_by_key(|(range, _)| range.start);
    }
}

/// Compile one completed runtime frame into the caller's display list format.
pub(crate) trait FramePaint {
    const PAINT_GROUPS: bool = false;

    #[allow(clippy::too_many_arguments)]
    fn compile(
        dom: &MicroDom,
        layout: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        selection: Option<TextSelectionColors>,
        paint_groups: &[(Range<usize>, PaintGroupEffect)],
        scrollbars: &ScrollbarPaint,
    ) -> Self;

    #[cfg(feature = "devtools")]
    fn len(&self) -> usize;
}

impl FramePaint for DisplayList {
    #[allow(clippy::too_many_arguments)]
    fn compile(
        dom: &MicroDom,
        layout: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        _selection: Option<TextSelectionColors>,
        _paint_groups: &[(Range<usize>, PaintGroupEffect)],
        scrollbars: &ScrollbarPaint,
    ) -> Self {
        Self::compile_with_scrollbars(dom, layout, focused, decorations, interaction, scrollbars)
    }

    #[cfg(feature = "devtools")]
    fn len(&self) -> usize {
        self.ops.len()
    }
}

impl FramePaint for ExtendedDisplayList {
    const PAINT_GROUPS: bool = true;

    #[allow(clippy::too_many_arguments)]
    fn compile(
        dom: &MicroDom,
        layout: &ComputedDom,
        focused: Option<NodeId>,
        decorations: &BTreeMap<NodeId, TextDecoration>,
        interaction: InteractionState,
        selection: Option<TextSelectionColors>,
        paint_groups: &[(Range<usize>, PaintGroupEffect)],
        scrollbars: &ScrollbarPaint,
    ) -> Self {
        if !paint_groups.is_empty() || !scrollbars.bars.is_empty() {
            return Self::compile_with_paint_groups_and_scrollbars(
                dom,
                layout,
                focused,
                decorations,
                interaction,
                selection,
                paint_groups,
                scrollbars,
            );
        }
        match selection {
            Some(colors) => Self::compile_with_selection_colors(
                dom,
                layout,
                focused,
                decorations,
                interaction,
                colors,
            ),
            None => Self::compile_with_interaction(dom, layout, focused, decorations, interaction),
        }
    }

    #[cfg(feature = "devtools")]
    fn len(&self) -> usize {
        self.ops().len()
    }
}

#[cfg(test)]
mod tests {
    use surface::{Node, Role};

    use super::*;

    #[test]
    fn subtree_transform_preserves_other_groups_and_requires_contiguous_paint() {
        let mut dom = MicroDom::new(Node::new(Role::Window, ""));
        let root = dom.root();
        let group = dom.append(root, Node::new(Role::Group, "")).unwrap();
        let child = dom.append(group, Node::new(Role::Text, "")).unwrap();
        let sibling = dom.append(root, Node::new(Role::Group, "")).unwrap();
        let viewport = Rect {
            x: 0.,
            y: 0.,
            width: 100.,
            height: 100.,
        };
        let mut layout = ComputedDom {
            viewport,
            nodes: Vec::new(),
            paint_order: vec![root, group, child, sibling],
        };
        let transform = PaintTransform {
            source: viewport,
            destination: Rect {
                x: 10.,
                y: 10.,
                width: 80.,
                height: 80.,
            },
            clip: viewport,
            radius: 0.,
            opacity: 0.5,
        };
        let transforms: Vec<(_, SubtreeTransformPainter)> =
            vec![(group, Box::new(move |_| Some(transform)))];
        let sibling_effect = (3..4, PaintGroupEffect::Opacity(0.25));
        let mut groups = vec![sibling_effect.clone()];
        extend_subtree_groups(&dom, &layout, &transforms, &mut groups);
        assert_eq!(
            groups,
            [
                (1..3, PaintGroupEffect::Transform(transform)),
                sibling_effect
            ]
        );

        let existing = (2..3, PaintGroupEffect::Opacity(0.25));
        let mut groups = vec![existing.clone()];
        extend_subtree_groups(&dom, &layout, &transforms, &mut groups);
        assert_eq!(groups, [existing]);

        layout.paint_order.swap(2, 3);
        let mut groups = Vec::new();
        extend_subtree_groups(&dom, &layout, &transforms, &mut groups);
        assert!(groups.is_empty());
    }
}
