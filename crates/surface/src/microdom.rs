//! An indexed semantic tree. No browser DOM objects or renderer handles live here.
use crate::{
    AdjustableValue, BoxShadow, Color, Corners, Direction, Rect, Style, TextAlignment, TextScaling,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(u32);
impl NodeId {
    pub fn index(self) -> usize {
        self.0 as usize
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Group,
    Window,
    Heading,
    Text,
    Button,
    Checkbox,
    TextInput,
    Navigation,
    Radio,
    RadioGroup,
    Switch,
    Slider,
    Tab,
    TabList,
    Menu,
    MenuItem,
    Dialog,
    Progress,
    Status,
    Separator,
    Tooltip,
    List,
    ListItem,
    Table,
    Row,
    Cell,
    ColumnHeader,
    Label,
    Main,
}

/// An accessibility role for a grid or one of its parts. The node's base
/// [`Role`] still determines input and focus behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridRole {
    Grid,
    Row,
    ColumnHeader,
    GridCell,
}

impl GridRole {
    fn applies_to(self, role: Role) -> bool {
        role == Role::Group || (self == Self::GridCell && role == Role::Button)
    }
}

/// An accessibility role for a select: the combobox, its listbox and each
/// option. The node's base [`Role`] still determines input and focus behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChoiceRole {
    ComboBox,
    ListBox,
    Option,
}

/// Boxed so that a plain node stays small.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Choice {
    role: ChoiceRole,
    #[serde(default, skip_serializing_if = "std::option::Option::is_none")]
    label: std::option::Option<String>,
    #[serde(default, skip_serializing_if = "std::option::Option::is_none")]
    value: std::option::Option<String>,
}

/// Boxed wrapper for inline styled spans so `Node` stays under the 1024-byte
/// `Vec` initial-capacity threshold without triggering `clippy::box_collection`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct NodeSpans(Vec<crate::TextSpan>);

/// The text alternative of a node's raster image. It is never blank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
struct ImageDescription(String);

impl ImageDescription {
    /// A blank text is no text alternative.
    fn new(text: String) -> Option<Box<Self>> {
        (!text.trim().is_empty()).then(|| Box::new(Self(text)))
    }

