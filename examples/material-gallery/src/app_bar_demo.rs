use surface::{Length, Node, Rect, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, DisplayContrast, NestedSheetBounds, NestedSheetEvent,
    NestedTouchOrder, NestedTouchSession, View,
};
use surface_material::{
    shape::LayoutDirection, AppBarContent, AppBarKind, AppBarOptions, AppBarScroll,
    AppBarScrollBehavior, AppBarScrollSettle, AppBarScrollUpdate, AppBarSearchContent,
    AppBarSearchEntryOptions, AppBarSearchMotion, AppBarSearchOptions, AppBarSearchTransition,
    AppBarTitleAlignment, AppBarVisibility, AppBarVisibilityMeasurement, ButtonKind, ChoiceState,
    Theme,
};

use crate::Message;

pub(crate) const SECTION: usize = 1;
const SHOW: &str = "app-bar-demo-show";
const BACK: &str = "app-bar-demo-back";
const BAR: &str = "app-bar-demo-bar";
const LEADING: &str = "app-bar-demo-leading";
const SCROLL: &str = "app-bar-demo-scroll";
const SEARCH: &str = "app-bar-demo-search";
const ENTRY: &str = "app-bar-demo-search-entry";
const CONTEXT: &str = "app-bar-demo-context";
const HIDE_ON_SCROLL: &str = "app-bar-demo-hide-on-scroll";
const TITLE: &str = "工作區總覽";
const LONG_TITLE: &str = "協作工作區的完整顯示設定";
const SUBTITLE: &str = "專案與最近更新";
const RESULTS: [(&str, &str); 3] = [
    ("app-bar-demo-search-result", "設計紀錄"),
    ("app-bar-demo-search-result-tests", "測試結果"),
    ("app-bar-demo-search-result-releases", "發佈進度"),
];

