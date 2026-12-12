use surface::{Color, FillContour, Length, Node, Role, Style};
use surface_app::View;

use crate::svg_path::SvgPath;

const VIEWBOX: f32 = 24.;

pub(crate) const CLOSE_ICON: [[f32; 2]; 12] = [
    [5., 6.4],
    [6.4, 5.],
    [12., 10.6],
    [17.6, 5.],
    [19., 6.4],
    [13.4, 12.],
    [19., 17.6],
    [17.6, 19.],
    [12., 13.4],
    [6.4, 19.],
    [5., 17.6],
    [10.6, 12.],
];

pub(crate) fn chevron_contour(size: f32, angle: f32, ink: Color) -> Option<FillContour> {
    let (sine, cosine) = angle.to_radians().sin_cos();
    let point = |(x, y): (f32, f32)| {
        let (x, y) = (x - 12., y - 12.);
        [
            (x * cosine - y * sine + 12.) * size / VIEWBOX,
            (x * sine + y * cosine + 12.) * size / VIEWBOX,
        ]
    };
    let points = [
        (6., 9.),
        (12., 15.),
        (18., 9.),
        (16.5, 7.5),
        (12., 12.),
        (7.5, 7.5),
    ]
    .map(point);
    FillContour::new(points, ink)
}

#[derive(Clone, Copy)]
pub(crate) enum VectorIconSize {
    Dp24,
    Dp28,
    Dp36,
}

impl VectorIconSize {
    const ALL: [Self; 3] = [Self::Dp24, Self::Dp28, Self::Dp36];
    /// Every size a component can paint: the sizes above and the
    /// standalone icon sizes.
    const VALIDATED_DP: [f32; 6] = [20., 24., 28., 36., 40., 48.];

    pub(crate) fn dp(self) -> f32 {
        match self {
            Self::Dp24 => 24.,
            Self::Dp28 => 28.,
            Self::Dp36 => 36.,
        }
    }
}

/// A reusable monochrome vector icon in a 24 × 24 coordinate space.
/// Its component supplies the display size and color.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorIcon {
    points: Vec<[f32; 2]>,
}

impl VectorIcon {
    /// Create an icon from one automatically closed contour.
    /// Each axis must be finite and within `0..=24`.
    /// Returns `None` for invalid or degenerate geometry or more than 256 points.
    pub fn new(points: impl IntoIterator<Item = [f32; 2]>) -> Option<Self> {
        Self::from_contours([points])
    }

    /// Create an icon from one or more automatically closed contours.
    /// The even-odd fill rule supports holes and disconnected parts.
    /// Each axis must be finite and within `0..=24`. Each contour must have at
    /// least three non-collinear points at every supported display size.
    /// The input and the resulting path, including internal connector points,
    /// are each limited to 256 points. Invalid input returns `None`.
    pub fn from_contours<I, C>(contours: I) -> Option<Self>
    where
        I: IntoIterator<Item = C>,
        C: IntoIterator<Item = [f32; 2]>,
    {
        let mut contours = contours.into_iter();
        let mut point_budget = FillContour::MAX_POINTS;
        let mut points = read_contour(contours.next()?, &mut point_budget)?;
        let anchor = points[0];
        for contour in contours {
            let contour = read_contour(contour, &mut point_budget)?;
            if points.len() + contour.len() + 2 > FillContour::MAX_POINTS {
                return None;
            }
            let start = contour[0];
            // Return to the anchor after each contour. Each connector is
            // traced in both directions, so it contributes no even-odd fill.
            points.push(anchor);
            points.extend(contour);
            points.push(start);
        }
        Some(Self { points })
    }

    /// The view box of a Material Symbols SVG file.
    pub const MATERIAL_SYMBOLS_VIEW_BOX: [f32; 4] = [0., -960., 960., 960.];

    /// Create an icon from SVG path data in a 24 × 24 view box.
    /// See [`VectorIcon::from_svg_path_in_view_box`].
    pub fn from_svg_path(data: &str) -> Option<Self> {
        Self::from_svg_path_in_view_box(data, [0., 0., VIEWBOX, VIEWBOX])
    }

