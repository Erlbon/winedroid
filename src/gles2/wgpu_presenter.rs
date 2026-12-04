use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::wgpu_backend::{shared_wgpu_device, WgpuDevice};

#[derive(Clone)]
pub(crate) struct DirectGpuFrame {
    pub(crate) texture: Arc<wgpu::Texture>,
    pub(crate) view: Arc<wgpu::TextureView>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

static DIRECT_PRESENT_ENABLED: AtomicBool = AtomicBool::new(false);
static NEXT_DIRECT_GEN: AtomicU64 = AtomicU64::new(1);
static LATEST_DIRECT_FRAME: Mutex<Option<DirectGpuFrame>> = Mutex::new(None);

pub(crate) struct DirectPresentGuard;

impl DirectPresentGuard {
    pub(crate) fn enable() -> Self {
        DIRECT_PRESENT_ENABLED.store(true, Ordering::Release);
        Self
    }
}

impl Drop for DirectPresentGuard {
    fn drop(&mut self) {
        DIRECT_PRESENT_ENABLED.store(false, Ordering::Release);
        if let Ok(mut slot) = LATEST_DIRECT_FRAME.lock() {
            *slot = None;
        }
    }
}

pub(crate) fn direct_present_enabled() -> bool {
    DIRECT_PRESENT_ENABLED.load(Ordering::Acquire)
}

pub(crate) fn publish_direct_frame(
    texture: Arc<wgpu::Texture>,
    view: Arc<wgpu::TextureView>,
    width: u32,
    height: u32,
) -> u64 {
    let generation = NEXT_DIRECT_GEN.fetch_add(1, Ordering::Relaxed);
    let frame = DirectGpuFrame {
        texture,
        view,
        width,
        height,
    };
    if let Ok(mut slot) = LATEST_DIRECT_FRAME.lock() {
        *slot = Some(frame);
    }
    generation
}

pub(crate) fn latest_direct_frame() -> Option<DirectGpuFrame> {
    LATEST_DIRECT_FRAME
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
}

pub(crate) fn readback_direct_frame_rgba(frame: &DirectGpuFrame) -> Arc<[u8]> {
    let Some(gpu) = shared_wgpu_device() else {
        return Arc::from([]);
    };
    let (w, h) = (frame.width, frame.height);
    if w == 0 || h == 0 {
        return Arc::from([]);
    }
    let unpadded_row = w * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded_row = (unpadded_row + align - 1) / align * align;
    let buf_size = u64::from(padded_row) * u64::from(h);
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("wd-direct-readback"),
        size: buf_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &frame.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    gpu.device.poll(wgpu::Maintain::Wait);
    let Ok(Ok(())) = rx.recv() else {
        return Arc::from(vec![0u8; (w as usize) * (h as usize) * 4]);
    };
    let mapped = slice.get_mapped_range();
    let row_bytes = unpadded_row as usize;
    let stride = padded_row as usize;
    let total = row_bytes * (h as usize);
    let mut out = vec![0u8; total];
    if stride == row_bytes {
        out.copy_from_slice(&mapped[..total]);
    } else {
        for y in 0..(h as usize) {
            let src = y * stride;
            let dst = y * row_bytes;
            out[dst..dst + row_bytes].copy_from_slice(&mapped[src..src + row_bytes]);
        }
    }
    drop(mapped);
    readback.unmap();
    Arc::from(out)
}

pub(crate) struct WgpuWindowPresenter {
    gpu: Arc<WgpuDevice>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    blit_bgl: wgpu::BindGroupLayout,
    blit_pipeline: wgpu::RenderPipeline,
    blit_sampler: wgpu::Sampler,
    cached_direct_bg: Option<(usize, wgpu::BindGroup)>,
    upload_tex: Option<(wgpu::Texture, wgpu::BindGroup, u32, u32)>,
    nav_tex: Option<(wgpu::Texture, wgpu::BindGroup, u32, u32)>,
    scratch_rgba: Vec<u8>,
}

impl WgpuWindowPresenter {
    pub(crate) fn try_new(
        window: Arc<winit::window::Window>,
        pixel_width: u32,
        pixel_height: u32,
    ) -> Option<Self> {
        let gpu = shared_wgpu_device()?;
        let surface = gpu.instance.create_surface(window).ok()?;
        let caps = surface.get_capabilities(&gpu.adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| caps.formats.first().copied())?;
        let alpha_mode = caps
            .alpha_modes
            .first()
            .copied()
            .unwrap_or(wgpu::CompositeAlphaMode::Opaque);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: pixel_width.max(1),
            height: pixel_height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&gpu.device, &config);

