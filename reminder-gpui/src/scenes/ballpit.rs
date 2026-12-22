//! Port of `react-bits/Ballpit.tsx` with the props of `reminder-ballpit.tsx`:
//! a sphere solver (sequential impulses on a uniform grid) drawn as ray-cast
//! impostors, far to near.

use std::{f32::consts::TAU, sync::Arc};

use anyhow::Result;

use super::{Input, Scene, canvas2d::Rng};
use crate::gfx::{Attributes, Depth, Draw, Gpu, Program, Texture};

const FOV: f32 = 50.;
const CAMERA_Z: f32 = 20.;
const MAX_ASPECT: f32 = 1.5;
const MAX_SPEED: f32 = 16.;
const SLOP: f32 = 0.01;

const COUNT: usize = 150;
const MIN_SIZE: f32 = 0.55;
const MAX_SIZE: f32 = 1.05;
const GRAVITY: f32 = 0.32;
const FRICTION: f32 = 0.994;
const WALL_BOUNCE: f32 = 0.94;
const BOUNCE: f32 = 0.88;
const DEPTH: f32 = 2.4;
const DRIFT: f32 = 0.48;

const ATTRIBUTES: &[Attributes] = &[
    Attributes { per_instance: false, fields: &[(0, 2)] },
    Attributes { per_instance: true, fields: &[(1, 4), (2, 4), (3, 4)] },
];

type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn add_scaled(a: &mut Vec3, b: Vec3, k: f32) {
    a[0] += b[0] * k;
    a[1] += b[1] * k;
    a[2] += b[2] * k;
}

struct Ball {
    position: Vec3,
    velocity: Vec3,
    size: f32,
    radius: f32,
    inverse_mass: f32,
    phase: f32,
    /// Neighbour direction sum and weight, for contact shading.
    occlusion: [f32; 4],
    entered: bool,
}

#[derive(Clone, Copy)]
enum Against {
    Ball(usize),
    Cursor,
    Wall,
}

struct Contact {
    ball: usize,
    against: Against,
    normal: Vec3,
    gap: f32,
    rebound: f32,
    impulse: f32,
}

#[derive(Clone, Copy, Default)]
struct View {
    size: (f32, f32),
    tan: f32,
    half: (f32, f32),
    fit: f32,
}

impl View {
    fn new(width: f32, height: f32) -> Self {
        let aspect = width / height;
        let base = (FOV.to_radians() / 2.).tan();
        let tan = if aspect > MAX_ASPECT { base * MAX_ASPECT / aspect } else { base };
        let half = (tan * CAMERA_Z * aspect, tan * CAMERA_Z);
        let fit = (half.0 * half.1 / (base * base * CAMERA_Z * CAMERA_Z * MAX_ASPECT)).sqrt().clamp(0.4, 1.);
        Self { size: (width, height), tan, half, fit }
    }

    /// Where the ray through window point `(x, y)` crosses the plane `z`.
    fn on_plane(&self, (x, y): (f32, f32), z: f32) -> (f32, f32) {
        let (width, height) = self.size;
        let t = CAMERA_Z - z;
        (
            (x / width * 2. - 1.) * self.tan * (width / height) * t,
            (1. - y / height * 2.) * self.tan * t,
        )
    }
}

pub struct Ballpit {
    program: Program,
    corners: wgpu::Buffer,
    instances: wgpu::Buffer,
    depth: Option<Depth>,
    dark: bool,
    view: View,
    balls: Vec<Ball>,
    random: Rng,
    elapsed: f32,
    glide: f32,
    /// Position, radius and velocity of the sphere that follows the pointer.
    cursor: Vec3,
    cursor_radius: f32,
    cursor_velocity: (f32, f32),
    pointer: Option<(f32, f32)>,
    light: Vec3,
    flash: f32,
}

