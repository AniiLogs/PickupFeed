//! What is shown again is put together from pieces: a row, a card, a message, the hints under one. Each is made once at the size
//! it is wanted at, and laid at every step where it is then, in whole pixels of the screen. (All of it made anew at that size at
//! every step, letters would lie otherwise between the pixels each time, and tremble while a row moves.) That is done many times
//! a second while something moves, so it goes by whole numbers.

use crate::rows::{Drawing, Place, resized};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

/// Left, top, right, foot.
pub type Bounds = (f64, f64, f64, f64);

/// Where what is shown goes: the corner it has on the game's own picture comes to stand at `to` there, and from that corner on
/// everything is `by` times as large and as far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goes {
    pub by: f64,
    pub to: (f64, f64),
}

impl Goes {
    /// Where the game has it, as large.
    pub fn as_it_is(p: &Place) -> Goes {
        Goes { by: 1.0, to: (p.left, p.top) }
    }

    /// Where a place on the game's picture comes to be.
    pub fn there(&self, (x, y): (f64, f64), p: &Place) -> (f64, f64) {
        (self.to.0 + (x - p.left) * self.by, self.to.1 + (y - p.top) * self.by)
    }

    /// How far a piece goes from where it was made, if it has moved so far there (the game's pixels). In one, so that what stands
    /// still on the screen does so to the pixel, while the list goes up under it and all of the list comes down.
    fn way(&self, moved: (f64, f64), p: &Place) -> (i32, i32) {
        // (a hair more: where it ends at half a pixel, the last digits don't decide each time anew)
        let whole = |v: f64| (v + 1e-6).round() as i32;
        (whole(self.to.0 - p.left + moved.0 * self.by), whole(self.to.1 - p.top + moved.1 * self.by))
    }
}

/// Another number for something the game says: it keeps it from when it is first seen until it is gone (stage.rs goes by it).
pub fn another() -> u32 {
    static LAST: AtomicU32 = AtomicU32::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

/// What holds all of these boxes, each as far as it is there (0 to 1). One that comes or goes makes it larger or smaller bit by
/// bit: what gives way to it at the picture's edge moves as evenly as everything else.
pub fn holds(all: impl Iterator<Item = (Bounds, f64)>) -> Option<Bounds> {
    let mut all: Vec<(Bounds, f64)> = all.collect();
    if all.is_empty() {
        return None;
    }
    // (how far it goes to one side: from the one that goes least far there on, each further by as much as it is there)
    let mut far = |of: fn(&Bounds) -> f64| {
        all.sort_by(|a, b| of(&a.0).total_cmp(&of(&b.0)));
        all[1..].iter().fold(of(&all[0].0), |far, (b, there)| far + (of(b) - far) * there.clamp(0.0, 1.0))
    };
    Some((-far(|b| -b.0), -far(|b| -b.1), far(|b| b.2), far(|b| b.3)))
}

/// How far the others have made room for something that has come, or is to go (0 to 1), `dt` seconds on.
pub fn roomed(there: f64, gone: bool, dt: f64) -> f64 {
    let (to, by) = (if gone { 0.0 } else { 1.0 }, 1.0 - (-dt / 0.09).exp());
    if (to - there).abs() < 0.004 { to } else { there + (to - there) * by }
}

/// What is not drawn any more while the others still make room for it: each one's box on the game's picture, and how far.
#[derive(Default)]
pub struct Leaving(Vec<(Bounds, f64)>);

impl Leaving {
    pub fn take(&mut self, one: Bounds, there: f64) {
        if there > 0.0 {
            self.0.push((one, there));
        }
    }

    /// `dt` seconds on. (`any`: there are others; else nobody makes room for them.) Whether anything changed.
    pub fn step(&mut self, dt: f64, any: bool) -> bool {
        let before = !self.0.is_empty();
        self.0.iter_mut().for_each(|(_, there)| *there = roomed(*there, true, dt));
        self.0.retain(|l| any && l.1 > 0.0);
        before
    }

    /// From the list's corner on, so many times as large.
    pub fn boxes(&self, p: &Place, by: f64) -> impl Iterator<Item = (Bounds, f64)> {
        self.0.iter().map(move |(b, there)| (((b.0 - p.left) * by, (b.1 - p.top) * by, (b.2 - p.left) * by, (b.3 - p.top) * by), *there))
    }
}

/// A piece at the size it was last wanted at, kept until it is another one (`T`: what it is made from) or to be as large as
/// something else.
pub struct Sized<T>(RefCell<Option<(Rc<T>, f64, (f64, f64), Rc<Drawing>)>>);

impl<T> Default for Sized<T> {
    fn default() -> Sized<T> {
        Sized(RefCell::new(None))
    }
}

/// The pixels of a piece: red, green, blue (already times the cover) and cover.
pub enum Pixels<'a> {
    As(&'a [u8]),
    Own(Vec<u8>),
    Sized(Rc<Drawing>),
}

impl Pixels<'_> {
    fn get(&self) -> &[u8] {
        match self {
            Pixels::As(v) => v,
            Pixels::Own(v) => v,
            Pixels::Sized(d) => &d.rgba,
        }
    }
}

