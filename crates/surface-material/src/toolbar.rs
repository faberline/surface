//! Material 3 docked and floating toolbars for page actions.

use surface::{Align, Color, Corners, Insets, Length, Node, Role, Style, TextScaling};
use surface_app::{CursorStyle, DisplayContrast, Roving, View};

use crate::fab::{FOCUS_GAP, FOCUS_WIDTH};
use crate::{motion::STATE_CHANGE, shape, shape::LayoutDirection, Elevation, Theme};

const CONTAINER_SIZE: f32 = 64.;
const BUTTON_SIZE: f32 = 40.;
const DOCKED_EDGE: f32 = 16.;
const FLOATING_PADDING: f32 = 8.;
const ACTION_GAP: f32 = 4.;
const FAB_GAP: f32 = 8.;

/// The position and orientation of the action surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarKind {
    /// A full-width horizontal surface. The caller places it at a layout edge.
    Docked,
    FloatingHorizontal,
    FloatingVertical,
}

/// The colors of the toolbar and its actions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarPalette {
    #[default]
    Standard,
    Vibrant,
}

/// The caller's current toolbar visibility.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarVisibility {
    #[default]
    Expanded,
    /// Keep the floating toolbar's core or its adjacent FAB. A docked toolbar
    /// continues to show all of its controls.
    Collapsed,
    /// Remove the toolbar and its adjacent FAB from input, layout and paint.
    Hidden,
}

/// Placement, palette and focus options for a toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolbarOptions<'a> {
    /// Stable ID of the action surface and its focus group.
    pub id: &'a str,
    /// Accessible name of the group.
    pub name: &'a str,
    pub kind: ToolbarKind,
    pub palette: ToolbarPalette,
    pub direction: LayoutDirection,
    pub visibility: ToolbarVisibility,
    /// Focus target when the focused action disappears. A control may supply
    /// its own target, which is tried before this one.
    pub restore_focus_to: &'a str,
}

/// Actions in logical order. Supply overflow as a caller-controlled action.
pub struct ToolbarContent<M> {
    pub leading: Vec<View<M>>,
    pub core: Vec<View<M>>,
    pub trailing: Vec<View<M>>,
    /// Adjacent floating action button (FAB). Docked bars use an embedded
    /// primary action in the control lists. The FAB has its own Tab stop.
    pub fab: Option<View<M>>,
}

/// A named icon button in the toolbar's palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolbarButtonOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    /// Visual glyph. It stays at a fixed 24 dp when text scale changes.
    pub icon: &'a str,
    pub palette: ToolbarPalette,
    /// `None` for a plain action. A Boolean marks a controlled toggle.
    pub selected: Option<bool>,
    pub disabled: bool,
}

impl Theme {
    /// Lay out Material 3 toolbar actions.
    ///
    /// Place a docked toolbar at the bottom. Reserve at least 16 dp from the
    /// viewport edges for a horizontal floating toolbar and 24 dp for a
    /// vertical one, including room for the shadow.
    /// Keep action IDs stable across visibility and palette changes.
    /// Tab reaches each enabled action and the optional adjacent FAB. Arrow
    /// keys move focus inside the bar without activating a control.
    ///
    /// The toolbar uses `{id}` for the named action group and `{id}-layout`
    /// for the outer layout. Put the action that opens an overflow menu into
    /// the corresponding action list. The caller owns the menu and messages.
    ///
    /// [Material 3 toolbars](https://m3.material.io/components/toolbars/overview)
    /// [MDC Floating Toolbar tokens](https://github.com/material-components/material-components-android/blob/66c334b7946dabf33adfe1a2b7cad6bcaa4ea3ad/lib/java/com/google/android/material/floatingtoolbar/res/values/tokens.xml)
    pub fn toolbar<M>(&self, options: ToolbarOptions<'_>, content: ToolbarContent<M>) -> View<M> {
        let ToolbarContent {
            leading,
            core,
            trailing,
            fab,
        } = content;
        let docked = options.kind == ToolbarKind::Docked;
        let vertical = options.kind == ToolbarKind::FloatingVertical;
        let mut outer_style = toolbar_axis(vertical).align(Align::Center).gap(FAB_GAP);
        if options.kind == ToolbarKind::FloatingHorizontal {
            // A start-, center- or end-aligned parent leaves an auto-width
            // child at its natural size. Bound the pair by that parent so
            // the action surface can shrink and wrap alongside the FAB.
            outer_style.max_width = Length::Percent(1.);
        }
        let layout = View::new(toolbar_direction(
            Node::new(Role::Group, "")
                .id(format!("{}-layout", options.id))
                .styled(if docked {
                    outer_style.width(Length::Percent(1.))
                } else {
                    outer_style
                }),
            options.direction,
        ));
        if options.visibility == ToolbarVisibility::Hidden {
            return layout;
        }
        let fab = if docked { None } else { fab };
        let show_all = docked || options.visibility == ToolbarVisibility::Expanded;
        let surface = (show_all || fab.is_none()).then(|| {
            let items: Vec<_> = leading
                .into_iter()
                .filter(|_| show_all)
                .chain(core)
                .chain(trailing.into_iter().filter(|_| show_all))
                .collect();
            self.toolbar_surface(options, items)
        });
        layout
            .children(surface.into_iter().chain(fab))
            .restore_focus_in_subtree_on_removal(options.restore_focus_to)
    }

