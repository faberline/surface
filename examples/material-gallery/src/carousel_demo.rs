use surface::{Align, Color, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, DisplayContrast, FocusNavigation, View};
use surface_material::{
    shape::LayoutDirection, ButtonKind, CarouselControlOptions, CarouselInput, CarouselItem,
    CarouselKind, CarouselLayout, CarouselNavigationOptions, CarouselOptions, CarouselOrientation,
    CarouselPaginationOptions, CarouselState, ChipKind, ChoiceState, Theme,
};

use crate::{list_media_demo::Asset, Message};

pub(crate) const SECTION: usize = 1;
const SHOW: &str = "carousel-demo-show";
const BACK: &str = "carousel-demo-back";
const TRACK: &str = "carousel-track";
const SHOW_ALL: &str = "carousel-show-all";
const LIST_BACK: &str = "carousel-show-all-back";
const PAGINATION: &str = "carousel-pagination";
const TITLES: [&str; 12] = [
    "山野", "海灣", "森林", "沙丘", "湖畔", "夜空", "草原", "瀑布", "雪峰", "峽谷", "島嶼", "稻田",
];
const ASPECT_RATIOS: [f32; 12] = [
    9. / 16.,
    16. / 9.,
    1.,
    4. / 3.,
    2. / 3.,
    3. / 2.,
    1.,
    4. / 3.,
    2. / 3.,
    1.,
    3. / 2.,
    16. / 9.,
];
const STANDARD_ITEM_COUNT: usize = 6;
const PAGINATION_DISABLED_ITEM: usize = 3;
const VARIANTS: [(CarouselKind, &str, &str, &str); 6] = [
    (
        CarouselKind::MultiBrowse,
        "multi-browse",
        "多項瀏覽",
        "多項",
    ),
    (CarouselKind::Uncontained, "uncontained", "自由捲動", "自由"),
    (
        CarouselKind::UncontainedMultiAspectRatio,
        "mixed",
        "混合比例",
        "混合",
    ),
    (CarouselKind::HeroStart, "hero-start", "起點主圖", "起點"),
    (CarouselKind::HeroCenter, "hero-center", "中央主圖", "中央"),
    (CarouselKind::FullScreen, "full-screen", "全幅", "全幅"),
];

#[derive(Clone)]
pub enum CarouselEvent {
    Show,
    Back,
    Kind(CarouselKind),
    Direction,
    TextScale,
    Pagination,
    Artwork,
    Input(CarouselInput),
    FocusExit,
    OpenList,
    CloseList,
    Activate(usize),
}

pub(crate) struct CarouselDemo {
    visible: bool,
    viewport: (f32, f32),
    kind: CarouselKind,
    state: CarouselState,
    rtl: bool,
    large_text: bool,
    reduced_motion: bool,
    settling: bool,
    show_all: bool,
    pagination: bool,
    artwork: bool,
    activations: usize,
    last_activated: Option<usize>,
}

impl Default for CarouselDemo {
    fn default() -> Self {
        Self {
            visible: false,
            viewport: (960., 800.),
            kind: CarouselKind::MultiBrowse,
            state: CarouselState::default(),
            rtl: false,
            large_text: false,
            reduced_motion: false,
            settling: false,
            show_all: false,
            pagination: false,
            artwork: false,
            activations: 0,
            last_activated: None,
        }
    }
}

impl CarouselDemo {
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn leave(&mut self) {
        self.visible = false;
        self.show_all = false;
        self.state = CarouselState::default();
        self.settling = false;
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    pub(crate) fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        if self.viewport == (width, height) {
            return false;
        }
        if self.visible {
            let index = self.active();
            self.viewport = (width, height);
            self.send(CarouselInput::Focus(index));
        } else {
            self.viewport = (width, height);
        }
        self.visible
    }

