//! Box-drawing and block characters (U+2500 to U+259F) as shapes that fill
//! their cell. No font takes part, so neighboring cells join at every row
//! height and scale.
//!
//! All positions are whole physical pixels taken from the cell edges, which
//! neighbors share. The pieces of one character never overlap, so a
//! translucent color is not painted twice.

use surface::Color;

use crate::cell_grid::{Kind, Quad};

/// Whether the grid draws `character` itself instead of shaping it.
pub(crate) fn is_shape(character: char) -> bool {
    ('\u{2500}'..='\u{259F}').contains(&character)
}

/// The weight of the line from the center of a cell to one of its edges.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arm {
    None,
    Light,
    Heavy,
    Double,
}

/// The arms of U+2500 to U+257F in the order up, right, down, left, with
/// `0` none, `1` light, `2` heavy and `3` double. Dashed lines list their
/// direction; arcs and diagonals are `0000` and drawn on their own.
#[rustfmt::skip]
const ARMS: [&[u8; 4]; 128] = [
    // ─ ━ │ ┃ ┄ ┅ ┆ ┇
    b"0101", b"0202", b"1010", b"2020", b"0101", b"0202", b"1010", b"2020",
    // ┈ ┉ ┊ ┋ ┌ ┍ ┎ ┏
    b"0101", b"0202", b"1010", b"2020", b"0110", b"0210", b"0120", b"0220",
    // ┐ ┑ ┒ ┓ └ ┕ ┖ ┗
    b"0011", b"0012", b"0021", b"0022", b"1100", b"1200", b"2100", b"2200",
    // ┘ ┙ ┚ ┛ ├ ┝ ┞ ┟
    b"1001", b"1002", b"2001", b"2002", b"1110", b"1210", b"2110", b"1120",
    // ┠ ┡ ┢ ┣ ┤ ┥ ┦ ┧
    b"2120", b"2210", b"1220", b"2220", b"1011", b"1012", b"2011", b"1021",
    // ┨ ┩ ┪ ┫ ┬ ┭ ┮ ┯
    b"2021", b"2012", b"1022", b"2022", b"0111", b"0112", b"0211", b"0212",
    // ┰ ┱ ┲ ┳ ┴ ┵ ┶ ┷
    b"0121", b"0122", b"0221", b"0222", b"1101", b"1102", b"1201", b"1202",
    // ┸ ┹ ┺ ┻ ┼ ┽ ┾ ┿
    b"2101", b"2102", b"2201", b"2202", b"1111", b"1112", b"1211", b"1212",
    // ╀ ╁ ╂ ╃ ╄ ╅ ╆ ╇
    b"2111", b"1121", b"2121", b"2112", b"2211", b"1122", b"1221", b"2212",
    // ╈ ╉ ╊ ╋ ╌ ╍ ╎ ╏
    b"1222", b"2122", b"2221", b"2222", b"0101", b"0202", b"1010", b"2020",
    // ═ ║ ╒ ╓ ╔ ╕ ╖ ╗
    b"0303", b"3030", b"0310", b"0130", b"0330", b"0013", b"0031", b"0033",
    // ╘ ╙ ╚ ╛ ╜ ╝ ╞ ╟
    b"1300", b"3100", b"3300", b"1003", b"3001", b"3003", b"1310", b"3130",
    // ╠ ╡ ╢ ╣ ╤ ╥ ╦ ╧
    b"3330", b"1013", b"3031", b"3033", b"0313", b"0131", b"0333", b"1303",
    // ╨ ╩ ╪ ╫ ╬ ╭ ╮ ╯
    b"3101", b"3303", b"1313", b"3131", b"3333", b"0000", b"0000", b"0000",
    // ╰ ╱ ╲ ╳ ╴ ╵ ╶ ╷
    b"0000", b"0000", b"0000", b"0000", b"0001", b"1000", b"0100", b"0010",
    // ╸ ╹ ╺ ╻ ╼ ╽ ╾ ╿
    b"0002", b"2000", b"0200", b"0020", b"0201", b"1020", b"0102", b"2010",
];

fn arms(character: char) -> [Arm; 4] {
    ARMS[character as usize - 0x2500].map(|weight| match weight {
        b'1' => Arm::Light,
        b'2' => Arm::Heavy,
        b'3' => Arm::Double,
        _ => Arm::None,
    })
}

