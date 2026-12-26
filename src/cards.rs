//! The game's notices of a catch, found in a picture of the game and made again: the card of one Aniimo (its picture,
//! its name, its level and its signs; up to three under one another) and the panel of a catch with a Tumbler (all the
//! Aniimo caught at once). They come up in the corner of the rows of what you pick up (rows.rs), never together with
//! them.
//!
//! Each is laid out as the game lays it out (its own interface files, build 4238634 of 24 Dec 2026: the nodes
//! `UI_Node_Hud_Tip_GetSinglePet` and `UI_Prefab_Hud_Tip_GetPet_Multi`), in the units of rows.rs, from the same corner.
//! What lets the world through (the dark body, the panel's violet strip) is drawn anew from those numbers; what does not
//! (the Aniimo's pictures with their levels, the Tumbler in its ring, the signs) is taken as it is in the picture, by its
//! known outline; the words are lifted out as white ink, as the rows' are.
//!
//! A notice is told by what is always the same in it, whatever was caught: an Aniimo's picture is six-sided, with a dark
//! line round it that lets a known part of the picture through; the Tumbler's ring is solid and violet.

use crate::canvas::{Bounds, Canvas, Goes, Leaving, Pixels, Sized, another, holds, roomed};
use crate::hints::{self, Hints};
use crate::rows::{Drawing, Mat, Place, Rect, alike, byte, far, moved, rgb, spread};
#[cfg(test)]
use crate::rows::placed;
use crate::stage::{Face, Told};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The dark body of both.
const BODY: [f32; 3] = [42.0, 43.0, 63.0];
/// The words' white.
const WORDS: [f32; 3] = [243.0, 245.0, 255.0];
/// The dark ground of a level (solid).
const LEVEL: [f32; 3] = [61.0, 61.0, 80.0];

/// The card: from where to where across, how high (its ends are round), how much of the world its body covers, and its
/// edge; from one card to the next under it, and how many there are at most.
const CARD: (f64, f64, f64) = (20.0, 660.0, 176.0);
const CARD_COVERS: (f32, f32) = (0.60, 0.68);
const CARD_NEXT: f64 = 256.0;
const CARDS: usize = 3;
/// A card with one more key under it is this much longer.
const CARD_MORE: f64 = 128.0;
/// The yellow tag on the upper right of one that a companion gave: from where up to where down, where it ends, and its colour.
const CARD_TAG: (f64, f64, f64, [f32; 3]) = (-41.5, 35.5, 662.2, [251.0, 215.0, 51.0]);
/// Where its Aniimo's picture has its middle, and how large it is there.
const CARD_HEAD: (f64, f64, f64) = (88.0, 88.0, 0.85);
/// Its name; its level (where that begins, its middle line, half its height), and after it the signs: how far on, from one
/// to the next, and half across.
const CARD_NAME: (f64, f64, f64, f64) = (186.0, 6.0, 652.0, 97.0);
const CARD_LEVEL: (f64, f64, f64) = (187.0, 129.0, 29.0);
/// Where all its words are.
const CARD_WORDS: (f64, f64, f64, f64) = (CARD_NAME.0, CARD_NAME.1, CARD_NAME.2, CARD.2);
const CARD_SIGNS: (f64, f64, f64) = (20.0, 84.0, 32.0);

/// The panel: how wide, how high with one line of Aniimo and with two, how round its corners are; how much of the world
/// its body covers, and its edge.
const PANEL: (f64, f64, f64, f64) = (960.0, 410.0, 592.0, 66.0);
const PANEL_COVERS: (f32, f32) = (0.44, 0.55);
/// Its strip: how high; its colour at the left end and from a quarter of the way on; how much it covers, every 80 units.
const STRIP_HIGH: f64 = 174.0;
const STRIP: [[f32; 3]; 2] = [[88.0, 80.0, 199.0], [102.0, 103.0, 203.0]];
const STRIP_COVERS: [f32; 13] = [0.684, 0.677, 0.660, 0.638, 0.603, 0.572, 0.537, 0.502, 0.464, 0.413, 0.355, 0.297, 0.24];
/// The ring with the Tumbler in it: its middle, and from how far to how far from it.
const RING: (f64, f64, f64, f64) = (84.4, 82.8, 81.0, 100.5);
const RING_COLOUR: [f32; 3] = [126.0, 123.0, 230.0];
/// The ring's glow, over the strip and the first letter of the title: its middle, its colour, and how much it covers from
/// this far from its middle on, every so many units.
const GLOW: ((f64, f64), [f32; 3], (f64, f64)) = ((99.4, 93.8), [103.0, 78.0, 238.0], (86.0, 4.0));
const GLOW_COVERS: [f32; 17] = [0.645, 0.573, 0.495, 0.415, 0.337, 0.264, 0.202, 0.151, 0.112, 0.087, 0.065, 0.044, 0.029, 0.018, 0.011, 0.005, 0.0];
/// The three splash marks beside it: from where to where, and half how wide at either end.
const SPLASH: [((f64, f64, f64), (f64, f64, f64)); 3] = [((146.0, -13.5, 2.5), (158.5, -29.5, 4.5)), ((-24.5, 33.0, 3.0), (-44.5, 23.5, 6.0)), ((-32.5, 56.3, 2.8), (-73.0, 51.0, 4.8))];
/// Its words.
const PANEL_WORDS: (f64, f64, f64, f64) = (190.0, 6.0, 948.0, 168.0);
/// Under them, where there are special ones among them, a line of signs: the first one's middle, half across, and from its
/// middle to the number after it.
const PANEL_SIGNS: (f64, f64, f64, f64) = (231.0, 121.0, 32.0, 35.0);
/// Its Aniimo: the first one's middle, to the next across and down, how large, how many in a line and how many lines.
const HEADS: (f64, f64, f64, f64, f64) = (122.9, 285.2, 179.2, 192.0, 0.64);
const ACROSS: usize = 5;
const LINES: usize = 2;

/// An Aniimo's six-sided picture, in units of its own from its middle: how far above that its shape has its own middle,
/// from there to its upright sides, and how round its corners are; the line round it: its colour, how much of the picture
/// it covers, and how wide it is.
const HEAD: (f64, f64, f64) = (-4.0, 112.0, 47.0);
const LINE: ([f32; 3], f32, f64) = ([48.0, 56.0, 74.0], 0.70, 4.0);
/// The lines the game puts round it: the plain one, then those of the special ones, which lie on it: a Flash one's (three
/// kinds of it), a boss's and a mini boss's. The colour at its top, in the middle of its left side and of its right one, and
/// at its foot; and how much of what is seen there is that colour, the plain line's, and the picture's right inside it.
const LINES_ROUND: [([[f32; 3]; 4], [f32; 3]); 6] = [
    ([LINE.0; 4], [LINE.1, 0.0, 1.0 - LINE.1]),
    ([[241.0, 191.0, 255.0], [200.0, 156.0, 255.0], [200.0, 156.0, 255.0], [165.0, 121.0, 255.0]], [0.7, 0.21, 0.09]),
    ([[206.0, 70.0, 168.0], [150.0, 51.0, 159.0], [150.0, 51.0, 159.0], [101.0, 25.0, 147.0]], [0.7, 0.21, 0.09]),
    ([[186.0, 233.0, 255.0], [177.0, 231.0, 255.0], [245.0, 251.0, 255.0], [200.0, 240.0, 255.0]], [0.7, 0.21, 0.09]),
    ([[255.0, 123.0, 123.0], [150.0, 92.0, 102.0], [150.0, 92.0, 102.0], [62.0, 62.0, 80.0]], [1.0, 0.0, 0.0]),
    ([[231.0, 115.0, 157.0], [140.0, 88.0, 116.0], [140.0, 88.0, 116.0], [63.0, 61.0, 81.0]], [1.0, 0.0, 0.0]),
];
/// The first and the last of the Flash ones among them.
const FLASH: std::ops::RangeInclusive<usize> = 1..=3;
/// The glow over the line of an Umbral one: its colour and how much it covers, every 15 degrees clockwise from the right.
const UMBRAL: [([f32; 3], f32); 24] = [
    ([66.0, 41.0, 156.0], 0.83),
    ([99.0, 33.0, 132.0], 0.96),
    ([105.0, 56.0, 172.0], 0.98),
    ([106.0, 50.0, 147.0], 0.99),
    ([94.0, 29.0, 86.0], 1.0),
    ([59.0, 21.0, 69.0], 1.0),
    ([35.0, 18.0, 64.0], 1.0),
    ([84.0, 54.0, 147.0], 0.98),
    ([120.0, 58.0, 148.0], 0.94),
    ([120.0, 66.0, 142.0], 0.93),
    ([107.0, 82.0, 138.0], 0.93),
    ([109.0, 85.0, 152.0], 0.86),
    ([70.0, 65.0, 145.0], 0.78),
    ([21.0, 30.0, 77.0], 0.60),
    ([8.0, 24.0, 38.0], 0.20),
    ([20.0, 30.0, 60.0], 0.0),
    ([20.0, 30.0, 60.0], 0.0),
    ([20.0, 30.0, 60.0], 0.0),
    ([20.0, 30.0, 60.0], 0.0),
    ([20.0, 30.0, 60.0], 0.0),
    ([20.0, 30.0, 60.0], 0.0),
    ([20.0, 30.0, 60.0], 0.0),
    ([57.0, 99.0, 165.0], 0.10),
    ([153.0, 154.0, 209.0], 0.57),
];
/// Every line with and without that glow.
const LOOKS: usize = LINES_ROUND.len() * 2;
/// The coloured band over a Flash one's card: how much of the body it covers, every 30 units from 35 on (the first kind's,
/// and the other two's).
const BANDS: [[f32; 14]; 2] =
    [[0.70, 0.69, 0.69, 0.69, 0.68, 0.62, 0.51, 0.39, 0.31, 0.24, 0.17, 0.11, 0.06, 0.03], [0.99, 0.98, 0.98, 0.98, 0.96, 0.87, 0.72, 0.55, 0.43, 0.34, 0.24, 0.15, 0.08, 0.05]];
/// The golden badge an Aniimo with something rare has on its picture in the panel: its middle, how large, and its colour.
const BADGE: (f64, f64, f64, [f32; 3]) = (78.9, -89.1, 35.5, [214.0, 148.0, 45.0]);
/// The level under it (in the panel): its middle, half across, half down.
const HEAD_LEVEL: (f64, f64, f64, f64) = (0.0, 100.0, 42.0, 25.0);

/// How far around its place a notice is looked for: from how far left (the last of its way in, on which it is all there) to
/// how far right, and how far up and down (units).
const AROUND: (f64, f64, f64) = (-14.0, 4.0, 2.0);
/// How much of an outline has to be there: of a whole one, and of the left side of one.
const THERE: f32 = 0.36;
const THERE_LEFT: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The card of one Aniimo.
    Single,
    /// The panel of a catch with a Tumbler.
    Many,
}

/// A notice made again.
#[derive(Clone)]
pub struct Card {
    pub kind: Kind,
    /// Its picture's corner on the game's picture, its size, and the picture: red, green, blue (already times the cover)
    /// and how much of each pixel is covered.
    pub at: (i32, i32),
    pub size: (usize, usize),
    pub rgba: Rc<Vec<u8>>,
    /// The row of hints under it, as far as it could be read (the lowest notice has it).
    pub hints: Option<Rc<Hints>>,
    /// The notice's own corner on the game's picture.
    pub left: f64,
    pub top: f64,
    pub strong: f32,
    /// Two looks at it in its place agreed.
    pub settled: bool,
    sign: Sign,
    /// The same in all pictures of one notice, wherever it moves (0: not known).
    id: u32,
}

impl Card {
    /// The card or the panel itself on the game's own picture, without the border its picture has round it (`Read::of`): left,
    /// top, width, height. `k`: the scale of the game's list.
    fn box_of(&self, k: f64) -> (i32, i32, i32, i32) {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let (left, wide, high) = match self.kind {
            Kind::Single => (self.left + CARD.0 * k, w - (CARD.0 + 34.0) * k, CARD.2 * k),
            Kind::Many => (self.left, PANEL.0 * k, h - 58.0 * k),
        };
        (left.round() as i32, self.top.round() as i32, wide.max(1.0).round() as i32, high.max(1.0).round() as i32)
    }

    /// How far from the place that the files give it this one stands, across and down (units).
    #[cfg_attr(not(test), allow(dead_code))] // (the tests ask)
    pub fn shift(&self, p: &Place) -> (f64, f64) {
        let down = (self.top - p.top) / p.k;
        let place = if self.kind == Kind::Single { (down / CARD_NEXT).round() * CARD_NEXT } else { 0.0 };
        ((self.left - p.left) / p.k, down - place)
    }
}

/// What a notice says, for telling whether two looks saw the same: its words by where they stand, and its pictures'
/// colours.
#[derive(Clone, Debug, Default)]
struct Sign {
    words: Vec<u8>,
    faces: Vec<[u8; 3]>,
}

impl Sign {
    fn same(&self, other: &Sign) -> bool {
        let near = self.faces.iter().zip(&other.faces).filter(|(a, b)| a.iter().zip(*b).all(|(a, b)| a.abs_diff(*b) < 34)).count();
        self.faces.len() == other.faces.len() && near * 4 >= self.faces.len() * 3 && alike(&self.words, &other.words) > 0.8
    }
}

/// How much the ring's glow covers there.
fn glows(u: f64, v: f64) -> f32 {
    let ((mu, mv), _, (from, step)) = GLOW;
    let (du, dv) = (u - mu, v - mv);
    let far = du * du + dv * dv;
    let last = from + step * (GLOW_COVERS.len() - 1) as f64;
    if far >= last * last {
        return 0.0;
    }
    let n = ((far.sqrt() - from) / step).max(0.0);
    let i = (n as usize).min(GLOW_COVERS.len() - 2);
    let on = (n - i as f64) as f32;
    GLOW_COVERS[i] * (1.0 - on) + GLOW_COVERS[i + 1] * on
}

/// How long the way is that goes so far across and down (`hypot`, but several times as fast: it is asked for each pixel).
fn long(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// How far to either side of its middle the glow reaches on this line.
fn glow_reach(v: f64) -> f64 {
    let ((_, mv), _, (from, step)) = GLOW;
    let last = from + step * (GLOW_COVERS.len() - 1) as f64;
    (last * last - (v - mv) * (v - mv)).max(0.0).sqrt()
}

/// How far outside an Aniimo's picture a point is (in its own units, from its middle; under 0 inside).
pub(crate) fn outside_head(x: f64, y: f64) -> f64 {
    const HALF_ROOT_3: f64 = 0.866_025_403_784;
    let a = HEAD.1 - HEAD.2;
    let (x, y) = (x.abs(), (y - HEAD.0).abs());
    // (beyond the slanted side's own part it is folded over onto the upright one: the shape is the same at every side)
    let over = (0.5 * x - HALF_ROOT_3 * y).min(0.0);
    let (x, y) = (x - over, y + 2.0 * HALF_ROOT_3 * over);
    let (x, y) = (x - a, y - y.clamp(-a / (2.0 * HALF_ROOT_3), a / (2.0 * HALF_ROOT_3)));
    long(x, y).copysign(x) - HEAD.2
}

/// How far outside a box with round corners a point is (units; under 0 inside).
pub(crate) fn outside_box(u: f64, v: f64, (u0, v0, u1, v1): (f64, f64, f64, f64), round: f64) -> f64 {
    let (dx, dy) = ((u - (u0 + u1) / 2.0).abs() - (u1 - u0) / 2.0 + round, (v - (v0 + v1) / 2.0).abs() - (v1 - v0) / 2.0 + round);
    long(dx.max(0.0), dy.max(0.0)) + dx.max(dy).min(0.0) - round
}

/// How far outside a mark that is wider at one end than at the other a point is (units; under 0 inside).
fn outside_mark(u: f64, v: f64, ((au, av, ar), (bu, bv, br)): ((f64, f64, f64), (f64, f64, f64))) -> f64 {
    let (du, dv) = (bu - au, bv - av);
    let on = (((u - au) * du + (v - av) * dv) / (du * du + dv * dv)).clamp(0.0, 1.0);
    long(u - au - du * on, v - av - dv * on) - ar - (br - ar) * on
}

/// A point of an Aniimo's picture's outline: where it is, which way is out, and what each of the lines round it looks like
/// there: its colour (times how much it covers), and how much of the picture right inside it it lets through.
struct Edge {
    at: (f64, f64),
    out: (f64, f64),
    looks: [([f32; 3], f32); LOOKS],
}

fn edges() -> &'static [Edge] {
    static EDGES: std::sync::OnceLock<Vec<Edge>> = std::sync::OnceLock::new();
    EDGES.get_or_init(|| {
        let edge = |i: usize| {
            let (sin, cos) = (i as f64 * 5.0).to_radians().sin_cos();
            // (from inside, by as much as it is surely still inside, until it is there)
            let mut r = 100.0;
            for _ in 0..40 {
                r -= outside_head(r * cos, HEAD.0 + r * sin);
            }
            let (x, y) = (r * cos, HEAD.0 + r * sin);
            let (dx, dy) = (outside_head(x + 0.5, y) - outside_head(x - 0.5, y), outside_head(x, y + 0.5) - outside_head(x, y - 0.5));
            let down = ((y - HEAD.0) / 122.0) as f32;
            let (a, b, part) = (UMBRAL[i / 3], UMBRAL[(i / 3 + 1) % 24], (i % 3) as f32 / 3.0);
            let glow = ([0, 1, 2].map(|c| a.0[c] * (1.0 - part) + b.0[c] * part), a.1 * (1.0 - part) + b.1 * part);
            let looks = std::array::from_fn(|n| {
                let ([top, left, right, foot], [own, plain, through]) = LINES_ROUND[n / 2];
                let (mid, end) = (if x > 0.0 { right } else { left }, if down < 0.0 { top } else { foot });
                let lets = if n % 2 == 0 { 1.0 } else { 1.0 - glow.1 };
                ([0, 1, 2].map(|c| ((mid[c] + (end[c] - mid[c]) * down.abs()) * own + LINE.0[c] * plain) * lets + glow.0[c] * (1.0 - lets)), through * lets)
            });
            Edge { at: (x, y), out: (dx / dx.hypot(dy), dy / dx.hypot(dy)), looks }
        };
        // (in an order that is all round it early on)
        (0..72).map(|i| edge(i * 29 % 72)).collect()
    })
}