    fn options(&self) -> CarouselOptions<'static> {
        let vertical = self.kind == CarouselKind::FullScreen;
        let height = if vertical {
            (self.viewport.1 * 0.57).clamp(180., 520.)
        } else {
            (self.viewport.0 * 0.43).clamp(176., 250.)
        };
        let width = if vertical {
            self.viewport.0.min((height * 0.75).floor())
        } else {
            self.viewport.0
        };
        CarouselOptions {
            id: TRACK,
            name: "風景輪播",
            kind: self.kind,
            orientation: if vertical {
                CarouselOrientation::Vertical
            } else {
                CarouselOrientation::Horizontal
            },
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            viewport: (width, height),
            preferred_item_extent: if self.viewport.0 < 520. { 190. } else { 258. },
            reduced_motion: self.reduced_motion,
        }
    }

    fn layout(&self) -> CarouselLayout {
        CarouselLayout::new(self.options(), &ASPECT_RATIOS[..self.titles().len()])
    }

    fn titles(&self) -> &[&'static str] {
        if self.pagination {
            &TITLES
        } else {
            &TITLES[..STANDARD_ITEM_COUNT]
        }
    }

    fn active(&self) -> usize {
        self.state.active_index(&self.layout()).unwrap_or(0)
    }

    fn send(&mut self, input: CarouselInput) {
        let layout = self.layout();
        self.state.apply(input, &layout);
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        if !self.visible || self.show_all {
            return AnimationUpdate::default();
        }
        let preference_changed = self.reduced_motion != frame.reduced_motion;
        self.reduced_motion = frame.reduced_motion;
        let layout = self.layout();
        let mut update = self
            .state
            .advance(frame.now_ms, self.reduced_motion, &layout);
        update.rebuild |= preference_changed;
        self.settling = update.request_next && !self.state.dragging();
        update
    }

    pub(crate) fn update(&mut self, event: CarouselEvent) {
        match event {
            CarouselEvent::Show => self.visible = true,
            CarouselEvent::Back => self.leave(),
            CarouselEvent::Kind(kind) => {
                if self.kind != kind {
                    self.kind = kind;
                    self.state = CarouselState::default();
                    self.settling = false;
                }
            }
            CarouselEvent::Direction => {
                let active = self.active();
                self.rtl = !self.rtl;
                self.send(CarouselInput::Focus(active));
            }
            CarouselEvent::TextScale => self.large_text = !self.large_text,
            CarouselEvent::Pagination => {
                let active = self.active();
                self.pagination = !self.pagination;
                if self.pagination
                    && !matches!(
                        self.kind,
                        CarouselKind::HeroStart
                            | CarouselKind::HeroCenter
                            | CarouselKind::FullScreen
                    )
                {
                    self.kind = CarouselKind::HeroCenter;
                }
                let count = self.titles().len();
                self.last_activated = self.last_activated.filter(|index| *index < count);
                self.send(CarouselInput::Focus(active.min(count - 1)));
                self.settling = false;
            }
            CarouselEvent::Artwork => self.artwork = !self.artwork,
            CarouselEvent::Input(input) => self.send(input),
            CarouselEvent::FocusExit => {}
            CarouselEvent::OpenList => {
                self.send(CarouselInput::Focus(self.active()));
                self.show_all = true;
                self.settling = false;
            }
            CarouselEvent::CloseList => self.show_all = false,
            CarouselEvent::Activate(index) => {
                self.activations += 1;
                self.last_activated = Some(index);
                self.send(CarouselInput::Focus(index));
                self.show_all = false;
            }
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        theme
            .button_with(
                SHOW,
                "輪播",
                ButtonKind::Outlined,
                false,
                app(CarouselEvent::Show),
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
        if self.show_all {
            return self.list(theme);
        }
        let options = self.options();
        let titles = self.titles();
        let items: Vec<_> = titles
            .iter()
            .enumerate()
            .map(|(index, title)| CarouselItem {
                id: card_id(index),
                label: item_name(index, title, titles.len()),
                aspect_ratio: ASPECT_RATIOS[index],
                content: if self.artwork {
                    self.artwork_scene(theme, index)
                } else {
                    self.scene(theme, index, title)
                },
                on_activate: app(CarouselEvent::Activate(index)),
                disabled: self.pagination && index == PAGINATION_DISABLED_ITEM,
            })
            .collect();
        let layout = CarouselLayout::for_items(options, &items);
        let pagination = if self.pagination {
            theme.carousel_pagination_with_display_contrast(
                &layout,
                &self.state,
                &items,
                CarouselPaginationOptions {
                    id: PAGINATION,
                    label: "選擇輪播項目",
                },
                contrast,
                |input| app(CarouselEvent::Input(input)),
            )
        } else {
            None
        };
        let focus_exit = |id: &str| FocusNavigation {
            target: id.to_owned(),
            message: app(CarouselEvent::FocusExit),
        };
        let track = theme.carousel_with_navigation(
            options,
            &layout,
            &self.state,
            items,
            CarouselNavigationOptions {
                controls: Some(CarouselControlOptions {
                    previous_id: "carousel-hero-prev",
                    previous_label: "上一張",
                    next_id: "carousel-hero-next",
                    next_label: "下一張",
                }),
                focus_above: Some(focus_exit("carousel-large-text")),
                focus_below: Some(focus_exit(SHOW_ALL)),
                contrast,
            },
            |input| app(CarouselEvent::Input(input)),
        );
        let content = if self.kind == CarouselKind::FullScreen {
            let preview = View::new(
                Node::new(Role::Group, "")
                    .id("carousel-portrait-preview")
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .align(Align::Center)
                            .gap(4.),
                    ),
            )
            .children(
                [
                    theme.text("carousel-portrait-caption", "直向裝置預覽"),
                    track,
                ]
                .into_iter()
                .chain(pagination),
            );
            vec![preview]
        } else {
            std::iter::once(track).chain(pagination).collect()
        };
        Self::page(theme, "carousel-demo-page", "風景輪播").children([
            self.header(theme, dark),
            View::new(
                Node::new(Role::Group, "")
                    .id("carousel-demo-scroll")
                    .styled(
                        Style::column()
                            .height(Length::Px(0.))
                            .grow(1.)
                            .gap(8.)
                            .clip(true),
                    ),
            )
            .accessibility_scroll_pages()
            .children(
                content
                    .into_iter()
                    .chain([
                        self.controls(theme),
                        self.variants(theme),
                        self.pagination_option(theme),
                    ])
                    .chain(self.artwork.then(|| {
                        theme.text(
                            "carousel-artwork-credit",
                            "照片：NASA（AS17-148-22727、ISS042-E-170757）",
                        )
                    })),
            ),
        ])
    }

    fn page(theme: &Theme, id: &str, name: &str) -> View<Message> {
        View::new(
            Node::new(Role::Window, name).id(id).styled(
                Style::column()
                    .height(Length::Percent(1.))
                    .background(theme.colors.surface),
            ),
        )
    }

    fn row(&self, name: &str) -> View<Message> {
        let mut row = Node::new(Role::Group, name).styled(
            Style::row()
                .align(Align::Center)
                .padding(8.)
                .gap(8.)
                .wrap(true),
        );
        if self.rtl {
            row = row.reverse_row();
        }
        View::new(row)
    }

    fn header(&self, theme: &Theme, dark: bool) -> View<Message> {
        let toggle = |id, label, selected, message| {
            theme
                .chip(id, label, ChipKind::Filter, choice(selected), message, None)
                .accessible_activation()
        };
        self.row("輪播設定").children([
            theme
                .tonal_button(BACK, "返回", app(CarouselEvent::Back))
                .restore_focus_on_removal(SHOW)
                .accessible_activation(),
            toggle("carousel-theme", "深色", dark, Message::Theme),
            toggle(
                "carousel-direction",
                "RTL",
                self.rtl,
                app(CarouselEvent::Direction),
            ),
            toggle(
                "carousel-large-text",
                "大字",
                self.large_text,
                app(CarouselEvent::TextScale),
            ),
        ])
    }

    fn controls(&self, theme: &Theme) -> View<Message> {
        let active = self.active();
        let mut controls = Vec::new();
        if self.kind != CarouselKind::FullScreen {
            controls.push(
                theme
                    .tonal_button(SHOW_ALL, "顯示全部", app(CarouselEvent::OpenList))
                    .restore_focus_on_removal(LIST_BACK)
                    .accessible_activation(),
            );
        }
        controls.push(theme.text(
            "carousel-position",
            format!("{} / {}", active + 1, self.titles().len()),
        ));
        if let Some(index) = self.last_activated {
            controls.push(View::new(
                Node::new(Role::Status, "")
                    .id("carousel-selection")
                    .text(format!("已選取{}", TITLES[index]))
                    .styled(Style::column().foreground(theme.colors.on_surface)),
            ));
        }
        self.row("輪播導覽").children(controls)
    }

    fn variants(&self, theme: &Theme) -> View<Message> {
        let compact = self.large_text && self.viewport.0 < 440.;
        self.row("輪播版型")
            .children(VARIANTS.iter().map(|&(kind, slug, label, short)| {
                theme
                    .chip(
                        &format!("carousel-{slug}"),
                        if compact { short } else { label },
                        ChipKind::Filter,
                        choice(self.kind == kind),
                        app(CarouselEvent::Kind(kind)),
                        None,
                    )
                    .accessible_activation()
            }))
    }

    fn pagination_option(&self, theme: &Theme) -> View<Message> {
        self.row("").children([
            theme
                .chip(
                    "carousel-show-pagination",
                    "分頁圓點",
                    ChipKind::Filter,
                    choice(self.pagination),
                    app(CarouselEvent::Pagination),
                    None,
                )
                .accessible_activation(),
            theme
                .chip(
                    "carousel-artwork-toggle",
                    "照片",
                    ChipKind::Filter,
                    choice(self.artwork),
                    app(CarouselEvent::Artwork),
                    None,
                )
                .accessible_activation(),
        ])
    }

    fn list(&self, theme: &Theme) -> View<Message> {
        let back = theme
            .tonal_button(LIST_BACK, "返回輪播", app(CarouselEvent::CloseList))
            .accessible_activation();
        let titles = self.titles();
        let mut items = Vec::with_capacity(titles.len());
        for (index, title) in titles.iter().enumerate() {
            let id = format!("carousel-list-{index}");
            let disabled = self.pagination && index == PAGINATION_DISABLED_ITEM;
            let button = theme
                .button_with(
                    &id,
                    &item_name(index, title, titles.len()),
                    ButtonKind::Tonal,
                    disabled,
                    app(CarouselEvent::Activate(index)),
                )
                .accessible_activation();
            items.push(View::new(Node::new(Role::ListItem, "")).children([button]));
        }
        let list = View::new(
            Node::new(Role::List, "全部風景")
                .id("carousel-list")
                .styled(
                    Style::column()
                        .height(Length::Px(0.))
                        .grow(1.)
                        .padding(12.)
                        .gap(8.)
                        .clip(true),
                ),
        )
        .accessibility_scroll_pages()
        .children(items);
        Self::page(theme, "carousel-list-page", "全部風景")
            .children([self.row("全部風景").children([back]), list])
            .restore_focus_in_subtree_on_removal(SHOW_ALL)
    }

    fn artwork_scene(&self, theme: &Theme, index: usize) -> View<Message> {
        // To inspect: open 輪播, enable 照片, then choose 深色 or RTL.
        // Items 0, 1 and 2 use the probe, Earth and New Zealand, respectively.
        // The image is intentionally rectangular. The Carousel owns the clip.
        // The probe contains opaque, translucent, and crop-only color bands.
        let image = match index % 3 {
            0 => Asset::Probe,
            1 => Asset::Earth,
            _ => Asset::Poster,
        };
        let corner = index.is_multiple_of(3).then(|| {
            View::new(
                Node::new(Role::Text, "")
                    .id(format!("carousel-artwork-corner-{index}"))
                    .text("照片")
                    .styled(
                        Style::column()
                            .padding(4.)
                            .foreground(theme.colors.on_primary)
                            .background(theme.colors.primary),
                    ),
            )
        });
        View::new(
            Node::new(Role::Group, "")
                .id(format!("carousel-artwork-{index}"))
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .background(theme.colors.surface),
                )
                .raster_image(image.image().clone()),
        )
        .children(corner)
        .without_interaction(None)
    }

    fn scene(&self, theme: &Theme, index: usize, title: &str) -> View<Message> {
        let colors = &theme.colors;
        let (background, foreground, accent) = [
            (
                colors.primary_container,
                colors.on_primary_container,
                colors.primary,
            ),
            (
                Color::rgb(177, 228, 234),
                Color::rgb(12, 52, 63),
                Color::rgb(22, 111, 130),
            ),
            (
                Color::rgb(186, 226, 191),
                Color::rgb(17, 55, 33),
                Color::rgb(47, 119, 65),
            ),
            (
                Color::rgb(246, 211, 163),
                Color::rgb(77, 43, 22),
                Color::rgb(149, 82, 33),
            ),
            (
                colors.tertiary_container,
                colors.on_tertiary_container,
                colors.tertiary,
            ),
            (
                Color::rgb(57, 64, 108),
                Color::rgb(231, 230, 255),
                Color::rgb(174, 184, 255),
            ),
        ][index % STANDARD_ITEM_COUNT];
        let disc = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Percent(0.42))
                    .height(Length::Percent(0.36))
                    .background(accent)
                    .radius(32.),
            ),
        );
        let caption = View::new(
            Node::new(Role::Text, "")
                .text(title)
                .styled(Style::column().font_size(18.).foreground(foreground)),
        );
        View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .height(Length::Percent(1.))
                    .align(Align::Center)
                    .justify(Align::Center)
                    .gap(8.)
                    .radius(if self.kind == CarouselKind::FullScreen {
                        0.
                    } else {
                        28.
                    })
                    .background(background),
            ),
        )
        .children([disc, caption])
        .without_interaction(None)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(
        &self,
        runtime: &surface_app::Runtime<crate::Gallery>,
    ) -> serde_json::Value {
        use serde_json::json;

        let items: Vec<_> = self
            .titles()
            .iter()
            .enumerate()
            .map(|(i, title)| {
                let id = card_id(i);
                let geometry = runtime
                    .dom()
                    .by_id(&id)
                    .and_then(|node| runtime.computed()?.nodes.get(node.index()));
                let bounds = geometry.map(|node| {
                    let rect = node.bounds;
                    [rect.x, rect.y, rect.width, rect.height]
                });
                let visible = geometry.is_some_and(|node| {
                    let visible = node.bounds.intersect(node.clip);
                    visible.width > 0. && visible.height > 0.
                });
                json!({
                    "id": id,
                    "label": *title,
                    "bounds": bounds,
                    "visible": visible,
                    "aspect_ratio": ASPECT_RATIOS[i],
                })
            })
            .collect();
        let variant = VARIANTS
            .iter()
            .find(|(kind, ..)| *kind == self.kind)
            .map(|(_, slug, ..)| *slug);
        json!({
            "open": self.visible,
            "variant": variant,
            "active": self.active(),
            "offset": self.state.offset(),
            "activations": self.activations,
            "last_activated": self.last_activated,
            "show_all": self.show_all,
            "pagination": self.pagination,
            "artwork": self.artwork,
            "items": items,
            "dragging": self.state.dragging(),
            "settling": self.settling,
            "reduced_motion": self.reduced_motion,
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
        })
    }
}

