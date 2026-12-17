//! One activation per held key on Material components (issue #448).

use surface::{Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Key, KeyPress, Modifiers, Runtime, View};
use surface_material::{
    shape::LayoutDirection, CardAction, CardContent, CardInteraction, CardKind, CarouselItem,
    CarouselKind, CarouselLayout, CarouselOptions, CarouselOrientation, CarouselState, CheckValue,
    ChipKind, ChoiceState, ExpressiveFabAppearance, ExpressiveFabContent, ExpressiveFabElevation,
    ExpressiveFabMotion, ExpressiveFabOptions, ExpressiveFabSize, ExtendedFabAppearance,
    ExtendedFabContent, ExtendedFabMotion, ExtendedFabOptions, ExtendedFabSize, FabColor, FabSize,
    MaterialCardOptions, SegmentPosition, SplitButtonAppearance, SplitButtonContent,
    SplitButtonLeading, SplitButtonMotion, SplitButtonOptions, SplitButtonSize, Theme, VectorIcon,
};

type Build = fn(&Theme) -> View<()>;

struct App {
    build: Build,
    presses: usize,
}

impl Application for App {
    type Message = ();

    fn update(&mut self, _: ()) {
        self.presses += 1;
    }

    fn view(&self) -> View<()> {
        View::new(Node::new(Role::Window, "Test").styled(Style::column()))
            .children([(self.build)(&Theme::light())])
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.5)
    }
}

const PLAIN: ChoiceState = ChoiceState {
    selected: false,
    disabled: false,
};

fn icon() -> VectorIcon {
    VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap()
}

/// Every Material builder that did not have its own repeat test, with the ID
/// of the control to hold. `every_press_site_suppresses_repeats` covers the
/// sources of all builders.
fn components() -> Vec<(&'static str, &'static str, Build)> {
    vec![
        ("button", "c", |t| {
            t.button_with("c", "Go", surface_material::ButtonKind::Filled, false, ())
        }),
        ("fab", "c", |t| {
            t.fab(
                "c",
                "Add",
                "+",
                FabSize::Regular,
                FabColor::Primary,
                false,
                (),
            )
        }),
        ("expressive_fab", "c", |t| {
            t.expressive_fab(
                ExpressiveFabOptions {
                    id: "c",
                    name: "Add",
                    size: ExpressiveFabSize::Regular,
                    appearance: ExpressiveFabAppearance::Primary,
                    elevation: ExpressiveFabElevation::Standard,
                    visible: true,
                    disabled: false,
                    restore_focus_to: None,
                },
                ExpressiveFabContent {
                    icon: icon(),
                    on_press: (),
                },
                &ExpressiveFabMotion::default(),
            )
        }),
        ("extended_fab", "c", |t| {
            t.extended_fab(
                ExtendedFabOptions {
                    id: "c",
                    label: "Add",
                    name: None,
                    size: ExtendedFabSize::Small,
                    appearance: ExtendedFabAppearance::Primary,
                    elevation: ExpressiveFabElevation::Standard,
                    direction: LayoutDirection::LeftToRight,
                    available_width: 400.,
                    visible: true,
                    disabled: false,
                    restore_focus_to: None,
                },
                ExtendedFabContent {
                    icon: Some(icon()),
                    on_press: (),
                },
                &ExtendedFabMotion::default(),
            )
        }),
        ("snackbar action", "c-action", |t| {
            t.snackbar("c", "Saved", Some(("Undo", ())), None)
        }),
        ("snackbar close", "c-dismiss", |t| {
            t.snackbar("c", "Saved", None, Some(("Close", ())))
        }),
        ("action_card", "c", |t| {
            t.action_card(
                "c",
                "Open",
                CardKind::Filled,
                false,
                (),
                [t.text("t", "Open")],
            )
        }),
        ("material_action_card", "c", |t| {
            t.material_action_card(
                MaterialCardOptions {
                    id: "c",
                    name: "Open",
                    kind: CardKind::Filled,
                    direction: LayoutDirection::LeftToRight,
                    disabled: false,
                    interaction: CardInteraction::Rest,
                    restore_focus_to: None,
                },
                CardContent {
                    title: Some("Open"),
                    subtitle: None,
                    supporting: None,
                    media: None,
                    body: None,
                },
                CardAction::Press(()),
            )
        }),
        ("split_button primary", "c-leading", split_button),
        ("split_button trailing", "c-trailing", split_button),
        ("checkbox", "c", |t| {
            t.checkbox_with("c", "Check", CheckValue::Unchecked, false, ())
        }),
        ("radio", "c", |t| t.radio("c", "Radio", PLAIN, ())),
        ("switch", "c", |t| t.switch("c", "Switch", PLAIN, ())),
        ("segment", "c", |t| {
            t.segment("c", "Day", SegmentPosition::Only, PLAIN, ())
        }),
        ("tab", "c", |t| t.tab("c", "Tab", PLAIN, ())),
        ("chip", "c", |t| {
            t.chip("c", "Chip", ChipKind::Assist, PLAIN, (), None)
        }),
        ("navigation_bar_item", "c", |t| {
            t.navigation_bar_item("c", "Home", "H", PLAIN, ())
        }),
        ("navigation_rail_item", "c", |t| {
            t.navigation_rail_item("c", "Home", "H", PLAIN, ())
        }),
        ("navigation_drawer_item", "c", |t| {
            t.navigation_drawer_item("c", "Home", "H", PLAIN, ())
        }),
        ("menu_item", "c", |t| t.menu_item("c", "Copy", false, ())),
        ("menu_item_with", "c", |t| {
            t.menu_item_with("c", "Copy", None, None, PLAIN, ())
        }),
        ("carousel item", "item-0", carousel),
    ]
}

