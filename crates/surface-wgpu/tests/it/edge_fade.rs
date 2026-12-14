use surface::{
    Cell, CellFlags, CellGrid, CellGridPaint, Color, Corners, EdgeFade, ExtendedDisplayList,
    ExtendedPaintOp, PaintOp, PathFill, RasterImage, RasterPaint, Rect,
};
use surface_wgpu::{Capture, ExtendedRenderError, Renderer};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 96;
const VIEWPORT: Rect = Rect {
    x: 0.,
    y: 0.,
    width: WIDTH as f32,
    height: HEIGHT as f32,
};

fn pixel(capture: &Capture, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * capture.width + x) * 4) as usize;
    capture.pixels[i..i + 4].try_into().unwrap()
}

fn quad(rect: Rect, color: Color) -> ExtendedPaintOp {
    PaintOp::Quad {
        rect,
        clip: VIEWPORT,
        radius: 0.,
        color,
    }
    .into()
}

fn striped_background() -> Vec<ExtendedPaintOp> {
    // Two distinct horizontal tonal bands so a single-color overlay could never match.
    vec![
        quad(Rect::new(0., 0., WIDTH as f32, 48.), Color::rgb(20, 40, 70)),
        quad(
            Rect::new(0., 48., WIDTH as f32, 48.),
            Color::rgb(70, 30, 50),
        ),
    ]
}

