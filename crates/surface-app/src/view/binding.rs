//! Validate a candidate tree before replacing any installed bindings.

use super::{
    InteractionSuppression, KeyFocusInput, KeyFocusNavigationHandler, KeyHandler, ModalDismissal,
    ModalInitialFocus, ModalLayer, PaintTransformPainter, PlaceholderPresentation,
    SingleLineVerticalPlacement, View,
};
use crate::captured_drag;
use crate::context;
use crate::controls;
use crate::editing;
use crate::editor_paint;
use crate::gesture_input;
use crate::nested_touch_route;
use crate::pointer_input;
use crate::scroll_control;
use crate::slider_pair;
use crate::{
    AccessibilityPress, AppError, CursorStyle, HorizontalDragSession, KeyboardScrollSession,
    Shortcut, SliderInputOptions, TextOptions,
};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use surface::{Color, DomError, MicroDom, NodeId, Role, TextAlignment};

pub(crate) struct Binding<M> {
    // Own the marker for exactly as long as this binding is installed.
    _lifetime: Option<Rc<()>>,
    pub(crate) activate: Option<M>,
    pub(crate) focus_after_activation: Option<String>,
    pub(crate) suppress_repeated_activation: bool,
    pub(crate) menu_keyboard_navigation: bool,
    // None is the ordinary path. Some remembers the authored Tab eligibility
    // before applying disabled, which still blocks every activation path.
    pub(crate) disabled_menu_tab_stop: Option<bool>,
    pub(crate) input: Option<Rc<dyn Fn(String) -> M>>,
    pub(crate) text_options: TextOptions,
    /// The value of a hidden password. Its DOM node holds dots.
    pub(crate) protected_value: Option<Box<str>>,
    pub(crate) caret_at_end_on_value_change: bool,
    pub(crate) single_line_vertical_placement: SingleLineVerticalPlacement,
    pub(crate) single_line_text_alignment: TextAlignment,
    pub(crate) single_line_text_horizontal_inset: f32,
    pub(crate) single_line_text_horizontal_bounds: Option<String>,
    pub(crate) multiline_text_viewport: Option<(String, TextAlignment)>,
    pub(crate) text_input_hover_action: Option<String>,
    pub(crate) text_input_placeholder: Option<Arc<(String, Color)>>,
    pub(crate) placeholder_presentation: PlaceholderPresentation,
    pub(crate) value: Option<Rc<dyn Fn(f64) -> M>>,
    pub(crate) accessible_slider_adjustment: bool,
    pub(crate) slider_input: Option<SliderInputOptions>,
    pub(crate) slider_pair: Option<slider_pair::HorizontalPair>,
    pub(crate) slider_limits: Option<(f64, f64)>,
    pub(crate) accessible_step: Option<Rc<dyn Fn(bool) -> M>>,
    pub(crate) roving: Option<controls::RovingGroup>,
    pub(crate) dismiss: Option<M>,
    pub(crate) modal_escape: Option<M>,
    pub(crate) modal_dismissal: ModalDismissal,
    pub(crate) block_application_shortcuts: bool,
    pub(crate) dismiss_on_tab: bool,
    pub(crate) modal_focus_fallback: Option<String>,
    pub(crate) modal_initial_focus: Option<ModalInitialFocus>,
    pub(crate) cancel_within: Option<M>,
    pub(crate) key: Option<KeyHandler<M>>,
    pub(crate) translate_command_keys: bool,
    pub(crate) focus_shortcuts: Vec<Shortcut<String>>,
    pub(crate) key_focus_navigation: Option<KeyFocusNavigationHandler<M>>,
    pub(crate) key_focus_input: KeyFocusInput,
    pub(crate) focus_navigation: Option<controls::FocusNavigationHandler<M>>,
    pub(crate) context: Option<context::ContextHandler<M>>,
    pub(crate) stick: bool,
    pub(crate) keyboard_scroll: bool,
    pub(crate) keyboard_scroll_target: Option<String>,
    pub(crate) keyboard_scroll_session: Option<KeyboardScrollSession>,
    pub(crate) observe_scroll_geometry: bool,
    pub(crate) horizontal_touch_scroll: bool,
    pub(crate) vertical_touch_scroll: bool,
    pub(crate) drag_vertical_touch: Option<(HorizontalDragSession, String)>,
    pub(crate) nested_touch: Option<nested_touch_route::Binding<M>>,
    pub(crate) nested_touch_layout_passthrough: bool,
    pub(crate) vertical_scroll: Option<scroll_control::VerticalScrollHandler<M>>,
    pub(crate) horizontal_scroll: Option<scroll_control::HorizontalScrollHandler<M>>,
    pub(crate) gestures: gesture_input::Bindings<M>,
    pub(crate) pointer_input: Option<pointer_input::PointerInputHandler<M>>,
    pub(crate) cursor: Option<CursorStyle>,
    pub(crate) drag_bindings: captured_drag::Bindings<M>,
    pub(crate) accessible_activation: bool,
    pub(crate) press_lease: Option<AccessibilityPress<M>>,
    pub(crate) description: Option<String>,
    pub(crate) focus_after_removal: Vec<String>,
    pub(crate) protect_composition_on_press: bool,
    pub(crate) focus_on_pointer_release: bool,
    pub(crate) accessible_scroll: bool,
    pub(crate) accessible_scroll_pages: bool,
    pub(crate) interaction_suppression: Option<Rc<InteractionSuppression>>,
    pub(crate) visual_overlay: bool,
    pub(crate) modal_layer: Option<ModalLayer>,
    pub(crate) modal_descendants_only: bool,
    pub(crate) modal_panel_opacity: Option<Box<dyn Fn() -> f32>>,
    pub(crate) modal_panel_transform: Option<PaintTransformPainter>,
}

impl<M> Binding<M> {
    pub(crate) fn disabled_menu_focus(&self) -> bool {
        self.disabled_menu_tab_stop.is_some()
    }

    pub(crate) fn accepts_interaction(&self) -> bool {
        self.interaction_suppression.is_none()
    }
}

pub(crate) struct PreparedView<M> {
    pub(crate) dom: MicroDom,
    pub(crate) bindings: BTreeMap<NodeId, Binding<M>>,
    pub(crate) paint_bindings: editor_paint::PaintBindings,
    pub(crate) parked_editors: BTreeSet<String>,
}

impl<M> View<M> {
    pub(crate) fn prepare(
        self,
        scroll: &BTreeMap<String, (f32, f32)>,
    ) -> Result<PreparedView<M>, AppError> {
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
                    _lifetime: rare.lifetime,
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
        let view = self;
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
        for (key, (x, y)) in scroll {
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
}
