//! Port of `react-bits/FloatingLines.tsx` with the props of
//! `reminder-floatinglines.tsx`.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene, hex};
use crate::gfx::{Gpu, Program, Texture};

const MAX_LINES: usize = 24;
const MAX_CLICKS: usize = 3;
const INTRO_SECONDS: f32 = 1.8;

const LINE_COUNT: [usize; 3] = [8, 10, 12];
const LINE_DISTANCE: [f32; 3] = [0.06, 0.05, 0.04];
/// `(x, y, rotate)` per wave: top, middle, bottom.
const POSITION: [[f32; 3]; 3] = [[10., 0.5, -0.4], [5., 0., 0.2], [2., -0.7, -1.]];
/// `(offset, step, light, flip, depth, drift)` per wave.
const SHAPE: [[f32; 6]; 3] = [
    [1., 0.2, 0.2, 1., 1., 0.6],
    [2., 0.15, 1., 0., 0., 1.],
    [1.5, 0.2, 0.32, 0., 0.6, 1.4],
];

struct Click {
    x: f32,
    y: f32,
    age: f32,
    spin: f32,
}

pub struct FloatingLines {
    program: Program,
    dark: bool,
    time: f32,
    reveal: f32,
    mouse: [f32; 2],
    influence: f32,
    parallax: [f32; 2],
    pointer: [f32; 2],
    normalized: [f32; 2],
    inside: bool,
    velocity_x: f32,
    clicks: Vec<Click>,
}

fn warp(x: f32, y: f32, rotate: f32, flip: f32) -> [f32; 2] {
    let angle = rotate * (x.hypot(y) + 1.).ln();
    let (sin, cos) = angle.sin_cos();
    let rx = x * cos + y * sin;
    [if flip > 0.5 { -rx } else { rx }, y * cos - x * sin]
}

impl FloatingLines {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            program: Program::new(gpu, "floatinglines")?,
            dark,
            time: 0.,
            reveal: 0.,
            mouse: [0., 0.],
            influence: 0.,
            parallax: [0., 0.],
            pointer: [0., 0.],
            normalized: [0., 0.],
            inside: false,
            velocity_x: 0.,
            clicks: Vec::new(),
        })
    }
}

impl Scene for FloatingLines {
    fn pixel_ratio(&self, _window_scale: f32) -> f32 {
        1.
    }