/// How an Aniimo's picture is found: how much of its outline is there (and of that side of it of which least is), and which
/// of the lines round it fits best (its number in `LINES_ROUND`, and whether an Umbral one's glow lies on it).
#[derive(Clone, Copy, Debug, Default)]
struct Round {
    share: f32,
    least: f32,
    line: usize,
    umbral: bool,
}

/// Whether an Aniimo's picture has its middle here (pixels of this picture, `s` of them to a unit of its own): how much of
/// its outline is there, of what of it lies left of `until`. At each point of it the line round it has to be the known mix
/// of its own colour and of the picture right inside it, and to stand out from that, for one of the lines there are. (At
/// small sizes the line is narrower than a pixel, or lies across two: then what is beside it has a part of that too.)
fn outline(m: &Mat, (cx, cy): (f64, f64), s: f64, until: f64) -> Round {
    let (mut there, mut all) = ([[0u32; 3]; LOOKS], [0u32; 3]);
    let sum = |n: &[u32; 3]| n[0] + n[1] + n[2];
    // (how much of a pixel the line fills at the best, and where it lies across two of them)
    let fills = |wide: f64| [wide.min(1.0) as f32, (wide * 0.55).min(1.0) as f32];
    let (thin, twice) = (fills(LINE.2 * s), fills(LINE.2 * 2.0 * s));
    for e in edges() {
        // (its sides that look up, to the left or right, and down)
        let side = if e.out.1 < -0.3 { 0 } else if e.out.1 > 0.3 { 2 } else { 1 };
        let px = |d: f64| {
            let (x, y) = ((cx + (e.at.0 + e.out.0 * d) * s).floor(), (cy + (e.at.1 + e.out.1 * d) * s).floor());
            (x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64).then(|| rgb(m, x as i32, y as i32))
        };
        if cx + (e.at.0 + e.out.0 * 3.0) * s >= until {
            continue;
        }
        let (Some(inside), Some(deep), Some(a), Some(b), Some(c)) = (px(-8.0), px(-11.0), px(-1.0), px(-2.0), px(-3.0)) else { continue };
        all[side] += 1;
        if [a, b, c].iter().all(|l| far(*l, inside) < 24.0 && far(*l, deep) < 24.0) {
            continue;
        }
        let half = if thin[1] < 0.9 { px(8.0).map(|o| [0.5, 0.25].map(|part| [0, 1, 2].map(|c| inside[c] * part + o[c] * (1.0 - part)))) } else { None };
        for (n, (own, through)) in e.looks.iter().enumerate() {
            // (a boss's is twice as wide)
            let (i, fills) = if *through == 0.0 { (deep, twice) } else { (inside, thin) };
            let line = [0, 1, 2].map(|c| own[c] + inside[c] * through);
            // (the best of three places across it)
            let fits = |rest: [f32; 3], fills: f32, least: f32| {
                let line = [0, 1, 2].map(|c| line[c] * fills + rest[c] * (1.0 - fills));
                let apart = far(rest, line);
                let (l, off) = [a, b, c].into_iter().map(|l| (l, far(l, line))).fold((a, f32::MAX), |x, y| if y.1 < x.1 { y } else { x });
                apart >= least && off <= (0.3 * apart).max(45.0) && far(l, i) >= 24.0 && far(l, rest) >= 24.0
            };
            // (where less of it is seen, only a line that is far from what is beside it can be told)
            let narrow = || {
                half.is_some_and(|h| fills[0] < 1.0 && (fits(h[0], fills[0], 0.0) || fits(h[1], fills[0], 0.0)) || fits(h[0], fills[1], 90.0)) || fits(i, fills[1], 90.0)
            };
            there[n][side] += u32::from(fits(i, fills[0], 0.0) || fills[1] < 0.9 && narrow());
        }
        // (nowhere near one after the first few points: none)
        if sum(&all).is_multiple_of(10) && there.iter().all(|n| sum(n) * 8 < sum(&all)) {
            return Round::default();
        }
    }
    let best = (0..LOOKS).fold(0, |a, b| if sum(&there[b]) > sum(&there[a]) { b } else { a });
    if sum(&all) < 10 {
        return Round::default();
    }
    let least = (0..3).filter(|i| all[*i] > 2).map(|i| there[best][i] as f32 / all[i] as f32).fold(1.0, f32::min);
    Round { share: sum(&there[best]) as f32 / sum(&all) as f32, least, line: best / 2, umbral: best % 2 == 1 }
}

/// Points of the Tumbler's ring, each with one right outside of it (units).
fn ring_points() -> &'static [[(f64, f64); 2]] {
    static POINTS: std::sync::OnceLock<Vec<[(f64, f64); 2]>> = std::sync::OnceLock::new();
    POINTS.get_or_init(|| {
        let point = |turn: f64| {
            let (sin, cos) = turn.to_radians().sin_cos();
            [(RING.2 + RING.3) / 2.0, RING.3 + 7.0].map(|r| (RING.0 + r * cos, RING.1 + r * sin))
        };
        // (it is open at its lower right; in an order that is all round it early on)
        (0..72).map(|i| f64::from(i * 29 % 72) * 5.0).filter(|turn| !(3.0..68.0).contains(turn)).map(point).collect()
    })
}

/// Whether the Tumbler's ring is here: how much of it is, of what of it lies left of `until`, and stands out from what is
/// beside it.
fn ring(m: &Mat, (left, top): (f64, f64), k: f64, until: f64) -> f32 {
    let (mut seen, mut out, mut all) = ([[0f32; 3]; 72], 0, 0);
    let mut violet = 0;
    for [a, b] in ring_points() {
        let px = |(u, v): (f64, f64)| {
            let (x, y) = ((left + u * k).floor(), (top + v * k).floor());
            (x >= 0.0 && y >= 0.0 && x < until && x < m.w as f64 && y < m.h as f64).then(|| rgb(m, x as i32, y as i32))
        };
        let (Some(a), Some(b)) = (px(*a), px(*b)) else { continue };
        all += 1;
        out += u32::from(far(a, b) > 24.0);
        // (its own colour, or what a filter over the game makes of it: the same all the way round)
        if a[2] > 150.0 && a[2] - a[0].max(a[1]) > 40.0 && (a[0] - a[1]).abs() < 25.0 {
            seen[violet] = a;
            violet += 1;
        }
        if all == 8 && violet < 3 {
            return 0.0;
        }
    }
    if all < 4 || out * 2 < all || violet == 0 {
        return 0.0;
    }
    let own = middle(&seen[..violet]);
    seen[..violet].iter().filter(|a| (0..3).all(|c| (a[c] - own[c]).abs() < 26.0)).count() as f32 / all as f32
}

/// The colour in the middle of these: each part of it for itself.
fn middle(of: &[[f32; 3]]) -> [f32; 3] {
    [0, 1, 2].map(|c| {
        let mut v: Vec<f32> = of.iter().map(|a| a[c]).collect();
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    })
}

/// Whether a level is written in this box (pixels: from left, top, to right, foot): all in it is this dark ground, or
/// white, or some of both.
fn level(m: &Mat, (x0, y0, x1, y1): (f64, f64, f64, f64), ground: [f32; 3]) -> bool {
    let (x0, y0, x1, y1) = (x0.round() as i32, y0.round() as i32, x1.round() as i32, y1.round() as i32);
    if x0 < 0 || y0 < 0 || x1 > m.w as i32 || y1 > m.h as i32 || x1 <= x0 || y1 <= y0 {
        return false;
    }
    let (mut on, mut dark, mut white) = (0, 0, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let c = rgb(m, x, y);
            let part = ((c[0] + c[1]) / 2.0 - ground[0]) / (255.0 - ground[0]);
            if part > -0.12 && (c[0] - c[1]).abs() + (c[2] - ground[2] - (255.0 - ground[2]) * part).abs() < 26.0 {
                on += 1;
                dark += i32::from(part < 0.12);
                white += i32::from(part > 0.5);
            }
        }
    }
    let all = (x1 - x0) * (y1 - y0);
    on * 10 >= all * 9 && dark * 100 >= all * 18 && white * 60 >= all
}

/// Whether an Aniimo's level is written under the panel's picture with this number (`left`, `top`: the panel's corner on
/// this picture).
fn leveled(m: &Mat, (left, top): (f64, f64), k: f64, i: usize) -> bool {
    let ((u, v), s) = (head_at(i), HEADS.4);
    let (cu, cv, hu, hv) = (u + HEAD_LEVEL.0 * s, v + HEAD_LEVEL.1 * s, (HEAD_LEVEL.2 - 6.0) * s, (HEAD_LEVEL.3 - 6.0) * s);
    level(m, (left + (cu - hu) * k, top + (cv - hv) * k, left + (cu + hu) * k, top + (cv + hv) * k), LEVEL)
}

/// How much of an outline says by itself that an Aniimo is there in a panel: at small sizes the world has as much at times.
fn alone(k: f64) -> f32 {
    if k < 0.3 { 0.6 } else { THERE }
}

/// Places across to look at, this many units apart (in whole pixels; half a pixel where they are very large), the files'
/// own among them (pixels).
fn across(k: f64, apart: f64) -> impl Iterator<Item = f64> {
    let step = if apart * k < 0.6 { 0.5 } else { (apart * k).floor().max(1.0) };
    ((AROUND.0 * k / step).ceil() as i32..=(AROUND.1 * k / step).floor() as i32).map(move |i| f64::from(i) * step)
}

/// The very place of something that was found near one (pixels): the middle of all places where nearly as much of it is
/// there as at the best; across first, then down, then within a pixel. `None` where there is not enough of it.
fn settle(score: &dyn Fn(f64, f64) -> f32, (x, y): (f64, f64), (reach_x, reach_y): (f64, f64), enough: f32) -> Option<(f64, f64)> {
    let middle = |of: Vec<(f64, f64)>| {
        let all: Vec<_> = of.into_iter().map(|at| (at, score(at.0, at.1))).collect();
        let most = all.iter().map(|a| a.1).fold(0.0, f32::max);
        let good: Vec<_> = all.iter().filter(|a| a.1 >= most - 0.02).map(|a| a.0).collect();
        let n = good.len() as f64;
        (most, (good.iter().map(|g| g.0).sum::<f64>() / n, good.iter().map(|g| g.1).sum::<f64>() / n))
    };
    let steps = |reach: f64| {
        let n = reach.ceil() as i32;
        (-n..=n).map(f64::from)
    };
    let (_, a) = middle(steps(reach_x).map(|d| (x + d, y)).collect());
    let (_, b) = middle(steps(reach_y).map(|d| (a.0, y + d)).collect());
    let (most, c) = middle([-0.7, 0.0, 0.7].iter().flat_map(|dx| [-0.7, 0.0, 0.7].map(|dy| (b.0 + dx, b.1 + dy))).collect());
    (most >= enough).then_some(c)
}

/// Whether what would be a card with its corner here has a light plate, as some of the game's messages do, which have a
/// picture at the same place: over and under a card's words (so far to the right that none of those pictures reaches there)
/// most of it is lighter than a dark plate makes even a white world, and no darker than what is right outside it, as a card
/// that is only coming in would be.
fn on_light(m: &Mat, (left, top): (f64, f64), k: f64) -> bool {
    let px = |u: f64, v: f64| {
        let (x, y) = ((left + u * k).floor(), (top + v * k).floor());
        (x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64).then(|| rgb(m, x as i32, y as i32))
    };
    let light = |i: &i32| {
        let u = 340.0 + 5.5 * f64::from(*i);
        let (inside, outside) = if i % 2 == 0 { (9.0, -8.0) } else { (CARD.2 - 9.0, CARD.2 + 8.0) };
        px(u, inside).zip(px(u, outside)).is_some_and(|(a, b)| (0..3).all(|c| a[c] > 192.0 || a[c] > 145.0 && a[c] > b[c] - 6.0))
    };
    (0..24).filter(light).count() > 16
}

/// Whether a notice is there, or coming, in a picture that has the rows' narrow part in it: the left side of an Aniimo's
/// picture in one of the cards' places, or the left of the Tumbler's ring.
pub fn glimpse(m: &Mat, at: (i32, i32), p: &Place) -> bool {
    if m.c < 3 || m.w == 0 || m.h == 0 {
        return false;
    }
    let (left, top, until) = (p.left - f64::from(at.0), p.top - f64::from(at.1), p.left + 34.0 * p.k - f64::from(at.0));
    across(p.k, 7.0).any(|x| ring(m, (left + x, top), p.k, until) >= 0.75)
        || (0..CARDS).any(|n| {
            let mid = (left + CARD_HEAD.0 * p.k, top + (CARD_HEAD.1 + CARD_NEXT * n as f64) * p.k);
            let there = across(p.k, 2.5).any(|x| {
                let r = outline(m, (mid.0 + x, mid.1), CARD_HEAD.2 * p.k, until);
                // (some of it on every side, or much more of it: a row's bar has one side of it. At small sizes, where the
                // line is mixed with what is beside it, more of what else there is looks like it, and so does more of it for
                // what would be an Umbral one and another special one at once, which is rare)
                let much = if r.umbral && r.line > 0 {
                    0.8
                } else if p.k < 0.3 {
                    0.65
                } else {
                    0.6
                };
                r.share >= much || r.share >= THERE_LEFT && r.least >= 0.18
            });
            there && !on_light(m, (left, top + CARD_NEXT * n as f64 * p.k), p.k)
        })
}

/// Whether an Aniimo's picture is there for sure in such a picture: nearly all of its left side, on every side of it, in one
/// of the cards' places.
pub fn stands(m: &Mat, at: (i32, i32), p: &Place) -> bool {
    let (left, top, until) = (p.left - f64::from(at.0), p.top - f64::from(at.1), p.left + 34.0 * p.k - f64::from(at.0));
    m.c >= 3
        && (0..CARDS).any(|n| {
            let mid = (left + CARD_HEAD.0 * p.k, top + (CARD_HEAD.1 + CARD_NEXT * n as f64) * p.k);
            across(p.k, 2.5).map(|x| outline(m, (mid.0 + x, mid.1), CARD_HEAD.2 * p.k, until)).any(|r| r.share >= 0.85 && r.least >= 0.5)
        })
}

/// All that is needed to read any notice, and the hints under it.
pub fn part(p: &Place) -> Rect {
    p.boxed((-116.0, -46.0, 1000.0, 812.0), 3)
}

/// A notice that is in a picture: its corner on the game's picture, where it ends across and down (units), and the line round
/// its Aniimo's picture (a card's).
#[derive(Clone, Copy, Debug)]
struct Found {
    kind: Kind,
    left: f64,
    top: f64,
    wide: f64,
    high: f64,
    round: Round,
}

impl Found {
    /// Its dark body: the box, and how round its corners are.
    fn body(&self) -> ((f64, f64, f64, f64), f64) {
        if self.kind == Kind::Many { ((0.0, 0.0, self.wide, self.high), PANEL.3) } else { ((CARD.0, 0.0, self.wide, self.high), CARD.2 / 2.0) }
    }
}

fn head_at(i: usize) -> (f64, f64) {
    (HEADS.0 + HEADS.2 * (i % ACROSS) as f64, HEADS.1 + HEADS.3 * (i / ACROSS) as f64)
}

