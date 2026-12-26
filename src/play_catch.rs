//! Whole catches played through in a time of their own, as play.rs does with pickups: a made-up game that shows its two
//! notices of a catch (the card of one Aniimo, the panel of a Tumbler's catch, and the key hints under them) as Aniimo's
//! own files have them (where each part is, how solid, how they come, stand, move up and go), an app that serves a
//! reader as aLogs does, and the feed's own loop. What the feed has on the screen is held against what the game has,
//! every sixtieth of a second: how many notices, each of their parts, the hints and the ring that fills while a pad's
//! button is held, and nothing else. The drawing here was made apart from the reader (cards.rs), from the files' numbers
//! alone: it checks the reader, and the reader's own tests check it again.
//!
//! How fast the cards under one that went move up is a guess, and so are the Aniimo's pictures.

use super::*;
use crate::capture::MadeUp;
use crate::rows::Drawing;
use crate::rows::tests::{mat, meadow, put_with, world};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

const BOTH: Wanted = Wanted { rows: true, catch: true, others: true, always: true, rows_at: None, catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET };
/// The game's steps are worked out this often (ms); what is on the screen is looked at this often.
const STEP: u64 = 4;
const CHECK: u64 = 16;
/// A notice (a row) has to be on the screen this long after the game's came, and off it this long after it went (ms).
const SOON: u64 = 700;
const LATE: u64 = 500;
/// All of a card, and all of a panel, has to be right this long after it came: the game's own is still moving until
/// 0.83 s and 1.18 s. And a card that moved up, at its new place, this long after it got there.
const WHOLE: (u64, u64) = (1000, 1400);
const MOVED: u64 = 350;
/// The hints may be this much behind the game's.
const BEHIND: u64 = 150;
/// How long a card, a panel or a row takes to go.
const GOES: u64 = 250;
/// Longer after it came than anything in it moves (ms): from then on its words are held against the game's to the unit.
const LONG: u64 = 2200;
/// The button for "View" on a pad: held this long, its ring begins to fill; and this long, the Aniimo's screen opens.
const HOLD: (u64, u64) = (250, 550);
/// More than so much wrong (square units) counts.
const SPOT: f64 = 300.0;

/// The dark of the bodies, of the levels; the words' white, and the hints'.
const BODY: [f32; 3] = [42.0, 43.0, 63.0];
const DARK: [f32; 3] = [61.0, 61.0, 80.0];
const INK: [f32; 3] = [243.0, 245.0, 255.0];
const PLAIN: [f32; 3] = [245.0, 245.0, 245.0];
/// From one card to the next under it.
const NEXT: f64 = 256.0;

/// From where to where: left, top, right, bottom (units).
type Area = (f64, f64, f64, f64);

/// The same number for the same two, from 0 up to 1.
fn toss(a: u32, b: u32) -> f32 {
    let mut n = a.wrapping_mul(73_856_093) ^ b.wrapping_mul(19_349_663);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65536.0
}

/// The value at a time between two known ones (seconds and values, in order), evenly.
fn along(known: &[(f64, f64)], t: f64) -> f64 {
    match known.iter().position(|k| k.0 > t) {
        Some(0) => known[0].1,
        None => known[known.len() - 1].1,
        Some(i) => {
            let (a, b) = (known[i - 1], known[i]);
            a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0)
        }
    }
}

/// How far left of its place something is that comes from `far` left: fast at first, then slowly the last of it.
fn slides(far: f64, s: f64) -> f64 {
    let last = far / 12.0;
    if s < 0.333 { last + (far - last) * (1.0 - s / 0.333).powi(2) } else { last * (1.0 - (s - 0.333) / 0.5).max(0.0).powi(2) }
}

fn outside_box(u: f64, v: f64, (x0, y0, x1, y1): Area, round: f64) -> f64 {
    let (dx, dy) = ((x0 + round - u).max(u - (x1 - round)), (y0 + round - v).max(v - (y1 - round)));
    if dx <= 0.0 || dy <= 0.0 { dx.max(dy) - round } else { dx.hypot(dy) - round }
}

/// How far outside an Aniimo's six-sided picture a point is (its own units, from its middle; under 0 inside): it stands
/// on its point, its corners are round (47) about points 75 from its middle, which is 4 above the picture's.
fn outside_six(x: f64, y: f64) -> f64 {
    const FAR: f64 = 75.055;
    let (x, y) = (x.abs(), y + 4.0);
    let far = x.hypot(y);
    if !(100.0..160.0).contains(&far) {
        // (well inside or well outside: how far exactly matters to nothing)
        return far - 117.0;
    }
    let corners = [(0.0, -FAR), (65.0, -FAR / 2.0), (65.0, FAR / 2.0), (0.0, FAR)];
    let nearest = corners.windows(2).map(|c| {
        let ((ax, ay), (bx, by)) = (c[0], c[1]);
        let on = (((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax).powi(2) + (by - ay).powi(2))).clamp(0.0, 1.0);
        (x - ax - on * (bx - ax)).hypot(y - ay - on * (by - ay))
    });
    nearest.fold(f64::MAX, f64::min) - 47.0
}

/// The Tumbler's outline: how far from its middle, every 15 degrees clockwise from the right (measured in its picture).
const TUMBLER: [f64; 24] = [81.0, 73.0, 77.0, 77.0, 68.0, 70.0, 67.0, 74.0, 76.0, 75.0, 74.0, 81.0, 77.0, 69.0, 77.0, 77.0, 71.0, 75.0, 76.0, 73.0, 81.0, 80.0, 76.0, 80.0];

fn outside_tumbler(x: f64, y: f64) -> f64 {
    let turn = y.atan2(x).to_degrees().rem_euclid(360.0) / 15.0;
    let (i, part) = (turn as usize % 24, turn.fract());
    x.hypot(y) - TUMBLER[i] * (1.0 - part) - TUMBLER[(i + 1) % 24] * part
}

/// A see-through picture of a part of the game's: where it lies on it, how large it is, and of each pixel its colour
/// (already times its cover) and how much of what is behind it covers.
struct Layer {
    at: (i32, i32),
    size: (usize, usize),
    px: Vec<[f32; 4]>,
}

impl Layer {
    fn new((x, y, w, h): Rect) -> Layer {
        Layer { at: (x, y), size: (w as usize, h as usize), px: vec![[0.0; 4]; w as usize * h as usize] }
    }

    /// A pixel of the game's picture.
    fn get(&self, x: i32, y: i32) -> [f32; 4] {
        let (x, y) = (x - self.at.0, y - self.at.1);
        if x < 0 || y < 0 || x >= self.size.0 as i32 || y >= self.size.1 as i32 { [0.0; 4] } else { self.px[y as usize * self.size.0 + x as usize] }
    }

    /// Laid over a picture whose corner is there on the game's.
    fn onto(&self, pic: &mut [f32], (w, h): (usize, usize), at: (i32, i32)) {
        for y in 0..self.size.1 {
            let to_y = self.at.1 + y as i32 - at.1;
            if to_y < 0 || to_y >= h as i32 {
                continue;
            }
            for x in 0..self.size.0 {
                let (c, to_x) = (self.px[y * self.size.0 + x], self.at.0 + x as i32 - at.0);
                if c[3] > 0.0 && to_x >= 0 && to_x < w as i32 {
                    let to = &mut pic[(to_y as usize * w + to_x as usize) * 3..][..3];
                    (0..3).for_each(|i| to[i] = to[i] * (1.0 - c[3]) + c[i]);
                }
            }
        }
    }
}

/// Words as Windows draws them, three times as large as wanted: how much of each pixel is ink, and the lines the ink is on.
struct Ink {
    cover: Vec<u8>,
    size: (usize, usize),
    lines: (usize, usize),
}

fn ink(say: &str, tall: f64) -> Rc<Ink> {
    thread_local!(static ALL: RefCell<HashMap<(String, u32), Rc<Ink>>> = RefCell::default());
    let tall = (tall * 3.0).round().max(6.0);
    ALL.with(|all| {
        let mut all = all.borrow_mut();
        let made = all.entry((say.to_string(), tall as u32)).or_insert_with(|| {
            let (cover, w, h) = crate::words::cover(say, tall);
            let inked = |y: &usize| cover[y * w..(y + 1) * w].iter().any(|c| *c > 100);
            let lines = ((0..h).find(inked).unwrap_or(0), (0..h).rev().find(inked).unwrap_or(0) + 1);
            Rc::new(Ink { cover, size: (w, h), lines })
        });
        made.clone()
    })
}

/// How long these words are (units), letters `size` tall, where a unit is `k` pixels.
fn long(say: &str, size: f64, k: f64) -> f64 {
    ink(say, size * k).size.0 as f64 / 3.0 / k
}

/// What draws on a layer, in units of its own: how many pixels one is, where their corner is on the game's picture, and
/// how much of itself all it draws shows (in the game too a whole that fades has each of its pictures fade).
struct Pen<'a> {
    on: &'a mut Layer,
    k: f64,
    left: f64,
    top: f64,
    shows: f64,
}

impl Pen<'_> {
    /// Another pen for what is around (x, y), `scale` as large.
    fn at(&mut self, x: f64, y: f64, scale: f64, shows: f64) -> Pen<'_> {
        Pen { left: self.left + x * self.k, top: self.top + y * self.k, k: self.k * scale, shows: self.shows * shows, on: self.on }
    }

    /// The same one, with only so much of it showing.
    fn fading(&mut self, shows: f64) -> Pen<'_> {
        self.at(0.0, 0.0, 1.0, shows)
    }

    /// Everything in this area: `f` says a point's colour, and how much of what is behind it covers.
    fn put(&mut self, (x0, y0, x1, y1): Area, f: impl Fn(f64, f64) -> ([f32; 3], f32)) {
        if self.shows <= 0.0 {
            return;
        }
        let (k, shows) = (self.k, self.shows as f32);
        let (left, top) = (self.left - f64::from(self.on.at.0), self.top - f64::from(self.on.at.1));
        let (w, h) = self.on.size;
        let from = |at: f64, most: usize| (at.floor() as i32 - 1).clamp(0, most as i32) as usize;
        let to = |at: f64, most: usize| (at.ceil() as i32 + 1).clamp(0, most as i32) as usize;
        let xs = from(left + x0 * k, w)..to(left + x1 * k, w);
        for y in from(top + y0 * k, h)..to(top + y1 * k, h) {
            let v = (y as f64 + 0.5 - top) / k;
            for (x, to) in xs.clone().zip(&mut self.on.px[y * w..][xs.clone()]) {
                let (c, a) = f((x as f64 + 0.5 - left) / k, v);
                let a = a * shows;
                if a > 0.0 {
                    (0..3).for_each(|i| to[i] = to[i] * (1.0 - a) + c[i] * a);
                    to[3] = to[3] * (1.0 - a) + a;
                }
            }
        }
    }

    /// How much of a pixel lies inside, whose middle is so far outside an edge (units).
    fn cut(&self) -> impl Fn(f64) -> f32 + use<> {
        let k = self.k;
        move |d| (0.5 - d * k).clamp(0.0, 1.0) as f32
    }

    /// A box with round corners.
    fn plate(&mut self, all: Area, round: f64, colour: [f32; 3], covers: f32) {
        let cut = self.cut();
        self.put(all, |u, v| (colour, covers * cut(outside_box(u, v, all, round))));
    }

    /// Only a line along its edge, on the inside.
    fn rim(&mut self, all: Area, round: f64, wide: f64, colour: [f32; 3], covers: f32) {
        let cut = self.cut();
        self.put(all, |u, v| {
            let d = outside_box(u, v, all, round);
            (colour, covers * (cut(d) - cut(d + wide)))
        });
    }

    /// Words, their letters `size` tall and the middle of their ink on the line `mid`, from `x` on (`from` 0), around it
    /// (0.5) or up to it (1); with the soft shadow the game's words have. How long they are.
    fn words(&mut self, say: &str, (x, mid): (f64, f64), size: f64, colour: [f32; 3], from: f64) -> f64 {
        let (k, ink) = (self.k, ink(say, size * self.k));
        let (w, h) = (ink.size.0 as f64 / 3.0 / k, (ink.lines.1 - ink.lines.0) as f64 / 3.0 / k);
        let (x0, y0) = (x - w * from, mid - h / 2.0);
        // (each pixel is the mean of nine)
        let taken = |u: f64, v: f64| {
            let (a, b) = (((u - x0) * k * 3.0 - 1.5).round() as i32, ((v - y0) * k * 3.0 - 1.5).round() as i32 + ink.lines.0 as i32);
            let mut sum = 0u32;
            for y in b.max(0)..(b + 3).min(ink.size.1 as i32) {
                for x in a.max(0)..(a + 3).min(ink.size.0 as i32) {
                    sum += u32::from(ink.cover[y as usize * ink.size.0 + x as usize]);
                }
            }
            sum as f32 / 2295.0
        };
        let low = 2.5 * size / 56.0;
        self.put((x0, y0, x0 + w, y0 + h + low), |u, v| ([0.0; 3], 0.4 * taken(u, v - low)));
        self.put((x0, y0, x0 + w, y0 + h), |u, v| (colour, taken(u, v)));
        w
    }

    /// An Aniimo's picture, around its middle: its shadow (how much of it there is), its ground, the Aniimo (how much of
    /// it shows), and the dark line round all; which one it is decides what it looks like.
    fn aniimo(&mut self, which: u32, shadow: f32, shown: f32) {
        const ALL: Area = (-113.0, -128.0, 113.0, 120.0);
        let cut = self.cut();
        self.put((-140.0, -150.0, 140.0, 142.0), |x, y| ([0.0; 3], shadow * along(&[(-20.0, 0.4), (-8.0, 0.33), (0.0, 0.2), (8.0, 0.09), (20.0, 0.0)], outside_six(x, y)) as f32));
        self.put(ALL, |x, y| {
            // (lighter to its lower middle, darker to its sides)
            let mid = [(-120.0, 81.0, 84.0, 106.0), (-40.0, 95.0, 102.0, 127.0), (30.0, 109.0, 121.0, 150.0), (60.0, 114.0, 127.0, 156.0), (110.0, 108.0, 118.0, 146.0)];
            let of = |i: usize| along(&mid.map(|m| (m.0, [m.1, m.2, m.3][i])), y);
            let side = (x / 112.0).powi(2) * 0.17;
            ([0, 1, 2].map(|i| (of(i) * (1.0 - side)) as f32), cut(outside_six(x, y)))
        });
        // the Aniimo: a body that fills the lower part, a lighter belly, ears, eyes; in colours of its own
        let of = |n: u32| [0, 1, 2].map(|i| 38.0 + 214.0 * toss(which, n + i));
        let (fur, ears) = (of(1), of(5));
        let light = fur.map(|c| c * 0.45 + 140.0);
        let at = |n: u32, by: f64| (f64::from(toss(which, n)) - 0.5) * by;
        let (cx, cy, rx, ry) = (at(11, 50.0), 34.0 + at(12, 40.0), 88.0 + at(13, 40.0), 92.0 + at(14, 40.0));
        self.put(ALL, |x, y| {
            let oval = |(cx, cy, rx, ry): (f64, f64, f64, f64)| cut((((x - cx) / rx).hypot((y - cy) / ry) - 1.0) * rx.min(ry));
            let side = (x - cx).abs();
            let mut c = ([0.0f32; 3], 0.0f32);
            let mut over = |colour: [f32; 3], a: f32| {
                (0..3).for_each(|i| c.0[i] = c.0[i] * (1.0 - a) + colour[i] * a);
                c.1 = c.1 * (1.0 - a) + a;
            };
            over(ears, cut((side - rx * 0.62).hypot(y - cy + ry * 0.86) - 30.0));
            over(fur, oval((cx, cy, rx, ry)));
            over(light, oval((cx, cy + ry * 0.5, rx * 0.55, ry * 0.42)));
            over([22.0, 20.0, 34.0], cut((side - 32.0).hypot((y - cy + 14.0) * 0.8) - 14.0));
            over([255.0; 3], cut((side - 28.0).hypot(y - cy + 20.0) - 4.5));
            // (the colours are times their cover so far: back to the colour itself)
            let a = c.1.max(1e-3);
            (c.0.map(|v| v / a), c.1 * shown * cut(outside_six(x, y)))
        });
        self.put(ALL, |x, y| {
            let d = outside_six(x, y);
            ([48.0, 56.0, 74.0], 0.70 * (cut(d) - cut(d + 4.0)))
        });
    }

    /// A round sign around its middle, `half` across: what makes an Aniimo special.
    fn sign(&mut self, which: u32, half: f64) {
        let cut = self.cut();
        let ground = [[240.0, 178.0, 62.0], [222.0, 74.0, 120.0], [150.0, 128.0, 240.0], [246.0, 246.0, 250.0]][which as usize % 4];
        let star = if which % 4 == 3 { [70.0, 80.0, 190.0] } else { [255.0; 3] };
        self.put((-half, -half, half, half), |x, y| (ground, cut(x.hypot(y) - half)));
        self.put((-half, -half, half, half), |x, y| (star, cut((x.abs().sqrt() + y.abs().sqrt()).powi(2) - half * 0.72)));
    }

    /// The golden badge of an Aniimo in the panel that has something rare: its soft shadow, its disc, a light sign on it.
    fn badge(&mut self) {
        let (cut, all) = (self.cut(), (-44.0, -44.0, 44.0, 44.0));
        self.put(all, |x, y| ([0.0; 3], (0.5 * (43.0 - x.hypot(y)) / 9.0).clamp(0.0, 0.5) as f32));
        self.put(all, |x, y| ([214.0, 148.0, 45.0], cut(x.hypot(y) - 34.5)));
        self.put(all, |x, y| ([254.0, 246.0, 232.0], cut((x.abs().sqrt() + y.abs().sqrt()).powi(2) - 27.0)));
    }
}

