use std::ops::Range;

use crate::{shadow::has_area, ComputedDom, MicroDom, NodeId, Position, Rect};

use super::PaintGroupEffect;

#[derive(Clone, Copy)]
pub(super) enum Scope {
    Effect(PaintGroupEffect),
    Rounded { rect: Rect, clip: Rect, radius: f32 },
}

#[derive(Clone, Copy)]
pub(super) struct Boundary {
    pub index: usize,
    pub owner: NodeId,
    pub scope: Scope,
    pub opens: bool,
}

struct Span {
    range: Range<usize>,
    owner: NodeId,
    scope: Scope,
    // When separate paint layers split two ancestors at the same position,
    // their DOM depth preserves outer-to-inner order.
    depth: usize,
}

pub(super) fn boundaries(
    dom: &MicroDom,
    computed: &ComputedDom,
    groups: &[(Range<usize>, PaintGroupEffect)],
) -> Vec<Boundary> {
    let mut spans = rounded_spans(dom, computed);
    spans.extend(groups.iter().map(|(range, effect)| Span {
        owner: computed.paint_order[range.start],
        scope: Scope::Effect(*effect),
        depth: 0,
        range: range.clone(),
    }));
    let mut edge_points = Vec::with_capacity(spans.len() * 2);
    for (slot, span) in spans.iter().enumerate() {
        edge_points.extend([
            (span.range.start, true, slot),
            (span.range.end, false, slot),
        ]);
    }
    edge_points.sort_unstable();
    let mut active = Vec::<usize>::new();
    let mut stack = Vec::<usize>::new();
    let mut result = Vec::new();
    for events in edge_points.chunk_by(|a, b| a.0 == b.0) {
        let index = events[0].0;
        for &(_, opens, slot) in events {
            if opens {
                active.push(slot);
            } else {
                active.retain(|&other| other != slot);
            }
        }
        active.sort_by_key(|&slot| spans[slot].depth);
        if let Some(effect) = active
            .iter()
            .position(|&slot| matches!(spans[slot].scope, Scope::Effect(_)))
        {
            let effect_slot = active.remove(effect);
            let effect_range = &spans[effect_slot].range;
            // Keep an old isolated effect whole. A surrounding clip owns
            // its output; a clip covering only part of it stays inside it.
            let outer = active
                .iter()
                .take_while(|&&slot| {
                    let range = &spans[slot].range;
                    range.start <= effect_range.start && effect_range.end <= range.end
                })
                .count();
            active.insert(outer, effect_slot);
        }
        let prefix = stack
            .iter()
            .zip(&active)
            .take_while(|(left, right)| left == right)
            .count();
        for (&slot, opens) in stack[prefix..]
            .iter()
            .rev()
            .map(|slot| (slot, false))
            .chain(active[prefix..].iter().map(|slot| (slot, true)))
        {
            let span = &spans[slot];
            result.push(Boundary {
                index,
                owner: span.owner,
                scope: span.scope,
                opens,
            });
        }
        stack.clone_from(&active);
    }
    result
}

fn rounded_spans(dom: &MicroDom, computed: &ComputedDom) -> Vec<Span> {
    if !dom.iter().any(|(_, node)| {
        node.rounded_paint_radius().is_some() || node.rounded_descendant_paint().is_some()
    }) {
        return Vec::new();
    }
    let mut path = Vec::new();
    let mut active: Vec<Span> = Vec::new();
    let mut result = Vec::new();
    for (index, &id) in computed.paint_order.iter().enumerate() {
        path.clear();
        let mut node = Some(id);
        let mut child = None;
        while let Some(owner) = node {
            let n = dom.get(owner).expect("paint owner belongs to DOM");
            let mut add_scope = |radius| {
                let geometry = &computed.nodes[owner.index()];
                let mut rect = geometry.bounds;
                let mut clip = geometry.clip;
                if !has_area(rect) {
                    rect = Rect::new(0., 0., 1., 1.);
                    clip = Rect::default();
                }
                path.push((owner, Scope::Rounded { rect, clip, radius }));
            };
            if let (Some(child), Some((radius, except))) = (child, n.rounded_descendant_paint()) {
                let child_node = dom.get(child).expect("paint child belongs to DOM");
                if except.is_none() || child_node.stable_id() != except {
                    add_scope(radius);
                }
            }
            if let Some(radius) = n.rounded_paint_radius() {
                add_scope(radius);
            }
            child = Some(owner);
            node = if n.style().position == Position::Fixed {
                None
            } else {
                n.parent()
            };
        }
        path.reverse();
        let prefix = active
            .iter()
            .zip(&path)
            .take_while(|(span, (owner, _))| span.owner == *owner)
            .count();
        close(&mut result, &mut active, prefix, index);
        active.extend(
            path[prefix..]
                .iter()
                .enumerate()
                .map(|(depth, &(owner, scope))| Span {
                    owner,
                    scope,
                    depth: depth + prefix,
                    range: index..index,
                }),
        );
    }
    close(&mut result, &mut active, 0, computed.paint_order.len());
    result
}

fn close(result: &mut Vec<Span>, active: &mut Vec<Span>, prefix: usize, end: usize) {
    result.extend(active.drain(prefix..).map(|mut span| {
        span.range.end = end;
        span
    }));
}
