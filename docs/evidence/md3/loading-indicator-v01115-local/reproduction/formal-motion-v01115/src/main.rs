//! Controlled Material Loading Indicator app; no stock Gallery host.
use std::{error::Error, fs::File, path::Path};
use surface::{Color, Length, Node, Rect, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, Application, Runtime, View};
use surface_material::{LoadingIndicatorMotion, LoadingIndicatorOptions, LoadingKind, Theme};
use surface_wgpu::{Capture, Renderer};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const DEFAULT: &str = "loading-motion-default";
const CONTAINED: &str = "loading-motion-contained";
const DETERMINATE: &str = "loading-motion-determinate";
const TIMES: [u32; 9] = [0, 90, 650, 1300, 1950, 2600, 3250, 3900, 4550];
struct Model {
    dark: bool,
    motion: LoadingIndicatorMotion,
}
impl Application for Model {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.motion.advance(&frame, true)
    }
    fn view(&self) -> View<()> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let options = |id, name, kind| LoadingIndicatorOptions {
            id,
            name,
            kind,
            size: 48.,
        };
        View::new(
            Node::new(Role::Window, "Loading motion fixture")
                .id("loading-motion-page")
                .styled(
                    Style::row()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .padding(24.)
                        .gap(16.)
                        .background(theme.background)
                        .foreground(theme.on_background),
                ),
        )
        .children([
            theme.loading_indicator_with_motion(
                options(DEFAULT, "Loading", LoadingKind::Default),
                &self.motion,
            ),
            theme.loading_indicator_with_motion(
                options(CONTAINED, "Reading", LoadingKind::Contained),
                &self.motion,
            ),
            theme.loading_indicator_with_progress(
                options(DETERMINATE, "Progress", LoadingKind::Default),
                0.5,
            ),
        ])
    }
}
fn require(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn bounds(rt: &Runtime<Model>, id: &str) -> Result<Rect> {
    let n = rt.dom().by_id(id).ok_or("missing indicator")?;
    Ok(rt.computed().ok_or("missing layout")?.nodes[n.index()].bounds)
}
fn save(image: &Capture, path: &Path) -> Result<()> {
    let mut e = png::Encoder::new(File::create_new(path)?, image.width, image.height);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&image.rgba)?;
    Ok(())
}
fn mask(image: &Capture, rect: Rect, ink: Color) -> Result<Vec<(u32, u32)>> {
    let (x, y, w, h) = (
        rect.x.round() as u32,
        rect.y.round() as u32,
        rect.width.round() as u32,
        rect.height.round() as u32,
    );
    require(
        x + w <= image.width && y + h <= image.height,
        "indicator outside image",
    )?;
    let mut out = Vec::new();
    for row in 0..h {
        for col in 0..w {
            let i = (((y + row) * image.width + x + col) * 4) as usize;
            if image.rgba[i..i + 4] == [ink.0, ink.1, ink.2, ink.3] {
                out.push((col, row));
            }
        }
    }
    Ok(out)
}
fn extent(mask: &[(u32, u32)]) -> Result<[u32; 4]> {
    require(mask.len() > 120, "indicator has too little ink")?;
    Ok([
        mask.iter().map(|p| p.0).min().unwrap(),
        mask.iter().map(|p| p.1).min().unwrap(),
        mask.iter().map(|p| p.0).max().unwrap(),
        mask.iter().map(|p| p.1).max().unwrap(),
    ])
}
fn frame(
    rt: &mut Runtime<Model>,
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    phase: &str,
    size: [u32; 2],
    ms: u32,
) -> Result<(Vec<Vec<(u32, u32)>>, serde_json::Value)> {
    rt.set_time(f64::from(ms));
    let display = rt.render_extended(size[0] as f32, size[1] as f32, &mut renderer.text)?;
    let theme = if rt.app().dark {
        Theme::dark()
    } else {
        Theme::light()
    };
    let colors = [
        theme.colors.primary,
        theme.colors.on_primary_container,
        theme.colors.primary,
    ];
    let ids = [DEFAULT, CONTAINED, DETERMINATE];
    let mut boxes = Vec::new();
    let mut masks = Vec::new();
    let mut extents = Vec::new();
    let image = renderer.capture_extended(&display, size[0], size[1], 1.)?;
    for (id, color) in ids.into_iter().zip(colors) {
        let node = rt
            .dom()
            .get(rt.dom().by_id(id).ok_or("missing semantic indicator")?)?;
        require(node.role() == Role::Progress, "wrong indicator role")?;
        let expected_name = match id {
            DEFAULT => "Loading",
            CONTAINED => "Reading",
            _ => "Progress",
        };
        require(
            node.name() == expected_name && !node.is_tab_stop(),
            "indicator name or focus differs",
        )?;
        require(
            (id == DETERMINATE) == node.range_value().is_some(),
            "progress range differs",
        )?;
        if let Some(range) = node.range_value() {
            require(
                range.min == 0. && range.max == 1. && range.value == 0.5,
                "fixed progress value differs",
            )?;
        }
        let outer = bounds(rt, id)?;
        let shape = bounds(rt, &format!("{id}-shape"))?;
        require(
            (outer.width - 48.).abs() < 0.01
                && (outer.height - 48.).abs() < 0.01
                && (shape.width - 38.).abs() < 0.01
                && (shape.height - 38.).abs() < 0.01
                && (shape.x + 19. - outer.x - 24.).abs() < 0.01
                && (shape.y + 19. - outer.y - 24.).abs() < 0.01,
            "indicator geometry differs",
        )?;
        let x = (outer.x + 24.).floor() as u32;
        let y = (outer.y + 3.).floor() as u32;
        let i = ((y * image.width + x) * 4) as usize;
        let background = if id == CONTAINED {
            theme.colors.primary_container
        } else {
            theme.background
        };
        require(
            image.rgba[i..i + 4] == [background.0, background.1, background.2, background.3],
            "contained or transparent top pixel differs",
        )?;
        let pixels = mask(&image, outer, color)?;
        let ex = extent(&pixels)?;
        require(
            ex[0] >= 5 && ex[1] >= 5 && ex[2] < 43 && ex[3] < 43,
            "ink escapes active box",
        )?;
        boxes.push([outer.x, outer.y, outer.width, outer.height]);
        extents.push(ex);
        masks.push(pixels);
    }
    let png = format!("{profile}-{phase}.png");
    save(&image, &out.join(&png))?;
    let pose = rt.app().motion.pose();
    let data = serde_json::json!({"profile":profile,"phase":phase,"time_ms":ms,"viewport":size,"png":png,"indeterminate_elapsed_ms":rt.app().motion.elapsed_ms(),"shape_index":pose.shape_index,"morph":pose.morph,"rotation_degrees":pose.rotation_degrees,"bounds":boxes,"ink_pixels":masks.iter().map(Vec::len).collect::<Vec<_>>(),"ink_extents":extents,"needs_frame":rt.needs_frame()});
    std::fs::write(
        out.join(format!("{profile}-{phase}.json")),
        serde_json::to_vec_pretty(&data)?,
    )?;
    Ok((masks, data))
}
fn run_profile(
    renderer: &mut Renderer,
    out: &Path,
    profile: &str,
    size: [u32; 2],
    dark: bool,
) -> Result<Vec<serde_json::Value>> {
    let mut rt = Runtime::new(Model {
        dark,
        motion: LoadingIndicatorMotion::default(),
    })?;
    rt.set_viewport(size[0] as f32, size[1] as f32)?;
    let mut frames = Vec::new();
    let mut previous = Vec::new();
    let mut baseline = None;
    for ms in TIMES {
        let (masks, data) = frame(&mut rt, renderer, out, profile, &format!("t{ms}"), size, ms)?;
        if let Some(first) = &baseline {
            require(&masks[2] == first, "fixed determinate mask changed")?;
        } else {
            baseline = Some(masks[2].clone());
        }
        require(
            masks[0] == masks[1],
            "Default and Contained outlines differ",
        )?;
        if ms == 90 {
            require(masks[0] != previous[0], "intermediate contour did not move")?;
        }
        if ms % 650 == 0 && ms < 4550 {
            require(!previous.contains(&masks[0]), "duplicate contour phase")?;
            require(
                rt.app().motion.pose().shape_index == (ms / 650) as usize,
                "shape phase index differs",
            )?;
            previous.push(masks[0].clone());
        }
        frames.push(data);
    }
    require(rt.needs_frame(), "normal motion stopped requesting frames")?;
    rt.set_reduced_motion(true);
    let (reduced, a) = frame(&mut rt, renderer, out, profile, "reduced", size, 4600)?;
    let (later, b) = frame(&mut rt, renderer, out, profile, "reduced-later", size, 9000)?;
    require(
        reduced[0] == previous[0] && reduced == later && !rt.needs_frame(),
        "reduced motion not fixed at initial pose",
    )?;
    frames.extend([a, b]);
    Ok(frames)
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    require(
        args.len() == 2,
        "usage: surface-loading-motion-fixture NEW_OUTPUT_DIR",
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
        serde_json::to_vec_pretty(
            &serde_json::json!({"status":"PASS","adapter":format!("{info:?}"),"backend":format!("{:?}",info.backend),"scope":"controlled public Loading Indicator app and offscreen Metal, not stock Gallery","frames":frames,"limits":["separate locked build/source binder and zero-window guard required","logical clock and offscreen pixels do not prove physical interaction, OS settings or spoken accessibility","phase checks do not establish all times or upstream AndroidX exact motion"]}),
        )?,
    )?;
    Ok(())
}