#[derive(Clone)]
pub enum AppBarEvent {
    Show,
    Back,
    Kind(AppBarKind),
    Behavior(AppBarScrollBehavior),
    HideOnScroll,
    Subtitle,
    AlignTitle,
    LongTitle,
    Direction,
    TextScale,
    Preview,
    Scroll(AppBarScrollUpdate),
    Touch(NestedSheetEvent),
    OpenSearch,
    CloseSearch,
    Query(String),
    Select(&'static str),
    SelectContext(bool),
    Action,
}

pub(crate) struct AppBarDemo {
    visible: bool,
    kind: AppBarKind,
    behavior: AppBarScrollBehavior,
    scroll: AppBarScroll,
    body_offset: f32,
    width: f32,
    height: f32,
    hide_on_scroll: bool,
    visibility: AppBarVisibilityMeasurement,
    touch_session: NestedTouchSession,
    touch_origin: Option<(f32, f32)>,
    touch_settle: Option<AppBarScrollSettle>,
    rtl: bool,
    large_text: bool,
    subtitle: bool,
    small_subtitle: bool,
    center_title: bool,
    long_title: bool,
    search_open: bool,
    search_request: Option<bool>,
    search_anchor: Option<Rect>,
    search_motion: AppBarSearchMotion,
    query: String,
    selected: Option<&'static str>,
    contextual: bool,
    actions: usize,
    search_selections: usize,
}

impl Default for AppBarDemo {
    fn default() -> Self {
        Self {
            visible: false,
            kind: AppBarKind::Small,
            behavior: AppBarScrollBehavior::Pinned,
            scroll: AppBarScroll::default(),
            body_offset: 0.,
            width: 960.,
            height: 760.,
            hide_on_scroll: false,
            visibility: AppBarVisibilityMeasurement::default(),
            touch_session: NestedTouchSession::new(),
            touch_origin: None,
            touch_settle: None,
            rtl: false,
            large_text: false,
            subtitle: true,
            small_subtitle: false,
            center_title: false,
            long_title: false,
            search_open: false,
            search_request: None,
            search_anchor: None,
            search_motion: AppBarSearchMotion::new(false),
            query: String::new(),
            selected: None,
            contextual: false,
            actions: 0,
            search_selections: 0,
        }
    }
}

impl AppBarDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.search_open = false;
        self.search_request = None;
        self.search_anchor = None;
        self.search_motion = AppBarSearchMotion::new(false);
        self.hide_on_scroll = false;
        self.visibility = AppBarVisibilityMeasurement::default();
        self.reset_touch();
        self.contextual = false;
        self.body_offset = 0.;
        self.scroll = AppBarScroll::default();
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let changed = self.width != width || self.height != height;
        self.width = width;
        self.height = height;
        changed && self.visible
    }

    fn viewport(&self) -> Rect {
        Rect::new(0., 0., self.width, self.height)
    }

    fn supports_hiding(&self) -> bool {
        matches!(self.kind, AppBarKind::Small | AppBarKind::CenterAligned) && !self.contextual
    }

    fn hiding(&self) -> bool {
        self.hide_on_scroll && self.supports_hiding()
    }

    fn visible_fraction(&self) -> f32 {
        if self.hiding() {
            1. - self.scroll.collapse()
        } else {
            1.
        }
    }

    fn reset_touch(&mut self) {
        self.touch_session = NestedTouchSession::new();
        self.touch_origin = None;
        self.touch_settle = None;
    }

    fn update_touch(&mut self, event: NestedSheetEvent) {
        match event {
            NestedSheetEvent::Preview { position, .. } => {
                let Some(height) = self.visibility.height() else {
                    return;
                };
                self.touch_settle = None;
                let (_, height) = *self
                    .touch_origin
                    .get_or_insert((self.scroll.collapse(), height));
                self.scroll = AppBarScroll::new(position / height, self.body_offset);
            }
            NestedSheetEvent::End {
                position,
                velocity_y,
            } => {
                let height = self
                    .touch_origin
                    .take()
                    .map(|(_, height)| height)
                    .or_else(|| self.visibility.height());
                if let Some(height) = height {
                    self.scroll = AppBarScroll::new(position / height, self.body_offset);
                    self.touch_settle =
                        AppBarScrollSettle::new(self.scroll.collapse(), height, velocity_y);
                }
            }
            NestedSheetEvent::Cancel => {
                if let Some((origin, _)) = self.touch_origin.take() {
                    self.scroll = AppBarScroll::new(origin, self.body_offset);
                }
                self.touch_settle = None;
            }
            _ => {}
        }
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let Some(body) = frame
            .dom
            .by_id(SCROLL)
            .and_then(|id| frame.dom.get(id).ok())
        else {
            return AnimationUpdate::default();
        };
        let offset = body.style().scroll_y;
        let mut rebuild =
            self.scroll.scrolled() != self.scroll.with_content_offset(offset).scrolled();
        self.body_offset = offset;
        self.scroll = self.scroll.with_content_offset(offset);
        let visibility = if self.hiding() {
            self.visibility.advance(BAR, frame)
        } else {
            AnimationUpdate::default()
        };
        let mut settling = false;
        if let Some(settle) = self.touch_settle.as_mut() {
            let (fraction, moving) = settle.advance(frame.now_ms, frame.reduced_motion);
            rebuild |= self.scroll.collapse() != fraction;
            self.scroll = AppBarScroll::new(fraction, offset);
            settling = moving;
            if !settling {
                self.touch_settle = None;
            }
        }
        let search = self.advance_search(frame);
        AnimationUpdate {
            rebuild: rebuild || visibility.rebuild || search.rebuild,
            request_next: settling || visibility.request_next || search.request_next,
        }
    }

    fn close_search(&mut self) {
        if self.search_open {
            self.search_open = false;
            self.search_request = Some(false);
        } else if self.search_request == Some(true) {
            self.search_request = None;
        }
    }

    fn advance_search(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let viewport = self.viewport();
        let mut changed = false;
        if let Some(open) = self.search_request {
            // Activation or resize may rebuild the tree before layout. Use
            // the newly drawn entry once the current viewport has a layout.
            let laid_out = frame
                .layout
                .is_some_and(|layout| layout.viewport == viewport);
            if !laid_out && !frame.reduced_motion && frame.now_ms.is_some() {
                return AnimationUpdate {
                    rebuild: false,
                    request_next: true,
                };
            }
            self.search_anchor = if laid_out {
                AppBarSearchMotion::measured_anchor(frame, ENTRY)
            } else {
                None
            };
            self.search_request = None;
            self.search_open = open;
            changed = true;
        }
        let mut update =
            self.search_motion
                .advance(frame, self.search_open, self.search_anchor, viewport);
        update.rebuild |= changed;
        update
    }

    pub(crate) fn update(&mut self, event: AppBarEvent) {
        match event {
            AppBarEvent::Show => self.visible = true,
            AppBarEvent::Back => self.leave(),
            AppBarEvent::Kind(kind) => {
                self.close_search();
                self.kind = kind;
                self.hide_on_scroll = false;
                self.visibility = AppBarVisibilityMeasurement::default();
                self.reset_touch();
                if self.options().collapse_distance() == 0. {
                    self.behavior = AppBarScrollBehavior::Pinned;
                }
                self.scroll = AppBarScroll::new(0., self.body_offset);
            }
            AppBarEvent::Behavior(behavior) => {
                self.behavior = behavior;
                if behavior == AppBarScrollBehavior::Pinned {
                    self.hide_on_scroll = false;
                }
                self.reset_touch();
                self.scroll = AppBarScroll::new(0., self.body_offset);
            }
            AppBarEvent::HideOnScroll => {
                self.hide_on_scroll = !self.hide_on_scroll;
                self.reset_touch();
                self.behavior = if self.hide_on_scroll {
                    AppBarScrollBehavior::EnterAlways
                } else {
                    AppBarScrollBehavior::Pinned
                };
                self.scroll = AppBarScroll::new(0., self.body_offset);
            }
            AppBarEvent::Subtitle if self.supports_hiding() => {
                self.small_subtitle = !self.small_subtitle;
            }
            AppBarEvent::Subtitle => self.subtitle = !self.subtitle,
            AppBarEvent::AlignTitle => self.center_title = !self.center_title,
            AppBarEvent::LongTitle => self.long_title = !self.long_title,
            AppBarEvent::Direction => self.rtl = !self.rtl,
            AppBarEvent::TextScale => self.large_text = !self.large_text,
            AppBarEvent::Preview => {
                let collapse = if self.scroll.collapse() > 0. { 0. } else { 1. };
                self.scroll = AppBarScroll::new(collapse, self.body_offset);
            }
            AppBarEvent::Scroll(update) => {
                self.reset_touch();
                self.scroll = update.bar;
                self.body_offset = update.content_offset;
            }
            AppBarEvent::Touch(event) => self.update_touch(event),
            AppBarEvent::OpenSearch if !self.search_open => self.search_request = Some(true),
            AppBarEvent::OpenSearch => {}
            AppBarEvent::CloseSearch => self.close_search(),
            AppBarEvent::Query(query) => self.query = query,
            AppBarEvent::Select(label) => {
                self.selected = Some(label);
                self.close_search();
                self.search_selections += 1;
            }
            AppBarEvent::SelectContext(selected) => {
                if selected {
                    self.close_search();
                }
                self.contextual = selected;
                self.reset_touch();
            }
            AppBarEvent::Action => self.actions += 1,
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "頂部應用列",
                ButtonKind::Outlined,
                false,
                app(AppBarEvent::Show),
            )
            .restore_focus_on_removal(LEADING)
            .accessible_activation()
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        contrast: DisplayContrast,
    ) -> View<Message> {
        let options = self.options();
        let content = self.bar_content(theme, contrast);
        let bar = theme.expressive_app_bar(options, content, self.title_alignment());
        let bar = if self.hiding() {
            theme.app_bar_with_visibility(
                BAR,
                bar,
                AppBarVisibility {
                    fraction: self.visible_fraction(),
                    focus_fallback: Some(HIDE_ON_SCROLL),
                },
                &self.visibility,
            )
        } else {
            bar
        };
        let mut children = vec![bar];
        let controls = self.controls(theme, dark);
        let scroll_controls = if self.width < 560. {
            Some(controls)
        } else {
            children.push(controls);
            None
        };
        children.push(self.scroll_view(theme, options, scroll_controls));
        if let Some(search) = self.search_view(theme) {
            children.push(search);
        }
        let page = View::new(
            Node::new(Role::Window, "頂部應用列")
                .id("app-bar-demo-page")
                .styled(
                    Style::column()
                        .height(Length::Percent(1.))
                        .background(theme.colors.surface),
                ),
        )
        .children(children);
        let page = if self.search_request == Some(true) {
            page.on_cancel_within(app(AppBarEvent::CloseSearch))
        } else {
            page
        };
        if let Some(height) = self.visibility.height().filter(|_| self.hiding()) {
            page.on_nested_vertical_touch_with_order(
                self.touch_session.clone(),
                SCROLL,
                NestedSheetBounds {
                    position: self.scroll.collapse() * height,
                    min: 0.,
                    max: height,
                },
                NestedTouchOrder::SheetFirst,
                |event| app(AppBarEvent::Touch(event)),
            )
        } else {
            page
        }
    }

    fn direction(&self) -> LayoutDirection {
        if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        }
    }

    fn title_alignment(&self) -> AppBarTitleAlignment {
        if !self.contextual && (self.center_title || self.kind == AppBarKind::CenterAligned) {
            AppBarTitleAlignment::Center
        } else {
            AppBarTitleAlignment::Start
        }
    }

    fn options(&self) -> AppBarOptions<'static> {
        AppBarOptions {
            id: BAR,
            title: self.displayed_title(),
            subtitle: self.shows_subtitle().then_some(SUBTITLE),
            kind: if self.contextual {
                AppBarKind::Small
            } else {
                self.kind
            },
            direction: self.direction(),
            collapse: if self.contextual {
                0.
            } else {
                self.scroll.collapse()
            },
            scrolled: self.scroll.scrolled(),
        }
    }

    fn displayed_title(&self) -> &'static str {
        if self.kind == AppBarKind::Search && !self.contextual {
            return TITLE;
        }
        let controls = if self.contextual {
            2.
        } else {
            let actions = if self.shows_disabled_action() { 2. } else { 1. };
            if self.title_alignment() == AppBarTitleAlignment::Center {
                actions * 2.
            } else {
                actions + 1.
            }
        };
        let available = (self.width - 48. * controls - 16.) / self.text_scale();
        if self.contextual {
            return if available >= 126. {
                "已選取 1 項"
            } else {
                "已選 1 項"
            };
        }
        let full = if self.long_title { LONG_TITLE } else { TITLE };
        let expanded_font = match self.kind {
            AppBarKind::MediumFlexible => Some(28.),
            AppBarKind::LargeFlexible => Some(36.),
            _ => None,
        };
        if let Some(font) = expanded_font.filter(|_| self.scroll.collapse() < 0.5) {
            let capacity = ((self.width - 32.) / (font * self.text_scale())).floor() * 2.;
            if capacity >= full.chars().count() as f32 {
                return full;
            }
            if self.long_title && capacity >= 7. {
                return "工作區顯示設定";
            }
        } else if available >= 22. * full.chars().count() as f32 {
            return full;
        }
        if self.long_title && available >= 88. {
            "顯示設定"
        } else if self.long_title {
            "設定"
        } else {
            "總覽"
        }
    }

    fn shows_disabled_action(&self) -> bool {
        (!self.large_text || self.width >= 420.)
            && !(self.kind == AppBarKind::Search
                && self.width < 560.
                && self.title_alignment() == AppBarTitleAlignment::Center)
    }

    fn shows_subtitle(&self) -> bool {
        if self.contextual {
            false
        } else {
            match self.kind {
                AppBarKind::Small | AppBarKind::CenterAligned => self.small_subtitle,
                AppBarKind::MediumFlexible | AppBarKind::LargeFlexible => self.subtitle,
                AppBarKind::Search => false,
            }
        }
    }

    fn bar_content(&self, theme: &Theme, contrast: DisplayContrast) -> AppBarContent<Message> {
        let icon = |id, label, glyph, disabled, event| {
            theme.app_bar_icon_button(id, label, glyph, disabled, app(event))
        };
        if self.contextual {
            return AppBarContent {
                leading: Some(
                    theme
                        .app_bar_leading_icon_button(
                            "app-bar-demo-context-close",
                            "取消選取",
                            "×",
                            false,
                            app(AppBarEvent::SelectContext(false)),
                        )
                        .restore_focus_on_removal(CONTEXT),
                ),
                actions: vec![icon(
                    "app-bar-demo-context-action",
                    "套用選取",
                    "✓",
                    false,
                    AppBarEvent::SelectContext(false),
                )
                .restore_focus_on_removal(CONTEXT)],
                search: None,
            };
        }
        let back = if self.rtl { "→" } else { "←" };
        let mut actions = vec![icon(
            "app-bar-demo-action",
            "重新整理",
            "↻",
            false,
            AppBarEvent::Action,
        )];
        if self.shows_disabled_action() {
            actions.push(icon(
                "app-bar-demo-disabled",
                "尚未開放",
                "…",
                true,
                AppBarEvent::Action,
            ));
        }
        let search_label = "搜尋工作區";
        let visible_search_label = if self.width < 420. && self.large_text
            || self.width < 560. && self.title_alignment() == AppBarTitleAlignment::Center
        {
            "搜尋"
        } else {
            search_label
        };
        let leading = if self.kind == AppBarKind::Search {
            icon(LEADING, "返回元件總覽", back, false, AppBarEvent::Back)
        } else {
            theme.app_bar_leading_icon_button(
                LEADING,
                "返回元件總覽",
                back,
                false,
                app(AppBarEvent::Back),
            )
        };
        AppBarContent {
            leading: Some(leading.restore_focus_on_removal(SHOW)),
            actions,
            search: (self.kind == AppBarKind::Search).then(|| {
                theme
                    .app_bar_search_entry_with_options(
                        AppBarSearchEntryOptions {
                            id: ENTRY,
                            label: search_label,
                            visible_label: visible_search_label,
                            direction: self.direction(),
                            alignment: self.title_alignment(),
                            scrolled: self.scroll.scrolled(),
                        },
                        contrast,
                        app(AppBarEvent::OpenSearch),
                    )
                    .disclosure_expanded(self.search_open)
            }),
        }
    }

    fn controls(&self, theme: &Theme, dark: bool) -> View<Message> {
        use AppBarKind::{CenterAligned, LargeFlexible, MediumFlexible, Search, Small};
        use AppBarScrollBehavior::{EnterAlways, ExitUntilCollapsed, Pinned};
        let control = |id, label, selected, event| {
            theme
                .segmented_button(id, label, choice(selected), app(event))
                .accessible_activation()
        };
        let variant =
            |id, label, kind| control(id, label, self.kind == kind, AppBarEvent::Kind(kind));
        let behavior = |id, label, mode| {
            control(
                id,
                label,
                self.behavior == mode,
                AppBarEvent::Behavior(mode),
            )
        };
        let mut variants = vec![
            variant("app-bar-demo-small", "小型", Small),
            variant("app-bar-demo-center", "置中", CenterAligned),
            variant("app-bar-demo-medium", "中型", MediumFlexible),
            variant("app-bar-demo-large", "大型", LargeFlexible),
            variant("app-bar-demo-search", "搜尋", Search),
        ];
        let more_variants = (self.width < 560.).then(|| theme.row(variants.split_off(3)));
        let tools = theme.row([
            theme
                .tonal_button(BACK, "返回", app(AppBarEvent::Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            theme.switch("theme", "深色", choice(dark), Message::Theme),
            control(
                "app-bar-demo-rtl",
                "右至左",
                self.rtl,
                AppBarEvent::Direction,
            ),
            control(
                "app-bar-demo-scale",
                "大字",
                self.large_text,
                AppBarEvent::TextScale,
            ),
        ]);
        let flexible = self.options().collapse_distance() > 0.;
        let mut behaviors = vec![behavior("app-bar-demo-pinned", "固定", Pinned)];
        if self.supports_hiding() {
            behaviors.push(control(
                HIDE_ON_SCROLL,
                "捲動時隱藏",
                self.hide_on_scroll,
                AppBarEvent::HideOnScroll,
            ));
        }
        if flexible {
            behaviors.extend([
                behavior("app-bar-demo-enter-always", "反向展開", EnterAlways),
                behavior(
                    "app-bar-demo-exit-until-collapsed",
                    "頂端展開",
                    ExitUntilCollapsed,
                ),
            ]);
        }
        let mut children = vec![tools, theme.row(variants)];
        children.extend(more_variants);
        children.push(theme.row(behaviors));
        if !self.contextual {
            let mut title_controls = Vec::new();
            if self.kind != AppBarKind::Search {
                title_controls.push(control(
                    "app-bar-demo-long-title",
                    "長標題",
                    self.long_title,
                    AppBarEvent::LongTitle,
                ));
                title_controls.push(theme.switch(
                    "app-bar-demo-subtitle",
                    "副標題",
                    choice(self.shows_subtitle()),
                    app(AppBarEvent::Subtitle),
                ));
            }
            if self.kind != AppBarKind::CenterAligned {
                title_controls.push(control(
                    "app-bar-demo-center-title",
                    "文字置中",
                    self.center_title,
                    AppBarEvent::AlignTitle,
                ));
            }
            let compact_alignment = (self.width < 560. && title_controls.len() > 2)
                .then(|| theme.row(title_controls.split_off(2)));
            children.push(theme.row(title_controls));
            children.extend(compact_alignment);
            if flexible {
                children.push(
                    theme.row([theme
                        .tonal_button(
                            "app-bar-demo-preview",
                            if self.scroll.collapse() > 0. {
                                "展開"
                            } else {
                                "收合"
                            },
                            app(AppBarEvent::Preview),
                        )
                        .accessible_activation()]),
                );
            }
        }
        View::new(Node::new(Role::Group, "應用列設定").styled(Style::column().padding(6.).gap(4.)))
            .children(children)
    }

    fn scroll_view(
        &self,
        theme: &Theme,
        options: AppBarOptions<'_>,
        controls: Option<View<Message>>,
    ) -> View<Message> {
        let contents = (0..24).map(|row| {
            let title = ["設計紀錄", "測試結果", "發佈進度"][row % 3];
            let mut items = vec![theme.heading(&format!("app-bar-demo-row-title-{row}"), title)];
            if row == 0 {
                items.push(
                    theme.row([theme
                        .tonal_button(
                            CONTEXT,
                            "選取設計紀錄",
                            app(AppBarEvent::SelectContext(true)),
                        )
                        .accessible_activation()]),
                );
            }
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("app-bar-demo-row-{row}"))
                    .styled(
                        Style::column()
                            .padding(12.)
                            .gap(4.)
                            .background(theme.colors.surface_container_low),
                    ),
            )
            .children(items)
        });
        let status = match self.selected {
            Some(label) => format!("目前項目 {label}"),
            None => format!("重新整理 {} 次", self.actions),
        };
        let motion = self.scroll;
        let behavior = self.behavior;
        let distance = if self.hiding() {
            self.visibility.height().unwrap_or(0.)
        } else {
            options.collapse_distance()
        };
        let content = View::new(
            Node::new(Role::Group, "工作區內容")
                .id(SCROLL)
                .styled(Style::column().height(Length::Px(0.)).grow(1.).clip(true)),
        )
        .children([View::new(
            Node::new(Role::Group, "").styled(Style::column().padding(8.).gap(6.)),
        )
        .children(
            controls
                .into_iter()
                .chain(std::iter::once(theme.text("app-bar-demo-status", status)))
                .chain(contents),
        )])
        .accessibility_scroll_pages();
        if behavior == AppBarScrollBehavior::Pinned {
            content.vertical_touch_scroll()
        } else {
            content.on_vertical_scroll(move |event| {
                motion.apply(event, behavior, distance, |update| {
                    app(AppBarEvent::Scroll(update))
                })
            })
        }
    }

    fn search_view(&self, theme: &Theme) -> Option<View<Message>> {
        if !self.search_open && self.search_motion.progress() == 0. {
            return None;
        }
        let viewport = self.viewport();
        let mut anchor = self.search_anchor;
        if self.search_request == Some(false) {
            // Keep painting the inert view while a resize invalidates its
            // previous entry. The next layout supplies the real exit target.
            anchor = anchor
                .filter(|bounds| bounds.intersect(viewport) == *bounds)
                .or(Some(viewport));
        }
        let matches: Vec<_> = RESULTS
            .into_iter()
            .filter(|(_, label)| label.contains(self.query.trim()))
            .map(|(id, label)| {
                theme
                    .tonal_button(id, label, app(AppBarEvent::Select(label)))
                    .accessible_activation()
            })
            .collect();
        let results = if matches.is_empty() {
            vec![theme.text("app-bar-demo-search-empty", "找不到相符的項目")]
        } else {
            matches
        };
        theme.app_bar_search_view_with_motion(
            AppBarSearchOptions {
                id: SEARCH,
                title: "搜尋工作區",
                input_label: "搜尋內容",
                close_label: "關閉搜尋",
                clear_label: "清除搜尋",
                query: &self.query,
                direction: self.direction(),
            },
            AppBarSearchContent {
                results: View::new(
                    Node::new(Role::Group, "").styled(Style::column().padding(12.).gap(8.)),
                )
                .children(results),
                on_close: app(AppBarEvent::CloseSearch),
                on_clear: app(AppBarEvent::Query(String::new())),
            },
            |query| app(AppBarEvent::Query(query)),
            AppBarSearchTransition {
                open: self.search_open,
                anchor,
                viewport,
                motion: &self.search_motion,
                restore_focus_to: Some(BACK),
            },
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, theme: &Theme) -> serde_json::Value {
        let kind = match self.kind {
            AppBarKind::Small => "small",
            AppBarKind::CenterAligned => "center",
            AppBarKind::MediumFlexible => "medium",
            AppBarKind::LargeFlexible => "large",
            AppBarKind::Search => "search",
        };
        let behavior = match self.behavior {
            AppBarScrollBehavior::Pinned => "pinned",
            AppBarScrollBehavior::EnterAlways => "enter-always",
            AppBarScrollBehavior::ExitUntilCollapsed => "exit-until-collapsed",
        };
        serde_json::json!({
            "kind": kind, "behavior": behavior, "collapse": self.scroll.collapse(),
            "scrolled": self.scroll.scrolled(), "body_offset": self.body_offset,
            "rtl": self.rtl, "text_scale": self.text_scale(), "subtitle": self.shows_subtitle(),
            "center_title": self.title_alignment() == AppBarTitleAlignment::Center,
            "long_title": self.long_title,
            "search_open": self.search_open, "search_progress": self.search_motion.progress(),
            "query": self.query, "actions": self.actions,
            "hide_on_scroll": self.hide_on_scroll, "visible_fraction": self.visible_fraction(),
            "full_bar_height": self.visibility.height(),
            "search_selections": self.search_selections, "selected": self.selected,
            "contextual": self.contextual, "surface": theme.colors.surface,
            "scrolled_surface": theme.colors.surface_container,
        })
    }
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}

