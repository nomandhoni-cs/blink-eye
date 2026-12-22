//! Port of `react-bits/CRTWarp.tsx` with the props of `reminder-crtwarp.tsx`:
//! a cell buffer with phosphor persistence, a blurred glow, then the tube.

use std::{f32::consts::PI, sync::Arc};

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Draw, Gpu, Program, Sampling, Texture};

const CELL_ASPECT: f32 = 0.56;
const INTRO_SECONDS: f32 = 1.6;
const FLIP_SECONDS: f32 = 0.8;
const COLUMNS: u32 = 40;

pub struct CrtWarp {
    content: Program,
    glow_source: Program,
    blur: Program,
    display: Program,
    dark: bool,
    /// Current cells first.
    cells: Vec<Texture>,
    glows: Vec<Texture>,
    time: f32,
    clock: f32,
    flip_at: Option<f32>,
    flipped: bool,
    channel: u32,
    pointer: [f32; 2],
    /// Position, velocity and strength of the spring-driven magnet.
    magnet: [f32; 5],
    magnet_goal: f32,
}

impl CrtWarp {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            content: Program::new(gpu, "crtwarp_content")?,
            glow_source: Program::new(gpu, "crtwarp_glow")?,
            blur: Program::new(gpu, "crtwarp_blur")?,
            display: Program::new(gpu, "crtwarp_display")?,
            dark,
            cells: Vec::new(),
            glows: Vec::new(),
            time: 0.,
            clock: 0.,
            flip_at: None,
            flipped: true,
            channel: 0,
            pointer: [0.5, 0.5],
            magnet: [0.5, 0.5, 0., 0., 0.],
            magnet_goal: 0.,
        })
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 { 4. * t * t * t } else { 1. - (-2. * t + 2.).powi(3) / 2. }
}

fn seed_for(channel: f32) -> [f32; 4] {
    if channel == 0. {
        return [0.; 4];
    }
    [(12.9898, 1.7, 43758.5453), (78.233, 4.1, 24634.6345), (37.719, 2.9, 17431.7731), (91.113, 0.3, 31337.1337)].map(
        |(a, b, c): (f64, f64, f64)| {
            let v = (channel as f64 * a + b).sin() * c;
            ((v - v.floor()) as f32) * 2. * PI
        },
    )
}

impl Scene for CrtWarp {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(1.)
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let rows = (COLUMNS as f32 * CELL_ASPECT * input.height / input.width).round().clamp(4., 300.) as u32;
        let target_texture = |w, h| Texture::color(gpu, w, h, wgpu::TextureFormat::Rgba8Unorm, Sampling::default());
        if self.cells.first().is_none_or(|c| (c.width, c.height) != (COLUMNS, rows)) {
            self.cells = (0..2).map(|_| target_texture(COLUMNS, rows)).collect();
        }
        let gw = (target.width as f32 / 4.).round().max(1.) as u32;
        let gh = (target.height as f32 / 4.).round().max(1.) as u32;
        if self.glows.first().is_none_or(|g| (g.width, g.height) != (gw, gh)) {
            self.glows = (0..2).map(|_| target_texture(gw, gh)).collect();
        }

        self.clock += dt;
        self.time += dt * 0.44;
        match input.pointer {
            Some((x, y)) => {
                let point = [x / input.width, y / input.height];
                if self.magnet_goal == 0. && self.magnet[4] < 0.02 {
                    self.magnet[..4].copy_from_slice(&[point[0], point[1], 0., 0.]);
                }
                self.pointer = point;
                self.magnet_goal = 1.;
            }
            None => self.magnet_goal = 0.,
        }
        if !input.presses.is_empty() && self.flip_at.is_none() {
            self.flip_at = Some(self.clock);
            self.flipped = false;
        }
        let omega = 2. * PI / 0.3;
        for i in 0..2 {
            let m = &mut self.magnet;
            let acceleration = -omega * omega * (m[i] - self.pointer[i]) - 2. * omega * m[2 + i];
            m[2 + i] += acceleration * dt;
            m[i] += m[2 + i] * dt;
        }
        self.magnet[4] += (self.magnet_goal - self.magnet[4]) * (1. - (-dt / 0.18).exp());

