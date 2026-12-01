use std::{error::Error, fs::File, path::Path};
use surface::{Color, Node, Role, Style};
use surface_app::{Application, Runtime, View};
use surface_material::{ProgressIndicatorColors, ProgressIndicatorOptions, ProgressShape, ProgressState, Theme};
use surface_wgpu::{Capture, Renderer};

const CASES: [(&str, &str, bool, bool, bool); 6] = [
    ("unknown-linear-flat", "Unknown linear flat", false, false, false),
    ("unknown-linear-wavy", "Unknown linear wavy", false, true, false),
    ("unknown-circular-flat", "Unknown circular flat", true, false, false),
    ("unknown-circular-wavy", "Unknown circular wavy", true, true, false),
    ("known-linear-wavy", "Known linear wavy", false, true, true),
    ("known-circular-wavy", "Known circular wavy", true, true, true),
];
struct Probe { theme: Theme, active: Color, track: Color, elapsed: f64, reduced: bool }
impl Application for Probe {
    type Message = ();
    fn update(&mut self, _: Self::Message) {}
    fn view(&self) -> View<Self::Message> {
        let children = CASES.into_iter().map(|(id,name,circular,wavy,known)| {
            let options = ProgressIndicatorOptions { id, name, state: if known { ProgressState::Determinate(0.25) } else { ProgressState::Indeterminate }, shape: if wavy { ProgressShape::Wavy } else { ProgressShape::Flat }, elapsed_ms: self.elapsed, reduced_motion: self.reduced };
            let colors = ProgressIndicatorColors { active: Some(self.active), track: Some(self.track) };
            if circular { self.theme.circular_progress_indicator_with_colors(options, colors) }
            else { self.theme.linear_progress_indicator_with_colors(options, 240., surface_material::shape::LayoutDirection::LeftToRight, colors) }
        });
        View::new(Node::new(Role::Group, "Progress timing").styled(Style::column().padding(16.).gap(12.).background(self.theme.colors.surface))).children(children)
    }
}
fn save(capture: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&capture.rgba)?; Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let out = std::env::args().nth(1).expect("new output directory"); let out = Path::new(&out); std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, ..Default::default() });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let mut renderer = pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut frames = Vec::new();
    for (theme_name, dark, active, track) in [("light", false, [0,96,80], [178,223,219]), ("dark", true, [128,219,195], [76,113,108])] {
        for (phase, elapsed, reduced) in [("normal-320",320.,false),("normal-840",840.,false),("reduced-320",320.,true),("reduced-840",840.,true)] {
            let mut runtime = Runtime::new(Probe { theme: if dark {Theme::dark()} else {Theme::light()}, active: Color::rgb(active[0],active[1],active[2]), track: Color::rgb(track[0],track[1],track[2]), elapsed, reduced })?;
            let display=runtime.render_extended(320., 320., &mut renderer.text)?;
            let capture=renderer.capture_extended(&display,320,320,1.)?;
            let png=format!("{theme_name}-{phase}.png"); save(&capture,&out.join(&png))?;
            let mut specimens=Vec::new();
            for (id, name, circular, wavy, known) in CASES {
                let index=runtime.dom().by_id(id).expect("progress node"); let node=runtime.dom().get(index).expect("node by id");
                assert_eq!(node.role(),Role::Progress); assert_eq!(node.name(),name);
                let range=node.range_value();
                if known { let range=range.expect("known range"); assert_eq!((range.min,range.max,range.value),(0.,1.,0.25)); }
                else { assert!(range.is_none(),"unknown range must be absent"); }
                let b=runtime.computed().unwrap().nodes[index.index()].bounds;
                assert!(b.x>=0. && b.y>=0. && b.width>0. && b.height>0. && b.x+b.width<=320. && b.y+b.height<=320.);
                specimens.push(serde_json::json!({"id":id,"name":name,"role":"Progress","known":known,"range":if known {Some([0.,1.,0.25])} else {None},"circular":circular,"wavy":wavy,"bounds":[b.x,b.y,b.width,b.height]}));
            }
            frames.push(serde_json::json!({"theme":theme_name,"phase":phase,"clock_ms":elapsed,"reduced":reduced,"active":active,"track":track,"specimens":specimens,"png":png}));
        }
    }
    std::fs::write(out.join("report.json"),serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"frames":frames}))?)?; Ok(())
}
