//! The glass of a window: the drawable of its layer is what the feed draws on, and what is shown is told back with the
//! time the display presented it (OUT-01, OUT-05).

use std::ptr::NonNull;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLCommandBuffer, MTLCommandQueue, MTLDrawable, MTLTexture, MTLTextureType};
use objc2_quartz_core::{CACurrentMediaTime, CAMetalDrawable, CAMetalLayer};

use crate::feed::Glass;
use crate::gpu::Gpu;

type Drawable = Retained<ProtocolObject<dyn CAMetalDrawable>>;

pub struct SystemGlass {
    gpu: Arc<Gpu>,
    layer: Retained<CAMetalLayer>,
    drawable: Option<Drawable>,
    told: Sender<(u64, f64)>,
    shown: Receiver<(u64, f64)>,
}

// SAFETY: the layer is made on the main thread and from then on only asked for drawables, which Core Animation allows
// from any thread; the drawable never leaves the feeding thread.
unsafe impl Send for SystemGlass {}

impl SystemGlass {
    pub(super) fn new(gpu: Arc<Gpu>, layer: Retained<CAMetalLayer>) -> SystemGlass {
        let (told, shown) = channel();
        SystemGlass {
            gpu,
            layer,
            drawable: None,
            told,
            shown,
        }
    }
}

impl Glass for SystemGlass {
    fn now(&self) -> f64 {
        CACurrentMediaTime()
    }

    /// A sleep ends up to 5 ms late on an ordinary thread: the last millisecond is waited out.
    fn wait_until(&mut self, time: f64) {
        let sleep = time - 0.001 - self.now();
        if sleep > 0.0 {
            std::thread::sleep(Duration::from_secs_f64(sleep));
        }
        while self.now() < time {
            std::hint::spin_loop();
        }
    }

    /// A drawable that was never shown is simply dropped for the next one.
    fn next(&mut self) -> Option<wgpu::Texture> {
        self.drawable = None;
        autoreleasepool(|_| {
            let drawable = self.layer.nextDrawable()?;
            let raw = drawable.texture();
            let (width, height) = (
                u32::try_from(raw.width()).ok()?,
                u32::try_from(raw.height()).ok()?,
            );
            let texture = wrap(
                &self.gpu,
                raw,
                wgpu::TextureFormat::Bgra8Unorm,
                (width, height),
                wgpu::TextureUsages::RENDER_ATTACHMENT,
                None,
            );
            self.drawable = Some(drawable);
            texture
        })
    }

    /// wgpu cannot say when a picture was shown, so the drawable is presented with a command buffer of our own.
    fn show(&mut self, n: u64) {
        let Some(drawable) = self.drawable.take() else {
            return;
        };
        autoreleasepool(|_| {
            let told = self.told.clone();
            let handler =
                block2::RcBlock::new(move |d: NonNull<ProtocolObject<dyn MTLDrawable>>| {
                    // SAFETY: Metal hands over the drawable that was presented.
                    let _ = told.send((n, unsafe { d.as_ref() }.presentedTime()));
                });
            // SAFETY: the queue is wgpu's own, and what wgpu submitted before is ahead of this on it.
            unsafe {
                let Some(queue) = self.gpu.queue.as_hal::<wgpu::hal::api::Metal>() else {
                    return;
                };
                let Some(buffer) = queue.as_raw().commandBuffer() else {
                    return;
                };
                drawable.addPresentedHandler(&*handler as *const _ as *mut _);
                buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
                buffer.commit();
            }
        });
    }

    fn shown(&mut self) -> Option<(u64, f64)> {
        self.shown.try_recv().ok()
    }
}

/// The one way in: a Metal texture that somebody else made becomes a wgpu texture. `done` runs when wgpu is finished
/// with it.
pub(super) fn wrap(
    gpu: &Gpu,
    raw: Retained<ProtocolObject<dyn MTLTexture>>,
    format: wgpu::TextureFormat,
    (width, height): (u32, u32),
    usage: wgpu::TextureUsages,
    done: Option<wgpu::hal::DropCallback>,
) -> Option<wgpu::Texture> {
    use wgpu::hal::{api::Metal, metal, CopyExtent};
    // SAFETY: the texture is of this device, with this format and size, and is kept until `done` runs.
    unsafe {
        let texture = metal::Device::texture_from_raw(
            raw,
            format,
            MTLTextureType::Type2D,
            1,
            1,
            CopyExtent {
                width,
                height,
                depth: 1,
            },
            done,
        );
        Some(gpu.device.create_texture_from_hal::<Metal>(
            texture,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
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
        ))
    }
}
