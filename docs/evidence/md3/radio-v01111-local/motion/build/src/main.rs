//! Direct offscreen Metal proof for the Gallery Radio Button selection spring.
//!
//! Build this fixture against the exact pinned Gallery source. This does not
//! exercise the stock host. It drives the real Gallery Runtime with an
//! explicit monotonic clock and saves each rendered state as a PNG.
//!
//! Usage: direct-motion NEW_OUTPUT_DIR

use std::{error::Error, fs::File, path::Path};

use surface_app::{EditKey, Event, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SHOW: &str = "radio-demo-show";
const WEEKLY: &str = "radio-demo-weekly";
const MONTHLY: &str = "radio-demo-monthly";
const GROUP: &str = "radio-demo-frequency";
const SIZE: [u32; 2] = [960, 804];
const START_MS: f64 = 16.;
const MID_MS: f64 = 64.;
const END_MS: f64 = 1000.;

fn require(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.into());
    }
    Ok(())
}

fn activate(runtime: &mut Runtime<Gallery>, id: &str) -> Result<()> {
    require(runtime.activate(id)?, &format!("{id} did not activate"))
}

fn render(runtime: &mut Runtime<Gallery>, renderer: &mut Renderer) -> Result<()> {
    runtime.render_extended(SIZE[0] as f32, SIZE[1] as f32, &mut renderer.text)?;
    Ok(())
}

fn checked(runtime: &Runtime<Gallery>, id: &str) -> Result<bool> {
    let node_id = runtime.dom().by_id(id).ok_or("radio node is absent")?;
    runtime
        .dom()
        .get(node_id)?
        .is_checked()
        .ok_or_else(|| format!("{id} has no checked state").into())
}

fn bounds(runtime: &Runtime<Gallery>, id: &str) -> Result<[f32; 4]> {
    let node_id = runtime.dom().by_id(id).ok_or("radio artwork is absent")?;
    let node = runtime
        .computed()
        .and_then(|layout| layout.nodes.get(node_id.index()))
        .ok_or("radio artwork has no computed layout")?;
    let rect = node.bounds;
    Ok([rect.x, rect.y, rect.width, rect.height])
}

