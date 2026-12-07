use std::sync::OnceLock;

use surface::{Align, Insets, Length, Node, RasterImage, Role, Style, TextAlignment};
use surface_app::{DisplayContrast, VerticalDrag, VerticalDragSession, View};
use surface_material::{
    shape::{self, LayoutDirection},
    typography, ButtonKind, CardAction, CardContent, CardInteraction, CardKind, ChipKind,
    ChoiceState, MaterialCardOptions, Theme,
};

use crate::Message;

pub(crate) const SECTION: usize = 3;
const SHOW: &str = "card-demo-show";
const BACK: &str = "card-demo-back";
const SCROLL: &str = "card-demo-scroll";
const PRIMARY: &str = "card-primary";
const SECONDARY: &str = "card-secondary";
const DISABLED: &str = "card-disabled";
const MOVE: &str = "card-move";
const TOGGLE: &str = "card-toggle-mode";
const DISABLE: &str = "card-disable";
const ARTWORK_FIXTURE: &str = "card-artwork-fixture-toggle";
const ARTWORK_BACK: &str = "card-artwork-fixture-back";
const ARTWORK_THEME: &str = "card-artwork-theme";
const ARTWORK_DIRECTION: &str = "card-artwork-direction";
const ARTWORK_LARGE_TEXT: &str = "card-artwork-large-text";
const ARTWORK_SCROLL: &str = "card-artwork-demo-scroll";
const FILLED_ARTWORK: &str = "card-artwork-filled";
const ELEVATED_ARTWORK: &str = "card-artwork-elevated";
const OUTLINED_ARTWORK: &str = "card-artwork-outlined";
const MOVE_THRESHOLD: f32 = 64.;
const PREVIEW_LIMIT: f32 = 104.;
const CARD_GAP: f32 = 8.;
const KINDS: [(CardKind, &str, &str); 3] = [
    (CardKind::Elevated, "elevated", "浮起"),
    (CardKind::Filled, "filled", "填色"),
    (CardKind::Outlined, "outlined", "描邊"),
];

#[derive(Clone, Copy)]
enum CardArtworkAsset {
    Earth,
    Poster,
    Probe,
}

impl CardArtworkAsset {
    fn image(self) -> &'static RasterImage {
        static EARTH: OnceLock<RasterImage> = OnceLock::new();
        static POSTER: OnceLock<RasterImage> = OnceLock::new();
        static PROBE: OnceLock<RasterImage> = OnceLock::new();
        match self {
            Self::Earth => EARTH.get_or_init(|| {
                let pixels = include_bytes!("../assets/list-media/blue-marble-160x160.rgba");
                RasterImage::new(160, 160, pixels.as_slice()).expect("embedded Blue Marble RGBA")
            }),
            Self::Poster => POSTER.get_or_init(|| {
                let pixels = include_bytes!("../assets/list-media/new-zealand-poster-216x144.rgba");
                RasterImage::new(216, 144, pixels.as_slice())
                    .expect("embedded New Zealand poster RGBA")
            }),
            Self::Probe => PROBE.get_or_init(crop_card_probe),
        }
    }
}

fn crop_card_probe() -> RasterImage {
    // A square frame shows the middle 48 source pixels, not the outside bands.
    let mut rgba = Vec::with_capacity(96 * 48 * 4);
    for y in 0..48 {
        for x in 0..96 {
            let color = match (x, y) {
                (0..24, _) => [231, 32, 176, 255],
                (72..96, _) => [255, 167, 16, 255],
                (24..48, 0..24) => [19, 190, 82, 255],
                (48..72, 0..24) => [27, 91, 238, 255],
                (24..48, _) => [239, 23, 64, 128],
                _ => [250, 205, 41, 255],
            };
            rgba.extend(color);
        }
    }
    RasterImage::new(96, 48, rgba).expect("96 by 48 card probe RGBA")
}

