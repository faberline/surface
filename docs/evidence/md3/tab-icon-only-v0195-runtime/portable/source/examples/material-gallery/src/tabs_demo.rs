use surface::{Align, Length, Node, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, DisplayContrast, FrameInput, Queue, ScrollTarget,
    VerticalDrag, VerticalDragSession, View,
};
use surface_material::{
    shape::LayoutDirection, BadgeContent, BadgedTabItem, ButtonKind, ChoiceState,
    SwipeableTabPanelOptions, TabActivation, TabBarInput, TabBarKind, TabBarLayout, TabBarMotion,
    TabBarOptions, TabItem, TabPageSwipe, TabPageSwipeInput, TabPanelEntry, Theme, VectorIcon,
};

use crate::{scroll_field_demo::control_row, Message};

pub(crate) const SECTION: usize = 0;
const SHOW: &str = "tabs-demo-show";
const SHOW_BADGES: &str = "tabs-demo-badges-show";
const SHOW_SWIPE: &str = "tabs-demo-swipe-show";
const SHOW_ICONS: &str = "tabs-demo-icons-show";
const BADGED_TABS: [usize; 2] = [2, 0];
const BACK: &str = "tabs-demo-back";
const PAGE_VIEWPORT: &str = "tabs-demo-preview";
const LISTS: [&str; 2] = ["tabs-demo-primary", "tabs-demo-secondary"];
const LOCKED: usize = 1;
const TOTAL: usize = 5;
const TAB_IDS: [[&str; TOTAL]; 2] = [
    [
        "tabs-demo-overview",
        "tabs-demo-lock",
        "tabs-demo-activity",
        "tabs-demo-people",
        "tabs-demo-history",
    ],
    [
        "tabs-demo-all",
        "tabs-demo-private",
        "tabs-demo-unread",
        "tabs-demo-mentions",
        "tabs-demo-archived",
    ],
];
const PANEL_IDS: [[&str; TOTAL]; 2] = [
    [
        "tabs-demo-overview-panel",
        "tabs-demo-lock-panel",
        "tabs-demo-activity-panel",
        "tabs-demo-people-panel",
        "tabs-demo-history-panel",
    ],
    [
        "tabs-demo-all-panel",
        "tabs-demo-private-panel",
        "tabs-demo-unread-panel",
        "tabs-demo-mentions-panel",
        "tabs-demo-archived-panel",
    ],
];
const LABELS: [[&str; TOTAL]; 2] = [
    ["總覽", "鎖定", "最新活動", "成員管理", "搜尋歷史記錄"],
    ["全部", "私密", "尚未閱讀", "提及我的訊息", "已封存的項目"],
];
const LIST_NAMES: [&str; 2] = ["工作區頁籤", "訊息頁籤"];
const BODY: [[&str; TOTAL]; 2] = [
    [
        "查看工作區的進度與成員。",
        "此項目目前停用。",
        "查看工作區的最新變更。",
        "管理誰可開啟這個工作區。",
        "重新開啟之前瀏覽的項目。",
    ],
    [
        "閱讀所有訊息。",
        "此項目目前停用。",
        "閱讀你還沒開啟的訊息。",
        "閱讀提及你的訊息。",
        "閱讀已封存的訊息。",
    ],
];

#[derive(Clone)]
pub enum TabsDemoEvent {
    Show,
    ShowBadges,
    ShowSwipe,
    ShowIcons,
    Back,
    ToggleDirection,
    ToggleLargeText,
    ToggleScrollable,
    ToggleActivation,
    Select {
        list: usize,
        index: usize,
    },
    Input {
        list: usize,
        input: TabBarInput,
    },
    PageSwipe {
        list: usize,
        input: TabPageSwipeInput,
    },
    PagePan {
        list: usize,
        drag: VerticalDrag,
    },
    OpenMessage,
}