/// A part of a notice, by name: where it is, from the notice's own corner (units).
struct Part {
    name: String,
    area: Area,
}

fn part(name: impl Into<String>, area: Area) -> Part {
    Part { name: name.into(), area }
}

/// How long ago one came, and how long it is going (seconds).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Phase {
    since: f64,
    going: Option<f64>,
}

/// Standing: all of it there.
const REST: Phase = Phase { since: 9.0, going: None };

impl Phase {
    /// How strongly all of it shows, and how far left of its place it is, if it comes from `far` left and goes there.
    fn whole(&self, far: f64) -> (f64, f64) {
        match self.going {
            Some(g) => ((1.0 - g / 0.25).max(0.0), far * (g / 0.25).min(1.0)),
            None => ((self.since / 0.25).min(1.0), slides(far, self.since)),
        }
    }
}

/// How high the panel is: there is room for two lines of Aniimo, or for one.
fn high(caught: usize) -> f64 {
    if caught > 5 { 592.0 } else { 410.0 }
}

/// Where the middles of the panel's Aniimo are.
fn aniimo_at(i: usize) -> (f64, f64) {
    (122.9 + 179.2 * (i % 5) as f64, 285.2 + 192.0 * (i / 5) as f64)
}

/// The panel "Catch with a Tumbler", at its place: so many Aniimo; a few of them special ones, which are counted under its
/// title too. `bare`: only its body and its strip.
fn panel(pen: &mut Pen, caught: usize, which: u32, now: Phase, bare: bool) -> Vec<Part> {
    let (s, tall) = (now.since, high(caught));
    let (all, slid) = now.whole(150.0);
    let fades = now.going.map_or(1.0, |g| (1.0 - g / 0.25).max(0.0));
    let mut parts = vec![];
    // (what goes fades part by part, and slides away)
    let mut pen = pen.at(-slid, 0.0, 1.0, if now.going.is_some() { 1.0 } else { all });
    let widget = along(&[(0.283, 0.0), (0.383, 1.0)], s) * fades;
    {
        let mut pen = pen.fading(widget * along(&[(0.0, 0.0), (0.333, 1.0)], s));
        let wide = 960.0 + along(&[(0.283, -239.7), (0.35, -193.0), (0.517, -46.7), (0.883, 0.0)], s);
        let deep = (tall + along(&[(0.283, -364.0), (0.333, -337.0), (0.533, -39.4), (0.883, 0.0)], s)).max(180.0);
        let body = (0.0, 0.0, wide, deep);
        pen.plate(body, 66.0, BODY, 0.44);
        let (cut, share) = (pen.cut(), 960.0 / wide);
        const COVERS: [f64; 13] = [0.684, 0.677, 0.660, 0.638, 0.603, 0.572, 0.537, 0.502, 0.464, 0.413, 0.355, 0.297, 0.24];
        pen.put((0.0, 0.0, wide, 176.0), |u, v| {
            let at = (u * share / 80.0).clamp(0.0, 11.999);
            let covers = COVERS[at as usize] * (1.0 - at.fract()) + COVERS[at as usize + 1] * at.fract();
            let on = (u * share / 240.0).clamp(0.0, 1.0) as f32;
            ([88.0 + 15.0 * on, 80.0 + 23.0 * on, 199.0 + 4.0 * on], covers as f32 * cut(outside_box(u, v, body, 66.0)) * cut(v - 175.5))
        });
        pen.rim(body, 66.0, 4.0, [0.0; 3], 0.072);
    }
    if bare {
        return parts;
    }
    let special = (0..caught as u32).filter(|i| toss(which, 70 + i) < 0.18).count();
    {
        let mut pen = pen.at(along(&[(0.3, -60.0), (0.55, -15.0), (1.133, 0.0)], s), 0.0, 1.0, widget * along(&[(0.3, 0.0), (0.55, 1.0)], s));
        let mid = if special > 0 { 52.0 } else { 87.0 };
        let title = pen.words("Catch with a Tumbler", (196.0, mid), 64.0, INK, 0.0);
        let count = pen.words(&format!("x{caught}"), (207.0 + title, mid), 64.0, INK, 0.0);
        parts.push(part("the title", (196.0, mid - 30.0, 196.0 + title, mid + 32.0)));
        parts.push(part("how many", (207.0 + title, mid - 30.0, 207.0 + title + count, mid + 32.0)));
        if special > 0 {
            pen.at(231.0, 121.0, 1.0, 1.0).sign(which, 32.0);
            let w = pen.words(&format!("x{special}"), (266.0, 121.0), 52.0, INK, 0.0);
            parts.push(part("how many special ones", (199.0, 89.0, 266.0 + w, 153.0)));
        }
    }
    for i in 0..caught.min(10) {
        let ((x, y), scale) = (aniimo_at(i), 0.64 * along(&[(0.0, 0.5), (0.25, 1.1), (0.5, 1.0)], s));
        let mut pen = pen.at(x, y, scale, widget * along(&[(0.0, 0.0), (0.167, 1.0)], s));
        pen.aniimo(which * 16 + i as u32, 0.5, 1.0);
        pen.plate((-42.0, 75.0, 42.0, 125.0), 25.0, DARK, 1.0);
        pen.words(&format!("{}", 1 + (toss(which, 40 + i as u32) * 69.0) as u32), (0.0, 102.0), 52.0, [255.0; 3], 0.5);
        if toss(which, 70 + i as u32) < 0.18 {
            pen.at(78.9, -89.1, 1.0, 1.0).badge();
        }
        parts.push(part(format!("Aniimo {}", i + 1), (x - 72.0, y - 82.0, x + 72.0, y + 82.0)));
    }
    // the ring with its glow and its small ball in the gap, and the Tumbler over it; the streaks beside it
    {
        let shows = along(&[(0.233, 0.0), (0.433, 1.0)], s) * now.going.map_or(1.0, |g| (1.0 - g / 0.133).max(0.0));
        let turned = along(&[(0.183, 46.0), (0.4, 14.0), (0.75, 2.0), (1.0, 0.0)], s);
        let mut pen = pen.at(84.4, 82.8, along(&[(0.233, 0.72), (0.55, 1.067), (1.183, 1.0)], s), shows);
        let cut = pen.cut();
        pen.put((-150.0, -150.0, 160.0, 160.0), |x, y| ([102.0, 80.0, 238.0], (1.0 - ((x - 26.0).hypot(y - 18.0) - 48.0) / 62.0).clamp(0.0, 1.0).powf(1.4) as f32));
        pen.put((-104.0, -104.0, 104.0, 104.0), |x, y| {
            let turn = (y.atan2(x).to_degrees() + turned).rem_euclid(360.0);
            // (open from 8 to 54 degrees; its ends round)
            let disc = |far: f64, turn: f64, r: f64| (x - far * (turn - turned).to_radians().cos()).hypot(y - far * (turn - turned).to_radians().sin()) - r;
            let ring = if (8.0..54.0).contains(&turn) { disc(90.0, 8.0, 10.0).min(disc(90.0, 54.0, 10.0)) } else { (x.hypot(y) - 90.0).abs() - 10.0 };
            let low = (y / 100.0) as f32;
            ([128.0 - 11.0 * low, 125.0 - 9.0 * low, 235.0 - 14.0 * low], cut(ring.min(disc(88.4, 30.0, 13.0))))
        });
    }
    {
        // (the Tumbler flies in from above, larger than it is, and falls into the ring)
        let shows = along(&[(0.0, 0.0), (0.067, 1.0)], s) * now.going.map_or(1.0, |g| along(&[(0.1, 1.0), (0.183, 0.0)], g));
        let x = 89.1 - along(&[(0.0, 113.0), (0.283, 45.5), (0.45, 10.5), (0.817, 0.0)], s);
        let y = 75.0 + along(&[(0.0, -72.0), (0.333, 43.0), (0.45, 3.0), (0.667, 0.0)], s);
        let mut pen = pen.at(x, y, along(&[(0.0, 1.0), (0.117, 1.47), (0.267, 0.9), (0.333, 0.89), (0.45, 0.98), (0.817, 1.0)], s), shows);
        let cut = pen.cut();
        pen.put((-84.0, -84.0, 84.0, 84.0), |x, y| {
            // (a cloud: lighter above, greyer below, its puffs shaded at their edges)
            let puffs = [(-30.0, -30.0), (20.0, -40.0), (45.0, 5.0), (-10.0, 20.0), (-45.0, 25.0), (20.0, 45.0)];
            let edge = puffs.iter().map(|p| ((x - p.0).hypot(y - p.1) - 26.0).abs()).fold(f64::MAX, f64::min);
            let (shade, low) = ((6.0 - edge).max(0.0) as f32 * 4.0, ((y + 80.0) / 160.0) as f32);
            ([244.0 - 40.0 * low - shade, 241.0 - 32.0 * low - shade, 238.0 - 20.0 * low - shade], cut(outside_tumbler(x, y)))
        });
        pen.plate((-26.0, -30.0, 26.0, -4.0), 11.0, [78.0, 70.0, 62.0], 1.0);
        for (x, y, colour) in [(-14.0, -17.0, [40.0, 226.0, 240.0]), (12.0, -18.0, [40.0, 226.0, 240.0]), (-52.0, 8.0, [140.0, 196.0, 84.0]), (-34.0, 0.0, [240.0, 214.0, 40.0]), (-50.0, -42.0, [226.0, 92.0, 92.0]), (44.0, -48.0, [90.0, 190.0, 200.0])] {
            pen.plate((x - 3.5, y - 7.0, x + 3.5, y + 7.0), 3.0, colour, 1.0);
        }
    }
    for ((ax, ay), (bx, by), colour) in [((-73.0f64, 51.0f64), (-32.5f64, 56.3f64), [98.0, 182.0, 244.0]), ((-44.5, 23.5), (-24.5, 33.0), [128.0, 120.0, 232.0]), ((146.0, -13.5), (158.5, -29.5), [98.0, 182.0, 244.0])] {
        let mut pen = pen.fading(along(&[(0.45, 0.0), (0.6, 1.0)], s) * fades);
        let cut = pen.cut();
        pen.put((ax.min(bx) - 6.0, ay.min(by) - 6.0, ax.max(bx) + 6.0, ay.max(by) + 6.0), |u, v| {
            let (dx, dy) = (bx - ax, by - ay);
            let on = (((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (colour, cut((u - ax - on * dx).hypot(v - ay - on * dy) - 4.5))
        });
    }
    parts.push(part("the Tumbler in its ring", (-16.0, -18.0, 185.0, 183.0)));
    parts
}

const NAMES: [&str; 8] = ["Mossling", "Emberkit", "Tide", "Gloomhopper", "Sir Bumble", "Kiwi", "Thornback", "Whisperwing"];

/// The card of one Aniimo, at its place: which, and how many signs after its level.
fn card(pen: &mut Pen, which: u32, signs: usize, now: Phase, bare: bool) -> Vec<Part> {
    let s = now.since;
    let (all, slid) = now.whole(100.0);
    let mut pen = pen.at(-slid, 0.0, 1.0, all);
    let mut parts = vec![];
    {
        let x = along(&[(0.083, -100.5), (0.2, 2.7), (0.35, 12.0), (0.833, 20.0)], s);
        let mut pen = pen.at(x, 88.0, along(&[(0.167, 0.49), (0.3, 1.0)], s), along(&[(0.167, 0.0), (0.233, 1.0)], s));
        let body = (0.0, -88.0, 640.0, 88.0);
        pen.plate(body, 88.0, BODY, 0.60);
        pen.rim(body, 88.0, 2.0, BODY, 0.2);
        let cut = pen.cut();
        // (a faint ring at its right end; and a flash over it as it comes)
        pen.put((479.0, -72.0, 623.0, 72.0), |u, v| (INK, 0.102 * cut(((u - 551.0).hypot(v) - 58.0).abs() - 11.0)));
        let flash = along(&[(0.0, 0.0), (0.117, 1.0), (0.25, 0.965), (0.417, 0.32), (0.833, 0.0)], s);
        pen.plate((-4.0, -92.0, 644.0, 92.0), 92.0, [255.0; 3], 0.604 * flash as f32);
    }
    if bare {
        return parts;
    }
    let x = along(&[(0.117, 184.0), (0.3, 194.0), (0.667, 197.0)], s);
    let w = pen.fading(along(&[(0.167, 0.0), (0.417, 1.0)], s)).words(NAMES[which as usize % NAMES.len()], (x, 51.4), 64.0, INK, 0.0);
    parts.push(part("the name", (x, 20.0, x + w, 84.0)));
    {
        let mut pen = pen.fading(along(&[(0.25, 0.0), (0.5, 1.0)], s));
        let level = format!("Lv. {}", 1 + (toss(which, 31) * 69.0) as u32);
        let (x, w) = (x - 10.0, long(&level, 52.0, pen.k) + 60.5);
        pen.plate((x, 100.0, x + w, 158.0), 29.0, DARK, 1.0);
        pen.words(&level, (x + w / 2.0, 129.0), 52.0, INK, 0.5);
        parts.push(part("the level", (x, 100.0, x + w, 158.0)));
        for n in 0..signs {
            let mid = x + w + 52.0 + 84.0 * n as f64;
            pen.at(mid, 129.0, 1.0, 1.0).sign(which + n as u32, 32.0);
            parts.push(part(format!("sign {}", n + 1), (mid - 32.0, 97.0, mid + 32.0, 161.0)));
        }
    }
    pen.at(88.0, 88.0, 0.85 * along(&[(0.0, 0.653), (0.25, 1.107), (0.333, 1.079), (0.5, 1.0)], s), 1.0).aniimo(which * 16, 1.0, along(&[(0.0, 0.0), (0.333, 1.0)], s) as f32);
    parts.push(part("the Aniimo", (-7.0, -20.0, 183.0, 189.0)));
    parts
}

/// What the player plays with: a keyboard (with these letters on the keys for "Close" and "View"), or a pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum With {
    Keys(&'static str, &'static str),
    Xbox,
    Station,
    Switch,
}

impl With {
    fn pad(&self) -> bool {
        !matches!(self, With::Keys(..))
    }
}

/// The hints at a time: what the player plays with; and, once a pad's button for "View" went down over this notice, how
/// full the ring round it is (0 to 1).
type Hints = (With, Option<f32>);

/// The row of key hints under a notice, its right end and its middle line given: "Close" and "View", each after its key.
/// Which parts it has, and where the middle of the button for "View" is.
fn hints(pen: &mut Pen, right: f64, mid: f64, (with, ring): Hints) -> (Vec<Part>, (f64, f64)) {
    /// From a key to its word, and from a word to the next key.
    const AFTER: (f64, f64) = (6.0, 50.0);
    let k = pen.k;
    let (mut parts, mut view, mut x) = (vec![], (0.0, 0.0), right);
    for (n, word) in [(1, "View"), (0, "Close")] {
        let cap = |say: &str| (long(say, 40.0, k) + 30.0).max(57.6);
        let wide = match with {
            With::Keys(a, b) => cap([a, b][n]).max(72.0),
            _ => 96.0,
        };
        let w = long(word, 52.0, k);
        x -= wide + AFTER.0 + w;
        let cx = x + wide / 2.0;
        if let With::Keys(a, b) = with {
            // (white, with a dark rim round it)
            let (say, half) = ([a, b][n], cap([a, b][n]) / 2.0 - 3.2);
            let all = (cx - half, mid - 25.6, cx + half, mid + 25.6);
            let cut = pen.cut();
            pen.put((cx - half - 3.2, mid - 28.8, cx + half + 3.2, mid + 28.8), |u, v| {
                let d = outside_box(u, v, all, 7.5);
                ([0.0; 3], 0.3 * (cut(d - 3.2) - cut(d)))
            });
            pen.plate(all, 7.5, [255.0; 3], 0.902);
            pen.words(say, (cx, mid), 40.0, [61.0, 61.0, 79.0], 0.5);
            parts.push(part(format!("the key for {word}"), all));
        } else {
            let (hw, hh) = match (with, n) {
                (With::Station, 0) => (42.0, 30.0),
                (With::Station, _) => (26.0, 41.0),
                _ => (38.0, 38.0),
            };
            let (all, round) = ((cx - hw, mid - hh, cx + hw, mid + hh), hw.min(hh));
            if (with, n) == (With::Station, 0) {
                // (the pad to touch: wider above than below)
                let side = |v: f64| along(&[(-31.0, 22.0), (-29.0, 26.0), (-21.0, 36.0), (-13.0, 40.5), (-5.0, 41.0), (3.0, 39.5), (11.0, 37.0), (19.0, 32.5), (27.0, 24.0), (31.0, 18.0)], v);
                let cut = pen.cut();
                pen.put(all, |u, v| {
                    let d = (((u - cx).abs() - side(v - mid)) * 0.92).max((v - mid).abs() - 30.0);
                    if d < -4.0 { (DARK, 0.9) } else { ([153.0, 156.0, 165.0], 0.8 * cut(d)) }
                });
            } else {
                pen.plate(all, round, DARK, 0.9);
                pen.rim(all, round, 4.0, [153.0, 156.0, 165.0], 0.8);
            }
            match (with, n) {
                // two cards one behind the other; a field of dots; a line, and two that cross; three lines
                (With::Xbox, 0) => {
                    pen.rim((cx - 21.0, mid - 16.0, cx + 11.0, mid + 6.0), 6.0, 5.0, INK, 1.0);
                    pen.plate((cx - 13.0, mid - 8.0, cx + 21.0, mid + 16.0), 6.0, DARK, 1.0);
                    pen.rim((cx - 12.0, mid - 7.0, cx + 20.0, mid + 15.0), 6.0, 5.0, INK, 1.0);
                }
                (With::Station, 0) => {
                    for i in 0..18 {
                        let (dx, dy) = (f64::from(i % 6) * 8.0 - 20.0, f64::from(i / 6) * 10.0 - 10.0);
                        pen.plate((cx + dx - 2.5, mid + dy - 2.5, cx + dx + 2.5, mid + dy + 2.5), 1.5, INK, 1.0);
                    }
                }
                (With::Switch, _) => {
                    pen.plate((cx - 18.0, mid - 3.5, cx + 18.0, mid + 3.5), 3.0, INK, 1.0);
                    if n == 1 {
                        pen.plate((cx - 3.5, mid - 18.0, cx + 3.5, mid + 18.0), 3.0, INK, 1.0);
                    }
                }
                _ => {
                    let half = if with == With::Station { 10.0 } else { 19.0 };
                    [-12.0, 0.0, 12.0].iter().for_each(|v| pen.plate((cx - half, mid + v - 2.5, cx + half, mid + v + 2.5), 2.0, INK, 1.0));
                }
            }
            // (of the one for "View" only what the ring leaves free)
            let (pw, ph) = if n == 1 { (21.0, 22.0) } else { (hw * 0.85, hh * 0.85) };
            parts.push(part(format!("the button for {word}"), (cx - pw, mid - ph, cx + pw, mid + ph)));
        }
        if n == 1 {
            view = (cx, mid);
            if let Some(full) = ring.filter(|_| with.pad()) {
                // (a dark track between two thin light lines; the light over it, clockwise from the top; a small arrow at
                // the top)
                let (cut, all) = (pen.cut(), (cx - 68.0, mid - 68.0, cx + 68.0, mid + 68.0));
                pen.put(all, |u, v| {
                    let r = (u - cx).hypot(v - mid);
                    let line = cut((r - 33.55).abs() - 1.65).max(cut((r - 47.85).abs() - 1.65));
                    if line > 0.0 { ([221.0; 3], 0.8 * line) } else { ([0.0; 3], 0.67 * cut((r - 40.7).abs() - 5.9)) }
                });
                pen.put(all, |u, v| {
                    let turn = ((u - cx).atan2(mid - v) / std::f64::consts::TAU).rem_euclid(1.0);
                    (INK, if turn < f64::from(full) { cut(((u - cx).hypot(v - mid) - 38.65).abs() - 5.05) } else { 0.0 })
                });
                pen.put((cx - 20.0, mid - 60.0, cx + 20.0, mid - 26.0), |u, v| {
                    let d = ((u - cx).abs() * 0.78 + (v - mid + 50.0) * 0.62 - 9.0).max(mid - 56.0 - v);
                    if cut(d) > 0.5 { (INK, cut(d)) } else { ([60.0, 60.0, 78.0], 0.8 * cut(d - 4.0)) }
                });
            }
        }
        let from = x + wide + AFTER.0;
        pen.words(word, (from, mid), 52.0, PLAIN, 0.0);
        parts.push(part(format!("the word {word}"), (from, mid - 26.0, from + w, mid + 28.0)));
        x -= AFTER.1;
    }
    (parts, view)
}

/// What the game shows: the panel of so many Aniimo, or the card of one with so many signs after its level (and a number
/// that decides what they look like), or a row of a pickup.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sort {
    Panel(usize, u32),
    Card(usize, u32),
    Row(usize),
}

/// One of them: when it comes (ms) and how long it stays (a card goes only once those over it are gone).
#[derive(Clone, Copy, Debug)]
struct Event {
    sort: Sort,
    comes: u64,
    stays: u64,
}

/// All that happens in a play.
#[derive(Clone)]
struct Scene {
    size: (i32, i32),
    /// How far left of where the files have them the notices are (units).
    aside: f64,
    events: Vec<Event>,
    /// What the player plays with, from when on; none: the game shows no hints.
    with: Vec<(u64, With)>,
    /// When a pad's button for "View" is held, from and to.
    held: Vec<(u64, u64)>,
    /// The player closes the last notice then; opens a screen then, and all is gone at once.
    closed: Option<u64>,
    opened: Option<u64>,
    /// How long a card takes to move up a place.
    climbs: u64,
    /// The worlds behind, each from when on, and how fast they pass (pixels a second); times without any picture.
    worlds: Vec<(u64, Rc<Vec<f32>>)>,
    pan: (f64, f64),
    gaps: Vec<(u64, u64)>,
    /// When the game hides all that is over its world (a pad's wheel is open), from and to.
    hidden: Vec<(u64, u64)>,
}

/// One of them at one moment: which, how far under the first place (units), how long ago it came, how long it has been
/// on the screen without a break, how long it is going (ms), when it last moved up, whether the hints are under it, and
/// since when the ring is there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Now {
    of: usize,
    down: f64,
    since: u64,
    seen: u64,
    going: Option<u64>,
    moved: Option<u64>,
    hints: bool,
    ringed: Option<u64>,
}

