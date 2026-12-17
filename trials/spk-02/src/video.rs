//! The piece that is per system: a file in, decoded pictures out, over and over, each wrapped for wgpu without a copy.
use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_av_foundation::*;
use objc2_core_foundation::CFRetained;
use objc2_core_video::*;
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};
use objc2_metal::{MTLDevice, MTLPixelFormat, MTLTexture, MTLTextureType};
use std::ptr::{null_mut, NonNull};
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed},
    mpsc::{sync_channel, Receiver},
    Arc,
};
use std::time::Instant;

pub struct Frame {
    /// Counted from the first frame of the first time round.
    pub index: u64,
    pub pixels: CFRetained<CVPixelBuffer>,
}
// SAFETY: a CVPixelBuffer may be used from any thread; nobody writes to it once it is decoded.
unsafe impl Send for Frame {}

pub struct Player {
    pub rx: Receiver<Frame>,
    pub fps: u64,
    pub frames: u64,
    pub waiting: Arc<AtomicUsize>,
    /// The longest wait for a picture at the seam and elsewhere, in µs.
    pub seam_us: Arc<AtomicU64>,
    pub other_us: Arc<AtomicU64>,
}

struct Track(Retained<AVAsset>, Retained<AVAssetTrack>, bool);
// SAFETY: moved to the decoding thread once and used there only.
unsafe impl Send for Track {}

impl Track {
    /// A reader goes through the file once, so each time round gets a new one.
    fn reader(&self) -> (Retained<AVAssetReader>, Retained<AVAssetReaderTrackOutput>) {
        let format = if self.2 {
            kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
        } else {
            kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        };
        unsafe {
            let key: &NSString = &*(kCVPixelBufferPixelFormatTypeKey as *const _ as *const NSString);
            let metal: &NSString = &*(kCVPixelBufferMetalCompatibilityKey as *const _ as *const NSString);
            let (f, yes) = (NSNumber::new_u32(format), NSNumber::new_bool(true));
            let set: Retained<NSDictionary<NSString, AnyObject>> =
                NSDictionary::from_slices(&[key, metal], &[f.as_ref() as &AnyObject, yes.as_ref()]);
            let r = AVAssetReader::assetReaderWithAsset_error(&self.0).unwrap();
            let o = AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(&self.1, Some(&set));
            o.setAlwaysCopiesSampleData(false);
            r.addOutput(&o);
            assert!(r.startReading());
            (r, o)
        }
    }
}

