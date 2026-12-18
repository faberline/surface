//! Material 3 fields with a stable Runtime editor.

use std::num::NonZeroU16;

use surface::{
    Color, FillContour, FontFamily, Length, MeasuredGroupLayout, Node, PasswordMode, Rect, Role,
    Style, TextAlignment, TextInputHints, TextMeasurer, TextScaling, TextStyle,
};
use surface_app::{
    CursorStyle, DisplayContrast, Key, KeyPress, SystemColorPair, TextInputBoundaryMotion,
    TextInputPaintState, TextOptions, ToggleSpring, View,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    shape::{self, LayoutDirection},
    text_field_adornments::{
        physical, AffixText, FieldAdornments, ACTION_SIZE, ERROR_ACTION_GAP, ICON_SIZE, SIDE,
    },
    text_field_counter::supporting_row,
    text_field_label_notch::{caption_backing, outline_contour, LabelNotch},
    typography, TextFieldAdornments, TextFieldAppearance, TextFieldCounterOptions,
    TextFieldOptions, Theme,
};

pub(crate) const FACE_MIN: f32 = 56.;
pub(crate) const DESCRIPTION_GAP: f32 = 4.;
pub(crate) const FILLED_VERTICAL_PADDING: f32 = 8.;

/// The actions the field allows. Read-only fields can still select and copy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFieldEditability {
    #[default]
    Editable,
    ReadOnly,
    Disabled,
}

/// Caller-owned data and presentation for a Material text field.
#[derive(Clone, Copy, Debug)]
pub struct OutlinedTextFieldOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub value: &'a str,
    pub placeholder: Option<&'a str>,
    pub supporting_text: Option<&'a str>,
    /// Replaces the supporting text and marks an enabled field invalid.
    pub error: Option<&'a str>,
    pub editability: TextFieldEditability,
    pub direction: LayoutDirection,
    pub text_scale: f32,
}

impl<'a> OutlinedTextFieldOptions<'a> {
    pub fn new(id: &'a str, label: &'a str, value: &'a str) -> Self {
        Self {
            id,
            label,
            value,
            placeholder: None,
            supporting_text: None,
            error: None,
            editability: TextFieldEditability::Editable,
            direction: LayoutDirection::LeftToRight,
            text_scale: 1.,
        }
    }
}

/// The vertical layout of a Material field that accepts line breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultilineTextFieldSize {
    /// Start with one row. Grow and shrink with wrapped and explicit lines.
    Grow,
    /// Keep this many visible rows and scroll overflow inside the field.
    FixedRows(NonZeroU16),
}

struct FieldEditing<Keys> {
    multiline: Option<MultilineTextFieldSize>,
    /// The editor's key handler. The flag says if a plain Enter submits.
    keys: Keys,
    /// The app has its own handler, so a field that never submits needs one.
    keyed: bool,
}

type KeyHandler<M> = Box<dyn Fn(&KeyPress) -> Option<M>>;

fn submit_on_enter<M>(
    press: &KeyPress,
    submits: bool,
    on_submit: &impl Fn() -> Option<M>,
) -> Option<M> {
    let plain_enter = press.key == Key::Enter && press.modifiers.is_empty() && !press.repeat;
    (submits && plain_enter).then(on_submit).flatten()
}

/// Text field builders that give the editor an app key handler.
/// Make one with [`TextFieldTheme::with_key_handler`].
pub struct KeyedTextFieldTheme<'a, M> {
    fields: TextFieldTheme<'a>,
    on_key: KeyHandler<M>,
}

/// Text field builders that can use the host's forced-color text and face.
#[derive(Clone, Copy, Debug)]
pub struct TextFieldTheme<'a> {
    theme: &'a Theme,
    disabled_ink: Option<Color>,
    system: Option<FieldSystemColors>,
    error_canvas: Option<SystemColorPair>,
    error_indicator_name: Option<&'a str>,
    caret_at_end_on_value_change: bool,
    value_font: Option<&'a FontFamily>,
    input_hints: Option<&'a TextInputHints>,
}

#[derive(Clone, Copy, Debug)]
struct FieldSystemColors {
    field: SystemColorPair,
    canvas: SystemColorPair,
    button: SystemColorPair,
}

