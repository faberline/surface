//! Scroll control: stick to bottom, scroll-to requests and read-only metrics.
use crate::{
    accessibility::ScrollPageGeometry, AccessibilityScrollDirection, AppError, Application,
    EditKey, Queue, Runtime, ScrollInput,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
use surface::{scroll_extent, ComputedDom, NodeId, Role, TextMeasurer};

/// Distance from the bottom, in pixels, that still counts as "at bottom".
pub(crate) const BOTTOM_TOLERANCE: f32 = 0.5;
const PENDING_WHEEL_LIMIT: usize = 32;
/// Distance of one Up or Down key in a keyboard scroller, in logical pixels.
const KEYBOARD_LINE: f32 = 40.;

/// The identity of one logical keyboard scroller. The app owns it. A clone
/// is equal to the original, and two new sessions are never equal. Make a
/// new session when the owner or the target is replaced, even if the stable
/// IDs stay. A pending scroll key or `Queue::scroll_page` request applies
/// only while its session is in the view.
///
/// A keyboard scroller without a session uses its stable IDs as its
/// identity. A pending scroll key then applies while the owner keeps
/// keyboard focus and the IDs stay in the view.
#[derive(Clone, Debug)]
pub struct KeyboardScrollSession(Rc<()>);

impl KeyboardScrollSession {
    /// Make a session that is equal only to its own clones.
    pub fn new() -> Self {
        Self(Rc::new(()))
    }
}

impl Default for KeyboardScrollSession {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for KeyboardScrollSession {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for KeyboardScrollSession {}

/// Where `scroll_to` moves a scroll container. Offsets are clamped to the
/// content at the next `render`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollTarget {
    /// Vertical offset 0. The horizontal offset stays.
    Top,
    /// The largest vertical offset. The horizontal offset stays.
    Bottom,
    Offset {
        x: f32,
        y: f32,
    },
}

/// Scroll state of one container, as of the last `render`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollMetrics {
    pub offset: (f32, f32),
    /// Content size: at least the viewport size.
    pub content: (f32, f32),
    /// The container's own size.
    pub viewport: (f32, f32),
    /// The vertical offset is within half a pixel of the largest one.
    pub at_bottom: bool,
    /// The container follows new content (`View::stick_to_bottom`).
    pub stuck: bool,
}

/// A vertical wheel or trackpad scroll in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerticalScroll {
    /// Positive moves down through the content. Negative moves up.
    pub delta: f32,
    /// The scroll offset before this event.
    pub offset: f32,
    /// The largest scroll offset at the current layout.
    pub max_offset: f32,
}

/// The amount a vertical scroll hook takes and the message it dispatches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerticalScrollResponse<M> {
    /// Use the sign of the offered delta. The runtime bounds this amount by
    /// that delta. A non-finite amount or one in the opposite direction takes
    /// no scroll from the view.
    pub consumed: f32,
    /// Dispatched after the remaining scroll is saved.
    pub message: M,
}

pub(crate) type VerticalScrollHandler<M> =
    Rc<dyn Fn(VerticalScroll, Option<&str>) -> Option<VerticalScrollResponse<M>>>;

/// A horizontal wheel or trackpad scroll in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalScroll {
    /// Positive scrolls to the physical right. Negative scrolls left.
    pub delta: f32,
    /// The runtime's horizontal offset before this event.
    pub offset: f32,
    /// The largest horizontal offset at the current layout.
    pub max_offset: f32,
    /// The monotonic host clock at dispatch, if the host set one.
    pub now_ms: Option<f64>,
}

/// The horizontal wheel result from an opted-in view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalScrollResponse<M> {
    /// Set the runtime offset to this absolute position, clamped to the
    /// scroll range. `None` leaves the offset with the application. The
    /// runtime ignores a non-finite value and still delivers the message.
    pub offset: Option<f32>,
    /// Dispatched after both wheel offsets are saved.
    pub message: M,
}

pub(crate) type HorizontalScrollHandler<M> =
    Rc<dyn Fn(HorizontalScroll, Option<&str>) -> Option<HorizontalScrollResponse<M>>>;

/// A vertical scroll that `Queue::scroll_page` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollPage {
    /// One page toward the top.
    PageUp,
    /// One page toward the bottom.
    PageDown,
    /// The largest vertical offset, where the newest content is.
    Latest,
}

pub(crate) enum Request {
    Position(ScrollTarget),
    ChildTop { child: String, top: f32 },
}

pub(crate) type Pending = Rc<RefCell<ScrollRequests>>;

/// The scroll requests that wait for the next layout.
#[derive(Default)]
pub(crate) struct ScrollRequests {
    positions: Vec<(String, Request)>,
    steps: Vec<ScrollStep>,
}

impl ScrollRequests {
    pub(crate) fn is_empty(&self) -> bool {
        self.positions.is_empty() && self.steps.is_empty()
    }

    /// Whether a `scroll_to` request waits. It sets an absolute offset at
    /// the next layout, so the offsets of this frame are about to change. A
    /// key step is relative and does not count.
    pub(crate) fn has_positions(&self) -> bool {
        !self.positions.is_empty()
    }
}

/// A scroll key or a page request that waits for the next layout.
struct ScrollStep {
    owner: String,
    target: String,
    key: EditKey,
    session: Option<KeyboardScrollSession>,
    /// A key press. Its owner must keep keyboard focus until the step runs.
    requires_focus: bool,
}