impl Now {
    fn phase(&self) -> Phase {
        Phase { since: self.since as f64 / 1000.0, going: self.going.map(|g| g as f64 / 1000.0) }
    }

    fn stands(&self) -> bool {
        self.going.is_none()
    }

    /// Which one, where, and whether with hints.
    fn stand(&self) -> (usize, i64, bool) {
        (self.of, (self.down * 8.0) as i64, self.hints)
    }
}

/// The hints under a notice, alone: their picture, their parts (from the notice's corner), and the middle of the button
/// for "View".
struct Under {
    layer: Layer,
    parts: Vec<Part>,
    view: (f64, f64),
}

impl Scene {
    fn of(size: (i32, i32), events: Vec<Event>) -> Scene {
        Scene { size, aside: 0.0, events, with: vec![], held: vec![], closed: None, opened: None, climbs: 125, worlds: vec![], pan: (0.0, 0.0), gaps: vec![], hidden: vec![] }
    }

    /// Where the game has its notices of a catch.
    fn place(&self) -> Place {
        let p = Place::of(self.size.0, self.size.1);
        Place { left: p.left - self.aside * p.k, ..p }
    }

    fn row(&self, of: usize) -> bool {
        matches!(self.events[of].sort, Sort::Row(_))
    }

    /// How large the worlds are.
    fn world(&self) -> (usize, usize) {
        let k = self.place().k;
        ((2300.0 * k) as usize, (1750.0 * k) as usize)
    }