impl Theme {
    /// Use the host's field color pair and disabled text ink when available.
    ///
    /// Use a theme that already matches the display preference. A field pair
    /// equal to the canvas keeps the existing field appearance.
    pub fn text_fields_for(&self, contrast: DisplayContrast) -> TextFieldTheme<'_> {
        let (system, disabled_ink) = match contrast {
            DisplayContrast::Forced(colors) => (
                colors
                    .field
                    .filter(|field| *field != colors.canvas)
                    .map(|field| FieldSystemColors {
                        field,
                        canvas: colors.canvas,
                        button: colors.button,
                    }),
                colors.disabled_text,
            ),
            _ => (None, None),
        };
        TextFieldTheme {
            theme: self,
            system,
            disabled_ink,
            error_canvas: match contrast {
                DisplayContrast::Forced(colors) => Some(colors.canvas),
                _ => None,
            },
            error_indicator_name: None,
            caret_at_end_on_value_change: false,
            value_font: None,
            input_hints: None,
        }
    }

    /// Build an outlined field which uses the width supplied by its parent.
    ///
    /// Keep the ID stable across changes to value, validation, theme and scale.
    /// The label floats when the field has focus or content. A long label
    /// that cannot fit inside the field stays above the outline. The optional
    /// hint can show in an empty field when the label leaves its value area.
    pub fn outlined_text_field<M>(
        &self,
        options: OutlinedTextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
    ) -> Option<View<M>> {
        self.outlined_text_field_with_submit(options, on_input, || None)
    }

    /// Also handle a plain, first Enter while the editable field has focus.
    /// The Runtime gives an active IME composition its keys before submission.
    pub fn outlined_text_field_with_submit<M>(
        &self,
        options: OutlinedTextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.text_field_with_adornments(
            TextFieldAppearance::Outlined,
            options,
            TextFieldAdornments::default(),
            on_input,
            on_submit,
        )
    }

    /// Build an outlined field with submit handling and a custom [`FontFamily`] for the value.
    ///
    /// Labels, placeholder, and supporting text keep [`FontFamily::Default`].
    pub fn outlined_text_field_with_submit_and_font<M>(
        &self,
        options: OutlinedTextFieldOptions<'_>,
        value_font: &FontFamily,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.text_fields_for(DisplayContrast::Normal)
            .with_value_font(value_font)
            .outlined_with_submit(options, on_input, on_submit)
    }

    /// Build a filled field with a bottom indicator and an inside label.
    /// Keep the ID stable to retain the editor through appearance or layout changes.
    pub fn filled_text_field<M>(
        &self,
        options: TextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
    ) -> Option<View<M>> {
        self.filled_text_field_with_submit(options, on_input, || None)
    }

    /// Also handle a plain, first Enter while the editable field has focus.
    /// The Runtime gives an active IME composition its keys before submission.
    pub fn filled_text_field_with_submit<M>(
        &self,
        options: TextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.text_field_with_adornments(
            TextFieldAppearance::Filled,
            options,
            TextFieldAdornments::default(),
            on_input,
            on_submit,
        )
    }

    /// Build a filled field with submit handling and a custom [`FontFamily`] for the value.
    ///
    /// Labels, placeholder, and supporting text keep [`FontFamily::Default`].
    pub fn filled_text_field_with_submit_and_font<M>(
        &self,
        options: TextFieldOptions<'_>,
        value_font: &FontFamily,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.text_fields_for(DisplayContrast::Normal)
            .with_value_font(value_font)
            .filled_with_submit(options, on_input, on_submit)
    }

    /// Add passive icons or affixes and an independent named trailing action.
    /// Affixes and the action stay separate from the committed editor value.
    /// In narrow space the affixes and action can move below the field.
    pub fn text_field_with_adornments<M>(
        &self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        adornments: TextFieldAdornments<'_, M>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.text_fields_for(DisplayContrast::Normal)
            .single_line(appearance, options, adornments, None, on_input, on_submit)
    }

    /// Add a character count and soft limit to either field appearance.
    /// A blank localized message or count description returns `None`.
    /// An explicit validation error takes precedence. The count uses
    /// passive text semantics.
    pub fn text_field_with_counter<M>(
        &self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        adornments: TextFieldAdornments<'_, M>,
        counter: TextFieldCounterOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.text_fields_for(DisplayContrast::Normal).single_line(
            appearance,
            options,
            adornments,
            Some(counter),
            on_input,
            on_submit,
        )
    }

    /// Build a growing multiline field or a fixed text area in either appearance.
    ///
    /// The editor's ID, value and selection use the ordinary field contract.
    /// Enter inserts a line break. An application can submit with a separate
    /// action. The optional counter counts committed graphemes across all rows.
    pub fn multiline_text_field<M>(
        &self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        size: MultilineTextFieldSize,
        adornments: TextFieldAdornments<'_, M>,
        counter: Option<TextFieldCounterOptions<'_>>,
        on_input: impl Fn(String) -> M + 'static,
    ) -> Option<View<M>> {
        self.text_fields_for(DisplayContrast::Normal)
            .multiline(appearance, options, size, adornments, counter, on_input)
    }
}

impl<'a> TextFieldTheme<'a> {
    /// Show a passive, localized error indicator when an enabled field is invalid.
    /// A blank name leaves the indicator disabled.
    pub fn with_error_indicator(mut self, localized_name: &'a str) -> Self {
        self.error_indicator_name = visible_text(Some(localized_name));
        self
    }

    /// Place a collapsed caret at the end when the application sets a new
    /// value on the next field (for example after a completion).
    ///
    /// User edits keep their normal caret position. Without this option, a
    /// value set by the application keeps the previous caret offset clamped to
    /// the new text.
    pub fn caret_at_end_on_value_change(mut self) -> Self {
        self.caret_at_end_on_value_change = true;
        self
    }

    /// Make the field a password, or choose the web soft keyboard.
    pub fn with_input_hints(mut self, hints: &'a TextInputHints) -> Self {
        self.input_hints = Some(hints);
        self
    }

    /// Use a custom [`FontFamily`] for the typed (and disabled) value of the next field.
    ///
    /// Labels, placeholders, supporting text, errors, and counters keep [`FontFamily::Default`].
    pub fn with_value_font(mut self, family: &'a FontFamily) -> Self {
        self.value_font = Some(family);
        self
    }

    /// Build an outlined single-line field with submit handling.
    pub fn outlined_with_submit<M>(
        &self,
        options: OutlinedTextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.single_line(
            TextFieldAppearance::Outlined,
            options,
            TextFieldAdornments::default(),
            None,
            on_input,
            on_submit,
        )
    }

    /// Build a filled single-line field with submit handling.
    pub fn filled_with_submit<M>(
        &self,
        options: TextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.single_line(
            TextFieldAppearance::Filled,
            options,
            TextFieldAdornments::default(),
            None,
            on_input,
            on_submit,
        )
    }

