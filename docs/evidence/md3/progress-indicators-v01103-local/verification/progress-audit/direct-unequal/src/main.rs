use std::{error::Error, fs::File, path::Path};
use surface::{Color, Length, Node, Role, Style};
use surface_app::{Application, Runtime, View};
use surface_material::{
    shape::LayoutDirection, ProgressIndicatorColors, ProgressIndicatorOptions,
    ProgressIndicatorThickness, ProgressShape, ProgressState, Theme,
};
use surface_wgpu::{Capture, Renderer};

const ACTIVE: [u8; 3] = [0, 148, 113];
const TRACK: [u8; 3] = [224, 161, 27];

struct Probe {
    theme: Theme,
    thickness: ProgressIndicatorThickness,
}

impl Application for Probe {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn view(&self) -> View<()> {
        let options = |id| ProgressIndicatorOptions {
            id,
            name: "Transfer",
            state: ProgressState::Determinate(0.25),
            shape: ProgressShape::Flat,
            elapsed_ms: 0.,
            reduced_motion: true,
        };
        let colors = ProgressIndicatorColors {
            active: Some(Color::rgb(ACTIVE[0], ACTIVE[1], ACTIVE[2])),
            track: Some(Color::rgb(TRACK[0], TRACK[1], TRACK[2])),
        };
        let linear = self.theme.linear_progress_indicator_with_style(
            options("linear"),
            120.,
            LayoutDirection::LeftToRight,
            colors,
            self.thickness,
        );
        let circular = self.theme.circular_progress_indicator_with_style(
            options("circular"),
            colors,
            self.thickness,
        );
        let spacer =
            View::new(Node::new(Role::Group, "").styled(Style::default().height(Length::Px(16.))));
        View::new(
            Node::new(Role::Group, "Probe").styled(
                Style::column()
                    .padding(16.)
                    .background(self.theme.colors.surface),
            ),
        )
        .children([linear, spacer, circular])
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
    let output = std::env::args().nth(1).expect("new output directory");
    let output = Path::new(&output);
    std::fs::create_dir(output)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut cases = Vec::new();
    for (scheme, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        for (active, track) in [(8., 4.), (4., 8.)] {
            let mut runtime = Runtime::new(Probe {
                theme,
                thickness: ProgressIndicatorThickness { active, track },
            })?;
            let display = runtime.render_extended(160., 96., &mut renderer.text)?;
            let capture = renderer.capture_extended(&display, 160, 96, 1.)?;
            let png = format!("{scheme}-{active}-{track}.png");
            save(&capture, &output.join(&png))?;
            let mut specimens = serde_json::Map::new();
            for id in ["linear", "circular"] {
                let index = runtime.dom().by_id(id).expect("progress node");
                let node = runtime.dom().get(index).expect("node");
                let value = node.range_value().expect("determinate range");
                assert_eq!((node.role(), node.name()), (Role::Progress, "Transfer"));
                assert_eq!((value.min, value.max, value.value), (0., 1., 0.25));
                let b = runtime.computed().unwrap().nodes[index.index()].bounds;
                specimens.insert(
                    id.to_owned(),
                    serde_json::json!({
                        "bounds": [b.x, b.y, b.width, b.height],
                        "role": "Progress",
                        "name": node.name(),
                        "range": [value.min, value.max, value.value],
                    }),
                );
            }
            cases.push(serde_json::json!({
                "scheme": scheme, "active_dp": active, "track_dp": track,
                "active_rgb": ACTIVE, "track_rgb": TRACK, "specimens": specimens, "png": png,
            }));
        }
    }
    std::fs::write(
        output.join("report.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter": format!("{:?}", adapter.get_info()),
            "cases": cases,
        }))?,
    )?;
    Ok(())
}