    fn with(&self, t: u64) -> Option<With> {
        self.with.iter().rev().find(|w| t >= w.0).or(self.with.first()).map(|w| w.1)
    }

    /// The game, step by step until nothing is there any more, as its scripts have it: one after another in a list; the
    /// first card goes when its time is over, and those under it move up once it is gone; the hints are under the last.
    fn shows(&self) -> Vec<Vec<Now>> {
        let last_comes = self.events.iter().map(|e| e.comes).max().unwrap_or(0);
        let (mut list, mut all): (Vec<Now>, Vec<Vec<Now>>) = (vec![], vec![]);
        for t in (0..).step_by(STEP as usize) {
            for of in (0..self.events.len()).filter(|of| (t..t + STEP).contains(&self.events[*of].comes)) {
                let step = if self.row(of) { 136.0 } else { NEXT };
                list.push(Now { of, down: step * list.len() as f64, since: 0, seen: 0, going: None, moved: None, hints: false, ringed: None });
            }
            let hidden = self.hidden.iter().any(|h| t >= h.0 && t < h.1);
            let opened = self.opened.is_some_and(|at| t >= at);
            if opened {
                list.clear();
            }
            list.retain(|n| n.going.is_none_or(|g| g < GOES));
            for n in &mut list {
                n.since = t.saturating_sub(self.events[n.of].comes);
                n.seen = if hidden { 0 } else { n.seen + STEP };
                n.going = n.going.map(|g| g + STEP);
            }
            // (of cards only the first is looked at: the next waits until that one is gone)
            let waits = list.first().is_some_and(|n| !self.row(n.of));
            for n in list.iter_mut().take(if waits { 1 } else { usize::MAX }) {
                if n.stands() && n.since >= self.events[n.of].stays {
                    n.going = Some(0);
                }
            }
            let last = list.len().saturating_sub(1);
            for (i, n) in list.iter_mut().enumerate() {
                let row = self.row(n.of);
                let (to, step) = if row { (136.0 * i as f64, 136.0 / 125.0) } else { (NEXT * i as f64, NEXT / self.climbs as f64) };
                if n.down > to {
                    (n.down, n.moved) = ((n.down - step * STEP as f64).max(to), Some(t));
                }
                n.hints = i == last && !row && !self.with.is_empty();
                if n.hints && n.stands() {
                    if self.closed.is_some_and(|at| (t..t + STEP).contains(&at)) {
                        n.going = Some(0);
                    }
                    if n.ringed.is_none() && self.with(t).is_some_and(|w| w.pad()) && self.held.iter().any(|h| (t..t + STEP).contains(&h.0)) {
                        n.ringed = Some(t);
                    }
                }
            }
            all.push(if hidden { vec![] } else { list.clone() });
            if list.is_empty() && (t > last_comes || opened) {
                break;
            }
        }
        all
    }

    /// The hints under this notice at a time, and how full the ring is: a quarter of a second after the button went down
    /// it begins to fill, and it is empty again as soon as it is let go.
    fn hints(&self, n: &Now, t: u64) -> Option<Hints> {
        let with = self.with(t)?;
        let ring = n.ringed.filter(|_| with.pad()).map(|from| {
            let held = self.held.iter().find(|h| h.0 + STEP > from && t >= h.0 && t < h.1);
            held.map_or(0.0, |h| ((t - h.0) as f32 - HOLD.0 as f32) / (HOLD.1 - HOLD.0) as f32).clamp(0.0, 1.0)
        });
        n.hints.then_some((with, ring))
    }

    /// The part of the game's picture in which its notices and all that belongs to them lie.
    fn part(&self) -> Rect {
        let (x, y, w, h) = Place::of(self.size.0, self.size.1).boxed((-110.0, -60.0, 1010.0, 790.0), 2);
        (x.max(0), y.max(0), w + x.min(0), (y + h).min(self.size.1) - y.max(0))
    }

    /// A layer from so far to so far down (units).
    fn layer(&self, from: f64, to: f64) -> Layer {
        let (p, part) = (self.place(), self.part());
        let y0 = ((p.top + from * p.k).floor() as i32).max(part.1);
        let y1 = ((p.top + to * p.k).ceil() as i32).min(part.1 + part.3);
        Layer::new((part.0, y0, part.2, (y1 - y0).max(1)))
    }

    /// A notice drawn alone, with nothing else: its picture and its parts.
    fn alone(&self, now: &Now, phase: Phase, bare: bool) -> (Layer, Vec<Part>) {
        let (p, sort) = (self.place(), self.events[now.of].sort);
        let foot = if let Sort::Panel(n, _) = sort { high(n) + 8.0 } else { 205.0 };
        let mut l = self.layer(now.down - 60.0, now.down + foot);
        let mut pen = Pen { on: &mut l, k: p.k, left: p.left, top: p.top + now.down * p.k, shows: 1.0 };
        let parts = match sort {
            Sort::Panel(n, which) => panel(&mut pen, n, which, phase, bare),
            Sort::Card(signs, which) => card(&mut pen, which, signs, phase, bare),
            Sort::Row(_) => vec![],
        };
        (l, parts)
    }

    /// The hints under a notice, alone.
    fn hinted(&self, now: &Now, phase: Phase, what: Hints) -> Under {
        let p = self.place();
        // (their right end; the notice's foot, under which they stand; how they come: with the card, or after the panel)
        let (right, foot, far, comes, late) = match self.events[now.of].sort {
            Sort::Panel(n, _) => (945.0, high(n), 150.0, [(0.767, 0.0), (0.967, 1.0)], along(&[(0.4, -266.0), (0.55, -56.0), (0.967, 0.0)], phase.since)),
            _ => (625.0, 176.0, 100.0, [(0.333, 0.0), (0.583, 1.0)], 0.0),
        };
        let mut layer = self.layer(now.down + foot - 30.0, now.down + foot + 118.0);
        let (all, slid) = phase.whole(far);
        let mut pen = Pen { on: &mut layer, k: p.k, left: p.left + (late - slid) * p.k, top: p.top + now.down * p.k, shows: all * along(&comes, phase.since) };
        let (parts, view) = hints(&mut pen, right, foot + 45.0, what);
        Under { layer, parts, view }
    }
}

/// aLogs, made up: it takes a reader's part at the pace asked for, counted from the last one, a few milliseconds late.
struct App {
    t: u64,
    scene: Scene,
    game: Vec<Vec<Now>>,
    asked: Option<(Rect, u64)>,
    every: u64,
    served: Option<u64>,
    handed: Option<u64>,
    last: Option<rows::Mat>,
    /// Notices at rest, and their hints, as drawn: they stand far longer than they move.
    kept: RefCell<HashMap<Kept, Rc<Layer>>>,
}

/// Which notice, where, and which hints under it (what the player plays with, and whether the ring is there).
type Kept = (usize, i64, Option<(With, bool)>);

fn row_words(n: usize) -> [(f64, f64); 2] {
    [(170.0, 300.0 + 20.0 * (n % 4) as f64), (360.0 + 10.0 * (n % 3) as f64, 460.0)]
}

impl App {
    fn new(scene: &Scene) -> App {
        App { t: 0, scene: scene.clone(), game: scene.shows(), asked: None, every: 200, served: None, handed: None, last: None, kept: RefCell::default() }
    }

    /// What the game shows at a time.
    fn now(&self, t: u64) -> &[Now] {
        self.game.get((t / STEP) as usize).map_or(&[], |n| n)
    }

    /// Whatever it showed from so long ago until this time (ms).
    fn lately(&self, t: u64, ms: u64) -> impl Iterator<Item = &Now> {
        (t.saturating_sub(ms) / STEP..=t / STEP).flat_map(|s| self.now(s * STEP))
    }

    /// A notice and its hints, drawn, as they are at a time: at rest from the ones kept.
    fn layers(&self, now: &Now, at: u64) -> Vec<Rc<Layer>> {
        let rest = now.stands() && now.since > 1250;
        let phase = if rest { REST } else { now.phase() };
        let keep = |of: Option<(With, bool)>, make: &dyn Fn() -> Layer| self.kept.borrow_mut().entry((now.of, (now.down * 8.0) as i64, of)).or_insert_with(|| Rc::new(make())).clone();
        let notice = || self.scene.alone(now, phase, false).0;
        let mut all = vec![if rest { keep(None, &notice) } else { Rc::new(notice()) }];
        if let Some((with, ring)) = self.scene.hints(now, at) {
            let hints = || self.scene.hinted(now, phase, (with, ring)).layer;
            all.push(if rest && ring.unwrap_or(0.0) == 0.0 { keep(Some((with, ring.is_some())), &hints) } else { Rc::new(hints()) });
        }
        all
    }

    fn picture(&self, t: u64, part: Rect) -> rows::Mat {
        let (w, h) = (part.2 as usize, part.3 as usize);
        let (cw, ch) = self.scene.world();
        let canvas = &self.scene.worlds.iter().rev().find(|w| t >= w.0).unwrap_or(&self.scene.worlds[0]).1;
        let (ox, oy) = ((self.scene.pan.0 * t as f64 / 1000.0) as usize, (self.scene.pan.1 * t as f64 / 1000.0) as usize);
        let mut pic = vec![0f32; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let from = ((part.1 as usize + y + oy) % ch * cw + (part.0 as usize + x + ox) % cw) * 3;
                pic[(y * w + x) * 3..][..3].copy_from_slice(&canvas[from..from + 3]);
            }
        }
        let full = Place::of(self.scene.size.0, self.scene.size.1);
        let p = Place { left: full.left - f64::from(part.0), top: full.top - f64::from(part.1), ..full };
        for now in self.now(t) {
            if let Sort::Row(n) = self.scene.events[now.of].sort {
                let (strong, slid) = now.phase().whole(100.0);
                put_with(&mut pic, (w, h), &p, p.top + (56.2 + now.down) * p.k, rows::colour_of(1 + n % 4), &row_words(n), strong as f32, slid, &[(0.0, 17.0)]);
            } else {
                self.layers(now, t).iter().for_each(|l| l.onto(&mut pic, (w, h), (part.0, part.1)));
            }
        }
        let three = mat(&pic, w, h);
        let mut m = rows::Mat::new(w, h, 4);
        for (to, from) in m.data.chunks_exact_mut(4).zip(three.data.chunks_exact(3)) {
            to[..3].copy_from_slice(from);
        }
        m
    }
}

impl MadeUp for App {
    fn read(&mut self, part: Rect, every_ms: u32, again: bool) -> Look {
        if self.asked.is_none_or(|a| a.0 != part) {
            (self.asked, self.served, self.handed, self.last) = (Some((part, self.t)), None, None, None);
        }
        self.every = u64::from(every_ms);
        let since = self.asked.unwrap().1;
        loop {
            // (its own turn: up to a dozen milliseconds late, another time each time)
            let mut due = self.served.map_or(since + 9 + since % 13, |s| s + self.every + s % 11);
            if let Some(gap) = self.scene.gaps.iter().find(|g| due >= g.0 && due < g.1) {
                due = gap.1;
            }
            if due > self.t {
                break;
            }
            self.served = Some(due);
        }
        match self.served {
            None => Look::None,
            Some(s) if self.handed == Some(s) => Look::Late,
            Some(s) => {
                self.handed = Some(s);
                let m = self.picture(s, part);
                if self.last.as_ref() == Some(&m) && !again {
                    return Look::Same;
                }
                self.last = Some(m.clone());
                Look::Fresh(m)
            }
        }
    }

    fn pace(&mut self, every_ms: u32) {
        self.every = u64::from(every_ms);
    }

    fn age(&self) -> u64 {
        self.t - self.handed.unwrap_or(0)
    }
}

/// A pixel of the feed's drawing, by its place on the game's picture.
fn drawn(d: Option<&Drawing>, x: i32, y: i32) -> [f32; 4] {
    let Some(d) = d else { return [0.0; 4] };
    let (x, y) = (x - d.at.0, y - d.at.1);
    if x < 0 || y < 0 || x >= d.size.0 as i32 || y >= d.size.1 as i32 {
        return [0.0; 4];
    }
    let c = &d.rgba[(y as usize * d.size.0 + x as usize) * 4..][..4];
    [f32::from(c[0]), f32::from(c[1]), f32::from(c[2]), f32::from(c[3]) / 255.0]
}

/// How far apart two pixels of see-through pictures look, over a dark ground and over a light one (levels, the most of
/// the three colours).
fn apart(a: [f32; 4], b: [f32; 4]) -> f32 {
    let mut most = 0f32;
    for ground in [40.0, 215.0] {
        for i in 0..3 {
            most = most.max((a[i] - b[i] + (b[3] - a[3]) * ground).abs());
        }
    }
    most
}

/// Which pixels to look at: from where to where, and in which steps.
type Pixels = (i32, i32, i32, i32, usize);

/// An area of the notice so far down, in pixels of the game's picture.
fn boxed(p: &Place, down: f64, a: Area, fine: usize) -> Pixels {
    let (x, y) = (|u: f64| (p.left + u * p.k).round() as i32, |v: f64| (p.top + (down + v) * p.k).round() as i32);
    (x(a.0), y(a.1), x(a.2), y(a.3), fine)
}

