//! Focus and reveal requests that an application makes through its `Queue`.
use super::{Application, Queue, Runtime};
use std::{cell::RefCell, rc::Rc};
use surface::Node;

/// The requests that wait for the runtime.
#[derive(Default)]
pub(crate) struct Requests {
    /// The latest focus request, with its number.
    focus: Option<(u64, String)>,
    /// How many focus requests the app has made.
    made: u64,
    reveals: Vec<Reveal>,
    text_selections: Vec<TextSelectionRequest>,
}

pub(crate) type Pending = Rc<RefCell<Requests>>;

/// Target selection for a programmatic text caret/selection request.
pub(crate) enum TextSelectionTarget {
    Range { anchor: usize, cursor: usize },
    End,
}

/// One programmatic text selection or caret placement request.
pub(crate) struct TextSelectionRequest {
    pub(crate) id: String,
    pub(crate) target: TextSelectionTarget,
}

/// One request to scroll a node into view.
pub(crate) struct Reveal {
    pub(crate) target: String,
    pub(crate) every_ancestor: bool,
}

/// A focus request that waits for a text composition to end.
pub(crate) struct DeferredFocus {
    request: u64,
    /// The focus when the request began to wait.
    from: Option<String>,
}

/// The focus requests seen so far. `Runtime::focus_requested_since` compares
/// two of these.
#[derive(Clone, Copy)]
pub(crate) struct FocusRequestMark {
    made: u64,
    accepted: u64,
}

impl<M> Queue<M> {
    /// Ask for keyboard focus on a stable ID. Call it from `update`. The
    /// runtime moves focus after the view rebuild that follows, and reveals
    /// the target on the next frame. Outside an update, the request waits
    /// for the next input or `render`. The runtime moves focus before it
    /// handles that input. So a key press, a shortcut or an activation does
    /// not reach the handler of the old focus.
    ///
    /// The target must be focusable and inside the active modal scope of
    /// the rebuilt view. Any other request is dropped. The runtime does not
    /// keep it for a target that a later rebuild adds. A failed rebuild also
    /// drops it. The latest request replaces an earlier one that still
    /// waits.
    ///
    /// The request wins over the target of `on_press_then_focus` and over
    /// the target of a focus navigation key, if the message of that press
    /// or key made the request.
    ///
    /// A request never ends a text composition. While an IME composition is
    /// pending, the request waits. The runtime applies it when the
    /// composition ends: after the rebuild that a commit causes, or after
    /// the input that cancels the composition. If the user moves focus
    /// while the request waits, the request is dropped. A rebuild that
    /// removes or disables the focused control is not the user: the request
    /// stays and applies.
    pub fn focus(&self, id: &str) {
        let mut requests = self.requests.borrow_mut();
        requests.made = requests.made.wrapping_add(1);
        requests.focus = Some((requests.made, id.to_owned()));
    }

    /// Ask to scroll a node into view without moving focus. The runtime
    /// scrolls after the next layout. It scrolls the nearest ancestor that
    /// has `clip(true)` and a stable ID, and that can scroll towards the
    /// node on an axis on which the node is not fully visible. Other
    /// ancestors are skipped: a clipped card whose content fits, and a
    /// horizontal row that already shows the node inside a vertical page.
    /// An ancestor that the reveal would move by half a logical pixel or
    /// less is also skipped.
    ///
    /// A target that is missing or outside the active modal scope at that
    /// layout is dropped. The runtime does not keep the request for a later
    /// frame. A failed rebuild and a frame that fails also drop the
    /// request. The search stops at the edge of the modal scope and at a
    /// fixed layer.
    ///
    /// A reveal runs after the reveal of a new keyboard focus, and before
    /// the `scroll_to` requests, the page requests and the scroll keys of
    /// the same frame. So a `scroll_to` of the same frame sets the final
    /// position of its scroller, and a page or a key starts from the
    /// revealed position. A focus request and a reveal request of the same
    /// frame both run, also for the same target.
    pub fn reveal(&self, id: &str) {
        self.push_reveal(id, false);
    }

    /// Like [`Self::reveal`], but scroll every scroll ancestor inside the
    /// active modal scope, from the nearest outwards. Use it when an outer
    /// scroller can hide the inner one.
    pub fn reveal_in_all_scroll_ancestors(&self, id: &str) {
        self.push_reveal(id, true);
    }

    fn push_reveal(&self, id: &str, every_ancestor: bool) {
        self.requests.borrow_mut().reveals.push(Reveal {
            target: id.to_owned(),
            every_ancestor,
        });
    }

    /// Programmatically set the selection (or caret, when `anchor == cursor`)
    /// of the text input with stable ID `id`. Byte offsets are clamped to
    /// valid UTF-8 grapheme/character boundaries and the text length.
    ///
    /// Takes effect after the view rebuild (so controlled text updates sync
    /// first) or before the next input or `render`. Ignored if the editor is
    /// missing or currently in an active IME composition.
    pub fn set_text_selection(&self, id: impl Into<String>, anchor: usize, cursor: usize) {
        self.requests
            .borrow_mut()
            .text_selections
            .push(TextSelectionRequest {
                id: id.into(),
                target: TextSelectionTarget::Range { anchor, cursor },
            });
    }

