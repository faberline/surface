//! Material Design 3 Exposed Dropdown Menu (`Select`) anchored via `place_menu`
//! with Outlined/Filled appearance, density `0..-3`, roving `ArrowUp`/`ArrowDown`
//! + `Home`/`End`, 500 ms typeahead, active checkmark, and `Escape` focus restoration.

use std::rc::Rc;

use surface::{
    Align, Color, Corners, Edges, Insets, Length, Node, Rect, Role, Style, TextAlignment,
};
use surface_app::{AnimationFrame, AnimationUpdate, CursorStyle, Key, Modifiers, Roving, View};
use surface_material_tokens::components::select as tok;

use crate::{
    command_menu::{
        make_item_focus_handler, make_item_typeahead_handler, typeahead_state_for,
        OwnedTypeaheadItem, SharedMenuTypeahead,
    },
    menu_layout::{place_menu, MenuAnchor},
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography, Density, Elevation, MaterialSymbol, Theme,
};

const FOCUS_WIDTH: f32 = surface_material_tokens::components::state::FOCUS_RING_WIDTH;
const MENU_PADDING_BLOCK: f32 = surface_material_tokens::components::menu::CONTAINER_PADDING_BLOCK;

type TypeaheadFocusHandler<M> = Rc<dyn Fn(&str) -> M>;

/// Visual container style for [`Theme::select`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectAppearance {
    #[default]
    Outlined,
    Filled,
}

/// One selectable option inside [`Theme::select`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectOption<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}

impl<'a> SelectOption<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            disabled: false,
        }
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Configuration for [`Theme::select`] and [`Theme::select_with_typeahead`].
#[derive(Clone, Copy, Debug)]
pub struct SelectOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub placeholder: Option<&'a str>,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    /// Currently selected option ID.
    pub selected: Option<&'a str>,
    pub open: bool,
    pub disabled: bool,
    pub appearance: SelectAppearance,
    pub width: f32,
    pub direction: LayoutDirection,
    /// Optional per-select density override (`None` inherits `Theme.density`).
    pub density: Option<Density>,
    /// Fallback control to focus if the trigger is removed while the popup is open.
    pub restore_focus_to: Option<&'a str>,
}

impl<'a> SelectOptions<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            placeholder: None,
            supporting_text: None,
            error: None,
            selected: None,
            open: false,
            disabled: false,
            appearance: SelectAppearance::Outlined,
            width: tok::DEFAULT_WIDTH,
            direction: LayoutDirection::LeftToRight,
            density: None,
            restore_focus_to: None,
        }
    }

    pub fn with_placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn with_supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }

    pub fn with_error(mut self, error: &'a str) -> Self {
        self.error = Some(error);
        self
    }

    pub fn with_selected(mut self, selected: Option<&'a str>) -> Self {
        self.selected = selected;
        self
    }

    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_appearance(mut self, appearance: SelectAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn with_direction(mut self, direction: LayoutDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    pub fn with_restore_focus_to(mut self, target_id: &'a str) -> Self {
        self.restore_focus_to = Some(target_id);
        self
    }
}

/// Retained trigger and popup measurement state for one [`Theme::select`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectMeasurement {
    anchor: Option<MenuAnchor>,
    content_height: Option<f32>,
}

impl SelectMeasurement {
    pub fn new() -> Self {
        Self::default()
    }

    /// Supply an explicit anchor rectangle (useful for deterministic layout or tests).
    pub fn with_anchor(mut self, anchor: MenuAnchor) -> Self {
        self.anchor = Some(anchor);
        self
    }

    /// Update the measured trigger bounds and popup height from the current animation frame.
    pub fn advance(&mut self, select_id: &str, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let previous = *self;
        let trigger_id = trigger_node_id(select_id);
        let content_id = popup_content_id(select_id);
        if let Some(layout) = frame.layout {
            self.anchor = MenuAnchor::from_frame(frame, &trigger_id);
            self.content_height = frame
                .dom
                .by_id(&content_id)
                .and_then(|id| layout.nodes.get(id.index()))
                .map(|node| node.bounds.height)
                .filter(|h| h.is_finite() && *h > 0.);
        }
        let changed = previous != *self;
        AnimationUpdate {
            rebuild: changed,
            request_next: changed
                || (frame.layout.is_none() && frame.dom.by_id(&trigger_id).is_some()),
        }
    }

    /// Last measured trigger anchor and viewport.
    pub fn anchor(&self) -> Option<MenuAnchor> {
        self.anchor
    }