fn app(event: CarouselEvent) -> Message {
    Message::Carousel(event)
}

fn choice(selected: bool) -> ChoiceState {
    ChoiceState {
        selected,
        disabled: false,
    }
}

fn card_id(index: usize) -> String {
    format!("carousel-card-{index}")
}

fn item_name(index: usize, title: &str, count: usize) -> String {
    format!("{title}，第 {} 張，共 {} 張", index + 1, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_screen_slide_fills_a_portrait_preview() {
        let mut demo = CarouselDemo::default();
        demo.update(CarouselEvent::Show);
        demo.update(CarouselEvent::Kind(CarouselKind::FullScreen));
        for (width, height) in [(960., 760.), (320., 580.), (320., 240.)] {
            demo.viewport_changed(width, height);
            let (preview_width, preview_height) = demo.options().viewport;
            assert!(preview_width < preview_height);
            assert!(preview_width <= width);
            assert_eq!(
                demo.layout().slots(0.)[0].bounds,
                surface::Rect::new(0., 0., preview_width, preview_height)
            );
        }
    }

    #[test]
    fn artwork_toggle_keeps_carousel_options_and_selection() {
        let mut demo = CarouselDemo::default();
        demo.update(CarouselEvent::Show);
        demo.update(CarouselEvent::Kind(CarouselKind::HeroCenter));
        demo.update(CarouselEvent::Direction);
        demo.update(CarouselEvent::TextScale);
        demo.update(CarouselEvent::Pagination);
        demo.update(CarouselEvent::Activate(2));
        let before = (
            demo.kind,
            demo.rtl,
            demo.large_text,
            demo.pagination,
            demo.active(),
            demo.activations,
            demo.last_activated,
        );
        demo.update(CarouselEvent::Artwork);
        assert!(demo.artwork);
        assert_eq!(
            before,
            (
                demo.kind,
                demo.rtl,
                demo.large_text,
                demo.pagination,
                demo.active(),
                demo.activations,
                demo.last_activated
            )
        );
        demo.update(CarouselEvent::Artwork);
        assert!(!demo.artwork);
        assert_eq!(
            before,
            (
                demo.kind,
                demo.rtl,
                demo.large_text,
                demo.pagination,
                demo.active(),
                demo.activations,
                demo.last_activated
            )
        );
    }

    #[test]
    fn artwork_uses_the_existing_offline_images_and_alpha_probe() {
        assert_eq!(
            (Asset::Earth.image().width(), Asset::Earth.image().height()),
            (160, 160)
        );
        assert_eq!(
            (
                Asset::Poster.image().width(),
                Asset::Poster.image().height()
            ),
            (216, 144)
        );
        let probe = Asset::Probe.image();
        assert_eq!((probe.width(), probe.height()), (96, 48));
        assert!(probe
            .rgba8()
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] == 128));
    }
}
