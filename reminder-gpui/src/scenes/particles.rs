//! Ports of the 2D canvas backgrounds: `StarryBackground`, `ShootingMeteor`,
//! `ParticleBackground` and `ParticleAnimation` (the `canvas` style). Their
//! per-frame velocities assume 60 Hz.

use std::sync::Arc;

use super::{Input, Scene, canvas2d::*};
use crate::gfx::{Gpu, Texture};

fn steps(dt: f32) -> f32 {
    dt * 60.
}

struct Star {
    x: f32,
    y: f32,
    radius: f32,
    color: Color,
    dy: f32,
}

pub struct Starry {
    canvas: Canvas,
    shade: Canvas,
    background: [f32; 3],
    rng: Rng,
    stars: Vec<Star>,
    size: (f32, f32),
}

fn star(rng: &mut Rng, (w, h): (f32, f32)) -> Star {
    const COLORS: [u32; 4] = [0xffd700, 0x00d4b4, 0xa1c4fd, 0xff74d0];
    // One white, four tints and 98 more whites.
    let pick = (rng.next() * 103.) as usize;
    Star {
        x: rng.range(0., w).floor(),
        y: rng.range(0., h).floor(),
        radius: rng.next() * 1.1,
        color: rgba(if (1..5).contains(&pick) { COLORS[pick - 1] } else { 0xffffff }, 1.),
        dy: -rng.next() * 0.3,
    }
}

const SHADE: &str = r#"
@fragment
fn fs(in: Out) -> @location(0) vec4f {
    return vec4f(0.0, 0.0, 0.0, mix(0.2, 0.6, in.uv.y));
}
"#;

impl Starry {
    pub fn new(gpu: &Arc<Gpu>, background: [f32; 3]) -> Self {
        Self {
            canvas: Canvas::shapes(gpu),
            shade: Canvas::field(gpu, SHADE),
            background,
            rng: Rng::new(),
            stars: Vec::new(),
            size: (0., 0.),
        }
    }
}

impl Scene for Starry {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.)
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let size = (input.width, input.height);
        if size != self.size {
            self.size = size;
            self.stars = (0..150).map(|_| star(&mut self.rng, size)).collect();
        }
        let mut batch = Batch::default();
        for s in &mut self.stars {
            if s.y - s.radius < 0. {
                *s = star(&mut self.rng, size);
            }
            s.y += s.dy * steps(dt);
            let blur = self.rng.range(3., 15.).floor();
            let halo = [s.color[0], s.color[1], s.color[2], 0.22];
            batch.glow((s.x, s.y), s.radius, blur / 4., halo);
            batch.dot((s.x, s.y), s.radius + 0.5, s.color);
            batch.dot((s.x, s.y), (s.radius - 0.5).max(0.), [1., 1., 1., 0.5]);
        }
        // The CSS gradient behind the transparent canvas.
        self.shade.fill(target, self.background, &[]);
        self.canvas.draw(target, None, size, &batch);
    }
}

struct Meteor {
    x: f32,
    y: f32,
    length: f32,
    speed: (f32, f32),
    opacity: f32,
}

pub struct Meteors {
    canvas: Canvas,
    background: [f32; 3],
    rng: Rng,
    meteors: Vec<Meteor>,
}

fn meteor(rng: &mut Rng, (w, h): (f32, f32)) -> Meteor {
    Meteor {
        x: rng.next() * w,
        y: rng.next() * h / 2.,
        length: rng.range(30., 80.),
        speed: (rng.range(0.5, 2.), rng.range(0.5, 2.)),
        opacity: rng.range(0.5, 1.),
    }
}

impl Meteors {
    pub fn new(gpu: &Arc<Gpu>, background: [f32; 3]) -> Self {
        Self { canvas: Canvas::shapes(gpu), background, rng: Rng::new(), meteors: Vec::new() }
    }
}

impl Scene for Meteors {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.)
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let size = (input.width, input.height);
        if self.meteors.is_empty() {
            self.meteors = (0..40).map(|_| meteor(&mut self.rng, size)).collect();
        }
        let mut batch = Batch::default();
        for m in &mut self.meteors {
            let tail = rgba(0x64748b, 0.);
            let head = rgba(0x64748b, m.opacity);
            batch.line((m.x, m.y), (m.x + m.length, m.y + m.length), 3., tail, head);
            m.x += m.speed.0 * steps(dt);
            m.y += m.speed.1 * steps(dt);
            if m.x > size.0 || m.y > size.1 {
                *m = meteor(&mut self.rng, size);
            }
        }
        self.canvas.draw(target, Some(self.background), size, &batch);
    }
}

struct Mover {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    color: Color,
}

