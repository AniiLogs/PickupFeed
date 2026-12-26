//! The row of hints under a notice of a catch ("Close", "View", "Give": each a key of the keyboard or a pad's button, and
//! a word), found in a picture of the game and made again, with the ring that fills round a button while it is held.
//!
//! It is laid out as the game lays it out (its own interface files, build 4238634 of 24 Dec 2026: the item
//! `UI_Com_Key_Word`, the ring `UI_Com_Key_ProgressPress`), in the units of rows.rs. The row stands straight over the
//! world, with nothing behind it. So it is looked for by what looks the same over any world: a key is a white cap that
//! hides nine tenths of what is behind it, with a dark rim that takes three tenths of the light away; a pad's button is
//! a dark shape as solid, with a light rim; the ring is a dark band between two light lines. Whatever is behind them, the
//! step at those edges is there. Which key, which button and which words does not matter: the player chooses the keys,
//! and the game speaks thirteen languages.
//!
//! All of it is drawn anew from numbers. Lifted out of the picture is only how much of each pixel the words, and the
//! letter or the sign on a key, cover: nothing of the world comes along. Words that cannot be told from what is behind
//! them are left out, and their key with them.

use crate::rows::{Mat, Place, alike, byte, rgb, spread};
use std::f64::consts::TAU;
use std::rc::Rc;
use std::sync::OnceLock;

/// A key's cap: half its height, how round its corners are, how much of the world it covers; its rim: how wide, and how
/// much of the light it takes.
const CAP: (f64, f64, f32) = (25.6, 7.5, 0.902);
const CAP_RIM: (f64, f32) = (3.2, 0.30);
/// The narrowest and the widest cap there may be, half across (the game's own go from 25.6 to 144).
const CAPS: (f64, f64) = (18.0, 150.0);
/// The dark of a cap's letters and of a pad's buttons, how much of the world a button covers, and the white on it.
const DARK: [f32; 3] = [61.0, 61.0, 80.0];
const BUTTON_COVERS: f32 = 0.902;
const WHITE: [f32; 3] = [244.0, 246.0, 255.0];
/// A button's rim: its colour, how much it covers, how wide it is (inside the outline).
const RIM: ([f32; 3], f32, f64) = ([154.0, 156.0, 165.0], 0.79, 4.0);
/// The words: their white; the dark line round them (how much of the light it takes, how wide it is) and their shadow (how
/// much it takes, how far to the right and down it falls). Fitted on the game's own hints ("Jump", "Dash") over light
/// grounds, 25 Dec 2026.
const WORDS: f32 = 245.0;
const WORDS_LINE: (f32, f64) = (0.28, 1.9);
const WORDS_SHADOW: (f32, f64, f64) = (0.26, 0.9, 2.8);
/// From here on a world is light, and what is lighter still in it is not yet a letter. There the letters are told by their
/// own white, which is the same everywhere (to so many levels) and hardly ever the world's; or by that dark line: beside
/// them the picture is darker than the world near by, by this share at least (measured on the game's own hints over a
/// light ground: 0.77 at a letter's sides, 0.63 under it).
const LIGHT: u8 = 150;
const WHITE_WITHIN: u8 = 3;
const LINE_THERE: f32 = 0.88;
/// The widest gap within a hint's words (units): what comes after a wider one is not theirs.
const GAP: f64 = 40.0;
/// How much there may be beside the words that looks like letters and is not sure (a share of what is): with more, what
/// is behind them is too busy.
const LOOSE: f64 = 0.35;
/// How much of the words may be in pieces smaller than a letter: with more, they are broken.
const BROKEN: f64 = 0.34;
/// The plus between two buttons that are pressed together: half its length, half how thick it is.
const PLUS: (f64, f64) = (18.5, 3.45);
/// How far up and down from the row's middle line words may reach.
const WORDS_HALF: f64 = 34.0;
/// The ring: half its box; the middle of its band and of the two light lines, from the ring's middle.
const RING: f64 = 68.0;
const RING_BAND: f64 = 39.8;
const RING_LINES: (f64, f64) = (34.0, 47.4);
/// Where the dark of the band shows still beside its bright part.
const RING_REST: f64 = 45.0;
/// Its arrow hides the band this far from the top, either way (degrees).
const RING_ARROW: f64 = 17.0;

/// The row of hints under a notice, lifted out of the picture.
#[derive(Clone, Debug)]
pub struct Hints {
    /// Its corner on the game's picture (client pixels) and its size.
    pub at: (i32, i32),
    pub size: (usize, usize),
    /// Red, green, blue (already times the cover) and how much of each pixel is covered.
    pub rgba: Vec<u8>,
    /// How far the ring round the button that is held had filled in this picture (0 to 1); none: there is no ring. (The
    /// game shows it from the first press of that button on, empty, until the notice goes. Held, it waits a quarter of a
    /// second and then fills in 0.30 seconds, evenly.)
    pub ring: Option<f64>,
    /// How many hints there are.
    pub count: usize,
    /// The row without its ring; the ring's middle in it, and the scale.
    plain: Vec<u8>,
    middle: (f64, f64),
    k: f64,
    signs: Vec<Sign>,
    /// Where its keys and its words' white stand on the game's picture.
    #[cfg_attr(not(test), allow(dead_code))] // (the tests ask)
    stands: Rc<Stands>,
}

/// Where a row's keys are (their shapes and middles), and a part of the pixels that its words cover whole.
#[derive(Debug, Default)]
#[cfg_attr(not(test), allow(dead_code))]
struct Stands {
    keys: Vec<(Kind, Rc<Shape>, (f64, f64))>,
    words: Vec<Vec<(i32, i32)>>,
}

/// What a hint says: its keys' shapes, and its keys' letters and its words by where they stand.
#[derive(Clone, Debug, PartialEq)]
struct Sign {
    kinds: Vec<Kind>,
    keys: Vec<u8>,
    words: Vec<u8>,
}

/// Whether two keys' signs are the same. (`alike` asks for more ink than a "-" or a "." has.)
fn same_keys(a: &[u8], b: &[u8]) -> bool {
    if a.iter().zip(b).filter(|(x, y)| **x > 0 || **y > 0).count() < 8 {
        return a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.abs_diff(*y) < 96);
    }
    alike(a, b) > 0.7
}

impl Sign {
    fn like(&self, other: &Sign) -> bool {
        self.kinds == other.kinds && same_keys(&self.keys, &other.keys) && alike(&self.words, &other.words) > 0.8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A key of the keyboard.
    Cap,
    /// A pad's round button.
    Round,
    /// PlayStation's Options button.
    Tall,
    /// PlayStation's touchpad.
    Wide,
}

impl Hints {
    /// A plain box in the place of a row (steady.rs).
    #[cfg(test)]
    pub fn blank(at: (i32, i32), size: (usize, usize), k: f64) -> Hints {
        let plain = [120u8, 120, 120, 200].repeat(size.0 * size.1);
        Hints { at, size, rgba: plain.clone(), ring: None, count: 1, plain, middle: (0.0, 0.0), k, signs: vec![], stands: Rc::default() }
    }

    /// Says the same (words and buttons), however far the ring is.
    pub fn same(&self, other: &Hints) -> bool {
        self.signs.len() == other.signs.len() && self.signs.iter().zip(&other.signs).all(|(a, b)| a.like(b))
    }

    /// Whether all that this one says is in the other too, in the same order: the same row, some of which could not be read.
    pub fn within(&self, other: &Hints) -> bool {
        let mut from = 0;
        self.signs.iter().all(|s| {
            let found = other.signs[from..].iter().position(|o| s.like(o));
            from += found.map_or(0, |f| f + 1);
            found.is_some()
        })
    }

    /// Whether the row stands in this picture just as it was read, by some points only (its keys' outlines, its words'
    /// white): then it need not be read again. False for one with a ring, and where a ring has come round one of its
    /// buttons. `m`, `at`: as for `lift`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn holds(&self, m: &Mat, at: (i32, i32)) -> bool {
        let a = Area { m, at, k: self.k };
        self.ring.is_none()
            && self.stands.words.iter().all(|w| white_stands(&a, w.iter().copied()))
            && self.stands.keys.iter().all(|(kind, shape, at)| match kind {
                Kind::Cap => cap_there(&a, shape, *at).0 > 0.75,
                _ => button_there(&a, shape, *at, f64::MAX, false).0 > 0.75 && ring_there(&a, *at, false).0 < 0.6,
            })
    }

    /// Whether most of it is still where it was, whatever its ring does: its keys' and buttons' own ground, and its words.
    /// What is light in it and what is dark each by itself: a world may well look like one of them, but not like both.
    pub fn stays(&self, m: &Mat, at: (i32, i32)) -> bool {
        let (mut all, mut good) = ([0u32; 2], [0u32; 2]);
        for (y, row) in self.plain.chunks_exact(self.size.0 * 4).enumerate().step_by(3) {
            let my = y as i32 + self.at.1 - at.1;
            for (x, c) in row.chunks_exact(4).enumerate().step_by(3).filter(|(_, c)| c[3] > 225) {
                let mx = x as i32 + self.at.0 - at.0;
                let light = usize::from(c[1] > 150);
                all[light] += 1;
                if mx >= 0 && my >= 0 && (mx as usize) < m.w && (my as usize) < m.h {
                    let has = rgb(m, mx, my);
                    good[light] += u32::from((0..3).all(|i| (has[i] - f32::from(c[i])).abs() < 48.0));
                }
            }
        }
        (0..2).all(|i| good[i] * 5 >= all[i] * 3)
    }

    /// This row with the ring that another look at it found round one of its buttons, while the rest could not be read then:
    /// with room for the ring where it stands.
    pub fn ringed(&self, read: &Hints) -> Hints {
        let far = |h: &Hints| (h.at.0 + h.size.0 as i32, h.at.1 + h.size.1 as i32);
        let at = (self.at.0.min(read.at.0), self.at.1.min(read.at.1));
        let size = ((far(self).0.max(far(read).0) - at.0) as usize, (far(self).1.max(far(read).1) - at.1) as usize);
        let (dx, dy) = ((self.at.0 - at.0) as usize, (self.at.1 - at.1) as usize);
        let mut plain = vec![0; size.0 * size.1 * 4];
        for (y, row) in self.plain.chunks_exact(self.size.0 * 4).enumerate() {
            plain[((y + dy) * size.0 + dx) * 4..][..row.len()].copy_from_slice(row);
        }
        let middle = (read.middle.0 + f64::from(read.at.0 - at.0), read.middle.1 + f64::from(read.at.1 - at.1));
        let mut now = Hints { at, size, plain, middle, ring: read.ring, ..self.clone() };
        now.rgba = now.with_ring(read.ring.unwrap_or(0.0));
        now
    }

    /// The picture with its ring filled as far as this (0 to 1), whatever the game's picture had: for letting it go on by
    /// itself between two looks. (As it is, where there is no ring.)
    pub fn with_ring(&self, value: f64) -> Vec<u8> {
        let mut rgba = self.plain.clone();
        if self.ring.is_some() {
            draw_ring(&mut rgba, self.size, self.middle, self.k, value);
        }
        rgba
    }
}

/// An outline (units from its middle; the same left and right).
#[derive(Debug)]
struct Shape {
    form: Form,
    /// Points of the outline, all round from the top, clockwise, and the way out at each.
    edge: Vec<(f64, f64, f64, f64)>,
}

#[derive(Debug)]
enum Form {
    /// Round, of this radius.
    Round(f64),
    /// Drawn round a line from this far up to this far down, at this distance.
    Tall(f64, f64, f64),
    /// A box with round corners: half across, half down, how round.
    Box(f64, f64, f64),
    /// A string drawn tight round circles: for each way out the way, and how far that way it reaches.
    Hull(Vec<(f64, f64, f64)>),
}

const EDGE: usize = 48;

impl Shape {
    fn of(form: Form) -> Shape {
        let mut s = Shape { form, edge: vec![] };
        s.edge = (0..EDGE)
            .map(|i| {
                let a = i as f64 * TAU / EDGE as f64;
                let (dx, dy) = (a.sin(), -a.cos());
                let (mut inside, mut out) = (0.0, 200.0);
                for _ in 0..18 {
                    let t = (inside + out) / 2.0;
                    if s.outside(dx * t, dy * t) < 0.0 { inside = t } else { out = t }
                }
                let (x, y) = (dx * inside, dy * inside);
                let (nx, ny) = (s.outside(x + 0.1, y) - s.outside(x - 0.1, y), s.outside(x, y + 0.1) - s.outside(x, y - 0.1));
                let long = nx.hypot(ny).max(1e-9);
                (x, y, nx / long, ny / long)
            })
            .collect();
        s
    }

    fn cap(half: f64, high: f64) -> Shape {
        Shape::of(Form::Box(half, high, CAP.1))
    }

    fn hull(circles: &[(f64, f64, f64)]) -> Shape {
        let ways = (0..=36).map(|i| {
            let a = (f64::from(i) * 5.0 - 90.0).to_radians();
            (a.cos(), a.sin(), circles.iter().map(|(x, y, r)| x.abs() * a.cos() + y * a.sin() + r).fold(f64::MIN, f64::max))
        });
        Shape::of(Form::Hull(ways.collect()))
    }

    /// The buttons' shapes, from the game's pictures of them (their outline measured line by line).
    fn button(kind: Kind) -> Rc<Shape> {
        thread_local!(static ALL: [Rc<Shape>; 3] = [
            Rc::new(Shape::of(Form::Round(38.0))),
            Rc::new(Shape::of(Form::Tall(-13.6, 15.6, 26.0))),
            Rc::new(Shape::hull(&[(22.0, -10.0, 20.0), (15.7, 14.0, 16.0)])),
        ]);
        ALL.with(|all| {
            all[match kind {
                Kind::Tall => 1,
                Kind::Wide => 2,
                _ => 0,
            }]
            .clone()
        })
    }

