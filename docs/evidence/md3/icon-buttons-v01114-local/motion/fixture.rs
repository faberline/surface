//! Controlled public Icon Button API fixture. No stock Gallery host.
use std::{error::Error, fs::File, path::Path};
use surface::{ExtendedPaintOp, Length, Node, PaintOp, Role, Style};
use surface_app::{Application, Event, Runtime, View};
use surface_material::{
    IconButtonKind, IconButtonOptions, IconButtonShape, IconButtonSize, IconButtonWidth,
    MaterialIcon, Theme, VectorIcon,
};
use surface_wgpu::{Capture, Renderer};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ID: &str = "motion-icon-button";
const FACE: &str = "motion-icon-button-face";
const FOCUS: &str = "motion-icon-button-focus";
#[derive(Clone)]
enum Message {
    Toggle,
}
struct Model {
    dark: bool,
    checked: bool,
    calls: usize,
    icon: VectorIcon,
}
impl Model {
    fn new(dark: bool) -> Self {
        Self {
            dark,
            checked: false,
            calls: 0,
            icon: VectorIcon::new([
                [4., 10.],
                [10., 10.],
                [10., 4.],
                [14., 4.],
                [14., 10.],
                [20., 10.],
                [20., 14.],
                [14., 14.],
                [14., 20.],
                [10., 20.],
                [10., 14.],
                [4., 14.],
            ])
            .unwrap(),
        }
    }
}
impl Application for Model {
    type Message = Message;
    fn update(&mut self, _: Message) {
        self.calls += 1;
        self.checked = !self.checked;
    }
    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let options = IconButtonOptions {
            id: ID,
            name: "Toggle",
            description: None,
            kind: IconButtonKind::Filled,
            size: IconButtonSize::Small,
            width: IconButtonWidth::Default,
            shape: IconButtonShape::Round,
            disabled: false,
        };
        let icon = MaterialIcon::Toggle {
            checked: self.checked,
            off: &self.icon,
            on: &self.icon,
        };
        View::new(
            Node::new(Role::Window, "Icon Button motion fixture")
                .id("motion-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(24.)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([theme
            .icon_button_with_options(options, icon, Message::Toggle)
            .unwrap()])
    }
}
fn require(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn save(image: &Capture, path: &Path) -> Result<()> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}
fn draw(
    rt: &mut Runtime<Model>,
    renderer: &mut Renderer,
    size: [u32; 2],
    time: f64,
) -> Result<surface::ExtendedDisplayList> {
    rt.set_time(time);
    Ok(rt.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?)
}
fn bounds(rt: &Runtime<Model>, name: &str) -> Result<surface::Rect> {
    let id = rt.dom().by_id(name).ok_or("missing stable id")?;
    Ok(rt.computed().ok_or("missing layout")?.nodes[id.index()].bounds)
}
fn capture(
    rt: &mut Runtime<Model>,
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    phase: &str,
    size: [u32; 2],
    time: f64,
    checked: bool,
    calls: usize,
) -> Result<f32> {
    let list = draw(rt, renderer, size, time)?;
    require(rt.focused() == Some(ID), "focus lost")?;
    require(
        rt.app().checked == checked && rt.app().calls == calls,
        "state or callback count differs",
    )?;
    let f = bounds(rt, FACE)?;
    let r = bounds(rt, FOCUS)?;
    let radius = list
        .ops()
        .iter()
        .find_map(|op| match op {
            ExtendedPaintOp::Legacy(PaintOp::Quad { rect, radius, .. }) if *rect == f => {
                Some(*radius)
            }
            ExtendedPaintOp::Legacy(PaintOp::Shape { rect, corners, .. }) if *rect == f => {
                Some(corners.top_left)
            }
            _ => None,
        })
        .ok_or("face outline absent")?;
    let focus_radius = list
        .ops()
        .iter()
        .find_map(|op| match op {
            ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, radius, .. }) if *rect == r => {
                Some(*radius)
            }
            ExtendedPaintOp::Legacy(PaintOp::ShapeStroke { rect, corners, .. }) if *rect == r => {
                Some(corners.top_left)
            }
            _ => None,
        })
        .ok_or("focus outline absent")?;
    require(
        (focus_radius - radius - 5.).abs() < 0.15,
        "focus outline does not follow face",
    )?;
    let image = renderer.capture_extended(&list, size[0], size[1], 1.)?;
    let png = format!("{profile}-{phase}.png");
    save(&image, &out.join(&png))?;
    let record = serde_json::json!({"profile":profile,"phase":phase,"time_ms":time,"viewport":size,"png":png,"checked":checked,"callback_count":calls,"focus":rt.focused(),"face_bounds":[f.x,f.y,f.width,f.height],"focus_bounds":[r.x,r.y,r.width,r.height],"face_radius":radius,"focus_radius":focus_radius});
    std::fs::write(
        out.join(format!("{profile}-{phase}.json")),
        serde_json::to_vec_pretty(&record)?,
    )?;
    Ok(radius)
}
fn run_profile(
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    size: [u32; 2],
    dark: bool,
) -> Result<()> {
    let mut rt = Runtime::new(Model::new(dark))?;
    rt.set_viewport(size[0] as f32, size[1] as f32)?;
    draw(&mut rt, renderer, size, 0.)?;
    require(
        rt.dispatch(Event::FocusNext { reverse: false })? && rt.focused() == Some(ID),
        "focus failed",
    )?;
    let rest = capture(&mut rt, renderer, out, profile, "rest", size, 0., false, 0)?;
    let b = bounds(&rt, ID)?;
    let (x, y) = (b.x + b.width / 2., b.y + b.height / 2.);
    rt.dispatch(Event::PointerDown { x, y })?;
    let start = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "press-start",
        size,
        0.,
        false,
        0,
    )?;
    let middle = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "press-mid",
        size,
        25.,
        false,
        0,
    )?;
    require(
        (start - rest).abs() < 0.15 && middle < rest - 0.1 && middle > 7.,
        "press intermediate missing",
    )?;
    rt.dispatch(Event::Cancel)?;
    let reverse = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "cancel-start",
        size,
        25.,
        false,
        0,
    )?;
    require((reverse - middle).abs() < 0.15, "cancel jumped")?;
    let momentum = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "cancel-momentum",
        size,
        50.,
        false,
        0,
    )?;
    let back = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "cancel-return",
        size,
        110.,
        false,
        0,
    )?;
    require(
        momentum < middle - 0.1 && back > middle + 0.1,
        "spring must retain momentum before reversing",
    )?;
    let settled = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "cancel-settled",
        size,
        1000.,
        false,
        0,
    )?;
    require((settled - rest).abs() < 0.15, "cancel did not settle")?;
    rt.set_time(1100.);
    require(rt.dispatch(Event::Activate)?, "activation failed")?;
    let _ = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "commit-start",
        size,
        1100.,
        true,
        1,
    )?;
    let selected = capture(
        &mut rt,
        renderer,
        out,
        profile,
        "commit-settled",
        size,
        2100.,
        true,
        1,
    )?;
    require(
        (selected - rest).abs() > 1.,
        "checked outline did not change",
    )?;
    let mut reduced = Runtime::new(Model::new(dark))?;
    reduced.set_viewport(size[0] as f32, size[1] as f32)?;
    reduced.set_reduced_motion(true);
    draw(&mut reduced, renderer, size, 0.)?;
    require(
        reduced.dispatch(Event::FocusNext { reverse: false })?,
        "reduced focus failed",
    )?;
    reduced.dispatch(Event::PointerDown { x, y })?;
    let reduced_press = capture(
        &mut reduced,
        renderer,
        out,
        profile,
        "reduced-press",
        size,
        0.,
        false,
        0,
    )?;
    require(
        (reduced_press - 8.).abs() < 0.15,
        "reduced press not immediate",
    )?;
    reduced.dispatch(Event::Cancel)?;
    let reduced_rest = capture(
        &mut reduced,
        renderer,
        out,
        profile,
        "reduced-cancel",
        size,
        0.,
        false,
        0,
    )?;
    require(
        (reduced_rest - rest).abs() < 0.15,
        "reduced cancel not immediate",
    )?;
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    require(
        args.len() == 2,
        "usage: surface-icon-button-motion-fixture NEW_OUTPUT_DIR",
    )?;
    let out = Path::new(&args[1]);
    std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let info = adapter.get_info();
    require(
        info.backend == wgpu::Backend::Metal && info.name.contains("Apple"),
        "Apple Metal adapter required",
    )?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    run_profile(&mut renderer, out, "wide-light", [960, 804], false)?;
    run_profile(&mut renderer, out, "compact-dark", [320, 640], true)?;
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"status":"PASS","adapter":format!("{info:?}"),"backend":format!("{:?}",info.backend),"scope":"controlled public Icon Button API with offscreen Metal; not stock Gallery","profiles":["wide-light","compact-dark"],"limits":["fixture and source require separate build provenance","logical input only; no physical contact or spoken accessibility","not stock host transport"]}),
        )?,
    )?;
    Ok(())
}
