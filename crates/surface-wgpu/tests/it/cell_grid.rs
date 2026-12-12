use surface::{
    Cell, CellCursor, CellCursorShape, CellFlags, CellGrid, CellGridPaint, CellMetrics, Color,
    ExtendedDisplayList, ExtendedPaintOp, Rect, TextMeasurer,
};
use surface_wgpu::{Capture, Renderer};

const WIDTH: u32 = 200;
const HEIGHT: u32 = 120;
const VIEWPORT: Rect = Rect {
    x: 0.,
    y: 0.,
    width: WIDTH as f32,
    height: HEIGHT as f32,
};
const INK: Color = Color::rgb(255, 255, 255);
const RED: Color = Color::rgb(200, 0, 0);
const BLUE: Color = Color::rgb(0, 0, 200);
const CURSOR: Color = Color::rgb(0, 200, 0);

fn grid(third_row: &str) -> CellGrid {
    let blank = Cell::new(' ', INK, Color::TRANSPARENT);
    let mut cells = vec![blank; 18];
    // Row 0: two red cells, then a blue cell without a glyph.
    cells[0] = Cell::new('7', INK, RED);
    cells[1] = Cell::new('7', INK, RED);
    cells[4] = Cell::new('7', INK, Color::TRANSPARENT).flags(CellFlags::BOLD);
    cells[2].background = BLUE;
    // Row 1: an inverse cell and the block cursor over a glyph.
    cells[6] = Cell::new('7', RED, INK).flags(CellFlags::INVERSE);
    cells[8] = Cell::new('7', INK, Color::TRANSPARENT);
    for (cell, character) in cells[12..].iter_mut().zip(third_row.chars()) {
        cell.character = character;
    }
    CellGrid::new(6, 3, cells)
        .unwrap()
        .font_size(20.)
        .line_height(30.)
        .cursor(Some(CellCursor {
            column: 2,
            row: 1,
            shape: CellCursorShape::Block,
            color: CURSOR,
            text_color: Color::rgb(0, 0, 0),
        }))
}

fn frame(grid: CellGrid, rect: Rect, clip: Rect) -> ExtendedDisplayList {
    ExtendedDisplayList::new(
        VIEWPORT,
        vec![ExtendedPaintOp::CellGrid(
            CellGridPaint::new(grid, rect, clip).unwrap(),
        )],
    )
}

fn pixel(capture: &Capture, x: f32, y: f32) -> [u8; 4] {
    let start = ((y as u32 * capture.width + x as u32) * 4) as usize;
    capture.rgba[start..start + 4].try_into().unwrap()
}

/// Whether any pixel of the cell differs from its top-left pixel.
fn has_ink(
    capture: &Capture,
    cell: CellMetrics,
    origin: (f32, f32),
    column: u32,
    row: u32,
) -> bool {
    let left = (origin.0 + column as f32 * cell.width).round() as u32 + 1;
    let top = (origin.1 + row as f32 * cell.height).round() as u32 + 1;
    let right = (origin.0 + (column + 1) as f32 * cell.width).round() as u32 - 1;
    let bottom = (origin.1 + (row + 1) as f32 * cell.height).round() as u32 - 1;
    let first = pixel(capture, left as f32, top as f32);
    (top..bottom).any(|y| (left..right).any(|x| pixel(capture, x as f32, y as f32) != first))
}

