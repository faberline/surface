use crate::{devtools::DevtoolsServer, host_config::AppFonts, screenshot, HostError};
use serde_json::Value;
use std::time::Instant;
use surface::ExtendedDisplayList;
use surface_app::{AppError, Application, Runtime};
use surface_devtools_protocol::{ErrorCode, Reply, Request, PAGE_SCREENSHOT, VERSION};
use surface_wgpu::{Capture, Renderer};

/// Serve a native runtime through DevTools at a fixed logical viewport.
///
/// Requires `SURFACE_DEVTOOLS_SESSION` to name a new private session file.
/// Blocks the calling thread and uses the native GPU without creating a window
/// or an event loop. Frames follow requests and use Reduce Motion. Screenshots
/// use a base scale of one pixel per logical unit.
///
/// Each request first calls `Runtime::wake`, so the reply shows what other
/// threads produced before it. There is no `WakeHandle` here, and nothing
/// runs between requests. `Application::wake` must therefore accept a call
/// with no new work, and a worker must not wait for a wake to go on.
pub fn run_headless_runtime<A: Application>(
    runtime: Runtime<A>,
    width: u32,
    height: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    run_headless_runtime_with_fonts(runtime, width, height, Vec::new())
}

/// Like `run_headless_runtime`, with application fonts. Each entry holds the
/// bytes of one font file, as in `HostConfig::with_font`. Pass the fonts that
/// the windowed host gets, so both hosts lay out and paint the same text.
pub fn run_headless_runtime_with_fonts<A: Application>(
    mut runtime: Runtime<A>,
    width: u32,
    height: u32,
    fonts: Vec<Vec<u8>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = DevtoolsServer::session_path()
        .ok_or_else(|| HostError::new("headless runtime requires SURFACE_DEVTOOLS_SESSION"))?;
    Capture::check_size(width, height)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let mut renderer =
        pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    AppFonts::new(fonts).install(&mut renderer.text);

    runtime.set_reduced_motion(true);
    runtime.set_host_methods(&[PAGE_SCREENSHOT]);
    runtime.set_trace_clock(Box::new(|| {
        let clock = crate::trace_file::TraceClock::now();
        Box::new(move || clock.now_ms())
    }));
    let mut stage = Gpu {
        renderer,
        width,
        height,
        start: Instant::now(),
    };
    stage.draw(&mut runtime)?;

    let (_server, requests) = DevtoolsServer::start_queued(path, runtime.app().title())?;
    for (request, reply) in requests {
        match answer(&mut runtime, &mut stage, request) {
            Ok(response) => reply.send(response),
            Err(failure) => {
                let (response, error) = *failure;
                reply.send(response);
                return Err(error.into());
            }
        }
    }
    Err(HostError::new("the headless DevTools server closed").into())
}

/// What draws the frames of a headless run.
trait Stage {
    type Frame;
    fn draw<A: Application>(&mut self, runtime: &mut Runtime<A>) -> Result<Self::Frame, AppError>;
    fn screenshot(&mut self, frame: Self::Frame, id: u64, params: &Value) -> Reply;
}

struct Gpu {
    renderer: Renderer,
    width: u32,
    height: u32,
    start: Instant,
}

impl Stage for Gpu {
    type Frame = ExtendedDisplayList;

    fn draw<A: Application>(&mut self, runtime: &mut Runtime<A>) -> Result<Self::Frame, AppError> {
        runtime.set_time(self.start.elapsed().as_secs_f64() * 1_000.);
        runtime.render_extended(
            self.width as f32,
            self.height as f32,
            &mut self.renderer.text,
        )
    }

    fn screenshot(&mut self, frame: Self::Frame, id: u64, params: &Value) -> Reply {
        match screenshot::params(params) {
            Ok(params) => screenshot::capture(
                &mut self.renderer,
                &frame,
                (self.width, self.height),
                1.,
                id,
                params,
            ),
            Err(message) => Reply::error(id, ErrorCode::InvalidParams, message),
        }
    }
}