    /// Let the app handle keys while the editor of the next field has focus.
    ///
    /// The builders return the field's wrapper, so [`View::on_key`] on the
    /// result never sees a key. This handler goes on the editor and follows
    /// the [`View::on_key`] contract: it runs before the editor's own keys and
    /// before Tab moves the focus, `Some(message)` consumes the press, and it
    /// is not called during an IME composition. [`KeyPress::repeat`] marks an
    /// auto-repeat.
    ///
    /// When it returns `None`, the key does what it does without a handler,
    /// so a plain first Enter still runs `on_submit`. A read-only field calls
    /// the handler but never submits. A disabled field does not call it.
    pub fn with_key_handler<M: 'static>(
        self,
        handler: impl Fn(&KeyPress) -> Option<M> + 'static,
    ) -> KeyedTextFieldTheme<'a, M> {
        KeyedTextFieldTheme {
            fields: self,
            on_key: Box::new(handler),
        }
    }

    /// Build either single-line appearance with optional adornments and a counter.
    ///
    /// A plain Enter can submit after any active IME composition ends.
    pub fn single_line<M>(
        &self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        adornments: TextFieldAdornments<'_, M>,
        counter: Option<TextFieldCounterOptions<'_>>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.build_text_field(
            appearance,
            options,
            adornments,
            counter,
            on_input,
            FieldEditing {
                multiline: None,
                keys: move |press: &KeyPress, submits| submit_on_enter(press, submits, &on_submit),
                keyed: false,
            },
        )
    }

    /// Build a growing field or a fixed text area in either appearance.
    ///
    /// Enter inserts a line break. Place any submit action outside the editor.
    pub fn multiline<M>(
        &self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        size: MultilineTextFieldSize,
        adornments: TextFieldAdornments<'_, M>,
        counter: Option<TextFieldCounterOptions<'_>>,
        on_input: impl Fn(String) -> M + 'static,
    ) -> Option<View<M>> {
        self.build_text_field(
            appearance,
            options,
            adornments,
            counter,
            on_input,
            FieldEditing {
                multiline: Some(size),
                keys: |_: &KeyPress, _| None,
                keyed: false,
            },
        )
    }

    fn build_text_field<M>(
        &self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        adornments: TextFieldAdornments<'_, M>,
        counter: Option<TextFieldCounterOptions<'_>>,
        on_input: impl Fn(String) -> M + 'static,
        editing: FieldEditing<impl Fn(&KeyPress, bool) -> Option<M> + 'static>,
    ) -> Option<View<M>> {
        let label = visible_text(Some(options.label))?;
        if options.id.trim().is_empty()
            || !options.text_scale.is_finite()
            || options.text_scale <= 0.
        {
            return None;
        }
        let body = typography::BODY_LARGE.scaled(options.text_scale);
        let value_font = self
            .value_font
            .filter(|family| !matches!(family, FontFamily::Default));
        let value_body = match value_font {
            Some(family) => TextStyle {
                family: family.clone(),
                ..body.clone()
            },
            None => body.clone(),
        };
        let caption = typography::BODY_SMALL.scaled(options.text_scale);
        let line_height = body.line_height.filter(|height| height.is_finite())?;
        let caption_height = caption.line_height.filter(|height| height.is_finite())?;
        let FieldEditing {
            multiline,
            keys,
            keyed,
        } = editing;
        if let Some(MultilineTextFieldSize::FixedRows(rows)) = multiline {
            let height = line_height * f32::from(rows.get()) + caption_height;
            if !height.is_finite() {
                return None;
            }
        }
        let disabled = options.editability == TextFieldEditability::Disabled;
        let counted = counter.map(|counter| (counter, options.value.graphemes(true).count()));
        let (limit_error, counter) = match counted {
            Some((options, count)) => {
                let message = visible_text(Some(options.over_limit_error))?;
                let spoken = (options.describe)(count, options.max_graphemes);
                visible_text(Some(&spoken))?;
                let ratio = format!("{count}/{}", options.max_graphemes);
                let exceeded = count > options.max_graphemes;
                (
                    (!disabled && exceeded).then_some(message),
                    Some((ratio, spoken, exceeded)),
                )
            }
            None => (None, None),
        };
        let error = visible_text(options.error).or(limit_error);
        let indicator_name = self
            .error_indicator_name
            .filter(|_| !disabled && error.is_some());
        let description = error.or_else(|| visible_text(options.supporting_text));
        let rgba = self.theme.colors;
        let filled = appearance == TextFieldAppearance::Filled;
        let system = self.system.filter(|_| !disabled);
        let field_ink = system.map(|colors| colors.field.foreground);
        let canvas_ink = system.map(|colors| colors.canvas.foreground);
        let tokens = FieldColors {
            disabled,
            error: error.is_some(),
            boundary: field_ink.unwrap_or(if filled {
                rgba.on_surface_variant
            } else {
                rgba.outline
            }),
            neutral_label: field_ink.unwrap_or(rgba.on_surface_variant),
            boundary_hover: field_ink.unwrap_or(rgba.on_surface),
            label_hover: field_ink.unwrap_or(if filled {
                rgba.on_surface_variant
            } else {
                rgba.on_surface
            }),
            primary: field_ink.unwrap_or(rgba.primary),
            error_ink: field_ink.unwrap_or(rgba.error),
            error_hover: field_ink.unwrap_or(rgba.on_error_container),
            disabled_boundary: translucent(rgba.on_surface, if filled { 97 } else { 31 }),
            disabled_text: self
                .disabled_ink
                .unwrap_or_else(|| translucent(rgba.on_surface, 97)),
        };
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let alignment = if rtl {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let id = options.id;
        let description_id = format!("{id}-description");
        let counter_id = format!("{id}-counter-description");
        let inline_id = format!("{id}-inline-label");
        let floating_id = format!("{id}-floating-label");
        let action_id = format!("{id}-trailing-action");
        let value_box_id = format!("{id}-value-box");
        let affix_text = |affix: crate::TextFieldAffix<'_>| {
            Some(AffixText {
                visual: visible_text(Some(affix.visual))?.to_owned(),
                spoken_name: visible_text(Some(affix.spoken_name))?.to_owned(),
            })
        };
        let field_adornments = FieldAdornments {
            leading: adornments.leading_icon.is_some(),
            trailing: adornments.trailing_action.is_some(),
            error_indicator: indicator_name.is_some(),
            prefix: adornments.prefix.and_then(affix_text),
            suffix: adornments.suffix.and_then(affix_text),
        };
        let has_value_box = multiline.is_some() || field_adornments.has_slots();
        let hint = visible_text(options.placeholder);
        let hidden = self
            .input_hints
            .is_some_and(|hints| hints.password == PasswordMode::Hidden);
        let dots: String = if hidden {
            options.value.graphemes(true).map(|_| "•").collect()
        } else {
            String::new()
        };
        let disabled_text = if !disabled {
            None
        } else if !options.value.is_empty() {
            Some((
                DisabledText::Value,
                if hidden { &dots } else { options.value },
            ))
        } else {
            hint.map(|hint| (DisabledText::Hint, hint))
        };
        let mut input = Node::new(Role::TextInput, label)
            .id(id)
            .text(options.value)
            .disabled(disabled)
            .invalid(!disabled && error.is_some())
            .text_scaling(TextScaling::Fixed)
            .text_input_caret_color(if error.is_some() {
                tokens.error_ink
            } else {
                tokens.primary
            })
            .focus_color(Color::TRANSPARENT)
            .styled(
                Style::default()
                    .with_text_style(value_body.clone())
                    .foreground(if disabled {
                        Color::TRANSPARENT
                    } else {
                        field_ink.unwrap_or(rgba.on_surface)
                    }),
            );
        if let Some(hints) = self.input_hints {
            input = input.text_input_hints(hints.clone());
        }
        if value_font.is_some() {
            input = input.placeholder_uses_default_font();
        }
        if description.is_some() {
            input = input.described_by_text(&description_id);
        }
        input = input.described_by_texts(
            [
                field_adornments.prefix.as_ref().map(|_| "prefix"),
                field_adornments.suffix.as_ref().map(|_| "suffix"),
            ]
            .into_iter()
            .flatten()
            .map(|part| format!("{id}-{part}-description"))
            .chain(counter.as_ref().map(|_| counter_id.clone())),
        );
        let mut editor = View::new(input)
            .text_options(TextOptions {
                multiline: multiline.is_some(),
                read_only: options.editability == TextFieldEditability::ReadOnly,
                ..TextOptions::default()
            })
            .accessibility_scroll_into_view();
        if self.caret_at_end_on_value_change {
            editor = editor.caret_at_end_on_value_change();
        }
        if multiline.is_some() {
            editor = editor.multiline_text_viewport_from(&value_box_id, alignment);
        } else {
            editor = editor.inset_single_line_text_horizontally(SIDE);
            if has_value_box {
                editor = editor.single_line_text_horizontal_bounds_from(&value_box_id);
            }
            editor = if filled {
                editor.inset_single_line_text_from_top(FILLED_VERTICAL_PADDING + caption_height)
            } else {
                editor.center_single_line_text()
            };
            if rtl {
                editor = editor.right_align_single_line_text();
            }
        }
        if field_adornments.trailing {
            editor = editor.text_input_hover_with_action(&action_id);
        }
        if !disabled {
            editor = editor.on_input(on_input).cursor(CursorStyle::Text);
        }
        let submits = multiline.is_none() && options.editability == TextFieldEditability::Editable;
        if submits || (keyed && !disabled) {
            editor = editor.on_key(move |press| keys(press, submits));
        }
        if let Some(hint) = hint.filter(|_| !disabled) {
            editor = editor.animated_text_input_placeholder(hint, tokens.neutral_label);
        }

        let boundary_part = if filled { "indicator" } else { "outline" };
        let direction = options.direction;
        let boundary = View::new(Node::new(Role::Group, "").id(format!("{id}-{boundary_part}")))
            .without_interaction(None)
            .animate_text_input_boundary(
                id,
                (!filled).then_some(floating_id.as_str()),
                TextInputBoundaryMotion {
                    widths: [1., 3.],
                    // Filled uses Fast Spatial for width. Outlined uses
                    // Fast Effects for both its width and color.
                    width_spring: if filled {
                        ToggleSpring::StandardFastSpatial
                    } else {
                        ToggleSpring::StandardFastEffects
                    },
                    palette: &[
                        tokens.boundary,
                        tokens.boundary_hover,
                        tokens.primary,
                        tokens.error_ink,
                        tokens.error_hover,
                        tokens.disabled_boundary,
                    ],
                },
                move |state| tokens.boundary(state),
                move |face, pose, width, color| {
                    if filled {
                        let top = face.height - width;
                        FillContour::new(
                            [
                                [0., top],
                                [face.width, top],
                                [face.width, face.height],
                                [0., face.height],
                            ],
                            color,
                        )
                    } else {
                        let notch = pose.map(|pose| LabelNotch {
                            progress: pose.progress,
                            measured_size: (pose.bounds.width, pose.bounds.height),
                            minimized: pose.floated_bounds,
                            direction,
                        });
                        outline_contour(face, width, notch, color)
                    }
                },
            );
        let label_view = |id, font| {
            View::new(
                Node::new(Role::Text, "")
                    .id(id)
                    .text(label)
                    .text_alignment(alignment)
                    .text_scaling(TextScaling::Fixed)
                    .styled(Style::default().with_text_style(font)),
            )
            .without_interaction(None)
        };
        let inline = label_view(inline_id.clone(), body.clone());
        let fallback_id = format!("{id}-above-label");
        let floating = label_view(floating_id.clone(), caption.clone())
            .animate_text_input_label_with_fallback_paint(
                id,
                inline_id,
                (&fallback_id, canvas_ink),
                &[
                    system
                        .map(|colors| colors.field.background)
                        .unwrap_or(if filled {
                            rgba.surface_container_highest
                        } else {
                            rgba.surface
                        }),
                    rgba.on_surface,
                    rgba.on_surface_variant,
                    rgba.primary,
                    rgba.error,
                    rgba.on_error_container,
                    field_ink.unwrap_or(rgba.on_surface),
                    canvas_ink.unwrap_or(rgba.on_surface),
                ],
                alignment,
                move |state| tokens.label(state),
            );
        let fallback = label_view(fallback_id, caption.clone());
        // A disabled peer has no editor. Use the same viewport for its value
        // or for a hint when its label is placed above the field.
        let disabled_ink = disabled_text.map(|(kind, text)| {
            let part = match kind {
                DisabledText::Value => "disabled-value",
                DisabledText::Hint => "disabled-placeholder",
            };
            let disabled_style = match kind {
                DisabledText::Value => value_body.clone(),
                DisabledText::Hint => body.clone(),
            };
            let art = View::new(
                Node::new(Role::Text, "")
                    .id(format!("{id}-{part}"))
                    .text(text)
                    .text_alignment(alignment)
                    .text_scaling(TextScaling::Fixed)
                    .styled(
                        Style::default()
                            .with_text_style(disabled_style)
                            .foreground(tokens.disabled_text)
                            .clip(true),
                    ),
            )
            .without_interaction(None);
            if matches!(kind, DisabledText::Hint) && multiline.is_none() {
                View::new(
                    Node::new(Role::Group, "")
                        .styled(Style::column().clip(true))
                        .measured_group(ClippedSingleLineHint { line_height, rtl }),
                )
                .children([art])
                .without_interaction(None)
            } else {
                art
            }
        });
        let supporting_color = if disabled {
            tokens.disabled_text
        } else if error.is_some() {
            canvas_ink.unwrap_or(tokens.error_ink)
        } else {
            canvas_ink.unwrap_or(tokens.neutral_label)
        };
        let description_view = description.map(|description| {
            View::new(
                Node::new(Role::Text, "")
                    .id(description_id)
                    .text(description)
                    .text_alignment(alignment)
                    .text_scaling(TextScaling::Fixed)
                    .styled(
                        Style::default()
                            .with_text_style(caption.clone())
                            .foreground(supporting_color),
                    ),
            )
        });
        let counter_views = counter.as_ref().map(|(visible, spoken, exceeded)| {
            let counter_color = if disabled {
                tokens.disabled_text
            } else if *exceeded {
                canvas_ink.unwrap_or(tokens.error_ink)
            } else {
                canvas_ink.unwrap_or(tokens.neutral_label)
            };
            let alignment = if rtl {
                TextAlignment::Left
            } else {
                TextAlignment::Right
            };
            let counter = |id, text: &str, color| {
                View::new(
                    Node::new(Role::Text, "")
                        .id(id)
                        .text(text)
                        .text_alignment(alignment)
                        .text_scaling(TextScaling::Fixed)
                        .styled(
                            Style::default()
                                .with_text_style(caption.clone())
                                .foreground(color),
                        ),
                )
            };
            [
                counter(format!("{id}-counter"), visible, counter_color).without_interaction(None),
                counter(counter_id, spoken, Color::TRANSPARENT),
            ]
        });
        let validation_status = View::new(
            Node::new(Role::Status, "")
                .id(format!("{id}-validation-status"))
                .text(error.filter(|_| !disabled).unwrap_or_default())
                .assertive_live_status()
                .styled(Style::default().foreground(Color::TRANSPARENT)),
        );
        let mut slots = Vec::new();
        if has_value_box {
            slots.push(
                View::new(Node::new(Role::Group, "").id(value_box_id)).without_interaction(None),
            );
        }
        if let Some(icon) = adornments.leading_icon {
            let ink = if disabled {
                tokens.disabled_text
            } else {
                tokens.neutral_label
            };
            let leading = icon.contour_dp(ICON_SIZE, ink)?;
            slots.push(
                View::new(
                    Node::new(Role::Group, "")
                        .id(format!("{id}-leading-icon"))
                        .styled(Style::default().clip(true)),
                )
                .paint_text_input_contour_with_bounds(
                    id,
                    None,
                    move |_, bounds, _| {
                        (bounds.width > 0. && bounds.height > 0.).then(|| leading.clone())
                    },
                ),
            );
        }
        if let Some(action) = adornments.trailing_action {
            let disabled = disabled || action.disabled;
            let button_pair = system.filter(|_| !disabled).map(|colors| colors.button);
            let ink = if disabled {
                tokens.disabled_text
            } else if let Some(pair) = button_pair {
                pair.foreground
            } else if tokens.error {
                tokens.error_ink
            } else {
                tokens.neutral_label
            };
            let icon = action.icon.contour_dp(ICON_SIZE, ink)?;
            let icon_hover = if !disabled && tokens.error && button_pair.is_none() {
                action.icon.contour_dp(ICON_SIZE, tokens.error_hover)?
            } else {
                icon.clone()
            };
            slots.push(
                self.theme
                    .text_field_trailing_icon_button(
                        &action_id,
                        action.name,
                        disabled,
                        ink,
                        button_pair,
                        action.on_press,
                    )?
                    .restore_focus_on_removal(id)
                    .accessibility_scroll_into_view(),
            );
            slots.push(
                View::new(
                    Node::new(Role::Group, "")
                        .id(format!("{id}-trailing-icon"))
                        .styled(Style::default().clip(true)),
                )
                .paint_text_input_contour(id, None, move |state, _| {
                    Some(if state.is_hovered && !state.is_focused {
                        icon_hover.clone()
                    } else {
                        icon.clone()
                    })
                }),
            );
        }
        if let Some(name) = indicator_name {
            self.push_error_indicator(&mut slots, id, name)?;
        }
        let affix_ink = if disabled {
            tokens.disabled_text
        } else {
            tokens.neutral_label
        };
        for (part, affix) in [
            ("prefix", field_adornments.prefix.as_ref()),
            ("suffix", field_adornments.suffix.as_ref()),
        ] {
            let Some(affix) = affix else { continue };
            let text = |kind: &str, value: &str, font: TextStyle, ink| {
                View::new(
                    Node::new(Role::Text, "")
                        .id(format!("{id}-{part}-{kind}"))
                        .text(value)
                        .text_alignment(alignment)
                        .text_scaling(TextScaling::Fixed)
                        .styled(Style::default().with_text_style(font).foreground(ink)),
                )
            };
            slots.push(
                text("visual", &affix.visual, body.clone(), affix_ink)
                    .paint_when_text_input(id, floats),
            );
            slots.push(
                text(
                    "wrapped",
                    &affix.spoken_name,
                    caption.clone(),
                    canvas_ink.unwrap_or(affix_ink),
                )
                .without_interaction(None),
            );
            slots.push(text(
                "description",
                &affix.spoken_name,
                caption.clone(),
                Color::TRANSPARENT,
            ));
        }
        let face_min = self.theme.density.scale_height(
            surface_material_tokens::components::text_field::FACE_MIN_HEIGHT,
            surface_material_tokens::components::text_field::MIN_VISUAL_HEIGHT,
        );
        let mut shell = Style::column().width(Length::Percent(1.));
        shell.min_width = face_min;
        let layout = FieldLayout {
            appearance,
            paints_background: filled || system.is_some(),
            multiline,
            label: label.to_owned(),
            description: description.map(str::to_owned),
            counter: counter.map(|(visible, _, _)| visible),
            body,
            caption,
            line_height,
            caption_height,
            rtl,
            disabled_text: disabled_text.map(|(kind, _)| kind),
            adornments: field_adornments,
            face_min,
        };
        let layer = |part, color, corners| {
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{id}-{part}"))
                    .styled(Style::default().corners(corners).background(color)),
            )
            .without_interaction(None)
        };
        let backgrounds = if filled {
            let container = if disabled {
                translucent(rgba.on_surface, 10)
            } else {
                system.map_or(rgba.surface_container_highest, |colors| {
                    colors.field.background
                })
            };
            let hover = system.map_or(translucent(rgba.on_surface, 20), |_| Color::TRANSPARENT);
            Some([
                layer("container", container, shape::EXTRA_SMALL_TOP),
                layer("hover-layer", hover, shape::EXTRA_SMALL_TOP)
                    .paint_when_text_input(id, |state| state.is_hovered && !state.is_focused),
            ])
        } else {
            system.map(|colors| {
                [
                    layer("container", colors.field.background, shape::EXTRA_SMALL),
                    View::new(Node::new(Role::Group, "").id(format!("{id}-label-backing")))
                        .without_interaction(None)
                        .paint_text_input_label_outline(id, floating_id, move |_, face, pose| {
                            caption_backing(face, pose?.bounds, colors.field.background)
                        }),
                ]
            })
        };
        Some(
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{id}-field"))
                    .styled(shell)
                    .measured_group(layout),
            )
            .children(
                backgrounds
                    .into_iter()
                    .flatten()
                    .chain([editor, boundary, inline, floating, fallback])
                    .chain(disabled_ink)
                    .chain(description_view)
                    .chain(counter_views.into_iter().flatten())
                    .chain([validation_status])
                    .chain(slots),
            ),
        )
    }

    fn push_error_indicator<M>(
        &self,
        slots: &mut Vec<View<M>>,
        id: &str,
        name: &str,
    ) -> Option<()> {
        let canvas = self.error_canvas;
        let colors = &self.theme.colors;
        let ink = canvas.map_or(colors.error, |pair| pair.foreground);
        let hover_ink = canvas.map_or(colors.on_error_container, |pair| pair.foreground);
        let backing = canvas.map_or(Color::TRANSPARENT, |pair| pair.background);
        let icon = error_indicator_icon()?;
        let rest = icon.contour_dp(ICON_SIZE, ink)?;
        let hovered = icon.contour_dp(ICON_SIZE, hover_ink)?;
        slots.push(View::new(
            Node::new(Role::Group, name)
                .id(format!("{id}-error-indicator"))
                .styled(Style::default().foreground(ink).background(backing)),
        ));
        // The paint binding is passive. Keep the named graphic available
        // in the accessibility tree through its separate semantic node.
        slots.push(
            View::new(Node::new(Role::Group, "")).paint_text_input_contour(
                id,
                None,
                move |state, _| {
                    Some(if state.is_hovered && !state.is_focused {
                        hovered.clone()
                    } else {
                        rest.clone()
                    })
                },
            ),
        );
        Some(())
    }
}

