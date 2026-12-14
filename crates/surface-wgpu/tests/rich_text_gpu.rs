#![cfg(feature = "bundled-fonts")]

use surface::{
    Color, ExtendedDisplayList, LayoutEngine, Length, MicroDom, Node, Role, Style, TextMeasurer,
    TextSpan, TextStyle,
};
use surface_wgpu::{Renderer, TextSystem};

#[cfg(feature = "bundled-fonts")]
#[test]
fn mixed_cjk_spans_wrap_and_measure_in_text_system() {
    let mut text = TextSystem::default();
    let style = TextStyle {
        line_height: Some(24.),
        ..TextStyle::new(16.)
    };
    let spans = vec![
        TextSpan::new("一般繁體中文 "),
        TextSpan::new("中粗體文字").medium(),
        TextSpan::new(" 粗體文字").bold(),
        TextSpan::new(" italic ").italic(),
        TextSpan::new("mono_fn()").monospace(),
        TextSpan::new(" 連結文字")
            .color(Color::rgb(33, 150, 243))
            .link("https://example.com"),
    ];
    let unwrapped = text.measure_spans(&spans, &style, None);
    let wrapped = text.measure_spans(&spans, &style, Some(120.));
    assert!(unwrapped.0 > 120., "unwrapped width should exceed 120 px");
    assert!(
        wrapped.1 > unwrapped.1,
        "wrapped height ({}) should exceed single-line height ({})",
        wrapped.1,
        unwrapped.1
    );
}

#[cfg(feature = "bundled-fonts")]
#[test]
#[ignore = "needs a real GPU adapter; run with sh scripts/check-gpu.sh"]
fn rich_text_spans_and_code_block_render_on_gpu() {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let adapter = pollster::block_on(Renderer::request(&instance, None)).expect("real GPU adapter");
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = pollster::block_on(Renderer::new(&adapter, format)).expect("renderer");

    let spans = vec![
        TextSpan::new("一般 "),
        TextSpan::new("中粗").medium(),
        TextSpan::new(" 粗體").bold(),
        TextSpan::new(" italic").italic(),
        TextSpan::new(" code()").monospace(),
        TextSpan::new(" 連結")
            .color(Color::rgb(255, 80, 80))
            .link("link-1"),
    ];
    let mut dom = MicroDom::new(
        Node::new(Role::Window, "RichText").styled(
            Style::column()
                .width(Length::Px(320.))
                .height(Length::Px(180.))
                .padding(12.)
                .gap(12.)
                .background(Color::rgb(255, 255, 255)),
        ),
    );
    let root = dom.root();
    dom.append(
        root,
        Node::new(Role::Text, "Paragraph").text_spans(spans).styled(
            Style::column()
                .width(Length::Px(280.))
                .font_size(16.)
                .foreground(Color::rgb(20, 20, 20)),
        ),
    )
    .unwrap();
    dom.append(
        root,
        Node::code_block(
            "let x = 42;",
            Color::rgb(30, 32, 38),
            Color::rgb(230, 234, 240),
        ),
    )
    .unwrap();

    let mut engine = LayoutEngine::default();
    let computed = engine
        .compute(&dom, 320., 180., &mut renderer.text)
        .unwrap();
    let list = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &computed,
        None,
        &Default::default(),
        Default::default(),
    );

    let (w, h) = (320u32, 180u32);
    let tex = renderer.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("rich-text-gpu"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    renderer
        .render_extended_with_clear(&list, &view, w, h, 1.0, wgpu::Color::WHITE)
        .expect("gpu render");

    let row_bytes = (w * 4).div_ceil(256) * 256;
    let buf = renderer.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(row_bytes * h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = renderer
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    renderer.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    renderer.device.poll(wgpu::Maintain::Wait);
    let mapped = slice.get_mapped_range();
    let mut has_red_link = false;
    let mut has_code_bg = false;
    for y in 0..h {
        let row = &mapped[(y * row_bytes) as usize..(y * row_bytes + w * 4) as usize];
        for p in row.chunks_exact(4) {
            if p[0] > 200 && p[1] < 120 && p[2] < 120 {
                has_red_link = true;
            }
            if p[0] < 45 && p[1] < 45 && p[2] < 50 && p[3] == 255 {
                has_code_bg = true;
            }
        }
    }
    assert!(has_red_link, "expected red colored link span pixels");
    assert!(has_code_bg, "expected dark code block background pixels");
}