impl Ballpit {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        Ok(Self {
            program: Program::mesh(gpu, "ballpit", ATTRIBUTES, wgpu::PrimitiveTopology::TriangleStrip)?,
            corners: gpu.vertices(&[-1., -1., 1., -1., -1., 1., 1., 1.]),
            instances: gpu.vertices(&[0.; (COUNT + 1) * 12]),
            depth: None,
            dark,
            view: View::default(),
            balls: Vec::new(),
            random: Rng::new(),
            elapsed: 0.,
            glide: 0.,
            cursor: [0.; 3],
            cursor_radius: 0.,
            cursor_velocity: (0., 0.),
            pointer: None,
            light: [0., 5., 6.],
            flash: 0.,
        })
    }

    fn spawn(&mut self) {
        for _ in 0..COUNT {
            let size = self.random.next();
            let radius = (MIN_SIZE + size * (MAX_SIZE - MIN_SIZE)) * self.view.fit;
            let (half_width, half_height) = self.view.half;
            let x = (self.random.next() * 2. - 1.) * (half_width - radius).max(0.01);
            let y = half_height + radius + self.random.next() * half_height * 2.2;
            let z = (self.random.next() * 2. - 1.) * (DEPTH - radius).max(0.);
            self.balls.push(Ball {
                position: [x, y, z],
                velocity: [(self.random.next() - 0.5) * 2., -(4. + self.random.next() * 5.), 0.],
                size,
                radius,
                inverse_mass: 1. / radius.powi(3),
                phase: self.random.next() * TAU,
                occlusion: [0.; 4],
                entered: false,
            });
        }
    }

    fn resize(&mut self, width: f32, height: f32) {
        self.view = View::new(width, height);
        for ball in &mut self.balls {
            ball.radius = (MIN_SIZE + ball.size * (MAX_SIZE - MIN_SIZE)) * self.view.fit;
            ball.inverse_mass = 1. / ball.radius.powi(3);
        }
    }

    fn contacts(&mut self, shade: bool, margin: f32) -> Vec<Contact> {
        let (half_width, half_height) = self.view.half;
        let cell = MAX_SIZE * self.view.fit * if shade { 2.8 } else { 2.3 };
        let origin = [-half_width - cell, -half_height - cell, -DEPTH.max(MAX_SIZE) - cell];
        let cells = [
            ((half_width * 2. + cell * 2.) / cell).ceil() as usize + 1,
            ((half_height * 2. + cell * 2.) / cell).ceil() as usize + 1,
            ((DEPTH.max(MAX_SIZE) * 2. + cell * 2.) / cell).ceil() as usize + 1,
        ];
        let at: Vec<[usize; 3]> = self
            .balls
            .iter()
            .map(|b| [0, 1, 2].map(|a| (((b.position[a] - origin[a]) / cell).max(0.) as usize).min(cells[a] - 1)))
            .collect();
        let mut grid = vec![Vec::new(); cells[0] * cells[1] * cells[2]];
        for (i, c) in at.iter().enumerate() {
            grid[(c[2] * cells[1] + c[1]) * cells[0] + c[0]].push(i);
        }

        let mut found = Vec::new();
        let mut push = |ball, against, normal: Vec3, gap: f32, approach: f32, bounce: f32| {
            let rebound = if approach < -1.5 { -bounce * approach } else { 0. };
            found.push(Contact { ball, against, normal, gap, rebound, impulse: 0. });
        };
        for i in 0..self.balls.len() {
            let range = |a: usize| at[i][a].saturating_sub(1)..=(at[i][a] + 1).min(cells[a] - 1);
            for z in range(2) {
                for y in range(1) {
                    for x in range(0) {
                        for &j in &grid[(z * cells[1] + y) * cells[0] + x] {
                            if j <= i {
                                continue;
                            }
                            let delta = sub(self.balls[j].position, self.balls[i].position);
                            let d2 = dot(delta, delta);
                            let sum = self.balls[i].radius + self.balls[j].radius;
                            let reach = (sum + margin).max(if shade { sum * 1.4 } else { 0. });
                            if d2 >= reach * reach || d2 < 1e-12 {
                                continue;
                            }
                            let d = d2.sqrt();
                            let n = delta.map(|v| v / d);
                            if shade {
                                let w = (1. - (d - sum) / (sum * 0.4)).clamp(0., 1.);
                                for a in 0..3 {
                                    self.balls[i].occlusion[a] += n[a] * w;
                                    self.balls[j].occlusion[a] -= n[a] * w;
                                }
                                self.balls[i].occlusion[3] += w;
                                self.balls[j].occlusion[3] += w;
                            }
                            if d < sum + margin {
                                let approach = dot(sub(self.balls[j].velocity, self.balls[i].velocity), n);
                                push(i, Against::Ball(j), n, d - sum, approach, BOUNCE);
                            }
                        }
                    }
                }
            }

            let ball = &self.balls[i];
            let r = ball.radius;
            let zr = (DEPTH - r).max(0.);
            let [px, py, pz] = ball.position;
            let ceiling = if ball.entered { half_height - r - py } else { f32::MAX };
            for (gap, n) in [
                (px + half_width - r, [1., 0., 0.]),
                (half_width - r - px, [-1., 0., 0.]),
                (py + half_height - r, [0., 1., 0.]),
                (ceiling, [0., -1., 0.]),
                (pz + zr, [0., 0., 1.]),
                (zr - pz, [0., 0., -1.]),
            ] {
                if gap < margin {
                    push(i, Against::Wall, n, gap, dot(ball.velocity, n), WALL_BOUNCE);
                }
            }
            if self.cursor_radius > 0.01 {
                let delta = sub(ball.position, self.cursor);
                let sum = r + self.cursor_radius;
                let d2 = dot(delta, delta);
                if d2 < (sum + margin) * (sum + margin) && d2 > 1e-12 {
                    let d = d2.sqrt();
                    let n = delta.map(|v| v / d);
                    let cursor = [self.cursor_velocity.0, self.cursor_velocity.1, 0.];
                    push(i, Against::Cursor, n, d - sum, dot(sub(ball.velocity, cursor), n), BOUNCE);
                }
            }
        }
        found
    }

    fn step(&mut self, dt: f32, shade: bool) {
        let gravity = GRAVITY * 45.;
        let damping = FRICTION.powf(dt * 60.) * if self.glide > 0. { (-2.2 * dt).exp() } else { 1. };
        let wander = DRIFT * 2.2;
        for ball in &mut self.balls {
            let v = &mut ball.velocity;
            v[1] -= gravity * dt;
            v[0] += (self.elapsed * 0.63 + ball.phase).sin() * wander * dt;
            v[1] += (self.elapsed * 0.47 + ball.phase * 1.7).cos() * wander * dt;
            v[2] += (self.elapsed * 0.41 + ball.phase * 2.3).sin() * wander * dt * 0.5;
            *v = v.map(|c| c * damping);
            let speed = dot(*v, *v).sqrt();
            if speed > MAX_SPEED {
                *v = v.map(|c| c * MAX_SPEED / speed);
            }
            if shade {
                ball.occlusion = [0.; 4];
            }
        }
        let margin = MAX_SIZE * self.view.fit * 0.3;
        let mut contacts = self.contacts(shade, margin);
        let cursor_velocity = [self.cursor_velocity.0, self.cursor_velocity.1, 0.];

        for _ in 0..8 {
            for c in &mut contacts {
                let goal = if c.gap > 0. { -c.gap / dt } else { c.rebound };
                let i = c.ball;
                match c.against {
                    Against::Ball(j) => {
                        let (wi, wj) = (self.balls[i].inverse_mass, self.balls[j].inverse_mass);
                        let w = wi + wj;
                        let vn = dot(sub(self.balls[j].velocity, self.balls[i].velocity), c.normal);
                        let after = (c.impulse + (goal - vn) / w).max(0.);
                        let change = after - c.impulse;
                        c.impulse = after;
                        add_scaled(&mut self.balls[i].velocity, c.normal, -change * wi);
                        add_scaled(&mut self.balls[j].velocity, c.normal, change * wj);
                    }
                    against => {
                        let other = if matches!(against, Against::Cursor) { cursor_velocity } else { [0.; 3] };
                        let vn = dot(sub(self.balls[i].velocity, other), c.normal);
                        let after = (c.impulse + goal - vn).max(0.);
                        let change = after - c.impulse;
                        c.impulse = after;
                        add_scaled(&mut self.balls[i].velocity, c.normal, change);
                    }
                }
            }
        }
        for ball in &mut self.balls {
            let v = ball.velocity;
            add_scaled(&mut ball.position, v, dt);
        }
        for _ in 0..2 {
            for c in &contacts {
                let i = c.ball;
                match c.against {
                    Against::Wall => {}
                    Against::Cursor => {
                        let delta = sub(self.balls[i].position, self.cursor);
                        let d = dot(delta, delta).sqrt();
                        let overlap = self.balls[i].radius + self.cursor_radius - d - SLOP;
                        if overlap > 0. && d >= 1e-6 {
                            add_scaled(&mut self.balls[i].position, delta, overlap * 0.5 / d);
                        }
                    }
                    Against::Ball(j) => {
                        let delta = sub(self.balls[j].position, self.balls[i].position);
                        let d = dot(delta, delta).sqrt();
                        let overlap = self.balls[i].radius + self.balls[j].radius - d - SLOP;
                        if overlap <= 0. || d < 1e-6 {
                            continue;
                        }
                        let (wi, wj) = (self.balls[i].inverse_mass, self.balls[j].inverse_mass);
                        let k = overlap * 0.3 / (d * (wi + wj));
                        add_scaled(&mut self.balls[i].position, delta, -k * wi);
                        add_scaled(&mut self.balls[j].position, delta, k * wj);
                    }
                }
            }
        }
        self.walls();
        if shade {
            for ball in &mut self.balls {
                let gap = ball.position[1] - ball.radius + self.view.half.1;
                let reach = ball.radius * 0.5;
                if gap < reach {
                    let w = 1. - gap.max(0.) / reach;
                    ball.occlusion[1] -= w;
                    ball.occlusion[3] += w;
                }
            }
        }
    }

    fn walls(&mut self) {
        let (hw, hh) = self.view.half;
        let bounce = |v: f32| if v.abs() > 1.5 { -v * WALL_BOUNCE } else { 0. };
        for ball in &mut self.balls {
            let r = ball.radius;
            let [x, y, z] = &mut ball.position;
            let [vx, vy, vz] = &mut ball.velocity;
            if *x < -hw + r {
                *x = -hw + r;
                if *vx < 0. {
                    *vx = bounce(*vx);
                }
            } else if *x > hw - r {
                *x = hw - r;
                if *vx > 0. {
                    *vx = bounce(*vx);
                }
            }
            if *y < -hh + r {
                *y = -hh + r;
                if *vy < 0. {
                    *vy = bounce(*vy);
                }
                *vx *= 0.995;
                *vz *= 0.995;
            } else if ball.entered && *y > hh - r {
                *y = hh - r;
                if *vy > 0. {
                    *vy = bounce(*vy);
                }
            }
            if !ball.entered && *y < hh - r {
                ball.entered = true;
            }
            let zr = (DEPTH - r).max(0.);
            if *z < -zr {
                *z = -zr;
                if *vz < 0. {
                    *vz = bounce(*vz);
                }
            } else if *z > zr {
                *z = zr;
                if *vz > 0. {
                    *vz = bounce(*vz);
                }
            }
        }
    }

    fn burst(&mut self, x: f32, y: f32) {
        let reach = self.view.half.1 * 0.7;
        for ball in &mut self.balls {
            let delta = sub(ball.position, [x, y, 0.]);
            let d = dot(delta, delta).sqrt();
            if d >= reach || d < 1e-4 {
                continue;
            }
            let f = (1. - d / reach).powi(2) * 26. * (1. + 0.6 / (ball.radius + 0.4));
            ball.velocity[0] += delta[0] / d * f;
            ball.velocity[1] += delta[1] / d * f + f * 0.25;
            ball.velocity[2] += delta[2] / d * f * 0.5;
        }
        self.light = [x, y, DEPTH.max(1.) + 1.5];
        self.flash = 1.;
    }
}

