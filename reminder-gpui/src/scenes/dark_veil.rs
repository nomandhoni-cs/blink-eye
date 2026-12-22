//! Port of `react-bits/DarkVeil.tsx` with the props of `reminder-darkveil.tsx`:
//! a low-resolution field, mipmapped, then composited with glow and grain.

use std::{f32::consts::PI, sync::Arc};

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Draw, Gpu, Program, Sampling, Texture};

const INTRO_SECONDS: f32 = 1.8;
const MAX_FIELD_PIXELS: f32 = 900_000.;

const SPEED: f32 = 0.42;
const QUALITY: f32 = 0.55;
const VARIATION: f32 = 0.3;
const MOUSE_STRENGTH: f32 = 0.65;

#[derive(Default)]
struct State {
    clock: f32,
    intro: f32,
    touch: f32,
    at: (f32, f32),
    pointer: (f32, f32),
    drag: (f32, f32),
    light: (f32, f32),
}

pub struct DarkVeil {
    field_program: Program,
    composite: Program,
    background: [f32; 3],
    dark: bool,
    field: Option<Texture>,
    state: State,
}

impl DarkVeil {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            field_program: Program::new(gpu, "darkveil_field")?,
            composite: Program::new(gpu, "darkveil_composite")?,
            background: super::hex(if dark { 0x080918 } else { 0xeef2ff }),
            dark,
            field: None,
            state: State { light: (0.5, 0.15), ..Default::default() },
        })
    }
}

fn variation_offsets(n: f32) -> [f32; 3] {
    [1., 2., 3.].map(|k: f64| {
        let v = (n as f64 * 12.9898 + k * 78.233).sin() * 43758.5453;
        (v - v.floor() - 0.5) as f32
    })
}

impl Scene for DarkVeil {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        let mut scale = QUALITY;
        if width * height * scale * scale > MAX_FIELD_PIXELS {
            scale = (MAX_FIELD_PIXELS / (width * height)).sqrt();
        }
        let (fw, fh) = ((width * scale).round().max(1.) as u32, (height * scale).round().max(1.) as u32);
        if self.field.as_ref().is_none_or(|f| (f.width, f.height) != (fw, fh)) {
            let mipmapped = Sampling { mipmaps: true, ..Default::default() };
            self.field = Some(Texture::color(gpu, fw, fh, wgpu::TextureFormat::Rgba8Unorm, mipmapped));
        }
        let Some(field) = &self.field else {
            return;
        };

        let s = &mut self.state;
        s.clock += dt * SPEED;
        s.intro = (s.intro + dt / INTRO_SECONDS).min(1.);
        let engaged = input.pointer.is_some();
        if let Some(p) = input.pointer {
            s.pointer = p;
            if s.touch < 0.01 {
                s.at = p;
            }
        }
        let follow = 1. - (-dt * 9.).exp();
        let previous = s.at;
        s.at.0 += (s.pointer.0 - s.at.0) * follow;
        s.at.1 += (s.pointer.1 - s.at.1) * follow;
        let velocity = ((s.at.0 - previous.0) / dt.max(0.001), (s.at.1 - previous.1) / dt.max(0.001));
        let drag = 1. - (-dt * 5.).exp();
        s.drag.0 += ((velocity.0 * 0.12).clamp(-120., 120.) - s.drag.0) * drag;
        s.drag.1 += ((-velocity.1 * 0.12).clamp(-120., 120.) - s.drag.1) * drag;
        let goal = if engaged { 1. } else { 0. };
        s.touch += (goal - s.touch) * (1. - (-dt * if engaged { 3. } else { 1.6 }).exp());
        let light_goal = if engaged { (s.pointer.0 / width, s.pointer.1 / height) } else { (0.5, 0.15) };
        let light_follow = 1. - (-dt * 4.).exp();
        s.light.0 += (light_goal.0 - s.light.0) * light_follow;
        s.light.1 += (light_goal.1 - s.light.1) * light_follow;

        let i = s.intro;
        let presence = i * i * i * (i * (i * 6. - 15.) + 10.);
        let angle = -12. * PI / 180.;
        let [sx, sy, sz] = variation_offsets(VARIATION);
        let f = &mut self.field_program;
        f.set("uView", &[width, height]);
        f.set("uScale", &[width / fw as f32, height / fh as f32]);
        f.set("uZoom", &[1.15]);
        f.set("uTurn", &[angle.cos(), angle.sin()]);
        f.set("uTime", &[s.clock]);
        f.set("uFlow", &[1.1]);
        f.set("uWarp", &[0.18]);
        f.set("uSeed", &[0.394_833_3 + sx, 0.36 + sy, 0.14 + sz]);
        f.set("uPointer", &[s.at.0, s.at.1, s.touch * MOUSE_STRENGTH * 0.9, 0.42]);
        f.set("uDrag", &[s.drag.0 * 2. / height, s.drag.1 * 2. / height]);
        f.set("uUnfold", &[(1. - presence) * 0.45]);
        f.set("uDither", &[1. / 255.]);
        f.run(Draw::fullscreen(&[field], &[]));
        gpu.generate_mipmaps(field);

        let tint = super::hex(if self.dark { 0x8a42ff } else { 0x4d78ef }).map(|v| v.powf(2.2));
        let tone = 0.2126 * tint[0] + 0.7152 * tint[1] + 0.0722 * tint[2];
        let depth = (0.2 / tone.max(0.001)).min(1.);
        let ink = tint.map(|v| (v * depth).min(1.).powf(1. / 2.2));
        let brightness = if self.dark { 1.05 } else { 1.25 };
        let c = &mut self.composite;
        c.set("uResolution", &[target.width as f32, target.height as f32]);
        c.set("uTexel", &[1. / fw as f32, 1. / fh as f32]);
        c.set("uColor", &tint);
        c.set("uInk", &ink);
        c.set("uGain", &[1.15 * brightness]);
        c.set("uSheen", &[0.5 * 0.48]);
        c.set("uGlow", &[0.72]);
        c.set("uPresence", &[presence]);
        c.set("uGrain", &[0.035]);
        c.set("uFade", &[0.12]);
        c.set("uOpacity", &[1.]);
        c.set("uTime", &[s.clock % 1000.]);
        c.set("uLightMode", &[if self.dark { 0. } else { 1. }]);
        c.set("uLight", &[s.light.0 * width / height, 1. - s.light.1, s.touch * MOUSE_STRENGTH, 0.]);
        c.draw(target, self.background, &[("uField", field)]);
    }
}
