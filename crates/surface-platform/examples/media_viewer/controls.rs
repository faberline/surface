use std::sync::OnceLock;

use surface::{Align, Length, Node, Role, Style};
use surface_app::View;
use surface_material::{
    shape::LayoutDirection, typography, IconButtonKind, IconButtonOptions, IconButtonShape,
    IconButtonSize, IconButtonWidth, MaterialIcon, StandardSliderMode, StandardSliderOptions,
    StandardSliderSize, Theme, VectorIcon,
};

use crate::macos::Message;

pub(crate) const CONTROLS_HEIGHT: f32 = 116.;

pub(crate) struct PlayerControls {
    pub position: f64,
    pub duration: Option<f64>,
    pub playing: bool,
    pub has_media: bool,
    pub volume: f64,
    pub muted: bool,
}

pub(crate) fn playback_controls(theme: &Theme, state: PlayerControls) -> View<Message> {
    let duration = state
        .duration
        .filter(|duration| state.has_media && duration.is_finite() && *duration > 0.);
    let position = if state.has_media && state.position.is_finite() {
        state.position.clamp(0., duration.unwrap_or(f64::MAX))
    } else {
        0.
    };
    let elapsed = format_time(position);
    let total = duration.map(format_time).unwrap_or_else(|| "—:—".into());
    let time = format!("{elapsed} / {total}");
    let maximum = duration.unwrap_or(1.);
    let progress = theme
        .standard_slider(
            StandardSliderOptions {
                id: "playback-position",
                name: "Playback position",
                min: 0.,
                max: 1.,
                value: duration.map_or(0., |duration| position / duration),
                mode: StandardSliderMode::Continuous {
                    keyboard_step: (5. / maximum).clamp(0.0001, 1.),
                },
                size: StandardSliderSize::ExtraSmall,
                direction: LayoutDirection::LeftToRight,
                disabled: duration.is_none(),
                engaged: false,
                value_label: Some(&time),
            },
            move |fraction| Message::Seek(fraction * maximum),
        )
        .expect("valid playback slider");
    let time_label = View::new(
        Node::new(Role::Text, &time)
            .id("playback-time")
            .text(time)
            .styled(
                Style::row()
                    .with_text_style(typography::LABEL_MEDIUM)
                    .foreground(theme.colors.on_surface_variant),
            ),
    );
    let timeline = group(Style::row().align(Align::Center).gap(8.)).children([
        group(Style::column().width(Length::Px(0.)).grow(1.)).children([progress]),
        time_label,
    ]);

    let icons = artwork();
    let play = if state.playing {
        ("Pause", &icons.pause)
    } else {
        ("Play", &icons.play)
    };
    let sound = if state.muted {
        ("Unmute", &icons.mute)
    } else {
        ("Mute", &icons.sound)
    };
    let volume = if state.volume.is_finite() {
        state.volume.clamp(0., 1.)
    } else {
        0.
    };
    let volume_label = format!("{:.0}%", volume * 100.);
    let volume = theme
        .standard_slider(
            StandardSliderOptions {
                id: "playback-volume",
                name: "Volume",
                min: 0.,
                max: 1.,
                value: volume,
                mode: StandardSliderMode::Continuous {
                    keyboard_step: 0.05,
                },
                size: StandardSliderSize::ExtraSmall,
                direction: LayoutDirection::LeftToRight,
                disabled: !state.has_media,
                engaged: false,
                value_label: Some(&volume_label),
            },
            Message::Volume,
        )
        .expect("valid volume slider");
    let mut volume_style = Style::column().width(Length::Px(0.)).grow(1.);
    volume_style.max_width = Length::Px(132.);
    let commands = group(Style::row().align(Align::Center).gap(8.)).children([
        icon_button(
            theme,
            "playback",
            play,
            IconButtonKind::Filled,
            !state.has_media,
            Message::Playback,
        ),
        icon_button(
            theme,
            "playback-mute",
            sound,
            IconButtonKind::Standard,
            !state.has_media,
            Message::ToggleMute,
        ),
        group(volume_style).children([volume]),
        group(Style::row().width(Length::Px(0.)).grow(1.)),
        icon_button(
            theme,
            "playback-fullscreen",
            ("Toggle fullscreen", &icons.fullscreen),
            IconButtonKind::Standard,
            false,
            Message::Fullscreen,
        ),
    ]);

    View::new(
        Node::new(Role::Group, "Playback controls")
            .id("playback-controls")
            .styled(
                Style::column()
                    .height(Length::Px(CONTROLS_HEIGHT))
                    .padding(8.)
                    .gap(4.)
                    .background(theme.colors.surface_container_high),
            ),
    )
    .children([timeline, commands])
}

