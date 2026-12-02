//! Direct, offscreen Gallery Snackbar timing. Build against the recorded Surface source.
use std::{error::Error, fs::File, path::Path};
use surface_app::{Event, Runtime};
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const FIRST: &str = "gallery-snackbar-1";
const STATUS: &str = "gallery-snackbar-1-text";
const ACTION: &str = "gallery-snackbar-1-action";
const CLOSE: &str = "gallery-snackbar-1-dismiss";

fn require(value: bool, message: &str) -> Result<()> {
    if !value {
        return Err(message.into());
    }
    Ok(())
}

fn activate(runtime: &mut Runtime<Gallery>, stable_id: &str) -> Result<()> {
    require(
        runtime.activate(stable_id)?,
        &format!("{stable_id} did not activate"),
    )
}

fn save(image: &Capture, path: &Path) -> Result<()> {
    let mut encoder = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}

struct Trial<'a> {
    runtime: Runtime<Gallery>,
    renderer: &'a mut Renderer,
    out: &'a Path,
    profile: &'a str,
    size: [u32; 2],
    reduced: bool,
}

impl Trial<'_> {
    fn refresh(&mut self) -> Result<()> {
        self.runtime.render_extended(
            self.size[0] as f32,
            self.size[1] as f32,
            &mut self.renderer.text,
        )?;
        Ok(())
    }

    fn bounds(&self, name: &str) -> Option<[f32; 4]> {
        let node = self.runtime.dom().by_id(name)?;
        let bounds = self.runtime.computed()?.nodes.get(node.index())?.bounds;
        Some([bounds.x, bounds.y, bounds.width, bounds.height])
    }

    fn ax_counts(&self) -> Result<[bool; 3]> {
        let frame = self
            .runtime
            .accessibility_frame()
            .ok_or("AX frame absent")?;
        Ok([STATUS, ACTION, CLOSE].map(|id| {
            self.runtime
                .dom()
                .by_id(id)
                .is_some_and(|node| frame.node(node).is_some())
        }))
    }

    fn capture(&mut self, tag: &str, time_ms: f64) -> Result<serde_json::Value> {
        self.runtime.set_time(time_ms);
        let list = self.runtime.render_extended(
            self.size[0] as f32,
            self.size[1] as f32,
            &mut self.renderer.text,
        )?;
        let capture = self
            .renderer
            .capture_extended(&list, self.size[0], self.size[1], 1.)?;
        let label = format!("{}-{tag}", self.profile);
        let filename = format!("{label}.png");
        save(&capture, &self.out.join(&filename))?;
        Ok(serde_json::json!({
            "label": label, "png": filename, "time_ms": time_ms, "size": self.size,
            "reduced": self.reduced, "panel": self.bounds(FIRST), "status": self.bounds(STATUS),
            "action": self.bounds(ACTION), "close": self.bounds(CLOSE),
            "ax": self.ax_counts()?, "focused": self.runtime.focused(),
        }))
    }
}

fn run_profile(
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    compact: bool,
    reduced: bool,
    frames: &mut Vec<serde_json::Value>,
) -> Result<()> {
    let size = if compact { [320, 720] } else { [960, 804] };
    let owner = if compact {
        "snackbar-show-long"
    } else {
        "snackbar-show-undo"
    };
    let mut runtime = Runtime::new(Gallery::default())?;
    runtime.set_viewport(size[0] as f32, size[1] as f32)?;
    runtime.set_reduced_motion(reduced);
    activate(&mut runtime, "section-2")?;
    if compact {
        for id in ["theme", "snackbar-direction", "snackbar-scale"] {
            activate(&mut runtime, id)?;
        }
    }
    let mut trial = Trial {
        runtime,
        renderer,
        out,
        profile,
        size,
        reduced,
    };
    trial.runtime.set_time(0.);
    activate(&mut trial.runtime, owner)?;
    // Measure at a fixed time before taking any motion sample.
    trial.refresh()?;
    trial.refresh()?;
    frames.push(trial.capture("entry-0", 0.)?);
    frames.push(trial.capture("entry-60", 60.)?);
    frames.push(trial.capture("rest-900", 900.)?);
    frames.push(trial.capture("persistent-20000", 20000.)?);
    require(
        trial.ax_counts()? == [true; 3],
        "actionable status did not survive past the passive timeout",
    )?;
    let [x, y, w, h] = trial.bounds(CLOSE).ok_or("close target absent")?;
    require(w >= 48. && h >= 48., "close target is too small")?;
    let [x, y] = [x + w / 2., y + h / 2.];
    trial.runtime.dispatch(Event::PointerDown { x, y })?;
    trial.refresh()?;
    require(
        trial.ax_counts()? == [true; 3],
        "pointer-down triggered dismissal",
    )?;
    trial.runtime.dispatch(Event::PointerUp { x, y })?;
    frames.push(trial.capture("exit-20000", 20000.)?);
    require(
        trial.ax_counts()? == [false; 3],
        "retiring controls stayed in accessibility",
    )?;
    require(
        trial.runtime.focused() == Some(owner),
        "close did not restore the initiating focus",
    )?;
    frames.push(trial.capture("exit-20016", 20016.)?);
    frames.push(trial.capture("closed-20620", 20620.)?);
    require(
        trial.bounds(FIRST).is_none(),
        "closed panel retained layout",
    )?;
    Ok(())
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
    let mut frames = Vec::new();
    for (profile, compact, reduced) in [
        ("wide-normal", false, false),
        ("wide-reduced", false, true),
        ("compact-normal", true, false),
        ("compact-reduced", true, true),
    ] {
        run_profile(&mut renderer, out, profile, compact, reduced, &mut frames)?;
    }
    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter": format!("{info:?}"),
            "path": "controlled clock, direct Gallery Runtime with offscreen Metal",
            "frames": frames,
        }))?,
    )?;
    Ok(())
}
