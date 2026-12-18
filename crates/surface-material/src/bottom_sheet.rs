//! Material 3 bottom sheets with caller-controlled snap positions.

use surface::{Align, Color, Insets, Length, Node, Role, Style, TextAlignment, TextScaling};
use surface_app::{CursorStyle, SystemContrastColors, View};

use crate::{
    fab::{FOCUS_GAP, FOCUS_WIDTH},
    shape::{self, LayoutDirection},
    typography, Elevation, IconButtonKind, Theme,
};

pub(crate) const MAX_WIDTH: f32 = 640.;
const WIDE_SIDE_MARGIN: f32 = 56.;
const CONTROL_SIZE: f32 = 48.;
pub(crate) const SCRIM_ALPHA: u8 = 82;

pub(crate) fn max_width_for_layout(width: f32) -> f32 {
    if width.is_finite() && width > MAX_WIDTH {
        (width - 2. * WIDE_SIDE_MARGIN).min(MAX_WIDTH)
    } else {
        MAX_WIDTH
    }
}

/// How a bottom sheet relates to the main content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottomSheetPresentation {
    /// Keep uncovered main content interactive.
    Standard,
    /// Open a dialog and block the main content until dismissal.
    Modal,
}

/// The caller's resting state for a bottom sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomSheetState {
    #[default]
    Closed,
    Peek,
    Expanded,
}

/// Resting heights in logical pixels. The layout clamps them to its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BottomSheetHeights {
    peek: f32,
    expanded: f32,
}

impl BottomSheetHeights {
    /// Leave space for the controls at either anchor. A nonfinite height
    /// uses the minimum. Equal anchors allow opening directly to Expanded.
    pub fn new(peek: f32, expanded: f32) -> Self {
        let normalize = |height: f32| {
            if height.is_finite() {
                height.max(CONTROL_SIZE)
            } else {
                CONTROL_SIZE
            }
        };
        let peek = normalize(peek);
        Self {
            peek,
            expanded: normalize(expanded).max(peek),
        }
    }

    pub fn peek(self) -> f32 {
        self.peek
    }

    pub fn expanded(self) -> f32 {
        self.expanded
    }

    pub fn height(self, state: BottomSheetState) -> f32 {
        match state {
            BottomSheetState::Closed => 0.,
            BottomSheetState::Peek => self.peek,
            BottomSheetState::Expanded => self.expanded,
        }
    }
}

/// Placement, snap positions and localized names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BottomSheetOptions<'a> {
    /// Stable ID of the supplementary group or dialog.
    pub id: &'a str,
    /// Visible heading and accessible name of the panel.
    pub title: &'a str,
    /// Accessible name of the handle. Describe its action for the current state.
    pub handle_label: &'a str,
    /// Accessible name of the Close button.
    pub close_label: &'a str,
    /// Focus target when a standard sheet containing focus closes.
    /// A modal sheet restores the focus that preceded the dialog.
    pub restore_focus_to: &'a str,
    pub presentation: BottomSheetPresentation,
    pub heights: BottomSheetHeights,
}

/// Select whether a sheet touches its containing edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomSheetPlacement {
    #[default]
    Attached,
    DesktopDetached,
}

impl BottomSheetPlacement {
    /// Space around a detached sheet, in logical pixels.
    pub fn inset(self) -> f32 {
        match self {
            Self::Attached => 0.,
            Self::DesktopDetached => 16.,
        }
    }
}

/// Sheet options with an explicitly selected placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedBottomSheetOptions<'a> {
    pub(crate) options: BottomSheetOptions<'a>,
    pub(crate) placement: BottomSheetPlacement,
    available_width: Option<f32>,
    system_colors: Option<SystemContrastColors>,
}

impl PlacedBottomSheetOptions<'_> {
    /// Fit the sheet to the width of its containing layout or modal viewport.
    /// Above 640 dp, leave at least 56 dp on each side.
    pub fn with_available_width(mut self, width: f32) -> Self {
        self.available_width = (width.is_finite() && width > 0.).then_some(width);
        self
    }

    /// Use host colors for the container, backdrop and sheet controls.
    /// The caller supplies matching colors for its own body and content.
    pub fn with_system_colors(mut self, colors: SystemContrastColors) -> Self {
        self.system_colors = Some(colors);
        self
    }
}