pub(crate) fn play_overlay(theme: &Theme) -> Option<View<Message>> {
    theme.icon_button_with_options(
        IconButtonOptions {
            id: "video-play",
            name: "Play video",
            description: None,
            kind: IconButtonKind::Filled,
            size: IconButtonSize::Large,
            width: IconButtonWidth::Default,
            shape: IconButtonShape::Round,
            disabled: false,
        },
        MaterialIcon::Command(&artwork().play),
        Message::Playback,
    )
}

fn icon_button(
    theme: &Theme,
    id: &str,
    (name, glyph): (&str, &VectorIcon),
    kind: IconButtonKind,
    disabled: bool,
    message: Message,
) -> View<Message> {
    theme
        .icon_button_with_options(
            IconButtonOptions {
                id,
                name,
                description: None,
                kind,
                size: IconButtonSize::Small,
                width: IconButtonWidth::Default,
                shape: IconButtonShape::Round,
                disabled,
            },
            MaterialIcon::Command(glyph),
            message,
        )
        .expect("valid playback button")
}

fn group(style: Style) -> View<Message> {
    View::new(Node::new(Role::Group, "").styled(style))
}

fn format_time(seconds: f64) -> String {
    let seconds = seconds as u64;
    let hours = seconds / 3600;
    let minutes = seconds / 60;
    let remainder = seconds % 60;
    if hours > 0 {
        format!("{hours}:{:02}:{remainder:02}", minutes % 60)
    } else {
        format!("{minutes}:{remainder:02}")
    }
}

struct Artwork {
    play: VectorIcon,
    pause: VectorIcon,
    sound: VectorIcon,
    mute: VectorIcon,
    fullscreen: VectorIcon,
}

fn artwork() -> &'static Artwork {
    static ARTWORK: OnceLock<Artwork> = OnceLock::new();
    const SPEAKER: &[[f32; 2]] = &[
        [3., 9.],
        [7., 9.],
        [12., 5.],
        [12., 19.],
        [7., 15.],
        [3., 15.],
    ];
    ARTWORK.get_or_init(|| Artwork {
        play: icon(&[&[[8., 5.], [19., 12.], [8., 19.]]]),
        pause: icon(&[
            &[[7., 5.], [10., 5.], [10., 19.], [7., 19.]],
            &[[14., 5.], [17., 5.], [17., 19.], [14., 19.]],
        ]),
        sound: icon(&[
            SPEAKER,
            &[
                [15., 8.],
                [17., 9.],
                [18., 12.],
                [17., 15.],
                [15., 16.],
                [15., 14.],
                [16., 12.],
                [15., 10.],
            ],
        ]),
        mute: icon(&[
            SPEAKER,
            &[
                [15., 8.],
                [18., 11.],
                [21., 8.],
                [22., 9.],
                [19., 12.],
                [22., 15.],
                [21., 16.],
                [18., 13.],
                [15., 16.],
                [14., 15.],
                [17., 12.],
                [14., 9.],
            ],
        ]),
        fullscreen: icon(&[
            &[
                [4., 4.],
                [10., 4.],
                [10., 6.],
                [6., 6.],
                [6., 10.],
                [4., 10.],
            ],
            &[
                [14., 4.],
                [20., 4.],
                [20., 10.],
                [18., 10.],
                [18., 6.],
                [14., 6.],
            ],
            &[
                [4., 14.],
                [6., 14.],
                [6., 18.],
                [10., 18.],
                [10., 20.],
                [4., 20.],
            ],
            &[
                [18., 14.],
                [20., 14.],
                [20., 20.],
                [14., 20.],
                [14., 18.],
                [18., 18.],
            ],
        ]),
    })
}

fn icon(contours: &[&[[f32; 2]]]) -> VectorIcon {
    VectorIcon::from_contours(contours.iter().map(|contour| contour.iter().copied()))
        .expect("valid playback icon")
}
