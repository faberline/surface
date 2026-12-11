use surface::{
    Cell, CellGrid, CellGridFit, CellMetrics, Color, ExtendedPaintOp, Length, Node, Role, Style,
    TextMeasurer,
};
use surface_app::{Application, Runtime, View};

#[derive(Default)]
struct App {
    columns: u32,
    rows: u32,
    calls: Vec<(String, CellGridFit)>,
}
impl Application for App {
    type Message = ();
    fn update(&mut self, (): ()) {}
    fn cell_grid_fit_changed(&mut self, id: &str, fit: CellGridFit) -> bool {
        self.calls.push((id.to_owned(), fit));
        let changed = (self.columns, self.rows) != (fit.columns, fit.rows);
        (self.columns, self.rows) = (fit.columns, fit.rows);
        changed
    }
    fn view(&self) -> View<()> {
        let (columns, rows) = (self.columns.max(1), self.rows.max(1));
        let cell = Cell::new('x', Color::rgb(255, 255, 255), Color::rgb(0, 0, 0));
        let grid = CellGrid::new(columns, rows, vec![cell; (columns * rows) as usize])
            .unwrap()
            .font_size(20.)
            .line_height(25.);
        View::new(Node::new(Role::Window, "Window").styled(Style::column())).children(vec![
            View::new(
                Node::new(Role::Group, "Terminal")
                    .id("terminal")
                    .cell_grid(grid)
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .height(Length::Percent(1.)),
                    ),
            ),
        ])
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size / 2., size * 1.25)
    }
}

fn grid_size(list: &surface::ExtendedDisplayList) -> (u32, u32) {
    list.ops()
        .iter()
        .find_map(|op| match op {
            ExtendedPaintOp::CellGrid(paint) => Some((paint.grid().columns(), paint.grid().rows())),
            _ => None,
        })
        .expect("the grid is painted")
}

#[test]
fn the_application_learns_the_fit_and_its_rebuilt_grid_is_painted() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    let first = runtime.render_extended(800., 500., &mut Metrics).unwrap();
    // The first view could not know the size.
    assert_eq!(grid_size(&first), (1, 1));
    let fit = CellGridFit {
        columns: 80,
        rows: 20,
        cell: CellMetrics {
            width: 10.,
            height: 25.,
        },
    };
    assert_eq!(runtime.app().calls, [("terminal".to_owned(), fit)]);
    assert!(runtime.needs_frame());

    let second = runtime.render_extended(800., 500., &mut Metrics).unwrap();
    assert_eq!(grid_size(&second), (80, 20));
    // An equal fit is not reported again.
    runtime.render_extended(800., 500., &mut Metrics).unwrap();
    assert_eq!(runtime.app().calls.len(), 1);

    runtime.render_extended(405., 260., &mut Metrics).unwrap();
    assert_eq!(runtime.app().calls.len(), 2);
    assert_eq!(
        (
            runtime.app().calls[1].1.columns,
            runtime.app().calls[1].1.rows
        ),
        (40, 10)
    );
    let resized = runtime.render_extended(405., 260., &mut Metrics).unwrap();
    assert_eq!(grid_size(&resized), (40, 10));
}
