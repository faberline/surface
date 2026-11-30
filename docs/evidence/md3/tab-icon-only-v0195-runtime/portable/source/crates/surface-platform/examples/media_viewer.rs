//! Run on macOS with `cargo run -p surface-platform --example media_viewer -- movie.mp4`.
//! A bundled example can also receive files from Finder or a window drop.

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
    use objc2::{rc::Retained, MainThreadMarker};
    use objc2_av_foundation::{AVPlayer, AVPlayerLayer};
    use objc2_foundation::NSURL;
    use std::{
        cell::RefCell,
        ffi::CString,
        os::unix::ffi::OsStrExt,
        path::{Path, PathBuf},
        ptr::NonNull,
        rc::Rc,
    };
    use surface::{Align, Color, Length, Node, Role, Style};
    use surface_app::{
        Application, CloseDecision, CursorStyle, HorizontalDrag, HorizontalDragSession, Key,
        MagnifyInput, Modifiers, Queue, Runtime, ScrollInput, ScrollTarget, Shortcut, View,
    };
    use surface_platform::{
        run_with_host_config, FileOpenRequest, HostConfig, HostError, NativeLayerSlot, NativeMenu,
        NativeMenuItem, Options, TitlebarStyle, WindowControls,
    };

    const TOOLBAR_HEIGHT: f32 = 52.;
    const VIDEO: &str = "video";
    const VIEWPORT: &str = "video-viewport";
    const TITLE: &str = "Surface Media Viewer";
    const TEXT: Color = Color::rgb(243, 246, 249);
    const PANEL: Color = Color::rgb(23, 28, 36);

    #[derive(Clone)]
    enum Message {
        Open(FileOpenRequest),
        Select(PathBuf),
        Playback,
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
        player: Option<Retained<AVPlayer>>,
        selected: Option<PathBuf>,
        files: Vec<PathBuf>,
        queue: Option<Queue<Message>>,
        controls: WindowControls,
        split: HorizontalDragSession,
        sidebar_width: f32,
        height: f32,
        playing: bool,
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
            self.pause();
            // SAFETY: Both AVFoundation objects are live on the main thread.
            unsafe { self.layer.setPlayer(Some(&player)) };
            self.player = Some(player);
            self.files = sibling_movies(&path);
            eprintln!("media viewer selected {}", path.display());
            self.selected = Some(path);
            self.show_video = true;
            Ok(())
        }

        fn pause(&mut self) {
            if let Some(player) = &self.player {
                // SAFETY: Application messages run on the main thread.
                unsafe { player.pause() };
            }
            self.playing = false;
        }

        fn toggle_playback(&mut self) {
            if self.playing {
                self.pause();
            } else if let Some(player) = &self.player {
                // SAFETY: Application messages run on the main thread.
                unsafe { player.play() };
                self.playing = true;
            }
            eprintln!("media viewer playing={}", self.playing);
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
                .map_or_else(|| "Open or drop a movie".into(), file_label);
            let show = if self.show_video {
                "Hide video"
            } else {
                "Show video"
            };
            let scroll = if self.scrolled {
                "Reset scroll"
            } else {
                "Scroll video"
            };
            View::new(
                Node::new(Role::Group, "Toolbar").styled(
                    Style::row()
                        .height(Length::Px(TOOLBAR_HEIGHT))
                        .align(Align::Center)
                        .padding(8.)
                        .gap(8.)
                        .background(Color::rgb(35, 42, 53)),
                ),
            )
            .children([
                // Leave room for the window buttons in the full-size titlebar.
                View::new(Node::new(Role::Group, "").styled(Style::row().width(Length::Px(72.)))),
                View::new(
                    Node::new(Role::Heading, &name)
                        .text(name)
                        .styled(Style::row().grow(1.).foreground(TEXT)),
                ),
                button("scroll-video", scroll, Message::ScrollVideo, button_style()),
                button("show-video", show, Message::ShowVideo, button_style()),
            ])
        }

        fn sidebar(&self, height: f32) -> View<Message> {
            View::new(
                Node::new(Role::List, "Movies").id("movies").styled(
                    Style::column()
                        .width(Length::Px(self.sidebar_width))
                        .height(Length::Px(height))
                        .padding(10.)
                        .gap(4.)
                        .clip(true)
                        .background(PANEL),
                ),
            )
            .children(self.files.iter().enumerate().map(|(index, path)| {
                let label = file_label(path);
                let style = if self.selected.as_ref() == Some(path) {
                    button_style().background(Color::rgb(53, 85, 119))
                } else {
                    button_style()
                };
                button(
                    &format!("movie-{index}"),
                    &label,
                    Message::Select(path.clone()),
                    style,
                )
            }))
        }

        fn video(&self, height: f32) -> View<Message> {
            let slot = self.show_video.then(|| {
                let play = if self.playing { "Pause" } else { "Play" };
                let playback = self.player.is_some().then(|| {
                    button(
                        "playback",
                        play,
                        Message::Playback,
                        button_style().background(Color(18, 22, 29, 170)),
                    )
                });
                View::new(
                    Node::new(Role::Group, "Video").id(VIDEO).styled(
                        Style::column()
                            .height(Length::Px(height))
                            .align(Align::Center)
                            .justify(Align::Center),
                    ),
                )
                .on_magnify(|input| Some(Message::Magnify(input)))
                .on_scroll_input(|input| {
                    input.modifiers.meta.then_some(Message::CommandWheel(input))
                })
                .children(playback)
            });
            let gutter = View::new(
                Node::new(Role::Group, "")
                    .styled(Style::column().height(Length::Px(110.)).background(PANEL)),
            );
            View::new(
                Node::new(Role::Group, "Video viewport")
                    .id(VIEWPORT)
                    .styled(
                        Style::column()
                            .height(Length::Px(height))
                            .grow(1.)
                            .clip(true),
                    ),
            )
            .children(slot.into_iter().chain(std::iter::once(gutter)))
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

        fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
            let changed = self.height != height;
            self.height = height;
            eprintln!("media viewer viewport {width:.0}x{height:.0}");
            changed
        }

        fn close_requested(&mut self) -> CloseDecision {
            eprintln!("media viewer close_requested guard={}", self.guard_quit);
            if self.guard_quit {
                CloseDecision::Cancel
            } else {
                self.pause();
                CloseDecision::Allow
            }
        }

        fn update(&mut self, message: Message) {
            match message {
                Message::Open(request) => self.open(request),
                Message::Select(path) => self.select_or_log(path),
                Message::Playback => self.toggle_playback(),
                Message::Resize(origin, event) => {
                    let delta = match event {
                        HorizontalDrag::Move { delta_x } | HorizontalDrag::End { delta_x, .. } => {
                            delta_x
                        }
                        _ => 0.,
                    };
                    self.sidebar_width = (origin + delta).clamp(144., 340.);
                    if !matches!(event, HorizontalDrag::Move { .. }) {
                        eprintln!("media viewer sidebar {:.0} px", self.sidebar_width);
                    }
                }
                Message::ChangeWidth => {
                    self.sidebar_width = if self.sidebar_width > 230. {
                        190.
                    } else {
                        286.
                    };
                    eprintln!("media viewer sidebar {:.0} px", self.sidebar_width);
                }
                Message::ScrollVideo => {
                    self.scrolled = !self.scrolled;
                    let y = if self.scrolled { 110. } else { 0. };
                    if let Some(queue) = &self.queue {
                        queue.scroll_to(VIEWPORT, ScrollTarget::Offset { x: 0., y });
                    }
                    eprintln!("media viewer video scroll y={y}");
                }
                Message::ShowVideo => {
                    self.show_video = !self.show_video;
                    if !self.show_video {
                        self.pause();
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
            vec![Shortcut::new(
                Key::Character("f".into()),
                Modifiers {
                    shift: true,
                    meta: true,
                    ..Modifiers::default()
                },
                Message::Fullscreen,
            )]
        }

        fn view(&self) -> View<Message> {
            let height = (self.height - TOOLBAR_HEIGHT).max(0.);
            let handle = View::new(
                Node::new(Role::Button, "Resize sidebar")
                    .id("sidebar-split")
                    .styled(
                        Style::column()
                            .width(Length::Px(12.))
                            .height(Length::Px(height))
                            .background(Color::rgb(52, 64, 80)),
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
                self.video(height),
            ]);
            View::new(Node::new(Role::Window, TITLE).styled(Style::column()))
                .children([self.toolbar(), body])
        }
    }

    fn button_style() -> Style {
        Style::row()
            .height(Length::Px(36.))
            .padding(6.)
            .font_size(14.)
            .radius(5.)
            .foreground(TEXT)
            .background(Color::rgb(42, 52, 65))
    }

    fn button(id: &str, label: &str, press: Message, style: Style) -> View<Message> {
        View::new(
            Node::new(Role::Button, label)
                .id(id)
                .text(label)
                .styled(style),
        )
        .on_press(press)
        .cursor(CursorStyle::Pointer)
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
            .with_native_menus(vec![NativeMenu {
                title: "View".into(),
                items: vec![
                    NativeMenuItem {
                        title: "Change Sidebar Width".into(),
                        message: Message::ChangeWidth,
                    },
                    NativeMenuItem {
                        title: "Toggle Fullscreen".into(),
                        message: Message::Fullscreen,
                    },
                    NativeMenuItem {
                        title: "Toggle Quit Guard".into(),
                        message: Message::GuardQuit,
                    },
                ],
            }]);
        run_with_host_config(config, |_, controls| {
            let mut viewer = Viewer {
                layer,
                player: None,
                selected: None,
                files: Vec::new(),
                queue: None,
                controls,
                split: HorizontalDragSession::new(),
                sidebar_width: 190.,
                height: 640.,
                playing: false,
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
