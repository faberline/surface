//! Direct, offscreen Side Sheet motion in the exact Gallery Runtime.
use std::{error::Error, fs::File, path::Path};

use surface_app::Runtime;
use surface_material_gallery::Gallery;
use surface_wgpu::{Capture, Renderer};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SECTION: &str = "section-2";
const SHOW: &str = "side-sheet-demo-show";
const OPEN: &str = "sheet-demo-open";
const PANEL: &str = "sheet-demo-panel";
const HEADER: &str = "sheet-demo-panel-header";
const CONTENT: &str = "sheet-demo-panel-content";
const CLOSE: &str = "sheet-demo-panel-close";
const LAYER: &str = "sheet-demo-panel-layer";
const MAIN_STATUS: &str = "sheet-demo-main-status";

const SETTLE_MS: f64 = 275.0;
const MID_MS: f64 = SETTLE_MS / 2.0;
const END_MS: f64 = SETTLE_MS + 25.0;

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
    main_status_before: Option<String>,
    frames: Vec<serde_json::Value>,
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

    fn bounds(&self, stable_id: &str) -> Option<[f32; 4]> {
        let node = self.runtime.dom().by_id(stable_id)?;
        let bounds = self.runtime.computed()?.nodes.get(node.index())?.bounds;
        Some([bounds.x, bounds.y, bounds.width, bounds.height])
    }

    fn text(&self, stable_id: &str) -> Option<String> {
        let id = self.runtime.dom().by_id(stable_id)?;
        self.runtime
            .dom()
            .get(id)
            .ok()?
            .text_value()
            .map(str::to_owned)
    }

    fn node_summary(&self, stable_id: &str) -> serde_json::Value {
        let Some(id) = self.runtime.dom().by_id(stable_id) else {
            return serde_json::Value::Null;
        };
        let Some(node) = self.runtime.dom().get(id).ok() else {
            return serde_json::Value::Null;
        };
        serde_json::json!({
            "id": stable_id,
            "role": format!("{:?}", node.role()),
            "name": node.name(),
            "text": node.text_value(),
            "bounds": self.bounds(stable_id),
        })
    }

    fn capture(&mut self, label: &str, time_ms: f64) -> Result<serde_json::Value> {
        self.runtime.set_time(time_ms);
        let list = self.runtime.render_extended(
            self.size[0] as f32,
            self.size[1] as f32,
            &mut self.renderer.text,
        )?;
        let image = self
            .renderer
            .capture_extended(&list, self.size[0], self.size[1], 1.0)?;
        let name = format!("{}-{label}.png", self.profile);
        save(&image, &self.out.join(&name))?;

        let status = self.text(MAIN_STATUS);
        if let Some(initial) = &self.main_status_before {
            require(
                status.as_ref() == Some(initial),
                "Side Sheet motion changed the unrelated main action count",
            )?;
        } else {
            self.main_status_before = status.clone();
        }

        let frame = serde_json::json!({
            "profile": self.profile,
            "label": label,
            "png": name,
            "size": self.size,
            "time_ms": time_ms,
            "reduced_motion": self.reduced,
            "focused": self.runtime.focused(),
            "main_status": status,
            "panel": self.node_summary(PANEL),
            "header": self.node_summary(HEADER),
            "content": self.node_summary(CONTENT),
            "close": self.node_summary(CLOSE),
            "layer": self.node_summary(LAYER),
        });
        self.frames.push(frame.clone());
        Ok(frame)
    }
}

fn setup<'a>(
    renderer: &'a mut Renderer,
    out: &'a Path,
    profile: &'static str,
    compact: bool,
    reduced: bool,
) -> Result<Trial<'a>> {
    let size = if compact { [320, 580] } else { [960, 804] };
    let mut runtime = Runtime::new(Gallery::default())?;
    runtime.set_viewport(size[0] as f32, size[1] as f32)?;
    runtime.set_reduced_motion(reduced);
    runtime.set_time(0.0);

    activate(&mut runtime, SECTION)?;
    activate(&mut runtime, SHOW)?;
    if compact {
        for id in [
            "theme",
            "sheet-demo-rtl",
            "sheet-demo-scale",
            "sheet-demo-detached",
            "sheet-demo-modal",
        ] {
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
        main_status_before: None,
        frames: Vec::new(),
    };
    trial.refresh()?;
    Ok(trial)
}

fn visible(bounds: Option<[f32; 4]>, width: u32, height: u32) -> bool {
    bounds.is_some_and(|[x, y, w, h]| {
        x >= -0.5
            && y >= -0.5
            && w > 0.0
            && h > 0.0
            && x + w <= width as f32 + 0.5
            && y + h <= height as f32 + 0.5
    })
}

fn same_bounds(left: Option<[f32; 4]>, right: Option<[f32; 4]>) -> bool {
    match (left, right) {
        (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.5),
        (None, None) => true,
        _ => false,
    }
}