impl Scene for Ballpit {
    fn pixel_ratio(&self, _: f32) -> f32 {
        1.
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        if self.view.size != (input.width, input.height) {
            self.resize(input.width, input.height);
        }
        if self.balls.is_empty() {
            self.spawn();
        }
        let dt = dt.min(1. / 20.);
        self.elapsed += dt;
        self.glide = (self.glide - dt).max(0.);

        let aim = input.pointer.map(|p| self.view.on_plane(p, 0.));
        let goal = if aim.is_some() { self.view.fit } else { 0. };
        self.cursor_radius += (goal - self.cursor_radius) * (1. - (-dt / 0.12).exp());
        let before = self.cursor;
        if let Some((x, y)) = aim {
            if self.pointer.is_none() {
                self.cursor = [x, y, 0.];
            }
            let follow = 1. - (-dt / 0.06).exp();
            self.cursor[0] += (x - self.cursor[0]) * follow;
            self.cursor[1] += (y - self.cursor[1]) * follow;
        }
        self.pointer = input.pointer;
        let speed = |a: f32, b: f32| ((a - b) / dt.max(1e-3)).clamp(-MAX_SPEED, MAX_SPEED);
        self.cursor_velocity = (speed(self.cursor[0], before[0]), speed(self.cursor[1], before[1]));
        for &press in &input.presses {
            let (x, y) = self.view.on_plane(press, 0.);
            self.burst(x, y);
        }
        let rest = [0., self.view.half.1 * 0.75, DEPTH + 4.];
        let light = if aim.is_some() {
            self.cursor
        } else if self.flash > 0.05 {
            self.light
        } else {
            rest
        };
        let follow = 1. - (-dt / 0.08).exp();
        let toward = sub(light, self.light);
        add_scaled(&mut self.light, toward, follow);
        self.flash *= (-dt / 0.3).exp();
        if dt > 1e-4 {
            let steps = ((dt * 180.).ceil() as usize).clamp(1, 6);
            let h = dt / steps as f32;
            for k in 0..steps {
                self.step(h, k == steps - 1);
            }
        }

        let dark = self.dark;
        let linear = |a: u32, b: u32| super::hex(if dark { a } else { b }).map(|c| c.powf(2.2));
        let palette = [
            linear(0xff3d9a, 0xc9287b),
            linear(0x39dfff, 0x188bbd),
            linear(0xffd24a, 0xe59b25),
            linear(0x8d72ff, 0x654bcc),
        ];
        // `None` is the cursor sphere.
        let mut order: Vec<(f32, Option<usize>)> =
            self.balls.iter().enumerate().map(|(i, b)| (b.position[2], Some(i))).collect();
        if self.cursor_radius >= 0.01 {
            order.push((self.cursor[2], None));
        }
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut data = Vec::with_capacity(order.len() * 12);
        for &(_, item) in &order {
            match item {
                None => {
                    data.extend(self.cursor);
                    data.push(self.cursor_radius);
                    data.extend(palette[0]);
                    data.extend([1., 0., 0., 0., 0.]);
                }
                Some(i) => {
                    let ball = &self.balls[i];
                    let [x, y, z, w] = ball.occlusion;
                    let length = Some((x * x + y * y + z * z).sqrt()).filter(|l| *l > 0.).unwrap_or(1.);
                    data.extend(ball.position);
                    data.push(ball.radius);
                    data.extend(palette[i % palette.len()]);
                    data.extend([0., x / length, y / length, z / length, (w * 0.55).min(1.)]);
                }
            }
        }
        gpu.write(&self.instances, &data);

        let (width, height) = (target.width, target.height);
        if self.depth.as_ref().is_none_or(|d| (d.width, d.height) != (width, height)) {
            self.depth = Some(Depth::new(gpu, width, height));
        }
        let f = 1. / self.view.tan;
        let (near, far) = (1., 80.);
        let mut projection = [0f32; 16];
        projection[0] = f / (self.view.size.0 / self.view.size.1);
        projection[5] = f;
        projection[10] = (far + near) / (near - far);
        projection[11] = -1.;
        projection[14] = 2. * far * near / (near - far);
        let power = 1.25 * 60. * (1. + self.flash * 3.);
        let light = linear(0xfff0cb, 0xffffff).map(|c| c * power);

        let p = &mut self.program;
        p.set("uProj", &projection);
        p.set("uCameraZ", &[CAMERA_Z]);
        p.set("uPixel", &[2. * self.view.tan / height as f32]);
        p.set("uLight", &light);
        p.set("uLightPos", &[self.light[0], self.light[1], self.light[2] - CAMERA_Z]);
        p.set("uExposure", &[if dark { 1.05 } else { 0.92 }]);
        p.set("uShadow", &[0.5]);
        // The "gloss" material.
        p.set("uSurface", &[0.2, 0., 1., 0.08]);
        p.set("uExtra", &[1., 0.]);
        let [r, g, b] = super::hex(if dark { 0x080a1b } else { 0xf5f6ff });
        p.run(Draw {
            targets: &[target],
            clear: Some([r, g, b, 1.]),
            blend: true,
            textures: &[],
            buffers: &[&self.corners, &self.instances],
            indices: None,
            count: (4, order.len() as u32),
            depth: self.depth.as_ref(),
        });
    }
}