/// How much of a part the feed's drawing lacks: 0 all as it is in the game, 1 as if the part were not there (more: another
/// thing is). `with` and `without`: the game's own with it and without; a pixel to any side is let pass.
fn lacks(d: Option<&Drawing>, with: &Layer, without: &Layer, (x0, y0, x1, y1, fine): Pixels) -> f32 {
    let sum = |of: &dyn Fn(i32, i32) -> f32| (y0..y1).step_by(fine).flat_map(|y| (x0..x1).step_by(fine).map(move |x| (x, y))).map(|(x, y)| of(x, y)).sum::<f32>();
    let whole = sum(&|x, y| apart(with.get(x, y), without.get(x, y))).max(1.0);
    let mut least = f32::MAX;
    for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
        least = least.min(sum(&|x, y| apart(drawn(d, x + dx, y + dy), with.get(x, y))) / whole);
        if least < 0.25 {
            break;
        }
    }
    least
}

/// How much of a part's own light the feed's drawing has (1: all of it), and how far right and down of its place that is
/// (units), by the middle of all of it.
fn strength(d: Option<&Drawing>, with: &Layer, without: &Layer, (x0, y0, x1, y1, _): Pixels, k: f64) -> (f64, f64, f64) {
    let light = |c: [f32; 4]| f64::from((c[0] + c[1] + c[2]) / 3.0 + (1.0 - c[3]) * 110.0);
    let sums = |of: &dyn Fn(i32, i32) -> [f32; 4]| {
        let mut sum = (0.0, 0.0, 0.0);
        for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
            let much = (light(of(x, y)) - light(without.get(x, y))).abs();
            // (not the soft shadow, nor what little the body itself is off)
            if much > 40.0 {
                sum = (sum.0 + much, sum.1 + much * f64::from(x), sum.2 + much * f64::from(y));
            }
        }
        (sum.0, sum.1 / sum.0.max(1.0), sum.2 / sum.0.max(1.0))
    };
    let (own, is) = (sums(&|x, y| with.get(x, y)), sums(&|x, y| drawn(d, x, y)));
    (is.0 / own.0.max(1.0), (is.1 - own.1) / k, (is.2 - own.2) / k)
}

/// How full the ring is in the feed's drawing, whose middle is there: how much of it is light, clockwise from its top (as
/// far as the small arrow there leaves it free: 0.04 to 0.96); None: there is no ring.
fn fullness(d: Option<&Drawing>, (x, y): (f64, f64), k: f64) -> Option<f32> {
    let (mut there, mut light) = (0, 0);
    for i in 0..40 {
        let turn = (30.0 + 7.5 * (f64::from(i) + 0.5)).to_radians();
        let c = drawn(d, (x + 40.0 * k * turn.sin()).floor() as i32, (y - 40.0 * k * turn.cos()).floor() as i32);
        there += u32::from(c[3] > 0.45);
        light += u32::from(c[3] > 0.75 && c[1] > 150.0);
    }
    (there >= 32).then_some(match light {
        0 => 0.04,
        40.. => 0.96,
        n => (30.0 + 7.5 * n as f32) / 360.0,
    })
}

/// How strongly the notice at this place shows in the feed's drawing (its body, of the game's own 1), and how far right of
/// where it belongs its right end is (units; under 0: further left).
fn standing(d: Option<&Drawing>, p: &Place, sort: &Sort, down: f64) -> (f32, f64) {
    let (body, round, line, plain, covers) = match sort {
        Sort::Panel(n, _) => ((0.0, 0.0, 960.0, high(*n)), 66.0, 381.0, (916.0, 936.0), 0.44),
        _ => ((20.0, 0.0, 660.0, 176.0), 88.0, 88.0, (625.0, 645.0), 0.60),
    };
    let pixel = |u: f64| drawn(d, (p.left + u * p.k).floor() as i32, (p.top + (down + line) * p.k).floor() as i32)[3];
    let steps = |from: f64, to: f64| (0..=((to - from) * p.k * 2.0) as usize).map(move |i| from + i as f64 / (p.k * 2.0));
    let end = steps(body.2 - round, body.2).filter(|u| outside_box(*u, line, body, round) <= 0.0).last().unwrap_or(body.2);
    let all: Vec<f32> = steps(plain.0, plain.1).map(pixel).collect();
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    // (its right end: the last pixel at least half as strong as its body is, as far left as it may slide)
    let most = steps(plain.0 - 170.0, plain.1).map(pixel).fold(0.0, f32::max).min(covers * 1.3);
    let right = steps(plain.0 - 170.0, body.2 + 40.0).filter(|u| pixel(*u) >= most * 0.5 && most > 0.05).last().unwrap_or(-999.0);
    (mean / covers, right - end)
}

/// A notice of the game that stands, as it is by itself: its picture, the same without its parts, its parts, which pixels
/// are plain (no part and no edge near, only its body or nothing), and which are solid, with only solid ones near.
struct Truth {
    whole: Layer,
    bare: Layer,
    parts: Vec<Part>,
    plain: Vec<bool>,
    solid: Vec<bool>,
}

fn truth(scene: &Scene, n: &Now) -> Truth {
    let (whole, parts) = scene.alone(n, REST, false);
    let bare = scene.alone(n, REST, true).0;
    let ((w, h), k) = (whole.size, scene.place().k);
    let far_from = |is: &dyn Fn(usize) -> bool, r: usize| -> Vec<bool> {
        let mut near: Vec<u8> = (0..w * h).map(|i| if is(i) { 255 } else { 0 }).collect();
        rows::spread(&mut near, w, h, r, u8::max, 0);
        near.iter().map(|n| *n == 0).collect()
    };
    let odd = |i: usize| {
        let (x, y) = (i % w, i / w);
        let next = |x: usize, y: usize| apart(whole.px[i], whole.px[y.min(h - 1) * w + x.min(w - 1)]) > 14.0;
        apart(whole.px[i], bare.px[i]) > 14.0 || next(x + 1, y) || next(x, y + 1)
    };
    let plain = far_from(&odd, ((4.0 * k).ceil() as usize).max(2));
    let solid = far_from(&|i| whole.px[i][3] < 0.97, 2);
    Truth { plain, solid, whole, bare, parts }
}

/// What was wrong at a time: what (the same words for the same fault), and more about it.
struct Wrong {
    at: u64,
    what: String,
    more: String,
}

struct Played {
    wrong: Vec<Wrong>,
    /// For each event how long after it came one was on the screen, and how long after it began to go none was (ms).
    came: Vec<Option<u64>>,
    went: Vec<Option<u64>>,
    looks: u64,
    noted: Vec<String>,
    measured: Vec<(String, f64, f64, f64)>,
}

/// What the feed's drawing is held against.
struct Checks<'a> {
    app: &'a RefCell<App>,
    p: Place,
    fine: usize,
    truths: HashMap<(usize, i64), Truth>,
    hinted: HashMap<(usize, i64, With), Under>,
    /// Which notices have stood at their place.
    stood: HashSet<usize>,
    /// Of the words of those that have stood for long: how strong they were and how far off their place (`strength`).
    measured: Vec<(String, f64, f64, f64)>,
}

/// Faults by name, each with more about it.
type Faults = Vec<(String, String)>;

impl Checks<'_> {
    /// Everything that is wrong, at a time, with the notices in the feed's drawing.
    fn all(&mut self, t: u64, d: Option<&Drawing>) -> Faults {
        let app = self.app;
        let app = app.borrow();
        let mut wrong = vec![];
        let there = app.now(t);
        for n in there.iter().filter(|n| Self::whole(&app, n, t)) {
            let name = if there.len() > 1 { format!("card {}: ", (n.down / NEXT).round() as usize + 1) } else { String::new() };
            wrong.extend(self.parts(&app.scene, n, t, d).into_iter().map(|(what, more)| (format!("{name}{what}"), more)));
            wrong.extend(self.hints(&app, n, t, d).into_iter().map(|(what, more)| (format!("{name}{what}"), more)));
        }
        wrong.extend(self.elsewhere(&app, t, d));
        wrong
    }

    /// Whether this one has been standing at this place for long enough for all of it to be right.
    fn whole(app: &App, n: &Now, t: u64) -> bool {
        let soon = if matches!(app.scene.events[n.of].sort, Sort::Panel(..)) { WHOLE.1 } else { WHOLE.0 };
        n.stands() && !app.scene.row(n.of) && n.seen > soon && n.moved.is_none_or(|at| t - at > MOVED)
    }

    /// Whether nothing of it has moved for long.
    fn long(n: &Now, t: u64) -> bool {
        n.seen > LONG && n.moved.is_none_or(|at| t - at > LONG)
    }

    /// Its parts: is each there, is nothing else, and does it stand still?
    fn parts(&mut self, scene: &Scene, n: &Now, t: u64, d: Option<&Drawing>) -> Faults {
        let (p, k, fine) = (self.p, self.p.k, self.fine);
        let long = Self::long(n, t);
        let truth = self.truths.entry((n.of, (n.down * 8.0) as i64)).or_insert_with(|| truth(scene, n));
        let mut wrong: Faults = vec![];
        for part in &truth.parts {
            let much = lacks(d, &truth.whole, &truth.bare, boxed(&p, n.down, part.area, fine));
            if much > 0.5 {
                wrong.push((part.name.clone(), format!("{:.0} % off", much * 100.0)));
            } else if long && (part.name.contains("title") || part.name.contains("name") || part.name.contains("level") || part.name.contains("many")) {
                let (strong, right, down) = strength(d, &truth.whole, &truth.bare, boxed(&p, n.down, part.area, 1), k);
                self.measured.push((part.name.clone(), strong, right, down));
                if !(0.92..1.1).contains(&strong) || right.abs() > 3.0 || down.abs() > 1.5 {
                    wrong.push((format!("{}, as it stands", part.name), format!("{:.0} % of its light, {right:.1} units right of its place, {down:.1} down", strong * 100.0)));
                }
            }
        }
        // (all of it: one fault, not a dozen)
        if wrong.len() == truth.parts.len() {
            wrong = vec![("none of it is right".into(), String::new())];
        }
        let (mut other, mut holes, l) = (0u32, 0u32, &truth.whole);
        // (the hints lie over its foot, their ring a little higher up)
        let foot = if let Sort::Panel(c, _) = scene.events[n.of].sort { high(c) } else { 176.0 };
        let until = ((p.top + (n.down + foot - 26.0) * k) as i32 - l.at.1).clamp(0, l.size.1 as i32) as usize;
        for y in (0..until).step_by(fine) {
            for x in (0..l.size.0).step_by(fine) {
                let i = y * l.size.0 + x;
                if truth.plain[i] || truth.solid[i] {
                    let is = drawn(d, l.at.0 + x as i32, l.at.1 + y as i32);
                    other += u32::from(truth.plain[i] && apart(is, l.px[i]) > 48.0);
                    holes += u32::from(truth.solid[i] && is[3] < 0.6);
                }
            }
        }
        let area = |n: u32| f64::from(n) * (fine * fine) as f64 / (k * k);
        for (much, what) in [(area(other), "something on its plain body or beside it"), (area(holes), "holes in what is solid")] {
            if much > SPOT && wrong.first().is_none_or(|w| w.0 != "none of it is right") {
                wrong.push((what.into(), format!("{much:.0} square units")));
            }
        }
        let (strong, off) = standing(d, &p, &scene.events[n.of].sort, n.down);
        if strong > 0.9 && off.abs() < 2.0 + 1.5 / k {
            self.stood.insert(n.of);
        } else if self.stood.contains(&n.of) && (strong < 0.75 || off < -(6.0f64).max(2.6 / k)) {
            wrong.push(("it comes a second time".into(), format!("{:.0} units left of its place, {strong:.2} strong", -off)));
        }
        wrong
    }

    /// The hints under it, as they were at any time within the last moment; or none, where it has none.
    fn hints(&mut self, app: &App, n: &Now, t: u64, d: Option<&Drawing>) -> Faults {
        let (p, scene) = (self.p, &app.scene);
        let then = |at: u64| app.now(at).iter().find(|m| m.of == n.of).and_then(|m| scene.hints(m, at));
        let recent: Vec<Option<Hints>> = (0..=BEHIND / STEP).map(|i| then(t.saturating_sub(i * STEP))).collect();
        let had: Vec<Hints> = recent.iter().flatten().copied().collect();
        if had.is_empty() {
            // (as far as the next card's own place)
            let foot = if let Sort::Panel(c, _) = scene.events[n.of].sort { high(c) } else { 176.0 };
            let (x0, y0, x1, y1, _) = boxed(&p, n.down, (210.0, foot + 8.0, 625.0, foot + 56.0), 1);
            let left = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|(x, y)| drawn(d, *x, *y)[3] > 0.35).count() as f64 / (p.k * p.k);
            return if left > SPOT { vec![("hints where the game has none".into(), format!("{left:.0} square units"))] } else { vec![] };
        }
        if had.len() < recent.len() {
            return vec![];
        }
        let mut best: Option<Faults> = None;
        for with in had.iter().map(|h| h.0).collect::<HashSet<_>>() {
            let Under { layer, parts, view } = self.hinted.entry((n.of, (n.down * 8.0) as i64, with)).or_insert_with(|| scene.hinted(n, REST, (with, None)));
            let none = Layer::new((layer.at.0, layer.at.1, 1, 1));
            let mut wrong: Faults = vec![];
            for part in parts.iter() {
                let much = lacks(d, layer, &none, boxed(&p, n.down, part.area, 1));
                if much > 0.55 {
                    wrong.push((format!("hints: {}", part.name), format!("{:.0} % off", much * 100.0)));
                }
            }
            if wrong.len() == parts.len() {
                wrong = vec![("hints: none of them is right".into(), String::new())];
            } else {
                let is = fullness(d, (p.left + view.0 * p.k, p.top + (n.down + view.1) * p.k), p.k);
                let rings: Vec<Option<f32>> = had.iter().filter(|h| h.0 == with).map(|h| h.1).collect();
                let of = |pick: fn(f32, f32) -> f32, from: f32| rings.iter().flatten().fold(from, |a, b| pick(a, *b)).clamp(0.04, 0.96);
                let (least, most) = (of(f32::min, 1.0), of(f32::max, 0.0));
                match is {
                    None if rings.iter().all(Option::is_some) => wrong.push(("hints: the ring".into(), "not there".into())),
                    Some(_) if rings.iter().all(Option::is_none) => wrong.push(("hints: a ring where the game has none".into(), String::new())),
                    // (it goes on by itself between two looks: by a fifth, until the next one sees that it was let go)
                    Some(f) if rings.iter().any(Option::is_some) && (f < least - 0.08 || f > most + 0.28) => {
                        wrong.push(("hints: how full the ring is".into(), format!("{f:.2}, the game's was {least:.2} to {most:.2}")));
                    }
                    _ => {}
                }
            }
            if best.as_ref().is_none_or(|b| wrong.len() < b.len()) {
                best = Some(wrong);
            }
        }
        best.unwrap_or_default()
    }

    /// Anything where the game had nothing within the last moment.
    fn elsewhere(&self, app: &App, t: u64, d: Option<&Drawing>) -> Option<(String, String)> {
        let (d, p, k) = (d?, self.p, self.p.k);
        let mut may: Vec<Pixels> = vec![];
        for n in app.lately(t, LATE).filter(|n| !app.scene.row(n.of)) {
            let (right, foot) = if let Sort::Panel(c, _) = app.scene.events[n.of].sort { (990.0, high(c) + 14.0) } else { (690.0, 206.0) };
            let area = boxed(&p, n.down, (-130.0, -44.0, right + 2.0 / k, if n.hints { foot + 100.0 } else { foot }), 1);
            if !may.contains(&area) {
                may.push(area);
            }
        }
        let mut other = 0u32;
        for y in (0..d.size.1).step_by(self.fine) {
            for x in (0..d.size.0).step_by(self.fine) {
                if d.rgba[(y * d.size.0 + x) * 4 + 3] > 40 {
                    let (x, y) = (d.at.0 + x as i32, d.at.1 + y as i32);
                    other += u32::from(may.iter().all(|m| x < m.0 || y < m.1 || x >= m.2 || y >= m.3));
                }
            }
        }
        let other = f64::from(other) * (self.fine * self.fine) as f64 / (k * k);
        (other > SPOT).then(|| ("something where the game has nothing".into(), format!("{other:.0} square units")))
    }
}