/// `ahead`: the next time round is opened while this one still plays.
pub fn open(path: &str, ten_bit: bool, ahead: bool, depth: usize) -> Player {
    let (track, fps, frames) = unsafe {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let asset = AVAsset::assetWithURL(&url);
        #[allow(deprecated)]
        let t = asset.tracksWithMediaType(AVMediaTypeVideo.unwrap()).firstObject().expect("no video");
        let fps = t.nominalFrameRate().round() as u64;
        let d = t.timeRange().duration;
        (Track(asset, t, ten_bit), fps, (d.value as f64 / d.timescale as f64 * fps as f64).round() as u64)
    };
    let (tx, rx) = sync_channel(depth);
    let (waiting, seam_us, other_us) =
        (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let (w, s, o) = (waiting.clone(), seam_us.clone(), other_us.clone());
    std::thread::spawn(move || {
        let track = track;
        let mut next = ahead.then(|| track.reader());
        for round in 0.. {
            let mut first = true;
            let mut asked = Instant::now();
            let (_reader, out) = next.take().unwrap_or_else(|| track.reader());
            if ahead {
                next = Some(track.reader());
            }
            while let Some(sample) = unsafe { out.copyNextSampleBuffer() } {
                let Some(pixels) = (unsafe { sample.image_buffer() }) else { continue };
                let at = unsafe { sample.presentation_time_stamp() };
                let n = (at.value as f64 / at.timescale as f64 * fps as f64).round() as u64;
                if round > 0 || !first {
                    if first { &s } else { &o }.fetch_max(asked.elapsed().as_micros() as u64, Relaxed);
                }
                first = false;
                w.fetch_add(1, Relaxed);
                if tx.send(Frame { index: round * frames + n, pixels }).is_err() {
                    return;
                }
                asked = Instant::now();
            }
        }
    });
    Player { rx, fps, frames, waiting, seam_us, other_us }
}

pub struct Importer(CFRetained<CVMetalTextureCache>);

struct Keep(#[allow(dead_code)] CFRetained<CVMetalTexture>, #[allow(dead_code)] CFRetained<CVPixelBuffer>);
// SAFETY: only dropped, and releasing a Core Foundation object is allowed on any thread.
unsafe impl Send for Keep {}
unsafe impl Sync for Keep {}

impl Importer {
    pub fn new(device: &ProtocolObject<dyn MTLDevice>) -> Self {
        let mut p = null_mut();
        let r = unsafe { CVMetalTextureCache::create(None, None, device, None, NonNull::from(&mut p)) };
        assert_eq!(r, 0);
        Self(unsafe { CFRetained::from_raw(NonNull::new(p).unwrap()) })
    }

    /// Both planes as wgpu textures on the memory the decoder wrote; true when that is proven by the IOSurface.
    pub fn import(
        &self,
        device: &wgpu::Device,
        px: &CFRetained<CVPixelBuffer>,
        ten_bit: bool,
    ) -> ([wgpu::TextureView; 2], bool) {
        let surface = CVPixelBufferGetIOSurface(Some(px))
            .map_or(std::ptr::null(), |s| CFRetained::as_ptr(&s).as_ptr() as *const AnyObject);
        let mut same = !surface.is_null();
        let views = [0, 1].map(|plane| {
            let (w, h) = (CVPixelBufferGetWidthOfPlane(px, plane), CVPixelBufferGetHeightOfPlane(px, plane));
            let (mtl, fmt) = match (plane, ten_bit) {
                (0, false) => (MTLPixelFormat::R8Unorm, wgpu::TextureFormat::R8Unorm),
                (_, false) => (MTLPixelFormat::RG8Unorm, wgpu::TextureFormat::Rg8Unorm),
                (0, true) => (MTLPixelFormat::R16Unorm, wgpu::TextureFormat::R16Unorm),
                (_, true) => (MTLPixelFormat::RG16Unorm, wgpu::TextureFormat::Rg16Unorm),
            };
            let mut p = null_mut();
            let r = unsafe {
                CVMetalTextureCache::create_texture_from_image(
                    None,
                    &self.0,
                    px,
                    None,
                    mtl,
                    w,
                    h,
                    plane,
                    NonNull::from(&mut p),
                )
            };
            assert_eq!(r, 0);
            let cv = unsafe { CFRetained::from_raw(NonNull::new(p).unwrap()) };
            let raw = CVMetalTextureGetTexture(&cv).unwrap();
            let on: *const AnyObject = unsafe { msg_send![&*raw, iosurface] };
            same &= on == surface;
            // wgpu drops the closure when the GPU is done with the texture; until then the decoder may not reuse it.
            let keep = Keep(cv, px.clone());
            wrap(
                device,
                raw,
                fmt,
                w as u32,
                h as u32,
                wgpu::TextureUsages::TEXTURE_BINDING,
                Some(Box::new(move || drop(keep))),
            )
            .create_view(&Default::default())
        });
        (views, same)
    }
}

/// The one way in: a Metal texture that somebody else made becomes a wgpu texture.
pub fn wrap(
    device: &wgpu::Device,
    raw: Retained<ProtocolObject<dyn MTLTexture>>,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    usage: wgpu::TextureUsages,
    done: Option<wgpu::hal::DropCallback>,
) -> wgpu::Texture {
    use wgpu::hal::{api::Metal, metal, CopyExtent};
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    // SAFETY: the texture is of this device, with this format and size, and is kept until `done` runs.
    unsafe {
        let t = metal::Device::texture_from_raw(
            raw,
            format,
            MTLTextureType::Type2D,
            1,
            1,
            CopyExtent { width, height, depth: 1 },
            done,
        );
        device.create_texture_from_hal::<Metal>(
            t,
            &wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::TextureUses::UNINITIALIZED,
            true,
        )
    }
}
