use std::{error::Error, fs::File, path::Path};

use surface::{Color, Length, Node, Role, Style};
use surface_app::{Application, EditKey, Event, Runtime, View};
use surface_material::{
    shape::LayoutDirection, CarouselInput, CarouselItem, CarouselKind, CarouselLayout,
    CarouselOptions, CarouselOrientation, CarouselState, Theme,
};
use surface_wgpu::{Capture, Renderer};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 560;
const COUNT: usize = 6;
const COLORS: [[u8; 3]; COUNT] = [
    [224, 48, 52], [35, 112, 214], [30, 148, 86], [208, 128, 32], [118, 70, 184], [16, 145, 155],
];

#[derive(Clone, Copy)]
struct Config {
    orientation: CarouselOrientation,
    direction: LayoutDirection,
}

impl Config {
    fn options(self) -> CarouselOptions<'static> {
        CarouselOptions {
            id: "audit-carousel",
            name: "Full Screen axis audit",
            kind: CarouselKind::FullScreen,
            orientation: self.orientation,
            direction: self.direction,
            viewport: (WIDTH as f32, HEIGHT as f32),
            preferred_item_extent: WIDTH as f32,
            reduced_motion: false,
        }
    }

    fn layout(self) -> CarouselLayout {
        CarouselLayout::new(self.options(), &[1.; COUNT])
    }
}

struct Probe {
    config: Config,
    state: CarouselState,
    activations: usize,
}

#[derive(Clone)]
enum Message {
    Input(CarouselInput),
    Activate,
}

impl Application for Probe {
    type Message = Message;

    fn update(&mut self, message: Self::Message) {
        match message {
            Message::Input(input) => {
                self.state.apply(input, &self.config.layout());
            }
            Message::Activate => self.activations += 1,
        }
    }

    fn view(&self) -> View<Self::Message> {
        let config = self.config;
        let options = config.options();
        let layout = config.layout();
        let items = (0..COUNT).map(|index| {
            let color = COLORS[index];
            CarouselItem {
                id: format!("full-screen-item-{index}"),
                label: format!("Full Screen page {} of {COUNT}", index + 1),
                aspect_ratio: 1.,
                content: View::new(
                    Node::new(Role::Group, format!("page color {index}"))
                        .styled(
                            Style::column()
                                .width(Length::Percent(1.))
                                .height(Length::Percent(1.))
                                .background(Color::rgb(color[0], color[1], color[2])),
                        ),
                ),
                on_activate: Message::Activate,
                disabled: false,
            }
        });
        let carousel = Theme::dark().carousel(options, &layout, &self.state, items.collect(), Message::Input);
        View::new(Node::new(Role::Window, "Full Screen axis audit")).children([carousel])
    }
}

fn save_png(capture: &Capture, path: &Path) -> Result<(), Box<dyn Error>> {
    let file = File::create_new(path)?;
    let mut encoder = png::Encoder::new(file, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&capture.rgba)?;
    Ok(())
}

fn render(
    renderer: &mut Renderer,
    config: Config,
    state: CarouselState,
    output: &Path,
    label: &str,
) -> Result<(Runtime<Probe>, String, [u8; 4]), Box<dyn Error>> {
    let mut runtime = Runtime::new(Probe { config, state, activations: 0 })?;
    let display = runtime.render_extended(WIDTH as f32, HEIGHT as f32, &mut renderer.text)?;
    let capture = renderer.capture_extended(&display, WIDTH, HEIGHT, 1.)?;
    let name = format!("{label}.png");
    let offset = (WIDTH as usize + 1) * 4;
    let edge_pixel = capture.rgba[offset..offset + 4].try_into().expect("RGBA pixel");
    save_png(&capture, &output.join(&name))?;
    Ok((runtime, name, edge_pixel))
}

fn assert_semantics(runtime: &Runtime<Probe>, index: usize) -> Result<(), Box<dyn Error>> {
    let id = format!("full-screen-item-{index}");
    let node_id = runtime.dom().by_id(&id).ok_or("missing item semantics")?;
    let node = runtime.dom().get(node_id)?;
    assert_eq!(node.role(), Role::Button);
    assert_eq!(node.name(), format!("Full Screen page {} of {COUNT}", index + 1));
    Ok(())
}

