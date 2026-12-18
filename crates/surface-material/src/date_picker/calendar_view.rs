use std::rc::Rc;

use surface::{Align, Color, GridRole, Insets, Length, Node, Role, Style};
use surface_app::{CursorStyle, EditKey, FocusNavigation, Roving, SystemContrastColors, View};

use crate::{
    fab::needs_edge,
    shape::{self, LayoutDirection},
    typography,
    vector_icon::VectorIconSize,
    CivilDate, CivilDateRange, DatePickerConstraints, DatePickerEvent, DatePickerLocale,
    DatePickerMode, DatePickerSession, DatePickerStep, DateRangeConstraints, DateRangeEvent,
    DateRangePickerState, DateRangePosition, DateRangeValidation, StepDirection, Theme, YearMonth,
};

use super::{
    button, centered, disabled_ink, text, DatePickerSwipeInput, Glyph, Picker, SwipeBinding, TARGET,
};

mod range_band;

const WEEK_LENGTH: usize = 7;
pub(crate) const GRID_WIDTH: f32 = TARGET * WEEK_LENGTH as f32;
const DAY_DIAMETER: f32 = 40.;
pub(crate) const YEAR_PAGE: u16 = 72;
const YEAR_PILL_WIDTH: f32 = 72.;
const YEAR_PILL_HEIGHT: f32 = 36.;

#[derive(Clone, Copy)]
struct YearPage {
    first: u16,
    last: u16,
    min: u16,
    max: u16,
    columns: usize,
}

impl<M: Clone + 'static> Picker<'_, '_, M> {
    pub(super) fn active_day(&self) -> Option<CivilDate> {
        self.grid().active_day()
    }

    fn grid(&self) -> CalendarGrid<'_, '_, M> {
        CalendarGrid {
            theme: self.theme,
            colors: self.colors,
            id: self.options.id,
            today: self.options.today,
            constraints: self.options.constraints,
            locale: self.options.locale,
            session: self.session,
            emit: self.emit.clone(),
            width: self.width,
            adjacent_dates: false,
        }
    }

    pub(super) fn calendar(&self) -> View<M> {
        let title = (self.options.locale.month_title)(self.session.month());
        let grid = self.grid();
        let page = if let Some(swipe) = &self.swipe {
            grid.swipeable_view(&title, swipe)
        } else {
            grid.view(&title)
        };
        View::new(Node::new(Role::Group, "").styled(Style::column()))
            .children([self.month_controls(&title, false), page])
    }
}

pub(crate) struct CalendarGrid<'a, 'b, M> {
    pub(crate) theme: &'a Theme,
    pub(crate) colors: Option<SystemContrastColors>,
    pub(crate) id: &'a str,
    pub(crate) today: CivilDate,
    pub(crate) constraints: DatePickerConstraints<'b>,
    pub(crate) locale: &'a DatePickerLocale<'b>,
    pub(crate) session: &'a DatePickerSession,
    pub(crate) emit: Rc<dyn Fn(DatePickerEvent) -> M>,
    pub(crate) width: f32,
    pub(crate) adjacent_dates: bool,
}

