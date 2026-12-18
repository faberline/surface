//! Platform-independent Rust application state and input routing.
mod accessibility;
mod app_requests;
mod appearance;
#[cfg(feature = "bridge")]
mod bridge;
mod captured_drag;
mod caret_blink;
mod cell_grid_fit;
mod color_spring;
mod context;
mod controls;
mod cursor;
#[cfg(feature = "devtools")]
mod devtools;
#[cfg(feature = "devtools")]
pub mod devtools_input;
#[cfg(feature = "devtools")]
pub mod devtools_wait;
mod dispatch_context;
mod display_contrast;
mod drag_motion;
mod editing;
mod editing_runtime;
mod editor_paint;
mod focus_scroll;
mod frame_input;
mod frame_paint;
mod gesture_input;
mod grid_navigation;
mod host_preferences;
mod key_stroke;
mod keys;
mod layout_report;
mod motion;
mod nested_touch;
mod nested_touch_route;
#[cfg(feature = "devtools")]
mod paint_export;
mod placeholder_motion;
mod pointer_input;
mod press_ripple;
#[cfg(feature = "devtools")]
pub mod replay;
mod scroll_control;
mod scrollbar;
mod slider;
mod slider_pair;
mod snapshot;
mod split_pane;
mod touch_fling;
mod touch_scroll;
#[cfg(feature = "devtools")]
pub mod trace;
mod virtual_list;
mod window_focus;
pub use accessibility::{
    AccessibilityActivationResult, AccessibilityActivationTarget, AccessibilityAdjustment,
    AccessibilityAdjustmentResult, AccessibilityAdjustmentTarget, AccessibilityFocusResult,
    AccessibilityFocusTarget, AccessibilityFrame, AccessibilityFrameId, AccessibilityNode,
    AccessibilityPress, AccessibilityPressIdentity, AccessibilityScrollDirection,
    AccessibilityScrollPageTarget, AccessibilityScrollResult, AccessibilityScrollTarget,
};
pub use appearance::Appearance;
pub use captured_drag::{
    HorizontalDrag, HorizontalDragSession, PointDrag, PointDragLayout, PointDragSession,
    PointDragTarget, VerticalDrag, VerticalDragSession,
};
pub use color_spring::ColorSpring as FastEffectsColor;
pub use context::PointerPoint;
pub use controls::{FocusNavigation, Roving};
pub use cursor::CursorStyle;
pub use dispatch_context::{input_scope_epoch, input_time_ms, view_viewport};
pub use display_contrast::{DisplayContrast, SystemColorPair, SystemContrastColors};
pub use editing::{
    utf16_to_utf8, utf8_to_utf16, Composition, EditKey, ImeEvent, TextEditor, TextOptions,
    TextSelection,
};
pub use editing_runtime::InputSnapshot;
pub use editor_paint::{TextInputBoundaryMotion, TextInputLabelMotion};
pub use frame_input::{
    FrameInput, FramePress, FramePressPhase, InputAnimationUpdate, TouchContact,
};
pub use gesture_input::{GesturePhase, MagnifyInput, ScrollInput};
pub use host_preferences::{HostPreferences, TextDirection};
pub use key_stroke::{KeyOutcome, KeyStroke};
pub use keys::{Key, KeyPress, Modifiers, Shortcut, TextAction};
pub use layout_report::{LayoutReport, NodeGeometry};
pub use motion::{SpatialMotion, ToggleMotion, ToggleSpring};
pub use nested_touch::{
    NestedTouchBounds, NestedTouchMotion, NestedTouchOrder, NestedTouchPosition, NestedTouchResult,
};
pub use nested_touch_route::{NestedSheetBounds, NestedSheetEvent, NestedTouchSession};
#[cfg(feature = "devtools")]
pub use paint_export::{AttributedOp, PaintExport, PaintOwner, PAINT_SCHEMA};
pub use pointer_input::{PointerButton, PointerInput, PointerPhase};
pub use scroll_control::{
    HorizontalScroll, HorizontalScrollResponse, KeyboardScrollSession, ScrollMetrics, ScrollPage,
    ScrollTarget, VerticalScroll, VerticalScrollResponse,
};
pub use scrollbar::ScrollbarVisibility;
pub use slider::{SliderInputOptions, SliderScale};
pub use snapshot::{DomExport, EditingSnapshot, InteractionSnapshot};
pub use split_pane::{SplitAxis, SplitPane, SplitPaneState};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet, VecDeque},
    rc::Rc,
    sync::Arc,
};
use surface::{
    Color, ComputedDom, DisplayList, DomError, ExtendedDisplayList, FillContour, LayoutEngine,
    LayoutError, MicroDom, Node, NodeId, PaintTransform, Rect, Role, TextAlignment, TextMeasurer,
};
pub use virtual_list::{
    VirtualList, VirtualListEvent, VirtualListOptions, VirtualListState, VirtualWindow,
};

type ContourPainter = Box<dyn Fn() -> FillContour>;
type PaintTransformPainter = Box<dyn Fn() -> Option<PaintTransform>>;
type SubtreeTransformPainter = Box<dyn Fn(Rect) -> Option<PaintTransform>>;

#[derive(Clone, Copy)]
enum SingleLineVerticalPlacement {
    Top,
    Center,
    Inset(f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlaceholderPresentation {
    Always,
    Focused,
    Animated,
}

pub use editor_paint::TextInputPaintState;

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyFocusInput {
    Control,
    EditorArrows,
    Editor,
}

enum ModalInitialFocus {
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
struct InteractionSuppression {
    focus_fallback: Option<String>,
}

#[derive(Clone, Copy)]
enum ModalLayer {
    BackdropParent,
    Panel,
    RetiringBackdropParent,
    RetiringPanel,
}

impl ModalLayer {
    fn is_retiring(self) -> bool {
        matches!(self, Self::RetiringBackdropParent | Self::RetiringPanel)
    }

    fn has_backdrop(self) -> bool {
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
enum KeyFocusNavigationHandler<M> {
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

    /// Paint this passive subtree only when its sibling text input matches.
    /// The editor and decoration must share an immediate parent. The rule
    /// keeps the decoration allocated at its measured size in both phases.
    pub fn paint_when_text_input(
        self,
        editor_id: impl Into<String>,
        predicate: impl Fn(TextInputPaintState) -> bool + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Visibility(Box::new(predicate)),
        )
    }

    /// Paint a passive label in a color derived from its sibling editor.
    /// Returning `None` omits the branch while preserving its layout.
    pub fn paint_text_input_foreground(
        self,
        editor_id: impl Into<String>,
        color: impl Fn(TextInputPaintState) -> Option<Color> + 'static,
    ) -> Self {
        self.with_text_input_paint(editor_id, editor_paint::Effect::Foreground(Box::new(color)))
    }

    /// Move this passive label between the measured resting and floating positions.
    /// Both text nodes and the editor share an immediate parent. The labels
    /// carry the same text and remain outside focus and accessibility.
    pub fn animate_text_input_label(
        self,
        editor_id: impl Into<String>,
        resting_label: impl Into<String>,
        alignment: TextAlignment,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Label {
                resting: resting_label.into(),
                color_motion: None,
                alignment,
                color: Box::new(color),
            },
        )
    }

    /// Move this passive label between its measured positions and animate its color.
    /// Use the passive fallback when either position has no area. All three labels
    /// share the editor's immediate parent, text and color motion. The fallback
    /// stays at its measured position. Pass the theme's background and label
    /// colors as `palette` so a theme change settles the color immediately.
    pub fn animate_text_input_label_with_fallback(
        self,
        editor_id: impl Into<String>,
        resting_label: impl Into<String>,
        fallback_label: impl Into<String>,
        palette: &[Color],
        alignment: TextAlignment,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
    ) -> Self {
        self.animate_text_input_label_with_fallback_paint(
            editor_id,
            resting_label,
            (fallback_label, None),
            palette,
            alignment,
            color,
        )
    }

    /// Like [Self::animate_text_input_label_with_fallback], with a fixed ink
    /// for the fallback when it sits on a different background.
    pub fn animate_text_input_label_with_fallback_paint(
        self,
        editor_id: impl Into<String>,
        resting_label: impl Into<String>,
        (fallback_label, fallback_ink): (impl Into<String>, Option<Color>),
        palette: &[Color],
        alignment: TextAlignment,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Label {
                resting: resting_label.into(),
                color_motion: Some(editor_paint::LabelColorMotion {
                    fallback: fallback_label.into(),
                    fallback_ink,
                    palette: palette.into(),
                }),
                alignment,
                color: Box::new(color),
            },
        )
    }

    /// Paint an outline using the same presented geometry as its moving label.
    /// No label pose is available when the measured label slots are empty.
    pub fn paint_text_input_label_outline(
        self,
        editor_id: impl Into<String>,
        label_id: impl Into<String>,
        painter: impl Fn(TextInputPaintState, Rect, Option<TextInputLabelMotion>) -> Option<FillContour>
            + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::LabelContour {
                label: label_id.into(),
                paint: Box::new(painter),
            },
        )
    }

    /// Paint a boundary with retained width and color outside the editor's layout.
    /// Give the boundary and its sibling editor stable IDs. An optional label
    /// supplies the same measured pose used by its own paint. The contour
    /// receives the boundary's global bounds and returns local points.
    pub fn animate_text_input_boundary(
        self,
        editor_id: impl Into<String>,
        label_id: Option<&str>,
        motion: TextInputBoundaryMotion<'_>,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
        paint: impl Fn(Rect, Option<TextInputLabelMotion>, f32, Color) -> Option<FillContour> + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Boundary(editor_paint::Boundary {
                label: label_id.map(str::to_owned),
                widths: motion.widths,
                width_spring: motion.width_spring,
                palette: motion.palette.into(),
                color: Box::new(color),
                paint: Box::new(paint),
            }),
        )
    }

    /// Paint a node-local contour using the sibling editor's rendered state.
    /// The optional reference supplies its global bounds when it shares the
    /// same immediate parent, including when its paint is hidden.
    pub fn paint_text_input_contour(
        self,
        editor_id: impl Into<String>,
        reference_id: Option<&str>,
        painter: impl Fn(TextInputPaintState, Option<Rect>) -> Option<FillContour> + 'static,
    ) -> Self {
        self.paint_text_input_contour_with_bounds(editor_id, reference_id, move |state, _, rect| {
            painter(state, rect)
        })
    }

