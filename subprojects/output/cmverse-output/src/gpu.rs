//! Draws screens onto a display's texture: pictures lie over each other, a route takes a part of the screen to a place on
//! the output (OUT-01), and nothing is changed in the colours (OUT-05). Everything stays in sRGB-encoded values: Unorm
//! formats, no linear blending, premultiplied alpha.

use std::cell::RefCell;
use std::sync::Arc;

use cmverse_draw::Drawing;
use thiserror::Error;

/// A rectangle in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub fn holds(&self, (x, y): (f64, f64)) -> bool {
        let (left, top) = (f64::from(self.x), f64::from(self.y));
        left <= x && x < left + f64::from(self.w) && top <= y && y < top + f64::from(self.h)
    }
}

/// Which part of a screen of `screen` pixels goes to which place on the output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Route {
    pub screen: (u32, u32),
    pub part: Area,
    pub place: Area,
}

impl Route {
    /// The whole screen, as large as fits, in the middle, on whole pixels.
    pub fn whole(screen: (u32, u32), output: (u32, u32)) -> Route {
        let (sw, sh) = (screen.0.max(1) as f32, screen.1.max(1) as f32);
        let (ow, oh) = (output.0 as f32, output.1 as f32);
        let scale = (ow / sw).min(oh / sh);
        let (w, h) = ((sw * scale).round(), (sh * scale).round());
        Route {
            screen,
            part: Area {
                x: 0.0,
                y: 0.0,
                w: sw,
                h: sh,
            },
            place: Area {
                x: ((ow - w) / 2.0).round(),
                y: ((oh - h) / 2.0).round(),
                w,
                h,
            },
        }
    }
}

impl Route {
    /// A route of the contract (OUT-01): its `part` of a screen of `screen` pixels, fitted in its `place` of an output
    /// that was made for `declared` pixels. That output as a whole is then scaled to the `actual` pixels of the display:
    /// in its shape, as large as fits, in the middle, with black around it.
    pub fn of(
        route: &cmverse_core::Route,
        screen: (u32, u32),
        declared: (u32, u32),
        actual: (u32, u32),
    ) -> Route {
        let declared = if declared.0 == 0 || declared.1 == 0 {
            actual
        } else {
            declared
        };
        let (sw, sh) = (screen.0.max(1) as f32, screen.1.max(1) as f32);
        let part = route.part.as_ref().map_or(
            Area {
                x: 0.0,
                y: 0.0,
                w: sw,
                h: sh,
            },
            |p| Area {
                x: p.x * sw,
                y: p.y * sh,
                w: p.w * sw,
                h: p.h * sh,
            },
        );
        let (dw, dh) = (declared.0 as f32, declared.1 as f32);
        let area = route.place.as_ref().map_or(
            Area {
                x: 0.0,
                y: 0.0,
                w: dw,
                h: dh,
            },
            |p| Area {
                x: p.x,
                y: p.y,
                w: p.w,
                h: p.h,
            },
        );
        let fit = Route::whole(
            (part.w.round() as u32, part.h.round() as u32),
            (area.w.round() as u32, area.h.round() as u32),
        )
        .place;
        let all = Route::whole(declared, actual).place;
        let (kx, ky) = (all.w / dw, all.h / dh);
        Route {
            screen,
            part,
            place: Area {
                x: all.x + (area.x + fit.x) * kx,
                y: all.y + (area.y + fit.y) * ky,
                w: fit.w * kx,
                h: fit.h * ky,
            },
        }
    }
}

/// What went wrong, in words for the operator.
#[derive(Debug, Error)]
pub enum Fault {
    #[error("This computer has no graphics card that CMVERSE can use: {0}")]
    NoGpu(String),
    #[error("A picture without a size cannot be shown.")]
    Empty,
    #[error("The picture is too large for the graphics card: {width} × {height}, and it holds {limit} at most.")]
    TooLarge { width: u32, height: u32, limit: u32 },
    #[error("The picture is not complete: its size asks for {wanted} bytes and it has {got}.")]
    Incomplete { wanted: usize, got: usize },
    #[error("The graphics card could not hand over the picture: {0}")]
    Read(String),
    #[error("The graphics card refused the picture: {0}.")]
    Refused(String),
}

thread_local! {
    /// The first thing that went wrong in the GPU on this thread since it was last asked.
    static FAULT: RefCell<Option<String>> = const { RefCell::new(None) };
}

