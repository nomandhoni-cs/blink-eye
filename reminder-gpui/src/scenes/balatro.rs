//! Port of `react-bits/Balatro.tsx` with the props of `reminder-balatro.tsx`:
//! a stir field (ping-pong `RG16F`), the paint pass, then a CRT screen pass.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Draw, Gpu, Program, Sampling, Texture};

const PIXEL_BUDGET: f32 = 2.4e6;
const MAX_TWIRLS: usize = 4;
const FIELD_SCALE: f32 = 8.;
const STIR_RADIUS: f32 = 90.;

const PIXEL_SIZE: f32 = 1.4;
const STRENGTH: f32 = 0.65;

struct Twirl {
    x: f32,
    y: f32,
    age: f32,
    direction: f32,
}

pub struct Balatro {
    field_program: Program,
    paint: Program,
    screen: Program,
    background: [f32; 3],
    dark: bool,
    field: Vec<Texture>,
    canvas: Option<Texture>,
    energy: f32,
    last: Option<(f32, f32)>,
    velocity_x: f32,
    steer: f32,
    flow: f32,
    spin: f32,
    opening: f32,
    twirls: Vec<Twirl>,
}

fn smoother(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * x * (x * (x * 6. - 15.) + 10.)
}

impl Balatro {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            field_program: Program::new(gpu, "balatro_field")?,
            paint: Program::new(gpu, "balatro_paint")?,
            screen: Program::new(gpu, "balatro_screen")?,
            background: super::hex(if dark { 0x100d24 } else { 0xf3f4ff }),
            dark,
            field: Vec::new(),
            canvas: None,
            energy: 0.,
            last: None,
            velocity_x: 0.,
            steer: 0.,
            flow: 14.,
            spin: 0.,
            opening: 0.,
            twirls: Vec::new(),
        })
    }
}

impl Scene for Balatro {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(1.)
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        let dpr = target.width as f32 / width;
        let budget = ((width * height * dpr * dpr / PIXEL_BUDGET).sqrt() - 0.05).ceil();
        let device = (PIXEL_SIZE * dpr).round().max(budget).max(1.);
        let cols = (width * dpr / device).ceil().max(1.) as u32;
        let rows = (height * dpr / device).ceil().max(1.) as u32;
        if self.canvas.as_ref().is_none_or(|c| (c.width, c.height) != (cols, rows)) {
            let nearest = Sampling { nearest: true, ..Default::default() };
            self.canvas = Some(Texture::color(gpu, cols, rows, wgpu::TextureFormat::Rgba8Unorm, nearest));
        }
        let size = |v: f32| (v / FIELD_SCALE).ceil().clamp(8., 320.) as u32;
        let (fw, fh) = (size(width), size(height));
        if self.field.first().is_none_or(|f| (f.width, f.height) != (fw, fh)) {
            self.field = (0..2)
                .map(|_| Texture::color(gpu, fw, fh, wgpu::TextureFormat::Rg16Float, Default::default()))
                .collect();
            self.energy = 0.;
        }

        self.flow += dt * 0.52 * 7.;
        self.spin += dt * 0.045 * 0.2;
        self.opening = (self.opening + dt / 2.2).min(1.);
        let goal = input.pointer.map_or(0., |p| (p.0 / width - 0.5) * 0.35 * STRENGTH);
        self.steer += (goal - self.steer) * (1. - (-dt / 0.8).exp());