impl<'a, M: 'static> KeyedTextFieldTheme<'a, M> {
    /// Place a collapsed caret at the end when the application sets a new
    /// value on the next field. See [`TextFieldTheme::caret_at_end_on_value_change`].
    pub fn caret_at_end_on_value_change(mut self) -> Self {
        self.fields = self.fields.caret_at_end_on_value_change();
        self
    }

    /// Use a custom [`FontFamily`] for the typed (and disabled) value of the next field.
    /// See [`TextFieldTheme::with_value_font`].
    pub fn with_value_font(mut self, family: &'a FontFamily) -> Self {
        self.fields = self.fields.with_value_font(family);
        self
    }

    /// [`TextFieldTheme::outlined_with_submit`] with the key handler.
    pub fn outlined_with_submit(
        self,
        options: OutlinedTextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.single_line(
            TextFieldAppearance::Outlined,
            options,
            TextFieldAdornments::default(),
            None,
            on_input,
            on_submit,
        )
    }

    /// [`TextFieldTheme::filled_with_submit`] with the key handler.
    pub fn filled_with_submit(
        self,
        options: TextFieldOptions<'_>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        self.single_line(
            TextFieldAppearance::Filled,
            options,
            TextFieldAdornments::default(),
            None,
            on_input,
            on_submit,
        )
    }

    /// [`TextFieldTheme::single_line`] with the key handler.
    pub fn single_line(
        self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        adornments: TextFieldAdornments<'_, M>,
        counter: Option<TextFieldCounterOptions<'_>>,
        on_input: impl Fn(String) -> M + 'static,
        on_submit: impl Fn() -> Option<M> + 'static,
    ) -> Option<View<M>> {
        let on_key = self.on_key;
        self.fields.build_text_field(
            appearance,
            options,
            adornments,
            counter,
            on_input,
            FieldEditing {
                multiline: None,
                keys: move |press: &KeyPress, submits| {
                    on_key(press).or_else(|| submit_on_enter(press, submits, &on_submit))
                },
                keyed: true,
            },
        )
    }

    /// [`TextFieldTheme::multiline`] with the key handler. An Enter that the
    /// handler does not take inserts a line break.
    pub fn multiline(
        self,
        appearance: TextFieldAppearance,
        options: TextFieldOptions<'_>,
        size: MultilineTextFieldSize,
        adornments: TextFieldAdornments<'_, M>,
        counter: Option<TextFieldCounterOptions<'_>>,
        on_input: impl Fn(String) -> M + 'static,
    ) -> Option<View<M>> {
        let on_key = self.on_key;
        self.fields.build_text_field(
            appearance,
            options,
            adornments,
            counter,
            on_input,
            FieldEditing {
                multiline: Some(size),
                keys: move |press: &KeyPress, _| on_key(press),
                keyed: true,
            },
        )
    }
}

