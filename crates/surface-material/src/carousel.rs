//! Material 3 carousels with controlled scroll and stable item actions.

use std::rc::Rc;

use surface::{Align, Color, Corners, Insets, Length, Node, Rect, Role, Style};
use surface_app::{
    CursorStyle, DisplayContrast, EditKey, FocusNavigation, HorizontalScrollResponse, Key, View,
};

use crate::{
    shape, shape::LayoutDirection, ButtonKind, CarouselInput, CarouselLayout, CarouselSlot,
    CarouselState, Elevation, Theme,
};

const MIN_ACTION_SIZE: f32 = 48.;
const FOCUS_WIDTH: f32 = 3.;
const FOCUS_OUTSET: f32 = FOCUS_WIDTH + 2.;
const PRESS_CORNER_REDUCTION: f32 = 4.;

/// A Material 3 carousel arrangement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselKind {
    #[default]
    MultiBrowse,
    /// Equal-size cards that flow past the viewport edge.
    Uncontained,
    /// Free scroll with each item's aspect ratio clamped to 9:16 through 16:9.
    UncontainedMultiAspectRatio,
    HeroStart,
    HeroCenter,
    /// One edge-to-edge card per page. Use the vertical orientation in portrait.
    FullScreen,
}

impl CarouselKind {
    pub(crate) fn contained(self) -> bool {
        !matches!(self, Self::Uncontained | Self::UncontainedMultiAspectRatio)
    }

    pub(crate) fn single_step(self) -> bool {
        matches!(self, Self::HeroStart | Self::HeroCenter | Self::FullScreen)
    }
}

/// The carousel's scroll axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Viewport and appearance choices. Use the same values for view and layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarouselOptions<'a> {
    /// Stable ID of the clipped viewport and scroll input target.
    pub id: &'a str,
    pub name: &'a str,
    pub kind: CarouselKind,
    pub orientation: CarouselOrientation,
    pub direction: LayoutDirection,
    /// Allocated viewport width and height in logical pixels.
    pub viewport: (f32, f32),
    /// Desired fully visible item size along the scroll axis.
    pub preferred_item_extent: f32,
    pub reduced_motion: bool,
}

/// One carousel action, with caller-owned passive artwork and text.
pub struct CarouselItem<M> {
    pub id: String,
    /// Localized accessible item name, including its position or other context.
    pub label: String,
    /// Width divided by height. Used in the mixed-aspect arrangement.
    pub aspect_ratio: f32,
    pub content: View<M>,
    pub on_activate: M,
    pub disabled: bool,
}

/// Stable IDs and localized labels for optional Hero carousel controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarouselControlOptions<'a> {
    /// Stable ID for the Previous button.
    pub previous_id: &'a str,
    /// Localized visible and accessible name for the Previous button.
    pub previous_label: &'a str,
    /// Stable ID for the Next button.
    pub next_id: &'a str,
    /// Localized visible and accessible name for the Next button.
    pub next_label: &'a str,
}

/// Stable ID and localized accessible name for optional carousel pagination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarouselPaginationOptions<'a> {
    /// Stable ID for the pagination group.
    pub id: &'a str,
    /// Localized name for the pagination group.
    pub label: &'a str,
}

/// Hero controls, horizontal keyboard exits, and host color preference.
pub struct CarouselNavigationOptions<'a, M> {
    pub controls: Option<CarouselControlOptions<'a>>,
    /// Focus this control on Up in a horizontal carousel.
    pub focus_above: Option<FocusNavigation<M>>,
    /// Focus this control on Down in a horizontal carousel.
    pub focus_below: Option<FocusNavigation<M>>,
    pub contrast: DisplayContrast,
}

struct CarouselPresentation<'a, F> {
    controls: Option<CarouselControlOptions<'a>>,
    exit: F,
    contrast: DisplayContrast,
}