fn capture_axis(
    renderer: &mut Renderer,
    out: &Path,
    label: &str,
    config: Config,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let layout = config.layout();
    assert_eq!(layout.item_count(), COUNT);
    let mut state = CarouselState::default();
    assert!(state.apply(CarouselInput::Focus(0), &layout));
    assert_eq!(state.active_index(&layout), Some(0));
    assert_eq!(state.offset(), 0.);

    let (mut runtime, start_png, start_edge) = render(renderer, config, state, out, &format!("{label}-start"))?;
    assert_semantics(&runtime, 0)?;
    let start_focus = layout.slots(0.)[0].bounds;
    assert_eq!((start_focus.width, start_focus.height), (WIDTH as f32, HEIGHT as f32));
    assert_eq!((start_focus.x, start_focus.y), (0., 0.));

    runtime.dispatch(Event::FocusNext { reverse: false })?;
    let edit_key = match (config.orientation, config.direction) {
        (CarouselOrientation::Horizontal, LayoutDirection::RightToLeft) => EditKey::Left,
        (CarouselOrientation::Horizontal, LayoutDirection::LeftToRight) => EditKey::Right,
        (CarouselOrientation::Vertical, _) => EditKey::Down,
    };
    runtime.dispatch(Event::Edit { key: edit_key, extend: false, by_word: false })?;
    let _ = runtime.render_extended(WIDTH as f32, HEIGHT as f32, &mut renderer.text)?;
    assert_eq!(runtime.focused(), Some("full-screen-item-1"));
    assert_eq!(runtime.app().state.active_index(&layout), Some(1));
    assert_eq!(runtime.app().activations, 0, "focus navigation activated an item");
    assert_semantics(&runtime, 1)?;
    let focus_offset = runtime.app().state.offset();
    drop(runtime);
    let mut focus_state = CarouselState::default();
    assert!(focus_state.apply(CarouselInput::Focus(1), &layout));
    let (_, focus_png, focus_edge) = render(renderer, config, focus_state, out, &format!("{label}-focus-next"))?;

    let mut settling = CarouselState::default();
    assert!(settling.apply(CarouselInput::GoTo(2), &layout));
    assert!(settling.advance(Some(100.), false, &layout).request_next);
    let mid = settling.advance(Some(250.), false, &layout);
    assert!(mid.request_next);
    let mid_offset = settling.offset();
    assert!(mid_offset > layout.item_offset(0).unwrap() && mid_offset < layout.item_offset(2).unwrap());
    let (_, settle_png, _) = render(renderer, config, settling, out, &format!("{label}-settle-mid"))?;

    let mut endpoint = CarouselState::default();
    assert!(!endpoint.apply(CarouselInput::GoTo(COUNT), &layout));
    assert!(endpoint.apply(CarouselInput::GoTo(COUNT - 1), &layout));
    assert!(endpoint.advance(Some(300.), false, &layout).request_next);
    assert!(!endpoint.advance(Some(700.), false, &layout).request_next);
    assert_eq!(endpoint.active_index(&layout), Some(COUNT - 1));
    assert_eq!(endpoint.offset(), layout.item_offset(COUNT - 1).unwrap());
    assert_eq!(endpoint.offset(), layout.max_offset());
    let end_focus = layout.slots(endpoint.offset())[COUNT - 1].bounds;
    assert_eq!((end_focus.width, end_focus.height), (WIDTH as f32, HEIGHT as f32));
    assert_eq!((end_focus.x, end_focus.y), (0., 0.));
    let (runtime, end_png, end_edge) = render(renderer, config, endpoint, out, &format!("{label}-endpoint"))?;
    assert_semantics(&runtime, COUNT - 1)?;

    Ok(serde_json::json!({
        "axis": if config.orientation == CarouselOrientation::Horizontal {"horizontal"} else {"vertical"},
        "direction": if config.direction == LayoutDirection::RightToLeft {"rtl"} else {"ltr"},
        "viewport": [WIDTH, HEIGHT],
        "first_bounds": [start_focus.x, start_focus.y, start_focus.width, start_focus.height],
        "focus_next_offset": focus_offset,
        "intermediate_settle_offset": mid_offset,
        "last_bounds": [end_focus.x, end_focus.y, end_focus.width, end_focus.height],
        "snap_offsets": (0..COUNT).map(|index| layout.item_offset(index).unwrap()).collect::<Vec<_>>(),
        "active_endpoint": COUNT - 1,
        "activation_count_during_focus": 0,
        "edge_pixels": {"start": start_edge, "focus_next": focus_edge, "endpoint": end_edge},
        "expected_start_color": [COLORS[0][0], COLORS[0][1], COLORS[0][2], 255],
        "expected_focus_color": [COLORS[1][0], COLORS[1][1], COLORS[1][2], 255],
        "expected_end_color": [COLORS[COUNT - 1][0], COLORS[COUNT - 1][1], COLORS[COUNT - 1][2], 255],
        "captures": {"start": start_png, "focus_next": focus_png, "settle_mid": settle_png, "endpoint": end_png}
    }))
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = std::env::args().nth(1).ok_or("output directory required")?;
    let output = Path::new(&output);
    std::fs::create_dir(output)?;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let adapter = pollster::block_on(Renderer::request(&instance, None))?;
    let adapter_info = format!("{:?}", adapter.get_info());
    assert!(adapter_info.contains("Metal"), "expected a Metal adapter: {adapter_info}");
    let mut renderer = pollster::block_on(Renderer::new(&adapter, wgpu::TextureFormat::Rgba8Unorm))?;
    let horizontal = capture_axis(&mut renderer, output, "full-screen-horizontal-rtl",
        Config { orientation: CarouselOrientation::Horizontal, direction: LayoutDirection::RightToLeft })?;
    let vertical = capture_axis(&mut renderer, output, "full-screen-vertical-ltr",
        Config { orientation: CarouselOrientation::Vertical, direction: LayoutDirection::LeftToRight })?;
    std::fs::write(output.join("report.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "adapter": adapter_info,
        "kind": "FullScreen",
        "caller_owned_advance": true,
        "horizontal": horizontal,
        "vertical": vertical,
        "limits": ["offscreen Runtime rendering, not the Gallery", "not live touch hardware or live screen-reader speech"]
    }))?)?;
    Ok(())
}
