use crate::{
    drag_motion::{Velocity, SLOP},
    AppError, Application, Runtime,
};
use std::rc::Rc;
use surface::{ComputedDom, MicroDom, NodeId, Rect, Role};

/// A horizontal gesture in logical pixels. Positive displacement and velocity
/// point toward the physical right. Velocity is in logical pixels per second.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum HorizontalDrag {
    Move { delta_x: f32 },
    End { delta_x: f32, velocity_x: f32 },
    Cancel,
}

/// Identity of one logical drag binding. Keep it across preview rebuilds.
/// Use a new session when a different operation reuses the same stable ID.
#[derive(Clone, Debug, Default)]
pub struct HorizontalDragSession(Rc<()>);

impl HorizontalDragSession {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PartialEq for HorizontalDragSession {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for HorizontalDragSession {}

/// A vertical gesture in logical pixels. Positive displacement and velocity
/// point down. Velocity is in logical pixels per second.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum VerticalDrag {
    Move { delta_y: f32 },
    End { delta_y: f32, velocity_y: f32 },
    Cancel,
}

/// Identity of one logical drag binding. Keep it across preview rebuilds.
/// Use a new session when a different operation reuses the same stable ID.
#[derive(Clone, Debug, Default)]
pub struct VerticalDragSession(Rc<()>);

impl VerticalDragSession {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PartialEq for VerticalDragSession {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for VerticalDragSession {}

/// A coordinate tap or drag in logical window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum PointDrag {
    /// Release within the drag threshold over the same visible owner.
    Tap {
        origin: (f32, f32),
        position: (f32, f32),
    },
    /// Move after the contact crosses the drag threshold.
    Move {
        origin: (f32, f32),
        position: (f32, f32),
    },
    /// Release after the contact crosses the drag threshold.
    End {
        origin: (f32, f32),
        position: (f32, f32),
    },
    /// A claimed gesture ended without a release.
    Cancel,
}

/// Identity of one logical point binding. Retain it across preview rebuilds.
#[derive(Clone, Debug, Default)]
pub struct PointDragSession(Rc<()>);

impl PointDragSession {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PartialEq for PointDragSession {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for PointDragSession {}

/// The bounds and ancestor clip of a measured node in the last rendered frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointDragTarget {
    pub bounds: Rect,
    pub clip: Rect,
}

/// A small snapshot for hit and drop rules during an opted-in point drag.
/// Bounds use logical window coordinates. Missing IDs stay in request order.
pub struct PointDragLayout {
    pub viewport: Rect,
    ids: Rc<[String]>,
    targets: Vec<Option<PointDragTarget>>,
}

impl PointDragLayout {
    pub fn targets(&self) -> impl Iterator<Item = (&str, Option<PointDragTarget>)> + '_ {
        self.ids
            .iter()
            .map(String::as_str)
            .zip(self.targets.iter().copied())
    }

