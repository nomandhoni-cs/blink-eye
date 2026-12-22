//! Ports of the two SVG backgrounds, `BeamOfLife` and `FreeSpirit`. Their path
//! data is read from the TSX at build time.

use std::sync::Arc;

use super::{Input, Scene, canvas2d::*};
use crate::gfx::{Gpu, Texture};

include!(concat!(env!("OUT_DIR"), "/paths.rs"));

type Point = (f32, f32);

/// Flattens an absolute `M`/`C` path (all the two components use).
fn flatten(d: &str) -> Vec<Point> {
    const STEPS: usize = 48;
    let mut points: Vec<Point> = Vec::new();
    for part in d.split_inclusive(['M', 'C']).collect::<Vec<_>>().windows(2) {
        let command = part[0].chars().last();
        let numbers: Vec<f32> = part[1]
            .split(|c: char| c == ' ' || c == ',' || c == 'M' || c == 'C')
            .filter_map(|n| n.parse().ok())
            .collect();
        match command {
            Some('M') if numbers.len() >= 2 => points.push((numbers[0], numbers[1])),
            Some('C') => {
                for curve in numbers.chunks_exact(6) {
                    let Some(&from) = points.last() else { break };
                    for i in 1..=STEPS {
                        let t = i as f32 / STEPS as f32;
                        let s = 1. - t;
                        let at = |p0: f32, p1: f32, p2: f32, p3: f32| {
                            s * s * s * p0 + 3. * s * s * t * p1 + 3. * s * t * t * p2 + t * t * t * p3
                        };
                        points.push((
                            at(from.0, curve[0], curve[2], curve[4]),
                            at(from.1, curve[1], curve[3], curve[5]),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    points
}

/// `preserveAspectRatio="xMidYMid meet"`: scale and offset for a view box.
fn meet(input: &Input, width: f32, height: f32) -> (f32, f32, f32) {
    let scale = (input.width / width).min(input.height / height);
    (scale, (input.width - width * scale) / 2., (input.height - height * scale) / 2.)
}

struct Beam {
    points: Vec<Point>,
    /// Points normalised to the path's bounding box (`objectBoundingBox`).
    unit: Vec<Point>,
    duration: f32,
    delay: f32,
    end_y: f32,
}

pub struct BeamOfLife {
    canvas: Canvas,
    background: [f32; 3],
    beams: Vec<Beam>,
    time: f32,
}

fn mix4(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn beam_color(t: f32) -> Color {
    let cyan = rgba(0x18ccfc, 1.);
    let purple = rgba(0x6344f5, 1.);
    if t < 0. {
        rgba(0x18ccfc, 0.)
    } else if t < 0.325 {
        mix4(cyan, purple, t / 0.325)
    } else {
        mix4(purple, rgba(0xae48ff, 0.), ((t - 0.325) / 0.675).min(1.))
    }
}

impl BeamOfLife {
    pub fn new(gpu: &Arc<Gpu>, background: [f32; 3]) -> Self {
        let mut rng = Rng::new();
        let beams = BEAM_PATHS
            .iter()
            .map(|d| {
                let points = flatten(d);
                let min = points.iter().fold((f32::MAX, f32::MAX), |m, p| (m.0.min(p.0), m.1.min(p.1)));
                let max = points.iter().fold((f32::MIN, f32::MIN), |m, p| (m.0.max(p.0), m.1.max(p.1)));
                let unit = points
                    .iter()
                    .map(|p| ((p.0 - min.0) / (max.0 - min.0), (p.1 - min.1) / (max.1 - min.1)))
                    .collect();
                Beam {
                    points,
                    unit,
                    duration: rng.range(10., 20.),
                    delay: rng.range(0., 10.),
                    end_y: rng.range(0.93, 1.01),
                }
            })
            .collect();
        Self { canvas: Canvas::shapes(gpu), background, beams, time: 0. }
    }
}

impl Scene for BeamOfLife {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.)
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        self.time += dt;
        let (scale, ox, oy) = meet(input, 696., 316.);
        let place = |p: Point| (ox + p.0 * scale, oy + p.1 * scale);
        let width = 0.5 * scale;
        let mut batch = Batch::default();
        // The static radial-gradient layer: neutral-300 at 5 %, fading out
        // between 24 % and 44 % of an ellipse around (352, 34).
        for beam in &self.beams {
            for pair in beam.points.windows(2) {
                let alpha = |p: Point| {
                    let d = ((p.0 - 352.) / 1560.62).hypot((p.1 - 34.) / 555.);
                    0.05 * (1. - ((d - 0.243) / 0.193).clamp(0., 1.))
                };
                let (a, b) = (alpha(pair[0]), alpha(pair[1]));
                if a > 0. || b > 0. {
                    batch.line(place(pair[0]), place(pair[1]), width, rgba(0xd4d4d4, a), rgba(0xd4d4d4, b));
                }
            }
        }
        for beam in &self.beams {
            let elapsed = self.time - beam.delay;
            if elapsed < 0. {
                continue;
            }
            let t = (elapsed / beam.duration).fract();
            let e = t * t * (3. - 2. * t);
            // x1, y1 → x2, y2 of the travelling gradient.
            let from = (e, e);
            let to = (0.95 * e, beam.end_y * e);
            let v = (to.0 - from.0, to.1 - from.1);
            let length2 = v.0 * v.0 + v.1 * v.1;
            if length2 < 1e-8 {
                continue;
            }
            let color = |q: Point| {
                let mut c = beam_color(((q.0 - from.0) * v.0 + (q.1 - from.1) * v.1) / length2);
                c[3] *= 0.4;
                c
            };
            for (pair, unit) in beam.points.windows(2).zip(beam.unit.windows(2)) {
                let (a, b) = (color(unit[0]), color(unit[1]));
                if a[3] > 0.002 || b[3] > 0.002 {
                    batch.line(place(pair[0]), place(pair[1]), width, a, b);
                }
            }
        }
        self.canvas.draw(target, Some(self.background), (input.width, input.height), &batch);
    }
}

struct Stroke {
    points: Vec<Point>,
    lengths: Vec<f32>,
    color: Color,
    delay: f32,
    rest: f32,
}

pub struct FreeSpirit {
    canvas: Canvas,
    background: [f32; 3],
    strokes: Vec<Stroke>,
    time: f32,
}

impl FreeSpirit {
    pub fn new(gpu: &Arc<Gpu>, background: [f32; 3]) -> Self {
        let mut rng = Rng::new();
        // Every path is drawn twice, with its own timing.
        let strokes = [0, 1]
            .iter()
            .flat_map(|_| SPIRIT_PATHS.iter().zip(SPIRIT_COLORS))
            .map(|(d, color)| {
                let points = flatten(d);
                let mut total = 0.;
                let mut lengths = vec![0.];
                for pair in points.windows(2) {
                    total += (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
                    lengths.push(total);
                }
                Stroke {
                    points,
                    lengths,
                    color: rgba(*color, 1.),
                    delay: rng.range(0., 10.).floor(),
                    rest: rng.range(2., 12.).floor(),
                }
            })
            .collect();
        Self { canvas: Canvas::shapes(gpu), background, strokes, time: 0. }
    }
}

impl Scene for FreeSpirit {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.)
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        const DURATION: f32 = 10.;
        const PERIOD_GAP: f32 = 800.;
        self.time += dt;
        let (scale, ox, oy) = meet(input, 1440., 900.);
        let place = |p: Point| (ox + p.0 * scale, oy + p.1 * scale);
        let fade = self.time.min(1.);
        let mut batch = Batch::default();
        for stroke in &self.strokes {
            // strokeDashoffset 800 → 0, dash 50 → 20, opacity 0 → 1 → 1 → 0.
            let elapsed = self.time - stroke.delay;
            let (u, opacity) = if elapsed < 0. {
                (0., 1.)
            } else {
                let u = (elapsed % (DURATION + stroke.rest) / DURATION).min(1.);
                (u, (u * 3.).min((1. - u) * 3.).min(1.))
            };
            if opacity <= 0. {
                continue;
            }
            let dash = 50. - 30. * u;
            let period = dash + PERIOD_GAP;
            let offset = 800. * (1. - u);
            let mut color = stroke.color;
            color[3] = opacity * fade;
            // Dashes start where `(s + offset) mod period == 0`.
            let mut start = -(offset % period);
            let total = stroke.lengths.last().copied().unwrap_or(0.);
            while start < total {
                let (from, to) = (start.max(0.), (start + dash).min(total));
                start += period;
                if to <= from {
                    continue;
                }
                let point = |s: f32| {
                    let i = stroke.lengths.partition_point(|l| *l < s).clamp(1, stroke.points.len() - 1);
                    let (a, b) = (stroke.points[i - 1], stroke.points[i]);
                    let span = (stroke.lengths[i] - stroke.lengths[i - 1]).max(f32::EPSILON);
                    let t = (s - stroke.lengths[i - 1]) / span;
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
                };
                let mut path = vec![point(from)];
                path.extend(
                    stroke.lengths.iter().zip(&stroke.points).filter(|(l, _)| **l > from && **l < to).map(|(_, p)| *p),
                );
                path.push(point(to));
                let width = 2.3 * scale;
                for pair in path.windows(2) {
                    batch.line(place(pair[0]), place(pair[1]), width, color, color);
                }
                // Round caps.
                batch.dot(place(path[0]), width / 2., color);
                batch.dot(place(path[path.len() - 1]), width / 2., color);
            }
        }
        self.canvas.draw(target, Some(self.background), (input.width, input.height), &batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_is_read_from_the_components() {
        assert!(BEAM_PATHS.len() >= 40);
        assert_eq!(SPIRIT_PATHS.len(), SPIRIT_COLORS.len());
        for d in BEAM_PATHS.iter().chain(SPIRIT_PATHS) {
            assert!(flatten(d).len() > 2, "{d}");
        }
    }
}