fn run_normal(
    renderer: &mut Renderer,
    out: &Path,
    profile: &'static str,
    compact: bool,
) -> Result<Vec<serde_json::Value>> {
    let mut trial = setup(renderer, out, profile, compact, false)?;
    let size = trial.size;
    trial.capture("closed-before", 0.0)?;

    activate(&mut trial.runtime, OPEN)?;
    trial.capture("open-start", 0.0)?;
    let panel_start = trial.bounds(PANEL);
    trial.capture("open-mid", MID_MS)?;
    let panel_mid = trial.bounds(PANEL);
    trial.capture("open-end", END_MS)?;
    let panel_end = trial.bounds(PANEL);
    require(
        panel_end.is_some(),
        "Side Sheet panel was absent at the open endpoint",
    )?;
    require(
        !same_bounds(panel_start, panel_mid) && !same_bounds(panel_mid, panel_end),
        "controlled clock did not produce distinct open start, middle, and end geometry",
    )?;
    require(
        visible(panel_end, size[0], size[1]),
        "Side Sheet panel did not finish inside the viewport",
    )?;

    activate(&mut trial.runtime, CLOSE)?;
    trial.capture("close-start", END_MS)?;
    let closing_start = trial.bounds(PANEL);
    trial.capture("close-mid", END_MS + MID_MS)?;
    let closing_mid = trial.bounds(PANEL);
    trial.capture("close-end", END_MS * 2.0 + 50.0)?;
    let closing_end = trial.bounds(PANEL);
    require(
        !same_bounds(closing_start, closing_mid)
            && closing_end.is_none()
            && trial.runtime.focused() == Some(OPEN),
        "Side Sheet dismissal did not settle, remove the panel, and restore opener focus",
    )?;

    Ok(trial.frames)
}

fn run_reduced(
    renderer: &mut Renderer,
    out: &Path,
    profile: &'static str,
    compact: bool,
) -> Result<Vec<serde_json::Value>> {
    let mut trial = setup(renderer, out, profile, compact, true)?;
    let size = trial.size;
    trial.capture("closed-before", 0.0)?;

    activate(&mut trial.runtime, OPEN)?;
    let opened = trial.capture("open-immediate", 0.0)?;
    let panel = trial.bounds(PANEL);
    require(
        visible(panel, size[0], size[1]),
        "Reduce Motion did not place the Side Sheet at the open endpoint immediately",
    )?;
    require(
        opened["reduced_motion"] == true,
        "reduced-motion frame record differs",
    )?;

    activate(&mut trial.runtime, CLOSE)?;
    trial.capture("close-immediate", 0.0)?;
    require(
        trial.bounds(PANEL).is_none() && trial.runtime.focused() == Some(OPEN),
        "Reduce Motion did not remove the closed panel and restore opener focus immediately",
    )?;
    Ok(trial.frames)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    require(
        args.len() == 2,
        "usage: side-sheet-direct-motion NEW_OUTPUT_DIR",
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
        info.backend == wgpu::Backend::Metal,
        "Apple Metal adapter required",
    )?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;

    let mut frames = Vec::new();
    frames.extend(run_normal(
        &mut renderer,
        out,
        "wide-standard-coplanar",
        false,
    )?);
    frames.extend(run_reduced(
        &mut renderer,
        out,
        "wide-standard-coplanar-reduced",
        false,
    )?);
    frames.extend(run_normal(
        &mut renderer,
        out,
        "compact-modal-detached-dark-rtl-200",
        true,
    )?);
    frames.extend(run_reduced(
        &mut renderer,
        out,
        "compact-modal-detached-dark-rtl-200-reduced",
        true,
    )?);

    std::fs::write(
        out.join("report.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter": format!("{info:?}"),
            "backend": "Metal",
            "path": "controlled Gallery Runtime clock with offscreen WebGPU Metal captures",
            "settle_ms": SETTLE_MS,
            "profiles": [
                {"name": "wide-standard-coplanar", "size": [960, 804], "dark": false,
                 "rtl": false, "text_scale": 1, "reduced_motion": false},
                {"name": "wide-standard-coplanar-reduced", "size": [960, 804], "dark": false,
                 "rtl": false, "text_scale": 1, "reduced_motion": true},
                {"name": "compact-modal-detached-dark-rtl-200", "size": [320, 580], "dark": true,
                 "rtl": true, "text_scale": 2, "reduced_motion": false},
                {"name": "compact-modal-detached-dark-rtl-200-reduced", "size": [320, 580], "dark": true,
                 "rtl": true, "text_scale": 2, "reduced_motion": true}
            ],
            "frames": frames,
            "warnings": [
                "This direct Runtime fixture does not exercise the native platform touch router.",
                "Offscreen Metal captures do not prove physical touch or spoken screen-reader output."
            ]
        }))?,
    )?;
    Ok(())
}
