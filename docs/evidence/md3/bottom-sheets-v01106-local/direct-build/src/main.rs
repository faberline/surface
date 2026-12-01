//! Source-only timed Gallery Bottom Sheet captures, separate from stock transport.
//! Supply a fresh output directory and the pinned emphasized-reference.json.
use std::{error::Error, fs::File, path::Path};
use surface_app::{Event, Key, KeyPress, Modifiers, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

const PANEL: &str = "bottom-sheet-demo-panel";
const OPEN: &str = "bottom-sheet-demo-open";
const HANDLE: &str = "bottom-sheet-demo-panel-handle";
const CLOSE: &str = "bottom-sheet-demo-panel-close";

fn save(image: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut enc = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}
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
    Err(format!("Tab did not reach {id}").into())
}
fn enter(rt: &mut Runtime<Gallery>, id: &str) -> Result<(), Box<dyn Error>> {
    if rt.focused() != Some(id) {
        return Err(format!("focus is not {id}").into());
    }
    let press = KeyPress::new(Key::Enter, Modifiers::default());
    if !rt.key(&press)? && !rt.dispatch(Event::Activate)? {
        return Err("Enter was not accepted".into());
    }
    Ok(())
}
fn bounds(rt: &Runtime<Gallery>) -> Result<Option<[f32; 4]>, Box<dyn Error>> {
    let Some(id) = rt.dom().by_id(PANEL) else {
        return Ok(None);
    };
    let node = rt
        .computed()
        .ok_or("layout absent")?
        .nodes
        .get(id.index())
        .ok_or("panel layout absent")?;
    let b = node.bounds;
    if ![b.x, b.y, b.width, b.height].iter().all(|v| v.is_finite())
        || b.width <= 0.
        || b.height <= 0.
    {
        return Err("invalid panel bounds".into());
    }
    Ok(Some([b.x, b.y, b.width, b.height]))
}
fn frame(
    rt: &mut Runtime<Gallery>,
    renderer: &mut Renderer,
    out: &Path,
    label: &str,
    size: [u32; 2],
    ms: f64,
) -> Result<serde_json::Value, Box<dyn Error>> {
    rt.set_time(ms);
    let list = rt.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    let image = renderer.capture_extended(&list, size[0], size[1], 1.)?;
    let filename = format!("{label}.png");
    save(&image, &out.join(&filename))?;
    let panel = bounds(rt)?;
    if let Some(b) = panel {
        if b[0] < -0.75
            || b[1] < -0.75
            || b[0] + b[2] > size[0] as f32 + 0.75
            || b[1] + b[3] > size[1] as f32 + 0.75
        {
            return Err("panel outside viewport".into());
        }
    }
    Ok(
        serde_json::json!({"label":label,"png":filename,"clock_ms":ms,"viewport":size,"panel":panel,"focus":rt.focused(),"reduced_motion":rt.reduced_motion()}),
    )
}
fn height(row: &serde_json::Value) -> Result<f64, Box<dyn Error>> {
    row["panel"][3]
        .as_f64()
        .ok_or_else(|| "panel height unavailable".into())
}
fn gallery(size: [u32; 2], modal: bool) -> Result<Runtime<Gallery>, Box<dyn Error>> {
    let mut rt = Runtime::new(Gallery::default())?;
    rt.set_viewport(size[0] as f32, size[1] as f32)?;
    rt.set_reduced_motion(true); // Settle setup without claiming normal motion.
    activate(&mut rt, "section-2")?;
    activate(&mut rt, "bottom-sheet-demo-show")?;
    if modal {
        activate(&mut rt, "theme")?;
        activate(&mut rt, "bottom-sheet-demo-anchors-mode")?;
        activate(&mut rt, "bottom-sheet-demo-rtl")?;
        activate(&mut rt, "bottom-sheet-demo-modal")?;
        activate(&mut rt, "bottom-sheet-demo-scale")?;
        activate(&mut rt, "bottom-sheet-demo-skip-peek")?;
    }
    Ok(rt)
}
fn check_reference(path: &Path) -> Result<(), Box<dyn Error>> {
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let standard = serde_json::json!([
        [40, 0.09348],
        [100, 0.772831],
        [200, 0.950612],
        [300, 0.9914]
    ]);
    let modal = serde_json::json!([[70, 0.635701], [175, 0.950612], [280, 0.994801]]);
    if data["standard_400_ms"] != standard || data["modal_350_ms"] != modal {
        return Err("reference fractions differ".into());
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 3 {
        return Err("usage: direct-motion OUTPUT_DIR emphasized-reference.json".into());
    }
    let out = Path::new(&args[1]);
    let reference = Path::new(&args[2]);
    check_reference(reference)?;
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
    let mut all = Vec::new();
    let wide = [960, 760];
    let mut rt = gallery(wide, false)?;
    focus(&mut rt, &mut renderer, wide, OPEN)?;
    enter(&mut rt, OPEN)?;
    rt.set_time(0.);
    render(&mut rt, &mut renderer, wide)?;
    focus(&mut rt, &mut renderer, wide, HANDLE)?;
    let start = frame(&mut rt, &mut renderer, out, "standard-peek", wide, 0.)?;
    let from = height(&start)?;
    let to = 624.;
    if (from - 206.).abs() > 0.75 {
        return Err("standard Peek geometry differs".into());
    }
    rt.set_reduced_motion(false);
    enter(&mut rt, HANDLE)?;
    all.push(start);
    all.push(frame(
        &mut rt,
        &mut renderer,
        out,
        "standard-start-0",
        wide,
        0.,
    )?);
    for (ms, fraction) in [
        (40., 0.09348),
        (100., 0.772831),
        (200., 0.950612),
        (300., 0.9914),
    ] {
        let row = frame(
            &mut rt,
            &mut renderer,
            out,
            &format!("standard-{ms:.0}"),
            wide,
            ms,
        )?;
        if (height(&row)? - (from + (to - from) * fraction)).abs() > 0.75 || row["focus"] != HANDLE
        {
            return Err("standard motion geometry or focus differs".into());
        }
        all.push(row);
    }
    let end = frame(
        &mut rt,
        &mut renderer,
        out,
        "standard-expanded-400",
        wide,
        400.,
    )?;
    if (height(&end)? - to).abs() > 0.75 || end["focus"] != HANDLE {
        return Err("standard endpoint differs".into());
    }
    all.push(end);
    let compact = [320, 580];
    let mut modal = gallery(compact, true)?;
    focus(&mut modal, &mut renderer, compact, OPEN)?;
    enter(&mut modal, OPEN)?;
    modal.set_time(0.);
    render(&mut modal, &mut renderer, compact)?;
    focus(&mut modal, &mut renderer, compact, CLOSE)?;
    let start = frame(
        &mut modal,
        &mut renderer,
        out,
        "modal-expanded",
        compact,
        0.,
    )?;
    let from = height(&start)?;
    if (from - 556.).abs() > 0.75 {
        return Err("modal expanded geometry differs".into());
    }
    modal.set_reduced_motion(false);
    enter(&mut modal, CLOSE)?;
    all.push(start);
    all.push(frame(
        &mut modal,
        &mut renderer,
        out,
        "modal-start-0",
        compact,
        0.,
    )?);
    for (ms, fraction) in [(70., 0.635701), (175., 0.950612), (280., 0.994801)] {
        let row = frame(
            &mut modal,
            &mut renderer,
            out,
            &format!("modal-{ms:.0}"),
            compact,
            ms,
        )?;
        if (height(&row)? - from * (1. - fraction)).abs() > 0.75 {
            return Err("modal exit geometry differs".into());
        }
        all.push(row);
    }
    let closed = frame(
        &mut modal,
        &mut renderer,
        out,
        "modal-closed-350",
        compact,
        350.,
    )?;
    if !closed["panel"].is_null() || closed["focus"] != OPEN {
        return Err("modal close or focus return differs".into());
    }
    all.push(closed);
    // Fresh runtimes prove the same endpoints without advancing the clock.
    let mut reduced = gallery(wide, false)?;
    focus(&mut reduced, &mut renderer, wide, OPEN)?;
    enter(&mut reduced, OPEN)?;
    reduced.set_time(0.);
    render(&mut reduced, &mut renderer, wide)?;
    focus(&mut reduced, &mut renderer, wide, HANDLE)?;
    enter(&mut reduced, HANDLE)?;
    let snap = frame(
        &mut reduced,
        &mut renderer,
        out,
        "standard-reduced-expanded",
        wide,
        0.,
    )?;
    if (height(&snap)? - to).abs() > 0.75 || snap["focus"] != HANDLE {
        return Err("standard reduced endpoint differs".into());
    }
    all.push(snap);
    let mut reduced_modal = gallery(compact, true)?;
    focus(&mut reduced_modal, &mut renderer, compact, OPEN)?;
    enter(&mut reduced_modal, OPEN)?;
    reduced_modal.set_time(0.);
    render(&mut reduced_modal, &mut renderer, compact)?;
    focus(&mut reduced_modal, &mut renderer, compact, CLOSE)?;
    enter(&mut reduced_modal, CLOSE)?;
    let snap = frame(
        &mut reduced_modal,
        &mut renderer,
        out,
        "modal-reduced-closed",
        compact,
        0.,
    )?;
    if !snap["panel"].is_null() || snap["focus"] != OPEN {
        return Err("modal reduced endpoint differs".into());
    }
    all.push(snap);
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"reference":std::fs::read_to_string(reference)?,"scope":"direct Runtime<Gallery> Metal; separate from stock Page/CLI/MCP","standard_expected_ms":400,"modal_expected_ms":350,"frames":all}),
        )?,
    )?;
    Ok(())
}