impl<M: Clone + 'static> CalendarGrid<'_, '_, M> {
    fn id(&self, part: &str) -> String {
        format!("{}-{part}", self.id)
    }

    fn rtl(&self) -> bool {
        self.locale.direction == LayoutDirection::RightToLeft
    }

    pub(crate) fn active_day(&self) -> Option<CivilDate> {
        let allowed = |date: &CivilDate| self.constraints.allows(*date);
        self.session.active().filter(allowed).or_else(|| {
            self.session
                .month()
                .calendar_days(self.locale.first_weekday)
                .into_iter()
                .flatten()
                .find(allowed)
        })
    }

    pub(crate) fn view(&self, title: &str) -> View<M> {
        let wide = self.width >= GRID_WIDTH;
        let viewport = self.viewport(self.content(title, &[]), !wide);
        if wide {
            viewport
        } else {
            // Give vertical wheel input to the picker's body.
            viewport
                .on_horizontal_scroll(|_, _| None)
                .horizontal_touch_scroll()
        }
    }

    fn content(&self, title: &str, fallbacks: &[String]) -> View<M> {
        let month = self.session.month();
        let active = self.active_day();
        let grid = MonthGrid {
            theme: self.theme,
            colors: self.colors,
            id: self.id,
            locale: self.locale,
            month,
            adjacent_dates: self.adjacent_dates,
        };
        grid.view(grid.node(title), None, |date| {
            self.day(date, active == Some(date), fallbacks)
        })
        .roving(Roving::horizontal(false))
    }

    fn viewport(&self, content: View<M>, clipped: bool) -> View<M> {
        let wide = self.width >= GRID_WIDTH;
        let mut clip = Style::row().width(Length::Percent(1.)).justify(if wide {
            Align::Center
        } else {
            Align::Start
        });
        clip = clip.clip(clipped);
        if self.rtl() && !wide {
            clip.scroll_x = GRID_WIDTH - self.width;
        }
        View::new(
            Node::new(Role::Group, "")
                .id(self.id("grid-scroll"))
                .styled(clip),
        )
        .children([content])
        .accessibility_scroll_pages()
    }

    fn swipeable_view(&self, title: &str, swipe: &SwipeBinding<'_, M>) -> View<M> {
        let fallbacks: Vec<_> = [StepDirection::Backward, StepDirection::Forward]
            .into_iter()
            .filter_map(|direction| {
                let mut next = self.session.clone();
                next.apply(
                    DatePickerEvent::BrowseMonth(direction),
                    self.constraints,
                    self.locale,
                );
                next.active()
                    .filter(|_| next.month() != self.session.month())
            })
            .map(|date| self.id(&format!("day-{date}")))
            .collect();
        let plane = self.width.max(GRID_WIDTH);
        let style = Style::column()
            .width(Length::Px(plane))
            .align(Align::Center);
        let preview = swipe.state.preview();
        let current = View::new(
            Node::new(Role::Group, "")
                .id(self.id("swipe-current"))
                .styled(style.clone())
                .slide_horizontally(preview.map_or(0., |p| p.translation_x / plane)),
        )
        .children([self.content(title, &fallbacks)]);
        let neighbor = preview.map(|page| {
            let neighbor_style = style.clone().absolute(Insets {
                top: Length::Px(0.),
                left: Length::Px(0.),
                ..Insets::default()
            });
            View::new(
                Node::new(Role::Group, "")
                    .id(self.id("swipe-preview"))
                    .styled(neighbor_style)
                    .slide_horizontally((page.translation_x - page.pitch * page.sign) / plane),
            )
            .children([self.passive_month(page.month)])
            .without_interaction(None)
        });
        // Keep the viewport's scroll extent independent of the translated pages.
        let track = View::new(Node::new(Role::Group, "").styled(style))
            .children(std::iter::once(current).chain(neighbor));
        let viewport = self.viewport(track, true).on_horizontal_scroll(|_, _| None);
        if swipe.state.is_settling() {
            viewport
        } else {
            let emit = swipe.on_input.clone();
            let vertical = swipe.on_input.clone();
            viewport
                .on_horizontal_drag_with_bounds(
                    swipe.state.horizontal_session(),
                    move |drag, bounds| {
                        emit(DatePickerSwipeInput::Horizontal {
                            drag,
                            width: bounds.width,
                        })
                    },
                )
                .on_vertical_drag(swipe.state.vertical_session(), move |drag| {
                    vertical(DatePickerSwipeInput::Vertical(drag))
                })
        }
    }

    fn passive_month(&self, month: YearMonth) -> View<M> {
        let id = self.id("swipe-neighbor");
        let grid = MonthGrid {
            theme: self.theme,
            colors: self.colors,
            id: &id,
            locale: self.locale,
            month,
            adjacent_dates: false,
        };
        grid.view(grid.node(""), None, |date| {
            let enabled = self.constraints.allows(date);
            let state = DateFaceState {
                selected: enabled && self.session.draft() == Some(date),
                interior: false,
                today: self.today == date,
                colors: self.colors,
            };
            let key = format!("{id}-{date}");
            View::new(Node::new(Role::Group, "").styled(centered(TARGET, TARGET)))
                .children([day_paint(self.theme, &key, date, enabled, state)])
        })
    }

    fn day(&self, date: CivilDate, active: bool, fallbacks: &[String]) -> View<M> {
        let enabled = self.constraints.allows(date);
        let id = self.id(&format!("day-{date}"));
        let view = day_cell(
            self.theme,
            &id,
            (self.locale.date_name)(date),
            date,
            active,
            DateFaceState {
                selected: enabled && self.session.draft() == Some(date),
                interior: false,
                today: self.today == date,
                colors: self.colors,
            },
            enabled.then(|| (self.emit)(DatePickerEvent::Select(date))),
        );
        if enabled {
            let emit = self.emit.clone();
            let month_id = self.id("month");
            let mut targets = fallbacks.iter().chain(std::iter::once(&month_id));
            let first = targets.next().expect("month fallback is present");
            let view = view.restore_focus_on_removal(first);
            let view = targets.fold(view, |view, target| {
                view.restore_focus_in_subtree_on_removal(target)
            });
            view.on_focus_navigation_with_extend(day_navigation(
                self.id,
                id,
                self.rtl(),
                |step| {
                    self.session
                        .navigation_target_from(date, step, self.constraints, self.locale)
                },
                move |step| emit(DatePickerEvent::NavigateFrom(date, step)),
            ))
            .accessibility_scroll_into_view()
        } else {
            view
        }
    }
}