const SHADER: &str = "
struct V { @builtin(position) p: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
  let c = vec2f(f32((i << 1) & 2), f32(i & 2));
  return V(vec4f(c * vec2f(2, -2) + vec2f(-1, 1), 0, 1), c);
}
@group(0) @binding(0) var s: sampler;
@group(0) @binding(1) var a: texture_2d<f32>;
@group(0) @binding(2) var b: texture_2d<f32>;
@fragment fn video(v: V) -> @location(0) vec4f {
  let y = (textureSample(a, s, v.uv).r * 255 - 16) / 219;
  let c = (textureSample(b, s, v.uv).rg * 255 - 128) / 224;
  return vec4f(y + 1.5748 * c.y, y - 0.1873 * c.x - 0.4681 * c.y, y + 1.8556 * c.x, 1);
}
@fragment fn slide(v: V) -> @location(0) vec4f { return textureSample(a, s, v.uv); }
";

const TARGET: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

/// Something that can be drawn over a screen: a slide, or a frame of video.
#[derive(Clone)]
pub struct Picture {
    group: wgpu::BindGroup,
    video: bool,
    /// The pixels it was drawn at; (0, 0) for video, which has the size of the screen it lies under.
    pub size: (u32, u32),
}

impl Picture {
    /// The size of the screen this picture is of, or `fallback` when it has none of its own.
    pub fn screen(this: Option<&Picture>, fallback: (u32, u32)) -> (u32, u32) {
        this.map(|p| p.size)
            .filter(|s| s.0 > 0 && s.1 > 0)
            .unwrap_or(fallback)
    }
}

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pipes: [wgpu::RenderPipeline; 2],
    layouts: [wgpu::BindGroupLayout; 2],
    sampler: wgpu::Sampler,
    limit: u32,
}