/// The notices in this part of the picture: a panel, or cards (but none in the places that are named as taken).
fn find(m: &Mat, at: (i32, i32), p: &Place, taken: [bool; CARDS]) -> Vec<Found> {
    let (k, corner) = (p.k, (p.left - f64::from(at.0), p.top - f64::from(at.1)));
    let one = |x: f64, y: f64, i: usize| {
        let (u, v) = head_at(i);
        outline(m, (corner.0 + x + u * k, corner.1 + y + v * k), HEADS.4 * k, f64::MAX).share
    };
    let best = |score: &dyn Fn(f64) -> f32, apart: f64| across(k, apart).map(|x| (x, score(x))).fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    if taken == [false; CARDS] {
        let (x, share) = best(&|x| ring(m, (corner.0 + x, corner.1), k, f64::MAX), 7.0);
        // (the ring is wide, so it says only about where; the first two pictures say it to the pixel, and one of them will
        // do. Where they are too small to say it, the ring does, if the first one's level is there)
        let by_heads = |x: f64| settle(&|x, y| (one(x, y, 0) + one(x, y, 1)) / 2.0, (x, 0.0), (9.0 * k, AROUND.2 * k), THERE / 2.0);
        let by_ring = |x: f64| settle(&|x, y| ring(m, (corner.0 + x, corner.1 + y), k, f64::MAX), (x, 0.0), (4.0 * k, AROUND.2 * k), 0.8);
        let leveled = |x: f64, y: f64, i: usize| leveled(m, (corner.0 + x, corner.1 + y), k, i);
        if share >= 0.7
            && let Some((x, y)) = by_heads(x).or_else(|| by_ring(x).filter(|(x, y)| leveled(*x, *y, 0)))
        {
            // (at small sizes that is a pixel off now and then: it is where most of the levels are)
            let around = [0.0, -1.0, 1.0].iter().flat_map(|dy| [0.0, -1.0, 1.0].map(|dx| (x + dx, y + dy)));
            let levels = |(x, y): (f64, f64)| (0..ACROSS * LINES).filter(|i| leveled(x, y, *i)).count();
            let (x, y) = if k < 0.3 { around.map(|at| (levels(at), at)).reduce(|a, b| if b.0 > a.0 { b } else { a }).map_or((x, y), |best| best.1) } else { (x, y) };
            // (a second line of them means that the first is full)
            let line = |from: usize| (from..from + ACROSS).filter(|i| leveled(x, y, *i) || one(x, y, *i) >= alone(k)).count();
            let high = if line(0) > 2 && line(ACROSS) > 0 { PANEL.2 } else { PANEL.1 };
            return vec![Found { kind: Kind::Many, left: p.left + x, top: p.top + y, wide: PANEL.0, high, round: Round::default() }];
        }
    }
    (0..CARDS)
        .filter(|n| !taken[*n])
        .filter_map(|n| {
            let down = CARD_NEXT * n as f64 * k;
            let there = |x: f64, y: f64| outline(m, (corner.0 + x + CARD_HEAD.0 * k, corner.1 + y + down + CARD_HEAD.1 * k), CARD_HEAD.2 * k, f64::MAX);
            let (x, share) = best(&|x| there(x, 0.0).share, 2.5);
            if share < 0.25 {
                return None;
            }
            let (x, y) = settle(&|x, y| there(x, y).share, (x, 0.0), (2.5 * k, AROUND.2 * k), THERE)?;
            // (a round button of the game's map has much of that outline: a card has the dark ground of a level beside it)
            let grounds = |y: f64| {
                let (left, top) = (corner.0 + x + CARD_LEVEL.0 * k, corner.1 + y + down + CARD_LEVEL.1 * k);
                let ground = |i: i32| {
                    let (x, y) = ((left + (35.0 + f64::from(i / 2) * 9.0) * k).floor(), (top + f64::from(i % 2 * 2 - 1) * 23.5 * k).floor());
                    (x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64).then(|| rgb(m, x as i32, y as i32))
                };
                let seen: Vec<[f32; 3]> = (0..18).filter_map(ground).collect();
                let as_dark = |own: [f32; 3]| seen.iter().filter(|c| far(**c, own) < 36.0).count();
                let own = as_dark(LEVEL);
                if own >= 13 || seen.len() < 13 {
                    return own;
                }
                // (a filter over the game makes another dark blue grey of it: then its words have to be there, too)
                let other = middle(&seen);
                let blue = (other[0] - other[1]).abs() < 10.0 && (8.0..40.0).contains(&(other[2] - other[0])) && (30.0..100.0).contains(&other[0]);
                if blue && level(m, (left + 22.0 * k, top - 20.0 * k, left + 125.0 * k, top + 20.0 * k), other) { as_dark(other) } else { own }
            };
            // (which also says where it is, where the outline is a pixel off at small sizes)
            let y = if grounds(y) >= 13 { y } else { [y - 1.0, y + 1.0].into_iter().find(|y| grounds(*y) >= 13)? };
            // (the message of an Aniimo that does better here has all of that, too, but on a light plate)
            if on_light(m, (corner.0 + x, corner.1 + y + down), k) {
                return None;
            }
            // (its round end is where the dark body lets the world through just so much, and not beside it)
            let ends = |end: f64| {
                let one = |i: &i32| {
                    let (sin, cos) = f64::from(*i * 5).to_radians().sin_cos();
                    let px = |r: f64| {
                        let (x, y) = ((corner.0 + x + (end - CARD.2 / 2.0 + r * cos) * k).floor(), (corner.1 + y + down + (CARD.2 / 2.0 + r * sin) * k).floor());
                        (x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64).then(|| rgb(m, x as i32, y as i32))
                    };
                    px(CARD.2 / 2.0 - 5.0).zip(px(CARD.2 / 2.0 + 5.0)).is_some_and(|(a, b)| far(a, [0, 1, 2].map(|c| BODY[c] * CARD_COVERS.0 + b[c] * (1.0 - CARD_COVERS.0))) < 30.0 && far(a, b) > 24.0)
                };
                (-12..=12).filter(one).count()
            };
            let (short, long) = (ends(CARD.1), ends(CARD.1 + CARD_MORE));
            let wide = if long > 8 && long > short { CARD.1 + CARD_MORE } else { CARD.1 };
            Some(Found { kind: Kind::Single, left: p.left + x, top: p.top + down + y, wide, high: CARD.2, round: there(x, y) })
        })
        .collect()
}

/// A notice as one look read it: the part of the picture it is in, how much of each pixel is a word's ink, and how much of
/// it is taken as it is.
struct Read {
    f: Found,
    at: (i32, i32),
    size: (usize, usize),
    seen: Mat,
    ink: Vec<u8>,
    solid: Vec<u8>,
    /// The coloured band over a Flash one's body, where it has one: its colour (times the cover) and cover for each pixel.
    band: Vec<[f32; 4]>,
    sign: Sign,
}

impl Read {
    fn u(&self, x: usize, k: f64) -> f64 {
        (f64::from(self.at.0) + x as f64 + 0.5 - self.f.left) / k
    }

    fn v(&self, y: usize, k: f64) -> f64 {
        (f64::from(self.at.1) + y as f64 + 0.5 - self.f.top) / k
    }

    /// The pixels of a box in units: from which to which across and down.
    fn pixels(&self, (u0, v0, u1, v1): (f64, f64, f64, f64), k: f64) -> (usize, usize, usize, usize) {
        let x = |u: f64| ((self.f.left + u * k).round() as i32 - self.at.0).clamp(0, self.size.0 as i32) as usize;
        let y = |v: f64| ((self.f.top + v * k).round() as i32 - self.at.1).clamp(0, self.size.1 as i32) as usize;
        (x(u0), y(v0), x(u1), y(v1))
    }

    fn colour(&self, u: f64, v: f64, k: f64) -> [f32; 3] {
        let x = ((self.f.left + u * k).floor() as i32 - self.at.0).clamp(0, self.size.0 as i32 - 1);
        let y = ((self.f.top + v * k).floor() as i32 - self.at.1).clamp(0, self.size.1 as i32 - 1);
        rgb(&self.seen, x, y)
    }

    /// Takes a shape as it is in the picture: what lies in this box (units) and inside the shape, but for the outermost
    /// pixel, which has the world in it.
    fn take(&mut self, within: (f64, f64, f64, f64), k: f64, outside: impl Fn(f64, f64) -> f64) {
        let (x0, y0, x1, y1) = self.pixels(within, k);
        for y in y0..y1 {
            let (v, row) = (self.v(y, k), y * self.size.0);
            let mut x = x0;
            while x < x1 {
                let deep = -outside(self.u(x, k), v) * k;
                // (so far from the edge that the next ones are on the same side of it, too)
                let on = (((if deep > 0.0 { deep - 1.0 } else { -deep }) * 0.85) as usize + 1).min(x1 - x);
                if deep > 0.0 {
                    let cover = (deep.min(1.0) * 255.0) as u8;
                    self.solid[row + x..row + x + on].iter_mut().for_each(|s| *s = (*s).max(cover));
                }
                x += on;
            }
        }
    }

