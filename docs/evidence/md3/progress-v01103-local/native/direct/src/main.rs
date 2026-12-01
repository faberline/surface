use std::{error::Error, fs::File, path::Path};

use surface::{Color, Node, Role, Style};
use surface_app::{Application, Runtime, View};
use surface_material::{
    ProgressIndicatorColors, ProgressIndicatorOptions, ProgressShape, ProgressState, Theme,
};
use surface_wgpu::{Capture, Renderer};

const DEFAULT: &str = "progress-default-track";
const CUSTOM: &str = "progress-explicit-track";

struct Probe {
    theme: Theme,
    active: Color,
    track: Color,
    elapsed: f64,
    reduced: bool,
}

impl Application for Probe {
    type Message = ();

    fn update(&mut self, _: Self::Message) {}

    fn view(&self) -> View<Self::Message> {
        let circle = |id, track| {
            self.theme.circular_progress_indicator_with_colors(
                ProgressIndicatorOptions {
                    id,
                    name: "Unknown circular progress",
                    state: ProgressState::Indeterminate,
                    shape: ProgressShape::Flat,
                    elapsed_ms: self.elapsed,
                    reduced_motion: self.reduced,
                },
                ProgressIndicatorColors {
                    active: Some(self.active),
                    track,
                },
            )
        };
        View::new(Node::new(Role::Group, "Flat circles").styled(
            Style::row()
                .padding(16.)
                .gap(24.)
                .background(self.theme.colors.surface),
        ))
        .children([circle(DEFAULT, None), circle(CUSTOM, Some(self.track))])
    }
}

fn save(capture: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&capture.rgba)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = std::env::args().nth(1).expect("output directory");
    let out = Path::new(&out);
    std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut measurements = Vec::new();
    for (theme_name, dark, active, track) in [
        ("light", false, [0, 96, 80], [178, 223, 219]),
        ("dark", true, [128, 219, 195], [76, 113, 108]),
    ] {
        for (phase, elapsed, reduced) in [
            ("normal-0", 0., false),
            ("normal-900", 900., false),
            ("reduced-0", 0., true),
            ("reduced-900", 900., true),
        ] {
            let mut runtime = Runtime::new(Probe {
                theme: if dark { Theme::dark() } else { Theme::light() },
                active: Color::rgb(active[0], active[1], active[2]),
                track: Color::rgb(track[0], track[1], track[2]),
                elapsed,
                reduced,
            })?;
            let display = runtime.render_extended(168., 72., &mut renderer.text)?;
            let capture = renderer.capture_extended(&display, 168, 72, 1.)?;
            let png = format!("{theme_name}-{phase}.png");
            save(&capture, &out.join(&png))?;
            let samples: Vec<_> = [DEFAULT, CUSTOM]
                .into_iter()
                .map(|sample| {
                    let id = runtime.dom().by_id(sample).expect("progress node");
                    let node = runtime.dom().get(id).expect("node by id");
                    assert_eq!(node.role(), Role::Progress);
                    assert!(node.range_value().is_none());
                    let bounds = runtime.computed().unwrap().nodes[id.index()].bounds;
                    [bounds.x, bounds.y, bounds.width, bounds.height]
                })
                .collect();
            measurements.push(serde_json::json!({
                "theme":theme_name,"phase":phase,"clock_ms":elapsed,"reduced":reduced,
                "active":active,"track":track,"bounds":samples,"png":png
            }));
        }
    }
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"frames":measurements}),
        )?,
    )?;
    Ok(())
}