/// A rectangle in pixels from the top left of the cell.
type Piece = [f32; 4];

/// Where the lines of one axis run across a cell of `extent` pixels.
#[derive(Clone, Copy)]
struct Axis {
    extent: f32,
    /// The start of a centered light line.
    center: f32,
    light: f32,
}

impl Axis {
    fn new(extent: f32, light: f32) -> Self {
        Self {
            extent,
            center: ((extent - light) / 2.).floor(),
            light,
        }
    }

    /// The pixel spans across a line of this weight, from low to high.
    fn tracks(self, arm: Arm) -> Vec<(f32, f32)> {
        let Self {
            extent,
            center,
            light,
        } = self;
        match arm {
            Arm::None => Vec::new(),
            Arm::Light => vec![(center, center + light)],
            Arm::Heavy => {
                let start = ((extent - 2. * light) / 2.).floor();
                vec![(start, start + 2. * light)]
            }
            Arm::Double => vec![
                (center - light, center),
                (center + light, center + 2. * light),
            ],
        }
    }
}

/// The straight lines of one box-drawing character.
///
/// Each arm runs from its cell edge to the junction. `along` is the axis the
/// arm runs on and `across` the one it is placed on. The junction rules give
/// where the arm stops, measured for an arm that goes toward larger
/// coordinates: it starts there and ends at the far edge. An arm that goes
/// the other way is its mirror image about the light center line.
fn lines(character: char, width: f32, height: f32, light: f32) -> Vec<Piece> {
    let [up, right, down, left] = arms(character);
    let x = Axis::new(width, light);
    let y = Axis::new(height, light);
    let mut pieces = Vec::new();
    // (arm, opposite, the two perpendicular arms from low to high, axes,
    // horizontal, toward larger coordinates)
    for (arm, opposite, low, high, along, across, horizontal, forward) in [
        (right, left, up, down, x, y, true, true),
        (left, right, up, down, x, y, true, false),
        (down, up, left, right, y, x, false, true),
        (up, down, left, right, y, x, false, false),
    ] {
        for (track, (near, far)) in across.tracks(arm).into_iter().enumerate() {
            let (same, other) = if track == 0 { (low, high) } else { (high, low) };
            // The junction as a start offset from the light center line.
            let start = if arm == Arm::Double {
                match (same, other) {
                    // Turn into the near line of a double arm.
                    (Arm::Double, _) => light,
                    (Arm::None, Arm::Double) => -light,
                    _ => 0.,
                }
            } else if opposite != Arm::None {
                0.
            } else if low == Arm::Double || high == Arm::Double {
                if low == high {
                    light
                } else {
                    -light
                }
            } else {
                // Cover the widest single line that this arm meets.
                [low, high]
                    .into_iter()
                    .flat_map(|arm| along.tracks(arm))
                    .map(|(near, _)| near - along.center)
                    .fold(0., f32::min)
            };
            let (from, to) = if forward {
                (along.center + start, along.extent)
            } else {
                (0., along.center + light - start)
            };
            pieces.push(if horizontal {
                [from, near, to, far]
            } else {
                [near, from, far, to]
            });
        }
    }
    pieces
}

/// A dashed line with `count` dashes in the cell. Half a gap sits at each
/// end, so the dashes of neighboring cells keep one rhythm.
fn dashes(character: char, count: u32, width: f32, height: f32, light: f32) -> Vec<Piece> {
    let [up, right, ..] = arms(character);
    let horizontal = up == Arm::None;
    let arm = if horizontal { right } else { up };
    let (along, across) = if horizontal {
        (width, height)
    } else {
        (height, width)
    };
    let Some(&(near, far)) = Axis::new(across, light).tracks(arm).first() else {
        return Vec::new();
    };
    let period = along / count as f32;
    let gap = (period / 4.).round().max(light);
    (0..count)
        .map(|index| {
            let start = (index as f32 * period).round() + (gap / 2.).floor();
            let end = ((index + 1) as f32 * period).round() - (gap / 2.).ceil();
            let end = end.max(start + 1.);
            if horizontal {
                [start, near, end, far]
            } else {
                [near, start, far, end]
            }
        })
        .collect()
}

