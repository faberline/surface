use surface::{
    DisplayList, FontFamily, Length, Node, NodeId, PaintOp, Rect, Role, Style, TextCluster,
    TextLayout, TextMeasurer, TextStyle,
};
use surface_app::{
    Application, DisplayContrast, Event, Key, KeyPress, KeyStroke, ModalDismissal, Modifiers,
    Runtime, View,
};
use surface_material::{
    shape::LayoutDirection, BasicDialogContent, BasicDialogOptions, ListItem, ListLines, ListMode,
    ListOptions, ListStyle, OutlinedTextFieldOptions, TextFieldAppearance, TextFieldEditability,
    Theme,
};

struct FamilyMetrics;

impl FamilyMetrics {
    fn char_width(ch: char, style: &TextStyle) -> f32 {
        if !ch.is_ascii() {
            // CJK / fallback glyph width
            style.font_size
        } else if matches!(&style.family, FontFamily::Named(name) if name == "TestMono") {
            14.
        } else {
            8.
        }
    }

    fn line_advance(value: &str, style: &TextStyle) -> f32 {
        value.chars().map(|ch| Self::char_width(ch, style)).sum()
    }
}

impl TextMeasurer for FamilyMetrics {
    fn measure(&mut self, value: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let natural = value.chars().count() as f32 * 8.;
        let line_width = width.map_or(natural, |w| w.min(natural));
        let count = if natural <= line_width + 1e-3 {
            1.
        } else {
            (natural / line_width.max(1.)).ceil().max(1.)
        };
        (line_width, size * 1.5 * count)
    }

    fn measure_text(&mut self, value: &str, style: &TextStyle, width: Option<f32>) -> (f32, f32) {
        let natural = Self::line_advance(value, style);
        let line_width = width.map_or(natural, |w| w.min(natural));
        let count = if natural <= line_width + 1e-3 {
            1.
        } else {
            (natural / line_width.max(1.)).ceil().max(1.)
        };
        (line_width, style.line_height_px() * count)
    }

    fn text_layout_styled(
        &mut self,
        value: &str,
        style: &TextStyle,
        _max_width: Option<f32>,
    ) -> TextLayout {
        let mut x = 0.;
        let line_height = style.line_height_px();
        let mut clusters = Vec::new();
        for (byte_index, ch) in value.char_indices() {
            let advance = Self::char_width(ch, style);
            clusters.push(TextCluster {
                bytes: byte_index..byte_index + ch.len_utf8(),
                bounds: Rect::new(x, 0., advance, line_height),
                rtl: false,
            });
            x += advance;
        }
        TextLayout {
            clusters,
            line_height,
            text_len: value.len(),
            height: line_height,
        }
    }
}

fn id<A: Application>(runtime: &Runtime<A>, key: &str) -> NodeId {
    runtime
        .dom()
        .by_id(key)
        .unwrap_or_else(|| panic!("missing node {key}"))
}

fn node<'a, A: Application>(runtime: &'a Runtime<A>, key: &str) -> &'a Node {
    runtime.dom().get(id(runtime, key)).unwrap()
}

fn bounds<A: Application>(runtime: &Runtime<A>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[id(runtime, key).index()].bounds
}

fn styled_text_ops<'a>(dl: &'a DisplayList, text: &str) -> Vec<(&'a Rect, &'a TextStyle)> {
    dl.ops
        .iter()
        .filter_map(|op| match op {
            PaintOp::StyledText {
                rect,
                text: t,
                style,
                ..
            } if t == text => Some((rect, style)),
            _ => None,
        })
        .collect()
}

