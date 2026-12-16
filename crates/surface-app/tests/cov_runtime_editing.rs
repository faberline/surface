use std::num::NonZeroU16;

use surface::testing::FixedMetrics;
use surface::{
    Color, Direction, EdgeFade, Length, Node, RangeValue, Rect, Role, Style, TextAlignment,
    TextScaling,
};
use surface_app::{
    utf16_to_utf8, utf8_to_utf16, Application, DisplayContrast, EditKey, Event, ImeEvent, Key,
    KeyOutcome, KeyStroke, LayoutReport, Modifiers, Runtime, Shortcut, SliderInputOptions,
    SliderScale, SystemColorPair, SystemContrastColors, TextEditor, TextOptions, View,
};

#[test]
fn display_contrast_builders_and_slider_options_edge_cases() {
    let pair = SystemColorPair {
        background: Color::rgb(0, 0, 0),
        foreground: Color::rgb(255, 255, 255),
    };
    let colors = SystemContrastColors::new(pair, pair, pair)
        .with_selected_item(pair)
        .with_field(pair)
        .with_disabled_text(Color::rgb(128, 128, 128));
    assert_eq!(colors.selected_item, Some(pair));
    assert_eq!(colors.field, Some(pair));
    assert_eq!(colors.disabled_text, Some(Color::rgb(128, 128, 128)));
    assert_eq!(
        DisplayContrast::Forced(colors),
        DisplayContrast::Forced(colors)
    );

    let cont = SliderInputOptions {
        scale: SliderScale::Continuous,
        reverse_horizontal: false,
    };
    let bad_range = RangeValue {
        min: 10.,
        max: 5.,
        step: 1.,
        value: 7.,
    };
    assert_eq!(cont.resolve_value(bad_range, 7.), None);
    assert_eq!(cont.value_fraction(bad_range), None);
    let good_range = RangeValue {
        min: 0.,
        max: 100.,
        step: 1.,
        value: 25.,
    };
    assert_eq!(cont.resolve_value(good_range, f64::NAN), None);
    assert_eq!(cont.resolve_value(good_range, 50.), Some(50.));
    assert_eq!(cont.value_fraction(good_range), Some(0.25));

    let disc = SliderInputOptions {
        scale: SliderScale::Discrete(NonZeroU16::new(4).unwrap()),
        reverse_horizontal: true,
    };
    assert_eq!(disc.resolve_value(good_range, 24.), Some(25.));
}

#[test]
fn text_editor_word_delete_navigation_undo_redo_and_utf16_helpers() {
    let opts = TextOptions::default();
    let mut ed = TextEditor::new("alpha beta gamma");

    // Empty undo/redo return false
    assert!(!ed.key(EditKey::Undo, false, false, &opts));
    assert!(!ed.key(EditKey::Redo, false, false, &opts));

    // Select range then Left collapses to start, Right collapses to end
    ed.select(6, 10);
    assert!(!ed.key(EditKey::Left, false, false, &opts));
    assert_eq!(ed.selection().cursor, 6);
    ed.select(6, 10);
    assert!(!ed.key(EditKey::Right, false, false, &opts));
    assert_eq!(ed.selection().cursor, 10);

    // Move by word Left & Right
    ed.select(0, 0);
    assert!(!ed.key(EditKey::Right, false, true, &opts));
    assert!(ed.selection().cursor > 0);
    assert!(!ed.key(EditKey::Left, false, true, &opts));
    assert_eq!(ed.selection().cursor, 0);

    // Delete single grapheme & Delete by word
    assert!(ed.key(EditKey::Delete, false, false, &opts));
    assert_eq!(ed.value(), "lpha beta gamma");
    assert!(ed.key(EditKey::Delete, false, true, &opts));
    assert_eq!(ed.value(), " beta gamma");

    // Undo then Redo
    assert!(ed.key(EditKey::Undo, false, false, &opts));
    assert_eq!(ed.value(), "lpha beta gamma");
    assert!(ed.key(EditKey::Redo, false, false, &opts));
    assert_eq!(ed.value(), " beta gamma");

    // While composing, key() returns false
    ed.ime(
        ImeEvent::Preedit {
            text: "ni".into(),
            selection: None,
        },
        &opts,
    );
    assert!(!ed.key(EditKey::Delete, false, false, &opts));
    ed.ime(ImeEvent::Cancel, &opts);

    // Unhandled key returns false
    assert!(!ed.key(EditKey::PageUp, false, false, &opts));

    // UTF-16 helpers including past-end index and surrogate pair
    let sample = "a😀b";
    assert_eq!(utf8_to_utf16(sample, sample.len()), 4);
    assert_eq!(utf16_to_utf8(sample, 1), 1);
    assert_eq!(utf16_to_utf8(sample, 3), 5);
    assert_eq!(utf16_to_utf8(sample, 99), sample.len());
}