    /// Lifts the words in this box (units): how much of each pixel is their white, over the ground around it.
    fn lift(&mut self, within: (f64, f64, f64, f64), k: f64) {
        let (x0, y0, x1, y1) = self.pixels(within, k);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (w, h) = (x1 - x0, y1 - y0);
        let mut seen = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let i = (y0 + y) * self.size.0 + x0 + x;
                let c = &self.seen.data[i * self.seen.c..];
                seen[y * w + x] = c[0].min(c[1]).min(c[2]);
            }
        }
        // the ground: what is left when all that is narrower than a letter's stroke and brighter than around it is gone
        let r = ((9.0 * k).ceil() as usize).max(2);
        let mut ground = seen.clone();
        spread(&mut ground, w, h, r, u8::min, 255);
        spread(&mut ground, w, h, r, u8::max, 0);
        let mut ink = vec![0u8; w * h];
        for y in 0..h {
            let v = self.v(y0 + y, k);
            // (as white as the ring's glow over it lets it be)
            let glowing = if self.f.kind == Kind::Many { ((GLOW.0.0 + glow_reach(v) - self.u(x0, k)) * k).max(0.0) as usize + 1 } else { 0 };
            for x in 0..w {
                let (seen, ground) = (seen[y * w + x], ground[y * w + x].min(200));
                if x >= glowing && seen < ground + 9 {
                    continue;
                }
                let (seen, ground) = (f32::from(seen), f32::from(ground));
                let glow = if x < glowing { glows(self.u(x0 + x, k), v) } else { 0.0 };
                let white = WORDS[0] + (GLOW.1[1] - WORDS[0]) * glow;
                ink[y * w + x] = ((((seen - ground) / (white - ground).max(1.0) - 0.22) / 0.62).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        // (a letter is all ink somewhere near: what is only a little brighter than its ground is the world's, and so is what
        // is beside the body's round corners)
        let (body, round) = self.f.body();
        let mut strong: Vec<u8> = ink.iter().map(|a| if *a > 190 { 255 } else { 0 }).collect();
        spread(&mut strong, w, h, ((4.0 * k).ceil() as usize).max(2), u8::max, 0);
        for y in 0..h {
            for x in 0..w {
                let i = (y0 + y) * self.size.0 + x0 + x;
                let out = self.solid[i] > 0 || ink[y * w + x] == 0 || outside_box(self.u(x0 + x, k), self.v(y0 + y, k), body, round) > -3.0;
                self.ink[i] = if out { 0 } else { ink[y * w + x].min(strong[y * w + x]) };
            }
        }
    }

    /// The words by where they stand (squares of 14 units across and 12 down), were the notice so many pixels further across
    /// and down than it was found.
    fn squares(&self, words: (f64, f64, f64, f64), k: f64, (dx, dy): (f64, f64)) -> Vec<u8> {
        let (across, down) = (((words.2 - words.0) / 14.0).ceil() as usize + 1, ((words.3 - words.1) / 12.0).ceil() as usize + 1);
        let mut sums = vec![0f32; across * down];
        let (x0, y0, x1, y1) = self.pixels(words, k);
        for y in y0..y1 {
            let sy = ((self.v(y, k) - dy / k - words.1) / 12.0).clamp(0.0, down as f64 - 1.0) as usize;
            for x in x0..x1 {
                let a = self.ink[y * self.size.0 + x];
                if a > 0 {
                    sums[sy * across + ((self.u(x, k) - dx / k - words.0) / 14.0).clamp(0.0, across as f64 - 1.0) as usize] += f32::from(a);
                }
            }
        }
        let most = sums.iter().copied().fold(1.0, f32::max);
        sums.iter().map(|s| (s * 255.0 / most) as u8).collect()
    }

    /// Whether a card says what it said at another place: there it lay otherwise on the pixels, and it is found to a pixel.
    fn says(&self, sign: &Sign, k: f64) -> bool {
        let by = |i: i32| [0.0, -1.0, 1.0][i as usize];
        (0..9).any(|i| sign.same(&Sign { words: self.squares(CARD_WORDS, k, (by(i % 3), by(i / 3))), faces: self.sign.faces.clone() }))
    }

    /// Its words by where they stand, and the pictures' colours at nine places each.
    fn signed(&mut self, words: (f64, f64, f64, f64), heads: &[(f64, f64, f64)], k: f64) {
        self.sign.words = self.squares(words, k, (0.0, 0.0));
        for (u, v, s) in heads {
            for i in 0..9 {
                let (du, dv) = ((f64::from(i % 3) - 1.0) * 52.0, (f64::from(i / 3) - 1.0) * 52.0 - 8.0);
                let mut sum = [0f32; 3];
                for j in 0..9 {
                    let c = self.colour(u + (du + (f64::from(j % 3) - 1.0) * 12.0) * s, v + (dv + (f64::from(j / 3) - 1.0) * 12.0) * s, k);
                    (0..3).for_each(|n| sum[n] += c[n] / 9.0);
                }
                self.sign.faces.push(sum.map(|c| c as u8));
            }
        }
    }

    /// Reads the notice that was found there.
    fn of(m: &Mat, at: (i32, i32), f: Found, k: f64) -> Read {
        let (u0, v0, u1, v1) = if f.kind == Kind::Many { (-84.0, -40.0, 978.0, f.high + 18.0) } else { (-14.0, -44.0, f.wide + 20.0, 204.0) };
        let x0 = ((f.left + u0 * k).floor() as i32).max(at.0);
        let y0 = ((f.top + v0 * k).floor() as i32).max(at.1);
        let x1 = ((f.left + u1 * k).ceil() as i32).min(at.0 + m.w as i32).max(x0 + 1);
        let y1 = ((f.top + v1 * k).ceil() as i32).min(at.1 + m.h as i32).max(y0 + 1);
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let mut seen = Mat::new(w, h, m.c);
        for y in 0..h {
            let from = ((y0 - at.1) as usize + y) * m.w + (x0 - at.0) as usize;
            seen.data[y * w * m.c..(y + 1) * w * m.c].copy_from_slice(&m.data[from * m.c..(from + w) * m.c]);
        }
        let mut r = Read { f, at: (x0, y0), size: (w, h), seen, ink: vec![0; w * h], solid: vec![0; w * h], band: vec![], sign: Sign::default() };
        // (an Umbral one's glow stands out a little under it)
        let head = |r: &mut Read, u: f64, v: f64, s: f64, umbral: bool| {
            let more = |y: f64| if umbral && y > v { 3.0 * s } else { 0.0 };
            r.take((u - 116.0 * s, v - 130.0 * s, u + 116.0 * s, v + 126.0 * s), k, |x, y| outside_head((x - u) / s, (y - v) / s) * s - more(y));
        };
        if f.kind == Kind::Many {
            r.take((RING.0 - RING.3, RING.1 - RING.3, RING.0 + RING.3, RING.1 + RING.3), k, |u, v| long(u - RING.0, v - RING.1) - RING.3);
            for mark in SPLASH {
                let ((au, av, _), (bu, bv, _)) = mark;
                r.take((au.min(bu) - 9.0, av.min(bv) - 9.0, au.max(bu) + 9.0, av.max(bv) + 9.0), k, |u, v| outside_mark(u, v, mark));
            }
            r.lift(PANEL_WORDS, k);
            r.specials(k);
            let (c, s) = ((f64::from(x0) - f.left, f64::from(y0) - f.top), HEADS.4);
            let rounds: Vec<Round> = (0..if f.high > PANEL.1 { ACROSS * LINES } else { ACROSS })
                .map(|i| outline(&r.seen, (head_at(i).0 * k - c.0, head_at(i).1 * k - c.1), s * k, f64::MAX))
                .collect();
            let mut heads = vec![];
            // (one after the other, so all up to the last that is there)
            let last = (0..rounds.len()).rev().find(|i| rounds[*i].share >= alone(k) || leveled(&r.seen, (-c.0, -c.1), k, *i));
            for (i, round) in rounds.iter().enumerate().take(last.map_or(0, |last| last + 1)) {
                let (u, v) = head_at(i);
                head(&mut r, u, v, s, round.umbral);
                let (cu, cv, hu, hv) = (u + HEAD_LEVEL.0 * s, v + HEAD_LEVEL.1 * s, HEAD_LEVEL.2 * s, HEAD_LEVEL.3 * s);
                r.take((cu - hu, cv - hv, cu + hu, cv + hv), k, |x, y| outside_box(x, y, (cu - hu, cv - hv, cu + hu, cv + hv), hv));
                // (its badge: told by its golden rim)
                let (bu, bv) = (u + BADGE.0 * s, v + BADGE.1 * s);
                let golden = |i: &i32| {
                    let (sin, cos) = (f64::from(*i) * 22.5).to_radians().sin_cos();
                    far(r.colour(bu + cos * 30.0 * s, bv + sin * 30.0 * s, k), BADGE.3) < 60.0
                };
                if (0..16).filter(golden).count() >= 11 {
                    r.take((bu - 30.0, bv - 30.0, bu + 30.0, bv + 30.0), k, |x, y| long(x - bu, y - bv) - BADGE.2 * s);
                }
                heads.push((u, v, s));
            }
            r.signed(PANEL_WORDS, &heads, k);
        } else {
            head(&mut r, CARD_HEAD.0, CARD_HEAD.1, CARD_HEAD.2, f.round.umbral);
            r.tag(k);
            r.second_line(k);
            r.lift(CARD_NAME, k);
            if FLASH.contains(&f.round.line) {
                r.banded(&BANDS[usize::from(f.round.line > *FLASH.start())], k);
            }
            r.signed(CARD_WORDS, &[CARD_HEAD], k);
        }
        r
    }

    /// Whether the picture is as white as words (this white at least) at this place anywhere between two heights.
    fn white(&self, u: f64, (v0, v1): (f64, f64), least: f32, k: f64) -> bool {
        let (mut v, step) = (v0, (1.0 / k).max(1.0));
        while v <= v1 {
            if self.colour(u, v, k).iter().all(|c| *c > least) {
                return true;
            }
            v += step;
        }
        false
    }

    /// Where a line of words that begins at `from` ends: the last place with white in it (this white at least) before a gap
    /// this wide.
    fn words_end(&self, from: f64, until: f64, gap: f64, high: (f64, f64), least: f32, k: f64) -> Option<f64> {
        let (mut u, mut last) = (from, None);
        while u < until && u < last.unwrap_or(from) + gap {
            if self.white(u, high, least, k) {
                last = Some(u);
            }
            u += (1.0 / k).max(1.0);
        }
        last
    }

    /// The card's level and the signs after it: solid, and as they are in the picture.
    fn second_line(&mut self, k: f64) {
        let (from, mid, half) = CARD_LEVEL;
        // its dark ground goes on as far after its words as it begins before them
        // (small letters are a pixel wide and never all white; of the body beside that ground, any world shows darker)
        let Some(words) = self.words_end(from + 32.0, from + 250.0, 46.0, (mid - 17.0, mid + 17.0), 136.0, k) else { return };
        if words < from + half + 50.0 {
            return;
        }
        let mut end = words + 34.0;
        // (to the pixel where the lines over and under its letters end, if that can be told: up there its round end is this
        // much shorter)
        let short = half - (half * half - 23.5 * 23.5_f64).sqrt();
        let dark = |u: f64| [-23.5, 23.5].iter().all(|v| far(self.colour(u, mid + v, k), LEVEL) < 12.0);
        let mut u = words;
        while u < end + 24.0 && dark(u) {
            u += 1.0 / k;
        }
        // (it ends somewhere within that pixel)
        u = (((u * k + self.f.left).floor() + 0.5) - self.f.left) / k;
        if (u + short - end).abs() < 12.0 {
            end = u + short;
        }
        let all = (from, mid - half, end, mid + half);
        self.take(all, k, |u, v| outside_box(u, v, all, half));
        for n in 0..5 {
            let u = end + CARD_SIGNS.0 + CARD_SIGNS.2 + CARD_SIGNS.1 * f64::from(n);
            if u + CARD_SIGNS.2 > self.f.wide {
                break;
            }
            // (a sign is brighter than the body can be with the brightest world behind it, and the flash that a card comes in
            // with still over it)
            let bright = (0..49).filter(|i| self.colour(u + (f64::from(i % 7) - 3.0) * 7.0, mid + (f64::from(i / 7) - 3.0) * 7.0, k).iter().any(|c| *c > 176.0)).count();
            if bright < 8 {
                break;
            }
            self.take((u - 34.0, mid - 34.0, u + 34.0, mid + 34.0), k, |x, y| long(x - u, y - mid) - CARD_SIGNS.2 - 0.5);
        }
    }

    /// The yellow tag of a card that a companion gave: as long as its words, from its end back.
    fn tag(&mut self, k: f64) {
        let (top, foot, mut end, colour) = CARD_TAG;
        end += self.f.wide - CARD.1;
        let half = (foot - top) / 2.0;
        // (the lines over and under its words are plain)
        let yellow = |u: f64| [top + 9.0, foot - 9.0].iter().all(|v| far(self.colour(u, *v, k), colour) < 60.0);
        let mut from = end - half;
        while from > CARD_NAME.0 && yellow(from) {
            from -= 1.0 / k;
        }
        if end - from > half + 40.0 {
            let short = half - (half * half - (half - 9.0) * (half - 9.0)).sqrt();
            let all = (from - short, top, end, foot);
            self.take(all, k, |u, v| outside_box(u, v, all, half));
        }
    }

    /// The signs in the panel's second line of words, where it has one (its first line stands higher then): each with how many
    /// Aniimo have it written after it.
    fn specials(&mut self, k: f64) {
        let (x0, y0, x1, y1) = self.pixels((200.0, 30.0, 640.0, 56.0), k);
        let inked = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|(x, y)| self.ink[y * self.size.0 + x] > 190).count();
        if inked * 25 < (x1 - x0) * (y1 - y0) {
            return;
        }
        let (mut u, mid, half, words) = PANEL_SIGNS;
        while u + half < PANEL.0 - 20.0 {
            self.take((u - half - 2.0, mid - half - 2.0, u + half + 2.0, mid + half + 2.0), k, |x, y| long(x - u, y - mid) - half - 0.5);
            let Some(end) = self.words_end(u + words, PANEL.0 - 20.0, 16.0, (mid - 14.0, mid + 14.0), 176.0, k) else { break };
            u = end + 55.0;
            // (another only where a number stands after it)
            if self.words_end(u + words, u + words + 24.0, 24.0, (mid - 14.0, mid + 14.0), 176.0, k).is_none() {
                break;
            }
        }
    }

    /// The coloured band over a Flash one's body: the picture itself, without the world that shows through it (as that is
    /// right over the card), smoothed over so far that no pattern of the world is left in it.
    fn banded(&mut self, covers: &[f32; 14], k: f64) {
        let (w, h) = self.size;
        let (x0, y0, x1, y1) = self.pixels((90.0, 0.0, 450.0, CARD.2), k);
        let (bw, bh) = (x1 - x0, y1 - y0);
        if bw < 8 || bh < 8 {
            return;
        }
        // (not from the words, their soft shadow, or anything solid)
        let mut away: Vec<u8> = (0..bw * bh).map(|i| (y0 + i / bw) * w + x0 + i % bw).map(|i| if self.ink[i] > 60 || self.solid[i] > 0 { 255 } else { 0 }).collect();
        spread(&mut away, bw, bh, ((6.0 * k).ceil() as usize).max(2), u8::max, 0);
        let lets: Vec<f32> = (0..bw)
            .map(|x| {
                let n = ((self.u(x0 + x, k) - 35.0) / 30.0).clamp(0.0, 13.0);
                let (i, part) = ((n as usize).min(12), n as f32 - (n as usize).min(12) as f32);
                (1.0 - CARD_COVERS.0) * (1.0 - covers[i] * (1.0 - part) - covers[i + 1] * part)
            })
            .collect();
        // the world over the card, from place to place along it
        let over: Vec<[f32; 3]> = (0..bw)
            .map(|x| {
                let u = self.u(x0 + x, k).max(214.0);
                let mut sum = [0f32; 3];
                for i in 0..36 {
                    let c = self.colour(u + (f64::from(i % 9) - 4.0) * 7.0, -20.0 + f64::from(i / 9) * 4.0, k);
                    (0..3).for_each(|n| sum[n] += c[n] / 36.0);
                }
                sum
            })
            .collect();
        // (sums over all that is above and left of a pixel: any box's sum is four of them)
        let mut sums = vec![[0f64; 4]; (bw + 1) * (bh + 1)];
        for y in 0..bh {
            let mut row = [0f64; 4];
            for x in 0..bw {
                if away[y * bw + x] == 0 && self.v(y0 + y, k) > 4.0 && self.v(y0 + y, k) < CARD.2 - 4.0 {
                    let c = rgb(&self.seen, (x0 + x) as i32, (y0 + y) as i32);
                    (0..3).for_each(|n| row[n] += f64::from(c[n] - over[x][n] * lets[x]));
                    row[3] += 1.0;
                }
                let up = sums[y * (bw + 1) + x + 1];
                sums[(y + 1) * (bw + 1) + x + 1] = [0, 1, 2, 3].map(|n| up[n] + row[n]);
            }
        }
        self.band = vec![[0.0; 4]; w * h];
        // (what is near it, or, in the corners beside the picture and the words, what is there further away)
        let near = [(16.0, 6.0), (40.0, 12.0), (110.0, f64::MAX)].map(|(r, part)| ((r * k).round() as usize, part));
        // (at 4K every other pixel will do)
        let (fine, mut means) = (((2.5 * k) as usize).max(1), vec![None; bw]);
        for y in 0..bh {
            for x in 0..bw {
                let mean = || near.iter().find_map(|(r, part)| {
                    let (l, t, r, b) = (x.saturating_sub(*r), y.saturating_sub(*r), (x + r + 1).min(bw), (y + r + 1).min(bh));
                    let of = |n: usize| sums[b * (bw + 1) + r][n] - sums[t * (bw + 1) + r][n] - sums[b * (bw + 1) + l][n] + sums[t * (bw + 1) + l][n];
                    (of(3) > 0.0 && of(3) * part > ((r - l) * (b - t)) as f64).then(|| [0, 1, 2].map(|n| (of(n) / of(3)).max(0.0) as f32))
                });
                if y % fine == 0 {
                    means[x] = if x % fine == 0 { mean() } else { means[x - 1] };
                }
                if let Some(c) = means[x] {
                    // (over its last part it goes over into the plain body)
                    let (cover, on) = (1.0 - lets[x], ((450.0 - self.u(x0 + x, k)) / 90.0).clamp(0.0, 1.0) as f32);
                    let plain = [BODY[0] * CARD_COVERS.0, BODY[1] * CARD_COVERS.0, BODY[2] * CARD_COVERS.0, CARD_COVERS.0];
                    let own = [c[0].min(255.0 * cover), c[1].min(255.0 * cover), c[2].min(255.0 * cover), cover];
                    self.band[(y0 + y) * w + x0 + x] = [0, 1, 2, 3].map(|n| own[n] * on + plain[n] * (1.0 - on));
                }
            }
        }
    }

    /// Only the ink that another look at the very same place found too.
    fn least(&mut self, other: &Read) {
        if (self.at, self.size) == (other.at, other.size) {
            for (a, b) in self.ink.iter_mut().zip(&other.ink) {
                *a = (*a).min(*b);
            }
        }
    }

    /// Whether another look at it read something else: its words' ink, what is taken as it is, or its colours there.
    fn differs(&self, other: &Read) -> bool {
        let off = (self.at.0 - other.at.0, self.at.1 - other.at.1);
        if off.0.abs() > 1 || off.1.abs() > 1 || (self.f.wide - other.f.wide).abs() > 1.0 {
            return true;
        }
        let ((w, h), (ow, oh)) = (self.size, other.size);
        let (mut ink, mut inked, mut taken, mut solid, mut lit) = (0u32, 0u32, 0u32, 0u32, 0u32);
        // (of a large one every other line will do)
        for y in (0..h).step_by(if w > 600 { 2 } else { 1 }) {
            let oy = y as i32 + off.1;
            if oy < 0 || oy >= oh as i32 {
                continue;
            }
            for x in 0..w {
                let ox = x as i32 + off.0;
                if ox < 0 || ox >= ow as i32 {
                    continue;
                }
                let (i, o) = (y * w + x, oy as usize * ow + ox as usize);
                let (a, b) = (self.ink[i], other.ink[o]);
                inked += u32::from(a > 127 || b > 127);
                ink += u32::from(a.abs_diff(b) > 140);
                let (a, b) = (self.solid[i], other.solid[o]);
                if a > 127 || b > 127 {
                    solid += 1;
                    taken += u32::from(a.abs_diff(b) > 200);
                    // (every third point's colour will do)
                    if (x + y * 2) % 3 == 0 && a == 255 && b == 255 {
                        lit += u32::from(far(rgb(&self.seen, x as i32, y as i32), rgb(&other.seen, ox, oy)) > 30.0);
                    }
                }
            }
        }
        ink * 8 > inked || taken * 50 > solid || lit * 3 * 8 > solid
    }

    /// The notice made again.
    fn made(&self, k: f64, settled: bool) -> Card {
        self.made_by(k, settled, 1)
    }

    /// By so many at once: for the sample, that is to keep up with the mouse. (While the game is played one has to do.)
    fn made_by(&self, k: f64, settled: bool, hands: usize) -> Card {
        let (w, h) = self.size;
        let mut rgba = vec![0u8; w * h * 4];
        let many = self.f.kind == Kind::Many;
        let ((all, round), covers) = (self.f.body(), if many { PANEL_COVERS } else { CARD_COVERS });
        // (the colours are times their cover all along)
        let over = |o: &mut [f32; 4], c: [f32; 3], a: f32| {
            (0..3).for_each(|n| o[n] = o[n] * (1.0 - a) + c[n] * a);
            o[3] = o[3] * (1.0 - a) + a;
        };
        let bytes = |o: [f32; 4]| [byte(o[0]), byte(o[1]), byte(o[2]), byte(o[3] * 255.0)];
        // the panel's violet strip, from place to place along it: how much it covers, and its colour
        let strip: Vec<([f32; 3], f32)> = (0..if many { w } else { 0 })
            .map(|x| {
                let u = self.u(x, k);
                let (n, on) = ((u / 80.0).clamp(0.0, 11.99), (u / 240.0).clamp(0.0, 1.0) as f32);
                let a = STRIP_COVERS[n as usize] * (1.0 - n.fract() as f32) + STRIP_COVERS[n as usize + 1] * n.fract() as f32;
                ([0, 1, 2].map(|c| STRIP[0][c] * (1.0 - on) + STRIP[1][c] * on), a)
            })
            .collect();
        // the body, this far outside its edge
        let ground = |d: f64, x: usize, v: f64, i: usize| {
            let mut o = [0f32; 4];
            let cover = (0.5 - d * k).clamp(0.0, 1.0) as f32;
            if cover > 0.0 {
                let edge = ((d + 2.5) * k + 0.5).clamp(0.0, 1.0) as f32;
                match self.band.get(i) {
                    Some(b) if b[3] > 0.0 => over(&mut o, [0, 1, 2].map(|n| b[n] / b[3]), b[3] * cover),
                    _ => over(&mut o, BODY, (covers.0 + (covers.1 - covers.0) * edge) * cover),
                }
                if let Some((c, a)) = strip.get(x) {
                    over(&mut o, *c, a * cover * ((STRIP_HIGH - v) * k + 0.5).clamp(0.0, 1.0) as f32);
                }
            }
            o
        };
        // (well inside it, a row is as any other: in the strip, or under it)
        let inner = [0.0, 2.0 * STRIP_HIGH].map(|v| (0..w).flat_map(|x| bytes(ground(-99.0, x, v, usize::MAX))).collect::<Vec<u8>>());
        let (deep, begin) = (3.0 + 1.0 / k, self.u(0, k));
        let lines = |first: usize, out: &mut [u8]| for (y, line) in (first..).zip(out.chunks_exact_mut(w * 4)) {
            let v = self.v(y, k);
            let row = &inner[usize::from(v > STRIP_HIGH)];
            let up = ((v - (all.1 + all.3) / 2.0).abs() - (all.3 - all.1) / 2.0 + round).max(0.0);
            let (mut from, mut to) = (0, 0);
            if self.band.is_empty() && up < round - deep && (v - STRIP_HIGH).abs() > 1.0 + 1.0 / k {
                let short = round - ((round - deep).powi(2) - up * up).sqrt();
                (from, to) = (((all.0 + short - begin) * k).ceil().max(0.0) as usize, ((all.2 - short - begin) * k).floor().max(0.0) as usize);
            }
            // (and right of the ring's glow)
            let reach = if many { glow_reach(v) } else { 0.0 };
            if reach > 0.0 {
                from = from.max(((GLOW.0.0 + reach - begin) * k).ceil().max(0.0) as usize);
            }
            to = to.max(from);
            let (all_solid, all_ink) = (&self.solid[y * w..][..w], &self.ink[y * w..][..w]);
            line[from * 4..to * 4].copy_from_slice(&row[from * 4..to * 4]);
            let mut next = 0;
            while next < w {
                let x = next;
                next += 1;
                if x >= from && x < to {
                    if x + 8 <= to && all_solid[x..x + 8] == [0; 8] && all_ink[x..x + 8] == [0; 8] {
                        next = x + 8;
                        continue;
                    }
                    if all_solid[x] == 0 && all_ink[x] == 0 {
                        continue;
                    }
                }
                let i = y * w + x;
                let (solid, ink) = (all_solid[x], all_ink[x]);
                if solid == 255 {
                    let c = &self.seen.data[i * self.seen.c..][..3];
                    line[x * 4..][..4].copy_from_slice(&[c[2], c[1], c[0], 255]);
                    continue;
                }
                let u = begin + x as f64 / k;
                let (glow, outside) = (if reach > 0.0 { glows(u, v) } else { 0.0 }, outside_box(u, v, all, round));
                if solid == 0 && ink == 0 && glow == 0.0 && outside * k >= 0.5 {
                    continue;
                }
                let mut o = ground(outside, x, v, i);
                if ink > 0 {
                    over(&mut o, WORDS, f32::from(ink) / 255.0);
                }
                if glow > 0.0 {
                    over(&mut o, GLOW.1, glow);
                }
                if solid > 0 {
                    over(&mut o, rgb(&self.seen, x as i32, y as i32), f32::from(solid) / 255.0);
                }
                line[x * 4..][..4].copy_from_slice(&bytes(o));
            }
        };
        let part = h.div_ceil(hands.max(1)).max(1);
        if part >= h {
            lines(0, &mut rgba);
        } else {
            std::thread::scope(|s| rgba.chunks_mut(part * w * 4).enumerate().for_each(|(n, out)| {
                let lines = &lines;
                s.spawn(move || lines(n * part, out));
            }));
        }
        Card { kind: self.f.kind, at: self.at, size: self.size, rgba: Rc::new(rgba), hints: None, left: self.f.left, top: self.f.top, strong: 1.0, settled, sign: self.sign.clone(), id: 0 }
    }
}

/// Places in a notice that say whether it still stands as it stood: pixels that were all ink or taken as they were. The
/// words (with a card's level and signs) say most; the pictures may have something moving in them.
struct Probe {
    points: Vec<(i32, i32, [f32; 3], bool)>,
}

impl Probe {
    fn of(r: &Read, k: f64) -> Probe {
        // (every third pixel each way is enough to choose from)
        let (mut words, mut faces) = (vec![], vec![]);
        for y in (0..r.size.1).step_by(3) {
            for x in (0..r.size.0).step_by(3) {
                let i = y * r.size.0 + x;
                if r.ink[i] == 255 || r.solid[i] == 255 && r.f.kind == Kind::Single && r.u(x, k) > CARD_NAME.0 {
                    words.push((x, y));
                } else if r.solid[i] == 255 {
                    faces.push((x, y));
                }
            }
        }
        let some = |of: &[(usize, usize)], words: bool| {
            let one = |(x, y): &(usize, usize)| (r.at.0 + *x as i32, r.at.1 + *y as i32, rgb(&r.seen, *x as i32, *y as i32), words);
            of.iter().step_by((of.len() / 160).max(1)).map(one).collect::<Vec<_>>()
        };
        let mut points = some(&words, true);
        points.extend(some(&faces, false));
        Probe { points }
    }