        let from = self.last.or(input.pointer);
        self.last = input.pointer;
        let (dx, dy) = match (from, input.pointer) {
            (Some(a), Some(b)) => (b.0 - a.0, b.1 - a.1),
            _ => (0., 0.),
        };
        if dx != 0. {
            self.velocity_x = dx;
        }
        let moved = dx != 0. || dy != 0.;
        let decay = (-dt / 1.6).exp();
        if moved || self.energy > 0.05 {
            let amount = 0.85 * STRENGTH;
            let travel = dx.hypot(dy) * amount;
            let steps = (travel / (STIR_RADIUS * 0.3)).ceil().max(1.) as usize;
            let start = from.unwrap_or((0., 0.));
            for step in 0..steps {
                let (a, b) = (step as f32 / steps as f32, (step + 1) as f32 / steps as f32);
                let p = &mut self.field_program;
                p.set("uSize", &[fw as f32, fh as f32]);
                p.set("uCss", &[width, height]);
                p.set("uFrom", &[start.0 + dx * a, start.1 + dy * a]);
                p.set("uTo", &[start.0 + dx * b, start.1 + dy * b]);
                p.set("uPush", &[dx * (b - a) * amount, dy * (b - a) * amount]);
                p.set("uRadius", &[STIR_RADIUS]);
                p.set("uDecay", &[if step == steps - 1 { decay } else { 1. }]);
                p.run(Draw::fullscreen(&[&self.field[1]], &[("uPrev", &self.field[0])]));
                self.field.swap(0, 1);
            }
            self.energy = self.energy * decay + travel;
            if self.energy <= 0.05 {
                // Drop the settled field.
                self.field.clear();
                self.field.extend(
                    (0..2).map(|_| Texture::color(gpu, fw, fh, wgpu::TextureFormat::Rg16Float, Default::default())),
                );
            }
        }

        for &(x, y) in &input.presses {
            let direction = if self.velocity_x < 0. { 1. } else { -1. };
            self.twirls.push(Twirl { x, y, age: 0., direction });
            if self.twirls.len() > MAX_TWIRLS {
                self.twirls.remove(0);
            }
        }
        self.twirls.retain_mut(|t| {
            t.age += dt;
            t.age < 3.2
        });
        let mut twirls = [0f32; MAX_TWIRLS * 4];
        for (i, t) in self.twirls.iter().enumerate() {
            let rise = smoother(t.age / 0.25);
            let fall = 1. - smoother((t.age - 0.25) / 2.95);
            twirls[i * 4..i * 4 + 4].copy_from_slice(&[
                t.x,
                t.y,
                t.direction * 1.9 * rise * fall,
                150. * (1. + 0.6 * smoother(t.age / 3.2)),
            ]);
        }

        let Some(canvas) = &self.canvas else {
            return;
        };
        let unwind = (1. - self.opening).powi(3);
        let dark = self.dark;
        let color = |a: u32, b: u32| super::hex(if dark { a } else { b });
        let p = &mut self.paint;
        p.set("uFieldOn", &[if self.energy > 0.05 { 1. } else { 0. }]);
        p.set("uCss", &[width, height]);
        p.set("uCanvas", &[cols as f32, rows as f32]);
        p.set("uBlock", &[device / dpr]);
        p.set("uFlow", &[self.flow]);
        p.set("uSpin", &[-0.4 + self.spin + self.steer + 2.6 * unwind * unwind]);
        p.set("uOffset", &[0., 0.]);
        p.set("uColor1", &color(0xff3c8c, 0xd72670));
        p.set("uColor2", &color(0x17c9ff, 0x326ad8));
        p.set("uColor3", &color(0x130e2a, 0xf3f4ff));
        p.set("uContrast", &[if dark { 3.3 } else { 2.35 }]);
        p.set("uLighting", &[0.72]);
        p.set("uSwirl", &[(0.38 + 0.55 * unwind).min(1.)]);
        p.set("uScale", &[1.08]);
        p.set("uDetail", &[6.]);
        p.set("uTwirls", &twirls);
        p.set("uReveal", &[smoother(self.opening / 0.45)]);
        p.set("uLight", &[0.]);
        p.set("uOpacity", &[1.]);
        p.run(Draw {
            clear: Some([0.; 4]),
            ..Draw::fullscreen(&[canvas], &[("uField", &self.field[0])])
        });

        let s = &mut self.screen;
        s.set("uCanvas", &[target.width as f32, target.height as f32]);
        s.set("uSource", &[cols as f32, rows as f32]);
        s.set("uDevice", &[device]);
        s.set("uCrt", &[0.08]);
        s.draw(target, self.background, &[("uPaint", canvas)]);
    }
}