#[test]
#[ignore = "requires a native GPU; run explicitly, never skip a missing adapter"]
fn gpu_offscreen_cell_grid_draws_cells_cursor_and_reuses_rows() {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        let adapter = Renderer::request(&instance, None)
            .await
            .expect("native GPU adapter is required");
        eprintln!("GPU evidence: {:?}", adapter.get_info());
        let mut renderer = Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
            .await
            .unwrap();
        let grid = grid("abc");
        let cell = renderer.text.cell_metrics(&grid.text_style());
        assert_eq!(cell.height, 30.);
        let origin = (10., 10.);
        let rect = Rect::new(origin.0, origin.1, 180., 100.);
        let list = frame(grid.clone(), rect, VIEWPORT);
        let capture = renderer.capture_extended(&list, WIDTH, HEIGHT, 1.).unwrap();
        let corner = |column: u32, row: u32| {
            pixel(
                &capture,
                (origin.0 + column as f32 * cell.width).round() + 1.,
                (origin.1 + row as f32 * cell.height).round() + 1.,
            )
        };
        let color = |Color(r, g, b, a): Color| [r, g, b, a];
        assert_eq!(corner(0, 0), color(RED));
        assert_eq!(corner(1, 0), color(RED));
        assert_eq!(corner(2, 0), color(BLUE));
        assert_eq!(corner(3, 0), [0, 0, 0, 255], "a transparent cell");
        assert_eq!(corner(0, 1), color(RED), "an inverse cell");
        assert_eq!(corner(2, 1), color(CURSOR), "the block cursor");
        assert_eq!(corner(1, 1), [0, 0, 0, 255]);
        for (column, row) in [
            (0, 0),
            (1, 0),
            (4, 0),
            (0, 1),
            (2, 1),
            (0, 2),
            (1, 2),
            (2, 2),
        ] {
            assert!(
                has_ink(&capture, cell, origin, column, row),
                "a glyph at column {column}, row {row}"
            );
        }
        for (column, row) in [(2, 0), (3, 0), (1, 1), (3, 2)] {
            assert!(
                !has_ink(&capture, cell, origin, column, row),
                "no glyph at column {column}, row {row}"
            );
        }

        // An equal screen and a one-row change reuse the shaped rows.
        let shaped = renderer.cell_grid_rows_shaped();
        assert_eq!(shaped, 3);
        let again = renderer.capture_extended(&list, WIDTH, HEIGHT, 1.).unwrap();
        assert_eq!(again, capture);
        assert_eq!(renderer.cell_grid_rows_shaped(), shaped);
        let changed = frame(self::grid("abd"), rect, VIEWPORT);
        let next = renderer
            .capture_extended(&changed, WIDTH, HEIGHT, 1.)
            .unwrap();
        assert_ne!(next, capture);
        assert_eq!(renderer.cell_grid_rows_shaped(), shaped + 1);

        // The ancestor clip cuts cells off.
        let clip = Rect::new(0., 0., origin.0 + cell.width, HEIGHT as f32);
        let clipped = renderer
            .capture_extended(&frame(grid, rect, clip), WIDTH, HEIGHT, 1.)
            .unwrap();
        let at = |capture: &Capture, column: u32| {
            pixel(
                capture,
                (origin.0 + column as f32 * cell.width).round() + 1.,
                origin.1 + 1.,
            )
        };
        assert_eq!(at(&clipped, 0), color(RED));
        assert_eq!(at(&clipped, 1), [0, 0, 0, 255]);

        // A fractional scale keeps cell edges on whole pixels.
        let scaled = renderer
            .capture_extended(&list, WIDTH * 3 / 2, HEIGHT * 3 / 2, 1.5)
            .unwrap();
        let edge = ((origin.0 + 2. * cell.width) * 1.5).round();
        let top = origin.1 * 1.5 + 2.;
        assert_eq!(pixel(&scaled, edge - 1., top), color(RED));
        assert_eq!(pixel(&scaled, edge, top), color(BLUE));

        if let Some(path) = std::env::var_os("SURFACE_GPU_EVIDENCE") {
            let path = std::path::PathBuf::from(path).with_file_name("gpu-cell-grid.png");
            let file = std::fs::File::create(&path).unwrap();
            let mut png = png::Encoder::new(file, scaled.width, scaled.height);
            png.set_color(png::ColorType::Rgba);
            png.set_depth(png::BitDepth::Eight);
            png.write_header()
                .unwrap()
                .write_image_data(&scaled.rgba)
                .unwrap();
            eprintln!("GPU evidence image: {}", path.display());
        }
    });
}

