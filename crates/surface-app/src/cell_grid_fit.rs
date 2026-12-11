use crate::{Application, Runtime};
use surface::{CellGridFit, ComputedDom, TextMeasurer};

impl<A: Application> Runtime<A> {
    /// Tell the application how many cells fit each character-grid node.
    pub(crate) fn report_cell_grid_fits(
        &mut self,
        computed: &ComputedDom,
        measurer: &mut impl TextMeasurer,
    ) {
        let mut fits = Vec::new();
        for node in &computed.nodes {
            let Ok(dom) = self.dom.get(node.id) else {
                continue;
            };
            let (Some(grid), Some(id)) = (dom.cell_grid_value(), dom.stable_id()) else {
                continue;
            };
            if node.bounds.width <= 0. || node.bounds.height <= 0. {
                continue;
            }
            let cell = measurer.cell_metrics(&grid.text_style());
            let (columns, rows) = cell.fit(node.bounds.width, node.bounds.height);
            fits.push((
                id.to_owned(),
                CellGridFit {
                    columns,
                    rows,
                    cell,
                },
            ));
        }
        // A grid that left the view is reported again when it returns.
        self.cell_grid_fits
            .retain(|id, _| fits.iter().any(|(other, _)| other == id));
        for (id, fit) in fits {
            if self.cell_grid_fits.get(&id) == Some(&fit) {
                continue;
            }
            if self.app.cell_grid_fit_changed(&id, fit) {
                self.viewport_rebuild_pending = true;
                self.animation_request_next = true;
            }
            self.cell_grid_fits.insert(id, fit);
        }
    }
}