fn visible_text(text: Option<&str>) -> Option<&str> {
    text.filter(|value| !value.trim().is_empty())
}

fn error_indicator_icon() -> Option<crate::VectorIcon> {
    crate::VectorIcon::from_contours([
        vec![
            [12., 2.],
            [15.83, 2.76],
            [19.07, 4.93],
            [21.24, 8.17],
            [22., 12.],
            [21.24, 15.83],
            [19.07, 19.07],
            [15.83, 21.24],
            [12., 22.],
            [8.17, 21.24],
            [4.93, 19.07],
            [2.76, 15.83],
            [2., 12.],
            [2.76, 8.17],
            [4.93, 4.93],
            [8.17, 2.76],
        ],
        vec![[11., 6.], [13., 6.], [13., 14.], [11., 14.]],
        vec![[11., 16.], [13., 16.], [13., 18.], [11., 18.]],
    ])
}

fn floats(state: TextInputPaintState) -> bool {
    state.is_focused || state.is_composing || !state.is_empty
}

fn translucent(Color(r, g, b, _): Color, alpha: u8) -> Color {
    Color(r, g, b, alpha)
}

#[derive(Clone, Copy)]
struct FieldColors {
    disabled: bool,
    error: bool,
    boundary: Color,
    neutral_label: Color,
    boundary_hover: Color,
    label_hover: Color,
    primary: Color,
    error_ink: Color,
    error_hover: Color,
    disabled_boundary: Color,
    disabled_text: Color,
}