/// The session scroller that had focus in the last rendered frame.
struct PresentedKeyboardScroll {
    owner: String,
    target: String,
    session: KeyboardScrollSession,
}

/// Keyboard scroll state taken from the old view while the next one is built.
pub(crate) struct KeyboardScrollRebuild {
    steps: Vec<ScrollStep>,
    presented: Option<PresentedKeyboardScroll>,
    scope: Option<String>,
}

#[derive(Default)]
pub(crate) struct State {
    /// The largest vertical offset at the last render, for stick containers.
    last_max: BTreeMap<String, f32>,
    pub(crate) metrics: BTreeMap<String, ScrollMetrics>,
    wheel_burst: Option<WheelBurst>,
    /// The last wheel input moved content or reached a handler.
    wheel_used: bool,
    presented_keyboard_scroll: Option<PresentedKeyboardScroll>,
}

#[derive(Clone, Copy)]
struct WheelRoute {
    hit: Option<NodeId>,
    editor: Option<NodeId>,
    horizontal: Option<NodeId>,
    vertical: Option<NodeId>,
    gesture: Option<NodeId>,
}

#[derive(PartialEq, Eq)]
struct WheelOwner {
    key: String,
    role: Role,
    enabled: bool,
    observes_horizontal: bool,
    observes_vertical: bool,
    scrolls_editor: bool,
}

struct WheelSample {
    input: ScrollInput,
    now_ms: Option<f64>,
}

struct WheelBurst {
    point: (f32, f32),
    scope: Option<String>,
    route: WheelOwners,
    pending: Vec<WheelSample>,
}

struct WheelOwners {
    scroll: [Option<WheelOwner>; 3],
    gesture: Option<WheelOwner>,
}

impl<M> Queue<M> {
    /// Ask a scroll container to move at the next `render`. It never fails:
    /// an unknown id, a node without `clip` or a non-finite offset is dropped.
    pub fn scroll_to(&self, id: &str, target: ScrollTarget) {
        self.scroll
            .borrow_mut()
            .positions
            .push((id.to_owned(), Request::Position(target)));
    }

    /// Place a descendant's top at `top` pixels from the scroller's top edge.
    /// Use the next render's layout and preserve the horizontal offset. The
    /// vertical offset stays within the content bounds. Unknown IDs, targets
    /// that do not move with the scroller and non-finite positions are ignored.
    pub fn scroll_to_child_top(&self, scroller: &str, child: &str, top: f32) {
        if top.is_finite() {
            self.scroll.borrow_mut().positions.push((
                scroller.to_owned(),
                Request::ChildTop {
                    child: child.to_owned(),
                    top,
                },
            ));
        }
    }

    /// Scroll a session's target by one page, or to the latest content, at
    /// the next `render`. Call it from `update` or while the runtime is idle.
    /// It does not move keyboard focus. `owner` is the view with
    /// `keyboard_scroll` or `keyboard_scroll_target`, and `target` is the
    /// container that scrolls. For a container that scrolls itself they are
    /// the same ID.
    ///
    /// Both views must hold `session` in the current view and in the next
    /// one, in the same modal scope, and both must be visible. A page is the
    /// visible height of the target. A request that fails a check does
    /// nothing, and so does a request made while the view is built.
    ///
    /// Page requests and pending scroll keys run in arrival order, after the
    /// `scroll_to` requests of the same frame. `Latest` also resumes
    /// following on a `stick_to_bottom` container.
    pub fn scroll_page(
        &self,
        owner: &str,
        target: &str,
        session: &KeyboardScrollSession,
        page: ScrollPage,
    ) {
        self.scroll.borrow_mut().steps.push(ScrollStep {
            owner: owner.to_owned(),
            target: target.to_owned(),
            key: match page {
                ScrollPage::PageUp => EditKey::PageUp,
                ScrollPage::PageDown => EditKey::PageDown,
                ScrollPage::Latest => EditKey::End,
            },
            session: Some(session.clone()),
            requires_focus: false,
        });
    }
}

fn finite(target: ScrollTarget) -> bool {
    match target {
        ScrollTarget::Offset { x, y } => x.is_finite() && y.is_finite(),
        _ => true,
    }
}

impl<A: Application> Runtime<A> {
    pub(crate) fn dispatch_wheel(&mut self, input: ScrollInput) -> Result<bool, AppError> {
        let point = input.position;
        let delta = input.delta;
        // Input that waits for the next layout keeps the last answer.
        let used = std::mem::take(&mut self.scroll_state.wheel_used);
        if !point.0.is_finite()
            || !point.1.is_finite()
            || !delta.0.is_finite()
            || !delta.1.is_finite()
        {
            return Ok(false);
        }
        let sample = WheelSample {
            input,
            now_ms: self.input_time_ms(),
        };
        let scope = self.active_scope_root().and_then(|id| self.stable(id));
        if self.computed.is_none() {
            let waits = self.scroll_state.wheel_burst.as_mut().is_some_and(|burst| {
                if (burst.route.gesture.is_none() && burst.point != point)
                    || burst.scope != scope
                    || burst.pending.len() >= PENDING_WHEEL_LIMIT
                {
                    return false;
                }
                burst.pending.push(sample);
                true
            });
            self.scroll_state.wheel_used = waits && used;
            return Ok(waits);
        }
        self.discard_wheel_burst();
        let Some(route) = self.wheel_route(point) else {
            return Ok(false);
        };
        let owners = self.wheel_owners(route);
        let handled = self.dispatch_wheel_route(route, sample)?;
        if handled && scope == self.active_scope_root().and_then(|id| self.stable(id)) {
            self.scroll_state.wheel_burst = Some(WheelBurst {
                point,
                scope,
                route: owners,
                pending: Vec::new(),
            });
        }
        Ok(handled)
    }