impl Theme {
    /// Build optional direct navigation dots for Hero and Full-screen carousels.
    ///
    /// Return this view after the carousel viewport. Each enabled dot goes to
    /// its item without activating that item. The item label names its dot for
    /// assistive technology. Keep the pagination and item IDs stable and
    /// distinct from the viewport and each other.
    pub fn carousel_pagination<M>(
        &self,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: &[CarouselItem<M>],
        options: CarouselPaginationOptions<'_>,
        on_input: impl Fn(CarouselInput) -> M,
    ) -> Option<View<M>> {
        self.carousel_pagination_with_display_contrast(
            layout,
            state,
            items,
            options,
            DisplayContrast::Normal,
            on_input,
        )
    }

    /// Build optional carousel pagination with the host's contrast colors.
    pub fn carousel_pagination_with_display_contrast<M>(
        &self,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: &[CarouselItem<M>],
        options: CarouselPaginationOptions<'_>,
        contrast: DisplayContrast,
        on_input: impl Fn(CarouselInput) -> M,
    ) -> Option<View<M>> {
        if !matches!(
            layout.kind,
            CarouselKind::HeroStart | CarouselKind::HeroCenter | CarouselKind::FullScreen
        ) {
            return None;
        }
        let count = layout.item_count().min(items.len());
        if count < 2 {
            return None;
        }

        let active = state.active_index(layout);
        let row = Style::row()
            .width(Length::Px(layout.viewport().0))
            .wrap(true)
            .align(Align::Center)
            .justify(Align::Center)
            .gap(0.);
        let (active_ink, outline, disabled_ink, layer, focus) = match contrast {
            DisplayContrast::Forced(colors) => (
                colors.highlight.background,
                colors.canvas.foreground,
                colors.disabled_text.unwrap_or(colors.canvas.foreground),
                colors.canvas.foreground,
                colors.canvas.foreground,
            ),
            _ => (
                self.colors.primary,
                self.colors.outline,
                self.disabled,
                self.colors.on_surface,
                self.colors.primary,
            ),
        };

        let dots = items.iter().take(count).enumerate().map(|(index, item)| {
            let selected = active == Some(index);
            let color = if item.disabled {
                disabled_ink
            } else {
                active_ink
            };
            let mut target = View::new(
                Node::new(Role::Button, item.label.clone())
                    .id(format!("{}-dot-{}", options.id, item.id))
                    .disabled(item.disabled)
                    .current_page(selected)
                    .focus_color(focus)
                    .focus_outline_width(FOCUS_WIDTH)
                    .keyboard_focus_only()
                    .styled(
                        Style::row()
                            .width(Length::Px(MIN_ACTION_SIZE))
                            .height(Length::Px(MIN_ACTION_SIZE))
                            .align(Align::Center)
                            .justify(Align::Center)
                            .corners(shape::FULL)
                            .background(Color::TRANSPARENT)
                            .state_layer(layer),
                    ),
            );
            let dot_style = if selected {
                Style::row()
                    .width(Length::Px(10.))
                    .height(Length::Px(10.))
                    .corners(shape::FULL)
                    .background(color)
            } else {
                Style::row()
                    .width(Length::Px(8.))
                    .height(Length::Px(8.))
                    .corners(shape::FULL)
                    .border(2., if item.disabled { color } else { outline })
            };
            let indicator = View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-indicator-{}", options.id, item.id))
                    .styled(dot_style),
            )
            .without_interaction(None);
            target = target.children([indicator]);
            if !item.disabled {
                target = target
                    .on_press(on_input(CarouselInput::GoTo(index)))
                    .suppress_repeated_activation()
                    .accessible_activation()
                    .protect_composition_on_press();
            }
            target
        });

