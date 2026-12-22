//! Vector shapes GPUI has no element for: the progress ring, the dial ticks and
//! the draining bar's ruler.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use gpui_kit::*;

use crate::layout::{self, Bar, Dial};

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y))
}

/// A line with round caps as one filled outline, so translucent strokes do not
/// double up where the caps meet the body.
fn capsule(window: &mut Window, origin: Point<Pixels>, a: (f32, f32), b: (f32, f32), width: f32, color: Hsla) {
    const CAP_STEPS: usize = 8;
    let angle = (b.1 - a.1).atan2(b.0 - a.0);
    let r = width / 2.;
    let mut path = PathBuilder::fill();
    for (i, (center, start)) in [(b, angle - FRAC_PI_2), (a, angle + FRAC_PI_2)].into_iter().enumerate() {
        for step in 0..=CAP_STEPS {
            let t = start + PI * step as f32 / CAP_STEPS as f32;
            let p = at(origin, center.0 + r * t.cos(), center.1 + r * t.sin());
            if i == 0 && step == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
            }
        }
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// The circle timer: the SVG in `ReminderOverlay.tsx` (110 units, r = 50,
/// stroke 6), rotated so it starts at 12 o'clock.
pub fn ring(diameter: f32, remaining: f32, track: Hsla, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let unit = diameter / 110.;
            let stroke = 6. * unit;
            let outer = 53. * unit;
            let centre = diameter / 2.;
            window.paint_quad(quad(
                Bounds::new(
                    at(bounds.origin, centre - outer, centre - outer),
                    size(px(outer * 2.), px(outer * 2.)),
                ),
                px(outer),
                transparent_black(),
                px(stroke),
                track,
                BorderStyle::default(),
            ));
            let sweep = TAU * remaining.clamp(0., 1.);
            if sweep <= 0.001 {
                return;
            }
            // Filled band with round caps.
            let (mid, half) = (50. * unit, stroke / 2.);
            let steps = ((sweep / TAU * 180.).ceil() as usize).max(2);
            let start = -FRAC_PI_2;
            let end = start + sweep;
            let polar = |c: (f32, f32), r: f32, a: f32| (c.0 + r * a.cos(), c.1 + r * a.sin());
            let c = (centre, centre);
            let mut points = Vec::new();
            for i in 0..=steps {
                points.push(polar(c, mid + half, start + sweep * i as f32 / steps as f32));
            }
            let end_cap = polar(c, mid, end);
            for i in 1..8 {
                points.push(polar(end_cap, half, end + PI * i as f32 / 8.));
            }
            for i in (0..=steps).rev() {
                points.push(polar(c, mid - half, start + sweep * i as f32 / steps as f32));
            }
            let start_cap = polar(c, mid, start);
            for i in 1..8 {
                points.push(polar(start_cap, half, start + PI + PI * i as f32 / 8.));
            }
            let mut path = PathBuilder::fill();
            path.move_to(at(bounds.origin, points[0].0, points[0].1));
            for p in &points[1..] {
                path.line_to(at(bounds.origin, p.0, p.1));
            }
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}

/// `EdgeDialTimer.tsx`.
pub fn dial(width: f32, height: f32, elapsed: f32, ink: Hsla) -> impl IntoElement {
    let Dial { ticks, stroke } = layout::dial(width, height);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let swept = elapsed * ticks.len() as f32;
            for (i, [a, b]) in ticks.iter().enumerate() {
                let t = (swept - i as f32).clamp(0., 1.);
                let opacity = layout::DIAL_REMAINING + (layout::DIAL_ELAPSED - layout::DIAL_REMAINING) * t;
                capsule(window, bounds.origin, *a, *b, stroke, ink.opacity(opacity));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// `VerticalBarTimer.tsx`.
pub fn bar(bar: Bar, elapsed: f32, ink: Hsla) -> impl IntoElement {
    let (width, height) = (bar.width, bar.track_height);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let swept = elapsed * bar.ticks.len() as f32;
            for (i, (y, major, left, right)) in bar.ticks.iter().enumerate() {
                let lit = if *major { layout::BAR_MAJOR } else { layout::BAR_MINOR };
                let t = (swept - i as f32).clamp(0., 1.);
                let color = ink.opacity(lit + (layout::BAR_ELAPSED - lit) * t);
                let stroke = if *major { 2.5 } else { 1.75 };
                for side in [left, right] {
                    capsule(window, bounds.origin, (side.0, *y), (side.1, *y), stroke, color);
                }
            }
            let x = (bar.width - bar.bar_width) / 2.;
            let radius = bar.bar_width / 2.;
            let track = Bounds::new(at(bounds.origin, x, 0.), size(px(bar.bar_width), px(bar.track_height)));
            window.paint_quad(fill(track, ink.opacity(0.15)).corner_radii(px(radius)));
            // The fill slides down inside the track, clipped to it.
            let level = elapsed * bar.track_height;
            window.with_content_mask(Some(ContentMask { bounds: track }), |window| {
                let filled = Bounds::new(at(bounds.origin, x, level), track.size);
                window.paint_quad(fill(filled, ink).corner_radii(px(radius)));
            });
        },
    )
    .flex_none()
    .w(px(width))
    .h(px(height))
}