    /// Whether the last `dispatch_scroll_input` moved content or reached a
    /// handler. That call also returns true at the end of a scroll range. A
    /// host inside another page leaves such input to the page.
    #[doc(hidden)]
    pub fn scroll_input_used(&self) -> bool {
        self.scroll_state.wheel_used
    }

    pub(crate) fn discard_wheel_burst(&mut self) {
        self.scroll_state.wheel_burst = None;
    }

    /// Only continue a previously verified wheel route. Rebuilds can move or
    /// replace its controls, so hit test current geometry before each sample.
    pub(crate) fn replay_wheel_burst(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<(), AppError> {
        let Some(burst) = self.scroll_state.wheel_burst.take() else {
            return Ok(());
        };
        for sample in burst.pending {
            if self.queue.is_closing()
                || !self.queue.is_empty()
                || burst.scope != self.active_scope_root().and_then(|id| self.stable(id))
            {
                break;
            }
            self.layout_for_input(width, height, measurer)?;
            let Some(mut route) = self.wheel_route(sample.input.position) else {
                self.computed = None;
                break;
            };
            let owners = self.wheel_owners(route);
            let same_gesture = owners.gesture == burst.route.gesture;
            if owners.scroll != burst.route.scroll || (!same_gesture && route.hit.is_none()) {
                self.computed = None;
                break;
            }
            if !same_gesture {
                // Keep the verified scroll fallback without dispatching to a new handler.
                route.gesture = None;
            }
            self.dispatch_wheel_route(route, sample)?;
        }
        Ok(())
    }

    pub(crate) fn layout_for_input(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<(), AppError> {
        let scale = self.app.text_scale();
        let scale = if scale.is_finite() && scale > 0. {
            scale
        } else {
            1.
        };
        let (_, _, mut computed) = self.layout_editing(width, height, scale, measurer)?;
        let pending_scroll = !self.queue.scroll.borrow().is_empty();
        if pending_scroll && self.apply_scroll_control(&computed)? {
            (_, _, computed) = self.layout_editing(width, height, scale, measurer)?;
        }
        self.dom
            .apply_modal_layers(&mut computed.paint_order, &self.modal_layers);
        self.computed = Some(computed);
        Ok(())
    }

    fn wheel_route(&self, point: (f32, f32)) -> Option<WheelRoute> {
        let computed = self.computed.as_ref()?;
        let gesture = self
            .has_scroll_input_handler
            .then(|| self.gesture_target(point, |bindings| bindings.scroll.is_some()))
            .flatten();
        let editor = self.multiline_scroll_at(computed, point);
        let hit = editor.or_else(|| {
            computed
                .paint_order
                .iter()
                .rev()
                .copied()
                .find(|&id| self.scroll_region_at(computed, id, point))
        });
        hit.or(gesture)?;
        let horizontal = hit.and_then(|hit| {
            self.scroll_ancestors_at(computed, hit, point)
                .find(|id| self.bindings[id].horizontal_scroll.is_some())
        });
        Some(WheelRoute {
            hit,
            editor,
            horizontal,
            vertical: if editor.is_some() || horizontal.is_some() {
                hit.and_then(|hit| self.vertical_wheel_target(computed, hit, point))
            } else {
                None
            },
            gesture,
        })
    }

    fn wheel_owners(&self, route: WheelRoute) -> WheelOwners {
        let owner = |id: Option<NodeId>| {
            let id = id?;
            let node = self.dom.get(id).ok()?;
            let binding = self.bindings.get(&id)?;
            Some(WheelOwner {
                key: self.stable(id)?,
                role: node.role(),
                enabled: !node.is_disabled(),
                observes_horizontal: binding.horizontal_scroll.is_some(),
                observes_vertical: binding.vertical_scroll.is_some(),
                scrolls_editor: route.editor == Some(id),
            })
        };
        WheelOwners {
            scroll: [route.hit, route.horizontal, route.vertical].map(owner),
            gesture: owner(route.gesture),
        }
    }

    fn dispatch_wheel_route(
        &mut self,
        route: WheelRoute,
        mut sample: WheelSample,
    ) -> Result<bool, AppError> {
        if let Some(id) = route.gesture {
            let input = ScrollInput {
                position: self.gesture_local_point(id, sample.input.position),
                ..sample.input
            };
            let handler = self.bindings[&id]
                .gestures
                .scroll
                .as_ref()
                .expect("gesture target has a scroll input handler");
            if let Some(message) = handler(input) {
                self.scroll_state.wheel_used = true;
                return self.message(Some(message));
            }
        }
        let Some(target) = route.hit else {
            return Ok(false);
        };
        let delta = sample.input.delta;
        // A wheel gesture can decline an outward scroll at the end of its
        // range. A stationary clip inside it must not trap that scroll.
        if route.gesture.is_some()
            && route.horizontal.is_none()
            && route.editor.is_none()
            && delta.1 != 0.
            && delta.0 == 0.
        {
            let computed = self.computed.as_ref().expect("wheel has current geometry");
            if let Some(ancestor) = self
                .vertical_wheel_target(computed, target, sample.input.position)
                .filter(|&id| id != target)
            {
                return self.dispatch_split_wheel(None, Some(ancestor), sample);
            }
        }
        if let Some(editor) = route.editor.filter(|_| delta.1 != 0.) {
            sample.input.delta.1 = self.scroll_multiline(editor, delta.1);
        }
        if route.editor.is_some() || route.horizontal.is_some() {
            let inner = sample.input.delta.1 != delta.1;
            let outer = self.dispatch_split_wheel(route.horizontal, route.vertical, sample)?;
            if inner {
                self.scroll_state.wheel_used = true;
                self.computed = None;
                self.ime_area = None;
            }
            return Ok(inner || outer);
        }

        let computed = self.computed.as_ref().expect("wheel has current geometry");
        let (max_x, max_y) = self.wheel_limits(computed, target);
        let style = self.dom.get(target)?.style();
        let before = (style.scroll_x, style.scroll_y);
        let (y, message) = self.vertical_wheel(target, delta.1, max_y);
        let after = ((before.0 + delta.0).clamp(0., max_x), y);
        self.scroll_state.wheel_used = after != before || message.is_some();
        self.save_scroll_offsets(target, after)?;
        self.note_scrollbar_activity_node(target);
        self.computed = None;
        self.ime_area = None;
        self.message(message)?;
        Ok(true)
    }

    fn dispatch_split_wheel(
        &mut self,
        horizontal: Option<NodeId>,
        vertical: Option<NodeId>,
        sample: WheelSample,
    ) -> Result<bool, AppError> {
        let computed = self.computed.as_ref().expect("wheel has current geometry");
        let delta = sample.input.delta;
        let horizontal_result = horizontal
            .filter(|&id| delta.0 != 0. && self.dom.get(id).is_ok_and(|node| !node.is_disabled()))
            .map(|id| {
                (
                    id,
                    self.horizontal_wheel(computed, id, delta.0, sample.now_ms),
                )
            });
        let vertical_result = if delta.1 != 0. {
            vertical.map(|id| {
                let (offset, message) =
                    self.vertical_wheel(id, delta.1, self.wheel_limits(computed, id).1);
                (id, offset, message)
            })
        } else {
            None
        };
        let handled = horizontal_result.is_some() || vertical_result.is_some();
        let mut messages = [None, None];
        if let Some((horizontal, (offset, message))) = horizontal_result {
            if let Some(x) = offset {
                let style = self.dom.get(horizontal)?.style();
                let y = style.scroll_y;
                self.scroll_state.wheel_used |= x != style.scroll_x;
                self.save_scroll_offsets(horizontal, (x, y))?;
                self.note_scrollbar_activity_node(horizontal);
            }
            messages[0] = message;
        }
        if let Some((id, y, message)) = vertical_result {
            let style = self.dom.get(id)?.style();
            if y != style.scroll_y {
                self.scroll_state.wheel_used = true;
                self.save_scroll_offsets(id, (style.scroll_x, y))?;
                self.note_scrollbar_activity_node(id);
            }
            messages[1] = message;
        }
        if handled {
            self.computed = None;
            self.ime_area = None;
        }
        if messages.iter().any(Option::is_some) {
            self.scroll_state.wheel_used = true;
            for message in messages.into_iter().flatten() {
                self.queue.post(message);
            }
            self.flush()?;
        }
        Ok(handled)
    }

    pub(crate) fn scroll_region_at(
        &self,
        computed: &ComputedDom,
        id: NodeId,
        point: (f32, f32),
    ) -> bool {
        let node = self.dom.get(id).expect("valid wheel node");
        let geometry = &computed.nodes[id.index()];
        node.style().clip
            && self.in_scope(id)
            && node.stable_id().is_some()
            && geometry
                .bounds
                .intersect(geometry.clip)
                .contains(point.0, point.1)
    }

    pub(crate) fn scroll_ancestors_at<'a>(
        &'a self,
        computed: &'a ComputedDom,
        start: NodeId,
        point: (f32, f32),
    ) -> impl Iterator<Item = NodeId> + 'a {
        std::iter::successors(Some(start), |id| self.dom.get(*id).ok()?.parent())
            .filter(move |&id| self.scroll_region_at(computed, id, point))
    }

