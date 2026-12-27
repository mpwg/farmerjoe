// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ein Durchlauf in Zeichenreihenfolge für Welt, Text und Bedienoberfläche.
use crate::draw::{Atlas, Vertex};
use anyhow::{Context, Result, bail, ensure};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use wgpu::{self as w, TextureFormat};
use winit::{dpi::PhysicalSize, window::Window};

#[cfg(target_os = "android")]
const BACKEND: w::Backends = w::Backends::VULKAN;
#[cfg(not(target_os = "android"))]
const BACKEND: w::Backends = w::Backends::METAL;

pub enum Frame {
    Presented,
    Reconfigure,
    Skipped,
}

pub struct Gpu {
    surface: Option<w::Surface<'static>>,
    instance: w::Instance,
    adapter: w::Adapter,
    device: w::Device,
    queue: w::Queue,
    format: TextureFormat,
    pipeline: w::RenderPipeline,
    bindings: w::BindGroup,
    viewport: w::Buffer,
    vertices: Option<w::Buffer>,
    lost: Arc<AtomicBool>,
    errors: mpsc::Receiver<w::Error>,
}

fn check_size(device: &w::Device, width: u32, height: u32) -> Result<()> {
    let max = device.limits().max_texture_dimension_2d;
    ensure!(
        (1..=max).contains(&width) && (1..=max).contains(&height),
        "Ungültige Bildgröße {width}×{height}, GPU-Grenze {max}"
    );
    Ok(())
}

fn upload(device: &w::Device, queue: &w::Queue, atlas: Atlas) -> Result<w::TextureView> {
    let Atlas {
        width,
        height,
        rgba,
    } = atlas;
    check_size(device, width, height).context("Spriteatlas")?;
    ensure!(
        rgba.len() == width as usize * height as usize * 4,
        "Unvollständige RGBA-Daten für den Spriteatlas ({width}×{height})"
    );
    let texture = device.create_texture(&w::TextureDescriptor {
        label: Some("Atlas"),
        size: w::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: w::TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
        texture_binding_view_dimension: None,
        view_formats: &[],
    });
    queue.write_texture(
        texture.as_image_copy(),
        &rgba,
        w::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: None,
        },
        texture.size(),
    );
    Ok(texture.create_view(&Default::default()))
}