/// The blocks and quadrants of U+2580 to U+259F, without the shades.
fn blocks(character: char, width: f32, height: f32) -> Vec<Piece> {
    // A boundary at `eighths` of an extent. Complementary blocks share it,
    // and the smallest block keeps one pixel.
    let at = |extent: f32, eighths: u32| {
        (extent * eighths as f32 / 8.)
            .round()
            .clamp(1., (extent - 1.).max(1.))
    };
    let (half_x, half_y) = (at(width, 4), at(height, 4));
    let code = character as u32;
    match code {
        0x2580 => vec![[0., 0., width, half_y]],
        0x2581..=0x2587 => vec![[0., at(height, 0x2588 - code), width, height]],
        0x2588 => vec![[0., 0., width, height]],
        0x2589..=0x258F => vec![[0., 0., at(width, 0x2590 - code), height]],
        0x2590 => vec![[half_x, 0., width, height]],
        0x2594 => vec![[0., 0., width, at(height, 1)]],
        0x2595 => vec![[at(width, 7), 0., width, height]],
        _ => {
            // Bits: upper left, upper right, lower left, lower right.
            let quadrants: u8 = match code {
                0x2596 => 0b0100,
                0x2597 => 0b1000,
                0x2598 => 0b0001,
                0x2599 => 0b1101,
                0x259A => 0b1001,
                0x259B => 0b0111,
                0x259C => 0b1011,
                0x259D => 0b0010,
                0x259E => 0b0110,
                0x259F => 0b1110,
                _ => 0,
            };
            [
                [0., 0., half_x, half_y],
                [half_x, 0., width, half_y],
                [0., half_y, half_x, height],
                [half_x, half_y, width, height],
            ]
            .into_iter()
            .enumerate()
            .filter(|(bit, _)| quadrants & (1 << bit) != 0)
            .map(|(_, piece)| piece)
            .collect()
        }
    }
}

/// The same area as `pieces` in rectangles that do not overlap.
fn disjoint(pieces: &[Piece]) -> Vec<Piece> {
    let mut edges: Vec<f32> = pieces.iter().flat_map(|p| [p[1], p[3]]).collect();
    edges.sort_by(f32::total_cmp);
    edges.dedup();
    let mut out: Vec<Piece> = Vec::new();
    for band in edges.windows(2) {
        let (top, bottom) = (band[0], band[1]);
        let mut spans: Vec<(f32, f32)> = pieces
            .iter()
            .filter(|p| p[1] <= top && p[3] >= bottom && p[2] > p[0])
            .map(|p| (p[0], p[2]))
            .collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut merged: Vec<(f32, f32)> = Vec::with_capacity(spans.len());
        for (left, right) in spans {
            match merged.last_mut() {
                Some(last) if left <= last.1 => last.1 = last.1.max(right),
                _ => merged.push((left, right)),
            }
        }
        for (left, right) in merged {
            // Grow the rectangle above when it has the same span.
            match out
                .iter_mut()
                .find(|p| p[0] == left && p[2] == right && p[3] == top)
            {
                Some(above) => above[3] = bottom,
                None => out.push([left, top, right, bottom]),
            }
        }
    }
    out
}

/// Keep the part of a convex polygon where `side` is not negative.
fn clip(polygon: &[[f32; 2]], side: impl Fn([f32; 2]) -> f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(polygon.len() + 1);
    for (index, &from) in polygon.iter().enumerate() {
        let to = polygon[(index + 1) % polygon.len()];
        let (a, b) = (side(from), side(to));
        if a >= 0. {
            out.push(from);
        }
        if (a >= 0.) != (b >= 0.) {
            let t = a / (a - b);
            out.push([
                from[0] + (to[0] - from[0]) * t,
                from[1] + (to[1] - from[1]) * t,
            ]);
        }
    }
    out
}