    /// Paint a sibling editor's decoration when its own frame differs from the
    /// editor's frame. The second argument gives the decoration's global
    /// bounds. The third gives the optional sibling reference's global bounds.
    /// Return a contour in the decoration's local coordinates.
    pub fn paint_text_input_contour_with_bounds(
        self,
        editor_id: impl Into<String>,
        reference_id: Option<&str>,
        painter: impl Fn(TextInputPaintState, Rect, Option<Rect>) -> Option<FillContour> + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Contour {
                reference: reference_id.map(str::to_owned),
                paint: Box::new(painter),
            },
        )
    }

    fn with_text_input_paint(
        mut self,
        editor_id: impl Into<String>,
        effect: editor_paint::Effect,
    ) -> Self {
        self.rare_mut().text_input_paint = Some(editor_paint::Binding {
            editor: editor_id.into(),
            effect,
        });
        if self.interaction_suppression.is_none() {
            self.without_interaction(None)
        } else {
            self
        }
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
    /// Ignore held Enter repeats for this control's default press. A held
    /// Space acts once on every control, on release. Focused key handlers and scoped shortcuts take precedence. Text
    /// inputs keep their normal key behavior.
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
    /// Track horizontal motion after the pointer passes the drag threshold.
    pub fn on_horizontal_drag(
        self,
        session: HorizontalDragSession,
        update: impl Fn(HorizontalDrag) -> M + 'static,
    ) -> Self {
        self.on_horizontal_drag_with_bounds(session, move |drag, _| update(drag))
    }
    /// Track a horizontal drag and report the region's rendered bounds at
    /// the primary press. The original unclipped bounds stay fixed across
    /// moves, rebuilds, and release or cancellation. Use them when the
    /// gesture's anchor depends on the measured size of a moving region.
    pub fn on_horizontal_drag_with_bounds(
        mut self,
        session: HorizontalDragSession,
        update: impl Fn(HorizontalDrag, Rect) -> M + 'static,
    ) -> Self {
        self.rare_mut()
            .drag_bindings
            .set_horizontal(session, update);
        self
    }

    /// Track vertical motion after the pointer passes the drag threshold.
    /// Use this on a dedicated handle to leave content scrolling separate.
    pub fn on_vertical_drag(
        self,
        session: VerticalDragSession,
        update: impl Fn(VerticalDrag) -> M + 'static,
    ) -> Self {
        self.on_vertical_drag_with_bounds(session, move |drag, _| update(drag))
    }

    /// Track a vertical drag and report the region's rendered bounds at the
    /// primary press. The original unclipped bounds stay fixed across moves,
    /// rebuilds, and release or cancellation. When the region has both bindings,
    /// the dominant axis at the drag threshold chooses one gesture.
    pub fn on_vertical_drag_with_bounds(
        mut self,
        session: VerticalDragSession,
        update: impl Fn(VerticalDrag, Rect) -> M + 'static,
    ) -> Self {
        self.rare_mut().drag_bindings.set_vertical(session, update);
        self
    }

    /// Capture a primary pointer's two coordinates in this view. A tap
    /// releases over the same visible owner. A drag beyond the threshold
    /// keeps the down-time bounds and can continue outside the view.
    /// This binding owns physical release and takes precedence over axis
    /// bindings on the same view. Point events preserve current focus.
    /// Returning `None` sends no message.
    pub fn on_point_drag_with_bounds(
        mut self,
        session: PointDragSession,
        update: impl Fn(PointDrag, Rect) -> Option<M> + 'static,
    ) -> Self {
        self.rare_mut()
            .drag_bindings
            .set_point(session, None, move |event, bounds, _| update(event, bounds));
        self
    }

    /// Capture a point drag and measure selected stable IDs after each render.
    /// The update from pointer down receives the original owner bounds and
    /// the latest successfully rendered geometry. This covers a scroll between
    /// the last move and release, including when a rebuild has retired the
    /// live layout. Retain the session and change it to replace the operation.
    pub fn on_point_drag_with_layout(
        mut self,
        session: PointDragSession,
        ids: Rc<[String]>,
        update: impl Fn(PointDrag, Rect, &PointDragLayout) -> Option<M> + 'static,
    ) -> Self {
        self.rare_mut().drag_bindings.set_point(
            session,
            Some(ids),
            move |event, bounds, layout| update(event, bounds, layout?),
        );
        self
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
    /// scope, its [`AccessibilityActivationTarget::press_identity`] stays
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
    pub fn on_input(mut self, handler: impl Fn(String) -> M + 'static) -> Self {
        self.input = Some(Rc::new(handler));
        self
    }
    pub fn text_options(mut self, options: TextOptions) -> Self {
        self.text_options = options;
        self
    }

    /// Place a collapsed caret at the end when the application sets a new
    /// value on this text input.
    ///
    /// User edits keep their normal caret position because the editor already
    /// holds the resulting value. Without this option, syncing a new value
    /// keeps the previous caret offset clamped to the new text.
    pub fn caret_at_end_on_value_change(mut self) -> Self {
        self.rare_mut().caret_at_end_on_value_change = true;
        self
    }

    /// Center a single-line editor's text and caret within its content box.
    /// The focus outline, hit target and multiline layout stay the same.
    pub fn center_single_line_text(mut self) -> Self {
        self.single_line_vertical_placement = SingleLineVerticalPlacement::Center;
        self
    }

    /// Place a single line below the top of its padded content box, in logical
    /// pixels. The inset leaves room for the measured text line when possible.
    /// Negative and non-finite insets use zero. The last vertical placement
    /// builder wins. The full hit target and multiline layout stay the same.
    pub fn inset_single_line_text_from_top(mut self, inset: f32) -> Self {
        let inset = if inset.is_finite() { inset.max(0.) } else { 0. };
        self.single_line_vertical_placement = SingleLineVerticalPlacement::Inset(inset);
        self
    }

    /// Align a single-line editor's text, placeholder, and caret to the right.
    /// Long values scroll to keep the caret visible. The hit target and the
    /// shaped order of the text use the same rules as other editors.
    pub fn right_align_single_line_text(self) -> Self {
        self.single_line_text_alignment(TextAlignment::Right)
    }

    /// Align a single-line editor's text, placeholder and caret horizontally.
    /// Overflowing text scrolls to the caret. Multiline editors use their own viewport.
    pub fn single_line_text_alignment(mut self, alignment: TextAlignment) -> Self {
        self.single_line_text_alignment = alignment;
        self
    }

    /// Inset the content on both sides of a single-line editor. The focus
    /// outline, hit target, and vertical placement keep their original bounds.
    pub fn inset_single_line_text_horizontally(mut self, inset: f32) -> Self {
        self.single_line_text_horizontal_inset = if inset.is_finite() { inset.max(0.) } else { 0. };
        self
    }

    /// Set the horizontal text box from a passive sibling's measured bounds.
    /// The sibling must fit within the padded editor. The normal inset applies
    /// when the sibling is absent or invalid. The hit target and vertical text
    /// placement keep their original bounds, and multiline text ignores this.
    pub fn single_line_text_horizontal_bounds_from(
        mut self,
        sibling_id: impl Into<String>,
    ) -> Self {
        self.rare_mut().single_line_text_horizontal_bounds = Some(sibling_id.into());
        self
    }

    /// Use a passive sibling's rectangle and alignment for all visual lines
    /// in a multiline field. Keep the editor's full hit target. If
    /// the sibling is unavailable or outside the padded editor, use the
    /// ordinary padded editor rectangle.
    pub fn multiline_text_viewport_from(
        mut self,
        sibling_id: impl Into<String>,
        alignment: TextAlignment,
    ) -> Self {
        self.rare_mut().multiline_text_viewport = Some((sibling_id.into(), alignment));
        self
    }

    /// Include a sibling Button in this editor's presentation hover while
    /// the button fits within the editor's vertical span. The action keeps
    /// its own focus, hit target, and activation behavior.
    pub fn text_input_hover_with_action(mut self, action_id: impl Into<String>) -> Self {
        self.rare_mut().text_input_hover_action = Some(action_id.into());
        self
    }

    /// Paint a hint while this editor is empty and has no active IME
    /// composition. The hint keeps the field's geometry, value and
    /// accessible name. Use the node's name to label the actual text input.
    pub fn text_input_placeholder(mut self, text: impl Into<String>, color: Color) -> Self {
        let text = text.into();
        self.text_input_placeholder = (!text.is_empty()).then(|| Arc::new((text, color)));
        self.placeholder_presentation = PlaceholderPresentation::Always;
        self
    }

    /// Paint an empty editor's hint only while that editor has input focus.
    /// An active composition keeps the hint hidden, even with empty preedit.
    pub fn focused_text_input_placeholder(self, text: impl Into<String>, color: Color) -> Self {
        let mut view = self.text_input_placeholder(text, color);
        view.placeholder_presentation = PlaceholderPresentation::Focused;
        view
    }

    /// Animate an empty editor's hint with its sibling label. An expanding
    /// label hides the hint at rest. An above-field label leaves room for it.
    /// Link the label to this editor with [`Self::animate_text_input_label_with_fallback`].
    /// Input and IME composition take paint priority over the hint.
    pub fn animated_text_input_placeholder(self, text: impl Into<String>, color: Color) -> Self {
        let mut view = self.text_input_placeholder(text, color);
        view.placeholder_presentation = PlaceholderPresentation::Animated;
        view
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
    pub fn roving(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: false,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: false,
        });
        self
    }

    /// Give each enabled member of a roving group its own Tab stop.
    /// Call this after configuring the group's arrow navigation.
    pub fn tab_through_roving_members(mut self) -> Self {
        if let Some(group) = &mut self.roving {
            group.tab_through = true;
        }
        self
    }

    /// Enter this group at its first enabled tab stop in logical order.
    /// Either Tab direction enters at the same stop. The current member
    /// keeps the group's tab stop until focus moves out of the group.
    pub fn roving_first(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: true,
            retain_focus: false,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: false,
        });
        self
    }

    /// Keep focus in this named roving group during a rebuild. If a focused
    /// member is removed or disabled, try its explicit fallback, then the
    /// selected or first enabled member of this group. A previously visible
    /// member that moves in the group's order is revealed again.
    pub fn roving_retained(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: true,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: false,
        });
        self
    }

    /// Retain focus as with [`Self::roving_retained`] and keep a fully visible
    /// focused item in view when rows resize in flow. Once the user scrolls the
    /// item out of view, a layout rebuild alone leaves it there.
    pub fn roving_retained_layout(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: true,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: true,
        });
        self
    }

    /// Give this named group one Tab stop at its first enabled member.
    /// Right and Down advance in authored order. Left and Up go back.
    /// Arrows wrap and move focus without activating a control. The order
    /// applies in either layout direction. Focus survives rebuilds as with
    /// [`Self::roving_retained`].
    pub fn roving_all_arrows(mut self) -> Self {
        self.roving = Some(controls::RovingGroup {
            options: Roving::vertical(false),
            tab_through: false,
            first_enabled_on_entry: true,
            retain_focus: true,
            arrows: controls::RovingArrows::All,
            reveal_after_rebuild: false,
        });
        self
    }
    /// Use Right and Down to advance in an existing roving group. Left and
    /// Up go back. Preserve the group's Tab entry, focus retention and
    /// activation policy.
    pub fn with_all_roving_arrows(mut self) -> Self {
        if let Some(group) = &mut self.roving {
            group.arrows = controls::RovingArrows::All;
        }
        self
    }
    /// Give this named layout grid one Tab stop and manual arrow navigation.
    ///
    /// Either Tab direction enters at the first enabled member. Left and Right
    /// move physically within the measured row. Up and Down go to the nearest
    /// horizontal center in the neighboring row that has an eligible action.
    /// Home and End follow the row's authored order. Navigation does not wrap
    /// or invoke the action. Keep stable IDs on the actions. Use grid, row and
    /// cell accessibility roles for the authored structure.
    ///
    /// When an action is removed, an explicit focus fallback still comes
    /// first. Otherwise keep focus near the old measured position in this grid.
    pub fn roving_grid(mut self) -> Self {
        self.roving = Some(controls::RovingGroup {
            options: Roving::horizontal(false),
            tab_through: false,
            first_enabled_on_entry: true,
            retain_focus: true,
            arrows: controls::RovingArrows::Grid,
            reveal_after_rebuild: true,
        });
        self
    }
    /// Give a named standalone radio group one Tab stop. Either direction
    /// enters at the checked enabled member when one exists. Otherwise Tab
    /// enters at the first enabled member and Shift+Tab at the last.
    ///
    /// All four arrows wrap and activate the next eligible radio's press
    /// binding. Right and Down advance in authored order by default. Set
    /// `reverse_horizontal` to swap Left and Right. When the focused member is
    /// removed or disabled, focus falls back to the checked or first eligible
    /// member without invoking its press binding.
    pub fn roving_radio_group(mut self, reverse_horizontal: bool) -> Self {
        self.roving = Some(controls::RovingGroup {
            options: Roving::vertical(true),
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: true,
            arrows: controls::RovingArrows::Radio { reverse_horizontal },
            reveal_after_rebuild: true,
        });
        self
    }

    /// Handle key presses while this node has focus. The handler runs
    /// before the field's own key handling. Return `Some(message)` to
    /// consume the press: the field does not see it, and `message` runs.
    /// Return `None` to pass it to the field unchanged. The handler is not
    /// called during an IME composition. See `KeyPress`.
    pub fn on_key(mut self, handler: impl Fn(&KeyPress) -> Option<M> + 'static) -> Self {
        self.key = Some(Rc::new(handler));
        self
    }

    /// Let this node's key handler use the host's ASCII-capable layout for
    /// Command chords with a non-ASCII or unidentified key. For example, a
    /// terminal can handle Command-C on its own selection while its hidden
    /// text field has focus. Other nodes keep their logical keys.
    ///
    /// Does not affect typed text, IME composition or application shortcuts.
    pub fn translate_command_keys(mut self) -> Self {
        self.rare_mut().translate_command_keys = true;
        self
    }

    /// Move focus to a stable ID in this subtree when the chord is pressed.
    /// The focused node must be inside the subtree and the active modal.
    /// Text inputs and pending IME compositions keep their own keys. A
    /// focused `on_key` handler can consume the press first. An eligible
    /// repeated press is consumed without moving focus.
    pub fn focus_shortcut_within(
        mut self,
        key: Key,
        modifiers: Modifiers,
        target: impl Into<String>,
    ) -> Self {
        self.focus_shortcuts
            .push(Shortcut::new(key, modifiers, target.into()));
        self
    }

    /// Handle a key press from this focused non-editor control. The message
    /// may mount the named target. The runtime then focuses that target
    /// within the active scope without activating it.
    ///
    /// A focused `on_key` handler runs first. IME composition keeps its keys.
    /// If a repeated press matches, consume it without running the message.
    pub fn on_key_focus_navigation(
        mut self,
        handler: impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::Navigation(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::Control;
        self
    }

    /// Move focus from this focused non-editor control to the stable ID
    /// that `handler` returns, without running a message. The target must
    /// be focusable in the active scope. Use it for keys that only move
    /// focus, such as a menu typeahead.
    ///
    /// A focused `on_key` handler runs first. IME composition keeps its keys.
    /// A repeated press that matches is consumed without moving focus.
    pub fn on_key_focus(mut self, handler: impl Fn(&KeyPress) -> Option<String> + 'static) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::FocusOnly(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::Control;
        self
    }

    /// Move focus from this text input on an unmodified Up or Down arrow.
    /// The message may mount the target in the active scope. Other keys
    /// keep their editing behavior, and an active composition keeps its
    /// arrows. A focused `on_key` handler runs first.
    pub fn on_text_input_arrow_navigation(
        mut self,
        handler: impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::Navigation(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::EditorArrows;
        self
    }

    /// Move focus from a text input on unmodified Up or Down, or on Submit
    /// in a single-line editor. The message runs before the focus moves.
    /// Other editing keys and active IME composition keep their behavior.
    pub fn on_text_input_key_navigation(
        mut self,
        handler: impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::Navigation(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::Editor;
        self
    }

    /// Handle navigation from this focused control. The message may mount
    /// the named target. The runtime moves focus after the resulting rebuild.
    /// A disabled menu item that accepts focus can still handle navigation.
    pub fn on_focus_navigation(
        self,
        handler: impl Fn(EditKey) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.on_focus_navigation_with_extend(move |key, _| handler(key))
    }
    /// Handle a navigation key and its Shift modifier. The target can
    /// appear in the view after the message runs.
    pub fn on_focus_navigation_with_extend(
        mut self,
        handler: impl Fn(EditKey, bool) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.focus_navigation = Some(Rc::new(handler));
        self
    }
    /// Handle Escape when focus is in this subtree without opening a modal.
    /// A captured drag, IME composition or active modal takes precedence.
    pub fn on_cancel_within(mut self, message: M) -> Self {
        self.cancel_within = Some(message);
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
    /// Keep a scroll container pinned to its bottom while it is at the bottom.
    /// It follows new content, stops when the user scrolls up (or a focus
    /// reveal moves it), and resumes when it is back at the bottom. The node
    /// needs `clip(true)` and a stable id. Without `clip` the flag is ignored.
    pub fn stick_to_bottom(mut self, on: bool) -> Self {
        self.stick = on;
        self
    }

    /// Let Up, Down, Page Up, Page Down, Home and End scroll this container
    /// vertically while it has keyboard focus. The node must be a group or a
    /// list with `clip(true)`, a stable ID and a tab index. A page is the
    /// visible height of the container. Other roles ignore the flag.
    ///
    /// The container takes the keys while its content is taller than it,
    /// also at the top and at the bottom. It does not pass them to an outer
    /// scroller. Content that fits leaves the keys to focus navigation.
    ///
    /// The sizes of the last rendered frame decide this. Between a view
    /// rebuild and the next layout they can be one frame old. So when a
    /// rebuild has just made the content fit, the container still takes a
    /// key before the next layout, and that key does not scroll. When a
    /// rebuild has just made the content taller than the container, a key
    /// before the next layout still goes to focus navigation.
    ///
    /// A key scrolls at the next layout. It survives a view rebuild while
    /// the container keeps keyboard focus and its stable ID. A failed
    /// rebuild, a focus change or a modal drops it.
    pub fn keyboard_scroll(mut self, on: bool) -> Self {
        self.rare_mut().keyboard_scroll.on = on;
        self
    }

    /// Scroll a clipped descendant with the same keys while this group or
    /// list has keyboard focus. Both nodes need stable IDs. The target must
    /// be enabled, visible and in the same modal scope, and its content must
    /// be taller than its viewport. The target takes precedence over
    /// `keyboard_scroll` if both are set.
    ///
    /// The same rule holds as for `keyboard_scroll`: the owner takes the
    /// keys also when the target is at its top or at its bottom, and does
    /// not pass them to an outer scroller.
    pub fn keyboard_scroll_target(mut self, target: impl Into<String>) -> Self {
        self.rare_mut().keyboard_scroll.target = Some(target.into());
        self
    }

    /// Name one logical scroller. First set `keyboard_scroll` or
    /// `keyboard_scroll_target`. For a descendant target, put the same
    /// session on the focused owner and on the target.
    ///
    /// Without a session the stable IDs are the identity of the scroller: a
    /// scroll key that is not yet rendered survives a view rebuild if the
    /// IDs stay. With a session the key survives only while the same session
    /// is in the view. Use one when the IDs can stay while the content
    /// behind them is replaced, and for `Queue::scroll_page`.
    ///
    /// The app owns the session. Replace it when either node is replaced,
    /// even if the stable ID stays. The keys still use the geometry of the
    /// next layout. A failed rebuild, a focus change or a modal drops them.
    pub fn keyboard_scroll_session(mut self, session: KeyboardScrollSession) -> Self {
        self.rare_mut().keyboard_scroll.session = Some(session);
        self
    }

    /// Request a follow-up frame after the window viewport changes or layout
    /// applies a new scroll offset. The application's frame callback can then
    /// read the updated geometry. Offset changes need a clipped view with a
    /// stable ID.
    pub fn observe_scroll_geometry(mut self) -> Self {
        self.observe_scroll_geometry = true;
        self
    }

    /// Keep newly focused content above a bottom overlay in this scroll area.
    pub fn scroll_reveal_bottom_inset(mut self, inset: f32) -> Self {
        self.node = self.node.scroll_reveal_bottom_inset(inset);
        self
    }

    /// Let a clipped view with a stable ID take part of a vertical wheel or
    /// trackpad scroll. Return `None` to leave the whole delta with the view.
    /// Only the enabled scroll target in the current interaction scope receives
    /// the hook. It runs for nonzero finite vertical deltas, even at either
    /// end of the scroll range. Nested scroll targets do not bubble the event.
    pub fn on_vertical_scroll(
        self,
        handler: impl Fn(VerticalScroll) -> Option<VerticalScrollResponse<M>> + 'static,
    ) -> Self {
        self.on_vertical_scroll_with_focus(move |scroll, _| handler(scroll))
    }

    /// Like [`Self::on_vertical_scroll`], with the stable ID of the current
    /// focus target when there is one. The focus target may be outside the
    /// scroll view, for example in a toolbar beside it.
    pub fn on_vertical_scroll_with_focus(
        mut self,
        handler: impl Fn(VerticalScroll, Option<&str>) -> Option<VerticalScrollResponse<M>> + 'static,
    ) -> Self {
        self.vertical_scroll = Some(Rc::new(handler));
        self
    }

    /// Handle the horizontal wheel delta over this clipped view with a stable ID.
    /// The handler also receives the current focus ID, if there is one.
    /// Nested clip masks do not take horizontal input away from this handler.
    /// Vertical input can still reach a scrollable child or a clipped ancestor.
    /// Attach a vertical hook here to handle both axes on this view.
    /// Return `None` to use the runtime's ordinary horizontal scrolling.
    pub fn on_horizontal_scroll(
        mut self,
        handler: impl Fn(HorizontalScroll, Option<&str>) -> Option<HorizontalScrollResponse<M>>
            + 'static,
    ) -> Self {
        self.horizontal_scroll = Some(Rc::new(handler));
        self
    }
    /// Handle trackpad magnify input over this node. The node needs a stable ID.
    pub fn on_magnify(mut self, handler: impl Fn(MagnifyInput) -> Option<M> + 'static) -> Self {
        self.rare_mut().gestures.magnify = Some(Rc::new(handler));
        self
    }
    /// Handle wheel input over this node, including modifier keys. Return
    /// `None` to use the ordinary scroll route. The node needs a stable ID.
    pub fn on_scroll_input(mut self, handler: impl Fn(ScrollInput) -> Option<M> + 'static) -> Self {
        self.rare_mut().gestures.scroll = Some(Rc::new(handler));
        self
    }
    /// Handle raw pointer events (`Down`, `Move`, `Up`, `Cancel`) on this node,
    /// including non-primary buttons, modifier keys, and multi-click counts.
    ///
    /// Returning `Some(message)` consumes the event — on `Down`, this captures
    /// subsequent `Move` and `Up` events directly, bypassing the 6px drag slop
    /// threshold. Returning `None` declines the event so ordinary `PointDrag`,
    /// `on_press`, or `on_context_menu` handling proceeds.
    pub fn on_pointer_input(
        mut self,
        handler: impl Fn(PointerInput) -> Option<M> + 'static,
    ) -> Self {
        self.rare_mut().pointer_input = Some(Rc::new(handler));
        self
    }
    /// Opt in to sharing a vertical touch with one descendant scroll region.
    /// Retain the session across rebuilds for the same operation.
    /// Both views need stable IDs. Existing horizontal touch owners and
    /// explicit drags keep priority. Sheet position increases upward;
    /// release velocity points down. A failed rebuild ends the contact.
    /// After a failed preview, a later successful rebuild sends Cancel to
    /// the same session. An already-delivered End is not retried.
    /// A replacement session or a new contact receives no old cancellation.
    /// Application updates are not rolled back when a rebuild fails.
    pub fn on_nested_vertical_touch(
        self,
        session: NestedTouchSession,
        child_id: impl Into<String>,
        bounds: NestedSheetBounds,
        update: impl Fn(NestedSheetEvent) -> M + 'static,
    ) -> Self {
        self.on_nested_vertical_touch_with_order(
            session,
            child_id,
            bounds,
            NestedTouchOrder::default(),
            update,
        )
    }

    /// Share touch with an explicit movement order. `SheetFirst` permits the
    /// declared child to retain a wheel handler; touch never calls that handler.
    pub fn on_nested_vertical_touch_with_order(
        self,
        session: NestedTouchSession,
        child_id: impl Into<String>,
        bounds: NestedSheetBounds,
        order: NestedTouchOrder,
        update: impl Fn(NestedSheetEvent) -> M + 'static,
    ) -> Self {
        self.on_nested_vertical_touch_with_scroll(
            session,
            child_id,
            bounds,
            order,
            move |event, _, _| update(event),
        )
    }

    /// Share touch and report actual movement in the child scroll region.
    ///
    /// On preview or release, the callback receives the previous offset,
    /// the applied delta and the current limit. A canceled contact receives
    /// no scroll sample. The last argument is the focused stable ID, if any.
    pub fn on_nested_vertical_touch_with_scroll(
        mut self,
        session: NestedTouchSession,
        child_id: impl Into<String>,
        bounds: NestedSheetBounds,
        order: NestedTouchOrder,
        update: impl Fn(NestedSheetEvent, Option<VerticalScroll>, Option<&str>) -> M + 'static,
    ) -> Self {
        self.rare_mut().nested_touch = Some(nested_touch_route::Binding {
            session,
            child: child_id.into(),
            bounds,
            order,
            update: Rc::new(update),
        });
        self
    }

    /// Let nested vertical touch hit testing cross the blank area in this
    /// layout wrapper. Interactive descendants still keep their own hit
    /// targets. Use this on an unpainted, noninteractive overlay wrapper.
    pub fn pass_nested_touch_through_layout(mut self) -> Self {
        self.nested_touch_layout_passthrough = true;
        self
    }

    /// Pan a named, clipped viewport with a primary touch when it overflows
    /// horizontally. A vertical gesture can scroll the nearest ordinary
    /// outer scroll container. A custom vertical scroll handler reserves
    /// that route for wheel or trackpad input. Short taps keep their action.
    ///
    /// Explicit drags, text editing and sliders have priority. Wheel and
    /// accessibility scrolling use their ordinary routes.
    pub fn horizontal_touch_scroll(mut self) -> Self {
        self.horizontal_touch_scroll = true;
        self
    }
    /// Pan this stable, clipped viewport vertically with a touch when it
    /// overflows. Short contacts keep their ordinary tap action. Explicit
    /// drags, editors, sliders and custom vertical scroll owners take priority.
    /// Wheel and accessibility scrolling keep their existing behavior.
    pub fn vertical_touch_scroll(mut self) -> Self {
        self.vertical_touch_scroll = true;
        self
    }

    /// Share a horizontal drag with one ordinary vertical scroll descendant.
    /// Keep the drag session and both stable IDs across rebuilds.
    pub fn horizontal_drag_vertical_touch(
        mut self,
        session: HorizontalDragSession,
        child_id: impl Into<String>,
    ) -> Self {
        self.rare_mut().drag_vertical_touch = Some((session, child_id.into()));
        self
    }

    /// The mouse cursor over this node. It does not change the DOM, layout
    /// or display list. Read it with `Runtime::cursor_at`.
    pub fn cursor(mut self, cursor: CursorStyle) -> Self {
        self.cursor = Some(cursor);
        self
    }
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
/// The app's answer to a close request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseDecision {
    Allow,
    Cancel,
}
/// Time and the last valid geometry available before drawing a frame.
pub struct AnimationFrame<'a> {
    pub now_ms: Option<f64>,
    pub reduced_motion: bool,
    pub dom: &'a MicroDom,
    pub layout: Option<&'a ComputedDom>,
}

/// What an application needs after advancing its animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationUpdate {
    pub rebuild: bool,
    pub request_next: bool,
}

pub trait Application: 'static {
    type Message: Clone + 'static;
    fn title(&self) -> &str {
        "Surface"
    }
    fn update(&mut self, message: Self::Message);
    /// Give the application its own UI-thread queue before its first view.
    /// Store a copy to enqueue work such as scroll requests from a frame hook.
    fn attach_queue(&mut self, _queue: Queue<Self::Message>) {}
    /// Called on the event loop after a `WakeHandle::wake` from any thread.
    /// Poll workers, channels and shared state here. The default does
    /// nothing. Many wakes can coalesce into one call, so drain everything
    /// that is ready. The runtime rebuilds the view after this returns.
    fn wake(&mut self) {}
    /// Return true to let the window host hold a wake until the next frame
    /// and run it just before that frame is drawn. Wakes that arrive in
    /// between share that one run. Use this for frequent updates, such as
    /// streamed text: input that arrives before the frame still uses the
    /// layout that is on screen. While the window cannot draw, for example
    /// when it is hidden or minimized, the host limits the runs to about 60
    /// per second: the first wake after a quiet time runs at once, and later
    /// ones share the next run, so the last wake always runs. A browser may
    /// delay that run in a hidden tab. Direct calls to [`Runtime::wake`] are
    /// not held. The default is false.
    fn wake_on_redraw(&self) -> bool {
        false
    }
    /// Return true to run the pending wake now even though
    /// [`Self::wake_on_redraw`] is true, for example for a shutdown signal.
    /// The host reads this on the event loop when a wake notification
    /// arrives, before it calls [`Self::wake`]. The default is false.
    fn wake_is_urgent(&self) -> bool {
        false
    }
    /// Called once when the user asks to close the window. Return
    /// `CloseDecision::Cancel` to keep the window, for example while a dialog
    /// is open or after a failed save. The default allows the close.
    fn close_requested(&mut self) -> CloseDecision {
        CloseDecision::Allow
    }

    /// Text scale applied during layout. A nonfinite or nonpositive value uses 1.
    fn text_scale(&self) -> f32 {
        1.
    }
    /// Report a change of the logical viewport before layout.
    /// Return true when the application's view must be rebuilt.
    fn viewport_changed(&mut self, _width: f32, _height: f32) -> bool {
        false
    }
    /// Report the columns and rows that fit a character-grid node, after
    /// layout. The call is made for a node that has a
    /// [`surface::CellGrid`], a stable ID and a nonzero size, on its first
    /// frame and whenever the fit or the cell size changes. A terminal uses
    /// it to resize its screen. Return true when the application's view must
    /// be rebuilt; the rebuild happens before the next frame, which the
    /// runtime requests. The default does nothing.
    fn cell_grid_fit_changed(&mut self, _id: &str, _fit: surface::CellGridFit) -> bool {
        false
    }
    /// Observe post-layout node bounds, scroll container geometry, and editor
    /// caret rectangles after layout, scroll control, and text editing geometry
    /// settle.
    ///
    /// Return `true` when the application's view must be rebuilt; the runtime
    /// schedules the rebuild before the next frame and requests that frame,
    /// matching [`Self::cell_grid_fit_changed`]. The default does nothing and
    /// requests no extra frames.
    fn layout_changed(&mut self, _layout: LayoutReport<'_>) -> bool {
        false
    }
    /// Report a keyboard focus transition from `previous` to `current`.
    ///
    /// Called whenever [`Runtime::focused`] changes, including when a primary
    /// pointer press on a button moves focus before its `on_press` activation
    /// runs on release. The default does nothing.
    fn focus_changed(&mut self, _previous: Option<&str>, _current: Option<&str>) {}
    /// Report the stable ID that has keyboard focus, immediately before each
    /// [`Self::viewport_changed`] call. An adaptive layout can use it to keep
    /// the pane that owns focus when it collapses to fewer panes. The
    /// default does nothing.
    fn viewport_focus(&mut self, _focused: Option<&str>) {}
    /// Report a host display-contrast preference. Store the presentation
    /// preference and return true if the view must be rebuilt. Keep stable
    /// control IDs and authored editor values across appearance changes to
    /// retain focus, drafts and composition.
    ///
    /// If the new view fails validation, the runtime calls this hook again
    /// with the last accepted preference. This hook should only change
    /// appearance state. `Normal` is the initial preference.
    fn display_contrast_changed(&mut self, _contrast: DisplayContrast) -> bool {
        false
    }
    /// Receive the window's light or dark appearance. The host reports it
    /// once when it first knows the value and again on each change. A host
    /// that cannot determine the appearance never calls this hook.
    ///
    /// Return true only when the current view must be rebuilt. The default
    /// ignores the appearance. The runtime does not call the hook again for
    /// a value it already reported. It does not drain the application message queue.
    fn appearance_changed(&mut self, _appearance: Appearance) -> bool {
        false
    }
    /// Receive the user's text size, pointer kind and reading direction. The
    /// host reports them once when it first knows them and again on each
    /// change. Return true only when the current view must be rebuilt. To
    /// follow the text size, also return it from [`Self::text_scale`].
    fn host_preferences_changed(&mut self, _preferences: HostPreferences) -> bool {
        false
    }
    /// Advance frame-driven application motion.
    fn animation_frame(&mut self, _frame: AnimationFrame<'_>) -> AnimationUpdate {
        AnimationUpdate::default()
    }
    /// Ask the host for a frame when a pointer moves over passive content.
    /// Override this together with [`Self::animation_frame_with_input`] when
    /// the current view uses pointer or touch position to draw.
    fn observes_frame_input(&self) -> bool {
        false
    }
    /// Observe a finite primary pointer or touch down outside modal scopes.
    ///
    /// The frame contains the most recently computed DOM and layout. The
    /// position uses logical viewport coordinates. Return `true` when the
    /// application changed its view and needs a rebuild on the next render.
    /// Normal hit testing, focus, and the matching release continue. The runtime
    /// calls this only with current layout, outside active modal scopes, and
    /// after composition allows the press.
    fn nonmodal_primary_press(
        &mut self,
        _frame: AnimationFrame<'_>,
        _position: (f32, f32),
    ) -> bool {
        false
    }

    /// Advance motion with the latest input, including positions over
    /// non-focusable content. By default this calls [`Self::animation_frame`].
    fn animation_frame_with_input(
        &mut self,
        frame: AnimationFrame<'_>,
        _input: FrameInput<'_>,
    ) -> InputAnimationUpdate {
        InputAnimationUpdate {
            animation: self.animation_frame(frame),
            suppress_touch_activation: false,
        }
    }
    /// Observe the stable ID of the accepted primary mouse or touch press.
    /// It is present while the press is pending and clears after release,
    /// cancellation, or loss of the target. Events completed before the
    /// frame leave no pending press. The default calls
    /// [`Self::animation_frame_with_input`].
    fn animation_frame_with_press(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        _pressed: Option<&str>,
    ) -> InputAnimationUpdate {
        self.animation_frame_with_input(frame, input)
    }
    /// Also observe the accepted down position, last press outcome, and live
    /// hovered target while [`Self::observes_frame_input`] returns true.
    /// Hover uses the current layout and active input scope.
    /// A release or cancellation is reported once, including a complete tap
    /// between two frames. If several presses arrive before a frame, only the
    /// latest is retained. The default keeps the existing pressed-ID callback.
    fn animation_frame_with_press_detail(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        pressed: Option<&str>,
        _press: Option<FramePress<'_>>,
        _hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        self.animation_frame_with_press(frame, input, pressed)
    }
    /// Handle Escape for transient application UI outside modal scopes.
    /// Return true when the runtime should rebuild the view.
    fn cancel_transient(&mut self) -> bool {
        false
    }
    fn view(&self) -> View<Self::Message>;
    /// Global keyboard shortcuts, read each time a key arrives. A shortcut
    /// sends its message whichever node has focus. The runtime does not
    /// apply modal scope: return the table that fits the current state.
    /// The default has none. See `Shortcut` and `Runtime::shortcut`.
    fn shortcuts(&self) -> Vec<Shortcut<Self::Message>> {
        Vec::new()
    }
    /// A short text for a message in a devtools trace. The default returns
    /// `None`. The runtime calls it only while a trace recorder is attached
    /// (feature `devtools`).
    fn describe(&self, message: &Self::Message) -> Option<String> {
        let _ = message;
        None
    }
}
#[derive(Clone, Debug)]
pub enum Event {
    PointerDown {
        x: f32,
        y: f32,
    },
    /// A secondary press at a window point. See `View::on_context_menu`.
    SecondaryDown {
        x: f32,
        y: f32,
    },
    PointerUp {
        x: f32,
        y: f32,
    },
    FocusNext {
        reverse: bool,
    },
    Activate,
    Text(String),
    Backspace,
    PointerMove {
        x: f32,
        y: f32,
    },
    PointerLeave,
    Edit {
        key: EditKey,
        extend: bool,
        by_word: bool,
    },
    Ime(ImeEvent),
    ImeFor {
        id: String,
        event: ImeEvent,
    },
    InputValue {
        value: String,
        anchor: usize,
        cursor: usize,
    },
    Select {
        anchor: usize,
        cursor: usize,
    },
    Blur,
    Cancel,
    Scroll {
        x: f32,
        y: f32,
        delta_x: f32,
        delta_y: f32,
    },
    SetValue {
        id: String,
        value: f64,
    },
}
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Dom(#[from] DomError),
    #[error(transparent)]
    Layout(#[from] LayoutError),
    #[error("interactive nodes need a stable ID: {0}")]
    MissingId(String),
    #[error("no enabled control with ID {0}")]
    MissingControl(String),
    #[error("writable text input needs an on_input handler: {0}")]
    MissingInputHandler(String),
    #[error("slider needs a finite range and on_value handler: {0}")]
    InvalidRange(String),
}
struct Binding<M> {
    activate: Option<M>,
    focus_after_activation: Option<String>,
    suppress_repeated_activation: bool,
    menu_keyboard_navigation: bool,
    // None is the ordinary path. Some remembers the authored Tab eligibility
    // before applying disabled, which still blocks every activation path.
    disabled_menu_tab_stop: Option<bool>,
    input: Option<Rc<dyn Fn(String) -> M>>,
    text_options: TextOptions,
    /// The value of a hidden password. Its DOM node holds dots.
    protected_value: Option<Box<str>>,
    caret_at_end_on_value_change: bool,
    single_line_vertical_placement: SingleLineVerticalPlacement,
    single_line_text_alignment: TextAlignment,
    single_line_text_horizontal_inset: f32,
    single_line_text_horizontal_bounds: Option<String>,
    multiline_text_viewport: Option<(String, TextAlignment)>,
    text_input_hover_action: Option<String>,
    text_input_placeholder: Option<Arc<(String, Color)>>,
    placeholder_presentation: PlaceholderPresentation,
    value: Option<Rc<dyn Fn(f64) -> M>>,
    accessible_slider_adjustment: bool,
    slider_input: Option<SliderInputOptions>,
    slider_pair: Option<slider_pair::HorizontalPair>,
    slider_limits: Option<(f64, f64)>,
    accessible_step: Option<Rc<dyn Fn(bool) -> M>>,
    roving: Option<controls::RovingGroup>,
    dismiss: Option<M>,
    modal_escape: Option<M>,
    modal_dismissal: ModalDismissal,
    block_application_shortcuts: bool,
    dismiss_on_tab: bool,
    modal_focus_fallback: Option<String>,
    modal_initial_focus: Option<ModalInitialFocus>,
    cancel_within: Option<M>,
    key: Option<KeyHandler<M>>,
    translate_command_keys: bool,
    focus_shortcuts: Vec<Shortcut<String>>,
    key_focus_navigation: Option<KeyFocusNavigationHandler<M>>,
    key_focus_input: KeyFocusInput,
    focus_navigation: Option<controls::FocusNavigationHandler<M>>,
    context: Option<context::ContextHandler<M>>,
    stick: bool,
    keyboard_scroll: bool,
    keyboard_scroll_target: Option<String>,
    keyboard_scroll_session: Option<KeyboardScrollSession>,
    observe_scroll_geometry: bool,
    horizontal_touch_scroll: bool,
    vertical_touch_scroll: bool,
    drag_vertical_touch: Option<(HorizontalDragSession, String)>,
    nested_touch: Option<nested_touch_route::Binding<M>>,
    nested_touch_layout_passthrough: bool,
    vertical_scroll: Option<scroll_control::VerticalScrollHandler<M>>,
    horizontal_scroll: Option<scroll_control::HorizontalScrollHandler<M>>,
    gestures: gesture_input::Bindings<M>,
    pointer_input: Option<pointer_input::PointerInputHandler<M>>,
    cursor: Option<CursorStyle>,
    drag_bindings: captured_drag::Bindings<M>,
    accessible_activation: bool,
    press_lease: Option<AccessibilityPress<M>>,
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
}

impl<M> Binding<M> {
    fn disabled_menu_focus(&self) -> bool {
        self.disabled_menu_tab_stop.is_some()
    }

    fn accepts_interaction(&self) -> bool {
        self.interaction_suppression.is_none()
    }
}

/// Messages posted from inside `update` or from other code on the UI thread.
/// Clone it freely. It is not `Send`; use `WakeHandle` across threads.
pub struct Queue<M>(
    Rc<RefCell<VecDeque<M>>>,
    Rc<Cell<bool>>,
    scroll_control::Pending,
    app_requests::Pending,
);
impl<M> Clone for Queue<M> {
    fn clone(&self) -> Self {
        Self(
            self.0.clone(),
            self.1.clone(),
            self.2.clone(),
            self.3.clone(),
        )
    }
}
impl<M> Queue<M> {
    /// Queue a message. It runs after the current `update` returns, in
    /// order, and never re-enters `update`. Outside an update it runs on the
    /// next `apply`, `wake` or `flush`.
    pub fn post(&self, message: M) {
        self.0.borrow_mut().push_back(message);
    }
    /// Ask the host to close the window. It does not call `close_requested`:
    /// the app already decided. The host ends the event loop after the
    /// current update, and the app state is then dropped normally. Called
    /// from inside `close_requested`, it takes effect at once, even if that
    /// hook returns `Cancel`.
    pub fn close(&self) {
        self.1.set(true);
    }
}

struct PreparedView<M> {
    dom: MicroDom,
    bindings: BTreeMap<NodeId, Binding<M>>,
    paint_bindings: editor_paint::PaintBindings,
    parked_editors: BTreeSet<String>,
}

pub struct Runtime<A: Application> {
    queue: Queue<A::Message>,
    app: A,
    dom: MicroDom,
    bindings: BTreeMap<NodeId, Binding<A::Message>>,
    paint_bindings: editor_paint::PaintBindings,
    layout: LayoutEngine,
    computed: Option<ComputedDom>,
    focused: Option<String>,
    keyboard_focus_visible: bool,
    /// The focus of an inactive window. See `window_deactivated`.
    window_focus: Option<window_focus::WindowFocus>,
    previous_focus: Option<String>,
    focus_before_pointer_press: Option<String>,
    slider_space_owner: Option<String>,
    pending_roving_focus: Option<controls::PendingRovingFocus>,
    /// The focus request that waits for a text composition to end.
    deferred_focus: Option<app_requests::DeferredFocus>,
    /// How many focus requests of the app moved focus or found it in place.
    focus_requests_accepted: u64,
    pressed: Option<String>,
    keyboard_press: Option<press_ripple::KeyboardPress>,
    hovered: Option<String>,
    pointer_position: Option<(f32, f32)>,
    press_observation: frame_input::PressObservation,
    press_ripple: press_ripple::PressRipple,
    touch: Option<frame_input::ActiveTouch>,
    nested_abort: Option<nested_touch_route::Route>,
    touch_fling: Option<touch_fling::Fling>,
    overscroll: Option<touch_fling::Overscroll>,
    touch_cancelled: bool,
    scroll: BTreeMap<String, (f32, f32)>,
    scroll_state: scroll_control::State,
    scrollbars: scrollbar::State,
    has_scroll_input_handler: bool,
    magnify_burst: Option<gesture_input::MagnifyBurst>,
    editors: BTreeMap<String, TextEditor>,
    /// Stable IDs of the enabled text inputs in parked subtrees.
    parked_editors: BTreeSet<String>,
    text_geometry: BTreeMap<String, editing_runtime::EditingGeometry>,
    editor_motion: editor_paint::EditorMotions,
    pending_multiline_caret_reveal: Option<String>,
    ime_area: Option<surface::Rect>,
    text_drag: Option<String>,
    /// The click count and the first word or line of a multi-click drag.
    text_drag_unit: Option<(u8, std::ops::Range<usize>)>,
    /// The click count of the next primary press.
    click_count: u8,
    caret_blink: caret_blink::CaretBlink,
    scopes: Vec<controls::FocusScope>,
    /// Monotonic token updated whenever `scopes` changes (or on `Runtime::new`).
    scope_epoch: u64,
    range_drag: Option<controls::RangeDrag>,
    captured_drag: Option<captured_drag::Tracking<A::Message>>,
    raw_pointer_capture: Option<pointer_input::RawPointerCapture<A::Message>>,
    pointer_geometry_current: bool,
    modal_layers: Vec<(Option<NodeId>, NodeId)>,
    accessibility: Option<accessibility::Revision>,
    /// Published identities of leased presses, by stable ID.
    retained_presses: BTreeMap<String, accessibility::RetainedPress<A::Message>>,
    pending_accessibility_scroll: Option<accessibility::PendingScroll>,
    app_viewport: Option<(f32, f32)>,
    viewport_rebuild_pending: bool,
    /// The last built view read [`view_viewport`].
    view_reads_viewport: std::cell::Cell<bool>,
    appearance: Option<Appearance>,
    appearance_rebuild_pending: bool,
    host_preferences: HostPreferences,
    host_preferences_rebuild_pending: bool,
    display_contrast: DisplayContrast,
    animation_rebuild_pending: bool,
    animation_request_next: bool,
    cell_grid_fits: std::collections::HashMap<String, surface::CellGridFit>,
    layout_text_scale: f32,
    modal_outside: bool,
    layout_focus: Option<String>,
    layout_viewport: Option<(f32, f32)>,
    motion: motion::Motion,
    #[cfg(feature = "devtools")]
    trace: Option<trace::Recorder>,
    #[cfg(feature = "devtools")]
    trace_clock: Option<trace::TraceClockFactory>,
    #[cfg(feature = "devtools")]
    host_methods: &'static [&'static str],
    #[cfg(feature = "devtools")]
    paint_frame: Option<paint_export::PaintFrame>,
    #[cfg(feature = "devtools")]
    replay: Option<replay::ReplayRecorder>,
}
impl<A: Application> Runtime<A> {
    pub fn new(app: A) -> Result<Self, AppError> {
        let mut runtime = Self {
            queue: Queue(Rc::default(), Rc::default(), Rc::default(), Rc::default()),
            app,
            dom: MicroDom::new(Node::new(Role::Window, "Surface")),
            bindings: BTreeMap::new(),
            paint_bindings: editor_paint::PaintBindings::default(),
            layout: LayoutEngine::default(),
            computed: None,
            focused: None,
            keyboard_focus_visible: true,
            window_focus: None,
            previous_focus: None,
            focus_before_pointer_press: None,
            slider_space_owner: None,
            pending_roving_focus: None,
            deferred_focus: None,
            focus_requests_accepted: 0,
            pressed: None,
            keyboard_press: None,
            hovered: None,
            pointer_position: None,
            press_observation: frame_input::PressObservation::default(),
            press_ripple: press_ripple::PressRipple::default(),
            touch: None,
            nested_abort: None,
            touch_fling: None,
            overscroll: None,
            touch_cancelled: false,
            scroll: BTreeMap::new(),
            scroll_state: scroll_control::State::default(),
            scrollbars: scrollbar::State::default(),
            has_scroll_input_handler: false,
            magnify_burst: None,
            editors: BTreeMap::new(),
            parked_editors: BTreeSet::new(),
            text_geometry: BTreeMap::new(),
            editor_motion: editor_paint::EditorMotions::default(),
            pending_multiline_caret_reveal: None,
            ime_area: None,
            text_drag: None,
            text_drag_unit: None,
            click_count: 0,
            caret_blink: Default::default(),
            scopes: Vec::new(),
            scope_epoch: dispatch_context::next_scope_epoch(),
            range_drag: None,
            captured_drag: None,
            raw_pointer_capture: None,
            pointer_geometry_current: false,
            modal_layers: Vec::new(),
            accessibility: None,
            retained_presses: BTreeMap::new(),
            pending_accessibility_scroll: None,
            app_viewport: None,
            viewport_rebuild_pending: false,
            view_reads_viewport: std::cell::Cell::new(false),
            appearance: None,
            appearance_rebuild_pending: false,
            host_preferences: HostPreferences::default(),
            host_preferences_rebuild_pending: false,
            display_contrast: DisplayContrast::Normal,
            animation_rebuild_pending: false,
            animation_request_next: false,
            cell_grid_fits: std::collections::HashMap::new(),
            layout_text_scale: 1.,
            modal_outside: false,
            layout_focus: None,
            layout_viewport: None,
            motion: motion::Motion::default(),
            #[cfg(feature = "devtools")]
            trace: None,
            #[cfg(feature = "devtools")]
            trace_clock: None,
            #[cfg(feature = "devtools")]
            host_methods: &[],
            #[cfg(feature = "devtools")]
            paint_frame: None,
            #[cfg(feature = "devtools")]
            replay: None,
        };
        runtime.app.attach_queue(runtime.queue.clone());
        runtime.rebuild()?;
        Ok(runtime)
    }
    pub fn app(&self) -> &A {
        &self.app
    }
    pub fn dom(&self) -> &MicroDom {
        &self.dom
    }
    pub fn computed(&self) -> Option<&ComputedDom> {
        self.computed.as_ref().filter(|_| {
            !self
                .accessibility
                .as_ref()
                .is_some_and(|revision| revision.focus_pending_redraw)
        })
    }
    pub fn focused(&self) -> Option<&str> {
        self.focused.as_deref()
    }