    /// How far outside the outline a point is (units; under 0 inside).
    fn outside(&self, x: f64, y: f64) -> f64 {
        match &self.form {
            Form::Round(r) => x.hypot(y) - r,
            Form::Tall(up, down, r) => x.hypot(y - y.clamp(*up, *down)) - r,
            Form::Box(across, down, round) => {
                let (dx, dy) = (x.abs() - across + round, y.abs() - down + round);
                dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round
            }
            Form::Hull(ways) => ways.iter().map(|(a, b, reach)| x.abs() * a + y * b - reach).fold(f64::MIN, f64::max),
        }
    }

    /// How far it reaches from its middle: across, up and down.
    fn reach(&self) -> (f64, f64, f64) {
        match &self.form {
            Form::Round(r) => (*r, *r, *r),
            Form::Tall(up, down, r) => (*r, r - up, r + down),
            Form::Box(across, down, _) => (*across, *down, *down),
            Form::Hull(ways) => (ways[18].2, ways[0].2, ways[36].2),
        }
    }
}

/// A part of the game's picture, by the picture's own pixels.
struct Area<'a> {
    m: &'a Mat,
    at: (i32, i32),
    k: f64,
}

impl Area<'_> {
    fn has(&self, x: i32, y: i32) -> bool {
        x >= self.at.0 && y >= self.at.1 && x < self.at.0 + self.m.w as i32 && y < self.at.1 + self.m.h as i32
    }

    /// The pixel a point is in (black outside the picture).
    fn near(&self, x: f64, y: f64) -> [f32; 3] {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        if self.has(x, y) { rgb(self.m, x - self.at.0, y - self.at.1) } else { [0.0; 3] }
    }

    /// The picture at a point, between its pixels' middles.
    fn tap(&self, x: f64, y: f64) -> [f32; 3] {
        let (x, y) = (x - 0.5, y - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = ((x - x0) as f32, (y - y0) as f32);
        let at = |dx: f64, dy: f64| self.near(x0 + dx, y0 + dy);
        let (a, b, c, d) = (at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0), at(1.0, 1.0));
        [0, 1, 2].map(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
    }
}

fn least(c: [f32; 3]) -> f32 {
    c[0].min(c[1]).min(c[2])
}

/// Whether a colour can be a pad's button's dark: nine tenths of it, and one of any world.
fn is_dark(c: [f32; 3]) -> bool {
    (49.0..87.0).contains(&c[0]) && (49.0..87.0).contains(&c[1]) && (65.0..105.0).contains(&c[2])
}

/// Up to this scale (pixels a unit: 1080p has 0.4, 1440p 0.53) an edge is lost between two pixels, and is looked for between
/// them.
const SMALL: f64 = 0.45;

/// A key or button found: its middle (client pixels), its outline, how far it reaches to either side (units).
struct Key {
    kind: Kind,
    shape: Rc<Shape>,
    x: f64,
    y: f64,
    half: f64,
    ring: Option<f64>,
    /// How surely it is one.
    clear: f32,
}

impl Key {
    /// Its left and right edge as they are seen (client pixels).
    fn left(&self, k: f64) -> f64 {
        self.x - self.half * k
    }

    fn right(&self, k: f64) -> f64 {
        self.x + self.half * k
    }
}

/// How much of a button's outline is there (0 to 1), and how strongly: just inside its rim it is dark, and the rim is
/// lighter by a known step at least, whatever is behind. Only points nearer to its middle than `within` count (a ring
/// covers the rest). `fast`: given up as soon as it cannot be one, and by the nearest pixels where they are small enough.
fn button_there(a: &Area, s: &Shape, (x, y): (f64, f64), within: f64, fast: bool) -> (f32, f32) {
    let k = a.k;
    let (step, deep) = if k < 0.35 { (20.0, -9.0) } else { (30.0, -7.5) };
    let (mut good, mut bad, mut sum) = (0, 0, 0.0);
    for i in 0..EDGE {
        // (in an order that goes round the outline in long steps: a place that is none is given up at once)
        let (ex, ey, nx, ny) = s.edge[i * 13 % EDGE];
        if ex.hypot(ey) > within {
            continue;
        }
        let at = |out: f64| {
            let (px, py) = (x + (ex + nx * out) * k, y + (ey + ny * out) * k);
            if fast && k > SMALL { a.near(px, py) } else { a.tap(px, py) }
        };
        let (dark, rim) = (at(deep), at(-2.0));
        let more = least(rim) - dark[1];
        if is_dark(dark) && more > step {
            good += 1;
            sum += more.min(90.0);
        } else {
            bad += 1;
            if fast && bad > 11 {
                return (0.0, 0.0);
            }
        }
    }
    let n = (good + bad).max(1) as f32;
    (good as f32 / n, sum / n)
}

/// How much of a cap's outline is there (0 to 1), and how strongly: white just inside, and darker by a known step on the
/// rim outside.
fn cap_there(a: &Area, s: &Shape, (x, y): (f64, f64)) -> (f32, f32) {
    let k = a.k;
    let step = if k < 0.35 { 20.0 } else { 30.0 };
    // (never nearer to the edge than a pixel and a bit: there the rim is mixed in)
    let deep = -(3.6f64).max(1.1 / k);
    let (mut good, mut sum) = (0, 0.0);
    for (ex, ey, nx, ny) in &s.edge {
        let at = |out: f64| a.tap(x + (ex + nx * out) * k, y + (ey + ny * out) * k);
        let (white, rim) = (least(at(deep)), least(at(1.6)));
        if white > 200.0 && white - rim > step {
            good += 1;
            sum += (white - rim).min(110.0);
        }
    }
    (good as f32 / EDGE as f32, sum / EDGE as f32)
}

/// The ring round a middle: how much of it is there (0 to 1), and how far it has filled (0 to 1). Dark in its band and
/// lighter on the lines on both sides of it, or, where it has filled, white; white only from the top on, clockwise.
fn ring_there(a: &Area, (x, y): (f64, f64), fast: bool) -> (f32, f64) {
    const TURNS: usize = 45;
    let k = a.k;
    let step = if k < 0.35 { 26.0 } else { 45.0 };
    let at = |turn: f64, r: f64| {
        let (px, py) = (x + turn.sin() * r * k, y - turn.cos() * r * k);
        if fast && k > SMALL { a.near(px, py) } else { a.tap(px, py) }
    };
    let (mut good, mut bad) = (0, 0);
    let mut white = [false; TURNS];
    for n in 0..TURNS {
        let i = n * 11 % TURNS;
        let turn = i as f64 * TAU / TURNS as f64;
        if turn.to_degrees().min(360.0 - turn.to_degrees()) < RING_ARROW {
            continue;
        }
        let band = at(turn, RING_BAND);
        let most = band[0].max(band[1]).max(band[2]);
        if least(band) > 205.0 && least(band) - least(at(turn, RING_REST)) > step * 0.6 {
            white[i] = true;
            good += 1;
        } else if most < 112.0 && least(at(turn, RING_LINES.0)).min(least(at(turn, RING_LINES.1))) - least(band) > step {
            good += 1;
        } else {
            bad += 1;
            if fast && bad > 7 {
                return (0.0, 0.0);
            }
        }
    }
    // the bright part: from the top on without a gap (one turn of it hardly seen is let pass)
    let from = (0..TURNS).find(|i| (*i as f64) * 360.0 / TURNS as f64 >= RING_ARROW).unwrap_or(0);
    let to = (from..TURNS).take_while(|i| (*i as f64) * 360.0 / TURNS as f64 <= 360.0 - RING_ARROW).last().unwrap_or(from);
    let mut end = from;
    while end <= to && white[end] {
        end += 1;
    }
    let strays = (end..=to).filter(|i| white[*i]).count();
    let there = (good as f32 - strays as f32) / (good + bad).max(1) as f32;
    if fast || end == from {
        return (there, 0.0);
    }
    if end > to {
        return (there, 1.0);
    }
    // where it ends, to the degree
    let (mut lit, mut dark) = ((end - 1) as f64 * TAU / TURNS as f64, end as f64 * TAU / TURNS as f64);
    for _ in 0..5 {
        let t = (lit + dark) / 2.0;
        if least(at(t, RING_BAND)) > 150.0 { lit = t } else { dark = t }
    }
    (there, (lit + dark) / 2.0 / TAU)
}

/// Every key and button whose middle is on this line, from the left.
fn keys(a: &Area, mid: f64, (x0, x1): (f64, f64)) -> Vec<Key> {
    let k = a.k;
    let mut all: Vec<Key> = vec![];
    // the keyboard's: white from side to side near their upper and their lower edge, where no letter reaches
    let (from, to) = (x0.max(f64::from(a.at.0)) as i32, x1.min(f64::from(a.at.0 + a.m.w as i32)) as i32);
    let white = |x: i32| {
        let x = f64::from(x) + 0.5;
        least(a.near(x, mid - 20.5 * k)).max(least(a.near(x, mid + 20.5 * k))) > 205.0
    };
    let mut begun = None;
    for x in from..=to {
        match (x < to && white(x), begun) {
            (true, None) => begun = Some(x),
            (false, Some(b)) => {
                #[cfg(test)]
                if std::env::var_os("HINTS_WHY").is_some() && x - b > 5 {
                    println!("   white from {b} to {x}");
                }
                begun = None;
                let half = f64::from(x - b) / 2.0 / k;
                if (CAPS.0..=CAPS.1).contains(&half)
                    && let Some(key) = cap(a, (f64::from(b), f64::from(x)), mid)
                {
                    all.push(key);
                }
            }
            _ => {}
        }
    }
    // the pad's: looked for at every place along the line, by a few pixels first
    let mut best: Vec<(f64, f64, Kind, f32)> = vec![];
    // (the line may lie a pixel or so off their middles; where a pixel is a large part of them, half of one matters)
    let lines: &[f64] = if k < 0.35 { &[0.0, -0.55, 0.55, -1.1, 1.1] } else { &[0.0, -2.4, 2.4] };
    let lines: Vec<f64> = lines.iter().map(|v| mid + if k < 0.35 { *v } else { (v * k).abs().max(1.1).copysign(*v) * f64::from(u8::from(*v != 0.0)) }).collect();
    let step = if k > SMALL { (1.6 * k).max(1.0) } else { 0.6 };
    let mut x = x0 + 26.0 * k;
    while x < x1 - 26.0 * k {
        for (kind, probes) in [
            (Kind::Round, [(-30.5, 0.0, 1.18), (30.5, 0.0, 1.18), (0.0, -30.5, 1.18), (0.0, 30.5, 1.18)]),
            (Kind::Tall, [(-17.5, 0.0, 1.37), (17.5, 0.0, 1.37), (0.0, -31.0, 1.21), (0.0, 33.0, 1.2)]),
            (Kind::Wide, [(-33.5, -10.0, 1.19), (33.5, -10.0, 1.19), (-21.0, 20.0, 1.4), (21.0, 20.0, 1.4)]),
        ] {
            // (four places between the sign and the rim: dark, and lighter on the rim right outside; one may fail)
            let dark = |(u, v, _): &(f64, f64, f64)| is_dark(a.near(x + u * k, mid + v * k));
            let rim = |(u, v, out): &(f64, f64, f64)| {
                let more = if *v == 0.0 || u.abs() < 1.0 { (u * out, v * out) } else { (u * out, *v) };
                least(a.tap(x + more.0 * k, mid + more.1 * k)) - a.near(x + u * k, mid + v * k)[1] > 14.0
            };
            #[cfg(test)]
            if std::env::var_os("HINTS_WHY").is_some() && k < 0.3 && probes.iter().filter(|p| dark(p)).count() >= 3 {
                let there = button_there(a, &Shape::button(kind), (x, mid), f64::MAX, false);
                println!("   {kind:?} at {x:.1}: dark {}, rims {}, there {there:.2?}", probes.iter().filter(|p| dark(p)).count(), probes.iter().filter(|p| rim(p)).count());
            }
            if probes.iter().filter(|p| dark(p)).count() >= 3 && probes.iter().filter(|p| rim(p)).count() >= 3 {
                for y in lines.iter().copied() {
                    let (there, strong) = button_there(a, &Shape::button(kind), (x, y), f64::MAX, true);
                    if there > 0.72 {
                        best.push((x, y, kind, there * strong));
                        break;
                    }
                }
            }
        }
        x += step;
    }
    // (a ring's button too, by its ring: where the ring is clearest, and nothing clearer near by)
    let mut rings: Vec<(f64, f64, f32)> = vec![];
    let mut x = x0 + 26.0 * k;
    while x < x1 - 26.0 * k {
        // (its band to the right, to the left and below: dark or white, and lighter outside it)
        let part = |(dx, dy): &(f64, f64)| {
            let band = a.near(x + dx * RING_BAND * k, mid + dy * RING_BAND * k);
            let most = band[0].max(band[1]).max(band[2]);
            if most > 118.0 && least(band) < 195.0 { None } else { Some((least(band), dx * RING_LINES.1 * k, dy * RING_LINES.1 * k)) }
        };
        let lined = |(band, dx, dy): &(f32, f64, f64)| *band >= 195.0 || least(a.tap(x + dx, mid + dy)) - band > 26.0;
        // (two of them: at one the bright part may just end)
        if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0)].iter().filter_map(part).filter(lined).count() >= 2 {
            for y in lines.iter().copied() {
                let there = ring_there(a, (x, y), true).0;
                if there > 0.75 {
                    match rings.last_mut() {
                        Some(r) if x - r.0 < 40.0 * k => {
                            if there > r.2 {
                                *r = (x, y, there);
                            }
                        }
                        _ => rings.push((x, y, there)),
                    }
                    break;
                }
            }
        }
        x += step;
    }
    for (x, y, _) in rings {
        if let Some(key) = ringed(a, (x, y)) {
            all.retain(|q| (q.x - key.x).abs() > 40.0 * k);
            all.push(key);
        }
    }
    best.sort_by(|a, b| b.3.total_cmp(&a.3));
    for (x, y, kind, _) in best {
        if all.iter().any(|q| (q.x - x).abs() < (q.half + 26.0) * k) {
            continue;
        }
        let shape = Shape::button(kind);
        let (x, y) = settle((x, y), k, |p| button_there(a, &shape, p, f64::MAX, false).1);
        let (there, strong) = button_there(a, &shape, (x, y), f64::MAX, false);
        if there > 0.8 && (y - mid).abs() < 5.0 * k + 1.0 {
            all.push(Key { kind, x, y, half: shape.reach().0, shape, ring: None, clear: there * strong / 90.0 });
        }
    }
    all.sort_by(|a, b| a.x.total_cmp(&b.x));
    all
}

