//! Read SVG path data and flatten it to closed polygons.
//!
//! The reader accepts every SVG path command: `M L H V C S Q T A Z` and
//! their relative forms. Curves and arcs become line segments within a
//! caller-supplied tolerance. Every subpath is treated as closed, as a
//! fill treats it.

use std::f64::consts::TAU;

type Point = [f64; 2];

/// The largest number of path segments read from one string.
const MAX_SEGMENTS: usize = 4096;
/// The largest number of line segments used for one curve or arc.
const MAX_CURVE_STEPS: f64 = 64.;

#[derive(Clone, Copy, Debug)]
enum Segment {
    Line(Point),
    Quadratic(Point, Point),
    Cubic(Point, Point, Point),
    Arc {
        center: Point,
        radii: Point,
        rotation: f64,
        start: f64,
        sweep: f64,
        end: Point,
    },
}

#[derive(Debug)]
struct Subpath {
    start: Point,
    segments: Vec<Segment>,
}

/// Parsed SVG path data in its own coordinate space.
#[derive(Debug)]
pub(crate) struct SvgPath {
    subpaths: Vec<Subpath>,
}

impl SvgPath {
    /// Returns `None` for malformed data, non-finite numbers, data that
    /// draws nothing, or more than 4096 segments.
    pub(crate) fn parse(data: &str) -> Option<Self> {
        let mut reader = Reader {
            bytes: data.as_bytes(),
            at: 0,
        };
        let mut subpaths: Vec<Subpath> = Vec::new();
        let mut open = false;
        let mut current = [0.; 2];
        let mut start = [0.; 2];
        // The last control point, for the smooth commands S and T.
        let mut cubic_control = None;
        let mut quadratic_control = None;
        let mut command = None;
        let mut budget = MAX_SEGMENTS;
        loop {
            reader.skip_separators();
            if reader.at == reader.bytes.len() {
                break;
            }
            let repeated = match reader.bytes[reader.at] {
                letter if letter.is_ascii_alphabetic() => {
                    reader.at += 1;
                    command = Some(letter);
                    false
                }
                _ => true,
            };
            // Path data starts with a move. More coordinate pairs after a
            // move are lines, and nothing can repeat a close.
            let letter = match (command?, repeated) {
                (b'M', true) => b'L',
                (b'm', true) => b'l',
                (b'Z' | b'z', true) => return None,
                (letter, _) => letter,
            };
            if subpaths.is_empty() && !matches!(letter, b'M' | b'm') {
                return None;
            }
            let relative = letter.is_ascii_lowercase();
            let origin = if relative { current } else { [0.; 2] };
            let point = |reader: &mut Reader| -> Option<Point> {
                let x = reader.number()?;
                let y = reader.number()?;
                finite([origin[0] + x, origin[1] + y])
            };
            let mut segment = None;
            let mut next_cubic = None;
            let mut next_quadratic = None;
            match letter.to_ascii_uppercase() {
                b'M' => {
                    current = point(&mut reader)?;
                    start = current;
                    open = false;
                }
                b'Z' => {
                    current = start;
                    open = false;
                }
                b'L' => segment = Some(Segment::Line(point(&mut reader)?)),
                b'H' => {
                    let x = origin[0] + reader.number()?;
                    segment = Some(Segment::Line(finite([x, current[1]])?));
                }
                b'V' => {
                    let y = origin[1] + reader.number()?;
                    segment = Some(Segment::Line(finite([current[0], y])?));
                }
                b'C' => {
                    let first = point(&mut reader)?;
                    let second = point(&mut reader)?;
                    next_cubic = Some(second);
                    segment = Some(Segment::Cubic(first, second, point(&mut reader)?));
                }
                b'S' => {
                    let first = reflect(cubic_control, current);
                    let second = point(&mut reader)?;
                    next_cubic = Some(second);
                    segment = Some(Segment::Cubic(first, second, point(&mut reader)?));
                }
                b'Q' => {
                    let control = point(&mut reader)?;
                    next_quadratic = Some(control);
                    segment = Some(Segment::Quadratic(control, point(&mut reader)?));
                }
                b'T' => {
                    let control = reflect(quadratic_control, current);
                    next_quadratic = Some(control);
                    segment = Some(Segment::Quadratic(control, point(&mut reader)?));
                }
                b'A' => {
                    let radii = [reader.number()?.abs(), reader.number()?.abs()];
                    let rotation = reader.number()?.to_radians();
                    let large = reader.flag()?;
                    let clockwise = reader.flag()?;
                    let end = point(&mut reader)?;
                    finite(radii)?;
                    segment = arc(current, radii, rotation, large, clockwise, end);
                    if segment.is_none() && end != current {
                        // A zero radius draws a straight line.
                        segment = Some(Segment::Line(end));
                    }
                }
                _ => return None,
            }
            cubic_control = next_cubic;
            quadratic_control = next_quadratic;
            if let Some(segment) = segment {
                budget = budget.checked_sub(1)?;
                if !open {
                    // A drawing command after a close starts a new subpath
                    // at the start of the closed one.
                    subpaths.push(Subpath {
                        start: current,
                        segments: Vec::new(),
                    });
                    open = true;
                }
                current = segment.end();
                subpaths.last_mut()?.segments.push(segment);
            } else if subpaths.is_empty() {
                // Remember that the data has started with a move.
                subpaths.push(Subpath {
                    start: current,
                    segments: Vec::new(),
                });
            }
        }
        subpaths.retain(|subpath| !subpath.segments.is_empty());
        (!subpaths.is_empty()).then_some(Self { subpaths })
    }

