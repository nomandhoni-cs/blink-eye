//! A very small WebGL-shaped layer over wgpu, so each scene's JavaScript frame
//! loop ports line for line. GPUI has no custom shader element, so scenes render
//! into an offscreen texture which is read back and painted with `paint_image`.
//!
//! All passes are rendered upside down (see `shadergen/translate.mjs`), so
//! texel row 0 is the bottom row just like in WebGL.

use std::{collections::HashMap, sync::Arc};

use anyhow::{Context as _, Result};

include!(concat!(env!("OUT_DIR"), "/shaders.rs"));

const MANIFEST: &str = include_str!("../shaders/manifest.json");
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    pub fn new() -> Result<Arc<Self>> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: wgpu::InstanceFlags::default(),
            backend_options: wgpu::BackendOptions::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            display: None,
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .context("no GPU adapter")?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("reminder_scenes"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            default_queue: wgpu::QueueDescriptor::default(),
        }))?;
        Ok(Arc::new(Self { device, queue }))
    }

    fn module(&self, name: &str) -> Result<wgpu::ShaderModule> {
        let (_, bytes) = SHADERS
            .iter()
            .find(|(n, _)| *n == name)
            .with_context(|| format!("missing shader {name}"))?;
        Ok(self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(name),
            source: wgpu::util::make_spirv(bytes),
        }))
    }
}

#[derive(serde::Deserialize, Clone)]
struct Uniform {
    name: String,
    offset: usize,
    stride: usize,
    components: usize,
    kind: String,
    count: usize,
}

#[derive(serde::Deserialize)]
struct Layout {
    textures: Vec<String>,
    vertex: Vec<Uniform>,
    fragment: Vec<Uniform>,
}

struct Block {
    uniforms: Vec<Uniform>,
    data: Vec<u8>,
    buffer: wgpu::Buffer,
}

/// Vertex data for a program: `gl.vertexAttribPointer` in floats.
pub struct Attributes {
    pub per_instance: bool,
    /// `(location, components)`, tightly packed in this order.
    pub fields: &'static [(u32, usize)],
}

pub struct Draw<'a> {
    pub targets: &'a [&'a Texture],
    /// `gl.clear`; `None` keeps the current contents.
    pub clear: Option<[f32; 4]>,
    /// Premultiplied "source over" (`gl.blendFunc(ONE, ONE_MINUS_SRC_ALPHA)`).
    pub blend: bool,
    pub textures: &'a [(&'a str, &'a Texture)],
    /// Defaults to one full-screen triangle.
    pub buffers: &'a [&'a wgpu::Buffer],
    pub indices: Option<&'a wgpu::Buffer>,
    /// Vertex (or index) count and instance count.
    pub count: (u32, u32),
    pub depth: Option<&'a Depth>,
}

impl<'a> Draw<'a> {
    pub fn fullscreen(targets: &'a [&'a Texture], textures: &'a [(&'a str, &'a Texture)]) -> Self {
        Self {
            targets,
            clear: None,
            blend: false,
            textures,
            buffers: &[],
            indices: None,
            count: (3, 1),
            depth: None,
        }
    }
}

pub struct Depth {
    view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;

impl Depth {
    pub fn new(gpu: &Gpu, width: u32, height: u32) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let texture = Texture::create(gpu, width, height, DEPTH_FORMAT, usage, 1);
        Self { view: texture.create_view(&Default::default()), width, height }
    }
}

type PipelineKey = (Vec<wgpu::TextureFormat>, bool, bool);

/// A linked vertex + fragment pair.
pub struct Program {
    gpu: Arc<Gpu>,
    name: String,
    vertex: wgpu::ShaderModule,
    fragment: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,
    bindings: wgpu::BindGroupLayout,
    pipelines: HashMap<PipelineKey, wgpu::RenderPipeline>,
    attributes: &'static [Attributes],
    topology: wgpu::PrimitiveTopology,
    blocks: [Block; 2],
    textures: Vec<String>,
    triangle: wgpu::Buffer,
}