    fn frame(&mut self, _gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (target.width as f32, target.height as f32);
        let ratio = width / input.width.max(1.);
        match input.pointer {
            Some((x, y)) => {
                let next = x * ratio;
                if (next - self.pointer[0]).abs() > 0.5 {
                    self.velocity_x = next - self.pointer[0];
                }
                self.pointer = [next, (input.height - y) * ratio];
                self.normalized = [x / input.width - 0.5, 0.5 - y / input.height];
                if !self.inside && self.influence < 0.05 {
                    self.mouse = self.pointer;
                }
                self.inside = true;
            }
            None => self.inside = false,
        }
        for &(x, y) in &input.presses {
            self.clicks.insert(
                0,
                Click {
                    x: (2. * x * ratio - width) / height,
                    y: -(2. * y * ratio - height) / height,
                    age: 0.,
                    spin: if self.velocity_x < 0. { -1. } else { 1. },
                },
            );
            self.clicks.truncate(MAX_CLICKS);
        }

        self.time += dt * 0.78;
        self.reveal = (self.reveal + dt / INTRO_SECONDS).min(1.);
        let follow = 1. - (1f32 - 0.05).powf(dt * 60.);
        if self.inside {
            self.mouse[0] += (self.pointer[0] - self.mouse[0]) * follow;
            self.mouse[1] += (self.pointer[1] - self.mouse[1]) * follow;
        }
        let goal = if self.inside { 1. } else { 0. };
        self.influence += (goal - self.influence) * follow;
        for axis in 0..2 {
            let goal = if self.inside { self.normalized[axis] * 0.2 } else { 0. };
            self.parallax[axis] += (goal - self.parallax[axis]) * follow;
        }
        for click in &mut self.clicks {
            click.age += dt;
        }
        self.clicks.retain(|c| c.age <= 4.);

        let dark = self.dark;
        let eased = self.reveal * self.reveal * (3. - 2. * self.reveal);
        let stops: [[f32; 3]; 3] = if dark {
            [0xff3db7, 0x7655ff, 0x36dfff]
        } else {
            [0xc52391, 0x6249d6, 0x168db7]
        }
        .map(|c| hex(c).map(|v| v.powf(2.2)));
        let mouse_x = (2. * self.mouse[0] - width) / height;
        let mouse_y = -(2. * self.mouse[1] - height) / height;

        let mut wave = [0f32; 12];
        let mut shape = [0f32; 12];
        let mut parallax = [0f32; 12];
        let mut warped = [0f32; 6];
        let mut counts = [0f32; 3];
        let mut lines = [0f32; MAX_LINES * 3 * 4];
        let mut colors = [0f32; MAX_LINES * 3 * 3];
        for index in 0..3 {
            let [offset0, step, light, flip, depth, drift] = SHAPE[index];
            let [shift, lift, rotate] = POSITION[index];
            let px = self.parallax[0] * drift;
            let py = -self.parallax[1] * drift;
            wave[index * 4..index * 4 + 3].copy_from_slice(&[shift, lift, rotate]);
            shape[index * 4..index * 4 + 4].copy_from_slice(&[offset0, step, light, flip]);
            parallax[index * 4..index * 4 + 3].copy_from_slice(&[px, py, depth]);
            warped[index * 2..index * 2 + 2].copy_from_slice(&warp(mouse_x + px, mouse_y + py, rotate, flip));
            let count = LINE_COUNT[index];
            counts[index] = count as f32;
            for line in 0..count {
                let offset = offset0 + step * line as f32;
                let along = LINE_DISTANCE[index] * line as f32 + shift;
                let phase = along + offset + self.time * 0.1;
                let amp = (offset + self.time * 0.2).sin() * 0.3 * 1.15 * eased;
                let slot = index * MAX_LINES + line;
                lines[slot * 4..slot * 4 + 4].copy_from_slice(&[phase.cos(), phase.sin(), amp, along]);
                let t = if count > 1 { line as f32 / (count - 1) as f32 } else { 0. };
                let scaled = t * (stops.len() - 1) as f32;
                let from = (scaled.floor() as usize).min(stops.len() - 2);
                let f = (scaled - from as f32).clamp(0., 1.);
                let e = f * f * (3. - 2. * f);
                for c in 0..3 {
                    colors[slot * 3 + c] = stops[from][c] + (stops[from + 1][c] - stops[from][c]) * e;
                }
            }
        }
        let mut clicks = [0f32; MAX_CLICKS * 4];
        for (i, c) in self.clicks.iter().enumerate() {
            clicks[i * 4..i * 4 + 4].copy_from_slice(&[c.x, c.y, c.age, c.spin]);
        }

        let background = hex(if dark { 0x080a1b } else { 0xf6f7ff });
        let glow = 1.2f32;
        let p = &mut self.program;
        p.set("uResolution", &[width, height]);
        p.set("uRatio", &[ratio]);
        p.set("uWave", &wave);
        p.set("uShape", &shape);
        p.set("uParallax", &parallax);
        p.set("uCount", &counts);
        p.set("uLine", &lines);
        p.set("uLineColor", &colors);
        p.set("uMouseWarp", &warped);
        p.set("uHaloReach", &[11. * ratio * (160. * glow + 1.).ln()]);
        p.set("uWidth", &[1.25 * 0.5 * ratio]);
        p.set("uGlow", &[glow]);
        p.set("uBrightness", &[if dark { 1.15 } else { 0.92 } * eased]);
        p.set("uFocus", &[0.62]);
        p.set("uEdgeFade", &[0.16]);
        p.set("uMouse", &[self.mouse[0], self.mouse[1], self.influence, 0.]);
        p.set("uBendRadius", &[5.3 * 0.09]);
        p.set("uBendStrength", &[-0.48 * 2.5]);
        p.set("uClicks", &clicks);
        p.set("uLight", &[if dark { 0. } else { 1. }]);
        p.set("uOpaque", &[1.]);
        p.set("uBackground", &background);
        p.set("uOpacity", &[eased]);
        p.set("uStyle", &[0.]);
        p.set("uSpacing", &[9. * ratio]);
        p.draw(target, background, &[]);
    }
}
