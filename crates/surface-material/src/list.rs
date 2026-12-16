//! Material 3 Baseline and Expressive lists.

mod expansion;
mod media;
mod multi_action;
mod reorder;
pub use expansion::{ExpandableListOptions, ExpandableListRow, ListExpansionMotion};
pub use media::{ListMedia, ListMediaKind, MediaListItem, MediaListMode, MediaListOptions};
pub use multi_action::{ListSupplementaryAction, MultiActionListItem, MultiActionListOptions};
pub use reorder::{
    ListReorderEntry, ListReorderInput, ListReorderRequest, ListReorderState, ReorderableListItem,
    ReorderableListOptions,
};

use surface::{
    Align, Color, Corners, FillContour, FontFamily, Insets, Length, MeasuredGroupLayout, Node,
    Rect, Role, Style, TextAlignment, TextMeasurer,
};
use surface_app::{DisplayContrast, Roving, SystemContrastColors, View};

use crate::{
    date_picker::{button, disabled_ink, text_node},
    motion,
    shape::{self, LayoutDirection},
    typography, DividerKind, DividerLayout, Theme, VectorIcon,
};

const SLOT_GAP: f32 = 12.;
const ROW_PADDING: f32 = 10.;
const EDGE_INSET: f32 = 16.;
const BASELINE_END_INSET: f32 = 24.;
const SEGMENT_GAP: f32 = 2.;
const FOCUS_WIDTH: f32 = 3.;
const BASELINE_FOCUS_RADIUS: f32 = 16.;
const CHECKBOX_SIZE: f32 = 18.;
const TAG_SIDE_PADDING: f32 = 8.;
const TAG_VERTICAL_PADDING: f32 = 2.;

/// The visual treatment of the list and its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListStyle {
    /// Baseline standard rows with square resting corners.
    Baseline,
    /// Expressive standard rows with no gap between rows.
    Standard,
    /// Expressive segmented rows with rounded group ends and a gap.
    Segmented,
}

/// The interaction shared by the whole list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListMode<'a> {
    /// Readable content with no row actions or keyboard stops.
    Passive,
    /// Each enabled row performs one command.
    Action,
    /// Each enabled row can select its ID. The caller supplies the selection.
    SingleSelect { selected_id: Option<&'a str> },
}

/// The minimum row size. Text can grow beyond this size when it wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListLines {
    One,
    Two,
    Three,
}

impl ListLines {
    fn min_height(self, density: crate::Density) -> f32 {
        use surface_material_tokens::components::list as tok;
        match self {
            Self::One => {
                density.scale_height(tok::ONE_LINE_HEIGHT, tok::ONE_LINE_MIN_VISUAL_HEIGHT)
            }
            Self::Two => {
                density.scale_height(tok::TWO_LINE_HEIGHT, tok::TWO_LINE_MIN_VISUAL_HEIGHT)
            }
            Self::Three => {
                density.scale_height(tok::THREE_LINE_HEIGHT, tok::THREE_LINE_MIN_VISUAL_HEIGHT)
            }
        }
    }
}

/// Stable identity, accessible name, and presentation for a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListOptions<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub style: ListStyle,
    pub mode: ListMode<'a>,
    pub direction: LayoutDirection,
}

/// Stable identity and caller-owned selection for a list of checkboxes.
#[derive(Clone, Copy)]
pub struct MultiSelectListOptions<'a> {
    pub id: &'a str,
    /// Name the items people can choose. Use a localized label.
    pub name: &'a str,
    pub style: ListStyle,
    pub direction: LayoutDirection,
    /// Report whether each stable row ID is checked.
    pub is_selected: &'a dyn Fn(&str) -> bool,
}

/// One row with one headline, optional details and a single available action.
pub struct ListItem<'a, M> {
    /// Stable ID of the row or its interactive control. Reserve the generated
    /// `-item`, `-overline`, `-headline`, `-supporting`, `-leading`, `-trailing`
    /// and `-mark` suffixes of this ID for the component's descendants.
    pub id: &'a str,
    /// The visible headline also names an interactive row.
    pub headline: &'a str,
    pub overline: Option<&'a str>,
    /// Additional visible text. It describes an enabled interactive row.
    pub supporting: Option<&'a str>,
    /// A decorative icon sized and colored by the list.
    pub leading: Option<&'a VectorIcon>,
    /// A short visual label at the end of the row. Supply essential
    /// information in the headline or supporting text.
    pub trailing: Option<&'a str>,
    pub lines: ListLines,
    pub disabled: bool,
    /// The command or selection message. An interactive row with no message
    /// is disabled. Passive rows ignore this value.
    pub on_activate: Option<M>,
}