/// The reply to one request. `Err` is a failure that ends the run, with the
/// reply to send first.
fn answer<A: Application, S: Stage>(
    runtime: &mut Runtime<A>,
    stage: &mut S,
    request: Request,
) -> Result<Reply, Box<(Reply, AppError)>> {
    let id = request.id;
    if request.v != VERSION {
        return Ok(Reply::error(
            id,
            ErrorCode::UnsupportedVersion,
            format!("use protocol version {VERSION}"),
        ));
    }
    let failed = |error: AppError| {
        Box::new((
            Reply::error(id, ErrorCode::RenderFailed, error.to_string()),
            error,
        ))
    };
    // As in a window that holds wakes, one run comes before the frame. The
    // window host's limit for a hidden window does not apply: a request is
    // the only thing that runs the app here, and it must see the latest data.
    runtime.wake().map_err(failed)?;
    let frame = stage.draw(runtime).map_err(failed)?;
    if request.method == PAGE_SCREENSHOT {
        return Ok(stage.screenshot(frame, id, &request.params));
    }
    let mutating = surface_devtools_protocol::is_mutating(&request.method);
    let response = runtime.execute_devtools(request);
    if mutating && response.ok {
        if let Err(error) = stage.draw(runtime) {
            let response = Reply::error(
                id,
                ErrorCode::RenderFailed,
                "the renderer failed after handling the action; application state may have changed",
            );
            return Err(Box::new((response, error)));
        }
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::mpsc;
    use surface::{Cell, CellGrid, Node, Role, TextMeasurer};
    use surface_app::View;

    /// Lays out with fixed metrics, so the test needs no GPU.
    struct Layout;
    impl TextMeasurer for Layout {
        fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
            (0., 0.)
        }
    }
    impl Stage for Layout {
        type Frame = ();
        fn draw<A: Application>(&mut self, runtime: &mut Runtime<A>) -> Result<(), AppError> {
            runtime.render_extended(200., 100., self).map(drop)
        }
        fn screenshot(&mut self, _: (), id: u64, _: &Value) -> Reply {
            Reply::error(id, ErrorCode::RenderFailed, "no GPU in this test")
        }
    }

    /// Reads a channel in `wake`, as an app with a worker does.
    struct Output {
        lines: mpsc::Receiver<String>,
        text: String,
    }
    impl Application for Output {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn wake(&mut self) {
            self.text.extend(self.lines.try_iter());
        }
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Text, self.text.clone()).id("output"))
        }
    }

    #[test]
    fn a_message_from_another_thread_is_in_the_next_snapshot() {
        let (send, lines) = mpsc::channel();
        let mut runtime = Runtime::new(Output {
            lines,
            text: "ready".into(),
        })
        .unwrap();
        let snapshot = |runtime: &mut Runtime<Output>| {
            let request = Request {
                v: VERSION,
                id: 1,
                method: "DOM.snapshot".into(),
                params: json!({}),
            };
            let reply = answer(runtime, &mut Layout, request).unwrap();
            assert!(reply.ok, "{reply:?}");
            format!("{reply:?}")
        };
        assert!(!snapshot(&mut runtime).contains("ready, done"));
        std::thread::spawn(move || send.send(", done".to_owned()).unwrap())
            .join()
            .unwrap();
        assert!(snapshot(&mut runtime).contains("ready, done"));
    }

    /// A terminal that reads its output in `wake`.
    struct Terminal {
        output: mpsc::Receiver<char>,
        screen: Vec<Cell>,
    }
    impl Application for Terminal {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn wake(&mut self) {
            for (cell, character) in self.screen.iter_mut().zip(self.output.try_iter()) {
                cell.character = character;
            }
        }
        fn view(&self) -> View<()> {
            let grid = CellGrid::new(4, 1, self.screen.clone()).unwrap();
            View::new(Node::new(Role::Group, "Terminal").cell_grid(grid))
        }
    }

    #[test]
    fn new_grid_content_is_in_the_next_snapshot() {
        let (send, output) = mpsc::channel();
        let mut runtime = Runtime::new(Terminal {
            output,
            screen: vec![Cell::EMPTY; 4],
        })
        .unwrap();
        let text = |runtime: &mut Runtime<Terminal>| {
            let request = Request {
                v: VERSION,
                id: 1,
                method: "DOM.snapshot".into(),
                params: json!({}),
            };
            let reply = answer(runtime, &mut Layout, request).unwrap();
            reply.result.unwrap()["dom"]["nodes"][0]["cell_grid"]["text"].clone()
        };
        assert_eq!(text(&mut runtime), "");
        std::thread::spawn(move || {
            "done"
                .chars()
                .for_each(|character| send.send(character).unwrap())
        })
        .join()
        .unwrap();
        assert_eq!(text(&mut runtime), "done");
    }

    #[test]
    fn answer_rejects_bad_version_and_handles_screenshot_and_missing_env() {
        struct EmptyApp;
        impl Application for EmptyApp {
            type Message = ();
            fn update(&mut self, (): ()) {}
            fn view(&self) -> surface_app::View<()> {
                surface_app::View::new(surface::Node::new(surface::Role::Window, "Empty"))
            }
        }
        struct ShotStage;
        impl Stage for ShotStage {
            type Frame = ();
            fn draw<A: Application>(&mut self, _: &mut Runtime<A>) -> Result<(), AppError> {
                Ok(())
            }
            fn screenshot(&mut self, _: (), id: u64, _: &Value) -> Reply {
                Reply::ok(id, serde_json::json!({"format": "png"}))
            }
        }
        let mut rt = Runtime::new(EmptyApp).unwrap();
        let bad = answer(
            &mut rt,
            &mut ShotStage,
            Request {
                v: 99,
                id: 1,
                method: "DOM.snapshot".into(),
                params: serde_json::json!({}),
            },
        )
        .unwrap();
        assert_eq!(bad.error.unwrap().code, ErrorCode::UnsupportedVersion);

        let shot = answer(
            &mut rt,
            &mut ShotStage,
            Request {
                v: VERSION,
                id: 2,
                method: PAGE_SCREENSHOT.into(),
                params: serde_json::json!({}),
            },
        )
        .unwrap();
        assert!(shot.ok);

        // Mutating request where post-action draw fails returns RenderFailed error tuple.
        struct FailSecondDraw(usize);
        impl Stage for FailSecondDraw {
            type Frame = ();
            fn draw<A: Application>(&mut self, _: &mut Runtime<A>) -> Result<(), AppError> {
                self.0 += 1;
                if self.0 == 1 {
                    Ok(())
                } else {
                    Err(AppError::MissingId("boom".into()))
                }
            }
            fn screenshot(&mut self, _: (), id: u64, _: &Value) -> Reply {
                Reply::ok(id, serde_json::json!({}))
            }
        }
        let mut fail_stage = FailSecondDraw(0);
        let err = answer(
            &mut rt,
            &mut fail_stage,
            Request {
                v: VERSION,
                id: 3,
                method: "Input.dispatch".into(),
                params: serde_json::json!({"events": [{"type": "pointer_move", "x": 1.0, "y": 1.0}]}),
            },
        )
        .unwrap_err();
        assert_eq!(err.0.error.unwrap().code, ErrorCode::RenderFailed);

        // Native bridge Reply::Native::send forwards response over channel.
        let (tx, rx) = mpsc::sync_channel(1);
        crate::devtools::Reply::Native(tx).send(jet_bridge_protocol::Response::ok(
            9,
            serde_json::json!(true),
        ));
        assert_eq!(rx.recv().unwrap().id, 9);
    }
}