    pub(crate) fn vertical_wheel_target(
        &self,
        computed: &ComputedDom,
        target: NodeId,
        point: (f32, f32),
    ) -> Option<NodeId> {
        self.scroll_ancestors_at(computed, target, point)
            .find(|id| {
                let binding = &self.bindings[id];
                self.has_vertical_scroll_owner(*id)
                    || (binding.horizontal_scroll.is_none()
                        && self.wheel_limits(computed, *id).1 > 0.)
            })
    }

    pub(crate) fn has_vertical_scroll_owner(&self, id: NodeId) -> bool {
        self.bindings
            .get(&id)
            .is_some_and(|binding| binding.vertical_scroll.is_some())
            && self
                .dom
                .get(id)
                .is_ok_and(|node| node.style().clip && !node.is_disabled())
    }

    fn wheel_limits(&self, computed: &ComputedDom, id: NodeId) -> (f32, f32) {
        let bounds = computed.nodes[id.index()].bounds;
        let style = self.dom.get(id).expect("valid wheel node").style();
        let (width, height) =
            self.dom
                .children(id)
                .fold((bounds.width, bounds.height), |(width, height), child| {
                    let r = computed.nodes[child.index()].bounds;
                    (
                        width.max(r.x + r.width - bounds.x + style.scroll_x + style.padding),
                        height.max(r.y + r.height - bounds.y + style.scroll_y + style.padding),
                    )
                });
        (
            (width - bounds.width).max(0.),
            (height - bounds.height).max(0.),
        )
    }

