//! Source-only direct Runtime fixture for the stock Gallery Badge demo.
//!
//! Build this only from a fresh, source-pinned copy. The resulting captures
//! prove Gallery paint and semantics through Runtime, not stock host transport.

use std::{error::Error, fs::File, path::Path};
use surface_app::{Event, Key, KeyPress, Modifiers, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 620;
const OWNER: &str = "badge-motion-owner";
const FACE: &str = "badge-motion-face";

fn save_png(capture: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&capture.rgba)?;
    Ok(())
}

fn state(runtime: &Runtime<Gallery>, label: &str, width: u32, height: u32) -> Result<serde_json::Value, Box<dyn Error>> {
    let owner_id = runtime.dom().by_id(OWNER).expect("Badge owner");
    let owner = runtime.dom().get(owner_id).expect("owner node");
    let face_id = runtime.dom().by_id(FACE);
    let ax = runtime.accessibility_frame().ok_or("accessibility frame unavailable")?;
    if ax.node(owner_id).is_none() || ax.focused() != Some(owner_id) || runtime.focused() != Some(OWNER) {
        return Err("owner is not the focused accessibility target".into());
    }
    let mut face_logical = None;
    let face_bounds = if let Some(id) = face_id {
        if ax.node(id).is_some() { return Err("decorative face exposed in accessibility frame".into()); }
        let node = runtime.dom().get(id)?;
        face_logical = Some(serde_json::json!({"role": format!("{:?}", node.role()), "name": node.name(), "focusable": node.is_focusable()}));
        let bounds = runtime.computed().ok_or("computed layout unavailable")?.nodes.get(id.index()).ok_or("face layout missing")?.bounds;
        if ![bounds.x, bounds.y, bounds.width, bounds.height].iter().all(|v| v.is_finite()) || bounds.width <= 0. || bounds.height <= 0. || bounds.x < 0. || bounds.y < 0. || bounds.x + bounds.width > width as f32 || bounds.y + bounds.height > height as f32 {
            return Err("badge face crop is not finite and inside the viewport".into());
        }
        Some([bounds.x, bounds.y, bounds.width, bounds.height])
    } else { None };
    Ok(serde_json::json!({
        "label": label,
        "owner": OWNER,
        "owner_name": owner.name(),
        "owner_role": format!("{:?}", owner.role()),
        "focus": runtime.focused(),
        "face_present": face_id.is_some(),
        "face_bounds": face_bounds,
        "face_logical": face_logical,
        "face_excluded_from_accessibility_frame": face_id.map(|_| true),
        "reduced_motion": runtime.reduced_motion(),
        "viewport": [width, height],
    }))
}

fn capture(
    runtime: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    out: &Path,
    png_name: &str,
    label: &str,
    now_ms: f64,
    width: u32,
) -> Result<serde_json::Value, Box<dyn Error>> {
    runtime.set_time(now_ms);
    let frame = runtime.render_extended(width as f32, HEIGHT as f32, &mut renderer.text)?;
    let image = renderer.capture_extended(&frame, width, HEIGHT, 1.)?;
    save_png(&image, &out.join(png_name))?;
    let mut sample = state(runtime, label, width, HEIGHT)?;
    sample["clock_ms"] = serde_json::json!(now_ms);
    sample["png"] = serde_json::json!(png_name);
    Ok(sample)
}

fn activate(runtime: &mut Runtime<Gallery>, id: &str) -> Result<(), Box<dyn Error>> {
    if !runtime.activate(id)? {
        return Err(format!("Gallery activation did not change state: {id}").into());
    }
    Ok(())
}

fn open_demo(runtime: &mut Runtime<Gallery>, dark_rtl_large: bool) -> Result<(), Box<dyn Error>> {
    activate(runtime, "section-3")?;
    activate(runtime, "badge-motion-demo-show")?;
    if dark_rtl_large {
        activate(runtime, "theme")?;
        activate(runtime, "badge-motion-direction")?;
        activate(runtime, "badge-motion-scale")?;
    }
    Ok(())
}