    /// Last measured natural popup content height.
    pub fn content_height(&self) -> Option<f32> {
        self.content_height
    }
}

fn trigger_node_id(select_id: &str) -> String {
    format!("{select_id}-trigger")
}

fn popup_node_id(select_id: &str) -> String {
    format!("{select_id}-menu")
}

fn popup_content_id(select_id: &str) -> String {
    format!("{select_id}-menu-content")
}

fn option_node_id(select_id: &str, option_id: &str) -> String {
    format!("{select_id}-option-{option_id}")
}

impl Theme {
    /// Build a Material 3 Exposed Dropdown Menu (`Select`) with Outlined or
    /// Filled appearance, `place_menu` edge-flipping popup, `ArrowUp`/`ArrowDown`
    /// + `Home`/`End` navigation, active checkmark, and `Escape` focus restoration.
    pub fn select<'a, M: Clone + 'static>(
        &self,
        options: SelectOptions<'a>,
        items: impl IntoIterator<Item = SelectOption<'a>>,
        on_toggle: M,
        on_select: impl Fn(&str) -> M,
        on_dismiss: M,
        measurement: &SelectMeasurement,
    ) -> View<M> {
        self.build_select(
            options,
            items,
            on_toggle,
            on_select,
            None,
            on_dismiss,
            measurement,
        )
    }

    /// Build a Material 3 Exposed Dropdown Menu with live 500 ms keyboard
    /// typeahead across enabled options (invoking `on_typeahead_focus` when
    /// typing moves focus to a matching option).
    #[allow(clippy::too_many_arguments)]
    pub fn select_with_typeahead<'a, M: Clone + 'static>(
        &self,
        options: SelectOptions<'a>,
        items: impl IntoIterator<Item = SelectOption<'a>>,
        on_toggle: M,
        on_select: impl Fn(&str) -> M,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        on_dismiss: M,
        measurement: &SelectMeasurement,
    ) -> View<M> {
        self.build_select(
            options,
            items,
            on_toggle,
            on_select,
            Some((Rc::new(on_typeahead_focus), None)),
            on_dismiss,
            measurement,
        )
    }

