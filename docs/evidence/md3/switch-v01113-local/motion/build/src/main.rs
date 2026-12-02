//! Controlled public-API Switch motion fixture. It does not run the stock Gallery host.
//! Build against source 9200f0b79baec43ec9bfc9b581bd2325cd3832ac with a separate binder.
//! Usage: direct-motion NEW_OUTPUT_DIR
use std::{error::Error, fs::File, path::Path};
use surface::{Length, Node, Role, Style};
use surface_app::{
    AnimationFrame, Application, Event, FrameInput, FramePress, InputAnimationUpdate, Runtime, View,
};
use surface_material::{
    shape::LayoutDirection, ChoiceState, SwitchIcons, SwitchMotion, SwitchOptions, Theme,
};
use surface_wgpu::{Capture, Renderer};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ID: &str = "motion-switch";
const TRACK: &str = "motion-switch-track";
const HANDLE: &str = "motion-switch-handle";
const RING: &str = "motion-switch-focus-ring";

#[derive(Clone)]
enum Message {
    Change(bool),
}
struct Model {
    dark: bool,
    checked: bool,
    changes: Vec<bool>,
    motion: SwitchMotion,
}
impl Model {
    fn new(dark: bool) -> Self {
        Self {
            dark,
            checked: false,
            changes: Vec::new(),
            motion: SwitchMotion::new(),
        }
    }
    fn options(&self) -> SwitchOptions<'_> {
        SwitchOptions {
            id: ID,
            label: "通知",
            name: Some("通知"),
            state: ChoiceState {
                selected: self.checked,
                disabled: false,
            },
            icons: SwitchIcons::None,
            direction: LayoutDirection::LeftToRight,
            text_scale: 1.,
        }
    }
}
impl Application for Model {
    type Message = Message;
    fn update(&mut self, message: Message) {
        let Message::Change(value) = message;
        self.changes.push(value);
        self.checked = value;
    }
    fn observes_frame_input(&self) -> bool {
        true
    }
    fn animation_frame_with_press_detail(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        _: Option<&str>,
        press: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        let options = SwitchOptions {
            id: ID,
            label: "通知",
            name: Some("通知"),
            state: ChoiceState {
                selected: self.checked,
                disabled: false,
            },
            icons: SwitchIcons::None,
            direction: LayoutDirection::LeftToRight,
            text_scale: 1.,
        };
        InputAnimationUpdate {
            animation: self.motion.advance(options, &frame, &input, press, hovered),
            suppress_touch_activation: false,
        }
    }
    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        View::new(
            Node::new(Role::Window, "Switch motion fixture")
                .id("switch-motion-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(24.)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([theme.switch_with_options(
            self.options(),
            &self.motion,
            Message::Change,
        )])
    }
}

