//! A clip for a measuring run (MED-06): a decoding thread reads the file round and round, the feed's closure takes the
//! frame that is due, without ever waiting. Not the media player (VSA-07).

use std::path::Path;
use std::ptr::{null_mut, NonNull};
use std::sync::mpsc::{sync_channel, Receiver, Sender};
use std::sync::Arc;

use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_av_foundation::{
    AVAsset, AVAssetReader, AVAssetReaderStatus, AVAssetReaderTrackOutput, AVAssetTrack,
    AVMediaTypeVideo,
};
use objc2_core_foundation::CFRetained;
use objc2_core_video::{
    kCVPixelBufferMetalCompatibilityKey, kCVPixelBufferPixelFormatTypeKey,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, CVMetalTexture, CVMetalTextureCache,
    CVMetalTextureGetTexture, CVPixelBuffer, CVPixelBufferGetHeightOfPlane,
    CVPixelBufferGetWidthOfPlane,
};
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};
use objc2_metal::{MTLDevice, MTLPixelFormat};

use super::glass::wrap;
use crate::feed::Video;
use crate::gpu::{Gpu, Picture};

/// A quarter of a second at 60: the trial's 6 was thin once.
const DEPTH: usize = 16;

struct Frame {
    /// Counted from the first frame of the first time round.
    index: u64,
    pixels: CFRetained<CVPixelBuffer>,
}
// SAFETY: a CVPixelBuffer may be used from any thread; nobody writes to it once it is decoded.
unsafe impl Send for Frame {}

struct Track(Retained<AVAsset>, Retained<AVAssetTrack>);
// SAFETY: moved to the decoding thread once and used there only.
unsafe impl Send for Track {}

type Reader = (Retained<AVAssetReader>, Retained<AVAssetReaderTrackOutput>);

impl Track {
    /// A reader goes through the file once, so each time round gets a new one. In a pool of its own: a thread of ours
    /// has none, and what opening leaves behind would add up to some 90 MB an hour.
    fn reader(&self) -> Result<Reader, String> {
        autoreleasepool(|_| self.open())
    }

    fn open(&self) -> Result<Reader, String> {
        // SAFETY: the keys are the constants of Core Video, which are NSStrings.
        let (key, metal) = unsafe {
            (
                &*(kCVPixelBufferPixelFormatTypeKey as *const _ as *const NSString),
                &*(kCVPixelBufferMetalCompatibilityKey as *const _ as *const NSString),
            )
        };
        let (format, yes) = (
            NSNumber::new_u32(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange),
            NSNumber::new_bool(true),
        );
        let set: Retained<NSDictionary<NSString, AnyObject>> = NSDictionary::from_slices(
            &[key, metal],
            &[format.as_ref() as &AnyObject, yes.as_ref()],
        );
        // SAFETY: plain AVFoundation calls on objects we own.
        unsafe {
            let reader = AVAssetReader::assetReaderWithAsset_error(&self.0)
                .map_err(|e| e.localizedDescription().to_string())?;
            let out = AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(
                &self.1,
                Some(&set),
            );
            out.setAlwaysCopiesSampleData(false);
            reader.addOutput(&out);
            if !reader.startReading() {
                let why = reader.error().map(|e| e.localizedDescription().to_string());
                return Err(why.unwrap_or_else(|| "it would not start".into()));
            }
            Ok((reader, out))
        }
    }
}

/// The whole frame rate, as the clip says it. ponytail: whole frame rates only (29.97 counts as 30); a clip with
/// another rate needs the real player.
fn fps_of(track: &AVAssetTrack) -> u64 {
    // SAFETY: plain property reads.
    unsafe { track.nominalFrameRate() }.round().max(0.0) as u64
}

enum End {
    /// Nobody listens any more.
    Gone,
    Failed,
    /// Went through the file, with this many pictures.
    Done(u64),
}

/// One time round; what stops it is said by the caller.
fn play(round: u64, frames: u64, fps: u64, (reader, out): Reader, to: &SyncSender) -> End {
    let mut count = 0;
    loop {
        // One pool for each sample, so a run of hours does not grow.
        let step = autoreleasepool(|_| {
            // SAFETY: the output belongs to the reader that is alive here.
            let sample = unsafe { out.copyNextSampleBuffer() }?;
            // SAFETY: plain reads of a sample buffer.
            let (pixels, at) = unsafe { (sample.image_buffer(), sample.presentation_time_stamp()) };
            let Some(pixels) = pixels else {
                return Some(None);
            };
            let n = (at.value as f64 / f64::from(at.timescale.max(1)) * fps as f64).round();
            Some(Some(Frame {
                index: round * frames + n.max(0.0) as u64,
                pixels,
            }))
        });
        match step {
            None => break,
            Some(None) => {}
            Some(Some(frame)) => {
                count += 1;
                if to.send(frame).is_err() {
                    return End::Gone;
                }
            }
        }
    }
    // SAFETY: a plain property read.
    if unsafe { reader.status() } == AVAssetReaderStatus::Failed {
        return End::Failed;
    }
    End::Done(count)
}

type SyncSender = std::sync::mpsc::SyncSender<Frame>;

fn decode(track: Track, frames: u64, fps: u64, to: SyncSender, say: Sender<String>, name: String) {
    let mut next = track.reader();
    for round in 0.. {
        let current = match std::mem::replace(&mut next, track.reader()) {
            Ok(reader) => reader,
            Err(why) => {
                let _ = say.send(format!(
                    "The video “{name}” stopped: {why}. Its last picture stays on the screen."
                ));
                return;
            }
        };
        match play(round, frames, fps, current, &to) {
            End::Gone => return,
            End::Failed => {
                let _ = say.send(format!("The video “{name}” stopped: the decoder failed. Its last picture stays on the screen."));
                return;
            }
            End::Done(0) => {
                let _ = say.send(format!("The video “{name}” stopped: a round had no pictures. Its last picture stays on the screen."));
                return;
            }
            End::Done(_) => {}
        }
    }
}