#[test]
fn list_headline_font_applies_only_to_selected_row_and_affects_measurement() {
    #[derive(Clone)]
    enum Msg {
        Activate(&'static str),
    }

    struct ListApp {
        mono: Option<FontFamily>,
    }

    impl Application for ListApp {
        type Message = Msg;
        fn update(&mut self, _: Msg) {}
        fn view(&self) -> View<Msg> {
            let theme = Theme::light();
            let options = ListOptions {
                id: "files",
                name: "Files",
                style: ListStyle::Standard,
                mode: ListMode::Action,
                direction: LayoutDirection::LeftToRight,
            };
            let items = [
                ListItem {
                    id: "path",
                    headline: "src/components/navigation/drawer.rs",
                    overline: Some("Modified"),
                    supporting: Some("Workspace file"),
                    leading: None,
                    trailing: Some("12 KB"),
                    lines: ListLines::Two,
                    disabled: false,
                    on_activate: Some(Msg::Activate("path")),
                },
                ListItem {
                    id: "plain",
                    headline: "Project settings",
                    overline: None,
                    supporting: Some("General"),
                    leading: None,
                    trailing: Some("OK"),
                    lines: ListLines::Two,
                    disabled: false,
                    on_activate: Some(Msg::Activate("plain")),
                },
            ];
            let list = match &self.mono {
                Some(family) => theme.list_with_headline_fonts(options, items, |row_id| {
                    (row_id == "path").then(|| family.clone())
                }),
                None => theme.list(options, items),
            };
            View::new(
                Node::new(Role::Window, "").styled(Style::column().width(Length::Percent(1.))),
            )
            .children([list])
        }
    }

    let mono = FontFamily::Named("TestMono".into());
    let mut default_rt = Runtime::new(ListApp { mono: None }).unwrap();
    let mut mono_rt = Runtime::new(ListApp {
        mono: Some(mono.clone()),
    })
    .unwrap();

    // Narrow enough that TestMono (14px/char * 35 = 490px) wraps more lines than Default (8px/char * 35 = 280px).
    default_rt.render(320., 400., &mut FamilyMetrics).unwrap();
    mono_rt.render(320., 400., &mut FamilyMetrics).unwrap();

    assert_eq!(node(&mono_rt, "path-headline").style().font_family, mono);
    assert_eq!(
        node(&mono_rt, "path-overline").style().font_family,
        FontFamily::Default
    );
    assert_eq!(
        node(&mono_rt, "path-supporting").style().font_family,
        FontFamily::Default
    );
    assert_eq!(
        node(&mono_rt, "path-trailing").style().font_family,
        FontFamily::Default
    );
    assert_eq!(
        node(&mono_rt, "plain-headline").style().font_family,
        FontFamily::Default
    );

    // Wider TestMono headline wraps onto more lines, producing a taller headline and row.
    assert!(
        bounds(&mono_rt, "path-headline").height > bounds(&default_rt, "path-headline").height,
        "mono headline should measure wider and wrap taller"
    );
    assert!(bounds(&mono_rt, "path").height > bounds(&default_rt, "path").height);
}

#[test]
fn basic_dialog_supporting_font_applies_only_to_supporting_text() {
    #[derive(Clone)]
    enum Msg {
        Confirm,
        Cancel,
        Dismiss,
    }

    struct DialogApp {
        font: Option<FontFamily>,
    }

    impl Application for DialogApp {
        type Message = Msg;
        fn update(&mut self, _: Msg) {}
        fn view(&self) -> View<Msg> {
            let theme = Theme::light();
            let options = BasicDialogOptions {
                id: "dlg",
                label: "Delete file",
                heading: Some("Remove path?"),
                supporting: Some("/workspace/crates/surface-material/src/list.rs"),
                icon: None,
                window_size: (640., 480.),
                preferred_width: 320.,
                direction: LayoutDirection::LeftToRight,
                dismissal: ModalDismissal::default(),
                alert: false,
                initial_focus: None,
                restore_focus_to: None,
            };
            let content = BasicDialogContent {
                extra: Vec::new(),
                confirm: ("Delete", Msg::Confirm),
                cancel: Some(("Cancel", Msg::Cancel)),
                on_dismiss: Msg::Dismiss,
            };
            let dialog = match &self.font {
                Some(family) => theme
                    .basic_dialog_with_supporting_font(options, content, family)
                    .unwrap(),
                None => theme.basic_dialog(options, content).unwrap(),
            };
            View::new(Node::new(Role::Window, "").styled(Style::column())).children([dialog])
        }
    }

    let mono = FontFamily::Named("TestMono".into());
    let mut default_rt = Runtime::new(DialogApp { font: None }).unwrap();
    let mut mono_rt = Runtime::new(DialogApp {
        font: Some(mono.clone()),
    })
    .unwrap();

    let default_dl = default_rt.render(640., 480., &mut FamilyMetrics).unwrap();
    let mono_dl = mono_rt.render(640., 480., &mut FamilyMetrics).unwrap();

    assert_eq!(node(&mono_rt, "dlg-supporting").style().font_family, mono);
    assert_eq!(
        node(&mono_rt, "dlg-heading").style().font_family,
        FontFamily::Default
    );
    // Supporting text wraps taller with TestMono.
    assert!(
        bounds(&mono_rt, "dlg-supporting").height > bounds(&default_rt, "dlg-supporting").height
    );
    // Confirm and Cancel buttons keep FontFamily::Default.
    for action in ["Delete", "Cancel"] {
        let ops = styled_text_ops(&mono_dl, action);
        assert!(!ops.is_empty());
        assert!(ops.iter().all(|(_, s)| s.family == FontFamily::Default));
    }
    // Default option matches legacy paint.
    assert_eq!(default_dl.ops.len(), mono_dl.ops.len());
}

#[test]
fn text_field_value_font_covers_outlined_filled_disabled_placeholder_submit_key_and_caret() {
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Msg {
        Input(String),
        Submit,
        KeyUp,
    }

    struct FieldApp {
        appearance: TextFieldAppearance,
        value: String,
        editability: TextFieldEditability,
        font: FontFamily,
        keyed: bool,
        caret_end: bool,
        submitted: usize,
        key_ups: usize,
    }

    impl Application for FieldApp {
        type Message = Msg;
        fn update(&mut self, msg: Msg) {
            match msg {
                Msg::Input(v) => self.value = v,
                Msg::Submit => self.submitted += 1,
                Msg::KeyUp => {
                    self.key_ups += 1;
                    self.value = "src/目錄/main.rs".into();
                }
            }
        }
        fn view(&self) -> View<Msg> {
            let theme = Theme::light();
            let mut opts = OutlinedTextFieldOptions::new("path", "File path", &self.value);
            opts.placeholder = Some("Enter file path");
            opts.supporting_text = Some("Relative to workspace root");
            opts.editability = self.editability;
            let field = if self.keyed {
                let mut builder = theme
                    .text_fields_for(DisplayContrast::Normal)
                    .with_value_font(&self.font);
                if self.caret_end {
                    builder = builder.caret_at_end_on_value_change();
                }
                let keyed = builder.with_key_handler(|press: &KeyPress| {
                    (press.key == Key::Tab && press.modifiers.is_empty()).then_some(Msg::KeyUp)
                });
                match self.appearance {
                    TextFieldAppearance::Outlined => keyed
                        .outlined_with_submit(opts, Msg::Input, || Some(Msg::Submit))
                        .unwrap(),
                    TextFieldAppearance::Filled => keyed
                        .filled_with_submit(opts, Msg::Input, || Some(Msg::Submit))
                        .unwrap(),
                }
            } else {
                match self.appearance {
                    TextFieldAppearance::Outlined => theme
                        .outlined_text_field_with_submit_and_font(
                            opts,
                            &self.font,
                            Msg::Input,
                            || Some(Msg::Submit),
                        )
                        .unwrap(),
                    TextFieldAppearance::Filled => theme
                        .filled_text_field_with_submit_and_font(
                            opts,
                            &self.font,
                            Msg::Input,
                            || Some(Msg::Submit),
                        )
                        .unwrap(),
                }
            };
            View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(320.))))
                .children([field])
        }
    }

    let mono = FontFamily::Named("TestMono".into());
    for appearance in [TextFieldAppearance::Outlined, TextFieldAppearance::Filled] {
        // 1. Empty focused field: placeholder keeps FontFamily::Default, label & supporting keep Default.
        let mut empty_rt = Runtime::new(FieldApp {
            appearance,
            value: String::new(),
            editability: TextFieldEditability::Editable,
            font: mono.clone(),
            keyed: false,
            caret_end: false,
            submitted: 0,
            key_ups: 0,
        })
        .unwrap();
        empty_rt.render(320., 200., &mut FamilyMetrics).unwrap();
        empty_rt
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        let empty_dl = empty_rt.render(320., 200., &mut FamilyMetrics).unwrap();
        let hint_ops = styled_text_ops(&empty_dl, "Enter file path");
        assert!(
            !hint_ops.is_empty(),
            "placeholder should paint when empty & focused"
        );
        assert_eq!(hint_ops[0].1.family, FontFamily::Default);
        assert_eq!(
            node(&empty_rt, "path-inline-label").style().font_family,
            FontFamily::Default
        );
        assert_eq!(
            node(&empty_rt, "path-floating-label").style().font_family,
            FontFamily::Default
        );
        assert_eq!(
            node(&empty_rt, "path-description").style().font_family,
            FontFamily::Default
        );

        // 2. Keyed + caret-at-end + submit + CJK mixed value: caret & click & IME agree with TestMono widths.
        let mut keyed_rt = Runtime::new(FieldApp {
            appearance,
            value: "ab".into(),
            editability: TextFieldEditability::Editable,
            font: mono.clone(),
            keyed: true,
            caret_end: true,
            submitted: 0,
            key_ups: 0,
        })
        .unwrap();
        keyed_rt.render(320., 200., &mut FamilyMetrics).unwrap();
        keyed_rt
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        keyed_rt.render(320., 200., &mut FamilyMetrics).unwrap();

        // Trigger #394 key handler (Tab sets "src/目錄/main.rs" and places caret at end).
        let tab = KeyStroke::new(Some(Key::Tab), Modifiers::default());
        keyed_rt.key_stroke(&tab, || None).unwrap();
        let dl = keyed_rt.render(320., 200., &mut FamilyMetrics).unwrap();
        assert_eq!(keyed_rt.app().key_ups, 1);
        assert_eq!(keyed_rt.app().value, "src/目錄/main.rs");
        let val_ops = styled_text_ops(&dl, "src/目錄/main.rs");
        assert!(!val_ops.is_empty());
        assert_eq!(val_ops[0].1.family, mono);

        // Caret / IME area is at the end of "src/目錄/main.rs" using TestMono (14px ASCII, 16px CJK).
        let ime = keyed_rt
            .input_snapshot()
            .expect("input snapshot")
            .caret
            .expect("ime_area when focused");
        let text_rect = val_ops[0].0;
        let expected_end_x = text_rect.x + 12. * 14. + 2. * 16.;
        assert!(
            (ime.x - expected_end_x).abs() <= 2.0,
            "caret/IME x ({}) should match TestMono+CJK end ({expected_end_x})",
            ime.x
        );

        // Mouse click after "src/" (4 * 14 = 56 px) places caret at byte 4, and typing inserts there.
        let click_x = text_rect.x + 4. * 14.;
        let click_y = text_rect.y + text_rect.height / 2.;
        keyed_rt
            .dispatch(Event::PointerDown {
                x: click_x,
                y: click_y,
            })
            .unwrap();
        keyed_rt
            .dispatch(Event::PointerUp {
                x: click_x,
                y: click_y,
            })
            .unwrap();
        keyed_rt.dispatch(Event::Text("X".into())).unwrap();
        keyed_rt.render(320., 200., &mut FamilyMetrics).unwrap();
        assert_eq!(keyed_rt.app().value, "src/X目錄/main.rs");

        // Plain Enter still invokes on_submit!
        let enter = KeyStroke::new(Some(Key::Enter), Modifiers::default());
        keyed_rt.key_stroke(&enter, || None).unwrap();
        assert_eq!(keyed_rt.app().submitted, 1);

        // 3. Disabled field shows value in TestMono, disabled placeholder in Default.
        let mut disabled_val = Runtime::new(FieldApp {
            appearance,
            value: "Cargo.toml".into(),
            editability: TextFieldEditability::Disabled,
            font: mono.clone(),
            keyed: false,
            caret_end: false,
            submitted: 0,
            key_ups: 0,
        })
        .unwrap();
        disabled_val.render(320., 200., &mut FamilyMetrics).unwrap();
        assert_eq!(
            node(&disabled_val, "path-disabled-value")
                .style()
                .font_family,
            mono
        );

        let mut disabled_hint = Runtime::new(FieldApp {
            appearance,
            value: String::new(),
            editability: TextFieldEditability::Disabled,
            font: mono.clone(),
            keyed: false,
            caret_end: false,
            submitted: 0,
            key_ups: 0,
        })
        .unwrap();
        disabled_hint
            .render(320., 200., &mut FamilyMetrics)
            .unwrap();
        if let Some(hint_id) = disabled_hint.dom().by_id("path-disabled-placeholder") {
            assert_eq!(
                disabled_hint
                    .dom()
                    .get(hint_id)
                    .unwrap()
                    .style()
                    .font_family,
                FontFamily::Default
            );
        }
    }
}

