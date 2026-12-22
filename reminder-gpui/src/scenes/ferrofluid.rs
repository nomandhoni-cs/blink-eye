//! Port of `react-bits/Ferrofluid.tsx` with the props of
//! `reminder-ferrofluid.tsx`: a height-field simulation, a coarse bounds pass
//! and the ray-marched render.

use std::{f32::consts::PI, sync::Arc};

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Draw, Gpu, Program, Sampling, Texture};

const CELL: f32 = 1. / 3.;
const BOUND_CELL: f32 = 1.;
const INTRO_SECONDS: f32 = 2.4;
const FOV: f32 = 38. * PI / 180.;

const SPEED: f32 = 0.48;
const SCALE: f32 = 1.5;
const SPIKE_HEIGHT: f32 = 0.82;
const SHARPNESS: f32 = 2.6;
const TURBULENCE: f32 = 1.05;
const FLUIDITY: f32 = 0.58;
const TILT: f32 = 48.;
const MOUSE_STRENGTH: f32 = 0.7;
const MOUSE_RADIUS: f32 = 0.25;
const DAMPENING: f32 = 0.15;

struct Camera {
    y: f32,
    z: f32,
    forward: [f32; 3],
    upward: [f32; 3],
    far: f32,
    distance: f32,
}

impl Camera {
    fn new() -> Self {
        let pitch = (90. - TILT) * PI / 180.;
        let distance = world_height() / (2. * (FOV / 2.).tan());
        Self {
            y: -distance * pitch.cos(),
            z: distance * pitch.sin(),
            forward: [0., pitch.cos(), -pitch.sin()],
            upward: [0., pitch.sin(), pitch.cos()],
            far: distance * 2.5,
            distance,
        }
    }

    /// Where the view ray through normalised device `(x, y)` meets the pool.
    fn ground_at(&self, x: f32, y: f32, aspect: f32) -> (f32, f32) {
        let tan = (FOV / 2.).tan();
        let (sx, sy) = (x * aspect * tan, y * tan);
        let [fx, fy, fz] = self.forward;
        let d = [fx + sx, fy + sy * self.upward[1], fz + sy * self.upward[2]];
        let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let d = d.map(|v| v / length);
        let t = if d[2] < -0.004 { (-self.z / d[2]).min(self.far) } else { self.far };
        (d[0] * t, self.y + d[1] * t)
    }
}

fn world_height() -> f32 {
    22. / SCALE
}

struct Grid {
    states: [Texture; 2],
    bound: Texture,
    origin: (f32, f32),
    reach: f32,
    aspect: f32,
}

pub struct Ferrofluid {
    sim: Program,
    bounds: Program,
    render: Program,
    dark: bool,
    grid: Option<Grid>,
    wander: f32,
    presence: f32,
    cursor: (f32, f32),
    strength: f32,
    pulse: (f32, f32, f32),
}

impl Ferrofluid {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            sim: Program::new(gpu, "ferrofluid_sim")?,
            bounds: Program::new(gpu, "ferrofluid_bound")?,
            render: Program::new(gpu, "ferrofluid")?,
            dark,
            grid: None,
            wander: 0.,
            presence: 0.,
            cursor: (0., 0.),
            strength: 0.,
            pulse: (0., 0., 10.),
        })
    }
}

fn layout(gpu: &Gpu, camera: &Camera, aspect: f32) -> Grid {
    let corners = [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.), (0., 1.)].map(|(x, y)| camera.ground_at(x, y, aspect));
    let fold = |start: f32, pick: fn(f32, f32) -> f32, axis: fn(&(f32, f32)) -> f32| corners.iter().map(axis).fold(start, pick);
    let (min_x, max_x) = (fold(f32::MAX, f32::min, |c| c.0) - 3., fold(f32::MIN, f32::max, |c| c.0) + 3.);
    let (min_y, max_y) = (fold(f32::MAX, f32::min, |c| c.1) - 3., fold(f32::MIN, f32::max, |c| c.1) + 3.);
    let reach = corners.iter().map(|c| c.0.hypot(c.1)).fold(0., f32::max) + 4.;
    let width = ((max_x - min_x) / CELL).ceil() as u32 + 2;
    let height = ((max_y - min_y) / CELL).ceil() as u32 + 2;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let state = || Texture::color(gpu, width, height, format, Sampling::default());
    let bound = Texture::color(
        gpu,
        (width as f32 * CELL / BOUND_CELL).ceil() as u32,
        (height as f32 * CELL / BOUND_CELL).ceil() as u32,
        format,
        Sampling { nearest: true, ..Default::default() },
    );
    Grid { states: [state(), state()], bound, origin: (min_x, min_y), reach, aspect }
}

impl Scene for Ferrofluid {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let aspect = input.width / input.height;
        let camera = Camera::new();
        if self.grid.as_ref().is_none_or(|g| g.aspect != aspect) {
            self.grid = Some(layout(gpu, &camera, aspect));
        }
        let to_world = |(x, y): (f32, f32)| {
            camera.ground_at(x / input.width * 2. - 1., 1. - y / input.height * 2., aspect)
        };

