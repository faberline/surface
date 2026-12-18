//! Modal layers, dismissal and focus restoration.

use super::{ModalDismissal, ModalInitialFocus, ModalLayer, View};
use surface::{Node, PaintTransform, Rect};

impl<M> View<M> {
    /// Trap focus in this panel, dismiss on Escape/outside click, then restore focus.
    pub fn modal(mut self, dismiss: M) -> Self {
        self.dismiss = Some(dismiss);
        self
    }
    /// Open a modal without a backdrop, such as a fixed menu. This panel
    /// and its descendants form one layer above background content.
    pub fn modal_overlay(mut self, dismiss: M) -> Self {
        self.dismiss = Some(dismiss);
        self.modal_layer = Some(ModalLayer::Panel);
        self.modal_descendants_only = false;
        self
    }
    /// Open an overlay whose transparent layout wrapper is not a pointer
    /// boundary. The wrapper must not itself be an interactive control.
    /// Interactive descendants and painted or scrollable positioned
    /// descendants still count as inside the overlay.
    pub fn modal_overlay_descendants(self, dismiss: M) -> Self {
        let mut overlay = self.modal_overlay(dismiss);
        overlay.modal_descendants_only = true;
        overlay
    }
    /// Keep a departing panel at its authored modal paint position. It takes
    /// no input, focus or accessibility actions, and it does not open a
    /// modal focus scope. Remove it when the exit paint is finished.
    pub fn retiring_modal_overlay(mut self) -> Self {
        self.dismiss = None;
        self.visual_overlay = false;
        self.modal_layer = Some(ModalLayer::RetiringPanel);
        self.without_interaction(None)
    }

    /// Retain an outgoing modal and its backdrop at their modal paint
    /// position. Neither surface can receive input, focus or accessibility
    /// actions. Remove the retained view when exit paint is finished.
    pub fn retiring_modal_with_backdrop(self, backdrop: Node) -> Self {
        let mut panel = self.retiring_modal_overlay();
        panel.modal_layer = Some(ModalLayer::RetiringBackdropParent);
        Self::new(backdrop)
            .children([panel])
            .without_interaction(None)
    }

    /// Give an explicitly layered modal panel isolated opacity when using
    /// `Runtime::render_extended`. Attach this to the panel before wrapping
    /// it in a backdrop. The backdrop and other modal layers paint separately.
    ///
    /// The painter runs each frame without changing layout or semantics.
    /// Return a finite opacity. Values below zero are transparent, and
    /// values of one or more and nonfinite inputs leave the panel opaque.
    pub fn paint_modal_panel_opacity(mut self, opacity: impl Fn() -> f32 + 'static) -> Self {
        self.modal_panel_opacity = Some(Box::new(opacity));
        self
    }

    /// Map the explicitly layered panel paint in `Runtime::render_extended`.
    /// Attach the painter to the panel before wrapping it in a backdrop.
    /// The backdrop and separate modal layers keep their own paint.
    ///
    /// The painter runs each frame. This leaves layout, hit testing, focus
    /// and accessibility unchanged. Return `None` to leave paint untransformed.
    /// Invalid transforms are ignored. A transform and an independently
    /// authored panel opacity share one group with their opacities multiplied.
    pub fn paint_modal_panel_transform(
        mut self,
        transform: impl Fn() -> Option<PaintTransform> + 'static,
    ) -> Self {
        self.modal_panel_transform = Some(Box::new(transform));
        self
    }

    /// Transform the paint of a contiguous nonmodal subtree in an extended display list.
    ///
    /// The callback leaves layout, hit testing, focus, and accessibility unchanged.
    /// Return `None` to leave the paint at its authored position. A split subtree or
    /// one overlapping another paint group leaves the existing paint order intact.
    pub fn paint_subtree_transform(
        mut self,
        transform: impl Fn() -> Option<PaintTransform> + 'static,
    ) -> Self {
        self.subtree_transform = Some(Box::new(move |_| transform()));
        self
    }

    /// Like [`Self::paint_subtree_transform`]. The painter receives this
    /// view's measured bounds in the current frame.
    pub fn paint_subtree_transform_with_bounds(
        mut self,
        transform: impl Fn(Rect) -> Option<PaintTransform> + 'static,
    ) -> Self {
        self.subtree_transform = Some(Box::new(transform));
        self
    }

    /// Set which implicit inputs send this modal's dismiss message.
    /// The active modal still blocks interaction with the page behind it.
    pub fn modal_dismissal(mut self, policy: ModalDismissal) -> Self {
        self.modal_dismissal = policy;
        self
    }
    /// Use this message for Escape while this view owns the active modal
    /// scope. The configured `ModalDismissal` policy must allow Escape.
    /// Outside presses continue to use the ordinary modal dismiss message.
    pub fn modal_escape_with(mut self, message: M) -> Self {
        self.modal_escape = Some(message);
        self
    }

    /// Keep matched application-wide shortcuts in the active modal scope.
    /// The modal and its nested panels consume those chords without sending their global
    /// messages. Focused controls and their scoped key handlers run first.
    pub fn block_application_shortcuts(mut self) -> Self {
        self.block_application_shortcuts = true;
        self
    }

    /// Let Tab and Shift+Tab dismiss this modal menu. The same key continues
    /// traversal from the restored opener when only this scope closes.
    pub fn dismiss_modal_on_tab(mut self) -> Self {
        self.dismiss_on_tab = true;
        self
    }
    /// Preserve focus when this modal closes and its opener is gone. First
    /// try the previously focused control if it still exists in the scope
    /// below the modal, then try the given stable ID in that scope.
    pub fn modal_focus_fallback(mut self, target: impl Into<String>) -> Self {
        self.rare_mut().modal_focus_fallback = Some(target.into());
        self
    }
    /// Prefer a focusable descendant with this stable ID on modal entry.
    /// If it is unavailable, use the first reachable control.
    pub fn modal_initial_focus(mut self, target: impl Into<String>) -> Self {
        self.rare_mut().modal_initial_focus = Some(ModalInitialFocus::Target(target.into()));
        self
    }
    /// Start at the first enabled Tab stop within this named group on modal
    /// entry. If the group has no available control, use the modal's first
    /// reachable control.
    pub fn modal_initial_focus_in(mut self, group: impl Into<String>) -> Self {
        self.rare_mut().modal_initial_focus = Some(ModalInitialFocus::FirstIn(group.into()));
        self
    }
    /// Wrap this modal panel in its backdrop. Keep owned popups inside the
    /// panel's view subtree so the runtime can resolve their current owner.
    /// The panel needs a stable ID for focus and dismissal.
    pub fn modal_with_backdrop(mut self, backdrop: Node, dismiss: M) -> Self {
        self.dismiss = Some(dismiss);
        self.modal_layer = Some(ModalLayer::BackdropParent);
        self.modal_descendants_only = false;
        Self::new(backdrop).children([self])
    }
}