pub(crate) struct RangeMonth<'a, 'b> {
    pub(crate) theme: &'a Theme,
    pub(crate) colors: Option<SystemContrastColors>,
    pub(crate) id: &'a str,
    pub(crate) today: CivilDate,
    pub(crate) constraints: DateRangeConstraints<'b>,
    pub(crate) locale: &'a DatePickerLocale<'b>,
    pub(crate) state: &'a DateRangePickerState,
    pub(crate) validation: DateRangeValidation,
    pub(crate) month: YearMonth,
    pub(crate) active: Option<CivilDate>,
    pub(crate) day_name: &'a dyn Fn(CivilDate, DateRangePosition) -> String,
    pub(crate) focus_fallback: &'a str,
}

/// Render one month. The caller owns the feed, scrolling, and the single
/// active date across all mounted months.
pub(crate) fn range_month<M: 'static>(
    options: RangeMonth<'_, '_>,
    emit: Rc<dyn Fn(DateRangeEvent) -> M>,
) -> View<M> {
    let RangeMonth {
        theme,
        colors,
        id,
        today,
        constraints,
        locale,
        state,
        validation,
        month,
        active,
        day_name,
        focus_fallback,
    } = options;
    let month_id = format!("{id}-month-{:04}-{:02}", month.year(), month.month());
    let grid = MonthGrid {
        theme,
        colors,
        id: &month_id,
        locale,
        month,
        adjacent_dates: false,
    };
    let title = (locale.month_title)(month);
    let node = grid.node(&title).grid_multiselectable(true);
    grid.view(node, validation.candidate(), |date| {
        let enabled = constraints.dates.allows(date);
        let position = validation.position(date);
        let day_id = format!("{id}-day-{date}");
        let view = day_cell(
            theme,
            &day_id,
            day_name(date, position),
            date,
            active == Some(date),
            DateFaceState {
                selected: enabled
                    && matches!(
                        position,
                        DateRangePosition::Start
                            | DateRangePosition::End
                            | DateRangePosition::OnlyDay
                    ),
                interior: position == DateRangePosition::Interior,
                today: today == date,
                colors,
            },
            enabled.then(|| emit(DateRangeEvent::SelectDay(date))),
        );
        if enabled {
            let emit = emit.clone();
            view.on_focus_navigation_with_extend(day_navigation(
                id,
                day_id,
                locale.direction == LayoutDirection::RightToLeft,
                |step| state.navigation_target_from(date, step, constraints, locale),
                move |step| emit(DateRangeEvent::NavigateFrom(date, step)),
            ))
            .accessibility_scroll_into_view()
            .restore_focus_on_removal(focus_fallback)
        } else {
            view
        }
    })
}

