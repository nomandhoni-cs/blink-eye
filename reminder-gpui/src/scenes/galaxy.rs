//! Port of `react-bits/Galaxy.tsx` with the props of `reminder-galaxy.tsx`.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene, hex};
use crate::gfx::{Gpu, Program, Texture};

const INTRO_SECONDS: f32 = 1.8;
const MAX_COLORS: usize = 8;

const STAR_SPEED: f32 = 0.52;
const SPEED: f32 = 0.8;
const GLOW: f32 = 0.38;
const STAR_SIZE: f32 = 1.15;

pub struct Galaxy {
    /// Indexed by `repel as usize * 2 + warp as usize`.
    programs: [Program; 4],
    dark: bool,
    time: f32,
    gloss: f32,
    depth: f32,
    angle: f32,
    mouse: [f32; 2],
    active: f32,
    boost: f32,
    reveal: f32,
    pointer: [f32; 2],
}

impl Galaxy {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            programs: [
                Program::new(gpu, "galaxy")?,
                Program::new(gpu, "galaxy_warp")?,
                Program::new(gpu, "galaxy_repel")?,
                Program::new(gpu, "galaxy_repel_warp")?,
            ],
            dark,
            time: 0.,
            gloss: 0.,
            depth: 0.,
            angle: 0.,
            mouse: [0.5, 0.5],
            active: 0.,
            boost: 0.,
            reveal: 0.,
            pointer: [0.5, 0.5],
        })
    }
}

impl Scene for Galaxy {
    fn pixel_ratio(&self, _window_scale: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let _ = gpu;
        let engaged = input.pointer.is_some();
        if let Some((x, y)) = input.pointer {
            self.pointer = [x / input.width, 1. - y / input.height];
        }
        if !input.presses.is_empty() {
            self.boost = (self.boost + input.presses.len() as f32).min(1.6);
        }

        if self.reveal < 1. {
            self.reveal = (self.reveal + dt / INTRO_SECONDS).min(1.);
            self.boost = self.boost.max((1. - self.reveal).powi(2) * 1.4);
        }
        let flight = STAR_SPEED / 10.;
        self.time += dt;
        self.gloss += dt * flight;
        self.depth += dt * flight * SPEED * (1. + self.boost * 14.);
        self.angle += dt * 0.12;
        self.boost *= (-dt * 1.3).exp();
        if self.boost < 0.001 {
            self.boost = 0.;
        }
        let follow = 1. - (-dt / 0.325).exp();
        if engaged {
            self.mouse[0] += (self.pointer[0] - self.mouse[0]) * follow;
            self.mouse[1] += (self.pointer[1] - self.mouse[1]) * follow;
        }
        let goal = if engaged { 1. } else { 0. };
        self.active += (goal - self.active) * follow;
        if (goal - self.active).abs() < 0.001 {
            self.active = goal;
        }

        let dark = self.dark;
        let palette: [u32; 3] = if dark {
            [0x82efff, 0xc696ff, 0xfff0a0]
        } else {
            [0x2268b8, 0x7140c5, 0xcd7a38]
        };
        let mut colors = [0f32; MAX_COLORS * 3];
        for (i, color) in palette.iter().enumerate() {
            colors[i * 3..i * 3 + 3].copy_from_slice(&hex(*color));
        }
        let mode = if dark { 0. } else { 2. };
        let background = hex(if dark { 0x050818 } else { 0xf0f3ff });
        let repel = self.active > 0.;
        let warp = self.boost > 0.;
        let program = &mut self.programs[usize::from(repel) * 2 + usize::from(warp)];
        let (width, height) = (target.width as f32, target.height as f32);
        let stretch = 1. + self.boost * 5.;
        let fade = (self.reveal / 0.35).min(1.);

        program.set("uTime", &[self.time]);
        program.set("uResolution", &[width, height]);
        program.set("uFocal", &[0.5, 0.5]);
        program.set("uRotation", &[1., 0.]);
        program.set("uGloss", &[self.gloss]);
        program.set("uDepth", &[self.depth]);
        program.set("uDensity", &[1.08]);
        program.set("uHueShift", &[if dark { 185. } else { 225. }]);
        program.set("uSpeed", &[SPEED]);
        program.set("uMouse", &self.mouse);
        program.set("uStarGlow", &[0.05 * GLOW * STAR_SIZE / stretch.powf(0.6)]);
        program.set("uFlareGain", &[GLOW * 0.85]);
        program.set("uSquash", &[1. - 1. / (stretch * stretch)]);
        program.set("uSaturation", &[if dark { 0.65 } else { 0.85 }]);
        program.set("uMouseRepulsion", &[1.]);
        program.set("uTwinkleIntensity", &[0.45]);
        program.set("uRotationAngle", &[self.angle]);
        program.set("uRepulsionStrength", &[2.4]);
        program.set("uMouseActiveFactor", &[self.active]);
        program.set("uAutoCenterRepulsion", &[0.]);
        program.set("uLayers", &[4.]);
        program.set("uColors", &colors);
        program.set("uColorCount", &[palette.len() as f32]);
        program.set("uWarp", &[self.boost]);
        program.set("uReveal", &[fade * fade * (3. - 2. * fade)]);
        program.set("uMode", &[mode]);
        program.set("uBackground", &background);
        program.set("uOpacity", &[1.]);
        program.draw(target, background, &[]);
    }
}
