//! Deterministic fixed-metric [`TextMeasurer`] shared by headless tests,
//! `surface-driver` (O14), and replay (O15). Feature `testing`, off by default.
use crate::TextMeasurer;

/// Fixed-metric text measurer: every character is `font_size * 0.5` wide and
/// every line is `font_size * 1.5` tall, wrapping cleanly at `width` and `\n`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FixedMetrics;

impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, font_size: f32, width: Option<f32>) -> (f32, f32) {
        let char_w = font_size * 0.5;
        let line_h = font_size * 1.5;
        let mut max_w = 0.0_f32;
        let mut x = 0.0_f32;
        let mut lines = 1usize;
        for ch in text.chars() {
            if ch == '\n' {
                max_w = max_w.max(x);
                x = 0.0;
                lines += 1;
                continue;
            }
            if width.is_some_and(|limit| x + char_w > limit) && x > 0.0 {
                max_w = max_w.max(x);
                x = 0.0;
                lines += 1;
            }
            x += char_w;
        }
        max_w = max_w.max(x);
        (max_w, lines as f32 * line_h)
    }
}
