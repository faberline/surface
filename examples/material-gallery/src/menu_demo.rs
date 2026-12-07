mod choices;
mod expressive;

use surface::{Align, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, DisplayContrast, View};
use surface_material::{
    shape::LayoutDirection, ButtonKind, ChoiceState, CommandMenuEntry, CommandMenuItem,
    CommandMenuMeasurement, CommandMenuOptions, CommandMenuRow, CommandMenuSubmenu,
    CommandMenuWithSubmenusOptions, MenuPopupMotion, Theme, VerticalCommandMenuGroup,
};

use crate::{
    rail_icons::{self, Destination},
    scroll_field_demo::control_row,
    Message,
};
use choices::MenuChoices;

pub(crate) const SECTION: usize = 2;
const SHOW: &str = "menu-demo-show";
const SHOW_VERTICAL: &str = "menu-demo-vertical-show";
const SHOW_CHOICES: &str = "menu-demo-choice-show";
const SHOW_SUBMENUS: &str = "menu-demo-submenus-show";
const SHOW_EXPRESSIVE: &str = "menu-demo-expressive-show";
const BACK: &str = "menu-demo-back";
const OPENER: &str = "menu-demo-opener";
const MENU: &str = "menu-demo-panel";
const SUBMENU: &str = "menu-demo-export-panel";
const SUBMENU_ROW: &str = "menu-demo-export";
const PREVIEW_SCROLL: &str = "menu-demo-preview-scroll";
const TRIGGER_CLEARANCE: f32 = 8.;
const SHORT_VIEWPORT_HEIGHT: f32 = 500.;

#[derive(Clone)]
pub enum MenuDemoEvent {
    Show,
    ShowVertical,
    ShowChoices,
    ShowSubmenus,
    ShowExpressive,
    Back,
    ToggleDirection,
    ToggleLargeText,
    ToggleBottomAnchor,
    ToggleGroups,
    ToggleVibrant,
    ToggleOpen,
    Dismiss,
    Choose(&'static str),
    ChangeChoice(choices::MenuChoice),
    OpenList,
    OpenExport,
    CloseExport,
}

#[derive(Default, PartialEq, Eq)]
enum MenuPreview {
    #[default]
    Hidden,
    Commands,
    Vertical,
    Choices,
    Submenus,
    Expressive,
}

#[derive(Default)]
pub(crate) struct MenuDemo {
    measurement: CommandMenuMeasurement,
    submenu_measurement: CommandMenuMeasurement,
    active_submenu: Option<&'static str>,
    popup_motion: MenuPopupMotion,
    submenu_motion: MenuPopupMotion,
    preview: MenuPreview,
    choices: MenuChoices,
    open: bool,
    rtl: bool,
    large_text: bool,
    bottom_anchor: bool,
    short_viewport: bool,
    grouped: bool,
    vibrant: bool,
    last: Option<&'static str>,
    commands_executed: usize,
    outside_actions: usize,
}

impl MenuDemo {
    pub(crate) fn visible(&self) -> bool {
        self.preview != MenuPreview::Hidden
    }

    pub(crate) fn viewport_changed(&mut self, height: f32) -> bool {
        let short = height < SHORT_VIEWPORT_HEIGHT;
        let changed = self.short_viewport != short;
        self.short_viewport = short;
        self.visible() && !self.bottom_anchor && changed
    }