    /// Programmatically move the caret of the text input with stable ID `id`
    /// to the end of its text (collapsing any selection).
    ///
    /// Takes effect after the view rebuild (so controlled text updates such as
    /// autocomplete sync first) or before the next input or `render`. Ignored
    /// if the editor is missing or currently in an active IME composition.
    pub fn move_caret_to_end(&self, id: impl Into<String>) {
        self.requests
            .borrow_mut()
            .text_selections
            .push(TextSelectionRequest {
                id: id.into(),
                target: TextSelectionTarget::End,
            });
    }
}

impl<A: Application> Runtime<A> {
    /// Move focus to the ID the application asked for, if the view allows
    /// it. Returns whether focus moved.
    ///
    /// An empty preedit leaves a replacement range for the commit that the
    /// host sends right after it. Only the next input that is not an IME
    /// event, or the next frame, proves that no commit follows. Pass
    /// `commit_cannot_follow` there, so that a composition the user
    /// cancelled does not hold the request any longer.
    pub(crate) fn settle_focus_request(&mut self, commit_cannot_follow: bool) -> bool {
        let Some((request, target)) = self.queue.requests.borrow().focus.clone() else {
            self.deferred_focus = None;
            return false;
        };
        if self.focused.as_deref() == Some(target.as_str()) {
            // Nothing moves, so a composition in the target can go on.
            self.queue.requests.borrow_mut().focus = None;
            self.deferred_focus = None;
            self.focus_requests_accepted = self.focus_requests_accepted.wrapping_add(1);
            return false;
        }
        let waited = self
            .deferred_focus
            .as_ref()
            .filter(|deferred| deferred.request == request)
            .map(|deferred| deferred.from != self.focused);
        if waited == Some(true) {
            // The user moved focus after the request. The user wins.
            self.queue.requests.borrow_mut().focus = None;
            self.deferred_focus = None;
            return false;
        }
        if self.has_pending_composition() {
            let composing = self.editors.values().any(|editor| editor.is_composing());
            if composing || !commit_cannot_follow {
                // A focus move would end the composition and lose its text.
                if waited.is_none() {
                    self.deferred_focus = Some(DeferredFocus {
                        request,
                        from: self.focused.clone(),
                    });
                }
                return false;
            }
            self.cancel_composition();
        }
        self.queue.requests.borrow_mut().focus = None;
        self.deferred_focus = None;
        let valid = self
            .dom
            .by_id(&target)
            .is_some_and(|id| self.in_scope(id) && self.dom.get(id).is_ok_and(Node::is_focusable));
        if !valid {
            return false;
        }
        self.focus_requests_accepted = self.focus_requests_accepted.wrapping_add(1);
        self.pending_roving_focus = None;
        self.slider_space_owner = None;
        self.window_focus = None;
        self.focus_before_pointer_press = None;
        self.set_focus(Some(target));
        // The previous frame may have revealed this same ID before another
        // control took focus. Reveal it again.
        self.layout_focus = None;
        self.computed = None;
        self.ime_area = None;
        self.text_drag = None;
        true
    }

    pub(crate) fn focus_request_mark(&self) -> FocusRequestMark {
        FocusRequestMark {
            made: self.queue.requests.borrow().made,
            accepted: self.focus_requests_accepted,
        }
    }

    /// Whether the app made a focus request after `mark` that the runtime
    /// applied or still holds. A dropped request does not count.
    pub(crate) fn focus_requested_since(&self, mark: FocusRequestMark) -> bool {
        let requests = self.queue.requests.borrow();
        requests.made != mark.made
            && (self.focus_requests_accepted != mark.accepted || requests.focus.is_some())
    }

    pub(crate) fn take_reveal_requests(&mut self) -> Vec<Reveal> {
        std::mem::take(&mut self.queue.requests.borrow_mut().reveals)
    }

    pub(crate) fn take_text_selection_requests(&mut self) -> Vec<TextSelectionRequest> {
        std::mem::take(&mut self.queue.requests.borrow_mut().text_selections)
    }

    /// A failed rebuild keeps the old view. The requests were for the new one.
    pub(crate) fn discard_app_requests(&mut self) {
        let mut requests = self.queue.requests.borrow_mut();
        requests.focus = None;
        requests.reveals.clear();
        requests.text_selections.clear();
        self.deferred_focus = None;
    }

    /// The user moved focus by a path that does not settle the request
    /// first. The user wins over a request that still waits.
    pub(crate) fn drop_focus_request(&mut self) {
        self.queue.requests.borrow_mut().focus = None;
        self.deferred_focus = None;
        // Nor does an inactive window give back an older focus.
        self.window_focus = None;
    }

    /// A rebuild moved focus: the application removed or disabled the
    /// focused control. The user did not move it, so a request that waits
    /// for a composition still applies.
    pub(crate) fn follow_rebuild_focus(&mut self, before: &Option<String>) {
        if self.focused == *before {
            return;
        }
        if let Some(deferred) = &mut self.deferred_focus {
            if deferred.from == *before {
                deferred.from.clone_from(&self.focused);
            }
        }
    }
}
