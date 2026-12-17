//! Text input geometry, styling, and presentation callbacks.

use super::{PlaceholderPresentation, SingleLineVerticalPlacement, View};
use crate::{
    editor_paint, TextInputBoundaryMotion, TextInputLabelMotion, TextInputPaintState, TextOptions,
};
use std::rc::Rc;
use std::sync::Arc;
use surface::{Color, FillContour, Rect, TextAlignment};

impl<M> View<M> {
    /// Paint this passive subtree only when its sibling text input matches.
    /// The editor and decoration must share an immediate parent. The rule
    /// keeps the decoration allocated at its measured size in both phases.
    pub fn paint_when_text_input(
        self,
        editor_id: impl Into<String>,
        predicate: impl Fn(TextInputPaintState) -> bool + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Visibility(Box::new(predicate)),
        )
    }

    /// Paint a passive label in a color derived from its sibling editor.
    /// Returning `None` omits the branch while preserving its layout.
    pub fn paint_text_input_foreground(
        self,
        editor_id: impl Into<String>,
        color: impl Fn(TextInputPaintState) -> Option<Color> + 'static,
    ) -> Self {
        self.with_text_input_paint(editor_id, editor_paint::Effect::Foreground(Box::new(color)))
    }

    /// Move this passive label between the measured resting and floating positions.
    /// Both text nodes and the editor share an immediate parent. The labels
    /// carry the same text and remain outside focus and accessibility.
    pub fn animate_text_input_label(
        self,
        editor_id: impl Into<String>,
        resting_label: impl Into<String>,
        alignment: TextAlignment,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Label {
                resting: resting_label.into(),
                color_motion: None,
                alignment,
                color: Box::new(color),
            },
        )
    }

    /// Move this passive label between its measured positions and animate its color.
    /// Use the passive fallback when either position has no area. All three labels
    /// share the editor's immediate parent, text and color motion. The fallback
    /// stays at its measured position. Pass the theme's background and label
    /// colors as `palette` so a theme change settles the color immediately.
    pub fn animate_text_input_label_with_fallback(
        self,
        editor_id: impl Into<String>,
        resting_label: impl Into<String>,
        fallback_label: impl Into<String>,
        palette: &[Color],
        alignment: TextAlignment,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
    ) -> Self {
        self.animate_text_input_label_with_fallback_paint(
            editor_id,
            resting_label,
            (fallback_label, None),
            palette,
            alignment,
            color,
        )
    }

    /// Like [Self::animate_text_input_label_with_fallback], with a fixed ink
    /// for the fallback when it sits on a different background.
    pub fn animate_text_input_label_with_fallback_paint(
        self,
        editor_id: impl Into<String>,
        resting_label: impl Into<String>,
        (fallback_label, fallback_ink): (impl Into<String>, Option<Color>),
        palette: &[Color],
        alignment: TextAlignment,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Label {
                resting: resting_label.into(),
                color_motion: Some(editor_paint::LabelColorMotion {
                    fallback: fallback_label.into(),
                    fallback_ink,
                    palette: palette.into(),
                }),
                alignment,
                color: Box::new(color),
            },
        )
    }

    /// Paint an outline using the same presented geometry as its moving label.
    /// No label pose is available when the measured label slots are empty.
    pub fn paint_text_input_label_outline(
        self,
        editor_id: impl Into<String>,
        label_id: impl Into<String>,
        painter: impl Fn(TextInputPaintState, Rect, Option<TextInputLabelMotion>) -> Option<FillContour>
            + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::LabelContour {
                label: label_id.into(),
                paint: Box::new(painter),
            },
        )
    }

    /// Paint a boundary with retained width and color outside the editor's layout.
    /// Give the boundary and its sibling editor stable IDs. An optional label
    /// supplies the same measured pose used by its own paint. The contour
    /// receives the boundary's global bounds and returns local points.
    pub fn animate_text_input_boundary(
        self,
        editor_id: impl Into<String>,
        label_id: Option<&str>,
        motion: TextInputBoundaryMotion<'_>,
        color: impl Fn(TextInputPaintState) -> Color + 'static,
        paint: impl Fn(Rect, Option<TextInputLabelMotion>, f32, Color) -> Option<FillContour> + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Boundary(editor_paint::Boundary {
                label: label_id.map(str::to_owned),
                widths: motion.widths,
                width_spring: motion.width_spring,
                palette: motion.palette.into(),
                color: Box::new(color),
                paint: Box::new(paint),
            }),
        )
    }

    /// Paint a node-local contour using the sibling editor's rendered state.
    /// The optional reference supplies its global bounds when it shares the
    /// same immediate parent, including when its paint is hidden.
    pub fn paint_text_input_contour(
        self,
        editor_id: impl Into<String>,
        reference_id: Option<&str>,
        painter: impl Fn(TextInputPaintState, Option<Rect>) -> Option<FillContour> + 'static,
    ) -> Self {
        self.paint_text_input_contour_with_bounds(editor_id, reference_id, move |state, _, rect| {
            painter(state, rect)
        })
    }

    /// Paint a sibling editor's decoration when its own frame differs from the
    /// editor's frame. The second argument gives the decoration's global
    /// bounds. The third gives the optional sibling reference's global bounds.
    /// Return a contour in the decoration's local coordinates.
    pub fn paint_text_input_contour_with_bounds(
        self,
        editor_id: impl Into<String>,
        reference_id: Option<&str>,
        painter: impl Fn(TextInputPaintState, Rect, Option<Rect>) -> Option<FillContour> + 'static,
    ) -> Self {
        self.with_text_input_paint(
            editor_id,
            editor_paint::Effect::Contour {
                reference: reference_id.map(str::to_owned),
                paint: Box::new(painter),
            },
        )
    }

    fn with_text_input_paint(
        mut self,
        editor_id: impl Into<String>,
        effect: editor_paint::Effect,
    ) -> Self {
        self.rare_mut().text_input_paint = Some(editor_paint::Binding {
            editor: editor_id.into(),
            effect,
        });
        if self.interaction_suppression.is_none() {
            self.without_interaction(None)
        } else {
            self
        }
    }

    pub fn on_input(mut self, handler: impl Fn(String) -> M + 'static) -> Self {
        self.input = Some(Rc::new(handler));
        self
    }
    pub fn text_options(mut self, options: TextOptions) -> Self {
        self.text_options = options;
        self
    }

    /// Place a collapsed caret at the end when the application sets a new
    /// value on this text input.
    ///
    /// User edits keep their normal caret position because the editor already
    /// holds the resulting value. Without this option, syncing a new value
    /// keeps the previous caret offset clamped to the new text.
    pub fn caret_at_end_on_value_change(mut self) -> Self {
        self.rare_mut().caret_at_end_on_value_change = true;
        self
    }

    /// Center a single-line editor's text and caret within its content box.
    /// The focus outline, hit target and multiline layout stay the same.
    pub fn center_single_line_text(mut self) -> Self {
        self.single_line_vertical_placement = SingleLineVerticalPlacement::Center;
        self
    }

    /// Place a single line below the top of its padded content box, in logical
    /// pixels. The inset leaves room for the measured text line when possible.
    /// Negative and non-finite insets use zero. The last vertical placement
    /// builder wins. The full hit target and multiline layout stay the same.
    pub fn inset_single_line_text_from_top(mut self, inset: f32) -> Self {
        let inset = if inset.is_finite() { inset.max(0.) } else { 0. };
        self.single_line_vertical_placement = SingleLineVerticalPlacement::Inset(inset);
        self
    }

    /// Align a single-line editor's text, placeholder, and caret to the right.
    /// Long values scroll to keep the caret visible. The hit target and the
    /// shaped order of the text use the same rules as other editors.
    pub fn right_align_single_line_text(self) -> Self {
        self.single_line_text_alignment(TextAlignment::Right)
    }

    /// Align a single-line editor's text, placeholder and caret horizontally.
    /// Overflowing text scrolls to the caret. Multiline editors use their own viewport.
    pub fn single_line_text_alignment(mut self, alignment: TextAlignment) -> Self {
        self.single_line_text_alignment = alignment;
        self
    }

    /// Inset the content on both sides of a single-line editor. The focus
    /// outline, hit target, and vertical placement keep their original bounds.
    pub fn inset_single_line_text_horizontally(mut self, inset: f32) -> Self {
        self.single_line_text_horizontal_inset = if inset.is_finite() { inset.max(0.) } else { 0. };
        self
    }

    /// Set the horizontal text box from a passive sibling's measured bounds.
    /// The sibling must fit within the padded editor. The normal inset applies
    /// when the sibling is absent or invalid. The hit target and vertical text
    /// placement keep their original bounds, and multiline text ignores this.
    pub fn single_line_text_horizontal_bounds_from(
        mut self,
        sibling_id: impl Into<String>,
    ) -> Self {
        self.rare_mut().single_line_text_horizontal_bounds = Some(sibling_id.into());
        self
    }

    /// Use a passive sibling's rectangle and alignment for all visual lines
    /// in a multiline field. Keep the editor's full hit target. If
    /// the sibling is unavailable or outside the padded editor, use the
    /// ordinary padded editor rectangle.
    pub fn multiline_text_viewport_from(
        mut self,
        sibling_id: impl Into<String>,
        alignment: TextAlignment,
    ) -> Self {
        self.rare_mut().multiline_text_viewport = Some((sibling_id.into(), alignment));
        self
    }

    /// Include a sibling Button in this editor's presentation hover while
    /// the button fits within the editor's vertical span. The action keeps
    /// its own focus, hit target, and activation behavior.
    pub fn text_input_hover_with_action(mut self, action_id: impl Into<String>) -> Self {
        self.rare_mut().text_input_hover_action = Some(action_id.into());
        self
    }

    /// Paint a hint while this editor is empty and has no active IME
    /// composition. The hint keeps the field's geometry, value and
    /// accessible name. Use the node's name to label the actual text input.
    pub fn text_input_placeholder(mut self, text: impl Into<String>, color: Color) -> Self {
        let text = text.into();
        self.text_input_placeholder = (!text.is_empty()).then(|| Arc::new((text, color)));
        self.placeholder_presentation = PlaceholderPresentation::Always;
        self
    }

    /// Paint an empty editor's hint only while that editor has input focus.
    /// An active composition keeps the hint hidden, even with empty preedit.
    pub fn focused_text_input_placeholder(self, text: impl Into<String>, color: Color) -> Self {
        let mut view = self.text_input_placeholder(text, color);
        view.placeholder_presentation = PlaceholderPresentation::Focused;
        view
    }

    /// Animate an empty editor's hint with its sibling label. An expanding
    /// label hides the hint at rest. An above-field label leaves room for it.
    /// Link the label to this editor with [`Self::animate_text_input_label_with_fallback`].
    /// Input and IME composition take paint priority over the hint.
    pub fn animated_text_input_placeholder(self, text: impl Into<String>, color: Color) -> Self {
        let mut view = self.text_input_placeholder(text, color);
        view.placeholder_presentation = PlaceholderPresentation::Animated;
        view
    }
}
