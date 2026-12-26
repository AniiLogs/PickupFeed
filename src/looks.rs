//! Tests only: the game's picture as another player's settings make it. What changes a picture before a plug-in sees it:
//! a filter laid over the game (gamma, brightness, contrast, colours, sharpening), a graphics card that takes 16..235
//! for the whole range or the other way round, a game drawn smaller than its window (soft), a screen in HDR copied as
//! an ordinary picture (too bright, cut off at white). By hand: `LOOK=gamma:1.2,sat:0.6` over the pictures that the
//! by-hand tests of rows.rs, cards.rs and hints.rs read.

use crate::rows::Mat;

/// The picture seen through what `LOOK` says, or as it is.
pub fn as_told(m: Mat) -> Mat {
    static LOOK: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    match LOOK.get_or_init(|| std::env::var("LOOK").ok().filter(|l| !l.is_empty())) {
        Some(look) => through(m, look),
        None => m,
    }
}

/// A picture seen through these changes, one after another: `name` or `name:how much`, between commas.
pub fn through(mut m: Mat, look: &str) -> Mat {
    for step in look.split(',').filter(|s| !s.is_empty()) {
        let (name, by) = step.split_once(':').map_or((step, 1.0), |(n, by)| (n, by.parse::<f32>().expect("a number")));
        match name {
            // brighter in the middle (over 1) or darker, black and white as they are
            "gamma" => each(&mut m, |c| c.map(|v| 255.0 * (v / 255.0).powf(1.0 / by))),
            // all of it so many times as bright; so much added
            "gain" => each(&mut m, |c| c.map(|v| v * by)),
            "add" => each(&mut m, |c| c.map(|v| v + by)),
            "contrast" => each(&mut m, |c| c.map(|v| 128.0 + (v - 128.0) * by)),
            "sat" => each(&mut m, |c| {
                let grey = 0.114 * c[0] + 0.587 * c[1] + 0.299 * c[2];
                c.map(|v| grey + (v - grey) * by)
            }),
            // a warmer white (as an evening light), a colder one: red, green and blue so many times as bright
            "warm" => each(&mut m, |c| [c[0] * (1.0 - 0.3 * by), c[1] * (1.0 - 0.1 * by), c[2]]),
            "cold" => each(&mut m, |c| [c[0], c[1] * (1.0 - 0.05 * by), c[2] * (1.0 - 0.2 * by)]),
            // black at 16 and white at 235, and the other way round
            "lifted" => each(&mut m, |c| c.map(|v| 16.0 + v * 219.0 / 255.0)),
            "cut" => each(&mut m, |c| c.map(|v| (v - 16.0) * 255.0 / 219.0)),
            // light itself so many times as strong, cut off at white: a screen in HDR, copied as an ordinary picture
            "hdr" => each(&mut m, |c| c.map(|v| 255.0 * to_screen((to_light(v / 255.0) * by).min(1.0)))),
            // soft, by so many pixels; sharpened by so much of what softening by one pixel takes away
            "blur" => m = soft(&m, by),
            "sharp" => {
                let s = soft(&m, 0.8);
                for (v, s) in m.data.iter_mut().zip(&s.data) {
                    *v = (f32::from(*v) + by * (f32::from(*v) - f32::from(*s))).round().clamp(0.0, 255.0) as u8;
                }
            }
            // every value off by up to so much, as if by chance (the same at every run)
            "noise" => {
                let mut seed = 0x2545_f491_u32;
                for v in &mut m.data {
                    (seed ^= seed << 13, seed ^= seed >> 17, seed ^= seed << 5);
                    *v = (f32::from(*v) + by * ((seed >> 8) as f32 / 8_388_608.0 - 1.0)).round().clamp(0.0, 255.0) as u8;
                }
            }
            _ => panic!("no such look: {name}"),
        }
    }
    m
}

/// Every pixel's blue, green and red, changed.
fn each(m: &mut Mat, change: impl Fn([f32; 3]) -> [f32; 3]) {
    let c = m.c;
    for px in m.data.chunks_exact_mut(c) {
        let to = change([f32::from(px[0]), f32::from(px[1]), f32::from(px[2])]);
        (0..3).for_each(|i| px[i] = to[i].round().clamp(0.0, 255.0) as u8);
    }
}

fn to_light(v: f32) -> f32 {
    if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn to_screen(v: f32) -> f32 {
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// Softened with a bell of this width (its standard deviation, pixels), across and then down.
fn soft(m: &Mat, by: f32) -> Mat {
    let r = (by * 3.0).ceil() as i32;
    let bell: Vec<f32> = (-r..=r).map(|i| (-((i * i) as f32) / (2.0 * by * by)).exp()).collect();
    let all: f32 = bell.iter().sum();
    let (w, h, c) = (m.w as i32, m.h as i32, m.c);
    let one = |from: &[f32], step: i32, n: i32, i: i32, other: usize| -> f32 { (-r..=r).map(|d| bell[(d + r) as usize] * from[((i + d).clamp(0, n - 1) * step) as usize + other]).sum::<f32>() / all };
    let from: Vec<f32> = m.data.iter().map(|v| f32::from(*v)).collect();
    let mut across = vec![0f32; from.len()];
    for y in 0..m.h {
        for x in 0..m.w {
            (0..c).for_each(|i| across[(y * m.w + x) * c + i] = one(&from, c as i32, w, x as i32, y * m.w * c + i));
        }
    }
    let mut o = Mat::new(m.w, m.h, c);
    for y in 0..m.h {
        for x in 0..m.w * c {
            o.data[y * m.w * c + x] = one(&across, (m.w * c) as i32, h, y as i32, x).round().clamp(0.0, 255.0) as u8;
        }
    }
    o
}
