//! Material Design 3 Data Table with density `0..-3`, sortable column headers,
//! select-all (`Mixed` indeterminate) and per-row selection checkboxes, right-aligned
//! numeric cells, and keyboard row navigation.

use surface::{Align, Color, Corners, Edges, Length, Node, Role, Style, TextAlignment};
use surface_app::{CursorStyle, Roving, View};
use surface_material_tokens::components::table as tok;

use crate::{
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography, CheckValue, Density, MaterialSymbol, Theme,
};

const FOCUS_WIDTH: f32 = surface_material_tokens::components::state::FOCUS_RING_WIDTH;

/// Horizontal content alignment for a [`DataTableColumn`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataTableAlign {
    #[default]
    Start,
    Center,
    /// Recommended for numeric / tabular values.
    End,
}

impl DataTableAlign {
    fn text_alignment(self, rtl: bool) -> TextAlignment {
        match (self, rtl) {
            (Self::Start, false) | (Self::End, true) => TextAlignment::Left,
            (Self::End, false) | (Self::Start, true) => TextAlignment::Right,
            (Self::Center, _) => TextAlignment::Center,
        }
    }

    fn row_justify(self, rtl: bool) -> Align {
        match (self, rtl) {
            (Self::Start, false) | (Self::End, true) => Align::Start,
            (Self::End, false) | (Self::Start, true) => Align::End,
            (Self::Center, _) => Align::Center,
        }
    }
}

/// Active sort state of a [`DataTableColumn`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataTableSort {
    #[default]
    None,
    Ascending,
    Descending,
}

/// Column header definition for [`Theme::data_table`].
pub struct DataTableColumn<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    pub align: DataTableAlign,
    /// Optional fixed width in logical dp. `None` grows to share remaining width.
    pub width: Option<f32>,
    pub sort: DataTableSort,
    /// When `Some`, the header renders as an interactive sortable column header.
    pub on_sort: Option<M>,
}

impl<'a, M> DataTableColumn<'a, M> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            align: DataTableAlign::Start,
            width: None,
            sort: DataTableSort::None,
            on_sort: None,
        }
    }

    pub fn with_align(mut self, align: DataTableAlign) -> Self {
        self.align = align;
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn with_sort(mut self, sort: DataTableSort) -> Self {
        self.sort = sort;
        self
    }

    pub fn with_on_sort(mut self, message: M) -> Self {
        self.on_sort = Some(message);
        self
    }
}

/// One data row inside [`Theme::data_table`].
pub struct DataTableRow<'a, M> {
    pub id: &'a str,
    pub cells: Vec<&'a str>,
    pub selected: bool,
    pub disabled: bool,
    /// Emitted when this row's selection checkbox is toggled.
    pub on_select: Option<M>,
    /// Optional primary row activation message (keyboard Enter or row press).
    pub on_activate: Option<M>,
}

impl<'a, M> DataTableRow<'a, M> {
    pub fn new(id: &'a str, cells: impl Into<Vec<&'a str>>) -> Self {
        Self {
            id,
            cells: cells.into(),
            selected: false,
            disabled: false,
            on_select: None,
            on_activate: None,
        }
    }

    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_on_select(mut self, message: M) -> Self {
        self.on_select = Some(message);
        self
    }

    pub fn with_on_activate(mut self, message: M) -> Self {
        self.on_activate = Some(message);
        self
    }
}

/// Table-level options for [`Theme::data_table`].
pub struct DataTableOptions<'a, M> {
    pub id: &'a str,
    pub name: &'a str,
    /// When true, renders a leading selection checkbox column with a select-all header checkbox.
    pub selectable: bool,
    /// Accessible label for the header select-all checkbox (defaults to `"Select all rows"`).
    pub select_all_label: &'a str,
    /// Emitted when the select-all header checkbox is toggled.
    pub on_select_all: Option<M>,
    pub direction: LayoutDirection,
    /// Optional per-table density override (`None` inherits `Theme.density`).
    pub density: Option<Density>,
}