/// Passive trailing content for a Material list row.
///
/// Neither variant adds a separate action or keyboard focus stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListTrailing<'a> {
    /// Plain trailing text, matching [`ListItem::trailing`].
    Text(&'a str),
    /// Short passive text on a tonal container. Blank text adds no node and no space.
    Tag(&'a str),
    /// Passive status badge, matching [`Theme::badge`].
    Badge {
        accessible_name: &'a str,
        label: Option<&'a str>,
    },
}

/// A list row with optional rich passive trailing content (plain text, tag, or badge).
pub struct RichListItem<'a, M> {
    row: ListItem<'a, M>,
    trailing: Option<ListTrailing<'a>>,
}

impl<'a, M> RichListItem<'a, M> {
    /// Wrap a standard list item without changing its default presentation.
    pub fn new(row: ListItem<'a, M>) -> Self {
        Self {
            row,
            trailing: None,
        }
    }

    /// Replace the row's trailing text with a passive text label, tonal tag, or badge.
    pub fn with_trailing(mut self, trailing: ListTrailing<'a>) -> Self {
        self.trailing = Some(trailing);
        self
    }

    /// Borrow the underlying list item.
    pub fn row(&self) -> &ListItem<'a, M> {
        &self.row
    }

    /// Inspect the configured rich trailing content, if any.
    pub fn trailing(&self) -> Option<ListTrailing<'a>> {
        self.trailing
    }
}

impl<'a, M> From<ListItem<'a, M>> for RichListItem<'a, M> {
    fn from(row: ListItem<'a, M>) -> Self {
        Self::new(row)
    }
}

#[derive(Clone, Copy)]
enum ListInteraction<'a> {
    Passive,
    Action,
    SingleSelect(Option<&'a str>),
    MultiSelect(&'a dyn Fn(&str) -> bool),
}

impl ListInteraction<'_> {
    fn row_role(self) -> Role {
        match self {
            Self::Passive => Role::ListItem,
            Self::Action => Role::Button,
            Self::SingleSelect(_) => Role::Radio,
            Self::MultiSelect(_) => Role::Checkbox,
        }
    }

    fn checked(self, id: &str) -> Option<bool> {
        match self {
            Self::SingleSelect(id_selected) => Some(id_selected == Some(id)),
            Self::MultiSelect(is_selected) => Some(is_selected(id)),
            Self::Passive | Self::Action => None,
        }
    }

    fn web_selection(self, node: Node) -> Node {
        match self {
            Self::SingleSelect(_) => node.web_listbox_semantics(),
            Self::MultiSelect(_) => node.web_multiselect_listbox_semantics(),
            Self::Passive | Self::Action => node,
        }
    }
}

#[derive(Clone, Copy)]
struct ListPresentation<'a> {
    style: ListStyle,
    direction: LayoutDirection,
    interaction: ListInteraction<'a>,
    disabled_foreground: Option<Color>,
}

impl<'a> ListPresentation<'a> {
    fn regular(options: &ListOptions<'a>, disabled_foreground: Option<Color>) -> Self {
        let interaction = match options.mode {
            ListMode::Passive => ListInteraction::Passive,
            ListMode::Action => ListInteraction::Action,
            ListMode::SingleSelect { selected_id } => ListInteraction::SingleSelect(selected_id),
        };
        Self {
            style: options.style,
            direction: options.direction,
            interaction,
            disabled_foreground,
        }
    }
}

#[derive(Clone, Copy)]
enum RowPlacement {
    Regular { first: bool, last: bool },
    ExpansionHeader { body_visible: bool },
    ExpansionChild { last: bool, indent: f32 },
}