    /// [`Self::select_with_typeahead`] with a caller-owned 500 ms buffer.
    /// Without it the buffer is kept per select ID.
    #[allow(clippy::too_many_arguments)]
    pub fn select_with_typeahead_state<'a, M: Clone + 'static>(
        &self,
        options: SelectOptions<'a>,
        items: impl IntoIterator<Item = SelectOption<'a>>,
        on_toggle: M,
        on_select: impl Fn(&str) -> M,
        state: &SharedMenuTypeahead,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        on_dismiss: M,
        measurement: &SelectMeasurement,
    ) -> View<M> {
        self.build_select(
            options,
            items,
            on_toggle,
            on_select,
            Some((Rc::new(on_typeahead_focus), Some(Rc::clone(state)))),
            on_dismiss,
            measurement,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build_select<'a, M: Clone + 'static>(
        &self,
        options: SelectOptions<'a>,
        items: impl IntoIterator<Item = SelectOption<'a>>,
        on_toggle: M,
        on_select: impl Fn(&str) -> M,
        typeahead: Option<(TypeaheadFocusHandler<M>, Option<SharedMenuTypeahead>)>,
        on_dismiss: M,
        measurement: &SelectMeasurement,
    ) -> View<M> {
        let (on_typeahead_focus, typeahead_state) = match typeahead {
            Some((on_focus, state)) => (Some(on_focus), state),
            None => (None, None),
        };
        let density = self.effective_density(options.density);
        let face_height = density.scale_height(tok::HEIGHT, tok::MIN_VISUAL_HEIGHT);
        let option_height = density.scale_height(tok::OPTION_HEIGHT, tok::OPTION_MIN_VISUAL_HEIGHT);
        let outer_padding = density.scale_padding(
            MENU_PADDING_BLOCK,
            surface_material_tokens::components::menu::MIN_CONTAINER_PADDING_BLOCK,
        );
        let pad_inline = density.scale_padding(tok::PADDING_INLINE, 12.);
        let width = if options.width.is_finite() && options.width > 0. {
            options.width
        } else {
            tok::DEFAULT_WIDTH
        };
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let text_align = if rtl {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let items: Vec<SelectOption<'a>> = items.into_iter().collect();
        let selected_label = options
            .selected
            .and_then(|sel| items.iter().find(|item| item.id == sel))
            .map(|item| item.label);
        let has_error = options.error.is_some() && !options.disabled;
        let open = options.open && !options.disabled;

        let Color(or, og, ob, _) = self.colors.on_surface;
        let disabled_ink = Color(
            or,
            og,
            ob,
            surface_material_tokens::components::state::DISABLED_CONTENT_ALPHA,
        );
        let disabled_border = Color(
            or,
            og,
            ob,
            surface_material_tokens::components::state::DISABLED_CONTAINER_ALPHA,
        );
        let (bg, border_width, border_color, corners) = match options.appearance {
            SelectAppearance::Outlined => (
                Color::TRANSPARENT,
                if open {
                    tok::BORDER_WIDTH_FOCUSED
                } else {
                    tok::BORDER_WIDTH_REST
                },
                if options.disabled {
                    disabled_border
                } else if has_error {
                    self.colors.error
                } else if open {
                    self.colors.primary
                } else {
                    self.colors.outline
                },
                Corners::all(tok::CORNER_RADIUS),
            ),
            SelectAppearance::Filled => (
                if options.disabled {
                    Color(or, og, ob, 10)
                } else {
                    self.colors.surface_container_highest
                },
                if open { 2. } else { 1. },
                if options.disabled {
                    disabled_border
                } else if has_error {
                    self.colors.error
                } else if open {
                    self.colors.primary
                } else {
                    self.colors.on_surface_variant
                },
                shape::EXTRA_SMALL_TOP,
            ),
        };
        let label_ink = if options.disabled {
            disabled_ink
        } else if has_error {
            self.colors.error
        } else if open {
            self.colors.primary
        } else {
            self.colors.on_surface_variant
        };
        let value_ink = if options.disabled {
            disabled_ink
        } else if selected_label.is_some() {
            self.colors.on_surface
        } else {
            self.colors.on_surface_variant
        };
        let icon_ink = if options.disabled {
            disabled_ink
        } else if has_error {
            self.colors.error
        } else {
            self.colors.on_surface_variant
        };

        let trigger_id = trigger_node_id(options.id);
        let display_text = selected_label.or(options.placeholder).unwrap_or("");
        let accessible_name = if let Some(val) = selected_label {
            format!("{}: {val}", options.label)
        } else {
            options.label.to_owned()
        };

        let mut copy_children = Vec::with_capacity(2);
        copy_children.push(
            View::new(
                Node::new(Role::Text, "")
                    .id(format!("{}-label", options.id))
                    .text(options.label)
                    .text_alignment(text_align)
                    .styled(
                        Style::column()
                            .with_text_style(typography::BODY_SMALL)
                            .foreground(label_ink),
                    ),
            )
            .without_interaction(None),
        );
        if !display_text.is_empty() {
            copy_children.push(
                View::new(
                    Node::new(Role::Text, "")
                        .id(format!("{}-value", options.id))
                        .text(display_text)
                        .text_alignment(text_align)
                        .styled(
                            Style::column()
                                .with_text_style(typography::BODY_LARGE)
                                .foreground(value_ink),
                        ),
                )
                .without_interaction(None),
            );
        }
        let copy = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-copy", options.id))
                .styled(Style::column().grow(1.).justify(Align::Center)),
        )
        .children(copy_children);

        let chevron_symbol = if open {
            MaterialSymbol::ArrowDropUp
        } else {
            MaterialSymbol::ArrowDropDown
        };
        let mut chevron_node = Node::new(Role::Group, "")
            .id(format!("{}-chevron", options.id))
            .styled(
                Style::row()
                    .width(Length::Px(tok::ICON_SIZE))
                    .height(Length::Px(tok::ICON_SIZE))
                    .align(Align::Center)
                    .justify(Align::Center),
            );
        if let Some(contour) = chevron_symbol.icon().contour_dp(tok::ICON_SIZE, icon_ink) {
            chevron_node = chevron_node.fill_contour(contour);
        }
        let chevron = View::new(chevron_node).without_interaction(None);

        let pad_block = density.scale_padding(6., 2.);
        let mut trigger_style = Style::row()
            .width(Length::Px(width))
            .align(Align::Center)
            .gap(8.)
            .padding_edges(Edges::new(pad_inline, pad_block, pad_inline, pad_block))
            .corners(corners)
            .background(bg)
            .border(border_width, border_color)
            .state_layer(if options.disabled {
                Color::TRANSPARENT
            } else {
                self.colors.on_surface
            })
            .transition(STATE_CHANGE);
        trigger_style.min_height = face_height;
        let mut trigger_node = Node::new(Role::Button, accessible_name)
            .id(&trigger_id)
            .disabled(options.disabled)
            .invalid(has_error)
            .focus_color(self.colors.secondary)
            .focus_outline_width(FOCUS_WIDTH)
            .keyboard_focus_only()
            .state_layer_alphas(
                surface_material_tokens::components::state::HOVER_ALPHA,
                surface_material_tokens::components::state::FOCUS_ALPHA,
                surface_material_tokens::components::state::PRESSED_ALPHA,
            )
            .styled(trigger_style)
            .combobox_semantics(options.label, selected_label.map(str::to_owned));
        if rtl {
            trigger_node = trigger_node.reverse_row();
        }
        if !options.disabled {
            trigger_node = trigger_node.press_ripple(None);
        }
        let mut trigger = View::new(trigger_node)
            .children([copy, chevron])
            .menu_keyboard_navigation()
            .press_layer_while_menu_open();
        if !options.disabled {
            let open_toggle = on_toggle.clone();
            trigger = trigger
                .on_press(on_toggle)
                .accessible_activation()
                .suppress_repeated_activation()
                .cursor(CursorStyle::Pointer);
            if !open {
                trigger = trigger.on_key(move |press| {
                    (matches!(press.key, Key::ArrowDown | Key::ArrowUp)
                        && press.modifiers.is_empty()
                        && !press.repeat)
                        .then(|| open_toggle.clone())
                });
            }
        }

        let helper = options.error.or(options.supporting_text).map(|text| {
            let ink = if has_error {
                self.colors.error
            } else if options.disabled {
                disabled_ink
            } else {
                self.colors.on_surface_variant
            };
            View::new(
                Node::new(Role::Text, text)
                    .id(format!("{}-supporting", options.id))
                    .text(text)
                    .text_alignment(text_align)
                    .styled(
                        Style::column()
                            .width(Length::Px(width))
                            .padding(4.)
                            .with_text_style(typography::BODY_SMALL)
                            .foreground(ink),
                    ),
            )
        });

        let scope = View::new(
            Node::new(Role::Group, "")
                .id(options.id)
                .menu_panel_corner_scope()
                .styled(Style::column().width(Length::Px(width))),
        );

        let anchor = measurement.anchor.filter(|_| open);
        let Some(anchor) = anchor else {
            return scope.children(std::iter::once(trigger.menu_expanded(false)).chain(helper));
        };
        let first_enabled = items
            .iter()
            .find(|item| !item.disabled)
            .map(|item| option_node_id(options.id, item.id));
        let last_enabled = items
            .iter()
            .rev()
            .find(|item| !item.disabled)
            .map(|item| option_node_id(options.id, item.id));
        let initial_focus = options
            .selected
            .and_then(|sel| items.iter().find(|item| item.id == sel && !item.disabled))
            .map(|item| option_node_id(options.id, item.id))
            .or_else(|| first_enabled.clone());
        let Some(initial_focus) = initial_focus else {
            return scope.children(std::iter::once(trigger.menu_expanded(false)).chain(helper));
        };

        let natural_height = (2. * outer_padding + items.len() as f32 * option_height)
            .max(measurement.content_height.unwrap_or(0.));
        let Some(layout) = place_menu(anchor, (width, natural_height), options.direction) else {
            return scope.children(std::iter::once(trigger.menu_expanded(false)).chain(helper));
        };

        let typeahead_items: Rc<Vec<OwnedTypeaheadItem>> = Rc::new(
            items
                .iter()
                .map(|item| OwnedTypeaheadItem {
                    id: option_node_id(options.id, item.id),
                    label: item.label.to_owned(),
                    disabled: item.disabled,
                })
                .collect(),
        );
        let typeahead_state =
            typeahead_state_for(&popup_node_id(options.id), typeahead_state.as_ref());

        let option_views = items.into_iter().map(|item| {
            let opt_id = option_node_id(options.id, item.id);
            let is_selected = options.selected == Some(item.id);
            let ink = if item.disabled {
                disabled_ink
            } else if is_selected {
                self.colors.on_secondary_container
            } else {
                self.colors.on_surface
            };
            let bg = if is_selected {
                self.colors.secondary_container
            } else {
                Color::TRANSPARENT
            };
            let mut row_style = Style::row()
                .width(Length::Percent(1.))
                .align(Align::Center)
                .gap(12.)
                .padding(density.scale_padding(12., 8.))
                .background(bg)
                .state_layer(if item.disabled {
                    Color::TRANSPARENT
                } else {
                    self.colors.on_surface
                })
                .transition(STATE_CHANGE);
            row_style.min_height = option_height;
            let mut row_node = Node::new(Role::MenuItem, item.label)
                .id(&opt_id)
                .selected(is_selected)
                .disabled(item.disabled)
                .focus_color(self.colors.secondary)
                .focus_outline_width(FOCUS_WIDTH)
                .focus_outline_radius(12.)
                .option_semantics()
                .keyboard_focus_only()
                .mouse_hover_only()
                .state_layer_alphas(
                    surface_material_tokens::components::state::HOVER_ALPHA,
                    surface_material_tokens::components::state::FOCUS_ALPHA,
                    surface_material_tokens::components::state::PRESSED_ALPHA,
                )
                .styled(row_style);
            if rtl {
                row_node = row_node.reverse_row();
            }
            if !item.disabled {
                row_node = row_node.press_ripple(None);
            }

            let label_view = View::new(
                Node::new(Role::Text, "")
                    .id(format!("{opt_id}-label"))
                    .text(item.label)
                    .text_alignment(text_align)
                    .styled(
                        Style::column()
                            .grow(1.)
                            .with_text_style(typography::BODY_LARGE)
                            .foreground(ink),
                    ),
            )
            .without_interaction(None);

            let check_view = is_selected.then(|| {
                let check_size = surface_material_tokens::components::menu::CHECK_ICON_SIZE;
                let mut check_node = Node::new(Role::Group, "")
                    .id(format!("{opt_id}-check"))
                    .styled(
                        Style::row()
                            .width(Length::Px(check_size))
                            .height(Length::Px(check_size)),
                    );
                if let Some(contour) = MaterialSymbol::Check.icon().contour_dp(check_size, ink) {
                    check_node = check_node.fill_contour(contour);
                }
                View::new(check_node).without_interaction(None)
            });

            let mut row_view = View::new(row_node)
                .children(check_view.into_iter().chain([label_view]))
                .accessibility_scroll_into_view();
            if item.disabled {
                row_view = row_view.focus_disabled_menu_item();
            } else {
                row_view = row_view
                    .on_press(on_select(item.id))
                    .accessible_activation()
                    .suppress_repeated_activation()
                    .cursor(CursorStyle::Pointer);
            }
            if let Some(on_focus) = on_typeahead_focus.as_ref() {
                row_view = row_view.on_key_focus_navigation(make_item_typeahead_handler(
                    Rc::clone(&typeahead_state),
                    Rc::clone(&typeahead_items),
                    opt_id.clone(),
                    Rc::clone(on_focus),
                ));
            } else {
                row_view = row_view.on_key_focus(make_item_focus_handler(
                    Rc::clone(&typeahead_state),
                    Rc::clone(&typeahead_items),
                    opt_id.clone(),
                ));
            }
            row_view
        });

        let spacer = |h: f32| {
            View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(h))))
        };
        let contents = View::new(
            Node::new(Role::Group, "")
                .id(popup_content_id(options.id))
                .styled(Style::column().width(Length::Percent(1.))),
        )
        .children(
            std::iter::once(spacer(outer_padding))
                .chain(option_views)
                .chain(std::iter::once(spacer(outer_padding))),
        );