// Match host keyboard dispatch: first offer the key, then dispatch activation
// when no control-specific key handler consumed Enter.
fn enter(runtime: &mut Runtime<Gallery>) -> Result<(), Box<dyn Error>> {
    if runtime.focused() != Some(OWNER) { return Err("Enter owner is not focused".into()); }
    let press = KeyPress::new(Key::Enter, Modifiers::default());
    if !runtime.key(&press)? && !runtime.dispatch(Event::Activate)? {
        return Err("Enter did not activate owner".into());
    }
    if runtime.focused() != Some(OWNER) { return Err("owner lost focus on Enter".into()); }
    Ok(())
}

fn focus_owner(runtime: &mut Runtime<Gallery>, renderer: &mut Renderer, width: u32) -> Result<(), Box<dyn Error>> {
    // Layout is required for the Runtime's extent-aware Tab navigation.
    for _ in 0..128 {
        runtime.render_extended(width as f32, HEIGHT as f32, &mut renderer.text)?;
        if runtime.focused() == Some(OWNER) { return Ok(()); }
        runtime.dispatch(Event::FocusNext { reverse: false })?;
    }
    Err("Tab traversal did not reach the badge owner".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = Path::new(&std::env::args().nth(1).expect("new output directory")).to_path_buf();
    std::fs::create_dir(&out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    if adapter.get_info().backend != wgpu::Backend::Metal { return Err("selected adapter is not Metal".into()); }
    let mut renderer = pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut samples = Vec::new();

    // Normal motion and reversal use one live Gallery Runtime and monotonic time.
    let mut runtime = Runtime::new(Gallery::default())?;
    runtime.set_viewport(WIDTH as f32, HEIGHT as f32)?;
    runtime.set_reduced_motion(false);
    open_demo(&mut runtime, false)?;
    focus_owner(&mut runtime, &mut renderer, WIDTH)?;
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-full.png", "normal-full", 0., WIDTH)?);
    enter(&mut runtime)?;
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-ack.png", "normal-ack", 0., WIDTH)?);
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-exit-36.png", "normal-exit-36", 36., WIDTH)?);
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-exit-104.png", "normal-exit-104", 104., WIDTH)?);
    enter(&mut runtime)?;
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-reverse-start-104.png", "normal-reverse-start-104", 104., WIDTH)?);
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-reverse-140.png", "normal-reverse-140", 140., WIDTH)?);
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-restored-904.png", "normal-restored-904", 904., WIDTH)?);
    enter(&mut runtime)?;
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-clear-start-904.png", "normal-clear-start-904", 904., WIDTH)?);
    samples.push(capture(&mut runtime, &mut renderer, &out, "normal-clear-2504.png", "normal-clear-2504", 2504., WIDTH)?);

    // Reduced motion uses a fresh Gallery Runtime, with a dark, RTL, large-text profile.
    let mut reduced = Runtime::new(Gallery::default())?;
    reduced.set_viewport(320., HEIGHT as f32)?;
    reduced.set_reduced_motion(true);
    open_demo(&mut reduced, true)?;
    focus_owner(&mut reduced, &mut renderer, 320)?;
    samples.push(capture(&mut reduced, &mut renderer, &out, "reduced-full.png", "reduced-full", 0., 320)?);
    enter(&mut reduced)?;
    samples.push(capture(&mut reduced, &mut renderer, &out, "reduced-clear.png", "reduced-clear", 0., 320)?);

    let report = serde_json::json!({
        "scope": "direct Runtime<Gallery> offscreen Metal; not stock Gallery host transport",
        "adapter": format!("{:?}", adapter.get_info()),
        "viewport": [WIDTH, HEIGHT],
        "reduced_viewport": [320, HEIGHT],
        "focus_and_input": "Runtime FocusNext traversal and Enter with host-equivalent Activate fallback",
        "accessibility_scope": "Surface Runtime accessibility frame; no live platform speech",
        "clock": "Runtime::set_time with monotonic authored timestamps in milliseconds",
        "samples": samples,
    });
    std::fs::write(out.join("report.json"), serde_json::to_vec_pretty(&report)?)?;
    Ok(())
}