/// The place near `from` where `there` is most: by half pixels, then by quarters.
fn settle(from: (f64, f64), k: f64, there: impl Fn((f64, f64)) -> f32) -> (f64, f64) {
    let (mut p, mut most) = (from, there(from));
    for step in [(2.0 * k).max(0.8), 0.5, 0.25] {
        for _ in 0..5 {
            let was = most;
            for (dx, dy) in [(-step, 0.0), (step, 0.0), (0.0, -step), (0.0, step)] {
                let q = (p.0 + dx, p.1 + dy);
                let t = there(q);
                if t > most {
                    (p, most) = (q, t);
                }
            }
            if most <= was {
                break;
            }
        }
    }
    p
}

/// The button in a ring about here.
fn ringed(a: &Area, at: (f64, f64)) -> Option<Key> {
    let k = a.k;
    // (the ring's own middle: where its lines stand out most, all round, however far it has filled: what is filled lies
    // to one side, and says nothing about the middle)
    let clear = |(x, y): (f64, f64)| {
        (0..24)
            .map(|i| {
                let t = (f64::from(i) + 0.5) * TAU / 24.0;
                let v = |r: f64| least(a.tap(x + t.sin() * r * k, y - t.cos() * r * k));
                let (line, band) = (v(RING_LINES.1), v(RING_BAND));
                let band = if band > 150.0 { 80.0 } else { (line - v(44.0)).clamp(-60.0, 120.0) };
                band + (line - v(52.5)).clamp(-40.0, 40.0) + (v(RING_LINES.0) - v(29.5)).clamp(-40.0, 60.0)
            })
            .sum::<f32>()
    };
    let p = settle(at, k, clear);
    let (there, value) = ring_there(a, p, false);
    #[cfg(test)]
    if std::env::var_os("HINTS_WHY").is_some() {
        println!("   ring at {at:.1?}: settled {p:.1?}, there {there:.2}, value {value:.2}");
    }
    if there < 0.82 || (p.0 - at.0).abs() > 6.0 * k + 1.0 || (p.1 - at.1).abs() > 6.0 * k + 1.0 {
        return None;
    }
    // which button: dark all round close to the ring, or only a part of it with its own sides
    let round = (0..24).filter(|i| {
        let t = f64::from(*i) * TAU / 24.0;
        is_dark(a.tap(p.0 + t.sin() * 28.5 * k, p.1 - t.cos() * 28.5 * k))
    });
    let round = round.count() as f32 / 24.0;
    let sides = Shape::button(Kind::Tall);
    let at_sides = settle(p, k, |q| if (q.0 - p.0).abs().max((q.1 - p.1).abs()) > 1.1 { 0.0 } else { button_there(a, &sides, q, 29.0, false).1 });
    let (tall, _) = button_there(a, &sides, at_sides, 29.0, false);
    let (kind, sure) = if tall > 0.7 && round < 0.95 { (Kind::Tall, tall) } else { (Kind::Round, round) };
    #[cfg(test)]
    if std::env::var_os("HINTS_WHY").is_some() {
        println!("   its button: tall {tall:.2}, round {round:.2}");
    }
    let shape = Shape::button(kind);
    (sure > 0.7).then(|| Key { kind, x: p.0, y: p.1, half: shape.reach().0, shape, ring: Some(value), clear: 1.0 + there })
}

/// The cap that is white from `x0` to `x1` near its upper and lower edge: its edges to a part of a pixel.
fn cap(a: &Area, (x0, x1): (f64, f64), mid: f64) -> Option<Key> {
    let k = a.k;
    // from a point inside outwards to where the white ends: half way from the white to the darkest right after it
    let edge = |x: f64, y: f64, dx: f64, dy: f64| -> Option<f64> {
        let v = |t: f64| least(a.tap(x + dx * t, y + dy * t));
        // (from where it is white: the line may lie a pixel off its middle)
        let from = [0.0, -0.5, -1.0, -1.5].into_iter().find(|t| v(*t) >= 205.0)?;
        let inside = v(from);
        let far = (12.0 * k).max(4.0);
        let mut t = from;
        while v(t) > inside - 24.0 {
            t += 0.5;
            if t > far {
                return None;
            }
        }
        let rim = (0..=4).map(|i| v(t + f64::from(i) * 0.5)).fold(255.0, f32::min);
        let half = (inside + rim) / 2.0;
        let mut u = (t - 1.0).max(from);
        while v(u) > half && u < t + 2.0 {
            u += 0.125;
        }
        Some(u)
    };
    let middle = |mut v: Vec<f64>| -> Option<f64> {
        v.sort_by(f64::total_cmp);
        (v.len() >= 2).then(|| v[v.len() / 2])
    };
    let lines = [-17.0, -12.0, -6.0, 6.0, 12.0, 17.0];
    let left = middle(lines.iter().filter_map(|v| edge(x0 + 4.0 * k, mid + v * k, -1.0, 0.0)).collect())?;
    let right = middle(lines.iter().filter_map(|v| edge(x1 - 4.0 * k, mid + v * k, 1.0, 0.0)).collect())?;
    let (left, right) = (x0 + 4.0 * k - left, x1 - 4.0 * k + right);
    let (x, half) = ((left + right) / 2.0, (right - left) / 2.0 / k);
    let places: Vec<f64> = (0..5).map(|i| left + (right - left) * (0.24 + 0.13 * f64::from(i))).collect();
    #[cfg(test)]
    if std::env::var_os("HINTS_WHY").is_some() {
        let v = |x: f64, y: f64| least(a.tap(x, y)).round();
        println!("   cap? {x0} to {x1}, line {mid:.1}: left {left:.1}, right {right:.1}; up {:?} of {:?}; down {:?} of {:?}", places.iter().map(|x| edge(*x, mid - 20.0 * k, 0.0, -1.0)).collect::<Vec<_>>(), places.iter().map(|x| v(*x, mid - 20.0 * k)).collect::<Vec<_>>(), places.iter().map(|x| edge(*x, mid + 20.0 * k, 0.0, 1.0)).collect::<Vec<_>>(), places.iter().map(|x| v(*x, mid + 20.0 * k)).collect::<Vec<_>>());
    }
    let up = middle(places.iter().filter_map(|x| edge(*x, mid - 20.0 * k, 0.0, -1.0)).collect())?;
    let down = middle(places.iter().filter_map(|x| edge(*x, mid + 20.0 * k, 0.0, 1.0)).collect())?;
    let y = ((mid - 20.0 * k - up) + (mid + 20.0 * k + down)) / 2.0;
    let high = (40.0 * k + up + down) / 2.0 / k;
    if (high - CAP.0).abs() > 4.5 + 0.8 / k || half < CAPS.0 || (y - mid).abs() > 5.0 * k + 1.0 {
        #[cfg(test)]
        if std::env::var_os("HINTS_WHY").is_some() {
            println!("   no cap {x0} to {x1}: middle {x:.1} {y:.1} (line {mid:.1}), half {half:.1}, high {high:.1}");
        }
        return None;
    }
    // (as high as the game's own pictures of keys have it, unless it is clearly seen to be otherwise)
    let high = if (high - CAP.0).abs() < 1.0 + 0.4 / k { CAP.0 } else { high };
    #[cfg(test)]
    if std::env::var_os("HINTS_WHY").is_some() {
        println!("   cap {x0} to {x1}: middle {x:.1} {y:.1}, half {half:.1}, high {high:.1}, there {:?}", cap_there(a, &Shape::cap(half, high), (x, y)));
    }
    let shape = Rc::new(Shape::cap(half, high));
    let (there, strong) = cap_there(a, &shape, (x, y));
    (there > 0.8).then_some(Key { kind: Kind::Cap, shape, x, y, half, ring: None, clear: there * strong / 90.0 })
}

/// How much of each pixel something covers, in a box of the game's picture.
#[derive(Clone, Debug, Default)]
struct Ink {
    at: (i32, i32),
    w: usize,
    h: usize,
    cover: Vec<u8>,
    colour: [f32; 3],
}

/// The letter or the sign on a key: what differs from the key's own ground there, as a share of the way to its colour.
fn figure(a: &Area, key: &Key) -> Ink {
    let (k, s) = (a.k, &key.shape);
    let within = if key.ring.is_some() { 30.0 } else { f64::MAX };
    // the key's ground as it is seen: the middle one of its points just inside the outline
    let mut seen: Vec<[f32; 3]> =
        s.edge.iter().filter(|e| e.0.hypot(e.1) < within + 8.0).map(|(x, y, nx, ny)| a.tap(key.x + (x - nx * 7.5) * k, key.y + (y - ny * 7.5) * k)).collect();
    seen.sort_by(|p, q| p[1].total_cmp(&q[1]));
    let ground = seen.get(seen.len() / 2).copied().unwrap_or(DARK);
    let (across, up, down) = s.reach();
    let (x0, x1) = ((key.x - across * k).floor() as i32, (key.x + across * k).ceil() as i32);
    let (y0, y1) = ((key.y - up * k).floor() as i32, (key.y + down * k).ceil() as i32);
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    // (kept off the edge: there it is the rim that differs)
    let clear = if key.kind == Kind::Cap { -3.0 - 0.6 / k } else { -RIM.2 - 2.0 - 0.6 / k };
    let mut off = vec![[0f32; 3]; w * h];
    let mut most = 0f32;
    for (i, off) in off.iter_mut().enumerate() {
        let (x, y) = (x0 + (i % w) as i32, y0 + (i / w) as i32);
        let (u, v) = ((f64::from(x) + 0.5 - key.x) / k, (f64::from(y) + 0.5 - key.y) / k);
        if u.hypot(v) < within && s.outside(u, v) < clear {
            let c = a.near(f64::from(x), f64::from(y));
            *off = [0, 1, 2].map(|i| c[i] - ground[i]);
            most = most.max(off.iter().map(|d| d.abs()).sum());
        }
    }
    // its colour: that of the pixels it covers whole
    let (mut sum, mut n) = ([0f32; 3], 0f32);
    for d in off.iter().filter(|d| d.iter().map(|d| d.abs()).sum::<f32>() > 0.85 * most) {
        (0..3).for_each(|i| sum[i] += d[i]);
        n += 1.0;
    }
    let to = sum.map(|s| s / n.max(1.0));
    let long = to.iter().map(|t| t * t).sum::<f32>().max(1.0);
    let cover = if most < 150.0 {
        vec![0; w * h]
    } else {
        off.iter().map(|d| (((d[0] * to[0] + d[1] * to[1] + d[2] * to[2]) / long - 0.08) / 0.88).clamp(0.0, 1.0)).map(|s| (s * 255.0) as u8).collect()
    };
    let colour = [0, 1, 2].map(|i| (ground[i] + to[i]).clamp(0.0, 255.0));
    Ink { at: (x0, y0), w, h, cover, colour }
}