#[test]
fn unregistered_font_family_behaves_like_plain_node() {
    #[derive(Clone)]
    struct Msg;

    struct UnregisteredApp;
    impl Application for UnregisteredApp {
        type Message = Msg;
        fn update(&mut self, _: Msg) {}
        fn view(&self) -> View<Msg> {
            let missing = FontFamily::Named("NoSuchFont-Unregistered-999".into());
            let theme = Theme::light();
            let plain = View::new(
                Node::new(Role::Text, "plain")
                    .id("plain-node")
                    .text("abc")
                    .styled(
                        Style::default()
                            .with_text_style(surface_material::typography::BODY_LARGE)
                            .font_family(missing.clone()),
                    ),
            );
            let opts = OutlinedTextFieldOptions::new("field", "Path", "abc");
            let field = theme
                .outlined_text_field_with_submit_and_font(opts, &missing, |_| Msg, || None)
                .unwrap();
            View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(300.))))
                .children([plain, field])
        }
    }

    let mut rt = Runtime::new(UnregisteredApp).unwrap();
    let dl = rt.render(300., 200., &mut FamilyMetrics).unwrap();
    let missing = FontFamily::Named("NoSuchFont-Unregistered-999".into());
    assert_eq!(node(&rt, "plain-node").style().font_family, missing);
    assert_eq!(node(&rt, "field").style().font_family, missing);
    // Both measure with the fallback advance (8px/char) and paint cleanly without error.
    let ops = styled_text_ops(&dl, "abc");
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].1.family, missing);
    assert_eq!(ops[1].1.family, missing);
}

