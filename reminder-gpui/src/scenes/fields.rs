//! The two CSS-driven backgrounds as fragment shaders: `AuroraBackground` and
//! `PlainGradientAnimation`.

use std::sync::Arc;

use super::{Input, Scene, canvas2d::Canvas};
use crate::gfx::{Gpu, Texture};

/// u.v[0] = width, height, time, dark; u.v[1] = page background.
const AURORA: &str = r#"
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    return clamp((t - a) / (b - a), 0.0, 1.0);
}

/// repeating-linear-gradient(100deg, ink 0% 7%, transparent 10% 12%, ink 16%).
fn stripes(t: f32) -> f32 {
    let p = fract(t / 0.16) * 0.16;
    return 1.0 - ramp(p, 0.07, 0.10) + ramp(p, 0.12, 0.16);
}

/// blue-500 10%, indigo-300 15%, blue-300 20%, violet-200 25%, blue-400 30%.
fn colours(t: f32) -> vec3f {
    let blue500 = vec3f(0.231, 0.510, 0.965);
    let p = fract((t - 0.10) / 0.20) * 4.0;
    var stops = array<vec3f, 5>(
        blue500, vec3f(0.647, 0.706, 0.988), vec3f(0.576, 0.773, 0.992),
        vec3f(0.867, 0.839, 0.996), vec3f(0.376, 0.647, 0.980));
    let i = i32(p);
    return mix(stops[i], stops[i + 1], p - f32(i));
}

/// Position along a 100deg gradient line of a background image `scale` times as
/// wide as its box, offset by `background-position-x: position`.
fn along(q: vec2f, box_size: vec2f, scale: f32, position: f32) -> f32 {
    let image = vec2f(box_size.x * scale, box_size.y);
    let offset = (box_size.x - image.x) * position;
    let x = (q.x - offset) - floor((q.x - offset) / image.x) * image.x;
    let dir = vec2f(0.985, 0.174);
    let line = abs(image.x * dir.x) + abs(image.y * dir.y);
    return dot(vec2f(x, q.y) - image * 0.5, dir) / line + 0.5;
}

fn layers(q: vec2f, box_size: vec2f, stripe: vec2f, aurora: vec2f, ink: vec3f) -> vec3f {
    let base = colours(along(q, box_size, aurora.x, aurora.y));
    return mix(base, ink, stripes(along(q, box_size, stripe.x, stripe.y)));
}

fn composite(q: vec2f, size: vec2f) -> vec3f {
    let dark = u.v[0].w > 0.5;
    let ink = select(vec3f(1.0), vec3f(0.0), dark);
    let box_size = size + 20.0;
    let below = layers(q, box_size, vec2f(3.0, 0.5), vec2f(2.0, 0.5), ink);
    // ::after drifts 50% -> 350% over 60 s, fixed to the viewport.
    let position = 0.5 + 3.0 * fract(u.v[0].z / 60.0);
    let above = layers(q - 10.0, size, vec2f(2.0, position), vec2f(1.0, position), ink);
    return abs(below - above);
}

@fragment
fn fs(in: Out) -> @location(0) vec4f {
    let size = u.v[0].xy;
    let p = in.uv * size;
    // filter: blur(10px)
    var colour = vec3f(0.0);
    var weights = array<f32, 5>(0.12, 0.23, 0.30, 0.23, 0.12);
    for (var i = 0; i < 5; i++) {
        let shift = vec2f(0.985, 0.174) * f32(i - 2) * 8.0;
        colour += composite(p + 10.0 + shift, size) * weights[i];
    }
    if u.v[0].w < 0.5 {
        colour = 1.0 - colour;
    }
    // mask-image: radial-gradient(ellipse at 100% 0%, black 10%, transparent 70%)
    let d = length((in.uv - vec2f(1.0, 0.0)) / 1.41421356);
    let mask = 1.0 - clamp((d - 0.1) / 0.6, 0.0, 1.0);
    return vec4f(mix(u.v[1].rgb, colour, 0.5 * mask), 1.0);
}
"#;

/// The canvas is never sized, so it is the default 300x150 stretched to the
/// window. u.v[0] = width, height, time.
const GRADIENT: &str = r#"
fn erf_edge(d: f32) -> f32 {
    return clamp(0.5 + 0.5 * tanh(d / 64.0 * 1.2), 0.0, 1.0);
}

@fragment
fn fs(in: Out) -> @location(0) vec4f {
    let p = in.uv * vec2f(300.0, 150.0);
    let time = u.v[0].z;
    let centre = vec2f(150.0, 75.0);
    let start = centre + vec2f(sin(time) * 75.0, cos(time) * 37.5);
    // createRadialGradient(start, 0, centre, 200): solve |p - c(t)| = 200 t.
    let d = p - start;
    let c = centre - start;
    let a = dot(c, c) - 200.0 * 200.0;
    let b = dot(d, c);
    let t = clamp((b - sqrt(max(b * b - a * dot(d, d), 0.0))) / a, 0.0, 1.0);
    var colour = vec3f(0.0, 0.275, 0.263);
    colour = mix(colour, vec3f(0.0, 0.118, 0.114), clamp(t / 0.5, 0.0, 1.0));
    colour = mix(colour, vec3f(0.039, 0.290, 0.231), clamp((t - 0.5) / 0.25, 0.0, 1.0));
    colour = mix(colour, vec3f(0.102, 0.180, 0.169), clamp((t - 0.75) / 0.25, 0.0, 1.0));
    // blur-3xl softens the canvas edges into the page.
    let q = in.uv * u.v[0].xy;
    let edge = min(q, u.v[0].xy - q);
    let alpha = erf_edge(edge.x) * erf_edge(edge.y);
    return vec4f(colour * alpha, alpha);
}
"#;

pub struct Field {
    canvas: Canvas,
    background: [f32; 3],
    dark: bool,
    time: f32,
    /// Time units per second.
    speed: f32,
    ratio: f32,
}

impl Field {
    pub fn aurora(gpu: &Arc<Gpu>, dark: bool) -> Self {
        // The component paints its own `bg-zinc-900` / `bg-zinc-50`.
        let background = super::hex(if dark { 0x18181b } else { 0xfafafa });
        Self { canvas: Canvas::field(gpu, AURORA), background, dark, time: 0., speed: 1., ratio: 0.5 }
    }

    pub fn gradient(gpu: &Arc<Gpu>, background: [f32; 3], dark: bool) -> Self {
        // 0.02 per frame at 60 Hz.
        Self { canvas: Canvas::field(gpu, GRADIENT), background, dark, time: 0., speed: 1.2, ratio: 0.25 }
    }
}

impl Scene for Field {
    fn pixel_ratio(&self, _: f32) -> f32 {
        self.ratio
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        self.time += dt * self.speed;
        let [r, g, b] = self.background;
        let dark = if self.dark { 1. } else { 0. };
        self.canvas.fill(
            target,
            self.background,
            &[input.width, input.height, self.time, dark, r, g, b, 1.],
        );
    }
}
