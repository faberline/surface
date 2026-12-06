use std::f32::consts::{FRAC_PI_2, PI, TAU};

use surface::{Color, FillContour, Insets, Length, Node, Role, Style};
use surface_app::View;

use super::{
    ProgressIndicatorColors, ProgressIndicatorOptions, ProgressIndicatorThickness, ProgressShape,
};
use crate::{motion::easing, Theme};

const FLAT_DIAMETER: f32 = 40.;
const WAVE_DIAMETER: f32 = 48.;
const TRACK_GAP: f32 = 4.;
const WAVE_AMPLITUDE: f32 = 1.6;
const WAVE_LENGTH: f32 = 15.;
const CYCLE_MS: f64 = 6000.;
const WAVE_PERIOD_MS: f64 = 1000.;
const ROTATION_INTERVAL_MS: f64 = 1500.;
const ROTATION_STEP_MS: f64 = 300.;
const MIN_SWEEP_FRACTION: f32 = 0.1;
const MAX_SWEEP_FRACTION: f32 = 0.87;
const RING_SEGMENTS: usize = 108;
const CAP_SEGMENTS: usize = 8;

impl Theme {
    /// Build a circular progress indicator with application-owned progress.
    ///
    /// Flat indicators occupy 40 dp. Wavy indicators occupy 48 dp and
    /// leave room for the wave. Both use a 4 dp round stroke. Determinate
    /// progress starts at twelve o'clock and advances clockwise. The flat
    /// indeterminate variant uses a transparent track.
    ///
    /// Keep `elapsed_ms` on a monotonic clock to animate indeterminate
    /// sweeps or the wavy active stroke. With reduced motion, the indicator
    /// keeps a visible static frame without cycling.
    pub fn circular_progress_indicator<M>(&self, options: ProgressIndicatorOptions<'_>) -> View<M> {
        self.circular_progress_indicator_with_colors(options, ProgressIndicatorColors::default())
    }

    /// Build a circular indicator with independently optional active and track colors.
    /// Flat indeterminate indicators omit the track unless a track color is set.
    pub fn circular_progress_indicator_with_colors<M>(
        &self,
        options: ProgressIndicatorOptions<'_>,
        colors: ProgressIndicatorColors,
    ) -> View<M> {
        self.circular_progress_indicator_with_style(
            options,
            colors,
            ProgressIndicatorThickness::default(),
        )
    }

    /// Apply independent active and track thicknesses with optional colors.
    pub fn circular_progress_indicator_with_style<M>(
        &self,
        options: ProgressIndicatorOptions<'_>,
        colors: ProgressIndicatorColors,
        thickness: ProgressIndicatorThickness,
    ) -> View<M> {
        self.circular_progress_indicator_with_size(
            options,
            default_diameter(options.shape),
            colors,
            thickness,
        )
    }

    /// Set the outer diameter and optionally customize colors and stroke widths.
    /// Finite diameters are clamped to 24–240 dp. A non-finite diameter
    /// uses the shape's default. The waveform scales with the diameter.
    pub fn circular_progress_indicator_with_size<M>(
        &self,
        options: ProgressIndicatorOptions<'_>,
        diameter: f32,
        colors: ProgressIndicatorColors,
        thickness: ProgressIndicatorThickness,
    ) -> View<M> {
        let requested = thickness.resolved();
        let wavy = matches!(options.shape, ProgressShape::Wavy);
        let diameter = if diameter.is_finite() {
            diameter.clamp(24., 240.)
        } else {
            default_diameter(options.shape)
        };
        let wave_scale = diameter / WAVE_DIAMETER;
        let wave_room = if wavy {
            WAVE_AMPLITUDE * wave_scale
        } else {
            0.
        };
        // Both widths share a centerline. Reserve wave displacement on both
        // sides of it and at least 1 dp for the innermost ring radius.
        let limit = diameter / 2. - 2. * wave_room - 1.;
        let thickness = ProgressIndicatorThickness {
            active: requested.active.min(limit),
            track: requested.track.min(limit),
        };
        let active_color = colors.active.unwrap_or(self.colors.primary);
        let track_color = colors.track.unwrap_or(self.colors.secondary_container);
        let explicit_track = colors.track.is_some();
        let fraction = options.fraction();
        let elapsed_ms = options.elapsed();
        let ring = Ring {
            diameter,
            radius: diameter / 2. - thickness.active.max(thickness.track) / 2. - wave_room,
        };
        let (start, sweep) = fraction.map_or_else(
            || indeterminate_arc(elapsed_ms),
            |value| (-FRAC_PI_2, value * TAU),
        );
        let wave = (wavy && fraction.is_none_or(|value| value > 0.1 && value < 0.95))
            .then(|| Wave::at(ring.radius, wave_scale, elapsed_ms));
        let gap = if wavy {
            (TRACK_GAP + thickness.active.max(thickness.track)) / ring.radius
        } else {
            (TRACK_GAP + thickness.active.max(thickness.track)) / (diameter / 2.)
        }
        .min(sweep);
        // Flat indeterminate indicators omit the default track. An explicit
        // track color opts in to the complementary arc, including in that state.
        let track = (wavy || fraction.is_some() || explicit_track)
            .then(|| {
                ring.arc(
                    start + sweep + gap,
                    TAU - sweep - 2. * gap,
                    None,
                    track_color,
                    thickness.track,
                )
            })
            .flatten();
        let active = ring.arc(start, sweep, wave, active_color, thickness.active);
        options
            .view(square(diameter).clip(true))
            .children(track.into_iter().chain(active))
    }
}