impl Theme {
    /// Build a list that fills the available width and fits its row heights.
    ///
    /// Place it inside a clipped scroller when it needs to scroll. In an
    /// interactive list, Tab enters or leaves the group, and the arrow keys
    /// move focus without running the action. Enter or Space activates the
    /// focused row. Keep each row ID stable across changes to order or selection.
    ///
    /// [Material 3 lists](https://m3.material.io/components/lists/overview)
    pub fn list<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
    ) -> View<M> {
        self.list_with_dividers(options, items, |_| None)
    }

    /// Build a list whose disabled rows use the host GrayText color when supplied.
    /// Use the theme for the same display contrast for the other list colors.
    /// Labels follow the reading direction in the options.
    pub fn list_with_display_contrast<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        contrast: DisplayContrast,
    ) -> View<M> {
        let presentation = ListPresentation::regular(&options, list_disabled_foreground(contrast));
        self.list_with(options.id, options.name, presentation, items, |_| None)
    }

    /// Build a list using the host's resolved system color pairs.
    pub fn list_with_system_colors<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.list_with_colors(
            options.id,
            options.name,
            ListPresentation::regular(&options, None),
            items,
            |_| None,
            Some(colors),
        )
    }

    /// Build a multi-select list using the host's resolved system color pairs.
    pub fn multi_select_list_with_system_colors<'a, M>(
        &self,
        options: MultiSelectListOptions<'_>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        let presentation = ListPresentation {
            style: options.style,
            direction: options.direction,
            interaction: ListInteraction::MultiSelect(options.is_selected),
            disabled_foreground: None,
        };
        self.list_with_colors(
            options.id,
            options.name,
            presentation,
            items,
            |_| None,
            Some(colors),
        )
    }

    /// Build one list with optional decorative dividers between its rows.
    /// Return a stable divider ID and layout for each row that needs a
    /// divider below it. The final row has no divider. Dividers follow the
    /// list direction and do not change its keyboard or accessibility order.
    pub fn list_with_dividers<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        divider_after: impl FnMut(&str) -> Option<(&'a str, DividerKind)>,
    ) -> View<M> {
        self.list_with(
            options.id,
            options.name,
            ListPresentation::regular(&options, None),
            items,
            divider_after,
        )
    }

    /// Build a multi-select list with one checkbox action per row.
    ///
    /// Give each enabled item an `on_activate` message with its ID and
    /// desired checked state. The caller updates its selection and supplies
    /// the result through `is_selected` on the next build. Arrow keys move
    /// focus. Enter, Space or a press switches only the focused or pressed row.
    /// Web exposes options in a multi-select listbox. Native exposes checkboxes.
    pub fn multi_select_list<'a, M>(
        &self,
        options: MultiSelectListOptions<'_>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
    ) -> View<M> {
        self.list_with(
            options.id,
            options.name,
            ListPresentation {
                style: options.style,
                direction: options.direction,
                interaction: ListInteraction::MultiSelect(options.is_selected),
                disabled_foreground: None,
            },
            items,
            |_| None,
        )
    }

    /// Build a list whose rows can show a passive trailing tag or badge.
    pub fn rich_list<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
    ) -> View<M> {
        self.rich_list_with_dividers(options, items, |_| None)
    }

    /// Build a rich list whose disabled rows use the host GrayText color when supplied.
    pub fn rich_list_with_display_contrast<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
        contrast: DisplayContrast,
    ) -> View<M> {
        let presentation = ListPresentation::regular(&options, list_disabled_foreground(contrast));
        self.list_with_colors_rich(
            options.id,
            options.name,
            presentation,
            items,
            |_| None,
            |_| None,
            None,
        )
    }

    /// Build a rich list using the host's resolved system color pairs.
    pub fn rich_list_with_system_colors<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.list_with_colors_rich(
            options.id,
            options.name,
            ListPresentation::regular(&options, None),
            items,
            |_| None,
            |_| None,
            Some(colors),
        )
    }

    /// Build a rich list with optional decorative dividers between rows.
    pub fn rich_list_with_dividers<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
        divider_after: impl FnMut(&str) -> Option<(&'a str, DividerKind)>,
    ) -> View<M> {
        self.list_with_colors_rich(
            options.id,
            options.name,
            ListPresentation::regular(&options, None),
            items,
            divider_after,
            |_| None,
            None,
        )
    }

    /// Build a multi-select list whose rows can show a passive trailing tag or badge.
    pub fn multi_select_rich_list<'a, M>(
        &self,
        options: MultiSelectListOptions<'_>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
    ) -> View<M> {
        self.list_with_colors_rich(
            options.id,
            options.name,
            ListPresentation {
                style: options.style,
                direction: options.direction,
                interaction: ListInteraction::MultiSelect(options.is_selected),
                disabled_foreground: None,
            },
            items,
            |_| None,
            |_| None,
            None,
        )
    }

    /// Build a multi-select rich list using the host's resolved system color pairs.
    pub fn multi_select_rich_list_with_system_colors<'a, M>(
        &self,
        options: MultiSelectListOptions<'_>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.list_with_colors_rich(
            options.id,
            options.name,
            ListPresentation {
                style: options.style,
                direction: options.direction,
                interaction: ListInteraction::MultiSelect(options.is_selected),
                disabled_foreground: None,
            },
            items,
            |_| None,
            |_| None,
            Some(colors),
        )
    }

    /// Build a list where individual row headlines can use a custom [`FontFamily`].
    ///
    /// Overlines, supporting text, trailing labels, and rows returning `None` keep
    /// [`FontFamily::Default`].
    pub fn list_with_headline_fonts<'a, M>(
        &self,
        options: ListOptions<'a>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        headline_font: impl FnMut(&str) -> Option<FontFamily>,
    ) -> View<M> {
        self.list_with_colors_rich(
            options.id,
            options.name,
            ListPresentation::regular(&options, None),
            items.into_iter().map(RichListItem::from),
            |_| None,
            headline_font,
            None,
        )
    }

    /// Build a multi-select list where individual row headlines can use a custom [`FontFamily`].
    pub fn multi_select_list_with_headline_fonts<'a, M>(
        &self,
        options: MultiSelectListOptions<'_>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        headline_font: impl FnMut(&str) -> Option<FontFamily>,
    ) -> View<M> {
        self.list_with_colors_rich(
            options.id,
            options.name,
            ListPresentation {
                style: options.style,
                direction: options.direction,
                interaction: ListInteraction::MultiSelect(options.is_selected),
                disabled_foreground: None,
            },
            items.into_iter().map(RichListItem::from),
            |_| None,
            headline_font,
            None,
        )
    }

    fn list_with<'a, M>(
        &self,
        id: &str,
        name: &str,
        options: ListPresentation<'_>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        divider_after: impl FnMut(&str) -> Option<(&'a str, DividerKind)>,
    ) -> View<M> {
        self.list_with_colors(id, name, options, items, divider_after, None)
    }

    fn list_with_colors<'a, M>(
        &self,
        id: &str,
        name: &str,
        options: ListPresentation<'_>,
        items: impl IntoIterator<Item = ListItem<'a, M>>,
        divider_after: impl FnMut(&str) -> Option<(&'a str, DividerKind)>,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        self.list_with_colors_rich(
            id,
            name,
            options,
            items.into_iter().map(RichListItem::from),
            divider_after,
            |_| None,
            colors,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn list_with_colors_rich<'a, M>(
        &self,
        id: &str,
        name: &str,
        options: ListPresentation<'_>,
        items: impl IntoIterator<Item = RichListItem<'a, M>>,
        mut divider_after: impl FnMut(&str) -> Option<(&'a str, DividerKind)>,
        mut headline_font: impl FnMut(&str) -> Option<FontFamily>,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let items: Vec<_> = items.into_iter().collect();
        let last = items.len().saturating_sub(1);
        let rows = items.into_iter().enumerate().flat_map(|(index, item)| {
            let divider = if index < last {
                divider_after(item.row.id).map(|(id, kind)| {
                    self.decorative_divider(
                        id,
                        DividerLayout::Horizontal {
                            kind,
                            direction: options.direction,
                        },
                    )
                })
            } else {
                None
            };
            let id = item.row.id;
            let font = headline_font(id);
            let row = self.list_row_control_rich(
                options,
                item.row,
                item.trailing,
                RowPlacement::Regular {
                    first: index == 0,
                    last: index == last,
                },
                None,
                None,
                colors,
                font,
            );
            let row = if options.interaction.row_role() == Role::Button {
                action_item(id, row)
            } else {
                row
            };
            std::iter::once(row).chain(divider)
        });
        self.list_container(id, name, options, Length::Percent(1.), rows)
    }

    fn list_container<M>(
        &self,
        id: &str,
        name: &str,
        options: ListPresentation<'_>,
        width: Length,
        rows: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        let role = match options.interaction {
            ListInteraction::Passive | ListInteraction::Action => Role::List,
            ListInteraction::SingleSelect(_) => Role::RadioGroup,
            ListInteraction::MultiSelect(_) => Role::Group,
        };
        let style = Style::column().width(width).gap(list_gap(options.style));
        let node = options
            .interaction
            .web_selection(Node::new(role, name).id(id).styled(style));
        let view = View::new(node).children(rows);
        if matches!(options.interaction, ListInteraction::Passive) {
            view
        } else {
            view.roving_retained(Roving::vertical(false))
                .with_all_roving_arrows()
        }
    }

    fn list_row<M>(
        &self,
        options: ListPresentation<'_>,
        item: ListItem<'_, M>,
        first: bool,
        last: bool,
    ) -> View<M> {
        let id = item.id;
        let row = self.list_row_control(options, item, RowPlacement::Regular { first, last }, None);
        if options.interaction.row_role() == Role::Button {
            action_item(id, row)
        } else {
            row
        }
    }

    fn list_row_control<M>(
        &self,
        options: ListPresentation<'_>,
        item: ListItem<'_, M>,
        placement: RowPlacement,
        accessory: Option<View<M>>,
    ) -> View<M> {
        self.list_row_control_with_media(options, item, placement, accessory, None)
    }

    fn list_row_control_with_media<M>(
        &self,
        options: ListPresentation<'_>,
        item: ListItem<'_, M>,
        placement: RowPlacement,
        accessory: Option<View<M>>,
        media: Option<media::MediaRow<'_>>,
    ) -> View<M> {
        self.list_row_control_system(options, item, placement, accessory, media, None)
    }

    fn list_row_control_system<M>(
        &self,
        options: ListPresentation<'_>,
        item: ListItem<'_, M>,
        placement: RowPlacement,
        accessory: Option<View<M>>,
        media: Option<media::MediaRow<'_>>,
        system: Option<SystemContrastColors>,
    ) -> View<M> {
        self.list_row_control_rich(
            options, item, None, placement, accessory, media, system, None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn list_row_control_rich<M>(
        &self,
        options: ListPresentation<'_>,
        item: ListItem<'_, M>,
        rich_trailing: Option<ListTrailing<'_>>,
        placement: RowPlacement,
        accessory: Option<View<M>>,
        media: Option<media::MediaRow<'_>>,
        system: Option<SystemContrastColors>,
        headline_font: Option<FontFamily>,
    ) -> View<M> {
        let passive = matches!(options.interaction, ListInteraction::Passive);
        let disabled = item.disabled || (!passive && item.on_activate.is_none());
        let role = options.interaction.row_role();
        let selection = options.interaction.checked(item.id);
        let selected = selection == Some(true);
        let baseline = options.style == ListStyle::Baseline;
        let active_icon_ink =
            (selected && !disabled && system.is_none()).then_some(self.colors.on_surface);
        let ink = if disabled {
            options
                .disabled_foreground
                .unwrap_or_else(|| disabled_ink(self))
        } else if selected {
            self.colors.on_secondary_container
        } else {
            self.colors.on_surface
        };
        let ink = system.map_or(ink, |c| {
            if disabled {
                c.disabled_text.unwrap_or(c.canvas.foreground)
            } else if selected {
                c.highlight.foreground
            } else if role == Role::Button {
                c.button.foreground
            } else {
                c.canvas.foreground
            }
        });
        let supporting_ink = if system.is_some() || disabled || selected {
            ink
        } else {
            self.colors.on_surface_variant
        };
        let regular_background = if selected && disabled {
            // The selected, disabled Lists container uses OnSurface at 38%.
            disabled_ink(self)
        } else if selected {
            self.colors.secondary_container
        } else if options.style == ListStyle::Segmented {
            self.colors.surface
        } else {
            Color::TRANSPARENT
        };
        let regular_background = system.map_or(regular_background, |c| {
            if disabled {
                c.canvas.background
            } else if selected {
                c.highlight.background
            } else if role == Role::Button {
                c.button.background
            } else {
                c.canvas.background
            }
        });
        let segmented = options.style == ListStyle::Segmented;
        let (corners, background, indent) = match placement {
            RowPlacement::Regular { first, last } => (
                row_corners(options.style, selected, first, last),
                regular_background,
                0.,
            ),
            RowPlacement::ExpansionHeader { body_visible } => (
                if body_visible {
                    Corners::new(16., 16., 4., 4.)
                } else {
                    shape::LARGE
                },
                if body_visible || segmented {
                    self.colors.surface
                } else {
                    Color::TRANSPARENT
                },
                0.,
            ),
            RowPlacement::ExpansionChild { last, indent } => (
                if last {
                    Corners::new(4., 4., 16., 16.)
                } else {
                    shape::EXTRA_SMALL
                },
                self.colors.surface,
                indent,
            ),
        };
        let mut style = Style::column()
            .width(Length::Percent(1.))
            .justify(row_alignment(item.lines))
            .padding(if media.is_some() {
                0.
            } else {
                row_padding(options.style, item.lines)
            })
            .corners(corners)
            .background(background);
        style.min_height = item.lines.min_height(self.density);
        if !passive {
            style = style
                .state_layer(active_icon_ink.unwrap_or(ink))
                .transition(motion::STATE_CHANGE);
        }
        let label = if passive { "" } else { item.headline };
        let mut node = Node::new(role, label)
            .id(item.id)
            .disabled(disabled)
            .styled(style);
        let trailing_describes = matches!(rich_trailing, Some(ListTrailing::Badge { .. }))
            || matches!(rich_trailing, Some(ListTrailing::Tag(raw)) if first_line(raw).is_some());
        if !passive {
            node = node
                .focus_color(system.map_or(self.colors.secondary, |c| {
                    if selected && !disabled {
                        c.highlight.foreground
                    } else if role == Role::Button && !disabled {
                        c.button.foreground
                    } else {
                        c.canvas.foreground
                    }
                }))
                .focus_outline_width(FOCUS_WIDTH)
                .state_layer_alphas(20, 26, 26)
                .keyboard_focus_only()
                .mouse_hover_only();
            if baseline && !selected {
                node = node.focus_outline_radius(BASELINE_FOCUS_RADIUS);
            }
            if item.supporting.is_some() {
                node = node.described_by_text(format!("{}-supporting", item.id));
                if trailing_describes {
                    node = node.described_by_texts([format!("{}-trailing", item.id)]);
                }
            } else if trailing_describes {
                node = node.described_by_text(format!("{}-trailing", item.id));
            }
            if !disabled {
                node =
                    node.press_ripple(media.and_then(|layout| layout.raster_checkpoint(item.id)));
            }
            if matches!(placement, RowPlacement::Regular { .. }) && !baseline {
                node = node.animate_interaction_corners();
                if !selected {
                    node = node.interaction_corners(
                        Some(shape::MEDIUM),
                        Some(shape::LARGE),
                        Some(shape::LARGE),
                    );
                }
            }
        }
        if let Some(checked) = selection {
            node = options.interaction.web_selection(node.checked(checked));
        }

        let mark = accessory.or_else(|| {
            selection.map(|checked| {
                let id = format!("{}-mark", item.id);
                if role == Role::Checkbox {
                    self.list_checkbox_system(id, checked, disabled, system)
                } else {
                    let size = list_icon_size(options.style);
                    let contour = if checked {
                        selection_mark(size, ink)
                    } else {
                        None
                    };
                    list_icon_with_interaction(id, size, contour, active_icon_ink)
                }
            })
        });
        let trailing_view = match rich_trailing {
            Some(trailing) => self.rich_row_trailing(
                item.id,
                trailing,
                selected,
                disabled,
                passive,
                ink,
                supporting_ink,
                Length::Percent(0.28),
                options.direction,
                system,
            ),
            None => row_trailing(
                &item,
                supporting_ink,
                passive,
                Length::Percent(0.28),
                options.direction,
            ),
        };
        let content = match media {
            Some(layout) => {
                layout.content(options, &item, mark, ink, supporting_ink, active_icon_ink)
            }
            None => row_content(
                options,
                &item,
                trailing_view,
                mark,
                ink,
                supporting_ink,
                active_icon_ink,
                indent,
                headline_font.as_ref(),
            ),
        };
        let row = if passive {
            View::new(node)
        } else {
            button(node, item.on_activate.filter(|_| !disabled))
        }
        .children([content]);
        if role == Role::Checkbox {
            row.suppress_repeated_activation()
        } else {
            row
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rich_row_trailing<M>(
        &self,
        row_id: &str,
        trailing: ListTrailing<'_>,
        selected: bool,
        disabled: bool,
        passive: bool,
        ink: Color,
        supporting_ink: Color,
        max_width: Length,
        direction: LayoutDirection,
        system: Option<SystemContrastColors>,
    ) -> Option<View<M>> {
        match trailing {
            ListTrailing::Text(label) => Some(plain_trailing_view(
                row_id,
                label,
                supporting_ink,
                passive,
                max_width,
                direction,
            )),
            ListTrailing::Tag(raw) => {
                let label = first_line(raw)?;
                let (background, foreground, border) = if let Some(c) = system {
                    let fg = if disabled {
                        c.disabled_text.unwrap_or(c.canvas.foreground)
                    } else {
                        c.canvas.foreground
                    };
                    (c.canvas.background, fg, Some((1., fg)))
                } else if disabled {
                    let Color(r, g, b, _) = self.colors.on_surface;
                    (Color(r, g, b, 31), ink, None)
                } else if selected {
                    (self.colors.surface, self.colors.on_surface, None)
                } else {
                    (
                        self.colors.secondary_container,
                        self.colors.on_secondary_container,
                        None,
                    )
                };
                let mut face_style = Style::row()
                    .align(Align::Center)
                    .corners(shape::EXTRA_SMALL)
                    .background(background)
                    .clip(true);
                face_style.max_width = max_width;
                if let Some((width, color)) = border {
                    face_style = face_style.border(width, color);
                }
                let text = View::new(
                    Node::new(Role::Text, label)
                        .id(format!("{row_id}-trailing"))
                        .text(label)
                        .text_alignment(logical_text_alignment(direction))
                        .styled(
                            Style::default()
                                .with_text_style(typography::LABEL_SMALL)
                                .foreground(foreground),
                        ),
                );
                let face = View::new(
                    Node::new(Role::Group, "")
                        .id(format!("{row_id}-trailing-face"))
                        .measured_group(SingleLineTag)
                        .styled(face_style),
                )
                .children([text]);
                Some(face)
            }
            ListTrailing::Badge {
                accessible_name,
                label,
            } => {
                let clean_label = label.and_then(first_line);
                let name = if accessible_name.trim().is_empty() {
                    clean_label.unwrap_or("Notification")
                } else {
                    accessible_name
                };
                let badge_id = format!("{row_id}-trailing-badge");
                let visual = if let Some(system) = system {
                    let canvas = if disabled && clean_label.is_some() {
                        (ink, system.canvas.background)
                    } else if disabled {
                        (system.canvas.background, ink)
                    } else {
                        (system.canvas.background, system.canvas.foreground)
                    };
                    Theme::from_forced_colors(
                        canvas,
                        (system.button.background, system.button.foreground),
                        self.is_dark,
                    )
                    .badge(&badge_id, name, clean_label)
                } else {
                    self.badge(&badge_id, name, clean_label)
                };
                if passive {
                    Some(visual)
                } else {
                    let description = View::new(
                        Node::new(Role::Text, name)
                            .id(format!("{row_id}-trailing"))
                            .text(name)
                            .styled(
                                Style::default()
                                    .absolute(Insets::default())
                                    .width(Length::Px(1.))
                                    .height(Length::Px(1.))
                                    .clip(true)
                                    .foreground(Color::TRANSPARENT),
                            ),
                    );
                    Some(
                        View::new(
                            Node::new(Role::Group, "").styled(Style::row().align(Align::Center)),
                        )
                        .children([visual.without_interaction(None), description]),
                    )
                }
            }
        }
    }

    fn list_checkbox_system<M>(
        &self,
        id: String,
        checked: bool,
        disabled: bool,
        system: Option<SystemContrastColors>,
    ) -> View<M> {
        let colors = self.colors;
        let ink = if disabled {
            disabled_ink(self)
        } else if checked {
            colors.primary
        } else {
            colors.on_surface_variant
        };
        let ink = system.map_or(ink, |c| {
            if disabled {
                c.disabled_text.unwrap_or(c.canvas.foreground)
            } else if checked {
                c.highlight.foreground
            } else {
                c.canvas.foreground
            }
        });
        let size = Length::Px(CHECKBOX_SIZE);
        let style = Style::column()
            .width(size)
            .height(size)
            .corners(Corners::all(2.));
        let style = if checked {
            style.background(ink)
        } else {
            style.border(2., ink)
        };
        let mut node = Node::new(Role::Group, "").id(id).styled(style);
        if checked {
            let color = system.map_or_else(
                || {
                    if disabled {
                        colors.surface
                    } else {
                        colors.on_primary
                    }
                },
                |c| {
                    if disabled {
                        c.canvas.background
                    } else {
                        c.highlight.background
                    }
                },
            );
            if let Some(check) = selection_mark(CHECKBOX_SIZE, color) {
                node = node.fill_contour(check);
            }
        }
        View::new(node).without_interaction(None)
    }
}

fn action_item<M>(id: &str, row: View<M>) -> View<M> {
    View::new(
        Node::new(Role::ListItem, "")
            .id(format!("{id}-item"))
            .styled(Style::column().width(Length::Percent(1.))),
    )
    .children([row])
}

fn list_gap(style: ListStyle) -> f32 {
    if style == ListStyle::Segmented {
        SEGMENT_GAP
    } else {
        0.
    }
}

fn list_disabled_foreground(contrast: DisplayContrast) -> Option<Color> {
    match contrast {
        DisplayContrast::Forced(colors) => colors.disabled_text,
        _ => None,
    }
}

fn slot_gap(style: ListStyle) -> f32 {
    if style == ListStyle::Baseline {
        16.
    } else {
        SLOT_GAP
    }
}

fn row_padding(style: ListStyle, lines: ListLines) -> f32 {
    match (style, lines) {
        (ListStyle::Baseline, ListLines::Three) => 12.,
        (ListStyle::Baseline, _) => 8.,
        _ => ROW_PADDING,
    }
}

#[allow(clippy::too_many_arguments)]
fn row_content<M>(
    options: ListPresentation<'_>,
    item: &ListItem<'_, M>,
    trailing: Option<View<M>>,
    mark: Option<View<M>>,
    ink: Color,
    supporting_ink: Color,
    active_icon_ink: Option<Color>,
    indent: f32,
    headline_font: Option<&FontFamily>,
) -> View<M> {
    let id = |part| format!("{}-{part}", item.id);
    let passive = matches!(options.interaction, ListInteraction::Passive);
    let icon_size = list_icon_size(options.style);
    let align = row_alignment(item.lines);
    let copy = row_copy_with_font(
        item,
        ink,
        supporting_ink,
        passive,
        options.direction,
        headline_font,
    );
    let leading = item.leading.map(|icon| {
        list_icon_with_interaction(
            id("leading"),
            icon_size,
            icon.contour_dp(icon_size, supporting_ink),
            active_icon_ink,
        )
    });
    let content = View::new(logical_row(
        Style::row()
            .width(Length::Px(0.))
            .grow(1.)
            .align(align)
            .gap(slot_gap(options.style)),
        options.direction,
    ))
    .children(
        leading
            .into_iter()
            .chain([copy])
            .chain(trailing)
            .chain(mark),
    );
    let end = if options.style == ListStyle::Baseline {
        BASELINE_END_INSET
    } else {
        EDGE_INSET
    };
    let padding = row_padding(options.style, item.lines);
    View::new(logical_row(
        Style::row().width(Length::Percent(1.)).align(align),
        options.direction,
    ))
    .children([
        spacer(EDGE_INSET - padding + indent),
        content,
        spacer(end - padding),
    ])
}

fn row_trailing<M>(
    item: &ListItem<'_, M>,
    ink: Color,
    passive: bool,
    max_width: Length,
    direction: LayoutDirection,
) -> Option<View<M>> {
    let label = item.trailing?;
    Some(plain_trailing_view(
        item.id, label, ink, passive, max_width, direction,
    ))
}

fn plain_trailing_view<M>(
    row_id: &str,
    label: &str,
    ink: Color,
    passive: bool,
    max_width: Length,
    direction: LayoutDirection,
) -> View<M> {
    let mut style = Style::column()
        .with_text_style(typography::LABEL_SMALL)
        .foreground(ink);
    style.max_width = max_width;
    let trailing = View::new(
        Node::new(Role::Text, label)
            .id(format!("{row_id}-trailing"))
            .text(label)
            .text_alignment(logical_text_alignment(direction))
            .shrink_to_fit_width()
            .styled(style),
    );
    if passive {
        trailing
    } else {
        trailing.without_interaction(None)
    }
}

fn first_line(label: &str) -> Option<&str> {
    label
        .trim()
        .split(['\r', '\n', '\u{2028}', '\u{2029}'])
        .next()
        .map(str::trim)
        .filter(|line| !line.is_empty())
}

#[derive(Debug)]
struct SingleLineTag;

impl MeasuredGroupLayout for SingleLineTag {
    fn measure(
        &self,
        children: &[&Node],
        available_width: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let text = children[0].text_value().unwrap_or("");
        let style = children[0].style().text_style();
        let (natural_w, line_h) = fonts.measure_text(text, &style, None);
        let desired_w = natural_w + 2. * TAG_SIDE_PADDING;
        let w = available_width.map_or(desired_w, |limit| desired_w.min(limit));
        let h = line_h + 2. * TAG_VERTICAL_PADDING;
        (w, h)
    }

    fn place(
        &self,
        _children: &[&Node],
        (width, height): (f32, f32),
        _fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let inner_w = (width - 2. * TAG_SIDE_PADDING).max(0.);
        let inner_h = (height - 2. * TAG_VERTICAL_PADDING).max(0.);
        vec![Rect::new(
            TAG_SIDE_PADDING,
            TAG_VERTICAL_PADDING,
            inner_w,
            inner_h,
        )]
    }
}

fn list_icon_size(style: ListStyle) -> f32 {
    if style == ListStyle::Baseline {
        24.
    } else {
        20.
    }
}

fn row_copy<M>(
    item: &ListItem<'_, M>,
    ink: Color,
    supporting_ink: Color,
    passive: bool,
    direction: LayoutDirection,
) -> View<M> {
    row_copy_with_font(item, ink, supporting_ink, passive, direction, None)
}

fn row_copy_with_font<M>(
    item: &ListItem<'_, M>,
    ink: Color,
    supporting_ink: Color,
    passive: bool,
    direction: LayoutDirection,
    headline_font: Option<&FontFamily>,
) -> View<M> {
    let id = item.id;
    let alignment = logical_text_alignment(direction);
    let copy_view = |part, copy, style, ink| {
        View::new(text_node(format!("{id}-{part}"), copy, style, ink).text_alignment(alignment))
    };
    let caption = |part, copy, typography, ink| {
        let label = copy_view(part, copy, typography, ink);
        if passive {
            label
        } else {
            label.without_interaction(None)
        }
    };
    let overline = item
        .overline
        .map(|copy| caption("overline", copy, typography::LABEL_SMALL, supporting_ink));
    let headline_style = match headline_font {
        Some(family) => surface::TextStyle {
            family: family.clone(),
            ..typography::BODY_LARGE
        },
        None => typography::BODY_LARGE,
    };
    let headline = caption("headline", item.headline, headline_style, ink);
    let supporting = item
        .supporting
        .map(|copy| copy_view("supporting", copy, typography::BODY_MEDIUM, supporting_ink));
    View::new(Node::new(Role::Group, "").styled(Style::column().width(Length::Px(0.)).grow(1.)))
        .children(overline.into_iter().chain([headline]).chain(supporting))
}

fn logical_text_alignment(direction: LayoutDirection) -> TextAlignment {
    match direction {
        LayoutDirection::LeftToRight => TextAlignment::Left,
        LayoutDirection::RightToLeft => TextAlignment::Right,
    }
}

fn row_alignment(lines: ListLines) -> Align {
    if lines == ListLines::Three {
        Align::Start
    } else {
        Align::Center
    }
}

fn row_corners(style: ListStyle, selected: bool, first: bool, last: bool) -> Corners {
    if selected {
        return shape::LARGE;
    }
    match style {
        ListStyle::Baseline => shape::NONE,
        ListStyle::Standard => shape::EXTRA_SMALL,
        ListStyle::Segmented => {
            let top = if first { 16. } else { 4. };
            let bottom = if last { 16. } else { 4. };
            Corners::new(top, top, bottom, bottom)
        }
    }
}

fn logical_row(style: Style, direction: LayoutDirection) -> Node {
    let node = Node::new(Role::Group, "").styled(style);
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

fn spacer<M>(width: f32) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(Style::column().width(Length::Px(width))))
        .without_interaction(None)
}

fn list_icon<M>(id: String, size: f32, contour: Option<FillContour>) -> View<M> {
    list_icon_with_interaction(id, size, contour, None)
}

fn list_icon_with_interaction<M>(
    id: String,
    size: f32,
    contour: Option<FillContour>,
    active_ink: Option<Color>,
) -> View<M> {
    let edge = Length::Px(size);
    let node = Node::new(Role::Group, "")
        .id(id)
        .styled(Style::column().width(edge).height(edge));
    let node = if let Some(contour) = contour {
        node.fill_contour(contour)
    } else {
        node
    };
    let node = if let Some(ink) = active_ink {
        node.keyboard_focus_only()
            .mouse_hover_only()
            .foreground_on_ancestor_interaction(ink)
    } else {
        node
    };
    View::new(node).without_interaction(None)
}

fn selection_mark(size: f32, color: Color) -> Option<FillContour> {
    let points = [
        [9., 16.2],
        [4.8, 12.],
        [3.4, 13.4],
        [9., 19.],
        [21., 7.],
        [19.6, 5.6],
    ];
    FillContour::new(
        points.map(|point| point.map(|value| value * size / 24.)),
        color,
    )
}