    // Keep the FAB in its original subtree while the action surface clips away.
    pub(crate) fn toolbar_with_animated_fab<M>(
        &self,
        options: ToolbarOptions<'_>,
        content: ToolbarContent<M>,
        expansion: f32,
        size: Option<(f32, f32)>,
    ) -> View<M> {
        let ToolbarContent {
            leading,
            core,
            trailing,
            fab,
        } = content;
        let vertical = options.kind == ToolbarKind::FloatingVertical;
        let outer = toolbar_axis(vertical)
            .align(Align::Center)
            .gap(FAB_GAP * expansion);
        let mut outer = if vertical {
            outer
        } else {
            let mut s = outer;
            s.max_width = Length::Percent(1.);
            s
        };
        if options.kind == ToolbarKind::Docked {
            outer = outer.width(Length::Percent(1.));
        }
        let layout = View::new(toolbar_direction(
            Node::new(Role::Group, "")
                .id(format!("{}-layout", options.id))
                .styled(outer),
            options.direction,
        ));
        let items = leading.into_iter().chain(core).chain(trailing).collect();
        let surface = self.toolbar_surface(options, items);
        let surface = if expansion == 1. {
            surface
        } else {
            let mut clip = toolbar_axis(vertical).clip(true);
            let mut inner = toolbar_axis(vertical);
            if let Some((width, height)) = size {
                if vertical {
                    clip.width = Length::Px(width);
                    clip.height = Length::Px(height * expansion);
                } else {
                    clip.width = Length::Px(width * expansion);
                    clip.height = Length::Px(height);
                }
                inner = inner.width(Length::Px(width)).absolute(Insets {
                    left: Length::Px(
                        if !vertical && options.direction == LayoutDirection::LeftToRight {
                            -width * (1. - expansion)
                        } else {
                            0.
                        },
                    ),
                    top: Length::Px(if vertical {
                        -height * (1. - expansion)
                    } else {
                        0.
                    }),
                    ..Insets::default()
                });
            } else if expansion == 0. {
                clip.height = Length::Px(0.);
            }
            View::new(Node::new(Role::Group, "").styled(clip))
                .children([View::new(Node::new(Role::Group, "").styled(inner)).children([surface])])
        };
        let surface = if options.visibility == ToolbarVisibility::Collapsed || expansion < 1. {
            surface.without_interaction(Some(options.restore_focus_to))
        } else {
            surface
        };
        let surface = (expansion > 0. || options.visibility == ToolbarVisibility::Expanded)
            .then_some(surface);
        layout
            .children(surface.into_iter().chain(fab))
            .restore_focus_in_subtree_on_removal(options.restore_focus_to)
    }