    fn horizontal_wheel(
        &self,
        computed: &ComputedDom,
        id: NodeId,
        delta: f32,
        now_ms: Option<f64>,
    ) -> (Option<f32>, Option<A::Message>) {
        let offset = self.dom.get(id).expect("valid wheel node").style().scroll_x;
        let max_offset = self.wheel_limits(computed, id).0;
        let scroll = self.bindings[&id]
            .horizontal_scroll
            .as_ref()
            .expect("marked wheel node");
        let input = HorizontalScroll {
            delta,
            offset,
            max_offset,
            now_ms,
        };
        match scroll(input, self.focused()) {
            Some(response) => (
                response
                    .offset
                    .filter(|value| value.is_finite())
                    .map(|value| value.clamp(0., max_offset)),
                Some(response.message),
            ),
            None => (Some((offset + delta).clamp(0., max_offset)), None),
        }
    }

    fn vertical_wheel(&self, id: NodeId, delta: f32, max_offset: f32) -> (f32, Option<A::Message>) {
        let node = self.dom.get(id).expect("valid wheel node");
        let offset = node.style().scroll_y;
        let response = if delta != 0. && !node.is_disabled() {
            self.bindings[&id]
                .vertical_scroll
                .as_ref()
                .and_then(|scroll| {
                    scroll(
                        VerticalScroll {
                            delta,
                            offset,
                            max_offset,
                        },
                        self.focused(),
                    )
                })
        } else {
            None
        };
        let consumed = response
            .as_ref()
            .map(|response| response.consumed)
            .filter(|consumed| consumed.is_finite())
            .unwrap_or(0.)
            .clamp(delta.min(0.), delta.max(0.));
        (
            (offset + (delta - consumed)).clamp(0., max_offset),
            response.map(|response| response.message),
        )
    }

    pub(crate) fn save_scroll_offsets(
        &mut self,
        id: NodeId,
        offset: (f32, f32),
    ) -> Result<(), AppError> {
        let key = self.stable(id).expect("scroll node has ID");
        self.scroll.insert(key, offset);
        let mut style = self.dom.get(id)?.style().clone();
        style.scroll_x = offset.0;
        style.scroll_y = offset.1;
        self.dom.set_style(id, style)?;
        Ok(())
    }

    /// The target and session of a focusable group or list that owns a
    /// keyboard scroll session in the current view.
    fn keyboard_scroll_session_target(
        &self,
        owner: NodeId,
    ) -> Option<(NodeId, &KeyboardScrollSession)> {
        let node = self.dom.get(owner).ok()?;
        let binding = self.bindings.get(&owner)?;
        let session = binding.keyboard_scroll_session.as_ref()?;
        if !matches!(node.role(), Role::Group | Role::List)
            || !node.is_focusable()
            || !self.in_scope(owner)
        {
            return None;
        }
        if binding.keyboard_scroll_target.is_some() {
            let target = self.keyboard_scroll_descendant(owner)?;
            let target_session = self.bindings.get(&target)?.keyboard_scroll_session.as_ref();
            (target_session == Some(session)).then_some((target, session))
        } else {
            (binding.keyboard_scroll && node.style().clip).then_some((owner, session))
        }
    }

    /// The enabled clipped descendant that `keyboard_scroll_target` names.
    fn keyboard_scroll_descendant(&self, owner: NodeId) -> Option<NodeId> {
        let binding = self.bindings.get(&owner)?;
        let target = self.dom.by_id(binding.keyboard_scroll_target.as_deref()?)?;
        let node = self.dom.get(target).ok()?;
        (target != owner
            && self.descendant(target, owner)
            && self.in_scope(target)
            && node.style().clip
            && !node.is_disabled())
        .then_some(target)
    }

    fn visible_scroll_region(computed: &ComputedDom, owner: NodeId, target: NodeId) -> bool {
        [owner, target].into_iter().all(|id| {
            computed.nodes.get(id.index()).is_some_and(|geometry| {
                let visible = geometry.bounds.intersect(geometry.clip);
                visible.width > 0. && visible.height > 0.
            })
        })
    }

    /// Both nodes are visible and the target's content is taller than it.
    fn scrollable_scroll_region(
        &self,
        computed: &ComputedDom,
        owner: NodeId,
        target: NodeId,
    ) -> bool {
        Self::visible_scroll_region(computed, owner, target)
            && scroll_extent(&self.dom, computed, target)
                .is_some_and(|extent| extent.1 > computed.nodes[target.index()].bounds.height)
    }

    /// The owner of a key without a session is still a keyboard scroller
    /// for the same target. Its stable IDs are its identity.
    fn matching_plain_scroller(&self, owner: &str, target: &str) -> bool {
        let Some(owner_id) = self.dom.by_id(owner) else {
            return false;
        };
        let (Ok(node), Some(binding)) = (self.dom.get(owner_id), self.bindings.get(&owner_id))
        else {
            return false;
        };
        if binding.keyboard_scroll_session.is_some()
            || !matches!(node.role(), Role::Group | Role::List)
            || !node.is_focusable()
            || !self.in_scope(owner_id)
        {
            return false;
        }
        if binding.keyboard_scroll_target.is_some() {
            self.keyboard_scroll_descendant(owner_id)
                .and_then(|id| self.stable(id))
                .as_deref()
                == Some(target)
        } else {
            binding.keyboard_scroll && node.style().clip && owner == target
        }
    }

