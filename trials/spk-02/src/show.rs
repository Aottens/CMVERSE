//! Draws the clip with a slide over it in a window, changes the slide on command, and measures every refresh.
use crate::{
    report::Row,
    style,
    text::{read_stamp, stamp, Text},
    video::{self, wrap, Frame, Importer, Player},
    SLIDES,
};
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, ProtocolObject},
    AnyThread, DefinedClass,
};
use objc2_core_foundation::CGSize;
use objc2_foundation::{NSDefaultRunLoopMode, NSObjectProtocol, NSRunLoop};
use objc2_metal::{MTLCommandBuffer, MTLCommandQueue, MTLDrawable, MTLPixelFormat};
use objc2_quartz_core::*;
use std::{
    cell::RefCell,
    io::{Read, Write},
    os::unix::net::UnixStream,
    ptr::NonNull,
    sync::{atomic::Ordering::Relaxed, Arc, Mutex},
    time::{Duration, Instant},
};
use vello_cpu::kurbo::Rect;
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

const W: u32 = 1920;
const H: u32 = 1080;
const HZ: u64 = 60; // the display this trial ran on
const TARGET: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

#[derive(Clone)]
pub struct Args {
    clip: String,
    secs: f64,
    screens: usize,
    ndi: bool,
    ten_bit: bool,
    ahead: bool,
    depth: usize,
    commands: bool,
    jump: bool,
    drawables: usize,
    lead: f64,
    drain: bool,
    csv: String,
}

impl Args {
    pub fn parse(a: &[String]) -> Self {
        let get = |k: &str, d: &str| a.iter().find_map(|s| s.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
        let num = |k: &str, d: &str| get(k, d).parse::<usize>().unwrap();
        Args {
            clip: a[0].clone(),
            secs: num("secs", "20") as f64,
            screens: num("screens", "1"),
            ndi: num("ndi", "0") == 1,
            ten_bit: num("ten", "0") == 1,
            ahead: num("ahead", "1") == 1,
            depth: num("depth", "6"),
            commands: num("commands", "1") == 1,
            jump: num("jump", "0") == 1,
            drawables: num("drawables", "3"),
            lead: get("lead", "0").parse().unwrap(),
            drain: num("drain", "1") == 1,
            csv: get("csv", ""),
        }
    }
}

/// A slide that is drawn and uploaded, ready to be switched to.
struct Slide {
    id: u32,
    group: wgpu::BindGroup,
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipes: [wgpu::RenderPipeline; 2],
    layouts: [wgpu::BindGroupLayout; 2],
    sampler: wgpu::Sampler,
    period: f32,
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

impl Gpu {
    fn new() -> Self {
        let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(inst.request_adapter(&Default::default())).unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TEXTURE_FORMAT_16BIT_NORM,
            ..Default::default()
        }))
        .unwrap();
        println!("wgpu on {:?}", adapter.get_info().name);
        let sh = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layouts = [3, 2].map(|n| {
            let e: Vec<_> = (0..n)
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
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &e })
        });
        let pipes =
            [("video", None), ("slide", Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING))].map(|(entry, blend)| {
                let l = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: None,
                    bind_group_layouts: &[Some(&layouts[blend.is_some() as usize])],
                    immediate_size: 0,
                });
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: None,
                    layout: Some(&l),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                    vertex: wgpu::VertexState {
                        module: &sh,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &sh,
                        entry_point: Some(entry),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: TARGET,
                            blend,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                })
            });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let period = queue.get_timestamp_period();
        Self { device, queue, pipes, layouts, sampler, period }
    }

    fn group(&self, views: &[wgpu::TextureView]) -> wgpu::BindGroup {
        let mut e = vec![wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Sampler(&self.sampler) }];
        e.extend(views.iter().enumerate().map(|(i, v)| wgpu::BindGroupEntry {
            binding: i as u32 + 1,
            resource: wgpu::BindingResource::TextureView(v),
        }));
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layouts[2 - views.len()],
            entries: &e,
        })
    }

    fn picture(&self, usage: wgpu::TextureUsages, format: wgpu::TextureFormat) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// Breaks, fits, draws and uploads slide `id`; everything a jump to an unexpected slide has to wait for (ENG-04).
    fn slide(&self, text: &mut Text, id: u32) -> Slide {
        let bx = Rect::new(160.0, 100.0, 1760.0, 700.0);
        let st = style(120.0, false);
        let (l, size, _) = text.fit(SLIDES[id as usize % SLIDES.len()], &st, bx);
        let mut px = text.draw(&l, &st, size, bx, W as u16, H as u16);
        stamp(px.data_as_u8_slice_mut(), W as usize, 0, 8, id & 255);
        let t = self.picture(
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        self.queue.write_texture(
            t.as_image_copy(),
            px.data_as_u8_slice(),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(W * 4), rows_per_image: None },
            t.size(),
        );
        self.queue.submit([]); // starts the upload now and not with the next picture
        Slide { id: id & 255, group: self.group(&[t.create_view(&Default::default())]) }
    }
}

