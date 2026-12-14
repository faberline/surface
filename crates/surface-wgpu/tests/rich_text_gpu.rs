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
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8UnormSrgb))
            .expect("renderer");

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
        Node::new(Role::Text, "Paragraph")
            .text_spans(spans)
            .styled(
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
    let list = ExtendedDisplayList::compile(&dom, &computed, None);

    let pixels = renderer
        .render_to_rgba(&list, 320, 180, 1.0, wgpu::Color::WHITE)
        .expect("gpu render");
    let has_red_link = pixels
        .chunks_exact(4)
        .any(|p| p[0] > 200 && p[1] < 120 && p[2] < 120);
    let has_code_bg = pixels
        .chunks_exact(4)
        .any(|p| p[0] < 45 && p[1] < 45 && p[2] < 50 && p[3] == 255);
    assert!(has_red_link, "expected red colored link span pixels");
    assert!(has_code_bg, "expected dark code block background pixels");
}
