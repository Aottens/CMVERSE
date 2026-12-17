//! `cargo run --release --example draw -- scene.json out.png [width height]`: draws a scene to a picture, and says what
//! was wrong with it.

use std::{env, fs};

use cmverse_core::Scene;
use cmverse_draw::Painter;
use vello_common::pixmap::PixelMetadata;
use vello_cpu::Pixmap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [scene, out, rest @ ..] = &args[..] else {
        return Err("usage: draw scene.json out.png [width height]".into());
    };
    let size = |i: usize, default: u16| rest.get(i).map_or(Ok(default), |s| s.parse());
    let (width, height) = (size(0, 1920)?, size(1, 1080)?);
    let scene: Scene = serde_json::from_str(&fs::read_to_string(scene)?)?;
    let drawing = Painter::new().draw(&scene, width, height);
    for problem in &drawing.problems {
        println!("{problem}");
    }
    let pixmap = Pixmap::from_parts(drawing.pixels, width, height, PixelMetadata::default());
    fs::write(out, pixmap.into_png()?)?;
    Ok(())
}
