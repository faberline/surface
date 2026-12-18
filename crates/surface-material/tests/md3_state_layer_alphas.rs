//! Issue #447. Every Material builder that paints a state layer sets the MD3
//! alphas itself. It must not fall back to the `surface` crate default
//! (hover 20, focus 0, pressed 31), which is not an MD3 value.
//!
//! MD3 source: Compose Material 3 `StateTokens`/`StateLayer` tokens in
//! androidx-main (`androidx/compose/material3/material3/src/commonMain/kotlin/
//! androidx/compose/material3/tokens/`): hover 0.08, focus 0.10, pressed 0.10.
//! material-web uses the same opacities (`--md-*-hover-state-layer-opacity`
//! 0.08, `-focus-` 0.10, `-pressed-` 0.10). 0.08 * 255 = 20.4 -> 20,
//! 0.10 * 255 = 25.5 -> 26.

use surface::{Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{Application, Runtime, View};
use surface_material::{
    scroll_field_layout, shape::LayoutDirection, ChoiceState, CivilDate, DateBounds,
    DateInputFormat, DateInputOrder, DateInputSeparator, DatePickerConstraints, DatePickerLabels,
    DatePickerLayout, DatePickerLocale, DatePickerMode, DatePickerOptions, DatePickerSession,
    DockedDatePickerEvent, DockedDatePickerLabels, DockedDatePickerOptions, DockedDatePickerState,
    ScrollFieldOptions, ScrollFieldRange, ScrollFieldSize, ScrollFieldState, Theme, Weekday,
};

const MD3: [u8; 3] = [20, 26, 26];

type Build = Box<dyn Fn(&Theme) -> View<()>>;
struct App(Build);
impl Application for App {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn view(&self) -> View<()> {
        self.0(&Theme::light())
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}

/// Return the names of nodes that paint a state layer without MD3 alphas.
fn offenders(runtime: &Runtime<App>) -> Vec<String> {
    runtime
        .dom()
        .iter()
        .filter(|(_, n)| n.style().state_layer.3 > 0 && !n.uses_parent_state_layer())
        .filter(|(_, n)| n.explicit_state_layer_alphas() != Some(MD3))
        .map(|(_, n)| format!("{:?} {:?}", n.role(), n.name()))
        .collect()
}

fn show(build: Build) -> Runtime<App> {
    let mut runtime = Runtime::new(App(build)).unwrap();
    runtime.render(640., 800., &mut Metrics).unwrap();
    runtime
}

fn assert_clean(runtime: &Runtime<App>, what: &str) {
    let bad = offenders(runtime);
    assert!(bad.is_empty(), "{what}: default alphas on {bad:?}");
}

#[test]
fn md3_alpha_constants_match_the_cited_tokens() {
    use surface_material_tokens::components::state::*;
    assert_eq!([HOVER_ALPHA, FOCUS_ALPHA, PRESSED_ALPHA], MD3);
    assert_eq!(
        [HOVER_OPACITY, FOCUS_OPACITY, PRESSED_OPACITY],
        [0.08, 0.10, 0.10]
    );
    for (alpha, opacity) in [(20u8, 0.08f32), (26, 0.10)] {
        assert_eq!((opacity * 255.).round() as u8, alpha);
    }
}

#[test]
fn older_builders_set_md3_alphas() {
    let runtime = show(Box::new(|t| {
        let state = ChoiceState {
            selected: false,
            disabled: false,
        };
        t.page([
            t.menu_item("menu", "Item", false, ()),
            t.tab("tab", "Tab", state, ()),
            t.search_bar("search", "Search", "q", "S", |_| (), ()),
            t.navigation_drawer_item("drawer", "Inbox", "I", state, ()),
            t.navigation_rail_item("rail", "Inbox", "I", state, ()),
        ])
    }));
    assert_clean(&runtime, "older builders");
}

fn date(y: u16, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}
fn constraints() -> DatePickerConstraints<'static> {
    DatePickerConstraints {
        bounds: DateBounds::new(date(2024, 1, 1), date(2030, 12, 31)).unwrap(),
        allowed_date: None,
    }
}
fn locale() -> DatePickerLocale<'static> {
    DatePickerLocale {
        direction: LayoutDirection::LeftToRight,
        first_weekday: Weekday::Sunday,
        input_format: DateInputFormat {
            order: DateInputOrder::YearMonthDay,
            separator: DateInputSeparator::Slash,
        },
        format_hint: "YYYY/MM/DD",
        weekday_short: ["一", "二", "三", "四", "五", "六", "日"],
        weekday_full: ["一", "二", "三", "四", "五", "六", "日"],
        month_title: &|m| format!("{}/{}", m.year(), m.month()),
        date_headline: &|v| v.to_string(),
        date_name: &|v| v.to_string(),
        error_text: &|e| format!("{e:?}"),
    }
}

