//! What the `<canvas>`, SVG and CSS backgrounds need: a batch of soft-edged
//! dots and lines, and full-screen WGSL fragment shaders. Coordinates are
//! logical pixels from the top-left, like a browser.

use std::sync::Arc;

use crate::gfx::{FORMAT, Gpu, Texture};

pub type Color = [f32; 4];

pub fn rgba(hex: u32, alpha: f32) -> Color {
    let [r, g, b] = super::hex(hex);
    [r, g, b, alpha]
}

/// `Math.random()`.
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        Self(seed | 1)
    }

    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, from: f32, to: f32) -> f32 {
        from + self.next() * (to - from)
    }
}

const SHAPES: &str = r#"
struct Uniforms { size: vec2f }
@group(0) @binding(0) var<uniform> u: Uniforms;

struct Out {
    @builtin(position) position: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) ends: vec4f,
    @location(2) @interpolate(flat) shape: vec3f,
    @location(3) @interpolate(flat) from_color: vec4f,
    @location(4) @interpolate(flat) to_color: vec4f,
}

@vertex
fn vs(
    @builtin(vertex_index) vertex: u32,
    @location(0) ends: vec4f,
    @location(1) shape: vec3f,
    @location(2) from_color: vec4f,
    @location(3) to_color: vec4f,
) -> Out {
    let corner = vec2f(f32(vertex & 1u), f32(vertex >> 1u)) * 2.0 - 1.0;
    let delta = ends.zw - ends.xy;
    let len = length(delta);
    var along = vec2f(1.0, 0.0);
    if len > 0.0 { along = delta / len; }
    let across = vec2f(-along.y, along.x);
    let pad = shape.x + shape.y * 3.0 + 1.0;
    let p = (ends.xy + ends.zw) * 0.5
        + along * corner.x * (len * 0.5 + pad)
        + across * corner.y * pad;
    var out: Out;
    // Targets hold row 0 at the bottom (see `gfx`).
    out.position = vec4f(p / u.size * 2.0 - 1.0, 0.0, 1.0);
    out.p = p;
    out.ends = ends;
    out.shape = shape;
    out.from_color = from_color;
    out.to_color = to_color;
    return out;
}

@fragment
fn fs(in: Out) -> @location(0) vec4f {
    let delta = in.ends.zw - in.ends.xy;
    let len2 = dot(delta, delta);
    var t = 0.0;
    if len2 > 0.0 { t = dot(in.p - in.ends.xy, delta) / len2; }
    let radius = in.shape.x;
    let soft = in.shape.y;
    var d: f32;
    if in.shape.z > 0.5 {
        // Butt caps: hard ends, so joined segments do not blend twice.
        if t < 0.0 || t >= 1.0 { discard; }
        d = abs(dot(in.p - in.ends.xy, normalize(vec2f(-delta.y, delta.x))));
    } else {
        d = length(in.p - in.ends.xy - delta * clamp(t, 0.0, 1.0));
    }
    let aa = max(fwidth(d), 0.001);
    var coverage = clamp((radius - d) / aa + 0.5, 0.0, 1.0);
    // Thinner than a pixel: keep the energy, not the width.
    coverage *= min(1.0, 2.0 * radius / aa);
    if soft > 0.0 {
        coverage = 1.0 - smoothstep(radius - soft, radius + soft * 2.0, d);
    }
    let color = mix(in.from_color, in.to_color, clamp(t, 0.0, 1.0));
    let alpha = color.a * coverage;
    return vec4f(color.rgb * alpha, alpha);
}
"#;

/// Prepended to every field shader. `uv` is 0..1 from the top-left.
const FIELD: &str = r#"
struct Uniforms { v: array<vec4f, 4> }
@group(0) @binding(0) var<uniform> u: Uniforms;