#[derive(Clone)]
pub enum CardEvent {
    Show,
    Back,
    Kind(CardKind),
    Direction,
    TextScale,
    ToggleMode,
    Disable,
    ShowArtwork,
    ArtworkBack,
    Activate,
    NestedAction,
    FilledArtworkAction,
    ElevatedArtworkAction,
    OutlinedArtworkToggle,
    Move,
    Drag(VerticalDrag),
}

pub(crate) struct CardDemo {
    open: bool,
    artwork_open: bool,
    kind: CardKind,
    rtl: bool,
    large_text: bool,
    toggle_mode: bool,
    disabled: bool,
    selected: bool,
    activations: usize,
    nested_activations: usize,
    filled_artwork_actions: usize,
    elevated_artwork_actions: usize,
    outlined_artwork_selected: bool,
    moves: usize,
    position: usize,
    drag_offset: Option<f32>,
    session: VerticalDragSession,
}

impl Default for CardDemo {
    fn default() -> Self {
        Self {
            open: false,
            artwork_open: false,
            kind: CardKind::Elevated,
            rtl: false,
            large_text: false,
            toggle_mode: false,
            disabled: false,
            selected: false,
            activations: 0,
            nested_activations: 0,
            filled_artwork_actions: 0,
            elevated_artwork_actions: 0,
            outlined_artwork_selected: false,
            moves: 0,
            position: 0,
            drag_offset: None,
            session: VerticalDragSession::new(),
        }
    }
}

impl CardDemo {
    pub(crate) fn visible(&self) -> bool {
        self.open
    }

    pub(crate) fn leave(&mut self) {
        self.open = false;
        self.artwork_open = false;
        self.drag_offset = None;
        self.session = VerticalDragSession::new();
    }

    pub(crate) fn text_scale(&self) -> f32 {
        if self.large_text {
            2.
        } else {
            1.
        }
    }

    fn move_sign(&self) -> f32 {
        if self.position == 0 {
            1.
        } else {
            -1.
        }
    }

    fn move_card(&mut self) {
        self.position = 1 - self.position;
        self.moves += 1;
    }

    pub(crate) fn update(&mut self, event: CardEvent) {
        match event {
            CardEvent::Show => {
                self.open = true;
                self.artwork_open = false;
            }
            CardEvent::Back => self.leave(),
            CardEvent::ShowArtwork => {
                self.open = true;
                self.artwork_open = true;
                self.filled_artwork_actions = 0;
                self.elevated_artwork_actions = 0;
                self.outlined_artwork_selected = true;
            }
            CardEvent::ArtworkBack => self.leave(),
            CardEvent::Kind(kind) => self.kind = kind,
            CardEvent::Direction => self.rtl = !self.rtl,
            CardEvent::TextScale => self.large_text = !self.large_text,
            CardEvent::ToggleMode => self.toggle_mode = !self.toggle_mode,
            CardEvent::Disable => self.disabled = !self.disabled,
            CardEvent::Activate if !self.disabled => {
                self.activations += 1;
                if self.toggle_mode {
                    self.selected = !self.selected;
                }
            }
            CardEvent::Activate => {}
            CardEvent::NestedAction => self.nested_activations += 1,
            CardEvent::FilledArtworkAction => self.filled_artwork_actions += 1,
            CardEvent::ElevatedArtworkAction => self.elevated_artwork_actions += 1,
            CardEvent::OutlinedArtworkToggle => {
                self.outlined_artwork_selected = !self.outlined_artwork_selected;
            }
            CardEvent::Move => self.move_card(),
            CardEvent::Drag(VerticalDrag::Move { delta_y }) => {
                let sign = self.move_sign();
                self.drag_offset = Some((delta_y * sign).clamp(0., PREVIEW_LIMIT) * sign);
            }
            CardEvent::Drag(VerticalDrag::End { delta_y, .. }) => {
                self.drag_offset = None;
                if delta_y * self.move_sign() >= MOVE_THRESHOLD {
                    self.move_card();
                }
            }
            CardEvent::Drag(VerticalDrag::Cancel) => self.drag_offset = None,
            CardEvent::Drag(_) => {}
        }
    }