fn app(event: AppBarEvent) -> Message {
    Message::AppBar(event)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gallery;
    use surface_app::{Event, Runtime};
    use surface_wgpu::TextSystem;

    const VIEW: &str = "app-bar-demo-search-view";
    const INPUT: &str = "app-bar-demo-search-input";
    const HEIGHT: f32 = 760.;

    fn draw(runtime: &mut Runtime<Gallery>, fonts: &mut TextSystem, width: f32) {
        runtime.render_extended(width, HEIGHT, fonts).unwrap();
    }

    fn bounds(runtime: &Runtime<Gallery>, id: &str) -> Rect {
        let id = runtime.dom().by_id(id).unwrap();
        runtime.computed().unwrap().nodes[id.index()].bounds
    }

    fn search_bar(runtime: &mut Runtime<Gallery>, fonts: &mut TextSystem, width: f32) {
        draw(runtime, fonts, width);
        for id in ["section-1", SHOW, "app-bar-demo-search"] {
            assert!(runtime.activate(id).unwrap(), "{id}");
            draw(runtime, fonts, width);
        }
        draw(runtime, fonts, width);
    }

    fn draw_transition(runtime: &mut Runtime<Gallery>, fonts: &mut TextSystem, width: f32) {
        draw(runtime, fonts, width);
        if runtime.focused() != Some(INPUT) {
            assert!(runtime.needs_frame());
            draw(runtime, fonts, width);
        }
        assert_eq!(runtime.focused(), Some(INPUT));
    }

    #[test]
    fn search_opens_from_the_current_entry_after_consecutive_resizes() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        let mut fonts = TextSystem::default();
        runtime.set_time(100.);
        search_bar(&mut runtime, &mut fonts, 420.);
        let narrow_entry = bounds(&runtime, ENTRY);

        draw(&mut runtime, &mut fonts, 700.);
        draw(&mut runtime, &mut fonts, 960.);
        let current_entry = bounds(&runtime, ENTRY);
        assert_ne!(current_entry, narrow_entry);

        assert!(runtime.activate(ENTRY).unwrap());
        draw_transition(&mut runtime, &mut fonts, 960.);
        assert_eq!(bounds(&runtime, VIEW), current_entry);
    }

    #[test]
    fn search_closes_toward_the_entry_in_the_resized_viewport() {
        for (before, after) in [(420., 960.), (960., 420.)] {
            let mut runtime = Runtime::new(Gallery::default()).unwrap();
            let mut fonts = TextSystem::default();
            runtime.set_time(100.);
            search_bar(&mut runtime, &mut fonts, before);
            assert!(runtime.activate(ENTRY).unwrap());
            draw_transition(&mut runtime, &mut fonts, before);
            runtime.set_time(1100.);
            draw(&mut runtime, &mut fonts, before);

            draw(&mut runtime, &mut fonts, after);
            let current_entry = bounds(&runtime, ENTRY);
            assert!(runtime.dispatch(Event::Cancel).unwrap());
            assert_eq!(runtime.focused(), Some(ENTRY));
            for _ in 0..2 {
                draw(&mut runtime, &mut fonts, after);
                assert_eq!(bounds(&runtime, VIEW), Rect::new(0., 0., after, HEIGHT));
            }
            assert_eq!(runtime.focused(), Some(ENTRY));

            runtime.set_time(1164.);
            draw(&mut runtime, &mut fonts, after);
            let closing = bounds(&runtime, VIEW);
            assert!(closing.y > 0. && closing.height < HEIGHT);
            let position_fraction = closing.x / current_entry.x;
            let expected_width = after + (current_entry.width - after) * position_fraction;
            assert!(
                (closing.width - expected_width).abs() <= 2.,
                "closing from {closing:?} toward {current_entry:?}"
            );
            runtime.set_time(2100.);
            draw(&mut runtime, &mut fonts, after);
            assert!(runtime.dom().by_id(VIEW).is_none());
            assert_eq!(runtime.focused(), Some(ENTRY));
        }
    }

    #[test]
    fn escape_cancels_search_during_layout() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        let mut fonts = TextSystem::default();
        runtime.set_time(100.);
        search_bar(&mut runtime, &mut fonts, 420.);

        draw(&mut runtime, &mut fonts, 960.);
        assert!(runtime.activate(ENTRY).unwrap());
        draw(&mut runtime, &mut fonts, 960.);
        assert!(runtime.dom().by_id(VIEW).is_none());
        assert!(runtime.needs_frame());
        assert!(runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap());
        let focused = runtime.focused().unwrap().to_owned();
        assert_ne!(focused, ENTRY);
        assert!(runtime.dispatch(Event::Cancel).unwrap());
        draw(&mut runtime, &mut fonts, 960.);
        draw(&mut runtime, &mut fonts, 960.);
        assert!(runtime.dom().by_id(VIEW).is_none());
        assert_eq!(runtime.focused(), Some(focused.as_str()));
    }

    #[test]
    fn selecting_a_result_disables_the_search_view_while_waiting_for_layout() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        let mut fonts = TextSystem::default();
        runtime.set_time(100.);
        search_bar(&mut runtime, &mut fonts, 420.);
        assert!(runtime.activate(ENTRY).unwrap());
        draw_transition(&mut runtime, &mut fonts, 420.);
        runtime.set_time(1100.);
        draw(&mut runtime, &mut fonts, 420.);

        let result = RESULTS[0].0;
        assert!(runtime.activate(result).unwrap());
        assert!(runtime.activate(result).is_err());
        assert_eq!(runtime.app().app_bar_demo.search_selections, 1);
        assert_eq!(runtime.focused(), Some(ENTRY));
    }

    #[test]
    fn contextual_selection_cancels_search_during_layout() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        let mut fonts = TextSystem::default();
        runtime.set_time(100.);
        search_bar(&mut runtime, &mut fonts, 420.);
        assert!(runtime.activate(ENTRY).unwrap());
        draw(&mut runtime, &mut fonts, 420.);

        assert!(runtime.activate(CONTEXT).unwrap());
        draw(&mut runtime, &mut fonts, 420.);
        draw(&mut runtime, &mut fonts, 420.);
        assert!(runtime.dom().by_id(VIEW).is_none());
        assert!(runtime.app().app_bar_demo.contextual);
    }

    #[test]
    fn search_with_reduced_motion_uses_the_resized_viewport_on_the_first_frame() {
        let mut runtime = Runtime::new(Gallery::default()).unwrap();
        let mut fonts = TextSystem::default();
        runtime.set_time(100.);
        search_bar(&mut runtime, &mut fonts, 420.);
        runtime.set_reduced_motion(true);

        draw(&mut runtime, &mut fonts, 960.);
        assert!(runtime.activate(ENTRY).unwrap());
        draw(&mut runtime, &mut fonts, 960.);
        assert_eq!(runtime.focused(), Some(INPUT));
        assert_eq!(bounds(&runtime, VIEW), Rect::new(0., 0., 960., HEIGHT));
    }
}