impl FieldColors {
    fn interaction_ink(self, state: TextInputPaintState, normal: Color, hover: Color) -> Color {
        match (self.error, state.is_focused, state.is_hovered) {
            (true, false, true) => self.error_hover,
            (true, _, _) => self.error_ink,
            (false, true, _) => self.primary,
            (false, false, true) => hover,
            (false, false, false) => normal,
        }
    }

    fn boundary(self, state: TextInputPaintState) -> Color {
        if self.disabled {
            self.disabled_boundary
        } else {
            self.interaction_ink(state, self.boundary, self.boundary_hover)
        }
    }

    fn label(self, state: TextInputPaintState) -> Color {
        if self.disabled {
            self.disabled_text
        } else {
            self.interaction_ink(state, self.neutral_label, self.label_hover)
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum DisabledText {
    Value,
    Hint,
}

/// Shape the passive hint at its natural width and clip it to the value area.
/// A one-row value area must not wrap the next word into a hidden second row.
#[derive(Debug)]
struct ClippedSingleLineHint {
    line_height: f32,
    rtl: bool,
}

impl MeasuredGroupLayout for ClippedSingleLineHint {
    fn measure(
        &self,
        _children: &[&Node],
        available_width: Option<f32>,
        _fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        (available_width.unwrap_or_default(), self.line_height)
    }

    fn place(
        &self,
        children: &[&Node],
        (width, height): (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let child = children[0];
        let natural = child.text_value().map_or(0., |hint| {
            fonts
                .measure_text(hint, &child.style().text_style(), None)
                .0
        });
        vec![physical(
            Rect::new(0., 0., width.max(natural), height),
            width,
            self.rtl,
        )]
    }
}

#[derive(Debug)]
struct FieldLayout {
    appearance: TextFieldAppearance,
    paints_background: bool,
    multiline: Option<MultilineTextFieldSize>,
    label: String,
    description: Option<String>,
    counter: Option<String>,
    body: TextStyle,
    caption: TextStyle,
    line_height: f32,
    caption_height: f32,
    rtl: bool,
    disabled_text: Option<DisabledText>,
    adornments: FieldAdornments,
    face_min: f32,
}

impl FieldLayout {
    fn rects(&self, children: &[&Node], width: f32, fonts: &mut dyn TextMeasurer) -> Vec<Rect> {
        let content_width = (width - 2. * SIDE).max(1.);
        let filled = self.appearance == TextFieldAppearance::Filled;
        let slots = self
            .adornments
            .measure(width, fonts, &self.body, self.line_height);
        let body_width = slots.body_end - slots.body_start;
        let floating_start = if filled { slots.body_start } else { SIDE };
        let floating_width = if filled { body_width } else { content_width };
        let (inline_width, inline_height) = fonts.measure_text(&self.label, &self.body, None);
        let (float_width, float_height) = fonts.measure_text(&self.label, &self.caption, None);
        let label_fits = inline_width <= body_width
            && float_width <= floating_width
            && inline_height <= self.line_height + 0.5
            && float_height <= self.caption_height + 0.5;
        let above_height = if label_fits {
            0.
        } else {
            fonts
                .measure_text(&self.label, &self.caption, Some(content_width))
                .1
                .max(self.caption_height)
                .ceil()
        };
        let density_half = ((FACE_MIN - self.face_min) / 2.).max(0.);
        let (face_padding, label_slot) = if filled {
            (
                (FILLED_VERTICAL_PADDING - density_half).max(2.),
                self.caption_height,
            )
        } else {
            ((SIDE - density_half).max(8.), 0.)
        };
        let top = if label_fits {
            if filled {
                0.
            } else {
                self.caption_height / 2.
            }
        } else {
            above_height + DESCRIPTION_GAP
        };
        let value_height = match self.multiline {
            None => self.line_height,
            Some(MultilineTextFieldSize::FixedRows(rows)) => {
                self.line_height * f32::from(rows.get())
            }
            Some(MultilineTextFieldSize::Grow) => {
                // Runtime puts the current editor display value on this layout
                // copy. It includes preedit without committing it to the model.
                let text = children
                    .iter()
                    .find(|node| node.role() == Role::TextInput)
                    .and_then(|editor| editor.text_value())
                    .unwrap_or_default();
                let body_width = slots.value(0., self.line_height).width;
                fonts
                    .text_layout_styled(text, &self.body, Some(body_width))
                    .height
                    .max(self.line_height)
            }
        };
        let first_face_height = self
            .face_min
            .max((self.line_height + label_slot + 2. * face_padding).ceil());
        let face_height = first_face_height + (value_height - self.line_height);
        let face = Rect::new(0., top, width, face_height);
        let empty = Rect::new(0., 0., 0., 0.);
        let physical = |rect| physical(rect, width, self.rtl);
        let center_line_y = top + (first_face_height - self.line_height) / 2.;
        let line_y = if filled {
            top + face_padding + label_slot
        } else {
            center_line_y
        };
        let editor = if slots.trailing_inline {
            physical(Rect::new(0., top, width - ACTION_SIZE, face_height))
        } else {
            face
        };
        let value = physical(slots.value(line_y, value_height));
        let content = physical(Rect::new(
            slots.body_start,
            center_line_y,
            body_width,
            self.line_height,
        ));
        let inline = if label_fits { content } else { empty };
        let floating = if label_fits {
            let y = if filled { top + face_padding } else { 0. };
            physical(Rect::new(
                floating_start,
                y,
                float_width,
                self.caption_height,
            ))
        } else {
            empty
        };
        let above = Rect::new(SIDE, 0., content_width, above_height);
        let mut rects = Vec::new();
        if self.paints_background {
            rects.extend([face, face]);
        }
        rects.extend([editor, face, inline, floating, above]);
        if let Some(text) = self.disabled_text {
            rects.push(match text {
                DisabledText::Value => value,
                DisabledText::Hint if !label_fits => value,
                DisabledText::Hint => empty,
            });
        }
        let error_below = self.adornments.error_indicator && !slots.error_inline;
        let support_inset = if error_below { ICON_SIZE + 8. } else { 0. };
        let support_width = (content_width - support_inset).max(1.);
        let support_local = physical(Rect::new(SIDE + support_inset, 0., support_width, 0.));
        let support_y = top + face_height + DESCRIPTION_GAP;
        let (description, mut count) = supporting_row(
            fonts,
            &self.caption,
            (self.description.as_deref(), self.counter.as_deref()),
            Rect::new(
                support_local.x,
                support_y,
                support_width,
                self.caption_height,
            ),
            self.rtl,
        );
        if error_below {
            if let Some(rect) = count.as_mut() {
                if rect.y > support_y {
                    rect.y = rect.y.max(support_y + ICON_SIZE + DESCRIPTION_GAP);
                }
            }
        }
        rects.extend(description);
        if let Some(count) = count {
            rects.extend([count, count]);
        }
        // The live region needs visible geometry even when it is empty.
        rects.push(Rect::new(1., 0., 1., 1.));
        if self.multiline.is_some() || self.adornments.has_slots() {
            rects.push(value);
        }
        let icon_inset = (ACTION_SIZE - ICON_SIZE) / 2.;
        if self.adornments.leading {
            let icon = Rect::new(
                icon_inset,
                top + (first_face_height - ICON_SIZE) / 2.,
                ICON_SIZE,
                ICON_SIZE,
            );
            rects.push(if slots.leading { physical(icon) } else { empty });
        }
        let mut below = rects
            .iter()
            .map(|rect| rect.y + rect.height)
            .fold(0., f32::max)
            + DESCRIPTION_GAP;
        if self.adornments.trailing {
            let y = if slots.trailing_inline {
                top + (first_face_height - ACTION_SIZE) / 2.
            } else {
                let y = below;
                below += ACTION_SIZE + DESCRIPTION_GAP;
                y
            };
            let x = width - ACTION_SIZE;
            rects.push(physical(Rect::new(x, y, ACTION_SIZE, ACTION_SIZE)));
            rects.push(physical(Rect::new(
                x + icon_inset,
                y + icon_inset,
                ICON_SIZE,
                ICON_SIZE,
            )));
        }
        if self.adornments.error_indicator {
            let indicator = if slots.error_inline {
                let x = if slots.trailing_inline {
                    slots.body_end + ERROR_ACTION_GAP
                } else {
                    width - icon_inset - ICON_SIZE
                };
                Rect::new(
                    x,
                    top + (first_face_height - ICON_SIZE) / 2.,
                    ICON_SIZE,
                    ICON_SIZE,
                )
            } else {
                Rect::new(SIDE, support_y, ICON_SIZE, ICON_SIZE)
            };
            rects.extend([physical(indicator); 2]);
            below = below.max(support_y + ICON_SIZE + DESCRIPTION_GAP);
        }
        for (affix, left, width) in [
            (
                self.adornments.prefix.as_ref(),
                slots.body_start,
                slots.prefix_width,
            ),
            (
                self.adornments.suffix.as_ref(),
                slots.body_end - slots.suffix_width,
                slots.suffix_width,
            ),
        ] {
            let Some(affix) = affix else { continue };
            if slots.affixes_inline {
                rects.push(physical(Rect::new(left, line_y, width, self.line_height)));
                rects.push(empty);
            } else {
                let height = fonts
                    .measure_text(&affix.spoken_name, &self.caption, Some(content_width))
                    .1
                    .max(self.caption_height)
                    .ceil();
                rects.push(empty);
                rects.push(Rect::new(SIDE, below, content_width, height));
                below += height + DESCRIPTION_GAP;
            }
            rects.push(physical(Rect::new(
                SIDE,
                top + first_face_height / 2.,
                1.,
                1.,
            )));
        }
        rects
    }
}

impl MeasuredGroupLayout for FieldLayout {
    fn places_measured_groups(&self) -> bool {
        true
    }

    fn measure(
        &self,
        children: &[&Node],
        available: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let width = available.unwrap_or(280.).max(FACE_MIN);
        let height = self
            .rects(children, width, fonts)
            .iter()
            .map(|rect| rect.y + rect.height)
            .fold(0., f32::max);
        (width, height)
    }

    fn place(
        &self,
        children: &[&Node],
        (width, _height): (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        self.rects(children, width, fonts)
    }
}