    /// The stable ID that held keyboard focus immediately before the most
    /// recent focus change, if any.
    pub fn previous_focus(&self) -> Option<&str> {
        self.previous_focus.as_deref()
    }

    /// The stable ID that held keyboard focus immediately before the active or
    /// most recent primary pointer press moved focus away from it, if any.
    pub fn focus_before_pointer_press(&self) -> Option<&str> {
        self.focus_before_pointer_press.as_deref()
    }

    pub(crate) fn set_focus(&mut self, next: Option<String>) {
        if self.focused != next {
            let previous = std::mem::replace(&mut self.focused, next);
            self.cancel_keyboard_ripple_on_focus_change();
            self.previous_focus = previous;
            self.app
                .focus_changed(self.previous_focus.as_deref(), self.focused.as_deref());
        }
    }

    /// Record a logical viewport change. This runs before frame layout.
    pub fn set_viewport(&mut self, width: f32, height: f32) -> Result<bool, AppError> {
        if !width.is_finite() || !height.is_finite() || width <= 0. || height <= 0. {
            return Ok(false);
        }
        let mut changed = false;
        if self.app_viewport != Some((width, height)) {
            changed = self.pointer_geometry_changed()?;
            self.app.viewport_focus(self.focused.as_deref());
            self.viewport_rebuild_pending |= self.app.viewport_changed(width, height);
            self.viewport_rebuild_pending |= self.view_reads_viewport.get();
            self.app_viewport = Some((width, height));
        }
        if self.viewport_rebuild_pending {
            self.rebuild()?;
            self.viewport_rebuild_pending = false;
            changed = true;
        }
        Ok(changed)
    }

