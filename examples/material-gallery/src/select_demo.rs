use surface_app::{AnimationFrame, AnimationUpdate, View};
use surface_material::{
    Density, SelectAppearance, SelectMeasurement, SelectOption, SelectOptions, Theme,
};

use crate::Message;

const SELECT_ID: &str = "select-demo-field";

#[derive(Clone)]
pub enum SelectDemoEvent {
    Toggle,
    Pick(String),
    Dismiss,
    ToggleAppearance,
    SetDensity(Density),
}

pub(crate) struct SelectDemo {
    open: bool,
    selected: Option<String>,
    appearance: SelectAppearance,
    density: Density,
    measurement: SelectMeasurement,
}

impl Default for SelectDemo {
    fn default() -> Self {
        Self {
            open: false,
            selected: Some("compact".to_owned()),
            appearance: SelectAppearance::Outlined,
            density: Density::Standard,
            measurement: SelectMeasurement::new(),
        }
    }
}

impl SelectDemo {
    pub(crate) fn update(&mut self, event: SelectDemoEvent) {
        match event {
            SelectDemoEvent::Toggle => self.open = !self.open,
            SelectDemoEvent::Pick(id) => {
                self.selected = Some(id);
                self.open = false;
            }
            SelectDemoEvent::Dismiss => self.open = false,
            SelectDemoEvent::ToggleAppearance => {
                self.appearance = match self.appearance {
                    SelectAppearance::Outlined => SelectAppearance::Filled,
                    SelectAppearance::Filled => SelectAppearance::Outlined,
                };
            }
            SelectDemoEvent::SetDensity(density) => self.density = density,
        }
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        self.measurement.advance(SELECT_ID, frame)
    }

    pub(crate) fn card(&self, t: &Theme) -> View<Message> {
        let options = SelectOptions::new(SELECT_ID, "Density preset")
            .with_placeholder("Choose density")
            .with_supporting_text("Arrow keys, Home/End, and Escape restore focus.")
            .with_selected(self.selected.as_deref())
            .with_open(self.open)
            .with_appearance(self.appearance)
            .with_density(self.density);
        let items = [
            SelectOption::new("standard", "Standard (0)"),
            SelectOption::new("comfortable", "Comfortable (-1)"),
            SelectOption::new("compact", "Compact (-2)"),
            SelectOption::new("dense", "Dense (-3)"),
        ];
        t.card(
            "select-demo-card",
            [
                t.heading("select-demo-heading", "Select (展開式下拉選單)"),
                t.row([
                    t.tonal_button(
                        "select-appearance-toggle",
                        match self.appearance {
                            SelectAppearance::Outlined => "Outlined",
                            SelectAppearance::Filled => "Filled",
                        },
                        Message::SelectDemo(SelectDemoEvent::ToggleAppearance),
                    ),
                    t.tonal_button(
                        "select-density-std",
                        "0",
                        Message::SelectDemo(SelectDemoEvent::SetDensity(Density::Standard)),
                    ),
                    t.tonal_button(
                        "select-density-compact",
                        "-2",
                        Message::SelectDemo(SelectDemoEvent::SetDensity(Density::Compact)),
                    ),
                ]),
                t.select(
                    options,
                    items,
                    Message::SelectDemo(SelectDemoEvent::Toggle),
                    |id| Message::SelectDemo(SelectDemoEvent::Pick(id.to_owned())),
                    Message::SelectDemo(SelectDemoEvent::Dismiss),
                    &self.measurement,
                ),
            ],
        )
    }
}
