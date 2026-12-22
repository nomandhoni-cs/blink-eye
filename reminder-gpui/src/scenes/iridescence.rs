//! Port of `react-bits/Iridescence.tsx` with the props of
//! `reminder-iridescence.tsx`.

use std::{f32::consts::PI, sync::Arc};

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Gpu, Program, Texture};

const FIELD_COLUMNS: usize = 48;
const MAX_SWIRLS: usize = 6;
const SWIRL_LIFE: f32 = 3.2;

const SPEED: f32 = 0.72;
const STIR: f32 = 0.58;

struct Swirl {
    x: f32,
    y: f32,
    age: f32,
}

pub struct Iridescence {
    program: Program,
    dark: bool,
    phase: f32,
    mouse: [f32; 2],
    presence: f32,
    seed: f32,
    elapsed: f32,
    pointer: [f32; 2],
    inside: bool,
    tracked: bool,
    cols: usize,
    rows: usize,
    field: Vec<f32>,
    scratch: Vec<f32>,
    field_active: bool,
    field_texture: Option<Texture>,
    swirls: Vec<Swirl>,
}

impl Iridescence {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            program: Program::new(gpu, "iridescence")?,
            dark,
            phase: 0.,
            mouse: [0.5, 0.5],
            presence: 0.,
            seed: 0.,
            elapsed: 0.,
            pointer: [0.5, 0.5],
            inside: false,
            tracked: false,
            cols: 0,
            rows: 0,
            field: Vec::new(),
            scratch: Vec::new(),
            field_active: false,
            field_texture: None,
            swirls: Vec::new(),
        })
    }

    fn layout_field(&mut self, gpu: &Gpu, width: f32, height: f32) {
        let cols = FIELD_COLUMNS;
        let rows = ((cols as f32 * height / width).round() as usize).clamp(6, 96);
        if cols == self.cols && rows == self.rows {
            return;
        }
        (self.cols, self.rows) = (cols, rows);
        self.field = vec![0.; cols * rows * 2];
        self.scratch = vec![0.; cols * rows * 2];
        self.field_texture = Some(Texture::rg(gpu, cols as u32, rows as u32));
    }

    fn brush(&mut self, x: f32, y: f32, dx: f32, dy: f32, aspect: f32) {
        const RADIUS: f32 = 0.22;
        const LIMIT: f32 = 0.4;
        let (cols, rows) = (self.cols as f32, self.rows as f32);
        if self.field.is_empty() {
            return;
        }
        let from_col = ((x - RADIUS / aspect) * cols).floor().max(0.) as usize;
        let to_col = ((x + RADIUS / aspect) * cols).ceil().min(cols - 1.).max(0.) as usize;
        let from_row = ((y - RADIUS) * rows).floor().max(0.) as usize;
        let to_row = ((y + RADIUS) * rows).ceil().min(rows - 1.).max(0.) as usize;
        for row in from_row..=to_row {
            for col in from_col..=to_col {
                let ox = ((col as f32 + 0.5) / cols - x) * aspect;
                let oy = (row as f32 + 0.5) / rows - y;
                let t = 1. - (ox * ox + oy * oy) / (RADIUS * RADIUS);
                if t <= 0. {
                    continue;
                }
                let i = (row * self.cols + col) * 2;
                let px = self.field[i] + dx * t * t * 3.2;
                let py = self.field[i + 1] + dy * t * t * 3.2;
                let length = px.hypot(py);
                let k = if length > 0. { LIMIT * (length / LIMIT).tanh() / length } else { 0. };
                self.field[i] = px * k;
                self.field[i + 1] = py * k;
            }
        }
        self.field_active = true;
    }

    fn relax_field(&mut self, dt: f32) {
        let (cols, rows) = (self.cols, self.rows);
        let decay = (-dt * 1.4).exp();
        let mut peak = 0f32;
        for row in 0..rows {
            for col in 0..cols {
                let at = |r: usize, c: usize| (r * cols + c) * 2;
                let i = at(row, col);
                let l = at(row, col.saturating_sub(1));
                let r = at(row, (col + 1).min(cols - 1));
                let u = at(row.saturating_sub(1), col);
                let b = at((row + 1).min(rows - 1), col);
                for c in 0..2 {
                    let f = &self.field;
                    let value = (f[i + c] * 12. + f[l + c] + f[r + c] + f[u + c] + f[b + c]) / 16.;
                    self.scratch[i + c] = value * decay;
                    peak = peak.max(self.scratch[i + c].abs());
                }
            }
        }
        self.field.copy_from_slice(&self.scratch);
        if peak < 0.0004 {
            self.field.fill(0.);
            self.field_active = false;
        }
    }
}

