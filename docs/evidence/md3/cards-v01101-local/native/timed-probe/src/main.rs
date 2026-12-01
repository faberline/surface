use std::{error::Error, fs::File, path::Path};
use surface::Rect;
use surface_app::{Event, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn node<'a>(r: &'a Runtime<Gallery>, id: &str) -> &'a surface::Node {
    r.dom().get(r.dom().by_id(id).expect("missing node")).unwrap()
}
fn bounds(r: &Runtime<Gallery>, id: &str) -> Rect {
    let n = r.dom().by_id(id).expect("missing node");
    r.computed().unwrap().nodes[n.index()].bounds
}
fn render(r: &mut Runtime<Gallery>, renderer: &mut Renderer, w: u32, h: u32, t: f64) -> Result<Capture> {
    r.set_time(t);
    let list = r.render_extended(w as f32, h as f32, &mut renderer.text)?;
    Ok(renderer.capture_extended(&list, w, h, 1.)?)
}
fn save(c: &Capture, out: &Path) -> Result<()> {
    let mut e = png::Encoder::new(File::create_new(out)?, c.width, c.height);
    e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&c.rgba)?; Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let out = Path::new(args.get(1).expect("output directory"));
    std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, ..Default::default() });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let info = format!("{:?}", adapter.get_info());
    let mut renderer = pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut reports = Vec::new();
    for (label, w, h, reduced) in [("wide-light", 960, 800, false), ("compact-dark-rtl-200", 320, 960, true)] {
        let mut r = Runtime::new(Gallery::default())?;
        r.set_reduced_motion(reduced);
        render(&mut r, &mut renderer, w, h, 0.)?;
        assert!(r.activate("section-3")?);
        render(&mut r, &mut renderer, w, h, 0.)?;
        assert!(r.activate("card-demo-show")?);
        render(&mut r, &mut renderer, w, h, 0.)?;
        // The kind controls are generated from KINDS, including card-filled.
        assert!(r.activate("card-filled")?);
        render(&mut r, &mut renderer, w, h, 0.)?;
        assert_eq!(node(&r,"card-filled").is_selected(), Some(true));
        assert_eq!(node(&r,"card-elevated").is_selected(), Some(false));
        if reduced {
            for id in ["card-theme", "card-direction", "card-large-text"] {
                assert!(r.activate(id)?);
                render(&mut r, &mut renderer, w, h, 0.)?;
                assert_eq!(node(&r,id).is_selected(), Some(true));
            }
        }
        let card = bounds(&r, "card-primary");
        let clip = bounds(&r, "card-demo-scroll");
        if card.y < clip.y || card.y + card.height > clip.y + clip.height {
            let x = clip.x + clip.width / 2.; let y = clip.y + clip.height / 2.;
            r.dispatch(Event::Scroll { x, y, delta_x: 0., delta_y: card.y + card.height / 2. - y })?;
            render(&mut r, &mut renderer, w, h, 0.)?;
        }
        let b = bounds(&r, "card-primary"); let clip = bounds(&r,"card-demo-scroll");
        assert!(b.x >= clip.x - 0.75 && b.y >= clip.y - 0.75 && b.x+b.width <= clip.x+clip.width+0.75 && b.y+b.height <= clip.y+clip.height+0.75, "card not fully revealed: {b:?} in {clip:?}");
        let (x,y) = (b.x + 8., b.y + b.height / 2.);
        let support = "card-primary-supporting";
        assert_eq!(node(&r,support).text_value(), Some("查看兩天的健行安排。"));
        save(&render(&mut r, &mut renderer, w, h, 0.)?, &out.join(format!("{label}-baseline.png")))?;
        r.dispatch(Event::PointerDown { x, y })?;
        save(&render(&mut r, &mut renderer, w, h, 0.)?, &out.join(format!("{label}-start.png")))?;
        save(&render(&mut r, &mut renderer, w, h, 46.)?, &out.join(format!("{label}-early.png")))?;
        save(&render(&mut r, &mut renderer, w, h, 300.)?, &out.join(format!("{label}-held.png")))?;
        assert_eq!(node(&r,support).text_value(), Some("查看兩天的健行安排。"));
        r.dispatch(Event::PointerUp { x, y })?;
        save(&render(&mut r, &mut renderer, w, h, 300.)?, &out.join(format!("{label}-release.png")))?;
        assert_eq!(node(&r,support).text_value(), Some("行程已開啟。"));
        save(&render(&mut r, &mut renderer, w, h, 375.)?, &out.join(format!("{label}-fade.png")))?;
        save(&render(&mut r, &mut renderer, w, h, 450.)?, &out.join(format!("{label}-settled.png")))?;
        reports.push(serde_json::json!({"profile":label,"viewport":[w,h],"variant":"filled","reduced_motion":reduced,"card":[b.x,b.y,b.width,b.height],"clip":[clip.x,clip.y,clip.width,clip.height],"near":[x,y],"far":[b.x+b.width-8.,y],"corner":[b.x+1.,b.y+1.],"times_ms":[0,46,300,300,375,450],"support_before":"查看兩天的健行安排。","support_after":"行程已開啟。"}));
    }
    std::fs::write(out.join("report.json"),serde_json::to_vec_pretty(&serde_json::json!({"adapter":info,"profiles":reports}))?)?;
    Ok(())
}