/// The diagonals from corner to corner of the cell `edges`.
fn diagonals(character: char, edges: [f32; 4], light: f32, color: Color, out: &mut Vec<Quad>) {
    let [left, top, right, bottom] = edges;
    let rising = ([left, bottom], [right, top]);
    let falling = ([left, top], [right, bottom]);
    let lines: &[_] = match character {
        '╱' => &[rising],
        '╲' => &[falling],
        _ => &[rising, falling],
    };
    // The signed distance of a point from a line.
    let distance = |(from, to): ([f32; 2], [f32; 2])| {
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = dx.hypot(dy);
        move |p: [f32; 2]| ((p[1] - from[1]) * dx - (p[0] - from[0]) * dy) / length
    };
    let half = light / 2.;
    for (index, &line) in lines.iter().enumerate() {
        let of = distance(line);
        let cell = vec![[left, top], [right, top], [right, bottom], [left, bottom]];
        // One pixel more than the line, for its soft edge.
        let strip = clip(&clip(&cell, |p| half + 1. - of(p)), |p| of(p) + half + 1.);
        // The second line of a cross leaves out the first one.
        let parts = match index.checked_sub(1).map(|first| distance(lines[first])) {
            Some(first) => vec![
                clip(&strip, |p| first(p) - half),
                clip(&strip, |p| -first(p) - half),
            ],
            None => vec![strip],
        };
        for part in parts.into_iter().filter(|part| part.len() > 2) {
            out.push(Quad {
                edges,
                color,
                kind: Kind::Line {
                    points: part.iter().map(|&p| (p, of(p) + half)).collect(),
                    width: light,
                },
            });
        }
    }
}

/// A rounded corner: one outline of a rounded rectangle that reaches far
/// past the cell, cut to the cell. The quarter circle and both straight ends
/// are then one stroke.
fn arc(character: char, edges: [f32; 4], light: f32, color: Color) -> Quad {
    let [left, top, right, bottom] = edges;
    let x = left + Axis::new(right - left, light).center;
    let y = top + Axis::new(bottom - top, light).center;
    let (center_x, center_y) = (x + light / 2., y + light / 2.);
    // Half the cell width, less what the pixel grid needs so that the circle
    // ends inside the cell on every side.
    let radius = ((right - left) / 2.)
        .min(center_x - left)
        .min(right - center_x)
        .min(center_y - top)
        .min(bottom - center_y)
        .max(0.);
    let outer = radius + light / 2.;
    let far = 2. * ((right - left).max(bottom - top) + outer);
    let (to_right, to_bottom) = match character {
        '╭' => (true, true),
        '╮' => (false, true),
        '╯' => (false, false),
        _ => (true, false),
    };
    let (from_x, end_x) = if to_right {
        (x, x + far)
    } else {
        (x + light - far, x + light)
    };
    let (from_y, end_y) = if to_bottom {
        (y, y + far)
    } else {
        (y + light - far, y + light)
    };
    Quad {
        edges,
        color,
        kind: Kind::Arc {
            frame: [from_x, from_y, end_x, end_y],
            radius: outer,
            width: light,
        },
    }
}