struct Shared {
    rows: Mutex<Vec<Row>>,
    go: Mutex<Option<(Slide, f64)>>,
    notes: Mutex<Vec<String>>,
    drains: Mutex<usize>,
}

struct Output {
    gpu: Arc<Gpu>,
    args: Args,
    shared: Arc<Shared>,
    player: Player,
    importer: Importer,
    next: Option<Frame>,
    video: Option<(u64, wgpu::BindGroup)>,
    slide: Option<Slide>,
    screens: Vec<wgpu::Texture>,
    ndi: Vec<wgpu::Buffer>,
    times: Vec<wgpu::QuerySet>,
    ticks: u64,
    last_target: f64,
    import_us: Vec<f64>,
    copies: usize,
    dry: usize,
    begun: f64,
}

impl Output {
    fn tick(&mut self, target: f64, drawable: Retained<ProtocolObject<dyn CAMetalDrawable>>) {
        let start = CACurrentMediaTime();
        if self.last_target == 0.0 {
            // Wait for a full queue, then the first refresh is frame 0.
            if self.player.waiting.load(Relaxed) < self.args.depth {
                return;
            }
            self.begun = target;
        } else {
            // Counting refreshes, not seconds: the display's clock leads, as in CM-NDItoSDI.
            // ponytail: whole frame rates only; 23.976 and 29.97 need a fraction here.
            self.ticks += ((target - self.last_target) * HZ as f64).round().max(0.0) as u64;
        }
        self.last_target = target;
        let want = self.ticks * self.player.fps / HZ;
        loop {
            if self.next.is_none() {
                self.next = self.player.rx.try_recv().ok();
                if self.next.is_some() {
                    self.player.waiting.fetch_sub(1, Relaxed);
                }
            }
            match &self.next {
                Some(f) if f.index <= want => {
                    let f = self.next.take().unwrap();
                    let t = Instant::now();
                    let (views, same) = self.importer.import(&self.gpu.device, &f.pixels, self.args.ten_bit);
                    self.video = Some((f.index, self.gpu.group(&views)));
                    self.import_us.push(t.elapsed().as_secs_f64() * 1e6);
                    self.copies += !same as usize;
                }
                Some(_) => break,
                None => {
                    self.dry += 1;
                    break;
                }
            }
        }
        let mut row = Row {
            target,
            start,
            ticks: self.ticks,
            want,
            queue: self.player.waiting.load(Relaxed),
            ..Default::default()
        };
        if let Some((s, sent)) = self.shared.go.lock().unwrap().take() {
            self.slide = Some(s);
            row.sent = sent;
        }
        row.slide_want = self.slide.as_ref().map_or(0, |s| s.id);

        let g = &*self.gpu;
        let pic = wrap(
            &g.device,
            drawable.texture(),
            TARGET,
            W,
            H,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            None,
        );
        let mut enc = g.device.create_command_encoder(&Default::default());
        // Resolved two refreshes later: in its own command buffer Metal has not written the end time yet (it reads 0).
        let n = self.shared.rows.lock().unwrap().len();
        let (times, done) = (&self.times[n % 4], &self.times[(n + 2) % 4]);
        for (i, t) in self.screens.iter().chain([&pic]).enumerate() {
            let view = t.create_view(&Default::default());
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                timestamp_writes: (i == 0 || i == self.screens.len()).then(|| wgpu::RenderPassTimestampWrites {
                    query_set: times,
                    beginning_of_pass_write_index: (i == 0).then_some(0),
                    end_of_pass_write_index: (i == self.screens.len()).then_some(1),
                }),
                ..Default::default()
            });
            let groups = [self.video.as_ref().map(|v| &v.1), self.slide.as_ref().map(|s| &s.group)];
            for (pipe, group) in g.pipes.iter().zip(groups) {
                if let Some(b) = group {
                    p.set_pipeline(pipe);
                    p.set_bind_group(0, b, &[]);
                    p.draw(0..3, 0..1);
                }
            }
        }
        // Four rows of the very picture that goes to the display: two of the slide's stamp, two of the video's.
        let line = W as u64 * 4;
        let back = g.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: line * 4 + 256,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let q = g.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        for (i, y) in [8, 24, H - 64 + 8, H - 64 + 24].into_iter().enumerate() {
            let mut from = pic.as_image_copy();
            from.origin.y = y;
            enc.copy_texture_to_buffer(
                from,
                wgpu::TexelCopyBufferInfo {
                    buffer: &back,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: i as u64 * line,
                        bytes_per_row: Some(line as u32),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d { width: W, height: 1, depth_or_array_layers: 1 },
            );
        }
        enc.resolve_query_set(done, 0..2, &q, 0);
        enc.copy_buffer_to_buffer(&q, 0, &back, line * 4, 16);
        // What NDI would need: the whole picture in memory.
        let ndi = self.ndi.pop();
        if let (Some(b), Some(t)) = (&ndi, self.screens.first()) {
            enc.copy_texture_to_buffer(
                t.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: b,
                    layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(W * 4), rows_per_image: None },
                },
                t.size(),
            );
        }
        g.queue.submit([enc.finish()]);

        // wgpu cannot say when a picture was shown, so the drawable is presented with a command buffer of our own.
        let sh = self.shared.clone();
        let shown = block2::RcBlock::new(move |d: NonNull<ProtocolObject<dyn MTLDrawable>>| {
            if let Some(r) = sh.rows.lock().unwrap().get_mut(n) {
                r.shown = unsafe { d.as_ref() }.presentedTime();
            }
        });
        unsafe {
            let hal = g.queue.as_hal::<wgpu::hal::api::Metal>().unwrap();
            let cb = hal.as_raw().commandBuffer().unwrap();
            drawable.addPresentedHandler(&*shown as *const _ as *mut _);
            cb.presentDrawable(ProtocolObject::from_ref(&*drawable));
            cb.commit();
        }
        row.committed = CACurrentMediaTime();
        self.shared.rows.lock().unwrap().push(row);

        let (sh, b, period) = (self.shared.clone(), back.clone(), g.period as f64);
        back.map_async(wgpu::MapMode::Read, .., move |r| {
            r.unwrap();
            let d = b.get_mapped_range(..).unwrap();
            let l = |i: usize| &d[i * line as usize..][..line as usize];
            let t: &[u64] = bytemuck::cast_slice(&d[4 * line as usize..][..16]);
            let mut rows = sh.rows.lock().unwrap();
            if let Some(r) = rows.get_mut(n) {
                r.slide = read_stamp(l(0), l(1), 8);
                r.frame = read_stamp(l(2), l(3), 12);
            }
            if let Some(r) = n.checked_sub(2).and_then(|n| rows.get_mut(n)) {
                r.gpu_us = t[1].saturating_sub(t[0]) as f64 * period / 1e3;
            }
        });
        if let Some(b) = ndi {
            let b2 = b.clone();
            b.map_async(wgpu::MapMode::Read, .., move |r| {
                r.unwrap();
                std::hint::black_box(b2.get_mapped_range(..).unwrap().to_vec());
                b2.unmap();
            });
            self.ndi.insert(0, b);
        }
        g.device.poll(wgpu::PollType::Poll).unwrap();
        if target - self.begun > self.args.secs {
            self.finish()
        }
    }

    fn finish(&mut self) -> ! {
        std::thread::sleep(Duration::from_millis(200));
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let rows = self.shared.rows.lock().unwrap().clone();
        crate::report::report(&rows, &self.args.csv, self.player.fps, self.player.frames, HZ);
        self.import_us.sort_by(f64::total_cmp);
        println!(
            "import       median {:.0} µs, 95% {:.0} µs for {} pictures; on other memory than the decoder's: {}",
            self.import_us[self.import_us.len() / 2],
            self.import_us[self.import_us.len() * 95 / 100],
            self.import_us.len(),
            self.copies
        );
        println!(
            "decoder      longest wait at the seam {:.1} ms, elsewhere {:.1} ms; refreshes with an empty queue {}",
            self.player.seam_us.load(Relaxed) as f64 / 1e3,
            self.player.other_us.load(Relaxed) as f64 / 1e3,
            self.dry
        );
        println!("queue drained {} times", self.shared.drains.lock().unwrap());
        for n in self.shared.notes.lock().unwrap().iter() {
            println!("{n}");
        }
        let mut u: libc::rusage = unsafe { std::mem::zeroed() };
        unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
        let cpu = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
        let mut i: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
        unsafe { libc::proc_pid_rusage(std::process::id() as i32, libc::RUSAGE_INFO_V4, &mut i as *mut _ as *mut _) };
        println!(
            "this process {:.1} % of one core, {} MB, at most {} MB",
            (cpu(u.ru_utime) + cpu(u.ru_stime)) / (self.args.secs + 1.0) * 100.0,
            i.ri_phys_footprint >> 20,
            i.ri_lifetime_max_phys_footprint >> 20
        );
        std::process::exit(0)
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = RefCell<Output>]
    struct Ticker;
    unsafe impl NSObjectProtocol for Ticker {}
    unsafe impl CAMetalDisplayLinkDelegate for Ticker {
        #[unsafe(method(metalDisplayLink:needsUpdate:))]
        fn tick(&self, _link: &CAMetalDisplayLink, update: &CAMetalDisplayLinkUpdate) {
            self.ivars().borrow_mut().tick(update.targetPresentationTimestamp(), update.drawable());
        }
    }
);