    /// One polygon for each subpath. No curve or arc is further than
    /// `tolerance` from its line segments, up to 64 segments each.
    pub(crate) fn flatten(&self, tolerance: f64) -> Vec<Vec<Point>> {
        self.subpaths
            .iter()
            .map(|subpath| {
                let mut points = vec![subpath.start];
                let mut current = subpath.start;
                for segment in &subpath.segments {
                    segment.flatten(current, tolerance, &mut points);
                    current = segment.end();
                }
                points
            })
            .collect()
    }
}

impl Segment {
    fn end(&self) -> Point {
        match *self {
            Self::Line(end)
            | Self::Quadratic(_, end)
            | Self::Cubic(_, _, end)
            | Self::Arc { end, .. } => end,
        }
    }

    fn flatten(&self, from: Point, tolerance: f64, out: &mut Vec<Point>) {
        // Wang's bound: n = sqrt(d (d - 1) / 8 * M / tolerance), where M is
        // the largest second difference of the control polygon.
        let steps = |bound: f64| (bound / tolerance).sqrt().ceil().clamp(1., MAX_CURVE_STEPS);
        match *self {
            Self::Line(end) => out.push(end),
            Self::Quadratic(control, end) => {
                let count = steps(second_difference(from, control, end) / 4.);
                for step in 1..count as usize {
                    let t = step as f64 / count;
                    let u = 1. - t;
                    out.push([0, 1].map(|axis| {
                        u * u * from[axis] + 2. * u * t * control[axis] + t * t * end[axis]
                    }));
                }
                out.push(end);
            }
            Self::Cubic(first, second, end) => {
                let bound = second_difference(from, first, second)
                    .max(second_difference(first, second, end));
                let count = steps(bound * 0.75);
                for step in 1..count as usize {
                    let t = step as f64 / count;
                    let u = 1. - t;
                    out.push([0, 1].map(|axis| {
                        u * u * u * from[axis]
                            + 3. * u * u * t * first[axis]
                            + 3. * u * t * t * second[axis]
                            + t * t * t * end[axis]
                    }));
                }
                out.push(end);
            }
            Self::Arc {
                center,
                radii,
                rotation,
                start,
                sweep,
                end,
            } => {
                // A chord of angle a on radius r is r (1 - cos(a / 2)) from
                // its arc.
                let radius = radii[0].max(radii[1]);
                let angle = 2. * (1. - (tolerance / radius).min(1.)).acos();
                let count = if angle > 0. {
                    (sweep.abs() / angle).ceil().clamp(1., MAX_CURVE_STEPS)
                } else {
                    MAX_CURVE_STEPS
                };
                let (sine, cosine) = rotation.sin_cos();
                for step in 1..count as usize {
                    let (y, x) = (start + sweep * step as f64 / count).sin_cos();
                    let (x, y) = (radii[0] * x, radii[1] * y);
                    out.push([
                        center[0] + cosine * x - sine * y,
                        center[1] + sine * x + cosine * y,
                    ]);
                }
                out.push(end);
            }
        }
    }
}