struct Out {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vs(@builtin(vertex_index) vertex: u32) -> Out {
    let uv = vec2f(f32((vertex << 1u) & 2u), f32(vertex & 2u));
    var out: Out;
    out.position = vec4f(uv * 2.0 - 1.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}
"#;

#[derive(Default)]
pub struct Batch {
    data: Vec<f32>,
}

impl Batch {
    fn push(&mut self, a: (f32, f32), b: (f32, f32), radius: f32, soft: f32, butt: bool, from: Color, to: Color) {
        self.data.extend([a.0, a.1, b.0, b.1, radius, soft, if butt { 1. } else { 0. }]);
        self.data.extend(from);
        self.data.extend(to);
    }

    pub fn dot(&mut self, centre: (f32, f32), radius: f32, color: Color) {
        self.push(centre, centre, radius, 0., false, color, color);
    }

    /// A blurred disc, standing in for `shadowBlur`.
    pub fn glow(&mut self, centre: (f32, f32), radius: f32, blur: f32, color: Color) {
        self.push(centre, centre, radius, blur.max(0.01), false, color, color);
    }

    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, from: Color, to: Color) {
        self.push(a, b, width / 2., 0., true, from, to);
    }

    pub fn round_line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, color: Color) {
        self.push(a, b, width / 2., 0., false, color, color);
    }
}

const STRIDE: usize = 15;

pub struct Canvas {
    gpu: Arc<Gpu>,
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Canvas {
    /// Dots and lines.
    pub fn shapes(gpu: &Arc<Gpu>) -> Self {
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4];
        let layout = wgpu::VertexBufferLayout {
            array_stride: (STRIDE * 4) as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attributes,
        };
        Self::new(gpu, SHAPES, &[Some(layout)], wgpu::PrimitiveTopology::TriangleStrip)
    }

    /// A full-screen shader; `fragment` must define `@fragment fn fs(in: Out)`
    /// returning premultiplied colour.
    pub fn field(gpu: &Arc<Gpu>, fragment: &str) -> Self {
        Self::new(gpu, &format!("{FIELD}{fragment}"), &[], wgpu::PrimitiveTopology::TriangleList)
    }

    fn new(
        gpu: &Arc<Gpu>,
        source: &str,
        buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
        topology: wgpu::PrimitiveTopology,
    ) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        // Explicit, so shaders that ignore the uniforms still take the group.
        let bindings = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bindings)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers,
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { topology, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bindings,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });
        Self { gpu: gpu.clone(), pipeline, uniforms, group }
    }

    fn pass(&self, target: &Texture, clear: Option<[f32; 3]>, values: &[f32], batch: Option<&Batch>) {
        let gpu = &self.gpu;
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        gpu.queue.write_buffer(&self.uniforms, 0, &bytes);
        let instances = batch.filter(|b| !b.data.is_empty()).map(|batch| {
            let bytes: Vec<u8> = batch.data.iter().flat_map(|v| v.to_le_bytes()).collect();
            let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: bytes.len() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            gpu.queue.write_buffer(&buffer, 0, &bytes);
            (buffer, (batch.data.len() / STRIDE) as u32)
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let load = match clear {
                Some([r, g, b]) => wgpu::LoadOp::Clear(wgpu::Color { r: r.into(), g: g.into(), b: b.into(), a: 1. }),
                None => wgpu::LoadOp::Load,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target.view(),
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            if batch.is_none() {
                pass.draw(0..3, 0..1);
            } else if let Some((buffer, count)) = &instances {
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..4, 0..*count);
            }
        }
        gpu.queue.submit([encoder.finish()]);
    }

    /// Draws `batch`, clearing to `clear` first if given. `size` is the logical
    /// canvas size the batch's coordinates refer to.
    pub fn draw(&self, target: &Texture, clear: Option<[f32; 3]>, size: (f32, f32), batch: &Batch) {
        self.pass(target, clear, &[size.0, size.1, 0., 0.], Some(batch));
    }

    /// Runs a field shader with up to 16 uniform floats.
    pub fn fill(&self, target: &Texture, clear: [f32; 3], values: &[f32]) {
        let mut data = [0f32; 16];
        data[..values.len()].copy_from_slice(values);
        self.pass(target, Some(clear), &data, None);
    }
}