fn split_button(theme: &Theme) -> View<()> {
    theme.split_button(
        SplitButtonOptions {
            id: "c",
            size: SplitButtonSize::Medium,
            appearance: SplitButtonAppearance::Filled,
            direction: LayoutDirection::LeftToRight,
            available_width: 400.,
            open: false,
            leading_disabled: false,
            trailing_disabled: false,
            restore_focus_to: None,
        },
        SplitButtonContent {
            leading: SplitButtonLeading::Text("Export"),
            trailing_label: "Options",
            on_primary: (),
            on_toggle: (),
            menu: None,
        },
        &SplitButtonMotion::default(),
    )
}

fn carousel(theme: &Theme) -> View<()> {
    let options = CarouselOptions {
        id: "carousel",
        name: "Projects",
        kind: CarouselKind::MultiBrowse,
        orientation: CarouselOrientation::Horizontal,
        direction: LayoutDirection::LeftToRight,
        viewport: (320., 184.),
        preferred_item_extent: 176.,
        reduced_motion: false,
    };
    let layout = CarouselLayout::new(options, &[1.; 3]);
    let items = (0..3)
        .map(|index| CarouselItem {
            id: format!("item-{index}"),
            label: format!("Item {index}"),
            aspect_ratio: 1.,
            content: View::new(Node::new(Role::Group, "")),
            on_activate: (),
            disabled: false,
        })
        .collect();
    theme.carousel(options, &layout, &CarouselState::default(), items, |_| ())
}

/// Hold `key` as a host does: one press, three repeats, one release.
fn hold(runtime: &mut Runtime<App>, key: Key) {
    let press = KeyPress::new(key.clone(), Modifiers::default());
    for repeat in [false, true, true, true] {
        if !runtime.key(&press.clone().with_repeat(repeat)).unwrap() {
            runtime.dispatch(Event::Activate).unwrap();
        }
    }
    runtime.key_released(&key);
}

#[test]
fn a_held_key_activates_every_component_once() {
    let mut failures = Vec::new();
    for (name, id, build) in components() {
        for key in [Key::Enter, Key::Space] {
            let mut runtime = Runtime::new(App { build, presses: 0 }).unwrap();
            runtime.render(400., 600., &mut Metrics).unwrap();
            // Focuses the control and presses it once.
            runtime.activate(id).unwrap();
            let before = runtime.app().presses;
            hold(&mut runtime, key.clone());
            let presses = runtime.app().presses - before;
            if presses != 1 {
                failures.push(format!("{name}: {key:?} activated {presses} times"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A new Material builder cannot forget the repeat guard.
#[test]
fn every_press_site_suppresses_repeats() {
    fn visit(dir: &std::path::Path, missing: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(&path, missing);
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            let code = source.split("#[cfg(test)]").next().unwrap();
            let lines: Vec<&str> = code.lines().collect();
            for (index, line) in lines.iter().enumerate() {
                if line.trim_start().starts_with("//")
                    || !(line.contains(".on_press(") || line.contains(".on_press_then_focus("))
                {
                    continue;
                }
                let near = &lines[index.saturating_sub(3)..lines.len().min(index + 9)];
                if !near
                    .iter()
                    .any(|line| line.contains("suppress_repeated_activation()"))
                {
                    missing.push(format!("{}:{}", path.display(), index + 1));
                }
            }
        }
    }
    let mut missing = Vec::new();
    visit(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut missing,
    );
    missing.sort();
    assert!(missing.is_empty(), "{missing:#?}");
}
