use surface::{
    Color, ExtendedDisplayList, ExtendedPaintOp, FontFamily, LayoutEngine, Length, MicroDom, Node,
    PaintOp, Role, Style, TextMeasurer, TextSpan, TextStyle,
};

struct Fixed;

impl TextMeasurer for Fixed {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let char_w = size * 0.5;
        let total_w = text.chars().count() as f32 * char_w;
        match width {
            Some(max_w) if max_w > 0. && total_w > max_w => {
                let lines = (total_w / max_w).ceil().max(1.);
                (max_w, lines * size * 1.5)
            }
            _ => (total_w, size * 1.5),
        }
    }
}

#[test]
fn mixed_inline_spans_with_cjk_wrap_and_emit_rich_text_op() {
    let spans = vec![
        TextSpan::new("一般文字 "),
        TextSpan::new("中粗體").medium(),
        TextSpan::new(" 粗體字").bold(),
        TextSpan::new(" italic").italic(),
        TextSpan::new(" `code`").monospace(),
        TextSpan::new(" 連結")
            .color(Color::rgb(25, 118, 210))
            .link("https://example.com"),
    ];

    let mut dom = MicroDom::new(
        Node::new(Role::Window, "Root").styled(
            Style::column()
                .width(Length::Px(120.))
                .height(Length::Px(300.)),
        ),
    );
    let root = dom.root();
    let para = dom
        .append(
            root,
            Node::new(Role::Text, "Paragraph")
                .text_spans(spans.clone())
                .styled(Style::column().width(Length::Px(100.)).font_size(16.)),
        )
        .unwrap();

    assert_eq!(dom.get(para).unwrap().spans(), Some(spans.as_slice()));
    assert_eq!(
        dom.get(para).unwrap().spans().unwrap()[5].link.as_deref(),
        Some("https://example.com")
    );

    let mut engine = LayoutEngine::default();
    let computed = engine.compute(&dom, 120., 300., &mut Fixed).unwrap();
    let bounds = computed.nodes[para.index()].bounds;
    assert!(
        bounds.height > 24.,
        "wrapped mixed CJK spans should span multiple lines, got {bounds:?}"
    );

    let list = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &computed,
        None,
        &Default::default(),
        Default::default(),
    );
    let rich = list
        .ops()
        .iter()
        .find_map(|op| match op {
            ExtendedPaintOp::RichText(r) => Some(r),
            _ => None,
        })
        .expect("ExtendedDisplayList must emit RichText op");
    assert_eq!(rich.spans, spans);
    assert_eq!(rich.style.font_size, 16.);
}

#[test]
fn code_block_uses_monospace_family_and_background() {
    let bg = Color::rgb(30, 32, 38);
    let fg = Color::rgb(230, 234, 240);
    let mut dom = MicroDom::new(
        Node::new(Role::Window, "Root").styled(
            Style::column()
                .width(Length::Px(320.))
                .height(Length::Px(200.)),
        ),
    );
    let root = dom.root();
    let block = dom
        .append(
            root,
            Node::code_block("fn main() {\n    println!(\"hi\");\n}", bg, fg),
        )
        .unwrap();

    let node = dom.get(block).unwrap();
    assert_eq!(
        node.style().font_family,
        FontFamily::Named("monospace".to_owned())
    );
    assert_eq!(node.style().background, bg);
    assert_eq!(node.style().foreground, fg);

    let mut engine = LayoutEngine::default();
    let computed = engine.compute(&dom, 320., 200., &mut Fixed).unwrap();
    let list = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &computed,
        None,
        &Default::default(),
        Default::default(),
    );
    assert!(list.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::Legacy(PaintOp::Quad { color, .. } | PaintOp::Shape { color, .. })
            if color == &bg
    )));
    assert!(list.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::Legacy(PaintOp::StyledText { style, .. })
            if style.family == FontFamily::Named("monospace".to_owned())
    )));
}

#[test]
fn text_span_builders_and_serde_roundtrip() {
    let span = TextSpan::new("hello")
        .weight(TextStyle::WEIGHT_MEDIUM)
        .italic()
        .monospace()
        .color(Color::rgb(1, 2, 3))
        .link("doc:1");
    let json = serde_json::to_string(&span).unwrap();
    let back: TextSpan = serde_json::from_str(&json).unwrap();
    assert_eq!(span, back);
}