    /// Whether a step still names a keyboard scroller of the current view.
    fn matching_scroller(&self, step: &ScrollStep) -> bool {
        match &step.session {
            Some(session) => self
                .matching_scroll_session(&step.owner, &step.target, session)
                .is_some(),
            None => self.matching_plain_scroller(&step.owner, &step.target),
        }
    }

    /// Whether a scroller without a session can scroll vertically. A rebuild
    /// discards the layout. Then the metrics of the last rendered frame
    /// answer, and the next layout supplies the geometry of the scroll.
    fn plain_scroll_available(&self, owner: NodeId, target: NodeId) -> bool {
        if let Some(computed) = &self.computed {
            return self.scrollable_scroll_region(computed, owner, target);
        }
        self.stable(target)
            .and_then(|key| self.scroll_state.metrics.get(&key))
            .is_some_and(|metrics| metrics.content.1 > metrics.viewport.1)
    }

    fn matching_scroll_session(
        &self,
        owner: &str,
        target: &str,
        session: &KeyboardScrollSession,
    ) -> Option<NodeId> {
        let owner_id = self.dom.by_id(owner)?;
        let (target_id, current) = self.keyboard_scroll_session_target(owner_id)?;
        (current == session && self.dom.by_id(target) == Some(target_id)).then_some(owner_id)
    }

    fn focused_scroll_session(&self, presented: &PresentedKeyboardScroll) -> bool {
        self.focused.as_deref() == Some(presented.owner.as_str())
            && self
                .matching_scroll_session(&presented.owner, &presented.target, &presented.session)
                .is_some()
    }

    fn keyboard_scroll_scope(&self) -> Option<&str> {
        self.active_scope_root()
            .and_then(|id| self.dom.get(id).ok())
            .and_then(|node| node.stable_id())
    }

    fn has_keyboard_scroll_context(&self) -> bool {
        self.scroll_state.presented_keyboard_scroll.is_some()
            || self
                .queue
                .scroll
                .borrow()
                .steps
                .iter()
                .any(|step| step.requires_focus)
    }

    /// Drop the scroll keys and the presented session of the old focus.
    pub(crate) fn clear_keyboard_scroll_context(&mut self) {
        self.queue
            .scroll
            .borrow_mut()
            .steps
            .retain(|step| !step.requires_focus);
        self.scroll_state.presented_keyboard_scroll = None;
    }

    /// The focus before an input, if a pending scroll key depends on it.
    pub(crate) fn keyboard_scroll_focus(&self) -> Option<Option<String>> {
        self.has_keyboard_scroll_context()
            .then(|| self.focused.clone())
    }

    /// Scroll keys belong to the focus that received them. Drop them if the
    /// input moved focus, even if a later input moves it back.
    pub(crate) fn end_keyboard_scroll_focus(&mut self, before: Option<Option<String>>) {
        if before.is_some_and(|before| before != self.focused) {
            self.clear_keyboard_scroll_context();
        }
    }

    /// Take the pending steps before a rebuild. Keep the ones whose scroller
    /// is in the old view.
    pub(crate) fn take_keyboard_scroll_rebuild(&mut self) -> KeyboardScrollRebuild {
        let mut steps = std::mem::take(&mut self.queue.scroll.borrow_mut().steps);
        let modal = self.active_scope_root().is_some();
        // An input can move focus before the rebuild, and the app can move it
        // back inside the rebuild. Check the focus on both sides.
        steps.retain(|step| {
            (!step.requires_focus
                || (!modal && self.focused.as_deref() == Some(step.owner.as_str())))
                && self.matching_scroller(step)
        });
        let scope = if steps.iter().any(|step| !step.requires_focus) {
            self.keyboard_scroll_scope().map(str::to_owned)
        } else {
            None
        };
        let presented = self.scroll_state.presented_keyboard_scroll.take();
        let presented = presented.filter(|prior| !modal && self.focused_scroll_session(prior));
        KeyboardScrollRebuild {
            steps,
            presented,
            scope,
        }
    }

    /// Put back the steps whose scroller is also in the new view.
    pub(crate) fn restore_keyboard_scroll_after_rebuild(&mut self, mut old: KeyboardScrollRebuild) {
        let modal = self.active_scope_root().is_some();
        let same_scope = self.keyboard_scroll_scope() == old.scope.as_deref();
        old.steps.retain(|step| {
            let relevant = if step.requires_focus {
                !modal && self.focused.as_deref() == Some(step.owner.as_str())
            } else {
                same_scope
            };
            relevant && self.matching_scroller(step)
        });
        // A request made while the view was built had no checked old view.
        // Keep only the steps that passed the check on both sides.
        self.queue.scroll.borrow_mut().steps = old.steps;
        let presented = old
            .presented
            .filter(|prior| !modal && self.focused_scroll_session(prior));
        self.scroll_state.presented_keyboard_scroll = presented;
    }

    /// Drop every pending step after a failed rebuild.
    pub(crate) fn discard_keyboard_scroll_steps(&mut self) {
        self.queue.scroll.borrow_mut().steps.clear();
    }

