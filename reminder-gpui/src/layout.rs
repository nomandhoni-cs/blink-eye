//! Port of `components/reminder/timerLayout.ts`. All values are logical pixels.

use std::f32::consts::{FRAC_PI_2, PI};

pub const DIAL_REMAINING: f32 = 0.92;
pub const DIAL_ELAPSED: f32 = 0.2;
pub const BAR_MAJOR: f32 = 0.9;
pub const BAR_MINOR: f32 = 0.5;
pub const BAR_ELAPSED: f32 = 0.18;

const REM: f32 = 16.;
const CLOCK_GLYPHS: f32 = 5.;
const GLYPH_WIDTH_EM: f32 = 0.56;
const DIGIT_HEIGHT_SHARE: f32 = 0.5;

/// CSS `clamp(min rem, preferred px, max rem)`.
fn clamp_rem(min: f32, preferred: f32, max: f32) -> f32 {
    preferred.min(max * REM).max(min * REM)
}

fn cap_for(width: f32, height: f32, glyphs: f32) -> f32 {
    (width / (glyphs * GLYPH_WIDTH_EM)).min(height * DIGIT_HEIGHT_SHARE)
}

pub fn dial_digit_size(w: f32, h: f32) -> f32 {
    let preferred = w.min(h) * 0.42;
    clamp_rem(3., preferred.min(cap_for(w * 0.82, h, CLOCK_GLYPHS)), 30.)
}

pub fn vertical_digit_size(w: f32, h: f32) -> f32 {
    let preferred = w.min(h) * 0.36;
    clamp_rem(2.5, preferred.min(cap_for(w * 0.34, h, CLOCK_GLYPHS)), 26.)
}

pub fn bar_digit_size(w: f32, h: f32, glyphs: usize) -> f32 {
    let preferred = w.min(h) * 0.34;
    let cap = ((w * 0.8) / (glyphs as f32 * GLYPH_WIDTH_EM + 0.6)).min(h * 0.52);
    clamp_rem(4., preferred.min(cap), 20.)
}

pub fn circle_digit_size(w: f32, h: f32, glyphs: usize) -> f32 {
    let ring = (w.min(h) * 0.62).min(480.);
    let cap = ((ring * 0.82) / (glyphs as f32 * GLYPH_WIDTH_EM)).min(h * 0.3);
    clamp_rem(2.5, (ring * 0.4).min(cap), 12.)
}

pub fn splash_size(w: f32, h: f32) -> f32 {
    clamp_rem(2.5, (w.min(h) * 0.16).min((w * 0.6).min(h * 0.4)), 12.)
}

pub fn message_size(w: f32, h: f32) -> f32 {
    clamp_rem(1.125, (w.min(h) * 0.048).min((w * 0.055).min(h * 0.09)), 3.25)
}

pub fn ring_size(w: f32, h: f32) -> f32 {
    (w.min(h) * 0.62).min(480.).round()
}

pub struct Dial {
    pub ticks: Vec<[(f32, f32); 2]>,
    pub stroke: f32,
}

/// Ticks along a rounded rectangle inset from the screen edge, clockwise from
/// 12 o'clock, each pointing at the screen centre.
pub fn dial(width: f32, height: f32) -> Dial {
    let vmin = width.min(height);
    let inset = vmin * 0.032;
    let stroke = (vmin * 0.0048).max(2.5);
    let length = vmin * 0.023 - stroke;
    let spacing = vmin * 0.03;

    let (x0, y0, x1, y1) = (inset, inset, width - inset, height - inset);
    let (w, h) = (x1 - x0, y1 - y0);
    let r = (vmin * 0.075).min(w / 2.).min(h / 2.);
    let (cx, cy) = (width / 2., height / 2.);
    let quarter = PI * r / 2.;

    enum Segment {
        Line((f32, f32), (f32, f32)),
        Arc((f32, f32), f32),
    }
    use Segment::{Arc, Line};
    let segments = [
        (w / 2. - r, Line((cx, y0), (1., 0.))),
        (quarter, Arc((x1 - r, y0 + r), -FRAC_PI_2)),
        (h - 2. * r, Line((x1, y0 + r), (0., 1.))),
        (quarter, Arc((x1 - r, y1 - r), 0.)),
        (w - 2. * r, Line((x1 - r, y1), (-1., 0.))),
        (quarter, Arc((x0 + r, y1 - r), FRAC_PI_2)),
        (h - 2. * r, Line((x0, y1 - r), (0., -1.))),
        (quarter, Arc((x0 + r, y0 + r), PI)),
        (w / 2. - r, Line((x0 + r, y0), (1., 0.))),
    ];
    let perimeter: f32 = segments.iter().map(|(len, _)| len).sum();
    let point_at = |distance: f32| {
        let mut s = distance;
        for (i, (len, segment)) in segments.iter().enumerate() {
            if s <= *len || i == segments.len() - 1 {
                return match segment {
                    Line(from, dir) => (from.0 + dir.0 * s, from.1 + dir.1 * s),
                    Arc(center, start) => {
                        let angle = start + s / r;
                        (center.0 + r * angle.cos(), center.1 + r * angle.sin())
                    }
                };
            }
            s -= len;
        }
        (cx, y0)
    };

    let count = (((perimeter / spacing / 4.).round() * 4.) as usize).max(8);
    let ticks = (0..count)
        .map(|i| {
            let (x, y) = point_at(i as f32 * perimeter / count as f32);
            let (dx, dy) = (cx - x, cy - y);
            let d = dx.hypot(dy).max(f32::EPSILON);
            [(x, y), (x + dx / d * length, y + dy / d * length)]
        })
        .collect();
    Dial { ticks, stroke }
}

pub struct Bar {
    pub bar_width: f32,
    pub track_height: f32,
    pub width: f32,
    /// `(y, major, left segment, right segment)`.
    pub ticks: Vec<(f32, bool, (f32, f32), (f32, f32))>,
}

pub fn bar(height: f32, vmin: f32) -> Bar {
    const MAJOR_EVERY: usize = 5;
    let inset = vmin * 0.045;
    let bar_width = (vmin * 0.011).max(8.);
    let gap = bar_width * 1.6;
    let major = vmin * 0.022;
    let minor = vmin * 0.011;
    let track_height = (height - inset * 2.).max(0.);
    let count = ((track_height / (vmin * 0.022) / MAJOR_EVERY as f32).round() as usize).max(1) * MAJOR_EVERY;
    let width = bar_width + (gap + major) * 2.;
    let mid = width / 2.;
    let from = bar_width / 2. + gap;
    let ticks = (0..=count)
        .map(|i| {
            let is_major = i % MAJOR_EVERY == 0;
            let len = if is_major { major } else { minor };
            (
                i as f32 * track_height / count as f32,
                is_major,
                (mid - from, mid - from - len),
                (mid + from, mid + from + len),
            )
        })
        .collect();
    Bar { bar_width, track_height, width, ticks }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_starts_at_twelve_and_has_quarter_marks() {
        let dial = dial(1920., 1080.);
        assert_eq!(dial.ticks.len() % 4, 0);
        assert_eq!(dial.ticks[0][0].0, 960.);
    }

    #[test]
    fn sizes_respect_the_rem_clamps() {
        assert_eq!(splash_size(100., 100.), 40.);
        assert_eq!(circle_digit_size(3840., 2160., 2), 192.);
    }
}