struct MonthGrid<'a, 'b> {
    theme: &'a Theme,
    colors: Option<SystemContrastColors>,
    id: &'a str,
    locale: &'a DatePickerLocale<'b>,
    month: YearMonth,
    adjacent_dates: bool,
}

impl MonthGrid<'_, '_> {
    fn id(&self, part: &str) -> String {
        format!("{}-{part}", self.id)
    }

    fn row(&self, node: Node) -> Node {
        if self.locale.direction == LayoutDirection::RightToLeft {
            node.reverse_row()
        } else {
            node
        }
    }

    fn node(&self, title: &str) -> Node {
        Node::new(Role::Group, title)
            .id(self.id("grid"))
            .grid_role(GridRole::Grid)
            .styled(Style::column().width(Length::Px(GRID_WIDTH)))
    }

    fn view<M>(
        &self,
        grid: Node,
        range: Option<CivilDateRange>,
        day: impl Fn(CivilDate) -> View<M>,
    ) -> View<M> {
        let days = self.month.calendar_days(self.locale.first_weekday);
        let (weeks, _) = days.as_chunks::<WEEK_LENGTH>();
        // Docked pickers end at the week that contains the last day.
        let weeks = if self.adjacent_dates {
            &weeks[..self.month.week_count(self.locale.first_weekday)]
        } else {
            weeks
        };
        let weeks = weeks.iter().enumerate().map(|(week, dates)| {
            let cells = dates.iter().copied().enumerate().map(|(column, date)| {
                if let Some(date) = date {
                    day(date)
                } else {
                    self.passive_day(week * WEEK_LENGTH + column)
                }
            });
            let row_id = self.id(&format!("week-{week}"));
            let band = range_band::range_band(self.month, dates, range, self.locale.direction).map(
                |band| {
                    View::new(
                        Node::new(Role::Group, "")
                            .id(format!("{row_id}-band"))
                            .styled(
                                centered(band.width, band.height)
                                    .background(self.theme.colors.secondary_container)
                                    .border(
                                        if self.colors.is_some() { 1. } else { 0. },
                                        self.colors.map_or(Color::TRANSPARENT, range_edge),
                                    )
                                    .absolute(Insets {
                                        top: Length::Px(band.y),
                                        left: Length::Px(band.x),
                                        ..Insets::default()
                                    }),
                            ),
                    )
                    .children(self.colors.map(|c| {
                        View::new(
                            Node::new(Role::Group, "").styled(
                                Style::column()
                                    .width(Length::Percent(1.))
                                    .height(Length::Px(2.))
                                    .background(range_edge(c))
                                    .absolute(Insets {
                                        bottom: Length::Px(3.),
                                        left: Length::Px(0.),
                                        ..Insets::default()
                                    }),
                            ),
                        )
                        .without_interaction(None)
                    }))
                    .without_interaction(None)
                },
            );
            View::new(
                self.row(
                    Node::new(Role::Group, "")
                        .id(row_id)
                        .grid_role(GridRole::Row)
                        .styled(Style::row().width(Length::Px(GRID_WIDTH))),
                ),
            )
            .children(band.into_iter().chain(cells))
        });
        View::new(grid).children(std::iter::once(self.weekdays()).chain(weeks))
    }

    fn passive_day<M>(&self, index: usize) -> View<M> {
        let cell = |id, name| {
            Node::new(Role::Group, name)
                .id(id)
                .grid_role(GridRole::GridCell)
                .styled(centered(TARGET, TARGET))
        };
        if self.adjacent_dates {
            let first = self.month.day_clamped(1);
            let first_day = self.locale.first_weekday.index();
            let leading = (first.weekday().index() + WEEK_LENGTH - first_day) % WEEK_LENGTH;
            if let Some(date) = first.checked_add_days(index as i32 - leading as i32) {
                let id = self.id(&format!("adjacent-{date}"));
                let name = (self.locale.date_name)(date);
                let caption = text(
                    "",
                    &date.day().to_string(),
                    typography::BODY_LARGE,
                    self.colors.map_or_else(
                        || disabled_ink(self.theme),
                        |c| c.disabled_text.unwrap_or(c.canvas.foreground),
                    ),
                );
                return View::new(cell(id, name).disabled(true))
                    .children([caption.without_interaction(None)]);
            }
        }
        View::new(cell(self.id(&format!("blank-{index}")), String::new()))
    }

