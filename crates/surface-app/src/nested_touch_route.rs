//! Types for an opt-in nested vertical touch route.

use crate::{
    AppError, Application, NestedTouchBounds, NestedTouchMotion, NestedTouchOrder,
    NestedTouchResult, Runtime, VerticalScroll,
};
use std::rc::Rc;
use surface::{NodeId, Role};

/// Identity of one logical nested touch operation.
///
/// Retain this value across view rebuilds. Create a new session when another
/// operation reuses the same stable view IDs.
#[derive(Clone, Debug, Default)]
pub struct NestedTouchSession(Rc<()>);

impl NestedTouchSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl PartialEq for NestedTouchSession {
    fn eq(&self, other: &Self) -> bool {
        self.matches(other)
    }
}

impl Eq for NestedTouchSession {}

/// The sheet position and limits at the start of a contact, in logical pixels.
/// Larger positions represent a more expanded sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NestedSheetBounds {
    pub position: f32,
    pub min: f32,
    pub max: f32,
}

/// A preview or completion of one nested touch route.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum NestedSheetEvent {
    Preview { position: f32, velocity_y: f32 },
    End { position: f32, velocity_y: f32 },
    Cancel,
}

type Update<M> = dyn Fn(NestedSheetEvent, Option<VerticalScroll>, Option<&str>) -> M;

pub(crate) struct Binding<M> {
    pub(crate) session: NestedTouchSession,
    pub(crate) child: String,
    pub(crate) bounds: NestedSheetBounds,
    pub(crate) order: NestedTouchOrder,
    pub(crate) update: Rc<Update<M>>,
}

pub(crate) struct Route {
    owner: String,
    owner_role: Role,
    child: String,
    child_role: Role,
    hit: String,
    scope: Option<String>,
    session: NestedTouchSession,
    order: NestedTouchOrder,
    child_custom: bool,
    initial: f32,
    presented: f32,
    motion: NestedTouchMotion,
    claimed: bool,
    retired: bool,
}

impl Route {
    pub(crate) fn retired(&self) -> bool {
        self.retired
    }
}

impl<A: Application> Runtime<A> {
    pub(crate) fn nested_touch_at(&self, point: (f32, f32)) -> Option<Route> {
        if !self.pointer_geometry_current || self.has_pending_composition() {
            return None;
        }
        let layout = self.computed.as_ref()?;
        let raw_hit = self.raw_hit(point.0, point.1);
        if self.horizontal_pair_at(raw_hit, point.0, point.1).is_some()
            || self.drag_candidate(raw_hit, point.0, point.1).is_some()
            || self.outside_scope(point.0, point.1, raw_hit)
        {
            return None;
        }
        // A modal sheet can itself be focusable with tab_index(-1). Its
        // blank content then hits the sheet before the non-focusable child.
        // Refine only this owner's declared content, and respect the topmost
        // painted node so an unrelated overlay cannot be crossed.
        let refined = raw_hit.and_then(|owner| {
            let child = self
                .dom
                .by_id(&self.bindings.get(&owner)?.nested_touch.as_ref()?.child)?;
            let top = layout.paint_order.iter().rev().copied().find(|id| {
                self.in_scope(*id)
                    && self.dom.get(*id).is_ok_and(|node| !node.is_disabled())
                    && layout.nodes.get(id.index()).is_some_and(|geometry| {
                        geometry
                            .bounds
                            .intersect(geometry.clip)
                            .intersect(layout.viewport)
                            .contains(point.0, point.1)
                    })
            })?;
            (self.descendant(top, child) && self.descendant(child, owner)).then_some(top)
        });
        let hit = refined.or(raw_hit).or_else(|| {
            layout.paint_order.iter().rev().copied().find(|id| {
                self.in_scope(*id)
                    && self.dom.get(*id).is_ok_and(|node| !node.is_disabled())
                    && layout.nodes.get(id.index()).is_some_and(|geometry| {
                        geometry
                            .bounds
                            .intersect(geometry.clip)
                            .intersect(layout.viewport)
                            .contains(point.0, point.1)
                    })
            })
        })?;
        let hit = if raw_hit.is_none() || refined.is_some() {
            std::iter::successors(Some(hit), |id| self.dom.get(*id).ok()?.parent()).find(|id| {
                self.dom
                    .get(*id)
                    .is_ok_and(|node| node.stable_id().is_some())
            })?
        } else {
            hit
        };
        let hit = if raw_hit.is_none() {
            std::iter::successors(Some(hit), |id| self.dom.get(*id).ok()?.parent()).find(|id| {
                self.dom
                    .get(*id)
                    .is_ok_and(|node| node.stable_id().is_some())
            })?
        } else {
            hit
        };
        let hit_node = self.dom.get(hit).ok()?;
        if matches!(hit_node.role(), Role::TextInput | Role::Slider) {
            return None;
        }
        let hit_key = hit_node.stable_id()?.to_owned();
        let mut ancestor = Some(hit);
        while let Some(id) = ancestor {
            let node = self.dom.get(id).ok()?;
            let bindings = self.bindings.get(&id)?;
            // Leave horizontal touch competition to the existing route.
            if bindings.horizontal_touch_scroll {
                return None;
            }
            if let Some(binding) = &bindings.nested_touch {
                let child = self.dom.by_id(&binding.child)?;
                let child_node = self.dom.get(child).ok()?;
                if node.is_disabled()
                    || child_node.is_disabled()
                    || !self.in_scope(id)
                    || !self.in_scope(child)
                    || !self.descendant(hit, child)
                    || !self.descendant(child, id)
                    || child == id
                    || !self.scroll_region_at(layout, child, point)
                    || (binding.order != NestedTouchOrder::SheetFirst
                        && self.has_vertical_scroll_owner(child))
                {
                    return None;
                }
                let metrics = self.scroll_metrics(&binding.child)?;
                let initial = child_node.style().scroll_y;
                let motion = NestedTouchMotion::new_with_order(
                    NestedTouchBounds {
                        scroll: initial,
                        scroll_max: (metrics.content.1 - metrics.viewport.1).max(0.),
                        sheet: binding.bounds.position,
                        sheet_min: binding.bounds.min,
                        sheet_max: binding.bounds.max,
                    },
                    self.input_time_ms(),
                    binding.order,
                )?;
                let route = Route {
                    owner: node.stable_id()?.to_owned(),
                    owner_role: node.role(),
                    child: binding.child.clone(),
                    child_role: child_node.role(),
                    hit: hit_key,
                    scope: self.drag_scope().map(str::to_owned),
                    session: binding.session.clone(),
                    order: binding.order,
                    child_custom: self.has_vertical_scroll_owner(child),
                    initial,
                    presented: initial,
                    motion,
                    claimed: false,
                    retired: false,
                };
                return self.nested_valid(&route).then_some(route);
            }
            ancestor = node.parent();
        }
        None
    }

