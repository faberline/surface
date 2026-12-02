//! Preview-only Gallery Tooltip captures. Build against the pinned preview source.
//! Usage: direct-motion NEW_OUTPUT_DIR. This does not exercise the stock host.
use std::{error::Error, fs::File, path::Path};
use surface_app::{Event, Key, KeyPress, Modifiers, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};
const OWNER: &str = "tooltip-demo-rich";
const POPUP: &str = "tooltip-demo-rich-popup";
const ACTION: &str = "tooltip-demo-action";

fn activate(rt: &mut Runtime<Gallery>, id: &str) -> Result<(), Box<dyn Error>> {
    if !rt.activate(id)? {
        return Err(format!("activation failed: {id}").into());
    }
    Ok(())
}
fn render(
    rt: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    size: [u32; 2],
) -> Result<(), Box<dyn Error>> {
    rt.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    Ok(())
}

fn measure_popup(
    rt: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    size: [u32; 2],
    clock_ms: f64,
) -> Result<(), Box<dyn Error>> {
    rt.set_time(clock_ms);
    for _ in 0..3 {
        render(rt, renderer, size)?;
        let bounds = rt
            .dom()
            .by_id(POPUP)
            .and_then(|id| rt.computed()?.nodes.get(id.index()).map(|node| node.bounds));
        if bounds.is_some_and(|bounds| {
            bounds.x >= 0.
                && bounds.y >= 0.
                && bounds.width > 0.
                && bounds.height > 0.
                && bounds.x + bounds.width <= size[0] as f32
                && bounds.y + bounds.height <= size[1] as f32
        }) {
            return Ok(());
        }
    }
    Err("Tooltip placement never settled at the fixed clock".into())
}
fn focus(
    rt: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    size: [u32; 2],
    id: &str,
) -> Result<(), Box<dyn Error>> {
    for _ in 0..128 {
        render(rt, renderer, size)?;
        if rt.focused() == Some(id) {
            return Ok(());
        }
        rt.dispatch(Event::FocusNext { reverse: false })?;
    }
    Err(format!("Tab could not reach {id}").into())
}
fn save(image: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut e = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}
fn frame(
    rt: &mut Runtime<Gallery>,
    r: &mut Renderer,
    out: &Path,
    label: &str,
    size: [u32; 2],
    ms: f64,
) -> Result<serde_json::Value, Box<dyn Error>> {
    rt.set_time(ms);
    let list = rt.render_extended(size[0] as f32, size[1] as f32, &mut r.text)?;
    let image = r.capture_extended(&list, size[0], size[1], 1.)?;
    let name = format!("{label}.png");
    save(&image, &out.join(&name))?;
    let id = rt.dom().by_id(POPUP);
    let ax = rt
        .accessibility_frame()
        .ok_or("accessibility frame absent")?;
    let bounds = if let Some(id) = id {
        let b = rt
            .computed()
            .ok_or("layout absent")?
            .nodes
            .get(id.index())
            .ok_or("popup layout absent")?
            .bounds;
        if ![b.x, b.y, b.width, b.height].iter().all(|v| v.is_finite())
            || b.width <= 0.
            || b.height <= 0.
        {
            return Err("invalid popup bounds".into());
        }
        Some([b.x, b.y, b.width, b.height])
    } else {
        None
    };
    let owner = rt.dom().by_id(OWNER).ok_or("owner absent")?;
    Ok(
        serde_json::json!({"label":label,"png":name,"clock_ms":ms,"viewport":size,"reduced_motion":rt.reduced_motion(),"focus":rt.focused(),"owner_ax":ax.node(owner).is_some(),"popup_dom":id.is_some(),"popup_ax":id.map(|n| ax.node(n).is_some()).unwrap_or(false),"action_ax":rt.dom().by_id(ACTION).map(|n| ax.node(n).is_some()).unwrap_or(false),"popup_bounds":bounds}),
    )
}
fn profile(
    r: &mut Renderer,
    out: &Path,
    prefix: &str,
    size: [u32; 2],
    compact: bool,
    reduced: bool,
    all: &mut Vec<serde_json::Value>,
) -> Result<(), Box<dyn Error>> {
    let mut rt = Runtime::new(Gallery::default())?;
    rt.set_viewport(size[0] as f32, size[1] as f32)?;
    rt.set_reduced_motion(reduced);
    activate(&mut rt, "section-2")?;
    activate(&mut rt, "tooltip-demo-show")?;
    if compact {
        activate(&mut rt, "theme")?;
        activate(&mut rt, "tooltip-demo-rtl")?;
        activate(&mut rt, "tooltip-demo-scale")?;
    }
    activate(&mut rt, "tooltip-demo-persistent")?;
    rt.set_time(0.);
    focus(&mut rt, r, size, OWNER)?;
    activate(&mut rt, OWNER)?;
    measure_popup(&mut rt, r, size, 0.)?;
    for (tag, ms) in [("entry-0", 0.), ("entry-50", 50.), ("settled-1000", 1000.)] {
        all.push(frame(
            &mut rt,
            r,
            out,
            &format!("{prefix}-{tag}"),
            size,
            ms,
        )?);
    }
    focus(&mut rt, r, size, ACTION)?;
    if !rt.key(&KeyPress::new(Key::Escape, Modifiers::default()))? && !rt.dispatch(Event::Cancel)? {
        return Err("Escape was not handled".into());
    }
    all.push(frame(
        &mut rt,
        r,
        out,
        &format!("{prefix}-exit-1000"),
        size,
        1000.,
    )?);
    all.push(frame(
        &mut rt,
        r,
        out,
        &format!("{prefix}-exit-1050"),
        size,
        1050.,
    )?);
    // Activate the same owner at the same clock, retaining its exit pose.
    activate(&mut rt, OWNER)?;
    measure_popup(&mut rt, r, size, 1050.)?;
    all.push(frame(
        &mut rt,
        r,
        out,
        &format!("{prefix}-reverse-1050"),
        size,
        1050.,
    )?);
    all.push(frame(
        &mut rt,
        r,
        out,
        &format!("{prefix}-reverse-1100"),
        size,
        1100.,
    )?);
    all.push(frame(
        &mut rt,
        r,
        out,
        &format!("{prefix}-restored-2000"),
        size,
        2000.,
    )?);
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 2 {
        return Err("usage: direct-motion NEW_OUTPUT_DIR".into());
    }
    let out = Path::new(&args[1]);
    std::fs::create_dir(out)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    if adapter.get_info().backend != wgpu::Backend::Metal {
        return Err("Metal adapter required".into());
    }
    let mut r = pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let mut all = Vec::new();
    for (name, size, compact) in [("wide", [960, 804], false), ("compact", [320, 960], true)] {
        profile(
            &mut r,
            out,
            &format!("{name}-normal"),
            size,
            compact,
            false,
            &mut all,
        )?;
        profile(
            &mut r,
            out,
            &format!("{name}-reduced"),
            size,
            compact,
            true,
            &mut all,
        )?;
    }
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"scope":"direct Gallery Runtime, not stock transport","frames":all}),
        )?,
    )?;
    Ok(())
}