    /// Read a snapshot field. A blank text is read as none, like a blank
    /// text given to [`Node::image_description`].
    fn deserialize_non_blank<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Box<Self>>, D::Error> {
        Ok(Option::<String>::deserialize(deserializer)?.and_then(Self::new))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RangeValue {
    pub min: f64,
    pub max: f64,
    pub value: f64,
    pub step: f64,
}
impl RangeValue {
    pub fn is_valid(self) -> bool {
        [self.min, self.max, self.value, self.step]
            .into_iter()
            .all(f64::is_finite)
            && self.min < self.max
            && (self.max - self.min).is_finite()
            && self.step > 0.
            && self.value >= self.min
            && self.value <= self.max
    }
    pub fn snap(self, value: f64) -> f64 {
        let value = value.clamp(self.min, self.max);
        let steps = (value - self.min) / self.step;
        if steps.is_finite() {
            (self.min + steps.round() * self.step).clamp(self.min, self.max)
        } else {
            value
        }
    }
}
/// Physical edge to clear when positioning an absolute decoration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayHorizontalEdge {
    Left,
    Right,
}

/// Bounds used to keep an absolute decoration clear of the top and one edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayBoundary {
    /// Use the inherited clip, including the viewport.
    Clip,
    /// Use the visible owner on each axis where the overlay fits. Otherwise,
    /// fall back to the inherited clip for that axis.
    Owner,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AbsoluteOverlayFit {
    pub(crate) owner_id: String,
    pub(crate) edge: OverlayHorizontalEdge,
    pub(crate) boundary: OverlayBoundary,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PressRippleTarget {
    Owner,
    FirstChild,
    NamedChild(String),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PressRipple {
    pub(crate) after: Option<String>,
    pub(crate) after_group: bool,
    pub(crate) target: PressRippleTarget,
    pub(crate) presented: Option<PresentedPressRipple>,
    requires_activation: bool,
    follows_face_width: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PresentedPressRipple {
    pub(crate) center: (f32, f32),
    pub(crate) progress: f32,
    pub(crate) opacity: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct PresentedPlaceholder {
    content: Arc<(String, Color)>,
    ink: Color,
    use_horizontal_offset: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum MenuCornerRole {
    Scope,
    Panel(Corners),
}

/// Opaque identifier for an externally managed image resource.
/// Carries no pixel data so `DisplayList` and DOM snapshots stay lightweight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ImageHandle(pub u64);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    #[serde(default, skip_serializing_if = "no_box_shadows")]
    box_shadows: [BoxShadow; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interaction_box_shadows: Option<Box<InteractionBoxShadows>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    interaction_box_shadows_from_parent: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scroll_surface: Option<Box<ScrollSurface>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interaction_corners: Option<Box<[Option<Corners>; 3]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    menu_corners: Option<Box<MenuCornerRole>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    interaction_corners_from_parent: bool,
    #[serde(skip)]
    animate_interaction_corners: bool,
    #[serde(skip)]
    interaction_corner_spring: Option<[f32; 2]>,
    #[serde(skip)]
    pub(crate) press_ripple: Option<Arc<PressRipple>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) fill_contour: Option<crate::FillContour>,
    #[serde(skip)]
    pub(crate) raster: Option<crate::RasterImage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) spans: Option<Box<NodeSpans>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) image_handle: Option<ImageHandle>,
    #[serde(skip)]
    // Boxed to keep `Node` small.
    pub(crate) cell_grid: Option<Box<crate::CellGrid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ImageDescription::deserialize_non_blank"
    )]
    image_description: Option<Box<ImageDescription>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    current_page: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grid_role: Option<GridRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    choice: Option<Box<Choice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    toolbar_vertical: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    web_listbox: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    web_multiselect_listbox: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    grid_multiselectable: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    current_date: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    described_by_text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    additional_description_text_targets: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    assertive_live_status: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    alert_dialog: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dialog_heading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tab_controls: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tab_panel_label: Option<Box<(String, String)>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expanded: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    disclosure: bool,
    #[serde(skip)]
    horizontal_slide: f32,
    #[serde(skip)]
    measured_group: Option<crate::layout::MeasuredGroup>,
    #[serde(skip)]
    absolute_overlay_fit: Option<Box<AbsoluteOverlayFit>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    shrink_to_fit_width: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    shrink_to_fit_height: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reverse_row: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aspect_ratio: Option<f32>,
    #[serde(default, skip_serializing_if = "TextScaling::is_default")]
    text_scaling: TextScaling,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_alignment: Option<TextAlignment>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    placeholder_uses_default_font: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    focus_color: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    focus_outline_width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    focus_outline_radius: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    state_layer_alphas: Option<[u8; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    press_state_layer_ink: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    foreground_on_parent_interaction: Option<Color>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    focus_outline_from_parent: bool,
    #[serde(skip)]
    focus_outline_ancestor: Option<String>,
    #[serde(skip)]
    interaction_paint_flags: u8,
    #[serde(skip)]
    scroll_reveal_bottom_inset: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rounded_paint_radius: Option<f32>,
    #[serde(skip)]
    rounded_paint_corners: Option<Box<Corners>>,
    #[serde(skip)]
    rounded_presented_descendant_paint: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rounded_descendant_paint: Option<Box<(f32, Option<String>)>>,
    #[serde(skip)]
    edge_fade: Option<Box<crate::EdgeFade>>,
    pub(crate) stable_id: Option<String>,
    pub(crate) role: Role,
    pub(crate) name: String,
    pub(crate) text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_input_caret_color: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    input_hints: Option<Box<crate::TextInputHints>>,
    #[serde(skip)]
    presented_text_input_placeholder: Option<PresentedPlaceholder>,
    #[serde(skip)]
    pub(crate) presented_text_paint_bounds: Option<Box<Rect>>,
    #[serde(skip)]
    pub(crate) presented_text_input_horizontal_inset: f32,
    #[serde(skip)]
    pub(crate) presented_text_input_horizontal_bounds: Option<(f32, f32)>,
    #[serde(skip)]
    pub(crate) presented_text_input_viewport: Option<Box<Rect>>,
    #[serde(skip)]
    pub(crate) presented_text_input_top_inset: f32,
    #[serde(skip)]
    pub(crate) presented_text_input_alignment: Option<TextAlignment>,
    pub(crate) disabled: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    invalid: bool,
    pub(crate) checked: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    menu_radio: bool,
    #[serde(default)]
    selected: Option<bool>,
    #[serde(default)]
    mixed: bool,
    #[serde(default)]
    range: Option<RangeValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slider_value_text: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    slider_vertical: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    adjustable: Option<Box<AdjustableValue>>,
    #[serde(skip)]
    web_adjustable_value_description: bool,
    #[serde(default)]
    tab_index: Option<i32>,
    pub(crate) style: Style,
    parent: Option<NodeId>,
    first_child: Option<NodeId>,
    last_child: Option<NodeId>,
    next_sibling: Option<NodeId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct InteractionBoxShadows {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hovered: Option<[BoxShadow; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pressed: Option<[BoxShadow; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    focused: Option<[BoxShadow; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct ScrollSurface {
    scroll_id: String,
    background: Color,
    shadows: [BoxShadow; 2],
}

fn no_box_shadows(layers: &[BoxShadow; 2]) -> bool {
    *layers == [BoxShadow::NONE; 2]
}

impl Node {
    pub fn new(role: Role, name: impl Into<String>) -> Self {
        Self {
            stable_id: None,
            box_shadows: [BoxShadow::NONE; 2],
            interaction_box_shadows: None,
            interaction_box_shadows_from_parent: false,
            scroll_surface: None,
            interaction_corners: None,
            menu_corners: None,
            interaction_corners_from_parent: false,
            animate_interaction_corners: false,
            interaction_corner_spring: None,
            press_ripple: None,
            fill_contour: None,
            raster: None,
            spans: None,
            image_handle: None,
            cell_grid: None,
            image_description: None,
            current_page: None,
            grid_role: None,
            choice: None,
            toolbar_vertical: None,
            web_listbox: false,
            web_multiselect_listbox: false,
            grid_multiselectable: false,
            current_date: false,
            described_by_text: None,
            additional_description_text_targets: Vec::new(),
            assertive_live_status: false,
            alert_dialog: false,
            dialog_heading: None,
            tab_controls: None,
            tab_panel_label: None,
            expanded: None,
            disclosure: false,
            horizontal_slide: 0.,
            measured_group: None,
            absolute_overlay_fit: None,
            shrink_to_fit_width: false,
            shrink_to_fit_height: false,
            reverse_row: false,
            aspect_ratio: None,
            text_scaling: TextScaling::default(),
            text_alignment: None,
            placeholder_uses_default_font: false,
            focus_color: None,
            focus_outline_width: None,
            focus_outline_radius: None,
            state_layer_alphas: None,
            press_state_layer_ink: None,
            foreground_on_parent_interaction: None,
            focus_outline_from_parent: false,
            focus_outline_ancestor: None,
            interaction_paint_flags: 0,
            scroll_reveal_bottom_inset: 0.,
            rounded_paint_radius: None,
            rounded_paint_corners: None,
            rounded_presented_descendant_paint: false,
            rounded_descendant_paint: None,
            edge_fade: None,
            role,
            name: name.into(),
            text: None,
            text_input_caret_color: None,
            input_hints: None,
            presented_text_input_placeholder: None,
            presented_text_paint_bounds: None,
            presented_text_input_horizontal_inset: 0.,
            presented_text_input_horizontal_bounds: None,
            presented_text_input_viewport: None,
            presented_text_input_top_inset: 0.,
            presented_text_input_alignment: None,
            disabled: false,
            invalid: false,
            checked: None,
            menu_radio: false,
            selected: None,
            mixed: false,
            range: None,
            slider_value_text: None,
            slider_vertical: false,
            adjustable: None,
            web_adjustable_value_description: false,
            tab_index: None,
            style: Style::default(),
            parent: None,
            first_child: None,
            last_child: None,
            next_sibling: None,
        }
    }
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.stable_id = Some(id.into());
        self
    }
    /// Set two drop shadows in back-to-front order. Shadows affect paint only.
    pub fn box_shadows(mut self, layers: [BoxShadow; 2]) -> Self {
        self.box_shadows = layers;
        self
    }
    /// Return the authored drop shadows in paint order.
    pub fn box_shadow_layers(&self) -> [BoxShadow; 2] {
        self.box_shadows
    }

    /// Paint a different surface after content moves under it.
    /// The named vertical scroll region must use clipping.
    pub fn paint_surface_when_scrolled(
        mut self,
        scroll_id: impl Into<String>,
        background: Color,
        shadows: [BoxShadow; 2],
    ) -> Self {
        self.scroll_surface = Some(Box::new(ScrollSurface {
            scroll_id: scroll_id.into(),
            background,
            shadows,
        }));
        self
    }

    pub(crate) fn presented_scroll_surface(
        &self,
        dom: &MicroDom,
    ) -> Option<(Color, [BoxShadow; 2])> {
        let surface = self.scroll_surface.as_deref()?;
        let scroll = dom.get(dom.by_id(&surface.scroll_id)?).ok()?.style();
        (scroll.clip && scroll.scroll_y > 0.).then_some((surface.background, surface.shadows))
    }

    /// Set two paint-only shadow layers for each interaction state. Pressed
    /// wins over hovered, then focused. A missing override uses the base
    /// shadows, as does a disabled node. Pass two [`BoxShadow::NONE`] layers
    /// to remove the shadow in a state.
    pub fn interaction_box_shadows(
        mut self,
        hovered: Option<[BoxShadow; 2]>,
        pressed: Option<[BoxShadow; 2]>,
        focused: Option<[BoxShadow; 2]>,
    ) -> Self {
        self.interaction_box_shadows =
            (hovered.is_some() || pressed.is_some() || focused.is_some()).then(|| {
                Box::new(InteractionBoxShadows {
                    hovered,
                    pressed,
                    focused,
                })
            });
        self
    }

    /// Choose this node's interaction shadows from its direct parent's
    /// pointer and focus state. The shadow still uses this node's outline.
    pub fn interaction_box_shadows_from_parent(mut self) -> Self {
        self.interaction_box_shadows_from_parent = true;
        self
    }

    pub(crate) fn presented_box_shadow_layers(
        &self,
        id: NodeId,
        focused: Option<NodeId>,
        interaction: crate::InteractionState,
    ) -> [BoxShadow; 2] {
        let Some(layers) = self
            .interaction_box_shadows
            .as_deref()
            .filter(|_| !self.disabled)
        else {
            return self.box_shadows;
        };
        let id = match (self.interaction_box_shadows_from_parent, self.parent()) {
            (true, Some(parent)) => parent,
            _ => id,
        };
        let active = if interaction.pressed == Some(id) {
            layers.pressed
        } else if interaction.hovered == Some(id) {
            layers.hovered
        } else if focused == Some(id) {
            layers.focused
        } else {
            None
        };
        active.unwrap_or(self.box_shadows)
    }
    /// Replace the painted corners of this node while it is hovered, pressed,
    /// or focused. Press wins over focus, then hover. A disabled node or state
    /// without valid override radii uses the style's corners. This changes
    /// paint immediately and keeps the same layout and hit area.
    pub fn interaction_corners(
        mut self,
        hovered: Option<Corners>,
        pressed: Option<Corners>,
        focused: Option<Corners>,
    ) -> Self {
        let overrides = [hovered, pressed, focused].map(|radii| radii.filter(Corners::is_valid));
        self.interaction_corners = overrides
            .iter()
            .any(Option::is_some)
            .then(|| Box::new(overrides));
        self
    }

    /// Group the menu panels that share an active visual state.
    pub fn menu_panel_corner_scope(mut self) -> Self {
        self.menu_corners = Some(Box::new(MenuCornerRole::Scope));
        self
    }

    /// Use these corners when another menu in the same scope is hovered or
    /// focused. The active menu keeps its authored shape. Only paint changes.
    pub fn inactive_menu_corners(mut self, corners: Corners) -> Self {
        if self.role == Role::Menu && corners.is_valid() {
            self.menu_corners = Some(Box::new(MenuCornerRole::Panel(corners)));
        }
        self
    }

    pub(crate) fn inactive_menu_paint_corners(
        &self,
        dom: &MicroDom,
        id: NodeId,
        focus: Option<NodeId>,
        hover: Option<NodeId>,
    ) -> Option<Corners> {
        let MenuCornerRole::Panel(corners) = self.menu_corners.as_deref()? else {
            return None;
        };
        let (scope, _) = dom.scoped_menu_panel(Some(id))?;
        let panel_in_scope = |target| {
            dom.scoped_menu_panel(target)
                .filter(|(target_scope, _)| *target_scope == scope)
                .map(|(_, panel)| panel)
        };
        let active = panel_in_scope(hover.filter(|_| dom.mouse_hover_visible))
            .or_else(|| panel_in_scope(focus))?;
        (active != id).then_some(*corners)
    }

    /// Use the direct parent's interaction state to choose this node's
    /// painted corners. The child keeps its own outline and layout.
    pub fn interaction_corners_from_parent(mut self) -> Self {
        self.interaction_corners_from_parent = true;
        self
    }

    /// Let the runtime animate changes between the interaction corners and
    /// the style's resting corners using the style's transition.
    ///
    /// This affects paint only. It needs a stable node ID and a runtime frame
    /// clock. Direct paint compilation and serialized snapshots keep the
    /// immediate interaction behavior.
    pub fn animate_interaction_corners(mut self) -> Self {
        self.animate_interaction_corners = true;
        self.interaction_corner_spring = None;
        self
    }

    /// Animate this node's painted corners with a spring of unit mass.
    /// Use positive stiffness and a damping ratio in `(0, 1]`. A stable
    /// node ID and a runtime clock are required, as with timed motion.
    pub fn animate_interaction_corners_with_spring(
        mut self,
        stiffness: f32,
        damping_ratio: f32,
    ) -> Self {
        if stiffness.is_finite() && stiffness > 0. && damping_ratio > 0. && damping_ratio <= 1. {
            self.animate_interaction_corners = true;
            self.interaction_corner_spring = Some([stiffness, damping_ratio]);
        }
        self
    }

    #[doc(hidden)]
    pub fn interaction_corner_spring(&self) -> Option<[f32; 2]> {
        self.interaction_corner_spring
    }

    /// Enable bounded feedback for an accepted pointer press on this node.
    ///
    /// The extended renderer clips the ripple to the node's current outline.
    /// Set `after` to the stable ID of a passive raster descendant to draw
    /// the wave and focus outline above its image. Layout, input and snapshots
    /// keep their original form.
    pub fn press_ripple(mut self, after: Option<String>) -> Self {
        self.press_ripple = Some(Arc::new(PressRipple {
            after,
            after_group: false,
            target: PressRippleTarget::Owner,
            presented: None,
            requires_activation: true,
            follows_face_width: false,
        }));
        self
    }

    /// Enable a bounded pointer ripple on an enabled, focusable node.
    /// The node can give press feedback without an activation binding.
    /// This adds no accessibility action or keyboard activation.
    pub fn press_ripple_on_focusable(mut self) -> Self {
        self.press_ripple = Some(Arc::new(PressRipple {
            after: None,
            after_group: false,
            target: PressRippleTarget::Owner,
            presented: None,
            requires_activation: false,
            follows_face_width: false,
        }));
        self
    }

    /// Paint an accepted pointer ripple on a named, passive direct Group
    /// child. Its outline, clipping, and press ink define the wave. The
    /// owner still supplies the hit area, focus and activation binding.
    pub fn press_ripple_to(mut self, target: impl Into<String>) -> Self {
        self.press_ripple = Some(Arc::new(PressRipple {
            after: None,
            after_group: false,
            target: PressRippleTarget::NamedChild(target.into()),
            presented: None,
            requires_activation: true,
            follows_face_width: false,
        }));
        self
    }

    /// Paint an accepted press ripple on the first passive Group child.
    /// It supplies the outline and ink. The owner supplies the hit area.
    pub fn press_ripple_to_first_child(mut self) -> Self {
        self.press_ripple = Some(Arc::new(PressRipple {
            after: None,
            after_group: false,
            target: PressRippleTarget::FirstChild,
            presented: None,
            requires_activation: true,
            follows_face_width: false,
        }));
        self
    }

    /// Paint a target's accepted ripple after a named passive leaf Group.
    /// The checkpoint must descend from the target and precede later content.
    /// Invalid checkpoints use the regular target paint order.
    pub fn press_ripple_to_after(
        mut self,
        target: impl Into<String>,
        after: impl Into<String>,
    ) -> Self {
        self.press_ripple = Some(Arc::new(PressRipple {
            after: Some(after.into()),
            after_group: true,
            target: PressRippleTarget::NamedChild(target.into()),
            presented: None,
            requires_activation: true,
            follows_face_width: false,
        }));
        self
    }

    #[doc(hidden)]
    pub fn press_ripple_target_name(&self) -> Option<&str> {
        match &self.press_ripple.as_ref()?.target {
            PressRippleTarget::NamedChild(name) => Some(name),
            _ => None,
        }
    }

    /// Keep the accepted ripple on a face that changes width during a press.
    /// Call after configuring the ripple. Height changes still end feedback.
    pub fn press_ripple_follows_face_width(mut self) -> Self {
        if let Some(ripple) = &mut self.press_ripple {
            Arc::make_mut(ripple).follows_face_width = true;
        }
        self
    }

    /// Keep the configured ripple when the focusable owner has no action.
    pub fn press_ripple_without_activation(mut self) -> Self {
        if let Some(ripple) = &mut self.press_ripple {
            Arc::make_mut(ripple).requires_activation = false;
        }
        self
    }

    #[doc(hidden)]
    pub fn ripple_follows_face_width(&self) -> bool {
        self.press_ripple
            .as_ref()
            .is_some_and(|ripple| ripple.follows_face_width)
    }

    #[doc(hidden)]
    pub fn allows_unbound_press_ripple(&self) -> bool {
        self.press_ripple
            .as_ref()
            .is_some_and(|ripple| !ripple.requires_activation)
    }

    /// Whether this live node requests pointer ripple feedback.
    pub fn has_press_ripple(&self) -> bool {
        self.press_ripple.is_some()
    }

    /// Return the effective corner target for an opted-in runtime track.
    #[doc(hidden)]
    pub fn animated_interaction_corner_target(
        &self,
        id: NodeId,
        focus: Option<NodeId>,
        interaction: crate::InteractionState,
    ) -> Option<Corners> {
        (self.animate_interaction_corners && self.stable_id().is_some()).then(|| {
            self.presented_interaction_corners(id, focus, interaction)
                .unwrap_or_else(|| self.style.corner_radii())
        })
    }
    pub(crate) fn presented_interaction_corners(
        &self,
        id: NodeId,
        focus: Option<NodeId>,
        interaction: crate::InteractionState,
    ) -> Option<Corners> {
        let &[hovered, pressed, focused] = self
            .interaction_corners
            .as_deref()
            .filter(|_| !self.disabled)?;
        let id = match (self.interaction_corners_from_parent, self.parent()) {
            (true, Some(parent)) => parent,
            _ => id,
        };
        let active = if interaction.pressed == Some(id) {
            pressed
        } else if focus == Some(id) {
            focused
        } else if interaction.hovered == Some(id) {
            hovered
        } else {
            None
        };
        active.filter(Corners::is_valid)
    }
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Align each visual line of static text inside its existing paint bounds.
    /// This affects extended paint only. Text inputs keep their own alignment.
    pub fn text_alignment(mut self, alignment: TextAlignment) -> Self {
        if self.role != Role::TextInput {
            self.text_alignment = Some(alignment);
        }
        self
    }

    pub(crate) fn read_only_text_alignment(&self) -> Option<TextAlignment> {
        self.text_alignment.filter(|_| self.role != Role::TextInput)
    }

    pub(crate) fn text_input_placeholder(&self) -> Option<(&str, Color, bool)> {
        self.presented_text_input_placeholder
            .as_ref()
            .filter(|_| self.text_value().is_none_or(str::is_empty))
            .map(|hint| {
                (
                    hint.content.0.as_str(),
                    hint.ink,
                    hint.use_horizontal_offset,
                )
            })
    }

    /// Say what a text input is for: a password, or the soft keyboard of a
    /// web host. Other roles ignore it.
    pub fn text_input_hints(mut self, hints: crate::TextInputHints) -> Self {
        if self.role == Role::TextInput {
            self.input_hints = (hints != crate::TextInputHints::default()).then(|| Box::new(hints));
        }
        self
    }

    /// The hints of a text input, if it has any.
    pub fn input_hints(&self) -> Option<&crate::TextInputHints> {
        self.input_hints.as_deref()
    }

    /// Set the editable caret's color independently of text and IME ink.
    /// With no override, or when forced text colors are supplied for paint,
    /// the caret uses the displayed foreground.
    pub fn text_input_caret_color(mut self, color: Color) -> Self {
        if self.role == Role::TextInput {
            self.text_input_caret_color = Some(color);
        }
        self
    }

    pub(crate) fn resolved_text_input_caret_color(&self) -> Color {
        self.text_input_caret_color.unwrap_or(self.style.foreground)
    }
    /// Draw one closed fill relative to the node's origin after its paths.
    /// The ancestor clip applies. The fill adds no layout or input area and
    /// does not create a semantic child.
    pub fn fill_contour(mut self, contour: crate::FillContour) -> Self {
        self.fill_contour = Some(contour);
        self
    }

    /// Paint image pixels across this node with a centered aspect crop.
    /// Size the node through its style. The image adds no layout or semantic
    /// child. The extended renderer draws it with the node's corners and
    /// ancestor clip. Serialized DOM snapshots omit the live image resource.
    pub fn raster_image(mut self, image: crate::RasterImage) -> Self {
        self.raster = Some(image);
        self
    }

    /// Attach inline styled text spans to this node (#106).
    pub fn text_spans(mut self, spans: impl IntoIterator<Item = crate::TextSpan>) -> Self {
        self.spans = Some(Box::new(NodeSpans(spans.into_iter().collect())));
        self
    }

    /// Return the node's inline styled spans, if any.
    pub fn spans(&self) -> Option<&[crate::TextSpan]> {
        self.spans.as_deref().map(|s| s.0.as_slice())
    }

    /// Build a monospace code block node with its own background and padding.
    pub fn code_block(
        text: impl Into<String>,
        background: crate::Color,
        foreground: crate::Color,
    ) -> Self {
        let content = text.into();
        Node::new(Role::Text, &content).text(content).styled(
            Style::column()
                .background(background)
                .foreground(foreground)
                .padding(12.)
                .radius(6.)
                .font_family(crate::FontFamily::Named("monospace".to_owned())),
        )
    }

    /// Reference an opaque external image handle (no pixel data).
    pub fn image_handle(mut self, handle: ImageHandle) -> Self {
        self.image_handle = Some(handle);
        self
    }

    /// Return the node's opaque image handle, if set.
    pub fn image_handle_id(&self) -> Option<ImageHandle> {
        self.image_handle
    }

    /// Draw a character grid, such as a terminal screen, from the top left
    /// of this node. Size the node through its style: the grid adds no
    /// layout size and no semantic child, and cells outside the node are
    /// cut off. The extended renderer draws it after the node's background.
    /// Serialized [`crate::DomSnapshot`] values omit the grid. The devtools
    /// methods `DOM.snapshot` and `DOM.query` add its text, size and cursor.
    /// Assistive technology sees the node's label;
    /// [`crate::CellGrid::text`] gives the rows as plain text.
    pub fn cell_grid(mut self, grid: crate::CellGrid) -> Self {
        self.cell_grid = Some(Box::new(grid));
        self
    }

    /// The character grid attached to this node. A node restored from a
    /// serialized snapshot has none.
    pub fn cell_grid_value(&self) -> Option<&crate::CellGrid> {
        self.cell_grid.as_deref()
    }

    /// Whether image pixels are attached to this node. A node restored from
    /// a serialized snapshot has none.
    pub fn has_raster_image(&self) -> bool {
        self.raster.is_some()
    }

    /// Give the raster image of this node a text alternative. A text that
    /// is not blank is stored as given. This call replaces an earlier one.
    ///
    /// A blank text (empty, or only whitespace) sets no text alternative.
    /// The image is then decorative, like `alt=""` on the web. An image
    /// without a description is decorative in the same way: accessibility
    /// adapters do not expose the node as an image. There is no separate
    /// marker for a decorative image.
    ///
    /// Accessibility adapters use the text only on a `Role::Group` that has
    /// image pixels.
    /// - A group without children is exposed as an image. This text is its
    ///   label, and its name is not read.
    /// - A group with children keeps its role and name. This text is read
    ///   first in its description, before the texts named by
    ///   [`Node::described_by_texts`] and [`Node::described_by_text`].
    /// - A group with other semantics, such as a toolbar or a grid cell,
    ///   keeps them. This text is read in its description in the same way.
    ///
    /// A node with another role, for example `Role::Button`, ignores this
    /// text: give the control a label. Nothing checks that the text matches
    /// the pixels.
    pub fn image_description(mut self, text: impl Into<String>) -> Self {
        self.image_description = ImageDescription::new(text.into());
        self
    }

    /// The text alternative given by [`Node::image_description`]. It is
    /// never blank.
    pub fn image_description_text(&self) -> Option<&str> {
        self.image_description
            .as_deref()
            .map(|description| description.0.as_str())
    }

    /// Clip this node and its descendant paint to its rounded bounds in the
    /// extended display list. Fixed layers keep their independent viewport.
    /// Layout, hit testing and accessibility keep their existing bounds.
    pub fn clip_rounded_paint(mut self, radius: f32) -> Self {
        self.rounded_paint_radius = (radius.is_finite() && radius > 0.).then_some(radius);
        self
    }

    /// Clip this node and descendant paint to per-corner rounded bounds.
    /// Fixed layers bypass this paint-only scope. Layout, input and accessibility
    /// bounds are unchanged. Invalid corners leave this scope disabled.
    /// The setting is runtime-only and is not included in serialized snapshots.
    pub fn clip_rounded_paint_corners(mut self, corners: Corners) -> Self {
        self.rounded_paint_corners = corners.is_valid().then(|| Box::new(corners));
        self
    }

    /// Clip descendant paint to the currently presented rounded outline.
    /// The owner and fixed layers remain outside this paint-only scope.
    /// Layout, hit testing and accessibility bounds are unchanged.
    pub fn clip_descendants_to_presented_corners(mut self) -> Self {
        self.rounded_presented_descendant_paint = true;
        self
    }

    pub(crate) fn clips_descendants_to_presented_corners(&self) -> bool {
        self.rounded_presented_descendant_paint
    }

    pub(crate) fn rounded_paint_corners(&self) -> Option<Corners> {
        self.rounded_paint_corners.as_deref().copied()
    }

    pub(crate) fn rounded_paint_radius(&self) -> Option<f32> {
        self.rounded_paint_radius
            .filter(|radius| radius.is_finite() && *radius > 0.)
    }

    /// Clip descendant paint to this node's rounded bounds without clipping
    /// this node's own paint. An optional named direct child and its subtree
    /// stay outside this scope. Fixed layers retain their own viewport.
    /// This affects only extended painting, not layout, input or accessibility.
    pub fn clip_rounded_descendant_paint(
        mut self,
        radius: f32,
        except_direct_child: Option<&str>,
    ) -> Self {
        self.rounded_descendant_paint = (radius.is_finite() && radius > 0.)
            .then(|| Box::new((radius, except_direct_child.map(str::to_owned))));
        self
    }

    pub(crate) fn rounded_descendant_paint(&self) -> Option<(f32, Option<&str>)> {
        self.rounded_descendant_paint
            .as_deref()
            .and_then(|(radius, except)| {
                (radius.is_finite() && *radius > 0.).then_some((*radius, except.as_deref()))
            })
    }

    /// Fade descendant content alpha from transparent at each configured edge
    /// to opaque over the given logical pixel widths when this node clips its
    /// children (`Style::clip(true)`).
    ///
    /// Does not affect this node's own background, layout, pointer hit-testing,
    /// or the accessibility tree. Zero or invalid widths leave fading disabled.
    pub fn edge_fade(mut self, fade: crate::EdgeFade) -> Self {
        self.edge_fade = fade.is_active().then(|| Box::new(fade));
        self
    }

    /// The active per-edge fade widths configured on this node, if any.
    pub fn edge_fade_value(&self) -> Option<crate::EdgeFade> {
        self.edge_fade
            .as_deref()
            .copied()
            .filter(crate::EdgeFade::is_active)
    }

    /// Paint this node's focus outline while its immediate parent is focused.
    /// The parent's own outline can be hidden with a transparent focus color.
    /// This marker does not give the visual node keyboard or platform focus.
    pub fn focus_outline_from_parent(mut self) -> Self {
        self.focus_outline_from_parent = true;
        self
    }
    /// Whether this node outlines its parent while the parent has focus.
    pub fn outlines_parent_focus(&self) -> bool {
        self.focus_outline_from_parent
    }

    /// Paint this outline while the named ancestor has visible keyboard focus.
    /// The node can sit inside a measured visual face. This paint binding is
    /// runtime-only and stays out of snapshots.
    pub fn focus_outline_from_ancestor(mut self, ancestor_id: impl Into<String>) -> Self {
        self.focus_outline_ancestor = Some(ancestor_id.into());
        self
    }

    /// Stable ID of the ancestor whose keyboard focus can show this outline.
    pub fn focus_outline_ancestor(&self) -> Option<&str> {
        self.focus_outline_ancestor.as_deref()
    }

    /// Paint focus feedback for keyboard and assistive focus only. Pointer
    /// focus still reaches the control and preserves its input semantics.
    pub fn keyboard_focus_only(mut self) -> Self {
        self.interaction_paint_flags |= Self::KEYBOARD_FOCUS_ONLY;
        self
    }

    /// Use hover paint only while a mouse is present. Touch still paints
    /// its press feedback and reaches the same hit target.
    pub fn mouse_hover_only(mut self) -> Self {
        self.interaction_paint_flags |= Self::MOUSE_HOVER_ONLY;
        self
    }

    const KEYBOARD_FOCUS_ONLY: u8 = 1;
    const FOREGROUND_FROM_PARENT_PRESS_LAYER: u8 = 1 << 1;
    const PAINT_ABOVE_PARENT_SIBLINGS: u8 = 1 << 2;
    const FOREGROUND_ON_ANCESTOR_INTERACTION: u8 = 1 << 3;
    const MOUSE_HOVER_ONLY: u8 = 1 << 4;
    const STATE_LAYER_FROM_PARENT: u8 = 1 << 5;
    const OPEN_MENU_PRESS_LAYER: u8 = 1 << 6;

    /// Keep the pressed state layer on an enabled button while its menu is open.
    /// The button or its direct face can supply the state layer.
    pub fn press_layer_while_menu_open(mut self) -> Self {
        self.interaction_paint_flags |= Self::OPEN_MENU_PRESS_LAYER;
        self
    }

    pub(crate) fn paints_open_menu_press_layer(&self) -> bool {
        self.interaction_paint_flags & Self::OPEN_MENU_PRESS_LAYER != 0
            && self.role == Role::Button
            && !self.disabled
            && self.has_menu_popup()
            && self.expanded_state() == Some(true)
    }

    /// Paint this face's state layer from its direct control parent.
    /// Hovering or pressing a surrounding container adds no state to the face.
    pub fn state_layer_from_parent(mut self) -> Self {
        self.interaction_paint_flags |= Self::STATE_LAYER_FROM_PARENT;
        self
    }

    /// Whether this node paints its state layer from its direct control parent.
    pub fn uses_parent_state_layer(&self) -> bool {
        self.interaction_paint_flags & Self::STATE_LAYER_FROM_PARENT != 0
    }

    /// Paint this decoration after the other children of its grandparent.
    /// Its geometry and clip still come from its original position.
    pub fn paint_above_parent_siblings(mut self) -> Self {
        self.interaction_paint_flags |= Self::PAINT_ABOVE_PARENT_SIBLINGS;
        self
    }

    #[doc(hidden)]
    pub fn uses_keyboard_focus_feedback(&self) -> bool {
        self.interaction_paint_flags & Self::KEYBOARD_FOCUS_ONLY != 0
    }

    #[doc(hidden)]
    pub fn requires_mouse_for_hover(&self) -> bool {
        self.interaction_paint_flags & Self::MOUSE_HOVER_ONLY != 0
    }

    pub(crate) fn painted_focus(&self, dom: &MicroDom, focused: Option<NodeId>) -> Option<NodeId> {
        focused.filter(|_| !self.uses_keyboard_focus_feedback() || dom.keyboard_focus_visible)
    }

    pub(crate) fn painted_interaction(
        &self,
        dom: &MicroDom,
        mut interaction: crate::InteractionState,
    ) -> crate::InteractionState {
        if !dom.mouse_hover_visible && self.requires_mouse_for_hover() {
            interaction.hovered = None;
        }
        interaction
    }

    /// Keep focused descendants above an overlay at the bottom of this
    /// scroll viewport. Pointer scrolling can still use the full clip.
    pub fn scroll_reveal_bottom_inset(mut self, inset: f32) -> Self {
        self.scroll_reveal_bottom_inset = if inset.is_finite() { inset.max(0.) } else { 0. };
        self
    }

    /// Bottom inset for focus and accessibility reveal in this live viewport.
    pub fn reveal_bottom_inset(&self) -> f32 {
        self.scroll_reveal_bottom_inset
    }

    pub(crate) fn paints_focus_outline(
        &self,
        dom: &MicroDom,
        id: NodeId,
        focused: Option<NodeId>,
    ) -> bool {
        let Some(focus) = focused else { return false };
        if focus == id || (self.outlines_parent_focus() && self.parent() == Some(focus)) {
            return true;
        }
        let Some(ancestor) = self.focus_outline_ancestor() else {
            return false;
        };
        if dom.by_id(ancestor) != Some(focus) {
            return false;
        }
        let mut parent = self.parent();
        while let Some(id) = parent {
            if id == focus {
                return true;
            }
            parent = dom.get(id).ok().and_then(Node::parent);
        }
        false
    }
    /// Lay out a row from right to left. Its children keep their logical
    /// source order for accessibility and focus navigation.
    pub fn reverse_row(mut self) -> Self {
        self.reverse_row = true;
        self
    }
    pub fn is_row_reversed(&self) -> bool {
        self.reverse_row && self.style.direction == Direction::Row
    }
    /// Offset the computed subtree horizontally by a fraction of this node's
    /// measured width. Positive values move it right. Sibling positions and
    /// measured sizes stay the same. Paint and input use the moved geometry.
    pub fn slide_horizontally(mut self, fraction: f32) -> Self {
        if fraction.is_finite() {
            self.horizontal_slide = fraction.clamp(-1., 1.);
        }
        self
    }
    pub(crate) fn horizontal_slide(&self) -> f32 {
        self.horizontal_slide
    }
    /// Measure this node as a single item and place its direct flow children.
    ///
    /// Each child receives a rectangle relative to this group. Children must
    /// be leaves unless the layout opts in to placing measured children.
    /// The callback is runtime-only and is not serialized.
    pub fn measured_group(mut self, layout: impl crate::MeasuredGroupLayout + 'static) -> Self {
        self.measured_group = Some(crate::layout::MeasuredGroup(Arc::new(layout)));
        self
    }
    pub(crate) fn measured_group_layout(&self) -> Option<&dyn crate::MeasuredGroupLayout> {
        self.measured_group.as_ref().map(|group| group.0.as_ref())
    }
    /// Move an absolute decoration clear of the top and a physical edge.
    ///
    /// Measure the node first, then translate the subtree without resizing
    /// it or increasing its parent's scroll extent. An oversized decoration
    /// can still clip at its opposite edges. Keep decorative children passive.
    ///
    /// The named owner must be an ancestor or a preceding sibling of this
    /// node or one of its ancestors in the same viewport layer. Hide the
    /// decoration when the owner's bounds are outside the inherited clip.
    /// This setting applies only to absolute positioning and stays off wire.
    pub fn fit_absolute_overlay(
        mut self,
        owner_id: impl Into<String>,
        edge: OverlayHorizontalEdge,
        boundary: OverlayBoundary,
    ) -> Self {
        self.absolute_overlay_fit = Some(Box::new(AbsoluteOverlayFit {
            owner_id: owner_id.into(),
            edge,
            boundary,
        }));
        self
    }
    pub(crate) fn absolute_overlay_fit(&self) -> Option<&AbsoluteOverlayFit> {
        self.absolute_overlay_fit
            .as_deref()
            .filter(|_| self.style.position == crate::Position::Absolute)
    }
    /// Let this child give up width in a flex row when space runs out.
    /// A column keeps its usual height behavior. A child with space
    /// available keeps its natural width or its specified width.
    pub fn shrink_to_fit_width(mut self) -> Self {
        self.shrink_to_fit_width = true;
        self
    }
    pub fn can_shrink_width(&self) -> bool {
        self.shrink_to_fit_width
    }
    /// Let this child give up height in a flex column when space runs out.
    /// Its children keep their own layout rules.
    pub fn shrink_to_fit_height(mut self) -> Self {
        self.shrink_to_fit_height = true;
        self
    }
    pub fn can_shrink_height(&self) -> bool {
        self.shrink_to_fit_height
    }
    /// Give the size that the style leaves `Auto` from the other size:
    /// `ratio` is the width divided by the height.
    ///
    /// With a set width the height is `width / ratio`. With a set height
    /// the width is `height * ratio`. A node with both sizes set is laid
    /// out as it is without a ratio. So is a node in the flow with neither
    /// size set, also when it grows or shrinks. Such a node adds nothing to
    /// a container that takes its size from its content.
    ///
    /// - A maximum size clamps its axis and the other axis follows, so
    ///   the ratio holds. A minimum size raises its own axis only.
    /// - A parent with `Align::Stretch`, the default, still stretches the
    ///   cross size. A set height in a column, or a set width in a row,
    ///   then gives no ratio. Align the parent to keep it.
    /// - `Style::grow` and the shrink flags change the main size only.
    /// - The content does not change the size. It can overflow, and a
    ///   scroll container counts the overflow.
    /// - A child that a measured group places takes the rectangle that
    ///   the group gives it.
    ///
    /// A `Position::Absolute` or `Position::Fixed` node follows the CSS
    /// rules for a positioned box. Its insets can stand in for a size:
    ///
    /// - With no set size, a left and a right inset give the width, and
    ///   the height is `width / ratio`. The bottom inset is then not used.
    /// - With no set size and no such pair, a top and a bottom inset give
    ///   the height, and the width is `height * ratio`.
    /// - A size that the style sets wins over the insets. With a set
    ///   height the width is `height * ratio`, and the right inset is not
    ///   used. With a set width the height is `width / ratio`, and the
    ///   bottom inset is not used.
    /// - With no set size and no pair of insets, a text node or a measured
    ///   group keeps its measured width. Its height is the larger of the
    ///   measured height and `width / ratio`. A node with children keeps
    ///   the size of its content.
    ///
    /// The ratio must be positive and finite. Layout reports any other
    /// value as `LayoutError::InvalidStyle`.
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.aspect_ratio = Some(ratio);
        self
    }
    /// The ratio set with [`Node::aspect_ratio`].
    pub fn aspect_ratio_value(&self) -> Option<f32> {
        self.aspect_ratio
    }
    pub fn text_scaling(mut self, scaling: TextScaling) -> Self {
        self.text_scaling = scaling;
        self
    }
    pub fn text_scaling_mode(&self) -> TextScaling {
        self.text_scaling
    }
    /// Set the focus outline color without changing the node's text color.
    /// When omitted, the outline uses the foreground color.
    /// A transparent focus color hides the outline.
    pub fn focus_color(mut self, color: Color) -> Self {
        self.focus_color = Some(color);
        self
    }
    pub(crate) fn focus_outline_color(&self) -> Option<Color> {
        match self.focus_color {
            Some(color) => (color.3 > 0).then_some(color),
            None => Some(self.style.foreground),
        }
    }
    /// Paint an inside focus stroke of this width along the node's shape.
    /// The width must be finite and positive. Other values restore the default.
    pub fn focus_outline_width(mut self, width: f32) -> Self {
        self.focus_outline_width = valid_outline_width(width).then_some(width);
        self
    }
    pub(crate) fn resolved_focus_outline_width(&self) -> Option<f32> {
        self.focus_outline_width
            .filter(|&width| valid_outline_width(width))
    }
    /// Set the focus stroke's radius separately from the container shape.
    /// Negative and non-finite values restore the default shape.
    pub fn focus_outline_radius(mut self, radius: f32) -> Self {
        self.focus_outline_radius = (radius.is_finite() && radius >= 0.).then_some(radius);
        self
    }
    pub(crate) fn resolved_focus_outline_radius(&self) -> Option<f32> {
        self.focus_outline_radius
            .filter(|&radius| radius.is_finite() && radius >= 0.)
    }
    /// Set the state layer opacity on the 0–255 scale. This does not change
    /// the focus outline.
    pub fn state_layer_alphas(mut self, hover: u8, focus: u8, press: u8) -> Self {
        self.state_layer_alphas = Some([hover, focus, press]);
        self
    }
    /// Set the color used for pressed state feedback and its pointer ripple.
    /// Hover and keyboard focus keep the ordinary state-layer color.
    pub fn press_state_layer_ink(mut self, color: Color) -> Self {
        self.press_state_layer_ink = Some(color);
        self
    }

    /// Use this foreground for text and contour paint when the immediate
    /// parent is hovered, pressed or shows keyboard focus.
    pub fn foreground_on_parent_interaction(mut self, color: Color) -> Self {
        self.foreground_on_parent_interaction = Some(color);
        self.interaction_paint_flags &= !Self::FOREGROUND_ON_ANCESTOR_INTERACTION;
        self
    }

    /// Use a foreground for text or contour paint when an ancestor is
    /// hovered, pressed, or shows keyboard focus.
    pub fn foreground_on_ancestor_interaction(mut self, color: Color) -> Self {
        self.foreground_on_parent_interaction = Some(color);
        self.interaction_paint_flags |= Self::FOREGROUND_ON_ANCESTOR_INTERACTION;
        self
    }

    /// Use the parent face's press ink while the face's owner is pressed.
    /// This paint binding stays in the live tree.
    pub fn foreground_from_parent_press_layer(mut self) -> Self {
        self.interaction_paint_flags |= Self::FOREGROUND_FROM_PARENT_PRESS_LAYER;
        self
    }

    pub(crate) fn presented_interaction_foreground(
        &self,
        dom: &MicroDom,
        focus: Option<NodeId>,
        interaction: crate::InteractionState,
    ) -> Option<Color> {
        if self.interaction_paint_flags & Self::FOREGROUND_FROM_PARENT_PRESS_LAYER != 0 {
            let face = dom.get(self.parent()?).ok()?;
            if interaction.pressed.is_some() && face.parent() == interaction.pressed {
                return Some(face.resolved_press_state_layer_ink());
            }
        }
        let ink = self.foreground_on_parent_interaction?;
        let mut parent = self.parent()?;
        loop {
            let target = Some(parent);
            if target == focus || target == interaction.hovered || target == interaction.pressed {
                return Some(ink);
            }
            if self.interaction_paint_flags & Self::FOREGROUND_ON_ANCESTOR_INTERACTION == 0 {
                return None;
            }
            parent = dom.get(parent).ok()?.parent()?;
        }
    }

    pub(crate) fn resolved_press_state_layer_ink(&self) -> Color {
        self.press_state_layer_ink.unwrap_or(self.style.state_layer)
    }

    /// The hover, focus and press alphas set with [`Node::state_layer_alphas`].
    /// `None` means the node uses the framework default (20, 0, 31), which is
    /// not an MD3 value. Material builders always set their own.
    pub fn explicit_state_layer_alphas(&self) -> Option<[u8; 3]> {
        self.state_layer_alphas
    }

    pub(crate) fn resolved_state_layer_alphas(&self) -> [u8; 3] {
        self.state_layer_alphas.unwrap_or([20, 0, 31])
    }
    /// Mark whether this navigation destination represents the current page.
    pub fn current_page(mut self, value: bool) -> Self {
        self.current_page = Some(value);
        self
    }
    /// The current-page state if the destination declares it.
    /// `None` means the destination does not declare this state.
    pub fn is_current_page(&self) -> Option<bool> {
        self.current_page
    }
    /// Give a group a grid role, or give a button the grid cell role. Use the
    /// button for a cell that can receive focus and activate.
    pub fn grid_role(mut self, role: GridRole) -> Self {
        self.grid_role = role.applies_to(self.role).then_some(role);
        self
    }
    /// Expose a Button as a combobox. `label` names the field and `value`
    /// is the selected choice. Set `menu_expanded` to report whether the
    /// list is open, and put the listbox next to this node.
    pub fn combobox_semantics(mut self, label: impl Into<String>, value: Option<String>) -> Self {
        self.choice = (self.role == Role::Button).then(|| {
            Box::new(Choice {
                role: ChoiceRole::ComboBox,
                label: Some(label.into()),
                value,
            })
        });
        self
    }
    /// Expose a Menu as the listbox of a combobox.
    pub fn listbox_semantics(self) -> Self {
        self.choice_role(Role::Menu, ChoiceRole::ListBox)
    }
    /// Expose a MenuItem as an option of a listbox. `selected` reports the
    /// selected state.
    pub fn option_semantics(self) -> Self {
        self.choice_role(Role::MenuItem, ChoiceRole::Option)
    }
    fn choice_role(mut self, base: Role, role: ChoiceRole) -> Self {
        self.choice = (self.role == base).then(|| {
            Box::new(Choice {
                role,
                label: None,
                value: None,
            })
        });
        self
    }
    pub fn accessibility_choice_role(&self) -> Option<ChoiceRole> {
        self.choice.as_ref().map(|choice| choice.role)
    }
    /// The field name of a combobox.
    pub fn combobox_label(&self) -> Option<&str> {
        self.choice.as_ref()?.label.as_deref()
    }
    /// The selected choice of a combobox.
    pub fn combobox_value(&self) -> Option<&str> {
        self.choice.as_ref()?.value.as_deref()
    }
    pub fn accessibility_grid_role(&self) -> Option<GridRole> {
        self.grid_role.filter(|role| role.applies_to(self.role))
    }
    /// Present this group as a toolbar, with the given orientation, to accessibility clients.
    pub fn toolbar_semantics(mut self, vertical: bool) -> Self {
        self.toolbar_vertical = (self.role == Role::Group).then_some(vertical);
        self
    }
    /// Return the orientation of a group marked as a toolbar.
    pub fn toolbar_is_vertical(&self) -> Option<bool> {
        self.toolbar_vertical.filter(|_| self.role == Role::Group)
    }
    /// Expose a RadioGroup as a listbox or a Radio as an option on Web.
    /// A Radio's checked value supplies the option's selected state.
    /// The base role still controls keyboard and native accessibility.
    pub fn web_listbox_semantics(mut self) -> Self {
        self.web_listbox = matches!(self.role, Role::RadioGroup | Role::Radio);
        self
    }
    pub fn uses_web_listbox_semantics(&self) -> bool {
        self.web_listbox && matches!(self.role, Role::RadioGroup | Role::Radio)
    }
    /// Expose a Group as a multi-select listbox or a Checkbox as an option
    /// on Web. Set this on the listbox and on each option. Use checked values
    /// to express binary option selection.
    /// The base role and mixed state still apply to native accessibility.
    pub fn web_multiselect_listbox_semantics(mut self) -> Self {
        self.web_multiselect_listbox = matches!(self.role, Role::Group | Role::Checkbox);
        self
    }
    pub fn uses_web_multiselect_listbox_semantics(&self) -> bool {
        self.web_multiselect_listbox && matches!(self.role, Role::Group | Role::Checkbox)
    }
    /// Report that this grid can have multiple selected cells. Set selection
    /// on each cell separately. This property only applies to [`GridRole::Grid`].
    pub fn grid_multiselectable(mut self, value: bool) -> Self {
        self.grid_multiselectable = value;
        self
    }
    pub fn is_grid_multiselectable(&self) -> bool {
        self.grid_multiselectable && self.accessibility_grid_role() == Some(GridRole::Grid)
    }
    /// Mark a grid cell as today's date, independently of selection and focus.
    pub fn current_date(mut self, value: bool) -> Self {
        self.current_date = value;
        self
    }
    pub fn is_current_date(&self) -> bool {
        self.current_date && self.accessibility_grid_role() == Some(GridRole::GridCell)
    }
    /// Keep the placeholder hint in [`FontFamily::Default`] even when the
    /// text input itself uses a custom [`FontFamily`].
    pub fn placeholder_uses_default_font(mut self) -> Self {
        self.placeholder_uses_default_font = true;
        self
    }

    /// Whether a text input placeholder overrides the node's font family with the default family.
    pub fn uses_default_font_for_placeholder(&self) -> bool {
        self.placeholder_uses_default_font
    }

    /// Describe this node with a visible, nonfocusable text node in its scope.
    /// Supply the stable ID of that node.
    pub fn described_by_text(mut self, target: impl Into<String>) -> Self {
        self.described_by_text = Some(target.into());
        self
    }
    pub fn description_text_target(&self) -> Option<&str> {
        self.described_by_text.as_deref()
    }
    /// Add stable IDs of passive text nodes that describe this node in order.
    /// Hosts resolve these references before the existing single description.
    pub fn described_by_texts<I, T>(mut self, targets: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.additional_description_text_targets
            .extend(targets.into_iter().map(Into::into));
        self
    }

    pub fn additional_description_text_targets(&self) -> &[String] {
        &self.additional_description_text_targets
    }
    /// Request assertive announcements for a passive status in its current
    /// accessibility scope. Give the status a stable ID and visible bounds
    /// even when its text is empty. Use this for urgent updates.
    pub fn assertive_live_status(mut self) -> Self {
        self.assertive_live_status = self.role == Role::Status;
        self
    }
    pub fn is_assertive_live_status(&self) -> bool {
        self.assertive_live_status && self.role == Role::Status
    }
    /// Ask accessibility hosts to expose this dialog as an alert while it is
    /// modal. The base role, keyboard behavior, and dismissal policy stay
    /// with the caller.
    pub fn alert_dialog(mut self) -> Self {
        self.alert_dialog = self.role == Role::Dialog;
        self
    }
    pub fn is_alert_dialog(&self) -> bool {
        self.alert_dialog && self.role == Role::Dialog
    }
    /// Label a dialog with a visible descendant heading's stable ID. The
    /// authored name remains the fallback if the heading cannot be resolved.
    pub fn dialog_labelled_by_heading(mut self, target: impl Into<String>) -> Self {
        self.dialog_heading = (self.role == Role::Dialog).then(|| target.into());
        self
    }
    pub fn dialog_heading_target(&self) -> Option<&str> {
        self.dialog_heading
            .as_deref()
            .filter(|_| self.role == Role::Dialog)
    }
    /// Declare the stable ID of the panel controlled by this Tab.
    ///
    /// An active panel reciprocates with [Self::tab_panel_labelled_by].
    /// Keep inactive panel content unmounted. A host may publish a hidden
    /// reference target for an explicitly unselected Tab.
    pub fn tab_controls(mut self, panel_id: impl Into<String>) -> Self {
        self.tab_controls = (self.role == Role::Tab).then(|| panel_id.into());
        self
    }

    pub fn tab_controls_target(&self) -> Option<&str> {
        self.tab_controls
            .as_deref()
            .filter(|_| self.role == Role::Tab)
    }

    /// Opt this Group into tab panel semantics. The named TabList is a
    /// direct sibling. Its selected Tab must declare this panel's ID.
    /// Use [Self::tab_index] when plain panel content needs a Tab stop.
    pub fn tab_panel_labelled_by(
        mut self,
        tablist_id: impl Into<String>,
        tab_id: impl Into<String>,
    ) -> Self {
        self.tab_panel_label =
            (self.role == Role::Group).then(|| Box::new((tablist_id.into(), tab_id.into())));
        self
    }

    /// The authored (TabList, Tab) stable IDs. The accessibility frame
    /// validates the relationship against the current scope and view.
    pub fn tab_panel_label_target(&self) -> Option<(&str, &str)> {
        self.tab_panel_label
            .as_deref()
            .filter(|_| self.role == Role::Group)
            .map(|(tablist, tab)| (tablist.as_str(), tab.as_str()))
    }

    /// Set the open or closed state of a button that controls a disclosure.
    pub fn disclosure_expanded(mut self, value: bool) -> Self {
        self.expanded = (self.role == Role::Button).then_some(value);
        self.disclosure = self.expanded.is_some();
        self
    }
    /// Mark this button as a menu trigger and report whether its menu is open.
    pub fn menu_expanded(mut self, value: bool) -> Self {
        self.expanded = (self.role == Role::Button).then_some(value);
        self.disclosure = false;
        self
    }
    /// Mark a menu item as the trigger for its child menu.
    pub fn submenu_expanded(mut self, value: bool) -> Self {
        if self.role == Role::MenuItem {
            self.expanded = Some(value);
            self.disclosure = false;
        }
        self
    }
    /// The authored expansion state of a button or submenu item.
    pub fn expanded_state(&self) -> Option<bool> {
        if matches!(self.role, Role::Button | Role::MenuItem) {
            self.expanded
        } else {
            None
        }
    }
    /// Whether this button or menu item opens a menu.
    pub fn has_menu_popup(&self) -> bool {
        !self.disclosure && self.expanded_state().is_some()
    }
    pub fn styled(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Report input validation to assistive technology.
    pub fn invalid(mut self, value: bool) -> Self {
        self.invalid = value;
        self
    }
    pub fn checked(mut self, value: bool) -> Self {
        self.checked = Some(value);
        self
    }
    /// Expose a menu item as a radio choice with an explicit checked state.
    ///
    /// The item keeps its menu keyboard and activation behavior. Callers
    /// manage which item is checked. Other roles ignore this builder.
    pub fn menu_radio_checked(mut self, value: bool) -> Self {
        if self.role == Role::MenuItem {
            self.menu_radio = true;
            self.checked = Some(value);
        }
        self
    }

    /// The checked state of a menu item authored as a radio choice.
    pub fn menu_radio_checked_state(&self) -> Option<bool> {
        if self.role == Role::MenuItem && self.menu_radio {
            self.checked
        } else {
            None
        }
    }

    pub fn selected(mut self, value: bool) -> Self {
        self.selected = Some(value);
        self
    }
    pub fn mixed(mut self, value: bool) -> Self {
        self.mixed = value;
        self
    }
    pub fn range(mut self, value: RangeValue) -> Self {
        self.range = Some(value);
        self
    }
    /// Supply a human-readable current value for a Slider. The numeric
    /// range still supplies the value used by input and accessibility.
    pub fn with_slider_value_text(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.slider_value_text = (!text.trim().is_empty()).then_some(text);
        self
    }
    pub fn slider_value_text(&self) -> Option<&str> {
        self.slider_value_text
            .as_deref()
            .filter(|text| self.role == Role::Slider && !text.trim().is_empty())
    }
    /// Set the orientation exposed for a slider. The owner must also
    /// provide vertical layout and input behavior.
    pub fn with_slider_vertical(mut self, vertical: bool) -> Self {
        self.slider_vertical = vertical && self.role == Role::Slider;
        self
    }
    pub fn is_vertical_slider(&self) -> bool {
        self.role == Role::Slider && self.slider_vertical
    }
    /// Expose this named Group as an adjustable control in accessibility
    /// adapters. Slider geometry, pointer hit testing and legacy ranges are
    /// unchanged. Grid roles keep priority over this opt-in.
    pub fn adjustable(mut self, value: AdjustableValue) -> Self {
        self.adjustable = Some(Box::new(value));
        self
    }
    pub fn accessibility_adjustable(&self) -> Option<&AdjustableValue> {
        self.adjustable.as_deref().filter(|value| {
            self.role == Role::Group && self.accessibility_grid_role().is_none() && value.is_valid()
        })
    }
    /// Include the adjustable control's current human-readable value in its
    /// Web description. Use this when the numeric value is only an ordinal.
    /// Browsers can omit the authored value text from their accessibility tree.
    pub fn web_adjustable_value_description(mut self) -> Self {
        self.web_adjustable_value_description = true;
        self
    }
    pub fn web_adjustable_description_text(&self) -> Option<&str> {
        if !self.web_adjustable_value_description {
            return None;
        }
        let value = self.accessibility_adjustable()?;
        value.value?;
        value
            .value_text
            .as_deref()
            .filter(|text| !text.trim().is_empty())
    }
    pub fn tab_index(mut self, value: i32) -> Self {
        self.tab_index = Some(value);
        self
    }
    pub fn is_selected(&self) -> Option<bool> {
        self.selected
    }
    pub fn is_mixed(&self) -> bool {
        self.mixed
    }
    pub fn range_value(&self) -> Option<RangeValue> {
        self.range
    }
    pub fn is_tab_stop(&self) -> bool {
        self.is_focusable() && self.tab_index.is_none_or(|v| v >= 0)
    }
    pub fn stable_id(&self) -> Option<&str> {
        self.stable_id.as_deref()
    }
    pub fn role(&self) -> Role {
        self.role
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn text_value(&self) -> Option<&str> {
        self.text.as_deref()
    }
    pub fn style(&self) -> &Style {
        &self.style
    }
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }
    pub fn is_checked(&self) -> Option<bool> {
        self.checked
    }
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn is_focusable(&self) -> bool {
        !self.disabled
            && (self.tab_index.is_some()
                || self.accessibility_adjustable().is_some()
                || matches!(
                    self.role,
                    Role::Button
                        | Role::Checkbox
                        | Role::TextInput
                        | Role::Radio
                        | Role::Switch
                        | Role::Slider
                        | Role::Tab
                        | Role::MenuItem
                ))
    }
}

fn valid_outline_width(width: f32) -> bool {
    width.is_finite() && width > 0.
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DomError {
    #[error("duplicate stable ID: {0}")]
    DuplicateId(String),
    #[error("invalid node index: {0}")]
    InvalidNode(usize),
    #[error("MicroDOM exceeds the u32 node limit")]
    Capacity,
    #[error("unsupported MicroDOM snapshot version: {0}")]
    UnsupportedVersion(u32),
    #[error("MicroDOM snapshot has no nodes")]
    EmptySnapshot,
    #[error("invalid MicroDOM tree links at node {0}")]
    InvalidTree(usize),
}
#[derive(Clone, Debug)]
pub struct MicroDom {
    nodes: Vec<Node>,
    ids: BTreeMap<String, NodeId>,
    semantics: BTreeMap<(Role, String), Vec<NodeId>>,
    keyboard_focus_visible: bool,
    mouse_hover_visible: bool,
}
impl MicroDom {
    pub fn new(root: Node) -> Self {
        let mut dom = Self {
            nodes: Vec::new(),
            ids: BTreeMap::new(),
            semantics: BTreeMap::new(),
            keyboard_focus_visible: true,
            mouse_hover_visible: true,
        };
        dom.insert(root).expect("a root cannot have duplicate IDs");
        dom
    }
    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    /// Set the focus paint mode for this live frame. Nodes opt in with
    /// [Node::keyboard_focus_only]. This mode is not part of a snapshot.
    pub fn set_keyboard_focus_visible(&mut self, visible: bool) {
        self.keyboard_focus_visible = visible;
    }

    /// Whether this live frame shows keyboard or assistive focus feedback.
    pub fn keyboard_focus_visible(&self) -> bool {
        self.keyboard_focus_visible
    }

    /// Update mouse hover paint for nodes that opt in with
    /// [Node::mouse_hover_only]. This mode is not part of a snapshot.
    pub fn set_mouse_hover_visible(&mut self, visible: bool) {
        self.mouse_hover_visible = visible;
    }

    /// Remove per-edge fade masks from every node in this live frame (used in
    /// forced-colors mode so high-contrast text and icons stay crisp to the edge).
    pub fn clear_edge_fades(&mut self) {
        for node in &mut self.nodes {
            node.edge_fade = None;
        }
    }

    /// Find the nearest participating panel, stopping at its popup boundary.
    fn scoped_menu_panel(&self, mut target: Option<NodeId>) -> Option<(NodeId, NodeId)> {
        let mut panel = None;
        while let Some(id) = target {
            let node = self.get(id).ok()?;
            match node.menu_corners.as_deref() {
                Some(MenuCornerRole::Scope) => return panel.map(|panel| (id, panel)),
                Some(MenuCornerRole::Panel(_)) if panel.is_none() => panel = Some(id),
                _ => {}
            }
            target = node.parent();
        }
        None
    }

    fn insert(&mut self, mut node: Node) -> Result<NodeId, DomError> {
        if let Some(id) = &node.stable_id {
            if self.ids.contains_key(id) {
                return Err(DomError::DuplicateId(id.clone()));
            }
        }
        let id = NodeId(u32::try_from(self.nodes.len()).map_err(|_| DomError::Capacity)?);
        // Node values may be copied from a different tree. Never copy its links.
        node.parent = None;
        node.first_child = None;
        node.last_child = None;
        node.next_sibling = None;
        if let Some(stable_id) = &node.stable_id {
            self.ids.insert(stable_id.clone(), id);
        }
        self.semantics
            .entry((node.role, node.name.clone()))
            .or_default()
            .push(id);
        self.nodes.push(node);
        Ok(id)
    }
    pub fn append(&mut self, parent: NodeId, node: Node) -> Result<NodeId, DomError> {
        let last = self.get(parent)?.last_child;
        let id = self.insert(node)?;
        self.nodes[id.index()].parent = Some(parent);
        if let Some(last) = last {
            self.nodes[last.index()].next_sibling = Some(id);
        } else {
            self.nodes[parent.index()].first_child = Some(id);
        }
        self.nodes[parent.index()].last_child = Some(id);
        Ok(id)
    }
    pub fn get(&self, id: NodeId) -> Result<&Node, DomError> {
        self.nodes
            .get(id.index())
            .ok_or(DomError::InvalidNode(id.index()))
    }
    pub fn by_id(&self, id: &str) -> Option<NodeId> {
        self.ids.get(id).copied()
    }
    pub fn by_role_name(&self, role: Role, name: &str) -> &[NodeId] {
        self.semantics
            .get(&(role, name.to_owned()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        self.nodes
            .iter()
            .enumerate()
            .map(|(i, node)| (NodeId(i as u32), node))
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    pub fn children(&self, parent: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let first = self.nodes.get(parent.index()).and_then(|n| n.first_child);
        std::iter::successors(first, |id| self.nodes[id.index()].next_sibling)
    }
    pub fn set_style(&mut self, id: NodeId, style: Style) -> Result<(), DomError> {
        let n = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        n.style = style;
        Ok(())
    }

    /// Apply one valid presented outline to the display copy before paint.
    /// Ignore invalid radii. The semantic DOM keeps the authored style and
    /// interaction targets.
    #[doc(hidden)]
    pub fn set_presented_interaction_corners(
        &mut self,
        id: NodeId,
        corners: Corners,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if corners.is_valid() {
            node.style.corners = Some(corners);
            node.interaction_corners = None;
        }
        Ok(())
    }

    /// Resolve the live paint node for the owner's requested ripple.
    #[doc(hidden)]
    pub fn press_ripple_paint_target(&self, owner: NodeId) -> Option<NodeId> {
        let node = self.get(owner).ok()?;
        let ripple = node.press_ripple.as_deref()?;
        let target = match &ripple.target {
            PressRippleTarget::Owner => return Some(owner),
            PressRippleTarget::FirstChild => node.first_child?,
            PressRippleTarget::NamedChild(name) => self.by_id(name)?,
        };
        let node = self.get(target).ok()?;
        (node.parent() == Some(owner)
            && node.role() == Role::Group
            && !node.is_focusable()
            && !node.is_disabled())
        .then_some(target)
    }

    /// Set the active ripple on a display copy for the extended renderer.
    /// The center is in logical pixels relative to the resolved paint node.
    /// Finite progress and opacity clamp to 0–1. Zero opacity still replaces
    /// the held press fill. An invalid sample clears the copy's wave.
    #[doc(hidden)]
    pub fn set_presented_press_ripple(
        &mut self,
        id: NodeId,
        center_local: (f32, f32),
        progress: f32,
        opacity: f32,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if let Some(ripple) = &mut node.press_ripple {
            let presented = [center_local.0, center_local.1, progress, opacity]
                .into_iter()
                .all(f32::is_finite)
                .then(|| PresentedPressRipple {
                    center: center_local,
                    progress: progress.clamp(0., 1.),
                    opacity: opacity.clamp(0., 1.),
                });
            Arc::make_mut(ripple).presented = presented;
        }
        Ok(())
    }

    /// Set a node-local contour on the display copy. This does not affect layout.
    #[doc(hidden)]
    pub fn set_presented_fill_contour(
        &mut self,
        id: NodeId,
        contour: crate::FillContour,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        node.fill_contour = Some(contour);
        Ok(())
    }

    /// Supply the placeholder run on the display copy after layout. The
    /// text value, semantic tree, and wire snapshot remain unchanged.
    #[doc(hidden)]
    pub fn set_presented_text_input_placeholder(
        &mut self,
        id: NodeId,
        placeholder: Arc<(String, Color)>,
    ) -> Result<(), DomError> {
        let ink = placeholder.1;
        self.set_presented_placeholder(id, placeholder, ink, false)
    }

    /// Set the sampled ink without cloning or changing the authored hint.
    /// Use the explicit horizontal offset computed for the hint in this frame.
    #[doc(hidden)]
    pub fn set_presented_text_input_placeholder_ink(
        &mut self,
        id: NodeId,
        placeholder: Arc<(String, Color)>,
        ink: Color,
    ) -> Result<(), DomError> {
        self.set_presented_placeholder(id, placeholder, ink, true)
    }

    fn set_presented_placeholder(
        &mut self,
        id: NodeId,
        content: Arc<(String, Color)>,
        ink: Color,
        use_horizontal_offset: bool,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::TextInput && !content.0.is_empty() {
            node.presented_text_input_placeholder = Some(PresentedPlaceholder {
                content,
                ink,
                use_horizontal_offset,
            });
        }
        Ok(())
    }

    /// Suppress placeholder paint on the display copy for this frame.
    #[doc(hidden)]
    pub fn clear_presented_text_input_placeholder(&mut self, id: NodeId) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        node.presented_text_input_placeholder = None;
        Ok(())
    }

    /// Place a passive text run in a different display rectangle for this frame.
    /// Its authored bounds and clipping are retained for input and layout.
    #[doc(hidden)]
    pub fn set_presented_text_paint_bounds(
        &mut self,
        id: NodeId,
        bounds: Rect,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::Text
            && [
                bounds.x,
                bounds.y,
                bounds.x + bounds.width,
                bounds.y + bounds.height,
            ]
            .into_iter()
            .all(f32::is_finite)
            && bounds.width > 0.
            && bounds.height > 0.
        {
            node.presented_text_paint_bounds = Some(Box::new(bounds));
        }
        Ok(())
    }

    /// Inset only the painted text box on the display copy after layout.
    #[doc(hidden)]
    pub fn set_presented_text_input_horizontal_inset(
        &mut self,
        id: NodeId,
        inset: f32,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::TextInput {
            node.presented_text_input_horizontal_inset = inset;
        }
        Ok(())
    }

    /// Set a local text offset and width after layout. Only the display copy
    /// uses these horizontal bounds.
    #[doc(hidden)]
    pub fn set_presented_text_input_horizontal_bounds(
        &mut self,
        id: NodeId,
        offset: f32,
        width: f32,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::TextInput
            && offset.is_finite()
            && width.is_finite()
            && offset >= 0.
            && width > 0.
        {
            node.presented_text_input_horizontal_bounds = Some((offset, width));
        }
        Ok(())
    }

    /// Set the editor text viewport relative to the padded editor box.
    #[doc(hidden)]
    pub fn set_presented_text_input_viewport(
        &mut self,
        id: NodeId,
        viewport: Rect,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::TextInput
            && [viewport.x, viewport.y, viewport.width, viewport.height]
                .into_iter()
                .all(|value| value.is_finite() && value >= 0.)
            && viewport.width > 0.
            && viewport.height > 0.
        {
            node.presented_text_input_viewport = Some(Box::new(viewport));
        }
        Ok(())
    }

    /// Inset the top of the painted editor box on the display copy.
    #[doc(hidden)]
    pub fn set_presented_text_input_top_inset(
        &mut self,
        id: NodeId,
        inset: f32,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::TextInput && inset.is_finite() {
            node.presented_text_input_top_inset = inset.max(0.);
        }
        Ok(())
    }

    /// Align the visual lines of a wrapped, styled editor on the display copy.
    /// Use the same alignment for its text layout and selection geometry.
    #[doc(hidden)]
    pub fn set_presented_text_input_alignment(
        &mut self,
        id: NodeId,
        alignment: Option<TextAlignment>,
    ) -> Result<(), DomError> {
        let node = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        if node.role() == Role::TextInput {
            node.presented_text_input_alignment = alignment;
        }
        Ok(())
    }

    pub fn set_text(&mut self, id: NodeId, text: impl Into<String>) -> Result<(), DomError> {
        let n = self
            .nodes
            .get_mut(id.index())
            .ok_or(DomError::InvalidNode(id.index()))?;
        n.text = Some(text.into());
        Ok(())
    }
    pub fn snapshot_version(&self) -> u32 {
        Self::version_for_nodes(&self.nodes)
    }
    fn version_for_nodes(nodes: &[Node]) -> u32 {
        if nodes.iter().any(|node| node.fill_contour.is_some()) {
            // This is the fill contour version used by the extended scene format.
            4
        } else {
            1
        }
    }
    pub fn snapshot(&self) -> DomSnapshot {
        DomSnapshot {
            version: self.snapshot_version(),
            nodes: self.nodes.clone(),
        }
    }
    pub fn from_snapshot(snapshot: DomSnapshot) -> Result<MicroDom, DomError> {
        if snapshot.version != Self::version_for_nodes(&snapshot.nodes) {
            return Err(DomError::UnsupportedVersion(snapshot.version));
        }
        let nodes = snapshot.nodes;
        if nodes.is_empty() {
            return Err(DomError::EmptySnapshot);
        }
        let len = nodes.len();
        u32::try_from(len).map_err(|_| DomError::Capacity)?;
        for node in &nodes {
            for link in [
                node.parent,
                node.first_child,
                node.last_child,
                node.next_sibling,
            ]
            .into_iter()
            .flatten()
            {
                if link.index() >= len {
                    return Err(DomError::InvalidNode(link.index()));
                }
            }
        }
        let mut ids = BTreeMap::new();
        let mut semantics: BTreeMap<(Role, String), Vec<NodeId>> = BTreeMap::new();
        for (i, node) in nodes.iter().enumerate() {
            let id = NodeId(i as u32);
            if let Some(stable_id) = &node.stable_id {
                if ids.contains_key(stable_id) {
                    return Err(DomError::DuplicateId(stable_id.clone()));
                }
                ids.insert(stable_id.clone(), id);
            }
            semantics
                .entry((node.role, node.name.clone()))
                .or_default()
                .push(id);
        }
        if nodes[0].parent.is_some() || nodes[0].next_sibling.is_some() {
            return Err(DomError::InvalidTree(0));
        }
        // Only count children reached from the root. A detached cycle can
        // have consistent parent and sibling links without being a tree.
        let mut visited = vec![false; len];
        visited[0] = true;
        let mut pending = vec![0];
        while let Some(p) = pending.pop() {
            let mut last_seen = None;
            let mut cur = nodes[p].first_child;
            while let Some(c) = cur {
                let ci = c.index();
                if nodes[ci].parent != Some(NodeId(p as u32)) || visited[ci] {
                    return Err(DomError::InvalidTree(ci));
                }
                visited[ci] = true;
                pending.push(ci);
                last_seen = Some(c);
                cur = nodes[ci].next_sibling;
            }
            if last_seen != nodes[p].last_child {
                return Err(DomError::InvalidTree(p));
            }
        }
        if let Some(i) = visited.iter().position(|seen| !seen) {
            return Err(DomError::InvalidTree(i));
        }
        Ok(MicroDom {
            nodes,
            ids,
            semantics,
            keyboard_focus_visible: true,
            mouse_hover_visible: true,
        })
    }
    /// Viewport layers paint after flow content, in z-index order.
    pub fn paint_order(&self) -> Vec<NodeId> {
        fn visit(
            dom: &MicroDom,
            id: NodeId,
            out: &mut Vec<NodeId>,
            mut peer_overlays: Option<&mut Vec<NodeId>>,
        ) {
            out.push(id);
            let mut children: Vec<_> = dom
                .children(id)
                .filter(|id| {
                    dom.get(*id).expect("valid node").style().position != crate::Position::Fixed
                })
                .collect();
            children.sort_by_key(|id| dom.get(*id).expect("valid node").style().z_index);
            let mut overlays = Vec::new();
            for child in children {
                let flags = dom.get(child).expect("valid node").interaction_paint_flags;
                if let Some(peers) = peer_overlays
                    .as_deref_mut()
                    .filter(|_| flags & Node::PAINT_ABOVE_PARENT_SIBLINGS != 0)
                {
                    peers.push(child);
                    continue;
                }
                visit(dom, child, out, Some(&mut overlays));
            }
            for overlay in overlays {
                visit(dom, overlay, out, None);
            }
        }
        let mut out = Vec::with_capacity(self.len());
        visit(self, self.root(), &mut out, None);
        let mut layers: Vec<_> = self
            .iter()
            .filter(|(id, n)| *id != self.root() && n.style().position == crate::Position::Fixed)
            .map(|(id, _)| id)
            .collect();
        layers.sort_by_key(|id| self.get(*id).expect("valid node").style().z_index);
        for id in layers {
            visit(self, id, &mut out, None);
        }
        out
    }

    /// Rearrange this DOM's paint order around explicit modal layers. Supply
    /// `(backdrop, panel)` pairs from back to front. A backdrop, if present,
    /// must be the panel's immediate parent. Invalid or reused endpoints are
    /// ignored.
    ///
    /// All background nodes keep their relative order and paint first. Each
    /// layer paints its backdrop, panel subtree, then the fixed descendants
    /// of its panel in their existing order. A nested layer is painted
    /// separately. Other children of a backdrop do not belong to its layer.
    pub fn apply_modal_layers(
        &self,
        paint_order: &mut Vec<NodeId>,
        layers: &[(Option<NodeId>, NodeId)],
    ) {
        self.apply_modal_layers_with_panel_ranges(paint_order, layers, |_, _| {});
    }

    /// Reorder the layers and report each valid panel's slice in the
    /// resulting paint order. Its backdrop and separate layers are outside
    /// the slice. A valid panel includes its flow and fixed descendants.
    #[doc(hidden)]
    pub fn apply_modal_layers_with_panel_ranges(
        &self,
        paint_order: &mut Vec<NodeId>,
        layers: &[(Option<NodeId>, NodeId)],
        mut panel_range: impl FnMut(NodeId, std::ops::Range<usize>),
    ) {
        if layers.is_empty() {
            return;
        }

        #[derive(Clone, Copy)]
        enum PaintPass {
            Backdrop(usize),
            Panel(usize),
            Flow(usize),
            Fixed(usize),
        }
        #[derive(Default)]
        struct Layer {
            backdrop: Option<NodeId>,
            panel: Option<NodeId>,
            flow: Vec<NodeId>,
            fixed: Vec<NodeId>,
        }

        let mut passes = vec![None; self.len()];
        let mut ordered = Vec::with_capacity(layers.len());
        for &(backdrop, panel) in layers {
            let Ok(node) = self.get(panel) else { continue };
            if passes[panel.index()].is_some()
                || backdrop
                    .is_some_and(|id| node.parent() != Some(id) || passes[id.index()].is_some())
            {
                continue;
            }
            let index = ordered.len();
            passes[panel.index()] = Some(PaintPass::Panel(index));
            if let Some(backdrop) = backdrop {
                passes[backdrop.index()] = Some(PaintPass::Backdrop(index));
            }
            ordered.push(Layer::default());
        }
        if ordered.is_empty() {
            return;
        }

        fn assign(
            dom: &MicroDom,
            id: NodeId,
            inherited: Option<PaintPass>,
            passes: &mut [Option<PaintPass>],
        ) {
            let explicit = passes[id.index()];
            let effective = match (explicit, inherited) {
                (Some(PaintPass::Panel(index)), _) => Some(PaintPass::Flow(index)),
                (_, Some(PaintPass::Flow(index)))
                    if dom.get(id).expect("valid node").style().position
                        == crate::Position::Fixed =>
                {
                    Some(PaintPass::Fixed(index))
                }
                (_, inherited) => inherited,
            };
            passes[id.index()] = explicit.or(effective);
            for child in dom.children(id) {
                assign(dom, child, effective, passes);
            }
        }
        assign(self, self.root(), None, &mut passes);

        paint_order.retain(|&id| {
            let Some(pass) = passes[id.index()] else {
                return true;
            };
            match pass {
                PaintPass::Backdrop(index) => ordered[index].backdrop = Some(id),
                PaintPass::Panel(index) => ordered[index].panel = Some(id),
                PaintPass::Flow(index) => ordered[index].flow.push(id),
                PaintPass::Fixed(index) => ordered[index].fixed.push(id),
            }
            false
        });
        for layer in ordered {
            paint_order.extend(layer.backdrop);
            let start = paint_order.len();
            paint_order.extend(layer.panel);
            paint_order.extend(layer.flow);
            paint_order.extend(layer.fixed);
            if let Some(panel) = layer.panel {
                panel_range(panel, start..paint_order.len());
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DomSnapshot {
    pub version: u32,
    pub nodes: Vec<Node>,
}