fn pixel(image: &Capture, x: f32, y: f32) -> Result<[u8; 4]> {
    let x = x.floor() as u32;
    let y = y.floor() as u32;
    require(
        x < image.width && y < image.height,
        "sample is outside the PNG",
    )?;
    let offset = ((y * image.width + x) * 4) as usize;
    let bytes = image
        .rgba
        .get(offset..offset + 4)
        .ok_or("PNG pixel data is truncated")?;
    Ok([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn center(bounds: [f32; 4]) -> (f32, f32) {
    (bounds[0] + bounds[2] / 2., bounds[1] + bounds[3] / 2.)
}

fn save_png(image: &Capture, path: &Path) -> Result<()> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}

fn capture(
    runtime: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    out: &Path,
    label: &str,
    time_ms: f64,
    expected_focus: &str,
    expected_weekly: bool,
    expected_monthly: bool,
) -> Result<serde_json::Value> {
    runtime.set_time(time_ms);
    render(runtime, renderer)?;
    require(
        runtime.focused() == Some(expected_focus),
        &format!("focus differs at {label}: {:?}", runtime.focused()),
    )?;
    require(
        checked(runtime, WEEKLY)? == expected_weekly,
        &format!("Weekly checked state differs at {label}"),
    )?;
    require(
        checked(runtime, MONTHLY)? == expected_monthly,
        &format!("Monthly checked state differs at {label}"),
    )?;

    let weekly_dot = bounds(runtime, &format!("{WEEKLY}-dot"))?;
    let monthly_dot = bounds(runtime, &format!("{MONTHLY}-dot"))?;
    let focus_ring = bounds(runtime, &format!("{expected_focus}-focus-ring"))?;
    let list = runtime.render_extended(SIZE[0] as f32, SIZE[1] as f32, &mut renderer.text)?;
    let image = renderer.capture_extended(&list, SIZE[0], SIZE[1], 1.)?;
    let filename = format!("{label}.png");
    save_png(&image, &out.join(&filename))?;

    let (weekly_x, weekly_y) = center(weekly_dot);
    let (monthly_x, monthly_y) = center(monthly_dot);
    let focus_sample = pixel(
        &image,
        focus_ring[0] + focus_ring[2] / 2.,
        focus_ring[1] + 1.5,
    )?;
    Ok(serde_json::json!({
        "label": label,
        "time_ms": time_ms,
        "png": filename,
        "viewport": SIZE,
        "focus": runtime.focused(),
        "checked": {"radio-demo-weekly": expected_weekly, "radio-demo-monthly": expected_monthly},
        "dot_bounds": {"radio-demo-weekly": weekly_dot, "radio-demo-monthly": monthly_dot},
        "dot_center_rgba": {
            "radio-demo-weekly": pixel(&image, weekly_x, weekly_y)?,
            "radio-demo-monthly": pixel(&image, monthly_x, monthly_y)?,
        },
        "focus_ring_bounds": focus_ring,
        "focus_ring_top_rgba": focus_sample,
        "png_dimensions": [image.width, image.height],
    }))
}

fn route(renderer: &mut Renderer, reduced: bool) -> Result<Runtime<Gallery>> {
    let mut runtime = Runtime::new(Gallery::default())?;
    runtime.set_viewport(SIZE[0] as f32, SIZE[1] as f32)?;
    runtime.set_reduced_motion(reduced);
    runtime.set_time(0.);
    activate(&mut runtime, SHOW)?;
    render(&mut runtime, renderer)?;
    activate(&mut runtime, WEEKLY)?;
    render(&mut runtime, renderer)?;
    require(
        runtime.focused() == Some(WEEKLY),
        "Gallery did not focus the initially selected Weekly radio",
    )?;
    require(
        checked(&runtime, WEEKLY)? && !checked(&runtime, MONTHLY)?,
        "Gallery did not start with Weekly selected",
    )?;
    Ok(runtime)
}

fn key_right(runtime: &mut Runtime<Gallery>) -> Result<()> {
    require(
        runtime.dispatch(Event::Edit {
            key: EditKey::Right,
            extend: false,
            by_word: false,
        })?,
        "Runtime did not dispatch ArrowRight in the radio group",
    )
}

fn normal_profile(renderer: &mut Renderer, out: &Path) -> Result<Vec<serde_json::Value>> {
    let mut runtime = route(renderer, false)?;
    let mut frames = vec![capture(
        &mut runtime,
        renderer,
        out,
        "normal-before",
        0.,
        WEEKLY,
        true,
        false,
    )?];

    runtime.set_time(START_MS);
    key_right(&mut runtime)?;
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        "normal-start",
        START_MS,
        MONTHLY,
        false,
        true,
    )?);
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        "normal-middle",
        MID_MS,
        MONTHLY,
        false,
        true,
    )?);
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        "normal-end",
        END_MS,
        MONTHLY,
        false,
        true,
    )?);

    let start = &frames[1]["dot_bounds"];
    let middle = &frames[2]["dot_bounds"];
    let end = &frames[3]["dot_bounds"];
    let weekly_start = start[WEEKLY][2]
        .as_f64()
        .ok_or("Weekly start width absent")?;
    let monthly_start = start[MONTHLY][2]
        .as_f64()
        .ok_or("Monthly start width absent")?;
    let weekly_middle = middle[WEEKLY][2]
        .as_f64()
        .ok_or("Weekly middle width absent")?;
    let monthly_middle = middle[MONTHLY][2]
        .as_f64()
        .ok_or("Monthly middle width absent")?;
    let weekly_end = end[WEEKLY][2].as_f64().ok_or("Weekly end width absent")?;
    let monthly_end = end[MONTHLY][2].as_f64().ok_or("Monthly end width absent")?;
    require(
        (weekly_start - 10.).abs() < 0.1 && monthly_start < 0.1,
        "normal transition did not start at the Weekly selected endpoint",
    )?;
    require(
        weekly_middle > 0.1 && weekly_middle < 9.9 && monthly_middle > 0.1 && monthly_middle < 9.9,
        "normal transition has no intermediate dot sizes",
    )?;
    require(
        weekly_end < 0.1 && (monthly_end - 10.).abs() < 0.1,
        "normal transition did not settle at the Monthly selected endpoint",
    )?;
    require(
        !runtime.needs_frame(),
        "normal Radio spring still requests a frame after its settled capture",
    )?;
    require(
        frames[0]["dot_center_rgba"][WEEKLY] == frames[3]["dot_center_rgba"][MONTHLY]
            && frames[0]["dot_center_rgba"][MONTHLY] == frames[3]["dot_center_rgba"][WEEKLY],
        "selected and empty dot paint did not exchange with selection",
    )?;
    Ok(frames)
}

fn reduced_profile(renderer: &mut Renderer, out: &Path) -> Result<Vec<serde_json::Value>> {
    let mut runtime = route(renderer, true)?;
    let mut frames = Vec::new();
    runtime.set_time(START_MS);
    key_right(&mut runtime)?;
    frames.push(capture(
        &mut runtime,
        renderer,
        out,
        "reduced-immediate",
        START_MS,
        MONTHLY,
        false,
        true,
    )?);
    let dots = &frames[0]["dot_bounds"];
    require(
        dots[WEEKLY][2].as_f64().is_some_and(|width| width < 0.1)
            && dots[MONTHLY][2]
                .as_f64()
                .is_some_and(|width| (width - 10.).abs() < 0.1),
        "reduced motion did not jump to the Monthly dot endpoint immediately",
    )?;
    require(
        !runtime.needs_frame(),
        "reduced Radio state requested another animation frame",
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
        info.backend == wgpu::Backend::Metal,
        "Metal adapter required",
    )?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;

    let normal = normal_profile(&mut renderer, out)?;
    let reduced = reduced_profile(&mut renderer, out)?;
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter": format!("{info:?}"),
            "backend": format!("{:?}", info.backend),
            "scope": "pinned Gallery Runtime rendered through offscreen Metal",
            "route": {"show": SHOW, "group": GROUP, "initial_selection": WEEKLY, "arrow_target": MONTHLY},
            "normal_frames": normal,
            "reduced_frames": reduced,
            "limits": [
                "offscreen Metal proves renderer output, not stock host transport",
                "Browser M284 already covers emulated pointer press paint and touch cancellation",
                "this fixture covers keyboard selection and selected-dot motion only"
            ]
        }))?,
    )?;
    Ok(())
}
