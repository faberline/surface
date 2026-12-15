use std::ops::Range;

use surface::{EdgeFade, ExtendedPaintOp, PaintTransform, Rect};
use wgpu::util::DeviceExt;

use crate::{ExtendedRenderError, RasterSpace};

// The intermediate is in the same space and format as the target. It needs
// enough alpha precision to store the coverage from the ordinary draw lanes.
pub(super) fn supports_format(format: wgpu::TextureFormat) -> bool {
    use wgpu::TextureFormat::*;
    matches!(
        format,
        Rgba8Unorm | Rgba8UnormSrgb | Bgra8Unorm | Bgra8UnormSrgb | Rgba16Float
    )
}

pub(super) fn validate(ops: &[ExtendedPaintOp]) -> Result<(), ExtendedRenderError> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum ScopeKind {
        Legacy,
        Rounded,
        EdgeFade,
    }
    let valid_rect = |r: &Rect| {
        [r.x, r.y, r.width, r.height, r.x + r.width, r.y + r.height]
            .iter()
            .all(|v| v.is_finite())
            && r.width >= 0.
            && r.height >= 0.
    };
    let mut stack = Vec::new();
    let mut legacy_open = false;
    for op in ops {
        match op {
            ExtendedPaintOp::BeginOpacityGroup { .. }
            | ExtendedPaintOp::BeginTransformGroup { .. } => {
                if legacy_open {
                    return Err(ExtendedRenderError::InvalidOpacityGroup(
                        "groups cannot nest",
                    ));
                }
                match op {
                    ExtendedPaintOp::BeginOpacityGroup { opacity }
                        if !(0. ..=1.).contains(opacity) =>
                    {
                        return Err(ExtendedRenderError::InvalidOpacityGroup(
                            "opacity must be finite and between zero and one",
                        ));
                    }
                    ExtendedPaintOp::BeginTransformGroup { transform } if !transform.is_valid() => {
                        return Err(ExtendedRenderError::InvalidPaintTransform(
                            "rectangles must have finite edges and positive area, radius must be finite and nonnegative, and opacity must be in 0..=1",
                        ));
                    }
                    _ => {}
                }
                legacy_open = true;
                stack.push(ScopeKind::Legacy);
            }
            ExtendedPaintOp::EndOpacityGroup => {
                if stack.pop() != Some(ScopeKind::Legacy) {
                    return Err(ExtendedRenderError::InvalidOpacityGroup(
                        "end without a start",
                    ));
                }
                legacy_open = false;
            }
            ExtendedPaintOp::BeginRoundedClip { rect, clip, radius } => {
                if !valid_rect(rect)
                    || rect.width == 0.
                    || rect.height == 0.
                    || !valid_rect(clip)
                    || !radius.is_finite()
                    || *radius < 0.
                {
                    return Err(ExtendedRenderError::InvalidPaintTransform(
                        "invalid rounded clip geometry",
                    ));
                }
                stack.push(ScopeKind::Rounded);
            }
            ExtendedPaintOp::EndRoundedClip if stack.pop() != Some(ScopeKind::Rounded) => {
                return Err(ExtendedRenderError::InvalidOpacityGroup(
                    "end without a start",
                ));
            }
            ExtendedPaintOp::BeginEdgeFade { rect, clip, fade } => {
                if !valid_rect(rect)
                    || rect.width == 0.
                    || rect.height == 0.
                    || !valid_rect(clip)
                    || !fade.is_valid()
                {
                    return Err(ExtendedRenderError::InvalidPaintTransform(
                        "invalid edge fade geometry",
                    ));
                }
                stack.push(ScopeKind::EdgeFade);
            }
            ExtendedPaintOp::EndEdgeFade if stack.pop() != Some(ScopeKind::EdgeFade) => {
                return Err(ExtendedRenderError::InvalidOpacityGroup(
                    "end without a start",
                ));
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err(ExtendedRenderError::InvalidOpacityGroup(
            "start without an end",
        ));
    }
    Ok(())
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Instance {
    source: [f32; 4],
    destination: [f32; 4],
    clip: [f32; 4],
    radius: f32,
    opacity: f32,
}

const OPACITY_ATTRIBUTES: [wgpu::VertexAttribute; 1] = [wgpu::VertexAttribute {
    format: wgpu::VertexFormat::Float32,
    offset: std::mem::offset_of!(Instance, opacity) as u64,
    shader_location: 0,
}];
const TRANSFORM_ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x2];

#[derive(Clone, Copy)]
pub(super) struct Transform {
    instance: Instance,
    scissor: [u32; 4],
}

#[derive(Clone, Copy)]
pub(super) enum Effect {
    Opacity(f32),
    Transform(Transform),
    Rounded(Transform),
    EdgeFade(Transform),
}

impl Effect {
    pub(super) fn transform(
        transform: PaintTransform,
        space: RasterSpace,
    ) -> Result<Self, ExtendedRenderError> {
        let scale = |rect: Rect| {
            Rect::new(
                rect.x * space.scale,
                rect.y * space.scale,
                rect.width * space.scale,
                rect.height * space.scale,
            )
        };
        let radius = transform
            .radius
            .min(transform.clip.width.min(transform.clip.height) * 0.5);
        let device = PaintTransform {
            source: scale(transform.source),
            destination: scale(transform.destination),
            clip: scale(transform.clip),
            radius: radius * space.scale,
            opacity: transform.opacity,
        };
        if !device.is_valid() {
            return Err(ExtendedRenderError::InvalidPaintTransform(
                "scaled geometry cannot be represented in device pixels",
            ));
        }
        if device.opacity == 0. {
            return Ok(Self::Opacity(0.));
        }
        let viewport = Rect::new(0., 0., space.width as f32, space.height as f32);
        if device.source == device.destination
            && device.radius == 0.
            && device.source.intersect(viewport) == viewport
            && device.clip.intersect(viewport) == viewport
        {
            return Ok(Self::Opacity(device.opacity));
        }
        let bounds = device
            .destination
            .intersect(device.clip)
            .intersect(viewport);
        if bounds.width == 0. || bounds.height == 0. {
            return Ok(Self::Opacity(0.));
        }
        // Allow the antialias fringe outside the rectangles. The shader
        // evaluates actual fractional bounds and rounded intersections.
        let fringe = Rect::new(
            bounds.x - 0.5,
            bounds.y - 0.5,
            bounds.width + 1.,
            bounds.height + 1.,
        );
        let scissor = RasterSpace { scale: 1., ..space }
            .scissor(fringe)
            .expect("visible bounds and their fringe intersect the device viewport");
        let to_array = |rect: Rect| [rect.x, rect.y, rect.width, rect.height];
        Ok(Self::Transform(Transform {
            instance: Instance {
                source: to_array(device.source),
                destination: to_array(device.destination),
                clip: to_array(device.clip),
                radius: device.radius,
                opacity: device.opacity,
            },
            scissor,
        }))
    }

    pub(super) fn rounded(
        rect: Rect,
        clip: Rect,
        radius: f32,
        space: RasterSpace,
    ) -> Result<Self, ExtendedRenderError> {
        if clip.width == 0. || clip.height == 0. {
            return Ok(Self::Opacity(0.));
        }
        let effect = Self::transform(
            PaintTransform {
                source: rect,
                destination: rect,
                clip,
                radius: 0.,
                opacity: 1.,
            },
            space,
        )?;
        match effect {
            Self::Transform(mut t) => {
                let scaled = |r: Rect| {
                    [
                        r.x * space.scale,
                        r.y * space.scale,
                        r.width * space.scale,
                        r.height * space.scale,
                    ]
                };
                t.instance.source = scaled(rect);
                t.instance.clip = scaled(clip);
                t.instance.radius = radius.min(rect.width.min(rect.height) * 0.5) * space.scale;
                if !t.instance.radius.is_finite() {
                    return Err(ExtendedRenderError::InvalidPaintTransform(
                        "scaled geometry cannot be represented in device pixels",
                    ));
                }
                Ok(Self::Rounded(t))
            }
            // transform may optimize an identity. Rounded geometry still needs a mask.
            Self::Opacity(1.) => {
                let full = Rect::new(0., 0., space.width as f32, space.height as f32);
                let scaled = |r: Rect| {
                    [
                        r.x * space.scale,
                        r.y * space.scale,
                        r.width * space.scale,
                        r.height * space.scale,
                    ]
                };
                let r = radius.min(rect.width.min(rect.height) * 0.5) * space.scale;
                if !r.is_finite() {
                    return Err(ExtendedRenderError::InvalidPaintTransform(
                        "scaled geometry cannot be represented in device pixels",
                    ));
                }
                Ok(Self::Rounded(Transform {
                    instance: Instance {
                        source: scaled(rect),
                        destination: [0.; 4],
                        clip: scaled(clip),
                        radius: r,
                        opacity: 1.,
                    },
                    scissor: [0, 0, full.width as u32, full.height as u32],
                }))
            }
            other => Ok(other),
        }
    }

    pub(super) fn edge_fade(
        rect: Rect,
        clip: Rect,
        fade: EdgeFade,
        space: RasterSpace,
    ) -> Result<Self, ExtendedRenderError> {
        if clip.width == 0. || clip.height == 0. {
            return Ok(Self::Opacity(0.));
        }
        if !fade.is_active() {
            return Ok(Self::Opacity(1.));
        }
        let scaled = |r: Rect| {
            [
                r.x * space.scale,
                r.y * space.scale,
                r.width * space.scale,
                r.height * space.scale,
            ]
        };
        let scaled_fade = [
            fade.left * space.scale,
            fade.right * space.scale,
            fade.top * space.scale,
            fade.bottom * space.scale,
        ];
        if !scaled_fade.iter().all(|v| v.is_finite() && *v >= 0.) {
            return Err(ExtendedRenderError::InvalidPaintTransform(
                "scaled edge fade widths cannot be represented in device pixels",
            ));
        }
        let effect = Self::transform(
            PaintTransform {
                source: rect,
                destination: rect,
                clip,
                radius: 0.,
                opacity: 1.,
            },
            space,
        )?;
        match effect {
            Self::Transform(mut t) => {
                t.instance.source = scaled(rect);
                t.instance.destination = scaled_fade;
                t.instance.clip = scaled(clip);
                t.instance.radius = 0.;
                Ok(Self::EdgeFade(t))
            }
            Self::Opacity(1.) => {
                let full = Rect::new(0., 0., space.width as f32, space.height as f32);
                Ok(Self::EdgeFade(Transform {
                    instance: Instance {
                        source: scaled(rect),
                        destination: scaled_fade,
                        clip: scaled(clip),
                        radius: 0.,
                        opacity: 1.,
                    },
                    scissor: [0, 0, full.width as u32, full.height as u32],
                }))
            }
            other => Ok(other),
        }
    }

    pub(super) fn needs_surface(self) -> bool {
        match self {
            Self::Opacity(opacity) => opacity > 0. && opacity < 1.,
            Self::Transform(_) | Self::Rounded(_) | Self::EdgeFade(_) => true,
        }
    }

    fn instance(self) -> Instance {
        match self {
            Self::Transform(transform) | Self::Rounded(transform) | Self::EdgeFade(transform) => {
                transform.instance
            }
            Self::Opacity(opacity) => Instance {
                source: [0.; 4],
                destination: [0.; 4],
                clip: [0.; 4],
                radius: 0.,
                opacity,
            },
        }
    }
}

pub(super) enum ActiveGroup {
    Direct,
    Hidden,
    Intermediate(usize),
}
pub(super) struct DrawGroup {
    effect: Effect,
    depth: usize,
}
pub(super) struct Pass {
    pub depth: usize,
    pub clear: bool,
    pub draws: Range<usize>,
    pub composite: Option<usize>,
}
#[derive(Default)]
pub(super) struct Schedule {
    pub groups: Vec<DrawGroup>,
    pub passes: Vec<Pass>,
    stack: Vec<ActiveGroup>,
    depth: usize,
    cursor: usize,
    clear: bool,
    composite: Option<usize>,
}
impl Schedule {
    pub fn new() -> Self {
        Self {
            clear: true,
            ..Self::default()
        }
    }
    fn flush(&mut self, end: usize) {
        self.passes.push(Pass {
            depth: self.depth,
            clear: self.clear,
            draws: self.cursor..end,
            composite: self.composite.take(),
        });
        self.cursor = end;
        self.clear = false;
    }
    pub fn begin(&mut self, effect: Effect, at: usize) {
        let group = if self.hidden() || matches!(effect, Effect::Opacity(0.)) {
            ActiveGroup::Hidden
        } else if matches!(effect, Effect::Opacity(1.)) {
            ActiveGroup::Direct
        } else {
            self.flush(at);
            self.depth += 1;
            self.clear = true;
            let index = self.groups.len();
            self.groups.push(DrawGroup {
                effect,
                depth: self.depth,
            });
            ActiveGroup::Intermediate(index)
        };
        self.stack.push(group);
    }
    pub fn end(&mut self, at: usize) {
        if let Some(ActiveGroup::Intermediate(index)) = self.stack.pop() {
            self.flush(at);
            self.depth -= 1;
            self.composite = Some(index);
        }
    }
    pub fn hidden(&self) -> bool {
        self.stack.iter().any(|g| matches!(g, ActiveGroup::Hidden))
    }
    pub fn finish(&mut self, end: usize) {
        self.flush(end);
    }
}

struct Surface {
    width: u32,
    height: u32,
    view: wgpu::TextureView,
    binding: wgpu::BindGroup,
}

pub(super) struct Compositor {
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    opacity_pipeline: wgpu::RenderPipeline,
    transform_pipeline: Option<wgpu::RenderPipeline>,
    surfaces: Vec<Surface>,
    rounded_pipeline: Option<wgpu::RenderPipeline>,
    edge_fade_pipeline: Option<wgpu::RenderPipeline>,
}

impl Compositor {
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Surface opacity texture layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Surface opacity pipeline layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let opacity_pipeline = create_pipeline(
            device,
            &pipeline_layout,
            wgpu::include_wgsl!("opacity.wgsl"),
            &OPACITY_ATTRIBUTES,
            format,
        );
        Self {
            layout,
            pipeline_layout,
            opacity_pipeline,
            transform_pipeline: None,
            surfaces: Vec::new(),
            rounded_pipeline: None,
            edge_fade_pipeline: None,
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        groups: &[DrawGroup],
    ) -> Prepared<'_> {
        let depth = groups.iter().map(|g| g.depth).max().unwrap_or(0);
        if self
            .surfaces
            .first()
            .is_some_and(|s| (s.width, s.height) != (width, height))
        {
            self.surfaces.clear();
        }
        while self.surfaces.len() < depth {
            let image = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Surface isolated intermediate"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = image.create_view(&wgpu::TextureViewDescriptor::default());
            let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Surface isolated intermediate binding"),
                layout: &self.layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                }],
            });
            self.surfaces.push(Surface {
                width,
                height,
                view,
                binding,
            });
        }
        let values: Vec<_> = groups.iter().map(|group| group.effect.instance()).collect();
        let instances = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Surface isolated paint instances"),
            contents: bytemuck::cast_slice(&values),
            usage: wgpu::BufferUsages::VERTEX,
        });
        if groups
            .iter()
            .any(|group| matches!(group.effect, Effect::Transform(_)))
        {
            self.transform_pipeline.get_or_insert_with(|| {
                create_pipeline(
                    device,
                    &self.pipeline_layout,
                    wgpu::include_wgsl!("isolated_transform.wgsl"),
                    &TRANSFORM_ATTRIBUTES,
                    format,
                )
            });
        }
        if groups
            .iter()
            .any(|g| matches!(g.effect, Effect::Rounded(_)))
        {
            self.rounded_pipeline.get_or_insert_with(|| {
                create_pipeline(
                    device,
                    &self.pipeline_layout,
                    wgpu::include_wgsl!("rounded_clip.wgsl"),
                    &TRANSFORM_ATTRIBUTES,
                    format,
                )
            });
        }
        if groups
            .iter()
            .any(|g| matches!(g.effect, Effect::EdgeFade(_)))
        {
            self.edge_fade_pipeline.get_or_insert_with(|| {
                create_pipeline(
                    device,
                    &self.pipeline_layout,
                    wgpu::include_wgsl!("edge_fade.wgsl"),
                    &TRANSFORM_ATTRIBUTES,
                    format,
                )
            });
        }
        Prepared {
            surfaces: &self.surfaces,
            rounded_pipeline: self.rounded_pipeline.as_ref(),
            edge_fade_pipeline: self.edge_fade_pipeline.as_ref(),
            opacity_pipeline: &self.opacity_pipeline,
            transform_pipeline: self.transform_pipeline.as_ref(),
            instances,
        }
    }
}