#[derive(Clone, Debug)]
enum EditAppMsg {
    Text(String),
    Multi(String),
    ShortcutHit,
    KeyHit,
}

struct EditCovApp {
    single: String,
    multi: String,
    scale: f32,
    shortcuts: usize,
    keys: usize,
    last_viewport: Option<Rect>,
    align: TextAlignment,
}

impl EditCovApp {
    fn new() -> Self {
        Self {
            single: String::new(),
            multi: "first line of text\nsecond line of text\nthird line of text\nfourth line"
                .into(),
            scale: 1.5,
            shortcuts: 0,
            keys: 0,
            last_viewport: None,
            align: TextAlignment::Right,
        }
    }
}

impl Application for EditCovApp {
    type Message = EditAppMsg;

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn shortcuts(&self) -> Vec<Shortcut<EditAppMsg>> {
        vec![Shortcut::new(
            Key::Character("k".into()),
            Modifiers {
                meta: true,
                ..Default::default()
            },
            EditAppMsg::ShortcutHit,
        )]
    }

    fn layout_changed(&mut self, report: LayoutReport<'_>) -> bool {
        self.last_viewport = Some(report.viewport());
        false
    }

    fn update(&mut self, msg: EditAppMsg) {
        match msg {
            EditAppMsg::Text(v) => self.single = v,
            EditAppMsg::Multi(v) => self.multi = v,
            EditAppMsg::ShortcutHit => self.shortcuts += 1,
            EditAppMsg::KeyHit => self.keys += 1,
        }
    }

    fn view(&self) -> View<EditAppMsg> {
        let fixed_label = View::new(
            Node::new(Role::Label, "Fixed")
                .id("fixed-lbl")
                .text("Fixed")
                .text_scaling(TextScaling::Fixed)
                .styled(Style {
                    width: Length::Px(100.),
                    height: Length::Px(24.),
                    ..Default::default()
                }),
        );

        let expanded_input = View::new(
            Node::new(Role::TextInput, "Aligned")
                .id("aligned")
                .text(&self.single)
                .text_scaling(TextScaling::Expand)
                .placeholder_uses_default_font()
                .edge_fade(EdgeFade::all(6.0))
                .styled(Style {
                    width: Length::Px(80.),
                    height: Length::Px(40.),
                    ..Default::default()
                }),
        )
        .center_single_line_text()
        .single_line_text_alignment(self.align)
        .animated_text_input_placeholder(
            "very long overflowing placeholder text",
            Color::rgb(120, 120, 120),
        )
        .on_input(EditAppMsg::Text);

        let inset_input = View::new(
            Node::new(Role::TextInput, "Inset")
                .id("inset")
                .text("hi")
                .styled(Style {
                    width: Length::Px(120.),
                    height: Length::Px(40.),
                    ..Default::default()
                }),
        )
        .inset_single_line_text_from_top(6.0)
        .single_line_text_alignment(TextAlignment::Center)
        .on_input(EditAppMsg::Text);

        // Multiline input with sibling viewport reference
        let multi_group = View::new(Node::new(Role::Group, "MultiHost").id("multi-host").styled(
            Style {
                width: Length::Px(180.),
                height: Length::Px(50.),
                ..Default::default()
            },
        ))
        .children([
            View::new(Node::new(Role::Group, "").id("multi-vp").styled(Style {
                width: Length::Px(180.),
                height: Length::Px(50.),
                ..Default::default()
            }))
            .without_interaction(None),
            View::new(
                Node::new(Role::TextInput, "Multi")
                    .id("multi")
                    .text(&self.multi)
                    .styled(Style {
                        width: Length::Px(180.),
                        height: Length::Px(50.),
                        ..Default::default()
                    }),
            )
            .text_options(TextOptions {
                multiline: true,
                ..TextOptions::default()
            })
            .multiline_text_viewport_from("multi-vp", TextAlignment::Right)
            .on_input(EditAppMsg::Multi),
        ]);

        let key_btn = View::new(
            Node::new(Role::Button, "KeyBtn")
                .id("key-btn")
                .text("KeyBtn")
                .styled(Style {
                    width: Length::Px(100.),
                    height: Length::Px(30.),
                    ..Default::default()
                }),
        )
        .on_key(|press| {
            if press.key == Key::Character("q".into()) {
                Some(EditAppMsg::KeyHit)
            } else {
                None
            }
        });

        View::new(Node::new(Role::Main, "Root").id("root").styled(Style {
            direction: Direction::Column,
            width: Length::Px(300.),
            height: Length::Px(300.),
            ..Default::default()
        }))
        .children([
            fixed_label,
            expanded_input,
            inset_input,
            multi_group,
            key_btn,
        ])
    }
}

