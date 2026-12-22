//! Port of `react-bits/DotGrid.tsx` with the props of `reminder-dotgrid.tsx`:
//! a spring lattice pushed by the pointer and by click shockwaves, drawn as one
//! instanced quad per dot.

use std::sync::Arc;

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Attributes, Draw, Gpu, Program, Texture};

const DOT: f32 = 5.;
const GAP: f32 = 19.;
const PROXIMITY: f32 = 145.;
const STRENGTH: f32 = 1.05;
const BOUNCE: f32 = 0.72;
const TENSION: f32 = 0.42;
const RETURN: f32 = 0.8;
const SHOCK_RADIUS: f32 = 310.;
const SHOCK_STRENGTH: f32 = 4.5;
const MAX_SHOCKS: usize = 6;
const TRAVEL: f32 = 650.;

const ATTRIBUTES: &[Attributes] = &[
    Attributes { per_instance: false, fields: &[(0, 2)] },
    Attributes { per_instance: true, fields: &[(1, 4), (2, 2)] },
];

fn smootherstep(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * x * (x * (x * 6. - 15.) + 10.)
}

fn back_out(t: f32) -> f32 {
    let x = t - 1.;
    1. + x * x * (2.9 * x + 1.9)
}

struct Lattice {
    size: (f32, f32),
    cols: usize,
    rows: usize,
    rest: Vec<[f32; 2]>,
    offset: Vec<[f32; 2]>,
    velocity: Vec<[f32; 2]>,
    instances: wgpu::Buffer,
}

impl Lattice {
    fn new(gpu: &Gpu, width: f32, height: f32) -> Self {
        let cell = DOT + GAP;
        let cols = (((width + GAP) / cell) as usize).max(1);
        let rows = (((height + GAP) / cell) as usize).max(1);
        let start_x = (width - (cols as f32 * cell - GAP)) / 2. + DOT / 2.;
        let start_y = (height - (rows as f32 * cell - GAP)) / 2. + DOT / 2.;
        let rest: Vec<[f32; 2]> = (0..cols * rows)
            .map(|i| [start_x + (i % cols) as f32 * cell, start_y + (i / cols) as f32 * cell])
            .collect();
        Self {
            size: (width, height),
            cols,
            rows,
            offset: vec![[0.; 2]; rest.len()],
            velocity: vec![[0.; 2]; rest.len()],
            instances: gpu.vertices(&vec![0.; rest.len() * 6]),
            rest,
        }
    }

    /// Sum of the four neighbours' difference from `values[i]`.
    fn laplacian(&self, values: &[[f32; 2]], i: usize) -> [f32; 2] {
        let (col, row) = (i % self.cols, i / self.cols);
        let mut sum = values[i].map(|v| -4. * v);
        let mut add = |j: usize| {
            sum[0] += values[j][0];
            sum[1] += values[j][1];
        };
        if col > 0 {
            add(i - 1);
        }
        if col < self.cols - 1 {
            add(i + 1);
        }
        if row > 0 {
            add(i - self.cols);
        }
        if row < self.rows - 1 {
            add(i + self.cols);
        }
        sum
    }
}

pub struct DotGrid {
    program: Program,
    corners: wgpu::Buffer,
    dark: bool,
    lattice: Option<Lattice>,
    time: f32,
    pointer: Option<(f32, f32)>,
    velocity: (f32, f32),
    presence: f32,
    /// `(x, y, start time)`.
    shocks: Vec<(f32, f32, f32)>,
}

impl DotGrid {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            program: Program::mesh(gpu, "dotgrid", ATTRIBUTES, wgpu::PrimitiveTopology::TriangleStrip)?,
            corners: gpu.vertices(&[-1., -1., 1., -1., -1., 1., 1., 1.]),
            dark,
            lattice: None,
            time: 0.,
            pointer: None,
            velocity: (0., 0.),
            presence: 0.,
            shocks: Vec::new(),
        })
    }
}

impl Scene for DotGrid {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        self.time += dt;
        let now = self.time;
        if let (Some((x, y)), Some((px, py))) = (input.pointer, self.pointer) {
            if (x, y) != (px, py) {
                let elapsed = dt.max(0.004);
                self.velocity.0 += ((x - px) / elapsed - self.velocity.0) * 0.6;
                self.velocity.1 += ((y - py) / elapsed - self.velocity.1) * 0.6;
            }
        } else {
            self.velocity = (0., 0.);
        }
        self.pointer = input.pointer;
        for &(x, y) in &input.presses {
            self.shocks.push((x, y, now));
            if self.shocks.len() > MAX_SHOCKS {
                self.shocks.remove(0);
            }
        }
        if self.lattice.as_ref().is_none_or(|l| l.size != (width, height)) {
            self.lattice = Some(Lattice::new(gpu, width, height));
        }
        let Some(mut lattice) = self.lattice.take() else {
            return;
        };

        let cell = DOT + GAP;
        let zeta = 1. - 0.85 * BOUNCE;
        let omega = 4. / (zeta * RETURN);
        let (stiffness, damping) = (omega * omega, 2. * zeta * omega);
        let speed = self.velocity.0.hypot(self.velocity.1);
        let drive = if input.pointer.is_some() { 6500. * (speed / 900.).tanh() * STRENGTH } else { 0. };
        let direction = if speed > 0.001 { (self.velocity.0 / speed, self.velocity.1 / speed) } else { (0., 0.) };
        let band = cell * 1.4;
        let coupling = (TENSION * 900. / cell).powi(2);
        let viscosity = coupling.sqrt() * 0.06;
        let limit = (stiffness + 8. * coupling).sqrt() + damping + 8. * viscosity;
        let steps = ((dt / (1f32 / 120.).min(1.2 / limit)).ceil() as usize).clamp(1, 24);
        let h = dt / steps as f32;