    pub(crate) fn show_button(theme: &Theme) -> View<Message> {
        let cards = theme
            .button_with(
                SHOW,
                "卡片",
                ButtonKind::Outlined,
                false,
                app(CardEvent::Show),
            )
            .restore_focus_on_removal(BACK)
            .accessible_activation();
        let artwork = theme
            .button_with(
                ARTWORK_FIXTURE,
                "圓角影像",
                ButtonKind::Outlined,
                false,
                app(CardEvent::ShowArtwork),
            )
            .restore_focus_on_removal(ARTWORK_BACK)
            .accessible_activation();
        View::new(
            Node::new(Role::Group, "卡片展示")
                .id("card-demo-entry-actions")
                .styled(Style::row().wrap(true).gap(8.).align(Align::Center)),
        )
        .children([cards, artwork])
    }

    fn options<'a>(&self, id: &'a str, name: &'a str) -> MaterialCardOptions<'a> {
        MaterialCardOptions {
            id,
            name,
            kind: self.kind,
            disabled: false,
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            interaction: CardInteraction::Rest,
            restore_focus_to: Some(DISABLE),
        }
    }

    pub(crate) fn view(
        &self,
        theme: &Theme,
        dark: bool,
        contrast: DisplayContrast,
    ) -> View<Message> {
        if self.artwork_open {
            return self.artwork_view(theme, dark, contrast);
        }
        let primary = self.primary(theme, contrast);
        let secondary = self.secondary(theme, contrast);
        let mut cards = if self.position == 0 {
            vec![secondary, primary]
        } else {
            vec![primary, secondary]
        };
        cards.push(self.disabled_card(theme, contrast));
        let mut column = Style::column()
            .width(Length::Percent(1.))
            .padding(16.)
            .gap(CARD_GAP);
        column.max_width = Length::Px(576.);
        let panel = View::new(
            Node::new(Role::Group, "行程卡片")
                .id("card-demo-list")
                .styled(column),
        )
        .children(cards);
        let scroll = View::new(
            Node::new(Role::Group, "").id(SCROLL).styled(
                Style::column()
                    .height(Length::Px(0.))
                    .grow(1.)
                    .align(Align::Center)
                    .clip(true),
            ),
        )
        .accessibility_scroll_pages()
        .children([panel]);
        View::new(
            Node::new(Role::Window, "卡片").id("card-demo-page").styled(
                Style::column()
                    .height(Length::Percent(1.))
                    .background(theme.colors.surface),
            ),
        )
        .children([self.settings(theme, dark), scroll])
    }

