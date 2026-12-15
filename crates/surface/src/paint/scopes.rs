use std::ops::Range;

use crate::{
    shadow::has_area, ComputedDom, Corners, EdgeFade, InteractionState, MicroDom, NodeId, Position,
    Rect,
};

use super::PaintGroupEffect;

#[derive(Clone, Copy)]
pub(super) enum Scope {
    Effect(PaintGroupEffect),
    Rounded {
        rect: Rect,
        clip: Rect,
        radius: f32,
    },
    EdgeFade {
        rect: Rect,
        clip: Rect,
        fade: EdgeFade,
    },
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
    focused: Option<NodeId>,
    interaction: InteractionState,
) -> Vec<Boundary> {
    let mut spans = rounded_spans(dom, computed, focused, interaction);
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

fn rounded_spans(
    dom: &MicroDom,
    computed: &ComputedDom,
    focused: Option<NodeId>,
    interaction: InteractionState,
) -> Vec<Span> {
    if !dom.iter().any(|(_, node)| {
        node.rounded_paint_radius().is_some()
            || node.rounded_paint_corners().is_some()
            || node.rounded_descendant_paint().is_some()
            || node.clips_descendants_to_presented_corners()
            || (node.style().clip && node.edge_fade_value().is_some())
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
            if child.is_some() && n.clips_descendants_to_presented_corners() {
                let geometry = &computed.nodes[owner.index()];
                let style = n.style();
                let menu_corners =
                    n.inactive_menu_paint_corners(dom, owner, focused, interaction.hovered);
                let focused = n.painted_focus(dom, focused);
                let corners = menu_corners
                    .or_else(|| n.presented_interaction_corners(owner, focused, interaction))
                    .or(style.corners)
                    .unwrap_or(Corners::all(style.radius));
                for scope in corner_scopes(geometry.bounds, geometry.clip, corners) {
                    path.push((owner, scope));
                }
            }
            if let Some(corners) = n.rounded_paint_corners() {
                let geometry = &computed.nodes[owner.index()];
                for scope in corner_scopes(geometry.bounds, geometry.clip, corners) {
                    path.push((owner, scope));
                }
            }
            if child.is_some() && n.style().clip {
                if let Some(fade) = n.edge_fade_value() {
                    let geometry = &computed.nodes[owner.index()];
                    let mut rect = geometry.bounds;
                    let mut clip = geometry.clip.intersect(rect);
                    if !has_area(rect) {
                        rect = Rect::new(0., 0., 1., 1.);
                        clip = Rect::default();
                    }
                    path.push((owner, Scope::EdgeFade { rect, clip, fade }));
                }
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
            .take_while(|(span, (owner, scope))| {
                span.owner == *owner && same_rounded(span.scope, *scope)
            })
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

// Intersect four rounded rectangles. Each extends past the three corners it
// must not affect. The clip keeps all scopes inside the original bounds.
fn corner_scopes(bounds: Rect, inherited: Rect, corners: Corners) -> Vec<Scope> {
    if !has_area(bounds) {
        return vec![Scope::Rounded {
            rect: Rect::new(0., 0., 1., 1.),
            clip: Rect::default(),
            radius: 0.,
        }];
    }
    let corners = corners.resolve(bounds.width, bounds.height);
    let clip = inherited.intersect(bounds);
    if let Some(radius) = corners.uniform() {
        return vec![Scope::Rounded {
            rect: bounds,
            clip,
            radius,
        }];
    }
    let mut scopes = Vec::new();
    for (index, radius) in [
        corners.top_left,
        corners.top_right,
        corners.bottom_right,
        corners.bottom_left,
    ]
    .into_iter()
    .enumerate()
    {
        if radius == 0. {
            continue;
        }
        let left = matches!(index, 1 | 2);
        let top = matches!(index, 2 | 3);
        let rect = Rect::new(
            bounds.x - if left { radius } else { 0. },
            bounds.y - if top { radius } else { 0. },
            bounds.width + radius,
            bounds.height + radius,
        );
        scopes.push(Scope::Rounded { rect, clip, radius });
    }
    scopes
}

fn same_rounded(a: Scope, b: Scope) -> bool {
    match (a, b) {
        (
            Scope::Rounded {
                rect: a,
                clip: b,
                radius: c,
            },
            Scope::Rounded {
                rect: x,
                clip: y,
                radius: z,
            },
        ) => a == x && b == y && c == z,
        (
            Scope::EdgeFade {
                rect: a,
                clip: b,
                fade: c,
            },
            Scope::EdgeFade {
                rect: x,
                clip: y,
                fade: z,
            },
        ) => a == x && b == y && c == z,
        _ => false,
    }
}

#[cfg(test)]
mod corner_tests {
    use super::*;

    fn covered(scopes: &[Scope], x: f32, y: f32) -> bool {
        scopes.iter().all(|scope| {
            let Scope::Rounded { rect, clip, radius } = *scope else {
                panic!("rounded scope")
            };
            if !clip.contains(x, y) || !rect.contains(x, y) {
                return false;
            }
            let cx = x.clamp(rect.x + radius, rect.x + rect.width - radius);
            let cy = y.clamp(rect.y + radius, rect.y + rect.height - radius);
            (x - cx).powi(2) + (y - cy).powi(2) <= radius.powi(2)
        })
    }

    #[test]
    fn per_corner_intersection_matches_each_independent_corner() {
        let bounds = Rect::new(10., 20., 80., 48.);
        let inherited = Rect::new(0., 0., 200., 200.);
        for corners in [
            Corners::new(16., 0., 0., 16.),
            Corners::new(0., 16., 16., 0.),
            Corners::new(4., 8., 12., 16.),
            Corners::all(16.),
            Corners::ZERO,
        ] {
            let scopes = corner_scopes(bounds, inherited, corners);
            assert_eq!(
                scopes.len(),
                if corners.is_uniform() {
                    1
                } else {
                    [
                        corners.top_left,
                        corners.top_right,
                        corners.bottom_right,
                        corners.bottom_left,
                    ]
                    .iter()
                    .filter(|r| **r > 0.)
                    .count()
                }
            );
            for yi in 0..96 {
                for xi in 0..160 {
                    let x = bounds.x + (xi as f32 + 0.37) / 2.;
                    let y = bounds.y + (yi as f32 + 0.21) / 2.;
                    let r = if x < bounds.x + 40. {
                        if y < bounds.y + 24. {
                            corners.top_left
                        } else {
                            corners.bottom_left
                        }
                    } else if y < bounds.y + 24. {
                        corners.top_right
                    } else {
                        corners.bottom_right
                    };
                    let cx = if x < bounds.x + 40. {
                        (bounds.x + r).max(x)
                    } else {
                        (bounds.x + bounds.width - r).min(x)
                    };
                    let cy = if y < bounds.y + 24. {
                        (bounds.y + r).max(y)
                    } else {
                        (bounds.y + bounds.height - r).min(y)
                    };
                    let expected = (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
                    assert_eq!(covered(&scopes, x, y), expected, "{corners:?} at {x},{y}");
                }
            }
        }
    }
}