#[test]
#[ignore = "requires a native GPU; run explicitly, never skip a missing adapter"]
fn gpu_offscreen_edge_fade_masks_content_over_striped_background_and_nested_rounded_clips() {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&Default::default());
        let adapter = Renderer::request(&instance, None).await.unwrap();
        let mut renderer = Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
            .await
            .unwrap();

        let container = Rect::new(16., 12., 128., 72.);
        let content_color = Color::rgb(240, 220, 40);

        // Build content spanning all paint lanes: solid quad, vector path, raster image, CellGrid.
        let path_fill = PathFill::new(
            surface::FillContour::new(
                [[16., 12.], [144., 12.], [144., 28.], [16., 28.]],
                content_color,
            )
            .unwrap(),
            container,
            container,
        );
        let raster_img = RasterImage::new(
            2,
            2,
            [content_color.0, content_color.1, content_color.2, 255].repeat(4),
        )
        .unwrap();
        let raster = RasterPaint::new(
            raster_img,
            Rect::new(16., 30., 128., 16.),
            container,
            Corners::ZERO,
        )
        .unwrap();
        let cell = Cell {
            character: ' ',
            foreground: content_color,
            background: content_color,
            flags: CellFlags::default(),
        };
        let grid = CellGrid::new(16, 1, vec![cell; 16]).unwrap();
        let grid_paint =
            CellGridPaint::new(grid, Rect::new(16., 50., 128., 16.), container).unwrap();

        let content = vec![
            ExtendedPaintOp::FillPath(path_fill),
            ExtendedPaintOp::Raster(raster),
            ExtendedPaintOp::CellGrid(grid_paint),
            quad(Rect::new(16., 68., 128., 16.), content_color),
        ];

        // 1. Baseline without edge fade.
        let mut baseline_ops = striped_background();
        baseline_ops.extend(content.clone());
        let baseline = renderer
            .capture_extended(
                &ExtendedDisplayList::new(VIEWPORT, baseline_ops),
                WIDTH,
                HEIGHT,
                1.,
            )
            .unwrap();

        // 2. Both left and right edges faded by 24px over the two-tone striped background.
        let mut faded_ops = striped_background();
        faded_ops.push(ExtendedPaintOp::BeginEdgeFade {
            rect: container,
            clip: container,
            fade: EdgeFade::horizontal(24., 24.),
        });
        faded_ops.extend(content.clone());
        faded_ops.push(ExtendedPaintOp::EndEdgeFade);
        let faded = renderer
            .capture_extended(
                &ExtendedDisplayList::new(VIEWPORT, faded_ops),
                WIDTH,
                HEIGHT,
                1.,
            )
            .unwrap();

        // Check every lane (path y=20, raster y=38, cell_grid y=56, quad y=76).
        // Top two rows sit over bg (20,40,70); bottom two rows sit over bg (70,30,50).
        for y in [20u32, 38, 56, 76] {
            // Center pixel (x=80) is untouched by 24px edge fade.
            let center_base = pixel(&baseline, 80, y);
            let center_fade = pixel(&faded, 80, y);
            assert!(
                center_base
                    .iter()
                    .zip(&center_fade)
                    .all(|(a, b)| a.abs_diff(*b) <= 1),
                "center changed at y={y}: {center_base:?} vs {center_fade:?}"
            );

            // Left fade ramp at x=17 (near 0%), x=28 (50%), x=39 (near 100%): red channel increases monotonically.
            let l_near = pixel(&faded, 17, y)[0];
            let l_mid = pixel(&faded, 28, y)[0];
            let l_far = pixel(&faded, 39, y)[0];
            assert!(
                l_near < l_mid && l_mid < l_far,
                "left fade not monotonic at y={y}: {l_near} < {l_mid} < {l_far}"
            );

            // Right fade ramp at x=121 (near 100%), x=132 (50%), x=142 (near 0%): red channel decreases monotonically.
            let r_far = pixel(&faded, 121, y)[0];
            let r_mid = pixel(&faded, 132, y)[0];
            let r_near = pixel(&faded, 142, y)[0];
            assert!(
                r_far > r_mid && r_mid > r_near,
                "right fade not monotonic at y={y}: {r_far} > {r_mid} > {r_near}"
            );
        }

        // 3. Scrolled-to-start (left=0, right=24): left edge stays crisp, right edge fades.
        let mut right_only_ops = striped_background();
        right_only_ops.push(ExtendedPaintOp::BeginEdgeFade {
            rect: container,
            clip: container,
            fade: EdgeFade::horizontal(0., 24.),
        });
        right_only_ops.extend(content.clone());
        right_only_ops.push(ExtendedPaintOp::EndEdgeFade);
        let right_only = renderer
            .capture_extended(
                &ExtendedDisplayList::new(VIEWPORT, right_only_ops),
                WIDTH,
                HEIGHT,
                1.,
            )
            .unwrap();
        let left_edge_base = pixel(&baseline, 17, 76);
        let left_edge_right_only = pixel(&right_only, 17, 76);
        assert!(
            left_edge_base
                .iter()
                .zip(&left_edge_right_only)
                .all(|(a, b)| a.abs_diff(*b) <= 1),
            "left=0 still faded at x=17: {left_edge_base:?} vs {left_edge_right_only:?}"
        );
        assert!(pixel(&right_only, 132, 76)[0] < pixel(&right_only, 80, 76)[0]);

        // 4. Nested rounded clip + edge fade: corner is clipped to background AND interior edge fades.
        let mut nested_ops = striped_background();
        nested_ops.push(ExtendedPaintOp::BeginRoundedClip {
            rect: container,
            clip: container,
            radius: 16.,
        });
        nested_ops.push(ExtendedPaintOp::BeginEdgeFade {
            rect: container,
            clip: container,
            fade: EdgeFade::horizontal(24., 24.),
        });
        nested_ops.extend(content);
        nested_ops.push(ExtendedPaintOp::EndEdgeFade);
        nested_ops.push(ExtendedPaintOp::EndRoundedClip);
        let nested = renderer
            .capture_extended(
                &ExtendedDisplayList::new(VIEWPORT, nested_ops),
                WIDTH,
                HEIGHT,
                1.,
            )
            .unwrap();
        // Top-left corner (17, 13) is outside the 16px rounded corner -> background color (20, 40, 70).
        assert_eq!(pixel(&nested, 17, 13), [20, 40, 70, 255]);
        // Mid-height left ramp still fades smoothly.
        assert!(pixel(&nested, 28, 76)[0] < pixel(&nested, 80, 76)[0]);

        // 5. Invalid edge fade op is rejected cleanly.
        let invalid = ExtendedDisplayList::new(
            VIEWPORT,
            vec![
                ExtendedPaintOp::BeginEdgeFade {
                    rect: container,
                    clip: container,
                    fade: EdgeFade::new(-1., 0., 0., 0.),
                },
                ExtendedPaintOp::EndEdgeFade,
            ],
        );
        assert!(matches!(
            renderer.capture_extended(&invalid, WIDTH, HEIGHT, 1.),
            Err(ExtendedRenderError::InvalidPaintTransform(_))
        ));
    });
}
