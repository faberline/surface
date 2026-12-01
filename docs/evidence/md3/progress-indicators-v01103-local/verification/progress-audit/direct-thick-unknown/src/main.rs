use std::{error::Error, fs::File, path::Path};
use surface::{Color, Node, Role, Style};
use surface_app::{Application, Runtime, View};
use surface_material::{ProgressIndicatorColors, ProgressIndicatorOptions, ProgressIndicatorThickness, ProgressShape, ProgressState, Theme};
use surface_wgpu::{Capture, Renderer};

struct Probe { theme: Theme, active: Color }
impl Application for Probe {
    type Message = ();
    fn update(&mut self, _: Self::Message) {}
    fn view(&self) -> View<Self::Message> {
        let options=ProgressIndicatorOptions { id:"unknown-flat-eight", name:"Unknown flat progress", state:ProgressState::Indeterminate, shape:ProgressShape::Flat, elapsed_ms:900., reduced_motion:false };
        let colors=ProgressIndicatorColors { active:Some(self.active), track:None };
        let thickness=ProgressIndicatorThickness { active:8., track:8. };
        let progress=self.theme.circular_progress_indicator_with_style(options,colors,thickness);
        View::new(Node::new(Role::Group,"Probe").styled(Style::column().padding(16.).background(self.theme.colors.surface))).children([progress])
    }
}
fn save(capture:&Capture,path:&Path)->Result<(),Box<dyn Error>> {
    let mut encoder=png::Encoder::new(File::create_new(path)?,capture.width,capture.height);
    encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&capture.rgba)?; Ok(())
}
fn main()->Result<(),Box<dyn Error>> {
    let out=std::env::args().nth(1).expect("new output directory"); let out=Path::new(&out); std::fs::create_dir(out)?;
    let instance=wgpu::Instance::new(&wgpu::InstanceDescriptor { backends:wgpu::Backends::PRIMARY,..Default::default() });
    let adapter=pollster::block_on(Renderer::request(&instance,None))?;
    let mut renderer=pollster::block_on(Renderer::new(&adapter,wgpu::TextureFormat::Rgba8Unorm))?;
    let mut frames=Vec::new();
    for (name,dark,active) in [("light",false,[0,96,80]),("dark",true,[128,219,195])] {
        let mut runtime=Runtime::new(Probe { theme:if dark {Theme::dark()} else {Theme::light()}, active:Color::rgb(active[0],active[1],active[2]) })?;
        let display=runtime.render_extended(72.,72.,&mut renderer.text)?;
        let capture=renderer.capture_extended(&display,72,72,1.)?;
        let png=format!("{name}-900.png"); save(&capture,&out.join(&png))?;
        let index=runtime.dom().by_id("unknown-flat-eight").expect("progress node"); let node=runtime.dom().get(index).expect("node");
        assert_eq!(node.role(),Role::Progress); assert_eq!(node.name(),"Unknown flat progress"); assert!(node.range_value().is_none());
        let b=runtime.computed().unwrap().nodes[index.index()].bounds;
        assert_eq!((b.x,b.y,b.width,b.height),(16.,16.,40.,40.));
        frames.push(serde_json::json!({"theme":name,"elapsed_ms":900,"reduced_motion":false,"role":"Progress","name":"Unknown flat progress","range":null,"active":active,"bounds":[b.x,b.y,b.width,b.height],"png":png}));
    }
    std::fs::write(out.join("report.json"),serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"frames":frames}))?)?; Ok(())
}