fn pipeline(device: &w::Device, format: TextureFormat) -> w::RenderPipeline {
    let shader = device.create_shader_module(w::include_wgsl!("sprites.wgsl"));
    device.create_render_pipeline(&w::RenderPipelineDescriptor {
        label: Some("Sprites"),
        layout: None,
        vertex: w::VertexState {
            module: &shader,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(w::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: w::VertexStepMode::Vertex,
                attributes: &w::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4],
            })],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(w::FragmentState {
            module: &shader,
            entry_point: Some(if format.has_srgb_suffix() {
                "srgb_target"
            } else {
                "unorm_target"
            }),
            compilation_options: Default::default(),
            targets: &[Some(w::ColorTargetState {
                format,
                blend: Some(w::BlendState::ALPHA_BLENDING),
                write_mask: w::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Gpu {
    pub fn new(window: Option<Arc<Window>>, atlas: Atlas) -> Result<Self> {
        let instance = w::Instance::new(w::InstanceDescriptor {
            backends: BACKEND,
            ..w::InstanceDescriptor::new_without_display_handle()
        });
        let surface = window
            .map(|window| instance.create_surface(window))
            .transpose()?;
        let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .with_context(|| {
            format!(
                "Kein passender {BACKEND:?}-Adapter auf {}",
                std::env::consts::OS
            )
        })?;

        let format = if let Some(surface) = &surface {
            let caps = surface.get_capabilities(&adapter);
            [
                TextureFormat::Bgra8UnormSrgb,
                TextureFormat::Rgba8UnormSrgb,
                TextureFormat::Bgra8Unorm,
                TextureFormat::Rgba8Unorm,
            ]
            .into_iter()
            .find(|f| caps.formats.contains(f))
            .context("Kein kompatibles SDR-Farbformat")?
        } else {
            TextureFormat::Rgba8UnormSrgb
        };
        // Auch Vulkan 1.0 braucht hierfür weder Compute-Shader noch Storage-Puffer.
        let limits = w::Limits::downlevel_webgl2_defaults()
            .using_resolution(adapter.limits())
            .using_alignment(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(&w::DeviceDescriptor {
            required_features: w::Features::empty(),
            required_limits: limits,
            ..Default::default()
        }))
        .context("Grafikgerät anfordern")?;
        let info = adapter.get_info();
        eprintln!(
            "Farmer Joe · {:?} · {} · {format:?} · max. 2D {} · {:?}",
            info.backend,
            info.name,
            device.limits().max_texture_dimension_2d,
            device.features()
        );
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        device.set_device_lost_callback(move |reason, message| {
            if reason == w::DeviceLostReason::Unknown {
                eprintln!("Grafikgerät verloren: {message}");
                flag.store(true, Ordering::Relaxed);
            }
        });
        let (sender, errors) = mpsc::channel();
        device.on_uncaptured_error(Arc::new(move |error| {
            let _ = sender.send(error);
        }));

        let view = upload(&device, &queue, atlas)?;
        let pipeline = pipeline(&device, format);
        if let Ok(error) = errors.try_recv() {
            return Err(error.into());
        }
        let sampler = device.create_sampler(&w::SamplerDescriptor {
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            ..Default::default()
        });
        let viewport = device.create_buffer(&w::BufferDescriptor {
            label: Some("Ausgabegröße"),
            size: size_of::<[f32; 2]>() as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Spriteatlas"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: viewport.as_entire_binding(),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::TextureView(&view),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: w::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let gpu = Self {
            surface,
            instance,
            adapter,
            device,
            queue,
            format,
            pipeline,
            bindings,
            viewport,
            vertices: None,
            lost,
            errors,
        };
        gpu.check()?;
        Ok(gpu)
    }

    fn check(&self) -> Result<()> {
        if let Ok(error) = self.errors.try_recv() {
            return Err(error.into());
        }
        Ok(())
    }

    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    #[cfg(target_os = "android")]
    pub fn is_fire_gpu(&self) -> bool {
        self.adapter.get_info().name.contains("Mali-G72")
    }

    pub fn suspend(&mut self) {
        self.surface = None;
    }

    fn viewport(&self, size: PhysicalSize<u32>) {
        self.queue.write_buffer(
            &self.viewport,
            0,
            bytemuck::cast_slice(&[size.width as f32, size.height as f32]),
        );
    }

    pub fn resize(&mut self, window: &Arc<Window>, size: PhysicalSize<u32>) -> Result<()> {
        let PhysicalSize { width, height } = size;
        check_size(&self.device, width, height)?;
        if self.surface.is_none() {
            self.surface = Some(self.instance.create_surface(window.clone())?);
        }
        let surface = self.surface.as_ref().context("Fensteroberfläche fehlt")?;
        let caps = surface.get_capabilities(&self.adapter);
        ensure!(
            caps.formats.contains(&self.format)
                && caps.present_modes.contains(&w::PresentMode::Fifo),
            "Fenster unterstützt {:?} mit VSync nicht",
            self.format
        );
        let config = w::SurfaceConfiguration {
            usage: w::TextureUsages::RENDER_ATTACHMENT,
            format: self.format,
            color_space: w::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: w::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: if caps.alpha_modes.contains(&w::CompositeAlphaMode::Opaque) {
                w::CompositeAlphaMode::Opaque
            } else {
                w::CompositeAlphaMode::Auto
            },
            view_formats: vec![],
        };
        surface.configure(&self.device, &config);
        self.viewport(size);
        self.check()
    }

    pub fn present(&mut self, window: &Window, vertices: &[Vertex]) -> Result<Frame> {
        use w::CurrentSurfaceTexture as Current;
        self.check()?;
        let Some(surface) = &self.surface else {
            return Ok(Frame::Reconfigure);
        };
        let (frame, status) = match surface.get_current_texture() {
            Current::Success(frame) => (frame, Frame::Presented),
            Current::Suboptimal(frame) => (frame, Frame::Reconfigure),
            Current::Outdated => return Ok(Frame::Reconfigure),
            Current::Lost => {
                self.suspend();
                return Ok(Frame::Reconfigure);
            }
            Current::Timeout | Current::Occluded => return Ok(Frame::Skipped),
            Current::Validation => {
                self.check()?;
                bail!("Fehler beim Abrufen des Ausgabebildes");
            }
        };
        let encoder = self.draw(&frame.texture, vertices)?;
        self.queue.submit([encoder.finish()]);
        window.pre_present_notify();
        self.queue.present(frame);
        self.check()?;
        Ok(status)
    }

    fn draw(&mut self, texture: &w::Texture, vertices: &[Vertex]) -> Result<w::CommandEncoder> {
        let bytes: &[u8] = bytemuck::cast_slice(vertices);
        let len = bytes.len() as u64;
        if len > self.vertices.as_ref().map_or(0, w::Buffer::size) {
            let max = self.device.limits().max_buffer_size;
            ensure!(len <= max, "Zu viele Dreiecke für den Grafikpuffer");
            self.vertices = Some(self.device.create_buffer(&w::BufferDescriptor {
                label: Some("Dreiecke"),
                size: len.next_power_of_two().min(max),
                usage: w::BufferUsages::VERTEX | w::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let view = texture.create_view(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color::BLACK),
                        store: w::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some(buffer) = &self.vertices
                && !vertices.is_empty()
            {
                self.queue.write_buffer(buffer, 0, bytes);
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bindings, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..len));
                pass.draw(0..vertices.len() as u32, 0..1);
            }
        }
        self.check()?;
        Ok(encoder)
    }
}

#[cfg(target_os = "macos")]
impl Gpu {
    /// Gleicher Renderpfad wie im Fenster, mit anschließendem Auslesen nur für die Vorschau.
    pub fn snapshot<'a>(
        mut self,
        size: PhysicalSize<u32>,
        draw: impl FnOnce() -> &'a [Vertex],
    ) -> Result<Vec<u8>> {
        let PhysicalSize { width, height } = size;
        check_size(&self.device, width, height)?;
        let row = width * 4;
        let pitch = row.next_multiple_of(w::COPY_BYTES_PER_ROW_ALIGNMENT);
        let len = u64::from(pitch) * u64::from(height);
        ensure!(
            len <= self.device.limits().max_buffer_size,
            "Aufnahme für Grafikpuffer zu groß"
        );
        self.viewport(size);
        let image = self.device.create_texture(&w::TextureDescriptor {
            label: Some("Vorschau"),
            size: w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format: self.format,
            usage: w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::COPY_SRC,
            texture_binding_view_dimension: None,
            view_formats: &[],
        });
        let buffer = self.device.create_buffer(&w::BufferDescriptor {
            label: Some("Bilddaten"),
            size: len,
            usage: w::BufferUsages::COPY_DST | w::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.draw(&image, draw())?;
        encoder.copy_texture_to_buffer(
            image.as_image_copy(),
            w::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
            },
            image.size(),
        );
        self.queue.submit([encoder.finish()]);
        self.check()?;
        let (sender, receiver) = mpsc::channel();
        buffer.map_async(w::MapMode::Read, .., move |result| {
            let _ = sender.send(result);
        });
        self.device.poll(w::PollType::Wait {
            submission_index: None,
            timeout: Some(std::time::Duration::from_secs(30)),
        })?;
        self.check()?;
        receiver.try_recv()??;
        let data = buffer.get_mapped_range(..)?;
        let mut rgba = Vec::with_capacity(row as usize * height as usize);
        for line in data.chunks_exact(pitch as usize) {
            rgba.extend_from_slice(&line[..row as usize]);
        }
        Ok(rgba)
    }
}