pub(crate) struct TabsDemo {
    visible: bool,
    badged: bool,
    swipeable: bool,
    icon_only: bool,
    badge_pending: [bool; 2],
    rtl: bool,
    large_text: bool,
    scrollable: bool,
    automatic: bool,
    width: f32,
    selected: [usize; 2],
    requests: [usize; 2],
    opened: usize,
    motions: [TabBarMotion; 2],
    swipes: [TabPageSwipe; 2],
    vertical_sessions: [VerticalDragSession; 2],
    vertical_start: [Option<f32>; 2],
    vertical_position: f32,
    icon: VectorIcon,
}

impl Default for TabsDemo {
    fn default() -> Self {
        Self {
            visible: false,
            badged: false,
            swipeable: false,
            icon_only: false,
            badge_pending: [false; 2],
            rtl: false,
            large_text: false,
            scrollable: false,
            automatic: false,
            width: 720.,
            selected: [0, 2],
            requests: [0; 2],
            opened: 0,
            motions: std::array::from_fn(|_| TabBarMotion::default()),
            swipes: std::array::from_fn(|_| TabPageSwipe::default()),
            vertical_sessions: std::array::from_fn(|_| VerticalDragSession::default()),
            vertical_start: [None; 2],
            vertical_position: 0.,
            icon: VectorIcon::new([
                [12., 2.],
                [19., 9.],
                [15., 9.],
                [15., 21.],
                [9., 21.],
                [9., 9.],
                [5., 9.],
            ])
            .expect("tab activity icon"),
        }
    }
}