        let count = lattice.rest.len();
        let mut force = vec![[0f32; 2]; count];
        // Shockwave displacement and its rate, added on top of the springs.
        let mut wave = vec![[0f32; 4]; count];
        for i in 0..count {
            let [rx, ry] = lattice.rest[i];
            if drive > 0.
                && let Some((px, py)) = input.pointer
            {
                let (ex, ey) = (rx + lattice.offset[i][0] - px, ry + lattice.offset[i][1] - py);
                let distance = ex.hypot(ey);
                if distance < PROXIMITY {
                    let weight = smootherstep(1. - distance / PROXIMITY) * drive;
                    let (nx, ny) = if distance > 0.001 { (ex / distance, ey / distance) } else { (0., 0.) };
                    force[i][0] += weight * (direction.0 + nx * 0.6);
                    force[i][1] += weight * (direction.1 + ny * 0.6);
                }
            }
            for &(sx, sy, start) in &self.shocks {
                let front = (now - start) * TRAVEL;
                let amplitude = smootherstep(1. - front / SHOCK_RADIUS) * SHOCK_STRENGTH * cell * 0.24;
                let (ex, ey) = (rx - sx, ry - sy);
                let distance = ex.hypot(ey);
                let u = (distance - front) / band;
                if amplitude <= 0. || u.abs() >= 3. || distance <= 0.001 {
                    continue;
                }
                let (nx, ny) = (ex / distance, ey / distance);
                let profile = (-u * u).exp();
                let push = amplitude * profile;
                let rate = amplitude * 2. * u * profile / band * TRAVEL;
                wave[i][0] += nx * push;
                wave[i][1] += ny * push;
                wave[i][2] += nx * rate;
                wave[i][3] += ny * rate;
                force[i][0] += nx * push * stiffness * 0.35;
                force[i][1] += ny * push * stiffness * 0.35;
            }
        }

        let mut next = vec![[0f32; 2]; count];
        for _ in 0..steps {
            for (i, out) in next.iter_mut().enumerate() {
                let l = lattice.laplacian(&lattice.offset, i);
                let m = lattice.laplacian(&lattice.velocity, i);
                for a in 0..2 {
                    let acceleration = force[i][a] - stiffness * lattice.offset[i][a] - damping * lattice.velocity[i][a]
                        + coupling * l[a]
                        + viscosity * m[a];
                    out[a] = lattice.velocity[i][a] + acceleration * h;
                }
            }
            for i in 0..count {
                lattice.velocity[i] = next[i];
                lattice.offset[i][0] += next[i][0] * h;
                lattice.offset[i][1] += next[i][1] * h;
            }
        }
        self.shocks.retain(|&(_, _, start)| (now - start) * TRAVEL <= SHOCK_RADIUS + band * 3.);
        let decay = 1. - (-dt / 0.08).exp();
        self.velocity.0 -= self.velocity.0 * decay;
        self.velocity.1 -= self.velocity.1 * decay;
        let goal = if input.pointer.is_some() { 1. } else { 0. };
        self.presence += (goal - self.presence) * (1. - (-dt / 0.2).exp());

        let reach = width.hypot(height) / 2.;
        let front = now * reach * 1.25;
        let mut instances = Vec::with_capacity(count * 6);
        for i in 0..count {
            let [rx, ry] = lattice.rest[i];
            let (offset, velocity, w) = (lattice.offset[i], lattice.velocity[i], wave[i]);
            let (x, y) = (rx + offset[0] + w[0], ry + offset[1] + w[1]);
            let mut energy = ((velocity[0] + w[2]).hypot(velocity[1] + w[3]) / 380. * 0.85
                + (offset[0] + w[0]).hypot(offset[1] + w[1]) / (cell * 2.2) * 0.35)
                .min(1.);
            if self.presence > 0.001
                && let Some((px, py)) = input.pointer
            {
                let distance = (x - px).hypot(y - py);
                if distance < PROXIMITY {
                    energy = energy.max(smootherstep(1. - distance / PROXIMITY) * 0.4 * self.presence);
                }
            }
            let distance = (rx - width / 2.).hypot(ry - height / 2.);
            let appear = ((front - distance) / (cell * 4.)).clamp(0., 1.);
            let mut scale = 1.;
            if appear < 1. {
                scale = back_out(appear).max(0.);
                energy = energy.max((appear * std::f32::consts::PI).sin() * 0.6);
            }
            instances.extend([x, y, velocity[0] + w[2], velocity[1] + w[3], energy, scale]);
        }
        gpu.write(&lattice.instances, &instances);

        let dark = self.dark;
        let color = |a: u32, b: u32| super::hex(if dark { a } else { b });
        let p = &mut self.program;
        p.set("uResolution", &[width, height]);
        p.set("uSize", &[DOT]);
        p.set("uSwell", &[0.84]);
        p.set("uStretch", &[0.6]);
        p.set("uGlow", &[0.85]);
        p.set("uBase", &color(0x51436f, 0xc4c4de));
        p.set("uActive", &color(0x66efff, 0x613ac7));
        p.set("uOpacity", &[1.]);
        p.set("uFade", &[0.]);
        p.set("uShape", &[0.]);
        let [r, g, b] = color(0x080a1b, 0xf5f6ff);
        p.run(Draw {
            targets: &[target],
            clear: Some([r, g, b, 1.]),
            blend: true,
            textures: &[],
            buffers: &[&self.corners, &lattice.instances],
            indices: None,
            count: (4, count as u32),
            depth: None,
        });
        self.lattice = Some(lattice);
    }
}