    /// The most recently reported appearance, or `None` until the host has
    /// reported one. A host that cannot determine the appearance leaves it
    /// `None`.
    pub fn appearance(&self) -> Option<Appearance> {
        self.appearance
    }

    /// Report the window's light or dark appearance and rebuild only if the
    /// app asks for it. Return true when the view was rebuilt and a new
    /// frame is needed. Repeating the reported value does no work. A host
    /// must not invent a value when the platform cannot report one.
    ///
    /// If the new view fails validation, the previous view stays and the
    /// rebuild is tried again on the next call, even with the same value.
    pub fn appearance_changed(&mut self, appearance: Appearance) -> Result<bool, AppError> {
        if self.appearance == Some(appearance) && !self.appearance_rebuild_pending {
            return Ok(false);
        }
        if self.appearance != Some(appearance) {
            self.appearance = Some(appearance);
            self.appearance_rebuild_pending |= self.app.appearance_changed(appearance);
        }
        if !self.appearance_rebuild_pending {
            return Ok(false);
        }
        self.rebuild()?;
        self.appearance_rebuild_pending = false;
        Ok(true)
    }

    /// Report the host's preferences. Return true when the view was rebuilt
    /// and a new frame is needed. Repeating the reported value does no work.
    ///
    /// If the new view fails validation, the previous view stays and the
    /// rebuild is tried again on the next call.
    pub fn host_preferences_changed(
        &mut self,
        preferences: HostPreferences,
    ) -> Result<bool, AppError> {
        if self.host_preferences != preferences {
            self.host_preferences = preferences;
            self.host_preferences_rebuild_pending |= self.app.host_preferences_changed(preferences);
        }
        if !self.host_preferences_rebuild_pending {
            return Ok(false);
        }
        self.rebuild()?;
        self.host_preferences_rebuild_pending = false;
        Ok(true)
    }