struct Cache(CFRetained<CVMetalTextureCache>);
// SAFETY: the cache is moved into the closure of the feed and used there only.
unsafe impl Send for Cache {}

impl Cache {
    fn get(&self) -> &CVMetalTextureCache {
        &self.0
    }
}

/// Keeps what Metal reads from alive until wgpu is done with the texture.
struct Keep(
    #[allow(dead_code)] CFRetained<CVMetalTexture>,
    #[allow(dead_code)] CFRetained<CVPixelBuffer>,
);
// SAFETY: only dropped, and releasing a Core Foundation object is allowed on any thread.
unsafe impl Send for Keep {}
unsafe impl Sync for Keep {}

/// Both planes as wgpu textures on the memory the decoder wrote.
fn import(
    cache: &CVMetalTextureCache,
    gpu: &Gpu,
    pixels: &CFRetained<CVPixelBuffer>,
) -> Option<Picture> {
    let mut views = Vec::with_capacity(2);
    for plane in 0..2 {
        let (w, h) = (
            CVPixelBufferGetWidthOfPlane(pixels, plane),
            CVPixelBufferGetHeightOfPlane(pixels, plane),
        );
        let (mtl, format) = if plane == 0 {
            (MTLPixelFormat::R8Unorm, wgpu::TextureFormat::R8Unorm)
        } else {
            (MTLPixelFormat::RG8Unorm, wgpu::TextureFormat::Rg8Unorm)
        };
        let mut made = null_mut();
        // SAFETY: `made` is a valid place for the texture; the cache and the buffer are alive.
        let status = unsafe {
            CVMetalTextureCache::create_texture_from_image(
                None,
                cache,
                pixels,
                None,
                mtl,
                w,
                h,
                plane,
                NonNull::from(&mut made),
            )
        };
        if status != 0 {
            return None;
        }
        // SAFETY: on success the call gives a texture we own (create rule).
        let cv = unsafe { CFRetained::from_raw(NonNull::new(made)?) };
        let raw = CVMetalTextureGetTexture(&cv)?;
        // wgpu drops the closure when the GPU is done with the texture; until then the decoder may not reuse it.
        let keep = Keep(cv, pixels.clone());
        let texture = wrap(
            gpu,
            raw,
            format,
            (u32::try_from(w).ok()?, u32::try_from(h).ok()?),
            wgpu::TextureUsages::TEXTURE_BINDING,
            Some(Box::new(move || drop(keep))),
        )?;
        views.push(texture.create_view(&Default::default()));
    }
    let uv = views.pop()?;
    let y = views.pop()?;
    Some(gpu.video([y, uv]))
}

pub fn video(path: &Path, gpu: &Arc<Gpu>, say: Sender<String>) -> Result<Video, String> {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into(),
    );
    let no = |why: &str| format!("The video “{name}” cannot be played: {why}.");
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: plain AVFoundation calls.
    let (track, fps, frames) = unsafe {
        let asset = AVAsset::assetWithURL(&url);
        #[allow(deprecated)]
        let tracks = asset.tracksWithMediaType(AVMediaTypeVideo.ok_or_else(|| no("no video"))?);
        let track = tracks
            .firstObject()
            .ok_or_else(|| no("there is no video in it"))?;
        let fps = fps_of(&track);
        if fps == 0 {
            return Err(no("it does not say its frame rate"));
        }
        let d = track.timeRange().duration;
        let frames = (d.value as f64 / f64::from(d.timescale.max(1)) * fps as f64).round() as u64;
        if frames == 0 {
            return Err(no("there are no pictures in it"));
        }
        (Track(asset, track), fps, frames)
    };
    track.reader().map_err(|e| no(&e))?;
    // SAFETY: the device lives as long as the Gpu does, and the cache keeps its own reference.
    let device = unsafe { gpu.device.as_hal::<wgpu::hal::api::Metal>() }
        .map(|d| d.raw_device().clone())
        .ok_or_else(|| no("the graphics are not Metal"))?;
    let mut made = null_mut();
    // SAFETY: `made` is a valid place for the cache.
    let status = unsafe {
        CVMetalTextureCache::create(
            None,
            None,
            ProtocolObject::<dyn MTLDevice>::from_ref(&*device),
            None,
            NonNull::from(&mut made),
        )
    };
    let cache = NonNull::new(made)
        .filter(|_| status == 0)
        // SAFETY: on success the call gives a cache we own (create rule).
        .map(|c| unsafe { Cache(CFRetained::from_raw(c)) })
        .ok_or_else(|| no("the graphics cannot take pictures from it"))?;

    let (to, from): (SyncSender, Receiver<Frame>) = sync_channel(DEPTH);
    let thread_name = name.clone();
    std::thread::spawn(move || decode(track, frames, fps, to, say, thread_name));

    let (gpu, mut held) = (gpu.clone(), None::<Frame>);
    let next = move |due: u64| {
        let mut newest = None;
        // Only what is already there: this runs on the feed and never waits.
        while let Some(frame) = held.take().or_else(|| from.try_recv().ok()) {
            if frame.index > due {
                held = Some(frame);
                break;
            }
            newest = Some(frame);
        }
        let frame = newest?;
        autoreleasepool(|_| import(cache.get(), &gpu, &frame.pixels)).map(|p| (frame.index, p))
    };
    Ok(Video {
        fps: fps as f64,
        next: Box::new(next),
    })
}