        self.wander += dt * SPEED;
        self.presence = (self.presence + dt / INTRO_SECONDS).min(1.);
        self.pulse.2 += dt;
        let pointer = input.pointer.map(to_world);
        if let Some(p) = pointer {
            if self.strength < 0.05 {
                self.cursor = p;
            }
            let follow = 1. - (-dt / DAMPENING).exp();
            self.cursor.0 += (p.0 - self.cursor.0) * follow;
            self.cursor.1 += (p.1 - self.cursor.1) * follow;
        }
        let goal = if pointer.is_some() { MOUSE_STRENGTH * 1.4 } else { 0. };
        self.strength += (goal - self.strength) * (1. - (-dt / 0.35).exp());
        if let Some(&press) = input.presses.last() {
            let (x, y) = to_world(press);
            self.pulse = (x, y, 0.);
        }

        let Some(grid) = &mut self.grid else {
            return;
        };
        let radius = MOUSE_RADIUS * world_height();
        let full_height = 1.2 * SPIKE_HEIGHT;
        let reveal = self.presence * self.presence * (3. - 2. * self.presence);
        let origin = [grid.origin.0, grid.origin.1];
        let (gw, gh) = (grid.states[0].width as f32, grid.states[0].height as f32);
        let cursor = [self.cursor.0, self.cursor.1, self.strength, radius];
        let pulse = [self.pulse.0, self.pulse.1, self.pulse.2, if self.pulse.2 < 4. { 1.1 } else { 0. }];

        let p = &mut self.sim;
        p.set("uGridOrigin", &origin);
        p.set("uCell", &[CELL]);
        p.set("uDt", &[dt.max(0.001)]);
        p.set("uTime", &[self.wander]);
        p.set("uFlow", &[0., -1.]);
        p.set("uTurbulence", &[TURBULENCE]);
        p.set("uMagnetism", &[1.1]);
        p.set("uFieldScale", &[5.5]);
        p.set("uSeed", &[0., 0.]);
        p.set("uCursor", &cursor);
        p.set("uPulse", &pulse);
        p.set("uPulseSpeed", &[world_height() * 0.45]);
        p.set("uPulseWidth", &[1.4]);
        p.set("uIntro", &[0., 0., reveal * (grid.reach + 3.)]);
        p.set("uSpikeHeight", &[full_height]);
        p.set("uMound", &[0.6]);
        p.set("uStiffness", &[150.]);
        p.set("uDamping", &[22. - FLUIDITY * 15.]);
        // 8-bit state textures, so the height settles immediately.
        p.set("uSettle", &[1.]);
        p.run(Draw::fullscreen(&[&grid.states[1]], &[("uState", &grid.states[0])]));
        grid.states.swap(0, 1);

        let b = &mut self.bounds;
        b.set("uGridOrigin", &origin);
        b.set("uCell", &[CELL]);
        b.set("uStateSize", &[gw, gh]);
        b.set("uBoundCell", &[BOUND_CELL]);
        b.run(Draw::fullscreen(&[&grid.bound], &[("uState", &grid.states[0])]));

        let edge = ((SHARPNESS - 1.) / 4.).clamp(0., 1.);
        let round = 1. - edge * 0.7;
        let dark = self.dark;
        let color = |a: u32, b: u32| super::hex(if dark { a } else { b });
        let tan = (FOV / 2.).tan();
        let r = &mut self.render;
        r.set("uGridOrigin", &origin);
        r.set("uGridSpan", &[gw * CELL, gh * CELL]);
        r.set("uBoundSpan", &[grid.bound.width as f32 * BOUND_CELL, grid.bound.height as f32 * BOUND_CELL]);
        r.set("uCellSize", &[CELL]);
        r.set("uResolution", &[target.width as f32, target.height as f32]);
        r.set("uCamera", &[0., camera.y, camera.z]);
        r.set("uForward", &camera.forward);
        r.set("uUpward", &camera.upward);
        r.set("uTanHalf", &[tan]);
        r.set("uPixelAngle", &[2. * tan / target.height as f32]);
        r.set("uFar", &[camera.far]);
        r.set("uFogStart", &[camera.distance * 0.95]);
        r.set("uTop", &[full_height * 1.6 + 0.6 * 3. + 0.1]);
        r.set("uBottom", &[-0.05]);
        r.set("uTime", &[self.wander * 2.]);
        r.set("uCursor", &cursor);
        r.set("uMound", &[0.6]);
        r.set("uRound", &[round]);
        r.set("uSpan", &[(1. + round * round).sqrt() - round]);
        r.set("uExponent", &[1.05 + edge * 1.2]);
        r.set("uWarp", &[0.06 * TURBULENCE]);
        r.set("uKey", &color(0xff4bb7, 0xb82583));
        r.set("uStrip", &color(0x45caff, 0x277bbb));
        r.set("uFill", &color(0x8e57ff, 0x7045c5));
        r.set("uExposure", &[3. * if dark { 1.08 } else { 0.9 }]);
        r.set("uLight", &[if dark { 0. } else { 1. }]);
        r.set("uOpaque", &[1.]);
        r.set("uBase", &color(0x080a16, 0xf6f6ff));
        r.set("uOpacity", &[1.]);
        r.draw(target, color(0x080a16, 0xf6f6ff), &[("uField", &grid.states[0]), ("uBound", &grid.bound)]);
    }
}
