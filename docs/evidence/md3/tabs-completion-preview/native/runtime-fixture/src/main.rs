use std::{error::Error, fs::File, path::Path};
use surface::{Color, Rect};
use surface_app::{DisplayContrast, EditKey, Event, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn node<'a>(r: &'a Runtime<Gallery>, id: &str) -> &'a surface::Node {
    r.dom().get(r.dom().by_id(id).expect("missing id")).unwrap()
}
fn bounds(r: &Runtime<Gallery>, id: &str) -> Rect {
    let n = r.dom().by_id(id).expect("missing id");
    r.computed().unwrap().nodes[n.index()].bounds
}
fn rgba(c: Color) -> [u8;4] { [c.0,c.1,c.2,c.3] }
fn frame(r: &mut Runtime<Gallery>, renderer: &mut Renderer, w: u32, h: u32) -> Result<Capture> {
    let list = r.render_extended(w as f32,h as f32,&mut renderer.text)?;
    Ok(renderer.capture_extended(&list,w,h,1.)?)
}
fn save(c: &Capture, path: &Path) -> Result<()> {
    let mut encoder=png::Encoder::new(File::create(path)?,c.width,c.height);
    encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&c.rgba)?; Ok(())
}
fn click(r: &mut Runtime<Gallery>, id: &str) -> Result<(f32,f32)> {
    let b=bounds(r,id); let x=b.x+b.width/2.; let y=b.y+b.height/2.;
    r.dispatch(Event::PointerMove{x,y})?; r.dispatch(Event::PointerDown{x,y})?; r.dispatch(Event::PointerUp{x,y})?;
    Ok((x,y))
}
fn main() -> Result<()> {
    let args:Vec<_>=std::env::args().collect(); let out=Path::new(args.get(1).expect("output path"));
    std::fs::create_dir(out)?;
    let instance=wgpu::Instance::new(&wgpu::InstanceDescriptor{backends:wgpu::Backends::PRIMARY,..Default::default()});
    let adapter=pollster::block_on(Renderer::request(&instance,None))?;
    let info=format!("{:?}",adapter.get_info());
    let mut renderer=pollster::block_on(Renderer::new(&adapter,wgpu::TextureFormat::Rgba8Unorm))?;
    let mut reports=Vec::new();
    for (profile,w,h,compact) in [("wide-light",960,800,false),("compact-dark-rtl",320,960,true)] {
        let mut r=Runtime::new(Gallery::default())?; r.set_reduced_motion(true);
        r.set_display_contrast(DisplayContrast::Increased)?;
        frame(&mut r,&mut renderer,w,h)?;
        r.activate("section-0")?; frame(&mut r,&mut renderer,w,h)?;
        r.activate("tabs-demo-show")?; frame(&mut r,&mut renderer,w,h)?;
        if compact { for id in ["tabs-demo-theme","tabs-demo-rtl","tabs-demo-large"] { r.activate(id)?; frame(&mut r,&mut renderer,w,h)?; } }
        assert_eq!(node(&r,"tabs-demo-overview").is_selected(),Some(true));
        let before=frame(&mut r,&mut renderer,w,h)?; save(&before,&out.join(format!("{profile}-initial.png")))?;
        let primary=rgba(node(&r,"tabs-demo-primary").style().background);
        let disabled=click(&mut r,"tabs-demo-lock")?; frame(&mut r,&mut renderer,w,h)?;
        assert_eq!(node(&r,"tabs-demo-overview").is_selected(),Some(true));
        assert_eq!(node(&r,"tabs-demo-activity").is_selected(),Some(false));
        let enabled=click(&mut r,"tabs-demo-activity")?; let selected=frame(&mut r,&mut renderer,w,h)?;
        assert_eq!(node(&r,"tabs-demo-activity").is_selected(),Some(true));
        assert_eq!(node(&r,"tabs-demo-overview").is_selected(),Some(false));
        assert_eq!(node(&r,"tabs-demo-activity").tab_controls_target(),Some("tabs-demo-activity-panel"));
        assert!(r.dom().by_id("tabs-demo-activity-panel").is_some());
        save(&selected,&out.join(format!("{profile}-selected.png")))?;
        // Pointer focus is now on Activity. Manual arrow moves focus without selection.
        r.dispatch(Event::Edit{key:if compact {EditKey::Right}else{EditKey::Left},extend:false,by_word:false})?;
        let keyboard=frame(&mut r,&mut renderer,w,h)?;
        assert_eq!(r.focused(),Some("tabs-demo-overview"));
        assert_eq!(node(&r,"tabs-demo-activity").is_selected(),Some(true));
        save(&keyboard,&out.join(format!("{profile}-keyboard.png")))?;
        reports.push(serde_json::json!({"profile":profile,"viewport":[w,h],"primary_background":primary,"disabled_point":disabled,"enabled_point":enabled,"selected":"tabs-demo-activity","focus":"tabs-demo-overview","panel":"tabs-demo-activity-panel"}));
    }
    std::fs::write(out.join("report.json"),serde_json::to_vec_pretty(&serde_json::json!({"adapter":info,"contrast":"increased","profiles":reports}))?)?;
    Ok(())
}
