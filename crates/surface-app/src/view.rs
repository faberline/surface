//! Declarative view builders and per-node interaction settings.
pub(crate) mod binding;
mod editor;
mod gestures;
mod lifetime;
mod modal;
mod navigation;

pub use lifetime::ViewLifetime;

use crate::{
    captured_drag, context, controls, editor_paint, gesture_input, nested_touch_route,
    pointer_input, scroll_control, slider_pair, AccessibilityPress, CursorStyle, FocusNavigation,
    HorizontalDragSession, KeyPress, KeyboardScrollSession, PointerPoint, Shortcut,
    SliderInputOptions, SliderScale, TextOptions,
};
use std::rc::Rc;
use std::sync::Arc;
use surface::{Color, FillContour, Node, PaintTransform, Rect, Role, TextAlignment};

pub(crate) type ContourPainter = Box<dyn Fn() -> FillContour>;
pub(crate) type PaintTransformPainter = Box<dyn Fn() -> Option<PaintTransform>>;
pub(crate) type SubtreeTransformPainter = Box<dyn Fn(Rect) -> Option<PaintTransform>>;

#[derive(Clone, Copy)]
pub(crate) enum SingleLineVerticalPlacement {
    Top,
    Center,
    Inset(f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaceholderPresentation {
    Always,
    Focused,
    Animated,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyFocusInput {
    Control,
    EditorArrows,
    Editor,
}

pub(crate) enum ModalInitialFocus {
    Target(String),
    FirstIn(String),
}
/// The keyboard scrolling settings of one view. Few views set them, so they
/// are in the rare part of `View`.
#[derive(Default)]
struct KeyboardScroll {
    on: bool,
    target: Option<String>,
    session: Option<KeyboardScrollSession>,
}

impl KeyboardScroll {
    fn is_set(&self) -> bool {
        self.on || self.target.is_some() || self.session.is_some()
    }
}

/// One view of application state. Messages return through `Application::update`.
pub struct View<M> {
    node: Node,
    children: Vec<Self>,
    parked: bool,
    paint_contour: Option<ContourPainter>,
    activate: Option<M>,
    focus_after_activation: Option<String>,
    suppress_repeated_activation: bool,
    menu_keyboard_navigation: bool,
    focus_disabled_menu_item: bool,
    input: Option<Rc<dyn Fn(String) -> M>>,
    text_options: TextOptions,
    single_line_vertical_placement: SingleLineVerticalPlacement,
    single_line_text_alignment: TextAlignment,
    single_line_text_horizontal_inset: f32,
    text_input_placeholder: Option<Arc<(String, Color)>>,
    placeholder_presentation: PlaceholderPresentation,
    value: Option<Rc<dyn Fn(f64) -> M>>,
    accessible_slider_adjustment: bool,
    slider_input: Option<SliderInputOptions>,
    accessible_step: Option<Rc<dyn Fn(bool) -> M>>,
    roving: Option<controls::RovingGroup>,
    dismiss: Option<M>,
    modal_escape: Option<M>,
    modal_dismissal: ModalDismissal,
    block_application_shortcuts: bool,
    dismiss_on_tab: bool,
    cancel_within: Option<M>,
    key: Option<KeyHandler<M>>,
    focus_shortcuts: Vec<Shortcut<String>>,
    key_focus_navigation: Option<KeyFocusNavigationHandler<M>>,
    key_focus_input: KeyFocusInput,
    focus_navigation: Option<controls::FocusNavigationHandler<M>>,
    context: Option<context::ContextHandler<M>>,
    stick: bool,
    observe_scroll_geometry: bool,
    horizontal_touch_scroll: bool,
    vertical_touch_scroll: bool,
    nested_touch_layout_passthrough: bool,
    vertical_scroll: Option<scroll_control::VerticalScrollHandler<M>>,
    horizontal_scroll: Option<scroll_control::HorizontalScrollHandler<M>>,
    cursor: Option<CursorStyle>,
    accessible_activation: bool,
    description: Option<String>,
    focus_after_removal: Vec<String>,
    protect_composition_on_press: bool,
    focus_on_pointer_release: bool,
    accessible_scroll: bool,
    accessible_scroll_pages: bool,
    interaction_suppression: Option<Rc<InteractionSuppression>>,
    visual_overlay: bool,
    modal_layer: Option<ModalLayer>,
    modal_descendants_only: bool,
    modal_panel_opacity: Option<Box<dyn Fn() -> f32>>,
    modal_panel_transform: Option<PaintTransformPainter>,
    subtree_transform: Option<SubtreeTransformPainter>,
    rare: Option<Box<Rare<M>>>,
}
/// The fields that few views set. A view allocates them on first use, so
/// they cost one pointer in a view that sets none of them. This keeps
/// `View` small: an application builds many views on the stack.
struct Rare<M> {
    lifetime: Option<Rc<()>>,
    text_input_paint: Option<editor_paint::Binding>,
    single_line_text_horizontal_bounds: Option<String>,
    multiline_text_viewport: Option<(String, TextAlignment)>,
    text_input_hover_action: Option<String>,
    slider_pair: Option<slider_pair::HorizontalPair>,
    modal_focus_fallback: Option<String>,
    modal_initial_focus: Option<ModalInitialFocus>,
    drag_vertical_touch: Option<(HorizontalDragSession, String)>,
    nested_touch: Option<nested_touch_route::Binding<M>>,
    gestures: gesture_input::Bindings<M>,
    pointer_input: Option<pointer_input::PointerInputHandler<M>>,
    drag_bindings: captured_drag::Bindings<M>,
    keyboard_scroll: KeyboardScroll,
    press_lease: Option<AccessibilityPress<M>>,
    caret_at_end_on_value_change: bool,
    translate_command_keys: bool,
}
impl<M> Default for Rare<M> {
    fn default() -> Self {
        Self {
            lifetime: None,
            text_input_paint: None,
            single_line_text_horizontal_bounds: None,
            multiline_text_viewport: None,
            text_input_hover_action: None,
            slider_pair: None,
            modal_focus_fallback: None,
            modal_initial_focus: None,
            drag_vertical_touch: None,
            nested_touch: None,
            gestures: gesture_input::Bindings::default(),
            pointer_input: None,
            drag_bindings: captured_drag::Bindings::default(),
            keyboard_scroll: KeyboardScroll::default(),
            press_lease: None,
            caret_at_end_on_value_change: false,
            translate_command_keys: false,
        }
    }
}
pub(crate) struct InteractionSuppression {
    pub(crate) focus_fallback: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) enum ModalLayer {
    BackdropParent,
    Panel,
    RetiringBackdropParent,
    RetiringPanel,
}

impl ModalLayer {
    pub(crate) fn is_retiring(self) -> bool {
        matches!(self, Self::RetiringBackdropParent | Self::RetiringPanel)
    }

    pub(crate) fn has_backdrop(self) -> bool {
        matches!(self, Self::BackdropParent | Self::RetiringBackdropParent)
    }
}

/// The implicit inputs that can dismiss an active modal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalDismissal {
    /// Send the dismiss message on Escape and on an outside press.
    #[default]
    EscapeOrOutside,
    /// Send the dismiss message on Escape.
    Escape,
    /// Wait for an explicit action in the modal.
    ActionOnly,
}

/// A key handler. `Some(message)` consumes the press, `None` passes it on.
type KeyHandler<M> = Rc<dyn Fn(&KeyPress) -> Option<M>>;
type NavigationKeyHandler<M> = Rc<dyn Fn(&KeyPress) -> Option<FocusNavigation<M>>>;
type FocusOnlyKeyHandler = Rc<dyn Fn(&KeyPress) -> Option<String>>;

/// A key handler that moves focus, with or without a message.
pub(crate) enum KeyFocusNavigationHandler<M> {
    Navigation(NavigationKeyHandler<M>),
    FocusOnly(FocusOnlyKeyHandler),
}

impl<M> Clone for KeyFocusNavigationHandler<M> {
    fn clone(&self) -> Self {
        match self {
            Self::Navigation(handler) => Self::Navigation(Rc::clone(handler)),
            Self::FocusOnly(handler) => Self::FocusOnly(Rc::clone(handler)),
        }
    }
}
impl<M> View<M> {
    fn rare_mut(&mut self) -> &mut Rare<M> {
        self.rare.get_or_insert_with(Box::default)
    }

    /// An ordinary press ends an earlier lease. A view without the rare
    /// part has none, so this does not allocate it.
    fn clear_press_lease(&mut self) {
        if let Some(rare) = self.rare.as_mut() {
            rare.press_lease = None;
        }
    }

    /// The root node of this view, for builders that wrap views made
    /// elsewhere (a menu reading the IDs and names of its item views).
    pub fn node(&self) -> &Node {
        &self.node
    }

    pub fn new(node: Node) -> Self {
        Self {
            node,
            children: Vec::new(),
            parked: false,
            paint_contour: None,
            activate: None,
            focus_after_activation: None,
            suppress_repeated_activation: false,
            menu_keyboard_navigation: false,
            focus_disabled_menu_item: false,
            input: None,
            text_options: TextOptions::default(),
            single_line_vertical_placement: SingleLineVerticalPlacement::Top,
            single_line_text_alignment: TextAlignment::Left,
            single_line_text_horizontal_inset: 0.,
            text_input_placeholder: None,
            placeholder_presentation: PlaceholderPresentation::Always,
            value: None,
            accessible_slider_adjustment: false,
            slider_input: None,
            accessible_step: None,
            roving: None,
            dismiss: None,
            modal_escape: None,
            modal_dismissal: ModalDismissal::default(),
            block_application_shortcuts: false,
            dismiss_on_tab: false,
            cancel_within: None,
            key: None,
            focus_shortcuts: Vec::new(),
            key_focus_navigation: None,
            key_focus_input: KeyFocusInput::Control,
            focus_navigation: None,
            context: None,
            stick: false,
            observe_scroll_geometry: false,
            horizontal_touch_scroll: false,
            vertical_touch_scroll: false,
            nested_touch_layout_passthrough: false,
            vertical_scroll: None,
            horizontal_scroll: None,
            cursor: None,
            accessible_activation: false,
            description: None,
            focus_after_removal: Vec::new(),
            protect_composition_on_press: false,
            focus_on_pointer_release: false,
            accessible_scroll: false,
            accessible_scroll_pages: false,
            interaction_suppression: None,
            visual_overlay: false,
            modal_layer: None,
            modal_descendants_only: false,
            modal_panel_opacity: None,
            modal_panel_transform: None,
            subtree_transform: None,
            rare: None,
        }
    }
    /// Paint a node-local contour from retained state on each rendered frame.
    /// The contour uses the extended display list and does not change layout,
    /// hit testing, or accessibility. Update the state during animation and
    /// request the next frame. Rebuild the view if any semantic state changes.
    pub fn paint_fill_contour(mut self, paint: impl Fn() -> FillContour + 'static) -> Self {
        self.paint_contour = Some(Box::new(paint));
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
    /// Keep this subtree out of the DOM while its text editors keep their
    /// state. A parked subtree is not laid out, painted, hit, focused or
    /// exposed to accessibility. Each enabled text input in it keeps its
    /// editor (text, selection and undo history) under its stable ID, so the
    /// state is still there when the same input is mounted again. Use it
    /// for a pane that is hidden for a while, such as an inactive tab.
    ///
    /// A focused input that is parked loses focus, and its pending
    /// composition is canceled. An enabled parked text input needs a stable
    /// ID, and that ID must be unique among parked and mounted nodes. A
    /// disabled input, or one that the next view no longer contains,
    /// releases its editor. The application root cannot be parked: the view
    /// is then rejected with `DomError::InvalidTree`.
    pub fn parked(mut self) -> Self {
        self.parked = true;
        self
    }
    pub fn on_press(mut self, message: M) -> Self {
        self.activate = Some(message);
        self.clear_press_lease();
        self
    }
    /// Send a message when this control is activated, then focus `target` if
    /// the message mounts it inside the active scope. Pointer, keyboard and
    /// accessibility activation use the same path. Disabled controls cannot
    /// activate. This method also preserves active text composition.
    pub fn on_press_then_focus(mut self, message: M, target: impl Into<String>) -> Self {
        self.activate = Some(message);
        self.clear_press_lease();
        self.focus_after_activation = Some(target.into());
        self.protect_composition_on_press = true;
        self
    }
    /// Ignore held Enter repeats for this control's default press. Space
    /// activates once on release. Focused key handlers and scoped shortcuts
    /// take precedence. Text inputs keep their normal key behavior.
    pub fn suppress_repeated_activation(mut self) -> Self {
        self.suppress_repeated_activation = true;
        self
    }
    /// Keep an explicitly disabled `Role::MenuItem` reachable with keyboard
    /// navigation and accessibility focus. It still cannot be pressed.
    /// The item needs a stable ID and keeps its authored Tab eligibility.
    /// An item made disabled by an ancestor keeps the normal disabled behavior.
    pub fn focus_disabled_menu_item(mut self) -> Self {
        self.focus_disabled_menu_item = true;
        self
    }
    fn permits_disabled_menu_focus(&self) -> bool {
        self.focus_disabled_menu_item && self.node.role() == Role::MenuItem
    }
    /// When the focused control is removed or disabled, move focus to an
    /// enabled target in the same scope. This does not press the target.
    pub fn restore_focus_on_removal(mut self, target: impl Into<String>) -> Self {
        self.focus_after_removal = vec![target.into()];
        self
    }

    /// Give focusable views in this subtree a fallback when removed or disabled.
    /// The runtime tries the view's own target first. It then tries this
    /// fallback if the first target cannot receive focus in the current scope.
    pub fn restore_focus_in_subtree_on_removal(mut self, target: impl Into<String>) -> Self {
        fn apply<M>(view: &mut View<M>, target: &str) {
            if (view.node.is_focusable() || view.permits_disabled_menu_focus())
                && !view.focus_after_removal.iter().any(|id| id == target)
            {
                view.focus_after_removal.push(target.to_owned());
            }
            for child in &mut view.children {
                apply(child, target);
            }
        }
        apply(&mut self, &target.into());
        self
    }

    /// Keep this subtree in layout and paint while excluding it from
    /// pointer input, focus traversal and accessibility actions.
    ///
    /// When a focused descendant becomes unavailable, move focus to the
    /// given stable ID if it can receive focus in the current scope.
    /// An outer suppression governs any nested subtrees it covers.
    pub fn without_interaction(mut self, focus_fallback: Option<&str>) -> Self {
        self.interaction_suppression = Some(Rc::new(InteractionSuppression {
            focus_fallback: focus_fallback.map(str::to_owned),
        }));
        self
    }
    /// Paint this subtree above ordinary content and below modal paint layers.
    /// The overlay and its descendants stay out of input, focus and
    /// accessibility. This does not open a focus scope.
    pub fn visual_overlay(mut self) -> Self {
        self.visual_overlay = true;
        self.without_interaction(None)
    }

    /// Report whether this control opens or collapses a panel.
    pub fn disclosure_expanded(mut self, expanded: bool) -> Self {
        self.node = self.node.disclosure_expanded(expanded);
        self
    }
    /// Mark this button as a menu trigger and report whether its menu is open.
    pub fn menu_expanded(mut self, expanded: bool) -> Self {
        self.node = self.node.menu_expanded(expanded);
        self
    }
    /// Keep the pressed state layer on this menu trigger while its menu is open.
    pub fn press_layer_while_menu_open(mut self) -> Self {
        self.node = self.node.press_layer_while_menu_open();
        self
    }
    /// Enable Up and Down on a closed menu button, or next-letter navigation
    /// within a roving menu. Apply this to the button and each menu panel.
    pub fn menu_keyboard_navigation(mut self) -> Self {
        self.menu_keyboard_navigation = true;
        self
    }
    /// Report current-page state without making the control a toggle.
    pub fn current_page(mut self, current: bool) -> Self {
        self.node = self.node.current_page(current);
        self
    }
    /// Let a platform accessibility action invoke this view's press binding.
    pub fn accessible_activation(mut self) -> Self {
        self.accessible_activation = true;
        self
    }
    /// Bind a press that a platform accessibility host can keep across
    /// rebuilds. The control sends the handle's message like
    /// [`Self::on_press`] and offers the press to accessibility clients
    /// like [`Self::accessible_activation`]. This replaces an earlier
    /// `on_press`.
    ///
    /// While each new view binds the same handle to the same stable ID and
    /// role, and the control stays enabled and visible outside a modal
    /// scope, its [`crate::AccessibilityActivationTarget::press_identity`] stays
    /// the same. A host can then keep one native control for it, for
    /// example a Stop button beside text that changes many times a second.
    ///
    /// Create a new handle when the operation or its permission changes.
    /// A pointer press that is held while a rebuild binds another handle
    /// is dropped, so its release cannot run the new operation. The
    /// application must still check that the operation is current when the
    /// message arrives.
    pub fn on_accessible_press(mut self, press: AccessibilityPress<M>) -> Self
    where
        M: Clone,
    {
        self.activate = Some(press.message().clone());
        self.rare_mut().press_lease = Some(press);
        self.accessible_activation = true;
        self
    }
    /// Use a visible tooltip in the current scope to describe this view.
    /// The target ID refers to a `Role::Tooltip` view.
    pub fn described_by(mut self, target: impl Into<String>) -> Self {
        self.description = Some(target.into());
        self
    }
    /// Let a platform accessibility action reveal this view without pressing it.
    pub fn accessibility_scroll_into_view(mut self) -> Self {
        self.accessible_scroll = true;
        self
    }
    /// Let a platform accessibility action scroll this viewport by one page.
    pub fn accessibility_scroll_pages(mut self) -> Self {
        self.accessible_scroll_pages = true;
        self
    }
    /// Leave the current editor and its pending IME replacement in place
    /// when primary or secondary click, Tab navigation, or normal
    /// activation would enter this control during composition.
    ///
    /// Use this on controls that hide the editor. A press is ignored until
    /// the user finishes or cancels composition. If layout is invalidated,
    /// pointer presses wait for fresh geometry while an enabled protected
    /// control is in scope. Accessibility actions already protect
    /// composition without this option.
    pub fn protect_composition_on_press(mut self) -> Self {
        self.protect_composition_on_press = true;
        self
    }
    /// Keep focus in the current control until a pointer release activates
    /// this view. A point-drag view with this option takes focus on an accepted
    /// tap. A completed drag keeps its previous focus.
    pub fn focus_on_pointer_release(mut self) -> Self {
        self.focus_on_pointer_release = true;
        self
    }

    /// Bind a slider value or an opted-in adjustable Group.
    pub fn on_value(mut self, handler: impl Fn(f64) -> M + 'static) -> Self {
        self.value = Some(Rc::new(handler));
        self
    }
    /// Offer native accessibility adjustment on a visible, enabled slider.
    ///
    /// The slider needs a valid range and [Self::on_value]. SetValue and the
    /// available directional steps use the slider's normal snapping policy.
    /// Adjusting through this path does not move keyboard focus.
    pub fn accessible_slider_adjustment(mut self) -> Self {
        self.accessible_slider_adjustment = true;
        self
    }
    /// Use explicit horizontal input rules for this Slider. The rendered
    /// rail spans the node's bounds inside its padding.
    pub fn with_slider_input(mut self, options: SliderInputOptions) -> Self {
        self.slider_input = Some(options);
        self.node = self.node.with_slider_vertical(false);
        self
    }
    /// Use vertical slider input, with the minimum at the bottom. The
    /// rail spans the node's vertical bounds inside its padding.
    ///
    /// Pair this with a vertical view. Up and Right increase the value.
    /// Down and Left decrease it. Locale does not reverse these keys.
    pub fn with_vertical_slider_input(mut self, scale: SliderScale) -> Self {
        self.slider_input = Some(SliderInputOptions {
            scale,
            reverse_horizontal: false,
        });
        self.node = self.node.with_slider_vertical(true);
        self
    }
    /// Bind two ordered Slider children to one horizontal rail.
    ///
    /// Use a stable named Group with a local passive rail and distinct
    /// lower and upper Slider children in that authored order. The rail is
    /// a noninteractive Group leaf. Both sliders use the same full numeric
    /// range and horizontal input policy.
    /// Author canonical values with the lower value no greater than the upper.
    /// Disable both thumbs together via the owner. The ordinary setters and
    /// accessibility actions use the peer value as the current limit.
    /// Both enabled thumbs remain separate Tab stops inside roving groups.
    /// Place the rail and the two positive-size hit targets inside the owner.
    /// A press chooses a thumb by distance on the rail. When the pointer
    /// lands close to both centers, horizontal movement chooses the thumb on
    /// that logical side.
    pub fn with_horizontal_slider_pair(
        mut self,
        rail_id: impl Into<String>,
        lower_id: impl Into<String>,
        upper_id: impl Into<String>,
    ) -> Self {
        self.rare_mut().slider_pair = Some(slider_pair::HorizontalPair {
            rail: rail_id.into(),
            lower: lower_id.into(),
            upper: upper_id.into(),
        });
        self
    }
    /// Handle native Increment (`true`) or Decrement (`false`) directly.
    ///
    /// Use this on an adjustable Group with [Self::on_value] to allow custom
    /// steps at its bounds. A current numeric value is required. SetValue
    /// still uses the authored numeric range and [Self::on_value].
    pub fn on_accessible_step(mut self, handler: impl Fn(bool) -> M + 'static) -> Self {
        self.accessible_step = Some(Rc::new(handler));
        self
    }

    /// Handle a secondary press (right click, or Control+click on macOS)
    /// on this node or any descendant that has no handler of its own. The
    /// handler gets the point in logical window pixels and returns the
    /// message to post, usually one that opens a menu there. A secondary
    /// press does not focus, press or move a text cursor. The web host
    /// sends no secondary press. See `docs/context-menu.md`.
    pub fn on_context_menu(mut self, handler: impl Fn(PointerPoint) -> M + 'static) -> Self {
        self.context = Some(Rc::new(handler));
        self
    }

    /// The mouse cursor over this node. It does not change the DOM, layout
    /// or display list. Read it with `Runtime::cursor_at`.
    pub fn cursor(mut self, cursor: CursorStyle) -> Self {
        self.cursor = Some(cursor);
        self
    }
}