struct Move<T>(T);
// SAFETY: the layer is made on the main thread and from then on used by the drawing thread only.
unsafe impl<T> Send for Move<T> {}

/// Commands as the daemon would send them, over a socket; a second thread hands a ready slide to the drawing thread.
fn commands(args: &Args, gpu: Arc<Gpu>, shared: Arc<Shared>) {
    let (mut tx, mut rx) = UnixStream::pair().unwrap();
    let jump = args.jump;
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(2));
        let mut r = 0x9E3779B97F4A7C15u64;
        loop {
            // 150 to 400 ms apart, so a command falls anywhere between two refreshes.
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            std::thread::sleep(Duration::from_micros(150_000 + r % 250_000));
            tx.write_all(&CACurrentMediaTime().to_le_bytes()).unwrap();
        }
    });
    std::thread::spawn(move || {
        let mut text = Text::new();
        let mut id = 1;
        let mut next = Some(gpu.slide(&mut text, id));
        let (mut b, mut took) = ([0u8; 8], Vec::new());
        while rx.read_exact(&mut b).is_ok() {
            let t = Instant::now();
            let s = if jump { gpu.slide(&mut text, id) } else { next.take().unwrap() };
            if jump {
                took.push(t.elapsed().as_secs_f64() * 1e3);
            }
            *shared.go.lock().unwrap() = Some((s, f64::from_le_bytes(b)));
            id += 1;
            if !jump {
                // the next one is made ready once this one is on its way (ENG-04)
                let t = Instant::now();
                next = Some(gpu.slide(&mut text, id));
                took.push(t.elapsed().as_secs_f64() * 1e3);
            }
            let max = took.iter().copied().fold(0.0, f64::max);
            *shared.notes.lock().unwrap() = vec![format!(
                "slide        break, fit, draw, upload: mean {:.1} ms, longest {max:.1} ms",
                took.iter().sum::<f64>() / took.len() as f64
            )];
        }
    });
}

