//! Run on macOS with `cargo run -p surface-platform --example media_viewer -- movie.mp4`.
//! A bundled example can also receive files from Finder or a window drop.

#[cfg(target_os = "macos")]
#[path = "media_viewer/controls.rs"]
mod controls;
#[cfg(target_os = "macos")]
#[path = "media_viewer/file_picker.rs"]
mod file_picker;
#[cfg(target_os = "macos")]
#[path = "media_viewer/playback.rs"]
mod playback;

#[cfg(target_os = "macos")]
fn main() -> Result<(), surface_platform::HostError> {
    macos::run()
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The media viewer example requires macOS.");
}

#[cfg(target_os = "macos")]
mod macos {
    use crate::{
        controls::{play_overlay, playback_controls, PlayerControls, CONTROLS_HEIGHT},
        file_picker::choose_movie,
        playback::Playback,
    };
    use objc2::{rc::Retained, MainThreadMarker};
    use objc2_av_foundation::{AVPlayer, AVPlayerLayer};
    use objc2_foundation::NSURL;
    use std::{
        cell::RefCell,
        ffi::CString,
        hash::{DefaultHasher, Hash, Hasher},
        os::unix::ffi::OsStrExt,
        path::{Path, PathBuf},
        ptr::NonNull,
        rc::Rc,
    };
    use surface::{Align, Length, Node, Role, Style};
    use surface_app::{
        Application, CloseDecision, CursorStyle, HorizontalDrag, HorizontalDragSession, Key,
        MagnifyInput, Modifiers, Queue, Runtime, ScrollInput, ScrollTarget, Shortcut, View,
    };
    use surface_material::{
        shape::LayoutDirection, typography, ButtonKind, ListItem, ListLines, ListMode, ListOptions,
        ListStyle, Theme,
    };
    use surface_platform::{
        run_with_host_config, FileOpenRequest, HostConfig, HostError, NativeLayerSlot, NativeMenu,
        NativeMenuItem, Options, TitlebarStyle, WakeHandle, WindowControls,
    };

    const TOOLBAR_HEIGHT: f32 = 64.;
    const SPLIT_WIDTH: f32 = 12.;
    const MIN_SIDEBAR_WIDTH: f32 = 144.;
    const MIN_PLAYBACK_WIDTH: f32 = 360.;
    const VIDEO: &str = "video";
    const VIEWPORT: &str = "video-viewport";
    const TITLE: &str = "Surface Media Viewer";

    #[derive(Clone)]
    pub(crate) enum Message {
        Open(FileOpenRequest),
        OpenMovie,
        Select(PathBuf),
        Playback,
        Seek(f64),
        Volume(f64),
        ToggleMute,
        Resize(f32, HorizontalDrag),
        ChangeWidth,
        ScrollVideo,
        ShowVideo,
        Fullscreen,
        GuardQuit,
        Magnify(MagnifyInput),
        CommandWheel(ScrollInput),
    }

    struct Viewer {
        layer: Retained<AVPlayerLayer>,
        playback: Playback,
        theme: Theme,
        selected: Option<PathBuf>,
        files: Vec<PathBuf>,
        queue: Option<Queue<Message>>,
        wake: WakeHandle,
        controls: WindowControls,
        split: HorizontalDragSession,
        sidebar_width: f32,
        width: f32,
        height: f32,
        show_video: bool,
        scrolled: bool,
        guard_quit: bool,
    }

    impl Viewer {
        fn select(&mut self, path: PathBuf) -> Result<(), HostError> {
            let path =
                std::path::absolute(path).map_err(|error| HostError::new(error.to_string()))?;
            if !path.is_file() {
                return Err(HostError::new(format!("no file at {}", path.display())));
            }
            let filename = CString::new(path.as_os_str().as_bytes())
                .map_err(|_| HostError::new("invalid file path"))?;
            let mtm = MainThreadMarker::new()
                .ok_or_else(|| HostError::new("AVPlayer requires the main thread"))?;
            // SAFETY: The absolute path is valid through the URL call. The player and
            // layer are created and used on the main thread.
            let player = unsafe {
                let url = NSURL::fileURLWithFileSystemRepresentation_isDirectory_relativeToURL(
                    NonNull::from(filename.as_c_str()).cast(),
                    false,
                    None,
                );
                AVPlayer::playerWithURL(&url, mtm)
            };
            // SAFETY: Both AVFoundation objects are live on the main thread.
            unsafe { self.layer.setPlayer(Some(&player)) };
            self.playback.set_player(player);
            self.clear_failed_layer();
            self.files = sibling_movies(&path);
            eprintln!("media viewer selected {}", path.display());
            self.selected = Some(path);
            self.show_video = true;
            if self.scrolled {
                self.scroll_video();
            }
            Ok(())
        }