    fn capture(ids: Rc<[String]>, dom: &MicroDom, layout: &ComputedDom) -> Self {
        let targets = ids
            .iter()
            .map(|key| {
                let geometry = layout.nodes.get(dom.by_id(key)?.index())?;
                Some(PointDragTarget {
                    bounds: geometry.bounds,
                    clip: geometry.clip,
                })
            })
            .collect();
        Self {
            viewport: layout.viewport,
            ids,
            targets,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    const ALL: [Self; 2] = [Self::Horizontal, Self::Vertical];

    pub(crate) fn component(self, x: f32, y: f32) -> f32 {
        match self {
            Self::Horizontal => x,
            Self::Vertical => y,
        }
    }

    pub(crate) fn dominant(dx: f32, dy: f32) -> Option<Self> {
        if dx.abs() > dy.abs() {
            Some(Self::Horizontal)
        } else if dy.abs() > dx.abs() {
            Some(Self::Vertical)
        } else {
            None
        }
    }
}

enum Drag {
    Move { delta: f32 },
    End { delta: f32, velocity: f32 },
    Cancel,
}

struct Binding<M> {
    session: Rc<()>,
    update: Rc<dyn Fn(Drag, Rect) -> M>,
}

type PointUpdate<M> = Rc<dyn Fn(PointDrag, Rect, Option<&PointDragLayout>) -> Option<M>>;

struct PointBinding<M> {
    session: PointDragSession,
    update: PointUpdate<M>,
    measure: Option<Rc<[String]>>,
}

pub(crate) struct Bindings<M> {
    axes: [Option<Binding<M>>; 2],
    point: Option<PointBinding<M>>,
}

impl<M> Default for Bindings<M> {
    fn default() -> Self {
        Self {
            axes: [None, None],
            point: None,
        }
    }
}

impl<M> Bindings<M> {
    pub(crate) fn set_horizontal(
        &mut self,
        session: HorizontalDragSession,
        update: impl Fn(HorizontalDrag, Rect) -> M + 'static,
    ) {
        self.axes[Axis::Horizontal as usize] = Some(Binding {
            session: session.0,
            update: Rc::new(move |drag, bounds| {
                let event = match drag {
                    Drag::Move { delta } => HorizontalDrag::Move { delta_x: delta },
                    Drag::End { delta, velocity } => HorizontalDrag::End {
                        delta_x: delta,
                        velocity_x: velocity,
                    },
                    Drag::Cancel => HorizontalDrag::Cancel,
                };
                update(event, bounds)
            }),
        });
    }

    pub(crate) fn set_vertical(
        &mut self,
        session: VerticalDragSession,
        update: impl Fn(VerticalDrag, Rect) -> M + 'static,
    ) {
        self.axes[Axis::Vertical as usize] = Some(Binding {
            session: session.0,
            update: Rc::new(move |drag, bounds| {
                let event = match drag {
                    Drag::Move { delta } => VerticalDrag::Move { delta_y: delta },
                    Drag::End { delta, velocity } => VerticalDrag::End {
                        delta_y: delta,
                        velocity_y: velocity,
                    },
                    Drag::Cancel => VerticalDrag::Cancel,
                };
                update(event, bounds)
            }),
        });
    }

    pub(crate) fn set_point(
        &mut self,
        session: PointDragSession,
        measure: Option<Rc<[String]>>,
        update: impl Fn(PointDrag, Rect, Option<&PointDragLayout>) -> Option<M> + 'static,
    ) {
        self.point = Some(PointBinding {
            session,
            update: Rc::new(update),
            measure,
        });
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.point.is_none() && self.axes.iter().all(Option::is_none)
    }

    pub(crate) fn only_horizontal_session(&self, session: &HorizontalDragSession) -> bool {
        self.point.is_none()
            && self.axes[Axis::Vertical as usize].is_none()
            && self.axes[Axis::Horizontal as usize]
                .as_ref()
                .is_some_and(|binding| Rc::ptr_eq(&binding.session, &session.0))
    }

    fn get(&self, axis: Axis) -> Option<&Binding<M>> {
        self.axes[axis as usize].as_ref()
    }
}

struct AxisMotion {
    session: Rc<()>,
    velocity: Velocity,
}

struct MeasuredPoint<M> {
    update: PointUpdate<M>,
    layout: PointDragLayout,
}

struct PointMotion<M> {
    session: PointDragSession,
    claimed: bool,
    measured: Option<MeasuredPoint<M>>,
}

pub(crate) struct Tracking<M> {
    id: String,
    role: Role,
    scope: Option<String>,
    start: (f32, f32),
    bounds: Rect,
    motion: [Option<AxisMotion>; 2],
    claimed: Option<Axis>,
    point: Option<PointMotion<M>>,
}

impl<M> Tracking<M> {
    fn point_message(&self, binding: &PointBinding<M>, event: PointDrag) -> Option<M> {
        let point = self.point.as_ref()?;
        if let Some(measured) = &point.measured {
            (measured.update)(event, self.bounds, Some(&measured.layout))
        } else {
            (binding.update)(event, self.bounds, None)
        }
    }
}

impl<A: Application> Runtime<A> {
    pub(crate) fn in_drag_scope(&self, id: NodeId) -> bool {
        self.dom.get(id).is_ok_and(|node| !node.is_disabled())
            && (self.in_scope(id)
                || (self.has_interaction_binding(id)
                    && self
                        .active_scope_root()
                        .is_some_and(|root| self.modal_layers.contains(&(Some(id), root)))))
    }

    pub(crate) fn drag_candidate(&self, hit: Option<NodeId>, x: f32, y: f32) -> Option<NodeId> {
        if !self.pointer_geometry_current || !x.is_finite() || !y.is_finite() {
            return None;
        }
        // Text and sliders retain their existing pointer interactions.
        if hit.is_some_and(|id| {
            self.dom
                .get(id)
                .is_ok_and(|node| matches!(node.role(), Role::TextInput | Role::Slider))
        }) {
            return None;
        }
        let layout = self.computed.as_ref()?;
        let contains = |id: NodeId| {
            self.bindings
                .get(&id)
                .is_some_and(|binding| !binding.drag_bindings.is_empty())
                && self.in_drag_scope(id)
                && layout.nodes.get(id.index()).is_some_and(|geometry| {
                    let visible = geometry
                        .bounds
                        .intersect(geometry.clip)
                        .intersect(layout.viewport);
                    visible.width > 0. && visible.height > 0. && visible.contains(x, y)
                })
        };
        for id in layout.paint_order.iter().rev().copied() {
            if contains(id) {
                return Some(id);
            }
            if Some(id) == hit {
                // An overlapping region below the hit control cannot steal
                // it. An opted-in ancestor can negotiate with its own child.
                let mut parent = self.dom.get(id).ok()?.parent();
                while let Some(id) = parent {
                    if contains(id) {
                        return Some(id);
                    }
                    parent = self.dom.get(id).ok()?.parent();
                }
                break;
            }
        }
        None
    }

    pub(crate) fn begin_drag(&mut self, id: NodeId, x: f32, y: f32) {
        let node = self.dom.get(id).expect("drag candidate exists");
        let bindings = &self.bindings[&id].drag_bindings;
        let layout = self
            .computed
            .as_ref()
            .expect("drag candidate has current geometry");
        let bounds = layout.nodes[id.index()].bounds;
        let now = self.input_time_ms();
        let point = bindings.point.as_ref().map(|binding| PointMotion {
            session: binding.session.clone(),
            claimed: false,
            measured: binding.measure.as_ref().map(|ids| MeasuredPoint {
                update: binding.update.clone(),
                layout: PointDragLayout::capture(ids.clone(), &self.dom, layout),
            }),
        });
        let motion = if point.is_some() {
            [None, None]
        } else {
            Axis::ALL.map(|axis| {
                bindings.get(axis).map(|binding| AxisMotion {
                    session: binding.session.clone(),
                    velocity: Velocity::new(axis.component(x, y), now),
                })
            })
        };
        self.captured_drag = Some(Tracking {
            id: node
                .stable_id()
                .expect("captured drag requires a stable ID")
                .to_owned(),
            role: node.role(),
            scope: self.drag_scope().map(str::to_owned),
            start: (x, y),
            bounds,
            motion,
            claimed: None,
            point,
        });
    }

    pub(crate) fn refresh_point_drag_layout(&mut self, layout: &ComputedDom) {
        if let Some(measured) = self
            .captured_drag
            .as_mut()
            .and_then(|drag| drag.point.as_mut())
            .and_then(|point| point.measured.as_mut())
        {
            measured.layout =
                PointDragLayout::capture(measured.layout.ids.clone(), &self.dom, layout);
        }
    }

    fn matching_drag_owner(&self, drag: &Tracking<A::Message>) -> Option<NodeId> {
        let id = self.dom.by_id(&drag.id)?;
        (self.dom.get(id).ok()?.role() == drag.role).then_some(id)
    }

    fn matching_drag_binding(
        &self,
        drag: &Tracking<A::Message>,
        axis: Axis,
    ) -> Option<(NodeId, &Binding<A::Message>)> {
        let motion = drag.motion[axis as usize].as_ref()?;
        let id = self.matching_drag_owner(drag)?;
        let binding = self.bindings.get(&id)?.drag_bindings.get(axis)?;
        Rc::ptr_eq(&binding.session, &motion.session).then_some((id, binding))
    }

    fn matching_point_binding(
        &self,
        drag: &Tracking<A::Message>,
    ) -> Option<(NodeId, &PointBinding<A::Message>)> {
        let motion = drag.point.as_ref()?;
        let id = self.matching_drag_owner(drag)?;
        let binding = self.bindings.get(&id)?.drag_bindings.point.as_ref()?;
        (binding.session == motion.session).then_some((id, binding))
    }

    fn active_drag_binding(
        &self,
        drag: &Tracking<A::Message>,
        axis: Axis,
    ) -> Option<&Binding<A::Message>> {
        let (id, binding) = self.matching_drag_binding(drag, axis)?;
        (self.in_drag_scope(id) && self.drag_scope() == drag.scope.as_deref()).then_some(binding)
    }

    fn drag_still_active(&self, drag: &Tracking<A::Message>) -> bool {
        if drag.point.is_some() {
            return self.matching_point_binding(drag).is_some_and(|(id, _)| {
                self.in_drag_scope(id) && self.drag_scope() == drag.scope.as_deref()
            });
        }
        match drag.claimed {
            Some(axis) => self.active_drag_binding(drag, axis).is_some(),
            None => Axis::ALL
                .into_iter()
                .any(|axis| self.active_drag_binding(drag, axis).is_some()),
        }
    }

    pub(crate) fn update_drag(
        &mut self,
        x: f32,
        y: f32,
        release: bool,
        suppress_touch_activation: bool,
    ) -> Result<bool, AppError> {
        let Some(mut drag) = self.captured_drag.take() else {
            return Ok(false);
        };
        let dx = x - drag.start.0;
        let dy = y - drag.start.1;
        if !dx.is_finite() || !dy.is_finite() || !self.drag_still_active(&drag) {
            return self.finish_drag_cancel(drag);
        }
        if drag.point.is_some() {
            return self.update_point_drag(
                drag,
                (x, y),
                dx.hypot(dy),
                release,
                suppress_touch_activation,
            );
        }
        let now = self.input_time_ms();
        let axis = if let Some(axis) = drag.claimed {
            axis
        } else {
            if dx.abs().max(dy.abs()) < SLOP {
                if !release {
                    for axis in Axis::ALL {
                        if let Some(motion) = &mut drag.motion[axis as usize] {
                            motion.velocity.sample(axis.component(x, y), now);
                        }
                    }
                    self.captured_drag = Some(drag);
                }
                return Ok(false);
            }
            self.retire_drag_tap();
            let Some(axis) = Axis::dominant(dx, dy) else {
                return Ok(false);
            };
            axis
        };
        let Some(update) = self
            .active_drag_binding(&drag, axis)
            .map(|binding| binding.update.clone())
        else {
            return Ok(false);
        };
        if drag.claimed.is_none() {
            self.hovered = None;
            drag.claimed = Some(axis);
        }
        let velocity = drag.motion[axis as usize]
            .as_mut()
            .expect("matched drag has motion")
            .velocity
            .sample(axis.component(x, y), now);
        let delta = axis.component(dx, dy);
        let bounds = drag.bounds;
        let event = if release {
            Drag::End { delta, velocity }
        } else {
            self.captured_drag = Some(drag);
            Drag::Move { delta }
        };
        self.message(Some(update(event, bounds)))
    }

    fn update_point_drag(
        &mut self,
        mut drag: Tracking<A::Message>,
        position: (f32, f32),
        distance: f32,
        release: bool,
        suppress_touch_activation: bool,
    ) -> Result<bool, AppError> {
        let origin = drag.start;
        let claimed = drag.point.as_ref().expect("point motion exists").claimed;
        let crossed = distance >= SLOP;
        if !release && !claimed && !crossed {
            self.captured_drag = Some(drag);
            return Ok(false);
        }
        let (owner, binding) = self
            .matching_point_binding(&drag)
            .expect("point drag is active");
        let event = if !release {
            Some(PointDrag::Move { origin, position })
        } else if !claimed && suppress_touch_activation {
            None
        } else if claimed || crossed {
            Some(PointDrag::End { origin, position })
        } else {
            let (x, y) = position;
            (self.drag_candidate(self.hit(x, y), x, y) == Some(owner))
                .then_some(PointDrag::Tap { origin, position })
        };
        let tap = matches!(event, Some(PointDrag::Tap { .. }));
        let message = event.and_then(|event| drag.point_message(binding, event));
        let focus_on_tap = tap
            && message.is_some()
            && self.bindings[&owner].focus_on_pointer_release
            && self.dom.get(owner).is_ok_and(|node| node.is_focusable());
        self.retire_drag_tap();
        if !claimed {
            self.hovered = None;
        }
        if focus_on_tap {
            if self.has_pending_composition() {
                return Ok(true);
            }
            if self.focused.as_deref() != Some(drag.id.as_str()) {
                self.focus_before_pointer_press = self.focused.clone();
            }
            self.set_focus(Some(drag.id.clone()));
        }
        if !release {
            drag.point.as_mut().expect("point motion exists").claimed = true;
            self.captured_drag = Some(drag);
        }
        self.message(message)?;
        Ok(true)
    }

    fn retire_drag_tap(&mut self) {
        self.pressed = None;
        self.modal_outside = false;
    }

    pub(crate) fn discard_drag(&mut self) {
        if self.captured_drag.take().is_some() {
            self.retire_drag_tap();
        }
    }

    pub(crate) fn cancel_drag(&mut self) -> Result<bool, AppError> {
        let Some(drag) = self.captured_drag.take() else {
            return Ok(false);
        };
        self.finish_drag_cancel(drag)
    }

    /// Retire a held point contact after the host loses pointer capture.
    /// Returns `true` for a pending or claimed point contact. Returns
    /// `false` when there is no point contact to cancel.
    pub fn cancel_point_drag(&mut self) -> Result<bool, AppError> {
        if self.has_point_drag() {
            self.cancel_pointer()
        } else {
            Ok(false)
        }
    }

    /// Let the host associate a physical pointer ID with the held point contact.
    #[doc(hidden)]
    pub fn has_point_drag(&self) -> bool {
        self.captured_drag
            .as_ref()
            .is_some_and(|drag| drag.point.is_some())
    }

    fn finish_drag_cancel(&mut self, drag: Tracking<A::Message>) -> Result<bool, AppError> {
        self.retire_drag_tap();
        // A matching session can roll its preview back after leaving a
        // scope. A replacement must not receive the old gesture.
        let message = if drag.point.as_ref().is_some_and(|motion| motion.claimed) {
            self.matching_point_binding(&drag)
                .and_then(|(_, binding)| drag.point_message(binding, PointDrag::Cancel))
        } else {
            drag.claimed
                .and_then(|axis| self.matching_drag_binding(&drag, axis))
                .map(|(_, binding)| (binding.update)(Drag::Cancel, drag.bounds))
        };
        self.message(message)?;
        Ok(true)
    }

    pub(crate) fn reconcile_drag_binding(&mut self) -> Result<(), AppError> {
        if self
            .captured_drag
            .as_ref()
            .is_some_and(|drag| !self.drag_still_active(drag))
        {
            self.cancel_drag()?;
        }
        Ok(())
    }
}