fn default_diameter(shape: ProgressShape) -> f32 {
    match shape {
        ProgressShape::Flat => FLAT_DIAMETER,
        ProgressShape::Wavy => WAVE_DIAMETER,
    }
}

fn indeterminate_arc(elapsed_ms: f64) -> (f32, f32) {
    let time = elapsed_ms % CYCLE_MS;
    // The Material cycle makes three full turns in six seconds. It also
    // adds an eased quarter turn at the start of each 1.5-second interval.
    let global = (3. * time / CYCLE_MS) as f32 * TAU;
    let quarter_turns = (time / ROTATION_INTERVAL_MS).floor() as f32;
    let extra = easing::EMPHASIZED_DECELERATE
        .sample(((time % ROTATION_INTERVAL_MS) / ROTATION_STEP_MS) as f32);
    let start = (global + (quarter_turns + extra) * FRAC_PI_2).rem_euclid(TAU);
    let phase = (2. * time / CYCLE_MS) as f32;
    let growth = if phase <= 1. {
        phase
    } else {
        1. - easing::STANDARD.sample(phase - 1.)
    };
    let sweep = MIN_SWEEP_FRACTION + (MAX_SWEEP_FRACTION - MIN_SWEEP_FRACTION) * growth;
    (start, sweep * TAU)
}

#[derive(Clone, Copy)]
struct Wave {
    cycles: f32,
    amplitude: f32,
    phase: f32,
}

impl Wave {
    fn at(radius: f32, scale: f32, elapsed_ms: f64) -> Self {
        Self {
            // Use an integer number of lobes so the wave stays continuous
            // through the seam, close to the preferred wavelength.
            cycles: (TAU * radius / (WAVE_LENGTH * scale)).round(),
            amplitude: WAVE_AMPLITUDE * scale,
            phase: ((elapsed_ms % WAVE_PERIOD_MS) / WAVE_PERIOD_MS) as f32 * TAU,
        }
    }
}

struct Ring {
    radius: f32,
    diameter: f32,
}

impl Ring {
    fn arc<M>(
        &self,
        start: f32,
        sweep: f32,
        wave: Option<Wave>,
        color: Color,
        thickness: f32,
    ) -> Option<View<M>> {
        if sweep <= 0. {
            return None;
        }
        // When the end caps meet, use a single closed band. Overlapping
        // round caps in one even-odd contour would cancel each other.
        let closed = (TAU - sweep) * self.radius < thickness;
        let sweep = if closed { TAU } else { sweep };
        let segments = ((sweep / TAU * RING_SEGMENTS as f32).ceil() as usize).max(1);
        let first = self.section(start, wave, thickness);
        let sections = std::iter::once(first)
            .chain((1..=segments).map(|index| {
                if closed && index == segments {
                    first
                } else {
                    self.section(
                        start + sweep * index as f32 / segments as f32,
                        wave,
                        thickness,
                    )
                }
            }))
            .collect::<Vec<_>>();

        let mut outline = Vec::with_capacity(2 * sections.len() + 2 * CAP_SEGMENTS);
        outline.extend(sections.iter().map(|section| section.point_at(0.)));
        if !closed {
            outline.extend(sections.last()?.cap(0.));
        }
        outline.extend(sections.iter().rev().map(|section| section.point_at(PI)));
        if !closed {
            outline.extend(first.cap(PI));
        }
        let contour = FillContour::new(outline, color)?;
        Some(
            View::new(
                Node::new(Role::Group, "")
                    .styled(square(self.diameter).absolute(Insets::all(0.)))
                    .fill_contour(contour),
            )
            .without_interaction(None),
        )
    }

    fn section(&self, angle: f32, wave: Option<Wave>, thickness: f32) -> Section {
        let (y, x) = angle.sin_cos();
        let (displacement, slope) = wave.map_or((0., 0.), |wave| {
            let (s, c) = (angle * wave.cycles - wave.phase).sin_cos();
            (wave.amplitude * c, -wave.amplitude * wave.cycles * s)
        });
        let radius = self.radius + displacement;
        let dx = slope * x - radius * y;
        let dy = slope * y + radius * x;
        let speed = dx.hypot(dy);
        let center = self.diameter / 2.;
        Section {
            center: [center + radius * x, center + radius * y],
            tangent: [dx / speed, dy / speed],
            half_stroke: thickness / 2.,
        }
    }
}

#[derive(Clone, Copy)]
struct Section {
    center: [f32; 2],
    tangent: [f32; 2],
    half_stroke: f32,
}

impl Section {
    fn point_at(self, angle: f32) -> [f32; 2] {
        let (along, perpendicular) = angle.sin_cos();
        let [dx, dy] = self.tangent;
        [
            self.center[0] + self.half_stroke * (dy * perpendicular + dx * along),
            self.center[1] + self.half_stroke * (-dx * perpendicular + dy * along),
        ]
    }

    fn cap(self, angle: f32) -> impl Iterator<Item = [f32; 2]> {
        (1..CAP_SEGMENTS)
            .map(move |index| self.point_at(angle + PI * index as f32 / CAP_SEGMENTS as f32))
    }
}

fn square(diameter: f32) -> Style {
    Style::column()
        .width(Length::Px(diameter))
        .height(Length::Px(diameter))
}