#[test]
fn date_picker_sets_md3_alphas() {
    let runtime =
        show(Box::new(|t| {
            let locale = locale();
            let session = DatePickerSession::new(
                Some(date(2024, 2, 28)),
                date(2024, 2, 29),
                constraints(),
                &locale,
                DatePickerMode::Calendar,
            );
            let labels = DatePickerLabels {
                title: "t",
                input_name: "i",
                previous_month: "p",
                next_month: "n",
                choose_year: "y",
                edit_mode: "e",
                calendar_mode: "c",
                confirm: "ok",
                cancel: "no",
                save: "s",
                close: "x",
            };
            let options = DatePickerOptions {
                id: "picker",
                today: date(2024, 2, 29),
                constraints: constraints(),
                locale: &locale,
                labels: &labels,
                layout: DatePickerLayout::Adaptive,
                viewport: Rect::new(0., 0., 640., 800.),
                restore_focus_to: None,
            };
            View::new(Node::new(Role::Window, "w").styled(Style::column()))
                .children([t.date_picker(options, &session, |_| ())])
        }));
    assert_clean(&runtime, "date picker");
}

#[test]
fn docked_date_picker_sets_md3_alphas() {
    let mut runtime = show(Box::new(|t| {
        let locale = locale();
        let state = DockedDatePickerState::new(
            Some(date(2024, 2, 28)),
            date(2024, 2, 29),
            constraints(),
            &locale,
        );
        let labels = DockedDatePickerLabels {
            input_name: "d",
            calendar: "c",
            previous_month: "p",
            next_month: "n",
            choose_month: "m",
            choose_year: "y",
            month_name: &|m| m.month().to_string(),
        };
        let options = DockedDatePickerOptions {
            id: "docked",
            today: date(2024, 2, 29),
            viewport: Rect::new(0., 0., 640., 800.),
            anchor: None,
            constraints: constraints(),
            locale: &locale,
            labels: &labels,
            restore_focus_to: None,
        };
        let _: Option<DockedDatePickerEvent> = None;
        View::new(Node::new(Role::Window, "w").styled(Style::column().height(Length::Px(800.))))
            .children([t.docked_date_picker(options, &state, |_| ())])
    }));
    runtime.activate("docked-calendar-trigger").unwrap();
    runtime.render(640., 800., &mut Metrics).unwrap();
    assert_clean(&runtime, "docked date picker");
}

#[test]
fn scroll_field_sets_md3_alphas() {
    let runtime =
        show(Box::new(|t| {
            let state = ScrollFieldState::new(ScrollFieldRange::new(0, 9, 1).unwrap(), 3).unwrap();
            let options = ScrollFieldOptions {
                id: "q",
                label: "數量",
                size: ScrollFieldSize::Medium,
                height: 120.,
                available_width: 640.,
                available_height: 800.,
                text_scale: 1.,
                direction: LayoutDirection::LeftToRight,
                disabled: false,
                hint: None,
                use_input: "輸入",
                use_scroll: "捲動",
                error_text: &|e| format!("{e:?}"),
                value_text: &|v| v.to_string(),
            };
            let _ = scroll_field_layout(options, &state);
            View::new(Node::new(Role::Window, "w").styled(Style::column()))
                .children([t.scroll_field(options, &state, |_| ())])
        }));
    assert_clean(&runtime, "scroll field");
}