    /// The last report of the host. Empty until a host reports.
    pub fn host_preferences(&self) -> HostPreferences {
        self.host_preferences
    }

    /// The most recently accepted host preference, even for an app that
    /// chooses to keep its view. Starts at `Normal`.
    pub fn display_contrast(&self) -> DisplayContrast {
        self.display_contrast
    }

    /// Report a changed preference and rebuild only if the app asks for it.
    /// Return true when a new frame is needed, either for a rebuilt view or
    /// for a changed extended selection palette. Repeating an accepted
    /// preference does no work. If the new view fails
    /// validation, keep the previous view and preference so a host may retry.
    pub fn set_display_contrast(&mut self, contrast: DisplayContrast) -> Result<bool, AppError> {
        let previous = self.display_contrast;
        if contrast == previous {
            return Ok(false);
        }
        if !self.app.display_contrast_changed(contrast) {
            let redraw =
                frame_paint::selection_colors(previous) != frame_paint::selection_colors(contrast);
            self.display_contrast = contrast;
            return Ok(redraw);
        }
        let prepared = match self.prepare_view() {
            Ok(prepared) => prepared,
            Err(error) => {
                self.app.display_contrast_changed(previous);
                return Err(error);
            }
        };
        self.display_contrast = contrast;
        self.rebuild_prepared(Some(prepared))?;
        Ok(true)
    }

    /// Cancel a pointer sequence without invoking a destination or dismissal.
    pub fn cancel_pointer(&mut self) -> Result<bool, AppError> {
        self.magnify_burst = None;
        let nested = self.touch.as_mut().and_then(|touch| touch.nested.take());
        let nested_message = match nested {
            Some(route) => self.cancel_nested_route(route)?,
            None => None,
        };
        let rollback = self.cancel_touch_scroll();
        let touch_changed = self.cancel_touch_contact();
        let changed = self.cancel_press_ripple()
            || touch_changed
            || self.pressed.is_some()
            || self.keyboard_press.is_some()
            || self.hovered.is_some()
            || self.range_drag.is_some()
            || self.text_drag.is_some()
            || self.modal_outside;
        self.clear_modal_pointer();
        let drag = self.cancel_drag();
        let raw = self.cancel_raw_pointer_capture(
            self.pointer_position.unwrap_or((0., 0.)),
            Modifiers::default(),
        );
        rollback?;
        let drag = drag?;
        let raw = raw?;
        let nested_changed = self.message(nested_message)?;
        Ok(changed || drag || raw || nested_changed)
    }

    /// Cancel a pending or claimed contact on a paired slider.
    /// Return false when the host has no paired contact to cancel.
    pub fn cancel_slider_pair_capture(&mut self) -> Result<bool, AppError> {
        if self.has_slider_pair_capture() {
            self.cancel_pointer()
        } else {
            Ok(false)
        }
    }

    /// Let the host associate its physical pointer ID with this contact.
    #[doc(hidden)]
    pub fn has_slider_pair_capture(&self) -> bool {
        self.range_drag
            .as_ref()
            .is_some_and(controls::RangeDrag::is_pair)
    }

    /// Invalidate pointer geometry before the next resize or scale redraw.
    pub fn pointer_geometry_changed(&mut self) -> Result<bool, AppError> {
        self.pointer_geometry_current = false;
        self.discard_wheel_burst();
        self.magnify_burst = None;
        let ripple_changed = self.cancel_press_ripple();
        let pointer_changed = self.pointer_position.take().is_some();
        let cancelled = if self.touch.is_some()
            || self
                .range_drag
                .as_ref()
                .is_some_and(controls::RangeDrag::has_input_policy)
        {
            self.cancel_pointer()?
        } else {
            let drag = self.cancel_drag()?;
            let raw = self.cancel_raw_pointer_capture((0., 0.), Modifiers::default())?;
            drag || raw
        };
        Ok(cancelled || ripple_changed || (pointer_changed && self.app.observes_frame_input()))
    }

    /// Whether the current touch moves content or a control of the app. A web
    /// host then keeps the browser from scrolling the page with it.
    #[doc(hidden)]
    pub fn owns_touch(&self) -> bool {
        self.has_captured_drag() || self.range_drag.is_some()
    }

    fn has_captured_drag(&self) -> bool {
        self.captured_drag.is_some() || self.has_touch_scroll_capture()
    }

    fn cancel_drag_for_editing(&mut self) -> Result<bool, AppError> {
        if self.has_touch_scroll_capture() {
            self.cancel_pointer()
        } else {
            self.cancel_drag()
        }
    }

    fn drag_scope(&self) -> Option<&str> {
        self.active_scope_root()
            .and_then(|id| self.dom.get(id).ok()?.stable_id())
    }