    fn artwork_view(&self, theme: &Theme, dark: bool, contrast: DisplayContrast) -> View<Message> {
        let back = theme
            .tonal_button(ARTWORK_BACK, "返回卡片", app(CardEvent::ArtworkBack))
            .restore_focus_on_removal(ARTWORK_FIXTURE)
            .accessible_activation();
        let theme_control = chip(theme, ARTWORK_THEME, "深色", dark, Message::Theme);
        let direction_control = chip(
            theme,
            ARTWORK_DIRECTION,
            "右起",
            self.rtl,
            app(CardEvent::Direction),
        );
        let text_control = chip(
            theme,
            ARTWORK_LARGE_TEXT,
            "大字",
            self.large_text,
            app(CardEvent::TextScale),
        );
        let header = View::new(
            Node::new(Role::Group, "圓角卡片影像設定")
                .id("card-artwork-fixture-controls")
                .styled(
                    Style::row()
                        .wrap(true)
                        .gap(8.)
                        .padding(8.)
                        .align(Align::Center),
                ),
        )
        .children([back, theme_control, direction_control, text_control]);

        let card_style = Style::row()
            .width(Length::Percent(1.))
            .wrap(true)
            .gap(CARD_GAP)
            .justify(Align::Center)
            .align(Align::Start)
            .padding(12.);
        let mut card_node = Node::new(Role::Group, "圓角卡片影像範例")
            .id("card-artwork-fixture-cards")
            .styled(card_style);
        if self.rtl {
            card_node = card_node.reverse_row();
        }
        let cards = View::new(card_node).children([
            artwork_slot(self.filled_artwork_card(theme, contrast)),
            artwork_slot(self.elevated_artwork_card(theme, contrast)),
            artwork_slot(self.outlined_artwork_card(theme, contrast)),
        ]);
        let scroll = View::new(
            Node::new(Role::Group, "卡片影像範例捲動區")
                .id(ARTWORK_SCROLL)
                .styled(
                    Style::column()
                        .height(Length::Px(0.))
                        .grow(1.)
                        .align(Align::Center)
                        .clip(true),
                ),
        )
        .accessibility_scroll_pages()
        .children([cards]);

        View::new(
            Node::new(Role::Window, "圓角卡片影像")
                .id("card-artwork-demo-page")
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Percent(1.))
                        .background(theme.colors.surface),
                ),
        )
        .children([header, scroll])
    }

    fn artwork_options<'a>(
        &self,
        id: &'a str,
        name: &'a str,
        kind: CardKind,
    ) -> MaterialCardOptions<'a> {
        MaterialCardOptions {
            id,
            name,
            kind,
            disabled: false,
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            interaction: CardInteraction::Rest,
            restore_focus_to: Some(ARTWORK_BACK),
        }
    }

    fn filled_artwork_card(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        theme.material_card_with_display_contrast(
            self.artwork_options(FILLED_ARTWORK, "色彩測試，包含查看操作", CardKind::Filled),
            CardContent {
                title: None,
                subtitle: None,
                supporting: None,
                media: None,
                body: Some(overflow_artwork_body(
                    FILLED_ARTWORK,
                    "色彩測試",
                    "卡片本身不會啟動。",
                    CardArtworkAsset::Probe,
                    theme,
                    self.rtl,
                    Some(
                        theme
                            .tonal_button(
                                "card-artwork-filled-independent-action",
                                if self.filled_artwork_actions == 0 {
                                    "查看色彩"
                                } else {
                                    "已查看"
                                },
                                app(CardEvent::FilledArtworkAction),
                            )
                            .accessible_activation(),
                    ),
                )),
            },
            [],
            contrast,
        )
    }

    fn elevated_artwork_card(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        theme.material_action_card_with_display_contrast(
            self.artwork_options(
                ELEVATED_ARTWORK,
                "紐西蘭上空，開啟地球影像",
                CardKind::Elevated,
            ),
            CardContent {
                title: None,
                subtitle: None,
                supporting: None,
                media: None,
                body: Some(overflow_artwork_body(
                    ELEVATED_ARTWORK,
                    "紐西蘭上空",
                    if self.elevated_artwork_actions == 0 {
                        "紐西蘭上空 · NASA"
                    } else {
                        "已開啟紐西蘭影像"
                    },
                    CardArtworkAsset::Poster,
                    theme,
                    self.rtl,
                    None,
                )),
            },
            CardAction::Press(app(CardEvent::ElevatedArtworkAction)),
            contrast,
        )
    }

    fn outlined_artwork_card(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        theme.material_action_card_with_display_contrast(
            self.artwork_options(OUTLINED_ARTWORK, "藍色彈珠，選取卡片", CardKind::Outlined),
            CardContent {
                title: None,
                subtitle: None,
                supporting: None,
                media: None,
                body: Some(overflow_artwork_body(
                    OUTLINED_ARTWORK,
                    "藍色彈珠",
                    if self.outlined_artwork_selected {
                        "已選取 · 藍色彈珠"
                    } else {
                        "藍色彈珠 · NASA"
                    },
                    CardArtworkAsset::Earth,
                    theme,
                    self.rtl,
                    None,
                )),
            },
            CardAction::Toggle {
                checked: self.outlined_artwork_selected,
                on_toggle: app(CardEvent::OutlinedArtworkToggle),
            },
            contrast,
        )
    }

    fn settings(&self, theme: &Theme, dark: bool) -> View<Message> {
        let back = theme
            .tonal_button(BACK, "返回", app(CardEvent::Back))
            .restore_focus_on_removal(SHOW)
            .accessible_activation();
        let display = [
            back,
            chip(theme, "card-theme", "深色", dark, Message::Theme),
            chip(
                theme,
                "card-direction",
                "右起",
                self.rtl,
                app(CardEvent::Direction),
            ),
            chip(
                theme,
                "card-large-text",
                "大字",
                self.large_text,
                app(CardEvent::TextScale),
            ),
        ];
        let cards = KINDS.iter().map(|&(kind, slug, label)| {
            chip(
                theme,
                &format!("card-{slug}"),
                label,
                kind == self.kind,
                app(CardEvent::Kind(kind)),
            )
        });
        let options = [
            chip(
                theme,
                TOGGLE,
                "選取",
                self.toggle_mode,
                app(CardEvent::ToggleMode),
            ),
            chip(
                theme,
                DISABLE,
                "停用",
                self.disabled,
                app(CardEvent::Disable),
            ),
        ];
        View::new(Node::new(Role::Group, "卡片設定").styled(Style::column().padding(8.).gap(6.)))
            .children([
                self.row("顯示設定").children(display),
                self.row("卡片樣式").children(cards.chain(options)),
            ])
    }

    fn row(&self, name: &str) -> View<Message> {
        let mut row = Node::new(Role::Group, name)
            .styled(Style::row().gap(8.).align(Align::Center).wrap(true));
        if self.rtl {
            row = row.reverse_row();
        }
        View::new(row)
    }

    fn primary(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        let action = if self.toggle_mode {
            CardAction::Toggle {
                checked: self.selected,
                on_toggle: app(CardEvent::Activate),
            }
        } else {
            CardAction::Press(app(CardEvent::Activate))
        };
        let supporting = if self.toggle_mode && self.selected {
            "已選取這段行程。"
        } else if self.activations == 0 {
            "查看兩天的健行安排。"
        } else {
            "行程已開啟。"
        };
        let content = CardContent {
            title: Some("山徑週末"),
            subtitle: None,
            supporting: Some(supporting),
            media: Some(landscape(theme, self.rtl)),
            body: None,
        };
        theme.material_action_card_with_display_contrast(
            MaterialCardOptions {
                disabled: self.disabled,
                ..self.options(PRIMARY, "山徑週末，兩天健行安排")
            },
            content,
            action,
            contrast,
        )
    }

    fn secondary(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        let card = theme.material_card_with_display_contrast(
            MaterialCardOptions {
                interaction: if self.drag_offset.is_some() {
                    CardInteraction::Dragged
                } else {
                    CardInteraction::Rest
                },
                ..self.options(SECONDARY, "行程草稿")
            },
            CardContent {
                title: Some("行程草稿"),
                subtitle: Some("離線可用"),
                supporting: Some(if self.nested_activations == 0 {
                    "可拖曳「移動」調整順序。"
                } else {
                    "已開啟行程草稿。"
                }),
                media: None,
                body: None,
            },
            [
                theme
                    .tonal_button("card-nested-action", "開啟", app(CardEvent::NestedAction))
                    .accessible_activation(),
                theme
                    .button_with(
                        MOVE,
                        "移動",
                        ButtonKind::Outlined,
                        false,
                        app(CardEvent::Move),
                    )
                    .accessible_activation()
                    .on_vertical_drag(self.session.clone(), |drag| app(CardEvent::Drag(drag))),
            ],
            contrast,
        );
        let mut slot = Style::column().width(Length::Percent(1.));
        let mut position = Style::column().width(Length::Percent(1.));
        if let Some(offset) = self.drag_offset {
            // Offset the measured card without replacing its flow size.
            slot.z_index = 3;
            position.inset.top = Length::Px(offset);
        }
        let content = View::new(Node::new(Role::Group, "").styled(position)).children([card]);
        View::new(Node::new(Role::Group, "").id("card-drag-slot").styled(slot)).children([content])
    }

    fn disabled_card(&self, theme: &Theme, contrast: DisplayContrast) -> View<Message> {
        theme.material_action_card_with_display_contrast(
            MaterialCardOptions {
                disabled: true,
                ..self.options(DISABLED, "封存行程")
            },
            CardContent {
                title: Some("封存行程"),
                subtitle: None,
                supporting: Some("封存的行程暫時無法開啟。"),
                media: None,
                body: None,
            },
            CardAction::Press(app(CardEvent::Activate)),
            contrast,
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self) -> serde_json::Value {
        let variant = KINDS
            .iter()
            .find(|(kind, ..)| self.kind == *kind)
            .map(|(_, slug, _)| *slug);
        serde_json::json!({
            "open": self.open,
            "artwork_open": self.artwork_open,
            "artwork_fixture": {
                "toggle_id": ARTWORK_FIXTURE,
                "scroll_id": ARTWORK_SCROLL,
                "rtl": self.rtl,
                "text_scale": self.text_scale(),
                "outlined_selected": self.outlined_artwork_selected,
                "cards": [
                    {"id": FILLED_ARTWORK, "media_id": "card-artwork-filled-media",
                     "action_id": "card-artwork-filled-independent-action", "asset": "probe"},
                    {"id": ELEVATED_ARTWORK, "media_id": "card-artwork-elevated-media",
                     "action_id": ELEVATED_ARTWORK, "asset": "ISS042-E-170757"},
                    {"id": OUTLINED_ARTWORK, "media_id": "card-artwork-outlined-media",
                     "action_id": OUTLINED_ARTWORK, "asset": "AS17-148-22727"}
                ],
                "sample_regions": {
                    "central_artwork": "media bounds center",
                    "rounded_corner": "card top-right interior at (x + width - 1dp, y + 1dp)",
                    "outside_card": "card right + 4dp at media top + 1dp",
                    "unclipped_probe": "opaque yellow source region at the media center"
                },
                "filled_actions": self.filled_artwork_actions,
                "elevated_actions": self.elevated_artwork_actions
            },
            "variant": variant,
            "rtl": self.rtl,
            "text_scale": self.text_scale(),
            "activations": self.activations,
            "selected": self.selected,
            "nested_activations": self.nested_activations,
            "moves": self.moves,
            "position": self.position,
            "dragging": self.drag_offset.is_some(),
            "drag_offset": self.drag_offset.unwrap_or(0.),
            "toggle_mode": self.toggle_mode,
            "disabled": self.disabled,
        })
    }
}