impl Gpu {
    pub fn new() -> Result<Gpu, Fault> {
        let no = |e: &dyn std::fmt::Display| Fault::NoGpu(e.to_string());
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| no(&e))?;
        let limits = adapter.limits();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: limits.clone(),
            ..Default::default()
        }))
        .map_err(|e| no(&e))?;
        // wgpu panics on an error nobody asked for; here it is kept for the thread whose call made it (the handler runs
        // on that thread, and the painter and every feed have a thread of their own), and its user says it once.
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| {
            let _ = FAULT.try_with(|f| {
                if let Ok(mut f) = f.try_borrow_mut() {
                    f.get_or_insert_with(|| e.to_string());
                }
            });
        }));
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layouts = [3, 2].map(|n| {
            let entries: Vec<_> = (0..n)
                .map(|i| wgpu::BindGroupLayoutEntry {
                    binding: i,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: if i == 0 {
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
                    } else {
                        wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        }
                    },
                })
                .collect();
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &entries,
            })
        });
        let pipes = [
            ("video", None),
            (
                "slide",
                Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ),
        ]
        .iter()
        .zip(&layouts)
        .map(|(&(entry, blend), layout)| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(layout)],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&layout),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: TARGET,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
            })
        })
        .collect::<Vec<_>>();
        let pipes: [wgpu::RenderPipeline; 2] = pipes.try_into().map_err(|_| no(&"no pipelines"))?;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let limit = limits.max_texture_dimension_2d;
        Ok(Gpu {
            device,
            queue,
            pipes,
            layouts,
            sampler,
            limit,
        })
    }

    /// The largest side of a texture the card holds.
    pub fn limit(&self) -> u32 {
        self.limit
    }

    /// The first thing that went wrong inside the GPU, in a call of this thread, since it was last asked.
    pub fn fault(&self) -> Option<String> {
        FAULT.try_with(|f| f.try_borrow_mut().ok()?.take()).ok()?
    }

    fn group(&self, views: &[&wgpu::TextureView]) -> wgpu::BindGroup {
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Sampler(&self.sampler),
        }];
        entries.extend(
            views
                .iter()
                .zip(1..)
                .map(|(v, binding)| wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::TextureView(v),
                }),
        );
        // The layout with two views is the video's, the other one the slide's.
        let [video, slide] = &self.layouts;
        let layout = if views.len() == 2 { video } else { slide };
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &entries,
        })
    }

    /// Uploads a slide: premultiplied RGBA, sRGB.
    pub fn picture(&self, drawing: &Drawing) -> Result<Picture, Fault> {
        let (width, height) = (u32::from(drawing.width), u32::from(drawing.height));
        if width == 0 || height == 0 {
            return Err(Fault::Empty);
        }
        if width.max(height) > self.limit {
            return Err(Fault::TooLarge {
                width,
                height,
                limit: self.limit,
            });
        }
        let wanted = width as usize * height as usize * 4;
        if drawing.pixels.len() != wanted {
            return Err(Fault::Incomplete {
                wanted,
                got: drawing.pixels.len(),
            });
        }
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.queue.write_texture(
            texture.as_image_copy(),
            &drawing.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            size,
        );
        // Starts the upload now and not with the next picture.
        self.queue.submit([]);
        let picture = Picture {
            group: self.group(&[&texture.create_view(&Default::default())]),
            video: false,
            size: (width, height),
        };
        // A slide the card refused is never shown.
        match self.fault() {
            Some(why) => Err(Fault::Refused(why)),
            None => Ok(picture),
        }
    }

    /// A frame of video as the luma and the chroma plane of NV12 (BT.709, video range).
    pub fn video(&self, planes: [wgpu::TextureView; 2]) -> Picture {
        let [y, uv] = &planes;
        Picture {
            group: self.group(&[y, uv]),
            video: true,
            size: (0, 0),
        }
    }

    /// A texture a screen can be drawn on and read from.
    pub fn target(&self, (width, height): (u32, u32)) -> Result<wgpu::Texture, Fault> {
        if width == 0 || height == 0 {
            return Err(Fault::Empty);
        }
        if width.max(height) > self.limit {
            return Err(Fault::TooLarge {
                width,
                height,
                limit: self.limit,
            });
        }
        Ok(self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        }))
    }

    /// One pass: opaque black, then each picture over the one before it, through the route.
    pub fn draw(&self, texture: &wgpu::Texture, route: &Route, pictures: &[&Picture]) {
        self.draw_routes(texture, &[(*route, pictures)]);
    }

    /// One pass for a picture made of several routes: opaque black once, then each route's pictures through its own
    /// viewport and scissor. A route without pictures stays black; a later route lies over an earlier one.
    pub fn draw_routes(&self, texture: &wgpu::Texture, routes: &[(Route, &[&Picture])]) {
        let (tw, th) = (texture.width() as f32, texture.height() as f32);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let view = texture.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            for (route, pictures) in routes {
                let (part, place) = (route.part, route.place);
                let (sw, sh) = (route.screen.0 as f32, route.screen.1 as f32);
                // The viewport is the whole screen, stretched so that `part` lies on `place`; the scissor keeps what is
                // outside `place` untouched.
                let (x0, y0) = (place.x.max(0.0), place.y.max(0.0));
                let (x1, y1) = ((place.x + place.w).min(tw), (place.y + place.h).min(th));
                let drawable =
                    part.w > 0.0 && part.h > 0.0 && sw > 0.0 && sh > 0.0 && x1 > x0 && y1 > y0;
                if !drawable {
                    continue;
                }
                let (kx, ky) = (place.w / part.w, place.h / part.h);
                pass.set_viewport(
                    place.x - part.x * kx,
                    place.y - part.y * ky,
                    sw * kx,
                    sh * ky,
                    0.0,
                    1.0,
                );
                pass.set_scissor_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
                let [video, slide] = &self.pipes;
                for p in *pictures {
                    pass.set_pipeline(if p.video { video } else { slide });
                    pass.set_bind_group(0, &p.group, &[]);
                    pass.draw(0..3, 0..1);
                }
            }
        }
        self.queue.submit([encoder.finish()]);
    }

    /// The pixels of a target as RGBA, rows without padding.
    pub fn read(&self, texture: &wgpu::Texture) -> Result<Vec<u8>, Fault> {
        let (w, h) = (texture.width(), texture.height());
        let row = w * 4;
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(padded) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        let (done, ready) = std::sync::mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = done.send(r);
        });
        let read = |e: &dyn std::fmt::Display| Fault::Read(e.to_string());
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| read(&e))?;
        ready.recv().map_err(|e| read(&e))?.map_err(|e| read(&e))?;
        let mapped = buffer.get_mapped_range(..).map_err(|e| read(&e))?;
        let mut out = Vec::with_capacity(row as usize * h as usize);
        for line in mapped.chunks(padded as usize) {
            let line = line.get(..row as usize).unwrap_or_default();
            for &[b, g, r, a] in line.as_chunks::<4>().0 {
                out.extend([r, g, b, a]);
            }
        }
        Ok(out)
    }

    /// A screen as it would be on an output of `size`, in memory.
    pub fn to_memory(
        &self,
        size: (u32, u32),
        route: &Route,
        pictures: &[&Picture],
    ) -> Result<Vec<u8>, Fault> {
        let target = self.target(size)?;
        self.draw(&target, route, pictures);
        self.read(&target)
    }
}