impl<'a, M> DataTableOptions<'a, M> {
    pub fn new(id: &'a str, name: &'a str) -> Self {
        Self {
            id,
            name,
            selectable: false,
            select_all_label: "Select all rows",
            on_select_all: None,
            direction: LayoutDirection::LeftToRight,
            density: None,
        }
    }

    pub fn with_selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn with_select_all_label(mut self, label: &'a str) -> Self {
        self.select_all_label = label;
        self
    }

    pub fn with_on_select_all(mut self, message: M) -> Self {
        self.on_select_all = Some(message);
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
}

/// Compute the tri-state select-all [`CheckValue`] across enabled rows.
pub(crate) fn select_all_check_value<M>(rows: &[DataTableRow<'_, M>]) -> CheckValue {
    let mut enabled_total = 0usize;
    let mut enabled_selected = 0usize;
    for row in rows {
        if row.disabled {
            continue;
        }
        enabled_total += 1;
        if row.selected {
            enabled_selected += 1;
        }
    }
    if enabled_total == 0 || enabled_selected == 0 {
        CheckValue::Unchecked
    } else if enabled_selected == enabled_total {
        CheckValue::Checked
    } else {
        CheckValue::Mixed
    }
}

impl Theme {
    /// Build a Material 3 Data Table with two-tier density (`0..-3`), sortable
    /// column headers, select-all (`Mixed` indeterminate) + per-row checkboxes,
    /// right-aligned numeric cells, and keyboard navigation.
    pub fn data_table<'a, M>(
        &self,
        options: DataTableOptions<'a, M>,
        columns: impl IntoIterator<Item = DataTableColumn<'a, M>>,
        rows: impl IntoIterator<Item = DataTableRow<'a, M>>,
    ) -> View<M> {
        let density = self.effective_density(options.density);
        let header_height = density.scale_height(tok::HEADER_HEIGHT, tok::HEADER_MIN_VISUAL_HEIGHT);
        let row_height = density.scale_height(tok::ROW_HEIGHT, tok::MIN_VISUAL_HEIGHT);
        let pad_inline =
            density.scale_padding(tok::CELL_PADDING_INLINE, tok::MIN_CELL_PADDING_INLINE);
        let pad_block = density.scale_padding(tok::CELL_PADDING_BLOCK, tok::MIN_CELL_PADDING_BLOCK);
        let rtl = options.direction == LayoutDirection::RightToLeft;

        let columns: Vec<_> = columns.into_iter().collect();
        let rows: Vec<_> = rows.into_iter().collect();
        let select_all_state = select_all_check_value(&rows);

        // Remember column widths & alignments before consuming `columns` into header cells.
        let col_meta: Vec<(DataTableAlign, Option<f32>)> = columns
            .iter()
            .map(|col| (col.align, col.width))
            .collect();

        // Header row
        let mut header_cells: Vec<View<M>> = Vec::with_capacity(columns.len() + 1);
        if options.selectable {
            let select_all_id = format!("{}-select-all", options.id);
            let check = self.table_checkbox(
                &select_all_id,
                options.select_all_label,
                select_all_state,
                rows.iter().all(|r| r.disabled),
                options.on_select_all,
                density,
            );
            header_cells.push(
                View::new(
                    Node::new(Role::ColumnHeader, options.select_all_label)
                        .id(format!("{}-select-all-cell", options.id))
                        .styled(
                            Style::row()
                                .width(Length::Px(tok::CHECKBOX_COLUMN_WIDTH))
                                .align(Align::Center)
                                .justify(Align::Center),
                        ),
                )
                .children([check]),
            );
        }

        for col in columns {
            let cell_align = col.align.row_justify(rtl);
            let text_align = col.align.text_alignment(rtl);
            let mut cell_style = Style::row()
                .align(Align::Center)
                .justify(cell_align)
                .gap(4.)
                .padding_edges(Edges::new(pad_inline, pad_block, pad_inline, pad_block));
            cell_style.min_height = header_height;
            if let Some(width) = col.width {
                cell_style.width = Length::Px(width);
            } else {
                cell_style.width = Length::Px(0.);
                cell_style.grow = 1.;
            }
            let sort_desc = match col.sort {
                DataTableSort::None => col.label.to_owned(),
                DataTableSort::Ascending => format!("{}, sorted ascending", col.label),
                DataTableSort::Descending => format!("{}, sorted descending", col.label),
            };
            let label_view = View::new(
                Node::new(Role::Text, "")
                    .id(format!("{}-label", col.id))
                    .text(col.label)
                    .text_alignment(text_align)
                    .styled(
                        Style::column()
                            .with_text_style(typography::TITLE_SMALL)
                            .foreground(self.colors.on_surface),
                    ),
            )
            .without_interaction(None);
            let sort_icon = match col.sort {
                DataTableSort::None => None,
                DataTableSort::Ascending => Some(MaterialSymbol::ArrowUpward),
                DataTableSort::Descending => Some(MaterialSymbol::ArrowDownward),
            }
            .map(|symbol| {
                let mut icon_node = Node::new(Role::Group, "")
                    .id(format!("{}-sort-icon", col.id))
                    .styled(
                        Style::row()
                            .width(Length::Px(tok::SORT_ICON_SIZE))
                            .height(Length::Px(tok::SORT_ICON_SIZE)),
                    );
                if let Some(contour) =
                    symbol
                        .icon()
                        .contour_dp(tok::SORT_ICON_SIZE, self.colors.primary)
                {
                    icon_node = icon_node.fill_contour(contour);
                }
                View::new(icon_node).without_interaction(None)
            });

            if let Some(on_sort) = col.on_sort {
                let mut btn_style = Style::row()
                    .width(Length::Percent(1.))
                    .align(Align::Center)
                    .justify(cell_align)
                    .gap(4.)
                    .padding_edges(Edges::new(pad_inline, pad_block, pad_inline, pad_block))
                    .state_layer(self.colors.on_surface)
                    .transition(STATE_CHANGE);
                btn_style.min_height = header_height;
                let mut sort_btn = Node::new(Role::Button, sort_desc.clone())
                    .id(col.id)
                    .focus_color(self.colors.secondary)
                    .focus_outline_width(FOCUS_WIDTH)
                    .keyboard_focus_only()
                    .press_ripple(None)
                    .state_layer_alphas(
                        surface_material_tokens::components::state::HOVER_ALPHA,
                        surface_material_tokens::components::state::FOCUS_ALPHA,
                        surface_material_tokens::components::state::PRESSED_ALPHA,
                    )
                    .styled(btn_style);
                if rtl {
                    sort_btn = sort_btn.reverse_row();
                }
                let button_view = View::new(sort_btn)
                    .children(std::iter::once(label_view).chain(sort_icon))
                    .on_press(on_sort)
                    .accessible_activation()
                    .suppress_repeated_activation()
                    .cursor(CursorStyle::Pointer);
                let mut wrapper_style = Style::row().align(Align::Center);
                wrapper_style.min_height = header_height;
                if let Some(width) = col.width {
                    wrapper_style.width = Length::Px(width);
                } else {
                    wrapper_style.width = Length::Px(0.);
                    wrapper_style.grow = 1.;
                }
                header_cells.push(
                    View::new(
                        Node::new(Role::ColumnHeader, sort_desc)
                            .id(format!("{}-header-cell", col.id))
                            .styled(wrapper_style),
                    )
                    .children([button_view]),
                );
            } else {
                let mut header_node = Node::new(Role::ColumnHeader, sort_desc)
                    .id(col.id)
                    .styled(cell_style);
                if rtl {
                    header_node = header_node.reverse_row();
                }
                header_cells.push(
                    View::new(header_node).children(std::iter::once(label_view).chain(sort_icon)),
                );
            }
        }

        let mut header_row_style = Style::row()
            .width(Length::Percent(1.))
            .align(Align::Center)
            .background(self.colors.surface_container_low);
        header_row_style.min_height = header_height;
        let mut header_row_node = Node::new(Role::Row, "Header")
            .id(format!("{}-header", options.id))
            .styled(header_row_style);
        if rtl {
            header_row_node = header_row_node.reverse_row();
        }
        let header_row = View::new(header_row_node).children(header_cells);

        // Data rows
        let mut body_views: Vec<View<M>> = Vec::with_capacity(rows.len() * 2);
        for (row_index, row) in rows.into_iter().enumerate() {
            body_views.push(View::new(
                Node::new(Role::Separator, "")
                    .id(format!("{}-divider-{row_index}", options.id))
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .height(Length::Px(tok::BORDER_WIDTH))
                            .background(self.colors.outline_variant),
                    ),
            ));

            let Color(r, g, b, _) = self.colors.on_surface;
            let text_ink = if row.disabled {
                Color(
                    r,
                    g,
                    b,
                    surface_material_tokens::components::state::DISABLED_CONTENT_ALPHA,
                )
            } else if row.selected {
                self.colors.on_secondary_container
            } else {
                self.colors.on_surface
            };
            let row_bg = if row.selected {
                self.colors.secondary_container
            } else {
                Color::TRANSPARENT
            };

            let mut row_cells: Vec<View<M>> = Vec::with_capacity(col_meta.len() + 1);
            if options.selectable {
                let check_id = format!("{}-select", row.id);
                let check_label = row.cells.first().copied().unwrap_or(row.id);
                let check = self.table_checkbox(
                    &check_id,
                    check_label,
                    if row.selected {
                        CheckValue::Checked
                    } else {
                        CheckValue::Unchecked
                    },
                    row.disabled,
                    row.on_select,
                    density,
                );
                row_cells.push(
                    View::new(
                        Node::new(Role::Cell, "")
                            .id(format!("{}-select-cell", row.id))
                            .styled(
                                Style::row()
                                    .width(Length::Px(tok::CHECKBOX_COLUMN_WIDTH))
                                    .align(Align::Center)
                                    .justify(Align::Center),
                            ),
                    )
                    .children([check]),
                );
            }

            for (col_idx, (align, width)) in col_meta.iter().enumerate() {
                let value = row.cells.get(col_idx).copied().unwrap_or("");
                let mut cell_style = Style::row()
                    .align(Align::Center)
                    .justify(align.row_justify(rtl))
                    .padding_edges(Edges::new(pad_inline, pad_block, pad_inline, pad_block));
                cell_style.min_height = row_height;
                if let Some(w) = *width {
                    cell_style.width = Length::Px(w);
                } else {
                    cell_style.width = Length::Px(0.);
                    cell_style.grow = 1.;
                }
                let text_view = View::new(
                    Node::new(Role::Text, value)
                        .id(format!("{}-cell-{col_idx}-text", row.id))
                        .text(value)
                        .text_alignment(align.text_alignment(rtl))
                        .styled(
                            Style::column()
                                .with_text_style(typography::BODY_MEDIUM)
                                .foreground(text_ink),
                        ),
                );
                row_cells.push(
                    View::new(
                        Node::new(Role::Cell, value)
                            .id(format!("{}-cell-{col_idx}", row.id))
                            .styled(cell_style),
                    )
                    .children([text_view]),
                );
            }

            let mut row_style = Style::row()
                .width(Length::Percent(1.))
                .align(Align::Center)
                .background(row_bg)
                .transition(STATE_CHANGE);
            row_style.min_height = row_height;
            if !row.disabled && row.on_activate.is_some() {
                row_style = row_style.state_layer(self.colors.on_surface);
            }
            let row_name = row.cells.first().copied().unwrap_or(row.id);
            let mut row_node = Node::new(Role::Row, row_name)
                .id(row.id)
                .selected(row.selected)
                .disabled(row.disabled)
                .styled(row_style);
            if rtl {
                row_node = row_node.reverse_row();
            }
            if !row.disabled && row.on_activate.is_some() {
                row_node = row_node
                    .focus_color(self.colors.secondary)
                    .focus_outline_width(FOCUS_WIDTH)
                    .keyboard_focus_only()
                    .state_layer_alphas(
                        surface_material_tokens::components::state::HOVER_ALPHA,
                        surface_material_tokens::components::state::FOCUS_ALPHA,
                        surface_material_tokens::components::state::PRESSED_ALPHA,
                    );
            }
            let mut row_view = View::new(row_node).children(row_cells);
            if let Some(on_activate) = row.on_activate.filter(|_| !row.disabled) {
                row_view = row_view
                    .on_press(on_activate)
                    .accessible_activation()
                    .cursor(CursorStyle::Pointer);
            }
            body_views.push(row_view);
        }

        let body = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-body", options.id))
                .styled(Style::column().width(Length::Percent(1.))),
        )
        .children(body_views)
        .roving(Roving::vertical(false));

