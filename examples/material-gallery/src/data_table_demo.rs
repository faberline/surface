use surface_app::View;
use surface_material::{
    DataTableAlign, DataTableColumn, DataTableOptions, DataTableRow, DataTableSort, Density, Theme,
};

use crate::Message;

#[derive(Clone)]
pub enum DataTableDemoEvent {
    ToggleSort,
    ToggleRow(usize),
    ToggleAll,
    SetDensity(Density),
}

pub(crate) struct DataTableDemo {
    selected: [bool; 3],
    sort: DataTableSort,
    density: Density,
}

impl Default for DataTableDemo {
    fn default() -> Self {
        Self {
            selected: [true, false, false],
            sort: DataTableSort::Ascending,
            density: Density::Standard,
        }
    }
}

impl DataTableDemo {
    pub(crate) fn update(&mut self, event: DataTableDemoEvent) {
        match event {
            DataTableDemoEvent::ToggleSort => {
                self.sort = match self.sort {
                    DataTableSort::None | DataTableSort::Descending => DataTableSort::Ascending,
                    DataTableSort::Ascending => DataTableSort::Descending,
                };
            }
            DataTableDemoEvent::ToggleRow(index) => {
                if let Some(slot) = self.selected.get_mut(index) {
                    *slot = !*slot;
                }
            }
            DataTableDemoEvent::ToggleAll => {
                let all_selected = self.selected.iter().all(|s| *s);
                self.selected.fill(!all_selected);
            }
            DataTableDemoEvent::SetDensity(density) => self.density = density,
        }
    }

    pub(crate) fn card(&self, t: &Theme) -> View<Message> {
        let mut items = [
            (0usize, "surface-material", "40", "100%"),
            (1usize, "surface-material-html", "40", "100%"),
            (2usize, "surface-material-tokens", "40", "100%"),
        ];
        if self.sort == DataTableSort::Descending {
            items.reverse();
        }
        let columns = [
            DataTableColumn::new("dt-col-crate", "Crate")
                .with_sort(self.sort)
                .with_on_sort(Message::DataTableDemo(DataTableDemoEvent::ToggleSort)),
            DataTableColumn::new("dt-col-families", "Families")
                .with_align(DataTableAlign::End)
                .with_width(110.),
            DataTableColumn::new("dt-col-parity", "Parity")
                .with_align(DataTableAlign::End)
                .with_width(100.),
        ];
        let rows = items.into_iter().map(|(idx, name, count, parity)| {
            let id = match idx {
                0 => "dt-row-0",
                1 => "dt-row-1",
                _ => "dt-row-2",
            };
            DataTableRow::new(id, [name, count, parity])
                .with_selected(self.selected[idx])
                .with_on_select(Message::DataTableDemo(DataTableDemoEvent::ToggleRow(idx)))
        });
        let options = DataTableOptions::new("data-table-demo", "Material parity table")
            .with_selectable(true)
            .with_select_all_label("全選列")
            .with_on_select_all(Message::DataTableDemo(DataTableDemoEvent::ToggleAll))
            .with_density(self.density);

        t.card(
            "data-table-demo-card",
            [
                t.heading("data-table-demo-heading", "Data Table (資料表)"),
                t.row([
                    t.tonal_button(
                        "dt-density-std",
                        "0",
                        Message::DataTableDemo(DataTableDemoEvent::SetDensity(Density::Standard)),
                    ),
                    t.tonal_button(
                        "dt-density-compact",
                        "-2",
                        Message::DataTableDemo(DataTableDemoEvent::SetDensity(Density::Compact)),
                    ),
                    t.tonal_button(
                        "dt-density-dense",
                        "-3",
                        Message::DataTableDemo(DataTableDemoEvent::SetDensity(Density::Dense)),
                    ),
                ]),
                t.data_table(options, columns, rows),
            ],
        )
    }
}