    /// Record the session scroller that this frame shows to the user.
    pub(crate) fn keyboard_scroll_rendered(&mut self, success: bool) {
        if !success {
            self.queue
                .scroll
                .borrow_mut()
                .steps
                .retain(|step| step.session.is_none());
            self.scroll_state.presented_keyboard_scroll = None;
            return;
        }
        let presented = self.focused_node().and_then(|owner| {
            let (target, session) = self.keyboard_scroll_session_target(owner)?;
            self.scrollable_scroll_region(self.computed.as_ref()?, owner, target)
                .then_some(())?;
            Some(PresentedKeyboardScroll {
                owner: self.stable(owner)?,
                target: self.stable(target)?,
                session: session.clone(),
            })
        });
        self.scroll_state.presented_keyboard_scroll = presented;
    }

    /// Queue a scroll key for the focused keyboard scroller. Returns `false`
    /// when the focused view does not take the key, so the caller can go on.
    pub(crate) fn keyboard_scroll(&mut self, key: EditKey) -> Result<bool, AppError> {
        if !matches!(
            key,
            EditKey::Up
                | EditKey::Down
                | EditKey::PageUp
                | EditKey::PageDown
                | EditKey::Home
                | EditKey::End
        ) {
            return Ok(false);
        }
        let Some(id) = self.focused_node() else {
            return Ok(false);
        };
        let (Ok(node), Some(binding)) = (self.dom.get(id), self.bindings.get(&id)) else {
            return Ok(false);
        };
        if !self.in_scope(id)
            || !matches!(node.role(), Role::Group | Role::List)
            || !node.is_focusable()
        {
            return Ok(false);
        }
        let Some(owner) = self.stable(id) else {
            return Ok(false);
        };
        let (target, session) = if binding.keyboard_scroll_session.is_some() {
            let Some((target, session)) = self.keyboard_scroll_session_target(id) else {
                return Ok(false);
            };
            let Some(target_key) = self.stable(target) else {
                return Ok(false);
            };
            // A rebuild discards the layout. Then the last rendered frame
            // shows that the session was visible. The next layout supplies
            // the geometry of the scroll.
            let visible = if let Some(computed) = &self.computed {
                self.scrollable_scroll_region(computed, id, target)
            } else {
                self.scroll_state
                    .presented_keyboard_scroll
                    .as_ref()
                    .is_some_and(|prior| {
                        prior.owner == owner
                            && prior.target == target_key
                            && &prior.session == session
                    })
            };
            if !visible {
                return Ok(false);
            }
            let session = session.clone();
            self.scroll_state.presented_keyboard_scroll = Some(PresentedKeyboardScroll {
                owner: owner.clone(),
                target: target_key.clone(),
                session: session.clone(),
            });
            (target_key, Some(session))
        } else if binding.keyboard_scroll_target.is_some() {
            let scrollable = self
                .keyboard_scroll_descendant(id)
                .filter(|target| self.plain_scroll_available(id, *target));
            let Some(target_key) = scrollable.and_then(|target| self.stable(target)) else {
                return Ok(false);
            };
            (target_key, None)
        } else if binding.keyboard_scroll && node.style().clip {
            // Content that fits leaves the keys to focus navigation.
            if !self.plain_scroll_available(id, id) {
                return Ok(false);
            }
            (owner.clone(), None)
        } else {
            return Ok(false);
        };
        // The step runs after the next layout, with the extent of that frame.
        self.queue.scroll.borrow_mut().steps.push(ScrollStep {
            owner,
            target,
            key,
            session,
            requires_focus: true,
        });
        Ok(true)
    }

    /// Whether a pending step still applies to this scroller in this layout.
    fn accepts_scroll_step(
        &self,
        step: &ScrollStep,
        key: &str,
        node: NodeId,
        computed: &ComputedDom,
    ) -> bool {
        // A focus reveal takes precedence if focus moved before this frame.
        if step.target != key
            || (step.requires_focus && self.focused.as_deref() != Some(step.owner.as_str()))
        {
            return false;
        }
        if let Some(session) = &step.session {
            return self
                .matching_scroll_session(&step.owner, &step.target, session)
                .is_some_and(|owner| {
                    if step.requires_focus {
                        self.scrollable_scroll_region(computed, owner, node)
                    } else {
                        Self::visible_scroll_region(computed, owner, node)
                    }
                });
        }
        if step.owner == step.target {
            return true;
        }
        self.dom.by_id(&step.owner).is_some_and(|owner| {
            self.in_scope(owner)
                && self.keyboard_scroll_descendant(owner) == Some(node)
                && Self::visible_scroll_region(computed, owner, node)
        })
    }

