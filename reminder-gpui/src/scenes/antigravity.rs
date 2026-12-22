//! Port of `react-bits/Antigravity.tsx` with the props of
//! `reminder-antigravity.tsx`: particles sprung towards a ring around the
//! cursor, drawn as instanced capsules coloured from a palette texture.

use std::{f32::consts::TAU, sync::Arc};

use anyhow::Result;

use super::{Input, Scene};
use crate::gfx::{Attributes, Draw, Gpu, Program, Sampling, Texture};

const WORLD_HEIGHT: f32 = 31.5;
const PALETTE_SIZE: usize = 256;
const PIXEL_BUDGET: f32 = 2.4e6;
const COUNT: usize = 1150;
const MAGNET: f32 = 9.;
const RING: f32 = 7.2;
const WAVE_SPEED: f32 = 0.45;
const WAVE_AMPLITUDE: f32 = 1.05;
const PARTICLE: f32 = 0.85;

const ATTRIBUTES: &[Attributes] = &[
    Attributes { per_instance: false, fields: &[(0, 2)] },
    Attributes { per_instance: true, fields: &[(1, 4)] },
    Attributes { per_instance: true, fields: &[(2, 4)] },
];

/// mulberry32, so the layout matches the web version's.
struct Seeded(u32);

impl Seeded {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(s | 1);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61)) ^ t;
        ((t ^ (t >> 14)) as f64 / 4_294_967_296.) as f32
    }
}

struct Particle {
    depth: f32,
    home: (f32, f32),
    band: f32,
    phase: f32,
    agility: f32,
    delay: f32,
    orbit: f32,
    position: (f32, f32),
    velocity: (f32, f32),
}

struct Field {
    size: (f32, f32),
    particles: Vec<Particle>,
    seeds: wgpu::Buffer,
    motion: wgpu::Buffer,
}

impl Field {
    fn new(gpu: &Gpu, width: f32, height: f32) -> Self {
        let mut rand = Seeded(1337);
        let margin = 0.06;
        let (span_x, span_y) = (width * (1. + margin * 2.), height * (1. + margin * 2.));
        let cols = ((COUNT as f32 * span_x / span_y).sqrt().ceil() as usize).max(1);
        let rows = COUNT.div_ceil(cols);
        let mut cells: Vec<usize> = (0..cols * rows).collect();
        for i in (1..cells.len()).rev() {
            let swap = (rand.next() * (i + 1) as f32) as usize;
            cells.swap(i, swap.min(i));
        }
        let mut depths: Vec<f32> = (0..COUNT).map(|_| rand.next() * 2. - 1.).collect();
        depths.sort_by(f32::total_cmp);
        let mut seeds = Vec::with_capacity(COUNT * 4);
        let particles = (0..COUNT)
            .map(|i| {
                let cell = cells[i];
                let x = -width * margin + ((cell % cols) as f32 + 0.5 + (rand.next() - 0.5) * 0.85) / cols as f32 * span_x;
                let y = -height * margin + ((cell / cols) as f32 + 0.5 + (rand.next() - 0.5) * 0.85) / rows as f32 * span_y;
                let band = rand.next() * 2. - 1.;
                let phase = rand.next() * TAU;
                let agility = 0.75 + rand.next() * 0.5;
                let delay = rand.next();
                seeds.extend([depths[i], phase, rand.next(), rand.next()]);
                Particle {
                    depth: depths[i],
                    home: (x, y),
                    band,
                    phase,
                    agility,
                    delay,
                    orbit: 0.,
                    position: (x, y + height * (0.45 + delay * 0.4)),
                    velocity: (0., 0.),
                }
            })
            .collect();
        Self {
            size: (width, height),
            particles,
            seeds: gpu.vertices(&seeds),
            motion: gpu.vertices(&vec![0.; COUNT * 4]),
        }
    }
}

pub struct Antigravity {
    program: Program,
    corners: wgpu::Buffer,
    palette: Texture,
    dark: bool,
    field: Option<Field>,
    time: f32,
    hue: f32,
    charge: f32,
    intro: f32,
    cursor: Option<[f32; 4]>,
    pointer: Option<(f32, f32)>,
    idle: f32,
}