    /// Create an icon from the `d` attribute of an SVG `<path>`.
    ///
    /// `view_box` is the `viewBox` of the SVG file: `[min_x, min_y, width,
    /// height]`. Use [`VectorIcon::MATERIAL_SYMBOLS_VIEW_BOX`] for a
    /// Material Symbols file. A view box that is not square is centered.
    ///
    /// All path commands are supported. Curves and arcs become straight
    /// segments, coarser for a complex path, so that the icon stays within
    /// 256 points. The fill uses the even-odd rule: draw holes as their own
    /// subpaths and do not overlap filled parts. Subpaths without area are
    /// skipped.
    ///
    /// Returns `None` for malformed data, for a path that leaves the view
    /// box, for a path without area, and for a path too complex to fit.
    pub fn from_svg_path_in_view_box(data: &str, view_box: [f32; 4]) -> Option<Self> {
        let [min_x, min_y, width, height] = view_box.map(f64::from);
        let extent = width.max(height);
        if !(view_box.iter().all(|value| value.is_finite()) && width > 0. && height > 0.) {
            return None;
        }
        let path = SvgPath::parse(data)?;
        let scale = f64::from(VIEWBOX) / extent;
        let offset = [
            (extent - width) / 2. - min_x,
            (extent - height) / 2. - min_y,
        ];
        let mut tolerance = SVG_FINEST_TOLERANCE;
        while tolerance <= SVG_COARSEST_TOLERANCE {
            let mut contours = Vec::new();
            let mut points = 0;
            for contour in path.flatten(tolerance / scale) {
                let contour = contour
                    .into_iter()
                    .map(|point| {
                        let point = [0, 1].map(|axis| (point[axis] + offset[axis]) * scale);
                        point
                            .iter()
                            .all(|axis| (-SVG_EDGE_SLACK..=24. + SVG_EDGE_SLACK).contains(axis))
                            .then(|| point.map(|axis| axis.clamp(0., 24.) as f32))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if has_area(&contour) {
                    // Two connector points join each further contour.
                    points += contour.len() + if contours.is_empty() { 0 } else { 2 };
                    contours.push(contour);
                }
            }
            if points <= FillContour::MAX_POINTS {
                return Self::from_contours(contours);
            }
            tolerance *= 1.5;
        }
        None
    }

    pub(crate) fn view<M>(&self, size: VectorIconSize, color: Color) -> View<M> {
        self.view_with_interaction_ink(size, color, None)
    }

    pub(crate) fn view_with_interaction_ink<M>(
        &self,
        size: VectorIconSize,
        color: Color,
        interaction_ink: Option<Color>,
    ) -> View<M> {
        let size = size.dp();
        let contour = self
            .contour_dp(size, color)
            .expect("validated icon contour");
        let length = Length::Px(size);
        let square = Style::row().width(length).height(length);
        let art = Node::new(Role::Group, "")
            .styled(square.clone())
            .fill_contour(contour);
        let art = if let Some(ink) = interaction_ink {
            art.foreground_on_ancestor_interaction(ink)
                .keyboard_focus_only()
        } else {
            art
        };
        View::new(Node::new(Role::Group, "").styled(square.clip(true))).children([View::new(art)])
    }

    pub(crate) fn contour_dp(&self, size: f32, color: Color) -> Option<FillContour> {
        fill_at_size(&self.points, size, color)
    }
}

/// The distance in view box units of 24 that a flattened curve may be from
/// its true shape. The finest value is 0.03 px at 36 dp.
const SVG_FINEST_TOLERANCE: f64 = 0.02;
const SVG_COARSEST_TOLERANCE: f64 = 0.16;
/// Rounding in authored path data may leave the view box by this much.
const SVG_EDGE_SLACK: f64 = 0.01;

/// Whether a closed polygon encloses a visible area.
fn has_area(points: &[[f32; 2]]) -> bool {
    let mut doubled = 0.;
    for (index, a) in points.iter().enumerate() {
        let b = points[(index + 1) % points.len()];
        doubled += f64::from(a[0]) * f64::from(b[1]) - f64::from(b[0]) * f64::from(a[1]);
    }
    doubled.abs() > 1e-4
}

fn read_contour(
    points: impl IntoIterator<Item = [f32; 2]>,
    point_budget: &mut usize,
) -> Option<Vec<[f32; 2]>> {
    let mut contour = Vec::new();
    for point in points {
        *point_budget = point_budget.checked_sub(1)?;
        if !point.iter().all(|axis| (0.0..=VIEWBOX).contains(axis)) {
            return None;
        }
        if contour.last() != Some(&point) {
            contour.push(point);
        }
    }
    if contour.first() == contour.last() {
        contour.pop();
    }
    debug_assert!(VectorIconSize::ALL
        .iter()
        .all(|size| VectorIconSize::VALIDATED_DP.contains(&size.dp())));
    for size in VectorIconSize::VALIDATED_DP {
        fill_at_size(&contour, size, Color::TRANSPARENT)?;
    }
    Some(contour)
}

fn fill_at_size(points: &[[f32; 2]], size: f32, color: Color) -> Option<FillContour> {
    let factor = f64::from(size) / f64::from(VIEWBOX);
    FillContour::new(
        points
            .iter()
            .map(|point| point.map(|axis| (f64::from(axis) * factor) as f32)),
        color,
    )
}