    /// Of these of its points, how many of its faces and of its words are in the picture, and how many of each are there
    /// so many pixels lower than they were; one that moves may stand a part of a pixel off: a row more to either side then.
    fn there<'a>(points: impl Iterator<Item = &'a (i32, i32, [f32; 3], bool)>, m: &Mat, at: (i32, i32), down: i32) -> [[u32; 2]; 2] {
        let mut n = [[0u32; 2]; 2];
        for (x, y, c, words) in points {
            let (x, y) = (x - at.0, y + down - at.1);
            if x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32 {
                n[usize::from(*words)][0] += 1;
                let off = |y: i32| far(rgb(m, x, y.clamp(0, m.h as i32 - 1)), *c) < 60.0;
                n[usize::from(*words)][1] += u32::from(off(y) || down != 0 && (off(y + 1) || off(y - 1)));
            }
        }
        n
    }

    /// Whether it stands so many pixels lower than it did, as a few of its points say.
    fn may(&self, m: &Mat, at: (i32, i32), down: i32) -> bool {
        let n = Probe::there(self.points.iter().step_by(9), m, at, down);
        (n[0][1] + n[1][1]) * 2 > n[0][0] + n[1][0]
    }

    /// Whether it stands so many pixels lower than it did.
    fn holds(&self, m: &Mat, at: (i32, i32), down: i32) -> bool {
        let n = Probe::there(self.points.iter(), m, at, down);
        n[1][0] > 30 && n[1][1] * 5 >= n[1][0] * 4 && n[0][1] * 2 >= n[0][0]
    }

    /// Where the most of it is just as it was, of there and a little higher: large letters' strokes are so thick that it
    /// holds some pixels before that.
    fn best(&self, m: &Mat, at: (i32, i32), down: i32, k: f64) -> i32 {
        let is = |x: i32, y: i32, c: [f32; 3]| x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32 && far(rgb(m, x, y), c) < 60.0;
        let good = |down: i32| self.points.iter().filter(|(x, y, c, _)| is(x - at.0, y + down - at.1, *c)).count();
        (down - (12.0 * k).ceil() as i32..=down).max_by_key(|down| good(*down)).unwrap_or(down)
    }
}

/// When a notice that two looks read the same is read again, counted from then: some of it comes in after the rest, and
/// its words are the last to stand still (the last two of these looks find them at rest, whenever the first two agreed).
const AGAIN: [Duration; 4] = [Duration::from_millis(120), Duration::from_millis(350), Duration::from_millis(800), Duration::from_millis(1050)];
/// How long after it was first seen a notice may still say something else than it did: what differs later is one that
/// goes, or something that shines on it.
const COMES: Duration = Duration::from_millis(2000);
/// So many looks at most until what was read is taken as it is.
const READS: u32 = 9;

/// A notice that is there: what the last look read of it, and what is shown of it from the second look on.
struct Kept {
    id: u32,
    f: Found,
    read: Option<Read>,
    sign: Sign,
    card: Option<Rc<Card>>,
    probe: Option<Probe>,
    missed: u32,
    /// It moved up at the last look: it may go on.
    moving: bool,
    /// When it was first seen, how many looks have read it since; when two of them agreed, and how many have since.
    first: Instant,
    reads: u32,
    agreed: Instant,
    again: usize,
    /// How much ink the words have that are shown.
    ink: u64,
}

impl Kept {
    fn new(id: u32, read: Read, now: Instant) -> Kept {
        Kept { id, f: read.f, sign: read.sign.clone(), read: Some(read), card: None, probe: None, missed: 0, moving: false, first: now, reads: 1, agreed: now, again: 0, ink: 0 }
    }

    fn settled(&self) -> bool {
        self.card.as_ref().is_some_and(|c| c.settled)
    }

    /// Whether it is time to read it again.
    fn due(&self, now: Instant) -> bool {
        self.settled() && AGAIN.get(self.again).is_some_and(|after| now.duration_since(self.agreed) >= *after)
    }

    /// Another look read this of it.
    fn reads(&mut self, mut read: Read, k: f64, now: Instant) {
        self.reads += 1;
        if self.read.is_none() {
            // (the first one since it moved up: what is shown stays until a second one says the same)
            self.read = Some(read);
            return;
        }
        let agree = self.read.as_ref().is_some_and(|last| !read.differs(last));
        let was = self.settled();
        if was && !agree {
            if now.duration_since(self.first) > COMES {
                return;
            }
            // (some of it moved on since: a few looks more)
            self.reads = self.reads.min(READS - 4);
        }
        let same = agree || self.reads >= READS;
        if was != same {
            (self.agreed, self.again) = (now, 0);
        }
        // (words that still slid when two looks agreed on them, as a title and a name do a little at a time, are as many as
        // before, but stand somewhere else)
        let slid = was && self.probe.as_ref().is_some_and(|probe| {
            let [_, [all, good]] = Probe::there(probe.points.iter(), &read.seen, read.at, 0);
            good * 20 < all * 19
        });
        // (only the ink that both looks found, where they agreed)
        let all = read.ink.clone();
        if agree && !slid && let Some(last) = &self.read {
            read.least(last);
        }
        let ink = read.ink.iter().map(|a| u64::from(*a)).sum::<u64>();
        if !(was && same && !slid && self.sign.same(&read.sign) && ink.abs_diff(self.ink) * 100 <= self.ink) {
            let hints = self.card.as_ref().and_then(|c| c.hints.clone());
            self.card = Some(Rc::new(Card { hints, id: self.id, ..read.made(k, same) }));
            self.probe = same.then(|| Probe::of(&read, k));
            (self.f, self.sign, self.ink) = (read.f, read.sign.clone(), ink);
        }
        read.ink = all;
        self.read = Some(read);
    }

    /// It stands so many pixels lower than it did (cards move up when one over them goes).
    fn moves(&mut self, down: i32, p: &Place, now: Instant) {
        let (was, next) = (self.f.top, CARD_NEXT * p.k);
        self.moving = true;
        self.f.top += f64::from(down);
        // (in its new place: to a part of a pixel, as it stood in the old one)
        let off = was - p.top - ((was - p.top) / next).round() * next;
        let place = p.top + ((self.f.top - p.top) / next).round() * next + off;
        if (place - self.f.top).abs() < 1.6 {
            self.f.top = place;
        }
        if let Some(card) = &mut self.card {
            let hints = card.hints.as_ref().map(|h| {
                let mut h = (**h).clone();
                h.at.1 += down;
                Rc::new(h)
            });
            *card = Rc::new(Card { at: (card.at.0, card.at.1 + down), top: self.f.top, hints, ..(**card).clone() });
        }
        if let Some(probe) = &mut self.probe {
            probe.points.iter_mut().for_each(|q| q.1 += down);
        }
        // (what was read of it was read in the old place, and some of that maybe too early: it is read anew in this one)
        (self.read, self.reads, self.agreed, self.again, self.ink) = (None, 0, now, 0, 0);
    }

    /// It has moved up, and a look read this of it there: all of it is as that has it, until the next one.
    fn moved(&mut self, read: Read, k: f64, p: &Place, now: Instant) {
        self.moves((read.f.top - self.f.top).round() as i32, p, now);
        let hints = self.card.as_ref().and_then(|c| c.hints.clone());
        self.card = Some(Rc::new(Card { hints, id: self.id, ..read.made(k, false) }));
        (self.f, self.sign, self.probe, self.reads, self.read) = (read.f, read.sign.clone(), None, 1, Some(read));
    }
}

/// The notices that are there, from look to look.
#[derive(Default)]
pub struct Cards {
    kept: Vec<Kept>,
    /// The row of hints under them, its reader, and what the last look read instead where that was another one.
    hints: Option<Rc<Hints>>,
    row: hints::Row,
    other: Option<Rc<Hints>>,
    /// How many looks could not read it.
    unread: u32,
    /// Since when it is away from a notice that still stands: another one is coming under that.
    coming: Option<Instant>,
    /// How many notices there were.
    ids: u32,
    /// One of them is to be read again, though the picture stands still.
    due: bool,
}

impl Cards {
    /// The notices in this part of the picture, to be shown: each from the second look on that read the same.
    pub fn look(&mut self, m: &Mat, at: (i32, i32), p: &Place, now: Instant, unbroken: bool) -> Vec<Rc<Card>> {
        if m.c < 3 || m.w == 0 || m.h == 0 {
            return vec![];
        }
        let k = p.k;
        self.due = false;
        if !unbroken {
            self.kept.retain(|k| k.card.is_some());
        }
        let before = std::mem::take(&mut self.kept);
        let place = |f: &Found| (((f.top - p.top) / (CARD_NEXT * k)).round().max(0.0) as usize).min(CARDS - 1);
        // (how much of a card's Aniimo's picture's outline is there, for a card that has its corner here)
        let head = |x: f64, y: f64| outline(m, (x - f64::from(at.0) + CARD_HEAD.0 * k, y - f64::from(at.1) + CARD_HEAD.1 * k), CARD_HEAD.2 * k, f64::MAX).share;
        // those that stand as they stood, or moved up because one over them went: only a few points of them are looked at
        let stands = |b: &Kept| b.settled() && b.probe.as_ref().is_some_and(|q| q.holds(m, at, 0));
        let stand: Vec<bool> = before.iter().map(stands).collect();
        // (none moves to where another one stands: the same Aniimo caught twice looks the same)
        let mut tops: Vec<f64> = before.iter().zip(&stand).filter(|(_, stands)| **stands).map(|(b, _)| b.f.top).collect();
        let mut taken = [false; CARDS];
        let mut left = vec![];
        for (mut b, stands) in before.into_iter().zip(stand) {
            let up = if b.settled() && b.f.kind == Kind::Single { (b.f.top - p.top + 3.0).floor() as i32 } else { 0 };
            let free = |down: &i32| tops.iter().all(|top| (b.f.top + f64::from(*down) - top).abs() > 200.0 * k);
            // (by a pixel only it does not move: it is read anew then, where it is)
            let moved = |probe: &Probe| (2..=up).map(|up| -up).filter(free).filter(|down| probe.may(m, at, *down)).find(|down| probe.holds(m, at, *down));
            let Some(down) = (if stands { Some(0) } else { b.probe.as_ref().and_then(moved) }) else {
                left.push(b);
                continue;
            };
            let down = b.probe.as_ref().filter(|_| b.moving || down != 0).map_or(down, |q| q.best(m, at, down, k));
            b.missed = 0;
            if std::mem::take(&mut b.moving)
                && down == 0
                && let Some((left, top)) = settle(&head, (b.f.left, b.f.top), (1.0, 1.0), THERE)
            {
                // (it has come to stand: to a part of a pixel it lies otherwise there, and the hints are read from its corner)
                (b.f.left, b.f.top) = (left, top);
            }
            if down != 0 {
                b.moves(down, p, now);
                self.follow(&b);
            } else if b.due(now) {
                b.again += 1;
                b.reads(Read::of(m, at, b.f, k), k, now);
            }
            if !stands {
                tops.push(b.f.top);
            }
            if b.f.kind == Kind::Many {
                taken = [true; CARDS];
            } else {
                taken[place(&b.f)] = true;
            }
            self.kept.push(b);
        }
        let mut before = left;
        let mut found = find(m, at, p, taken);
        // (one that still came in when it had to move up: on its way there, nearest first)
        for b in before.iter().filter(|b| b.f.kind == Kind::Single && !b.settled() && place(&b.f) > 0) {
            let near = |top: f64| found.iter().chain(self.kept.iter().map(|k| &k.f)).any(|f| (f.top - top).abs() < 200.0 * k);
            let steps = (CARD_NEXT / 3.5) as i32;
            let on = (1..steps).map(|i| b.f.top - f64::from(i) * 3.5 * k).filter(|top| !near(*top)).find_map(|top| find(m, at, &Place { top, ..*p }, [false, true, true]).into_iter().find(|f| f.kind == Kind::Single));
            found.extend(on);
        }
        for f in found {
            let here = |b: &Kept| b.f.kind == f.kind && (b.f.top - f.top).abs() < 40.0 * k;
            let lower = |b: &Kept| f.kind == Kind::Single && b.f.kind == f.kind && (0.0..CARD_NEXT * k + 4.0).contains(&(b.f.top - f.top));
            // (within a pixel of where it was: there)
            let still = before.iter().find(|b| here(b)).filter(|b| (b.f.left - f.left).abs() < 0.8 && (b.f.top - f.top).abs() < 0.8 && b.f.high == f.high);
            // (before a world as dark as the body a longer card's end is not seen: it stays as long as it was, once two looks
            // agreed on that)
            let read = Read::of(m, at, still.map_or(f, |b| Found { round: f.round, wide: if b.settled() { b.f.wide.max(f.wide) } else { f.wide }, ..b.f }), k);
            // (which one it is: one that said the same, there or lower. What one that still comes in says is another thing
            // at each look; and where another one stood a look ago, it is that one that goes)
            let moved = still.is_none() && f.kind == Kind::Single;
            let same = |b: &Kept| b.sign.same(&read.sign) || moved && b.f.kind == f.kind && read.says(&b.sign, k);
            let comes = |b: &Kept| b.card.is_some() && !b.settled() && now.duration_since(b.first) < COMES;
            let of = |is: &dyn Fn(&Kept) -> bool| before.iter().position(is);
            let was = of(&|b| here(b) && same(b)).or_else(|| of(&|b| lower(b) && same(b))).or_else(|| of(&|b| here(b) && comes(b))).or_else(|| of(&|b| lower(b) && comes(b) && !before.iter().any(here)));
            let Some(mut b) = was.map(|i| before.swap_remove(i)) else {
                self.ids += 1;
                self.kept.push(Kept::new(self.ids, read, now));
                continue;
            };
            b.missed = 0;
            if b.f.top - read.f.top > 1.6 {
                b.moved(read, k, p, now);
                self.follow(&b);
            } else {
                b.reads(read, k, now);
            }
            self.kept.push(b);
        }
        // (one that this look did not find: it is remembered for one more)
        for mut b in before {
            b.missed += 1;
            if b.missed < 2 && (b.card.is_some() || b.f.kind == Kind::Single && place(&b.f) > 0) {
                self.kept.push(b);
            }
        }
        // (always from the top down: the loop rests only while each look gives the same ones in the same order)
        self.kept.sort_by(|a, b| a.f.top.total_cmp(&b.f.top));
        self.read_hints(m, at, p, now);
        #[cfg(test)]
        if std::env::var_os("CARDS_WHY").is_some() {
            let of = |b: &Kept| format!("{:?} {:.1} {:.1} {}{} reads {} again {} missed {}", b.f.kind, (b.f.left - p.left) / k, (b.f.top - p.top) / k, if b.card.is_some() { "shown" } else { "read once" }, if b.settled() { ", settled" } else { "" }, b.reads, b.again, b.missed);
            println!("      look {:?} taken {taken:?}: {:?}; hints {:?}", now, self.kept.iter().map(of).collect::<Vec<_>>(), self.hints.as_ref().map(|h| (h.at, h.ring, h.count, self.unread)));
        }
        self.kept.iter().filter(|b| b.missed == 0).filter_map(|b| b.card.clone()).collect()
    }

    /// This one has moved, and the hints with it, if they are under it.
    fn follow(&mut self, b: &Kept) {
        if self.hints.is_some()
            && let Some(hints) = b.card.as_ref().and_then(|c| c.hints.clone())
        {
            self.hints = Some(hints);
        }
    }

    /// The hints are looked at at every look: they are others as soon as the player takes another device, and a ring fills
    /// round a button that is held. The game has one row for all notices, under the lowest.
    fn read_hints(&mut self, m: &Mat, at: (i32, i32), p: &Place, now: Instant) {
        if self.kept.is_empty() {
            self.coming = None;
            (self.hints, self.other, self.unread, self.row) = (None, None, 0, hints::Row::default());
        }
        let there = |i: &usize| self.kept[*i].missed == 0 && self.kept[*i].card.is_some();
        let Some(low) = (0..self.kept.len()).filter(there).max_by(|a, b| self.kept[*a].f.top.total_cmp(&self.kept[*b].f.top)) else { return };
        let f = self.kept[low].f;
        let read = self.row.look(m, at, p, (f.left, f.top), (-116.0, f.high - 23.0, f.wide - 15.0, f.high + 113.0));
        self.hear(read);
        // (it leaves a notice as soon as another one comes under that)
        let middle = f.top + (f.high + 45.0) * p.k;
        let under = |h: &Hints| (f64::from(h.at.1) + h.size.1 as f64 / 2.0 - middle).abs() < 40.0 * p.k;
        if self.hints.as_ref().is_some_and(|h| !under(h) || self.unread > 0 && !h.stays(m, at)) {
            (self.hints, self.coming) = (None, Some(now));
        } else if self.hints.is_some() || self.coming.is_some_and(|t| now.duration_since(t) > COMES) {
            self.coming = None;
        }
        for (i, b) in self.kept.iter_mut().enumerate().filter(|(_, b)| b.missed == 0) {
            let hints = self.hints.clone().filter(|_| i == low);
            if let Some(card) = &mut b.card
                && card.hints.as_ref().map(Rc::as_ptr) != hints.as_ref().map(Rc::as_ptr)
            {
                *card = Rc::new(Card { hints, ..(**card).clone() });
            }
        }
    }