        let mut pagination = Node::new(Role::Group, options.label)
            .id(options.id)
            .styled(row);
        if layout.direction() == LayoutDirection::RightToLeft {
            pagination = pagination.reverse_row();
        }
        Some(View::new(pagination).children(dots))
    }

    /// Build a carousel using its current viewport geometry and state.
    ///
    /// Return the input messages to [CarouselState::apply] and call
    /// [CarouselState::advance] on application frames. Keep the same state
    /// and item IDs across rebuilds. Keyboard navigation reveals the item
    /// without activating it. Use passive item content and a localized
    /// label. In a vertically scrolling page, give horizontal carousels an
    /// external Show All action that goes to the full vertical list.
    ///
    /// [Material 3 carousels](https://m3.material.io/components/carousel/overview)
    pub fn carousel<M>(
        &self,
        options: CarouselOptions<'_>,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: Vec<CarouselItem<M>>,
        on_input: impl Fn(CarouselInput) -> M + 'static,
    ) -> View<M> {
        self.carousel_track(
            options,
            layout,
            state,
            items,
            CarouselPresentation {
                controls: None,
                exit: |_| None,
                contrast: DisplayContrast::Normal,
            },
            on_input,
        )
    }

    fn carousel_track<M>(
        &self,
        options: CarouselOptions<'_>,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: Vec<CarouselItem<M>>,
        presentation: CarouselPresentation<
            '_,
            impl Fn(EditKey) -> Option<FocusNavigation<M>> + 'static,
        >,
        on_input: impl Fn(CarouselInput) -> M + 'static,
    ) -> View<M> {
        let (width, height) = layout.viewport();
        let viewport = Style::column()
            .width(Length::Px(width))
            .height(Length::Px(height))
            .clip(true);
        let view = View::new(
            Node::new(Role::Group, options.name)
                .id(options.id)
                .styled(viewport),
        );
        let slots = layout.slots_for_view(state.offset());
        let keys: Rc<Vec<_>> = Rc::new(
            items
                .iter()
                .take(layout.item_count())
                .map(|item| (!item.disabled).then(|| item.id.clone()))
                .collect(),
        );
        let landing = state
            .active_index(layout)
            .into_iter()
            .chain(0..keys.len())
            .find_map(|index| {
                slots
                    .get(index)
                    .filter(|(_, interactive)| *interactive)
                    .and_then(|_| keys.get(index)?.as_deref())
            });
        let callback = Rc::new(on_input);
        let on_key = callback.clone();
        let orientation = layout.orientation;
        let sign = layout.physical_sign();
        let page = layout.page_size();
        let exit = Rc::new(presentation.exit);
        let children =
            items
                .into_iter()
                .zip(slots)
                .enumerate()
                .map(|(index, (item, (slot, interactive)))| {
                    let card = self.carousel_item(
                        item,
                        slot,
                        layout.kind,
                        options.reduced_motion,
                        presentation.contrast,
                    );
                    if interactive {
                        let callback = on_key.clone();
                        let keys = keys.clone();
                        let tab_callback = callback.clone();
                        let tab_keys = keys.clone();
                        let exit = exit.clone();
                        card.on_key_focus_navigation(move |press| {
                            let modifiers = press.modifiers;
                            if press.key != Key::Tab
                                || modifiers.alt
                                || modifiers.meta
                                || modifiers.control
                            {
                                return None;
                            }
                            let target = if modifiers.shift {
                                (0..index).rev().find(|&i| tab_keys[i].is_some())
                            } else {
                                (index + 1..tab_keys.len()).find(|&i| tab_keys[i].is_some())
                            }?;
                            Some(FocusNavigation {
                                target: tab_keys[target].as_ref()?.clone(),
                                message: tab_callback(CarouselInput::Focus(target)),
                            })
                        })
                        .on_focus_navigation(move |key| {
                            if orientation == CarouselOrientation::Horizontal
                                && matches!(key, EditKey::Up | EditKey::Down)
                            {
                                return exit(key);
                            }
                            let target =
                                navigation_target(key, index, &keys, orientation, sign, page)?;
                            Some(FocusNavigation {
                                target: keys[target].as_ref()?.clone(),
                                message: callback(CarouselInput::Focus(target)),
                            })
                        })
                    } else {
                        card.without_interaction(landing)
                    }
                });
        let view = view.children(children);
        if layout.item_count() < 2 {
            return view;
        }
        match layout.orientation {
            CarouselOrientation::Horizontal => {
                let wheel = callback.clone();
                let shifted_wheel = callback.clone();
                view.on_horizontal_drag(state.horizontal_session(), move |drag| {
                    callback(CarouselInput::HorizontalDrag(drag))
                })
                .on_scroll_input(move |input| {
                    let m = input.modifiers;
                    (m.shift
                        && !m.control
                        && !m.alt
                        && !m.meta
                        && input.delta.0 == 0.
                        && input.delta.1 != 0.)
                        .then(|| shifted_wheel(CarouselInput::Wheel(input.delta.1)))
                })
                .on_horizontal_scroll(move |scroll, _focus| {
                    Some(HorizontalScrollResponse {
                        offset: None,
                        message: wheel(CarouselInput::Wheel(scroll.delta)),
                    })
                })
            }
            CarouselOrientation::Vertical => {
                let wheel = callback.clone();
                let offset = layout.clamp(state.offset());
                let end = layout.max_offset();
                view.on_vertical_drag(state.vertical_session(), move |drag| {
                    callback(CarouselInput::VerticalDrag(drag))
                })
                .on_scroll_input(move |input| {
                    let delta = input.delta.1;
                    ((delta > 0. && offset < end) || (delta < 0. && offset > 0.))
                        .then(|| wheel(CarouselInput::Wheel(delta)))
                })
            }
        }
    }

    /// Build a Hero carousel with optional previous and next buttons.
    ///
    /// The named buttons sit below the carousel viewport. Their order mirrors
    /// in horizontal RTL; vertical carousels keep previous above next. They
    /// stay visible and use caller-owned localized labels. Disabled items are
    /// skipped. Keep the IDs stable and distinct from item and viewport IDs.
    /// Focus moves to the other button if the activated button becomes
    /// disabled at an endpoint. Other carousel kinds use `carousel` unchanged.
    ///
    /// [Material 3 desktop carousel guidance](https://m3.material.io/foundations/desktop/components)
    pub fn carousel_with_controls<M>(
        &self,
        options: CarouselOptions<'_>,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: Vec<CarouselItem<M>>,
        controls: CarouselControlOptions<'_>,
        on_input: impl Fn(CarouselInput) -> M + 'static,
    ) -> View<M> {
        self.carousel_presented(
            options,
            layout,
            state,
            items,
            CarouselPresentation {
                controls: Some(controls),
                exit: |_| None,
                contrast: DisplayContrast::Normal,
            },
            on_input,
        )
    }

    /// Build a carousel with optional Hero buttons and keyboard exits.
    /// Tab and Shift+Tab visit enabled items in reading order.
    pub fn carousel_with_navigation<M: Clone + 'static>(
        &self,
        options: CarouselOptions<'_>,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: Vec<CarouselItem<M>>,
        navigation: CarouselNavigationOptions<'_, M>,
        on_input: impl Fn(CarouselInput) -> M + 'static,
    ) -> View<M> {
        self.carousel_presented(
            options,
            layout,
            state,
            items,
            CarouselPresentation {
                controls: navigation.controls,
                exit: move |key| match key {
                    EditKey::Up => navigation.focus_above.clone(),
                    EditKey::Down => navigation.focus_below.clone(),
                    _ => None,
                },
                contrast: navigation.contrast,
            },
            on_input,
        )
    }

    fn carousel_presented<M>(
        &self,
        options: CarouselOptions<'_>,
        layout: &CarouselLayout,
        state: &CarouselState,
        items: Vec<CarouselItem<M>>,
        presentation: CarouselPresentation<
            '_,
            impl Fn(EditKey) -> Option<FocusNavigation<M>> + 'static,
        >,
        on_input: impl Fn(CarouselInput) -> M + 'static,
    ) -> View<M> {
        let Some(controls) = presentation.controls.filter(|_| {
            matches!(
                layout.kind,
                CarouselKind::HeroStart | CarouselKind::HeroCenter
            )
        }) else {
            return self.carousel_track(options, layout, state, items, presentation, on_input);
        };
        let count = layout.item_count();
        let mut enabled = items
            .iter()
            .take(count)
            .enumerate()
            .filter_map(|(index, item)| (!item.disabled).then_some(index));
        let current = state.target_index(layout).unwrap_or(0);
        let previous = enabled.clone().rfind(|index| *index < current);
        let next = enabled.find(|index| *index > current);
        let callback = Rc::new(on_input);
        let track_callback = callback.clone();
        let track = CarouselOptions {
            name: "",
            ..options
        };
        let carousel =
            self.carousel_track(track, layout, state, items, presentation, move |input| {
                track_callback(input)
            });
        let previous_message = previous.map(|index| callback(CarouselInput::GoTo(index)));
        let next_message = next.map(|index| callback(CarouselInput::GoTo(index)));

        let previous_button = self
            .button_with_optional(
                controls.previous_id,
                controls.previous_label,
                ButtonKind::Outlined,
                previous.is_none(),
                previous_message,
            )
            .restore_focus_on_removal(controls.next_id)
            .accessible_activation()
            .protect_composition_on_press();
        let next_button = self
            .button_with_optional(
                controls.next_id,
                controls.next_label,
                ButtonKind::Outlined,
                next.is_none(),
                next_message,
            )
            .restore_focus_on_removal(controls.previous_id)
            .accessible_activation()
            .protect_composition_on_press();
        let children = if layout.physical_sign() < 0. {
            [next_button, previous_button]
        } else {
            [previous_button, next_button]
        };
        let (width, _) = layout.viewport();
        let direction = if layout.orientation == CarouselOrientation::Horizontal {
            Style::row().wrap(true)
        } else {
            Style::column().align(Align::Start)
        };
        let controls_view = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-navigation", options.id))
                .styled(direction.width(Length::Px(width)).padding(6.).gap(8.)),
        )
        .children(children);
        View::new(
            Node::new(Role::Group, options.name)
                .id(format!("{}-with-controls", options.id))
                .styled(Style::column().width(Length::Px(width))),
        )
        .children([carousel, controls_view])
    }

    fn carousel_item<M>(
        &self,
        item: CarouselItem<M>,
        slot: CarouselSlot,
        kind: CarouselKind,
        reduced_motion: bool,
        contrast: DisplayContrast,
    ) -> View<M> {
        let visible = slot.bounds.width > 0. && slot.bounds.height > 0.;
        let bounds = if visible {
            slot.bounds
        } else {
            Rect::default()
        };
        let rounded = kind != CarouselKind::FullScreen;
        let radius = if rounded {
            shape::EXTRA_LARGE.top_left
        } else {
            0.
        };
        let contour_style = |rect| rect_style(rect).corners(Corners::all(radius));
        let mut action = Node::new(Role::Button, item.label)
            .id(item.id)
            .disabled(item.disabled)
            .styled(contour_style(bounds))
            .focus_color(Color::TRANSPARENT)
            .keyboard_focus_only();
        if visible && !item.disabled {
            action = action.press_ripple_to_first_child();
        }
        let card = View::new(action);
        let card = if visible {
            // Fixed-size artwork keeps its contour through the viewport edge.
            let contour = if kind.contained() && !reduced_motion {
                bounds
            } else {
                slot.artwork
            };
            let frame = Rect::new(
                contour.x - bounds.x,
                contour.y - bounds.y,
                contour.width,
                contour.height,
            );
            let artwork = Rect::new(
                slot.artwork.x - contour.x,
                slot.artwork.y - contour.y,
                slot.artwork.width,
                slot.artwork.height,
            );
            let (surface, layer, focus, contrast_edge) = match contrast {
                DisplayContrast::Forced(colors) => (
                    colors.canvas.background,
                    colors.canvas.foreground,
                    colors.canvas.foreground,
                    Some(if item.disabled {
                        colors.disabled_text.unwrap_or(colors.canvas.foreground)
                    } else {
                        colors.canvas.foreground
                    }),
                ),
                _ => (
                    self.colors.surface,
                    self.colors.on_surface,
                    self.colors.secondary,
                    None,
                ),
            };
            let morph = |node: Node, outset: f32| {
                if rounded && !reduced_motion && !item.disabled {
                    node.interaction_corners(
                        None,
                        Some(Corners::all(radius - PRESS_CORNER_REDUCTION + outset)),
                        None,
                    )
                    .interaction_corners_from_parent()
                } else {
                    node
                }
            };
            let mut face = morph(
                Node::new(Role::Group, "").styled(contour_style(frame).background(surface)),
                0.,
            );
            if !item.disabled && contrast_edge.is_none() {
                face = face
                    .interaction_box_shadows(Some(self.elevation(Elevation::Level1)), None, None)
                    .interaction_box_shadows_from_parent();
            }
            let face = View::new(face).without_interaction(None);
            let art = View::new(
                Node::new(Role::Group, "").styled(rect_style(artwork).align(Align::Stretch)),
            )
            .children([item.content])
            .without_interaction(None);
            let mut mask = morph(
                Node::new(Role::Group, "").styled(contour_style(frame).clip(true)),
                0.,
            );
            if rounded {
                mask = mask.clip_descendants_to_presented_corners();
            }
            let mask = View::new(mask).children([art]).without_interaction(None);
            let mut feedback_style = contour_style(frame).state_layer(layer);
            feedback_style.z_index = 1;
            if item.disabled {
                // Leave 38% of the original artwork over the resting surface.
                let Color(r, g, b, _) = surface;
                feedback_style = feedback_style.background(Color(r, g, b, 158));
            }
            if let Some(edge) = contrast_edge {
                feedback_style = feedback_style.border(1., edge);
            }
            let feedback = morph(
                Node::new(Role::Group, "")
                    .disabled(item.disabled)
                    .styled(feedback_style),
                0.,
            )
            .state_layer_alphas(20, 26, 26)
            .keyboard_focus_only();
            let feedback = View::new(feedback).without_interaction(None);
            let ring = (!item.disabled).then(|| {
                // Full-screen artwork meets the viewport edges. Draw its
                // indicator inside those edges to keep the stroke visible.
                let outset = if rounded { FOCUS_OUTSET } else { -2. };
                let outline = Rect::new(
                    frame.x - outset,
                    frame.y - outset,
                    (frame.width + 2. * outset).max(0.),
                    (frame.height + 2. * outset).max(0.),
                );
                let mut style =
                    rect_style(outline).corners(Corners::all((radius + outset).max(0.)));
                style.z_index = 2;
                let ring = morph(Node::new(Role::Group, "").styled(style), outset)
                    .focus_outline_from_parent()
                    .focus_color(focus)
                    .focus_outline_width(FOCUS_WIDTH)
                    .keyboard_focus_only();
                View::new(ring).without_interaction(None)
            });
            card.children([feedback, face, mask].into_iter().chain(ring))
        } else {
            card
        };
        if item.disabled {
            card
        } else {
            card.on_press(item.on_activate)
                .suppress_repeated_activation()
                .accessible_activation()
                .protect_composition_on_press()
                .cursor(CursorStyle::Pointer)
        }
    }
}