        let table_style = Style::column()
            .width(Length::Percent(1.))
            .corners(Corners::all(tok::CORNER_RADIUS))
            .background(self.colors.surface)
            .border(tok::BORDER_WIDTH, self.colors.outline_variant)
            .clip(true);
        View::new(
            Node::new(Role::Table, options.name)
                .id(options.id)
                .styled(table_style),
        )
        .children([header_row, body])
    }

    fn table_checkbox<M>(
        &self,
        id: &str,
        label: &str,
        value: CheckValue,
        disabled: bool,
        on_toggle: Option<M>,
        density: Density,
    ) -> View<M> {
        let checked = value != CheckValue::Unchecked;
        let box_size = surface_material_tokens::components::checkbox::BOX_SIZE;
        let row_visual = density.scale_height(
            surface_material_tokens::components::checkbox::ROW_HEIGHT,
            surface_material_tokens::components::checkbox::MIN_VISUAL_HEIGHT,
        );
        let target = self
            .hit_target_size(row_visual, density)
            .min(tok::CHECKBOX_COLUMN_WIDTH);
        let Color(r, g, b, _) = self.colors.on_surface;
        let color = if disabled {
            Color(
                r,
                g,
                b,
                surface_material_tokens::components::state::DISABLED_CONTENT_ALPHA,
            )
        } else if checked {
            self.colors.primary
        } else {
            self.colors.on_surface_variant
        };
        let mark = match value {
            CheckValue::Checked => "✓",
            CheckValue::Mixed => "−",
            CheckValue::Unchecked => "",
        };
        let box_view = View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-box"))
                .styled(
                    Style::row()
                        .align(Align::Center)
                        .justify(Align::Center)
                        .width(Length::Px(box_size))
                        .height(Length::Px(box_size))
                        .corners(Corners::all(
                            surface_material_tokens::components::checkbox::BOX_CORNER_RADIUS,
                        ))
                        .border(2., color)
                        .background(if checked { color } else { Color::TRANSPARENT })
                        .transition(STATE_CHANGE),
                ),
        )
        .children([View::new(
            Node::new(Role::Text, "")
                .text(mark)
                .styled(Style::default().font_size(12.).foreground(self.colors.on_primary)),
        )])
        .without_interaction(None);
        let mut hit_style = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .width(Length::Px(target))
            .height(Length::Px(target))
            .corners(shape::FULL)
            .state_layer(if disabled {
                Color::TRANSPARENT
            } else {
                self.colors.primary
            });
        hit_style.min_width = target;
        hit_style.min_height = target;
        let node = Node::new(Role::Checkbox, label)
            .id(id)
            .checked(checked)
            .mixed(value == CheckValue::Mixed)
            .disabled(disabled)
            .focus_color(self.colors.secondary)
            .focus_outline_width(FOCUS_WIDTH)
            .keyboard_focus_only()
            .styled(hit_style);
        let mut view = View::new(node).children([box_view]);
        if let Some(msg) = on_toggle.filter(|_| !disabled) {
            view = view
                .on_press(msg)
                .accessible_activation()
                .suppress_repeated_activation()
                .cursor(CursorStyle::Pointer);
        }
        view
    }
}