/// The other way to keep time: no display link, but wake `lead` ms before each refresh and draw with what is true then.
fn late(out: &mut Output, layer: &CAMetalLayer) -> ! {
    let (step, lead) = (1.0 / HZ as f64, out.args.lead / 1e3);
    let mut refresh = CACurrentMediaTime() + step;
    let mut drained = 0;
    loop {
        // When the system shows a picture one refresh late, every later one waits behind it and Go stays slower for
        // good. One refresh without a new picture empties that queue; the glass does not stand still.
        // ponytail: one refresh after the target is the least seen in a window; full screen may do 0. Drains at once; at a
        // change of slide nobody would see the skipped video frame.
        if out.args.drain {
            let rows = out.shared.rows.lock().unwrap();
            let late: Vec<_> =
                rows.iter().skip(drained).filter(|r| r.shown > 0.0).map(|r| r.shown - r.target > 1.5 * step).collect();
            if late.len() >= 12 && late.iter().rev().take(6).all(|&l| l) {
                drained = rows.len();
                *out.shared.drains.lock().unwrap() += 1;
                refresh += step;
            }
        }
        // The display's own clock, from the last picture known to be shown.
        if let Some(r) = out.shared.rows.lock().unwrap().iter().rev().take(8).find(|r| r.shown > 0.0) {
            refresh = r.shown + ((refresh - r.shown) / step).round() * step;
        }
        refresh += step;
        while refresh - lead < CACurrentMediaTime() {
            refresh += step
        }
        // A sleep ends up to 5 ms late on an ordinary thread and a fraction of that on this one; the rest is waited out.
        std::thread::sleep(Duration::from_secs_f64((refresh - lead - 0.001 - CACurrentMediaTime()).max(0.0)));
        while CACurrentMediaTime() < refresh - lead {
            std::hint::spin_loop()
        }
        objc2::rc::autoreleasepool(|_| {
            if let Some(d) = layer.nextDrawable() {
                out.tick(refresh, d)
            }
        });
    }
}