impl<'a> BottomSheetOptions<'a> {
    pub fn with_placement(self, placement: BottomSheetPlacement) -> PlacedBottomSheetOptions<'a> {
        PlacedBottomSheetOptions {
            options: self,
            placement,
            available_width: None,
            system_colors: None,
        }
    }
}

/// Main view, supplementary view and control messages.
pub struct BottomSheetContent<M> {
    pub body: View<M>,
    pub panel: View<M>,
    pub on_toggle: M,
    pub on_dismiss: M,
}

pub(super) struct SheetPlacement {
    pub state: BottomSheetState,
    pub visible_height: f32,
    pub direction: LayoutDirection,
}

impl SheetPlacement {
    pub(super) fn left_to_right(state: BottomSheetState, visible_height: f32) -> Self {
        Self {
            state,
            visible_height,
            direction: LayoutDirection::LeftToRight,
        }
    }
}

impl Theme {
    /// Lay out a caller-controlled Material 3 bottom sheet.
    ///
    /// A standard sheet anchors to the supplied layout. Its Close button
    /// or Escape from inside it sends `on_dismiss`. An active modal handles
    /// Escape first. A modal sheet anchors to the viewport, traps focus,
    /// and also dismisses on Escape or an outside click.
    ///
    /// The handle sends `on_toggle`. The caller may switch between Peek and
    /// Expanded. The handle and Close button stay above the scrollable
    /// heading and content at both heights. An expanded standard sheet with
    /// equal heights shows a disabled handle and an enabled Close button.
    ///
    /// The layout reserves `{id}-layout`, `{id}-body`, `{id}-layer`,
    /// `{id}-header`, `{id}-handle`, `{id}-title`, `{id}-close` and
    /// `{id}-content`.
    ///
    /// [Material 3 bottom sheets](https://m3.material.io/components/bottom-sheets/overview)
    pub fn bottom_sheet_layout<M: Clone>(
        &self,
        options: BottomSheetOptions<'_>,
        state: BottomSheetState,
        content: BottomSheetContent<M>,
    ) -> View<M> {
        self.bottom_sheet_layout_with_placement(
            options.with_placement(BottomSheetPlacement::Attached),
            state,
            content,
        )
    }

    /// Lay out a sheet with explicit placement. Fit heights to the available
    /// space after the placement inset has been removed.
    pub fn bottom_sheet_layout_with_placement<M: Clone>(
        &self,
        options: PlacedBottomSheetOptions<'_>,
        state: BottomSheetState,
        content: BottomSheetContent<M>,
    ) -> View<M> {
        self.bottom_sheet_at_height(
            options,
            SheetPlacement::left_to_right(state, options.options.heights.height(state)),
            content,
            |handle| handle,
            |sheet| sheet,
        )
    }

