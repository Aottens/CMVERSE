//! A display that is a file: the same feed, and no window. A picture is written as a PPM when it is not the one that
//! is written already, so something else can look at it (ENG-03). Nothing in it is of one system.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::feed::Glass;
use crate::gpu::Gpu;
use crate::system;

/// What a display without glass is, in pixels, when nothing else is said; the rate it is fed at.
pub const SIZE: (u32, u32) = (480, 270);
pub const RATE: f64 = 60.0;

pub struct MemoryGlass {
    gpu: Arc<Gpu>,
    file: PathBuf,
    size: (u32, u32),
    target: wgpu::Texture,
    written: Option<Vec<u8>>,
    shown: Option<u64>,
}

impl MemoryGlass {
    /// A `size` of 0 × 0 is `SIZE`.
    pub fn new(gpu: Arc<Gpu>, file: PathBuf, size: (u32, u32)) -> Result<MemoryGlass, String> {
        let size = if size.0 == 0 || size.1 == 0 {
            SIZE
        } else {
            size
        };
        let target = gpu.target(size).map_err(|e| e.to_string())?;
        Ok(MemoryGlass {
            gpu,
            file,
            size,
            target,
            written: None,
            shown: None,
        })
    }

    /// Written beside the file first and renamed over it, so nobody reads half a picture.
    fn write(&self, rgba: &[u8]) -> std::io::Result<()> {
        let mut file = format!("P6\n{} {}\n255\n", self.size.0, self.size.1).into_bytes();
        file.extend(rgba.chunks(4).flat_map(|p| p.iter().take(3).copied()));
        let mut tmp = self.file.clone().into_os_string();
        tmp.push(".tmp");
        std::fs::File::create(&tmp)?.write_all(&file)?;
        std::fs::rename(&tmp, &self.file)
    }
}

impl Glass for MemoryGlass {
    fn now(&self) -> f64 {
        system::now()
    }

    fn wait_until(&mut self, time: f64) {
        let wait = time - system::now();
        if wait > 0.0 {
            std::thread::sleep(Duration::from_secs_f64(wait));
        }
    }

    fn next(&mut self) -> Option<wgpu::Texture> {
        Some(self.target.clone())
    }

    fn show(&mut self, n: u64) {
        self.shown = Some(n);
        let Ok(pixels) = self.gpu.read(&self.target) else {
            return;
        };
        if self.written.as_ref() != Some(&pixels) && self.write(&pixels).is_ok() {
            self.written = Some(pixels);
        }
    }

    fn shown(&mut self) -> Option<(u64, f64)> {
        self.shown.take().map(|n| (n, system::now()))
    }
}