fn buffer(gpu: &Gpu, size: usize, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size.next_multiple_of(16).max(16) as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Gpu {
    /// `gl.bufferData` for float attributes.
    pub fn vertices(&self, values: &[f32]) -> wgpu::Buffer {
        let out = buffer(self, values.len() * 4, wgpu::BufferUsages::VERTEX);
        self.write(&out, values);
        out
    }

    pub fn indices(&self, values: &[u32]) -> wgpu::Buffer {
        let out = buffer(self, values.len() * 4, wgpu::BufferUsages::INDEX);
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.queue.write_buffer(&out, 0, &bytes);
        out
    }

    /// `gl.bufferSubData`.
    pub fn write(&self, buffer: &wgpu::Buffer, values: &[f32]) {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.queue.write_buffer(buffer, 0, &bytes);
    }

    /// `gl.generateMipmap`.
    pub fn generate_mipmaps(&self, texture: &Texture) {
        const BLIT: &str = r#"
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
struct Out { @builtin(position) position: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return Out(vec4f(p, 0.0, 1.0), vec2f(p.x, -p.y) * 0.5 + 0.5);
}
@fragment fn fs(in: Out) -> @location(0) vec4f {
    return textureSample(source, linear, in.uv);
}
"#;
        let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(BLIT.into()),
        });
        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(texture.format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let level = |base| {
            texture.texture.create_view(&wgpu::TextureViewDescriptor {
                base_mip_level: base,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        for i in 1..texture.texture.mip_level_count() {
            let (source, target) = (level(i - 1), level(i));
            let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&source) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&texture.sampler) },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }
}

impl Program {
    /// A program drawing full-screen triangles.
    pub fn new(gpu: &Arc<Gpu>, name: &str) -> Result<Self> {
        const POSITION: &[Attributes] = &[Attributes { per_instance: false, fields: &[(0, 2)] }];
        Self::mesh(gpu, name, POSITION, wgpu::PrimitiveTopology::TriangleList)
    }

    pub fn mesh(
        gpu: &Arc<Gpu>,
        name: &str,
        attributes: &'static [Attributes],
        topology: wgpu::PrimitiveTopology,
    ) -> Result<Self> {
        let mut manifest: HashMap<String, Layout> = serde_json::from_str(MANIFEST)?;
        let layout = manifest
            .remove(name)
            .with_context(|| format!("unknown program {name}"))?;
        let vertex = gpu.module(&format!("{name}.vertex"))?;
        let fragment = gpu.module(&format!("{name}.fragment"))?;
        let visibility = wgpu::ShaderStages::VERTEX_FRAGMENT;

        let mut entries = Vec::new();
        for binding in 0..2 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            });
        }
        for i in 0..layout.textures.len() as u32 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 2 + i * 2,
                visibility,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 3 + i * 2,
                visibility,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            });
        }
        let bindings = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(name),
            entries: &entries,
        });
        let pipeline_layout = gpu.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(name),
            bind_group_layouts: &[Some(&bindings)],
            immediate_size: 0,
        });

        let block = |uniforms: Vec<Uniform>| {
            let size = uniforms
                .iter()
                .map(|u| u.offset + u.stride * u.count)
                .max()
                .unwrap_or(0)
                .next_multiple_of(16)
                .max(16);
            Block {
                data: vec![0; size],
                buffer: buffer(gpu, size, wgpu::BufferUsages::UNIFORM),
                uniforms,
            }
        };

        Ok(Self {
            gpu: gpu.clone(),
            name: name.to_owned(),
            vertex,
            fragment,
            layout: pipeline_layout,
            bindings,
            pipelines: HashMap::new(),
            attributes,
            topology,
            blocks: [block(layout.vertex), block(layout.fragment)],
            textures: layout.textures,
            triangle: gpu.vertices(&[-1., -1., 3., -1., -1., 3.]),
        })
    }

    /// `gl.uniform*`: sets a uniform by its GLSL name, converting to the
    /// declared type. Names the shader does not declare are ignored.
    pub fn set(&mut self, name: &str, values: &[f32]) {
        for block in &mut self.blocks {
            let Some(u) = block.uniforms.iter().find(|u| u.name == name) else {
                continue;
            };
            for (element, chunk) in values.chunks(u.components).take(u.count).enumerate() {
                for (i, value) in chunk.iter().enumerate() {
                    let at = u.offset + element * u.stride + i * 4;
                    let bytes = match u.kind.as_str() {
                        "i" => (*value as i32).to_le_bytes(),
                        "u" => (*value as u32).to_le_bytes(),
                        _ => value.to_le_bytes(),
                    };
                    block.data[at..at + 4].copy_from_slice(&bytes);
                }
            }
        }
    }

    fn pipeline(&mut self, key: &PipelineKey) -> &wgpu::RenderPipeline {
        let Self { gpu, name, vertex, fragment, layout, attributes, topology, pipelines, .. } = self;
        pipelines.entry(key.clone()).or_insert_with(|| {
            let (formats, blend, depth) = key;
            let fields: Vec<Vec<wgpu::VertexAttribute>> = attributes
                .iter()
                .map(|a| {
                    let mut offset = 0;
                    a.fields
                        .iter()
                        .map(|&(location, components)| {
                            let attribute = wgpu::VertexAttribute {
                                format: match components {
                                    1 => wgpu::VertexFormat::Float32,
                                    2 => wgpu::VertexFormat::Float32x2,
                                    3 => wgpu::VertexFormat::Float32x3,
                                    _ => wgpu::VertexFormat::Float32x4,
                                },
                                offset,
                                shader_location: location,
                            };
                            offset += components as u64 * 4;
                            attribute
                        })
                        .collect()
                })
                .collect();
            let buffers: Vec<_> = attributes
                .iter()
                .zip(&fields)
                .map(|(a, fields)| {
                    Some(wgpu::VertexBufferLayout {
                        array_stride: a.fields.iter().map(|f| f.1 as u64 * 4).sum(),
                        step_mode: if a.per_instance {
                            wgpu::VertexStepMode::Instance
                        } else {
                            wgpu::VertexStepMode::Vertex
                        },
                        attributes: fields,
                    })
                })
                .collect();
            let targets: Vec<_> = formats
                .iter()
                .map(|&format| {
                    Some(wgpu::ColorTargetState {
                        format,
                        blend: blend.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })
                })
                .collect();
            gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: vertex,
                    entry_point: Some("main"),
                    buffers: &buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: fragment,
                    entry_point: Some("main"),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState { topology: *topology, ..Default::default() },
                depth_stencil: depth.then(|| wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    /// Clears `target` to `background` and draws the program over it, the way
    /// the browser composites a WebGL canvas over its CSS background.
    pub fn draw(&mut self, target: &Texture, background: [f32; 3], textures: &[(&str, &Texture)]) {
        let [r, g, b] = background;
        self.run(Draw {
            clear: Some([r, g, b, 1.]),
            blend: true,
            ..Draw::fullscreen(&[target], textures)
        });
    }

    /// One draw call. `textures` are matched to sampler uniforms by name.
    pub fn run(&mut self, draw: Draw<'_>) {
        let key = (
            draw.targets.iter().map(|t| t.format).collect(),
            draw.blend,
            draw.depth.is_some(),
        );
        self.pipeline(&key);
        let pipeline = &self.pipelines[&key];
        let gpu = &self.gpu;
        for block in &self.blocks {
            gpu.queue.write_buffer(&block.buffer, 0, &block.data);
        }
        let mut entries = vec![
            wgpu::BindGroupEntry { binding: 0, resource: self.blocks[0].buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: self.blocks[1].buffer.as_entire_binding() },
        ];
        for (i, name) in self.textures.iter().enumerate() {
            let (_, texture) = draw
                .textures
                .iter()
                .find(|(n, _)| n == name)
                .unwrap_or_else(|| panic!("texture {name} not bound"));
            entries.push(wgpu::BindGroupEntry {
                binding: 2 + i as u32 * 2,
                resource: wgpu::BindingResource::TextureView(&texture.view),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: 3 + i as u32 * 2,
                resource: wgpu::BindingResource::Sampler(&texture.sampler),
            });
        }
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.bindings,
            entries: &entries,
        });
        let load = match draw.clear {
            Some([r, g, b, a]) => wgpu::LoadOp::Clear(wgpu::Color {
                r: r.into(),
                g: g.into(),
                b: b.into(),
                a: a.into(),
            }),
            None => wgpu::LoadOp::Load,
        };
        let attachments: Vec<_> = draw
            .targets
            .iter()
            .map(|target| {
                Some(wgpu::RenderPassColorAttachment {
                    view: &target.level0,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
                })
            })
            .collect();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &attachments,
                depth_stencil_attachment: draw.depth.map(|depth| wgpu::RenderPassDepthStencilAttachment {
                    view: &depth.view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            if draw.buffers.is_empty() {
                pass.set_vertex_buffer(0, self.triangle.slice(..));
            }
            for (slot, buffer) in draw.buffers.iter().enumerate() {
                pass.set_vertex_buffer(slot as u32, buffer.slice(..));
            }
            let (count, instances) = draw.count;
            if let Some(indices) = draw.indices {
                pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..count, 0, 0..instances);
            } else {
                pass.draw(0..count, 0..instances);
            }
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

/// `gl.texParameteri` choices.
#[derive(Clone, Copy, Default)]
pub struct Sampling {
    pub nearest: bool,
    pub repeat: bool,
    pub mipmaps: bool,
}

pub struct Texture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    level0: wgpu::TextureView,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    pub width: u32,
    pub height: u32,
}

impl Texture {
    pub fn view(&self) -> &wgpu::TextureView {
        &self.level0
    }

    fn create(
        gpu: &Gpu,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
        levels: u32,
    ) -> wgpu::Texture {
        gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    fn new(
        gpu: &Gpu,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
        sampling: Sampling,
    ) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        let levels = if sampling.mipmaps { width.max(height).ilog2() + 1 } else { 1 };
        let texture = Self::create(gpu, width, height, format, usage, levels);
        let view = texture.create_view(&Default::default());
        let level0 = texture.create_view(&wgpu::TextureViewDescriptor {
            mip_level_count: Some(1),
            ..Default::default()
        });
        let filter = if sampling.nearest { wgpu::FilterMode::Nearest } else { wgpu::FilterMode::Linear };
        let wrap = if sampling.repeat { wgpu::AddressMode::Repeat } else { wgpu::AddressMode::ClampToEdge };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wrap,
            address_mode_v: wrap,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: if sampling.mipmaps {
                wgpu::MipmapFilterMode::Linear
            } else {
                wgpu::MipmapFilterMode::Nearest
            },
            ..Default::default()
        });
        Self { texture, view, level0, sampler, format, width, height }
    }

    /// An 8-bit colour render target that can be read back.
    pub fn target(gpu: &Gpu, width: u32, height: u32) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        Self::new(gpu, width, height, FORMAT, usage, Default::default())
    }

    /// An intermediate framebuffer: rendered to, then sampled.
    pub fn color(gpu: &Gpu, width: u32, height: u32, format: wgpu::TextureFormat, sampling: Sampling) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        Self::new(gpu, width, height, format, usage, sampling)
    }

    /// A CPU-written texture (`gl.texImage2D` with data).
    pub fn data(gpu: &Gpu, width: u32, height: u32, format: wgpu::TextureFormat, sampling: Sampling) -> Self {
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        Self::new(gpu, width, height, format, usage, sampling)
    }

    /// A CPU-written `RG16F` texture with linear filtering.
    pub fn rg(gpu: &Gpu, width: u32, height: u32) -> Self {
        Self::data(gpu, width, height, wgpu::TextureFormat::Rg16Float, Default::default())
    }

    pub fn write(&self, gpu: &Gpu, bytes: &[u8]) {
        let per_row = self.format.block_copy_size(None).unwrap_or(4) * self.width;
        gpu.queue.write_texture(
            self.texture.as_image_copy(),
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(per_row),
                rows_per_image: None,
            },
            wgpu::Extent3d { width: self.width, height: self.height, depth_or_array_layers: 1 },
        );
    }

    pub fn upload_rg(&self, gpu: &Gpu, values: &[f32]) {
        let bytes: Vec<u8> = values
            .iter()
            .flat_map(|v| half::f16::from_f32(*v).to_le_bytes())
            .collect();
        self.write(gpu, &bytes);
    }
}

