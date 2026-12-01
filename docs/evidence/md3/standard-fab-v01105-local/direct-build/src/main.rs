use std::{error::Error, fs::File, path::Path};
use surface::{Color, Node, Rect, Role, Style};
use surface_app::{Application, Event, Runtime, View};
use surface_material::{Elevation, FabColor, FabSize, Theme};
use surface_wgpu::{Capture, Renderer};

struct Model { size: FabSize, color: FabColor, dark: bool, disabled: bool, hits: usize }
impl Application for Model {
    type Message = ();
    fn update(&mut self, _: ()) { self.hits += 1; }
    fn view(&self) -> View<()> {
        let theme = if self.dark { Theme::dark() } else { Theme::light() };
        View::new(Node::new(Role::Window, "Fixture").styled(Style::column().padding(48.).background(theme.colors.surface)))
            .children([theme.fab("fab", "Add item", "+", self.size, self.color, self.disabled, ())])
    }
}
fn rgba(c: Color) -> [u8;4] { [c.0,c.1,c.2,c.3] }
fn arr(r: Rect) -> [f32;4] { [r.x,r.y,r.width,r.height] }
fn save(c: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut encoder=png::Encoder::new(File::create_new(path)?,c.width,c.height);
    encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&c.rgba)?; Ok(())
}
fn render(r: &mut Runtime<Model>, renderer: &mut Renderer, path: &Path) -> Result<(),Box<dyn Error>> {
    let d=r.render_extended(220.,220.,&mut renderer.text)?;
    save(&renderer.capture_extended(&d,220,220,1.)?,path)
}
fn main() -> Result<(),Box<dyn Error>> {
    let arg=std::env::args().nth(1).expect("new output directory"); let out=Path::new(&arg); std::fs::create_dir(out)?;
    let instance=wgpu::Instance::new(&wgpu::InstanceDescriptor { backends:wgpu::Backends::PRIMARY,..Default::default() });
    let adapter=pollster::block_on(Renderer::request(&instance,None))?;
    let mut renderer=pollster::block_on(Renderer::new(&adapter,wgpu::TextureFormat::Rgba8Unorm))?;
    let mut records=Vec::new();
    for (theme_name,dark) in [("light",false),("dark",true)] {
        for (size_name,size,side,hit,radius) in [("small",FabSize::Small,40.,48.,12.),("regular",FabSize::Regular,56.,56.,16.),("large",FabSize::Large,96.,96.,28.)] {
            for (color_name,color) in [("surface",FabColor::Surface),("primary",FabColor::Primary),("secondary",FabColor::Secondary),("tertiary",FabColor::Tertiary)] {
                for disabled in [false,true] {
                    let theme=if dark {Theme::dark()} else {Theme::light()};
                    let expected=if disabled {theme.disabled} else {match color {FabColor::Surface=>theme.colors.surface_container_high,FabColor::Primary=>theme.colors.primary_container,FabColor::Secondary=>theme.colors.secondary_container,FabColor::Tertiary=>theme.colors.tertiary_container}};
                    let mut r=Runtime::new(Model {size,color,dark,disabled,hits:0})?; r.set_reduced_motion(true);
                    let key=format!("{theme_name}-{size_name}-{color_name}-{}",if disabled {"disabled"} else {"enabled"});
                    let rest=format!("{key}-rest.png"); render(&mut r,&mut renderer,&out.join(&rest))?;
                    let id=r.dom().by_id("fab").expect("fab"); let action=r.dom().get(id)?;
                    assert_eq!(action.role(),Role::Button); assert_eq!(action.name(),"Add item"); assert_eq!(action.is_disabled(),disabled);
                    let face=r.dom().children(id).next().expect("face"); let face_node=r.dom().get(face)?;
                    assert_eq!(face_node.style().background,expected);
                    assert_eq!(face_node.box_shadow_layers(),theme.elevation(if disabled {Elevation::Level0} else {Elevation::Level3}));
                    let b=r.computed().unwrap().nodes[face.index()].bounds; let h=r.computed().unwrap().nodes[id.index()].bounds;
                    assert_eq!((b.width,b.height,h.width,h.height),(side,side,hit,hit));
                    assert_eq!(face_node.style().corner_radii().top_left,radius);
                    let (x,y)=(h.x+h.width/2.,h.y+h.height/2.);
                    let mut images=serde_json::json!({"rest":rest});
                    r.dispatch(Event::PointerMove {x,y})?;
                    if disabled {
                        r.dispatch(Event::PointerDown {x,y})?; r.dispatch(Event::PointerUp {x,y})?;
                        r.dispatch(Event::FocusNext {reverse:false})?; assert_eq!(r.app().hits,0); assert_ne!(r.focused(),Some("fab"));
                    } else {
                        let hover=format!("{key}-hover.png"); render(&mut r,&mut renderer,&out.join(&hover))?;
                        r.dispatch(Event::PointerDown {x,y})?; let press=format!("{key}-press.png"); render(&mut r,&mut renderer,&out.join(&press))?;
                        r.dispatch(Event::PointerUp {x,y})?; assert_eq!(r.app().hits,1);
                        r.dispatch(Event::PointerLeave)?; assert_eq!(r.focused(),Some("fab"));
                        let focus=format!("{key}-focus.png"); render(&mut r,&mut renderer,&out.join(&focus))?;
                        r.dispatch(Event::Activate)?; assert_eq!(r.app().hits,2);
                        images=serde_json::json!({"rest":rest,"hover":hover,"press":press,"focus":focus});
                    }
                    records.push(serde_json::json!({"theme":theme_name,"size":size_name,"palette":color_name,"disabled":disabled,"role":"Button","name":"Add item","face":arr(b),"hit":arr(h),"radius":radius,"background":rgba(expected),"canvas":rgba(theme.colors.surface),"focus_ink":rgba(theme.primary),"hits":r.app().hits,"focused":r.focused(),"images":images}));
                }
            }
        }
    }
    std::fs::write(out.join("report.json"),serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"cases":records}))?)?; Ok(())
}