    fn nested_binding<'a>(&'a self, route: &Route) -> Option<(NodeId, &'a Binding<A::Message>)> {
        let owner = self.dom.by_id(&route.owner)?;
        let child = self.dom.by_id(&route.child)?;
        let hit = self.dom.by_id(&route.hit)?;
        let owner_node = self.dom.get(owner).ok()?;
        let child_node = self.dom.get(child).ok()?;
        let binding = self.bindings.get(&owner)?.nested_touch.as_ref()?;
        if owner_node.role() != route.owner_role
            || child_node.role() != route.child_role
            || owner_node.is_disabled()
            || child_node.is_disabled()
            || !child_node.style().clip
            || !self.in_scope(owner)
            || !self.in_scope(child)
            || self.drag_scope() != route.scope.as_deref()
            || binding.child != route.child
            || binding.session != route.session
            || binding.order != route.order
            || (route.order == NestedTouchOrder::SheetFirst
                && self.has_vertical_scroll_owner(child) != route.child_custom)
            || !self.descendant(hit, child)
            || !self.descendant(child, owner)
            || child == owner
            || (binding.order != NestedTouchOrder::SheetFirst
                && self.has_vertical_scroll_owner(child))
        {
            return None;
        }
        // Acquisition gives these competitors priority. A rebuilt route must
        // not retain a contact after one is inserted on the same path.
        let mut cursor = Some(hit);
        while let Some(id) = cursor {
            let current = self.bindings.get(&id)?;
            if current.horizontal_touch_scroll || !current.drag_bindings.is_empty() {
                return None;
            }
            if id == owner {
                break;
            }
            cursor = self.dom.get(id).ok()?.parent();
        }
        let mut parent = Some(hit);
        while let Some(id) = parent {
            if id == child {
                break;
            }
            if self.has_vertical_scroll_owner(id) || self.bindings.get(&id)?.nested_touch.is_some()
            {
                return None;
            }
            parent = self.dom.get(id).ok()?.parent();
        }
        let mut parent = self.dom.get(child).ok()?.parent();
        while let Some(id) = parent {
            if id == owner {
                break;
            }
            let node = self.dom.get(id).ok()?;
            if node.style().clip
                || self.has_vertical_scroll_owner(id)
                || self.bindings.get(&id)?.nested_touch.is_some()
            {
                return None;
            }
            parent = node.parent();
        }
        Some((child, binding))
    }

    pub(crate) fn nested_valid(&self, route: &Route) -> bool {
        self.nested_binding(route).is_some()
    }

    // Adopt only the ordinary layout clamp of this contact's last offset.
    // Requests, stick-to-bottom and intervening writers stay external.
    pub(crate) fn nested_layout_clamp(
        &mut self,
        child: &str,
        previous: f32,
        applied: f32,
        max: f32,
    ) {
        let matching = self
            .touch
            .as_ref()
            .and_then(|touch| touch.nested.as_ref())
            .is_some_and(|route| {
                route.child == child && route.presented == previous && self.nested_valid(route)
            });
        if matching {
            if let Some(route) = self.touch.as_mut().and_then(|touch| touch.nested.as_mut()) {
                route.presented = applied;
                route.motion.set_scroll_max(max);
            }
        }
    }

    pub(crate) fn reconcile_nested_touch(&mut self) -> Result<(), AppError> {
        let invalid = self
            .touch
            .as_ref()
            .and_then(|touch| touch.nested.as_ref())
            .is_some_and(|route| !self.nested_valid(route));
        if invalid {
            let route = if let Some(touch) = self.touch.as_mut() {
                touch.suppress_activation = true;
                touch.nested.take()
            } else {
                None
            };
            self.clear_modal_pointer();
            self.cancel_press_ripple();
            if let Some(route) = route {
                let message = self.cancel_nested_route(route)?;
                self.message(message)?;
            }
        }
        Ok(())
    }

    pub(crate) fn advance_nested(
        &mut self,
        route: &mut Route,
        delta: (f32, f32),
        release: bool,
    ) -> Result<(bool, Option<A::Message>), AppError> {
        if !self.nested_valid(route) {
            route.retired = true;
            self.clear_modal_pointer();
            return Ok((true, None));
        }
        if route.order == NestedTouchOrder::SheetFirst {
            if let Some(metrics) = self.scroll_metrics(&route.child) {
                route
                    .motion
                    .set_scroll_max((metrics.content.1 - metrics.viewport.1).max(0.));
            }
        }
        let result = route
            .motion
            .update(delta.0, delta.1, self.input_time_ms(), release);
        let (position, event) = match result {
            NestedTouchResult::Pending => return Ok((false, None)),
            NestedTouchResult::Retired => {
                route.retired = true;
                self.clear_modal_pointer();
                self.cancel_press_ripple();
                return Ok((true, None));
            }
            NestedTouchResult::Preview(p) => (
                p,
                NestedSheetEvent::Preview {
                    position: p.sheet,
                    velocity_y: p.velocity_y,
                },
            ),
            NestedTouchResult::End(p) => (
                p,
                NestedSheetEvent::End {
                    position: p.sheet,
                    velocity_y: p.velocity_y,
                },
            ),
            NestedTouchResult::Cancel(_) => return Ok((true, None)),
        };
        let (child, binding) = self.nested_binding(route).expect("validated route");
        let update = binding.update.clone();
        let style = self.dom.get(child)?.style();
        if style.scroll_y != route.presented {
            route.retired = true;
            self.clear_modal_pointer();
            return Ok((
                true,
                route
                    .claimed
                    .then(|| update(NestedSheetEvent::Cancel, None, self.focused())),
            ));
        }
        let scroll = VerticalScroll {
            delta: position.scroll - style.scroll_y,
            offset: style.scroll_y,
            max_offset: route.motion.scroll_max(),
        };
        let x = style.scroll_x;
        self.save_scroll_offsets(child, (x, position.scroll))?;
        route.presented = position.scroll;
        route.claimed = true;
        route.retired = release;
        self.clear_modal_pointer();
        self.cancel_press_ripple();
        self.computed = None;
        self.ime_area = None;
        Ok((true, Some(update(event, Some(scroll), self.focused()))))
    }

    pub(crate) fn cancel_nested_route(
        &mut self,
        route: Route,
    ) -> Result<Option<A::Message>, AppError> {
        if !route.claimed {
            return Ok(None);
        }
        let Some(owner) = self.dom.by_id(&route.owner) else {
            return Ok(None);
        };
        if self.dom.get(owner)?.role() != route.owner_role {
            return Ok(None);
        }
        let Some(binding) = self
            .bindings
            .get(&owner)
            .and_then(|binding| binding.nested_touch.as_ref())
        else {
            return Ok(None);
        };
        if binding.session != route.session
            || binding.child != route.child
            || binding.order != route.order
        {
            return Ok(None);
        }
        let update = binding.update.clone();
        if let Some(child) = self.dom.by_id(&route.child) {
            let node = self.dom.get(child)?;
            if node.role() == route.child_role
                && node.style().clip
                && self.descendant(child, owner)
                && node.style().scroll_y == route.presented
            {
                let x = node.style().scroll_x;
                self.save_scroll_offsets(child, (x, route.initial))?;
                self.computed = None;
                self.ime_area = None;
            }
        }
        Ok(Some(update(NestedSheetEvent::Cancel, None, self.focused())))
    }
}

#[cfg(test)]
mod tests {
    use super::NestedTouchSession;

    #[test]
    fn session_clones_match_but_replacements_do_not() {
        let first = NestedTouchSession::new();
        assert_eq!(first, first.clone());
        assert_ne!(first, NestedTouchSession::new());
    }
}
