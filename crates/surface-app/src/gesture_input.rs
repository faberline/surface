use crate::{AppError, Application, Modifiers, Runtime};
use std::rc::Rc;
use surface::{NodeId, Role, TextMeasurer};

const PENDING_MAGNIFY_LIMIT: usize = 32;

/// The stage of a host magnify gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GesturePhase {
    Started,
    Moved,
    Ended,
    Cancelled,
}

/// A pinch on a trackpad. Positive deltas zoom in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MagnifyInput {
    /// Logical pixels. Window-relative on dispatch and node-relative in a handler.
    pub position: (f32, f32),
    /// The signed change since the previous sample.
    pub delta: f64,
    pub phase: GesturePhase,
}

/// A wheel or trackpad scroll with the modifier keys held at dispatch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollInput {
    /// Logical pixels. Window-relative on dispatch and node-relative in a handler.
    pub position: (f32, f32),
    /// Logical pixels. Positive moves right or down through the content.
    pub delta: (f32, f32),
    pub modifiers: Modifiers,
}

type Handler<I, M> = Rc<dyn Fn(I) -> Option<M>>;

pub(crate) struct Bindings<M> {
    pub(crate) magnify: Option<Handler<MagnifyInput, M>>,
    pub(crate) scroll: Option<Handler<ScrollInput, M>>,
}

impl<M> Default for Bindings<M> {
    fn default() -> Self {
        Self {
            magnify: None,
            scroll: None,
        }
    }
}

impl<M> Bindings<M> {
    pub(crate) fn is_empty(&self) -> bool {
        self.magnify.is_none() && self.scroll.is_none()
    }
}

pub(crate) struct MagnifyBurst {
    key: String,
    role: Role,
    scope: Option<String>,
    pending: Vec<MagnifyInput>,
}

impl<A: Application> Runtime<A> {
    /// Send a pinch sample in window coordinates to the topmost magnify handler.
    pub fn dispatch_magnify(&mut self, input: MagnifyInput) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        let span = self.trace_input(
            "Magnify",
            None,
            Some(input.position.0),
            Some(input.position.1),
        );
        let result = self.dispatch_magnify_sample(input);
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }

    fn dispatch_magnify_sample(&mut self, input: MagnifyInput) -> Result<bool, AppError> {
        if !input.delta.is_finite()
            || !input.position.0.is_finite()
            || !input.position.1.is_finite()
        {
            return Ok(false);
        }
        let scope = self.active_scope_root().and_then(|id| self.stable(id));
        if self.computed.is_none() {
            return Ok(self.magnify_burst.as_mut().is_some_and(|burst| {
                if burst.scope != scope || burst.pending.len() >= PENDING_MAGNIFY_LIMIT {
                    return false;
                }
                burst.pending.push(input);
                true
            }));
        }
        self.magnify_burst = None;
        let Some(target) =
            self.gesture_target(input.position, |bindings| bindings.magnify.is_some())
        else {
            return Ok(false);
        };
        let key = self
            .stable(target)
            .expect("magnify handler has a stable ID");
        let role = self.dom.get(target)?.role();
        let handled = self.send_magnify(target, input)?;
        if handled && scope == self.active_scope_root().and_then(|id| self.stable(id)) {
            self.magnify_burst = Some(MagnifyBurst {
                key,
                role,
                scope,
                pending: Vec::new(),
            });
        }
        Ok(handled)
    }

    fn send_magnify(&mut self, target: NodeId, mut input: MagnifyInput) -> Result<bool, AppError> {
        input.position = self.gesture_local_point(target, input.position);
        let handler = self.bindings[&target]
            .gestures
            .magnify
            .as_ref()
            .expect("magnify target has a binding");
        self.message(handler(input))
    }

    /// Recheck the owner and local coordinates after a message rebuilds the view.
    pub(crate) fn replay_magnify_burst(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<(), AppError> {
        let Some(burst) = self.magnify_burst.take() else {
            return Ok(());
        };
        for input in burst.pending {
            if self.queue.1.get()
                || !self.queue.0.borrow().is_empty()
                || burst.scope != self.active_scope_root().and_then(|id| self.stable(id))
            {
                break;
            }
            self.layout_for_input(width, height, measurer)?;
            let Some(target) = self
                .gesture_target(input.position, |bindings| bindings.magnify.is_some())
                .filter(|&id| {
                    self.dom.get(id).is_ok_and(|node| {
                        node.stable_id() == Some(burst.key.as_str()) && node.role() == burst.role
                    })
                })
            else {
                self.computed = None;
                break;
            };
            self.send_magnify(target, input)?;
        }
        Ok(())
    }

    /// Send wheel input in window coordinates. The ordinary scroll route handles a declined event.
    pub fn dispatch_scroll_input(&mut self, input: ScrollInput) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        let span = self.trace_input(
            "Scroll",
            None,
            Some(input.position.0),
            Some(input.position.1),
        );
        let result = self.dispatch_wheel(input);
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }

    pub(crate) fn gesture_target(
        &self,
        point: (f32, f32),
        has_handler: impl Fn(&Bindings<A::Message>) -> bool,
    ) -> Option<NodeId> {
        if !self.pointer_geometry_current {
            return None;
        }
        let computed = self.computed.as_ref()?;
        computed.paint_order.iter().rev().copied().find(|&id| {
            let geometry = &computed.nodes[id.index()];
            has_handler(&self.bindings[&id].gestures)
                && self.in_scope(id)
                && self.dom.get(id).is_ok_and(|node| !node.is_disabled())
                && geometry
                    .bounds
                    .intersect(geometry.clip)
                    .contains(point.0, point.1)
        })
    }

    pub(crate) fn gesture_local_point(&self, id: NodeId, point: (f32, f32)) -> (f32, f32) {
        let bounds = self.computed.as_ref().expect("gesture has layout").nodes[id.index()].bounds;
        (point.0 - bounds.x, point.1 - bounds.y)
    }
}
