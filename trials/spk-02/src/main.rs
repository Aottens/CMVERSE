//! Trial SPK-02: see README.md. Panics are fine here; this is not the output.
mod report;
#[cfg(target_os = "macos")]
mod show;
mod text;
#[cfg(target_os = "macos")]
mod video;

use std::io::Write;
use text::{stamp, Style, Text};
use vello_cpu::kurbo::Rect;

/// Our own lines: no song text in this repo.
pub const SLIDES: [&str; 4] = [
    "Één rustige regel met accenten: façade, naïef, crème, Ångström, Ñandú, Žižkov",
    "Licht op elke muur\nen een regel die langer is dan de andere\nzodat hij moet breken",
    "ÉÈÊË ÀÂÄ ÔÖ ÜÛ Ç Ő Ệ Ṩ\nhoge accenten in kapitalen",
    "Kort",
];

pub fn style(size: f32, grow: bool) -> Style<'static> {
    Style { font: "Helvetica Neue", size, grow, outline: 0.04, shadow: 0.05 }
}

/// Raw RGBA frames of the test clip on stdout, for ffmpeg: moving bars that close after `n` frames, the number, the stamp.
fn gen(w: usize, h: usize, n: usize) {
    let mut t = Text::new();
    let st = Style { font: "Helvetica Neue", size: h as f32 / 6.0, grow: false, outline: 0.04, shadow: 0.0 };
    let mut out = std::io::stdout().lock();
    for i in 0..n {
        let phase = i as f32 / n as f32 * std::f32::consts::TAU;
        let mut px = vec![255u8; w * h * 4];
        for (p, o) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = ((p % w) as f32 / w as f32, (p / w) as f32 / h as f32);
            let a = (x * 25.0 + phase * 3.0 + (y * 9.0 + phase).sin() * 2.0).sin();
            let b = (y * 17.0 - phase * 2.0 + (x * 7.0 - phase).cos() * 2.0).sin();
            o[0] = (60.0 + 50.0 * a) as u8;
            o[1] = (60.0 + 40.0 * b) as u8;
            o[2] = (110.0 + 60.0 * a * b) as u8;
        }
        let bx = Rect::new(0.0, h as f64 * 0.70, w as f64, h as f64 * 0.95);
        let (l, size, _) = t.fit(&format!("{i:04}"), &st, bx);
        let pm = t.draw(&l, &st, size, bx, w as u16, h as u16);
        for (o, s) in px.as_chunks_mut::<4>().0.iter_mut().zip(pm.data_as_u8_slice().as_chunks::<4>().0) {
            for c in 0..3 {
                o[c] = s[c] + (o[c] as u32 * (255 - s[3] as u32) / 255) as u8;
            }
        }
        stamp(&mut px, w, h - w / 30, 12, i as u32);
        out.write_all(&px).unwrap();
    }
}

/// Question 1: the drawn pixels are measured, not looked at.
fn text_report(dir: &str) {
    let mut t = Text::new();
    let bx = Rect::new(160.0, 200.0, 1760.0, 880.0);
    println!("box {}..{} x {}..{}", bx.x0, bx.x1, bx.y0, bx.y1);
    let long = [SLIDES[1], SLIDES[0], SLIDES[2], SLIDES[1], SLIDES[0]].join("\n");
    let word = "Hottentottententententoonstellingsmakersgereedschapskist";
    let cases = [
        ("own size", SLIDES[3], 120.0, false),
        ("accents", SLIDES[2], 120.0, false),
        ("wraps", SLIDES[0], 120.0, false),
        ("shrinks", &long, 120.0, false),
        ("long word", word, 120.0, false),
        ("grows", SLIDES[3], 120.0, true),
        ("grows 2", SLIDES[1], 120.0, true),
    ];
    for (i, (name, s, size, grow)) in cases.into_iter().enumerate() {
        let st = style(size, grow);
        t.fit(s, &st, bx); // warm: the font is loaded once per program
        let t0 = std::time::Instant::now();
        let (l, got, tries) = t.fit(s, &st, bx);
        let fit = t0.elapsed();
        let pm = t.draw(&l, &st, got, bx, 1920, 1080);
        let draw = t0.elapsed() - fit;
        let (mut x0, mut y0, mut x1, mut y1) = (1920, 1080, 0, 0);
        let (mut letters, mut wx0, mut wx1) = (0, 1920, 0);
        for (p, c) in pm.data().iter().enumerate() {
            let (x, y) = (p % 1920, p / 1920);
            if c.a > 0 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
            if c.r > 128 {
                letters += 1;
                (wx0, wx1) = (wx0.min(x), wx1.max(x + 1));
            }
        }
        let inside = x0 as f64 >= bx.x0 && x1 as f64 <= bx.x1 && y0 as f64 >= bx.y0 && y1 as f64 <= bx.y1;
        println!("{name:10} size {got:6.1} lines {} ink x {x0}..{x1} y {y0}..{y1} inside={inside} letters' middle {:.1} white px {letters} fit {:.2} ms ({tries} tries) draw {:.2} ms",
            l.len(), (wx0 + wx1) as f64 / 2.0, fit.as_secs_f64() * 1e3, draw.as_secs_f64() * 1e3);
        let mut p2 = pm;
        for c in p2.data_mut() {
            // on grey, so the outline and shadow show
            let k = 110 * (255 - c.a as u32) / 255;
            (c.r, c.g, c.b, c.a) = (c.r + k as u8, c.g + k as u8, c.b + k as u8, 255);
        }
        std::fs::write(format!("{dir}/text-{i}.png"), p2.into_png().unwrap()).unwrap();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a[i].parse::<usize>().unwrap();
    match a.get(1).map(String::as_str) {
        Some("gen") => gen(num(2), num(3), num(4)),
        Some("text") => text_report(&a[2]),
        #[cfg(target_os = "macos")]
        Some("show") => show::run(show::Args::parse(&a[2..])),
        _ => eprintln!("spk-02 gen W H FRAMES | text DIR | show CLIP [key=value ...]"),
    }
}