    pub(crate) fn toolbar_with_animated_items<M>(
        &self,
        options: ToolbarOptions<'_>,
        content: ToolbarContent<M>,
        expansion: f32,
        sizes: &[Vec<(f32, f32)>; 2],
    ) -> View<M> {
        let ToolbarContent {
            leading,
            core,
            trailing,
            ..
        } = content;
        let vertical = options.kind == ToolbarKind::FloatingVertical;
        let mut outer = toolbar_axis(vertical).align(Align::Center);
        if !vertical {
            outer.max_width = Length::Percent(1.);
        }
        let layout = View::new(toolbar_direction(
            Node::new(Role::Group, "")
                .id(format!("{}-layout", options.id))
                .styled(outer),
            options.direction,
        ));
        let mut items = Vec::new();
        let mut core = Some(core);
        for (group, views) in [leading, trailing].into_iter().enumerate() {
            let label = if group == 0 { "leading" } else { "trailing" };
            if group == 1 {
                let mut core_style = toolbar_axis(vertical).align(Align::Center).gap(ACTION_GAP);
                if !vertical {
                    core_style.wrap = true;
                    core_style.max_width = Length::Percent(1.);
                }
                items.push(
                    View::new(toolbar_direction(
                        Node::new(Role::Group, "").styled(core_style),
                        options.direction,
                    ))
                    .children(core.take().unwrap_or_default()),
                );
            }
            for (index, item) in views.into_iter().enumerate() {
                if expansion == 0. && options.visibility == ToolbarVisibility::Collapsed {
                    continue;
                }
                let id = format!("{}-motion-{label}-{index}", options.id);
                let size = sizes[group]
                    .get(index)
                    .copied()
                    .filter(|(w, h)| *w > 0. && *h > 0.);
                let mut clip = toolbar_axis(vertical).clip(expansion < 1.);
                let mut inner = toolbar_axis(vertical);
                if expansion < 1. {
                    if let Some((width, height)) = size {
                        if vertical {
                            clip.width = Length::Px(width);
                            clip.height = Length::Px(height * expansion);
                        } else {
                            clip.width = Length::Px(width * expansion);
                            clip.height = Length::Px(height);
                        }
                        inner = inner.width(Length::Px(width)).absolute(Insets {
                            left: Length::Px(
                                if !vertical && options.direction == LayoutDirection::LeftToRight {
                                    -width * (1. - expansion)
                                } else {
                                    0.
                                },
                            ),
                            top: Length::Px(if vertical {
                                -height * (1. - expansion)
                            } else {
                                0.
                            }),
                            ..Insets::default()
                        });
                    } else if expansion == 0. {
                        clip.height = Length::Px(0.);
                    }
                }
                let item =
                    View::new(Node::new(Role::Group, "").styled(clip))
                        .children([View::new(Node::new(Role::Group, "").id(id).styled(inner))
                            .children([item])]);
                items.push(
                    if options.visibility == ToolbarVisibility::Collapsed || expansion < 1. {
                        item.without_interaction(Some(options.restore_focus_to))
                    } else {
                        item
                    },
                );
            }
        }
        let surface = self.toolbar_surface_with_gap(options, items, ACTION_GAP * expansion);
        layout
            .children([surface])
            .restore_focus_in_subtree_on_removal(options.restore_focus_to)
    }

    /// Create a toolbar action with a 48 dp hit target and the matching
    /// Material colors for a plain, toggled or disabled control.
    pub fn toolbar_button<M>(&self, options: ToolbarButtonOptions<'_>, on_press: M) -> View<M> {
        self.toolbar_button_with_display_contrast(options, on_press, DisplayContrast::Normal)
    }

    /// Use the host palette when the host forces system colors. Apply the
    /// same preference to the surrounding toolbar's theme.
    pub fn toolbar_button_with_display_contrast<M>(
        &self,
        options: ToolbarButtonOptions<'_>,
        on_press: M,
        contrast: DisplayContrast,
    ) -> View<M> {
        let (background, ink) = toolbar_button_colors(self, options, contrast);
        let button_px = self.density.scale_height(
            BUTTON_SIZE,
            surface_material_tokens::components::icon_button::MIN_VISUAL_HEIGHT,
        );
        let target_px = self.hit_target_size(button_px, self.density);
        let touch_size = Length::Px(target_px);
        let visual_size = Length::Px(button_px);
        let mut node = Node::new(Role::Button, options.label)
            .id(options.id)
            .disabled(options.disabled)
            .styled(
                Style::row()
                    .width(touch_size)
                    .height(touch_size)
                    .align(Align::Center)
                    .justify(Align::Center)
                    .corners(shape::FULL),
            )
            .focus_color(Color::TRANSPARENT)
            .keyboard_focus_only()
            .press_ripple_to_first_child();
        if let Some(checked) = options.selected {
            node = node.checked(checked);
        }
        let icon = View::new(
            Node::new(Role::Text, "")
                .text(options.icon)
                .text_scaling(TextScaling::Fixed)
                .styled(Style::default().font_size(24.).foreground(ink)),
        );
        let visual = View::new(
            Node::new(Role::Group, "")
                .styled(
                    Style::row()
                        .width(visual_size)
                        .height(visual_size)
                        .align(Align::Center)
                        .justify(Align::Center)
                        .corners(shape::FULL)
                        .background(background)
                        .transition(STATE_CHANGE)
                        .state_layer(if options.disabled {
                            Color::TRANSPARENT
                        } else {
                            ink
                        }),
                )
                .keyboard_focus_only()
                .mouse_hover_only()
                .state_layer_alphas(20, 26, 26),
        )
        .children([icon]);
        let outset = FOCUS_GAP + FOCUS_WIDTH;
        let ring_size = Length::Px(button_px + 2. * outset);
        let focus_ink = match contrast {
            DisplayContrast::Forced(colors) => colors.canvas.foreground,
            _ => self.colors.secondary,
        };
        let focus = View::new(
            Node::new(Role::Group, "")
                .styled(
                    Style::row()
                        .width(ring_size)
                        .height(ring_size)
                        .corners(Corners::all(button_px / 2. + outset))
                        .absolute(Insets {
                            left: Length::Px((target_px - button_px) / 2. - outset),
                            top: Length::Px((target_px - button_px) / 2. - outset),
                            ..Insets::default()
                        }),
                )
                .keyboard_focus_only()
                .focus_outline_from_parent()
                .focus_color(focus_ink)
                .focus_outline_width(FOCUS_WIDTH),
        )
        .without_interaction(None);
        let button = View::new(node).children([visual, focus]);
        if options.disabled {
            button
        } else {
            button
                .on_press(on_press)
                .accessible_activation()
                .focus_on_pointer_release()
                .protect_composition_on_press()
                .suppress_repeated_activation()
                .cursor(CursorStyle::Pointer)
        }
    }