fn finite(point: Point) -> Option<Point> {
    point.iter().all(|axis| axis.is_finite()).then_some(point)
}

fn reflect(control: Option<Point>, current: Point) -> Point {
    control.map_or(current, |control| {
        [0, 1].map(|axis| 2. * current[axis] - control[axis])
    })
}

fn second_difference(a: Point, b: Point, c: Point) -> f64 {
    (a[0] - 2. * b[0] + c[0]).hypot(a[1] - 2. * b[1] + c[1])
}

/// Convert an SVG endpoint arc to its center form.
/// See SVG 1.1 implementation notes, section F.6.5.
fn arc(
    from: Point,
    radii: Point,
    rotation: f64,
    large: bool,
    clockwise: bool,
    end: Point,
) -> Option<Segment> {
    let [mut rx, mut ry] = radii;
    if from == end || rx == 0. || ry == 0. {
        return None;
    }
    let (sine, cosine) = rotation.sin_cos();
    let half = [(from[0] - end[0]) / 2., (from[1] - end[1]) / 2.];
    let x = cosine * half[0] + sine * half[1];
    let y = -sine * half[0] + cosine * half[1];
    // Grow radii that are too small to reach the end point.
    let reach = (x / rx).powi(2) + (y / ry).powi(2);
    if reach > 1. {
        rx *= reach.sqrt();
        ry *= reach.sqrt();
    }
    let numerator = (rx * ry).powi(2) - (rx * y).powi(2) - (ry * x).powi(2);
    let denominator = (rx * y).powi(2) + (ry * x).powi(2);
    let mut factor = (numerator / denominator).max(0.).sqrt();
    if large == clockwise {
        factor = -factor;
    }
    let cx = factor * rx * y / ry;
    let cy = -factor * ry * x / rx;
    let center = [
        cosine * cx - sine * cy + (from[0] + end[0]) / 2.,
        sine * cx + cosine * cy + (from[1] + end[1]) / 2.,
    ];
    let start = ((y - cy) / ry).atan2((x - cx) / rx);
    let stop = ((-y - cy) / ry).atan2((-x - cx) / rx);
    let mut sweep = (stop - start) % TAU;
    if clockwise && sweep < 0. {
        sweep += TAU;
    } else if !clockwise && sweep > 0. {
        sweep -= TAU;
    }
    finite(center)?;
    (start.is_finite() && sweep.is_finite()).then_some(Segment::Arc {
        center,
        radii: [rx, ry],
        rotation,
        start,
        sweep,
        end,
    })
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip_separators(&mut self) {
        while self
            .bytes
            .get(self.at)
            .is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b',')
        {
            self.at += 1;
        }
    }

    fn digits(&mut self) -> usize {
        let from = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        self.at - from
    }

    /// One SVG number. `1.5.5` is two numbers and `1-2` is two numbers.
    fn number(&mut self) -> Option<f64> {
        self.skip_separators();
        let from = self.at;
        if matches!(self.bytes.get(self.at), Some(b'+' | b'-')) {
            self.at += 1;
        }
        let mut digits = self.digits();
        if self.bytes.get(self.at) == Some(&b'.') {
            self.at += 1;
            digits += self.digits();
        }
        if digits == 0 {
            return None;
        }
        if matches!(self.bytes.get(self.at), Some(b'e' | b'E')) {
            let mark = self.at;
            self.at += 1;
            if matches!(self.bytes.get(self.at), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if self.digits() == 0 {
                // The letter starts something else, not an exponent.
                self.at = mark;
            }
        }
        let text = std::str::from_utf8(&self.bytes[from..self.at]).ok()?;
        text.parse::<f64>().ok().filter(|value| value.is_finite())
    }

    /// One arc flag. A flag is a single `0` or `1` and needs no separator.
    fn flag(&mut self) -> Option<bool> {
        self.skip_separators();
        let flag = match self.bytes.get(self.at)? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.at += 1;
        Some(flag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(data: &str) -> Vec<Vec<Point>> {
        SvgPath::parse(data).expect(data).flatten(0.01)
    }

    fn close(a: Point, b: Point) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    #[test]
    fn lines_follow_absolute_and_relative_commands() {
        assert_eq!(
            flat("M2 2H10V10h-8z"),
            [vec![[2., 2.], [10., 2.], [10., 10.], [2., 10.]]]
        );
        // Pairs after a move are lines, and numbers need no separators.
        assert_eq!(
            flat("m1,1 4,0 0,4-4,0Z M.5.5L1.5.5 1.5-1e0"),
            [
                vec![[1., 1.], [5., 1.], [5., 5.], [1., 5.]],
                vec![[0.5, 0.5], [1.5, 0.5], [1.5, -1.]],
            ]
        );
    }

    #[test]
    fn a_command_after_close_starts_at_the_closed_start() {
        assert_eq!(
            flat("M2 2h4v4zl-2 0 0-2"),
            [
                vec![[2., 2.], [6., 2.], [6., 6.]],
                vec![[2., 2.], [0., 2.], [0., 0.]],
            ]
        );
    }

    #[test]
    fn curves_stay_within_the_tolerance() {
        // A quarter circle of radius 10 as a cubic.
        let k = 5.522_847_5;
        let [points] = &flat(&format!("M10 0C10 {k} {k} 10 0 10L0 0Z"))[..] else {
            panic!("one subpath");
        };
        assert!(points.len() > 8);
        for point in &points[..points.len() - 1] {
            assert!((point[0].hypot(point[1]) - 10.).abs() < 0.02, "{point:?}");
        }
        // The smooth commands mirror the previous control point.
        let smooth = flat("M0 0Q5 10 10 0T20 0")[0].clone();
        let explicit = flat("M0 0Q5 10 10 0Q15-10 20 0")[0].clone();
        assert_eq!(smooth, explicit);
        let smooth = flat("M0 0C0 5 5 5 5 0S10-5 10 0")[0].clone();
        let explicit = flat("M0 0C0 5 5 5 5 0C5-5 10-5 10 0")[0].clone();
        assert_eq!(smooth, explicit);
    }

    #[test]
    fn arcs_pass_through_their_circle() {
        // Two half circles of radius 5 around (5, 5), with packed flags.
        let [points] = &flat("M0 5a5 5 0 1010 0a5 5 0 10-10 0z")[..] else {
            panic!("one subpath");
        };
        assert!(points.len() > 16);
        for point in points {
            let radius = (point[0] - 5.).hypot(point[1] - 5.);
            assert!((radius - 5.).abs() < 0.011, "{point:?}");
        }
        assert!(points.iter().any(|point| close(*point, [10., 5.])));
        // The first arc is counter-clockwise on screen: it passes below.
        assert!(points[1][1] > 5.);
        // Radii that cannot reach the end point grow to fit.
        let grown = flat("M0 0A1 1 0 0 1 10 0");
        assert!(grown[0].iter().all(|point| point[1] <= 1e-9));
        assert!(grown[0].iter().any(|point| (point[1] + 5.).abs() < 0.02));
        // A zero radius is a line.
        assert_eq!(flat("M0 0A0 5 0 0 1 10 0L5 5")[0].len(), 3);
    }

    #[test]
    fn malformed_data_is_rejected() {
        for data in [
            "",
            "L1 1",
            "M1",
            "M1 1L2",
            "M1 1X2 2",
            "M0 0A5 5 0 2 0 1 1",
            "M0 0L1e999 1",
            "M0 0h5z1 1",
            "M5 5",
            "M0 0L1 x",
        ] {
            assert!(SvgPath::parse(data).is_none(), "{data:?}");
        }
    }
}
