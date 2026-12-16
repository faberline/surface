//! Material 3 HTML data table component (`<surface-table>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::node::{is_valid_id, Element, Node};

/// Row vertical density preset for a Material 3 data table.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableDensity {
    #[default]
    Comfortable,
    Dense,
}

impl TableDensity {
    fn class_name(self) -> &'static str {
        match self {
            Self::Comfortable => "sm-table--comfortable",
            Self::Dense => "sm-table--dense",
        }
    }
}

/// Column sort state mapped to `aria-sort`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableSort {
    None,
    Ascending,
    Descending,
}

impl TableSort {
    fn aria_value(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
    }
}

/// Logical inline cell text alignment.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableAlign {
    #[default]
    Start,
    Center,
    End,
}

impl TableAlign {
    fn class_name(self) -> &'static str {
        match self {
            Self::Start => "sm-table__cell--start",
            Self::Center => "sm-table__cell--center",
            Self::End => "sm-table__cell--end",
        }
    }
}

/// Column definition for a [`table`].
#[non_exhaustive]
pub struct TableColumn<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub align: TableAlign,
    pub sort: Option<TableSort>,
    pub header_slot: Option<H::Slot>,
}

impl<'a, H: Host> TableColumn<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            align: TableAlign::Start,
            sort: None,
            header_slot: None,
        }
    }

    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    pub fn sort(mut self, sort: TableSort) -> Self {
        self.sort = Some(sort);
        self
    }

    pub fn header_slot(mut self, slot: H::Slot) -> Self {
        self.header_slot = Some(slot);
        self
    }
}

/// A data row inside a [`table`].
#[non_exhaustive]
pub struct TableRow<'a, H: Host> {
    pub id: &'a str,
    pub cells: Vec<H::Slot>,
    pub selection: Option<H::Slot>,
    pub selected: bool,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> TableRow<'a, H> {
    pub fn new(id: &'a str, cells: impl IntoIterator<Item = H::Slot>) -> Self {
        Self {
            id,
            cells: cells.into_iter().collect(),
            selection: None,
            selected: false,
            data_attrs: Vec::new(),
        }
    }

    pub fn selection(mut self, slot: H::Slot) -> Self {
        self.selection = Some(slot);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn data(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.data_attrs.push((name.into(), value.into()));
        self
    }
}

