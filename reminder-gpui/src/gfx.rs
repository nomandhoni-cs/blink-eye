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

/// A linked vertex + fragment pair drawing one full-screen triangle.
pub struct Program {
    gpu: Arc<Gpu>,
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroupLayout,
    blocks: [Block; 2],
    textures: Vec<String>,
    triangle: wgpu::Buffer,
    sampler: wgpu::Sampler,
}

fn buffer(gpu: &Gpu, size: usize, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size.next_multiple_of(16).max(16) as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Program {
    pub fn new(gpu: &Arc<Gpu>, name: &str) -> Result<Self> {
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
        let pipeline = gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vertex,
                entry_point: Some("main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fragment,
                entry_point: Some("main"),
                // Premultiplied "source over", like the browser compositing
                // the WebGL canvas over its CSS background.
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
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
        let triangle = buffer(gpu, 24, wgpu::BufferUsages::VERTEX);
        let points: [f32; 6] = [-1., -1., 3., -1., -1., 3.];
        let bytes: Vec<u8> = points.iter().flat_map(|v| v.to_le_bytes()).collect();
        gpu.queue.write_buffer(&triangle, 0, &bytes);

        Ok(Self {
            gpu: gpu.clone(),
            pipeline,
            bindings,
            blocks: [block(layout.vertex), block(layout.fragment)],
            textures: layout.textures,
            triangle,
            sampler: gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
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

    /// Clears `target` to `background` and draws the program over it.
    /// `textures` are matched to sampler uniforms by name.
    pub fn draw(&self, target: &Texture, background: [f32; 3], textures: &[(&str, &Texture)]) {
        let gpu = &self.gpu;
        for block in &self.blocks {
            gpu.queue.write_buffer(&block.buffer, 0, &block.data);
        }
        let mut entries = vec![
            wgpu::BindGroupEntry { binding: 0, resource: self.blocks[0].buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: self.blocks[1].buffer.as_entire_binding() },
        ];
        for (i, name) in self.textures.iter().enumerate() {
            let (_, texture) = textures
                .iter()
                .find(|(n, _)| n == name)
                .unwrap_or_else(|| panic!("texture {name} not bound"));
            entries.push(wgpu::BindGroupEntry {
                binding: 2 + i as u32 * 2,
                resource: wgpu::BindingResource::TextureView(&texture.view),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: 3 + i as u32 * 2,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            });
        }
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.bindings,
            entries: &entries,
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: background[0] as f64,
                            g: background[1] as f64,
                            b: background[2] as f64,
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, self.triangle.slice(..));
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

pub struct Texture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

impl Texture {
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    fn new(gpu: &Gpu, width: u32, height: u32, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        Self { texture, view, width, height }
    }

    /// An 8-bit colour render target that can be read back.
    pub fn target(gpu: &Gpu, width: u32, height: u32) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        Self::new(gpu, width, height, FORMAT, usage)
    }

    /// A CPU-written `RG16F` texture (`gl.texImage2D` with float pairs).
    pub fn rg(gpu: &Gpu, width: u32, height: u32) -> Self {
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        Self::new(gpu, width, height, wgpu::TextureFormat::Rg16Float, usage)
    }

    pub fn upload_rg(&self, gpu: &Gpu, values: &[f32]) {
        let bytes: Vec<u8> = values
            .iter()
            .flat_map(|v| half::f16::from_f32(*v).to_le_bytes())
            .collect();
        gpu.queue.write_texture(
            self.texture.as_image_copy(),
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width * 4),
                rows_per_image: None,
            },
            self.texture.size(),
        );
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
            Program::new(&gpu, name).unwrap();
            let error = pollster::block_on(scope.pop());
            assert!(error.is_none(), "{name}: {}", error.unwrap());
        }
    }
}