    fn weekdays<M>(&self) -> View<M> {
        let locale = self.locale;
        let columns = (0..WEEK_LENGTH).map(|column| {
            let index = (locale.first_weekday.index() + column) % WEEK_LENGTH;
            let name = locale.weekday_full[index];
            let caption = text(
                "",
                locale.weekday_short[index],
                typography::BODY_LARGE,
                self.theme.colors.on_surface_variant,
            )
            .without_interaction(None);
            let mut style = Style::column()
                .width(Length::Px(TARGET))
                .align(Align::Center)
                .justify(Align::Center);
            style.min_height = 24.;
            View::new(
                Node::new(Role::Group, name)
                    .id(self.id(&format!("weekday-{column}")))
                    .grid_role(GridRole::ColumnHeader)
                    .styled(style),
            )
            .children([caption])
        });
        View::new(
            self.row(
                Node::new(Role::Group, "")
                    .id(self.id("weekdays"))
                    .grid_role(GridRole::Row)
                    .styled(Style::row().width(Length::Px(GRID_WIDTH))),
            ),
        )
        .children(columns)
    }
}

fn day_navigation<M: 'static>(
    id: &str,
    current: String,
    rtl: bool,
    target: impl Fn(DatePickerStep) -> Option<CivilDate>,
    emit: impl Fn(DatePickerStep) -> M + 'static,
) -> impl Fn(EditKey, bool) -> Option<FocusNavigation<M>> + 'static {
    let steps = [
        DatePickerStep::Day(StepDirection::Backward),
        DatePickerStep::Day(StepDirection::Forward),
        DatePickerStep::Week(StepDirection::Backward),
        DatePickerStep::Week(StepDirection::Forward),
        DatePickerStep::WeekStart,
        DatePickerStep::WeekEnd,
        DatePickerStep::Month(StepDirection::Backward),
        DatePickerStep::Month(StepDirection::Forward),
        DatePickerStep::Year(StepDirection::Backward),
        DatePickerStep::Year(StepDirection::Forward),
    ];
    let targets = steps.map(target);
    let id = id.to_owned();
    move |key, extend| {
        let index = match (key, extend) {
            (EditKey::Left, _) => usize::from(rtl),
            (EditKey::Right, _) => usize::from(!rtl),
            (EditKey::Up, _) => 2,
            (EditKey::Down, _) => 3,
            (EditKey::Home, _) => 4,
            (EditKey::End, _) => 5,
            (EditKey::PageUp, false) => 6,
            (EditKey::PageDown, false) => 7,
            (EditKey::PageUp, true) => 8,
            (EditKey::PageDown, true) => 9,
            _ => return None,
        };
        Some(FocusNavigation {
            target: targets[index]
                .map_or_else(|| current.clone(), |date| format!("{id}-day-{date}")),
            message: emit(steps[index]),
        })
    }
}

struct DateFaceState {
    selected: bool,
    interior: bool,
    today: bool,
    colors: Option<SystemContrastColors>,
}

fn range_edge(mut colors: SystemContrastColors) -> Color {
    colors.button = colors.highlight;
    if needs_edge(colors) {
        colors.canvas.foreground
    } else {
        colors.highlight.background
    }
}

fn day_cell<M>(
    theme: &Theme,
    id: &str,
    name: String,
    date: CivilDate,
    active: bool,
    state: DateFaceState,
    action: Option<M>,
) -> View<M> {
    let enabled = action.is_some();
    let mut node = Node::new(Role::Button, name)
        .id(id)
        .tab_index(if active { 0 } else { -1 })
        .grid_role(GridRole::GridCell)
        .current_date(state.today)
        .focus_color(theme.colors.secondary)
        .press_ripple_to(format!("{id}-face"))
        .styled(centered(TARGET, TARGET).corners(shape::FULL));
    if enabled {
        node = node.selected(state.selected);
    }
    let paint = day_paint(theme, id, date, enabled, state);
    button(node, action).children([paint])
}