    /// Move a scroll container at the next `render`. Returns `false`, and
    /// does nothing, for an unknown id, a node that is not a `clip` scroller
    /// or a non-finite offset.
    pub fn scroll_to(&mut self, id: &str, target: ScrollTarget) -> bool {
        let is_scroller = self
            .dom
            .by_id(id)
            .and_then(|node| self.dom.get(node).ok())
            .is_some_and(|node| node.style().clip);
        if !is_scroller || !finite(target) {
            return false;
        }
        self.queue.scroll_to(id, target);
        true
    }
    /// Scroll state as of the last `render`. `None` before the first render
    /// and for an id that is not a `clip` scroller.
    pub fn scroll_metrics(&self, id: &str) -> Option<ScrollMetrics> {
        self.scroll_state.metrics.get(id).copied()
    }
    /// Run once per frame after layout and the focus reveal. Applies pending
    /// requests, follows the bottom of `stick_to_bottom` containers and
    /// clamps tracked containers. Returns `true` if an offset changed and
    /// the frame needs another layout.
    pub(crate) fn apply_scroll_control(
        &mut self,
        computed: &ComputedDom,
    ) -> Result<bool, AppError> {
        let ScrollRequests {
            positions: requests,
            steps,
        } = std::mem::take(&mut *self.queue.scroll.borrow_mut());
        let mut metrics = BTreeMap::new();
        let mut last_max = BTreeMap::new();
        let mut changed = false;
        let scrollers: Vec<NodeId> = (0..self.dom.len())
            .map(|i| computed.nodes[i].id)
            .filter(|id| {
                self.dom
                    .get(*id)
                    .is_ok_and(|n| n.style().clip && n.stable_id().is_some())
            })
            .collect();
        for node in scrollers {
            let key = self.stable(node).expect("scroller has an ID");
            let stick = self.bindings.get(&node).is_some_and(|b| b.stick);
            let style = self.dom.get(node)?.style().clone();
            let bounds = computed.nodes[node.index()].bounds;
            let content =
                scroll_extent(&self.dom, computed, node).unwrap_or((bounds.width, bounds.height));
            let max = (
                (content.0 - bounds.width).max(0.),
                (content.1 - bounds.height).max(0.),
            );
            let mut offset = (style.scroll_x, style.scroll_y);
            let mut requested = false;
            for (_, request) in requests.iter().filter(|(id, _)| *id == key) {
                offset = match request {
                    Request::Position(ScrollTarget::Top) => (offset.0, 0.),
                    Request::Position(ScrollTarget::Bottom) => (offset.0, max.1),
                    Request::Position(ScrollTarget::Offset { x, y }) => (*x, *y),
                    Request::ChildTop { child, top } => {
                        let Some(child) = self.dom.by_id(child) else {
                            continue;
                        };
                        if !self.scroll_ancestors(child).contains(&node) {
                            continue;
                        }
                        let child = computed.nodes[child.index()].bounds;
                        let y = style.scroll_y + (child.y - bounds.y) - top;
                        if !y.is_finite() {
                            continue;
                        }
                        (offset.0, y)
                    }
                };
                requested = true;
            }
            let keys: Vec<EditKey> = steps
                .iter()
                .filter(|step| self.accepts_scroll_step(step, &key, node, computed))
                .map(|step| step.key)
                .collect();
            let page = (!keys.is_empty())
                .then(|| ScrollPageGeometry::measure(&self.dom, computed, node))
                .flatten();
            if let Some(mut page) = page {
                use AccessibilityScrollDirection::{Down, Up};
                // A container that follows the bottom first follows this
                // layout. Then the keys start from the new bottom.
                let following = stick
                    && !requested
                    && self
                        .scroll_state
                        .last_max
                        .get(&key)
                        .is_none_or(|last| offset.1 >= last - BOTTOM_TOLERANCE);
                if following {
                    offset.1 = max.1;
                }
                for step in keys {
                    let y = offset.1.clamp(0., max.1);
                    page.offset = (offset.0, y);
                    offset.1 = match step {
                        EditKey::PageUp => page.next_offset(Up).map_or(y, |next| next.1),
                        EditKey::PageDown => page.next_offset(Down).map_or(y, |next| next.1),
                        EditKey::Up => y - KEYBOARD_LINE,
                        EditKey::Down => y + KEYBOARD_LINE,
                        EditKey::Home => 0.,
                        EditKey::End => max.1,
                        _ => y,
                    }
                    .clamp(0., max.1);
                }
                requested = true;
            }
            let tracked = stick || self.scroll.contains_key(&key) || requested;
            let mut stuck = false;
            if tracked {
                if stick {
                    stuck = if requested {
                        offset.1 >= max.1 - BOTTOM_TOLERANCE
                    } else {
                        self.scroll_state
                            .last_max
                            .get(&key)
                            .is_none_or(|last| offset.1 >= last - BOTTOM_TOLERANCE)
                    };
                    if stuck {
                        offset.1 = max.1;
                    }
                    last_max.insert(key.clone(), max.1);
                }
                offset = (offset.0.clamp(0., max.0), offset.1.clamp(0., max.1));
                if !stick && !requested {
                    self.nested_layout_clamp(&key, style.scroll_y, offset.1, max.1);
                }
                if offset != (style.scroll_x, style.scroll_y) {
                    let mut style = style;
                    style.scroll_x = offset.0;
                    style.scroll_y = offset.1;
                    self.dom.set_style(node, style)?;
                    self.scroll.insert(key.clone(), offset);
                    changed = true;
                }
            }
            if self.bindings[&node].observe_scroll_geometry
                && self
                    .scroll_state
                    .metrics
                    .get(&key)
                    .map_or((0., 0.), |previous| previous.offset)
                    != offset
            {
                self.animation_request_next = true;
            }
            metrics.insert(
                key,
                ScrollMetrics {
                    offset,
                    content,
                    viewport: (bounds.width, bounds.height),
                    at_bottom: offset.1 >= max.1 - BOTTOM_TOLERANCE,
                    stuck,
                },
            );
        }
        self.scroll_state.last_max = last_max;
        self.scroll_state.metrics = metrics;
        Ok(changed)
    }
}