struct Piece<'a> {
    pixels: Pixels<'a>,
    size: (usize, usize),
    at: (i32, i32),
    /// How strongly it shows, of 256.
    much: u32,
}

/// The pieces, from the back to the front.
pub struct Canvas<'a> {
    p: Place,
    goes: Goes,
    pieces: Vec<Piece<'a>>,
}

impl<'a> Canvas<'a> {
    pub fn new(p: &Place, goes: Goes) -> Canvas<'a> {
        Canvas { p: *p, goes, pieces: vec![] }
    }

    /// A piece that was made with its corner `at` on the game's picture and has moved so far from there, over those before it.
    /// `kept`: what it is made from, and where it is kept at the size wanted (none: it is another one at the next step).
    pub fn put<T>(&mut self, pixels: Pixels<'a>, at: (i32, i32), size: (usize, usize), kept: Option<(&Rc<T>, &Sized<T>)>, moved: (f64, f64), strong: f32) {
        let much = (strong.clamp(0.0, 1.0) * 256.0 + 0.5) as u32;
        if much == 0 || size.0 == 0 || size.1 == 0 {
            return;
        }
        let way = self.goes.way(moved, &self.p);
        let (pixels, at, size) = if self.goes.by == 1.0 {
            (pixels, at, size)
        } else {
            let make = || Rc::new(resized(pixels.get(), size, at, self.goes.by, &self.p));
            let d = match kept {
                None => make(),
                Some((of, kept)) => {
                    let (mut kept, corner) = (kept.0.borrow_mut(), (self.p.left, self.p.top));
                    match &*kept {
                        Some((o, by, c, d)) if Rc::ptr_eq(o, of) && *by == self.goes.by && *c == corner => d.clone(),
                        _ => {
                            let d = make();
                            *kept = Some((of.clone(), self.goes.by, corner, d.clone()));
                            d
                        }
                    }
                }
            };
            let (at, size) = (d.at, d.size);
            (Pixels::Sized(d), at, size)
        };
        self.pieces.push(Piece { pixels, size, at: (at.0 + way.0, at.1 + way.1), much });
    }

    /// All of them laid into one drawing, with its corner at this place of the game's picture at the size it is there
    /// (`Goes::there`), whichever pieces there are: the window stands still while they come and go. Nothing is drawn left of
    /// it (a row that comes in slides out from under that edge), nor over it, unless `up`; and nothing further than `most` from
    /// it (across, down; pixels there).
    pub fn done(self, corner: (f64, f64), up: bool, most: (f64, f64)) -> Option<Drawing> {
        let (cx, cy) = self.goes.there(corner, &self.p);
        let (x0, mut y0) = ((cx + 1e-6).floor() as i32, (cy + 1e-6).floor() as i32);
        let end = |from: i32, most: f64| from.saturating_add((most * self.goes.by).ceil().min(1e6) as i32);
        let x1 = self.pieces.iter().map(|q| q.at.0 + q.size.0 as i32).max()?.min(end(x0, most.0));
        let y1 = self.pieces.iter().map(|q| q.at.1 + q.size.1 as i32).max()?.min(end(y0, most.1));
        if up {
            y0 = self.pieces.iter().map(|q| q.at.1).fold(y0, i32::min);
        }
        self.laid((x0, y0, x1, y1))
    }

    /// All of them laid into a drawing that is only as large as what is there, as far as that is within these bounds of the
    /// game's picture (left, top, right, foot).
    pub fn within(self, all: (i32, i32, i32, i32)) -> Option<Drawing> {
        let end = |of: fn(&Piece) -> i32| self.pieces.iter().map(of);
        let (x0, y0) = (end(|q| q.at.0).min()?.max(all.0), end(|q| q.at.1).min()?.max(all.1));
        let (x1, y1) = (end(|q| q.at.0 + q.size.0 as i32).max()?.min(all.2), end(|q| q.at.1 + q.size.1 as i32).max()?.min(all.3));
        self.laid((x0, y0, x1, y1))
    }

    fn laid(self, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> Option<Drawing> {
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let (mut rgba, mut used) = (vec![0u8; w * h * 4], vec![false; h]);
        for q in &self.pieces {
            // the columns and the lines of it that fall into the drawing
            let (first, last) = ((x0 - q.at.0).max(0), (x1 - q.at.0).min(q.size.0 as i32));
            let (top, foot) = ((y0 - q.at.1).max(0), (y1 - q.at.1).min(q.size.1 as i32));
            if last <= first {
                continue;
            }
            let (pixels, n) = (q.pixels.get(), (last - first) as usize * 4);
            for y in top..foot {
                let oy = (q.at.1 + y - y0) as usize;
                let from = &pixels[(y as usize * q.size.0 + first as usize) * 4..][..n];
                let to = &mut rgba[(oy * w + (q.at.0 + first - x0) as usize) * 4..][..n];
                // (nothing is there yet)
                if !std::mem::replace(&mut used[oy], true) {
                    if q.much == 256 { to.copy_from_slice(from) } else { to.iter_mut().zip(from).for_each(|(t, f)| *t = ((u32::from(*f) * q.much + 128) >> 8) as u8) }
                    continue;
                }
                for (f, t) in from.chunks_exact(4).zip(to.chunks_exact_mut(4)) {
                    let cover = (u32::from(f[3]) * q.much + 128) >> 8;
                    if cover == 0 {
                        continue;
                    }
                    for (f, t) in f.iter().zip(t) {
                        *t = (((u32::from(*f) * q.much + 128) >> 8) + (u32::from(*t) * (255 - cover) + 127) / 255) as u8;
                    }
                }
            }
        }
        Some(Drawing { rgba, size: (w, h), at: (x0, y0), seen: (0.0, 0.0, 0.0, 0.0) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One that comes or goes takes its room bit by bit, whatever the order they are said in; the others keep theirs.
    #[test]
    fn what_comes_makes_room_bit_by_bit() {
        let row = |n: f64, there: f64| ((0.0, n * 100.0, 500.0 + n, n * 100.0 + 90.0), there);
        assert_eq!(holds([].into_iter()), None);
        assert_eq!(holds([row(0.0, 0.0)].into_iter()), Some((0.0, 0.0, 500.0, 90.0)));
        let foot = |there: f64| holds([row(2.0, there), row(0.0, 1.0), row(1.0, 1.0)].into_iter()).unwrap().3;
        assert_eq!((foot(0.0), foot(0.5), foot(1.0)), (190.0, 240.0, 290.0));
        // (the first goes: the last one's foot counts as before)
        assert_eq!(holds([row(0.0, 0.3), row(1.0, 1.0), row(2.0, 1.0)].into_iter()).unwrap().3, 290.0);
        // (two that change places on the way: no leap)
        let two = |a: f64, b: f64| holds([((0.0, 0.0, 1.0, a), 0.4), ((0.0, 0.0, 1.0, b), 0.7), ((0.0, 0.0, 1.0, 50.0), 1.0)].into_iter()).unwrap().3;
        assert!((two(100.0, 100.001) - two(100.001, 100.0)).abs() < 0.01);
    }

    /// Whole numbers do as well as others would: what lies over something else covers it as much as it says, there is never more
    /// colour than cover, and a piece that shows half is there half.
    #[test]
    fn pieces_lie_over_one_another() {
        let p = Place { k: 1.0, left: 0.0, top: 0.0 };
        let (one, two) = ([200u8, 100, 0, 255].repeat(4), [0u8, 60, 120, 128].repeat(4));
        for much in [1.0f32, 0.5, 0.25, 0.01] {
            let mut c = Canvas::new(&p, Goes::as_it_is(&p));
            c.put::<()>(Pixels::As(&one), (0, 0), (2, 2), None, (0.0, 0.0), 1.0);
            c.put::<()>(Pixels::As(&two), (1, 0), (2, 2), None, (0.0, 0.0), much);
            let d = c.done((0.0, 0.0), false, (100.0, 100.0)).unwrap();
            assert_eq!((d.size, d.at), ((3, 2), (0, 0)));
            let cover = 128.0 / 255.0 * much;
            for (c, (over, under)) in [(0.0, 200.0), (60.0, 100.0), (120.0, 0.0), (128.0, 255.0)].into_iter().enumerate() {
                let is = f32::from(d.rgba[4 + c]);
                assert!((is - (over * much + under * (1.0 - cover))).abs() <= 1.5, "{c} at {much}: {is}");
                // (beside it, over nothing)
                assert!((f32::from(d.rgba[8 + c]) - over * much).abs() <= 1.0);
            }
            assert!(d.rgba.chunks_exact(4).all(|c| c[..3].iter().all(|v| *v <= c[3])));
        }
        // (nothing left of the corner, nor past the room)
        let mut c = Canvas::new(&p, Goes { by: 1.0, to: (10.0, 20.0) });
        c.put::<()>(Pixels::As(&one), (-1, -1), (2, 2), None, (0.0, 0.0), 1.0);
        let d = c.done((0.0, 0.0), false, (100.0, 100.0)).unwrap();
        assert_eq!((d.size, d.at, d.rgba), ((1, 1), (10, 20), vec![200, 100, 0, 255]));
    }
}