fn day_paint<M>(
    theme: &Theme,
    id: &str,
    date: CivilDate,
    enabled: bool,
    state: DateFaceState,
) -> View<M> {
    let mut style = centered(DAY_DIAMETER, DAY_DIAMETER);
    if state.today && !state.selected {
        style = style.border(
            1.,
            state.colors.map_or(theme.colors.primary, |c| {
                if enabled {
                    c.canvas.foreground
                } else {
                    c.disabled_text.unwrap_or(c.canvas.foreground)
                }
            }),
        );
    }
    let label = date.day().to_string();
    date_face(theme, id, &label, style, enabled, state)
}

fn date_face<M>(
    theme: &Theme,
    id: &str,
    label: &str,
    style: Style,
    enabled: bool,
    state: DateFaceState,
) -> View<M> {
    let colors = theme.colors;
    let ink = if !enabled {
        state.colors.map_or_else(
            || disabled_ink(theme),
            |c| c.disabled_text.unwrap_or(c.canvas.foreground),
        )
    } else if state.selected {
        colors.on_primary
    } else if state.interior {
        colors.on_secondary_container
    } else if state.today {
        state.colors.map_or(colors.primary, |c| c.canvas.foreground)
    } else {
        colors.on_surface
    };
    let fill = if state.selected {
        colors.primary
    } else {
        Color::TRANSPARENT
    };
    let layer = if !enabled {
        Color::TRANSPARENT
    } else if state.interior {
        colors.on_primary_container
    } else {
        ink
    };
    let mut style = style
        .corners(shape::FULL)
        .background(fill)
        .state_layer(layer);
    if state.selected {
        if let Some(c) = state.colors {
            if range_edge(c) == c.canvas.foreground {
                style = style.border(1., c.canvas.foreground);
            }
        }
    }
    let disabled_cue = state.colors.filter(|_| !enabled).map(|c| {
        let ink = c.disabled_text.unwrap_or(c.canvas.foreground);
        let segments = [
            (12., 1., 16., 2.),
            (12., 37., 16., 2.),
            (1., 12., 2., 16.),
            (37., 12., 2., 16.),
        ]
        .map(|(x, y, width, height)| {
            View::new(
                Node::new(Role::Group, "").styled(
                    Style::column()
                        .width(Length::Px(width))
                        .height(Length::Px(height))
                        .background(ink)
                        .absolute(Insets {
                            left: Length::Px(x),
                            top: Length::Px(y),
                            ..Insets::default()
                        }),
                ),
            )
            .without_interaction(None)
        });
        View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-disabled-cue"))
                .styled(centered(DAY_DIAMETER, DAY_DIAMETER).absolute(Insets {
                    left: Length::Px(0.),
                    top: Length::Px(0.),
                    ..Insets::default()
                })),
        )
        .children(segments)
        .without_interaction(None)
    });
    View::new(
        Node::new(Role::Group, "")
            .id(format!("{id}-face"))
            .state_layer_alphas(20, 26, 26)
            .styled(style),
    )
    .children(std::iter::once(text("", label, typography::BODY_LARGE, ink)).chain(disabled_cue))
    .without_interaction(None)
}