/// Reads a render target back as tightly packed top-down BGRA.
pub fn read_back(gpu: &Gpu, target: &Texture) -> Result<Vec<u8>> {
    let row = target.width as usize * 4;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize);
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (padded * target.height as usize) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded as u32),
                rows_per_image: None,
            },
        },
        target.texture.size(),
    );
    let submission = gpu.queue.submit([encoder.finish()]);
    let (sender, receiver) = std::sync::mpsc::channel();
    staging.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    gpu.device.poll(wgpu::PollType::Wait {
        submission_index: submission,
        timeout: Some(std::time::Duration::from_secs(5)),
    })?;
    receiver.recv()??;
    let mapped = staging.slice(..).get_mapped_range()?;
    let mut pixels = Vec::with_capacity(row * target.height as usize);
    for line in mapped.chunks(padded).rev() {
        pixels.extend_from_slice(&line[..row]);
    }
    Ok(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every translated shader must pass wgpu validation, including scenes that
    /// do not have a Rust frame loop yet.
    #[test]
    fn all_shaders_load() {
        let gpu = Gpu::new().expect("GPU");
        let mut failures = Vec::new();
        for (name, _) in SHADERS {
            let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            gpu.module(name).unwrap();
            if let Some(error) = pollster::block_on(scope.pop()) {
                failures.push(format!("{name}: {error}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn ported_programs_link() {
        let gpu = Gpu::new().expect("GPU");
        let names = ["iridescence", "galaxy", "galaxy_repel", "galaxy_warp", "galaxy_repel_warp", "floatinglines"];
        for name in names {
            let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            Program::new(&gpu, name)
                .unwrap()
                .draw(&Texture::target(&gpu, 8, 8), [0.; 3], &[("uField", &Texture::rg(&gpu, 4, 4))]);
            let error = pollster::block_on(scope.pop());
            assert!(error.is_none(), "{name}: {}", error.unwrap());
        }
    }
}
