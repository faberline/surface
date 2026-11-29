//! Real offscreen GPU proof for an opt-in Badge fade. No window is created.

use surface::{Color, Length, Node, Rect, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, Application, Event, Runtime, View};
use surface_material::{BadgeContent, BadgeMotion, BadgedAnchorOptions, Theme};
use surface_wgpu::{Capture, Renderer, TextSystem};

const WIDTH: u32 = 200;
const HEIGHT: u32 = 120;

struct BadgeApp {
    acknowledged: bool,
    motion: BadgeMotion,
}

impl Application for BadgeApp {
    type Message = ();

    fn update(&mut self, (): ()) {
        self.acknowledged = true;
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        let content = if self.acknowledged {
            BadgeContent::Hidden
        } else {
            BadgeContent::Count(7)
        };
        self.motion.advance(&frame, content)
    }

    fn view(&self) -> View<()> {
        let theme = Theme::light();
        let name = if self.acknowledged {
            "Inbox"
        } else {
            "Inbox, 7 unread"
        };
        let owner = View::new(
            Node::new(Role::Button, name).id("owner").styled(
                Style::column()
                    .width(Length::Px(80.))
                    .height(Length::Px(48.))
                    .background(Color::rgb(210, 215, 220)),
            ),
        )
        .on_press(());
        let badge = theme.badged_anchor_with_motion(
            owner,
            "badge",
            BadgedAnchorOptions::default(),
            Rect::new(0., 0., WIDTH as f32, HEIGHT as f32),
            &self.motion,
        );
        View::new(
            Node::new(Role::Window, "").styled(
                Style::column()
                    .width(Length::Px(WIDTH as f32))
                    .height(Length::Px(HEIGHT as f32))
                    .padding(32.)
                    .background(Color::rgb(250, 250, 250)),
            ),
        )
        .children([badge])
    }
}

fn pixel(capture: &Capture, x: usize, y: usize) -> [u8; 4] {
    let offset = (y * capture.width as usize + x) * 4;
    capture.rgba[offset..offset + 4].try_into().unwrap()
}

fn save_if_requested(capture: &Capture, name: &str) {
    let Ok(path) = std::env::var("SURFACE_GPU_EVIDENCE") else {
        return;
    };
    let path = std::path::Path::new(&path).with_file_name(name);
    let file = std::fs::File::create(path).expect("create Badge GPU evidence PNG");
    let mut encoder = png::Encoder::new(file, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&capture.rgba)
        .unwrap();
}

fn delta(a: [u8; 4], b: [u8; 4]) -> u16 {
    a[..3]
        .iter()
        .zip(&b[..3])
        .map(|(x, y)| u16::from(x.abs_diff(*y)))
        .sum()
}

#[test]
#[ignore = "requires a native GPU; run explicitly, never skip a missing adapter"]
fn gpu_offscreen_badge_paints_intermediate_fade_and_keeps_owner_focus() {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&Default::default());
        let adapter = Renderer::request(&instance, None)
            .await
            .expect("a real GPU adapter is required");
        eprintln!("GPU Badge fade evidence: {:?}", adapter.get_info());
        let mut renderer = Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
            .await
            .unwrap();
        let mut text = TextSystem::default();
        let mut runtime = Runtime::new(BadgeApp {
            acknowledged: false,
            motion: BadgeMotion::new(BadgeContent::Count(7)),
        })
        .unwrap();
        runtime.set_reduced_motion(false);
        let mut frame = |runtime: &mut Runtime<BadgeApp>, ms: f64| {
            runtime.set_time(ms);
            let list = runtime
                .render_extended(WIDTH as f32, HEIGHT as f32, &mut text)
                .unwrap();
            renderer.capture_extended(&list, WIDTH, HEIGHT, 1.).unwrap()
        };
        frame(&mut runtime, 0.);
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        let full = frame(&mut runtime, 0.);
        assert_eq!(runtime.focused(), Some("owner"));
        let badge = runtime.dom().by_id("badge").expect("visible Badge face");
        let bounds = runtime.computed().unwrap().nodes[badge.index()].bounds;
        assert!(bounds.width >= 16. && bounds.height >= 16.);
        assert!(
            bounds.x >= 0.
                && bounds.y >= 0.
                && bounds.x + bounds.width <= WIDTH as f32
                && bounds.y + bounds.height <= HEIGHT as f32
        );
        let owner = runtime.dom().by_id("owner").unwrap();
        assert_eq!(runtime.dom().get(owner).unwrap().name(), "Inbox, 7 unread");
        assert!(runtime.activate("owner").unwrap());
        frame(&mut runtime, 10.); // The first hidden target starts the transition.
        let mid = frame(&mut runtime, 45.);
        assert_eq!(runtime.focused(), Some("owner"));
        let owner = runtime.dom().by_id("owner").unwrap();
        assert_eq!(runtime.dom().get(owner).unwrap().name(), "Inbox");
        assert!(runtime.app().motion.opacity() > 0. && runtime.app().motion.opacity() < 1.);
        let clear = frame(&mut runtime, 1000.);
        assert_eq!(runtime.focused(), Some("owner"));
        assert_eq!(runtime.app().motion.opacity(), 0.);
        let mut changed = 0;
        let mut intermediate = 0;
        for y in bounds.y.floor() as usize..(bounds.y + bounds.height).ceil() as usize {
            for x in bounds.x.floor() as usize..(bounds.x + bounds.width).ceil() as usize {
                let a = pixel(&full, x, y);
                let b = pixel(&mid, x, y);
                let c = pixel(&clear, x, y);
                if delta(a, c) > 6 {
                    changed += 1;
                    if delta(a, b) > 2 && delta(b, c) > 2 {
                        intermediate += 1;
                    }
                }
            }
        }
        assert!(changed >= 8, "Badge crop did not change: {changed}");
        assert!(
            intermediate >= 8,
            "Badge crop has no intermediate fade pixels: {intermediate}"
        );
        save_if_requested(&full, "badge-fade-full.png");
        save_if_requested(&mid, "badge-fade-mid.png");
        save_if_requested(&clear, "badge-fade-clear.png");
        eprintln!("Badge crop {bounds:?}: changed={changed}, intermediate={intermediate}");
    });
}
