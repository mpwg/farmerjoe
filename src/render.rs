use crate::{
    camera::Camera,
    geo::{self, Instance, KINDS, Scene, Vertex},
};
use bytemuck::{Pod, Zeroable, cast_slice};
use std::sync::Arc;
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};
use winit::window::Window;
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Ink {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
}
const COLOR: TextureFormat = TextureFormat::Rgba8Unorm;
const DEPTH: TextureFormat = TextureFormat::Depth24Plus;
struct Batch {
    mesh: Buffer,
    count: u32,
    instances: Buffer,
}
struct Targets {
    scene: TextureView,
    ms: Option<TextureView>,
    depth: TextureView,
    bind: BindGroup,
}
pub struct Renderer {
    pub surface: Surface<'static>,
    config: SurfaceConfiguration,
    gpu: Device,
    queue: Queue,
    world: RenderPipeline,
    shadows: Option<Shadows>,
    screen: RenderPipeline,
    camera: Buffer,
    view: BindGroup,
    batches: [Batch; KINDS],
    ink: Buffer,
    targets: Targets,
    samples: u32,
    max_width: u32,
}
fn blank(gpu: &Device, n: u64) -> Buffer {
    gpu.create_buffer(&BufferDescriptor {
        label: None,
        size: n,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
fn upload(g: &Device, q: &Queue, b: &mut Buffer, bytes: &[u8]) {
    if bytes.len() as u64 > b.size() {
        *b = blank(g, bytes.len().next_power_of_two() as u64)
    }
    if !bytes.is_empty() {
        q.write_buffer(b, 0, bytes)
    }
}
struct Shadows {
    map: TextureView,
    shader: RenderPipeline,
    bind: BindGroup,
}
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Landscape,
    Interface,
    Silhouette,
}
fn pipeline(
    g: &Device,
    code: &str,
    fmt: TextureFormat,
    samples: u32,
    stage: Stage,
) -> RenderPipeline {
    let is_3d = stage != Stage::Interface;
    let shadow = stage == Stage::Silhouette;
    let shader = g.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(code.into()),
    });
    let attrs = vertex_attr_array![0=>Float32x3,1=>Float32x3];
    let ia = vertex_attr_array![2=>Float32x4,3=>Float32x4,4=>Float32x4,5=>Float32x4];
    let ui = vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4];
    let models = [
        Some(VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &attrs,
        }),
        Some(VertexBufferLayout {
            array_stride: size_of::<Instance>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &ia,
        }),
    ];
    let overlays = [Some(VertexBufferLayout {
        array_stride: size_of::<Ink>() as u64,
        step_mode: VertexStepMode::Vertex,
        attributes: &ui,
    })];
    g.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(if is_3d { "Valley" } else { "Illustrations" }),
        layout: None,
        vertex: VertexState {
            module: &shader,
            entry_point: Some(if shadow { "project_light" } else { "vs" }),
            compilation_options: Default::default(),
            buffers: if is_3d { &models } else { &overlays },
        },
        primitive: Default::default(),
        depth_stencil: (stage == Stage::Landscape).then_some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::LessEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: MultisampleState {
            count: samples,
            ..Default::default()
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some(if shadow {
                "mask"
            } else if matches!(
                fmt,
                TextureFormat::Bgra8UnormSrgb | TextureFormat::Rgba8UnormSrgb
            ) {
                "srgb"
            } else {
                "fs"
            }),
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                format: fmt,
                blend: (!shadow).then_some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
fn targets(
    g: &Device,
    screen: &RenderPipeline,
    c: &SurfaceConfiguration,
    max_width: u32,
    samples: u32,
) -> Targets {
    let width = c.width.min(max_width);
    let height = (width * c.height / c.width).max(1);
    let tex = |format, count, usage| {
        g.create_texture(&TextureDescriptor {
            texture_binding_view_dimension: None,
            label: None,
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: count,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&Default::default())
    };
    let scene = tex(
        COLOR,
        1,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
    );
    let ms = (samples > 1).then(|| tex(COLOR, samples, TextureUsages::RENDER_ATTACHMENT));
    let depth = tex(DEPTH, samples, TextureUsages::RENDER_ATTACHMENT);
    let samp = g.create_sampler(&SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..Default::default()
    });
    let bind = g.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &screen.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(&scene),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(&samp),
            },
        ],
    });
    Targets {
        scene,
        ms,
        depth,
        bind,
    }
}
impl Renderer {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let backend = if cfg!(target_os = "android") {
            Backends::VULKAN
        } else {
            Backends::METAL
        };
        let inst = wgpu::Instance::new(InstanceDescriptor {
            backends: backend,
            ..InstanceDescriptor::new_without_display_handle()
        });
        let size = window.inner_size();
        let surface = inst.create_surface(window)?;
        let adapter = inst
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let info = adapter.get_info();
        let (gpu, queue) = adapter
            .request_device(&DeviceDescriptor {
                required_limits: Limits::downlevel_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await?;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| anyhow::anyhow!("No surface format for {:?}", info.backend))?;
        let caps = surface.get_capabilities(&adapter);
        if caps.present_modes.contains(&PresentMode::Fifo) {
            config.present_mode = PresentMode::Fifo
        }
        if caps.alpha_modes.contains(&CompositeAlphaMode::Opaque) {
            config.alpha_mode = CompositeAlphaMode::Opaque
        }
        if let Some(fmt) = caps.formats.iter().find(|f| {
            matches!(
                f,
                TextureFormat::Bgra8UnormSrgb | TextureFormat::Rgba8UnormSrgb
            )
        }) {
            config.format = *fmt
        }
        eprintln!(
            "Surface {:?} {:?} {:?}, GPU features {:?}, device limit 2D {}",
            config.format,
            config.color_space,
            config.present_mode,
            gpu.features(),
            gpu.limits().max_texture_dimension_2d
        );
        let low = info.name.to_ascii_lowercase().contains("mali");
        let max_width = if cfg!(target_os = "android") {
            if low { 1024 } else { 1088 }
        } else {
            3456
        };
        let samples = if [COLOR, DEPTH].iter().all(|&f| {
            adapter
                .get_texture_format_features(f)
                .flags
                .sample_count_supported(4)
        }) && std::env::var_os("JOE_NO_MSAA").is_none()
        {
            4
        } else {
            1
        };
        eprintln!(
            "Farmer Joe’s {:?} {} {}x{}, world max {} MSAA {}",
            info.backend, info.name, config.width, config.height, max_width, samples
        );
        surface.configure(&gpu, &config);
        let world = pipeline(
            &gpu,
            include_str!("valley.wgsl"),
            COLOR,
            samples,
            Stage::Landscape,
        );
        let screen = pipeline(
            &gpu,
            include_str!("screen.wgsl"),
            config.format,
            1,
            Stage::Interface,
        );
        let camera = gpu.create_buffer(&BufferDescriptor {
            label: None,
            size: size_of::<[[f32; 4]; 12]>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // A single-channel projection avoids optional depth sampling features.
        let enabled = !low && std::env::var_os("JOE_NO_SHADOWS").is_none();
        let size = if !enabled {
            1
        } else if cfg!(target_os = "android") {
            512
        } else {
            1024
        };
        let map = gpu
            .create_texture(&TextureDescriptor {
                label: Some("Ground shadows"),
                texture_binding_view_dimension: None,
                size: Extent3d {
                    width: size,
                    height: size,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::R8Unorm,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let sampler = gpu.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let view = gpu.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &world.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&map),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let shadows = enabled.then(|| {
            let shader = pipeline(
                &gpu,
                include_str!("valley.wgsl"),
                TextureFormat::R8Unorm,
                1,
                Stage::Silhouette,
            );
            let bind = gpu.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &shader.get_bind_group_layout(0),
                entries: &[BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                }],
            });
            Shadows { map, shader, bind }
        });
        let batches = std::array::from_fn(|i| {
            let v = geo::mesh(i);
            Batch {
                mesh: gpu.create_buffer_init(&BufferInitDescriptor {
                    label: None,
                    contents: cast_slice(&v),
                    usage: BufferUsages::VERTEX,
                }),
                count: v.len() as u32,
                instances: blank(&gpu, 4096),
            }
        });
        let ink = blank(&gpu, 65536);
        let targets = targets(&gpu, &screen, &config, max_width, samples);
        Ok(Self {
            gpu,
            queue,
            config,
            surface,
            world,
            shadows,
            screen,
            camera,
            view,
            batches,
            ink,
            targets,
            samples,
            max_width,
        })
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        eprintln!("Output {}x{}", w, h);
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.gpu, &self.config);
        self.targets = targets(
            &self.gpu,
            &self.screen,
            &self.config,
            self.max_width,
            self.samples,
        );
    }
    fn instances(&self, pass: &mut RenderPass<'_>, scene: &Scene, ground: bool) {
        for i in [
            geo::BOX,
            geo::TRI,
            geo::TUBE,
            geo::BALL,
            geo::SMALL,
            geo::SHADE,
        ] {
            let batch = &self.batches[i];
            let count = scene.sets[i].len() as u32;
            if count == 0 || (!ground && i == geo::SHADE) {
                continue;
            }
            pass.set_vertex_buffer(0, batch.mesh.slice(..));
            pass.set_vertex_buffer(1, batch.instances.slice(..));
            pass.draw(0..batch.count, 0..count);
        }
    }
    pub fn draw(
        &mut self,
        cam: Camera,
        scene: &Scene,
        strokes: &[Ink],
        capture: Option<&str>,
    ) -> anyhow::Result<()> {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) => f,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.resize(self.config.width, self.config.height);
                return Ok(());
            }
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => return Ok(()),
            _ => anyhow::bail!("Surface validation failed"),
        };
        let frameview = frame.texture.create_view(&Default::default());
        let mut settings = cam.data();
        settings[11][1] = scene.time;
        if self.shadows.is_none() {
            settings[2][3] = 0.;
        }
        self.queue
            .write_buffer(&self.camera, 0, cast_slice(&settings));
        for (batch, instances) in self.batches.iter_mut().zip(&scene.sets) {
            upload(
                &self.gpu,
                &self.queue,
                &mut batch.instances,
                cast_slice(instances),
            )
        }
        upload(&self.gpu, &self.queue, &mut self.ink, cast_slice(strokes));
        let mut cmd = self.gpu.create_command_encoder(&Default::default());
        if let Some(shadows) = &self.shadows {
            let mut pass = cmd.begin_render_pass(&RenderPassDescriptor {
                label: Some("Project sunlight"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &shadows.map,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&shadows.shader);
            pass.set_bind_group(0, &shadows.bind, &[]);
            self.instances(&mut pass, scene, false);
        }
        let tar = &self.targets;
        {
            let mut pass = cmd.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: tar.ms.as_ref().unwrap_or(&tar.scene),
                    depth_slice: None,
                    resolve_target: tar.ms.as_ref().map(|_| &tar.scene),
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.51,
                            g: 0.76,
                            b: 0.34,
                            a: 1.,
                        }),
                        store: if tar.ms.is_some() {
                            StoreOp::Discard
                        } else {
                            StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &tar.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.world);
            pass.set_bind_group(0, &self.view, &[]);
            self.instances(&mut pass, scene, true);
        }
        let overlay = |cmd: &mut CommandEncoder, view: &TextureView| {
            let mut pass = cmd.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.screen);
            pass.set_bind_group(0, &tar.bind, &[]);
            pass.set_vertex_buffer(0, self.ink.slice(..));
            pass.draw(0..strokes.len() as u32, 0..1);
        };
        overlay(&mut cmd, &frameview);
        #[cfg(target_os = "macos")]
        if let Some(path) = capture {
            let (w, h) = (self.config.width, self.config.height);
            let size = Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            };
            let image = self.gpu.create_texture(&TextureDescriptor {
                texture_binding_view_dimension: None,
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: self.config.format,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            overlay(&mut cmd, &image.create_view(&Default::default()));
            let stride = (w * 4).next_multiple_of(256);
            let data = self.gpu.create_buffer(&BufferDescriptor {
                label: None,
                size: (stride * h) as u64,
                usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            cmd.copy_texture_to_buffer(
                image.as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: &data,
                    layout: TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(stride),
                        rows_per_image: None,
                    },
                },
                size,
            );
            self.queue.submit([cmd.finish()]);
            let (tx, rx) = std::sync::mpsc::channel();
            data.slice(..)
                .map_async(MapMode::Read, move |r| tx.send(r).unwrap());
            self.gpu.poll(PollType::wait_indefinitely())?;
            rx.recv()??;
            let mut pixels = vec![];
            for row in data.slice(..).get_mapped_range()?.chunks(stride as usize) {
                for pixel in row[..(w * 4) as usize].chunks(4) {
                    if matches!(
                        self.config.format,
                        TextureFormat::Bgra8UnormSrgb | TextureFormat::Bgra8Unorm
                    ) {
                        pixels.extend([pixel[2], pixel[1], pixel[0]])
                    } else {
                        pixels.extend(&pixel[..3])
                    }
                }
            }
            let mut png = png::Encoder::new(std::fs::File::create(path)?, w, h);
            png.set_color(png::ColorType::Rgb);
            png.write_header()?.write_image_data(&pixels)?;
            self.queue.present(frame);
            return Ok(());
        }
        let _ = capture;
        self.queue.submit([cmd.finish()]);
        self.queue.present(frame);
        Ok(())
    }
}