    /// What a look read of the hints: what says the same is taken at once, as it is now, and so is what says more; what says
    /// something else from the second look on. What could not be read stays as it was.
    fn hear(&mut self, read: Option<Rc<Hints>>) {
        let Some(read) = read else {
            self.unread += 1;
            if self.unread == 3 {
                // (nor is what was read once going to be read again)
                self.other = None;
            }
            // (whether the button is still held is not known then)
            if self.unread == 3
                && let Some(has) = self.hints.as_ref().filter(|h| h.ring.is_some_and(|r| r > 0.0))
            {
                let mut empty = (**has).clone();
                empty.ring = Some(0.0);
                self.hints = Some(Rc::new(empty));
            }
            return;
        };
        self.unread = 0;
        let (anew, other) = match &self.hints {
            None => (true, false),
            // (drawn anew only where it looks another way: a row that stands is read anew at every look, and is the same)
            Some(has) if has.same(&read) => (has.at != read.at || has.ring != read.ring || has.rgba != read.rgba, false),
            // (only a part of it could be read: its ring is as it is now)
            Some(has) if read.within(has) => {
                if read.ring.is_some() && read.ring != has.ring {
                    self.hints = Some(Rc::new(has.ringed(&read)));
                }
                self.other = None;
                return;
            }
            Some(has) => {
                let anew = read.count > has.count && has.within(&read) || self.other.as_ref().is_some_and(|o| o.same(&read));
                (anew, !anew)
            }
        };
        if anew {
            self.hints = Some(read);
            self.other = None;
        } else {
            self.other = other.then_some(read);
        }
    }

    /// Whether looks have to come fast: a button under them has the ring of one that is held (it fills in 0.3 seconds),
    /// something of them is read for the first time, or another one is coming.
    pub fn ring(&self) -> bool {
        self.waits() || self.coming.is_some() || self.hints.as_ref().is_some_and(|h| h.ring.is_some())
    }

    /// The picture stood still since the last look.
    pub fn same(&mut self, now: Instant) {
        self.due = self.kept.iter().any(|b| b.due(now));
    }

    /// Whether a look at the very same picture would say more: a notice was read once only, or its hints; or it was last
    /// read in an earlier picture, when some of it may still have been coming in.
    pub fn waits(&self) -> bool {
        self.due || self.other.is_some() || self.kept.iter().any(|k| !k.settled())
    }

    pub fn clear(&mut self) {
        *self = Cards { row: std::mem::take(&mut self.row), ids: self.ids, ..Cards::default() };
    }
}

/// How long a notice that one look did not find is still shown.
const MISSED: Duration = Duration::from_millis(120);
/// How long the ring round a button that is held takes to fill (seconds).
const FILLS: f64 = 0.30;

struct Showing {
    card: Rc<Card>,
    /// Its number, for stage.rs.
    id: u32,
    /// How strongly it shows, and how far from its place.
    strong: f32,
    off: (f64, f64),
    /// How strongly its hints show, of that, and how far their ring has filled.
    hints: f32,
    ring: f64,
    missed: Option<Instant>,
    gone: bool,
    /// How far the others have made room for it at the picture's edge (0 to 1): with it, as it comes and goes.
    there: f64,
    /// It and its hints at the size they are wanted at.
    sized: (Sized<Vec<u8>>, Sized<Hints>),
}

impl Showing {
    /// What of it has to be on the screen, from the corner of the rows' list on, so many times as large.
    fn box_of(&self, p: &Place, by: f64) -> Bounds {
        let out = if self.card.kind == Kind::Many { BREAKS_OUT.0 } else { BREAKS_OUT.1 };
        let (left, _, wide, high) = self.card.box_of(p.k);
        let (left, top) = (f64::from(left) - p.left, self.card.top + self.off.1 - p.top);
        let (right, foot) = (left + f64::from(wide), top + f64::from(high) + HINTS_FOOT * p.k);
        ((left - out.0 * p.k) * by, (top - out.1 * p.k) * by, right * by, foot * by)
    }
}

/// The notices on the screen: they come, move and go evenly between looks.
#[derive(Default)]
pub struct Shown {
    all: Vec<Showing>,
    changed: bool,
    /// Those that have gone and whose room the others are still taking.
    left: Leaving,
    /// The scale of the game's list.
    k: f64,
}

impl Shown {
    /// What a look found.
    pub fn found(&mut self, cards: &[Rc<Card>], p: &Place, now: Instant) {
        self.k = p.k;
        // (those that come first of all come up where they stand)
        let (mut taken, first) = (vec![false; self.all.len()], self.all.is_empty());
        for card in cards {
            let pair = {
                let free = |i: &usize| *i < taken.len() && !taken[*i] && self.all[*i].card.kind == card.kind;
                let near = |i: &usize| (self.all[*i].card.top - card.top).abs();
                // (one that was out of sight for a moment: where it was, or higher up)
                let again = |i: &usize| !self.all[*i].gone || self.all[*i].card.top > card.top + 40.0 * p.k;
                (0..taken.len())
                    .filter(free)
                    .find(|i| Rc::ptr_eq(&self.all[*i].card, card) || card.id > 0 && self.all[*i].card.id == card.id)
                    .or_else(|| (0..taken.len()).filter(free).filter(again).filter(|i| self.all[*i].card.sign.same(&card.sign)).min_by(|a, b| near(a).total_cmp(&near(b))))
                    .or_else(|| (0..taken.len()).filter(free).find(|i| near(i) < 40.0 * p.k))
            };
            let Some(i) = pair else {
                let ring = card.hints.as_ref().and_then(|h| h.ring).unwrap_or(0.0);
                self.all.push(Showing { card: card.clone(), id: another(), strong: 0.0, off: (0.0, 0.0), hints: 1.0, ring, missed: None, gone: false, there: if first { 1.0 } else { 0.0 }, sized: Default::default() });
                self.changed = true;
                continue;
            };
            taken[i] = true;
            let s = &mut self.all[i];
            self.changed |= s.gone;
            (s.missed, s.gone) = (None, false);
            if !Rc::ptr_eq(&s.card, card) {
                // (it goes on from where it is drawn)
                s.off = (s.off.0 + s.card.left - card.left, s.off.1 + s.card.top - card.top);
                // (hints that change do so at once, as the game's; ones that come later come up. The ring goes on by itself
                // between looks: one that is a little behind it does not set it back)
                if s.card.hints.is_none() {
                    s.hints = 0.0;
                }
                let ring = card.hints.as_ref().and_then(|h| h.ring).unwrap_or(0.0);
                if ring == 0.0 || !(0.0..0.2).contains(&(s.ring - ring)) {
                    s.ring = ring;
                }
                // (another one, where that one was)
                if !(card.id > 0 && s.card.id == card.id || s.card.sign.same(&card.sign)) {
                    s.id = another();
                }
                s.card = card.clone();
                self.changed = true;
            }
        }
        for s in self.all.iter_mut().zip(&taken).filter(|(s, taken)| !**taken && !s.gone).map(|(s, _)| s) {
            let first = *s.missed.get_or_insert(now);
            if first != now {
                s.gone = true;
                self.changed = true;
            }
        }
    }

    /// A look that said nothing new.
    pub fn still(&mut self, now: Instant) {
        for s in &mut self.all {
            if !s.gone && s.missed.is_some_and(|first| now.duration_since(first) > MISSED) {
                s.gone = true;
                self.changed = true;
            }
        }
    }

    /// Every one is to go.
    pub fn go(&mut self) {
        for s in &mut self.all {
            self.changed |= !s.gone;
            s.gone = true;
        }
    }

    /// A step on, `dt` seconds after the last, with a look every `pace` seconds: whether anything on the screen changed.
    pub fn step(&mut self, dt: f64, pace: f64) -> bool {
        let a = 1.0 - (-dt / pace.clamp(0.03, 0.09)).exp();
        let mut changed = std::mem::take(&mut self.changed);
        for s in &mut self.all {
            let (was, to) = ((s.strong, s.off, s.there), if s.gone { 0.0 } else { s.card.strong });
            s.strong += (to - s.strong) * a as f32;
            if (to - s.strong).abs() < 0.004 {
                s.strong = to;
            }
            s.there = roomed(s.there, s.gone, dt);
            s.off = (s.off.0 * (1.0 - a), s.off.1 * (1.0 - a));
            if s.off.0.abs() < 0.05 && s.off.1.abs() < 0.05 {
                s.off = (0.0, 0.0);
            }
            changed |= (s.strong - was.0).abs() > 0.0005 || moved(s.off, was.1, (0.0, 0.0)) || s.there != was.2;
            if let Some(hints) = &s.card.hints {
                if s.hints < 1.0 {
                    s.hints = if s.hints > 0.99 { 1.0 } else { s.hints + (1.0 - s.hints) * a as f32 };
                    changed = true;
                }
                if hints.ring.is_some_and(|r| r > 0.0) && s.ring < 1.0 {
                    s.ring = (s.ring + dt / FILLS).min(1.0);
                    changed = true;
                }
            }
        }
        let (before, any) = (self.all.len(), self.all.iter().any(|s| !s.gone));
        changed |= self.left.step(dt, any);
        let left = &mut self.left;
        self.all.retain(|s| {
            let out = s.gone && s.strong < 0.03;
            if out && any {
                left.take(s.box_of(&Place { k: self.k, left: 0.0, top: 0.0 }, 1.0), s.there);
            }
            !out
        });
        changed | (self.all.len() != before)
    }

    /// What of them has to be on the screen, from the corner of the rows' list on, so many times as large (left, top, right, foot;
    /// pixels): each as it stands across, the card or the panel with the picture that breaks out of it, and the room of the
    /// hints under it, also while they can't be read: it does not go up and down with them.
    pub fn seen(&self, p: &Place, by: f64) -> Option<Bounds> {
        holds(self.all.iter().map(|s| (s.box_of(p, by), s.there)).chain(self.left.boxes(p, by)))
    }

    /// Where each of them is, from the list's corner on, and how strongly it shows.
    #[cfg(test)]
    pub fn each(&self, p: &Place, by: f64) -> Vec<(Bounds, f32)> {
        self.all.iter().map(|s| (s.box_of(p, by), s.strong)).collect()
    }

    /// The notices as they show now, drawn there.
    pub fn drawn(&self, p: &Place, goes: Goes) -> Option<Drawing> {
        let mut canvas = Canvas::new(p, goes);
        for s in &self.all {
            let by = s.strong.min(1.0);
            canvas.put(Pixels::As(&s.card.rgba), s.card.at, s.card.size, Some((&s.card.rgba, &s.sized.0)), s.off, by);
            if let Some(hints) = &s.card.hints {
                let (pixels, kept) = if hints.ring.is_some() { (Pixels::Own(hints.with_ring(s.ring)), None) } else { (Pixels::As(&hints.rgba), Some((hints, &s.sized.1))) };
                canvas.put(pixels, hints.at, hints.size, kept, s.off, by * s.hints);
            }
        }
        // (from a corner that stays, so that the window stands still while they come and go)
        let (x0, y0, wide, high) = part(p);
        canvas.done((f64::from(x0), f64::from(y0)), false, (f64::from(wide), f64::from(high)))
    }

    /// The same, where the game has them.
    #[cfg(test)]
    pub fn draw(&self, p: &Place) -> Option<Drawing> {
        self.drawn(p, Goes::as_it_is(p)).zip(self.seen(p, 1.0)).map(|(d, seen)| placed(d, seen, (p.left, p.top)))
    }

    /// Each of them as stage.rs shows it, from the first to the last.
    pub fn tells(&self, p: &Place) -> Vec<Told> {
        let of = |s: &Showing| {
            let (c, b) = (&s.card, s.box_of(p, 1.0));
            let (x, y) = (c.left - p.left, c.top + s.off.1 - p.top);
            let seen = (b.0 - x, b.1 - y, b.2 - x, b.3 - y);
            let (hint, ring) = (if c.hints.is_some() { s.hints } else { 0.0 }, s.ring);
            Told {
                id: s.id,
                turn: 0,
                live: !s.gone,
                fades: false,
                sure: c.settled,
                missed: s.missed.is_some(),
                face: Face::Flat(c.rgba.clone()),
                at: c.at,
                size: c.size,
                most: 1.0,
                hints: c.hints.clone(),
                hint,
                ring,
                from: (c.left, c.top),
                seen,
                own: (seen.2 - seen.0, seen.3 - HINTS_FOOT * p.k - seen.1),
                next: if c.kind == Kind::Single { CARD_NEXT * p.k } else { f64::from(c.box_of(p.k).3) + PANEL_NEXT * p.k },
            }
        };
        self.all.iter().map(of).collect()
    }

