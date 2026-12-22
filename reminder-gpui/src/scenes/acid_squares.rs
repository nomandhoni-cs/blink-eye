//! Port of `react-bits/AcidSquares.tsx` with the props of
//! `reminder-acidsquares.tsx`: a height field over a fine grid mesh, lit by two
//! orbiting lights, with click and timed ripples.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Attributes, Depth, Draw, Gpu, Program, Texture};

/// `detail="high"`.
const MESH: u32 = 280;
const AREA: [f32; 4] = [-42., -76., 84., 94.];
const INTRO_SECONDS: f32 = 3.;
const REVEAL_SECONDS: f32 = 2.6;
const REVEAL_REACH: f32 = 19.;
const ORIGIN: [f32; 2] = [0., -3.];
const MAX_RIPPLES: usize = 8;

const SPEED: f32 = 0.55;
const TILT: f32 = 0.7;
const MOUSE_STRENGTH: f32 = 0.72;
const DEPTH: f32 = 10.;
const DISTANCE: f32 = 8.;
const RIPPLE_TRAVEL: f32 = 3. * 0.45 + 1.2;

const ATTRIBUTES: &[Attributes] = &[Attributes { per_instance: false, fields: &[(0, 2)] }];

type Mat4 = [f32; 16];

fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    std::array::from_fn(|i| {
        let (col, row) = (i / 4, i % 4);
        (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum()
    })
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = v.iter().map(|c| c * c).sum::<f32>().sqrt().max(1e-6);
    v.map(|c| c / length)
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct Camera {
    eye: [f32; 3],
    target: [f32; 3],
    view_projection: Mat4,
    /// Right, up and backwards.
    axes: [[f32; 3]; 3],
    aspect: f32,
}

impl Camera {
    fn new(look: (f32, f32), aspect: f32) -> Self {
        let yaw = look.0 * 0.16;
        let pitch = 1.5 - TILT * 1.26 + look.1 * 0.05;
        let target = [ORIGIN[0], 0., ORIGIN[1]];
        let eye = [
            target[0] + yaw.sin() * pitch.cos() * DISTANCE,
            target[1] + pitch.sin() * DISTANCE,
            target[2] + yaw.cos() * pitch.cos() * DISTANCE,
        ];
        let z = normalize([eye[0] - target[0], eye[1] - target[1], eye[2] - target[2]]);
        let x = normalize(cross([0., 1., 0.], z));
        let y = cross(z, x);
        let view = [
            x[0], y[0], z[0], 0., x[1], y[1], z[1], 0., x[2], y[2], z[2], 0., -dot(x, eye), -dot(y, eye), -dot(z, eye), 1.,
        ];
        let f = 1. / (0.8f32 / 2.).tan();
        let (near, far) = (0.1, 400.);
        let mut projection = [0.; 16];
        projection[0] = f / aspect;
        projection[5] = f;
        projection[10] = (far + near) / (near - far);
        projection[11] = -1.;
        projection[14] = 2. * far * near / (near - far);
        Self { eye, target, view_projection: multiply(&projection, &view), axes: [x, y, z], aspect }
    }

    /// Where the ray through normalised device `(x, y)` meets the ground.
    fn ground(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let tan = (0.8f32 / 2.).tan();
        let [right, up, back] = self.axes;
        let ray: [f32; 3] = std::array::from_fn(|a| right[a] * x * tan * self.aspect + up[a] * y * tan - back[a]);
        (ray[1] < -1e-4).then(|| {
            let t = -self.eye[1] / ray[1];
            (self.eye[0] + ray[0] * t, self.eye[2] + ray[2] * t)
        })
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

struct Spring {
    value: (f32, f32),
    velocity: (f32, f32),
}

impl Spring {
    fn step(&mut self, goal: (f32, f32), stiffness: f32, damping: f32, dt: f32) {
        self.velocity.0 += (stiffness * (goal.0 - self.value.0) - damping * self.velocity.0) * dt;
        self.velocity.1 += (stiffness * (goal.1 - self.value.1) - damping * self.velocity.1) * dt;
        self.value.0 += self.velocity.0 * dt;
        self.value.1 += self.velocity.1 * dt;
    }
}

pub struct AcidSquares {
    program: Program,
    points: wgpu::Buffer,
    indices: wgpu::Buffer,
    depth: Option<Depth>,
    dark: bool,
    clock: f32,
    swell: f32,
    lights: f32,
    frame: u32,
    next_ripple: f32,
    /// `[x, z, start, strength]`.
    ripples: Vec<[f32; 4]>,
    hover: Spring,
    presence: f32,
    placed: bool,
    look: Spring,
}

impl AcidSquares {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        let points: Vec<f32> = (0..=MESH)
            .flat_map(|j| (0..=MESH).flat_map(move |i| [i as f32 / MESH as f32, j as f32 / MESH as f32]))
            .collect();
        let indices: Vec<u32> = (0..MESH)
            .flat_map(|j| {
                (0..MESH).flat_map(move |i| {
                    let a = j * (MESH + 1) + i;
                    let (b, c) = (a + 1, a + MESH + 1);
                    [a, c, b, b, c, c + 1]
                })
            })
            .collect();
        Ok(Self {
            program: Program::mesh(gpu, "acidsquares", ATTRIBUTES, wgpu::PrimitiveTopology::TriangleList)?,
            points: gpu.vertices(&points),
            indices: gpu.indices(&indices),
            depth: None,
            dark,
            clock: 0.,
            swell: 0.,
            lights: 0.,
            frame: 0,
            next_ripple: 1.2,
            ripples: Vec::new(),
            hover: Spring { value: (0., 0.), velocity: (0., 0.) },
            presence: 0.,
            placed: false,
            look: Spring { value: (0., 0.), velocity: (0., 0.) },
        })
    }

    fn ripple(&mut self, (x, z): (f32, f32), strength: f32) {
        self.ripples.push([x, z, self.clock, strength]);
        if self.ripples.len() > MAX_RIPPLES {
            self.ripples.remove(0);
        }
    }
}

impl Scene for AcidSquares {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        let aspect = width / height;
        let device = |(x, y): (f32, f32)| (x / width * 2. - 1., 1. - y / height * 2.);

        self.frame += 1;
        self.clock += dt;
        self.swell += dt * SPEED;
        self.lights += dt * SPEED * 0.6;
        if self.clock >= self.next_ripple {
            self.ripple((ORIGIN[0], ORIGIN[1]), 1.);
            self.next_ripple = self.clock + 10. / RIPPLE_TRAVEL;
        }
        let lifetime = 46. / RIPPLE_TRAVEL + 1.;
        let clock = self.clock;
        self.ripples.retain(|r| clock - r[2] < lifetime);

        // The pointer is projected with the camera as it was last frame.
        let previous = Camera::new(self.look.value, aspect);
        let spot = input.pointer.map(device).and_then(|(x, y)| previous.ground(x, y));
        if let Some(spot) = spot {
            if !self.placed {
                self.hover = Spring { value: spot, velocity: (0., 0.) };
                self.placed = true;
            }
            self.hover.step(spot, 90., 19., dt);
        }
        let goal = if spot.is_some() { 1. } else { 0. };
        let rate = if goal > self.presence { 0.35 } else { 0.6 };
        self.presence += (goal - self.presence) * (1. - (-dt / rate).exp());
        if spot.is_none() && self.presence < 0.001 {
            self.placed = false;
        }
        let look = input
            .pointer
            .map_or((0., 0.), |(x, y)| ((x / width - 0.5) * 0.5, (0.5 - y / height) * 0.5));
        self.look.step(look, 30., 11., dt);
        let camera = Camera::new(self.look.value, aspect);
        for &press in &input.presses {
            let (x, y) = device(press);
            if let Some(spot) = camera.ground(x, y) {
                self.ripple(spot, 1.15);
            }
        }

        let age = self.clock;
        let revealing = age < INTRO_SECONDS;
        let glide = {
            let t = (age / REVEAL_SECONDS).clamp(0., 1.);
            t * t * t * (t * (t * 6. - 15.) + 10.)
        };
        let reveal_radius = glide * REVEAL_REACH;
        let settle = 1. - (1. - (age / INTRO_SECONDS).clamp(0., 1.)).powi(3);
        let mut ripples = [0f32; MAX_RIPPLES * 4];
        for (slot, ripple) in ripples.chunks_mut(4).zip(&self.ripples) {
            slot.copy_from_slice(ripple);
        }

        let dark = self.dark;
        let color = |a: u32, b: u32| super::hex(if dark { a } else { b });
        let reach = DISTANCE / 8.;
        let level = 0.35 + 0.65 * settle;
        let orbit = self.lights;
        // `lighting="split"`.
        let light_a = [
            camera.target[0] + (7. + (orbit * 0.7).sin() * 4.) * reach,
            4.2 * reach * level + 0.6,
            camera.target[2] + (-4. + (orbit * 0.5).cos() * 4.) * reach,
        ];
        let light_b = [
            camera.target[0] + (-8. + (orbit * 0.6).cos() * 4.) * reach,
            3.6 * reach * level + 0.6,
            camera.target[2] + (3. + (orbit * 0.45).sin() * 4.) * reach,
        ];
        let far = (DEPTH * 3.2 * reach).min(AREA[3] * 0.62);
        let (out_width, out_height) = (target.width, target.height);

        let p = &mut self.program;
        p.set("uRipples", &ripples);
        p.set("uWave", &[0.55, RIPPLE_TRAVEL, 1.6, 46.]);
        p.set("uSquare", &[1.]);
        p.set("uClock", &[self.clock]);
        p.set("uSwell", &[1.3 * 1.1 * (0.25 + 0.75 * settle), 1.9, 0., self.swell]);
        p.set(
            "uHover",
            &[self.hover.value.0, self.hover.value.1, 3., 0.7 * self.presence * MOUSE_STRENGTH],
        );
        let ring = if revealing { 0.9 * (1. - smoothstep(0.55, 1., age / INTRO_SECONDS)) } else { 0. };
        p.set("uIntro", &[ORIGIN[0], ORIGIN[1], reveal_radius, ring]);
        p.set("uViewProj", &camera.view_projection);
        p.set("uArea", &[AREA[0] + ORIGIN[0], AREA[1] + ORIGIN[1], AREA[2], AREA[3]]);
        p.set("uEye", &camera.eye);
        p.set("uColor", &color(0x120f17, 0xf5f3ff));
        p.set("uAccent", &color(0xff4fb8, 0xd42d9b));
        p.set("uSecond", &color(0x3b6bff, 0x3359c8));
        p.set("uLightA", &light_a);
        p.set("uLightB", &light_b);
        p.set("uTile", &[1.2 * 1.05]);
        p.set("uAngle", &[35f32.to_radians()]);
        p.set("uGap", &[0.12]);
        p.set("uRound", &[0.28]);
        p.set("uSoftness", &[0.5]);
        p.set("uBulge", &[0.34]);
        p.set("uGloss", &[0.72]);
        p.set("uRange", &[far * 0.5, far]);
        p.set("uBrightness", &[1.15]);
        p.set("uGrain", &[0.12]);
        p.set("uGrainScale", &[(out_height as f32 / height).max(1.)]);
        p.set("uLightMode", &[if dark { 0. } else { 1. }]);
        p.set("uOpacity", &[1.]);
        p.set("uReveal", &[ORIGIN[0], ORIGIN[1], reveal_radius, if revealing { 0. } else { 1. }]);
        p.set("uView", &[out_width as f32, out_height as f32]);
        p.set("uFade", &[0.]);
        p.set("uFrame", &[(self.frame % 977) as f32]);

        if self.depth.as_ref().is_none_or(|d| (d.width, d.height) != (out_width, out_height)) {
            self.depth = Some(Depth::new(gpu, out_width, out_height));
        }
        let [r, g, b] = color(0x080a1b, 0xf5f6ff);
        p.run(Draw {
            targets: &[target],
            clear: Some([r, g, b, 1.]),
            // Gaps are transparent; the grid is drawn far to near.
            blend: true,
            textures: &[],
            buffers: &[&self.points],
            indices: Some(&self.indices),
            count: (MESH * MESH * 6, 1),
            depth: self.depth.as_ref(),
        });
    }
}