    pub(super) fn bottom_sheet_at_height<M: Clone>(
        &self,
        placed: PlacedBottomSheetOptions<'_>,
        placement: SheetPlacement,
        content: BottomSheetContent<M>,
        bind_handle: impl FnOnce(View<M>) -> View<M>,
        bind_sheet: impl FnOnce(View<M>) -> View<M>,
    ) -> View<M> {
        let SheetPlacement {
            state,
            visible_height,
            direction,
        } = placement;
        let options = placed.options;
        let BottomSheetContent {
            body,
            panel,
            on_toggle,
            on_dismiss,
        } = content;
        let id = options.id;
        let full_size = || {
            Style::column()
                .width(Length::Percent(1.))
                .height(Length::Percent(1.))
                .clip(true)
        };
        let layout = Node::new(Role::Group, "")
            .id(format!("{id}-layout"))
            .styled(full_size());
        let mut children = vec![View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-body"))
                .styled(full_size()),
        )
        .children([body])];
        let open = state != BottomSheetState::Closed;
        let height = if visible_height.is_finite() {
            visible_height.clamp(0., options.heights.expanded())
        } else {
            options.heights.height(state)
        };
        if open || height > 0. {
            // Keep the capture and modal scope alive when a drag reaches
            // zero before the caller receives its release event.
            let panel_height = if open { height.max(1.) } else { height };
            let header = self.bottom_sheet_header(
                placed,
                state,
                on_toggle,
                on_dismiss.clone(),
                bind_handle,
                direction,
            );
            let sheet =
                bind_sheet(self.bottom_sheet_panel(placed, panel_height, header, panel, direction));
            let layer = self.bottom_sheet_layer(placed, height);
            let rendered = match options.presentation {
                BottomSheetPresentation::Modal if open => {
                    sheet.modal_with_backdrop(layer, on_dismiss)
                }
                BottomSheetPresentation::Modal => {
                    View::new(layer).children([sheet]).visual_overlay()
                }
                BottomSheetPresentation::Standard => {
                    let sheet = if open {
                        sheet
                            .restore_focus_in_subtree_on_removal(options.restore_focus_to)
                            .on_cancel_within(on_dismiss)
                    } else {
                        sheet.without_interaction(Some(options.restore_focus_to))
                    };
                    View::new(layer).children([sheet])
                }
            };
            children.push(rendered);
        }
        View::new(layout).children(children)
    }

    fn bottom_sheet_header<M>(
        &self,
        placed: PlacedBottomSheetOptions<'_>,
        state: BottomSheetState,
        on_toggle: M,
        on_dismiss: M,
        bind_handle: impl FnOnce(View<M>) -> View<M>,
        direction: LayoutDirection,
    ) -> View<M> {
        let options = placed.options;
        let id = options.id;
        let disabled = options.presentation == BottomSheetPresentation::Standard
            && state == BottomSheetState::Expanded
            && options.heights.peek() == options.heights.expanded();
        let handle = self.bottom_sheet_handle(placed, state, disabled, on_toggle, direction);
        let handle = if state != BottomSheetState::Closed && !disabled {
            bind_handle(handle)
        } else {
            handle
        };
        let forced = placed.system_colors.map(|colors| {
            Theme::from_forced_colors(
                (colors.canvas.background, colors.canvas.foreground),
                (colors.button.background, colors.button.foreground),
                self.is_dark,
            )
        });
        let close = forced
            .as_ref()
            .unwrap_or(self)
            .icon_button_with_text_scaling(
                &format!("{id}-close"),
                options.close_label,
                ("×", TextScaling::Fixed),
                IconButtonKind::Standard,
                None,
                false,
                on_dismiss,
            )
            .accessible_activation()
            .protect_composition_on_press();
        let header = Node::new(Role::Group, "")
            .id(format!("{id}-header"))
            .styled(
                Style::row()
                    .width(Length::Percent(1.))
                    .height(Length::Px(CONTROL_SIZE)),
            );
        let header = match direction {
            LayoutDirection::LeftToRight => header,
            LayoutDirection::RightToLeft => header.reverse_row(),
        };
        View::new(header).children([handle, close])
    }

    fn bottom_sheet_panel<M>(
        &self,
        placed: PlacedBottomSheetOptions<'_>,
        height: f32,
        header: View<M>,
        panel: View<M>,
        direction: LayoutDirection,
    ) -> View<M> {
        let options = placed.options;
        let placement = placed.placement;
        let colors = placed.system_colors;
        let id = options.id;
        let heading = Node::new(Role::Heading, options.title)
            .id(format!("{id}-title"))
            .text(options.title)
            .styled(
                Style::default()
                    .with_text_style(typography::TITLE_LARGE)
                    .foreground(colors.map_or(self.colors.on_surface, |c| c.canvas.foreground)),
            );
        let heading = match direction {
            LayoutDirection::LeftToRight => heading,
            LayoutDirection::RightToLeft => heading.text_alignment(TextAlignment::Right),
        };
        let content = View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-content"))
                .styled(Style::column().height(Length::Px(0.)).grow(1.).clip(true)),
        )
        .children([View::new(
            Node::new(Role::Group, "").styled(Style::column().padding(16.).gap(16.)),
        )
        .children([View::new(heading), panel])])
        .accessibility_scroll_pages();
        let mut style = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Px(height))
            .corners(match placement {
                BottomSheetPlacement::Attached => shape::EXTRA_LARGE_TOP,
                BottomSheetPlacement::DesktopDetached => shape::EXTRA_LARGE,
            })
            .background(colors.map_or(self.colors.surface_container_low, |c| c.canvas.background))
            .clip(true);
        if let Some(c) = colors {
            style = style.border(1., c.canvas.foreground);
        }
        let max_width = max_width_for_layout(placed.available_width.unwrap_or(MAX_WIDTH));
        style.max_width = Length::Px(max_width);
        style.max_height = Length::Percent(1.);
        let role = match options.presentation {
            BottomSheetPresentation::Standard => Role::Group,
            BottomSheetPresentation::Modal => Role::Dialog,
        };
        let node = Node::new(role, options.title)
            .id(id)
            .tab_index(-1)
            .styled(style);
        let node = if colors.is_some() {
            node
        } else {
            node.box_shadows(self.elevation(Elevation::Level1))
        };
        let node = match placement {
            BottomSheetPlacement::Attached => node,
            BottomSheetPlacement::DesktopDetached => {
                node.clip_rounded_descendant_paint(shape::EXTRA_LARGE.top_left, None)
            }
        };
        View::new(node).children([header, content])
    }

    fn bottom_sheet_handle<M>(
        &self,
        placed: PlacedBottomSheetOptions<'_>,
        state: BottomSheetState,
        disabled: bool,
        on_toggle: M,
        direction: LayoutDirection,
    ) -> View<M> {
        let options = placed.options;
        let colors = placed.system_colors;
        let id = format!("{}-handle", options.id);
        let ink = colors.map_or(self.colors.on_surface_variant, |c| c.canvas.foreground);
        let grip_ink = if disabled {
            colors.and_then(|c| c.disabled_text).unwrap_or(ink)
        } else {
            ink
        };
        let grip = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Px(32.))
                    .height(Length::Px(4.))
                    .corners(shape::FULL)
                    .background(grip_ink),
            ),
        )
        .without_interaction(None);
        // Keep the indicator centered while the full header accepts a drag.
        let width = 40.;
        let height = 26.;
        let outset = FOCUS_GAP + FOCUS_WIDTH;
        let center_offset = CONTROL_SIZE / (2. * width);
        let center_offset = match direction {
            LayoutDirection::LeftToRight => center_offset,
            LayoutDirection::RightToLeft => -center_offset,
        };
        let focus = View::new(
            Node::new(Role::Group, "")
                .focus_outline_from_ancestor(&id)
                .keyboard_focus_only()
                .focus_color(colors.map_or(self.colors.secondary, |c| c.canvas.foreground))
                .focus_outline_width(FOCUS_WIDTH)
                .styled(
                    Style::column()
                        .width(Length::Px(width + 2. * outset))
                        .height(Length::Px(height + 2. * outset))
                        .absolute(Insets {
                            left: Length::Px(-outset),
                            top: Length::Px(-outset),
                            ..Insets::default()
                        })
                        .corners(shape::FULL),
                ),
        )
        .without_interaction(None);
        let art = View::new(
            Node::new(Role::Group, "")
                .keyboard_focus_only()
                .disabled(disabled)
                .slide_horizontally(center_offset)
                .state_layer_alphas(20, 26, 26)
                .styled(
                    Style::column()
                        .width(Length::Px(width))
                        .height(Length::Px(height))
                        .align(Align::Center)
                        .justify(Align::Center)
                        .corners(shape::FULL)
                        .state_layer(ink),
                ),
        )
        .children([grip, focus])
        .without_interaction(None);
        let handle = View::new(
            Node::new(Role::Button, options.handle_label)
                .id(&id)
                .disabled(disabled)
                .focus_color(Color::TRANSPARENT)
                .styled(
                    Style::column()
                        .width(Length::Px(0.))
                        .height(Length::Px(CONTROL_SIZE))
                        .grow(1.)
                        .align(Align::Center)
                        .justify(Align::Center),
                ),
        )
        .children([art])
        .disclosure_expanded(state == BottomSheetState::Expanded);
        if disabled {
            handle
        } else {
            handle
                .on_press(on_toggle)
                .suppress_repeated_activation()
                .accessible_activation()
                .protect_composition_on_press()
                .cursor(CursorStyle::Pointer)
        }
    }

    fn bottom_sheet_layer(&self, placed: PlacedBottomSheetOptions<'_>, height: f32) -> Node {
        let options = placed.options;
        let mut style = Style::column()
            .align(Align::Center)
            .justify(Align::End)
            .padding(placed.placement.inset());
        style.z_index = 1000;
        style = match options.presentation {
            BottomSheetPresentation::Standard => style.absolute(Insets::all(0.)),
            BottomSheetPresentation::Modal => {
                let Color(red, green, blue, _) = placed
                    .system_colors
                    .map_or(self.colors.scrim, |c| c.canvas.foreground);
                let alpha = f32::from(SCRIM_ALPHA) * (height / options.heights.peek()).min(1.);
                style.fixed(Insets::all(0.)).background(Color(
                    red,
                    green,
                    blue,
                    alpha.round() as u8,
                ))
            }
        };
        Node::new(Role::Group, "")
            .id(format!("{}-layer", options.id))
            .styled(style)
    }
}