    /// Where the card or the panel itself of each of them is on the game's own picture, without the border its picture has
    /// round it (`Read::of`): left, top, width, height.
    pub fn boxes(&self, p: &Place) -> Vec<(i32, i32, i32, i32)> {
        self.all.iter().map(|s| s.card.box_of(p.k)).collect()
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    /// How strongly each of them shows that is not going.
    #[cfg(test)]
    pub fn strong(&self) -> Vec<f32> {
        self.all.iter().filter(|s| !s.gone).map(|s| s.strong).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn clear(&mut self) {
        self.all.clear();
        self.changed = true;
    }
}

/// How far what breaks out of a panel, and out of a card, is out at the left and the top (units; a panel's ring, whose few
/// marks beside it are further out still; a card's picture and its tag); and how far under either the keys of its hints reach.
const BREAKS_OUT: ((f64, f64), (f64, f64)) = ((16.1, 17.7), (31.0, 41.5));
const HINTS_FOOT: f64 = 74.0;
/// From a panel's foot to what stands under it (the game has only one: stage.rs).
const PANEL_NEXT: f64 = 64.0;

/// How long a line of the sample's words may be (units).
pub const SAMPLE_WORDS: f64 = PANEL_WORDS.2 - 208.0;

/// A notice of our own making, as large as the panel, with a row of hints: for the player to drag to where they are to
/// stand. Two lines of words (how much of each pixel they cover, 0 to 255, `w` x `h`), no longer than `SAMPLE_WORDS`.
pub fn sample(p: &Place, say: [(&[u8], usize, usize); 2]) -> Drawing {
    let k = p.k;
    let (u0, v0, u1, v1) = (-36.0, -30.0, 980.0, PANEL.2 + 90.0);
    let at = ((p.left + u0 * k).floor() as i32, (p.top + v0 * k).floor() as i32);
    let size = (((u1 - u0) * k).ceil() as usize, ((v1 - v0) * k).ceil() as usize);
    let f = Found { kind: Kind::Many, left: p.left, top: p.top, wide: PANEL.0, high: PANEL.2, round: Round::default() };
    let mut r = Read { f, at, size, seen: Mat::new(size.0, size.1, 3), ink: vec![0; size.0 * size.1], solid: vec![0; size.0 * size.1], band: vec![], sign: Sign::default() };
    // plain shapes in the places of the game's pictures: the ring with a pale ball in it, and six-sided plates
    let mut paint = |within: (f64, f64, f64, f64), colour: [f32; 3], outside: &dyn Fn(f64, f64) -> f64| {
        let (x0, y0, x1, y1) = r.pixels(within, k);
        for y in y0..y1 {
            let mut x = x0;
            while x < x1 {
                let off = outside(r.u(x, k), r.v(y, k)) * k - 0.5;
                // (as `take`: so far from the edge that the next ones are on the same side of it, too)
                let on = (((off.abs() - 1.0).max(0.0) * 0.85) as usize + 1).min(x1 - x);
                if off < 0.0 {
                    let px = [2, 1, 0].map(|c| colour[c] as u8);
                    r.seen.data[(y * size.0 + x) * 3..][..on * 3].chunks_exact_mut(3).for_each(|p| p.copy_from_slice(&px));
                }
                x += on;
            }
        }
        r.take(within, k, outside);
    };
    let ring = |r: f64| move |u: f64, v: f64| (u - RING.0).hypot(v - RING.1) - r;
    paint((-20.0, -20.0, 188.0, 188.0), RING_COLOUR, &ring(RING.3));
    paint((-20.0, -20.0, 188.0, 188.0), [96.0, 88.0, 206.0], &ring(RING.2));
    paint((-20.0, -20.0, 188.0, 188.0), [236.0, 236.0, 244.0], &ring(62.0));
    for i in 0..ACROSS * LINES {
        let ((u, v), s) = (head_at(i), HEADS.4);
        let within = (u - 116.0 * s, v - 130.0 * s, u + 116.0 * s, v + 122.0 * s);
        paint(within, [60.0, 67.0, 87.0], &|x, y| outside_head((x - u) / s, (y - v) / s) * s);
        paint(within, [98.0, 106.0, 132.0], &|x, y| outside_head((x - u) / s, (y - v) / s) * s + LINE.2 * s);
    }
    // (two keys, each with a bar for its word)
    for u in [40.0, 330.0] {
        for (from, to, half, colour) in [(u - 3.0, u + 55.0, 29.0, [120.0; 3]), (u, u + 52.0, 25.6, [230.0; 3]), (u + 70.0, u + 200.0, 9.0, WORDS)] {
            let all = (from, PANEL.2 + 45.0 - half, to, PANEL.2 + 45.0 + half);
            paint(all, colour, &|u, v| outside_box(u, v, all, 8.0));
        }
    }
    for (n, (text, w, h)) in say.into_iter().enumerate() {
        let (x0, y0, ..) = r.pixels((204.0, [58.0, 124.0][n], 0.0, 0.0), k);
        let y0 = y0.saturating_sub(h / 2);
        for y in 0..h.min(size.1 - y0) {
            for x in 0..w.min(size.0 - x0) {
                r.ink[(y0 + y) * size.0 + x0 + x] = text[y * w + x];
            }
        }
    }
    let card = r.made_by(k, true, 4);
    let seen = (p.left - BREAKS_OUT.0.0 * k, p.top - BREAKS_OUT.0.1 * k, p.left + PANEL.0 * k, p.top + (PANEL.2 + HINTS_FOOT) * k);
    Drawing { rgba: card.rgba.to_vec(), size, at, seen }
}

/// The largest a drawing of the notices gets (across, down).
pub fn room(p: &Place) -> (usize, usize) {
    let (_, _, w, h) = part(p);
    (w as usize, h as usize)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::rows::tests::{mat, meadow, put_with, world};
    use crate::rows::write_png;

    /// What a notice that is drawn for a test shows: which kind, how many Aniimo (a panel's), how many signs after the
    /// level (a card's), and a number that decides on words, pictures and colours.
    #[derive(Clone, Copy, Debug)]
    pub struct Fake {
        pub kind: Kind,
        pub many: usize,
        pub signs: usize,
        pub which: u32,
    }

    /// The same number for the same two, from 0 up to 1.
    fn toss(a: u32, b: u32) -> f64 {
        let x = (a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77)).wrapping_add(0x27D4_EB2F);
        let x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
        f64::from((x ^ (x >> 13)) & 0xFFFF) / 65536.0
    }

    /// A notice as the game draws it, from its numbers, put on a picture (red, green, blue of each pixel): `down` units
    /// under the list's corner (a card's place), `strong` of 1, `slid` units left of its place.
    pub fn put(pic: &mut [f32], (w, h): (usize, usize), p: &Place, what: Fake, down: f64, strong: f32, slid: f64) {
        let (k, left, top) = (p.k, p.left - slid * p.k, p.top + down * p.k);
        let panel = what.kind == Kind::Many;
        let high = if what.many > ACROSS { PANEL.2 } else { PANEL.1 };
        let (x0, x1) = (((left - 60.0 * k) as i32).max(0) as usize, ((left + 1000.0 * k) as usize).min(w));
        let (y0, y1) = (((top - 50.0 * k) as i32).max(0) as usize, ((top + if panel { high + 40.0 } else { 220.0 } * k) as usize).min(h));
        let cut = |d: f64| (0.5 - d * k).clamp(0.0, 1.0) as f32;
        // an Aniimo's picture: a ground that is lighter lower down, a body in two colours before it, the line round both
        let face = |x: f64, y: f64, n: u32| {
            let down = ((y + 126.0) / 244.0) as f32;
            let mut c = [82.0 + 30.0 * down, 85.0 + 40.0 * down, 107.0 + 48.0 * down];
            let (a, b) = ((toss(n, 1) * 6.28).sin_cos(), toss(n, 2));
            let (bx, by) = (x - a.0 * 40.0 * b, y - 24.0 - a.1 * 20.0 * b);
            if (bx / (70.0 + 50.0 * b)).hypot(by / (90.0 + 30.0 * toss(n, 3))) < 1.0 {
                let of = |i: u32| (40.0 + 210.0 * toss(n, i + if by < -20.0 { 4 } else { 9 })) as f32;
                c = [of(0), of(1), of(2)];
                if (bx.abs() - 26.0).hypot(by + 10.0) < 12.0 {
                    c = [20.0, 20.0, 30.0];
                }
            }
            c
        };
        let words = |u: f64, v: f64, from: f64, long: f64, mid: f64, tall: f64, n: u32| {
            // (strokes: uprights 9 units wide with bars between them, a gap now and then)
            let i = ((u - from) / 22.0).floor();
            if u < from || u > from + long || (v - mid).abs() > tall / 2.0 || toss(n, i as u32) > 0.9 {
                return 0.0;
            }
            let (into, bar) = ((u - from).rem_euclid(22.0), mid + (toss(n, 50 + i as u32) - 0.5) * (tall - 9.0));
            cut((into - 4.5).abs() - 4.5).max(if into < 18.0 { cut((v - bar).abs() - 4.5) } else { 0.0 })
        };
        for y in y0..y1 {
            let v = (y as f64 + 0.5 - top) / k;
            for x in x0..x1 {
                let u = (x as f64 + 0.5 - left) / k;
                let was = [0, 1, 2].map(|i| pic[(y * w + x) * 3 + i]);
                let mut c = was;
                let mut over = |col: [f32; 3], a: f32| (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + col[i] * a);
                // (an Aniimo's picture, with its level where it has one: its layers, the lowest first)
                let head = |(cu, cv): (f64, f64), s: f64, n: u32, level: bool| {
                    let (x, y) = ((u - cu) / s, (v - cv) / s);
                    if x.abs() > 118.0 || y.abs() > 132.0 {
                        return [([0.0; 3], 0.0); 4];
                    }
                    let d = outside_head(x, y) * s;
                    let on = if level { cut(outside_box(x, y, (-42.0, 75.0, 42.0, 125.0), 25.0) * s) } else { 0.0 };
                    [(face(x, y, n), cut(d)), (LINE.0, cut(d) * LINE.1 * (1.0 - cut(d + LINE.2 * s))), (LEVEL, on), ([255.0; 3], words(x, y, -24.0, 48.0, 100.0, 36.0, n) * on)]
                };
                if panel {
                    let d = outside_box(u, v, (0.0, 0.0, PANEL.0, high), PANEL.3);
                    let far = (u / PANEL.0).clamp(0.0, 1.0) as f32;
                    over(BODY, PANEL_COVERS.0 * cut(d));
                    over([0.0; 3], 0.098 * cut(d) * (1.0 - cut(d + 4.0)));
                    over([88.0 + 14.0 * (far * 4.0).min(1.0), 80.0 + 23.0 * (far * 4.0).min(1.0), 202.0], (0.684 - 0.44 * far.powf(1.4)) * cut(d) * cut(v - STRIP_HIGH));
                    over(WORDS, words(u, v, 200.0, 430.0, 88.0, 48.0, 7));
                    over(WORDS, words(u, v, 650.0, 60.0, 88.0, 46.0, what.many as u32));
                    let (r, turn) = ((u - RING.0).hypot(v - RING.1), (v - RING.1).atan2(u - RING.0).to_degrees());
                    if !(8.0..62.0).contains(&turn) {
                        over([128.0, 125.0, 232.0], cut((r - 90.75).abs() - 9.75));
                    }
                    over([92.0, 72.0, 212.0], cut(r - 82.0));
                    over(if (u - 92.0).abs() < 24.0 && (v - 62.0).abs() < 11.0 { [60.0, 52.0, 58.0] } else { [226.0, 228.0, 238.0] }, cut((u - 92.0).hypot(v - 76.0) - 74.0 - 4.0 * (turn.to_radians() * 9.0).sin()));
                    SPLASH.into_iter().for_each(|mark| over([110.0, 170.0, 244.0], cut(outside_mark(u, v, mark))));
                    for n in 0..what.many.min(ACROSS * LINES) {
                        head(head_at(n), HEADS.4, what.which * 31 + n as u32, true).into_iter().for_each(|(col, a)| over(col, a));
                    }
                } else {
                    let d = outside_box(u, v, (CARD.0, 0.0, CARD.1, CARD.2), CARD.2 / 2.0);
                    over(BODY, (CARD_COVERS.0 + 0.078 * (1.0 - cut(d + 2.0))) * cut(d));
                    over(WORDS, words(u, v, 200.0, 180.0 + 220.0 * toss(what.which, 21), 51.0, 46.0, what.which));
                    let end = CARD_LEVEL.0 + 120.0 + 40.0 * toss(what.which, 22);
                    let level = outside_box(u, v, (CARD_LEVEL.0, 100.0, end, 158.0), 29.0);
                    over(LEVEL, cut(level));
                    over(WORDS, words(u, v, CARD_LEVEL.0 + 29.0, end - CARD_LEVEL.0 - 58.0, 129.0, 36.0, what.which + 5) * cut(level));
                    for n in 0..what.signs {
                        let cu = end + 52.0 + 84.0 * n as f64;
                        over(if (u - cu).abs() + (v - 129.0).abs() < 20.0 { [255.0; 3] } else { [230.0, 150.0 + 60.0 * n as f32, 120.0] }, cut((u - cu).hypot(v - 129.0) - 32.0));
                    }
                    head((CARD_HEAD.0, CARD_HEAD.1), CARD_HEAD.2, what.which * 31, false).into_iter().for_each(|(col, a)| over(col, a));
                }
                for i in 0..3 {
                    pic[(y * w + x) * 3 + i] = was[i] + (c[i] - was[i]) * strong;
                }
            }
        }
    }

    pub fn crop(m: &Mat, (x, y, w, h): Rect) -> (Mat, (i32, i32)) {
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(m.w as i32), (y + h).min(m.h as i32));
        let mut o = Mat::new((x1 - x0) as usize, (y1 - y0) as usize, m.c);
        for row in 0..o.h {
            let from = (y0 as usize + row) * m.w + x0 as usize;
            o.data[row * o.w * m.c..(row + 1) * o.w * m.c].copy_from_slice(&m.data[from * m.c..(from + o.w) * m.c]);
        }
        (o, (x0, y0))
    }