struct App {
    args: Args,
    window: Option<winit::window::Window>,
}

impl winit::application::ApplicationHandler for App {
    fn window_event(
        &mut self,
        _: &winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        e: winit::event::WindowEvent,
    ) {
        if let winit::event::WindowEvent::CloseRequested = e {
            std::process::exit(1)
        }
    }

    fn resumed(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        // Small, in a corner, in front without taking the keyboard: a covered window gets no present times.
        let w = el
            .create_window(
                winit::window::Window::default_attributes()
                    .with_title("SPK-02 trial")
                    .with_active(false)
                    .with_resizable(false)
                    .with_window_level(winit::window::WindowLevel::AlwaysOnTop)
                    .with_position(winit::dpi::LogicalPosition::new(40, 60))
                    .with_inner_size(winit::dpi::PhysicalSize::new(W, H)),
            )
            .unwrap();
        println!("window {:?} at scale {}", w.inner_size(), w.scale_factor());
        let RawWindowHandle::AppKit(h) = w.window_handle().unwrap().as_raw() else { panic!() };
        let gpu = Arc::new(Gpu::new());
        let layer = CAMetalLayer::new();
        let device = unsafe { gpu.device.as_hal::<wgpu::hal::api::Metal>() }.unwrap().raw_device().clone();
        layer.setDevice(Some(&device));
        layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        layer.setFramebufferOnly(false); // the stamps are read back from it
        layer.setDrawableSize(CGSize::new(W as f64, H as f64));
        layer.setContentsScale(w.scale_factor());
        layer.setMaximumDrawableCount(self.args.drawables);
        unsafe {
            let view = &*(h.ns_view.as_ptr() as *const AnyObject);
            let _: () = msg_send![view, setLayer: &*layer];
            let _: () = msg_send![view, setWantsLayer: true];
        }
        self.window = Some(w);

        let shared = Arc::new(Shared {
            rows: Mutex::default(),
            go: Mutex::default(),
            notes: Mutex::default(),
            drains: Mutex::default(),
        });
        if self.args.commands {
            commands(&self.args, gpu.clone(), shared.clone())
        }
        let (args, layer) = (self.args.clone(), Move((layer, device)));
        std::thread::Builder::new()
            .name("draw".into())
            .spawn(move || {
                let moved = layer; // whole, so that it is the wrapper that moves here
                let Move((layer, device)) = moved;
                unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) };
                let player = video::open(&args.clip, args.ten_bit, args.ahead, args.depth);
                println!("{}: {} fps, {} frames", args.clip.rsplit('/').next().unwrap(), player.fps, player.frames);
                use wgpu::{BufferUsages as B, TextureUsages as T};
                let screens =
                    (1..args.screens).map(|_| gpu.picture(T::RENDER_ATTACHMENT | T::COPY_SRC, TARGET)).collect();
                let ndi = (0..if args.ndi { 4 } else { 0 })
                    .map(|_| {
                        gpu.device.create_buffer(&wgpu::BufferDescriptor {
                            label: None,
                            size: (W * H * 4) as u64,
                            usage: B::COPY_DST | B::MAP_READ,
                            mapped_at_creation: false,
                        })
                    })
                    .collect();
                let times = (0..4)
                    .map(|_| {
                        gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
                            label: None,
                            ty: wgpu::QueryType::Timestamp,
                            count: 2,
                        })
                    })
                    .collect();
                let slide = Some(gpu.slide(&mut Text::new(), 0));
                let mut out = Output {
                    importer: Importer::new(&device),
                    gpu,
                    args,
                    shared,
                    player,
                    next: None,
                    video: None,
                    slide,
                    screens,
                    ndi,
                    times,
                    ticks: 0,
                    last_target: 0.0,
                    import_us: vec![],
                    copies: 0,
                    dry: 0,
                    begun: 0.0,
                };
                if out.args.lead > 0.0 {
                    late(&mut out, &layer)
                }
                let me = Ticker::alloc().set_ivars(RefCell::new(out));
                let me: Retained<Ticker> = unsafe { msg_send![super(me), init] };
                let link = CAMetalDisplayLink::initWithMetalLayer(CAMetalDisplayLink::alloc(), &layer);
                link.setDelegate(Some(ProtocolObject::from_ref(&*me)));
                link.setPreferredFrameLatency(1.0);
                link.setPreferredFrameRateRange(CAFrameRateRange {
                    minimum: HZ as f32,
                    maximum: HZ as f32,
                    preferred: HZ as f32,
                });
                unsafe { link.addToRunLoop_forMode(&NSRunLoop::currentRunLoop(), NSDefaultRunLoopMode) };
                NSRunLoop::currentRunLoop().run();
            })
            .unwrap();
    }
}

pub fn run(args: Args) {
    let el = winit::event_loop::EventLoop::builder()
        .with_activation_policy(ActivationPolicy::Accessory)
        .with_activate_ignoring_other_apps(false)
        .build()
        .unwrap();
    el.run_app(&mut App { args, window: None }).unwrap();
}