        let bounds: Rect = layout.bounds;
        let mut panel_style = Style::column()
            .width(Length::Px(bounds.width))
            .height(Length::Px(bounds.height))
            .fixed(Insets {
                left: Length::Px(bounds.x),
                top: Length::Px(bounds.y),
                ..Insets::default()
            })
            .clip(true)
            .background(self.colors.surface_container)
            .corners(shape::EXTRA_SMALL);
        panel_style.z_index = 1001;
        let mut popup = View::new(
            Node::new(Role::Menu, options.label)
                .id(popup_node_id(options.id))
                .listbox_semantics()
                .styled(panel_style)
                .box_shadows(self.elevation(Elevation::Level2)),
        )
        .children([contents])
        .roving(Roving::vertical(false))
        .menu_keyboard_navigation()
        .vertical_touch_scroll()
        .accessibility_scroll_pages();
        if let Some(first) = first_enabled {
            popup = popup.focus_shortcut_within(Key::Home, Modifiers::default(), first);
        }
        if let Some(last) = last_enabled {
            popup = popup.focus_shortcut_within(Key::End, Modifiers::default(), last);
        }

        scope
            .children(
                std::iter::once(trigger.menu_expanded(true))
                    .chain(helper)
                    .chain(std::iter::once(popup)),
            )
            .modal_overlay_descendants(on_dismiss)
            .modal_initial_focus(initial_focus)
            .modal_focus_fallback(options.restore_focus_to.unwrap_or(&trigger_id))
            .dismiss_modal_on_tab()
    }
}