    fn protects_composition(&self, id: NodeId) -> bool {
        self.bindings
            .get(&id)
            .is_some_and(|b| b.protect_composition_on_press)
            && self.has_pending_composition()
    }
    fn has_pending_composition(&self) -> bool {
        self.editors
            .values()
            .any(TextEditor::has_pending_composition)
    }
    /// Whether a press at these logical coordinates is guarded while an
    /// IME replacement is pending. Hosts can consult this before a native
    /// focus transfer would end composition. This does not dispatch the press.
    pub fn pointer_preserves_composition(&self, x: f32, y: f32) -> bool {
        let hit = self.raw_hit(x, y);
        let hit = self
            .horizontal_pair_at(hit, x, y)
            .map(|pair| pair.thumb)
            .or(hit);
        self.protects_pointer_composition(hit)
            || (self.has_pending_composition() && self.drag_candidate(hit, x, y).is_some())
    }
    fn protects_pointer_composition(&self, hit: Option<NodeId>) -> bool {
        if let Some(id) = hit {
            return self.protects_composition(id);
        }
        // IME events invalidate the old text layout and hit geometry. A
        // press arriving before redraw might be on a protected control.
        self.computed.is_none()
            && self.has_pending_composition()
            && self.bindings.iter().any(|(id, binding)| {
                (binding.protect_composition_on_press
                    && self.in_scope(*id)
                    && self.dom.get(*id).is_ok_and(|n| n.is_focusable()))
                    || (!binding.drag_bindings.is_empty() && self.in_drag_scope(*id))
            })
    }
    /// A handle for posting messages that run after the current update.
    pub fn queue(&self) -> Queue<A::Message> {
        self.queue.clone()
    }
    /// Apply a message outside input dispatch, then run queued messages and
    /// rebuild once. Used for timers, async results and tests.
    pub fn apply(&mut self, message: A::Message) -> Result<(), AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.mark_incomplete();
        }
        self.queue.post(message);
        self.flush()
    }
    /// Run the app's `wake` hook, then queued messages, then rebuild once.
    /// The platform host calls this once per coalesced wake.
    pub fn wake(&mut self) -> Result<(), AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.mark_incomplete();
        }
        self.app.wake();
        self.flush()
    }
    /// The host calls this when the user asks to close the window. Runs the
    /// app's `close_requested` hook once, then queued messages, then
    /// rebuilds. Returns `true` when the window should close now.
    pub fn request_close(&mut self) -> Result<bool, AppError> {
        let decision = self.app.close_requested();
        // Run what the hook posted and rebuild, also after a veto.
        self.flush()?;
        let closed_by_app = self.take_close();
        Ok(decision == CloseDecision::Allow || closed_by_app)
    }
    /// True once, after the app called `Queue::close`. The host checks it
    /// after each input, wake or flush.
    pub fn take_close(&mut self) -> bool {
        self.queue.1.replace(false)
    }
    #[cfg(feature = "devtools")]
    pub fn queue_len(&self) -> usize {
        self.queue.0.borrow().len()
    }
    /// Run queued messages in order, including ones posted by `update`
    /// while this runs, then rebuild once.
    pub fn flush(&mut self) -> Result<(), AppError> {
        let result = self.run_queue();
        #[cfg(feature = "devtools")]
        self.trace_error(&result);
        result
    }
    fn run_queue(&mut self) -> Result<(), AppError> {
        loop {
            let next = self.queue.0.borrow_mut().pop_front();
            let Some(message) = next else { break };
            #[cfg(feature = "devtools")]
            devtools_input::record_message();
            #[cfg(feature = "devtools")]
            let start = self.trace_message(&message);
            self.app.update(message);
            #[cfg(feature = "devtools")]
            self.trace_update(start);
        }
        self.rebuild()
    }
    fn rebuild(&mut self) -> Result<(), AppError> {
        self.rebuild_prepared(None)
    }

    fn rebuild_prepared(
        &mut self,
        prepared: Option<PreparedView<A::Message>>,
    ) -> Result<(), AppError> {
        self.discard_wheel_burst();
        self.magnify_burst = None;
        if !self.app.observes_frame_input() {
            self.press_observation.clear_application();
        }
        let keyboard_scroll = self.take_keyboard_scroll_rebuild();
        #[cfg(feature = "devtools")]
        let start = self.trace_now();
        self.accessibility = None;
        let result = prepared
            .map_or_else(|| self.prepare_view(), Ok)
            .map(|view| self.install_view(view));
        if result.is_ok() {
            self.retain_accessibility_presses(false);
            self.accessibility = Some(accessibility::Revision::default());
            self.animation_rebuild_pending = false;
            self.reconcile_press_ripple();
            self.restore_keyboard_scroll_after_rebuild(keyboard_scroll);
        } else {
            self.discard_keyboard_scroll_steps();
            self.discard_app_requests();
            self.retained_presses.clear();
            self.cancel_press_ripple();
            self.discard_drag();
            self.discard_raw_pointer_capture();
            if let Some(route) = self.touch.as_mut().and_then(|touch| touch.nested.take()) {
                self.nested_abort = Some(route);
            }
            let _ = self.cancel_touch_scroll();
            if self.cancel_touch_contact()
                || self.active_scope_root().is_some()
                || self.has_slider_pair_capture()
            {
                self.clear_modal_pointer();
            }
        }
        #[cfg(feature = "devtools")]
        self.trace_span(
            start,
            trace::Data::Rebuild {
                nodes: self.dom.len() as u32,
            },
        );
        result?;
        if let Some(route) = self.nested_abort.take() {
            let message = self.cancel_nested_route(route)?;
            self.message(message)?;
        }
        self.reconcile_nested_touch()?;
        self.reconcile_touch_scroll()?;
        self.reconcile_raw_pointer_capture()?;
        self.reconcile_drag_binding()
    }
    fn prepare_view(&self) -> Result<PreparedView<A::Message>, AppError> {
        /// Record the enabled text inputs of each parked subtree. They need
        /// stable IDs, because their editors are kept by ID.
        fn parked_editors_of<M>(
            view: &View<M>,
            editors: &mut BTreeSet<String>,
            parked: bool,
            disabled: bool,
        ) -> Result<(), AppError> {
            let parked = parked || view.parked;
            let disabled = disabled || view.node.is_disabled();
            if parked && !disabled && view.node.role() == Role::TextInput {
                let id = view
                    .node
                    .stable_id()
                    .ok_or_else(|| AppError::MissingId(view.node.name().to_owned()))?;
                if !editors.insert(id.to_owned()) {
                    return Err(DomError::DuplicateId(id.to_owned()).into());
                }
            }
            view.children
                .iter()
                .try_for_each(|child| parked_editors_of(child, editors, parked, disabled))
        }
        fn add<M>(
            view: View<M>,
            dom: &mut MicroDom,
            parent: Option<NodeId>,
            bindings: &mut BTreeMap<NodeId, Binding<M>>,
            paint_bindings: &mut editor_paint::PaintBindings,
            disabled: bool,
            inherited_suppression: Option<&Rc<InteractionSuppression>>,
        ) -> Result<(), AppError> {
            // `parked_editors` has recorded what a parked subtree keeps.
            if view.parked {
                return Ok(());
            }
            let disabled_menu_tab_stop =
                (!disabled && view.node.is_disabled() && view.permits_disabled_menu_focus())
                    .then(|| view.node.clone().disabled(false).is_tab_stop());
            let disabled = disabled || view.node.is_disabled();
            let suppression = inherited_suppression.or(view.interaction_suppression.as_ref());
            let rare = view.rare.map(|rare| *rare).unwrap_or_default();
            let node = view.node.disabled(disabled);
            if (node.is_focusable()
                || disabled_menu_tab_stop.is_some()
                || view.roving.is_some()
                || view.dismiss.is_some()
                || view.modal_layer.is_some_and(ModalLayer::is_retiring)
                || view.stick
                || rare.keyboard_scroll.is_set()
                || view.observe_scroll_geometry
                || view.horizontal_touch_scroll
                || view.vertical_touch_scroll
                || rare.drag_vertical_touch.is_some()
                || rare.nested_touch.is_some()
                || view.vertical_scroll.is_some()
                || view.horizontal_scroll.is_some()
                || !rare.gestures.is_empty()
                || rare.slider_pair.is_some()
                || view.accessible_scroll
                || view.accessible_scroll_pages
                || !rare.drag_bindings.is_empty())
                && node.stable_id().is_none()
            {
                return Err(AppError::MissingId(node.name().to_owned()));
            }
            if node.role() == Role::Slider
                && (node.range_value().is_none_or(|v| !v.is_valid())
                    || (!disabled && view.value.is_none()))
            {
                return Err(AppError::InvalidRange(
                    node.stable_id().unwrap_or(node.name()).to_owned(),
                ));
            }
            if node.accessibility_adjustable().is_some() && !disabled && view.value.is_none() {
                return Err(AppError::InvalidRange(
                    node.stable_id().unwrap_or(node.name()).to_owned(),
                ));
            }
            if node.role() == Role::TextInput
                && !disabled
                && !view.text_options.read_only
                && view.input.is_none()
            {
                return Err(AppError::MissingInputHandler(
                    node.stable_id().unwrap_or(node.name()).to_owned(),
                ));
            }
            let protected_value: Option<Box<str>> = node
                .input_hints()
                .is_some_and(|hints| hints.password == surface::PasswordMode::Hidden)
                .then(|| node.text_value().unwrap_or_default().into());
            let node = match &protected_value {
                Some(value) => node.text(editing::mask(value)),
                None => node,
            };
            let id = if let Some(parent) = parent {
                dom.append(parent, node)?
            } else {
                dom.root()
            };
            if let Some(paint) = view.paint_contour {
                paint_bindings.retained_contours.push((id, paint));
            }
            if let Some(transform) = view.subtree_transform {
                paint_bindings.subtree_transforms.push((id, transform));
            }
            if let Some(paint) = rare.text_input_paint {
                paint_bindings.text_inputs.push((id, paint));
            }
            let keyboard_scroll = rare.keyboard_scroll;
            bindings.insert(
                id,
                Binding {
                    activate: view.activate,
                    focus_after_activation: view.focus_after_activation,
                    suppress_repeated_activation: view.suppress_repeated_activation,
                    menu_keyboard_navigation: view.menu_keyboard_navigation,
                    disabled_menu_tab_stop,
                    input: view.input,
                    text_options: view.text_options,
                    protected_value,
                    caret_at_end_on_value_change: rare.caret_at_end_on_value_change,
                    single_line_vertical_placement: view.single_line_vertical_placement,
                    single_line_text_alignment: view.single_line_text_alignment,
                    single_line_text_horizontal_inset: view.single_line_text_horizontal_inset,
                    single_line_text_horizontal_bounds: rare.single_line_text_horizontal_bounds,
                    multiline_text_viewport: rare.multiline_text_viewport,
                    text_input_hover_action: rare.text_input_hover_action,
                    text_input_placeholder: view.text_input_placeholder,
                    placeholder_presentation: view.placeholder_presentation,
                    value: view.value,
                    accessible_slider_adjustment: view.accessible_slider_adjustment,
                    slider_input: view.slider_input,
                    slider_pair: rare.slider_pair,
                    slider_limits: None,
                    accessible_step: view.accessible_step,
                    roving: view.roving,
                    dismiss: view.dismiss,
                    modal_escape: view.modal_escape,
                    modal_dismissal: view.modal_dismissal,
                    block_application_shortcuts: view.block_application_shortcuts,
                    dismiss_on_tab: view.dismiss_on_tab,
                    modal_focus_fallback: rare.modal_focus_fallback,
                    modal_initial_focus: rare.modal_initial_focus,
                    cancel_within: view.cancel_within,
                    key: view.key,
                    translate_command_keys: rare.translate_command_keys,
                    focus_shortcuts: view.focus_shortcuts,
                    key_focus_navigation: view.key_focus_navigation,
                    key_focus_input: view.key_focus_input,
                    focus_navigation: view.focus_navigation,
                    context: view.context,
                    stick: view.stick,
                    keyboard_scroll: keyboard_scroll.on,
                    keyboard_scroll_target: keyboard_scroll.target,
                    keyboard_scroll_session: keyboard_scroll.session,
                    observe_scroll_geometry: view.observe_scroll_geometry,
                    horizontal_touch_scroll: view.horizontal_touch_scroll,
                    vertical_touch_scroll: view.vertical_touch_scroll,
                    drag_vertical_touch: rare.drag_vertical_touch,
                    nested_touch: rare.nested_touch,
                    nested_touch_layout_passthrough: view.nested_touch_layout_passthrough,
                    vertical_scroll: view.vertical_scroll,
                    horizontal_scroll: view.horizontal_scroll,
                    gestures: rare.gestures,
                    pointer_input: rare.pointer_input,
                    cursor: view.cursor,
                    drag_bindings: rare.drag_bindings,
                    accessible_activation: view.accessible_activation,
                    press_lease: rare.press_lease,
                    description: view.description,
                    focus_after_removal: view.focus_after_removal,
                    protect_composition_on_press: view.protect_composition_on_press,
                    focus_on_pointer_release: view.focus_on_pointer_release,
                    accessible_scroll: view.accessible_scroll,
                    accessible_scroll_pages: view.accessible_scroll_pages,
                    visual_overlay: view.visual_overlay,
                    modal_layer: view.modal_layer,
                    modal_descendants_only: view.modal_descendants_only,
                    modal_panel_opacity: view.modal_panel_opacity,
                    modal_panel_transform: view.modal_panel_transform,
                    interaction_suppression: suppression.cloned(),
                },
            );
            for child in view.children {
                add(
                    child,
                    dom,
                    Some(id),
                    bindings,
                    paint_bindings,
                    disabled,
                    suppression,
                )?;
            }
            Ok(())
        }
        let (view, reads_viewport) =
            dispatch_context::build_with_viewport(self.app_viewport, || self.app.view());
        self.view_reads_viewport.set(reads_viewport);
        if view.parked {
            return Err(DomError::InvalidTree(0).into());
        }
        let mut dom = MicroDom::new(view.node.clone());
        let mut bindings = BTreeMap::new();
        let mut paint_bindings = editor_paint::PaintBindings::default();
        let mut parked_editors = BTreeSet::new();
        parked_editors_of(&view, &mut parked_editors, false, false)?;
        add(
            view,
            &mut dom,
            None,
            &mut bindings,
            &mut paint_bindings,
            false,
            None,
        )?;
        if let Some(id) = parked_editors.iter().find(|id| dom.by_id(id).is_some()) {
            return Err(DomError::DuplicateId(id.clone()).into());
        }
        slider_pair::bind_limits(&dom, &mut bindings)?;
        for (key, (x, y)) in &self.scroll {
            if let Some(id) = dom.by_id(key) {
                let mut style = dom.get(id)?.style().clone();
                style.scroll_x = *x;
                style.scroll_y = *y;
                dom.set_style(id, style)?;
            }
        }
        Ok(PreparedView {
            dom,
            bindings,
            paint_bindings,
            parked_editors,
        })
    }

    fn install_view(&mut self, prepared: PreparedView<A::Message>) {
        let focus_after_removal = self
            .focused_node()
            .filter(|id| self.in_scope(*id))
            .and_then(|id| self.bindings.get(&id))
            .map(|binding| binding.focus_after_removal.clone())
            .unwrap_or_default();
        let retained_roving_focus = self.capture_retained_roving_focus();
        let pressed_role = self
            .pressed
            .as_deref()
            .and_then(|key| self.dom.by_id(key))
            .and_then(|id| self.dom.get(id).ok())
            .map(Node::role);
        let pressed_lease = self.pressed_lease();
        if self.layout_focus.is_some() && self.focused_reveal_inset_grew(&prepared.dom) {
            self.layout_focus = None;
        }
        self.dom = prepared.dom;
        self.has_scroll_input_handler = prepared
            .bindings
            .values()
            .any(|binding| binding.gestures.scroll.is_some());
        self.bindings = prepared.bindings;
        self.paint_bindings = prepared.paint_bindings;
        self.parked_editors = prepared.parked_editors;
        // Only a request that waits for a composition needs the old focus.
        let focus_before = self.deferred_focus.is_some().then(|| self.focused.clone());
        self.reconcile_editors();
        self.computed = None;
        self.reconcile_controls(focus_after_removal, retained_roving_focus);
        self.reconcile_scrollbars();
        if self.focused.as_ref().is_some_and(|key| {
            self.dom
                .by_id(key)
                .is_none_or(|id| !self.focus_eligible(id))
        }) {
            self.set_focus(None);
        }
        if let Some(before) = focus_before {
            self.follow_rebuild_focus(&before);
        }
        self.settle_focus_request(false);
        self.apply_text_selection_requests();
        self.retain_slider_space_focus();
        self.hovered = self.hovered.take().filter(|key| {
            self.dom
                .by_id(key)
                .is_some_and(|id| self.has_interaction_binding(id))
        });
        self.pressed = self.pressed.take().filter(|key| {
            self.dom.by_id(key).is_some_and(|id| {
                self.in_scope(id)
                    && self
                        .dom
                        .get(id)
                        .is_ok_and(|node| node.is_focusable() && Some(node.role()) == pressed_role)
            })
        });
        // A held press belongs to the operation that was bound when it began.
        if !AccessibilityPress::same(pressed_lease.as_ref(), self.pressed_lease().as_ref()) {
            self.pressed = None;
        }
        if self
            .keyboard_press
            .as_ref()
            .is_some_and(|kp| self.pressed.as_deref() != Some(kp.owner.as_str()))
        {
            self.keyboard_press = None;
        }
    }

    pub fn render(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<DisplayList, AppError> {
        self.render_with(width, height, measurer)
    }

    /// Render one frame with extended geometry and shadows. The extended
    /// renderer uses the host's selection palette in forced colors.
    pub fn render_extended(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<ExtendedDisplayList, AppError> {
        self.render_with(width, height, measurer)
    }

    fn render_with<P: frame_paint::FramePaint>(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<P, AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.record_frame(width, height);
        }
        let result = self.render_frame(width, height, measurer);
        self.pointer_geometry_current = result.is_ok();
        if let Err(ref _err) = result {
            #[cfg(feature = "devtools")]
            log::error!(target: "surface_app", "render failed: {_err}");
            // Roll back a live gesture without replacing the render error.
            let _ = self.cancel_pointer();
            self.discard_wheel_burst();
            self.animation_request_next = false;
            self.computed = None;
            self.ime_area = None;
            self.pending_accessibility_scroll = None;
            // A reveal request belongs to this frame. A later one must not run it.
            drop(self.take_reveal_requests());
        }
        self.keyboard_scroll_rendered(result.is_ok());
        self.accessibility_rendered(result.is_ok());
        #[cfg(feature = "devtools")]
        self.trace_error(&result);
        result
    }
    fn render_frame<P: frame_paint::FramePaint>(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<P, AppError> {
        self.set_viewport(width, height)?;
        if width.is_finite() && height.is_finite() && width > 0. && height > 0. {
            self.replay_wheel_burst(width, height, measurer)?;
            self.replay_magnify_burst(width, height, measurer)?;
            self.animate_application()?;
            self.advance_touch_motion()?;
        }
        // A frame ends the wait for a commit after an empty preedit.
        let scroll_focus = self.keyboard_scroll_focus();
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        self.end_keyboard_scroll_focus(scroll_focus);
        let text_scale = self.app.text_scale();
        let text_scale = if text_scale.is_finite() && text_scale > 0. {
            text_scale
        } else {
            1.
        };

        #[cfg(feature = "devtools")]
        let start = self.trace_now();
        let (mut display_dom, mut decorations, mut computed) =
            self.layout_editing(width, height, text_scale, measurer)?;
        if self.resolve_pending_roving_focus(&computed)
            && self
                .focused
                .as_ref()
                .is_some_and(|key| self.editors.contains_key(key))
        {
            (display_dom, decorations, computed) =
                self.layout_editing(width, height, text_scale, measurer)?;
        }
        let viewport_changed = self.layout_viewport != Some((width, height));
        if viewport_changed
            && self.layout_viewport.is_some()
            && self
                .bindings
                .values()
                .any(|binding| binding.observe_scroll_geometry)
        {
            // The frame callback ran before the new layout. Let it observe
            // the resized geometry even if the scroll offset did not change.
            self.animation_request_next = true;
        }
        if self.focused != self.layout_focus
            || viewport_changed
            || self.layout_text_scale != text_scale
        {
            if let Some(focused) = self.focused_node() {
                for ancestor in self.scroll_ancestors(focused) {
                    if self.reveal_in(focused, ancestor, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                }
            }
            self.layout_focus.clone_from(&self.focused);
            self.layout_viewport = Some((width, height));
            self.layout_text_scale = text_scale;
        }
        if let Some(key) = self.pending_multiline_caret_reveal.take() {
            if let Some(focused) = self
                .focused_node()
                .filter(|id| self.focused() == Some(key.as_str()) && self.in_scope(*id))
            {
                for ancestor in self.scroll_ancestors(focused) {
                    if !self.in_scope(ancestor) {
                        break;
                    }
                    let Some(caret) = self.multiline_caret(&key) else {
                        break;
                    };
                    if self.reveal_rect_in(ancestor, &computed, caret)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                }
            }
        }
        for reveal in self.take_reveal_requests() {
            let Some(id) = self
                .dom
                .by_id(&reveal.target)
                .filter(|id| self.in_scope(*id))
            else {
                continue;
            };
            for ancestor in self.scroll_ancestors(id) {
                if !self.in_scope(ancestor) {
                    break;
                }
                if reveal.every_ancestor {
                    if self.reveal_in(id, ancestor, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                } else if self.reveal_moves(id, ancestor, &computed)? {
                    if self.reveal_in(id, ancestor, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                    break;
                }
            }
        }
        if let Some(pending) = self.pending_accessibility_scroll.take() {
            match pending {
                accessibility::PendingScroll::IntoView(target) => {
                    if let Some(target) = self.check_accessibility_reveal(&target, &computed) {
                        for ancestor in self.scroll_ancestors(target) {
                            if !self.in_scope(ancestor) {
                                break;
                            }
                            if self.reveal_in(target, ancestor, &computed)? {
                                (display_dom, decorations, computed) =
                                    self.layout_editing(width, height, text_scale, measurer)?;
                            }
                        }
                    }
                }
                accessibility::PendingScroll::Page(target) => {
                    if self.apply_accessibility_scroll_page(&target, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                }
            }
        }
        if self.apply_scroll_control(&computed)? {
            (display_dom, decorations, computed) =
                self.layout_editing(width, height, text_scale, measurer)?;
        }
        self.report_cell_grid_fits(&computed, measurer);
        self.report_layout_geometry(&computed);
        let editor_paint = self.resolve_text_input_paint(&mut computed, measurer);
        let mut paint_groups = Vec::new();
        let viewport = computed.viewport;
        self.dom.apply_modal_layers_with_panel_ranges(
            &mut computed.paint_order,
            &self.modal_layers,
            |panel, range| {
                if !P::PAINT_GROUPS {
                    return;
                }
                let binding = &self.bindings[&panel];
                if binding.visual_overlay || binding.modal_layer.is_none() {
                    return;
                }
                let opacity = binding.modal_panel_opacity.as_ref().map(|paint| paint());
                let transform = binding
                    .modal_panel_transform
                    .as_ref()
                    .and_then(|paint| paint());
                if let Some(effect) = frame_paint::group_effect(viewport, opacity, transform) {
                    paint_groups.push((range, effect));
                }
            },
        );
        if P::PAINT_GROUPS {
            frame_paint::extend_subtree_groups(
                &self.dom,
                &computed,
                &self.paint_bindings.subtree_transforms,
                &mut paint_groups,
            );
        }
        #[cfg(feature = "devtools")]
        self.trace_span(
            start,
            trace::Data::Layout {
                nodes: computed.nodes.len() as u32,
            },
        );
        #[cfg(feature = "devtools")]
        let start = self.trace_now();
        let focused = self.focused.as_ref().and_then(|id| self.dom.by_id(id));
        display_dom.set_keyboard_focus_visible(self.keyboard_focus_visible);
        display_dom.set_mouse_hover_visible(self.pointer_position.is_some());
        if matches!(self.display_contrast, DisplayContrast::Forced(_)) {
            display_dom.clear_edge_fades();
        }
        let interaction = surface::InteractionState {
            hovered: self.hovered.as_ref().and_then(|id| self.dom.by_id(id)),
            pressed: self.pressed.as_ref().and_then(|id| self.dom.by_id(id)),
        };
        self.present_motion(&mut display_dom, &computed, focused, interaction)?;
        self.present_press_ripple(&mut display_dom, &computed)?;
        for (id, paint) in &self.paint_bindings.retained_contours {
            display_dom.set_presented_fill_contour(*id, paint())?;
        }
        for (id, paint) in editor_paint {
            paint.apply(&mut display_dom, id)?;
        }
        if P::PAINT_GROUPS {
            self.extend_overscroll_group(&computed, &mut paint_groups);
        }
        let scrollbars = self.scrollbar_paint(&display_dom, &computed);
        let list = P::compile(
            &display_dom,
            &computed,
            focused,
            &decorations,
            interaction,
            frame_paint::selection_colors(self.display_contrast),
            &paint_groups,
            &scrollbars,
        );
        #[cfg(feature = "devtools")]
        self.trace_paint(start, list.len());
        #[cfg(feature = "devtools")]
        {
            // Moved, not copied: keeping the frame allocates nothing.
            self.paint_frame = Some(paint_export::PaintFrame {
                dom: display_dom,
                decorations,
                focused,
                interaction,
            });
        }
        self.refresh_point_drag_layout(&computed);
        self.computed = Some(computed);
        Ok(list)
    }
    fn hit(&self, x: f32, y: f32) -> Option<NodeId> {
        let id = self.raw_hit(x, y)?;
        if self.bindings.get(&id)?.slider_limits.is_some() {
            Some(
                self.horizontal_pair_at(Some(id), x, y)
                    .map_or(id, |pair| pair.thumb),
            )
        } else {
            Some(id)
        }
    }
    fn raw_hit(&self, x: f32, y: f32) -> Option<NodeId> {
        self.computed
            .as_ref()?
            .hit_test_where(&self.dom, x, y, |id| self.in_scope(id))
    }
    fn stable(&self, id: NodeId) -> Option<String> {
        self.dom.get(id).ok()?.stable_id().map(str::to_owned)
    }
    fn focused_node(&self) -> Option<NodeId> {
        self.dom.by_id(self.focused.as_deref()?)
    }
    fn cancel_within_focus(&self) -> Option<A::Message> {
        if self.active_scope_root().is_some() {
            return None;
        }
        let mut id = self.focused_node().filter(|id| self.in_scope(*id))?;
        loop {
            if let Some(message) = self.bindings.get(&id)?.cancel_within.clone() {
                return Some(message);
            }
            id = self.dom.get(id).ok()?.parent()?;
        }
    }
    fn message(&mut self, message: Option<A::Message>) -> Result<bool, AppError> {
        if let Some(message) = message {
            self.queue.post(message);
            self.flush()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    /// The host calls this for each key press before the field handles it.
    /// Returns `true` when a focused handler, scoped shortcut or repeat guard
    /// consumes the press. During IME composition, the field keeps its keys.
    pub fn key(&mut self, press: &KeyPress) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        {
            let private = self.focused_is_password();
            if let Some(recorder) = self.replay.as_mut() {
                recorder.record_key(press, private);
            }
        }
        #[cfg(feature = "devtools")]
        let span = self.trace_input("Key", None, None, None);
        let scroll_focus = self.keyboard_scroll_focus();
        // A focus request that waits moves focus first. Then the handler of
        // the old focus does not run, and the key goes to the target.
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        let result = self.key_press(press);
        self.end_keyboard_scroll_focus(scroll_focus);
        self.retain_slider_space_focus();
        if matches!(result, Ok(true)) {
            self.keyboard_focus_visible = true;
        }
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }

    /// Notify the runtime of a logical key release. A held Space activates
    /// its control here. A host also sends `Event::Blur` when it loses input
    /// focus and may miss a release.
    pub fn key_released(&mut self, key: &Key) {
        let _ = self.release_key(key);
    }

    /// Notify the runtime of a logical key release and report whether it
    /// released a held keyboard press or ripple that needs a redraw.
    /// Use [`Runtime::try_release_key`] to see an activation error.
    pub fn release_key(&mut self, key: &Key) -> bool {
        match self.try_release_key(key) {
            Ok(released) => released,
            Err(_error) => {
                #[cfg(feature = "devtools")]
                log::error!(target: "surface_app", "activation on key release failed: {_error}");
                true
            }
        }
    }

    /// Like [`Runtime::release_key`]. A held Space activates its control
    /// here, unless focus, the focus scope or the control changed since the
    /// press.
    pub fn try_release_key(&mut self, key: &Key) -> Result<bool, AppError> {
        if *key == Key::Space {
            self.slider_space_owner = None;
        }
        let pending = self
            .keyboard_press
            .as_ref()
            .filter(|press| {
                *key == Key::Space
                    && press.activate_on_release
                    && press.scope_epoch == self.scope_epoch
            })
            .map(|press| press.owner.clone());
        let released = self.release_keyboard_press(key);
        if let Some(owner) = pending {
            let current = self.focused.as_deref() == Some(owner.as_str())
                && !self.has_pending_composition()
                && self
                    .dom
                    .by_id(&owner)
                    .is_some_and(|id| self.in_scope(id) && self.focus_eligible(id));
            if current {
                self.keyboard_focus_visible = true;
                self.activate(&owner)?;
            }
        }
        Ok(released)
    }

    fn retain_slider_space_focus(&mut self) {
        if self.slider_space_owner.is_some() && self.slider_space_owner != self.focused {
            self.slider_space_owner = None;
        }
    }

    fn key_press(&mut self, press: &KeyPress) -> Result<bool, AppError> {
        let _input_time =
            dispatch_context::enter_input_time(self.input_time_ms(), self.scope_epoch);
        // The composition owns the keys. Enter commits the candidate.
        if self.editors.values().any(|editor| editor.is_composing()) {
            return Ok(false);
        }
        let Some(id) = self.focused_node() else {
            return Ok(false);
        };
        let disabled_menu_item = self
            .bindings
            .get(&id)
            .is_some_and(Binding::disabled_menu_focus);
        let modifiers = press.modifiers;
        let activation_key = matches!(press.key, Key::Enter | Key::Space)
            && !modifiers.control
            && !modifiers.alt
            && !modifiers.meta;
        if disabled_menu_item && activation_key {
            return Ok(true);
        }
        if let Some(message) = self
            .bindings
            .get(&id)
            .filter(|binding| !binding.disabled_menu_focus())
            .and_then(|binding| binding.key.clone())
            .and_then(|handler| handler(press))
        {
            #[cfg(feature = "devtools")]
            if let (Some(recorder), Some(focused)) = (&mut self.trace, &self.focused) {
                recorder.set_source(focused, trace::Handler::Key);
            }
            return self.message(Some(message));
        }
        if self.navigate_key_focus(id, press)? || self.focus_shortcut(id, press) {
            return Ok(true);
        }
        if !self.has_pending_composition() {
            let handled = match &press.key {
                Key::ArrowUp | Key::ArrowDown if modifiers.is_empty() => {
                    self.open_menu_by_arrow(id, press.repeat)?
                }
                Key::Character(letter)
                    if !modifiers.control && !modifiers.alt && !modifiers.meta =>
                {
                    self.focus_menu_letter(id, letter)
                }
                _ => false,
            };
            if handled {
                return Ok(true);
            }
        }
        if press.key == Key::Space
            && press.modifiers.is_empty()
            && self.in_scope(id)
            && self.focus_eligible(id)
            && self
                .dom
                .get(id)
                .is_ok_and(|node| node.role() == Role::Slider)
            && self
                .bindings
                .get(&id)
                .is_some_and(|binding| binding.value.is_some())
        {
            if !press.repeat {
                self.slider_space_owner.clone_from(&self.focused);
            }
            return Ok(true);
        }
        if press.repeat {
            return Ok(activation_key
                && !self.has_pending_composition()
                && self.in_scope(id)
                && self.bindings.get(&id).is_some_and(|binding| {
                    // Space acts on release, so its repeats never act.
                    (binding.suppress_repeated_activation || press.key == Key::Space)
                        && binding.activate.is_some()
                })
                && self
                    .dom
                    .get(id)
                    .is_ok_and(|node| node.is_focusable() && node.role() != Role::TextInput));
        }
        if activation_key
            && !self.has_pending_composition()
            && self.in_scope(id)
            && self.focus_eligible(id)
        {
            if let Some(kb_key) = press_ripple::KeyboardPressKey::from_key(&press.key) {
                self.begin_keyboard_press(id, kb_key);
            }
        }
        Ok(false)
    }

    fn navigate_key_focus(&mut self, id: NodeId, press: &KeyPress) -> Result<bool, AppError> {
        let Some(binding) = self.bindings.get(&id) else {
            return Ok(false);
        };
        let Some(handler) = binding.key_focus_navigation.clone() else {
            return Ok(false);
        };
        let from_editor = binding.key_focus_input != KeyFocusInput::Control;
        let editor_arrow =
            matches!(press.key, Key::ArrowUp | Key::ArrowDown) && press.modifiers.is_empty();
        let editor_submit = binding.key_focus_input == KeyFocusInput::Editor
            && !binding.text_options.multiline
            && press.text_action() == Some(TextAction::Submit);
        if self.has_pending_composition()
            || !self.in_scope(id)
            || !self.dom.get(id).is_ok_and(|node| {
                node.is_focusable() && (node.role() == Role::TextInput) == from_editor
            })
            || (from_editor && !editor_arrow && !editor_submit)
        {
            return Ok(false);
        }
        let navigation = match handler {
            KeyFocusNavigationHandler::Navigation(handler) => match handler(press) {
                Some(navigation) => Ok(navigation),
                None => return Ok(false),
            },
            KeyFocusNavigationHandler::FocusOnly(handler) => match handler(press) {
                Some(target) => Err(target),
                None => return Ok(false),
            },
        };
        if press.repeat {
            return Ok(true);
        }
        #[cfg(feature = "devtools")]
        if let (Some(recorder), Some(focused)) = (&mut self.trace, &self.focused) {
            recorder.set_source(focused, trace::Handler::Key);
        }
        match navigation {
            Ok(navigation) => self.apply_focus_navigation(navigation),
            Err(target) => {
                if self
                    .dom
                    .by_id(&target)
                    .is_some_and(|node| self.in_scope(node) && self.focus_eligible(node))
                    && self.focused.as_deref() != Some(target.as_str())
                {
                    self.set_focus(Some(target));
                    self.computed = None;
                    self.layout_focus = None;
                    self.ime_area = None;
                    self.text_drag = None;
                }
                Ok(true)
            }
        }
    }

    fn focus_shortcut(&mut self, source: NodeId, press: &KeyPress) -> bool {
        let Some(target) = self.focus_shortcut_target(source, press) else {
            return false;
        };
        if !press.repeat && self.focused.as_deref() != Some(target) {
            let target = target.to_owned();
            self.set_focus(Some(target));
            self.computed = None;
            self.layout_focus = None;
            self.ime_area = None;
            self.text_drag = None;
        }
        true
    }

    fn focus_shortcut_target(&self, source: NodeId, press: &KeyPress) -> Option<&str> {
        let focused = self.dom.get(source).ok()?;
        if !self.focus_eligible(source)
            || focused.role() == Role::TextInput
            || self.has_pending_composition()
        {
            return None;
        }
        let mut owner = Some(source);
        while let Some(id) = owner.filter(|id| self.in_scope(*id)) {
            let binding = self.bindings.get(&id)?;
            if let Some(shortcut) = binding
                .focus_shortcuts
                .iter()
                .find(|chord| chord.matches(press))
            {
                let target = self.dom.by_id(&shortcut.message)?;
                return (self.in_scope(target)
                    && self.descendant(target, id)
                    && self.focus_eligible(target)
                    && self.has_tab_extent(target))
                .then_some(shortcut.message.as_str());
            }
            owner = self.dom.get(id).ok()?.parent();
        }
        None
    }
    /// The host calls this after `key` returns `false`. Sends the message
    /// of the first matching `Application::shortcuts` entry and returns
    /// `true`. Returns `false` during an IME composition, with no match,
    /// and for a chord a focused text field owns: any chord without Control
    /// or Command, and Cmd/Ctrl with A, C, X, V, Z or Y. A repeated press
    /// that matches is consumed and sends nothing.
    pub fn shortcut(&mut self, press: &KeyPress) -> Result<bool, AppError> {
        let scroll_focus = self.keyboard_scroll_focus();
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        self.end_keyboard_scroll_focus(scroll_focus);
        if self.editors.values().any(|editor| editor.is_composing()) {
            return Ok(false);
        }
        if self.input_snapshot().is_some() && keys::field_owns(press) {
            return Ok(false);
        }
        let Some(shortcut) = self.app.shortcuts().into_iter().find(|s| s.matches(press)) else {
            return Ok(false);
        };
        if press.repeat || self.scopes_block_application_shortcuts() {
            return Ok(true);
        }
        self.message(Some(shortcut.message))
    }
    /// Semantic drivers and platform input use the same activation path.
    pub fn activate(&mut self, stable_id: &str) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.record_activate(stable_id);
        }
        #[cfg(feature = "devtools")]
        let span = self.trace_input("ActivateId", Some(stable_id), None, None);
        let scroll_focus = self.keyboard_scroll_focus();
        // A focus request that waits is older than this activation. Apply
        // it first, so a later rebuild cannot pull focus back to it.
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        // This press replaces one that waits for the release of Space.
        if self
            .keyboard_press
            .as_ref()
            .is_some_and(|press| press.activate_on_release && press.owner == stable_id)
        {
            self.release_keyboard_press(&Key::Space);
        }
        let result = self.activate_id(stable_id);
        self.end_keyboard_scroll_focus(scroll_focus);
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }
    fn activate_id(&mut self, stable_id: &str) -> Result<bool, AppError> {
        let id = self
            .dom
            .by_id(stable_id)
            .filter(|id| self.in_scope(*id) && self.dom.get(*id).is_ok_and(|n| n.is_focusable()))
            .ok_or_else(|| {
                #[cfg(feature = "devtools")]
                log::warn!(target: "surface_app", "activate: missing or out-of-scope control {stable_id}");
                AppError::MissingControl(stable_id.to_owned())
            })?;
        if self.protects_composition(id) {
            return Ok(false);
        }
        self.pending_roving_focus = None;
        let focus_changed = self.focused.as_deref() != Some(stable_id);
        if focus_changed {
            self.slider_space_owner = None;
            self.cancel_composition();
        }
        self.set_focus(Some(stable_id.to_owned()));
        let (message, focus_target) = self.bindings.get(&id).map_or((None, None), |binding| {
            (
                binding.activate.clone(),
                binding.focus_after_activation.clone(),
            )
        });
        #[cfg(feature = "devtools")]
        self.trace_source(stable_id, trace::Handler::Press);
        match (message, focus_target) {
            (Some(message), Some(target)) => {
                self.apply_focus_navigation(FocusNavigation { target, message })
            }
            (message, _) => self
                .message(message)
                .map(|changed| changed || focus_changed),
        }
    }
    pub fn dispatch(&mut self, event: Event) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        {
            let private = self.focused_is_password();
            if let Some(recorder) = self.replay.as_mut() {
                recorder.record_event(&event, private);
            }
        }
        self.dispatch_with(event, Self::dispatch_observed_event)
    }
    fn dispatch_with(
        &mut self,
        event: Event,
        dispatch: impl FnOnce(&mut Self, Event) -> Result<bool, AppError>,
    ) -> Result<bool, AppError> {
        if matches!(
            event,
            Event::PointerDown { .. } | Event::FocusNext { .. } | Event::Blur
        ) {
            self.pending_roving_focus = None;
        }
        if matches!(event, Event::FocusNext { .. } | Event::Blur) {
            self.focus_before_pointer_press = None;
        }
        if matches!(
            event,
            Event::PointerDown { .. } | Event::SecondaryDown { .. } | Event::Cancel | Event::Blur
        ) {
            self.slider_space_owner = None;
        }
        #[cfg(feature = "devtools")]
        let span = self.trace_event(&event);
        let keyboard = match event {
            Event::PointerDown { .. } | Event::SecondaryDown { .. } => Some(false),
            Event::FocusNext { .. } | Event::Activate | Event::Edit { .. } => Some(true),
            _ => None,
        };
        let scroll_focus = self.keyboard_scroll_focus();
        // An input that is not an IME event ends the wait for a commit after
        // an empty preedit. Move focus first, so the input goes to the target.
        let text_input = matches!(
            event,
            Event::Ime(_) | Event::ImeFor { .. } | Event::InputValue { .. }
        );
        let settled = !text_input && self.settle_focus_request(true);
        let selection_changed = !text_input && self.apply_text_selection_requests();
        let result = dispatch(self, event);
        // No short circuit: the request is settled whatever the event did.
        let settled = self.settle_focus_request(false) | settled;
        let selection_changed = self.apply_text_selection_requests() | selection_changed;
        self.end_keyboard_scroll_focus(scroll_focus);
        let result = result.map(|changed| changed | settled | selection_changed);
        self.retain_slider_space_focus();
        if let (Some(visible), Ok(true)) = (keyboard, &result) {
            self.keyboard_focus_visible = visible;
        }
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }
    fn dispatch_event(
        &mut self,
        event: Event,
        policy: frame_input::PointerPolicy,
    ) -> Result<bool, AppError> {
        let suppress_touch_activation = policy == frame_input::PointerPolicy::SuppressActivation;
        match event {
            Event::PointerDown { x, y } => {
                let clicks = std::mem::take(&mut self.click_count);
                if self.has_captured_drag() || self.has_slider_pair_capture() {
                    self.cancel_pointer()?;
                }
                if self.scrollbar_pointer_down(x, y)? {
                    return Ok(true);
                }
                let hit = self.raw_hit(x, y);
                let pair = self.horizontal_pair_at(hit, x, y);
                let hit = pair.as_ref().map(|pair| pair.thumb).or(hit);
                if self.protects_pointer_composition(hit) {
                    return Ok(false);
                }
                if x.is_finite()
                    && y.is_finite()
                    && self.active_scope_root().is_none()
                    && self.computed.is_some()
                    && !(self.has_pending_composition() && self.drag_candidate(hit, x, y).is_some())
                {
                    let frame = AnimationFrame {
                        now_ms: self.input_time_ms(),
                        reduced_motion: self.reduced_motion(),
                        dom: &self.dom,
                        layout: self.computed.as_ref(),
                    };
                    self.animation_rebuild_pending |=
                        self.app.nonmodal_primary_press(frame, (x, y));
                }
                if let Some(pair) = pair {
                    return self.start_pair_drag(pair, x, y);
                }
                let observes_application = self.app.observes_frame_input();
                let ripple = hit.and_then(|id| self.press_ripple_contact(id));
                let press_bounds = if observes_application || ripple.is_some() {
                    hit.and_then(|id| {
                        self.computed
                            .as_ref()?
                            .nodes
                            .get(id.index())
                            .map(|node| node.bounds)
                    })
                } else {
                    None
                };
                let drag = self.drag_candidate(hit, x, y);
                if let Some(id) = drag {
                    if self.has_pending_composition() {
                        return Ok(false);
                    }
                    self.begin_drag(id, x, y);
                } else {
                    self.cancel_composition();
                }
                self.keyboard_press = None;
                self.cancel_press_ripple();
                if !observes_application {
                    self.press_observation.clear_application();
                }
                self.modal_outside = self.outside_scope(x, y, hit);
                if self.modal_outside {
                    self.pressed = None;
                    return Ok(true);
                }
                self.pressed = hit.and_then(|id| self.stable(id));
                if let Some((id, bounds)) = self.pressed.as_deref().zip(press_bounds) {
                    let time = self.input_time_ms();
                    self.press_observation.accept(
                        id,
                        (x, y),
                        bounds,
                        time,
                        observes_application,
                        ripple,
                    );
                }
                self.hovered = self.pressed.clone();
                let defer_focus = hit
                    .and_then(|id| self.bindings.get(&id))
                    .is_some_and(|binding| binding.focus_on_pointer_release);
                if drag.is_none()
                    && !defer_focus
                    && policy != frame_input::PointerPolicy::DeferFocus
                {
                    // Blank clicks within a modal must not release its focus scope.
                    if self.pressed.is_some() || self.active_scope_root().is_none() {
                        if self.pressed.is_some() && self.pressed != self.focused {
                            self.focus_before_pointer_press = self.focused.clone();
                        } else if self.pressed.is_none() {
                            self.focus_before_pointer_press = None;
                        }
                        let next = self.pressed.clone();
                        self.set_focus(next);
                        // Also a press on empty space is a choice of focus.
                        self.window_focus = None;
                    }
                    if self.start_range_drag() {
                        return self.range_pointer(x, y, false);
                    }
                    self.place_text_cursor(x, y, false, clicks);
                }
                Ok(true)
            }
            Event::SecondaryDown { x, y } => {
                if self.protects_pointer_composition(self.hit(x, y)) {
                    return Ok(false);
                }
                self.secondary_down(x, y)
            }
            Event::PointerUp { x, y } => {
                if self.end_scrollbar_drag() {
                    return Ok(true);
                }
                let drag_tap = self.captured_drag.is_some();
                if self.update_drag(x, y, true, suppress_touch_activation)? {
                    return Ok(true);
                }
                if let Some(drag) = &self.range_drag {
                    let paired = drag.is_pair();
                    if paired && suppress_touch_activation {
                        return self.cancel_pointer();
                    }
                    if !paired {
                        self.press_observation.release();
                    }
                    let result = self.range_pointer(x, y, true);
                    if self.has_slider_pair_capture() {
                        self.press_observation.release();
                    }
                    self.range_drag = None;
                    self.pressed = None;
                    return result;
                }
                if std::mem::take(&mut self.modal_outside) {
                    return if !suppress_touch_activation && self.outside_scope(x, y, self.hit(x, y))
                    {
                        self.dismiss_scope(controls::ModalDismissInput::Outside)
                    } else {
                        Ok(true)
                    };
                }
                self.text_drag = None;
                if suppress_touch_activation {
                    self.pressed = None;
                    return Ok(true);
                }
                let hit = self.hit(x, y).and_then(|id| self.stable(id));
                if let Some(pressed) = self
                    .pressed
                    .take()
                    .filter(|pressed| hit.as_ref() == Some(pressed))
                {
                    self.press_observation.release();
                    // An unclaimed gesture still acts as the original tap.
                    if drag_tap {
                        self.cancel_composition();
                    }
                    if self.focused.as_deref() != Some(pressed.as_str()) {
                        self.focus_before_pointer_press = self.focused.clone();
                    }
                    self.activate_id(&pressed).map(|_| true)
                } else {
                    Ok(true)
                }
            }
            Event::FocusNext { reverse } => {
                if self.has_captured_drag() {
                    self.cancel_pointer()?;
                }
                let collapsed = match self.dismiss_tab_scope()? {
                    controls::TabDismissal::Standard => None,
                    controls::TabDismissal::Resume { collapsed } => Some(collapsed),
                    controls::TabDismissal::Consumed => return Ok(true),
                };
                let controls = self.tab_controls(collapsed.as_ref(), reverse);
                if controls.is_empty() {
                    self.cancel_composition();
                    let next = match &collapsed {
                        None => self.scope_entry(),
                        Some(ids) => self
                            .focused
                            .as_ref()
                            .filter(|key| !ids.contains(*key))
                            .cloned(),
                    };
                    self.set_focus(next);
                    return Ok(true);
                }
                let current = self.focused_node();
                let relative = || {
                    // A programmatically focused opener still anchors Tab
                    // on dismissal even when it is not itself a Tab stop.
                    let anchor = collapsed.as_ref().and(current)?;
                    if reverse {
                        controls.iter().rposition(|id| *id < anchor)
                    } else {
                        controls.iter().position(|id| *id > anchor)
                    }
                };
                let current = current.and_then(|id| controls.iter().position(|key| *key == id));
                let next = match (current, reverse) {
                    (Some(i), true) => (i + controls.len() - 1) % controls.len(),
                    (Some(i), false) => (i + 1) % controls.len(),
                    (None, true) => relative().unwrap_or(controls.len() - 1),
                    (None, false) => relative().unwrap_or(0),
                };
                let next = controls[next];
                if self.protects_composition(next) {
                    return Ok(false);
                }
                self.cancel_composition();
                let next = self.stable(next);
                self.set_focus(next);
                Ok(true)
            }
            Event::Activate => {
                if self
                    .focused_node()
                    .and_then(|id| self.bindings.get(&id))
                    .is_some_and(Binding::disabled_menu_focus)
                {
                    return Ok(false);
                }
                // A held Space activates on release (`try_release_key`).
                if let Some(press) = self.keyboard_press.as_mut().filter(|press| {
                    press.key == press_ripple::KeyboardPressKey::Space
                        && self.focused.as_deref() == Some(press.owner.as_str())
                }) {
                    press.activate_on_release = true;
                    return Ok(true);
                }
                if let Some(id) = self.focused.clone() {
                    let activated = self.activate_id(&id)?;
                    let held = self
                        .keyboard_press
                        .as_ref()
                        .is_some_and(|kp| kp.owner == id);
                    Ok(activated || held)
                } else {
                    Ok(false)
                }
            }
            Event::Text(text) => self.editing_event(Event::Text(text)),
            Event::Backspace => self.editing_event(Event::Edit {
                key: EditKey::Backspace,
                extend: false,
                by_word: false,
            }),
            Event::PointerMove { x, y } => {
                if let Some(handled) = self.scrollbar_drag_move(x, y)? {
                    return Ok(handled);
                }
                if self.update_drag(x, y, false, false)? {
                    return Ok(true);
                }
                let scrollbar_hover_changed = self.update_scrollbar_hover(x, y);
                let hover = self.hit(x, y).and_then(|id| self.stable(id));
                let changed = self.hovered != hover;
                self.hovered = hover;
                if self.range_drag.is_some() {
                    return self.range_pointer(x, y, false);
                }
                self.place_text_cursor(x, y, true, 1);
                Ok(changed || scrollbar_hover_changed || self.text_drag.is_some())
            }
            Event::PointerLeave => {
                let hover_changed = self.hovered.take().is_some();
                let bar_changed = self.scrollbar_pointer_leave();
                Ok(hover_changed || bar_changed)
            }
            Event::ImeFor { id, event } => {
                if self.focused.as_ref() != Some(&id) {
                    return Ok(false);
                }
                let cancelled = self.cancel_drag_for_editing()?;
                self.editing_event(Event::Ime(event))
                    .map(|handled| handled || cancelled)
            }
            Event::Edit {
                key,
                extend,
                by_word,
            } => {
                if !extend && !by_word && self.keyboard_scroll(key)? {
                    return Ok(true);
                }
                if self
                    .focused_node()
                    .and_then(|id| self.dom.get(id).ok())
                    .is_some_and(|n| n.role() != Role::TextInput)
                {
                    self.navigate_control(key, extend, by_word)
                } else {
                    self.editing_event(Event::Edit {
                        key,
                        extend,
                        by_word,
                    })
                }
            }
            Event::SetValue { id, value } => self.set_value(&id, value),
            event @ Event::Ime(_) => {
                let cancelled = self.cancel_drag_for_editing()?;
                self.editing_event(event)
                    .map(|handled| handled || cancelled)
            }
            event @ (Event::InputValue { .. } | Event::Select { .. }) => self.editing_event(event),
            Event::Blur => {
                let bar = self.end_scrollbar_drag();
                let pointer = self.cancel_pointer()?;
                self.editing_event(Event::Blur)
                    .map(|changed| bar || pointer || changed)
            }
            Event::Cancel => {
                if self.end_scrollbar_drag() {
                    return Ok(true);
                }
                let dragging = self.has_captured_drag()
                    || self.has_slider_pair_capture()
                    || self.raw_pointer_capture.is_some();
                let pointer = self.cancel_pointer()?;
                if dragging {
                    return Ok(true);
                }
                let composing = self.has_pending_composition();
                self.cancel_composition();
                if composing {
                    return Ok(true);
                }
                if let Some(message) = self.cancel_within_focus() {
                    return self.message(Some(message));
                }
                if self.active_scope_root().is_none() && self.app.cancel_transient() {
                    self.flush()?;
                    return Ok(true);
                }
                self.dismiss_scope(controls::ModalDismissInput::Escape)
                    .map(|handled| handled || pointer)
            }
            Event::Scroll {
                x,
                y,
                delta_x,
                delta_y,
            } => self.dispatch_wheel(ScrollInput {
                position: (x, y),
                delta: (delta_x, delta_y),
                modifiers: Modifiers::default(),
            }),
        }
    }
}