fn artwork_slot(card: View<Message>) -> View<Message> {
    View::new(Node::new(Role::Group, "").styled(Style::column().width(Length::Px(288.))))
        .children([card])
}

fn overflow_artwork_body(
    card_id: &str,
    title: &str,
    description: &str,
    asset: CardArtworkAsset,
    theme: &Theme,
    rtl: bool,
    action: Option<View<Message>>,
) -> View<Message> {
    let alignment = if rtl {
        TextAlignment::Right
    } else {
        TextAlignment::Left
    };
    let media = View::new(
        Node::new(Role::Group, "")
            .id(format!("{card_id}-media"))
            .styled(
                // Cancel the card's 16 dp content inset and extend past its
                // 288 dp slot so the raster crosses the outer contour.
                Style::column()
                    .width(Length::Percent(1.15))
                    .height(Length::Px(118.))
                    .absolute(Insets {
                        left: Length::Px(-16.),
                        top: Length::Px(-16.),
                        ..Insets::default()
                    }),
            )
            .raster_image(asset.image().clone()),
    )
    .without_interaction(None);
    let image_space =
        View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(118.))));
    let title = View::new(
        Node::new(Role::Heading, title)
            .id(format!("{card_id}-title"))
            .text(title)
            .text_alignment(alignment)
            .styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .with_text_style(typography::TITLE_MEDIUM)
                    .foreground(theme.colors.on_surface),
            ),
    );
    let description = View::new(
        Node::new(Role::Text, description)
            .id(format!("{card_id}-description"))
            .text(description)
            .text_alignment(alignment)
            .styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .foreground(theme.colors.on_surface_variant),
            ),
    );
    View::new(
        Node::new(Role::Group, "")
            .id(format!("{card_id}-artwork-body"))
            .styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .gap(8.)
                    .align(if rtl { Align::End } else { Align::Start }),
            ),
    )
    .children(
        [media, image_space, title, description]
            .into_iter()
            .chain(action),
    )
}