/// The words between `x0` and `x1` on the row's middle line, and how much of them stands over a dark world (0 to 1: over a
/// light one they are not told as well); none where they cannot be told from what is behind them.
fn words(a: &Area, (x0, x1): (f64, f64), mid: f64, least_wide: f64) -> Option<(Ink, f32)> {
    let k = a.k;
    let (bx, by) = ((x0.floor() as i32).max(a.at.0), ((mid - WORDS_HALF * k).floor() as i32).max(a.at.1));
    let (ex, ey) = ((x1.ceil() as i32).min(a.at.0 + a.m.w as i32), ((mid + WORDS_HALF * k).ceil() as i32).min(a.at.1 + a.m.h as i32));
    if f64::from(ex - bx) < least_wide * k || f64::from(ey - by) < 56.0 * k {
        return None;
    }
    let (w, h) = ((ex - bx) as usize, (ey - by) as usize);
    // the least of red, green and blue (white has none less), and how far a pixel is from grey
    let (mut lit, mut hue) = (vec![0u8; w * h], vec![0u8; w * h]);
    for y in 0..h {
        let from = ((by - a.at.1) as usize + y) * a.m.w + (bx - a.at.0) as usize;
        for (x, px) in a.m.data[from * a.m.c..(from + w) * a.m.c].chunks_exact(a.m.c).enumerate() {
            let low = px[0].min(px[1]).min(px[2]);
            lit[y * w + x] = low;
            hue[y * w + x] = px[0].max(px[1]).max(px[2]) - low;
        }
    }
    // what is behind: the picture without what is thinner than the letters' strokes; and the lightest of that near by
    let mut behind = lit.clone();
    let r = (4.6 * k).ceil() as usize;
    spread(&mut behind, w, h, r, u8::min, 255);
    spread(&mut behind, w, h, r, u8::max, 0);
    let mut light = behind.clone();
    spread(&mut light, w, h, (9.0 * k).ceil() as usize, u8::max, 0);
    let share = |i: usize| ((f32::from(lit[i]) - f32::from(behind[i]) - 10.0) / (WORDS - f32::from(behind[i]) - 10.0).max(12.0)).clamp(0.0, 1.0);
    let mut cover: Vec<u8> = (0..w * h).map(|i| (share(i) * 255.0) as u8).collect();
    // sure: nearly the words' white, lighter than all that is broad near it. The rest counts only next to a sure one: a
    // letter's edge; not a light thing of the world, nor the ground between two letters' dark lines.
    let own = |i: usize| lit[i].abs_diff(WORDS as u8) <= WHITE_WITHIN && (lit[i] + hue[i].min(255 - lit[i])).abs_diff(WORDS as u8) <= WHITE_WITHIN;
    let sure: Vec<bool> = (0..w * h)
        .map(|i| {
            let clear = cover[i] > 140 && u16::from(lit[i]) >= u16::from(light[i]) + 10;
            if light[i] < LIGHT {
                clear && hue[i] < 46
            } else {
                // (and thinner than a letter's stroke may be: a wide white is the world's)
                (own(i) && behind[i] < WORDS as u8 - WHITE_WITHIN) || (clear && hue[i] < 20 && f32::from(behind[i]) < LINE_THERE * f32::from(light[i]))
            }
        })
        .collect();
    // over a light world: how much of a pixel beside a sure one is the letter's, by the pixel on its other side
    for i in (0..w * h).filter(|i| light[*i] >= LIGHT) {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let at = |dx: i32, dy: i32| {
            let (x, y) = (x + dx, y + dy);
            (x >= 0 && y >= 0 && x < w as i32 && y < h as i32).then(|| y as usize * w + x as usize)
        };
        let line = 0.62 * f32::from(light[i]);
        if sure[i] {
            cover[i] = (255.0 * (1.0 - (WORDS - f32::from(lit[i])).max(0.0) / (WORDS - line))) as u8;
            continue;
        }
        let part = |ways: &[(i32, i32)]| {
            let (mut sum, mut n) = (0.0, 0);
            for (dx, dy) in ways {
                if at(-dx, -dy).is_some_and(|c| sure[c]) {
                    // (at the box's own edge there is none beyond: then it is the world)
                    let ground = at(*dx, *dy).map_or(f32::from(lit[i]), |o| if sure[o] { line } else { f32::from(lit[o]) }).min(WORDS - 12.0);
                    sum += ((f32::from(lit[i]) - ground) / (WORDS - ground)).clamp(0.0, 1.0);
                    n += 1;
                }
            }
            (n > 0).then(|| sum / n as f32)
        };
        let share = part(&[(1, 0), (-1, 0), (0, 1), (0, -1)]).or_else(|| part(&[(1, 1), (-1, 1), (1, -1), (-1, -1)])).unwrap_or(0.0);
        cover[i] = (share * 255.0) as u8;
    }
    let mut kept = sure.clone();
    for more in [0u8, 80] {
        let was = kept.clone();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if !was[i] && cover[i] > more && (more == 0 || light[i] < LIGHT) {
                    kept[i] = (x > 0 && was[i - 1]) || (x + 1 < w && was[i + 1]) || (y > 0 && was[i - w]) || (y + 1 < h && was[i + w]);
                    kept[i] |= light[i] >= LIGHT;
                }
            }
        }
    }
    let loose = (0..w * h).filter(|i| !kept[*i] && cover[*i] > 90 && light[*i] < LIGHT).count();
    let strong = sure.iter().filter(|s| **s).count();
    (0..w * h).filter(|i| !kept[*i]).for_each(|i| cover[i] = 0);
    let (dropped, broken) = off_the_line(&mut cover, w, h, k);
    // they end at the first gap wider than any between two of them: what comes then is the next hint, its key not found
    let some: Vec<bool> = (0..w).map(|x| (0..h).any(|y| cover[y * w + x] > 110)).collect();
    if let Some(first) = some.iter().position(|s| *s) {
        let mut last = first;
        for (x, s) in some.iter().enumerate().skip(first) {
            if *s {
                last = x;
            } else if (x - last) as f64 > GAP * k {
                (0..h).for_each(|y| cover[y * w + x..(y + 1) * w].fill(0));
                break;
            }
        }
    }
    // the words' own box: it lies evenly about the row's middle line (the game sets it so)
    let (mut left, mut right, mut top, mut foot) = (w, 0, h, 0);
    for i in (0..w * h).filter(|i| cover[*i] > 110) {
        (left, right) = (left.min(i % w), right.max(i % w + 1));
        (top, foot) = (top.min(i / w), foot.max(i / w + 1));
    }
    if right <= left {
        #[cfg(test)]
        if std::env::var_os("HINTS_WHY").is_some() {
            println!("   words at {bx}: none; sure {strong}, loose {loose}, dropped {dropped}");
        }
        return None;
    }
    let off = f64::from(by) + (top + foot) as f64 / 2.0 - mid;
    let (wide, high) = ((right - left) as f64 / k, (foot - top) as f64 / k);
    #[cfg(test)]
    if std::env::var_os("HINTS_WHY").is_some() {
        println!(
            "   words at {bx}+{left}: off {:.1} of {:.1} px, wide {wide:.0}, high {high:.0}, sure {strong} for {:.0}, loose {loose} dropped {dropped}, broken {broken:.2}",
            off.abs(),
            3.0 * k + 1.0,
            1.6 * wide * k * k
        );
    }
    if off.abs() > 3.0 * k + 1.0 || wide < least_wide || high < 18.0 || (strong as f64) < 1.6 * wide * k * k || (loose + dropped) as f64 > LOOSE * strong as f64 {
        return None;
    }
    // (in pieces, or over a world as white as they are: not to be read)
    let mut over = [0usize; 3];
    for y in top..foot {
        for i in y * w + left..y * w + right {
            over[0] += 1;
            over[1] += usize::from(light[i] < LIGHT);
            over[2] += usize::from(light[i] > WORDS as u8 - WHITE_WITHIN - 3);
        }
    }
    if broken > BROKEN || over[2] * 8 > over[0] {
        return None;
    }
    // (nor while the row still comes or goes: its words are not at their full white yet)
    let mut lights = [0usize; 256];
    (0..w * h).filter(|i| cover[*i] > 200).for_each(|i| lights[usize::from(lit[i])] += 1);
    let few = lights.iter().sum::<usize>() / 12;
    let (mut n, mut most) = (0, 255);
    while most > 0 && n + lights[most] <= few {
        n += lights[most];
        most -= 1;
    }
    // (thin letters never quite get there where a pixel is a large part of a stroke; what was read a little too early is put
    // right by the next look: see Word::with)
    if (most as f32) < WORDS - if k < 0.35 { 40.0 } else if k < 0.4 { 12.0 } else { 4.0 } {
        return None;
    }
    let (from, to) = (left.saturating_sub(2), (right + 2).min(w));
    let cut: Vec<u8> = (0..h).flat_map(|y| cover[y * w + from..y * w + to].to_vec()).collect();
    Some((Ink { at: (bx + from as i32, by), w: to - from, h, cover: cut, colour: [WORDS; 3] }, over[1] as f32 / over[0] as f32))
}

/// Takes away the parts that hang together and touch the box's edge (letters never do), and specks; says how many pixels of
/// what was clearly there went, and how much of what is left is in small pieces (0 to 1).
fn off_the_line(cover: &mut [u8], w: usize, h: usize, k: f64) -> (usize, f64) {
    let mut of = vec![0u32; w * h];
    let mut all: Vec<(usize, bool)> = vec![];
    let mut todo = vec![];
    for first in 0..w * h {
        if of[first] != 0 || cover[first] < 60 {
            continue;
        }
        all.push((0, false));
        let id = all.len() as u32;
        of[first] = id;
        todo.push(first);
        while let Some(i) = todo.pop() {
            let (x, y) = (i % w, i / w);
            let one = all.last_mut().unwrap();
            one.0 += usize::from(cover[i]);
            one.1 |= x == 0 || y == 0 || x + 1 == w || y + 1 == h;
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let n = ny * w + nx;
                    if of[n] == 0 && cover[n] >= 60 {
                        of[n] = id;
                        todo.push(n);
                    }
                }
            }
        }
    }
    // (in square units: the dot of an i is 38, an l 210)
    let large = |id: u32| all[id as usize - 1].0 as f64 / 255.0 / k / k;
    let mut gone = 0;
    for (i, id) in of.iter().enumerate() {
        if *id != 0 && (all[*id as usize - 1].1 || large(*id) < 20.0) {
            gone += usize::from(cover[i] > 128);
            cover[i] = 0;
        }
    }
    let (mut small, mut whole) = (0.0, 1e-6);
    for id in (1..=all.len() as u32).filter(|id| !all[*id as usize - 1].1 && large(*id) >= 20.0) {
        whole += large(id);
        small += if large(id) < 110.0 { large(id) } else { 0.0 };
    }
    (gone, small / whole)
}

/// Where ink stands: how much in each square of a grid laid from a corner on (`across` by `down` squares of this size).
fn grid(ink: &Ink, (x, y): (f64, f64), (across, down): (usize, usize), square: f64) -> Vec<u8> {
    let mut sums = vec![0f32; across * down];
    for i in (0..ink.w * ink.h).filter(|i| ink.cover[*i] > 24) {
        let u = (f64::from(ink.at.0) + (i % ink.w) as f64 + 0.5 - x) / square - 0.5;
        let v = (f64::from(ink.at.1) + (i / ink.w) as f64 + 0.5 - y) / square - 0.5;
        let (gx, gy) = (u.floor(), v.floor());
        let (fx, fy) = ((u - gx) as f32, (v - gy) as f32);
        for (dx, dy, share) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            let (cx, cy) = (gx as i32 + dx, gy as i32 + dy);
            if cx >= 0 && cy >= 0 && (cx as usize) < across && (cy as usize) < down {
                sums[cy as usize * across + cx as usize] += share * f32::from(ink.cover[i]);
            }
        }
    }
    let most = sums.iter().copied().fold(1.0, f32::max);
    sums.iter().map(|s| (s * 255.0 / most) as u8).collect()
}

/// One hint as it is found: its key (or two that are pressed together), and its words.
struct One {
    keys: Vec<(Key, Ink)>,
    /// The keys by their letters or signs.
    sign: Vec<u8>,
    words: Rc<Ink>,
}

impl One {
    /// Some of the pixels its words cover whole (client pixels).
    fn whole(&self, k: f64) -> Vec<(i32, i32)> {
        self.words.whole(k).into_iter().map(|(x, y)| (self.words.at.0 + x as i32, self.words.at.1 + y as i32)).collect()
    }
}

/// A row as it is found: its middle line (client pixels) and its hints.
struct Found {
    mid: f64,
    hints: Vec<One>,
}

/// The words of a hint as they were read before, by the hint's keys.
struct Word {
    kinds: Vec<Kind>,
    sign: Vec<u8>,
    k: f64,
    /// Where the last key's middle and the row's middle line were (client pixels): a row stands at a few places only, and
    /// at the same one its words' edges lie the same to a part of a pixel. And their box's corner from there.
    home: (f64, f64),
    from: (f64, f64),
    ink: Rc<Ink>,
    /// Pixels they cover whole.
    whole: Vec<(u32, u32)>,
    /// How much of them stood over a dark world, and how many looks agreed on them.
    clear: f32,
    looks: u32,
    /// The second of the looks at them, until the third.
    second: Option<Ink>,
    /// Taken over from another place, since they could not be read here: their edges may lie a little otherwise.
    lent: bool,
}

/// So many looks have to agree on a hint's words before they are not read again; so much of them has to stand over a dark
/// world for a look to count; and so many hints are remembered.
const AGREED: u32 = 3;
const CLEAR: f32 = 0.8;
const REMEMBERED: usize = 32;
/// At so many places at most each (a row stands at four: under the panel, and under one, two or three cards).
const PLACES: usize = 6;

/// Whether words stand where they cover these pixels whole (client pixels): there it is their white, whatever the world
/// is.
fn white_stands(a: &Area, whole: impl Iterator<Item = (i32, i32)>) -> bool {
    let (least_lit, most_hue) = if a.k < 0.35 { (165.0, 60.0) } else { (222.0, 20.0) };
    let (mut good, mut all) = (0, 0);
    for (x, y) in whole {
        let c = a.near(f64::from(x), f64::from(y));
        let (low, high) = (least(c), c[0].max(c[1]).max(c[2]));
        good += usize::from(low >= least_lit && high - low <= most_hue && high <= WORDS + 7.0);
        all += 1;
    }
    all >= 6 && good * 100 >= all * 93
}

impl Ink {
    /// How much of each pixel of another box it covers.
    fn boxed(&self, at: (i32, i32), (w, h): (usize, usize)) -> Vec<u8> {
        let (dx, dy) = (at.0 - self.at.0, at.1 - self.at.1);
        let of = |i: usize| ((i % w) as i32 + dx, (i / w) as i32 + dy);
        let there = |(x, y): (i32, i32)| x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h;
        (0..w * h).map(of).map(|(x, y)| if there((x, y)) { self.cover[y as usize * self.w + x as usize] } else { 0 }).collect()
    }

    /// Some of the pixels it covers whole, from its own corner.
    fn whole(&self, k: f64) -> Vec<(u32, u32)> {
        let least = if k < 0.35 { 205 } else { 250 };
        let all: Vec<usize> = (0..self.w * self.h).filter(|i| self.cover[*i] >= least).collect();
        all.iter().step_by((all.len() / 90).max(1)).map(|i| ((i % self.w) as u32, (i / self.w) as u32)).collect()
    }
}