impl Antigravity {
    pub fn new(gpu: &Arc<Gpu>, dark: bool) -> Result<Self> {
        let colors: [u32; 4] = if dark {
            [0xff5c52, 0xffad42, 0xffd166, 0xff6fae]
        } else {
            [0xc93c36, 0xe27b24, 0xc14a6e, 0xa85b16]
        };
        let palette = Texture::data(
            gpu,
            PALETTE_SIZE as u32,
            2,
            wgpu::TextureFormat::Rgba8Unorm,
            Sampling::default(),
        );
        palette.write(gpu, &build_palette(&colors, !dark));
        Ok(Self {
            program: Program::mesh(gpu, "antigravity", ATTRIBUTES, wgpu::PrimitiveTopology::TriangleStrip)?,
            corners: gpu.vertices(&[-1., -1., 1., -1., -1., 1., 1., 1.]),
            palette,
            dark,
            field: None,
            time: 0.,
            hue: 0.,
            charge: 0.,
            intro: 0.,
            cursor: None,
            pointer: None,
            idle: f32::MAX,
                })
    }
}

fn to_oklab(color: u32) -> [f32; 3] {
    let [r, g, b] = super::hex(color).map(|c| {
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_993 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn from_oklab([lightness, a, b]: [f32; 3]) -> [f32; 3] {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
    .map(|c| {
        let srgb = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.max(0.).powf(1. / 2.4) - 0.055 };
        srgb.clamp(0., 1.)
    })
}

/// Row 0 cycles (for the conic mode), row 1 runs end to end.
fn build_palette(colors: &[u32], light: bool) -> Vec<u8> {
    let mut stops: Vec<[f32; 3]> = colors
        .iter()
        .map(|&color| {
            let lab = to_oklab(color);
            let hue = lab[2].atan2(lab[1]).to_degrees();
            let warmth = (1. - (hue - 85.).abs() / 40.).clamp(0., 1.);
            let ceiling = 0.62 + 0.14 * warmth * warmth * (3. - 2. * warmth);
            if light && lab[0] > ceiling {
                let boost = 1. + (lab[0] - ceiling) * 1.6;
                [ceiling, lab[1] * boost, lab[2] * boost]
            } else {
                lab
            }
        })
        .collect();
    let open = stops.clone();
    stops.push(stops[0]);
    let mut data = Vec::with_capacity(PALETTE_SIZE * 8);
    for (index, row) in [stops, open].iter().enumerate() {
        for x in 0..PALETTE_SIZE {
            let t = x as f32 / (PALETTE_SIZE - index) as f32 * (row.len() - 1) as f32;
            let from = (t.floor() as usize).min(row.len() - 2);
            let k = t - from as f32;
            let eased = k * k * (3. - 2. * k);
            let (start, end) = (row[from], row[from + 1]);
            let mix = |a: f32, b: f32| a + (b - a) * eased;
            let chroma = mix(start[1].hypot(start[2]), end[1].hypot(end[2]));
            let (a, b) = (mix(start[1], end[1]), mix(start[2], end[2]));
            let length = a.hypot(b);
            let scale = if length > 1e-4 { chroma / length } else { 0. };
            let color = from_oklab([mix(start[0], end[0]), a * scale, b * scale]);
            data.extend(color.map(|c| (c * 255.).round() as u8));
            data.push(255);
        }
    }
    data
}

impl Scene for Antigravity {
    fn pixel_ratio(&self, window_scale: f32) -> f32 {
        window_scale.min(1.)
    }

    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input) {
        let (width, height) = (input.width, input.height);
        let dt = dt.min(1. / 30.);
        if self.field.as_ref().is_none_or(|f| f.size != (width, height)) {
            self.field = Some(Field::new(gpu, width, height));
        }
        let Some(field) = &mut self.field else {
            return;
        };
        let unit = height / WORLD_HEIGHT;
        let ratio = 1f32.min((PIXEL_BUDGET / (width * height)).sqrt());

        // `[x, y, vx, vy]`
        let cursor = self.cursor.get_or_insert([width / 2., height / 2., 0., 0.]);
        self.time += dt;
        self.hue += dt * 0.07;
        self.intro = (self.intro + dt).min(3.);
        self.idle = if input.pointer == self.pointer { self.idle + dt } else { 0. };
        self.pointer = input.pointer;

        // The web version bursts on release; only presses arrive here.
        for &(x, y) in &input.presses {
            (cursor[0], cursor[1]) = (x, y);
            let reach = MAGNET.max(RING) * unit * 1.8;
            for p in &mut field.particles {
                let (dx, dy) = (p.position.0 - x, p.position.1 - y);
                let distance = dx.hypot(dy) + 1e-3;
                let kick = unit * 110. * 0.6 * (-(distance / reach).powi(2)).exp() * p.agility;
                p.velocity.0 += dx / distance * kick;
                p.velocity.1 += dy / distance * kick;
            }
            self.charge = 0.5;
        }
        self.charge = (self.charge - dt * 4.).max(0.);

        let goal = match input.pointer {
            Some(pointer) if self.idle <= 2. => pointer,
            _ => (
                width / 2. + (self.time * 0.5).sin() * width / 4.,
                height / 2. + self.time.cos() * height / 4.,
            ),
        };
        cursor[2] += ((goal.0 - cursor[0]) * 49. - cursor[2] * 14.) * dt;
        cursor[3] += ((goal.1 - cursor[1]) * 49. - cursor[3] * 14.) * dt;
        cursor[0] += cursor[2] * dt;
        cursor[1] += cursor[3] * dt;

        let ring = RING * unit * (1. - 0.38 * self.charge);
        let magnet = (MAGNET * unit).max(1.);
        let spread = 5. / 10.1 * unit;
        let wave_size = WAVE_AMPLITUDE * unit * 0.5;
        let omega_base = 2.2 + 0.05 * 80.;
        let spin = self.charge * 3.;
        let (center_x, center_y) = (width / 2., height / 2.);
        let edge = magnet * 0.18;
        let mut motion = Vec::with_capacity(COUNT * 4);
        for p in &mut field.particles {
            let parallax = 1. - p.depth * 0.12;
            let cx = center_x + (cursor[0] - center_x) * parallax;
            let cy = center_y + (cursor[1] - center_y) * parallax;
            let hx = p.home.0;
            let hy = p.home.1 + (self.time * 0.7 + p.phase).sin() * unit * 0.12 * WAVE_AMPLITUDE;
            let (dx, dy) = (hx - cx, hy - cy);
            let distance = dx.hypot(dy);
            let capture = 1. - ((distance - (magnet - edge)) / (edge * 2.)).clamp(0., 1.);
            let ease = capture * capture * (3. - 2. * capture);
            let mut turn = p.orbit + spin * ease * dt;
            turn -= turn.sin().atan2(turn.cos()) * (1. - ease) * (dt * 2.5).min(1.);
            p.orbit = turn;
            let (mut tx, mut ty) = (hx, hy);
            if ease > 0. || turn.abs() > 1e-4 {
                let angle = dy.atan2(dx) + turn;
                let wave = wave_size
                    * (0.6 * (angle * 3. - self.time * WAVE_SPEED * 2.).sin()
                        + 0.4 * (p.phase + self.time * WAVE_SPEED * 1.3).sin());
                let radius = distance + (ring + wave + p.band * spread - distance) * ease;
                tx = cx + angle.cos() * radius;
                ty = cy + angle.sin() * radius;
            }
            let omega = if self.intro < p.delay * 0.9 { 0. } else { omega_base * p.agility };
            let steps = ((omega * dt * 2.).ceil() as usize).clamp(1, 4);
            let h = dt / steps as f32;
            for _ in 0..steps {
                p.velocity.0 += ((tx - p.position.0) * omega * omega - p.velocity.0 * 1.64 * omega) * h;
                p.velocity.1 += ((ty - p.position.1) * omega * omega - p.velocity.1 * 1.64 * omega) * h;
                p.position.0 += p.velocity.0 * h;
                p.position.1 += p.velocity.1 * h;
            }
            motion.extend([p.position.0, p.position.1, p.velocity.0, p.velocity.1]);
        }
        gpu.write(&field.motion, &motion);

        let u = &mut self.program;
        u.set("uSize", &[width, height]);
        u.set("uPixel", &[ratio]);
        u.set("uCursor", &[cursor[0], cursor[1]]);
        u.set("uRing", &[ring]);
        u.set("uBand", &[(unit * 6.).max(1.)]);
        u.set("uParticle", &[PARTICLE * unit * 0.6]);
        u.set("uAmbient", &[if self.dark { 0.28 } else { 0.68 }]);
        u.set("uTime", &[self.time]);
        u.set("uPulse", &[3.]);
        u.set("uVariance", &[1.]);
        u.set("uDepth", &[1.]);
        u.set("uShape", &[0.]);
        u.set("uColorMode", &[0.]);
        u.set("uStops", &[4.]);
        u.set("uHue", &[self.hue]);
        u.set("uReveal", &[if self.intro < 3. { (self.intro / 0.6).clamp(0., 1.) } else { 1. }]);
        u.set("uStreak", &[unit * 30.]);
        u.set("uCharge", &[self.charge]);
        u.set("uOpacity", &[1.]);
        let [r, g, b] = super::hex(if self.dark { 0x080a1b } else { 0xf5f6ff });
        u.run(Draw {
            targets: &[target],
            clear: Some([r, g, b, 1.]),
            blend: true,
            textures: &[("uPalette", &self.palette)],
            buffers: &[&self.corners, &field.motion, &field.seeds],
            indices: None,
            count: (4, COUNT as u32),
            depth: None,
        });
    }
}
