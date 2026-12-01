use std::{error::Error, fs::File, path::Path};
use surface::{Rect, Role};
use surface_app::{Application, Modifiers, Runtime, ScrollInput};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

const IDS: [(&str, &str); 4] = [
    ("progress-linear-flat", "線形進度"),
    ("progress-linear-wavy", "波形線形進度"),
    ("progress-circular-flat", "圓形進度"),
    ("progress-circular-wavy", "波形圓形進度"),
];
fn save(capture: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&capture.rgba)?;
    Ok(())
}
fn render(
    runtime: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    width: u32,
) -> Result<Capture, Box<dyn Error>> {
    let display = runtime.render_extended(width as f32, 480., &mut renderer.text)?;
    Ok(renderer.capture_extended(&display, width, 480, 1.)?)
}
fn bounds(runtime: &Runtime<Gallery>, id: &str) -> (Rect, Rect) {
    let n = runtime.dom().by_id(id).expect("node");
    let computed = &runtime.computed().expect("computed").nodes[n.index()];
    (computed.bounds, computed.clip)
}
fn rect(r: Rect) -> [f32; 4] {
    [r.x, r.y, r.width, r.height]
}
fn visible((b, c): (Rect, Rect), width: u32) -> bool {
    b.width > 0.
        && b.height > 0.
        && b.x >= 0.
        && b.y >= 0.
        && b.x + b.width <= width as f32
        && b.y + b.height <= 480.
        && b.x >= c.x - 0.5
        && b.y >= c.y - 0.5
        && b.x + b.width <= c.x + c.width + 0.5
        && b.y + b.height <= c.y + c.height + 0.5
}
fn main() -> Result<(), Box<dyn Error>> {
    let arg = std::env::args().nth(1).expect("new output directory");
    let out = Path::new(&arg);
    std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut cases = Vec::new();
    for width in [320u32, 260] {
        for known in [true, false] {
            let mut runtime = Runtime::new(Gallery::default())?;
            render(&mut runtime, &mut renderer, width)?;
            for id in [
                "section-1",
                "progress-demo-show",
                "theme",
                "progress-rtl",
                "progress-scale",
            ] {
                assert!(runtime.activate(id)?, "activation failed: {id}");
                render(&mut runtime, &mut renderer, width)?;
            }
            if !known {
                assert!(runtime.activate("progress-mode-unknown")?);
                render(&mut runtime, &mut renderer, width)?;
            }
            assert!(runtime.app().dark);
            assert_eq!(runtime.app().text_scale(), 2.);
            for id in [
                "progress-rtl",
                "progress-scale",
                if known {
                    "progress-mode-known"
                } else {
                    "progress-mode-unknown"
                },
            ] {
                let index = runtime.dom().by_id(id).expect("control");
                let n = runtime.dom().get(index)?;
                assert!(
                    n.is_checked() == Some(true) || n.is_selected() == Some(true),
                    "selection differs: {id}"
                );
            }
            let mut semantics = Vec::new();
            for (id, name) in IDS {
                let index = runtime.dom().by_id(id).expect("indicator");
                let n = runtime.dom().get(index)?;
                assert_eq!(n.role(), Role::Progress);
                assert_eq!(n.name(), name);
                assert!(!n.is_focusable());
                let value = n.range_value();
                if known {
                    let v = value.expect("known range");
                    assert_eq!((v.min, v.max, v.value), (0., 1., 0.25));
                } else {
                    assert!(value.is_none());
                }
                semantics.push(serde_json::json!({"id":id,"name":name,"role":"Progress","focusable":false,"range":if known {Some([0.,1.,0.25])} else {None}}));
            }
            let target = "progress-circular-wavy";
            let before = bounds(&runtime, target);
            let linear_width = bounds(&runtime, "progress-linear-flat").0.width;
            let start = runtime
                .scroll_metrics("surface-page")
                .expect("page scroll metrics")
                .offset
                .1;
            let label = if known { "known" } else { "unknown" };
            let first = format!("{width}-{label}-before.png");
            save(
                &render(&mut runtime, &mut renderer, width)?,
                &out.join(&first),
            )?;
            assert!(
                !visible(before, width),
                "target already visible before scroll"
            );
            let mut wheel = Vec::new();
            for _ in 0..30 {
                let accepted = runtime.dispatch_scroll_input(ScrollInput {
                    position: (160., 440.),
                    delta: (0., 60.),
                    modifiers: Modifiers::default(),
                })?;
                render(&mut runtime, &mut renderer, width)?;
                let offset = runtime
                    .scroll_metrics("surface-page")
                    .expect("page scroll metrics")
                    .offset
                    .1;
                wheel.push(serde_json::json!({"accepted":accepted,"offset":offset,"bounds":rect(bounds(&runtime,target).0)}));
                if visible(bounds(&runtime, target), width) {
                    break;
                }
            }
            let after = bounds(&runtime, target);
            let end = runtime
                .scroll_metrics("surface-page")
                .expect("page scroll metrics")
                .offset
                .1;
            assert!(
                visible(after, width) && end > start && after.0.y < before.0.y,
                "wheel did not reveal target"
            );
            let last = format!("{width}-{label}-after.png");
            save(
                &render(&mut runtime, &mut renderer, width)?,
                &out.join(&last),
            )?;
            cases.push(serde_json::json!({"viewport":[width,480],"dark":true,"rtl":true,"text_scale":2,"known":known,"wheel_position":[160,440],"wheel_delta":[0,60],"scroll_before":start,"scroll_after":end,"before_bounds":rect(before.0),"after_bounds":rect(after.0),"after_clip":rect(after.1),"linear_width":linear_width,"wheel":wheel,"semantics":semantics,"before_png":first,"after_png":last}));
        }
    }
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"cases":cases}),
        )?,
    )?;
    Ok(())
}