impl Scene for Iridescence {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(2.) * 0.8
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        self.layout_field(gpu, width, height);
        self.elapsed += dt;

        match input.pointer {
            Some((px, py)) => {
                let (x, y) = (px / width, 1. - py / height);
                if self.inside {
                    let (dx, dy) = (x - self.pointer[0], y - self.pointer[1]);
                    if dx != 0. || dy != 0. {
                        self.brush(x, y, dx, dy, width / height);
                    }
                }
                self.pointer = [x, y];
                self.inside = true;
                self.tracked = true;
            }
            None => self.inside = false,
        }
        for &(px, py) in &input.presses {
            if self.swirls.len() >= MAX_SWIRLS {
                if self.swirls[0].age < SWIRL_LIFE - 0.4 {
                    continue;
                }
                self.swirls.remove(0);
            }
            self.swirls.push(Swirl { x: px / width, y: 1. - py / height, age: 0. });
        }

        self.phase += dt * SPEED;
        let goal = if self.tracked { self.pointer } else { [0.5, 0.5] };
        let follow = 1. - (-dt * 5.).exp();
        self.mouse[0] += (goal[0] - self.mouse[0]) * follow;
        self.mouse[1] += (goal[1] - self.mouse[1]) * follow;
        let inside = if self.inside { 1. } else { 0. };
        self.presence += (inside - self.presence) * (1. - (-dt * 4.).exp());
        if self.field_active {
            self.relax_field(dt);
        }
        self.swirls.retain_mut(|s| {
            s.age += dt;
            s.age < SWIRL_LIFE
        });
        self.seed = (self.elapsed * 1000. / 42.).floor() % 997.;

        let mut swirls = [0f32; MAX_SWIRLS * 4];
        for (k, swirl) in self.swirls.iter().enumerate() {
            let radius = 0.21 * (1. + 0.4 * swirl.age);
            let ease = (-swirl.age * 1.35).exp() - (-swirl.age * 10.).exp();
            let fade = ((SWIRL_LIFE - swirl.age) / 0.8).min(1.);
            let strength = 3. * ease * fade * (0.21 / radius).powi(2);
            swirls[k * 4..k * 4 + 4].copy_from_slice(&[swirl.x, swirl.y, radius, strength]);
        }

        let dark = self.dark;
        let pick = |a: f32, b: f32| if dark { a } else { b };
        let p = &mut self.program;
        p.set("uResolution", &[width, height]);
        p.set("uTime", &[self.phase]);
        p.set("uColor", &if dark { [0.74, 0.68, 1.] } else { [1., 0.94, 0.79] });
        p.set("uMouse", &self.mouse);
        p.set("uAmplitude", &[0.08]);
        p.set("uScale", &[1.08]);
        p.set("uRotation", &[0.]);
        p.set("uDetail", &[9.]);
        p.set("uWarp", &[1.25]);
        p.set("uHue", &[pick(28., -18.) * PI / 180.]);
        p.set("uSaturation", &[1.28]);
        p.set("uBrightness", &[pick(1.45, 1.42)]);
        p.set("uContrast", &[pick(1.2, 0.82)]);
        p.set("uGrain", &[0.025]);
        p.set("uSeed", &[self.seed]);
        p.set("uFade", &[0.]);
        p.set("uOpacity", &[1.]);
        p.set("uStir", &[STIR]);
        p.set("uPointer", &[self.pointer[0], self.pointer[1], self.presence]);
        p.set("uSheen", &[0.55]);
        p.set("uSwirls", &swirls);

        if let Some(field) = &self.field_texture {
            field.upload_rg(gpu, &self.field);
            let background = super::hex(if dark { 0x0d1027 } else { 0xf4f5ff });
            self.program.draw(target, background, &[("uField", field)]);
        }
    }
}