        // The intro starts with the first frame.
        let (reveal, warm, focus) = if self.clock >= INTRO_SECONDS {
            (1., 1., 1.)
        } else {
            (
                smooth(self.clock / INTRO_SECONDS),
                smooth(self.clock / 0.6),
                smooth((self.clock - 0.15) / (INTRO_SECONDS - 0.15)),
            )
        };

        let seed = seed_for(0.35 + self.channel as f32);
        let p = &mut self.content;
        p.set("uGrid", &[COLUMNS as f32, rows as f32]);
        p.set("uTime", &[self.time]);
        p.set("uAmplitude", &[0.22 / 0.28]);
        p.set("uFrequency", &[0.9 / 2.2]);
        p.set("uLevels", &[4.]);
        p.set("uDecay", &[0.65f32.powf(dt * 60.)]);
        p.set("uReveal", &[reveal]);
        p.set("uRise", &[if reveal < 1. { dt / 0.22 } else { 1. }]);
        p.set("uSeed", &seed);
        p.run(Draw::fullscreen(&[&self.cells[1]], &[("uPrevious", &self.cells[0])]));
        self.cells.swap(0, 1);
        let cells = &self.cells[0];

        let (glow_a, glow_b) = (&self.glows[0], &self.glows[1]);
        self.glow_source.set("uSize", &[gw as f32, gh as f32]);
        self.glow_source.run(Draw::fullscreen(&[glow_a], &[("uContent", cells)]));
        self.blur.set("uSize", &[gw as f32, gh as f32]);
        self.blur.set("uSigma", &[(gh as f32 / 48.).max(0.6)]);
        self.blur.set("uDirection", &[1., 0.]);
        self.blur.run(Draw::fullscreen(&[glow_b], &[("uSource", glow_a)]));
        self.blur.set("uDirection", &[0., 1.]);
        self.blur.run(Draw::fullscreen(&[glow_a], &[("uSource", glow_b)]));

        let (mut roll, mut tear, mut noise, mut gain) = (0., 0., 0., 1.);
        if let Some(at) = self.flip_at {
            let t = self.clock - at;
            if !self.flipped && t >= 0.22 {
                self.flipped = true;
                self.channel += 1;
            }
            if t >= FLIP_SECONDS {
                self.flip_at = None;
            } else {
                let p = t / FLIP_SECONDS;
                roll = ease_in_out(p);
                tear = (PI * (t / 0.5).clamp(0., 1.)).sin() * 0.6;
                noise = (PI * (t / 0.55).clamp(0., 1.)).sin() * 0.75;
                gain = 1. - 0.3 * (PI * p).sin();
            }
        }

        let dark = self.dark;
        let color = |a: u32, b: u32| super::hex(if dark { a } else { b });
        let paper = color(0x06120f, 0xeef4ff);
        let ratio = target.width as f32 / input.width;
        let d = &mut self.display;
        d.set("uGrid", &[COLUMNS as f32, rows as f32]);
        d.set("uResolution", &[target.width as f32, target.height as f32]);
        d.set("uPixel", &[ratio]);
        d.set("uTime", &[self.clock]);
        d.set("uColor", &color(0x7fffd2, 0x245fc7));
        d.set("uBackground", &paper);
        d.set("uOpaque", &[1.]);
        d.set("uLight", &[if dark { 0. } else { 1. }]);
        d.set("uLines", &[20.]);
        d.set("uScanline", &[0.42]);
        d.set("uCurve", &[1.1 + 0.42 / 0.16]);
        d.set("uCorners", &[0.24]);
        d.set("uMaskType", &[1.]);
        d.set("uMask", &[0.22]);
        d.set("uBloom", &[0.24]);
        d.set("uBrightness", &[if dark { 0.92 } else { 1.08 }]);
        d.set("uNoise", &[0.18]);
        d.set("uFlicker", &[0.08]);
        d.set("uInterference", &[0.15]);
        d.set("uVignette", &[0.35]);
        d.set("uShift", &[0.3]);
        d.set("uWarm", &[warm]);
        d.set("uFocus", &[focus]);
        d.set("uStatic", &[noise]);
        d.set("uRoll", &[roll]);
        d.set("uTear", &[tear]);
        d.set("uGain", &[gain]);
        d.set("uMagnet", &[self.magnet[0], 1. - self.magnet[1], self.magnet[4] * 0.5 * 2., 0.24]);
        d.set("uPurity", &[1.]);
        d.draw(target, paper, &[("uContent", cells), ("uGlow", glow_a)]);
    }
}