        let wgsl = "struct VsOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }\n\
            @vertex fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {\n\
              var pos = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));\n\
              var uv = array<vec2<f32>, 3>(vec2<f32>(0.0, 1.0), vec2<f32>(2.0, 1.0), vec2<f32>(0.0, -1.0));\n\
              var out: VsOut;\n\
              out.pos = vec4<f32>(pos[vid], 0.0, 1.0);\n\
              out.uv = uv[vid];\n\
              return out;\n\
            }\n\
            @group(0) @binding(0) var t_src: texture_2d<f32>;\n\
            @group(0) @binding(1) var s_src: sampler;\n\
            @fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {\n\
              let c = textureSample(t_src, s_src, in.uv);\n\
              return vec4<f32>(c.rgb, 1.0);\n\
            }\n";
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("wd-present-blit"),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
        let blit_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wd-present-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let pl = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("wd-present-pl"),
                bind_group_layouts: &[&blit_bgl],
                push_constant_ranges: &[],
            });
        let blit_pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("wd-present-pipe"),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });
        let blit_sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("wd-present-smp"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        Some(Self {
            gpu,
            surface,
            config,
            blit_bgl,
            blit_pipeline,
            blit_sampler,
            cached_direct_bg: None,
            upload_tex: None,
            nav_tex: None,
            scratch_rgba: Vec::new(),
        })
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.config.width != w || self.config.height != h {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.gpu.device, &self.config);
        }
    }

    pub(crate) fn present_direct_frame(
        &mut self,
        frame: &DirectGpuFrame,
        dst_viewport: [f32; 4],
        nav_strip: Option<(&[u32], u32, u32, [f32; 4])>,
    ) -> Result<(), String> {
        let view_ptr = Arc::as_ptr(&frame.view) as usize;
        if self
            .cached_direct_bg
            .as_ref()
            .map(|(ptr, _)| *ptr != view_ptr)
            .unwrap_or(true)
        {
            let bg = self
                .gpu
                .device
                .create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &self.blit_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&frame.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.blit_sampler),
                        },
                    ],
                });
            self.cached_direct_bg = Some((view_ptr, bg));
        }

        let nav_vp = if let Some((xrgb, nw, nh, vp)) = nav_strip {
            self.upload_xrgb_into_nav(nw, nh, xrgb);
            Some(vp)
        } else {
            None
        };

        let output = self.acquire_surface_texture()?;
        let dst_view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &dst_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.blit_pipeline);
            if let Some((_, bg)) = &self.cached_direct_bg {
                pass.set_viewport(
                    dst_viewport[0],
                    dst_viewport[1],
                    dst_viewport[2],
                    dst_viewport[3],
                    0.0,
                    1.0,
                );
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..3, 0..1);
            }
            if let (Some(vp), Some((_, bg, _, _))) = (nav_vp, &self.nav_tex) {
                pass.set_viewport(vp[0], vp[1], vp[2], vp[3], 0.0, 1.0);
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.gpu.queue.submit(Some(encoder.finish()));
        output.present();
        Ok(())
    }

    pub(crate) fn present_xrgb8888(
        &mut self,
        width: u32,
        height: u32,
        pixels_xrgb: &[u32],
    ) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.resize(width, height);
        self.upload_xrgb_into_main(width, height, pixels_xrgb);
        let output = self.acquire_surface_texture()?;
        let dst_view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &dst_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.blit_pipeline);
            if let Some((_, bg, _, _)) = &self.upload_tex {
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.gpu.queue.submit(Some(encoder.finish()));
        output.present();
        Ok(())
    }

    fn acquire_surface_texture(&mut self) -> Result<wgpu::SurfaceTexture, String> {
        match self.surface.get_current_texture() {
            Ok(tex) => Ok(tex),
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.surface.configure(&self.gpu.device, &self.config);
                self.surface
                    .get_current_texture()
                    .map_err(|e| format!("failed to acquire wgpu surface texture: {e}"))
            }
            Err(e) => Err(format!("failed to acquire wgpu surface texture: {e}")),
        }
    }

    fn upload_xrgb_into_main(&mut self, width: u32, height: u32, pixels_xrgb: &[u32]) {
        Self::convert_xrgb_to_rgba(pixels_xrgb, &mut self.scratch_rgba);
        let realloc = self
            .upload_tex
            .as_ref()
            .map(|(_, _, w, h)| *w != width || *h != height)
            .unwrap_or(true);
        if realloc {
            let (tex, bg) = self.create_rgba_upload_texture(width, height);
            self.upload_tex = Some((tex, bg, width, height));
        }
        if let Some((tex, _, _, _)) = &self.upload_tex {
            self.write_rgba_texture(tex, width, height);
        }
    }

    fn upload_xrgb_into_nav(&mut self, width: u32, height: u32, pixels_xrgb: &[u32]) {
        Self::convert_xrgb_to_rgba(pixels_xrgb, &mut self.scratch_rgba);
        let realloc = self
            .nav_tex
            .as_ref()
            .map(|(_, _, w, h)| *w != width || *h != height)
            .unwrap_or(true);
        if realloc {
            let (tex, bg) = self.create_rgba_upload_texture(width, height);
            self.nav_tex = Some((tex, bg, width, height));
        }
        if let Some((tex, _, _, _)) = &self.nav_tex {
            self.write_rgba_texture(tex, width, height);
        }
    }

    fn create_rgba_upload_texture(
        &self,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::BindGroup) {
        let tex = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("wd-present-upload"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let bg = self
            .gpu
            .device
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.blit_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.blit_sampler),
                    },
                ],
            });
        (tex, bg)
    }

    fn write_rgba_texture(&self, tex: &wgpu::Texture, width: u32, height: u32) {
        let expected = (width as usize) * (height as usize) * 4;
        if self.scratch_rgba.len() < expected {
            return;
        }
        self.gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.scratch_rgba[..expected],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    fn convert_xrgb_to_rgba(src: &[u32], dst: &mut Vec<u8>) {
        dst.clear();
        dst.reserve(src.len() * 4);
        for &px in src {
            dst.push(((px >> 16) & 0xFF) as u8);
            dst.push(((px >> 8) & 0xFF) as u8);
            dst.push((px & 0xFF) as u8);
            dst.push(255);
        }
    }
}