/// A scene played through, with everything that was wrong at any sixtieth of a second. `shots`: a folder for a picture of
/// each fault, and what its name begins with.
fn play(scene: &Scene, shots: Option<(&std::path::Path, String)>) -> Played {
    let (p, own) = (scene.place(), Place::of(scene.size.0, scene.size.1));
    let app = Rc::new(RefCell::new(App::new(scene)));
    let until = app.borrow().game.len() as u64 * STEP + LATE + 150;
    let mut feed = Feed::with(None, Window::none());
    feed.reader.made_up = Some(app.clone());
    feed.resized(scene.size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
    let on = Game { window: 1, size: scene.size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let mut out = Played { wrong: vec![], came: vec![None; scene.events.len()], went: vec![None; scene.events.len()], looks: 0, noted: vec![], measured: vec![] };
    let mut checks = Checks { app: &app, p, fine: if p.k > 0.5 { 2 } else { 1 }, truths: HashMap::new(), hinted: HashMap::new(), stood: HashSet::new(), measured: vec![] };
    let mut shot: Vec<String> = vec![];
    // (what is wrong with the drawing, kept while neither it nor what it is held against changes)
    let (mut state, mut drawing_wrong): (Option<Vec<(Now, bool, bool)>>, Faults) = (None, vec![]);
    let (mut due, mut step) = (0, 0);
    for t in (0..until).step_by(2) {
        app.borrow_mut().t = t;
        let now = t0 + Duration::from_millis(t);
        if t >= due {
            due = t + (feed.look(on, (0, 0, scene.size.0, scene.size.1), &BOTH, now).as_millis() as u64).max(2);
            out.noted.extend(feed.notes.drain(..).map(|n| format!("{t}: {n}")));
        }
        if t < step {
            continue;
        }
        step = t + CHECK;
        let changed = feed.ease(now);
        if scene.gaps.iter().any(|g| t >= g.0 && t < g.1 + 400) {
            state = None;
            continue;
        }
        let mut wrong: Faults = vec![];
        let game = app.borrow();
        let (there, on_screen) = (game.now(t), feed.on_screen());
        for (row, n, name) in [(false, on_screen.1, "notices"), (true, on_screen.0, "rows")] {
            let must = there.iter().filter(|n| scene.row(n.of) == row && n.stands() && n.seen > SOON).count();
            let may = game.lately(t, LATE).filter(|n| scene.row(n.of) == row).map(|n| n.of).collect::<HashSet<_>>().len();
            if n < must || n > may {
                wrong.push((format!("too {} {name}", if n < must { "few" } else { "many" }), format!("{n}, the game has {must} to {may}")));
            } else if !row {
                // (as strong as it is, also while one moves up)
                let long = there.iter().filter(|n| !scene.row(n.of) && n.stands() && n.seen > SOON + 350).count();
                let strong = feed.on_card.strong();
                if strong.iter().filter(|s| **s > 0.75).count() < long {
                    wrong.push(("a notice fades that stands in the game".into(), format!("strengths {strong:.2?}, the game has {long}")));
                }
            }
        }
        for (i, e) in scene.events.iter().enumerate().filter(|(_, e)| t >= e.comes) {
            let n = if scene.row(i) { on_screen.0 } else { on_screen.1 };
            if n > 0 && out.came[i].is_none() {
                out.came[i] = Some(t - e.comes);
            }
            if n == 0 && out.came[i].is_some() && out.went[i].is_none() && there.iter().all(|n| n.of != i) {
                let stood = game.game.iter().rposition(|all| all.iter().any(|n| n.of == i && n.stands())).unwrap_or(0) as u64 * STEP;
                out.went[i] = Some(t.saturating_sub(stood));
            }
        }
        // (what it is held against changes with the game's own, with the hints of the last moment, and when what it had
        // half a second ago may be there no more)
        let now_state: Vec<(Now, bool, bool)> = there.iter().map(|n| (Now { since: 0, seen: 0, ..*n }, Checks::whole(&game, n, t), Checks::long(n, t))).collect();
        let lively = there.iter().any(|n| {
            let now = scene.hints(n, t);
            (0..=(BEHIND + CHECK) / STEP).map(|i| t.saturating_sub(i * STEP)).any(|at| game.now(at).iter().find(|m| m.of == n.of).is_none_or(|m| scene.hints(m, at) != now))
        });
        let then = |ago: u64| game.now(t.saturating_sub(ago)).iter().map(Now::stand).collect::<Vec<_>>();
        let over = then(LATE) != then(LATE + CHECK);
        let same = state.as_ref() == Some(&now_state);
        drop(game);
        if changed || lively || over || !same {
            let drawing = feed.on_card.draw(&own);
            drawing_wrong = checks.all(t, drawing.as_ref());
            if let Some((to, name)) = &shots {
                for (what, _) in wrong.iter().chain(&drawing_wrong) {
                    if !shot.contains(what) && shot.len() < 8 {
                        shot.push(what.clone());
                        let what: String = what.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
                        sheet(&app.borrow(), t, drawing.as_ref(), &to.join(format!("{name}-{t}-{what}.png")));
                    }
                }
            }
        }
        state = Some(now_state);
        wrong.extend(drawing_wrong.iter().cloned());
        out.wrong.extend(wrong.into_iter().map(|(what, more)| Wrong { at: t, what, more }));
    }
    (out.looks, out.measured) = (feed.looks, checks.measured);
    // (each catch is counted once: also those whose card moved up, or whose picture was gone for a moment)
    let app = app.borrow();
    let caught = |least: u64| (0..scene.events.len()).filter(|i| !scene.row(*i) && app.game.iter().filter(|all| all.iter().any(|n| n.of == *i && n.stands())).count() as u64 * STEP > least).count() as u64;
    let most = caught(0) * (1 + scene.hidden.len() as u64);
    if !(caught(SOON + 200)..=most).contains(&feed.shown_catches) {
        out.wrong.push(Wrong { at: until, what: "the count of catches".into(), more: format!("{}, there were {} to {}", feed.shown_catches, caught(SOON + 200), most) });
    }
    if feed.on_screen() != (0, 0) {
        out.wrong.push(Wrong { at: until, what: "left on the screen at the end".into(), more: format!("{:?}", feed.on_screen()) });
    }
    out
}

/// A picture of one moment: the game's, the feed's drawing over a chequered ground, and what the game has by itself
/// over the same.
fn sheet(app: &App, t: u64, d: Option<&Drawing>, to: &std::path::Path) {
    let part = app.scene.part();
    let (w, h) = (part.2 as usize, part.3 as usize);
    let game = app.picture(t, part);
    let ground: Vec<f32> = (0..w * h * 3).map(|i| if (i / 3 % w / 12 + i / 3 / w / 12) % 2 == 0 { 96.0 } else { 122.0 }).collect();
    let (mut alone, mut copy) = (ground.clone(), ground);
    for now in app.now(t).iter().filter(|n| !app.scene.row(n.of)) {
        app.layers(now, t).iter().for_each(|l| l.onto(&mut alone, (w, h), (part.0, part.1)));
    }
    for y in 0..h {
        for x in 0..w {
            let (c, to) = (drawn(d, part.0 + x as i32, part.1 + y as i32), &mut copy[(y * w + x) * 3..][..3]);
            (0..3).for_each(|i| to[i] = to[i] * (1.0 - c[3]) + c[i]);
        }
    }
    let wide = w * 3 + 16;
    let mut rgba = vec![255u8; wide * h * 4];
    for y in 0..h {
        for x in 0..w {
            let g = &game.data[(y * w + x) * 4..][..3];
            rgba[(y * wide + x) * 4..][..3].copy_from_slice(&[g[2], g[1], g[0]]);
            for (n, pic) in [(1, &copy), (2, &alone)] {
                let c = &pic[(y * w + x) * 3..][..3];
                rgba[(y * wide + n * (w + 8) + x) * 4..][..3].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8]);
            }
        }
    }
    rows::write_png(to, wide, h, &rgba);
}

/// What went wrong, each fault once with how long it lasted, the longest first.
fn faults(wrong: &[Wrong]) -> Vec<(u64, String)> {
    let mut by: BTreeMap<&str, Vec<&Wrong>> = BTreeMap::new();
    wrong.iter().for_each(|w| by.entry(&w.what).or_default().push(w));
    let mut all: Vec<(u64, String)> = by
        .into_iter()
        .map(|(what, of)| {
            let (first, last, long) = (of[0], of[of.len() - 1], of.len() as u64 * CHECK);
            let more = if first.more.is_empty() { String::new() } else { format!(" ({})", first.more) };
            (long, format!("{long} ms {what}{more}, {} to {}", first.at, last.at))
        })
        .collect();
    all.sort_by_key(|a| std::cmp::Reverse(a.0));
    all
}

/// The events played over four grounds, with the hints of a keyboard. Panics with everything that was wrong.
fn plays(size: (i32, i32), events: &[Event], name: &str) {
    let mut scene = Scene { with: vec![(0, With::Keys("N", "P"))], ..Scene::of(size, events.to_vec()) };
    let ((w, h), k) = (scene.world(), scene.place().k);
    let grounds: [(&str, Vec<f32>, (f64, f64)); 4] = [
        ("a calm world", world(w, h, 80.0), (0.0, 0.0)),
        ("a bright world, passing", world(w, h, 170.0), (600.0 * k, 90.0 * k)),
        ("a meadow", meadow(w, h, k, 5), (0.0, 0.0)),
        ("a meadow, passing", meadow(w, h, k, 9), (700.0 * k, 150.0 * k)),
    ];
    let mut wrong = vec![];
    for (ground, canvas, pan) in grounds {
        (scene.worlds, scene.pan) = (vec![(0, Rc::new(canvas))], pan);
        let g = play(&scene, None);
        let bad = faults(&g.wrong);
        println!("{name}, {ground}: came after {:?}, went after {:?} ms; {} looks, {} faults", g.came, g.went, g.looks, bad.len());
        if !bad.is_empty() {
            g.noted.iter().take(12).for_each(|n| println!("    noted: {n}"));
        }
        wrong.extend(bad.into_iter().map(|f| format!("{name}, {ground}: {}", f.1)));
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.iter().take(24).cloned().collect::<Vec<_>>().join("\n"));
}

const SIZES: [((i32, i32), &str); 3] = [((1920, 1080), "1080p"), ((3840, 2160), "4K"), ((1280, 720), "720p")];

#[test]
fn a_tumblers_catch() {
    for (size, name) in SIZES {
        plays(size, &[Event { sort: Sort::Panel(10, 1), comes: 600, stays: 2600 }], &format!("ten with a Tumbler, {name}"));
    }
}

#[test]
fn one_aniimo_caught() {
    for (size, name) in SIZES {
        plays(size, &[Event { sort: Sort::Card(0, 0), comes: 600, stays: 2600 }], &format!("one caught, {name}"));
    }
}