        fn set_sidebar_width(&mut self, width: f32) {
            let max_width =
                (self.width - MIN_PLAYBACK_WIDTH - SPLIT_WIDTH).clamp(MIN_SIDEBAR_WIDTH, 340.);
            self.sidebar_width = width.clamp(MIN_SIDEBAR_WIDTH, max_width);
        }

        fn clear_failed_layer(&self) {
            if !self.playback.has_player() {
                // SAFETY: The layer belongs to this main-thread viewer.
                unsafe { self.layer.setPlayer(None) };
            }
        }

        fn scroll_video(&mut self) {
            self.scrolled = !self.scrolled;
            let y = if self.scrolled { 110. } else { 0. };
            if let Some(queue) = &self.queue {
                queue.scroll_to(VIEWPORT, ScrollTarget::Offset { x: 0., y });
            }
            eprintln!("media viewer video scroll y={y}");
        }

        fn open(&mut self, request: FileOpenRequest) {
            let paths = match request {
                FileOpenRequest::System(paths) => {
                    eprintln!("media viewer Finder open {paths:?}");
                    paths
                }
                FileOpenRequest::Drop { paths, position } => {
                    eprintln!("media viewer drop at {position:?} {paths:?}");
                    paths
                }
            };
            if let Some(path) = paths.into_iter().next() {
                self.select_or_log(path);
            }
        }

        fn select_or_log(&mut self, path: PathBuf) {
            if let Err(error) = self.select(path) {
                eprintln!("{error}");
            }
        }

        fn toolbar(&self) -> View<Message> {
            let name = self
                .selected
                .as_deref()
                .map_or_else(|| TITLE.into(), file_label);
            View::new(
                Node::new(Role::Group, "Movie toolbar").styled(
                    Style::row()
                        .height(Length::Px(TOOLBAR_HEIGHT))
                        .align(Align::Center)
                        .padding(12.)
                        .gap(12.)
                        .background(self.theme.colors.surface_container),
                ),
            )
            .children([
                // Leave room for the window buttons in the full-size titlebar.
                View::new(Node::new(Role::Group, "").styled(Style::row().width(Length::Px(72.)))),
                View::new(
                    Node::new(Role::Heading, &name).text(name).styled(
                        Style::row()
                            .grow(1.)
                            .height(Length::Px(28.))
                            .clip(true)
                            .with_text_style(typography::TITLE_LARGE)
                            .foreground(self.theme.colors.on_surface),
                    ),
                ),
                self.theme.button_with(
                    "open-movie",
                    "Open movie",
                    ButtonKind::Tonal,
                    false,
                    Message::OpenMovie,
                ),
            ])
        }

        fn sidebar(&self, height: f32) -> View<Message> {
            let rows: Vec<_> = self
                .files
                .iter()
                .map(|path| {
                    let mut hash = DefaultHasher::new();
                    path.hash(&mut hash);
                    (
                        format!("movie-{:016x}", hash.finish()),
                        file_label(path),
                        path,
                    )
                })
                .collect();
            let selected_id = rows
                .iter()
                .find(|(_, _, path)| self.selected.as_ref() == Some(*path))
                .map(|(id, _, _)| id.as_str());
            let list = self.theme.list(
                ListOptions {
                    id: "movies",
                    name: "Movies",
                    style: ListStyle::Segmented,
                    mode: ListMode::SingleSelect { selected_id },
                    direction: LayoutDirection::LeftToRight,
                },
                rows.iter().map(|(id, label, path)| ListItem {
                    id,
                    headline: label,
                    overline: None,
                    supporting: None,
                    leading: None,
                    trailing: None,
                    lines: ListLines::One,
                    disabled: false,
                    on_activate: Some(Message::Select((*path).clone())),
                }),
            );
            View::new(
                Node::new(Role::Group, "Media library").styled(
                    Style::column()
                        .width(Length::Px(self.sidebar_width))
                        .height(Length::Px(height))
                        .padding(12.)
                        .gap(8.)
                        .background(self.theme.colors.surface_container_low),
                ),
            )
            .children([
                View::new(
                    Node::new(Role::Heading, "Library").text("Library").styled(
                        Style::column()
                            .with_text_style(typography::TITLE_SMALL)
                            .foreground(self.theme.colors.on_surface_variant),
                    ),
                ),
                View::new(Node::new(Role::Group, "").styled(Style::column().grow(1.).clip(true)))
                    .children([list]),
            ])
        }