impl TabsDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.motions = std::array::from_fn(|_| TabBarMotion::default());
        self.swipes = std::array::from_fn(|_| TabPageSwipe::default());
        self.vertical_sessions = std::array::from_fn(|_| VerticalDragSession::default());
        self.vertical_start = [None; 2];
        self.vertical_position = 0.;
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn viewport_changed(&mut self, width: f32) -> bool {
        let inner = (width - 32.).clamp(48., 720.);
        let changed = self.width != inner;
        self.width = inner;
        changed && self.visible
    }

    fn count(&self) -> usize {
        if self.scrollable {
            TOTAL
        } else {
            3
        }
    }

    pub(crate) fn update(&mut self, event: TabsDemoEvent, queue: Option<&Queue<Message>>) {
        use TabsDemoEvent::*;
        match event {
            Show | ShowBadges | ShowSwipe | ShowIcons => {
                self.visible = true;
                self.badged = matches!(event, ShowBadges);
                self.swipeable = matches!(event, ShowSwipe);
                self.icon_only = matches!(event, ShowIcons);
                self.badge_pending = [self.badged; 2];
                if self.swipeable || self.icon_only {
                    self.scrollable = false;
                    self.selected = [0, 2];
                    self.requests = [0, 0];
                }
            }
            Back => self.leave(),
            ToggleDirection => self.rtl = !self.rtl,
            ToggleLargeText => self.large_text = !self.large_text,
            ToggleActivation => self.automatic = !self.automatic,
            ToggleScrollable => {
                self.scrollable = !self.scrollable;
                let count = self.count();
                for selected in &mut self.selected {
                    if *selected >= count {
                        *selected = 0;
                    }
                }
            }
            Select { list, index }
                if list < LISTS.len() && index < self.count() && index != LOCKED =>
            {
                self.selected[list] = index;
                self.requests[list] += 1;
                if index == BADGED_TABS[list] {
                    self.badge_pending[list] = false;
                }
            }
            Select { .. } => {}
            Input { list, input } if list < LISTS.len() => {
                if let Some(queue) = queue {
                    let options = self.options(list);
                    self.motions[list].apply(options, input, queue);
                }
            }
            Input { .. } => {}
            PageSwipe { list, input } if self.swipeable && list < LISTS.len() => {
                let options = self.options(list);
                let tabs = (0..self.count()).map(|index| (TAB_IDS[list][index], index == LOCKED));
                let selected = TAB_IDS[list][self.selected[list]];
                if let Some(id) = self.swipes[list].apply(input, selected, options.direction, tabs)
                {
                    let index = TAB_IDS[list]
                        .iter()
                        .position(|candidate| *candidate == id)
                        .expect("the swipe uses a Gallery tab ID");
                    self.update(Select { list, index }, queue);
                }
            }
            PageSwipe { .. } => {}
            PagePan { list, drag } if self.swipeable && list < LISTS.len() => {
                if let Some(queue) = queue {
                    self.pan_page(list, drag, queue);
                }
            }
            PagePan { .. } => {}
            OpenMessage => self.opened += 1,
        }
    }

    fn pan_page(&mut self, list: usize, drag: VerticalDrag, queue: &Queue<Message>) {
        let start = &mut self.vertical_start[list];
        let current = self.vertical_position;
        let y = match drag {
            VerticalDrag::Move { delta_y } => *start.get_or_insert(current) - delta_y,
            VerticalDrag::End { delta_y, .. } => start.take().unwrap_or(current) - delta_y,
            VerticalDrag::Cancel => start.take().unwrap_or(current),
            _ => return,
        };
        queue.scroll_to(PAGE_VIEWPORT, ScrollTarget::Offset { x: 0., y });
    }

    fn options(&self, list: usize) -> TabBarOptions<'static> {
        TabBarOptions {
            id: LISTS[list],
            name: LIST_NAMES[list],
            kind: if list == 0 {
                TabBarKind::Primary
            } else {
                TabBarKind::Secondary
            },
            layout: if self.scrollable || self.width < 144. {
                TabBarLayout::Scrollable
            } else {
                TabBarLayout::Fixed
            },
            activation: if self.automatic {
                TabActivation::Automatic
            } else {
                TabActivation::Manual
            },
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            available_width: self.width,
            text_scale: self.text_scale(),
            selected: Some(TAB_IDS[list][self.selected[list]]),
        }
    }

    pub(crate) fn frame(
        &mut self,
        frame: &AnimationFrame<'_>,
        queue: Option<&Queue<Message>>,
    ) -> AnimationUpdate {
        let Some(queue) = queue else {
            return AnimationUpdate::default();
        };
        let mut result = AnimationUpdate::default();
        if self.visible {
            if let Some(page) = frame
                .dom
                .by_id(PAGE_VIEWPORT)
                .and_then(|id| frame.dom.get(id).ok())
            {
                self.vertical_position = page.style().scroll_y;
            }
            for list in 0..LISTS.len() {
                let options = self.options(list);
                let update = self.motions[list].advance(options, frame, queue);
                result.rebuild |= update.rebuild;
                result.request_next |= update.request_next;
                if self.swipeable {
                    let page = self.swipes[list].advance(frame, TAB_IDS[list][self.selected[list]]);
                    result.rebuild |= page.rebuild;
                    result.request_next |= page.request_next;
                }
            }
        }
        result
    }

    pub(crate) fn observe_interaction(
        &mut self,
        frame: &AnimationFrame<'_>,
        input: FrameInput<'_>,
        pressed: Option<&str>,
        hovered: Option<&str>,
    ) -> bool {
        let mut changed = false;
        if self.visible {
            for list in 0..LISTS.len() {
                let options = self.options(list);
                changed |=
                    self.motions[list].observe_interaction(options, frame, input, pressed, hovered);
            }
        }
        changed
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        Self::launch_button(theme, SHOW, "頁籤範例", TabsDemoEvent::Show)
    }

    pub(crate) fn show_badges_button(theme: &Theme) -> View<Message> {
        Self::launch_button(theme, SHOW_BADGES, "通知頁籤", TabsDemoEvent::ShowBadges)
    }

    pub(crate) fn show_swipe_button(theme: &Theme) -> View<Message> {
        Self::launch_button(theme, SHOW_SWIPE, "滑動頁籤", TabsDemoEvent::ShowSwipe)
    }

    pub(crate) fn show_icons_button(theme: &Theme) -> View<Message> {
        Self::launch_button(theme, SHOW_ICONS, "圖示頁籤", TabsDemoEvent::ShowIcons)
    }

    fn launch_button(theme: &Theme, id: &str, label: &str, event: TabsDemoEvent) -> View<Message> {
        theme
            .button_with(
                id,
                label,
                ButtonKind::Outlined,
                false,
                Message::TabsDemo(event),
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
        use TabsDemoEvent::*;
        let event = Message::TabsDemo;
        let toggle = |id, label, selected, message| {
            theme
                .segmented_button(
                    id,
                    label,
                    ChoiceState {
                        selected,
                        disabled: false,
                    },
                    message,
                )
                .accessible_activation()
        };
        let controls = control_row(vec![
            theme
                .tonal_button(BACK, "返回", event(Back))
                .restore_focus_on_removal(if self.swipeable {
                    SHOW_SWIPE
                } else if self.icon_only {
                    SHOW_ICONS
                } else if self.badged {
                    SHOW_BADGES
                } else {
                    SHOW
                })
                .accessible_activation(),
            toggle("tabs-demo-theme", "深色", dark, Message::Theme),
            toggle("tabs-demo-rtl", "右起", self.rtl, event(ToggleDirection)),
            toggle(
                "tabs-demo-large",
                "大字",
                self.large_text,
                event(ToggleLargeText),
            ),
            toggle(
                "tabs-demo-scrollable",
                "捲動",
                self.scrollable,
                event(ToggleScrollable),
            ),
            toggle(
                "tabs-demo-automatic",
                "自動",
                self.automatic,
                event(ToggleActivation),
            ),
        ]);
        let mut column = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Px(0.))
            .grow(1.)
            .gap(12.)
            .clip(true);
        column.max_width = Length::Px(720.);
        let content = View::new(
            Node::new(Role::Group, "工作區")
                .id(PAGE_VIEWPORT)
                .styled(column),
        )
        .accessibility_scroll_pages()
        .children([
            self.tabs(theme, 0, contrast),
            self.panel(theme, 0),
            self.tabs(theme, 1, contrast),
            self.panel(theme, 1),
        ]);
        View::new(
            Node::new(Role::Window, "Material gallery")
                .id("tabs-demo")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .align(Align::Start)
                        .padding(16.)
                        .gap(12.)
                        .background(theme.background)
                        .foreground(theme.on_background)
                        .clip(true),
                ),
        )
        .children([theme.heading("tabs-demo-title", "頁籤"), controls, content])
    }

    fn tabs(&self, theme: &Theme, list: usize, contrast: DisplayContrast) -> View<Message> {
        let options = self.options(list);
        let motion = &self.motions[list];
        let on_input = move |input| Message::TabsDemo(TabsDemoEvent::Input { list, input });
        let items = (0..self.count()).map(|index| {
            let (badge, name) = self.badge(list, index);
            let item = if self.icon_only {
                let item = TabItem::icon_only(
                    TAB_IDS[list][index],
                    LABELS[list][index],
                    &self.icon,
                    PANEL_IDS[list][index],
                    Message::TabsDemo(TabsDemoEvent::Select { list, index }),
                );
                TabItem {
                    disabled: index == LOCKED,
                    ..item
                }
            } else {
                TabItem {
                    id: TAB_IDS[list][index],
                    label: LABELS[list][index],
                    name,
                    icon: (index == 2 || index == 3).then(|| self.icon.clone()),
                    disabled: index == LOCKED,
                    panel_id: PANEL_IDS[list][index],
                    on_select: Message::TabsDemo(TabsDemoEvent::Select { list, index }),
                }
            };
            BadgedTabItem { item, badge }
        });
        if self.badged {
            theme.tab_bar_with_badges_and_display_contrast(
                options, items, motion, on_input, contrast,
            )
        } else {
            theme.tab_bar_with_display_contrast(
                options,
                items.map(|entry| entry.item),
                motion,
                on_input,
                contrast,
            )
        }
        .expect("the Gallery uses unique tab and panel IDs")
    }

    fn badge(&self, list: usize, index: usize) -> (BadgeContent<'static>, Option<&'static str>) {
        if !self.badge_pending[list] || BADGED_TABS[list] != index {
            return (BadgeContent::Hidden, None);
        }
        if list == 0 {
            (BadgeContent::Dot, Some("最新活動，有更新"))
        } else {
            (BadgeContent::Count(7), Some("全部，7 則新訊息"))
        }
    }

    fn panel(&self, theme: &Theme, list: usize) -> View<Message> {
        let index = self.selected[list];
        let id = PANEL_IDS[list][index];
        let tab_id = TAB_IDS[list][index];
        let entry = if list == 0 {
            TabPanelEntry::Panel
        } else {
            TabPanelEntry::Contents
        };
        let content = self.panel_content(theme, list, index, false);
        if self.swipeable && self.options(list).layout == TabBarLayout::Fixed {
            theme
                .swipeable_tab_panel(
                    SwipeableTabPanelOptions {
                        id,
                        tablist_id: LISTS[list],
                        tab_id,
                        entry,
                        focus_fallback: None,
                    },
                    &self.swipes[list],
                    content,
                    |preview| {
                        let index = TAB_IDS[list]
                            .iter()
                            .position(|id| *id == preview)
                            .expect("the swipe preview uses a Gallery tab ID");
                        self.panel_content(theme, list, index, true)
                    },
                    move |input| Message::TabsDemo(TabsDemoEvent::PageSwipe { list, input }),
                )
                .on_vertical_drag(self.vertical_sessions[list].clone(), move |drag| {
                    Message::TabsDemo(TabsDemoEvent::PagePan { list, drag })
                })
        } else {
            theme.tab_panel(id, LISTS[list], tab_id, entry, content)
        }
    }

    fn panel_content(
        &self,
        theme: &Theme,
        list: usize,
        index: usize,
        preview: bool,
    ) -> View<Message> {
        let panel_id = PANEL_IDS[list][index];
        let background = if !self.swipeable {
            theme.colors.surface_container_low
        } else if index == 0 {
            theme.colors.primary_container
        } else {
            theme.colors.tertiary_container
        };
        let mut body_style = Style::column()
            .width(Length::Percent(1.))
            .padding(12.)
            .gap(8.)
            .align(Align::Start)
            .background(background);
        if self.swipeable {
            body_style.min_height = 100.;
        }
        let mut body = Vec::with_capacity(2);
        if list != 0 && !preview {
            body.push(
                theme
                    .tonal_button(
                        "tabs-demo-read-message",
                        "開啟訊息",
                        Message::TabsDemo(TabsDemoEvent::OpenMessage),
                    )
                    .accessible_activation(),
            );
        }
        let text_id = if preview {
            format!("{panel_id}-preview-text")
        } else {
            format!("{panel_id}-text")
        };
        body.push(theme.text(&text_id, BODY[list][index]));
        View::new(Node::new(Role::Group, "").styled(body_style)).children(body)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        serde_json::json!({
            "visible": self.visible,
            "badged": self.badged,
            "swipeable": self.swipeable,
            "swipe_previews": self.swipes.each_ref().map(TabPageSwipe::preview_tab),
            "swipe_offsets": self.swipes.each_ref().map(TabPageSwipe::offset),
            "badge_pending": self.badge_pending,
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
            "scrollable": self.scrollable,
            "automatic": self.automatic,
            "selected": std::array::from_fn::<_, 2, _>(|list| TAB_IDS[list][self.selected[list]]),
            "panels": std::array::from_fn::<_, 2, _>(|list| PANEL_IDS[list][self.selected[list]]),
            "requests": self.requests,
            "opened": self.opened,
            "indicators": self.motions.each_ref().map(|motion| {
                motion.indicator().map(|rect| [rect.x, rect.y, rect.width, rect.height])
            }),
            "palette": {
                "surface": theme.colors.surface,
                "surface_variant": theme.colors.surface_variant,
                "on_surface": theme.colors.on_surface,
                "on_surface_variant": theme.colors.on_surface_variant,
                "primary": theme.colors.primary,
                "secondary": theme.colors.secondary,
                "error": theme.colors.error,
                "primary_container": theme.colors.primary_container,
                "tertiary_container": theme.colors.tertiary_container,
            },
        })
    }
}