impl Word {
    fn of(ink: Ink, clear: f32, kinds: Vec<Kind>, sign: Vec<u8>, k: f64, (x, mid): (f64, f64)) -> Word {
        let whole = ink.whole(k);
        let from = (f64::from(ink.at.0) - x, f64::from(ink.at.1) - mid);
        Word { kinds, sign, k, home: (x, mid), from, ink: Rc::new(ink), whole, clear, looks: 1, second: None, lent: false }
    }

    /// Whether they were read with the key and the row's middle line here (these are measured to a quarter of a pixel).
    fn at_home(&self, (x, mid): (f64, f64)) -> bool {
        (self.home.0 - x).abs() < 0.45 && (self.home.1 - mid).abs() < 0.45
    }

    /// Where their box stands with the key and the row's middle line here (whole pixels).
    fn place(&self, place: (f64, f64)) -> (i32, i32) {
        if self.at_home(place) { self.ink.at } else { ((self.from.0 + place.0).round() as i32, (self.from.1 + place.1).round() as i32) }
    }

    /// Whether they stand there.
    fn holds(&self, a: &Area, (x, y): (i32, i32)) -> bool {
        white_stands(a, self.whole.iter().map(|(dx, dy)| (x + *dx as i32, y + *dy as i32)))
    }

    /// Takes another look at the same words in the same place. From the third on they are what two of three looks have: a
    /// light thing of the world that passes behind them is in one of them only, and so is a gap where such a thing made a
    /// letter unreadable. False where the letters' edges lie otherwise, or where they were seen fainter before (the row was
    /// still on its way), or without a part of them: then nothing is taken.
    fn with(&mut self, ink: Ink) -> bool {
        let (at, size) = around(&self.ink, &ink);
        let (mut more, mut less, mut all) = (0u32, 0u32, 1u32);
        let (mut whole, mut had) = (0u32, 0u32);
        for (has, other) in self.ink.boxed(at, size).into_iter().zip(ink.boxed(at, size)) {
            all += u32::from(has);
            more += u32::from(has.saturating_sub(other));
            less += u32::from(other.saturating_sub(has));
            if other >= 250 {
                (whole, had) = (whole + 1, had + u32::from(has));
            }
        }
        if more.min(less) * 16 > all || had < whole * 242 {
            return false;
        }
        self.looks += 1;
        let Some(second) = self.second.take() else {
            self.second = (self.looks < AGREED).then_some(ink);
            return true;
        };
        let (at, size) = around(&self.ink, &second);
        let first = self.ink.boxed(at, size);
        let cover: Vec<u8> = first.iter().zip(second.boxed(at, size)).zip(ink.boxed(at, size)).map(|((a, b), c)| (*a).max(b).min((*a).min(b).max(c))).collect();
        if cover != first {
            self.ink = Rc::new(Ink { at, w: size.0, h: size.1, cover, colour: ink.colour });
            self.whole = self.ink.whole(self.k);
            self.from = (f64::from(at.0) - self.home.0, f64::from(at.1) - self.home.1);
        }
        true
    }
}

/// The box around two of them.
fn around(a: &Ink, b: &Ink) -> ((i32, i32), (usize, usize)) {
    let at = (a.at.0.min(b.at.0), a.at.1.min(b.at.1));
    let end = ((a.at.0 + a.w as i32).max(b.at.0 + b.w as i32), (a.at.1 + a.h as i32).max(b.at.1 + b.h as i32));
    (at, ((end.0 - at.0) as usize, (end.1 - at.1) as usize))
}

/// The row of hints as it was read look by look: what a hint's words are is remembered by its key, so that they need to be
/// told from the world only once, and from then on only to be seen to stand there.
#[derive(Default)]
pub struct Row {
    known: Vec<Word>,
    /// How often a picture was read whole.
    #[cfg(test)]
    reads: usize,
    last: Option<(Found, (f64, f64), (f64, f64, f64, f64), Rc<Hints>)>,
}

impl Row {
    /// The row in this picture (see `lift`). Asked at every look while a notice stands; a row that stands as it stood
    /// costs next to nothing.
    pub fn look(&mut self, m: &Mat, at: (i32, i32), p: &Place, corner: (f64, f64), under: (f64, f64, f64, f64)) -> Option<Rc<Hints>> {
        let a = Area { m, at, k: p.k };
        if let Some((found, was, under_was, hints)) = &mut self.last
            && *under_was == under
            && (was.0 - corner.0).abs() < 0.5
            && (was.1 - corner.1).abs() < 0.5
            && hints.k == p.k
            && let Some(ring) = found.stands(&a)
        {
            if ring != hints.ring {
                let mut now = (**hints).clone();
                now.ring = ring;
                now.rgba = now.with_ring(ring.unwrap_or(0.0));
                *hints = Rc::new(now);
            }
            return Some(hints.clone());
        }
        self.last = None;
        #[cfg(test)]
        {
            self.reads += 1;
        }
        let found = read(&a, corner, under, &mut self.known)?;
        let hints = Rc::new(found.draw(p.k));
        // (looked at anew, not only seen to stand, until every hint's words are agreed on)
        let agreed = found.hints.iter().all(|h| self.known.iter().any(|w| Rc::ptr_eq(&w.ink, &h.words) && w.looks >= AGREED));
        if agreed {
            self.last = Some((found, corner, under, hints.clone()));
        }
        Some(hints)
    }
}

/// The row of hints under a notice, by this one picture alone. `at`: the corner of the part of the game's picture that is
/// given; `corner`: the notice's own corner on the game's picture (client pixels); `under`: the box the row may stand in,
/// units from that corner (left, top, right, bottom), ring included (136 units high; higher: its place in it is looked
/// for). None where there is no row, or where it cannot be told from the world.
#[cfg_attr(not(test), allow(dead_code))]
pub fn lift(m: &Mat, at: (i32, i32), p: &Place, corner: (f64, f64), under: (f64, f64, f64, f64)) -> Option<Hints> {
    read(&Area { m, at, k: p.k }, corner, under, &mut vec![]).map(|f| f.draw(p.k))
}

/// Finds the row: its keys first, then each one's words.
fn read(a: &Area, corner: (f64, f64), under: (f64, f64, f64, f64), known: &mut Vec<Word>) -> Option<Found> {
    let k = a.k;
    let (x0, x1) = (corner.0 + under.0 * k, corner.0 + under.2 * k);
    let (first, last) = (under.1 + RING, (under.3 - RING).max(under.1 + RING));
    let (mut found, mut line, mut v) = (vec![], 0.0, first);
    if last - first < 14.0 {
        // (where the notice's corner says; or up to two pixels off, as it is measured)
        let thought = corner.1 + (first + last) / 2.0 * k;
        for off in [0.0, -2.0, 2.0] {
            line = thought + off;
            found = keys(a, line, (x0, x1));
            if let Some(y) = found.iter().max_by(|p, q| p.clear.total_cmp(&q.clear)).map(|q| q.y) {
                // (what stood on the edge of being seen there is seen on the row's own line)
                if (y - line).abs() > 0.6 {
                    let again = keys(a, y, (x0, x1));
                    if again.len() >= found.len() {
                        (found, line) = (again, y);
                    }
                }
                break;
            }
        }
    } else {
        while v <= last {
            let some = keys(a, corner.1 + v * k, (x0, x1));
            if some.iter().map(|q| q.clear).sum::<f32>() > found.iter().map(|q: &Key| q.clear).sum::<f32>() {
                (found, line) = (some, corner.1 + v * k);
            }
            v += 3.0;
        }
    }
    #[cfg(test)]
    if std::env::var_os("HINTS_WHY").is_some() {
        println!("   line {line:.1}, keys {:?}", found.iter().map(|q| (q.kind, (q.x * 10.0).round() / 10.0, (q.y * 10.0).round() / 10.0, q.half.round(), q.ring, q.clear)).collect::<Vec<_>>());
    }
    if found.is_empty() {
        return None;
    }
    // (the row's middle line: the keys')
    let mut ys: Vec<f64> = found.iter().map(|q| q.y).collect();
    ys.sort_by(f64::total_cmp);
    let mid = if (ys[ys.len() / 2] - line).abs() < 6.0 * k + 1.0 { ys[ys.len() / 2] } else { line };
    found.retain(|q| (q.y - mid).abs() < 2.0 * k + 1.0);

    // each hint: its key (or two with a plus between), and its words right after it, up to the next hint
    let mut groups: Vec<Vec<Key>> = vec![];
    for q in found {
        match groups.last_mut() {
            Some(g) if q.left(k) - g.last().unwrap().right(k) < 92.0 * k => g.push(q),
            _ => groups.push(vec![q]),
        }
    }
    let ends: Vec<f64> = (0..groups.len()).map(|i| groups.get(i + 1).map_or(x1 + 6.0 * k, |g| g[0].left(k) - 34.0 * k)).collect();
    let mut hints: Vec<One> = vec![];
    for (group, to) in groups.into_iter().zip(ends) {
        let keys: Vec<(Key, Ink)> = group
            .into_iter()
            .map(|q| {
                let ink = figure(a, &q);
                (q, ink)
            })
            .collect();
        let kinds: Vec<Kind> = keys.iter().map(|q| q.0.kind).collect();
        let sign = sign_of(&keys, k);
        // (round a button with a ring the words begin beside the ring: the bright part of it is as white as they are)
        let beside = (47.5 * k).min(50.0 * k - 1.0);
        let (x, right) = keys.last().map(|q| (q.0.x, if q.0.ring.is_some() { q.0.x + beside } else { q.0.right(k) })).unwrap();
        if let Some(words) = words_of(a, known, (kinds, &sign), (x, right, to), mid) {
            hints.push(One { keys, sign, words });
        }
    }
    (!hints.is_empty()).then_some(Found { mid, hints })
}

/// Keys by their letters or signs: where the ink on them stands.
fn sign_of(keys: &[(Key, Ink)], k: f64) -> Vec<u8> {
    keys.iter().flat_map(|(q, ink)| grid(ink, (q.x - q.half.min(60.0) * k, q.y - 40.0 * k), (12, 8), 10.0 * k)).collect()
}

/// A hint's words: read from the picture, or, where they are known already and stand there, the known ones. `x`, `right`:
/// the last key's middle and its right edge; `to`: how far the words may reach.
fn words_of(a: &Area, known: &mut Vec<Word>, (kinds, sign): (Vec<Kind>, &[u8]), (x, right, to): (f64, f64, f64), mid: f64) -> Option<Rc<Ink>> {
    let k = a.k;
    let place = (x, mid);
    let mine: Vec<usize> = (0..known.len()).filter(|i| known[*i].k == k && known[*i].kinds == kinds && same_keys(&known[*i].sign, sign)).collect();
    let here = mine.iter().copied().find(|i| known[*i].at_home(place));
    let stands = |w: &Word| w.holds(a, w.place(place));
    if let Some(i) = here
        && known[i].looks >= AGREED
        && !known[i].lent
        && stands(&known[i])
    {
        return Some(known[i].ink.clone());
    }
    // (they begin right after their key: 6 units after its picture's edge, which is wider than the key by up to 22)
    let fresh = words(a, (right + 4.0 * k, to), mid, 26.0).filter(|(ink, _)| f64::from(ink.at.0) + 2.0 - right < 44.0 * k);
    // where they are not told from the world, or not well: those that were, at this place or at another, if they stand
    if fresh.as_ref().is_none_or(|f| f.1 < CLEAR)
        && let Some(i) = here.into_iter().chain(mine.iter().copied()).find(|i| known[*i].clear >= CLEAR && stands(&known[*i]))
    {
        if Some(i) == here {
            known[i].looks += 1;
            return Some(known[i].ink.clone());
        }
        let ink = Rc::new(Ink { at: known[i].place(place), ..(*known[i].ink).clone() });
        let w = &known[i];
        let lent = Word { home: place, ink, lent: true, looks: 1, second: None, kinds, sign: w.sign.clone(), whole: w.whole.clone(), ..*w };
        return Some(keep(known, here, &mine, lent));
    }
    let (ink, clear) = fresh?;
    // (looked at here before: what both looks have; or this one, where it says something else or was seen more clearly)
    if let Some(i) = here
        && !known[i].lent
        && (clear < known[i].clear + 0.1 || known[i].clear >= CLEAR)
        && stands(&known[i])
        && known[i].with(ink.clone())
    {
        return Some(known[i].ink.clone());
    }
    Some(keep(known, here, &mine, Word::of(ink, clear, kinds, sign.to_vec(), k, place)))
}

/// Remembers a hint's words: instead of those that were read at the same place (`here`), or, where there are several of
/// the same keys (`mine`), of the least seen of them.
fn keep(known: &mut Vec<Word>, here: Option<usize>, mine: &[usize], word: Word) -> Rc<Ink> {
    let ink = word.ink.clone();
    let least = mine.iter().copied().min_by_key(|i| known[*i].looks).filter(|_| mine.len() >= PLACES);
    if let Some(i) = here.or(least) {
        known[i] = word;
    } else {
        if known.len() >= REMEMBERED {
            known.remove(0);
        }
        known.push(word);
    }
    ink
}

impl Found {
    /// Whether the row stands in this picture as it stood: its keys' outlines and its words' white are where they were.
    /// Then how far its ring is.
    fn stands(&self, a: &Area) -> Option<Option<f64>> {
        let mut ring = None;
        for one in &self.hints {
            for (q, _) in &one.keys {
                let there = match (q.kind, q.ring) {
                    (_, Some(_)) => {
                        let (there, value) = ring_there(a, (q.x, q.y), false);
                        ring = Some(value);
                        there
                    }
                    (Kind::Cap, _) => cap_there(a, &q.shape, (q.x, q.y)).0,
                    // (a ring that has come round it since: to be read anew)
                    _ if ring_there(a, (q.x, q.y), false).0 > 0.6 => 0.0,
                    _ => button_there(a, &q.shape, (q.x, q.y), f64::MAX, false).0,
                };
                if there < 0.75 {
                    return None;
                }
            }
            if !white_stands(a, one.whole(a.k).into_iter()) {
                return None;
            }
        }
        Some(ring)
    }