impl<M: Clone + 'static> Picker<'_, '_, M> {
    fn month_controls(&self, title: &str, show_year: bool) -> View<M> {
        let labels = self.options.labels;
        let month = self.session.month();

        let name = format!("{} {title}", labels.choose_year);
        let caption = text(
            "",
            title,
            typography::LABEL_LARGE,
            self.theme.colors.on_surface_variant,
        );
        let glyph = if show_year { Glyph::Up } else { Glyph::Down };
        let icon = glyph
            .vector()
            .view(VectorIconSize::Dp24, self.theme.colors.on_surface_variant);
        let mut style = Style::row()
            .width(Length::Percent(1.))
            .align(Align::Center)
            .justify(Align::Center)
            .corners(shape::FULL)
            .gap(2.)
            .state_layer(self.theme.colors.on_surface_variant);
        style.min_width = TARGET;
        style.min_height = TARGET;
        let mode = if show_year {
            DatePickerMode::Calendar
        } else {
            DatePickerMode::Year
        };
        let title_control = View::new(
            self.row(
                Node::new(Role::Button, name)
                    .id(self.id("month"))
                    .state_layer_alphas(20, 26, 26)
                    .styled(style),
            ),
        )
        .children([
            caption.without_interaction(None),
            icon.without_interaction(None),
        ])
        .disclosure_expanded(show_year)
        .accessible_activation()
        .cursor(CursorStyle::Pointer);
        let toggle = (self.emit)(DatePickerEvent::SetMode(mode));
        let title_control = if show_year {
            title_control
                .on_press(toggle)
                .suppress_repeated_activation()
        } else {
            title_control
                .on_press_then_focus(toggle, self.id(&format!("year-{:04}", month.year())))
                .suppress_repeated_activation()
        };
        let status = View::new(
            Node::new(Role::Status, title)
                .id(self.id("month-status"))
                .styled(Style::column().width(Length::Px(0.)).grow(1.)),
        )
        .children([title_control]);
        let controls = if show_year {
            vec![status]
        } else {
            let min_month = self.options.constraints.bounds.min().year_month();
            let max_month = self.options.constraints.bounds.max().year_month();
            let (left, right) = self.arrows();
            let previous = (month > min_month)
                .then_some(DatePickerEvent::BrowseMonth(StepDirection::Backward));
            let next =
                (month < max_month).then_some(DatePickerEvent::BrowseMonth(StepDirection::Forward));
            vec![
                self.icon_button(self.id("prev"), labels.previous_month, left, previous),
                status,
                self.icon_button(self.id("next"), labels.next_month, right, next),
            ]
        };
        View::new(
            self.row(
                Node::new(Role::Group, "")
                    .id(self.id("month-controls"))
                    .styled(Style::row().align(Align::Center)),
            ),
        )
        .children(controls)
    }

    fn arrows(&self) -> (Glyph, Glyph) {
        if self.rtl() {
            (Glyph::Right, Glyph::Left)
        } else {
            (Glyph::Left, Glyph::Right)
        }
    }

    pub(super) fn years(&self) -> View<M> {
        let month = self.session.month();
        let title = (self.options.locale.month_title)(month);
        let current = month.year();
        let min = self.options.constraints.bounds.min().year();
        let max = self.options.constraints.bounds.max().year();
        let first = min + current.saturating_sub(min) / YEAR_PAGE * YEAR_PAGE;
        let last = max.min(first + YEAR_PAGE - 1);
        let viewport_width = self.width.max(TARGET);
        let columns = if viewport_width >= 240. {
            3
        } else if viewport_width >= 160. {
            2
        } else {
            1
        };
        let page = YearPage {
            first,
            last,
            min,
            max,
            columns,
        };
        let year_width = (viewport_width / columns as f32).clamp(TARGET, 96.);
        let years: Vec<_> = (first..=last).collect();
        let rows = years.chunks(columns).map(|row| {
            View::new(
                self.row(Node::new(Role::Group, "").styled(Style::row().justify(Align::Center))),
            )
            .children(
                row.iter()
                    .copied()
                    .map(|year| self.year(year, year_width, current == year, page)),
            )
        });
        let years = View::new(
            Node::new(Role::Group, self.options.labels.choose_year)
                .id(self.id("years"))
                .styled(Style::column()),
        )
        .children(rows)
        .roving(Roving::horizontal(false));
        View::new(Node::new(Role::Group, "").styled(Style::column())).children([
            self.month_controls(&title, true),
            self.year_navigation(page),
            years,
        ])
    }

    fn year_navigation(&self, page: YearPage) -> View<M> {
        let YearPage {
            first,
            last,
            min,
            max,
            ..
        } = page;
        let (left, right) = self.arrows();
        let previous = (first > min).then(|| {
            let next_first = first.saturating_sub(YEAR_PAGE).max(min);
            (next_first, first - 1)
        });
        let next = (last < max).then(|| (last + 1, (last + YEAR_PAGE).min(max)));
        let pager = |id: &str, icon, range: Option<(u16, u16)>| {
            let label = if let Some((start, end)) = range {
                format!("{} {start:04}–{end:04}", self.options.labels.choose_year)
            } else {
                self.options.labels.choose_year.to_owned()
            };
            self.icon_button(
                self.id(id),
                &label,
                icon,
                range.map(|(year, _)| DatePickerEvent::BrowseYears(year)),
            )
        };
        let label = format!("{first:04}–{last:04}");
        let caption = text(
            self.id("year-range"),
            &label,
            typography::BODY_MEDIUM,
            self.theme.colors.on_surface_variant,
        );
        let range = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Px(0.))
                    .grow(1.)
                    .align(Align::Center),
            ),
        )
        .children([caption]);
        View::new(self.row(Node::new(Role::Group, "").styled(Style::row().align(Align::Center))))
            .children([
                pager("year-prev", left, previous),
                range,
                pager("year-next", right, next),
            ])
    }

    fn year(&self, year: u16, width: f32, selected: bool, page: YearPage) -> View<M> {
        let label = format!("{year:04}");
        let id = self.id(&format!("year-{year:04}"));
        let today = self.options.today.year() == year;
        let target = Style::row()
            .width(Length::Px(width))
            .align(Align::Center)
            .justify(Align::Center);
        let mut target = target.corners(shape::FULL);
        target.min_height = TARGET;
        let mut visual = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .padding(4.);
        visual.min_height = YEAR_PILL_HEIGHT;
        visual.min_width = YEAR_PILL_WIDTH.min(width);
        visual.max_width = Length::Px(width);
        if today && !selected {
            visual = visual.border(
                1.,
                self.colors
                    .map_or(self.theme.colors.primary, |c| c.canvas.foreground),
            );
        }
        let face = date_face(
            self.theme,
            &id,
            &label,
            visual,
            true,
            DateFaceState {
                selected,
                interior: false,
                today,
                colors: self.colors,
            },
        );
        button(
            Node::new(Role::Button, &label)
                .id(&id)
                .press_ripple_to(format!("{id}-face"))
                .selected(selected)
                .focus_color(self.theme.colors.secondary)
                .styled(target),
            Some((self.emit)(DatePickerEvent::ChooseYear(year))),
        )
        .children([face])
        .on_focus_navigation(self.year_focus(year, page))
        .accessibility_scroll_into_view()
        .restore_focus_on_removal(self.id("month"))
    }

    fn year_focus(
        &self,
        year: u16,
        page: YearPage,
    ) -> impl Fn(EditKey) -> Option<FocusNavigation<M>> + 'static {
        let emit = self.emit.clone();
        let id = self.options.id.to_owned();
        let horizontal = if self.rtl() { -1 } else { 1 };
        move |key| {
            let offset = match key {
                EditKey::Left => -horizontal,
                EditKey::Right => horizontal,
                EditKey::Up => -(page.columns as i32),
                EditKey::Down => page.columns as i32,
                EditKey::Home => i32::from(page.first) - i32::from(year),
                EditKey::End => i32::from(page.last) - i32::from(year),
                EditKey::PageUp => -i32::from(YEAR_PAGE),
                EditKey::PageDown => i32::from(YEAR_PAGE),
                _ => return None,
            };
            let wanted = i32::from(year) + offset;
            let target = wanted.clamp(i32::from(page.min), i32::from(page.max)) as u16;
            let event = if (page.first..=page.last).contains(&target) {
                DatePickerEvent::SetMode(DatePickerMode::Year)
            } else {
                DatePickerEvent::BrowseYears(target)
            };
            Some(FocusNavigation {
                target: format!("{id}-year-{target:04}"),
                message: emit(event),
            })
        }
    }
}
