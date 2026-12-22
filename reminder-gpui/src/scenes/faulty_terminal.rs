//! Port of `react-bits/FaultyTerminal.tsx` with the props of
//! `reminder-faultyterminal.tsx`: a per-cell pass with persistence (two colour
//! attachments, ping-ponged), then the screen pass that draws the glyphs.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene, canvas2d::Rng};
use crate::gfx::{Draw, Gpu, Program, Sampling, Texture};

const INTRO_SECONDS: f32 = 2.;
const MAX_CLICKS: usize = 4;
/// `CLICK_SECONDS.glitch`.
const CLICK_SECONDS: f32 = 0.7;

const SCALE: f32 = 1.05;
const GRID: (f32, f32) = (30., 15.);
const TIME_SCALE: f32 = 0.72;
const PERSISTENCE: f32 = 0.32;
const MOUSE_STRENGTH: f32 = 0.52;
const GLITCH: f32 = 0.18;
const FLICKER: f32 = 0.12;
const CURVATURE: f32 = 0.12;

pub struct FaultyTerminal {
    cell_program: Program,
    screen: Program,
    dark: bool,
    /// `[rings, extra]` for the current and next step.
    targets: Vec<[Texture; 2]>,
    origin: (i32, i32),
    fresh: bool,
    clock: f32,
    time: f32,
    intro: f32,
    hover: f32,
    mouse: [f32; 2],
    pointer: [f32; 2],
    clicks: [f32; MAX_CLICKS * 4],
    next_click: usize,
}

impl FaultyTerminal {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            cell_program: Program::new(gpu, "faultyterminal_cell")?,
            screen: Program::new(gpu, "faultyterminal")?,
            dark,
            targets: Vec::new(),
            origin: (0, 0),
            fresh: true,
            clock: 0.,
            time: Rng::new().next() * 100. * TIME_SCALE,
            intro: 0.,
            hover: 0.,
            mouse: [0.5, 0.5],
            pointer: [0.5, 0.5],
            clicks: [0.; MAX_CLICKS * 4],
            next_click: 0,
        })
    }

    fn layout_cells(&mut self, gpu: &Gpu, columns: f32) {
        let reach = 1. + CURVATURE * 2.;
        let (low, high) = (0.5 - 0.5 * reach, 0.5 + 0.5 * reach);
        let margin = 0.06 * GLITCH.abs().max(1.) * FLICKER.abs().max(1.) + 0.2;
        let span = |grid: f32| {
            let from = ((low * SCALE - margin) * grid).floor() as i32 - 2;
            let to = ((high * SCALE + margin) * grid).floor() as i32 + 2;
            (from, (to - from + 1).clamp(1, 4096) as u32)
        };
        let (x, width) = span(GRID.0 * columns);
        let (y, height) = span(GRID.1);
        let size = self.targets.first().map(|t| (t[0].width, t[0].height));
        if size == Some((width, height)) && self.origin == (x, y) {
            return;
        }
        let nearest = Sampling { nearest: true, ..Default::default() };
        let make = || Texture::color(gpu, width, height, wgpu::TextureFormat::Rgba8Unorm, nearest);
        self.targets = (0..2).map(|_| [make(), make()]).collect();
        self.origin = (x, y);
        self.fresh = true;
    }
}

impl Scene for FaultyTerminal {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        let columns = (width / height / 1.5).min(1.);
        let uv = |(x, y): (f32, f32)| [x / width, 1. - y / height];

        self.clock += dt;
        self.time += dt * TIME_SCALE;
        let inside = input.pointer.is_some();
        if let Some(pointer) = input.pointer {
            self.pointer = uv(pointer);
        }
        let goal = if inside { self.pointer } else { [0.5, 0.5] };
        let follow = 1. - (-dt / if inside { 0.19988 } else { 0.6 }).exp();
        self.mouse[0] += (goal[0] - self.mouse[0]) * follow;
        self.mouse[1] += (goal[1] - self.mouse[1]) * follow;
        self.hover += (if inside { 1. } else { 0. } - self.hover) * (1. - (-dt / 0.35).exp());
        for &press in &input.presses {
            let [x, y] = uv(press);
            let at = self.next_click * 4;
            self.clicks[at..at + 4].copy_from_slice(&[x, y, self.clock, 1.]);
            self.next_click = (self.next_click + 1) % MAX_CLICKS;
        }
        for click in self.clicks.chunks_mut(4) {
            if click[3] > 0. && self.clock - click[2] > CLICK_SECONDS {
                click[3] = 0.;
            }
        }
        self.layout_cells(gpu, columns);

        let grid_mul = [GRID.0 * columns / 15., GRID.1 / 15.];
        let origin = [self.origin.0 as f32, self.origin.1 as f32];
        let c = &mut self.cell_program;
        c.set("iTime", &[self.time]);
        c.set("uGridMul", &grid_mul);
        c.set("uNoiseAmp", &[0.9]);
        c.set("uScale", &[SCALE]);
        c.set("uMouse", &self.mouse);
        c.set("uMouseStrength", &[MOUSE_STRENGTH]);
        c.set("uUseMouse", &[1.]);
        c.set("uPageLoadProgress", &[self.intro]);
        c.set("uUsePageLoadAnimation", &[1.]);
        c.set("uOrigin", &origin);
        c.set("uDecay", &[(-dt / (0.08 + PERSISTENCE * 1.4)).exp()]);
        c.set("uFresh", &[if self.fresh { 1. } else { 0. }]);
        c.set("uHover", &[self.hover]);
        let [source, next] = [&self.targets[0], &self.targets[1]];
        c.run(Draw::fullscreen(
            &[&next[0], &next[1]],
            &[("uPrev0", &source[0]), ("uPrev1", &source[1])],
        ));
        self.targets.swap(0, 1);
        self.fresh = false;

        let cells = &self.targets[0];
        let dark = self.dark;
        let color = |a: u32, b: u32| super::hex(if dark { a } else { b });
        let s = &mut self.screen;
        s.set("iTime", &[self.time]);
        s.set("iResolution", &[target.width as f32, target.height as f32, target.width as f32 / target.height as f32]);
        s.set("uScale", &[SCALE]);
        s.set("uGridMul", &grid_mul);
        s.set("uDigitSize", &[1.15]);
        s.set("uScanlineIntensity", &[0.34]);
        s.set("uGlitchAmount", &[GLITCH]);
        s.set("uFlickerAmount", &[FLICKER]);
        s.set("uChromaticAberration", &[0.0015]);
        s.set("uDither", &[0.22]);
        s.set("uCurvature", &[CURVATURE]);
        s.set("uTint", &color(0x62ff9b, 0x08774a));
        s.set("uBrightness", &[if dark { 0.72 } else { 1.16 }]);
        s.set("uLightMode", &[if dark { 0. } else { 1. }]);
        s.set("uOrigin", &origin);
        s.set("uCellCount", &[cells[0].width as f32, cells[0].height as f32]);
        s.set("uGlyphs", &[2.]);
        s.set("uGlow", &[0.42]);
        s.set("uScramble", &[0.14]);
        s.set("uMouseGlow", &[0.4]);
        s.set("uVignette", &[0.32]);
        s.set("uClicks", &self.clicks);
        s.set("uClickMode", &[1.]);
        s.set("uClickSeconds", &[CLICK_SECONDS]);
        s.set("uClock", &[self.clock]);
        s.draw(target, color(0x06100a, 0xeff8f2), &[("uRings0", &cells[0]), ("uRings1", &cells[1])]);
        self.intro = (self.intro + dt / INTRO_SECONDS).min(1.);
    }
}