fn landscape(theme: &Theme, rtl: bool) -> View<Message> {
    let shape_size = |width, height| {
        Style::column()
            .width(Length::Px(width))
            .height(Length::Px(height))
    };
    let sun = View::new(
        Node::new(Role::Group, "").styled(
            shape_size(20., 20.)
                .corners(shape::FULL)
                .background(theme.colors.tertiary),
        ),
    );
    let ridge = View::new(
        Node::new(Role::Group, "").styled(
            shape_size(88., 30.)
                .corners(shape::LARGE_TOP)
                .background(theme.colors.primary),
        ),
    );
    let mut sky = Node::new(Role::Group, "").styled(
        Style::row()
            .height(Length::Px(52.))
            .align(Align::End)
            .justify(Align::Center)
            .gap(12.)
            .corners(shape::SMALL)
            .background(theme.colors.primary_container),
    );
    if rtl {
        sky = sky.reverse_row();
    }
    View::new(sky).children([sun, ridge])
}

fn app(event: CardEvent) -> Message {
    Message::Card(event)
}

fn chip(theme: &Theme, id: &str, label: &str, selected: bool, message: Message) -> View<Message> {
    theme
        .chip(
            id,
            label,
            ChipKind::Filter,
            ChoiceState {
                selected,
                disabled: false,
            },
            message,
            None,
        )
        .accessible_activation()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gallery;
    use surface::Rect;
    use surface_app::{Event, Runtime};
    use surface_wgpu::TextSystem;

    fn bounds(runtime: &Runtime<Gallery>, id: &str) -> Rect {
        let id = runtime.dom().by_id(id).unwrap();
        runtime.computed().unwrap().nodes[id.index()].bounds
    }

    #[test]
    fn dragging_immediately_after_a_resize_preserves_the_current_card_slot() {
        for touch in [false, true] {
            let mut runtime = Runtime::new(Gallery::default()).unwrap();
            let mut fonts = TextSystem::default();
            runtime.set_time(100.);
            runtime.render_extended(960., 960., &mut fonts).unwrap();
            for id in ["section-3", SHOW, "card-large-text"] {
                assert!(runtime.activate(id).unwrap(), "{id}");
                runtime.render_extended(960., 960., &mut fonts).unwrap();
            }
            runtime.render_extended(960., 960., &mut fonts).unwrap();
            let previous = bounds(&runtime, "card-drag-slot");
            runtime.render_extended(320., 960., &mut fonts).unwrap();
            let slot = bounds(&runtime, "card-drag-slot");
            let next = bounds(&runtime, PRIMARY);
            assert!(slot.height > previous.height);

            let handle = bounds(&runtime, MOVE);
            let (x, y) = (handle.x + 24., handle.y + 24.);
            let send = |runtime: &mut Runtime<Gallery>, event| {
                if touch {
                    runtime.dispatch_touch(event).unwrap()
                } else {
                    runtime.dispatch(event).unwrap()
                }
            };
            send(&mut runtime, Event::PointerDown { x, y });
            send(&mut runtime, Event::PointerMove { x, y: y + 35. });
            runtime.render_extended(320., 960., &mut fonts).unwrap();

            assert_eq!(bounds(&runtime, "card-drag-slot"), slot);
            assert_eq!(bounds(&runtime, SECONDARY).y, slot.y + 35.);
            assert_eq!(bounds(&runtime, PRIMARY), next);
            assert!(runtime.cancel_pointer().unwrap());
            runtime.render_extended(320., 960., &mut fonts).unwrap();
            assert_eq!(bounds(&runtime, SECONDARY), slot);
            assert_eq!(bounds(&runtime, PRIMARY), next);
        }
    }
}