/// Add the shape of `character` in the cell `edges`, which are whole
/// physical pixels. `light` is the width of a light line in pixels.
pub(crate) fn push(
    character: char,
    edges: [f32; 4],
    light: f32,
    color: Color,
    out: &mut Vec<Quad>,
) {
    let [left, top, right, bottom] = edges;
    let (width, height) = (right - left, bottom - top);
    if width <= 0. || height <= 0. {
        return;
    }
    let mut color = color;
    let pieces = match character {
        '╭' | '╮' | '╯' | '╰' => {
            out.push(arc(character, edges, light, color));
            return;
        }
        '╱' | '╲' | '╳' => {
            diagonals(character, edges, light, color, out);
            return;
        }
        '┄'..='┇' => dashes(character, 3, width, height, light),
        '┈'..='┋' => dashes(character, 4, width, height, light),
        '╌'..='╏' => dashes(character, 2, width, height, light),
        '\u{2500}'..='\u{257F}' => disjoint(&lines(character, width, height, light)),
        '░' | '▒' | '▓' => {
            let quarters = character as u32 - 0x2590;
            color.3 = ((u32::from(color.3) * quarters + 2) / 4) as u8;
            vec![[0., 0., width, height]]
        }
        _ => blocks(character, width, height),
    };
    // A cell too small for its lines keeps what lies inside it.
    out.extend(pieces.into_iter().filter_map(|[l, t, r, b]| {
        let piece = [
            left + l.max(0.),
            top + t.max(0.),
            left + r.min(width),
            top + b.min(height),
        ];
        (piece[2] > piece[0] && piece[3] > piece[1]).then_some(Quad {
            edges: piece,
            color,
            kind: Kind::Fill,
        })
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK: Color = Color(255, 255, 255, 255);

    fn shape(character: char, width: u32, height: u32, light: u32) -> Vec<Quad> {
        let mut out = Vec::new();
        push(
            character,
            [0., 0., width as f32, height as f32],
            light as f32,
            INK,
            &mut out,
        );
        out
    }

    /// The coverage of each pixel of a cell, as the quad shader computes it
    /// at pixel centers, summed over the quads.
    fn raster(quads: &[Quad], width: u32, height: u32) -> Vec<f32> {
        let smooth = |distance: f32| {
            let t = (distance + 0.5).clamp(0., 1.);
            1. - t * t * (3. - 2. * t)
        };
        let mut pixels = vec![0.; (width * height) as usize];
        for quad in quads {
            for row in 0..height {
                for column in 0..width {
                    let p = [column as f32 + 0.5, row as f32 + 0.5];
                    let [l, t, r, b] = quad.edges;
                    if p[0] < l || p[0] > r || p[1] < t || p[1] > b {
                        continue;
                    }
                    let coverage = match &quad.kind {
                        Kind::Fill | Kind::Outline(_) => 1.,
                        Kind::Arc {
                            frame,
                            radius,
                            width,
                        } => {
                            let size = [frame[2] - frame[0], frame[3] - frame[1]];
                            let q: [f32; 2] = std::array::from_fn(|i| {
                                (p[i] - frame[i] - size[i] / 2.).abs() - (size[i] / 2. - radius)
                            });
                            let distance =
                                q[0].max(0.).hypot(q[1].max(0.)) + q[0].max(q[1]).min(0.) - radius;
                            smooth(distance) - smooth(distance + width)
                        }
                        Kind::Line { points, width } => {
                            // Inside the convex polygon, the offset is linear.
                            let cross = |a: [f32; 2], b: [f32; 2]| {
                                (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
                            };
                            let turns: Vec<f32> = (0..points.len())
                                .map(|i| cross(points[i].0, points[(i + 1) % points.len()].0))
                                .collect();
                            if !(turns.iter().all(|t| *t >= -1e-3)
                                || turns.iter().all(|t| *t <= 1e-3))
                            {
                                continue;
                            }
                            offset(points, p)
                                .map_or(0., |v| smooth((v - width / 2.).abs() - width / 2.))
                        }
                    };
                    pixels[(row * width + column) as usize] += coverage;
                }
            }
        }
        pixels
    }

    /// The line offset at `p` from three vertices of the polygon.
    fn offset(points: &[([f32; 2], f32)], p: [f32; 2]) -> Option<f32> {
        let (a, va) = points[0];
        for i in 1..points.len() - 1 {
            let (b, vb) = points[i];
            let (c, vc) = points[i + 1];
            let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            if det.abs() < 1e-3 {
                continue;
            }
            let s = ((p[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (p[1] - a[1])) / det;
            let t = ((b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1])) / det;
            return Some(va + s * (vb - va) + t * (vc - va));
        }
        None
    }

    /// Cell sizes of 7.8 by 17 and 20 logical pixels at the supported test
    /// scales, with the light line of each scale. A fractional scale gives
    /// neighbors sizes one pixel apart.
    fn sizes() -> Vec<(u32, u32, u32)> {
        let mut sizes = Vec::new();
        for scale in [1f32, 1.25, 1.5, 2.] {
            for line in [17f32, 20.] {
                let light = scale.round().max(1.) as u32;
                let width = (7.8 * scale) as u32;
                let height = (line * scale) as u32;
                for extra in [(0, 0), (1, 1)] {
                    sizes.push((width + extra.0, height + extra.1, light));
                }
            }
        }
        sizes
    }

    /// The covered pixels along one edge: 0 top, 1 right, 2 bottom, 3 left.
    fn edge(pixels: &[f32], width: u32, height: u32, side: usize) -> Vec<bool> {
        let at = |column: u32, row: u32| pixels[(row * width + column) as usize] > 0.99;
        match side {
            0 => (0..width).map(|column| at(column, 0)).collect(),
            1 => (0..height).map(|row| at(width - 1, row)).collect(),
            2 => (0..width).map(|column| at(column, height - 1)).collect(),
            _ => (0..height).map(|row| at(0, row)).collect(),
        }
    }

    #[test]
    fn every_character_draws_inside_its_cell_without_overlap() {
        for (width, height, light) in sizes() {
            for character in '\u{2500}'..='\u{259F}' {
                let quads = shape(character, width, height, light);
                let what = format!("{character} at {width}x{height}, light {light}");
                assert!(!quads.is_empty(), "{what}");
                for quad in &quads {
                    let [l, t, r, b] = quad.edges;
                    assert!(
                        l >= 0. && t >= 0. && r <= width as f32 && b <= height as f32,
                        "{what}: {quad:?}"
                    );
                    if let Kind::Line { points, .. } = &quad.kind {
                        assert!(points
                            .iter()
                            .all(|([x, y], _)| (-1e-3..=width as f32 + 1e-3).contains(x)
                                && (-1e-3..=height as f32 + 1e-3).contains(y)));
                    }
                }
                let pixels = raster(&quads, width, height);
                assert!(pixels.iter().any(|p| *p > 0.5), "{what}");
                // A diagonal's soft edges may add a little over one.
                let limit = if character == '╳' { 1.6 } else { 1.001 };
                assert!(pixels.iter().all(|p| *p <= limit), "{what}");
            }
        }
    }

    /// Every character with an arm toward an edge covers the same pixels of
    /// that edge as the straight line of the same weight. So any two
    /// neighbors with matching arms join, at every size.
    #[test]
    fn line_ends_match_across_shared_edges() {
        for (width, height, light) in sizes() {
            let reference = |weight: Arm, side: usize| {
                let character = match (weight, side % 2 == 1) {
                    (Arm::Light, true) => '─',
                    (Arm::Heavy, true) => '━',
                    (Arm::Double, true) => '═',
                    (Arm::Light, false) => '│',
                    (Arm::Heavy, false) => '┃',
                    (Arm::Double, false) => '║',
                    (Arm::None, _) => ' ',
                };
                if weight == Arm::None {
                    let length = if side % 2 == 1 { height } else { width };
                    return vec![false; length as usize];
                }
                let pixels = raster(&shape(character, width, height, light), width, height);
                edge(&pixels, width, height, side)
            };
            for character in '\u{2500}'..='\u{257F}' {
                if matches!(character, '┄'..='┋' | '╌'..='╏' | '╱'..='╳') {
                    continue;
                }
                let [up, right, down, left] = match character {
                    '╭' => [Arm::None, Arm::Light, Arm::Light, Arm::None],
                    '╮' => [Arm::None, Arm::None, Arm::Light, Arm::Light],
                    '╯' => [Arm::Light, Arm::None, Arm::None, Arm::Light],
                    '╰' => [Arm::Light, Arm::Light, Arm::None, Arm::None],
                    _ => arms(character),
                };
                let pixels = raster(&shape(character, width, height, light), width, height);
                for (side, weight) in [up, right, down, left].into_iter().enumerate() {
                    assert_eq!(
                        edge(&pixels, width, height, side),
                        reference(weight, side),
                        "{character} side {side} at {width}x{height}, light {light}"
                    );
                }
            }
        }
    }

    #[test]
    fn line_widths_follow_light_heavy_and_double() {
        for light in [1u32, 2] {
            let lit = |character| {
                let pixels = raster(&shape(character, 9, 20, light), 9, 20);
                edge(&pixels, 9, 20, 3)
                    .iter()
                    .enumerate()
                    .filter_map(|(row, on)| on.then_some(row as u32))
                    .collect::<Vec<_>>()
            };
            let thin = lit('─');
            assert_eq!(thin.len() as u32, light);
            assert_eq!(lit('━').len() as u32, 2 * light);
            let double = lit('═');
            assert_eq!(double.len() as u32, 2 * light);
            // One light line of space, where the single line runs.
            assert_eq!(double[0] + light, thin[0]);
            assert_eq!(double[light as usize], thin[0] + light);
        }
    }

    #[test]
    fn double_junctions_keep_their_inside_open() {
        let pixels = raster(&shape('╬', 9, 17, 1), 9, 17);
        let lit = |x: usize, y: usize| pixels[y * 9 + x] > 0.5;
        // Vertical lines at columns 3 and 5, horizontal at rows 7 and 9.
        assert!(!lit(4, 8), "the middle");
        for (x, y) in [(4, 7), (4, 9), (3, 8), (5, 8)] {
            assert!(!lit(x, y), "the channel at {x},{y}");
        }
        for (x, y) in [(3, 7), (5, 7), (3, 9), (5, 9)] {
            assert!(lit(x, y), "the corner at {x},{y}");
        }
        let corner = raster(&shape('╔', 9, 17, 1), 9, 17);
        for (x, y) in [(3, 7), (5, 9), (8, 7), (3, 16)] {
            assert!(corner[y * 9 + x] > 0.5, "{x},{y}");
        }
        assert!(corner[8 * 9 + 4] < 0.5);
    }

    #[test]
    fn a_rounded_corner_is_one_unbroken_line() {
        for (width, height, light) in sizes() {
            for character in ['╭', '╮', '╯', '╰'] {
                let pixels = raster(&shape(character, width, height, light), width, height);
                // Walk the covered pixels from one corner of the line to all
                // others through their eight neighbors.
                let lit: Vec<(i32, i32)> = (0..height as i32)
                    .flat_map(|y| (0..width as i32).map(move |x| (x, y)))
                    .filter(|(x, y)| pixels[(*y as u32 * width) as usize + *x as usize] > 0.2)
                    .collect();
                let mut seen = vec![lit[0]];
                let mut next = vec![lit[0]];
                while let Some((x, y)) = next.pop() {
                    for &(a, b) in &lit {
                        if (a - x).abs() <= 1 && (b - y).abs() <= 1 && !seen.contains(&(a, b)) {
                            seen.push((a, b));
                            next.push((a, b));
                        }
                    }
                }
                assert_eq!(seen.len(), lit.len(), "{character} {width}x{height}");
            }
        }
    }

    #[test]
    fn eighth_blocks_grow_and_halves_tile_the_cell() {
        for (width, height, light) in sizes() {
            let area = |character| {
                raster(&shape(character, width, height, light), width, height)
                    .iter()
                    .sum::<f32>()
            };
            let full = (width * height) as f32;
            assert_eq!(area('█'), full);
            let lower: Vec<f32> = ('▁'..='█').map(area).collect();
            assert!(lower.windows(2).all(|pair| pair[0] < pair[1]), "{lower:?}");
            let from_left: Vec<f32> = ('▏'..='▉').rev().map(area).collect();
            assert!(from_left.windows(2).all(|pair| pair[0] <= pair[1]));
            assert_eq!(area('▀') + area('▄'), full);
            assert_eq!(area('▌') + area('▐'), full);
            assert_eq!(area('▚') + area('▞'), full);
            assert_eq!(area('▘') + area('▟'), full);
            assert!(area('▔') > 0. && area('▕') > 0.);
        }
        let lower = shape('▂', 8, 20, 1);
        assert_eq!(lower[0].edges, [0., 15., 8., 20.]);
        assert_eq!(shape('▎', 8, 20, 1)[0].edges, [0., 0., 2., 20.]);
    }

    #[test]
    fn shades_fill_the_cell_with_part_of_the_text_color() {
        for (character, alpha) in [('░', 64), ('▒', 128), ('▓', 191)] {
            let quads = shape(character, 8, 20, 1);
            assert_eq!(quads.len(), 1);
            assert_eq!(quads[0].edges, [0., 0., 8., 20.]);
            assert_eq!(quads[0].color, Color(255, 255, 255, alpha));
        }
    }

    #[test]
    fn dashed_lines_have_their_count_and_stay_on_the_light_line() {
        for (character, count) in [('┄', 3), ('┈', 4), ('╌', 2), ('┆', 3), ('╏', 2)] {
            let quads = shape(character, 16, 34, 2);
            assert_eq!(quads.len(), count, "{character}");
        }
        assert!(shape('┄', 8, 20, 1)
            .iter()
            .all(|quad| quad.edges[1] == 9. && quad.edges[3] == 10.));
    }
}
