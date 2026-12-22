//! Port of `react-bits/Dither.tsx` with the props of `reminder-dither.tsx`:
//! a wave field at cell resolution, then an ordered-dither pass.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Draw, Gpu, Program, Sampling, Texture};

const MAX_TRAIL: usize = 16;
const MAX_RIPPLES: usize = 4;
const INTRO_SECONDS: f32 = 1.8;
const RIPPLE_SECONDS: f32 = 1.6;

const TRAIL: f32 = 0.45;

pub struct Dither {
    wave: Program,
    dither: Program,
    background: [f32; 3],
    dark: bool,
    field: Option<Texture>,
    time: f32,
    head: Option<(f32, f32)>,
    presence: f32,
    reveal: f32,
    /// `(x, y, weight)`, newest first.
    trail: Vec<[f32; 3]>,
    /// `(x, y, age)`, oldest first.
    ripples: Vec<[f32; 3]>,
}

impl Dither {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            wave: Program::new(gpu, "dither_wave")?,
            dither: Program::new(gpu, "dither")?,
            background: super::hex(if dark { 0x080a1b } else { 0xf5f6ff }),
            dark,
            field: None,
            time: 0.,
            head: None,
            presence: 0.,
            reveal: 0.,
            trail: Vec::new(),
            ripples: Vec::new(),
        })
    }
}

impl Scene for Dither {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        let ratio = target.width as f32 / width;
        let cell = (2. * ratio).round().max(1.);
        let cols = (target.width as f32 / cell).ceil() as u32;
        let rows = (target.height as f32 / cell).ceil() as u32;
        if self.field.as_ref().is_none_or(|f| (f.width, f.height) != (cols, rows)) {
            let nearest = Sampling { nearest: true, ..Default::default() };
            self.field = Some(Texture::color(gpu, cols, rows, wgpu::TextureFormat::Rgba8Unorm, nearest));
        }
        let Some(field) = &self.field else {
            return;
        };
        let aspect = width / height;
        let to_uv = |(x, y): (f32, f32)| ((x / width - 0.5) * aspect, -(y / height - 0.5));

        self.time += dt;
        let engaged = input.pointer.is_some();
        let goal = if engaged { 1. } else { 0. };
        self.presence += (goal - self.presence) * (1. - (-dt / if engaged { 0.12 } else { 0.35 }).exp());
        if let Some(pointer) = input.pointer.map(to_uv) {
            self.head.get_or_insert(pointer);
        }
        if let Some((mut hx, mut hy)) = self.head {
            let (tx, ty) = input.pointer.map(to_uv).unwrap_or((hx, hy));
            let follow = 1. - (-dt / 0.06).exp();
            let moved = (tx - hx).hypot(ty - hy);
            hx += (tx - hx) * follow;
            hy += (ty - hy) * follow;
            self.head = Some((hx, hy));
            let decay = (-dt / (0.08 + TRAIL * 0.7)).exp();
            self.trail.iter_mut().for_each(|p| p[2] *= decay);
            let far = self.trail.first().is_none_or(|p| (p[0] - hx).hypot(p[1] - hy) > 0.012);
            let head = [hx, hy, self.presence];
            if far || moved > 0.012 {
                self.trail.insert(0, head);
            } else {
                self.trail[0] = head;
            }
            while self.trail.len() > MAX_TRAIL || (self.trail.len() > 1 && self.trail[self.trail.len() - 1][2] < 0.01) {
                self.trail.pop();
            }
        }
        for &press in &input.presses {
            let (x, y) = to_uv(press);
            self.ripples.push([x, y, 0.]);
            if self.ripples.len() > MAX_RIPPLES {
                self.ripples.remove(0);
            }
        }
        self.ripples.retain_mut(|r| {
            r[2] += dt;
            r[2] < RIPPLE_SECONDS
        });
        self.reveal = (self.reveal + dt / INTRO_SECONDS).min(1.);

        let mut trail = [0f32; MAX_TRAIL * 3];
        let mut trail_count = 0;
        for point in self.trail.iter().filter(|p| p[2] > 0.01) {
            trail[trail_count * 3..trail_count * 3 + 3].copy_from_slice(point);
            trail_count += 1;
        }
        let mut ripples = [0f32; MAX_RIPPLES * 4];
        for (i, r) in self.ripples.iter().rev().enumerate() {
            ripples[i * 4..i * 4 + 4].copy_from_slice(&[r[0], r[1], r[2], 1.]);
        }

        let dark = self.dark;
        let cell_css = cell / ratio;
        let w = &mut self.wave;
        w.set("uResolution", &[width, height]);
        w.set("uCell", &[cell_css]);
        w.set("uTime", &[self.time]);
        w.set("uWaveSpeed", &[0.055]);
        w.set("uWaveFrequency", &[3.2]);
        w.set("uWaveAmplitude", &[0.38]);
        w.set("uScale", &[1.05]);
        w.set("uContrast", &[if dark { 1.14 } else { 0.92 }]);
        w.set("uBrightness", &[if dark { 0.3 } else { 0.22 }]);
        w.set("uEffect", &[2.]);
        w.set("uRadius", &[1.15]);
        w.set("uStrength", &[0.7]);
        w.set("uTrail", &trail);
        w.set("uTrailCount", &[trail_count as f32]);
        w.set("uRipples", &ripples);
        w.set("uRippleCount", &[self.ripples.len() as f32]);
        w.set("uIntro", &[self.reveal * self.reveal * (3. - 2. * self.reveal)]);
        w.set("uReach", &[0.5 * aspect.hypot(1.) + 0.45]);
        w.run(Draw::fullscreen(&[field], &[]));

        let d = &mut self.dither;
        d.set("uFieldSize", &[cols as f32, rows as f32]);
        d.set("uCellDevice", &[cell]);
        d.set("uMode", &[0.]);
        d.set("uColorNum", &[5.]);
        d.set("uWave", &if dark { [0.22, 0.78, 1.] } else { [0.2, 0.25, 0.72] });
        d.set("uBackground", &if dark { [0.018, 0.024, 0.075] } else { [0.94, 0.95, 1.] });
        d.set("uTransparent", &[0.]);
        d.set("uPaletteCount", &[0.]);
        d.draw(target, self.background, &[("uField", field)]);
    }
}