#[test]
fn default_font_family_matches_existing_text_field_exactly() {
    #[derive(Clone)]
    struct Msg;
    struct CompareApp {
        with_default_font: bool,
    }
    impl Application for CompareApp {
        type Message = Msg;
        fn update(&mut self, _: Msg) {}
        fn view(&self) -> View<Msg> {
            let theme = Theme::light();
            let opts = OutlinedTextFieldOptions::new("f", "Label", "hello");
            let field = if self.with_default_font {
                theme
                    .outlined_text_field_with_submit_and_font(
                        opts,
                        &FontFamily::Default,
                        |_| Msg,
                        || None,
                    )
                    .unwrap()
            } else {
                theme
                    .outlined_text_field_with_submit(opts, |_| Msg, || None)
                    .unwrap()
            };
            View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Px(300.))))
                .children([field])
        }
    }

    let mut a = Runtime::new(CompareApp {
        with_default_font: false,
    })
    .unwrap();
    let mut b = Runtime::new(CompareApp {
        with_default_font: true,
    })
    .unwrap();
    let dl_a = a.render(300., 200., &mut FamilyMetrics).unwrap();
    let dl_b = b.render(300., 200., &mut FamilyMetrics).unwrap();
    assert_eq!(a.dom().len(), b.dom().len());
    assert_eq!(dl_a.ops.len(), dl_b.ops.len());
}