        fn video(&self, height: f32) -> View<Message> {
            let slot = self.show_video.then(|| {
                let has_player = self.playback.has_player();
                let video_content = if !has_player {
                    let prompt = if self.selected.is_some() {
                        "Could not play this movie"
                    } else {
                        "Drop a movie here"
                    };
                    Some(View::new(
                        Node::new(Role::Text, prompt).text(prompt).styled(
                            Style::column()
                                .with_text_style(typography::TITLE_MEDIUM)
                                .foreground(self.theme.colors.on_surface_variant),
                        ),
                    ))
                } else if !self.playback.playing() {
                    play_overlay(&self.theme)
                } else {
                    None
                };
                let mut style = Style::column()
                    .height(Length::Px(height))
                    .align(Align::Center)
                    .justify(Align::Center);
                if !has_player {
                    style = style.background(self.theme.colors.surface);
                }
                View::new(Node::new(Role::Group, "Video").id(VIDEO).styled(style))
                    .on_magnify(|input| Some(Message::Magnify(input)))
                    .on_scroll_input(|input| {
                        input.modifiers.meta.then_some(Message::CommandWheel(input))
                    })
                    .children(video_content)
            });
            let gutter = self.scrolled.then(|| {
                View::new(
                    Node::new(Role::Group, "").styled(Style::column().height(Length::Px(110.))),
                )
            });
            View::new(
                Node::new(Role::Group, "Video viewport")
                    .id(VIEWPORT)
                    .styled(Style::column().height(Length::Px(height)).clip(true)),
            )
            .children(slot.into_iter().chain(gutter))
        }

        fn player(&self, height: f32) -> View<Message> {
            View::new(Node::new(Role::Group, "Player").styled(Style::column().grow(1.))).children([
                self.video((height - CONTROLS_HEIGHT).max(0.)),
                playback_controls(
                    &self.theme,
                    PlayerControls {
                        position: self.playback.position(),
                        duration: self.playback.duration(),
                        playing: self.playback.playing(),
                        has_media: self.playback.has_player(),
                        volume: self.playback.volume(),
                        muted: self.playback.muted(),
                    },
                ),
            ])
        }
    }

    impl Drop for Viewer {
        fn drop(&mut self) {
            eprintln!("media viewer app dropped");
        }
    }

    impl Application for Viewer {
        type Message = Message;

        fn title(&self) -> &str {
            TITLE
        }

        fn attach_queue(&mut self, queue: Queue<Message>) {
            self.queue = Some(queue);
        }

        fn wake(&mut self) {
            let had_player = self.playback.has_player();
            self.playback.poll();
            if had_player {
                self.clear_failed_layer();
            }
        }

        fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
            let changed = self.width != width || self.height != height;
            self.width = width;
            self.height = height;
            self.set_sidebar_width(self.sidebar_width);
            eprintln!("media viewer viewport {width:.0}x{height:.0}");
            changed
        }

        fn close_requested(&mut self) -> CloseDecision {
            eprintln!("media viewer close_requested guard={}", self.guard_quit);
            if self.guard_quit {
                CloseDecision::Cancel
            } else {
                self.playback.pause();
                CloseDecision::Allow
            }
        }

        fn update(&mut self, message: Message) {
            match message {
                Message::Open(request) => self.open(request),
                Message::OpenMovie => {
                    if let Some(queue) = &self.queue {
                        choose_movie(queue.clone(), self.wake.clone());
                    }
                }
                Message::Select(path) => self.select_or_log(path),
                Message::Playback => self.playback.toggle(),
                Message::Seek(seconds) => self.playback.seek(seconds),
                Message::Volume(value) => self.playback.set_volume(value),
                Message::ToggleMute => self.playback.toggle_mute(),
                Message::Resize(origin, event) => {
                    let delta = match event {
                        HorizontalDrag::Move { delta_x } | HorizontalDrag::End { delta_x, .. } => {
                            delta_x
                        }
                        _ => 0.,
                    };
                    self.set_sidebar_width(origin + delta);
                    if !matches!(event, HorizontalDrag::Move { .. }) {
                        eprintln!("media viewer sidebar {:.0} px", self.sidebar_width);
                    }
                }
                Message::ChangeWidth => {
                    let width = if self.sidebar_width > 230. {
                        190.
                    } else {
                        286.
                    };
                    self.set_sidebar_width(width);
                    eprintln!("media viewer sidebar {:.0} px", self.sidebar_width);
                }
                Message::ScrollVideo => {
                    if self.show_video {
                        self.scroll_video();
                    }
                }
                Message::ShowVideo => {
                    if self.scrolled {
                        self.scroll_video();
                    }
                    self.show_video = !self.show_video;
                    if !self.show_video {
                        self.playback.pause();
                    }
                    eprintln!("media viewer slot displayed={}", self.show_video);
                }
                Message::Fullscreen => {
                    self.controls.toggle_fullscreen();
                    eprintln!("media viewer fullscreen requested");
                }
                Message::GuardQuit => {
                    self.guard_quit = !self.guard_quit;
                    eprintln!("media viewer quit guard={}", self.guard_quit);
                }
                Message::Magnify(input) => eprintln!("media viewer magnify {input:?}"),
                Message::CommandWheel(input) => eprintln!("media viewer command wheel {input:?}"),
            }
        }