#[test]
fn three_caught_one_after_another() {
    let three = [0, 1, 2].map(|n| Event { sort: Sort::Card(n % 2, n as u32), comes: 600 + 700 * n as u64, stays: 3000 });
    plays((1920, 1080), &three, "three caught");
}

/// Cards that move up when the first one goes are followed all the way and stand in their new place to the pixel: large ones
/// (their letters' strokes hold some pixels before they are there), small ones (they lie otherwise on the pixels there), one
/// that still comes in when it has to move up, and with a button held under them. One that goes is not the lower one that
/// moved into its place.
#[test]
fn cards_that_move_up_are_followed() {
    for seed in [25, 597, 1948, 2101, 5089] {
        let (scene, told) = at_random(seed);
        let g = play(&scene, None);
        assert!(g.wrong.is_empty(), "seed {seed} ({told}): {:?}", g.wrong.iter().map(|w| (w.at, &w.what, &w.more)).next());
    }
}

/// Catches, one of them with a Tumbler, with every way to come and to go (motion.rs): what the game has at every step.
#[test]
fn catches_come_stay_and_go() {
    use super::play::motion;
    for (n, events) in [
        vec![Event { sort: Sort::Panel(6, 2), comes: 400, stays: 2400 }, Event { sort: Sort::Card(1, 7), comes: 4400, stays: 1500 }],
        (0..4).map(|n| Event { sort: Sort::Card(n as usize % 2, n), comes: 400 + 700 * u64::from(n), stays: 1800 }).collect(),
    ]
    .into_iter()
    .enumerate()
    {
        let mut scene = Scene { with: vec![(0, With::Keys("N", "P"))], ..Scene::of((1920, 1080), events) };
        let (w, h) = scene.world();
        scene.worlds = vec![(0, Rc::new(world(w, h, 80.0)))];
        let app = Rc::new(RefCell::new(App::new(&scene)));
        let until = app.borrow().game.len() as u64 * STEP + 600;
        let film = motion::film(scene.size, app.clone(), |t| app.borrow_mut().t = t, until);
        motion::every_way(&film, What::Catch, scene.events.len(), &format!("catches, {n}"));
    }
}

#[test]
fn pickups_right_after_a_catch() {
    let all = [
        Event { sort: Sort::Panel(4, 2), comes: 600, stays: 2000 },
        Event { sort: Sort::Row(0), comes: 2900, stays: 1800 },
        Event { sort: Sort::Row(1), comes: 2950, stays: 1800 },
        Event { sort: Sort::Card(0, 5), comes: 5100, stays: 1800 },
    ];
    plays((1920, 1080), &all, "a catch, pickups, a catch");
}

/// The scenes of these numbers (see `at_random`), in which this once went wrong: it must not again.
fn does_not_come_back(seed: u32, what: &str) {
    let (scene, told) = at_random(seed);
    let bad: Vec<String> = faults(&play(&scene, None).wrong).into_iter().map(|f| f.1).filter(|f| f.contains(what)).collect();
    assert!(bad.is_empty(), "scene {seed} ({told}): {}", bad.join("; "));
}

/// The next notice comes over a world as dark as a pad's buttons: the hints under the one before are gone all the same.
#[test]
fn hints_go_from_a_dark_world() {
    does_not_come_back(1224, "hints where the game has none");
}

/// A button is held while the other one cannot be read: the ring stands round that button.
#[test]
fn a_ring_round_the_only_button_that_is_read() {
    does_not_come_back(1658, "hints: the ring");
}

/// The same Aniimo caught twice: the player closes the lower notice, and that one goes; it does not lie on the upper one.
#[test]
fn the_lower_of_two_alike_is_closed() {
    let two = [1000, 1700].map(|comes| Event { sort: Sort::Card(1, 3), comes, stays: 3200 });
    let grounds: [Ground; 2] = [|w, h, _| world(w, h, 80.0), |w, h, k| meadow(w, h, k, 5)];
    for (n, ground) in grounds.into_iter().enumerate() {
        let mut scene = Scene { with: vec![(0, With::Keys("N", "P"))], closed: Some(3000), ..Scene::of((1920, 1080), two.to_vec()) };
        let ((w, h), k) = (scene.world(), scene.place().k);
        scene.worlds = vec![(0, Rc::new(ground(w, h, k)))];
        let g = play(&scene, None);
        assert!(g.wrong.is_empty(), "world {n}: {:?}", faults(&g.wrong).into_iter().map(|f| f.1).collect::<Vec<_>>());
    }
}

/// Makes a world so large, at a scale.
type Ground = fn(usize, usize, f64) -> Vec<f32>;

/// The upper of two goes while the lower one is still coming in, sooner and later: what is shown of that in its new place
/// is as strong and stands as the game's.
#[test]
fn one_that_still_comes_in_moves_up() {
    for after in [250, 400, 550, 700, 850, 1000] {
        // (the lower one begins to move so long after it came)
        let events = vec![Event { sort: Sort::Card(1, 3), comes: 600, stays: 1900 }, Event { sort: Sort::Card(2, 8), comes: 600 + 1900 + GOES - after, stays: 4400 }];
        let mut scene = Scene { with: vec![(0, With::Keys("N", "P"))], ..Scene::of((1920, 1080), events) };
        let ((w, h), k) = (scene.world(), scene.place().k);
        scene.worlds = vec![(0, Rc::new(meadow(w, h, k, 5)))];
        let g = play(&scene, None);
        assert!(g.wrong.is_empty(), "{after} ms after it came: {:?}", faults(&g.wrong).into_iter().map(|f| f.1).collect::<Vec<_>>());
        assert!(!g.measured.is_empty(), "nothing of it was measured");
    }
}

/// A pad's button that was held is let go while something light comes behind the other hint, which cannot be read then:
/// the ring does not go on filling.
#[test]
fn a_button_let_go_with_something_light_behind_the_other() {
    let events = vec![Event { sort: Sort::Card(1, 3), comes: 600, stays: 4000 }];
    let mut scene = Scene { with: vec![(0, With::Xbox)], held: vec![(2000, 2400)], ..Scene::of((1920, 1080), events) };
    let ((w, h), p) = (scene.world(), scene.place());
    let calm = world(w, h, 80.0);
    let there = Now { of: 0, down: 0.0, since: 9000, seen: 9000, going: None, moved: None, hints: true, ringed: None };
    let parts = scene.hinted(&there, REST, (With::Xbox, None)).parts;
    let mut lit = calm.clone();
    for part in parts.iter().filter(|part| part.name.contains("Close")) {
        let (x0, y0, x1, y1, _) = boxed(&p, 0.0, part.area, 1);
        for (x, y) in (y0 - 6..y1 + 6).flat_map(|y| (x0 - 6..x1 + 6).map(move |x| (x as usize % w, y as usize % h))) {
            lit[(y * w + x) * 3..][..3].copy_from_slice(&[250.0; 3]);
        }
    }
    scene.worlds = vec![(0, Rc::new(calm)), (2390, Rc::new(lit))];
    let g = play(&scene, None);
    assert!(g.wrong.is_empty(), "{:?}", faults(&g.wrong).into_iter().map(|f| f.1).collect::<Vec<_>>());
}

/// The world behind a standing notice is lit for a moment (as by lightning): one look reads another thing of it, and it
/// stays as it is.
#[test]
fn a_flash_behind_a_standing_card() {
    for lit in [30, 60, 120] {
        let events = vec![Event { sort: Sort::Card(1, 3), comes: 600, stays: 4000 }];
        let mut scene = Scene { with: vec![(0, With::Keys("N", "P"))], ..Scene::of((1920, 1080), events) };
        let ((w, h), k) = (scene.world(), scene.place().k);
        let calm = Rc::new(meadow(w, h, k, 5));
        scene.worlds = vec![(0, calm.clone()), (2500, Rc::new(world(w, h, 250.0))), (2500 + lit, calm)];
        let g = play(&scene, None);
        assert!(g.wrong.is_empty(), "lit for {lit} ms: {:?}", faults(&g.wrong).into_iter().map(|f| f.1).collect::<Vec<_>>());
    }
}

/// The game hides all of it at once for a while and shows it again (a pad's wheel is open meanwhile).
#[test]
fn all_is_hidden_for_a_while() {
    let one = vec![Event { sort: Sort::Panel(4, 2), comes: 600, stays: 4200 }];
    let two = [600, 1300].map(|comes| Event { sort: Sort::Card(1, comes as u32), comes, stays: 3600 }).to_vec();
    for events in [one, two] {
        let mut scene = Scene { with: vec![(0, With::Xbox)], hidden: vec![(2400, 3000)], ..Scene::of((1920, 1080), events) };
        let ((w, h), k) = (scene.world(), scene.place().k);
        scene.worlds = vec![(0, Rc::new(meadow(w, h, k, 5)))];
        let g = play(&scene, None);
        assert!(g.wrong.is_empty(), "{:?}", faults(&g.wrong).into_iter().map(|f| f.1).collect::<Vec<_>>());
    }
}