#[test]
fn editing_runtime_multiline_viewport_scaling_contrast_and_key_stroke() {
    let mut rt = Runtime::new(EditCovApp::new()).unwrap();
    let mut fm = FixedMetrics;

    // Forced contrast clears edge fades and reports viewport to layout_changed
    let pair = SystemColorPair {
        background: Color::rgb(0, 0, 0),
        foreground: Color::rgb(255, 255, 255),
    };
    rt.set_display_contrast(DisplayContrast::Forced(SystemContrastColors::new(
        pair, pair, pair,
    )))
    .unwrap();
    let _ = rt.render_extended(300., 300., &mut fm).unwrap();
    assert_eq!(rt.app().last_viewport, Some(Rect::new(0., 0., 300., 300.)));

    // cut_selection when unfocused -> Ok(false)
    assert!(!rt.cut_selection().unwrap());
    assert!(!rt.focused_uses_multiline_viewport());

    // Focus multiline viewport editor
    rt.queue().focus("multi");
    rt.flush().unwrap();
    let _ = rt.render_extended(300., 300., &mut fm).unwrap();
    assert!(rt.focused_uses_multiline_viewport());
    assert!(rt.editor("multi").is_some());

    // Collapsed selection -> cut_selection returns Ok(false)
    rt.dispatch(Event::Select {
        anchor: 0,
        cursor: 0,
    })
    .unwrap();
    assert!(!rt.cut_selection().unwrap());

    // Multiline visual-line navigation: End, Home, Down, Up, PageDown, PageUp (with and without extend)
    for (key, extend) in [
        (EditKey::End, false),
        (EditKey::Home, true),
        (EditKey::Down, false),
        (EditKey::PageDown, true),
        (EditKey::PageUp, false),
        (EditKey::Up, true),
    ] {
        let _ = rt.render_extended(300., 300., &mut fm).unwrap();
        rt.dispatch(Event::Edit {
            key,
            extend,
            by_word: false,
        })
        .unwrap();
    }

    // key_stroke: non-ASCII / unidentified key translated via ascii callback for shortcut & key handler
    rt.queue().focus("key-btn");
    rt.flush().unwrap();
    let ctrl = Modifiers {
        control: true,
        ..Default::default()
    };
    let stroke_handler = KeyStroke::new(Some(Key::Character("й".into())), ctrl);
    let out = rt
        .key_stroke(&stroke_handler, || Some(Key::Character("q".into())))
        .unwrap();
    assert!(matches!(out, KeyOutcome::Consumed));
    assert_eq!(rt.app().keys, 1);

    // Shortcut fallback via ascii callback on Command+non-ASCII
    let meta = Modifiers {
        meta: true,
        ..Default::default()
    };
    let stroke_shortcut = KeyStroke::new(None, meta);
    let out2 = rt
        .key_stroke(&stroke_shortcut, || Some(Key::Character("k".into())))
        .unwrap();
    assert!(matches!(out2, KeyOutcome::Consumed));
    assert_eq!(rt.app().shortcuts, 1);

    // Option-as-meta suppresses typing text
    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };
    let opt_meta = KeyStroke::new(Some(Key::Character("a".into())), alt)
        .with_text("å")
        .with_option_as_meta(true);
    let out3 = rt.key_stroke(&opt_meta, || None).unwrap();
    assert!(matches!(out3, KeyOutcome::Unused));

    // Remaining navigation keys through key_stroke
    for key in [
        Key::ArrowRight,
        Key::ArrowDown,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
        Key::Backspace,
        Key::Delete,
    ] {
        let stroke = KeyStroke::new(Some(key), Modifiers::default());
        let out = rt.key_stroke(&stroke, || None).unwrap();
        assert!(matches!(out, KeyOutcome::Dispatch(Event::Edit { .. })));
    }
}