    pub(crate) fn leave(&mut self) {
        self.preview = MenuPreview::Hidden;
        self.open = false;
        self.measurement = CommandMenuMeasurement::default();
        self.submenu_measurement = CommandMenuMeasurement::default();
        self.active_submenu = None;
        self.popup_motion = MenuPopupMotion::default();
        self.submenu_motion = MenuPopupMotion::default();
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn update(&mut self, event: MenuDemoEvent) {
        use MenuDemoEvent::*;
        match event {
            Show => self.show(MenuPreview::Commands),
            ShowVertical => self.show(MenuPreview::Vertical),
            ShowChoices => self.show(MenuPreview::Choices),
            ShowSubmenus => self.show(MenuPreview::Submenus),
            ShowExpressive => self.show(MenuPreview::Expressive),
            Back => self.leave(),
            ToggleDirection => self.rtl = !self.rtl,
            ToggleLargeText => self.large_text = !self.large_text,
            ToggleBottomAnchor => self.bottom_anchor = !self.bottom_anchor,
            ToggleGroups => self.grouped = !self.grouped,
            ToggleVibrant => self.vibrant = !self.vibrant,
            ToggleOpen => {
                self.open = !self.open;
                if !self.open && self.preview == MenuPreview::Expressive {
                    self.active_submenu = None;
                }
            }
            Dismiss => {
                self.open = false;
                self.active_submenu = None;
            }
            Choose(label) => {
                self.last = Some(label);
                self.commands_executed += 1;
                self.open = false;
                self.active_submenu = None;
            }
            ChangeChoice(choice) => {
                if self.choices.change(choice) {
                    self.open = false;
                    if self.preview == MenuPreview::Expressive {
                        self.active_submenu = None;
                    }
                }
            }
            OpenList => self.outside_actions += 1,
            OpenExport => self.active_submenu = Some(SUBMENU_ROW),
            CloseExport => self.active_submenu = None,
        }
    }

    fn show(&mut self, preview: MenuPreview) {
        self.grouped = preview == MenuPreview::Vertical;
        self.open = false;
        self.active_submenu = None;
        self.submenu_measurement = CommandMenuMeasurement::default();
        self.popup_motion = MenuPopupMotion::default();
        self.submenu_motion = MenuPopupMotion::default();
        self.preview = preview;
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        if !self.visible() {
            return AnimationUpdate::default();
        }
        let mut update = self.measurement.advance(MENU, OPENER, frame);
        if matches!(
            self.preview,
            MenuPreview::Submenus | MenuPreview::Expressive
        ) {
            let submenu = self
                .submenu_measurement
                .advance(SUBMENU, SUBMENU_ROW, frame);
            update.rebuild |= submenu.rebuild;
            update.request_next |= submenu.request_next;
        }
        if self.open && frame.layout.is_some() && self.measurement.anchor().is_none() {
            self.open = false;
            update.rebuild = true;
        }
        if self.preview == MenuPreview::Expressive {
            if self.active_submenu.is_some()
                && frame.layout.is_some()
                && self.submenu_measurement.anchor().is_none()
            {
                self.active_submenu = None;
                update.rebuild = true;
            }
            let parent = self.popup_motion.advance(frame, self.open);
            let child = self
                .submenu_motion
                .advance(frame, self.open && self.active_submenu.is_some());
            update.rebuild |= parent.rebuild || child.rebuild;
            update.request_next |= parent.request_next || child.request_next;
        }
        update
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "命令選單",
                ButtonKind::Outlined,
                false,
                Message::MenuDemo(MenuDemoEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn show_vertical_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW_VERTICAL,
                "直向分組選單",
                ButtonKind::Outlined,
                false,
                Message::MenuDemo(MenuDemoEvent::ShowVertical),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn show_choices_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW_CHOICES,
                "選取清單選項",
                ButtonKind::Outlined,
                false,
                Message::MenuDemo(MenuDemoEvent::ShowChoices),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn show_submenus_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW_SUBMENUS,
                "含子選單的命令",
                ButtonKind::Outlined,
                false,
                Message::MenuDemo(MenuDemoEvent::ShowSubmenus),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn show_expressive_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW_EXPRESSIVE,
                "Expressive 選單",
                ButtonKind::Outlined,
                false,
                Message::MenuDemo(MenuDemoEvent::ShowExpressive),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation()
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        contrast: DisplayContrast,
    ) -> View<Message> {
        use MenuDemoEvent::*;
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let trigger = theme
            .button_with(
                OPENER,
                "檔案動作",
                ButtonKind::Tonal,
                false,
                Message::MenuDemo(ToggleOpen),
            )
            .accessible_activation();
        let item = |id, label, leading_icon, trailing_icon, disabled| CommandMenuItem {
            id,
            label,
            leading_icon,
            trailing_icon,
            disabled,
            on_press: Message::MenuDemo(Choose(label)),
        };
        let first = [
            item(
                "menu-demo-inbox",
                "移到收件匣",
                Some(Destination::Inbox.icon().clone()),
                None,
                false,
            ),
            item(
                "menu-demo-archive",
                "封存",
                Some(Destination::Archive.icon().clone()),
                None,
                true,
            ),
            item(
                "menu-demo-find",
                "在清單中尋找",
                None,
                Some(rail_icons::search().clone()),
                false,
            ),
        ];
        let second = [
            item(
                "menu-demo-rename",
                "重新命名目前選取的檔案",
                None,
                None,
                false,
            ),
            item("menu-demo-copy", "建立副本", None, None, false),
            item("menu-demo-export", "匯出檔案", None, None, false),
        ];
        let details = item("menu-demo-details", "顯示詳細資料", None, None, false);
        let options = CommandMenuOptions {
            id: MENU,
            label: "檔案動作",
            trigger_id: OPENER,
            open: self.open,
            direction,
            preferred_width: 240.,
            restore_focus_to: Some(OPENER),
        };
        let appearance = choices::appearance(self.vibrant, contrast);
        let menu = if self.preview == MenuPreview::Expressive {
            self.expressive_menu(theme, options, contrast, trigger)
        } else if self.preview == MenuPreview::Submenus {
            let child_entries = vec![
                CommandMenuEntry::Item(item("menu-demo-export-pdf", "匯出 PDF", None, None, false)),
                CommandMenuEntry::Item(item(
                    "menu-demo-export-csv",
                    "匯出 CSV（無法使用）",
                    None,
                    None,
                    true,
                )),
            ];
            theme.command_menu_with_submenus_and_display_contrast(
                CommandMenuWithSubmenusOptions {
                    menu: options,
                    active_submenu: self.active_submenu,
                },
                contrast,
                trigger,
                [CommandMenuRow::Submenu(CommandMenuSubmenu {
                    id: SUBMENU_ROW,
                    panel_id: SUBMENU,
                    label: "匯出選項",
                    leading_icon: Some(Destination::Archive.icon().clone()),
                    preferred_width: 208.,
                    entries: child_entries,
                    measurement: &self.submenu_measurement,
                    on_open: Message::MenuDemo(OpenExport),
                    on_close: Message::MenuDemo(CloseExport),
                })],
                Message::MenuDemo(Dismiss),
                &self.measurement,
            )
        } else if self.preview == MenuPreview::Choices {
            self.choices
                .menu(theme, options, appearance, trigger, &self.measurement)
        } else if self.preview == MenuPreview::Vertical {
            let groups = if self.grouped {
                vec![
                    VerticalCommandMenuGroup {
                        id: "menu-demo-file-group",
                        label: Some("檔案"),
                        items: Vec::from(first),
                    },
                    VerticalCommandMenuGroup {
                        id: "menu-demo-copy-group",
                        label: Some("整理"),
                        items: Vec::from(second),
                    },
                    VerticalCommandMenuGroup {
                        id: "menu-demo-info-group",
                        label: Some("資訊"),
                        items: vec![details],
                    },
                ]
            } else {
                vec![VerticalCommandMenuGroup {
                    id: "menu-demo-file-group",
                    label: None,
                    items: first.into_iter().chain(second).chain([details]).collect(),
                }]
            };
            theme.vertical_command_menu(
                options,
                appearance.palette,
                trigger,
                groups,
                Message::MenuDemo(Dismiss),
                &self.measurement,
            )
        } else {
            let entries = first
                .into_iter()
                .map(CommandMenuEntry::Item)
                .chain([CommandMenuEntry::Separator {
                    id: "menu-demo-divider",
                }])
                .chain(
                    second
                        .into_iter()
                        .chain([details])
                        .map(CommandMenuEntry::Item),
                );
            theme.command_menu_with_display_contrast(
                options,
                contrast,
                trigger,
                entries,
                Message::MenuDemo(Dismiss),
                &self.measurement,
            )
        };
        let toggle = |id, label, selected, event| {
            theme
                .segmented_button(
                    id,
                    label,
                    ChoiceState {
                        selected,
                        disabled: false,
                    },
                    Message::MenuDemo(event),
                )
                .accessible_activation()
        };
        let mut toggles = vec![
            theme
                .tonal_button(BACK, "返回", Message::MenuDemo(Back))
                .restore_focus_on_removal(match self.preview {
                    MenuPreview::Vertical => SHOW_VERTICAL,
                    MenuPreview::Choices => SHOW_CHOICES,
                    MenuPreview::Submenus => SHOW_SUBMENUS,
                    MenuPreview::Expressive => SHOW_EXPRESSIVE,
                    _ => SHOW,
                })
                .accessible_activation(),
            theme
                .switch(
                    "menu-demo-theme",
                    "深色",
                    ChoiceState {
                        selected: dark,
                        disabled: false,
                    },
                    Message::Theme,
                )
                .accessible_activation(),
            toggle("menu-demo-rtl", "右起", self.rtl, ToggleDirection),
            toggle(
                "menu-demo-large-text",
                "大字",
                self.large_text,
                ToggleLargeText,
            ),
            toggle(
                "menu-demo-bottom",
                "底部入口",
                self.bottom_anchor,
                ToggleBottomAnchor,
            ),
        ];
        if matches!(
            self.preview,
            MenuPreview::Vertical | MenuPreview::Expressive
        ) {
            toggles.push(toggle(
                "menu-demo-groups",
                if self.preview == MenuPreview::Expressive {
                    "群組間距"
                } else {
                    "多區塊"
                },
                self.grouped,
                ToggleGroups,
            ));
        }
        if matches!(
            self.preview,
            MenuPreview::Vertical | MenuPreview::Choices | MenuPreview::Expressive
        ) {
            toggles.push(toggle(
                "menu-demo-vibrant",
                "鮮明",
                self.vibrant,
                ToggleVibrant,
            ));
        }
        let controls = [
            theme.heading(
                "menu-demo-title",
                match self.preview {
                    MenuPreview::Vertical => "直向分組選單",
                    MenuPreview::Choices => "選取清單選項",
                    MenuPreview::Submenus => "匯出子選單",
                    MenuPreview::Expressive => "Expressive 選單",
                    _ => "命令選單",
                },
            ),
            control_row(toggles),
        ];
        let list = theme
            .button_with(
                "menu-demo-list",
                "查看清單",
                ButtonKind::Text,
                false,
                Message::MenuDemo(OpenList),
            )
            .accessible_activation();
        let status = self
            .last
            .map(|label| theme.text("menu-demo-last", format!("已執行「{label}」")));
        if !self.bottom_anchor && !self.short_viewport {
            return theme
                .page(controls.into_iter().chain([menu, list]).chain(status))
                .vertical_touch_scroll()
                .accessibility_scroll_pages();
        }

        // The stationary trigger keeps its height and the popup stays
        // outside the clipping region for the scrolling controls.
        let body = View::new(
            Node::new(Role::Group, "命令選單設定")
                .id(PREVIEW_SCROLL)
                .styled(
                    Style::column()
                        .height(Length::Px(0.))
                        .grow(1.)
                        .gap(24.)
                        .clip(true),
                ),
        )
        .vertical_touch_scroll()
        .accessibility_scroll_pages()
        .children(controls.into_iter().chain([list]).chain(status));
        let alignment = match direction {
            LayoutDirection::LeftToRight => Align::Start,
            LayoutDirection::RightToLeft => Align::End,
        };
        let trigger =
            View::new(Node::new(Role::Group, "").styled(Style::column().align(alignment)))
                .children([menu]);
        let children = if self.bottom_anchor {
            [body, trigger]
        } else {
            [trigger, body]
        };
        let preview = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .height(Length::Px(0.))
                    .grow(1.)
                    .gap(TRIGGER_CLEARANCE),
            ),
        )
        .children(children);
        theme.page([preview])
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme, contrast: DisplayContrast) -> serde_json::Value {
        serde_json::json!({
            "visible": self.visible(),
            "open": self.open,
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
            "bottom_anchor": self.bottom_anchor,
            "vertical": self.preview == MenuPreview::Vertical,
            "grouped": self.grouped,
            "vibrant": self.vibrant,
            "palette": if self.vibrant {
                [theme.colors.tertiary_container, theme.colors.on_tertiary_container]
            } else {
                [theme.colors.surface_container_low, theme.colors.on_surface]
            },
            "last": self.last,
            "commands_executed": self.commands_executed,
            "outside_actions": self.outside_actions,
            "choice": matches!(self.preview, MenuPreview::Choices | MenuPreview::Expressive)
                .then(|| self.choices.inspect(theme, choices::appearance(self.vibrant, contrast))),
            "submenus": self.preview == MenuPreview::Submenus,
            "expressive": self.preview == MenuPreview::Expressive,
            "menu_progress": self.popup_motion.progress(),
            "submenu_progress": self.submenu_motion.progress(),
            "active_submenu": self.active_submenu,
            "submenu_exported": self.last == Some("匯出 PDF"),
            "baseline_surface": theme.colors.surface_container,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{BACK, MENU, OPENER, SECTION, SHOW, SHOW_CHOICES};
    use crate::{Gallery, Message};
    use surface::{Rect, TextMeasurer};
    use surface_app::{EditKey, Event, Runtime};

    const BODY: &str = "menu-demo-preview-scroll";
    const BOTTOM: &str = "menu-demo-bottom";
    const STATUS: &str = "menu-demo-last";
    const OUTSIDE: &str = "menu-demo-list";
    const FIRST: &str = "menu-demo-inbox";
    const LAST: &str = "menu-demo-details";

    struct Fonts;

    impl TextMeasurer for Fonts {
        fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
            let natural = text.chars().count() as f32 * size;
            let width = width.unwrap_or(natural).min(natural);
            (width, (natural / width.max(1.)).ceil().max(1.) * size * 1.5)
        }
    }

    fn draw(runtime: &mut Runtime<Gallery>, (width, height): (f32, f32)) {
        for _ in 0..3 {
            runtime.render(width, height, &mut Fonts).unwrap();
        }
    }

    fn route(viewport: (f32, f32)) -> Runtime<Gallery> {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        draw(&mut runtime, viewport);
        runtime.apply(Message::Section(SECTION)).unwrap();
        runtime.activate(SHOW).unwrap();
        draw(&mut runtime, viewport);
        runtime
    }

    fn rect(runtime: &Runtime<Gallery>, id: &str) -> Rect {
        let id = runtime
            .dom()
            .by_id(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        runtime.computed().unwrap().nodes[id.index()].bounds
    }

    fn height_edge(rect: Rect) -> f32 {
        rect.y + rect.height
    }

    #[test]
    fn choice_preview_commits_single_and_multiple_items_independently() {
        let viewport = (960., 1120.);
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        draw(&mut runtime, viewport);
        runtime.apply(Message::Section(SECTION)).unwrap();
        assert!(runtime.activate(SHOW_CHOICES).unwrap());
        draw(&mut runtime, viewport);

        let checked = |runtime: &Runtime<Gallery>, id| {
            let id = runtime.dom().by_id(id).unwrap();
            runtime.dom().get(id).unwrap().is_checked()
        };
        let recent = "menu-demo-choice-recent";
        let name = "menu-demo-choice-name";
        let comfortable = "menu-demo-choice-comfortable";
        let kind = "menu-demo-choice-kind";
        let size = "menu-demo-choice-size";
        assert!(runtime.activate(OPENER).unwrap());
        draw(&mut runtime, viewport);
        assert_eq!(runtime.focused(), Some(recent));
        assert_eq!(checked(&runtime, recent), Some(true));
        assert_eq!(checked(&runtime, name), Some(false));
        assert!(runtime.activate(name).unwrap());
        draw(&mut runtime, viewport);
        assert!(runtime.dom().by_id(MENU).is_none());
        assert_eq!(runtime.focused(), Some(OPENER));

        assert!(runtime.activate(OPENER).unwrap());
        draw(&mut runtime, viewport);
        assert_eq!(runtime.focused(), Some(recent));
        assert_eq!(checked(&runtime, recent), Some(false));
        assert_eq!(checked(&runtime, name), Some(true));
        assert_eq!(checked(&runtime, comfortable), Some(true));
        assert!(runtime.activate(size).unwrap());
        draw(&mut runtime, viewport);
        assert_eq!(checked(&runtime, size), Some(true));
        assert_eq!(checked(&runtime, kind), Some(true));
        assert!(runtime.activate(kind).unwrap());
        draw(&mut runtime, viewport);
        assert_eq!(checked(&runtime, size), Some(true));
        assert_eq!(checked(&runtime, kind), Some(false));
        assert_eq!(checked(&runtime, name), Some(true));
        assert!(runtime.dom().by_id(MENU).is_some());
    }

    #[test]
    fn bottom_menu_scrolls_status_clear_of_its_stationary_trigger() {
        for viewport in [(320., 480.), (320., 240.)] {
            let mut runtime = route(viewport);
            for setting in [
                "menu-demo-theme",
                "menu-demo-rtl",
                "menu-demo-large-text",
                BOTTOM,
            ] {
                runtime.activate(setting).unwrap();
            }
            draw(&mut runtime, viewport);
            let trigger = rect(&runtime, OPENER);
            assert_eq!(height_edge(trigger), viewport.1 - 28.);
            assert_eq!(trigger.x + trigger.width, viewport.0 - 28.);
            assert!(trigger.height >= 48.);

            runtime.activate(OPENER).unwrap();
            draw(&mut runtime, viewport);
            assert_eq!(runtime.focused(), Some(FIRST));
            assert_eq!(height_edge(rect(&runtime, MENU)) + 4., trigger.y);
            runtime
                .dispatch(Event::Edit {
                    key: EditKey::End,
                    extend: false,
                    by_word: false,
                })
                .unwrap();
            draw(&mut runtime, viewport);
            assert_eq!(runtime.focused(), Some(LAST));
            runtime.dispatch(Event::Activate).unwrap();
            draw(&mut runtime, viewport);
            assert_eq!(runtime.focused(), Some(OPENER));
            assert!(runtime.dom().by_id(MENU).is_none());
            let original = rect(&runtime, STATUS);

            let body = runtime.dom().by_id(BODY).map(|_| rect(&runtime, BODY));
            let scroll_region = body.unwrap_or(Rect::new(28., 28., 264., trigger.y - 28.));
            runtime
                .dispatch(Event::Scroll {
                    x: scroll_region.x + scroll_region.width / 2.,
                    y: scroll_region.y + scroll_region.height / 2.,
                    delta_x: 0.,
                    delta_y: 800.,
                })
                .unwrap();
            draw(&mut runtime, viewport);
            let revealed = rect(&runtime, STATUS);
            assert!(
                height_edge(revealed) + 8. <= trigger.y,
                "{viewport:?} status overlaps trigger: {revealed:?} vs {trigger:?}"
            );
            let body = body.expect("bottom preview needs its own scroll region");
            assert_eq!(height_edge(body) + 8., trigger.y);
            assert_eq!(body.intersect(revealed), revealed);
            assert_eq!(rect(&runtime, OPENER), trigger);
            if height_edge(original) > height_edge(body) {
                assert!(revealed.y < original.y);
            }
            let x = trigger.x + trigger.width / 2.;
            let y = trigger.y + trigger.height / 2.;
            runtime.dispatch(Event::PointerDown { x, y }).unwrap();
            runtime.dispatch(Event::PointerUp { x, y }).unwrap();
            draw(&mut runtime, viewport);
            assert_eq!(runtime.focused(), Some(FIRST));
            assert_eq!(height_edge(rect(&runtime, MENU)) + 4., trigger.y);
        }
    }

    #[test]
    fn ordinary_top_trigger_keeps_its_tab_order_and_handback() {
        let viewport = (960., 800.);
        let mut runtime = route(viewport);
        assert_eq!(runtime.focused(), Some(BACK));
        assert!(runtime.dom().by_id(BODY).is_none());
        for target in [
            "menu-demo-theme",
            "menu-demo-rtl",
            "menu-demo-large-text",
            BOTTOM,
            OPENER,
        ] {
            runtime
                .dispatch(Event::FocusNext { reverse: false })
                .unwrap();
            assert_eq!(runtime.focused(), Some(target));
        }
        let trigger = rect(&runtime, OPENER);
        for (reverse, expected) in [(false, OUTSIDE), (true, BOTTOM)] {
            runtime.activate(OPENER).unwrap();
            draw(&mut runtime, viewport);
            assert_eq!(runtime.focused(), Some(FIRST));
            assert_eq!(rect(&runtime, MENU).y, height_edge(trigger) + 4.);
            runtime.dispatch(Event::FocusNext { reverse }).unwrap();
            draw(&mut runtime, viewport);
            assert_eq!(runtime.focused(), Some(expected));
            assert!(runtime.dom().by_id(MENU).is_none());
        }
    }
}