    /// The row made again: a box round all of it, with room for the ring and the words' shadow.
    fn draw(&self, k: f64) -> Hints {
        let (hints, mid) = (&self.hints, self.mid);
        let ring = hints.iter().flat_map(|h| &h.keys).find_map(|(q, _)| q.ring.map(|r| (q.x, q.y, r)));
        let left = hints.iter().map(|h| h.keys[0].0.left(k)).fold(f64::MAX, f64::min) - 6.0 * k - 2.0;
        let right = hints.iter().map(|h| f64::from(h.words.at.0) + h.words.w as f64).fold(f64::MIN, f64::max) + 4.0 * k + 2.0;
        let (left, right) = ring.map_or((left, right), |r| (left.min(r.0 - RING * k - 1.0), right.max(r.0 + RING * k + 1.0)));
        let half = if ring.is_some() { RING } else { 45.0 };
        let (bx, by) = (left.floor() as i32, (mid - half * k).floor() as i32 - 1);
        let (w, h) = ((right.ceil() as i32 - bx) as usize, ((mid + half * k).ceil() as i32 + 1 - by) as usize);
        let mut sheet = Sheet { at: (bx, by), w, h, px: vec![[0.0; 4]; w * h] };
        let mut signs = vec![];
        for one in hints {
            sheet.words(&one.words, k);
            for pair in one.keys.windows(2) {
                sheet.words(&plus(((pair[0].0.right(k) + pair[1].0.left(k)) / 2.0, mid), k), k);
            }
            for (q, ink) in &one.keys {
                sheet.key(q, ink, k);
            }
            let first = &one.keys[0].0;
            signs.push(Sign {
                kinds: one.keys.iter().map(|q| q.0.kind).collect(),
                keys: one.sign.clone(),
                words: grid(&one.words, (first.x, mid - 45.0 * k), (56, 9), 10.0 * k),
            });
        }
        let plain = sheet.done();
        let mut row = Hints {
            at: (bx, by),
            size: (w, h),
            rgba: vec![],
            ring: ring.map(|r| r.2),
            count: hints.len(),
            plain,
            middle: ring.map_or((0.0, 0.0), |r| (r.0 - f64::from(bx), r.1 - f64::from(by))),
            k,
            signs,
            stands: Rc::new(Stands {
                keys: hints.iter().flat_map(|h| &h.keys).map(|(q, _)| (q.kind, q.shape.clone(), (q.x, q.y))).collect(),
                words: hints.iter().map(|h| h.whole(k)).collect(),
            }),
        };
        row.rgba = row.with_ring(row.ring.unwrap_or(0.0));
        row
    }
}

/// The plus between two buttons, its middle here.
fn plus((x, y): (f64, f64), k: f64) -> Ink {
    let half = (PLUS.0 * k).ceil() as i32 + 1;
    let at = (x.floor() as i32 - half, y.floor() as i32 - half);
    let w = 2 * half as usize + 1;
    let cover = (0..w * w)
        .map(|i| {
            let (u, v) = ((f64::from(at.0) + (i % w) as f64 + 0.5 - x).abs(), (f64::from(at.1) + (i / w) as f64 + 0.5 - y).abs());
            let arm = |along: f64, off: f64| inside(along - PLUS.0 * k) * inside(off - PLUS.1 * k);
            (arm(u, v).max(arm(v, u)) * 255.0) as u8
        })
        .collect();
    Ink { at, w, h: w, cover, colour: [WORDS; 3] }
}

/// How much of a pixel lies inside an edge its middle is `d` pixels outside of.
fn inside(d: f64) -> f32 {
    (0.5 - d).clamp(0.0, 1.0) as f32
}

/// What is drawn on: red, green, blue times the cover, and the cover.
struct Sheet {
    at: (i32, i32),
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

fn over(px: &mut [f32; 4], colour: [f32; 3], cover: f32) {
    for i in 0..3 {
        px[i] = px[i] * (1.0 - cover) + colour[i] * cover;
    }
    px[3] = px[3] * (1.0 - cover) + cover;
}

impl Sheet {
    fn at(&mut self, x: i32, y: i32) -> Option<&mut [f32; 4]> {
        let (x, y) = (x - self.at.0, y - self.at.1);
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h).then(|| &mut self.px[y as usize * self.w + x as usize])
    }

    /// Words with the game's dark line round them and their shadow.
    fn words(&mut self, ink: &Ink, k: f64) {
        let room = ((WORDS_SHADOW.2 * k).ceil() as usize).max((WORDS_LINE.1 * k).ceil() as usize) + 1;
        let (w, h) = (ink.w + 2 * room, ink.h + 2 * room);
        let mut own = vec![0u8; w * h];
        for y in 0..ink.h {
            own[(y + room) * w + room..(y + room) * w + room + ink.w].copy_from_slice(&ink.cover[y * ink.w..(y + 1) * ink.w]);
        }
        // (the line reaches a part of a pixel further than so many whole ones)
        let (whole, part) = ((WORDS_LINE.1 * k).floor() as usize, (WORDS_LINE.1 * k).fract() as f32);
        let (mut near, mut far) = (own.clone(), own.clone());
        spread(&mut near, w, h, whole, u8::max, 0);
        spread(&mut far, w, h, whole + 1, u8::max, 0);
        let (sx, sy) = (WORDS_SHADOW.1 * k, WORDS_SHADOW.2 * k);
        let (ix, iy, fx, fy) = (sx.floor() as usize, sy.floor() as usize, sx.fract() as f32, sy.fract() as f32);
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if far[i] == 0 && (y < iy || x < ix) {
                    continue;
                }
                let from = |dx: usize, dy: usize| if x >= dx && y >= dy { f32::from(own[(y - dy) * w + x - dx]) } else { 0.0 };
                let shadow = (from(ix, iy) * (1.0 - fx) + from(ix + 1, iy) * fx) * (1.0 - fy) + (from(ix, iy + 1) * (1.0 - fx) + from(ix + 1, iy + 1) * fx) * fy;
                let line = f32::from(near[i]) * (1.0 - part) + f32::from(far[i]) * part;
                let dark = 1.0 - (1.0 - WORDS_LINE.0 * line / 255.0) * (1.0 - WORDS_SHADOW.0 * shadow / 255.0);
                if dark > 0.004
                    && let Some(px) = self.at(ink.at.0 + x as i32 - room as i32, ink.at.1 + y as i32 - room as i32)
                {
                    over(px, [0.0; 3], dark);
                    over(px, ink.colour, f32::from(own[i]) / 255.0);
                }
            }
        }
    }

    fn key(&mut self, q: &Key, ink: &Ink, k: f64) {
        let s = &q.shape;
        let (across, up, down) = s.reach();
        let room = CAP_RIM.0 + 1.0 / k;
        let (x0, x1) = ((q.x - (across + room) * k).floor() as i32, (q.x + (across + room) * k).ceil() as i32);
        let (y0, y1) = ((q.y - (up + room) * k).floor() as i32, (q.y + (down + room) * k).ceil() as i32);
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v) = ((f64::from(x) + 0.5 - q.x) / k, (f64::from(y) + 0.5 - q.y) / k);
                // (a ring covers what is further out)
                if q.ring.is_some() && u.hypot(v) > 36.0 {
                    continue;
                }
                let d = s.outside(u, v);
                if d > room {
                    continue;
                }
                let (ix, iy) = (x - ink.at.0, y - ink.at.1);
                let has = ix >= 0 && iy >= 0 && (ix as usize) < ink.w && (iy as usize) < ink.h;
                let sign = if has { f32::from(ink.cover[iy as usize * ink.w + ix as usize]) / 255.0 } else { 0.0 };
                let Some(px) = self.at(x, y) else { continue };
                if q.kind == Kind::Cap {
                    let body = inside(d * k);
                    over(px, [0.0; 3], CAP_RIM.1 * (inside((d - CAP_RIM.0) * k) - body).max(0.0));
                    let all = CAP.2 * (1.0 - sign) + sign;
                    let c = [0, 1, 2].map(|i| (255.0 * CAP.2 * (1.0 - sign) + DARK[i] * sign) / all);
                    over(px, c, all * body);
                } else {
                    let (body, fill) = (inside(d * k), inside((d + RIM.2) * k));
                    over(px, RIM.0, RIM.1 * (body - fill).max(0.0));
                    let all = BUTTON_COVERS * (1.0 - sign) + sign;
                    let c = [0, 1, 2].map(|i| (DARK[i] * BUTTON_COVERS * (1.0 - sign) + ink.colour[i] * sign) / all);
                    over(px, c, all * fill);
                }
            }
        }
    }

    fn done(&self) -> Vec<u8> {
        self.px.iter().flat_map(|p| [byte(p[0]), byte(p[1]), byte(p[2]), byte(p[3] * 255.0)]).collect()
    }
}