/// Options for a Material 3 HTML data table (`<surface-table>`).
#[non_exhaustive]
pub struct TableOptions<'a, H: Host> {
    pub id: &'a str,
    pub caption: &'a str,
    pub show_caption: bool,
    pub density: TableDensity,
    pub selectable: bool,
    pub select_all_label: &'a str,
    pub select_all: Option<H::Slot>,
    pub columns: Vec<TableColumn<'a, H>>,
    pub rows: Vec<TableRow<'a, H>>,
    pub empty_state: Option<H::Slot>,
    pub empty_text: Option<&'a str>,
    pub scale_density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> TableOptions<'a, H> {
    pub fn new(id: &'a str, caption: &'a str) -> Self {
        Self {
            id,
            caption,
            show_caption: false,
            density: TableDensity::Comfortable,
            selectable: false,
            select_all_label: "Select all rows",
            select_all: None,
            columns: Vec::new(),
            rows: Vec::new(),
            empty_state: None,
            empty_text: None,
            scale_density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn show_caption(mut self, show: bool) -> Self {
        self.show_caption = show;
        self
    }

    pub fn density(mut self, density: TableDensity) -> Self {
        self.density = density;
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn select_all_label(mut self, label: &'a str) -> Self {
        self.select_all_label = label;
        self
    }

    pub fn select_all(mut self, slot: H::Slot) -> Self {
        self.selectable = true;
        self.select_all = Some(slot);
        self
    }

    pub fn column(mut self, column: TableColumn<'a, H>) -> Self {
        self.columns.push(column);
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn<'a, H>>) -> Self {
        self.columns.extend(columns);
        self
    }

    pub fn row(mut self, row: TableRow<'a, H>) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow<'a, H>>) -> Self {
        self.rows.extend(rows);
        self
    }

    pub fn empty_state(mut self, slot: H::Slot) -> Self {
        self.empty_state = Some(slot);
        self
    }

    pub fn empty_text(mut self, text: &'a str) -> Self {
        self.empty_text = Some(text);
        self
    }

    /// Set the MD3 density scale (`data-sm-density="0|-1|-2|-3"`) on the table container.
    pub fn scale_density(mut self, density: Density) -> Self {
        self.scale_density = Some(density);
        self
    }

    pub fn data(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.data_attrs.push((name.into(), value.into()));
        self
    }
}

/// Build a Material 3 HTML data table wrapped in `<surface-table class="sm-table-host">`.
///
/// Returns `None` for an invalid `id`, blank `caption`, empty `columns`, any
/// invalid column or row ID, blank column label, any row whose cell count does
/// not match `columns.len()`, or invalid `data-*` attributes.
pub fn table<H: Host>(options: TableOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.caption.trim().is_empty() || options.columns.is_empty() {
        return None;
    }

    let col_count = options.columns.len();
    let col_aligns: Vec<TableAlign> = options.columns.iter().map(|c| c.align).collect();

    let mut header_row = Element::new("tr").attr("class", "sm-table__header-row");
    if options.selectable {
        let mut select_th = Element::new("th").attr("scope", "col").attr(
            "class",
            "sm-table__header-cell sm-table__header-cell--select",
        );
        if let Some(slot) = options.select_all {
            select_th.push_child(
                Element::new("span")
                    .attr("class", "sm-table__select-all-slot")
                    .flag("data-sm-select-all", true)
                    .child(Node::Slot(slot))
                    .into_node(),
            );
        } else {
            let label = if options.select_all_label.trim().is_empty() {
                "Select all rows"
            } else {
                options.select_all_label
            };
            select_th.push_child(
                Element::new("input")
                    .attr("id", format!("{}-select-all", options.id))
                    .attr("class", "sm-table__select-all")
                    .attr("type", "checkbox")
                    .attr("aria-label", label.to_owned())
                    .flag("data-sm-select-all", true)
                    .into_node(),
            );
        }
        header_row.push_child(select_th.into_node());
    }

    for col in options.columns {
        if !is_valid_id(col.id) || col.label.trim().is_empty() {
            return None;
        }
        let mut th = Element::new("th")
            .attr("id", format!("{}-col-{}", options.id, col.id))
            .attr("scope", "col")
            .attr(
                "class",
                format!("sm-table__header-cell {}", col.align.class_name()),
            );
        if let Some(sort) = col.sort {
            th.push_attr("aria-sort", sort.aria_value());
        }
        if let Some(slot) = col.header_slot {
            th.push_child(Node::Slot(slot));
        } else {
            th.push_child(Node::Text(Cow::Owned(col.label.to_owned())));
        }
        header_row.push_child(th.into_node());
    }

    let thead = Element::new("thead")
        .attr("class", "sm-table__head")
        .child(header_row.into_node());

    let mut tbody = Element::new("tbody").attr("class", "sm-table__body");
    let total_cols = col_count + usize::from(options.selectable);

    if options.rows.is_empty() {
        if let Some(slot) = options.empty_state {
            tbody.push_child(
                Element::new("tr")
                    .attr("class", "sm-table__empty-row")
                    .child(
                        Element::new("td")
                            .attr("class", "sm-table__empty-cell")
                            .attr("colspan", total_cols.to_string())
                            .child(Node::Slot(slot))
                            .into_node(),
                    )
                    .into_node(),
            );
        } else if let Some(text) = options.empty_text.filter(|s| !s.trim().is_empty()) {
            tbody.push_child(
                Element::new("tr")
                    .attr("class", "sm-table__empty-row")
                    .child(
                        Element::new("td")
                            .attr("class", "sm-table__empty-cell")
                            .attr("colspan", total_cols.to_string())
                            .text(text.to_owned())
                            .into_node(),
                    )
                    .into_node(),
            );
        }
    } else {
        for row in options.rows {
            if !is_valid_id(row.id) || row.cells.len() != col_count {
                return None;
            }
            let mut tr = Element::new("tr").attr("id", row.id.to_owned());
            let row_class = if row.selected {
                "sm-table__row sm-table__row--selected"
            } else {
                "sm-table__row"
            };
            tr.push_attr("class", row_class);
            if options.selectable {
                tr.push_flag("aria-selected", row.selected);
            }
            tr.push_data_attrs(row.data_attrs)?;

            if options.selectable {
                let mut select_td = Element::new("td")
                    .attr("class", "sm-table__cell sm-table__cell--select")
                    .flag("data-sm-row-select", true);
                if let Some(slot) = row.selection {
                    select_td.push_child(Node::Slot(slot));
                }
                tr.push_child(select_td.into_node());
            }

            for (cell_slot, align) in row.cells.into_iter().zip(col_aligns.iter()) {
                tr.push_child(
                    Element::new("td")
                        .attr("class", format!("sm-table__cell {}", align.class_name()))
                        .child(Node::Slot(cell_slot))
                        .into_node(),
                );
            }

            tbody.push_child(tr.into_node());
        }
    }

    let caption_class = if options.show_caption {
        "sm-table__caption"
    } else {
        "sm-table__caption sm-visually-hidden"
    };

    let table_el = Element::new("table")
        .attr("class", "sm-table__table")
        .child(
            Element::new("caption")
                .attr("class", caption_class)
                .text(options.caption.to_owned())
                .into_node(),
        )
        .child(thead.into_node())
        .child(tbody.into_node());

    let mut wrapper = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr(
            "class",
            format!("sm-table {}", options.density.class_name()),
        )
        .attr("role", "region")
        .attr("aria-label", options.caption.to_owned())
        .attr("tabindex", "0");
    wrapper.push_density(options.scale_density);
    wrapper.push_data_attrs(options.data_attrs)?;
    wrapper.push_child(table_el.into_node());

    Some(
        Element::new("surface-table")
            .attr("class", "sm-table-host")
            .child(wrapper.into_node())
            .into_node(),
    )
}