    fn toolbar_surface<M>(&self, options: ToolbarOptions<'_>, items: Vec<View<M>>) -> View<M> {
        self.toolbar_surface_with_gap(options, items, ACTION_GAP)
    }

    fn toolbar_surface_with_gap<M>(
        &self,
        options: ToolbarOptions<'_>,
        items: Vec<View<M>>,
        gap: f32,
    ) -> View<M> {
        let container_size = self.density.scale_height(
            CONTAINER_SIZE,
            surface_material_tokens::components::toolbar::MIN_VISUAL_HEIGHT,
        );
        let vertical = options.kind == ToolbarKind::FloatingVertical;
        let background = toolbar_colors(self, options.palette, false).0;
        let base = toolbar_axis(vertical)
            .align(Align::Center)
            .background(background);
        let (style, children, elevation) = if options.kind == ToolbarKind::Docked {
            let mut docked = base.width(Length::Percent(1.)).corners(shape::NONE);
            docked.min_height = container_size;
            let content = View::new(toolbar_direction(
                Node::new(Role::Group, "").styled(
                    Style::row()
                        .width(Length::Px(0.))
                        .grow(1.)
                        .align(Align::Center)
                        .gap(ACTION_GAP)
                        .wrap(true),
                ),
                options.direction,
            ))
            .children(items);
            let edge = || {
                View::new(
                    Node::new(Role::Group, "").styled(Style::row().width(Length::Px(DOCKED_EDGE))),
                )
            };
            (docked, vec![edge(), content, edge()], Elevation::Level0)
        } else {
            let mut floating = base.padding(FLOATING_PADDING).gap(gap).corners(shape::FULL);
            if vertical {
                floating.min_width = container_size;
            } else {
                floating.min_height = container_size;
                floating.max_width = Length::Percent(1.);
                floating.wrap = true;
            }
            (floating, items, Elevation::Level3)
        };
        View::new(toolbar_direction(
            Node::new(Role::Group, options.name)
                .id(options.id)
                .toolbar_semantics(vertical)
                .shrink_to_fit_width()
                .styled(style)
                .box_shadows(self.elevation(elevation)),
            options.direction,
        ))
        .children(children)
        .roving(if vertical {
            Roving::vertical(false)
        } else {
            Roving::horizontal(false)
        })
        .tab_through_roving_members()
    }
}

fn toolbar_axis(vertical: bool) -> Style {
    if vertical {
        Style::column()
    } else {
        Style::row()
    }
}

fn toolbar_direction(node: Node, direction: LayoutDirection) -> Node {
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

fn toolbar_colors(theme: &Theme, palette: ToolbarPalette, selected: bool) -> (Color, Color) {
    let colors = theme.colors;
    match (palette, selected) {
        (ToolbarPalette::Standard, false) => (colors.surface_container, colors.on_surface_variant),
        (ToolbarPalette::Standard, true) => {
            (colors.secondary_container, colors.on_secondary_container)
        }
        (ToolbarPalette::Vibrant, false) => (colors.primary_container, colors.on_primary_container),
        (ToolbarPalette::Vibrant, true) => (colors.surface_container, colors.on_surface),
    }
}

fn toolbar_button_colors(
    theme: &Theme,
    options: ToolbarButtonOptions<'_>,
    contrast: DisplayContrast,
) -> (Color, Color) {
    if let DisplayContrast::Forced(colors) = contrast {
        let regular = match options.palette {
            ToolbarPalette::Standard => colors.canvas,
            ToolbarPalette::Vibrant => colors.button,
        };
        if options.disabled {
            return (
                regular.background,
                colors.disabled_text.unwrap_or(colors.canvas.foreground),
            );
        }
        let pair = if options.selected == Some(true) {
            colors.selected_item.unwrap_or(colors.highlight)
        } else {
            regular
        };
        return (pair.background, pair.foreground);
    }
    if options.disabled {
        return (
            toolbar_colors(theme, options.palette, false).0,
            crate::fab::disabled_ink(theme.colors.on_surface),
        );
    }
    toolbar_colors(theme, options.palette, options.selected == Some(true))
}