fn create_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    source: wgpu::ShaderModuleDescriptor<'_>,
    attributes: &[wgpu::VertexAttribute],
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let label = source.label;
    let shader = device.create_shader_module(source);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label,
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: size_of::<Instance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes,
            }],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

pub(super) struct Prepared<'a> {
    surfaces: &'a [Surface],
    rounded_pipeline: Option<&'a wgpu::RenderPipeline>,
    edge_fade_pipeline: Option<&'a wgpu::RenderPipeline>,
    opacity_pipeline: &'a wgpu::RenderPipeline,
    transform_pipeline: Option<&'a wgpu::RenderPipeline>,
    instances: wgpu::Buffer,
}

impl Prepared<'_> {
    pub(super) fn view(&self, depth: usize) -> &wgpu::TextureView {
        &self.surfaces[depth - 1].view
    }

    pub(super) fn composite(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        index: usize,
        group: &DrawGroup,
    ) {
        let surface = &self.surfaces[group.depth - 1];
        let (pipeline, [x, y, width, height]) = match group.effect {
            Effect::Opacity(_) => (self.opacity_pipeline, [0, 0, surface.width, surface.height]),
            Effect::Rounded(transform) => (
                self.rounded_pipeline.expect("rounded pipeline prepared"),
                transform.scissor,
            ),
            Effect::EdgeFade(transform) => (
                self.edge_fade_pipeline
                    .expect("edge fade pipeline prepared"),
                transform.scissor,
            ),
            Effect::Transform(transform) => (
                self.transform_pipeline
                    .expect("a transform pipeline was prepared"),
                transform.scissor,
            ),
        };
        let start = (index * size_of::<Instance>()) as u64;
        pass.set_scissor_rect(x, y, width, height);
        pass.set_pipeline(pipeline);
        pass.set_vertex_buffer(
            0,
            self.instances
                .slice(start..start + size_of::<Instance>() as u64),
        );
        pass.set_bind_group(0, &surface.binding, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_nested_rounded_and_legacy_scope_boundaries() {
        use ExtendedPaintOp::{
            BeginOpacityGroup as Begin, BeginRoundedClip as Round, EndOpacityGroup as End,
            EndRoundedClip as EndRound,
        };
        let round = Round {
            rect: Rect::new(1., 2., 20., 30.),
            clip: Rect::new(0., 0., 0., 4.),
            radius: 5.,
        };
        assert!(validate(&[round.clone(), Begin { opacity: 0.5 }, End, EndRound]).is_ok());
        assert!(validate(&[Begin { opacity: 0.5 }, round.clone(), EndRound, End]).is_ok());
        assert!(validate(&[round.clone(), End]).is_err());
        assert!(validate(&[Begin { opacity: 1. }, EndRound]).is_err());
        assert!(validate(&[
            Begin { opacity: 1. },
            round.clone(),
            Begin { opacity: 1. },
            End,
            EndRound,
            End
        ])
        .is_err());
        assert!(validate(&[round, EndRound, EndRound]).is_err());
        for clip in [Rect::new(0., 0., -1., 1.), Rect::new(f32::NAN, 0., 1., 1.)] {
            assert!(validate(&[
                Round {
                    rect: Rect::new(0., 0., 1., 1.),
                    clip,
                    radius: 0.
                },
                EndRound
            ])
            .is_err());
        }
    }

    #[test]
    fn validates_nested_edge_fade_scope_boundaries() {
        use ExtendedPaintOp::{
            BeginEdgeFade as Fade, BeginOpacityGroup as Begin, BeginRoundedClip as Round,
            EndEdgeFade as EndFade, EndOpacityGroup as End, EndRoundedClip as EndRound,
        };
        let fade = Fade {
            rect: Rect::new(0., 0., 100., 40.),
            clip: Rect::new(0., 0., 100., 40.),
            fade: EdgeFade::horizontal(16., 16.),
        };
        let round = Round {
            rect: Rect::new(0., 0., 100., 40.),
            clip: Rect::new(0., 0., 100., 40.),
            radius: 8.,
        };
        assert!(validate(&[round.clone(), fade.clone(), EndFade, EndRound]).is_ok());
        assert!(validate(&[fade.clone(), Begin { opacity: 0.5 }, End, EndFade]).is_ok());
        assert!(validate(&[fade.clone(), EndRound]).is_err());
        assert!(validate(&[round, EndFade]).is_err());
        assert!(validate(&[fade, EndFade, EndFade]).is_err());
        for bad in [
            EdgeFade::new(-1., 0., 0., 0.),
            EdgeFade::new(0., f32::NAN, 0., 0.),
            EdgeFade::new(0., 0., f32::INFINITY, 0.),
        ] {
            assert!(validate(&[
                Fade {
                    rect: Rect::new(0., 0., 100., 40.),
                    clip: Rect::new(0., 0., 100., 40.),
                    fade: bad,
                },
                EndFade,
            ])
            .is_err());
        }
    }

    #[test]
    fn nested_intermediate_passes_composite_in_order() {
        let mut schedule = Schedule::new();
        schedule.begin(Effect::Opacity(0.5), 1);
        schedule.begin(Effect::Opacity(0.5), 2);
        schedule.end(3);
        schedule.end(4);
        schedule.finish(5);
        let passes: Vec<_> = schedule
            .passes
            .iter()
            .map(|p| (p.depth, p.clear, p.draws.clone(), p.composite))
            .collect();
        assert_eq!(
            passes,
            vec![
                (0, true, 0..1, None),
                (1, true, 1..2, None),
                (2, true, 2..3, None),
                (1, false, 3..4, Some(1)),
                (0, false, 4..5, Some(0))
            ]
        );
    }

    #[test]
    fn supports_format_and_effect_constructors_cover_cpu_geometry_paths() {
        assert!(supports_format(wgpu::TextureFormat::Rgba8Unorm));
        assert!(supports_format(wgpu::TextureFormat::Rgba8UnormSrgb));
        assert!(supports_format(wgpu::TextureFormat::Bgra8Unorm));
        assert!(supports_format(wgpu::TextureFormat::Bgra8UnormSrgb));
        assert!(supports_format(wgpu::TextureFormat::Rgba16Float));
        assert!(!supports_format(wgpu::TextureFormat::Depth24Plus));

        let space = RasterSpace {
            width: 200,
            height: 100,
            scale: 2.0,
        };
        let full = Rect::new(0., 0., 100., 50.);

        // Zero opacity short-circuits to Opacity(0.0).
        let zero = Effect::transform(
            PaintTransform {
                source: full,
                destination: full,
                clip: full,
                radius: 0.,
                opacity: 0.,
            },
            space,
        )
        .unwrap();
        assert!(matches!(zero, Effect::Opacity(v) if v == 0.));

        // Identity covering full viewport optimizes to Opacity(opacity).
        let ident = Effect::transform(
            PaintTransform {
                source: full,
                destination: full,
                clip: full,
                radius: 0.,
                opacity: 0.75,
            },
            space,
        )
        .unwrap();
        assert!(matches!(ident, Effect::Opacity(v) if (v - 0.75).abs() < 1e-6));

        // Disjoint clip collapses to Opacity(0.0).
        let clipped = Effect::transform(
            PaintTransform {
                source: Rect::new(0., 0., 20., 20.),
                destination: Rect::new(500., 500., 20., 20.),
                clip: Rect::new(500., 500., 20., 20.),
                radius: 4.,
                opacity: 1.,
            },
            space,
        )
        .unwrap();
        assert!(matches!(clipped, Effect::Opacity(v) if v == 0.));

        // Visible sub-rect produces Transform with non-empty scissor.
        let sub = Effect::transform(
            PaintTransform {
                source: Rect::new(10., 10., 30., 20.),
                destination: Rect::new(15., 12., 30., 20.),
                clip: Rect::new(0., 0., 100., 50.),
                radius: 6.,
                opacity: 0.9,
            },
            space,
        )
        .unwrap();
        assert!(matches!(sub, Effect::Transform(_)));

        // Rounded clip: empty clip -> Opacity(0), full-viewport -> Rounded, sub-rect -> Rounded.
        let r_empty = Effect::rounded(full, Rect::new(0., 0., 0., 10.), 8., space).unwrap();
        assert!(matches!(r_empty, Effect::Opacity(v) if v == 0.));
        let r_full = Effect::rounded(full, full, 8., space).unwrap();
        assert!(matches!(r_full, Effect::Rounded(_)));
        let r_sub = Effect::rounded(Rect::new(10., 10., 40., 20.), full, 6., space).unwrap();
        assert!(matches!(r_sub, Effect::Rounded(_)));

        // EdgeFade: empty clip -> Opacity(0), full -> EdgeFade, sub-rect -> EdgeFade.
        let fade = EdgeFade::horizontal(12., 12.);
        let ef_empty = Effect::edge_fade(full, Rect::new(0., 0., 0., 10.), fade, space).unwrap();
        assert!(matches!(ef_empty, Effect::Opacity(v) if v == 0.));
        let ef_full = Effect::edge_fade(full, full, fade, space).unwrap();
        assert!(matches!(ef_full, Effect::EdgeFade(_)));
        let ef_sub = Effect::edge_fade(Rect::new(5., 5., 40., 20.), full, fade, space).unwrap();
        assert!(matches!(ef_sub, Effect::EdgeFade(_)));
    }
}