        fn shortcuts(&self) -> Vec<Shortcut<Message>> {
            vec![
                Shortcut::new(
                    Key::Character("o".into()),
                    Modifiers {
                        meta: true,
                        ..Modifiers::default()
                    },
                    Message::OpenMovie,
                ),
                Shortcut::new(
                    Key::Character("f".into()),
                    Modifiers {
                        shift: true,
                        meta: true,
                        ..Modifiers::default()
                    },
                    Message::Fullscreen,
                ),
            ]
        }

        fn view(&self) -> View<Message> {
            let height = (self.height - TOOLBAR_HEIGHT).max(0.);
            let handle = View::new(
                Node::new(Role::Button, "Resize sidebar")
                    .id("sidebar-split")
                    .styled(
                        Style::column()
                            .width(Length::Px(SPLIT_WIDTH))
                            .height(Length::Px(height))
                            .background(self.theme.colors.outline_variant),
                    ),
            )
            .on_press(Message::ChangeWidth)
            .on_horizontal_drag_with_bounds(self.split.clone(), |drag, bounds| {
                Message::Resize(bounds.x, drag)
            })
            .cursor(CursorStyle::ResizeHorizontal);
            let body = View::new(Node::new(Role::Group, "Viewer").styled(Style::row())).children([
                self.sidebar(height),
                handle,
                self.player(height),
            ]);
            View::new(Node::new(Role::Window, TITLE).styled(Style::column()))
                .children([self.toolbar(), body])
        }
    }

    fn file_label(path: &Path) -> String {
        path.file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned()
    }

    fn sibling_movies(path: &Path) -> Vec<PathBuf> {
        let mut files: Vec<_> = path
            .parent()
            .and_then(|dir| std::fs::read_dir(dir).ok())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        ["mp4", "mov", "m4v"]
                            .iter()
                            .any(|candidate| ext.eq_ignore_ascii_case(candidate))
                    })
                    && path.is_file()
            })
            .collect();
        files.push(path.to_path_buf());
        files.sort();
        files.dedup();
        files
    }

    pub(super) fn run() -> Result<(), HostError> {
        let initial = std::env::args_os().nth(1).map(PathBuf::from);
        MainThreadMarker::new()
            .ok_or_else(|| HostError::new("run the example on the main thread"))?;
        // SAFETY: The main thread owns the AVPlayerLayer throughout the example.
        let layer = unsafe { AVPlayerLayer::playerLayerWithPlayer(None) };
        let slot = NativeLayerSlot::new(VIDEO, Retained::into_super(layer.clone()));
        let options = Options {
            width: 920,
            height: 640,
            ..Options::default()
        };
        let config = HostConfig::new(options)
            .with_min_inner_size(650, 360)
            .with_titlebar(TitlebarStyle::FullSizeContent)
            .with_native_layer(slot)
            .with_file_open_handler(|request| Some(Message::Open(request)))
            .with_native_menus(vec![
                NativeMenu {
                    title: "File".into(),
                    items: vec![NativeMenuItem {
                        title: "Open Movie…".into(),
                        message: Message::OpenMovie,
                    }],
                },
                NativeMenu {
                    title: "View".into(),
                    items: vec![NativeMenuItem {
                        title: "Toggle Fullscreen".into(),
                        message: Message::Fullscreen,
                    }],
                },
                NativeMenu {
                    title: "Verification".into(),
                    items: vec![
                        NativeMenuItem {
                            title: "Scroll Video Slot".into(),
                            message: Message::ScrollVideo,
                        },
                        NativeMenuItem {
                            title: "Toggle Video Slot".into(),
                            message: Message::ShowVideo,
                        },
                        NativeMenuItem {
                            title: "Change Sidebar Width".into(),
                            message: Message::ChangeWidth,
                        },
                        NativeMenuItem {
                            title: "Toggle Quit Guard".into(),
                            message: Message::GuardQuit,
                        },
                    ],
                },
            ]);
        run_with_host_config(config, |wake, controls| {
            let mut viewer = Viewer {
                layer,
                playback: Playback::new(wake.clone()),
                theme: Theme::dark(),
                selected: None,
                files: Vec::new(),
                queue: None,
                wake,
                controls,
                split: HorizontalDragSession::new(),
                sidebar_width: 190.,
                width: 920.,
                height: 640.,
                show_video: true,
                scrolled: false,
                guard_quit: false,
            };
            if let Some(path) = initial {
                viewer.select(path)?;
            }
            let runtime =
                Runtime::new(viewer).map_err(|error| HostError::new(error.to_string()))?;
            Ok(Rc::new(RefCell::new(runtime)))
        })
    }
}