    const SIZES: [(i32, i32); 8] = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160), (1024, 768), (1920, 1200), (3440, 1440)];

    #[test]
    fn notices_are_found_and_made_again_at_every_size() {
        for (cw, ch) in SIZES {
            for (ground, light) in [(0, 70.0f32), (0, 150.0), (1, 0.0)] {
                for (n, what) in [Fake { kind: Kind::Single, many: 1, signs: 0, which: 3 }, Fake { kind: Kind::Single, many: 1, signs: 2, which: 4 }, Fake { kind: Kind::Many, many: 3, signs: 0, which: 5 }, Fake { kind: Kind::Many, many: 10, signs: 0, which: 6 }].into_iter().enumerate() {
                    let p = Place::of(cw, ch);
                    let (w, h) = (cw as usize, ch as usize);
                    let empty = if ground == 0 { world(w, h, light) } else { meadow(w, h, p.k, n as u32) };
                    let mut pic = empty.clone();
                    let down = if n == 1 { CARD_NEXT } else { 0.0 };
                    // (in its place, and a little off it)
                    let slid = [0.0, 6.5, -3.0][(cw as usize / 64 + n) % 3];
                    put(&mut pic, (w, h), &p, what, down, 1.0, slid);
                    let m = mat(&pic, w, h);
                    let (narrow, at) = crop(&m, p.column());
                    let name = format!("{cw}x{ch}, ground {ground} {light}, {what:?}");
                    assert!(glimpse(&narrow, at, &p), "not seen: {name}: {}", glimpsed_by(&narrow, at, &p));
                    let (all, at) = crop(&m, part(&p));
                    assert!(glimpse(&all, at, &p), "not seen in its part: {name}");
                    let (mut cards, now) = (Cards::default(), Instant::now());
                    assert!(cards.look(&all, at, &p, now, true).is_empty() && cards.waits(), "one look is not enough: {name}");
                    let found = cards.look(&all, at, &p, now, true);
                    assert_eq!(found.len(), 1, "{name}");
                    let c = &found[0];
                    assert!(c.kind == what.kind && c.settled && !cards.waits(), "{name}");
                    let shift = c.shift(&p);
                    assert!(((shift.0 + slid) * p.k).abs() < 1.01 && (shift.1 * p.k).abs() < 1.01, "{name}: {shift:?} units off its place, not {}", -slid);
                    assert!(Rc::ptr_eq(c, &cards.look(&all, at, &p, now, true)[0]), "it stands: {name}");
                    // laid over the empty world it is the game's
                    let (mut off, mut count) = (0.0, 0);
                    for y in 0..c.size.1 {
                        for x in 0..c.size.0 {
                            let s = &c.rgba[(y * c.size.0 + x) * 4..][..4];
                            let i = ((c.at.1 as usize + y) * w + c.at.0 as usize + x) * 3;
                            for n in 0..3 {
                                off += (f32::from(s[n]) + empty[i + n].clamp(0.0, 255.0) * (1.0 - f32::from(s[3]) / 255.0) - pic[i + n].clamp(0.0, 255.0)).abs();
                                count += 1;
                            }
                        }
                    }
                    let off = off / count as f32;
                    println!("{name}: {off:.2} levels off");
                    assert!(off < 6.0, "{name}: {off:.2} levels off");
                }
            }
        }
    }

    /// What a glimpse goes by, in words.
    fn glimpsed_by(m: &Mat, at: (i32, i32), p: &Place) -> String {
        let (left, top) = (p.left - f64::from(at.0), p.top - f64::from(at.1));
        let until = left + 34.0 * p.k;
        let ring = across(p.k, 7.0).map(|x| ring(m, (left + x, top), p.k, until)).fold(0.0, f32::max);
        let slots = (0..CARDS).map(|n| {
            let there = |x: f64| outline(m, (left + x + CARD_HEAD.0 * p.k, top + (CARD_HEAD.1 + CARD_NEXT * n as f64) * p.k), CARD_HEAD.2 * p.k, until);
            let best = across(p.k, 2.5).map(there).max_by(|a, b| a.share.total_cmp(&b.share)).unwrap();
            format!("{:.2} least {:.2} line {}{}", best.share, best.least, best.line, if best.umbral { " umbral" } else { "" })
        });
        format!("ring {ring:.2}, slots {}", slots.collect::<Vec<_>>().join(" | "))
    }

    /// A message of the game has an Aniimo's picture and a dark ground where a card has them, but on a light plate.
    #[test]
    fn a_card_on_a_light_plate_is_none() {
        for (cw, ch) in SIZES {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            let mut pic = world(w, h, 250.0);
            put(&mut pic, (w, h), &p, Fake { kind: Kind::Single, many: 1, signs: 1, which: 4 }, 0.0, 1.0, 0.0);
            let there = |pic: &[f32]| find(&mat(pic, w, h), (0, 0), &p, [false; CARDS]).len();
            assert_eq!(there(&pic), 1, "{cw}x{ch}: a card before a white world");
            for y in (p.top as usize)..((p.top + CARD.2 * p.k) as usize) {
                let v = (y as f64 + 0.5 - p.top) / p.k;
                if !(16.0..CARD.2 - 16.0).contains(&v) {
                    for x in ((p.left + 215.0 * p.k) as usize)..((p.left + 600.0 * p.k) as usize) {
                        pic[(y * w + x) * 3..][..3].copy_from_slice(&[214.0, 212.0, 216.0]);
                    }
                }
            }
            assert_eq!(there(&pic), 0, "{cw}x{ch}: on a light plate");
        }
    }

    /// And such a message is not looked at as a card that is coming, once a good half of it has come in; a card always is.
    #[test]
    fn a_light_plate_is_no_card_that_is_coming() {
        for (cw, ch) in SIZES {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            for ground in [30.0, 80.0, 110.0, 200.0, 250.0] {
                let empty = world(w, h, ground);
                for strong in [0.1f32, 0.3, 0.6, 1.0] {
                    let mut pic = empty.clone();
                    put(&mut pic, (w, h), &p, Fake { kind: Kind::Single, many: 1, signs: 1, which: 4 }, 0.0, strong, 0.0);
                    let narrow = |pic: &[f32]| crop(&mat(pic, w, h), p.boxed((-60.0, -104.0, 480.0, 412.0), 3));
                    let told = format!("{cw}x{ch}, a world of {ground}, {strong} there");
                    let (m, at) = narrow(&pic);
                    assert!(!on_light(&m, (p.left - f64::from(at.0), p.top - f64::from(at.1)), p.k), "{told}: a card's plate is taken for a light one");
                    assert!(strong < 1.0 || glimpse(&m, at, &p), "{told}: a card is not glimpsed");
                    for y in (p.top.max(0.0) as usize)..((p.top + CARD.2 * p.k) as usize) {
                        for x in ((p.left + 300.0 * p.k) as usize)..((p.left + 660.0 * p.k) as usize) {
                            let i = (y * w + x) * 3;
                            (0..3).for_each(|c| pic[i + c] = empty[i + c] * (1.0 - 0.8 * strong) + 204.0 * strong);
                        }
                    }
                    let (m, at) = narrow(&pic);
                    assert!(strong < 0.6 || strong < 1.0 && ground < 50.0 || !glimpse(&m, at, &p), "{told}: a light plate is taken for a card that is coming");
                }
            }
        }
    }

    #[test]
    fn nothing_else_is_taken_for_a_notice() {
        let mut glimpsed = 0;
        for (cw, ch) in SIZES {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize, ch as usize);
            for n in 0..12u32 {
                let mut pic = if n < 6 { world(w, h, 30.0 + 40.0 * n as f32) } else { meadow(w, h, p.k, n) };
                if n % 2 == 1 {
                    for (i, colour) in [[81.0, 187.0, 255.0], [223.0, 114.0, 255.0], [255.0, 198.0, 75.0]].into_iter().enumerate() {
                        put_with(&mut pic, (w, h), &p, p.top + (56.2 + 136.0 * i as f64) * p.k, colour, &[(170.0, 400.0), (440.0, 500.0)], 1.0, 0.0, &[(0.0, 17.0)]);
                    }
                }
                let m = mat(&pic, w, h);
                let (narrow, at) = crop(&m, p.column());
                if glimpse(&narrow, at, &p) {
                    glimpsed += 1;
                    println!("{cw}x{ch}, ground {n}: a glimpse of nothing: {}", glimpsed_by(&narrow, at, &p));
                }
                let (all, at) = crop(&m, part(&p));
                let mut cards = Cards::default();
                for _ in 0..2 {
                    assert!(cards.look(&all, at, &p, Instant::now(), true).is_empty(), "{cw}x{ch}, ground {n}");
                }
                assert!(!cards.waits(), "{cw}x{ch}, ground {n}");
            }
        }
        // (a glimpse only says that a look is worth it)
        println!("a glimpse of nothing in {glimpsed} of {}", SIZES.len() * 12);
        assert!(glimpsed < 4, "a glimpse of nothing in {glimpsed}");
    }

    pub fn read_png(path: &std::path::Path) -> Option<Mat> {
        let mut d = png::Decoder::new(std::fs::File::open(path).ok()?);
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).ok()?;
        let c = match info.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            _ => return None,
        };
        let mut m = Mat::new(info.width as usize, info.height as usize, c);
        for (to, from) in m.data.chunks_exact_mut(c).zip(buf.chunks_exact(c)) {
            to.copy_from_slice(from);
            to.swap(0, 2);
        }
        // (a notice by itself, with its cover, is as it is)
        Some(if c == 3 { crate::looks::as_told(m) } else { m })
    }

    /// Notices in pictures of their own (`CARD_PICS`: PNGs, and beside the folder `truth.json`: for each its name, the size
    /// of the whole picture, the PNG's place on it, the kind, how many Aniimo or cards; `<name>-alone.png`, where there is
    /// one, the notice by itself): found, missed or wrongly found; how far off one made again is; and into `CARD_OUT` a
    /// sheet of each: the picture, and the notice made again over plain grounds.
    #[test]
    #[ignore]
    fn cards_in_pictures_by_hand() {
        let dir = std::path::PathBuf::from(std::env::var("CARD_PICS").expect("CARD_PICS"));
        let out = std::env::var("CARD_OUT").ok();
        let truth = std::env::var("CARD_TRUTH").map_or_else(|_| dir.parent().unwrap().join("truth.json"), Into::into);
        let truth: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(truth).unwrap()).unwrap();
        let (mut right, mut wrong, mut off, mut offs, mut took_all, mut glances, mut glanced) = (0, 0, 0.0f64, 0, 0.0, 0, 0.0);
        let (mut hinted, mut levels, mut lines) = ([0; 4], [0u32; 2], [0u32; 2]);
        for t in truth.as_array().unwrap() {
            let name = t["name"].as_str().unwrap();
            let Some(m) = read_png(&dir.join(format!("{name}.png"))) else { continue };
            let n = |v: &serde_json::Value| v.as_f64().unwrap();
            let p = Place::of(n(&t["size"][0]) as i32, n(&t["size"][1]) as i32);
            let at = (n(&t["part"][0]) as i32, n(&t["part"][1]) as i32);
            let cards = t["cards"].as_array().cloned().unwrap_or_default();
            let (narrow, narrow_at) = crop(&m, (p.column().0 - at.0, p.column().1 - at.1, p.column().2, p.column().3));
            let began = Instant::now();
            let seen = glimpse(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p);
            glanced += began.elapsed().as_secs_f64() * 1000.0;
            glances += u32::from(seen);
            let mut reader = Cards::default();
            let began = Instant::now();
            reader.look(&m, at, &p, began, true);
            let found = reader.look(&m, at, &p, began, true);
            let took = began.elapsed().as_secs_f64() * 500.0;
            let kind = if t["kind"] == "single" { Kind::Single } else { Kind::Many };
            // (one that comes or goes may be found; one that stands has to be)
            let stands = |w: &serde_json::Value| n(&w["strong"]) > 0.99 && n(&w["slid"]).abs() < 1.0 && w["move"] == "stand";
            let fits = |c: &Card, w: &serde_json::Value| c.kind == kind && ((c.top - p.top) / p.k - n(&w["y"])).abs() < 4.0 && (c.kind == Kind::Single || (c.size.1 as f64 / p.k - n(&w["h"]) - 58.0).abs() < 12.0);
            let must = cards.iter().filter(|w| stands(w)).count();
            let good = (seen || must == 0) && cards.iter().filter(|w| stands(w)).all(|w| found.iter().any(|c| fits(c, w))) && found.iter().all(|c| cards.iter().any(|w| fits(c, w) || !stands(w)));
            right += u32::from(good);
            wrong += u32::from(!good);
            let mut how = String::new();
            let mut shown = Shown::default();
            shown.found(&found, &p, began);
            shown.step(10.0, 0.05);
            let drawing = shown.draw(&p);
            if let (Some(alone), Some(d)) = (read_png(&dir.join(format!("{name}-alone.png"))), &drawing) {
                // (over a light ground and a dark one: the notice by itself, and the one made again)
                let (mut sum, mut count) = (0.0, 0);
                for y in 0..d.size.1 {
                    for x in 0..d.size.0 {
                        let (ax, ay) = (d.at.0 - at.0 + x as i32, d.at.1 - at.1 + y as i32);
                        let v = (f64::from(d.at.1) + y as f64 - p.top) / p.k;
                        if ax < 0 || ay < 0 || ax >= alone.w as i32 || ay >= alone.h as i32 || cards.iter().all(|c| v > n(&c["y"]) + n(&c["h"]) + 2.0) {
                            continue;
                        }
                        let (a, s) = (&alone.data[(ay as usize * alone.w + ax as usize) * 4..][..4], &d.rgba[(y * d.size.0 + x) * 4..][..4]);
                        for ground in [30.0, 220.0] {
                            for i in 0..3 {
                                let real = ground + (f64::from(a[2 - i]) - ground) * f64::from(a[3]) / 255.0;
                                sum += (f64::from(s[i]) + ground * (1.0 - f64::from(s[3]) / 255.0) - real).abs();
                                count += 1;
                            }
                        }
                    }
                }
                off += sum / f64::from(count);
                offs += 1;
                how = format!(", {:.2} levels off", sum / f64::from(count));
                // each level's own place, where the truth names it: how far off it is there
                let boxes = cards.iter().map(|c| &c["level"]).chain(t["levels"].as_array().into_iter().flatten()).filter_map(|b| b.as_array());
                for b in boxes {
                    let [x0, y0, x1, y1] = [0, 1, 2, 3].map(|i| n(&b[i]) * p.k + if i % 2 == 0 { p.left } else { p.top });
                    let (mut sum, mut count, mut full, mut open) = (0.0, 0, 0u32, 0u32);
                    for y in y0.ceil() as i32..y1.floor() as i32 {
                        for x in x0.ceil() as i32..x1.floor() as i32 {
                            let (ax, ay, dx, dy) = (x - at.0, y - at.1, x - d.at.0, y - d.at.1);
                            let (a, s) = (&alone.data[(ay as usize * alone.w + ax as usize) * 4..][..4], &d.rgba[(dy as usize * d.size.0 + dx as usize) * 4..][..4]);
                            for i in 0..3 {
                                let real = 220.0 + (f64::from(a[2 - i]) - 220.0) * f64::from(a[3]) / 255.0;
                                sum += (f64::from(s[i]) + 220.0 * (1.0 - f64::from(s[3]) / 255.0) - real).abs();
                                count += 1;
                            }
                            // (the outermost pixel is left out on purpose)
                            let inside = [(-2, 0), (2, 0), (0, -2), (0, 2)].iter().all(|(sx, sy)| {
                                let (x, y) = (ax + sx, ay + sy);
                                x >= 0 && y >= 0 && x < alone.w as i32 && y < alone.h as i32 && alone.data[(y as usize * alone.w + x as usize) * 4 + 3] > 250
                            });
                            if a[3] > 250 && inside {
                                full += 1;
                                open += u32::from(s[3] < 200);
                            }
                        }
                    }
                    let off = sum / f64::from(count);
                    levels = [levels[0] + 1, levels[1] + u32::from(off > 6.0 || open * 40 > full)];
                    if off > 6.0 || open * 40 > full {
                        how += &format!("; LEVEL at {:.0}, {:.0} is {off:.1} off, {open} of {full} not covered", n(&b[0]), n(&b[1]));
                    }
                }
                // each line of words, where the truth names it: how much of its ink is lost or too much, letter by letter
                for b in cards.iter().chain([t]).filter_map(|c| c["words"].as_array()).flatten().filter_map(|b| b.as_array()) {
                    let [x0, y0, x1, y1] = [0, 1, 2, 3].map(|i| n(&b[i]) * p.k + if i % 2 == 0 { p.left } else { p.top });
                    let wide = 28.0 * p.k;
                    let count = ((x1 - x0) / wide).ceil() as usize;
                    let mut each = vec![[0.0f64; 2]; count];
                    for y in y0.floor() as i32..y1.ceil() as i32 {
                        for x in x0.floor() as i32..x1.ceil() as i32 {
                            let (ax, ay, dx, dy) = (x - at.0, y - at.1, x - d.at.0, y - d.at.1);
                            let (a, s) = (&alone.data[(ay as usize * alone.w + ax as usize) * 4..][..4], &d.rgba[(dy as usize * d.size.0 + dx as usize) * 4..][..4]);
                            // (over black: how white it is)
                            let real = f64::from(a[0].min(a[1]).min(a[2])) * f64::from(a[3]) / 255.0;
                            let got = f64::from(s[0].min(s[1]).min(s[2]));
                            let one = &mut each[(((f64::from(x) + 0.5 - x0) / wide).max(0.0) as usize).min(count - 1)];
                            one[0] += (real - 60.0).max(0.0);
                            one[1] += (got - 60.0).max(0.0);
                        }
                    }
                    let most = each.iter().map(|e| e[0]).fold(0.0, f64::max);
                    let bad: Vec<String> = each.iter().enumerate().filter(|(_, e)| (e[0] - e[1]).abs() > most * 0.14).map(|(i, e)| format!("{} of {count} ({:.0} % of {:.0} %)", i + 1, e[1] / most * 100.0, e[0] / most * 100.0)).collect();
                    lines = [lines[0] + 1, lines[1] + u32::from(!bad.is_empty())];
                    if !bad.is_empty() {
                        how += &format!("; WORDS at {:.0}, {:.0}: {}", n(&b[0]), n(&b[1]), bad.join(", "));
                    }
                }
            }
            took_all += took;
            for w in cards.iter().filter(|w| stands(w) && !found.iter().any(|c| fits(c, w))) {
                let mid = (p.left - f64::from(at.0) + CARD_HEAD.0 * p.k, p.top - f64::from(at.1) + (CARD_HEAD.1 + n(&w["y"])) * p.k);
                let head = if kind == Kind::Single { outline(&m, mid, CARD_HEAD.2 * p.k, f64::MAX) } else { outline(&m, (mid.0 + (HEADS.0 - CARD_HEAD.0) * p.k, mid.1 + (HEADS.1 - CARD_HEAD.1) * p.k), HEADS.4 * p.k, f64::MAX) };
                let (head, ring) = (head.share, ring(&m, (p.left - f64::from(at.0), p.top - f64::from(at.1)), p.k, f64::MAX));
                how += &format!("; missed {} {} {}: head {head:.2}, ring {ring:.2}", w["look"], w["frame"], w["give"]);
            }
            if std::env::var("CARD_SAY").is_ok() || seen && cards.is_empty() {
                println!("{name}: {} {}", if seen { "a glimpse of" } else { "none of" }, glimpsed_by(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p));
            }
            if cards.iter().all(|w| stands(w)) && found.len() == cards.len() && !cards.is_empty() {
                let (is, got) = (t["hints"].as_array().map_or(0, Vec::len), found.iter().filter_map(|c| c.hints.as_ref()).map(|h| h.count).sum::<usize>());
                hinted = [hinted[0] + 1, hinted[1] + usize::from(got == is), hinted[2] + usize::from(got > is), hinted[3] + usize::from(got == 0 && is > 0)];
                how += &format!("; {got} of {is} hints, ring {:?}", found.iter().filter_map(|c| c.hints.as_ref()).find_map(|h| h.ring));
            }
            for c in &found {
                let (across, down) = c.shift(&p);
                how += &format!("; {across:.1}, {down:.1} units off its place");
            }
            if !good || how.contains("LEVEL") || how.contains("WORDS") || std::env::var("CARD_SAY").is_ok() {
                println!("{name} ({}): {}{} found {} of {} in {took:.1} ms a look{how}", t["ground"].as_str().unwrap_or(""), if good { "" } else { "WRONG " }, if seen { "seen," } else { "not seen," }, found.len(), cards.len());
            }
            if let (Some(out), Some(d)) = (&out, &drawing) {
                let (w, h) = d.size;
                let mut sheet = vec![255u8; (w * 3 + 16) * h * 4];
                for y in 0..h {
                    for x in 0..w {
                        let s = &d.rgba[(y * w + x) * 4..][..4];
                        let (mx, my) = (d.at.0 - at.0 + x as i32, d.at.1 - at.1 + y as i32);
                        if mx >= 0 && my >= 0 && mx < m.w as i32 && my < m.h as i32 {
                            let c = rgb(&m, mx, my);
                            sheet[(y * (w * 3 + 16) + x) * 4..][..3].copy_from_slice(&c.map(|c| c as u8));
                        }
                        for (i, ground) in [(1, 60.0f32), (2, 205.0)] {
                            let ground = if (x / 16 + y / 16) % 2 == 0 { ground } else { ground * 0.88 };
                            let to = &mut sheet[(y * (w * 3 + 16) + i * (w + 8) + x) * 4..][..3];
                            (0..3).for_each(|n| to[n] = (f32::from(s[n]) + ground * (1.0 - f32::from(s[3]) / 255.0)).min(255.0) as u8);
                        }
                    }
                }
                write_png(&std::path::Path::new(out).join(format!("{name}.png")), w * 3 + 16, h, &sheet);
            }
        }
        println!("{right} right, {wrong} wrong; on average {:.2} levels off ({offs} with the notice by itself), {:.1} ms a look; a glimpse of one in {glances}, {:.3} ms each; of {} rows of hints {} whole, {} with more than there is, {} not read; {} of {} levels wrong, {} of {} lines of words", off / f64::from(offs.max(1)), took_all / f64::from(right + wrong), glanced / f64::from(right + wrong), hinted[0], hinted[1], hinted[2], hinted[3], levels[1], levels[0], lines[1], lines[0]);
    }

    /// By hand: how long each step of a look takes over the pictures in CARD_PICS (milliseconds, the least of five).
    #[test]
    #[ignore = "by hand: needs pictures"]
    fn how_long_a_look_takes() {
        let dir = std::path::PathBuf::from(std::env::var("CARD_PICS").expect("CARD_PICS"));
        let truth: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.parent().unwrap().join("truth.json")).unwrap()).unwrap();
        let mut all = std::collections::BTreeMap::<String, Vec<[f64; 6]>>::new();
        for t in truth.as_array().unwrap() {
            let Some(m) = read_png(&dir.join(format!("{}.png", t["name"].as_str().unwrap()))) else { continue };
            let n = |v: &serde_json::Value| v.as_f64().unwrap() as i32;
            let (p, at) = (Place::of(n(&t["size"][0]), n(&t["size"][1])), (n(&t["part"][0]), n(&t["part"][1])));
            if !t["cards"].as_array().is_some_and(|c| c.iter().all(|c| c["move"] == "stand")) {
                continue;
            }
            let time = |what: &mut dyn FnMut()| {
                let mut each: Vec<f64> = (0..5).map(|_| { let began = Instant::now(); what(); began.elapsed().as_secs_f64() * 1000.0 }).collect();
                each.sort_by(f64::total_cmp);
                each[0]
            };
            let mut took = [0.0; 6];
            let mut found = vec![];
            took[0] = time(&mut || found = find(&m, at, &p, [false; CARDS]));
            let mut reads = vec![];
            took[1] = time(&mut || reads = found.iter().map(|f| Read::of(&m, at, *f, p.k)).collect());
            took[2] = time(&mut || { reads.iter().map(|r| r.made(p.k, true)).for_each(drop) });
            took[3] = time(&mut || { reads.iter().map(|r| Probe::of(r, p.k)).for_each(drop) });
            let low = found.iter().max_by(|a, b| a.top.total_cmp(&b.top)).copied();
            took[4] = time(&mut || drop(low.and_then(|f| hints::lift(&m, at, &p, (f.left, f.top), (-116.0, f.high - 23.0, f.wide - 15.0, f.high + 113.0)))));
            let mut cards = Cards::default();
            (0..2).for_each(|_| drop(cards.look(&m, at, &p, Instant::now(), true)));
            took[5] = time(&mut || drop(cards.look(&m, at, &p, Instant::now(), true)));
            all.entry(format!("{:>4} high, {} {}", t["size"][1], found.len(), if t["kind"] == "single" { "cards" } else { "panel" })).or_default().push(took);
        }
        println!("{:<22}{:>16}{:>16}{:>16}{:>16}{:>16}{:>16}", "middle / most, ms", "find", "read", "made", "probe", "hints", "standing look");
        for (name, times) in all {
            let of = |i: usize| {
                let mut v: Vec<f64> = times.iter().map(|t| t[i]).collect();
                v.sort_by(f64::total_cmp);
                format!("{:.2} / {:.2}", v[v.len() / 2], v[v.len() - 1])
            };
            println!("{name:<22}{:>16}{:>16}{:>16}{:>16}{:>16}{:>16}", of(0), of(1), of(2), of(3), of(4), of(5));
        }
    }
}

#[cfg(test)]
impl Card {
    /// A card with a plain plate at one of its places, or a panel, with a row of hints or none (steady.rs).
    pub fn blank(p: &Place, kind: Kind, place: usize, hints: bool, id: u32) -> Card {
        let k = p.k;
        let (left, top) = (p.left, p.top + CARD_NEXT * k * place as f64);
        let (wide, high) = if kind == Kind::Single { (CARD.0 + CARD.1 + 34.0, CARD.2) } else { (PANEL.0, PANEL.2 + 58.0) };
        let (at, size) = ((left.floor() as i32, top.floor() as i32), ((wide * k).ceil() as usize, (high * k).ceil() as usize));
        let foot = if kind == Kind::Single { CARD.2 } else { PANEL.2 };
        let row = Rc::new(Hints::blank((left as i32 + 20, (top + (foot + 16.0) * k) as i32), ((400.0 * k) as usize, (58.0 * k) as usize), k));
        Card { kind, at, size, rgba: Rc::new([42u8, 43, 63, 255].repeat(size.0 * size.1)), hints: hints.then_some(row), left, top, strong: 1.0, settled: true, sign: Sign::default(), id }
    }
}