impl Mover {
    fn advance(&mut self, dt: f32, (w, h): (f32, f32)) {
        self.x += self.vx * steps(dt);
        self.y += self.vy * steps(dt);
        // Turn back only when heading out, so a long frame cannot trap one.
        if (self.x < 0. && self.vx < 0.) || (self.x > w && self.vx > 0.) {
            self.vx = -self.vx;
        }
        if (self.y < 0. && self.vy < 0.) || (self.y > h && self.vy > 0.) {
            self.vy = -self.vy;
        }
    }
}

/// Drifting dots linked to their neighbours.
pub struct Network {
    canvas: Canvas,
    background: [f32; 3],
    rng: Rng,
    points: Vec<Mover>,
    size: (f32, f32),
}

impl Network {
    pub fn new(gpu: &Arc<Gpu>, background: [f32; 3]) -> Self {
        Self { canvas: Canvas::shapes(gpu), background, rng: Rng::new(), points: Vec::new(), size: (0., 0.) }
    }
}

impl Scene for Network {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.)
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let size = (input.width, input.height);
        if size != self.size {
            self.size = size;
            let rng = &mut self.rng;
            self.points = (0..(size.0 * size.1 / 10000.) as usize)
                .map(|_| Mover {
                    x: rng.next() * size.0,
                    y: rng.next() * size.1,
                    vx: (rng.next() - 0.5) * 0.5,
                    vy: (rng.next() - 0.5) * 0.5,
                    color: rgba(0x888888, 0.7),
                })
                .collect();
        }
        let mut batch = Batch::default();
        for p in &mut self.points {
            p.advance(dt, size);
            batch.dot((p.x, p.y), 1.5, p.color);
        }
        for (i, a) in self.points.iter().enumerate() {
            for b in &self.points[i + 1..] {
                let distance = (a.x - b.x).hypot(a.y - b.y);
                if distance < 120. {
                    let color = rgba(0x888888, (120. - distance) / 120.);
                    batch.line((a.x, a.y), (b.x, b.y), 0.5, color, color);
                }
            }
        }
        self.canvas.draw(target, Some(self.background), size, &batch);
    }
}

/// Coloured discs over a pink gradient; the pointer adds more.
pub struct Shapes {
    canvas: Canvas,
    gradient: Canvas,
    rng: Rng,
    discs: std::collections::VecDeque<Mover>,
    pointer: Option<(f32, f32)>,
}

const PINK: &str = r#"
fn stop(i: i32) -> vec3f {
    var stops = array<vec3f, 5>(
        vec3f(1.0, 0.616, 0.635), vec3f(1.0, 0.478, 0.616), vec3f(0.878, 0.380, 0.710),
        vec3f(0.620, 0.298, 0.561), vec3f(0.420, 0.212, 0.357));
    return stops[i];
}

@fragment
fn fs(in: Out) -> @location(0) vec4f {
    // createLinearGradient(0, 0, width, height).
    let size = u.v[0].xy;
    let t = clamp(dot(in.uv * size, size) / dot(size, size), 0.0, 1.0) * 4.0;
    let i = min(i32(t), 3);
    return vec4f(mix(stop(i), stop(i + 1), t - f32(i)), 1.0);
}
"#;

fn disc(rng: &mut Rng, x: f32, y: f32) -> Mover {
    const SPEED: f32 = 8.;
    Mover {
        x,
        y,
        vx: SPEED * rng.next() - 2.,
        vy: SPEED * rng.next() - 2.,
        color: [rng.next(), rng.next(), rng.next(), 1.],
    }
}

impl Shapes {
    pub fn new(gpu: &Arc<Gpu>) -> Self {
        Self {
            canvas: Canvas::shapes(gpu),
            gradient: Canvas::field(gpu, PINK),
            rng: Rng::new(),
            discs: Default::default(),
            pointer: None,
        }
    }
}

impl Scene for Shapes {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.)
    }

    fn frame(&mut self, _: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let size = (input.width, input.height);
        if self.discs.is_empty() {
            for _ in 0..60 {
                let (x, y) = (self.rng.next() * size.0, self.rng.next() * size.1);
                self.discs.push_back(disc(&mut self.rng, x, y));
            }
        }
        let moved = input.pointer.filter(|p| Some(*p) != self.pointer);
        self.pointer = input.pointer;
        for &(x, y) in moved.iter().chain(&input.presses) {
            self.discs.push_front(disc(&mut self.rng, x, y));
            if self.discs.len() > 500 {
                self.discs.pop_back();
            }
        }
        let mut batch = Batch::default();
        for d in &mut self.discs {
            d.advance(dt, size);
            batch.dot((d.x, d.y), 10., d.color);
        }
        self.gradient.fill(target, [0.; 3], &[size.0, size.1]);
        self.canvas.draw(target, None, size, &batch);
    }
}