fn rect_style(rect: Rect) -> Style {
    Style::column()
        .width(Length::Px(rect.width))
        .height(Length::Px(rect.height))
        .absolute(Insets {
            left: Length::Px(rect.x),
            top: Length::Px(rect.y),
            ..Insets::default()
        })
}

fn navigation_target(
    key: EditKey,
    index: usize,
    keys: &[Option<String>],
    orientation: CarouselOrientation,
    sign: f32,
    page: usize,
) -> Option<usize> {
    let last = keys.len().checked_sub(1)?;
    let forward = match (key, orientation) {
        (EditKey::Right, CarouselOrientation::Horizontal) => sign > 0.,
        (EditKey::Left, CarouselOrientation::Horizontal) => sign < 0.,
        (EditKey::Down, CarouselOrientation::Vertical) | (EditKey::PageDown, _) => true,
        (EditKey::Up, CarouselOrientation::Vertical) | (EditKey::PageUp, _) => false,
        (EditKey::Home, _) => return keys.iter().position(Option::is_some),
        (EditKey::End, _) => return keys.iter().rposition(Option::is_some),
        _ => return None,
    };
    let step = if matches!(key, EditKey::PageDown | EditKey::PageUp) {
        page
    } else {
        1
    };
    let proposed = if forward {
        index.saturating_add(step).min(last)
    } else {
        index.saturating_sub(step)
    };
    if forward {
        (proposed..=last)
            .find(|&index| keys[index].is_some())
            .or_else(|| {
                (index + 1..proposed)
                    .rev()
                    .find(|&index| keys[index].is_some())
            })
    } else {
        (0..=proposed)
            .rev()
            .find(|&index| keys[index].is_some())
            .or_else(|| (proposed + 1..index).find(|&index| keys[index].is_some()))
    }
}
