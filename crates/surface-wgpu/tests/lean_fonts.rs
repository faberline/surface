//! `TextSystem` without the `bundled-fonts` feature. Run with
//! `cargo test -p surface-wgpu --no-default-features`.
#![cfg(not(feature = "bundled-fonts"))]

use surface::{
    Color, DisplayList, FontFamily, PaintOp, Rect, TextAlignment, TextMeasurer, TextStyle,
};
use surface_wgpu::{Renderer, TextSystem};

// Any font a caller might bring. These files are test input only; the lean
// library embeds none of them.
const LATIN: &[u8] = include_bytes!("../assets/Tuffy.ttf");
const CJK: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Subset.otf");
const CJK_BOLD: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Bold-Subset.otf");
const HAN: &str = "繁體中文";

fn weight(weight: u16) -> TextStyle {
    TextStyle {
        weight,
        ..TextStyle::new(16.)
    }
}

fn named(name: &str) -> TextStyle {
    TextStyle {
        family: FontFamily::Named(name.to_owned()),
        ..TextStyle::new(16.)
    }
}

#[test]
fn text_without_any_font_has_rows_and_carets_and_no_width() {
    let mut text = TextSystem::default();
    let style = TextStyle {
        line_height: Some(20.),
        ..TextStyle::new(16.)
    };
    assert_eq!(text.measure_text("", &style, None), (0., 20.));
    assert_eq!(text.measure_text("Surface", &style, Some(1.)), (0., 20.));
    assert_eq!(text.measure_text("a\r\nb\n", &style, None), (0., 60.));
    assert_eq!(text.measure("Surface", 16., None), (0., 24.));
    assert_eq!(text.missing_glyphs("ab 中\r\n文"), 5);

    let value = "a中\n\ne\u{301}";
    let layout = text.text_layout_styled(value, &style, Some(100.));
    assert_eq!(layout.height, 60.);
    assert_eq!(layout.text_len, value.len());
    let bytes: Vec<_> = layout.clusters.iter().map(|c| c.bytes.clone()).collect();
    assert_eq!(bytes, [0..1, 1..4, 5..5, 6..9]);
    for (byte, row) in [(0, 0.), (1, 0.), (4, 0.), (5, 20.), (6, 40.), (9, 40.)] {
        let caret = layout.caret(byte);
        assert_eq!((caret.x, caret.y, caret.height), (0., row, 20.), "{byte}");
    }
    assert_eq!(layout.hit(30., 45.), 9);

    let right = text.text_layout_aligned_styled("", &style, 100., TextAlignment::Right);
    assert_eq!(right.caret(0).x, 99.);

    let cell = text.cell_metrics(&style);
    assert_eq!((cell.width, cell.height), (16. * 0.6, 20.));
}

#[test]
fn a_face_the_shaper_cannot_use_leaves_text_without_a_font() {
    let mut text = TextSystem::default();
    text.add_font(b"not a font".to_vec());
    // Tuffy marked as italic. Plain text cannot select it.
    let mut italic = LATIN.to_vec();
    let tables = u16::from_be_bytes([italic[4], italic[5]]) as usize;
    let os2 = (0..tables)
        .map(|i| 12 + 16 * i)
        .find(|record| &italic[*record..*record + 4] == b"OS/2")
        .map(|record| u32::from_be_bytes(italic[record + 8..record + 12].try_into().unwrap()))
        .expect("OS/2 table") as usize;
    italic[os2 + 63] |= 1;
    text.add_font(italic);
    assert_eq!(text.measure_text("Surface", &weight(400), None).0, 0.);
    assert_eq!(text.missing_glyphs("Surface"), 7);
}

#[test]
fn cjk_is_missing_until_the_caller_adds_a_cjk_font() {
    let mut text = TextSystem::default();
    text.add_font(LATIN.to_vec());
    assert_eq!(text.missing_glyphs("Surface"), 0);
    assert!(text.measure("Surface", 16., None).0 > 0.);
    assert_eq!(text.missing_glyphs(HAN), 4);

    text.add_font(CJK.to_vec());
    assert_eq!(text.missing_glyphs(HAN), 0);
    let layout = text.text_layout(HAN, 18., None);
    assert_eq!(layout.clusters.len(), 4);
    assert!(layout.clusters.iter().all(|c| c.bounds.width > 10.));
}

#[test]
fn the_first_font_names_the_default_family_and_its_weights() {
    let mut text = TextSystem::default();
    text.add_font(CJK.to_vec());
    let regular = text.measure_text("Surface", &weight(400), None);
    assert!(regular.0 > 0.);
    assert_eq!(text.measure_text("Surface", &weight(700), None), regular);

    // A second family is reached by name and does not become the default.
    text.add_font(LATIN.to_vec());
    assert_eq!(text.measure_text("Surface", &weight(400), None), regular);
    assert_ne!(text.measure_text("Surface", &named("Tuffy"), None), regular);
    assert_eq!(
        text.measure_text("Surface", &named("No Such Family"), None),
        regular
    );

    // A later face of the default family adds its weight.
    text.add_font(CJK_BOLD.to_vec());
    let bold = text.measure_text("Surface", &weight(700), None);
    assert!(bold.0 > regular.0, "{bold:?} vs {regular:?}");
    assert_eq!(text.measure_text("Surface", &weight(400), None), regular);
}

#[test]
fn with_cjk_font_is_the_only_face() {
    let mut text = TextSystem::with_cjk_font(CJK);
    assert_eq!(text.missing_glyphs(HAN), 0);
    assert_eq!(
        text.measure_text("Surface", &named("Tuffy"), None),
        text.measure_text("Surface", &weight(400), None),
        "Tuffy is not embedded, so the name falls back to the default"
    );
}

#[test]
#[ignore = "requires a native GPU; run explicitly, never skip a missing adapter"]
fn gpu_offscreen_lean_text_is_drawn_only_after_a_font_is_added() {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&Default::default());
        let adapter = Renderer::request(&instance, None)
            .await
            .expect("native GPU adapter is required");
        eprintln!("GPU evidence: {:?}", adapter.get_info());
        let mut renderer = Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
            .await
            .unwrap();
        let rect = Rect::new(0., 0., 128., 64.);
        let text = DisplayList {
            viewport: rect,
            ops: vec![PaintOp::Text {
                rect,
                clip: rect,
                text: HAN.to_owned(),
                font_size: 24.,
                color: Color(255, 255, 255, 255),
            }],
        };
        let ink = |renderer: &mut Renderer| {
            renderer
                .capture(&text, 128, 64, 1.)
                .unwrap()
                .rgba
                .chunks_exact(4)
                .filter(|pixel| pixel[0] > 128)
                .count()
        };
        assert_eq!(ink(&mut renderer), 0, "no font, no ink, no panic");
        renderer.text.add_font(CJK.to_vec());
        assert!(ink(&mut renderer) > 100, "the caller's CJK font is drawn");
    });
}