fn require(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.into());
    }
    Ok(())
}
fn bounds(runtime: &Runtime<Model>, id: &str) -> Result<[f32; 4]> {
    let id = runtime.dom().by_id(id).ok_or("missing node")?;
    let b = runtime
        .computed()
        .and_then(|c| c.nodes.get(id.index()))
        .ok_or("missing layout")?
        .bounds;
    Ok([b.x, b.y, b.width, b.height])
}
fn pixel(image: &Capture, x: f32, y: f32) -> Result<[u8; 4]> {
    let (x, y) = (x.floor() as u32, y.floor() as u32);
    require(x < image.width && y < image.height, "probe outside image")?;
    let i = ((y * image.width + x) * 4) as usize;
    let p = image.rgba.get(i..i + 4).ok_or("truncated pixels")?;
    Ok([p[0], p[1], p[2], p[3]])
}
fn save(image: &Capture, path: &Path) -> Result<()> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}
fn render(
    runtime: &mut Runtime<Model>,
    renderer: &mut Renderer,
    size: [u32; 2],
    time: f64,
) -> Result<()> {
    runtime.set_time(time);
    runtime.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    Ok(())
}
fn capture(
    runtime: &mut Runtime<Model>,
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    label: &str,
    size: [u32; 2],
    time: f64,
    checked: bool,
    changes: &[bool],
) -> Result<serde_json::Value> {
    render(runtime, renderer, size, time)?;
    require(runtime.focused() == Some(ID), "focus differs")?;
    let n = runtime.dom().by_id(ID).ok_or("missing switch")?;
    require(
        runtime.dom().get(n)?.is_checked() == Some(checked) && runtime.app().changes == changes,
        "state or callback sequence differs",
    )?;
    let track = bounds(runtime, TRACK)?;
    let handle = bounds(runtime, HANDLE)?;
    let ring = bounds(runtime, RING)?;
    let list = runtime.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    let image = renderer.capture_extended(&list, size[0], size[1], 1.)?;
    let name = format!("{profile}-{label}.png");
    save(&image, &out.join(&name))?;
    Ok(
        serde_json::json!({"profile":profile,"label":label,"time_ms":time,"png":name,"viewport":size,
        "checked":checked,"focus":runtime.focused(),"callbacks":runtime.app().changes,
        "track_bounds":track,"handle_bounds":handle,"focus_ring_bounds":ring,
        "handle_center_rgba":pixel(&image,handle[0]+handle[2]/2.,handle[1]+handle[3]/2.)?,
        "focus_ring_top_rgba":pixel(&image,ring[0]+ring[2]/2.,ring[1]+1.5)?}),
    )
}
fn relative_center(frame: &serde_json::Value) -> Result<f64> {
    let h = &frame["handle_bounds"];
    let t = &frame["track_bounds"];
    Ok(
        h[0].as_f64().ok_or("handle x")? + h[2].as_f64().ok_or("handle width")? / 2.
            - t[0].as_f64().ok_or("track x")?,
    )
}
fn trigger(runtime: &mut Runtime<Model>) -> Result<()> {
    require(
        runtime.dispatch(Event::Activate)?,
        "keyboard activation failed",
    )
}
fn run_profile(
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    size: [u32; 2],
    dark: bool,
) -> Result<Vec<serde_json::Value>> {
    let mut runtime = Runtime::new(Model::new(dark))?;
    runtime.set_viewport(size[0] as f32, size[1] as f32)?;
    render(&mut runtime, renderer, size, 0.)?;
    require(
        runtime.dispatch(Event::FocusNext { reverse: false })? && runtime.focused() == Some(ID),
        "keyboard focus failed",
    )?;
    let mut frames = vec![capture(
        &mut runtime,
        renderer,
        out,
        profile,
        "before",
        size,
        0.,
        false,
        &[],
    )?];
    runtime.set_time(10.);
    trigger(&mut runtime)?;
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        profile,
        "start",
        size,
        10.,
        true,
        &[true],
    )?);
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        profile,
        "middle",
        size,
        45.,
        true,
        &[true],
    )?);
    let mid = relative_center(&frames[2])?;
    require(
        (relative_center(&frames[1])? - 16.).abs() < 0.1 && mid > 16. && mid < 36.,
        "normal motion has no intermediate handle",
    )?;
    trigger(&mut runtime)?;
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        profile,
        "reverse",
        size,
        45.,
        false,
        &[true, false],
    )?);
    require(
        (relative_center(&frames[3])? - mid).abs() < 0.1,
        "reversal jumped",
    )?;
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        profile,
        "reverse-settled",
        size,
        600.,
        false,
        &[true, false],
    )?);
    require(
        (relative_center(&frames[4])? - 16.).abs() < 0.1 && !runtime.needs_frame(),
        "reverse did not settle",
    )?;
    runtime.set_time(610.);
    trigger(&mut runtime)?;
    render(&mut runtime, renderer, size, 610.)?;
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        profile,
        "settled",
        size,
        1600.,
        true,
        &[true, false, true],
    )?);
    require(
        (relative_center(&frames[5])? - 36.).abs() < 0.1 && !runtime.needs_frame(),
        "on endpoint did not settle",
    )?;
    let mut reduced = Runtime::new(Model::new(dark))?;
    reduced.set_viewport(size[0] as f32, size[1] as f32)?;
    reduced.set_reduced_motion(true);
    render(&mut reduced, renderer, size, 0.)?;
    require(
        reduced.dispatch(Event::FocusNext { reverse: false })? && reduced.focused() == Some(ID),
        "reduced focus failed",
    )?;
    reduced.set_time(10.);
    trigger(&mut reduced)?;
    frames.push(capture(
        &mut reduced,
        renderer,
        out,
        profile,
        "reduced-immediate",
        size,
        10.,
        true,
        &[true],
    )?);
    require(
        (relative_center(&frames[6])? - 36.).abs() < 0.1 && !reduced.needs_frame(),
        "reduced motion did not snap",
    )?;
    Ok(frames)
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    require(args.len() == 2, "usage: direct-motion NEW_OUTPUT_DIR")?;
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
    let mut frames = run_profile(&mut renderer, out, "wide-light", [960, 804], false)?;
    frames.extend(run_profile(
        &mut renderer,
        out,
        "compact-dark",
        [320, 640],
        true,
    )?);
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter":format!("{info:?}"),"backend":format!("{:?}",info.backend),
            "scope":"controlled public Switch API app with offscreen Metal; not stock Gallery host",
            "source_required":"9200f0b79baec43ec9bfc9b581bd2325cd3832ac","frames":frames,
            "limits":["separate build provenance must bind fixture and source","no physical input or spoken accessibility","offscreen capture does not prove stock host transport"]
        }))?,
    )?;
    Ok(())
}