/// Prints the time to draw a terminal screen. It asserts nothing about time.
#[test]
#[ignore = "requires a native GPU; run explicitly, never skip a missing adapter"]
fn gpu_offscreen_cell_grid_timing() {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        let adapter = Renderer::request(&instance, None)
            .await
            .expect("native GPU adapter is required");
        eprintln!("GPU evidence: {:?}", adapter.get_info());
        let format = wgpu::TextureFormat::Bgra8UnormSrgb;
        let mut renderer = Renderer::new(&adapter, format).await.unwrap();
        for (columns, rows) in [(80u32, 24u32), (250, 70)] {
            let screen = |seed: u32, scroll: u32| {
                let cells: Vec<Cell> = (0..rows)
                    .flat_map(|row| {
                        (0..columns).map(move |column| {
                            let line = row + scroll;
                            let n = column * 7 + line * 13 + seed * (line + 1);
                            let mut cell = Cell::new(
                                char::from(b'!' + (n % 90) as u8),
                                Color::rgb(200, (n % 200) as u8 + 55, 180),
                                if (column / 9 + line).is_multiple_of(4) {
                                    Color::rgb(30, 40, (n % 120) as u8)
                                } else {
                                    Color::TRANSPARENT
                                },
                            );
                            if (column / 11).is_multiple_of(5) {
                                cell = cell.flags(CellFlags::BOLD);
                            }
                            cell
                        })
                    })
                    .collect();
                CellGrid::new(columns, rows, cells).unwrap().font_size(13.)
            };
            let cell = renderer.text.cell_metrics(&screen(0, 0).text_style());
            let scale = 2.;
            let logical = Rect::new(
                0.,
                0.,
                columns as f32 * cell.width,
                rows as f32 * cell.height,
            );
            let (width, height) = (
                (logical.width * scale).ceil() as u32,
                (logical.height * scale).ceil() as u32,
            );
            let texture = renderer.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let draw = |renderer: &mut Renderer, grid: CellGrid| {
                let list = ExtendedDisplayList::new(
                    logical,
                    vec![ExtendedPaintOp::CellGrid(
                        CellGridPaint::new(grid, logical, logical).unwrap(),
                    )],
                );
                let start = std::time::Instant::now();
                renderer
                    .render_extended(&list, &view, width, height, scale)
                    .unwrap();
                let cpu = start.elapsed();
                renderer.device.poll(wgpu::Maintain::Wait);
                (cpu, start.elapsed())
            };
            let mut report = |name: &str, mut next: Box<dyn FnMut(u32) -> CellGrid>| {
                let before = renderer.cell_grid_rows_shaped();
                let mut times: Vec<_> = (0..30).map(|i| draw(&mut renderer, next(i))).collect();
                times.sort();
                let shaped = (renderer.cell_grid_rows_shaped() - before) as f32 / 30.;
                eprintln!(
                    "cell grid timing {columns}x{rows} {width}x{height}px {name}: \
                     median submit {:?}, median with GPU wait {:?}, rows shaped per frame {shaped}",
                    times[15].0, times[15].1
                );
            };
            report("all rows new", Box::new(|i| screen(i + 1, 0)));
            let same = screen(100, 0);
            report("unchanged", Box::new(move |_| same.clone()));
            report("scroll by one row", Box::new(|i| screen(0, i + 1000)));
            report(
                "cursor moves",
                Box::new(|i| {
                    screen(100, 0).cursor(Some(CellCursor {
                        column: i % columns,
                        row: 0,
                        shape: CellCursorShape::Bar,
                        color: Color::rgb(255, 255, 255),
                        text_color: Color::rgb(0, 0, 0),
                    }))
                }),
            );
        }
    });
}
