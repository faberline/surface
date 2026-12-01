//! Direct native Badge owner pointer probe. Not a stock Gallery transport run.
use std::{error::Error, fs::File, path::Path};
use surface::{Align, Length, Node, Rect, Role, Style};
use surface_app::{Application, Event, Runtime, View};
use surface_material::{
    shape::LayoutDirection, BadgeContent, BadgeMotion, BadgedAnchorOptions, Theme,
};
use surface_wgpu::{Capture, Renderer};

const OWNER: &str = "badge-pointer-owner";
const FACE: &str = "badge-pointer-face";
const NAME: &str = "收件匣，1234 則未讀";
#[derive(Clone)]
enum Message {
    Press,
}
struct Probe {
    presses: usize,
    dark: bool,
    rtl: bool,
    size: [u32; 2],
    motion: BadgeMotion,
}
impl Application for Probe {
    type Message = Message;
    fn update(&mut self, _: Message) {
        self.presses += 1;
    }
    fn text_scale(&self) -> f32 {
        if self.rtl {
            2.
        } else {
            1.
        }
    }
    fn view(&self) -> View<Message> {
        let button = View::new(
            Node::new(Role::Button, NAME)
                .id(OWNER)
                .styled(Style::row().width(Length::Px(48.)).height(Length::Px(48.))),
        )
        .on_press(Message::Press)
        .accessible_activation();
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let options = BadgedAnchorOptions {
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            ..Default::default()
        };
        let anchor = theme.badged_anchor_with_motion(
            button,
            FACE,
            options,
            Rect::new(0., 0., self.size[0] as f32, self.size[1] as f32),
            &self.motion,
        );
        // The animated builder leaves room to the caller for the trailing face.
        View::new(
            Node::new(Role::Window, "Badge pointer probe")
                .styled(Style::column().padding(56.).align(Align::Start)),
        )
        .children([anchor])
    }
}
fn rect(rt: &Runtime<Probe>, id: &str) -> Result<Rect, Box<dyn Error>> {
    let node = rt.dom().by_id(id).ok_or("missing node")?;
    let b = rt
        .computed()
        .ok_or("missing layout")?
        .nodes
        .get(node.index())
        .ok_or("missing node layout")?
        .bounds;
    if ![b.x, b.y, b.width, b.height].iter().all(|x| x.is_finite())
        || b.width <= 0.
        || b.height <= 0.
    {
        return Err("invalid bounds".into());
    }
    Ok(b)
}
fn array(b: Rect) -> [f32; 4] {
    [b.x, b.y, b.width, b.height]
}
fn render(
    rt: &mut Runtime<Probe>,
    renderer: &mut Renderer,
    size: [u32; 2],
) -> Result<(), Box<dyn Error>> {
    rt.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    Ok(())
}
fn save(img: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut e = png::Encoder::new(File::create_new(path)?, img.width, img.height);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&img.rgba)?;
    Ok(())
}
fn snapshot(
    rt: &mut Runtime<Probe>,
    renderer: &mut Renderer,
    out: &Path,
    label: &str,
    size: [u32; 2],
) -> Result<(), Box<dyn Error>> {
    let display = rt.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    let img = renderer.capture_extended(&display, size[0], size[1], 1.)?;
    save(&img, &out.join(format!("{label}.png")))
}
fn click(
    rt: &mut Runtime<Probe>,
    renderer: &mut Renderer,
    size: [u32; 2],
    p: [f32; 2],
) -> Result<(), Box<dyn Error>> {
    rt.dispatch(Event::PointerDown { x: p[0], y: p[1] })?;
    render(rt, renderer, size)?;
    rt.dispatch(Event::PointerUp { x: p[0], y: p[1] })?;
    render(rt, renderer, size)
}
fn case(
    renderer: &mut Renderer,
    out: &Path,
    label: &str,
    dark: bool,
    rtl: bool,
    size: [u32; 2],
) -> Result<serde_json::Value, Box<dyn Error>> {
    let app = Probe {
        presses: 0,
        dark,
        rtl,
        size,
        motion: BadgeMotion::new(BadgeContent::Count(1234)),
    };
    let mut rt = Runtime::new(app)?;
    rt.set_viewport(size[0] as f32, size[1] as f32)?;
    rt.set_reduced_motion(true);
    render(&mut rt, renderer, size)?;
    let owner = rect(&rt, OWNER)?;
    let badge = rect(&rt, FACE)?;
    let overlap = owner.intersect(badge);
    if overlap.width < 2. || overlap.height < 2. {
        return Err("no measurable owner/badge overlap".into());
    }
    let inside = [
        overlap.x + overlap.width / 2.,
        overlap.y + overlap.height / 2.,
    ];
    let adjacent = [owner.x + owner.width / 2., owner.y + owner.height - 4.];
    if !owner.contains(inside[0], inside[1])
        || !badge.contains(inside[0], inside[1])
        || !owner.contains(adjacent[0], adjacent[1])
        || badge.contains(adjacent[0], adjacent[1])
    {
        return Err("invalid measured click points".into());
    }
    let owner_id = rt.dom().by_id(OWNER).ok_or("missing owner")?;
    let face_id = rt.dom().by_id(FACE).ok_or("missing badge")?;
    let ax = rt
        .accessibility_frame()
        .ok_or("missing accessibility frame")?;
    if ax
        .node(owner_id)
        .ok_or("owner missing from accessibility frame")?
        .node
        .name()
        != NAME
        || ax.node(face_id).is_some()
        || ax.activation_target(face_id).is_some()
        || ax.focus_target(face_id).is_some()
    {
        return Err("decorative ownership differs".into());
    }
    snapshot(&mut rt, renderer, out, &format!("{label}-initial"), size)?;
    click(&mut rt, renderer, size, inside)?;
    if rt.app().presses != 1 || rt.focused() != Some(OWNER) {
        return Err("overlap click did not activate exactly once or focus owner".into());
    }
    click(&mut rt, renderer, size, adjacent)?;
    if rt.app().presses != 2 || rt.focused() != Some(OWNER) {
        return Err("adjacent click did not activate exactly once or retain focus".into());
    }
    rt.dispatch(Event::PointerDown {
        x: adjacent[0],
        y: adjacent[1],
    })?;
    render(&mut rt, renderer, size)?;
    rt.dispatch(Event::Cancel)?;
    rt.dispatch(Event::PointerUp {
        x: adjacent[0],
        y: adjacent[1],
    })?;
    render(&mut rt, renderer, size)?;
    if rt.app().presses != 2 {
        return Err("cancel activated owner".into());
    }
    let outside = if badge.x < owner.x {
        Some([badge.x + (owner.x - badge.x) / 2., inside[1]])
    } else if badge.x + badge.width > owner.x + owner.width {
        Some([
            owner.x + owner.width + (badge.x + badge.width - owner.x - owner.width) / 2.,
            inside[1],
        ])
    } else {
        None
    };
    if let Some(p) = outside {
        if !badge.contains(p[0], p[1]) || owner.contains(p[0], p[1]) {
            return Err("outside point invalid".into());
        }
        click(&mut rt, renderer, size, p)?;
        if rt.app().presses != 2 {
            return Err("outside-owner badge activated owner".into());
        }
    }
    let final_owner = rect(&rt, OWNER)?;
    let final_badge = rect(&rt, FACE)?;
    if array(owner) != array(final_owner) || array(badge) != array(final_badge) {
        return Err("bounds changed after actions".into());
    }
    if rt
        .dom()
        .get(rt.dom().by_id(OWNER).ok_or("missing final owner")?)?
        .name()
        != NAME
    {
        return Err("owner name changed".into());
    }
    snapshot(&mut rt, renderer, out, &format!("{label}-final"), size)?;
    Ok(
        serde_json::json!({"profile":label,"viewport":size,"dark":dark,"rtl":rtl,"text_scale":if rtl {2} else {1},"owner_bounds":array(owner),"face_bounds":array(badge),"overlap":array(overlap),"overlap_point":inside,"adjacent_point":adjacent,"outside_owner_badge_point":outside,"events":[{"kind":"overlap_click","count":1},{"kind":"adjacent_click","count":2},{"kind":"cancel_then_release","count":2},{"kind":"outside_badge_click","count":2,"performed":outside.is_some()}],"final_count":rt.app().presses,"owner_name":NAME,"focus_after_accepted_clicks":OWNER,"focus_final":rt.focused(),"face_excluded_from_runtime_accessibility":true,"owner_bounds_stable":true,"face_bounds_stable":true,"initial_png":format!("{label}-initial.png"),"final_png":format!("{label}-final.png")}),
    )
}
fn main() -> Result<(), Box<dyn Error>> {
    let arg = std::env::args_os()
        .nth(1)
        .ok_or("usage: direct-pointer NEW_OUTPUT_DIR")?;
    let out = Path::new(&arg);
    std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    if adapter.get_info().backend != wgpu::Backend::Metal {
        return Err("Metal adapter required".into());
    }
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let cases = [
        case(&mut renderer, out, "wide-light", false, false, [640, 620])?,
        case(
            &mut renderer,
            out,
            "compact-dark-rtl-200",
            true,
            true,
            [320, 620],
        )?,
    ];
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"scope":"direct Runtime and Theme Badge; not stock Gallery transport","input":"synthetic Runtime pointer events, not physical touch","cases":cases}),
        )?,
    )?;
    Ok(())
}