/// The player opens a screen while a notice is up, and that screen stands quite still: the feed is back to its slow looks
/// at the narrow part soon after.
#[test]
fn a_still_screen_over_a_notice_is_not_looked_at_closely() {
    let events = vec![Event { sort: Sort::Card(0, 0), comes: 600, stays: 4000 }];
    let mut scene = Scene { opened: Some(2000), ..Scene::of((1920, 1080), events) };
    let (w, h) = scene.world();
    scene.worlds = vec![(0, Rc::new(world(w, h, 80.0)))];
    let app = Rc::new(RefCell::new(App::new(&scene)));
    let mut feed = Feed::with(None, Window::none());
    feed.reader.made_up = Some(app.clone());
    feed.resized(scene.size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
    let on = Game { window: 1, size: scene.size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let (mut due, mut most, mut looks) = (0, 0, 0);
    for t in (0..5000).step_by(2) {
        app.borrow_mut().t = t;
        if t >= due {
            due = t + (feed.look(on, (0, 0, scene.size.0, scene.size.1), &BOTH, t0 + Duration::from_millis(t)).as_millis() as u64).max(2);
            looks += u32::from(t > 2600);
        }
        feed.ease(t0 + Duration::from_millis(t));
        most = most.max(feed.on_screen().1);
    }
    assert!(most == 1 && feed.on_screen() == (0, 0) && matches!(feed.part, super::Part::Narrow), "{most}, {:?}", feed.on_screen());
    // (2.4 seconds: five looks a second, not twenty)
    assert!(looks <= 14, "{looks} looks");
}

/// While it is not known yet at which place the list is, a meadow has what looks like a row's bar at another one: the
/// notice that stands at its own is shown as soon as any. (Scene 853 of the random ones.)
#[test]
fn a_bar_at_another_place_does_not_hold_up_a_notice() {
    let g = play(&at_random(853).0, None);
    let bad = faults(&g.wrong);
    assert!(bad.is_empty() && g.came[0].is_some_and(|ms| ms < 700), "came after {:?}; {}", g.came, bad.iter().map(|f| f.1.as_str()).collect::<Vec<_>>().join("; "));
}

/// What only looks like a notice (a ring like the Tumbler's, with nothing beside it) is let be for as long as it is there,
/// longer each time; a catch that comes when it has gone is shown as any other.
#[test]
fn a_catch_right_after_what_only_looked_like_one() {
    let events = vec![Event { sort: Sort::Card(0, 0), comes: 7900, stays: 2600 }];
    let mut scene = Scene { with: vec![(0, With::Keys("N", "P"))], ..Scene::of((1920, 1080), events) };
    let ((w, h), p) = (scene.world(), scene.place());
    let ringed = |light: f32| {
        let mut all = world(w, h, light);
        for (i, px) in all.chunks_exact_mut(3).enumerate() {
            let at = ((i % w) as f64 + 0.5 - p.left - 84.4 * p.k, (i / w) as f64 + 0.5 - p.top - 82.8 * p.k);
            if (81.0..100.5).contains(&(at.0.hypot(at.1) / p.k)) {
                px.copy_from_slice(&[126.0, 123.0, 230.0]);
            }
        }
        Rc::new(all)
    };
    // (the light changes meanwhile: a picture that stands still is not looked at again)
    scene.worlds = vec![(0, ringed(80.0)), (4800, ringed(84.0)), (7000, Rc::new(world(w, h, 80.0)))];
    let g = play(&scene, None);
    assert!(g.noted.iter().filter(|n| n.contains("could not be read: let be")).count() == 2, "{:?}", g.noted);
    assert!(g.came[0].is_some_and(|ms| ms < 900), "{:?}, {:?}", g.came, g.noted);
}

/// A number under the one given, by chance.
type Any<'a> = &'a mut dyn FnMut(u32) -> u32;

/// One to three rows of pickups from a time on, which is then the time they are gone.
fn pickups(events: &mut Vec<Event>, t: &mut u64, any: Any) -> String {
    let stays = 900 + 300 * u64::from(any(4));
    for i in 0..1 + any(3) {
        events.push(Event { sort: Sort::Row(any(12) as usize), comes: *t + 50 * u64::from(i), stays });
    }
    *t = events.last().map_or(*t, |e| e.comes + e.stays + GOES + 8) + u64::from(any(120));
    "pickups".to_string()
}

/// A play made up from a number: a size, a world, and a sequence of catches and pickups; and all of it in words.
fn at_random(seed: u32) -> (Scene, String) {
    let mut n = seed.wrapping_mul(2_654_435_761).wrapping_add(7);
    let mut chance = |below: u32| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 9) % below
    };
    let any: Any = &mut chance;
    let size = [(1280, 720), (1600, 900), (1920, 1080), (1920, 1080), (2560, 1440), (3840, 2160), (3440, 1440)][any(7) as usize];
    let mut scene = Scene::of(super::play::size_by_hand().unwrap_or(size), vec![]);
    scene.climbs = [100, 125, 200, 250][any(4) as usize];
    let mut told = vec![];
    scene.aside = [0.0, 0.0, 1.0, -1.0, 2.0, -2.0][any(6) as usize];
    // what happens, one thing after another for about six seconds
    let mut t = 400 + u64::from(any(300));
    if any(3) == 0 {
        told.push(pickups(&mut scene.events, &mut t, any));
    }
    let mut first = true;
    while first || (t < 3600 && any(2) == 0) {
        first = false;
        if any(2) == 0 {
            let (caught, stays) = (1 + any(10) as usize, 1900 + u64::from(any(2100)));
            scene.events.push(Event { sort: Sort::Panel(caught, any(1000)), comes: t, stays });
            told.push(format!("a panel of {caught} at {t}"));
            t += stays + GOES + 8;
        } else {
            // (each card goes once its time is over and those before it are gone; there are three at the most)
            let (cards, mut comes, mut free) = (1 + any(3), t, 0);
            for i in 0..cards {
                let stays = 1500 + u64::from(any(2000));
                scene.events.push(Event { sort: Sort::Card([0, 0, 1, 2][any(4) as usize], any(1000)), comes, stays });
                free = free.max(comes + stays) + GOES + 8;
                if i + 1 < cards {
                    comes = (comes + [204, 204, 400, 900, 1500][any(5) as usize]).min(free.saturating_sub(300)).max(comes + 204);
                }
            }
            told.push(format!("{cards} cards from {t}"));
            t = free;
        }
        t += u64::from(any(150));
        if any(3) == 0 {
            told.push(pickups(&mut scene.events, &mut t, any));
        }
    }
    let shown: Vec<Event> = scene.events.iter().filter(|e| !matches!(e.sort, Sort::Row(_))).copied().collect();
    let (from, to) = (shown[0].comes, shown.iter().map(|e| e.comes + e.stays).max().unwrap());
    let within = |any: Any| from + u64::from(any((to - from) as u32));
    // with what the player plays; now and then the game shows no hints, or the player takes up another thing
    let one = |any: Any| match any(6) {
        0..=2 => [With::Keys("N", "P"), With::Keys("N", "P"), With::Keys("F5", "G"), With::Keys("Tab", "0")][any(4) as usize],
        3 | 4 => With::Xbox,
        _ => [With::Station, With::Switch][any(2) as usize],
    };
    if any(8) != 0 {
        scene.with.push((0, one(any)));
        if any(3) == 0 {
            let at = within(any);
            scene.with.push((at, one(any)));
            told.push(format!("{:?} from {at}", scene.with[1].1));
        }
    }
    // a pad's button for "View" held for a while and let go; or until it opens the Aniimo's screen (a key does at once)
    let pad = |scene: &Scene, t: u64| scene.with(t).is_some_and(|w| w.pad());
    let mut at = from + 900;
    while at < to && any(3) > 0 {
        let hold = 120 + u64::from(any(420));
        if pad(&scene, at) {
            scene.held.push((at, at + hold));
            told.push(format!("held {at} to {}", at + hold));
        }
        at += hold + 200 + u64::from(any(1500));
    }
    match any(6) {
        0 => {
            let at = within(any).max(from + 300);
            scene.closed = Some(at);
            told.push(format!("closed at {at}"));
        }
        1 | 2 => {
            let mut at = within(any).max(from + 300);
            if pad(&scene, at) {
                scene.held.retain(|h| h.1 + 60 < at);
                scene.held.push((at, at + HOLD.1 + 100));
                told.push(format!("held from {at}"));
                at += HOLD.1 + 2;
            }
            scene.opened = Some(at);
            told.push(format!("a screen opened at {at}"));
        }
        _ => {}
    }
    // the world behind it
    let ((w, h), k) = (scene.world(), scene.place().k);
    let ground = |any: Any| match any(5) {
        0 => ("calm", world(w, h, 45.0 + any(80) as f32)),
        1 => ("bright", world(w, h, 150.0 + any(70) as f32)),
        _ => ("a meadow", meadow(w, h, k, any(1000))),
    };
    let (name, canvas) = ground(any);
    let mut behind = name.to_string();
    scene.worlds.push((0, Rc::new(canvas)));
    if any(3) != 0 {
        scene.pan = (f64::from(any(200)), f64::from(any(90)));
        behind += &format!(" passing {:.0} {:.0}", scene.pan.0, scene.pan.1);
    }
    if any(4) == 0 {
        let (at, (name, canvas)) = (within(any), ground(any));
        behind += &format!(", from {at} on {name}");
        scene.worlds.push((at, Rc::new(canvas)));
    }
    if let Some(at) = scene.opened {
        // (the screen that opens is light)
        scene.worlds.push((at, Rc::new(world(w, h, 205.0))));
        scene.worlds.sort_by_key(|w| w.0);
    }
    if any(4) == 0 {
        let at = within(any);
        scene.gaps.push((at, at + 80 + u64::from(any(500))));
        behind += &format!(", no picture {} to {}", scene.gaps[0].0, scene.gaps[0].1);
    }
    // (from the ten thousandth on: often the same Aniimo each time, a notice closed, all of it hidden for a while)
    if seed >= 10_000 {
        let first = scene.events.iter().map(|e| e.sort).find(|s| matches!(s, Sort::Card(..)));
        if let Some(first) = first.filter(|_| any(2) == 0) {
            scene.events.iter_mut().filter(|e| matches!(e.sort, Sort::Card(..))).for_each(|e| e.sort = first);
            told.push("each time the same Aniimo".into());
        }
        if scene.opened.is_none() && scene.closed.is_none() && any(2) == 0 {
            let at = within(any).max(from + 300);
            scene.closed = Some(at);
            told.push(format!("closed at {at}"));
        }
        if scene.opened.is_none() && any(3) == 0 {
            let at = within(any).max(from + 300);
            scene.hidden.push((at, at + 100 + u64::from(any(900))));
            told.push(format!("all hidden {} to {}", at, scene.hidden[0].1));
        }
    }
    let with = scene.with.first().map_or("no hints".to_string(), |w| format!("{:?}", w.1));
    let told = format!("{}x{}, {behind}, {with}: {}", scene.size.0, scene.size.1, told.join(", "));
    (scene, told)
}

/// By hand: catches at random times, of random Aniimo, over random worlds (`CATCH_SEEDS`: "from-to", "7,12,30"; `PLAY_SIZE`: the size of
/// the game's picture ("5120x1440"), instead of theirs; `CATCH_SHOT`: a folder
/// for a picture of each fault: the game's, the feed's, and what the game has by itself; `CATCH_SAY`: what the feed noted
/// in each). Says which went wrong and how, those first in which something was wrong the longest.
#[test]
#[ignore]
fn catches_at_random_by_hand() {
    let of = |name: &str| std::env::var(name).ok();
    let asked = of("CATCH_SEEDS").unwrap_or("0-20".into());
    let number = |v: &str| v.trim().parse::<u32>().expect("CATCH_SEEDS");
    let seeds: Vec<u32> = asked.split(',').flat_map(|v| v.split_once('-').map_or_else(|| number(v)..number(v) + 1, |(a, b)| number(a)..number(b))).collect();
    let shots = of("CATCH_SHOT").map(std::path::PathBuf::from);
    if let Some(to) = &shots {
        std::fs::create_dir_all(to).unwrap();
    }
    let say = of("CATCH_SAY").is_some();
    let (bad, came) = (std::sync::Mutex::new(vec![]), std::sync::Mutex::new(vec![]));
    let measured = std::sync::Mutex::new(std::collections::BTreeMap::<(i32, String), Vec<(f64, f64, f64, u32)>>::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(&seed) = seeds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let (scene, told) = at_random(seed);
                    let began = Instant::now();
                    let g = play(&scene, shots.as_ref().map(|s| (s.as_path(), format!("seed-{seed}"))));
                    came.lock().unwrap().extend(g.came.iter().zip(&scene.events).filter(|(_, e)| !matches!(e.sort, Sort::Row(_))).filter_map(|(c, _)| *c));
                    if say {
                        let noted: Vec<String> = g.noted.iter().map(|n| format!("    {n}")).collect();
                        println!("seed {seed} ({told}) took {:.1} s, {} looks; came after {:?}, went after {:?}\n{}", began.elapsed().as_secs_f64(), g.looks, g.came, g.went, noted.join("\n"));
                    }
                    for (name, strong, right, down) in g.measured {
                        measured.lock().unwrap().entry((scene.size.1, name)).or_default().push((strong, right, down, seed));
                    }
                    let all = faults(&g.wrong);
                    if !all.is_empty() {
                        let what: Vec<&str> = all.iter().map(|f| f.1.as_str()).collect();
                        bad.lock().unwrap().push((all[0].0, seed, format!("seed {seed} ({told}): {}", what.join("; "))));
                    }
                }
            });
        }
    });
    let (mut bad, mut came) = (bad.into_inner().unwrap(), came.into_inner().unwrap());
    bad.sort_by_key(|b| (std::cmp::Reverse(b.0), b.1));
    came.sort();
    let (half, most) = (came.get(came.len() / 2).unwrap_or(&0), came.last().unwrap_or(&0));
    let what = if seeds.len() < 2 || asked.contains(',') { asked } else { format!("{} to {}", seeds[0], seeds[seeds.len() - 1] + 1) };
    println!("random catch plays {what}: {} of {} went wrong (one was on the screen {half} ms after a notice came, the middle one of {}; {most} at the most)", bad.len(), seeds.len(), came.len());
    bad.iter().for_each(|b| println!("  {}", b.2));
    if of("CATCH_MEASURE").is_some() {
        println!("the words of those that stood for long: how strong they were (of the game's 1), how far right and down of their place (units): the least, the middle one, the most; whose the worst were");
        for ((high, name), mut all) in measured.into_inner().unwrap() {
            let mut say = format!("{high:>5} {name:<24}");
            for of in [|m: &(f64, f64, f64, u32)| m.0, |m: &(f64, f64, f64, u32)| m.1, |m: &(f64, f64, f64, u32)| m.2] {
                all.sort_by(|a, b| of(a).total_cmp(&of(b)));
                let (first, last) = (&all[0], &all[all.len() - 1]);
                say += &format!("  {:>6.2} {:>6.2} {:>6.2} ({}, {})", of(first), of(&all[all.len() / 2]), of(last), first.3, last.3);
            }
            println!("{say}");
        }
    }
}

/// By hand: the notices as they are drawn here, over a meadow, as pictures to look at (`CATCH_OUT`).
#[test]
#[ignore]
fn the_drawn_notices_by_hand() {
    let out = std::path::PathBuf::from(std::env::var("CATCH_OUT").expect("CATCH_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    for size in [(1920, 1080), (3840, 2160), (1280, 720)] {
        let mut scene = Scene::of(size, vec![]);
        let ((w, h), k) = (scene.world(), scene.place().k);
        scene.worlds.push((0, Rc::new(meadow(w, h, k, 3))));
        let cards = [0, 1, 2].map(|n| Event { sort: Sort::Card(n, n as u32), comes: 0, stays: 9000 });
        for (name, events, with) in [
            ("panel-xbox", vec![Event { sort: Sort::Panel(10, 7), comes: 0, stays: 9000 }], With::Xbox),
            ("panel-keys", vec![Event { sort: Sort::Panel(4, 5), comes: 0, stays: 9000 }], With::Keys("N", "P")),
            ("cards-station", cards[..2].to_vec(), With::Station),
            ("cards-switch", cards.to_vec(), With::Switch),
        ] {
            (scene.events, scene.with, scene.held) = (events, vec![(0, with)], vec![(3000, 3540)]);
            let app = App::new(&scene);
            for t in [120, 240, 400, 600, 2000, 3450] {
                sheet(&app, t, None, &out.join(format!("{name}-{}-{t}.png", size.1)));
            }
        }
    }
}

/// Three caught one after another, the catches put at the foot of the picture: how far all of them are pushed at once.
#[test]
fn attack_cards_at_the_foot_do_not_jump() {
    let mut all = 0;
    for size in [(1920, 1080), (3840, 2160)] {
        for (name, many) in [("one caught", 1), ("two caught", 2), ("three caught", 3)] {
            let events: Vec<Event> = (0..many).map(|n| Event { sort: Sort::Card(n % 2, n as u32), comes: 600 + 700 * n as u64, stays: 3000 }).collect();
            let mut scene = Scene::of(size, events);
            let (w, h) = scene.world();
            (scene.with, scene.worlds) = (vec![(0, With::Keys("N", "P"))], vec![(0, Rc::new(world(w, h, 80.0)))]);
            let app = Rc::new(RefCell::new(App::new(&scene)));
            let until = app.borrow().game.len() as u64 * STEP + 500;
            let mut feed = Feed::with(None, Window::none());
            feed.reader.made_up = Some(app.clone());
            feed.resized(size);
            let t0 = Instant::now();
            (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
            let on = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
            let mut edge = super::play::Edge::new(What::Catch, size, (900.0 * Place::of(size.0, size.1).k, 9e9), 100);
            let (mut due, mut step) = (0, 0);
            for t in (0..until).step_by(2) {
                app.borrow_mut().t = t;
                let now = t0 + Duration::from_millis(t);
                if t >= due {
                    due = t + (feed.look(on, (0, 0, size.0, size.1), &BOTH, now).as_millis() as u64).max(2);
                }
                if t >= step {
                    step = t + CHECK;
                    if feed.ease(now) || edge.corner.is_none() {
                        edge.drawn(&mut feed, t);
                    }
                }
            }
            edge.says(name);
            all += edge.pushed.len();
        }
    }
    assert_eq!(all, 0);
}