/// The ring, filled to `value` (0 to 1), over a picture: its dark track between two light lines with a soft shadow, the
/// white part from the top on, clockwise, and the arrow that points at the button from the top.
fn draw_ring(rgba: &mut [u8], (w, h): (usize, usize), (mx, my): (f64, f64), k: f64, value: f64) {
    static ARROW: OnceLock<[Shape; 2]> = OnceLock::new();
    let arrow = ARROW.get_or_init(|| [Shape::hull(&[(14.4, -51.0, 3.0), (0.0, -31.2, 3.0)]), Shape::hull(&[(12.6, -49.4, 0.6), (0.0, -33.6, 0.6)])]);
    let turn_to = value.clamp(0.0, 1.0) * TAU;
    let (x0, x1) = ((mx - RING * k).floor().max(0.0) as usize, ((mx + RING * k).ceil().max(0.0) as usize).min(w));
    let (y0, y1) = ((my - RING * k).floor().max(0.0) as usize, ((my + RING * k).ceil().max(0.0) as usize).min(h));
    // (a band from `r0` to `r1` out, by the pixel)
    let band = |r: f64, r0: f64, r1: f64| inside((r - r1) * k) * inside((r0 - r) * k);
    for y in y0..y1 {
        for x in x0..x1 {
            let (u, v) = ((x as f64 + 0.5 - mx) / k, (y as f64 + 0.5 - my) / k);
            let r = u.hypot(v);
            if !(22.0..60.0).contains(&r) {
                continue;
            }
            let i = (y * w + x) * 4;
            let was = &mut rgba[i..i + 4];
            let mut px = [f32::from(was[0]), f32::from(was[1]), f32::from(was[2]), f32::from(was[3]) / 255.0];
            // its soft shadow: under its outer edge, and from its inner edge's top inwards
            let low = (0.5 + v / r / 2.0) as f32;
            let soft = if r > 49.0 { 0.11 * low * (1.0 - (r - 50.0).max(0.0) / 8.0).max(0.0) as f32 } else { 0.0 };
            let soft = if r < 33.0 { 0.13 * (1.0 - low) * (1.0 - (31.0 - r).max(0.0) / 7.0).max(0.0) as f32 } else { soft };
            if soft > 0.0 {
                over(&mut px, [0.0; 3], soft);
            }
            over(&mut px, [0.0; 3], 0.672 * band(r, 34.8, 46.6));
            over(&mut px, [221.0; 3], 0.80 * band(r, 31.9, 35.2));
            over(&mut px, [221.0; 3], 0.80 * band(r, 46.2, 49.5));
            if turn_to > 0.0 {
                let turn = u.atan2(-v).rem_euclid(TAU);
                // (its two ends: straight across the band; the first one is the top itself)
                let ends = if value >= 1.0 { 1.0 } else { inside((turn - turn_to) * r * k) * (1.0 - inside(turn * r * k)).max(if turn > 0.1 { 1.0 } else { 0.0 }) };
                over(&mut px, WHITE, band(r, 33.6, 43.7) * ends);
            }
            if v < -24.0 && u.abs() < 20.0 {
                over(&mut px, DARK, 0.80 * inside(arrow[0].outside(u, v) * k));
                over(&mut px, WHITE, inside(arrow[1].outside(u, v) * k));
            }
            was.copy_from_slice(&[byte(px[0]), byte(px[1]), byte(px[2]), byte(px[3] * 255.0)]);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::rows::write_png;
    use serde_json::Value;
    use std::path::Path;

    /// Letters as strokes: straight ones from here to there, and round ones (middle, how far out, and how much of the
    /// right side is open), in units from the word's left end and its middle line.
    enum Stroke {
        Line((f64, f64), (f64, f64)),
        Round((f64, f64), f64, f64),
    }

    fn strokes(word: &str) -> (Vec<Stroke>, f64) {
        use Stroke::{Line, Round};
        let (mut all, mut x) = (vec![], 3.0);
        for c in word.chars() {
            let (some, wide) = match c {
                'l' => (vec![Line((x, -16.5), (x, 16.5))], 0.0),
                'i' => (vec![Line((x, -6.0), (x, 16.5)), Line((x, -16.0), (x, -15.5))], 0.0),
                'o' => (vec![Round((x + 11.0, 5.5), 11.0, 0.0)], 22.0),
                'C' => (vec![Round((x + 16.0, 0.0), 16.5, 0.9)], 28.0),
                'V' => (vec![Line((x, -16.5), (x + 13.0, 16.5)), Line((x + 26.0, -16.5), (x + 13.0, 16.5))], 26.0),
                'N' => (vec![Line((x, -14.0), (x, 14.0)), Line((x, -14.0), (x + 18.0, 14.0)), Line((x + 18.0, 14.0), (x + 18.0, -14.0))], 18.0),
                'P' => (vec![Line((x, -14.0), (x, 14.0)), Round((x + 5.0, -6.0), 8.0, 0.0)], 13.0),
                _ => panic!("no such letter: {c}"),
            };
            all.extend(some);
            x += wide + 13.0;
        }
        (all, x - 10.0)
    }

    /// The word's ink, its left end and its middle line here (client pixels).
    fn letters(word: &str, (x, mid): (f64, f64), k: f64, colour: [f32; 3], fat: f64) -> Ink {
        let (all, wide) = strokes(word);
        let at = (x.floor() as i32 - 2, (mid - 24.0 * k).floor() as i32);
        let (w, h) = ((wide * k) as usize + 5, (48.0 * k) as usize + 2);
        let off = |s: &Stroke, u: f64, v: f64| match s {
            Stroke::Line(a, b) => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let on = (((u - a.0) * dx + (v - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                (u - a.0 - on * dx).hypot(v - a.1 - on * dy) - fat
            }
            Stroke::Round(m, r, open) => {
                let (dx, dy) = (u - m.0, v - m.1);
                if dy.atan2(dx).abs() < *open { 9.0 } else { (dx.hypot(dy) - r).abs() - fat }
            }
        };
        let cover = (0..w * h)
            .map(|i| {
                let (u, v) = ((f64::from(at.0) + (i % w) as f64 + 0.5 - x) / k, (f64::from(at.1) + (i / w) as f64 + 0.5 - mid) / k);
                byte(all.iter().map(|s| inside(off(s, u, v) * k)).fold(0.0, f32::max) * 255.0)
            })
            .collect();
        Ink { at, w, h, cover, colour }
    }

    /// A hint to draw: its words, its keys (what they are, half a cap's width, what is on them) and its ring.
    #[derive(Clone, Copy)]
    struct Say<'a>(&'a str, &'a [(Kind, f64, &'a str)], Option<f64>);

    /// A row of hints drawn from numbers with its right end and its middle line here, its letters' strokes so thick.
    fn drawn(k: f64, (right, mid): (f64, f64), says: &[Say], fat: f64) -> Hints {
        let mut hints = vec![];
        let mut x = right;
        for Say(word, all, ring) in says.iter().rev() {
            x -= strokes(word).1 * k;
            let words = Rc::new(letters(word, (x, mid), k, [WORDS; 3], fat));
            x -= 6.0 * k;
            let mut keys = vec![];
            for (n, (kind, half, say)) in all.iter().enumerate().rev() {
                let wide = if *kind == Kind::Cap { (2.0 * half + 6.4).max(72.0) } else { 96.0 };
                x -= wide * k;
                let middle = x + wide / 2.0 * k;
                let (shape, colour) = if *kind == Kind::Cap { (Rc::new(Shape::cap(*half, 25.6)), DARK) } else { (Shape::button(*kind), WHITE) };
                let sign = letters(say, (middle - strokes(say).1 / 2.0 * k, mid), k, colour, 3.0);
                keys.insert(0, (Key { kind: *kind, half: shape.reach().0, shape, x: middle, y: mid, ring: *ring, clear: 1.0 }, sign));
                // (a plus between two of them: their middles are 133.8 apart)
                x -= if n > 0 { 37.8 * k } else { 0.0 };
            }
            hints.insert(0, One { sign: sign_of(&keys, k), keys, words });
            x -= 50.0 * k;
        }
        Found { mid, hints }.draw(k)
    }

    /// A part of a world with a row on it.
    #[derive(Clone, Copy)]
    struct Scene<'a> {
        size: (i32, i32),
        ground: &'a str,
        seed: u32,
        says: &'a [Say<'a>],
        /// How much of its full strength it has, how far down from its place it is (units), how thick its strokes are, and
        /// a light post behind it (two pixels wide, from here).
        strong: f32,
        down: f64,
        fat: f64,
        post: Option<i32>,
    }

    impl<'a> Scene<'a> {
        fn of(size: (i32, i32), ground: &'a str, seed: u32, says: &'a [Say<'a>]) -> Scene<'a> {
            Scene { size, ground, seed, says, strong: 1.0, down: 0.0, fat: 3.0, post: None }
        }

        /// As `lift` gets it, and what it should find.
        fn draw(&self) -> (Mat, (i32, i32), Place, Option<Hints>) {
            use crate::rows::tests::{mat, meadow, world};
            let p = Place::of(self.size.0, self.size.1);
            let k = p.k;
            let at = ((p.left - 125.0 * k) as i32, (p.top + 540.0 * k) as i32);
            let (w, h) = ((1090.0 * k) as usize, (200.0 * k) as usize);
            let mut pic = match self.ground {
                "calm" => world(w, h, 60.0),
                "bright" => world(w, h, 185.0),
                "light" => world(w, h, 214.0).iter().enumerate().map(|(i, c)| if i % 3 == 0 { *c } else { c * 1.0 + 30.0 }).collect(),
                _ => meadow(w, h, k, self.seed),
            };
            if let Some(post) = self.post {
                for y in 0..h {
                    pic[(y * w + (post - at.0) as usize) * 3..][..6].fill(230.0);
                }
            }
            let place = (p.left + 940.3 * k, p.top + (592.0 + 45.0 + self.down) * k + 0.3 * f64::from(self.seed % 3));
            let row = (!self.says.is_empty()).then(|| drawn(k, place, self.says, self.fat));
            if let Some(row) = &row {
                for (i, c) in row.rgba.chunks_exact(4).enumerate() {
                    let (x, y) = (row.at.0 - at.0 + (i % row.size.0) as i32, row.at.1 - at.1 + (i / row.size.0) as i32);
                    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                        let to = &mut pic[(y as usize * w + x as usize) * 3..][..3];
                        (0..3).for_each(|n| to[n] = to[n] * (1.0 - self.strong * f32::from(c[3]) / 255.0) + self.strong * f32::from(c[n]));
                    }
                }
            }
            (mat(&pic, w, h), at, p, row)
        }
    }

    const KEYS: [Say; 2] = [Say("Clo", &[(Kind::Cap, 25.6, "N")], None), Say("Vil", &[(Kind::Cap, 25.6, "P")], None)];
    const PAD: [Say; 2] = [Say("Clo", &[(Kind::Round, 0.0, "N")], None), Say("Vil", &[(Kind::Round, 0.0, "P")], None)];

    /// For other tests: two hints with a key each, their right end and their middle line here.
    pub fn two_keys(k: f64, at: (f64, f64)) -> Hints {
        drawn(k, at, &KEYS, 3.0)
    }

    const SIZES: [(i32, i32); 4] = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];

    fn look(m: &Mat, at: (i32, i32), p: &Place) -> Option<Hints> {
        lift(m, at, p, (p.left + 0.4, p.top - 0.3), (-116.0, 592.0 - 23.0, 945.0, 592.0 + 113.0))
    }

    /// How far two rows are from each other over a dark and over a light ground, over what either covers (levels).
    fn apart(a: &Hints, b: &Hints) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        let at = |h: &Hints, x: i32, y: i32| {
            let (x, y) = (x - h.at.0, y - h.at.1);
            let has = x >= 0 && y >= 0 && (x as usize) < h.size.0 && (y as usize) < h.size.1;
            if has { [0, 1, 2, 3].map(|n| f32::from(h.rgba[(y as usize * h.size.0 + x as usize) * 4 + n])) } else { [0.0; 4] }
        };
        for y in a.at.1.min(b.at.1)..(a.at.1 + a.size.1 as i32).max(b.at.1 + b.size.1 as i32) {
            for x in a.at.0.min(b.at.0)..(a.at.0 + a.size.0 as i32).max(b.at.0 + b.size.0 as i32) {
                let (p, q) = (at(a, x, y), at(b, x, y));
                if p[3] > 8.0 || q[3] > 8.0 {
                    n += 1.0;
                    for ground in [30.0, 190.0] {
                        sum += (0..3).map(|n| (p[n] - q[n] + ground * (q[3] - p[3]) / 255.0).abs()).sum::<f32>() / 6.0;
                    }
                }
            }
        }
        sum / f32::max(n, 1.0)
    }

    /// Rows drawn here are found, whole, in their place, with the ring as far as it is, over any world, at any size.
    #[test]
    fn rows_drawn_from_numbers_are_lifted_as_they_were_drawn() {
        let mut wrong = vec![];
        let rows: [([Kind; 2], &[Option<f64>]); 4] = [
            ([Kind::Cap, Kind::Cap], &[None]),
            ([Kind::Round, Kind::Round], &[None, Some(0.0), Some(0.1), Some(0.25), Some(0.4), Some(0.55), Some(0.7), Some(0.85), Some(0.93), Some(1.0)]),
            ([Kind::Wide, Kind::Tall], &[None, Some(0.0), Some(0.4), Some(0.75), Some(1.0)]),
            ([Kind::Tall, Kind::Wide], &[None]),
        ];
        for size in SIZES {
            for ground in ["calm", "bright", "light", "busy"] {
                for (kinds, rings) in rows {
                    for (n, ring) in rings.iter().enumerate() {
                        let (close, view) = ([(kinds[0], 25.6, "N")], [(kinds[1], 25.6, "P")]);
                        let (m, at, p, row) = Scene::of(size, ground, n as u32 + size.0 as u32, &[Say("Clo", &close, None), Say("Vil", &view, *ring)]).draw();
                        let (row, name) = (row.unwrap(), format!("{} high, {ground}, {kinds:?}, ring {ring:?}", size.1));
                        if std::env::var_os("HINTS_WHY").is_some() {
                            println!("== {name}");
                        }
                        let Some(found) = look(&m, at, &p) else {
                            wrong.push(format!("{name}: not found"));
                            continue;
                        };
                        let ring_right = match (found.ring, ring) {
                            (None, None) => true,
                            (Some(f), Some(r)) => (f - r).abs() < 0.03,
                            _ => false,
                        };
                        let off = apart(&found, &row);
                        if found.count != 2 || !ring_right || off > 14.0 || !found.within(&row) && found.k > 0.3 {
                            wrong.push(format!("{name}: {} hints, ring {:?}, {off:.1} levels off", found.count, found.ring));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// How strong the words of the one row are where those of the other are whole (0 to 1).
    fn strength(found: &Hints, row: &Hints) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        for (i, c) in row.plain.chunks_exact(4).enumerate().filter(|(_, c)| c.iter().all(|c| *c >= 244) && c[0] == 245) {
            let (x, y) = (row.at.0 + (i % row.size.0) as i32 - found.at.0, row.at.1 + (i / row.size.0) as i32 - found.at.1);
            if x >= 0 && y >= 0 && (x as usize) < found.size.0 && (y as usize) < found.size.1 {
                sum += f32::from(found.plain[(y as usize * found.size.0 + x as usize) * 4 + 1]) / 245.0;
            }
            n += 1.0;
            assert!(c[3] == 255);
        }
        sum / f32::max(n, 1.0)
    }

    /// A row fades in while its notice still moves, and looks fall into that. Once it stands, its words are as strong as
    /// the game's, notice after notice, whatever was remembered of the looks on the way; and it is not read again and
    /// again: only seen to stand.
    #[test]
    fn a_row_that_came_up_is_as_strong_as_the_games_and_is_not_read_again() {
        for size in SIZES {
            for ground in ["calm", "busy", "bright"] {
                for (kinds, says) in [("keys", &KEYS), ("pad", &PAD)] {
                    let mut rows = Row::default();
                    let stands = Scene::of(size, ground, size.0 as u32, says);
                    let see = |rows: &mut Row, (m, at, p, _): &(Mat, (i32, i32), Place, Option<Hints>), down: f64| rows.look(m, *at, p, (p.left, p.top + down * p.k), (-116.0, 569.0, 945.0, 705.0));
                    let whole = stands.draw();
                    let row = whole.3.as_ref().unwrap();
                    for notice in 0..3 {
                        let name = format!("{} high, {ground}, {kinds}, notice {notice}", size.1);
                        // (it comes: every look at another strength and another part of a pixel)
                        for (strong, down) in [(0.62, 11.3), (0.83, 4.4 + 0.7 * f64::from(notice)), (0.93, 1.9), (0.98, 0.6)] {
                            see(&mut rows, &Scene { strong, down, ..stands }.draw(), down);
                        }
                        // (it stands)
                        let settled: Vec<_> = (0..5).map(|_| see(&mut rows, &whole, 0.0)).collect();
                        let reads = rows.reads;
                        let last = settled[4].clone().unwrap_or_else(|| panic!("{name}: not found"));
                        let (strong, off) = (strength(&last, row), apart(&last, row));
                        assert!(last.count == 2 && strong > if size.1 > 800 { 0.985 } else { 0.95 } && off < 12.0, "{name}: {} hints, words {strong:.3} as strong, {off:.1} levels off", last.count);
                        for _ in 0..12 {
                            assert!(see(&mut rows, &whole, 0.0).is_some_and(|h| Rc::ptr_eq(&h, &last)), "{name}: made anew while it stood");
                        }
                        assert_eq!(rows.reads, reads, "{name}: read again while it stood");
                        // (it goes)
                        for (strong, down) in [(0.97, 0.0), (0.4, -0.4)] {
                            see(&mut rows, &Scene { strong, down, ..stands }.draw(), down);
                        }
                    }
                }
            }
        }
    }

    /// Something thin and light that passes behind the words at any one of the first looks takes no letter away for good,
    /// and leaves nothing of itself.
    #[test]
    fn what_passes_behind_the_words_changes_nothing() {
        for size in SIZES {
            let stands = Scene::of(size, "calm", 1, &KEYS);
            let whole = stands.draw();
            let row = whole.3.as_ref().unwrap();
            for look in 0..4 {
                // (behind each of the letters of "Vil" and between them)
                for n in 0..12 {
                    let post = row.at.0 + row.size.0 as i32 - (f64::from(6 + n * 5) * whole.2.k) as i32 - 4;
                    let passes = Scene { post: Some(post), ..stands }.draw();
                    let mut rows = Row::default();
                    let mut last = None;
                    for i in 0..7 {
                        let (m, at, p, _) = if i == look { &passes } else { &whole };
                        last = rows.look(m, *at, p, (p.left, p.top), (-116.0, 569.0, 945.0, 705.0));
                    }
                    let last = last.unwrap();
                    let (strong, off) = (strength(&last, row), apart(&last, row));
                    assert!(last.count == 2 && strong > if size.1 > 800 { 0.985 } else { 0.95 } && off < 4.0, "{} high, a post at {post} at look {look}: words {strong:.3} as strong, {off:.1} levels off", size.1);
                }
            }
        }
    }

    /// Where there is no row, none is found.
    #[test]
    fn a_world_without_hints_has_none() {
        for size in SIZES {
            for (n, ground) in ["calm", "bright", "light", "busy", "busy", "busy", "busy", "busy"].into_iter().enumerate() {
                let (m, at, p, _) = Scene::of(size, ground, n as u32 * 31 + 7, &[]).draw();
                assert!(look(&m, at, &p).is_none(), "{} high, {ground} {n}: a row where there is none", size.1);
            }
        }
    }

    fn read_png(path: &Path) -> Option<(usize, usize, usize, Vec<u8>)> {
        let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().ok()?;
        let mut data = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut data).ok()?;
        Some((i.width as usize, i.height as usize, data.len() / (i.width * i.height) as usize, data))
    }

    /// By hand: how long each part of a look takes (HINTS_IN as below, HINTS_ONLY = names).
    #[test]
    #[ignore = "by hand: needs drawn pictures"]
    fn what_a_look_costs_by_hand() {
        let folder = std::path::PathBuf::from(std::env::var("HINTS_IN").expect("HINTS_IN"));
        let truth: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("truth.json")).unwrap()).unwrap();
        for name in std::env::var("HINTS_ONLY").unwrap().split(',') {
            let e = truth.as_array().unwrap().iter().find(|e| e["name"] == name).unwrap();
            let (w, h, c, data) = read_png(&folder.join("pics").join(format!("{name}.png"))).unwrap();
            let mut m = Mat::new(w, h, 4);
            for i in 0..w * h {
                (0..3).for_each(|n| m.data[i * 4 + 2 - n] = data[i * c + n]);
            }
            let n = |v: &Value| v.as_f64().unwrap();
            let at = (n(&e["part"][0]) as i32, n(&e["part"][1]) as i32);
            let p = Place::of(n(&e["size"][0]) as i32, n(&e["size"][1]) as i32);
            let top = e["hints"].as_array().and_then(|a| a.first()).map_or(592.0, |t| n(&t["y"]));
            let under = (-116.0, top - 23.0, 947.0, top + 113.0);
            let (a, k) = (Area { m: &m, at, k: p.k }, p.k);
            let time = |f: &mut dyn FnMut()| (0..7).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).fold(f64::MAX, f64::min);
            let mid = p.top + (top + 45.0) * k;
            let (x0, x1) = (p.left + under.0 * k, p.left + under.2 * k);
            let scan = time(&mut || drop(std::hint::black_box(keys(&a, mid, (x0, x1)))));
            let whole = time(&mut || drop(std::hint::black_box(read(&a, (p.left, p.top), under, &mut vec![]))));
            let made = read(&a, (p.left, p.top), under, &mut vec![]);
            let draw = made.as_ref().map_or(0.0, |f| time(&mut || drop(std::hint::black_box(f.draw(k)))));
            let mut row = Row::default();
            (0..6).for_each(|_| _ = row.look(&m, at, &p, (p.left, p.top), under));
            let again = time(&mut || drop(std::hint::black_box(row.look(&m, at, &p, (p.left, p.top), under))));
            let alone = made.as_ref().map(|f| f.draw(k));
            let holds = alone.as_ref().map_or(0.0, |h| time(&mut || { std::hint::black_box(h.holds(&m, at)); }));
            println!("{name:<26} keys {scan:.2}, keys and words {whole:.2}, drawing {draw:.2}, a row that stands {again:.3}, holds {holds:.3} ms: {:?}", alone.map(|h| h.holds(&m, at)));
        }
    }

    /// By hand: HINTS_IN = a folder with truth.json and pics\ (drawn pictures of notices over the game's), HINTS_OUT = where
    /// to put pictures of what was made (the game's | ours over dark | over light | over squares), HINTS_ONLY = a part of the
    /// names.
    #[test]
    #[ignore = "by hand: needs drawn pictures"]
    fn hints_in_pictures_by_hand() {
        let folder = std::path::PathBuf::from(std::env::var("HINTS_IN").expect("HINTS_IN"));
        let out = std::env::var("HINTS_OUT").ok().map(std::path::PathBuf::from);
        let only = std::env::var("HINTS_ONLY").unwrap_or_default();
        let truth: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("truth.json")).unwrap()).unwrap();
        let mut sums = std::collections::BTreeMap::<String, [usize; 6]>::new();
        let mut times = std::collections::BTreeMap::<i64, (f64, f64, usize)>::new();
        let mut shaky = 0;
        for e in truth.as_array().unwrap() {
            let name = e["name"].as_str().unwrap();
            if !only.is_empty() && !only.split(',').any(|o| name.contains(o)) {
                continue;
            }
            let Some((w, h, c, data)) = read_png(&folder.join("pics").join(format!("{name}.png"))) else { continue };
            let mut m = Mat::new(w, h, 3);
            for i in 0..w * h {
                (0..3).for_each(|n| m.data[i * 3 + 2 - n] = data[i * c + n]);
            }
            let n = |v: &Value| v.as_f64().unwrap();
            let (pw, ph) = (n(&e["size"][0]) as i32, n(&e["size"][1]) as i32);
            let at = (n(&e["part"][0]) as i32, n(&e["part"][1]) as i32);
            let p = Place::of(pw, ph);
            let corner = (p.left, p.top);
            let cards = e["cards"].as_array().unwrap();
            // (a picture without a notice: looked at as if a panel stood there)
            let last = cards.iter().max_by(|a, b| n(&a["y"]).total_cmp(&n(&b["y"])));
            let strong = last.map_or(1.0, |l| n(&l["strong"]));
            let hints: Vec<&Value> = e["hints"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
            // (the row's place: the drawing's own where it has one, else under the last notice)
            let top = hints.first().map_or(last.map_or(592.0, |l| n(&l["y"]) + n(&l["h"])), |t| n(&t["y"]));
            let right = hints.iter().map(|t| n(&t["x"]) + n(&t["w"])).fold(f64::MIN, f64::max).max(600.0);
            let under = (-116.0, top - 23.0, right + 2.0, top + 113.0);
            let mut found = None;
            let mut fastest = f64::MAX;
            let mut fewest = usize::MAX;
            for (dx, dy) in [(0.7, 1.3), (-0.8, -1.2), (0.4, -0.5), (-0.3, 0.6), (0.0, 0.0)] {
                // (the corner is measured in play, to about a pixel)
                let t = std::time::Instant::now();
                found = lift(&m, at, &p, (corner.0 + dx, corner.1 + dy), under);
                fastest = fastest.min(t.elapsed().as_secs_f64() * 1e3);
                fewest = fewest.min(found.as_ref().map_or(0, |f| f.count));
            }
            let t = times.entry(i64::from(ph)).or_default();
            *t = (t.0 + fastest, t.1.max(fastest), t.2 + 1);
            let kind = format!("{} {}", if name.starts_with("pad") { "pad " } else { "keys" }, if strong > 0.99 { "standing" } else { "coming or going" });
            let sum = sums.entry(kind).or_default();
            sum[0] += 1;
            sum[1] += hints.len();
            let got = found.as_ref().map_or(0, |f| f.count);
            sum[2] += got;
            if fewest < got {
                println!("{name}: only {fewest} of {got} with the corner a little off");
                shaky += 1;
            }
            // wrong: more hints than there are, or one that lies elsewhere
            let (mut wrong, mut far) = (got.saturating_sub(hints.len()), 0.0f64);
            if let Some(f) = &found {
                // (from the first to the last column that is nearly all there somewhere)
                let full: Vec<usize> = (0..f.size.0).filter(|x| (0..f.size.1).any(|y| f.rgba[(y * f.size.0 + x) * 4 + 1] > 150)).collect();
                let (l, r) = (f64::from(f.at.0) + full[0] as f64, f64::from(f.at.0) + *full.last().unwrap() as f64 + 1.0);
                let end = hints.iter().map(|t| corner.0 + (n(&t["x"]) + n(&t["w"])) * p.k).fold(f64::MIN, f64::max);
                let begin = hints.iter().map(|t| corner.0 + n(&t["x"]) * p.k).fold(f64::MAX, f64::min);
                if l < begin - 40.0 * p.k || r > end + 4.0 * p.k + 1.0 {
                    wrong += 1;
                }
                far = (r - end) / p.k;
            }
            // against the row drawn by itself: both over a dark, a middling and a light ground (levels, over what either covers)
            let mut off = None;
            if let (Some(f), Some((aw, ah, 4, alone))) = (&found, read_png(&folder.join("pics").join(format!("{name}-alone.png")))) {
                let (mut d, mut count) = (0.0f64, 0.0f64);
                for i in 0..f.size.0 * f.size.1 {
                    let (x, y) = (f.at.0 - at.0 + (i % f.size.0) as i32, f.at.1 - at.1 + (i / f.size.0) as i32);
                    // (the notice itself reaches a little into the row's box)
                    if x < 0 || y < 0 || x as usize >= aw || y as usize >= ah || f64::from(y + at.1) < corner.1 + (top + 4.0) * p.k {
                        continue;
                    }
                    let t = &alone[(y as usize * aw + x as usize) * 4..][..4];
                    let o = &f.rgba[i * 4..i * 4 + 4];
                    if t[3] > 5 || o[3] > 5 {
                        for g in [25.0, 110.0, 200.0] {
                            let ta = f64::from(t[3]) / 255.0;
                            d += (0..3).map(|n| (g * (1.0 - ta) + f64::from(t[n]) * ta - g * (1.0 - f64::from(o[3]) / 255.0) - f64::from(o[n])).abs()).sum::<f64>() / 9.0;
                        }
                        count += 1.0;
                    }
                }
                off = Some(d / count.max(1.0));
            }
            // (a row without a ring stands in its own picture, and says what it says)
            if let Some(f) = &found
                && (f.holds(&m, at) != f.ring.is_none() || !f.within(f) || !f.same(f))
            {
                println!("{name}: does not hold in its own picture");
            }
            sum[3] += wrong;
            sum[4] += usize::from(got == hints.len());
            sum[5] += usize::from(got == 0 && !hints.is_empty());
            println!(
                "{name:<34} {:<22} hints {} found {got}{} ring {:?} ends {far:+.1} strong {strong:.2} {fastest:.2} ms{}",
                e["ground"].as_str().unwrap_or("").chars().take(22).collect::<String>(),
                hints.len(),
                if wrong > 0 { " WRONG" } else { "" },
                found.as_ref().and_then(|f| f.ring),
                off.map_or(String::new(), |o| format!(" off {o:.1}"))
            );
            if let Some(out) = &out {
                // the game's | ours over dark | ours over light
                let k = p.k;
                let (cx, cy) = ((corner.0 + under.0 * k) as i32, (corner.1 + under.1 * k) as i32);
                let (cw, ch) = (((right + 30.0 - under.0) * k) as usize, (150.0 * k) as usize);
                let mut pic = vec![0u8; cw * ch * 4 * 4];
                for y in 0..ch {
                    for x in 0..cw {
                        let (gx, gy) = (cx + x as i32, cy + y as i32);
                        let (px, py) = (gx - at.0, gy - at.1);
                        let game = if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h { rgb(&m, px, py) } else { [0.0; 3] };
                        let mine = found.as_ref().and_then(|f| {
                            let (fx, fy) = (gx - f.at.0, gy - f.at.1);
                            (fx >= 0 && fy >= 0 && (fx as usize) < f.size.0 && (fy as usize) < f.size.1).then(|| {
                                let i = (fy as usize * f.size.0 + fx as usize) * 4;
                                [0, 1, 2, 3].map(|n| f32::from(f.rgba[i + n]))
                            })
                        });
                        let square = if (x / 9 + y / 9) % 2 == 0 { [52.0, 58.0, 60.0] } else { [196.0, 190.0, 200.0] };
                        for (n, ground) in [None, Some([24.0, 30.0, 40.0]), Some([205.0, 214.0, 190.0]), Some(square)].iter().enumerate() {
                            let c = match (ground, mine) {
                                (None, _) => game,
                                (Some(g), Some(p)) => [0, 1, 2].map(|i| g[i] * (1.0 - p[3] / 255.0) + p[i]),
                                (Some(g), None) => *g,
                            };
                            let i = ((y + n * ch) * cw + x) * 4;
                            pic[i..i + 4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, 255]);
                        }
                    }
                }
                write_png(&out.join(format!("{name}.png")), cw, ch * 4, &pic);
            }
        }
        for (kind, s) in sums {
            println!("{kind}: {} pictures, hints {} found {} wrong {}, all of a row {}, none of a row {}", s[0], s[1], s[2], s[3], s[4], s[5]);
        }
        println!("fewer found with the corner a little off: {shaky}");
        for (h, (sum, most, n)) in times {
            println!("{h} high: {:.2} ms on average, {most:.2} at most ({n})", sum / n as f64);
        }
    }
}
