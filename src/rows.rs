//! What the game says you gained ("Voxel Coin x4"), found in a picture of the game and made again.
//!
//! The game lists it at its left edge, low: a see-through navy strip, a bar in the colour of the thing's quality, its
//! little picture, its name and how many. This finds those rows in the game's picture and makes each one again, as
//! see-through as the game's own, for the window the player has put where they want it (window.rs). Nothing of the
//! game is read but its picture: what a row says is only known from what it shows.
//!
//! A row is laid out as the game lays it out (its own interface files, build 4238634 of 24 Dec 2026: the list
//! `CArea/ItemGot` of the tips panel, the row `UI_Node_Tips_Component_Item`), in the game's interface units, 2700 of
//! them down a 16:9 picture. The strip and the bar are drawn anew from those numbers; the picture and the words are
//! lifted out of the game's picture, from the ground behind them.
//!
//! What it was checked on (24 Dec 2026): 1,696 pictures of the game in play, recorded at half of 4K (the size of a
//! 1080p picture), 197 of them with rows. A row made again and laid over the picture from before it came is the real
//! one to within a level of colour on average (0.9 of 255 with one row and nothing moving, 2.3 with two). The same
//! pictures made again for other sizes (1024 x 768 to 4K, 4:3, 16:10, 21:9, a window of no round size) and for a game
//! drawn smaller than its window and stretched over it: every row that stands is found at each of them.
//!
//! And on rows drawn for the purpose over those pictures of the game (24 Dec 2026; the pictures of the things are
//! the game's own, the letters are not): one for each of the game's 3,610 pairs of a thing's picture and a quality
//! that could be drawn, three times over at the size of a 1080p picture: 10,829 of 10,830 found and lifted, each
//! with its quality; all of them on a nearly white and on a nearly black world; 600 of 600 at 720p and at 4K. A row
//! is never read shorter than it is; one in a hundred is read longer, where a bright thing of the world stands right
//! after its words (two looks at a world that moves set that right).
//!
//! And in play, looking along silently (24 Dec 2026, Windows 10, 4K): a blue row and a gold one, over a meadow of
//! flowers and over a light, busy ground, read and made again as they were; the gold one half a second after its bar
//! was first seen (the game's flash lies over it that long). What was wrongly taken for a row then is in the tests.
//!
//! What was not seen in the game, and is as the game's files have it or a guess: a picture that is not 16:9 (`Place`
//! looks at every place the list may then be at); a row of the sixth quality (the rainbow one: its bar, glow and words
//! are drawn from the game's own files, and a light that plays over it is not known at all); more than two rows at
//! once; rows under a prompt for using a thing at once. The row for Research Points has another look, with no bar: it
//! is not found.

use crate::canvas::{Bounds, Canvas, Goes, Leaving, Pixels, Sized, another, holds, roomed};
use crate::stage::{Face, Told};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A picture, or a part of one, as aLogs shares it: `c` bytes a pixel (blue, green, red first; a fourth is not looked
/// at), rows from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Mat {
    pub w: usize,
    pub h: usize,
    pub c: usize,
    pub data: Vec<u8>,
}

impl Mat {
    pub fn new(w: usize, h: usize, c: usize) -> Mat {
        Mat { w, h, c, data: vec![0; w * h * c] }
    }
}

/// (x, y, width, height).
pub type Rect = (i32, i32, i32, i32);

/// The game's interface units: so many across and down a 16:9 picture. (Its files, build 4238634: the interface is
/// laid out for 3840 x 2160 at 0.8 of its size on a PC, and scaled to the picture so that all of it fits: by the
/// picture's height at 16:9 and wider, by its width where it is narrower.)
const UNITS: (f64, f64) = (4800.0, 2700.0);
/// The lowest a row's middle can be. Room for five rows, one more than the game shows at once, and for the last one
/// under any of the cards that push the list's top down (`PUSHES`). (Looked for further down, a blade of grass there was
/// taken for a gold row in play.)
const LOWEST: f64 = LIST.2 - ROW.1;
/// The list: its left edge from the box's left, its top above the box's bottom, and how far down it rows can stand.
const LIST: (f64, f64, f64) = (118.0, 1212.0, 720.0);
/// The list is this wide: no row is longer.
const LIST_WIDE: f64 = 1300.0;
/// A row: across (with a short name), half its height, and from one row's middle to the next's.
const ROW: (f64, f64, f64) = (934.0, 56.2, 136.0);
/// How far down the list's top is (units), and how many rows there may be under it: usually; under a card for using a
/// thing at once (it stands over the list until it is used or closed, for minutes at times); and under two of them.
/// (By the game's files: 40 units, 180 for each card with 30 between two, and 100 under them, all in one frame. The
/// list's lower end stays where it is, 610 units under its usual top: there is room for four rows, two and none by
/// that. How the game counts them is not in its files: one more is taken for possible.)
const PUSHES: [(f64, usize); 3] = [(0.0, 5), (320.0, 3), (530.0, 1)];

/// How far down the list's top is under so many cards for using a thing at once, and how many rows there may be then.
pub fn under(cards: usize) -> (f64, usize) {
    PUSHES[cards.min(2)]
}
/// Half the height of the box a row is lifted in, before the soft shadow around it: a little more than the row's own.
/// (A name on two lines does not make a row taller: the game makes the letters smaller, 56 units to 40, and breaks
/// the name inside the row.)
const BOX_HALF: f64 = 71.2;
/// The bar, from the row's left edge: its middle, half across, and how tall.
const BAR: (f64, f64, f64) = (24.0, 6.0, 72.0);
/// Where the ground beside the bar is looked at: left of it (on the strip) and right of it (before the picture).
const BESIDE: (f64, f64) = (11.0, 35.0);
/// The thing's picture: its middle from the row's left edge, and half its side.
const PICTURE: (f64, f64) = (97.0, 60.0);
/// Where the words begin.
const WORDS: f64 = 163.0;
/// The box of a name is as wide as the name, and this wide at most: a longer name gets smaller letters and is then
/// broken into two lines. The count begins so far behind the box, not behind the name.
const NAME: (f64, f64) = (700.0, 32.0);
/// After the last word the strip goes on this far (a row with a long name is that much longer than `ROW`).
const AFTER_WORDS: f64 = 111.0;
/// A row comes in from this far left of its place, and leaves that way.
pub const COMES: f64 = 100.0;
/// Pixels to a unit under which a letter's stroke (5 to 6 units) may be clear ink in none of them.
const SMALL: f64 = 0.36;
/// The words by where they stand (`Lifted::sign`): so many squares, 12 units across and 10 down. (On the recorded
/// pictures of the game a row's words are 0.988 and more alike from one look to the next, two rows' 0.89 at most and
/// 0.46 in the middle. The same words over another ground are 0.87 alike and more; "x1" and "x4" after the same name
/// 0.93: those two are told apart by their ink, `Rows::one`.)
const SIGN: (usize, usize) = (67, 12);
/// Rows whose words are this much alike may be the same row.
const SAME: f32 = 0.8;
/// Around a row: this much is kept left of it and above and under it (the strip's soft shadow).
const AROUND: f64 = 20.0;

/// The strip's colour (red, green, blue) and how the bar is coloured for the first five qualities: grey, green, blue,
/// purple, gold.
const STRIP: [f32; 3] = [39.0, 40.0, 58.0];
const QUALITY: [[f32; 3]; 5] = [[189.0, 195.0, 209.0], [93.0, 188.0, 103.0], [81.0, 187.0, 255.0], [223.0, 114.0, 255.0], [255.0, 198.0, 75.0]];
/// The gold quality: the glow at the row's left end, and its words.
const GOLD_GLOW: [f32; 3] = [227.0, 146.0, 54.0];
const GOLD: usize = 5;
/// The sixth quality, the rainbow one. Its bar is not one colour: the game's own picture of it runs from cyan through
/// pink to blue. Its colour every 6 units down it from its upper end; its upper, middle and lower part as a look at a
/// bar has them (`Bar::thirds`); and all of it as one colour.
const RAINBOW: usize = 6;
const RAINBOW_BAR: [[f32; 3]; 13] = [
    [174.0, 239.0, 255.0],
    [174.0, 239.0, 255.0],
    [174.0, 239.0, 255.0],
    [174.0, 239.0, 255.0],
    [191.0, 232.0, 252.0],
    [220.0, 220.0, 246.0],
    [248.0, 207.0, 241.0],
    [252.0, 194.0, 241.0],
    [218.0, 177.0, 251.0],
    [186.0, 172.0, 255.0],
    [148.0, 176.0, 255.0],
    [133.0, 180.0, 255.0],
    [130.0, 180.0, 255.0],
];
const RAINBOW_THIRDS: [[f32; 3]; 3] = [[183.0, 235.0, 253.0], [240.0, 207.0, 243.0], [196.0, 175.0, 253.0]];
const RAINBOW_MEAN: [f32; 3] = [206.0, 206.0, 250.0];
/// Its words run from the first of these colours at a letter's top to the second at its foot.
const RAINBOW_WORDS: [[f32; 3]; 2] = [[79.0, 207.0, 255.0], [255.0, 144.0, 235.0]];
/// Its glow at the row's left end (the game's own picture of it, 400 units long): how strong along the row, from 12
/// units in every 16; and its colour 48 and 24 units above the row's middle line, on it, and 24 and 48 under it,
/// every 50 units along.
const RAINBOW_GLOW: [f64; 26] = [
    0.905, 0.888, 0.864, 0.841, 0.803, 0.749, 0.688, 0.619, 0.542, 0.462, 0.386, 0.313, 0.247, 0.191, 0.137, 0.090, 0.065, 0.051, 0.043, 0.031, 0.024, 0.019, 0.010, 0.005,
    0.0, 0.0,
];
const RAINBOW_GLOW_COLOUR: [[[f32; 3]; 9]; 5] = [
    [[218.0, 135.0, 217.0], [218.0, 135.0, 217.0], [209.0, 108.0, 235.0], [194.0, 109.0, 238.0], [187.0, 126.0, 233.0], [183.0, 114.0, 227.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0]],
    [[188.0, 170.0, 243.0], [236.0, 146.0, 224.0], [228.0, 137.0, 232.0], [205.0, 142.0, 240.0], [188.0, 142.0, 234.0], [180.0, 116.0, 227.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0]],
    [[194.0, 141.0, 255.0], [246.0, 149.0, 238.0], [227.0, 139.0, 232.0], [186.0, 135.0, 243.0], [158.0, 139.0, 238.0], [171.0, 114.0, 230.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0]],
    [[157.0, 123.0, 253.0], [217.0, 140.0, 253.0], [186.0, 141.0, 240.0], [141.0, 134.0, 247.0], [130.0, 136.0, 242.0], [165.0, 114.0, 231.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0]],
    [[166.0, 136.0, 253.0], [166.0, 136.0, 253.0], [168.0, 141.0, 248.0], [131.0, 132.0, 247.0], [123.0, 123.0, 243.0], [162.0, 107.0, 231.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0], [183.0, 103.0, 225.0]],
];

/// A quality's colour (1 to 6: the rainbow one's as one colour).
pub fn colour_of(quality: usize) -> [f32; 3] {
    if quality == RAINBOW { RAINBOW_MEAN } else { QUALITY[quality.clamp(1, 5) - 1] }
}
/// How the strip fades out over its last 324 units (of its strength where the fade begins, in eight even steps), and
/// the gold glow's strength from 12 units in, every 16.
const FADE: [f64; 8] = [1.0, 0.907, 0.778, 0.628, 0.458, 0.291, 0.130, 0.0];
const GLOW: [f64; 16] = [0.596, 0.584, 0.561, 0.533, 0.514, 0.459, 0.388, 0.318, 0.247, 0.184, 0.125, 0.078, 0.047, 0.024, 0.008, 0.0];

/// Where the list is on a picture of the game: pixels to a unit, the list's left edge and its top (client pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub k: f64,
    pub left: f64,
    pub top: f64,
}

impl Place {
    /// Where the list is in a picture the game has drawn at the picture's own size (it hangs at the picture's lower
    /// left corner). Seen at 16:9 only; for other shapes it is what the game's files say.
    pub fn of(cw: i32, ch: i32) -> Place {
        let k = (f64::from(cw.max(1)) / UNITS.0).min(f64::from(ch.max(1)) / UNITS.1);
        Place { k, left: LIST.0 * k, top: f64::from(ch.max(1)) - LIST.1 * k }
    }

    /// Every place the list may be at in a picture `cw` x `ch`, the likeliest first. Only 16:9 pictures drawn at
    /// their own size were ever seen; for the rest the game's files say where the list hangs, but not what a picture
    /// looks like that the game draws in another shape than its window's, nor whether it keeps its interface to the
    /// middle of a wide screen. So each of these is looked at, and the rows are where their bars are found:
    /// - the game drawing at the picture's own size; and, where that is narrower than 16:9, its interface scaled by
    ///   the picture's height all the same (some of the game's scripts count that way);
    /// - a 16:9 or a 4:3 drawing (the game's own 1440 x 1080 and 1280 x 960) fitted into a picture of another shape,
    ///   in its middle, with bars of nothing at the sides or above and under; in a wider picture this is also the
    ///   game keeping its interface to that part, as aLogs' other readers take it to;
    /// - in a picture wider than 2.6 to 1 (the game's files name that shape as a limit, and not what happens past
    ///   it): the interface kept to a part of that shape in the middle, or scaled by the picture's width from there
    ///   on, or by its width altogether.
    pub fn all(cw: i32, ch: i32) -> Vec<Place> {
        let (w, h) = (f64::from(cw.max(1)), f64::from(ch.max(1)));
        // the interface of a drawing in this box of the picture: as the game's files have it, and by its height alone
        let in_box = |(x, y, w, h): (f64, f64, f64, f64), by_height: bool| {
            let k = if by_height { h / UNITS.1 } else { (w / UNITS.0).min(h / UNITS.1) };
            Place { k, left: x + LIST.0 * k, top: y + h - LIST.1 * k }
        };
        let (narrow, whole) = (|w: f64, h: f64| w < h * 16.0 / 9.0, (0.0, 0.0, w, h));
        let mut more = vec![];
        if narrow(w, h) {
            more.push(in_box(whole, true));
        }
        for (across, down) in [(16.0, 9.0), (4.0, 3.0)] {
            let (fw, fh) = (w.min(h * across / down), h.min(w * down / across));
            let frame = ((w - fw) / 2.0, (h - fh) / 2.0, fw, fh);
            more.push(in_box(frame, false));
            if narrow(fw, fh) {
                more.push(in_box(frame, true));
            }
        }
        if w > h * 2.6 {
            let part = h * 2.6;
            more.push(in_box(((w - part) / 2.0, 0.0, part, h), false));
            more.extend([w / (2.6 * UNITS.1), w / UNITS.0].map(|k| Place { k, left: LIST.0 * k, top: h - LIST.1 * k }));
        }
        // (a place as good as one there is already, to within 30 of the interface's units and a few hundredths of the
        // scale, is that one: a picture a few pixels off a shape has one list, not two)
        let mut all = vec![Place::of(cw, ch)];
        for p in more {
            if !all.iter().any(|q| q.near(&p, 0.04, 30.0)) {
                all.push(p);
            }
        }
        all
    }

    /// Whether another place is this one: its scale to this share, its corner to so many of the interface's units.
    pub fn near(&self, p: &Place, scale: f64, units: f64) -> bool {
        (self.k / p.k - 1.0).abs() < scale && (self.left - p.left).abs() < units * p.k && (self.top - p.top).abs() < units * p.k
    }

    /// Whether a part of the game's picture `cw` x `ch` (its corner at `at`) allows for this place. A 4:3 drawing in
    /// the middle of a wider picture has bars of nothing at its sides: where the picture is not black there, the game
    /// draws in another way, and what looks like a row at this place is none. (A 16:9 part in the middle of a wider
    /// picture says nothing: the game may keep its interface to it and draw the world beside it.)
    pub fn framed(&self, m: &Mat, at: (i32, i32), (cw, ch): (i32, i32)) -> bool {
        let side = self.left - LIST.0 * self.k;
        if side < 8.0 || (side - (f64::from(cw) - f64::from(ch) * 4.0 / 3.0) / 2.0).abs() > 2.0 {
            return true;
        }
        let to = ((side as i32 - 4 - at.0).max(0) as usize).min(m.w);
        let mut looked = 0;
        for y in (3..m.h).step_by(11) {
            for x in (1..to).step_by(7) {
                looked += 1;
                if rgb(m, x as i32, y as i32).iter().any(|c| *c > 12.0) {
                    return false;
                }
            }
        }
        looked > 30
    }

    pub fn boxed(&self, (u0, v0, u1, v1): (f64, f64, f64, f64), room: i32) -> Rect {
        let (x0, y0) = ((self.left + u0 * self.k).floor() as i32 - room, (self.top + v0 * self.k).floor() as i32 - room);
        let (x1, y1) = ((self.left + u1 * self.k).ceil() as i32 + room, (self.top + v1 * self.k).ceil() as i32 + room);
        (x0, y0, x1 - x0, y1 - y0)
    }

    /// The narrow part every bar is in, slid in or at its place: what is looked at while no row is there.
    pub fn column(&self) -> Rect {
        self.boxed((BESIDE.0 - COMES, -AROUND, BESIDE.1, LIST.2), 3)
    }

    /// Whether a bar is in that narrow part: one of this list's.
    fn holds(&self, b: &Bar) -> bool {
        let (u, v) = ((b.x - self.left) / self.k, (b.y - self.top) / self.k);
        (BAR.0 - COMES - 2.0..=BAR.0 + 2.0).contains(&u) && (0.0..=LOWEST).contains(&v)
    }

    /// The part that holds whole every row whose middle is at most `down` units under the list's top, from the list's
    /// top on (rows only ever move up, into the places above them).
    pub fn band(&self, down: f64) -> Rect {
        self.boxed((-COMES - AROUND, -AROUND - 20.0, LIST_WIDE, (down.max(ROW.1) + BOX_HALF + AROUND).min(LOWEST + BOX_HALF + AROUND)), 3)
    }

    /// How far under the list's top the rows are looked for while any is there (units): all the way down, whichever of
    /// their bars are found so far. (Rows that come together are not found together: a gold one has its bar under a flash
    /// for most of a second, and those under it would only be looked for once it has been found.)
    pub fn reach(&self, _bars: &[Bar]) -> f64 {
        LOWEST
    }
}

/// A bar in the game's picture: its middle (client pixels; a pixel reaches from its number to the next), its colour as
/// seen (red, green, blue), how clearly it stands out from the ground beside it, and how tall it is (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub x: f64,
    pub y: f64,
    pub colour: [f32; 3],
    pub clear: f32,
    pub tall: f64,
    /// Its colour in its upper, middle and lower part (of its middle two thirds): the rainbow quality's bar runs from
    /// cyan through pink to blue; every other is one colour.
    pub thirds: [[f32; 3]; 3],
}

pub fn rgb(m: &Mat, x: i32, y: i32) -> [f32; 3] {
    let i = (y as usize * m.w + x as usize) * m.c;
    [f32::from(m.data[i + 2]), f32::from(m.data[i + 1]), f32::from(m.data[i])]
}

pub fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

/// How much of `c` is `full` over `ground`: 0 the ground alone, 1 all of it.
fn share(c: [f32; 3], ground: [f32; 3], full: [f32; 3]) -> f32 {
    way(c, ground, full).clamp(0.0, 1.0)
}

/// How far `c` is on the way from one colour (0) to another (1), and before or past them.
fn way(c: [f32; 3], from: [f32; 3], to: [f32; 3]) -> f32 {
    let (mut up, mut all) = (0.0, 0.0);
    for i in 0..3 {
        up += (c[i] - from[i]) * (to[i] - from[i]);
        all += (to[i] - from[i]) * (to[i] - from[i]);
    }
    if all < 1.0 { 0.0 } else { up / all }
}

/// The bars in a part of the game's picture (BGR, its corner at `at` of the game's client area), top to bottom.
///
/// A bar is told by its shape alone, since its colour is the thing's own: a run down the picture, as tall and as wide
/// as the game draws it, that stands out from the ground on both sides, the same ground left and right, and is one
/// colour (or runs smoothly from one to another, as the rainbow one may). It is looked for at its place and at every
/// pixel left of it up to where a row comes in from.
pub fn bars(m: &Mat, at: (i32, i32), p: &Place) -> Vec<Bar> {
    let mut found: Vec<Bar> = vec![];
    if m.c < 3 || m.w == 0 || m.h == 0 {
        return found;
    }
    let (w, h) = (m.w as i32, m.h as i32);
    let (tall, off) = (BAR.2 * p.k, 9.0 * p.k);
    if m.c != 3 && m.c != 4 {
        return found;
    }
    // the bar's middle column and the ground's columns beside it, for a row at its place; and the slides (pixels
    // left of that) for which all three are in the part
    let x = |units: f64| (p.left + units * p.k).floor() as i32 - at.0;
    let (xc, xl, xr) = (x(BAR.0), x(BESIDE.0), x(BESIDE.1));
    let (first, last) = ((xr - (w - 1)).max(0), ((COMES * p.k).ceil() as i32).min(xl));
    if last < first {
        return found;
    }
    // how far the middle column is from the nearer ground, for each line and slide (colours as whole numbers: the
    // sum over red, green and blue)
    let n = (last - first + 1) as usize;
    let mut stands = vec![0u16; n * m.h];
    // (the three columns of every slide lie side by side in a line: from the furthest slide to the nearest)
    let of = |x: i32| ((x - last) as usize, (x - first + 1) as usize);
    match m.c {
        4 => stand::<4>(&m.data, m.w, n, (of(xc), of(xl), of(xr)), &mut stands),
        _ => stand::<3>(&m.data, m.w, n, (of(xc), of(xl), of(xr)), &mut stands),
    }
    // slide by slide, the runs of lines where it stands out: each looked at closely. (A run begins where it stands out
    // clearly and goes on where it does so less: the rainbow bar's pink middle is within 48 of its own glow where the world
    // behind is white.)
    let mut down = vec![0u16; m.h];
    for i in 0..n {
        let slid = first + i as i32;
        down.iter_mut().zip(stands[i..].iter().step_by(n)).for_each(|(d, s)| *d = *s);
        let mut y = 0;
        while y < h {
            if down[y as usize] <= 50 {
                y += 1;
                continue;
            }
            let mut end = y;
            while end < h && down[end as usize] > 40 {
                end += 1;
            }
            // (a run too long for a bar may be a bar with a thin upright thing of the world behind it, above or under:
            // cut where the middle column changes colour, each piece is looked at)
            let mut pieces = vec![(y, end)];
            if f64::from(end - y) > tall + off + 2.0 {
                let steps: Vec<f32> = (y + 1..end).map(|c| far(rgb(m, xc - slid, c), rgb(m, xc - slid, c - 1))).collect();
                let limit = step_limit(&mut steps.clone(), p.k);
                pieces.clear();
                let mut from = y;
                for cut in y + 1..=end {
                    if cut == end || steps[(cut - y - 1) as usize] >= limit {
                        pieces.push((from, cut));
                        from = cut;
                    }
                }
            }
            for (y0, y1) in pieces {
                if let Some(b) = bar_in(m, (xc - slid, xl - slid, xr - slid), (y0, y1), (tall, off), p.k) {
                    found.push(Bar { x: b.x + f64::from(at.0), y: b.y + f64::from(at.1), ..b });
                }
            }
            y = end;
        }
    }
    // (A bar in a quality's own colour is where that colour is. By how it stands out from the ground beside it, as `bar_in`
    // goes, a light thing of the world above, under or beside it shifts it by up to 3 units.)
    let plain = plain_bars(m, at, p);
    for b in &mut found {
        let same = |n: &&Bar| (n.y - b.y).abs() < BAR.2 * p.k / 2.0 && (n.x - b.x).abs() < 1.5 * BAR.1 * p.k && far(n.colour, b.colour) < LIKE;
        if let Some(n) = plain.iter().find(same) {
            (b.x, b.y, b.tall) = (n.x, n.y, n.tall);
        }
    }
    found.extend(plain);
    // (one bar is found at a few neighbouring pixels across: the clearest of each)
    found.sort_by(|a, b| b.clear.total_cmp(&a.clear));
    let mut kept: Vec<Bar> = vec![];
    for b in found {
        // (near it across too, within twice a bar's width: the strip's own dark beginning left of its bar looks like
        // a bar on a light world, 15 units from the real one. A bar-like thing of the world further left of a row,
        // at its height, is another thing, and it is `lift` that tells which of the two is a row's.)
        if kept.iter().all(|k| (k.y - b.y).abs() > BAR.2 * p.k / 2.0 || (k.x - b.x).abs() > 4.0 * BAR.1 * p.k) {
            kept.push(b);
        }
    }
    kept.sort_by(|a, b| a.y.total_cmp(&b.y));
    kept
}

/// As far as a pixel's colour may be from a quality's own to be that bar's (red, green and blue together).
const LIKE: f32 = 36.0;

/// For `bars`: the bars of rows at full strength, told by their exact colour: as tall and as wide as a bar in one of the
/// five plain qualities' colours, whatever is around it. A petal, a trunk or a wall's edge beside a bar makes the ground
/// differ left and right of it, a stalk under it makes it longer, and as long as nothing moves they do so at every look.
/// (A row that comes in is at its full strength from 14 units before its place on. Their clearness is less than any that
/// `bar_in` gives: a bar that both find is there once.)
fn plain_bars(m: &Mat, at: (i32, i32), p: &Place) -> Vec<Bar> {
    let (w, h, k) = (m.w as i32, m.h as i32, p.k);
    let (tall, off) = (BAR.2 * k, 9.0 * k);
    let mut found: Vec<Bar> = vec![];
    let place = (p.left + BAR.0 * k).floor() as i32 - at.0;
    for x in ((place - (16.0 * k).ceil() as i32).max(0)..=place).rev() {
        if x >= w {
            continue;
        }
        let mut y = 0;
        while y < h {
            // (each of those colours has a part of 188 or more: most of a world is told from them by that alone)
            let px = &m.data[(y as usize * m.w + x as usize) * m.c..][..3];
            let bright = f32::from(px[0].max(px[1]).max(px[2])) > 188.0 - LIKE;
            let Some(q) = QUALITY.iter().find(|q| bright && far(rgb(m, x, y), **q) < LIKE) else {
                y += 1;
                continue;
            };
            let first = y;
            while y < h && far(rgb(m, x, y), *q) < LIKE {
                y += 1;
            }
            if (f64::from(y - first) - tall).abs() > off + 1.5 || found.iter().any(|b| (b.y - f64::from(at.1) - f64::from(first + y) / 2.0).abs() < tall / 2.0) {
                continue;
            }
            // (its ends and its sides, each to a part of a pixel by how much of the next pixel it covers; the sides at
            // five lines of its middle, the middle one of them)
            let part = |x: i32, y: i32, out: (i32, i32)| {
                let (x2, y2) = (x + out.0, y + out.1);
                if x < 0 || y < 0 || x2 < 0 || y2 < 0 || x >= w || y >= h || x2 >= w || y2 >= h { 0.0 } else { f64::from(share(rgb(m, x, y), rgb(m, x2, y2), *q)) }
            };
            let (top, foot) = (f64::from(first) - part(x, first - 1, (0, -1)), f64::from(y) + part(x, y, (0, 1)));
            let mut sides: Vec<(f64, f64)> = (1..=5)
                .map(|n| {
                    let line = first + (y - first) * n / 6;
                    let (mut l, mut r) = (x, x);
                    while l > 0 && far(rgb(m, l - 1, line), *q) < LIKE && x - l < 40 {
                        l -= 1;
                    }
                    while r + 1 < w && far(rgb(m, r + 1, line), *q) < LIKE && r - x < 40 {
                        r += 1;
                    }
                    (f64::from(l) - part(l - 1, line, (-1, 0)), f64::from(r + 1) + part(r + 1, line, (1, 0)))
                })
                .collect();
            sides.sort_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)));
            let (l, r) = sides[2];
            if (r - l - 2.0 * BAR.1 * k).abs() > 2.5 * k + 0.75 {
                continue;
            }
            found.push(Bar { x: (l + r) / 2.0 + f64::from(at.0), y: (top + foot) / 2.0 + f64::from(at.1), colour: *q, clear: 0.0, tall: foot - top, thirds: [*q; 3] });
        }
    }
    found
}

/// For `bars`: how far each line's middle pixels are from the nearer of their grounds (the sum over the colours), for
/// every slide: `n` of them a line, the furthest slide's last. A picture of `C` bytes a pixel, `w` pixels a line;
/// the middle's and the two grounds' pixels of all slides are the ranges `c`, `l` and `r` of a line.
fn stand<const C: usize>(data: &[u8], w: usize, n: usize, (c, l, r): ((usize, usize), (usize, usize), (usize, usize)), stands: &mut [u16]) {
    let apart = |a: &[u8], b: &[u8]| u16::from(a[0].abs_diff(b[0])) + u16::from(a[1].abs_diff(b[1])) + u16::from(a[2].abs_diff(b[2]));
    for (line, to) in data.chunks_exact(w * C).zip(stands.chunks_exact_mut(n)) {
        let (c, l, r) = (line[c.0 * C..c.1 * C].chunks_exact(C), line[l.0 * C..l.1 * C].chunks_exact(C), line[r.0 * C..r.1 * C].chunks_exact(C));
        for ((s, c), (l, r)) in to.iter_mut().rev().zip(c).zip(l.zip(r)) {
            *s = apart(c, l).min(apart(c, r));
        }
    }
}

/// Which of these places the list is at, by a part of the game's picture that holds each one's narrow part (its
/// corner at `at`): the one with the most bars, and its bars. Where two have as many (two places with nearly the same
/// scale take each other's bars for their own), the one whose bars are as tall as its scale makes them; where that is
/// the same too (the same list, higher or lower), the one whose uppermost bar is nearest its first row's place; and
/// the first of them after that. None while there is no bar at any.
pub fn spot(m: &Mat, at: (i32, i32), places: &[Place]) -> Option<(usize, Vec<Bar>)> {
    let mut best: Option<(usize, Vec<Bar>, f64, f64)> = None;
    for (i, p) in places.iter().enumerate() {
        // (only its own part of the picture is looked at)
        let c = p.column();
        let (x0, y0) = ((c.0 - at.0).clamp(0, m.w as i32), (c.1 - at.1).clamp(0, m.h as i32));
        let (x1, y1) = ((c.0 + c.2 - at.0).clamp(0, m.w as i32), (c.1 + c.3 - at.1).clamp(0, m.h as i32));
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let part = if places.len() == 1 && (x0, y0, x1, y1) == (0, 0, m.w as i32, m.h as i32) { None } else { Some(sub_mat(m, (x0 as usize, y0 as usize, (x1 - x0) as usize, (y1 - y0) as usize))) };
        let found: Vec<Bar> = bars(part.as_ref().unwrap_or(m), (at.0 + x0, at.1 + y0), p).into_iter().filter(|b| p.holds(b)).collect();
        // (how far its bars are from the height they would have at this scale, as a share of it)
        let off = found.iter().map(|b| (b.tall / (BAR.2 * p.k) - 1.0).abs()).sum::<f64>() / found.len().max(1) as f64;
        let first = found.first().map_or(f64::MAX, |b| ((b.y - p.top) / p.k - ROW.1).abs());
        let better = best.as_ref().is_none_or(|b| found.len() > b.1.len() || (found.len() == b.1.len() && (off < b.2 - 0.03 || (off < b.2 + 0.03 && first < b.3 - 10.0))));
        if !found.is_empty() && better {
            best = Some((i, found, off, first));
        }
    }
    best.map(|(i, found, _, _)| (i, found))
}

/// A part of a picture as one of its own.
fn sub_mat(m: &Mat, (x, y, w, h): (usize, usize, usize, usize)) -> Mat {
    let mut o = Mat::new(w, h, m.c);
    for row in 0..h {
        o.data[row * w * m.c..(row + 1) * w * m.c].copy_from_slice(&m.data[((y + row) * m.w + x) * m.c..][..w * m.c]);
    }
    o
}

/// The largest step from one line of a bar to the next that still is one bar (red, green and blue together): 24 for a
/// bar of one colour. A bar that runs through colours, as the rainbow quality's does, steps further the smaller the
/// picture is: four times its usual step then, and no more than a little over what the game's own bar steps at that
/// size (its picture steps by up to 34 every two units).
fn step_limit(steps: &mut [f32], k: f64) -> f32 {
    if steps.is_empty() {
        return 24.0;
    }
    steps.sort_by(f32::total_cmp);
    (4.0 * steps[steps.len() / 2]).min((30.0 / k) as f32).max(24.0)
}

/// A run of rows that stand out, as a bar (in the part's own pixels) if it is one.
fn bar_in(m: &Mat, (xc, xl, xr): (i32, i32, i32), (y0, y1): (i32, i32), (tall, off): (f64, f64), k: f64) -> Option<Bar> {
    let n = y1 - y0;
    if f64::from(n) < tall * 0.6 || f64::from(n) > tall + off + 2.0 {
        return None;
    }
    // its inner rows: one colour, or a smooth run of colours. (The ends are round and half covered, and soft over a
    // few rows where the game is drawn smaller than its window and stretched: a sixth of it is left out at each end.)
    if n < 6 {
        return None;
    }
    let edge = (n / 6).max(1);
    let (i0, i1) = (y0 + edge, y1 - edge);
    let (mut colour, mut most) = ([0f32; 3], 0f32);
    for y in i0..i1 {
        let c = rgb(m, xc, y);
        if y > i0 {
            most = most.max(far(c, rgb(m, xc, y - 1)));
        }
        (0..3).for_each(|i| colour[i] += c[i]);
    }
    if most >= 24.0 {
        let mut steps: Vec<f32> = (i0 + 1..i1).map(|y| far(rgb(m, xc, y), rgb(m, xc, y - 1))).collect();
        if most >= step_limit(&mut steps, k) {
            return None;
        }
    }
    (0..3).for_each(|i| colour[i] /= (i1 - i0) as f32);
    let own = |y: i32| rgb(m, xc, y.clamp(i0, i1 - 1));
    let ground = |y: i32| {
        let (l, r) = (rgb(m, xl, y), rgb(m, xr, y));
        [(l[0] + r[0]) / 2.0, (l[1] + r[1]) / 2.0, (l[2] + r[2]) / 2.0]
    };
    // as tall as the game's, and where its middle is, by how much of each row it covers
    let (mut covered, mut at_y) = (0f64, 0f64);
    for y in y0..y1 {
        let c = f64::from(share(rgb(m, xc, y), ground(y), own(y)));
        covered += c;
        at_y += c * (f64::from(y) + 0.5);
    }
    if (covered - tall).abs() > off {
        return None;
    }
    let y = at_y / covered;
    // as wide as the game's, and where its middle is
    let row = (y.floor() as i32).clamp(i0, i1 - 1);
    let (mut across, mut at_x) = (0f64, 0f64);
    for x in xl + 1..xr {
        let c = f64::from(share(rgb(m, x, row), ground(row), own(row)));
        across += c;
        at_x += c * (f64::from(x) + 0.5);
    }
    if (across - 2.0 * BAR.1 * k).abs() > 2.5 * k + 0.75 {
        return None;
    }
    // it stands on one ground: the strip, left and right of it. (Where the world behind is light, the strip between
    // its own left end and the bar is a dark run as tall as the bar, with the world on one side and the bar on the
    // other: no bar, and a little wider than one.)
    let clear = (i0..i1).map(|y| far(rgb(m, xc, y), rgb(m, xl, y)).min(far(rgb(m, xc, y), rgb(m, xr, y)))).sum::<f32>() / (i1 - i0) as f32;
    let apart = (i0..i1).map(|y| far(rgb(m, xl, y), rgb(m, xr, y))).sum::<f32>() / (i1 - i0) as f32;
    if apart > 0.6 * clear {
        return None;
    }
    // (And a bar is a light thing on the dark strip: never darker than the ground on both sides in red, green and
    // blue alike, as that dark run is.)
    let (mut gl, mut gr) = ([0f32; 3], [0f32; 3]);
    for y in i0..i1 {
        let (l, r) = (rgb(m, xl, y), rgb(m, xr, y));
        (0..3).for_each(|i| {
            gl[i] += l[i] / (i1 - i0) as f32;
            gr[i] += r[i] / (i1 - i0) as f32;
        });
    }
    if (0..3).all(|i| colour[i] < gl[i] && colour[i] < gr[i]) {
        return None;
    }
    // (its colour in its upper, middle and lower third)
    let third = |n: i32| {
        let (a, b) = (i0 + (i1 - i0) * n / 3, (i0 + (i1 - i0) * (n + 1) / 3).max(i0 + (i1 - i0) * n / 3 + 1));
        let mut sum = [0f32; 3];
        (a..b).for_each(|y| (0..3).for_each(|i| sum[i] += rgb(m, xc, y.min(i1 - 1))[i]));
        sum.map(|v| v / (b - a) as f32)
    };
    Some(Bar { x: at_x / across, y, colour, clear, tall: covered, thirds: [third(0), third(1), third(2)] })
}

/// Which of the six qualities a bar is (1 to 6; 0 for none of them) and how strongly it shows (0 to 1), from its
/// colour as seen over the ground beside it. A row that fades in or out shows its bar's colour mixed with the ground:
/// the quality is the one whose colour that mix is on the way to, and the strength how far along.
fn quality_of(c: [f32; 3], ground: [f32; 3], thirds: &[[f32; 3]; 3]) -> (usize, f32) {
    let on_the_way = |to: [f32; 3], s: f32| [0, 1, 2].map(|n| ground[n] + (to[n] - ground[n]) * s);
    let (mut best, mut least) = ((0, 1.0), 30.0);
    for (i, q) in QUALITY.iter().enumerate() {
        let s = share(c, ground, *q);
        let off = far(c, on_the_way(*q, s));
        if off < least && s > 0.05 {
            (best, least) = ((i + 1, s), off);
        }
    }
    // (the rainbow one: each part of the bar on the way to that part's own colour)
    let s = share(c, ground, RAINBOW_MEAN);
    let off = (0..3).map(|n| far(thirds[n], on_the_way(RAINBOW_THIRDS[n], s))).sum::<f32>() / 3.0;
    if off < least && s > 0.05 {
        best = (RAINBOW, s);
    }
    best
}

/// A part of a row's box: its corner in the box and its size (pixels).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// A row lifted out of the game's picture: where it is, how strongly it shows, and the parts of it that are the
/// thing's own (its picture and its words), in a box around the row.
#[derive(Clone, Debug)]
pub struct Lifted {
    /// The row's left edge and middle line on the game's picture (client pixels).
    pub left: f64,
    pub mid: f64,
    /// The quality by the bar's hue (1 to 6; 0: none known), the bar's colour as it is to be drawn, and how strongly
    /// the row shows (it fades in and out): 0 to 1.
    pub quality: usize,
    pub bar: [f32; 3],
    pub strong: f32,
    /// How far the strip reaches from the row's left edge, and half its height (units): `ROW`'s, or `BOX_HALF` for a
    /// name on two lines.
    pub wide: f64,
    pub half: f64,
    /// The box: its corner (client pixels) and size.
    pub at: (i32, i32),
    pub size: (usize, usize),
    /// The words: the part of the box they are in, how much of each of its pixels they cover (0 to 255), and their
    /// colour on each of its lines.
    pub words: Part,
    pub ink: Vec<u8>,
    pub ink_colour: Vec<[u8; 3]>,
    /// The thing's picture: the part of the box it is in; red, green, blue of each of its pixels and how much of the
    /// pixel it covers.
    pub pic: Part,
    pub picture: Vec<[u8; 4]>,
    /// The words by where they stand (how much ink in each square of a grid), for telling one row from another.
    pub sign: Vec<u8>,
    /// How the words are told from what is behind them (`Tint`).
    pub tint: Tint,
    /// Two looks agreed on it (`Rows`): its words and picture are what both found.
    pub settled: bool,
    /// Which two looks: another number where two others have agreed on it since. What a later look has only taken away from
    /// it is still the same.
    pub agreed: u32,
}

impl Lifted {
    /// Where the longest of its words ends on the game's picture.
    fn words_end(&self) -> f64 {
        f64::from(self.at.0) + (self.words.x + self.words.w) as f64
    }

    /// Whether this row is where that one was, and that one stood there. One that comes in creeps the last pixels into its place
    /// for a third of a second, and looks a little different at every look: that is nothing new.
    fn stands_as(&self, was: &Lifted, k: f64) -> bool {
        (self.mid - was.mid).abs().max((self.left - was.left).abs()) < (0.4 * k).max(0.12)
    }

    /// Whether this row, lifted where that one was, is the same thing with another count: two looks have agreed on each, and
    /// as much ink as a digit has is there in one of them and not in the other, at the end of the words, and nowhere else.
    fn counts_on(&self, was: &Lifted, k: f64) -> bool {
        // (a count is never longer than that)
        let count = (self.words_end().min(was.words_end()) - 100.0 * k) as i32;
        let off = ((self.left - was.left).abs(), (self.mid - was.mid).abs());
        if self.agreed == 0 || was.agreed == 0 || self.agreed == was.agreed || !self.stands_as(was, k) {
            return false;
        }
        // (where one was agreed on as it still crept in, by a part of a pixel, the edges of all its words are others: they are
        // taken a pixel wider)
        let only = |a: &Lifted, b: &Lifted| {
            let (pa, pb) = (&a.words, &b.words);
            let (mut before, mut there, had) = (0, 0, widened(&b.ink, pb.w, (off.0 > 0.05, off.1 > 0.05)));
            for (y, line) in a.ink.chunks_exact(pa.w.max(1)).enumerate() {
                for (x, _) in line.iter().enumerate().filter(|(_, ink)| **ink > 128) {
                    let (sx, sy) = (a.at.0 + (pa.x + x) as i32, a.at.1 + (pa.y + y) as i32);
                    let (bx, by) = (sx - b.at.0 - pb.x as i32, sy - b.at.1 - pb.y as i32);
                    // (its box ends with its ink: what is wider goes on past that)
                    let (ex, ey) = (bx.clamp(0, pb.w.max(1) as i32 - 1), by.clamp(0, pb.h.max(1) as i32 - 1));
                    let past = (bx - ex).abs() > i32::from(off.0 > 0.05) || (by - ey).abs() > i32::from(off.1 > 0.05);
                    if past || had.get(ey as usize * pb.w + ex as usize).is_none_or(|a| *a < 48) {
                        *(if sx < count { &mut before } else { &mut there }) += 1;
                    }
                }
            }
            (before, there)
        };
        let (more, less) = (only(self, was), only(was, self));
        let digit = (was.ink.iter().filter(|a| **a > 128).count() / 48).max(3);
       
        more.1.max(less.1) > digit && more.0.max(less.0) <= digit
    }
}

impl Lifted {
    /// How much of the box's pixel the words cover.
    #[cfg(test)]
    fn ink_at(&self, x: usize, y: usize) -> u8 {
        let p = &self.words;
        if x >= p.x && y >= p.y && x < p.x + p.w && y < p.y + p.h { self.ink[(y - p.y) * p.w + x - p.x] } else { 0 }
    }
}

/// The least (or the greatest: `pick`, with the value that never wins) of each pixel and its neighbours `r` away
/// along and across.
pub fn spread(v: &mut [u8], w: usize, h: usize, r: usize, pick: impl Fn(u8, u8) -> u8 + Copy, never: u8) {
    if w == 0 || h == 0 || r == 0 {
        return;
    }
    // across: each line with itself moved by up to r either way (whole lines at a time: sixteen pixels a step)
    let mut wider = vec![never; w + 2 * r];
    for y in 0..h {
        let row = &mut v[y * w..(y + 1) * w];
        wider[r..r + w].copy_from_slice(row);
        row.copy_from_slice(&wider[..w]);
        for d in 1..=2 * r {
            for (a, b) in row.iter_mut().zip(&wider[d..d + w]) {
                *a = pick(*a, *b);
            }
        }
    }
    // down: each line with the lines up to r above and under it
    let before = v.to_vec();
    for y in 0..h {
        let row = &mut v[y * w..(y + 1) * w];
        for n in y.saturating_sub(r)..=(y + r).min(h - 1) {
            if n != y {
                for (a, b) in row.iter_mut().zip(&before[n * w..(n + 1) * w]) {
                    *a = pick(*a, *b);
                }
            }
        }
    }
}

/// How bright a pixel is as ink of the words' own colour (0 to 255: all ink): the least of its red, green and blue, each
/// against the words' own. White words: just the least of the three. The gold quality's (255, 198, 75) by their red and
/// green, the rainbow quality's by their green and blue (each letter runs from (79, 207, 255) at its top to (255, 144,
/// 235) at its foot). So a blue petal is no gold ink, however bright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    White,
    Gold,
    Rainbow,
}

impl Tint {
    fn of(quality: usize) -> Tint {
        match quality {
            GOLD => Tint::Gold,
            RAINBOW => Tint::Rainbow,
            _ => Tint::White,
        }
    }

    /// `px`: blue, green, red.
    fn ink(self, px: &[u8]) -> u8 {
        // (against 198, 144 and 235: times 255 and divided, in whole numbers)
        let of = |v: u8, full: u32| (u32::from(v) * 255 / full).min(255) as u8;
        match self {
            Tint::White => px[0].min(px[1]).min(px[2]),
            Tint::Gold => px[2].min(of(px[1], 198)),
            Tint::Rainbow => of(px[1], 144).min(of(px[0], 235)),
        }
    }
}

/// How much of a pixel is ink (0 to 255) for each ground behind it and each brightness of it: [ground * 256 + seen].
fn inks() -> &'static [u8] {
    static TABLE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = vec![0u8; 65536];
        for g in 0..256usize {
            for v in 0..256usize {
                let (seen, ground) = (v as f32, g as f32);
                let a = ((seen - ground - 14.0) / (255.0 - ground - 14.0).max(1.0)).clamp(0.0, 1.0);
                t[g * 256 + v] = (a * 255.0).round() as u8;
            }
        }
        t
    })
}

/// What an earlier look knew of a row that stands where it stood: the corner it was lifted at (so that two looks lie
/// pixel on pixel), half its height, and its quality (0: none known).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Known {
    pub at: (i32, i32),
    pub half: f64,
    pub quality: usize,
    /// The part of the box its picture was lifted from (two looks' pictures then lie pixel on pixel too: the part's
    /// edges are on whole pixels at 1080p and 4K, and a hundredth of a pixel would move them).
    pub pic: Part,
}

/// What the picture says of the strip around a bar.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Strip {
    /// There, and how strongly it shows against the strength it was looked for at (1: as strongly).
    There(f32),
    /// The picture shows the world as it is where the strip would be: no row.
    Not,
    /// It cannot be told: the row hardly shows yet, or the world there is the strip's own colour.
    Unsure,
}

/// Whether a row's strip is there in a part of the game's picture (its corner at `at`), the row's left edge at `left`
/// and its middle line at `mid` (client pixels). The strip darkens the world by a known share, and its upper and
/// lower edge are sharp: the two lines of pixels just inside are what the two just outside are, under the strip.
/// Looked at along the row's even part from `from` units on (right of the picture, and of the glow that the gold and
/// rainbow qualities lay over the strip's left end), above and under, in short stretches: the mean of each says how
/// far it is from the world as it is (0) to the world under the strip (1), and the middle one of them all counts.
///
/// (Measured two pixels from the edge: on 252 rows of the recorded pictures 0.92 to 1.00, at places without a row 0.23
/// at most; that much, not 0, because the strip's soft shadow is taken out of the world outside. On a meadow of
/// flowers in play 1.15 to 1.23, and 0.39 at most. The world further off, or taken pixel by pixel, says far less: on
/// that meadow a row was not seen in every third look.)
fn strip_there(m: &Mat, at: (i32, i32), place: (f64, f64), strong: f32, k: f64, from: f64) -> Strip {
    let told = strip_at(m, at, place, strong, k, from, [1.0, 2.0]);
    // (a game that draws smaller than its window, and is stretched to it, has a softer edge: where pixels are small, a
    // line further off says as much)
    if told == Strip::Not && k > 0.7 { strip_at(m, at, place, strong, k, from, [3.0, 4.0]) } else { told }
}

/// `strip_there` by the lines so many pixels inside and outside the strip's edge.
fn strip_at(m: &Mat, at: (i32, i32), place: (f64, f64), strong: f32, k: f64, from: f64, off: [f64; 2]) -> Strip {
    let (asked, all) = stretches(m, at, place, strong, k, from, off);
    let mut shares: Vec<f32> = all.iter().filter(|[_, world, under]| far(*under, *world) >= 6.0).map(|[within, world, under]| way(*within, *world, *under)).collect();
    // (where the world is the strip's own colour in more than half of the stretches, it cannot be told)
    if shares.len() * 2 < asked.max(8) {
        return Strip::Unsure;
    }
    // (Of an even number, the better of the two in the middle: where a level edge of the world lies along one of the
    // strip's own, the half of them along that one says nothing sensible, and the other half that the strip is there.)
    shares.sort_by(f32::total_cmp);
    let (a, b) = (shares[(shares.len() - 1) / 2], shares[shares.len() / 2]);
    let middle = if (a - 1.0).abs() < (b - 1.0).abs() { a } else { b };
    if (0.62..=1.8).contains(&middle) { Strip::There(middle) } else { Strip::Not }
}

/// For `strip_at`: the stretches along a row's upper and lower edge that lie in the part, and how many
/// were asked for. Of each, the mean of the lines so many pixels inside the edge; the world there, by the lines as far
/// outside; and what that is under the strip.
fn stretches(m: &Mat, at: (i32, i32), (left, mid): (f64, f64), strong: f32, k: f64, from: f64, off: [f64; 2]) -> (usize, Vec<[[f32; 3]; 3]>) {
    const TO: f64 = 602.0;
    const LONG: f64 = 36.0;
    let half = ROW.1;
    let (mut all, mut asked) = (vec![], 0);
    for side in [-1.0, 1.0] {
        let edge = mid + side * half * k;
        let lines = |to: f64| off.map(|o| (edge + side * to * o).floor() as i32 - at.1);
        let (inside, outside) = (lines(-1.0), lines(1.0));
        for n in 0..((TO - from) / LONG) as usize {
            let u = from + LONG * n as f64;
            let (x0, x1) = ((left + u * k).floor() as i32 - at.0, (left + (u + LONG) * k).floor() as i32 - at.0);
            asked += 1;
            if inside.iter().chain(&outside).any(|y| *y < 0 || *y >= m.h as i32) || x0 < 0 || x1 > m.w as i32 || x1 <= x0 {
                continue;
            }
            // (the mean of a line there, and how much of it the strip covers; the world outside with the strip's shadow
            // taken out)
            let mean = |y: i32| {
                let mut sum = [0f32; 3];
                for x in x0..x1 {
                    let c = rgb(m, x, y);
                    (0..3).for_each(|i| sum[i] += c[i]);
                }
                (sum.map(|v| v / (x1 - x0) as f32), strip(u + LONG / 2.0, (f64::from(y + at.1) + 0.5 - mid) / k, ROW.0, half, k) * strong)
            };
            let (a, b) = (inside.map(mean), outside.map(mean));
            let within = [0, 1, 2].map(|i| (a[0].0[i] + a[1].0[i]) / 2.0);
            let world = [0, 1, 2].map(|i| b.iter().map(|(c, shadow)| (c[i] - STRIP[i] * shadow) / (1.0 - shadow)).sum::<f32>() / 2.0);
            let covers = (a[0].1 + a[1].1) / 2.0;
            all.push([within, world, [0, 1, 2].map(|i| world[i] * (1.0 - covers) + STRIP[i] * covers)]);
        }
    }
    (asked, all)
}

/// Whether a strip lies over a busy ground there, told by how much calmer the picture is under it: it takes four tenths of
/// every difference away. (`strip_there` goes by a few lines of pixels along the edge, and on a ground of many small
/// things those say little. On a drawn meadow at 720p the picture was 0.61 as busy under a row's strip as beside it, and
/// 0.92 at least at 4,000 places without one.)
fn calmer(m: &Mat, at: (i32, i32), (left, mid): (f64, f64), k: f64, from: f64) -> bool {
    let (x0, x1) = ((left + from * k).floor() as i32 - at.0, (left + 602.0 * k).floor() as i32 - at.0);
    // (how far the colours there are from their mean, in the middle, over the lines so far above and under the middle one)
    let busy = |near: f64, far: f64| -> Option<f32> {
        let (mut sum, mut squares, mut n) = ([0f32; 3], [0f32; 3], 0f32);
        for (a, b) in [(-far, -near), (near, far)] {
            for y in (mid + a * k).round() as i32 - at.1..(mid + b * k).round() as i32 - at.1 {
                if y < 0 || y >= m.h as i32 || x0 < 0 || x1 > m.w as i32 {
                    return None;
                }
                for c in (x0..x1).map(|x| rgb(m, x, y)) {
                    (0..3).for_each(|i| (sum[i], squares[i]) = (sum[i] + c[i], squares[i] + c[i] * c[i]));
                    n += 1.0;
                }
            }
        }
        Some((0..3).map(|i| (squares[i] / n - (sum[i] / n).powi(2)).max(0.0).sqrt()).sum::<f32>() / 3.0)
    };
    // (clear of the words, whose tallest letters end 28 units from the middle line, and of the strip's soft shadow)
    busy(30.0, 54.0).zip(busy(58.0, 88.0)).is_some_and(|(under, beside)| beside > 14.0 && under < 0.78 * beside)
}

/// For finding out what is not repeated: where in a part of the game's picture (its corner at `at`) a row seems to
/// stand whose bar was not found, or that has none: how far under the list's top (units), and which kind of row. Rows
/// at rest stand at even places down the list, so only those are looked at: whether the picture is darkened there as a
/// row's strip darkens it, with something as bright as words on it.
/// - the ordinary row (a bar hidden by something, or drawn in a way this does not know);
/// - the row for Research Points, which has no bar (by the game's files: a grey strip, (51, 51, 51) at half strength,
///   98 units tall, even up to 430 units along, with an Aniimo's head at its left end and words from 232 units on).
pub fn strips(m: &Mat, at: (i32, i32), p: &Place) -> Vec<(f64, &'static str)> {
    let mut found = vec![];
    if m.c < 3 {
        return found;
    }
    for slot in 0..5 {
        let down = ROW.1 + ROW.2 * f64::from(slot);
        let seen = |u: f64, v: f64| {
            let (x, y) = ((p.left + u * p.k).floor() as i32 - at.0, (p.top + (down + v) * p.k).floor() as i32 - at.1);
            (x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32).then(|| rgb(m, x, y))
        };
        // (as bright as words, at a fiftieth to a half of the places where a line of them would be)
        let words = |from: f64| {
            let (mut lit, mut all) = (0, 0);
            for n in 0..60 {
                for v in [-12.0, -6.0, 0.0, 6.0, 12.0] {
                    let Some(c) = seen(from + 6.0 * f64::from(n), v) else { continue };
                    all += 1;
                    lit += i32::from(c[0].min(c[1]).min(c[2]) >= 200.0);
                }
            }
            all > 200 && lit * 50 >= all && lit * 2 <= all
        };
        if matches!(strip_there(m, at, (p.left, p.top + down * p.k), 1.0, p.k, WORDS + 7.0), Strip::There(_)) && words(WORDS + 7.0) {
            found.push((down, "an ordinary row"));
            continue;
        }
        let mut shares: Vec<f32> = vec![];
        for n in 0..16 {
            for side in [-1.0, 1.0] {
                let u = 250.0 + 11.0 * f64::from(n);
                let (Some(inside), Some(out)) = (seen(u, side * 42.0), seen(u, side * 60.0)) else { continue };
                // (where the world is light enough for the grey to show on it)
                if out.iter().sum::<f32>() - 153.0 >= 30.0 {
                    shares.push(share(inside, out, [51.0; 3]));
                }
            }
        }
        shares.sort_by(f32::total_cmp);
        if shares.len() >= 16 && (0.35..=0.65).contains(&shares[shares.len() / 2]) && shares[shares.len() / 4] > 0.3 && words(232.0) {
            found.push((down, "Research Points"));
        }
    }
    found
}

/// Which quality a bar is and how strongly it shows, from its colour and the ground beside it in a part of the game's
/// picture (its corner at `at`). None where the part does not hold the ground beside the bar.
fn bar_shows(m: &Mat, at: (i32, i32), p: &Place, b: &Bar) -> Option<(usize, f32, [f32; 3])> {
    let k = p.k;
    let (left, mid) = (b.x - BAR.0 * k, b.y);
    let (xl, xr) = ((left + BESIDE.0 * k).floor() as i32 - at.0, (left + BESIDE.1 * k).floor() as i32 - at.0);
    let (y0, y1) = ((mid - 10.0 * k).floor() as i32 - at.1, (mid + 10.0 * k).floor() as i32 - at.1);
    if m.c < 3 || xl < 0 || y0 < 0 || xr >= m.w as i32 || y1 >= m.h as i32 {
        return None;
    }
    let mut ground = [0f32; 3];
    let n = (y1 - y0 + 1) as f32 * 2.0;
    for y in y0..=y1 {
        let (l, r) = (rgb(m, xl, y), rgb(m, xr, y));
        (0..3).for_each(|i| ground[i] += (l[i] + r[i]) / n);
    }
    let (quality, strong) = quality_of(b.colour, ground, &b.thirds);
    Some((quality, strong, ground))
}

/// The row with this bar, lifted out of a part of the game's picture (its corner at `at`). None where the part does
/// not hold the whole row, where the picture shows no strip around the bar, or where there are no words beside it (a
/// row has both; a bar alone is something else, or a row that has only begun to come in). `known`: what an earlier
/// look had of this row: it is then taken to be one.
pub fn lift(m: &Mat, at: (i32, i32), p: &Place, b: &Bar, known: Option<Known>) -> Option<Lifted> {
    let k = p.k;
    let (left, mid) = (b.x - BAR.0 * k, b.y);
    let (x0, y0) = known.map_or(((left - AROUND * k).floor() as i32 - 1, (mid - (BOX_HALF + AROUND) * k).floor() as i32 - 1), |n| n.at);
    let w = (((LIST_WIDE + AROUND) * k).ceil() as i32 + 3).min(at.0 + m.w as i32 - x0);
    let h = (2.0 * (BOX_HALF + AROUND) * k).ceil() as i32 + 3;
    if m.c < 3 || x0 < at.0 || y0 < at.1 || y0 + h > at.1 + m.h as i32 || f64::from(w) < (WORDS + 200.0) * k {
        return None;
    }
    let (w, h) = (w as usize, h as usize);
    // (the box's pixel `x`, `y` in the part; and in units from the row's left edge and middle line)
    let seen = |x: usize, y: usize| rgb(m, x0 - at.0 + x as i32, y0 - at.1 + y as i32);
    let u_of = |x: usize| (f64::from(x0) + x as f64 + 0.5 - left) / k;
    let v_of = |y: usize| (f64::from(y0) + y as f64 + 0.5 - mid) / k;
    let col = |u: f64| ((left + u * k).floor() as i32 - x0).clamp(0, w as i32 - 1) as usize;
    let line = |v: f64| ((mid + v * k).floor() as i32 - y0).clamp(0, h as i32 - 1) as usize;

    // how strongly the row shows: its bar against the quality's own colour
    let (mut quality, mut strong, ground) = bar_shows(m, at, p, b)?;
    // (a bar that fades over a ground of many colours may lie off every quality's line: the row is then the one it
    // was, as strong as its bar is along that quality's line)
    if let Some(q) = known.map(|n| n.quality).filter(|q| quality == 0 && (1..=RAINBOW).contains(q)) {
        let s = share(b.colour, ground, colour_of(q));
        if s > 0.05 && far(b.colour, [0, 1, 2].map(|n| ground[n] + (colour_of(q)[n] - ground[n]) * s)) < 90.0 {
            (quality, strong) = (q, s);
        }
    }
    // (a bar of no quality known is drawn as seen: its colour says nothing of how strongly the row shows; the strip
    // does, below)
    let plain = quality == 0;
    let (mut bar, mut strong) = if plain { (b.colour, 1.0) } else { (colour_of(quality), if strong > 0.93 { 1.0 } else { strong }) };
    if strong < 0.08 {
        return None;
    }
    // the strip around it
    let from = if quality == RAINBOW { 386.0 } else if quality == GOLD { 242.0 } else { WORDS + 7.0 };
    let mut told = strip_there(m, at, (left, mid), strong, k, from);
    // (a bar in exactly a quality's colour, standing exactly where rows stand, has a second way to be a row's)
    if known.is_none() && told == Strip::Not && !plain && strong == 1.0 && (left - p.left).abs() < 6.0 * k && push_of((mid - p.top) / k - ROW.1).is_some() && calmer(m, at, (left, mid), k, from) {
        told = Strip::There(1.0);
    }
    // A row that is new is one where the picture shows its strip, or where nothing can be told of the strip (the
    // world there is its colour) and its bar shows well. A faint bar in a quality's colour with no strip to be seen
    // around it is as likely a pale thing of the world: a row that comes in is then taken a look later.
    if known.is_none() && (told == Strip::Not || (told == Strip::Unsure && !plain && strong < 0.5)) {
        return None;
    }
    // (Every row of the game has a quality, and a bar in its colour. One of another colour may still be a row's on a
    // screen whose colours are shifted, but then it stands exactly where rows stand.)
    if known.is_none() && plain {
        let down = (mid - p.top) / k - ROW.1;
        let off = (down - (down / ROW.2).round() * ROW.2).abs();
        if !matches!(told, Strip::There(_)) || off > 3.0 || (left - p.left).abs() > 6.0 * k {
            return None;
        }
    }
    let half = ROW.1;
    if let (true, Strip::There(share)) = (plain, told)
        && share < 0.93
    {
        // (the row is fading: as strong as its strip shows; and its bar's own colour is what is seen with the ground
        // taken out)
        strong = share.clamp(0.08, 1.0);
        bar = [0, 1, 2].map(|n| (ground[n] + (b.colour[n] - ground[n]) / strong).clamp(0.0, 255.0));
    }

    // The words: brighter than what is behind them. What is behind is what is left when everything narrower than a
    // stroke is taken away (the least, then the greatest, over a little square).
    // (Looked for a little inside the strip: at its very edge a line of the world just outside it, where that is
    // light, would be taken for a stroke along the row.)
    let (tx, ty0, ty1) = (col(WORDS).saturating_sub(1), line(-half + 4.0), line(half - 4.0) + 1);
    let tint = Tint::of(quality);
    let (tw, th) = (w - tx, ty1 - ty0);
    let mut lit = vec![0u8; tw * th];
    for y in 0..th {
        let first = ((y0 - at.1) as usize + ty0 + y) * m.w + (x0 - at.0) as usize + tx;
        let from = &m.data[first * m.c..(first + tw) * m.c];
        for (to, px) in lit[y * tw..(y + 1) * tw].iter_mut().zip(from.chunks_exact(m.c)) {
            *to = tint.ink(px);
        }
    }
    let mut behind = lit.clone();
    let r = (5.5 * k).ceil() as usize;
    spread(&mut behind, tw, th, r, u8::min, 255);
    spread(&mut behind, tw, th, r, u8::max, 0);
    // (the ink of each pixel; and the most in each column of the middle band, where every line of words has ink)
    let table = inks();
    let (band0, band1) = (line(-34.0).saturating_sub(ty0).min(th), (line(34.0) + 1).saturating_sub(ty0).min(th));
    let (mut ink, mut most) = (lit, vec![0u8; tw]);
    for y in 0..th {
        let in_band = y >= band0 && y < band1;
        for x in 0..tw {
            let a = table[usize::from(behind[y * tw + x]) * 256 + usize::from(ink[y * tw + x])];
            ink[y * tw + x] = a;
            if in_band {
                most[x] = most[x].max(a);
            }
        }
    }
    // (At the strip's upper and lower edge, further out than any letter of one line is, the world just outside shines in
    // where it is light: what is ink there and not the end of a letter's stroke is none. But of two lines' the upper
    // one's marks, those of É or Ấ, stand out there, clear of their letters: narrow, and close over one's ink.)
    let (mark, over) = ((24.0 * k) as usize + 1, (7.0 * k).ceil() as i32);
    for (from, out) in [(line(-46.0), -1i32), (line(46.0), 1)] {
        let mut y = from as i32 - ty0 as i32 + out;
        while y >= 0 && y < th as i32 && y - out >= 0 && y - out < th as i32 {
            let (inner, row) = ((y - out) as usize * tw, y as usize * tw);
            let mut x = 0;
            while x < tw {
                let to = (x..tw).find(|x| ink[row + x] <= 40).unwrap_or(tw);
                let near = x.saturating_sub(1)..(to + 1).min(tw);
                let on_a_letter = |ink: &[u8]| to - x <= mark && (2..=over).map(|n| y - out * n).filter(|y| (0..th as i32).contains(y)).any(|y| near.clone().any(|x| ink[y as usize * tw + x] > 128));
                if to > x && !near.clone().any(|x| ink[inner + x] > 40) && !on_a_letter(&ink) {
                    ink[row + x..row + to].fill(0);
                }
                x = to + 1;
            }
            y += out;
        }
    }
    // They end at the first gap wider than any between two of them. A column is the words' where it is clearly ink (a
    // letter's stroke), or faintly so right after one that is: a bright thin thing of the world further on is seldom
    // as bright as ink, and is not the words going on.
    // (Clearly: six tenths of the words' own ink, which is what their first letters have: while a row comes in, its
    // words are fainter than the row.)
    let faintly = (64.0 * strong) as u8;
    let own = most[..((120.0 * k) as usize).min(tw)].iter().copied().max().unwrap_or(0);
    let clearly = ((0.6 * f32::from(own)) as u8).max(faintly);
    // (On a small picture a stroke is hardly wider than a pixel. One that lies between two columns or two lines, the "1" of
    // a count or a dash in a name, is clear ink in neither of the two, but in both together: such a pair counts as clear
    // where it is blank on both sides of it.)
    let mut shared = vec![false; if k < SMALL { tw * th } else { 0 }];
    let mut upright = vec![false; tw];
    if k < SMALL {
        let blank = 40;
        for (step, dx, dy) in [(1, 1, 0), (tw, 0, 1)] {
            for y in dy..th.saturating_sub(2 * dy) {
                for x in dx..tw.saturating_sub(2 * dx) {
                    let i = y * tw + x;
                    let (a, b) = (ink[i], ink[i + step]);
                    if a.max(b) <= clearly && u16::from(a) + u16::from(b) > u16::from(clearly) && ink[i - step].max(ink[i + 2 * step]) <= blank {
                        (shared[i], shared[i + step]) = (true, true);
                    }
                }
            }
        }
        // (and an upright one over three quarters of a digit's height, however faint, that stands out on both sides)
        let tall = line(-14.0).max(ty0) - ty0..=line(17.0).min(ty1 - 1) - ty0;
        for x in 2..tw.saturating_sub(2) {
            let alone = |y: &usize| {
                let i = y * tw + x;
                ink[i] > faintly && ink[i - 2].max(ink[i + 2]).saturating_add(25) <= ink[i] && ink[i - 1].max(ink[i + 1]) <= ink[i]
            };
            if tall.clone().filter(alone).count() * 4 >= tall.clone().count() * 3 {
                tall.clone().filter(alone).for_each(|y| shared[y * tw + x] = true);
                upright[x] = true;
            }
        }
    }
    //
    // A count can stand further off than that. Behind a name on two lines it is behind the name's box, and those leave
    // the row's middle line free (they have clear ink in a seventh of the columns there at most, one line has it in a
    // quarter and more). Behind a full-width bracket, which has a blank of its own, it is up to 70 units off, and taken
    // for a count where it begins with an "x": no higher and no lower than a small letter, and with ink above and under
    // from the first. A count's own signs stand close together, and nothing follows them. (Every row has a count, by the
    // game's script, but for a thing of which none came.)
    let inked = |x: usize, v0: f64, v1: f64| (line(v0).max(ty0)..=line(v1).min(ty1 - 1)).any(|y| ink[(y - ty0) * tw + x] > clearly);
    let stroke = |x: usize, v0: f64, v1: f64| inked(x, v0, v1) || !shared.is_empty() && (line(v0).max(ty0)..=line(v1).min(ty1 - 1)).any(|y| shared[(y - ty0) * tw + x]);
    let an_x = |x: usize| {
        let (top, foot, wide) = (-13.0 - 1.0 / k, 24.0 + 1.0 / k, |units: f64| x..(x + 1 + (units * k) as usize).min(tw));
        wide(13.0).all(|x| !inked(x, -50.0, top) && !inked(x, foot, 50.0)) && wide(6.0).any(|x| stroke(x, top, -2.0)) && wide(6.0).any(|x| stroke(x, 12.0, foot))
    };
    // (The count by its look: such an "x", its four arms ink and the middle of none of its four sides, and close behind
    // it a digit, as tall as a capital letter. No word of any name begins so, in none of the game's languages. Given
    // is its last column: signs follow each other within 10 units, each a digit or, narrow and with a digit behind it, a
    // comma; what is taller, or neither, is the world's.)
    let tall = 24.0 + 1.0 / k;
    let a_count = |x: usize| {
        if !an_x(x) {
            return None;
        }
        // (its four arms, then the middle of its sides, then its own middle: how much of each is ink)
        let parts = |x: usize| {
            let mut parts = [(0u32, 1u32); 9];
            for y in line(-8.5).max(ty0)..=line(20.5).min(ty1 - 1) {
                for (i, a) in ink[(y - ty0) * tw..][x.min(tw)..tw].iter().take((26.0 * k) as usize + 1).enumerate() {
                    let (p, q) = (((i as f64 + 0.5) / k - 13.0) / 13.0, (v_of(y) - 6.1) / 15.0);
                    let (right, low, off) = (usize::from(p > 0.0), usize::from(q > 0.0), p.abs() - q.abs());
                    if p.abs().max(q.abs()) < 0.35 {
                        parts[8] = (parts[8].0 + u32::from(*a), parts[8].1 + 1);
                    }
                    let part = if off.abs() < 0.25 { right + 2 * low } else if off > 0.6 { 4 + right } else if off < -0.6 { 6 + low } else { continue };
                    parts[part] = (parts[part].0 + u32::from(*a), parts[part].1 + 1);
                }
            }
            parts.map(|(sum, n)| sum / n)
        };
        let looks = |part: &[u32; 9]| part[..4].iter().min() >= part[4..8].iter().max().map(|most| most + u32::from(own) / 5).as_ref();
        // (on a small picture it may begin a pixel sooner or later than its first clear ink, or between two. Two upright
        // strokes can look so too, but have nothing in the middle; and a "W" of a long name, whose letters are smaller, but
        // then more letters follow)
        let sure = looks(&parts(x));
        if !sure {
            let near: Vec<[u32; 9]> = if k < SMALL { (x.saturating_sub(1)..=x + 1).map(parts).collect() } else { Vec::new() };
            let between = near.windows(2).map(|two| std::array::from_fn(|i| (two[0][i] + two[1][i]) / 2));
            if !near.iter().copied().chain(between).any(|a| looks(&a) && a[8] * 4 >= a[..4].iter().sum()) {
                return None;
            }
        }
        // (from the "x" on: its own last column may stand alone, or touch the first digit; what goes on over the signs'
        // top or foot in half of a digit's columns is the world's)
        let a_sign = |x: usize| inked(x, -tall, tall + 8.0);
        let goes_on = |x: usize| [line(-tall), line(tall + 8.0)].iter().any(|y| (y - 1..=y + 1).all(|y| ink[(y - ty0) * tw + x] > clearly));
        // (the next piece of ink behind a column: from, to, and whether it is a digit: a "4" on a small picture has only the
        // end of its foot in the lowest line of pixels)
        let foot = if k < SMALL { 15.0 - 1.0 / k } else { 15.0 };
        let next = |last: usize| {
            let a_sign = |x: usize| a_sign(x) || upright[x];
            let from = (last + 1..(last + 2 + usize::from(k < SMALL) + (18.0 * k) as usize).min(tw)).find(|x| a_sign(*x))?;
            let to = (from..tw).find(|x| !a_sign(*x)).unwrap_or(tw);
            let has = |v0: f64, v1: f64| (from..to).any(|x| stroke(x, v0, v1));
            let first = from..to.min(from + 1 + (26.0 * k) as usize);
            Some((from, to, has(-tall, -12.0) && has(foot, tall) && first.clone().filter(|x| goes_on(*x)).count() * 2 < first.len()))
        };
        let (mut last, mut digits, mut followed) = (x + (24.0 * k) as usize, 0, false);
        while let Some((from, to, a_digit)) = next(last) {
            if a_digit {
                digits += 1;
            } else if if digits == 0 { to > x + 2 + (28.0 * k) as usize } else { to - from > 1 + (14.0 * k) as usize || !next(to - 1).is_some_and(|n| n.2) } {
                followed = true;
                break;
            }
            last = to - 1;
        }
        (digits > 0 && (sure || !followed)).then_some(last)
    };
    // (A name longer than its box has its count behind the box, to the pixel, whether it is on two lines, cut off at the
    // end of one, or its second line hangs below.)
    let box_end = WORDS + NAME.0 + NAME.1;
    let boxed = |most: &[u8]| (col(box_end - 1.0 / k)..=col(box_end + 3.0 + 1.0 / k)).map(|x| x - tx).find(|x| most[*x] > clearly && a_count(*x).is_some());
    let two_lines = |last: usize| (0..=last).filter(|x| inked(*x, -3.0, 3.0)).count() * 5 < last;
    let count_behind = |most: &[u8], boxed: Option<usize>, last: usize| {
        let u = u_of(tx + last);
        let first = |u0: f64, u1: f64| (col(u0)..=col(u1)).map(|x| x - tx).find(|x| most[*x] > clearly);
        if boxed.is_some_and(|x| x > last) {
            boxed
        } else if (WORDS + 0.45 * NAME.0..box_end - NAME.1).contains(&u) && two_lines(last) {
            first(box_end - 5.0, box_end + 13.0)
        } else {
            first(u + 60.0, u + 72.0 + 1.0 / k).filter(|x| an_x(*x))
        }
    };
    // (their last column, the end, what is between a name and a count further off, and whether a count was told by its look)
    let ends = |most: &[u8]| {
        let boxed = boxed(most);
        let (mut last, mut end, mut between) = (0, tw, None);
        for (x, a) in most.iter().enumerate() {
            if x < last {
                continue;
            }
            // (blanks inside a name go up to 60 units, 58.6 between the two full-width brackets of "』（"; and the pixel that
            // a stroke may lie further on, on a small picture, where one unit is a quarter of a pixel)
            let (gap, widest) = ((x - last) as f64, f64::from(u8::from(k < 0.3)) + if between.is_none() { 60.0 * k } else { 30.0 * k });
            if *a > clearly && (boxed == Some(x) || (20.0 * k..=widest).contains(&gap)) && let Some(to) = a_count(x) {
                return (to, to + 2, between, true);
            }
            if (*a > clearly && gap <= widest) || (*a > faintly && gap <= 10.0 * k + 1.0) {
                last = x;
            } else if gap > widest {
                match if between.is_none() { count_behind(most, boxed, last) } else { None } {
                    Some(count) if count >= x => {
                        between = Some((last + 2, count - 1));
                        if let Some(to) = a_count(count) {
                            return (to, to + 2, between, true);
                        }
                        last = count;
                    }
                    _ => {
                        end = last + 2;
                        break;
                    }
                }
            }
        }
        (last, end, between, false)
    };
    let mut found = ends(&most);
    // (No count: a dash or a letter that a stroke's pixels share may be missing in the middle. With those there may be one.)
    if !found.3 && !shared.is_empty() {
        let more: Vec<u8> = most.iter().enumerate().map(|(x, a)| if (band0..band1).any(|y| shared[y * tw + x]) { (*a).max(clearly.saturating_add(1)) } else { *a }).collect();
        found = Some(ends(&more)).filter(|again| again.3).unwrap_or(found);
    }
    let (last, end, between, _) = found;
    let end = end.min(tw);
    // (what is between the name and such a count is the world's; and so is what is further from the middle than any
    // letter of a name on one line reaches: 38 units, the marks over Vietnamese capitals)
    if !two_lines(last) {
        (0..th).filter(|y| v_of(ty0 + y).abs() > 46.0).for_each(|y| ink[y * tw..(y + 1) * tw].fill(0));
    }
    if let Some((from, to)) = between {
        (0..th).for_each(|y| ink[y * tw + from..y * tw + to].fill(0));
    }
    // (kept: the columns up to there)
    if end < tw {
        for y in 0..th {
            ink.copy_within(y * tw..y * tw + end, y * end);
        }
        ink.truncate(end * th);
    }
    let count = ink.iter().filter(|a| **a > (51.0 * strong) as u8).count();
    if (count as f64) < 156.0 * k * k {
        return None;
    }
    let wide = ROW.0.max(u_of(tx + last) + AFTER_WORDS).min(LIST_WIDE);
    let words = Part { x: tx, y: ty0, w: end, h: th };

    // their colour: white, but for the gold and rainbow qualities, whose words have a colour of their own, taken
    // line by line from where a pixel is all ink
    let mut ink_colour = vec![[255u8; 3]; th];
    if tint != Tint::White {
        let mut known: Vec<Option<[f32; 3]>> = vec![None; th];
        for y in 0..th {
            let (mut sum, mut n) = ([0f32; 3], 0f32);
            for x in 0..end {
                if f32::from(ink[y * end + x]) >= 217.0 * strong {
                    let c = seen(tx + x, ty0 + y);
                    let most = c[0].max(c[1]).max(c[2]).max(1.0);
                    (0..3).for_each(|i| sum[i] += c[i] * 255.0 / most);
                    n += 1.0;
                }
            }
            if n >= 2.0 {
                known[y] = Some([sum[0] / n, sum[1] / n, sum[2] / n]);
            }
        }
        let usual = if quality == GOLD { QUALITY[GOLD - 1] } else { [0, 1, 2].map(|n| (RAINBOW_WORDS[0][n] + RAINBOW_WORDS[1][n]) / 2.0) };
        for y in 0..th {
            let near = (0..th).filter(|n| known[*n].is_some()).min_by_key(|n| n.abs_diff(y));
            let c = near.and_then(|n| known[n]).unwrap_or(usual);
            ink_colour[y] = [c[0] as u8, c[1] as u8, c[2] as u8];
        }
    }

    // The picture: what differs from the ground behind it. The ground is taken from beside the picture's box (left
    // and right of it, across) and from above and under it (down), where the strip's own part is known: a line or an
    // edge of the world that runs through the box either way is told from the picture by one of the two.
    let (px0, px1, py0, py1) = match known {
        Some(n) if n.pic.x >= 2 && n.pic.x + n.pic.w + 1 < w && n.pic.y + n.pic.h <= h && n.pic.w > 0 => (n.pic.x, n.pic.x + n.pic.w, n.pic.y, n.pic.y + n.pic.h),
        _ => (col(PICTURE.0 - PICTURE.1), col(PICTURE.0 + PICTURE.1), line(-PICTURE.1), line(PICTURE.1) + 1),
    };
    // (the ground left of it: the one or two pixels before it that are clear of the bar, which on a small picture
    // ends less than two pixels before the picture's part)
    let clear = |x: usize| f64::from(x0) + x as f64 >= left + (BAR.0 + BAR.1) * k + 0.25;
    let lefts: Vec<usize> = [px0 - 2, px0 - 1].into_iter().filter(|x| clear(*x)).collect();
    let lefts = if lefts.is_empty() { vec![px0] } else { lefts };
    let (above, under) = (py0.saturating_sub(3), (py1 + 2).min(h - 1));
    let strips = Strips::new(k, wide, half, &u_of, &v_of, px1, h);
    let strip_at = |x: usize, y: usize| strips.at(x, y) * strong;
    let world = |x: usize, y: usize| {
        let (c, s) = (seen(x, y), strip_at(x, y));
        [0, 1, 2].map(|i| (c[i] - STRIP[i] * s) / (1.0 - s).max(0.2))
    };
    let pic = Part { x: px0, y: py0, w: px1.saturating_sub(px0), h: py1 - py0 };
    // (the world above and under the picture, for each of its columns)
    let ends: Vec<([f32; 3], [f32; 3])> = (px0..px1).map(|x| (world(x, above), world(x, under))).collect();
    // (a gold or a rainbow row's glow lies over them as well: its colour there, and how much of the pixel it covers)
    let glow_at = |u: f64, v: f64| match quality {
        GOLD => (GOLD_GLOW, glow(u, v, half, k) * strong),
        RAINBOW => {
            let (colour, covers) = rainbow_glow(u, v, half, k);
            (colour, covers * strong)
        }
        _ => ([0.0; 3], 0.0),
    };
    let mut picture = vec![[0u8; 4]; pic.w * pic.h];
    let (gap, room) = (24.0 * strong, 50.0 * strong + 0.001);
    for y in py0..py1 {
        let l = [0, 1, 2].map(|i| lefts.iter().map(|x| seen(*x, y)[i]).sum::<f32>() / lefts.len() as f32);
        let r = [0, 1, 2].map(|i| (seen(px1, y)[i] + seen(px1 + 1, y)[i]) / 2.0);
        let down = (y - py0) as f32 / (py1 - py0 - 1).max(1) as f32;
        for x in px0..px1 {
            let along = (x - px0) as f32 / (px1 - px0 - 1).max(1) as f32;
            let across = [0, 1, 2].map(|i| l[i] * (1.0 - along) + r[i] * along);
            let ((a, u), s) = (ends[x - px0], strip_at(x, y));
            let (g, over) = glow_at(u_of(x), v_of(y));
            let downward = [0, 1, 2].map(|i| ((a[i] * (1.0 - down) + u[i] * down) * (1.0 - s) + STRIP[i] * s) * (1.0 - over) + g[i] * over);
            let c = seen(x, y);
            let (d, behind) = if far(c, across) <= far(c, downward) { (far(c, across), across) } else { (far(c, downward), downward) };
            let cover = ((d - gap) / room).clamp(0.0, 1.0) * strong;
            if cover > 0.0 {
                // (its own colour, with the ground taken out of a pixel it covers in part)
                let part = (cover / strong).max(0.05);
                let own = [0, 1, 2].map(|i| ((c[i] - behind[i] * (1.0 - part)) / part).clamp(0.0, 255.0) as u8);
                picture[(y - py0) * pic.w + x - px0] = [own[0], own[1], own[2], (cover * 255.0).round() as u8];
            } else {
                // (as seen, and none of it: `clean` may find it to be a dark spot of the thing)
                picture[(y - py0) * pic.w + x - px0] = [c[0] as u8, c[1] as u8, c[2] as u8, 0];
            }
        }
    }

    // On a world of many colours that reckoning of the ground is often wrong, and bits of the world are taken for the
    // thing's. They are of the world's colours, which are all around: what is common there is not the thing's. (Unless
    // the thing itself is of those colours, which shows in its middle: then what differs from the ground counts there,
    // and only further out what the world has not.)
    if strong == 1.0 {
        // (the world's colours as they are under the strip; and, for a gold or a rainbow row, with its glow over them too)
        let (mut world, mut near): (Vec<[f32; 3]>, Vec<[f32; 3]>) = (vec![], vec![]);
        let step = ((2.5 * k).round() as usize).max(1);
        for (u0, u1, v0, v1) in [(165.0, 420.0, -51.0, -37.0), (165.0, 420.0, 38.0, 51.0), (-10.0, 420.0, -80.0, -62.0), (-10.0, 420.0, 62.0, 80.0)] {
            for y in (line(v0)..=line(v1)).step_by(step) {
                for x in (col(u0)..=col(u1)).step_by(step) {
                    let (c, s, (g, a)) = (seen(x, y), strip(u_of(x), v_of(y), wide, half, k), glow_at(u_of(x), v_of(y)));
                    // (as it is under the strip where the thing's picture is; and under the glow, somewhere along it)
                    let c = [0, 1, 2].map(|i| ((c[i] - g[i] * a) / (1.0 - a) - STRIP[i] * s) / (1.0 - s) * 0.58 + STRIP[i] * 0.42);
                    let (g, a) = glow_at([45.0, 70.0, 97.0, 120.0, 150.0][near.len() % 5], 0.0);
                    world.push(c);
                    near.push([0, 1, 2].map(|i| c[i] * (1.0 - a) + g[i] * a));
                }
            }
        }
        // (on a calm world the ground was reckoned well, and this would only cost dark things their shades, and a brown
        // thing in a gold row or a pink one in a rainbow row a good part of itself: the glow is not the world's)
        let mean = [0, 1, 2].map(|i| world.iter().map(|c| c[i]).sum::<f32>() / world.len().max(1) as f32);
        let unruly = world.iter().map(|c| far(*c, mean)).sum::<f32>() / world.len().max(1) as f32;
        let how = ((unruly - CALM) / 15.0).clamp(0.0, 1.0);
        // (While the light with which a gold or rainbow row comes still lies over it, the patches of such a world shine
        // through its strip as bright as ink: it is read once that is nearly gone. The darkest tenth of what is under the
        // strip, against the darkest tenth of what is beside it, says how much there is.)
        // (That is a guess: there are grounds whose one part is lighter than the other by itself, for as long as the row
        // stands. The light lies over the row's bar as well, whose own colour is known: once the middle of the bar has it,
        // there is no light left. Looked at in the picture: a bar found by its colour alone is only said to have it.)
        let bar_lit = || {
            let (x, own): (usize, f32) = (col(BAR.0), bar.iter().sum());
            let (y0, y1) = (line(-24.0), line(24.0));
            let mean = (y0..=y1).map(|y| seen(x, y).iter().sum::<f32>()).sum::<f32>() / (y1 - y0 + 1) as f32;
            (mean - own) / (765.0 - own)
        };
        if quality >= GOLD && known.is_none_or(|n| n.quality != quality) && how > 0.3 && bar_lit() > 0.05 {
            let darkest = |(v0, v1): (f64, f64), under: f32| {
                let mut all: Vec<f32> = [(v0, v1), (-v1, -v0)]
                    .into_iter()
                    .flat_map(|(v0, v1)| (line(v0)..=line(v1)).flat_map(|y| (col(400.0)..=col(620.0)).map(move |x| (x, y))))
                    .map(|(x, y)| seen(x, y).iter().zip(STRIP).map(|(c, s)| c * (1.0 - under) + s * under).sum())
                    .collect();
                let tenth = all.len() / 10;
                *all.select_nth_unstable_by(tenth, f32::total_cmp).1
            };
            let (seen, dark) = (darkest((38.0, 51.0), 0.0), darkest((62.0, 78.0), 0.42));
            if (seen - dark) / (765.0 - dark) > 0.1 {
                return None;
            }
        }
        let common = Common::of(&near);
        let from_middle = |i: usize| (u_of(px0 + i % pic.w) - PICTURE.0).hypot(v_of(py0 + i / pic.w));
        // (how much of each pixel is the thing's by its colour)
        let own: Vec<f32> = picture
            .iter()
            .enumerate()
            .map(|(i, px)| if px[3] == 0 { 0.0 } else { ((2.0 * COMMON - common.share(seen(px0 + i % pic.w, py0 + i / pic.w))) / COMMON).clamp(0.0, 1.0) })
            .collect();
        const MIDDLE: f64 = 36.0;
        let (mut kept, mut all) = (0.0, 0.0);
        for (i, px) in picture.iter().enumerate().filter(|(i, _)| from_middle(*i) < MIDDLE) {
            kept += f32::from(px[3]) * own[i];
            all += f32::from(px[3]);
        }
        let like_the_world = kept < 0.75 * all;
        for (i, px) in picture.iter_mut().enumerate() {
            let own = if like_the_world { own[i].max(((MIDDLE + 14.0 - from_middle(i)) / 14.0).clamp(0.0, 1.0) as f32) } else { own[i] };
            px[3] = (f32::from(px[3]) * (1.0 - how * (1.0 - own))).round() as u8;
        }
    }
    // (a dark spot of the thing that `clean` fills is there whole, in the colour it is seen in: not in one reckoned for
    // a pixel that shows the ground)
    let covers: Vec<u8> = picture.iter().map(|c| c[3]).collect();
    clean(&mut picture, pic.w);
    for (i, c) in picture.iter_mut().enumerate().filter(|(i, c)| c[3] > covers[*i]) {
        let [r, g, b] = seen(px0 + i % pic.w, py0 + i / pic.w).map(|v| v as u8);
        *c = [r, g, b, c[3]];
    }

    let sign = sign_of(&ink, &words, (x0, y0), (left, mid), k);
    Some(Lifted { left, mid, quality, bar, strong, wide, half, at: (x0, y0), size: (w, h), words, ink, ink_colour, pic, picture, sign, tint, settled: false, agreed: 0 })
}

/// A colour that makes up more than this share of the world around a row is the world's (`Common::share`); asked only
/// where that world's colours are this far from their mean (red, green and blue together) or more.
///
/// (Measured on 240 of the game's item pictures laid over a meadow of flowers from play, against their own outlines:
/// of the world 26 to 33% of the thing's size was taken for the thing in the middle case, 4 to 9% with this; and 5% of
/// the thing is lost in place of 2 to 3%.)
const COMMON: f32 = 0.004;
const CALM: f32 = 20.0;

/// How common each colour is in a set of them: counted in cubes of 20 levels a side, each colour shared among the
/// eight nearest, and the counts evened out with their neighbours.
struct Common {
    of: Vec<f32>,
}

impl Common {
    const SIDE: f32 = 20.0;
    const N: usize = 15;

    /// The cube a colour is in along one axis, and how far into it (0 to 1).
    fn at(v: f32) -> (usize, f32) {
        let b = (v / Common::SIDE + 0.5).clamp(0.0, Common::N as f32 - 1.001);
        (b as usize, b.fract())
    }

    /// The eight cubes around a colour, with the share each has of it.
    fn around(c: [f32; 3]) -> [(usize, f32); 8] {
        let [r, g, b] = c.map(Common::at);
        std::array::from_fn(|n| {
            let one = |(i, f): (usize, f32), up: bool| if up { (i + 1, f) } else { (i, 1.0 - f) };
            let ((r, fr), (g, fg), (b, fb)) = (one(r, n & 4 != 0), one(g, n & 2 != 0), one(b, n & 1 != 0));
            ((r * Common::N + g) * Common::N + b, fr * fg * fb)
        })
    }

    fn of(colours: &[[f32; 3]]) -> Common {
        let n = Common::N;
        let mut of = vec![0f32; n * n * n];
        let each = 1.0 / colours.len().max(1) as f32;
        for c in colours {
            for (i, f) in Common::around(*c) {
                of[i] += f * each;
            }
        }
        for step in [n * n, n, 1] {
            let was = of.clone();
            for (i, v) in of.iter_mut().enumerate() {
                let along = i / step % n;
                let (down, up) = (if along > 0 { was[i - step] } else { 0.0 }, if along + 1 < n { was[i + step] } else { 0.0 });
                *v = (down + 2.0 * was[i] + up) / 4.0;
            }
        }
        Common { of }
    }

    fn share(&self, c: [f32; 3]) -> f32 {
        Common::around(c).iter().map(|(i, f)| self.of[*i] * f).sum()
    }
}

/// The thing's picture without what is not its own: each part of it that hangs together and is less than a 25th of the
/// largest is taken away (of the game's own item pictures one in a hundred has parts that small and loses more than a
/// 20th by it), and a hole smaller than a twelfth of it is filled: a dark thing's darker spots are not see-through.
fn clean(picture: &mut [[u8; 4]], w: usize) {
    if w == 0 || picture.is_empty() {
        return;
    }
    let h = picture.len() / w;
    // the parts of a kind (covered, or not) that hang together: which part each pixel is of, and each one's size and
    // whether it touches the box's edge
    let parts = |is: &dyn Fn(usize) -> bool| {
        let (mut of, mut all): (Vec<u32>, Vec<(usize, bool)>) = (vec![0; w * h], vec![]);
        for first in 0..w * h {
            if of[first] != 0 || !is(first) {
                continue;
            }
            all.push((0, false));
            let id = all.len() as u32;
            of[first] = id;
            let mut todo = vec![first];
            while let Some(i) = todo.pop() {
                let (x, y) = (i % w, i / w);
                let one = all.last_mut().unwrap();
                one.0 += 1;
                one.1 |= x == 0 || y == 0 || x + 1 == w || y + 1 == h;
                for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                    for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                        let n = ny * w + nx;
                        if of[n] == 0 && is(n) {
                            of[n] = id;
                            todo.push(n);
                        }
                    }
                }
            }
        }
        (of, all)
    };
    let (of, all) = parts(&|i| picture[i][3] > 24);
    let largest = all.iter().map(|p| p.0).max().unwrap_or(0);
    for (i, id) in of.iter().enumerate() {
        if *id == 0 || all[*id as usize - 1].0 * 25 < largest {
            picture[i][3] = 0;
        }
    }
    let (of, all) = parts(&|i| picture[i][3] < 128);
    let full = picture.iter().map(|p| p[3]).max().unwrap_or(0);
    for (i, id) in of.iter().enumerate() {
        if *id != 0 && !all[*id as usize - 1].1 && all[*id as usize - 1].0 * 12 < largest {
            picture[i][3] = full;
        }
    }
}

/// The words by where they stand: how much ink in each little square, 12 units across and 10 down, counted from the
/// row's own left edge and middle line. Each pixel's ink is shared among the four squares nearest to it: a row that has
/// crept on by a part of a pixel, or is lifted at another corner, has the same sign still.
fn sign_of(ink: &[u8], words: &Part, at: (i32, i32), (left, mid): (f64, f64), k: f64) -> Vec<u8> {
    let mut sums = vec![0f32; SIGN.0 * SIGN.1];
    // (for a column or a line of pixels: the first of the two squares it is shared between, and the second's share)
    let shared = |from: i32, n: usize, at: f64, begins: f64, square: f64, squares: usize| -> Vec<(usize, f32)> {
        (0..n)
            .map(|i| {
                let s = (((f64::from(from) + i as f64 + 0.5 - at) / k - begins) / square - 0.5).clamp(0.0, squares as f64 - 1.001);
                (s as usize, s.fract() as f32)
            })
            .collect()
    };
    let across = shared(at.0 + words.x as i32, words.w, left, WORDS - 6.0, 12.0, SIGN.0);
    let down = shared(at.1 + words.y as i32, words.h, mid, -60.0, 10.0, SIGN.1);
    for (y, (sy, fy)) in down.iter().enumerate() {
        for (x, (sx, fx)) in across.iter().enumerate() {
            let a = f32::from(ink[y * words.w + x]);
            if a > 0.0 {
                let i = sy * SIGN.0 + sx;
                sums[i] += a * (1.0 - fx) * (1.0 - fy);
                sums[i + 1] += a * fx * (1.0 - fy);
                sums[i + SIGN.0] += a * (1.0 - fx) * fy;
                sums[i + SIGN.0 + 1] += a * fx * fy;
            }
        }
    }
    let most = sums.iter().copied().fold(1.0, f32::max);
    sums.iter().map(|s| (s * 255.0 / most) as u8).collect()
}

impl Lifted {
    /// After its ink has been made less (what two looks both found): its sign and the strip's length as that ink has
    /// them (one look's bright things of the world past the words' end made the strip longer).
    fn settle(&mut self, k: f64) {
        self.sign = sign_of(&self.ink, &self.words, self.at, (self.left, self.mid), k);
        let some = (64.0 * self.strong) as u8;
        if let Some(last) = (0..self.words.w).rev().find(|x| (0..self.words.h).any(|y| self.ink[y * self.words.w + x] > some)) {
            let u = (f64::from(self.at.0) + (self.words.x + last) as f64 + 0.5 - self.left) / k;
            self.wide = ROW.0.max(u + AFTER_WORDS).min(LIST_WIDE).min(self.wide);
        }
        self.settled = true;
    }
}

/// How far outside the strip's body a point is (units; under 0 inside): the body begins at the row's left edge with
/// round corners and is `half` up and down.
fn outside(u: f64, v: f64, half: f64) -> f64 {
    let d = (-u).max(v.abs() - half);
    let (du, dv) = ((ROUND - u).max(0.0), (v.abs() - (half - ROUND)).max(0.0));
    if du > 0.0 && dv > 0.0 { d.max(du.hypot(dv) - ROUND) } else { d }
}
/// The strip's round corners.
const ROUND: f64 = 27.0;

/// How strong the strip is along a row `wide` units across: nearly even, then fading out to its end.
fn along(u: f64, wide: f64) -> f64 {
    let begins = wide - 334.0;
    if u < begins {
        return 0.427 - 0.023 * (u / begins.max(1.0)).clamp(0.0, 1.0);
    }
    let t = ((u - begins) / 324.0).clamp(0.0, 1.0) * 7.0;
    let i = (t as usize).min(6);
    0.404 * (FADE[i] + (FADE[i + 1] - FADE[i]) * (t - i as f64))
}

/// How much of a point the strip's edge and its faint shadow leave of the strip there, `d` units outside its body.
/// (The game's own picture of the strip is two units a pixel: its edge is that soft, and never under a pixel.)
fn edge(d: f64, k: f64) -> f64 {
    let cover = (0.5 - d / (1.0 / k).max(2.0)).clamp(0.0, 1.0);
    let shadow = if d > -1.0 && d < AROUND { 0.286 * (-d.max(0.0) / 12.0).exp() * ((AROUND - d) / 4.0).clamp(0.0, 1.0) } else { 0.0 };
    cover.max(shadow * (1.0 - cover))
}

/// How much of a point the strip covers (0 to about 0.43): its body with a soft edge, and the faint shadow around it.
fn strip(u: f64, v: f64, wide: f64, half: f64, k: f64) -> f32 {
    if u < -AROUND || u > wide || v.abs() > half + AROUND {
        return 0.0;
    }
    (along(u.max(0.0), wide) * edge(outside(u, v, half), k)) as f32
}

/// `strip` for the pixels of a row's box, quickly: right of its round corners the strip is one number for the column
/// times one for the line.
struct Strips {
    across: Vec<f64>,
    down: Vec<f64>,
    /// The first columns go the long way: (how many, their `u`, each line's `v`).
    corner: usize,
    us: Vec<f64>,
    vs: Vec<f64>,
    wide: f64,
    half: f64,
    k: f64,
}

impl Strips {
    /// For the box's columns up to `w` and its lines up to `h`.
    fn new(k: f64, wide: f64, half: f64, u_of: &dyn Fn(usize) -> f64, v_of: &dyn Fn(usize) -> f64, w: usize, h: usize) -> Strips {
        let us: Vec<f64> = (0..w).map(u_of).collect();
        let vs: Vec<f64> = (0..h).map(v_of).collect();
        let corner = us.iter().take_while(|u| **u < ROUND).count();
        let across = us.iter().map(|u| if *u > wide { 0.0 } else { along(u.max(0.0), wide) }).collect();
        let down = vs.iter().map(|v| if v.abs() > half + AROUND { 0.0 } else { edge(v.abs() - half, k) }).collect();
        Strips { across, down, corner, us, vs, wide, half, k }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        if x < self.corner { strip(self.us[x], self.vs[y], self.wide, self.half, self.k) } else { (self.across[x] * self.down[y]) as f32 }
    }
}

/// How much of a point the bar covers: 12 units across, 72 tall, its left corners round.
fn bar(u: f64, v: f64, k: f64) -> f32 {
    const ROUND: f64 = 8.0;
    let (x0, x1, half) = (BAR.0 - BAR.1, BAR.0 + BAR.1, BAR.2 / 2.0);
    let mut d = (x0 - u).max(u - x1).max(v.abs() - half);
    let (du, dv) = ((x0 + ROUND - u).max(0.0), (v.abs() - (half - ROUND)).max(0.0));
    if du > 0.0 && dv > 0.0 {
        d = d.max(du.hypot(dv) - ROUND);
    }
    (0.5 - d * k).clamp(0.0, 1.0) as f32
}

/// How much of a point the gold quality's glow covers: at the row's left end, gone after 250 units.
fn glow(u: f64, v: f64, half: f64, k: f64) -> f32 {
    if !(0.0..252.0).contains(&u) || v.abs() > half + 2.0 {
        return 0.0;
    }
    let t = ((u - 12.0) / 16.0).max(0.0);
    let i = (t as usize).min(14);
    let s = if u < 12.0 { 0.6 } else { GLOW[i] + (GLOW[i + 1] - GLOW[i]) * (t - i as f64).min(1.0) };
    (s * (0.5 - outside(u, v, half) / (1.0 / k).max(2.0)).clamp(0.0, 1.0)) as f32
}

/// The rainbow quality's bar at a height: its colour there.
fn rainbow_bar(v: f64) -> [f32; 3] {
    let t = ((v + BAR.2 / 2.0) / 6.0).clamp(0.0, 11.999);
    let (i, f) = (t as usize, t.fract() as f32);
    [0, 1, 2].map(|n| RAINBOW_BAR[i][n] * (1.0 - f) + RAINBOW_BAR[i + 1][n] * f)
}

/// The rainbow quality's glow at a point: its colour there and how much of the point it covers. At the row's left
/// end, gone after 400 units.
fn rainbow_glow(u: f64, v: f64, half: f64, k: f64) -> ([f32; 3], f32) {
    if !(0.0..396.0).contains(&u) || v.abs() > half + 2.0 {
        return ([0.0; 3], 0.0);
    }
    let t = ((u - 12.0) / 16.0).max(0.0);
    let i = (t as usize).min(24);
    let s = if u < 12.0 { RAINBOW_GLOW[0] } else { RAINBOW_GLOW[i] + (RAINBOW_GLOW[i + 1] - RAINBOW_GLOW[i]) * (t - i as f64).min(1.0) };
    let (x, y) = ((u / 50.0).clamp(0.0, 7.999), ((v + 48.0) / 24.0).clamp(0.0, 3.999));
    let (xi, yi, fx, fy) = (x as usize, y as usize, x.fract() as f32, y.fract() as f32);
    let colour = [0, 1, 2].map(|n| {
        let at = |a: usize, b: usize| RAINBOW_GLOW_COLOUR[a][b][n];
        (at(yi, xi) * (1.0 - fx) + at(yi, xi + 1) * fx) * (1.0 - fy) + (at(yi + 1, xi) * (1.0 - fx) + at(yi + 1, xi + 1) * fx) * fy
    });
    (colour, (s * (0.5 - outside(u, v, half) / (1.0 / k).max(2.0)).clamp(0.0, 1.0)) as f32)
}

/// The rows made again: red, green, blue and how much of each pixel is covered, the colours already times that
/// (as a window with see-through pixels takes them), `size` across and down, its corner at `at` of the game's
/// client area.
pub struct Drawing {
    pub rgba: Vec<u8>,
    pub size: (usize, usize),
    pub at: (i32, i32),
    /// What of it has to be on the screen, wherever the player puts it (left, top, right, foot; client pixels, as `at`): the
    /// rest is soft shadow, or fades out.
    pub seen: (f64, f64, f64, f64),
}

/// A drawing at another size (`by`: 1.0 as it is), about the corner of the game's own: what stood so far from there stands
/// `by` times as far.
#[cfg(test)]
pub fn larger(d: Drawing, by: f64, p: &Place) -> Drawing {
    if by == 1.0 {
        return d;
    }
    let ((x, y), (right, foot)) = (Goes { by, to: (p.left, p.top) }.there((d.seen.0, d.seen.1), p), Goes { by, to: (p.left, p.top) }.there((d.seen.2, d.seen.3), p));
    Drawing { seen: (x, y, right, foot), ..resized(&d.rgba, d.size, d.at, by, p) }
}

/// Pixels (`size` across and down, their corner `at`) made `by` times as large, about the corner of the game's own. Each new
/// one is put together from the old ones it covers, or lies between where it grows, by how near they are (Catmull-Rom):
/// letters stay sharp, and lines as thick as one another.
pub fn resized(rgba: &[u8], size: (usize, usize), at: (i32, i32), by: f64, p: &Place) -> Drawing {
    let from = rgba;
    /// Where the new pixels begin, and for each the first old one that goes into it and how much of each from there on.
    type Parts = (i32, Vec<(usize, Vec<f32>)>);
    fn parts(from: i32, len: usize, corner: f64, by: f64) -> Parts {
        let at = |v: f64| corner + (f64::from(from) + v - corner) * by;
        let (lo, hi) = (at(0.0).floor() as i32, at(len as f64).ceil() as i32);
        // (made smaller, each covers more than one)
        let reach = (1.0 / by).max(1.0);
        let near = |t: f64| {
            let t = t.abs() / reach;
            if t < 1.0 { 1.0 + t * t * (1.5 * t - 2.5) } else if t < 2.0 { 2.0 + t * (-4.0 + t * (2.5 - 0.5 * t)) } else { 0.0 }
        };
        let one = |i: i32| {
            let middle = (f64::from(i) + 0.5 - corner) / by + corner - f64::from(from);
            let (a, b) = ((middle - 2.0 * reach).floor() as i32, (middle + 2.0 * reach).ceil() as i32);
            // (beyond the drawing there is nothing, which counts as that)
            let all: f64 = (a..b).map(|j| near(f64::from(j) + 0.5 - middle)).sum();
            let (a, b) = (a.clamp(0, len as i32), b.clamp(0, len as i32));
            let much: Vec<f32> = (a..b).map(|j| (near(f64::from(j) + 0.5 - middle) / all) as f32).collect();
            // (those at the ends that count for nothing left out)
            let first = much.iter().take_while(|k| **k == 0.0).count();
            let last = much.iter().rposition(|k| *k != 0.0).map_or(first, |i| i + 1);
            (a as usize + first, much[first..last].to_vec())
        };
        (lo, (lo..hi.max(lo)).map(one).collect())
    }
    let ((x0, across), (y0, down)) = (parts(at.0, size.0, p.left, by), parts(at.1, size.1, p.top, by));
    let (w, h) = (across.len(), down.len());
    // each line as wide as it is to be, then the lines put together (written so that several numbers are reckoned at once)
    let (mut wide, mut line, mut some) = (vec![0f32; w * 4 * size.1], vec![0f32; size.0 * 4], vec![false; size.1]);
    for ((from, out), some) in from.chunks_exact(size.0 * 4).zip(wide.chunks_exact_mut(w * 4)).zip(&mut some) {
        *some = from.iter().any(|v| *v > 0);
        if !*some {
            continue;
        }
        line.iter_mut().zip(from).for_each(|(l, v)| *l = f32::from(*v));
        for ((first, much), o) in across.iter().zip(out.chunks_exact_mut(4)) {
            let mut sum = [0f32; 4];
            for (px, k) in line[first * 4..].chunks_exact(4).zip(much) {
                (0..4).for_each(|c| sum[c] += px[c] * k);
            }
            o.copy_from_slice(&sum);
        }
    }
    let (mut rgba, mut sum) = (vec![0u8; w * h * 4], vec![0f32; w * 4]);
    for ((first, much), out) in down.iter().zip(rgba.chunks_exact_mut(w * 4)) {
        let lines = || (*first..).zip(much).filter(|(y, _)| some[*y]);
        if lines().next().is_none() {
            continue;
        }
        sum.fill(0.0);
        for (y, k) in lines() {
            sum.iter_mut().zip(&wide[y * w * 4..(y + 1) * w * 4]).for_each(|(s, v)| *s += v * k);
        }
        for (s, o) in sum.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
            // (its colours are there times its cover: never more of them than that)
            let cover = s[3].clamp(0.0, 255.0);
            (0..3).for_each(|c| o[c] = (s[c].clamp(0.0, cover) + 0.5) as i32 as u8);
            o[3] = (cover + 0.5) as i32 as u8;
        }
    }
    Drawing { rgba, size: (w, h), at: (x0, y0), seen: (0.0, 0.0, 0.0, 0.0) }
}

/// The largest a drawing of the rows gets on a picture of this size (across, down): the list's width and height with
/// the strips' soft shadows around.
pub fn room(p: &Place) -> (usize, usize) {
    (((LIST_WIDE + AROUND) * p.k).ceil() as usize + 4, ((LIST.2 + 2.0 * (BOX_HALF + AROUND)) * p.k).ceil() as usize + 6)
}

/// A row of our own making, where the game's row number `slot` stands (0 the first): its strip, its bar in the
/// colour of a quality (1 to 6), a plain square for the picture, and `words` (how much of each pixel they cover, 0 to
/// 255, `w` x `h`, their middle line on the row's). For the sample the player drags to where the feed is to stand.
pub fn sample(p: &Place, slot: usize, quality: usize, (text, ww, wh): (&[u8], usize, usize)) -> Lifted {
    let k = p.k;
    let (left, mid) = (p.left, p.top + (ROW.1 + ROW.2 * slot as f64) * k);
    let (x0, y0) = ((left - AROUND * k).floor() as i32 - 1, (mid - (BOX_HALF + AROUND) * k).floor() as i32 - 1);
    let (w, h) = ((((LIST_WIDE + AROUND) * k).ceil() as usize + 3), (2.0 * (BOX_HALF + AROUND) * k).ceil() as usize + 3);
    let col = |u: f64| ((left + u * k).floor() as i32 - x0).clamp(0, w as i32 - 1) as usize;
    let line = |v: f64| ((mid + v * k).floor() as i32 - y0).clamp(0, h as i32 - 1) as usize;
    // the words, their middle line on the row's
    let (tx, ty) = (col(WORDS), line(0.0).saturating_sub(wh / 2));
    let words = Part { x: tx, y: ty, w: ww.min(w - tx), h: wh.min(h - ty) };
    let mut ink = vec![0u8; words.w * words.h];
    for y in 0..words.h {
        ink[y * words.w..(y + 1) * words.w].copy_from_slice(&text[y * ww..y * ww + words.w]);
    }
    // the picture: a pale square with round corners, 80 units across
    let pic = Part { x: col(PICTURE.0 - PICTURE.1), y: line(-PICTURE.1), w: col(PICTURE.0 + PICTURE.1) + 1 - col(PICTURE.0 - PICTURE.1), h: line(PICTURE.1) + 1 - line(-PICTURE.1) };
    let mut picture = vec![[0u8; 4]; pic.w * pic.h];
    for y in 0..pic.h {
        for x in 0..pic.w {
            let (u, v) = ((f64::from(x0) + (pic.x + x) as f64 + 0.5 - left) / k - PICTURE.0, (f64::from(y0) + (pic.y + y) as f64 + 0.5 - mid) / k);
            let (du, dv) = ((u.abs() - 28.0).max(0.0), (v.abs() - 28.0).max(0.0));
            let cover = (0.5 - (du.hypot(dv) - 12.0) * k).clamp(0.0, 1.0);
            picture[y * pic.w + x] = [236, 228, 208, (cover * 255.0) as u8];
        }
    }
    let wide = ROW.0.max(WORDS + ww as f64 / k + AFTER_WORDS).min(LIST_WIDE);
    let quality = quality.clamp(1, RAINBOW);
    Lifted { left, mid, quality, bar: colour_of(quality), strong: 1.0, wide, half: ROW.1, at: (x0, y0), size: (w, h), words, ink, ink_colour: vec![[255; 3]; words.h], pic, picture, sign: vec![0; SIGN.0 * SIGN.1], tint: Tint::White, settled: true, agreed: 0 }
}

/// A row made again as a picture of its box's left part, at its full strength: red, green, blue (already times the cover) and
/// cover of each pixel, `w` across, the box's lines down. One that was lifted while it hardly showed is never shown more than
/// `most` as strongly (a few times as it was).
pub struct Made {
    rgba: Vec<u8>,
    w: usize,
    most: f32,
}

impl Made {
    pub fn pixels(&self) -> &[u8] {
        &self.rgba
    }
}

/// One of the sample's rows (`sample`) for stage.rs, `n` its number.
pub fn told(row: Lifted, n: u32, p: &Place) -> Told {
    let made = Rc::new(make(&row, p.k));
    let (row, high) = (Rc::new(row), 2.0 * ROW.1 * p.k);
    let wide = row.words_end() - row.left;
    Told {
        id: n,
        turn: 0,
        live: true,
        fades: false,
        sure: true,
        missed: false,
        at: row.at,
        size: (made.w, row.size.1),
        most: 1.0,
        hints: None,
        hint: 0.0,
        ring: 0.0,
        from: (row.left, row.mid - ROW.1 * p.k),
        seen: (0.0, 0.0, wide, high),
        wide,
        next: ROW.2 * p.k,
        face: Face::Row(row, made),
    }
}

/// Whether two rows say the same: the same words, of the same quality.
pub fn same(a: &Lifted, b: &Lifted) -> bool {
    a.quality == b.quality && alike(&a.sign, &b.sign) > SAME
}

/// A lifted row made again, as the game shows it: from the back the strip, the gold or rainbow quality's glow, the bar, the
/// thing's picture, the words' shadow (under them, as the game's font draws it), the words.
pub fn make(r: &Lifted, k: f64) -> Made {
    let (rw, rh) = r.size;
    // (as far across as the strip reaches)
    let w = (((r.left + r.wide * k).ceil() as i32 + 1).min(r.at.0 + rw as i32) - r.at.0).max(0) as usize;
    let mut rgba = vec![0f32; w * rh * 4];
    let u_of = |x: usize| (f64::from(r.at.0) + x as f64 + 0.5 - r.left) / k;
    let v_of = |y: usize| (f64::from(r.at.1) + y as f64 + 0.5 - r.mid) / k;
    let strips = Strips::new(k, r.wide, r.half, &u_of, &v_of, w, rh);
    let under = (2.5 * k).round().max(1.0) as usize;
    let strong = r.strong;
    // (where the bar can be: its box and half a pixel around)
    let (bar_u, bar_v) = ((BAR.0 - BAR.1 - 0.5 / k, BAR.0 + BAR.1 + 0.5 / k), BAR.2 / 2.0 + 0.5 / k);
    for y in 0..rh {
        let v = strips.vs[y];
        let in_pic = y >= r.pic.y && y < r.pic.y + r.pic.h;
        let in_words = y >= r.words.y && y < r.words.y + r.words.h;
        let shadowed = y >= under && y - under >= r.words.y && y - under < r.words.y + r.words.h;
        if strips.down[y] == 0.0 && !in_pic && !in_words && !shadowed {
            continue;
        }
        let colour = if in_words { r.ink_colour[y - r.words.y] } else { [255; 3] };
        for x in 0..w {
            let u = strips.us[x];
            let mut px = [0f32; 4];
            let mut over = |c: [f32; 3], a: f32| {
                if a > 0.0 {
                    (0..3).for_each(|n| px[n] = px[n] * (1.0 - a) + c[n] * a);
                    px[3] = px[3] * (1.0 - a) + a;
                }
            };
            over(STRIP, strips.at(x, y) * strong);
            if r.quality == GOLD {
                over(GOLD_GLOW, glow(u, v, r.half, k) * strong);
            }
            if r.quality == RAINBOW {
                let (colour, a) = rainbow_glow(u, v, r.half, k);
                over(colour, a * strong);
            }
            if u > bar_u.0 && u < bar_u.1 && v.abs() < bar_v {
                over(if r.quality == RAINBOW { rainbow_bar(v) } else { r.bar }, bar(u, v, k) * strong);
            }
            if in_pic && x >= r.pic.x && x < r.pic.x + r.pic.w {
                let pic = r.picture[(y - r.pic.y) * r.pic.w + x - r.pic.x];
                over([f32::from(pic[0]), f32::from(pic[1]), f32::from(pic[2])], f32::from(pic[3]) / 255.0);
            }
            if x >= r.words.x && x < r.words.x + r.words.w {
                let ink = if in_words { f32::from(r.ink[(y - r.words.y) * r.words.w + x - r.words.x]) / 255.0 } else { 0.0 };
                if shadowed {
                    over([0.0; 3], f32::from(r.ink[(y - under - r.words.y) * r.words.w + x - r.words.x]) / 255.0 * 0.25 * (1.0 - ink));
                }
                over([f32::from(colour[0]), f32::from(colour[1]), f32::from(colour[2])], ink);
            }
            if px[3] > 0.0 {
                rgba[(y * w + x) * 4..][..4].copy_from_slice(&px);
            }
        }
    }
    // (it was made as strongly as it was lifted; never more than all of a pixel)
    let full = 1.0 / strong.max(0.05);
    let bytes = |c: &[f32]| {
        let a = (c[3] * full).min(1.0);
        let by = if c[3] > 0.0 { a / c[3] } else { 0.0 };
        [byte(c[0] * by), byte(c[1] * by), byte(c[2] * by), byte(a * 255.0)]
    };
    Made { rgba: rgba.chunks_exact(4).flat_map(bytes).collect(), w, most: 4.0 * strong.max(0.05) }
}

/// A number from 0 to 255 as a byte, to the nearest.
pub fn byte(x: f32) -> u8 {
    let t = x as u8;
    t + u8::from(x - f32::from(t) >= 0.5 && t < 255)
}

/// A row as it is to be drawn: how strongly (it may be on its way to the strength it was lifted at), and moved by so
/// many pixels from where it was lifted.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub row: &'a Lifted,
    pub strong: f32,
    pub moved: (i32, i32),
}

/// The rows as they were lifted.
pub fn as_lifted(rows: &[Lifted]) -> Vec<View<'_>> {
    rows.iter().map(|row| View { row, strong: row.strong, moved: (0, 0) }).collect()
}

/// The rows as the game shows them.
pub fn draw(rows: &[View], p: &Place) -> Option<Drawing> {
    // (all at once: the sample is to keep up with the mouse that pulls it)
    let made: Vec<Made> = std::thread::scope(|s| {
        let all: Vec<_> = rows.iter().map(|v| s.spawn(|| make(v.row, p.k))).collect();
        all.into_iter().filter_map(|one| one.join().ok()).collect()
    });
    let all = || rows.iter().zip(&made).map(|(v, made)| Laid { row: v.row, made, kept: None, strong: v.strong, off: (f64::from(v.moved.0), f64::from(v.moved.1)), there: 1.0 });
    lay(all(), p, Goes::as_it_is(p)).zip(holds(seen(all(), p, 1.0))).map(|(d, seen)| placed(d, seen, (p.left, p.top)))
}

/// A row on its way: how strongly it shows, how far it is from where it was lifted (pixels), and how far the others have made
/// room for it.
struct Laid<'a> {
    row: &'a Lifted,
    made: &'a Made,
    kept: Option<(&'a Rc<Lifted>, &'a Sized<Lifted>)>,
    strong: f32,
    off: (f64, f64),
    there: f64,
}

/// What of the rows has to be on the screen, from the list's corner on, so many times as large (pixels): from the strip's left
/// edge to the end of the longest words, as high as the strips are; where a row stands across, not where one that slides in is
/// just now.
fn seen<'a>(rows: impl Iterator<Item = Laid<'a>>, p: &Place, by: f64) -> impl Iterator<Item = (Bounds, f64)> {
    rows.map(move |l| {
        let (r, mid) = (l.row, l.row.mid + l.off.1 - p.top);
        ((0.0, (mid - ROW.1 * p.k) * by, (r.words_end() - p.left) * by, (mid + ROW.1 * p.k) * by), l.there)
    })
}

/// Rows made again, laid into one drawing: each as strongly as it is to show and where it is to stand. Nothing is drawn left of
/// where a row's strip stands at its place: a row that comes in slides out from under that edge. The drawing begins at the
/// first row's own corner at its place, whichever rows there are; higher only where a row is higher.
fn lay<'a>(rows: impl Iterator<Item = Laid<'a>>, p: &Place, goes: Goes) -> Option<Drawing> {
    let mut canvas = Canvas::new(p, goes);
    for l in rows {
        canvas.put(Pixels::As(&l.made.rgba), l.row.at, (l.made.w, l.row.size.1), l.kept, l.off, l.strong.min(l.made.most));
    }
    canvas.done((p.left - AROUND * p.k - 1.0, p.top - (BOX_HALF + AROUND - ROW.1) * p.k - 1.0), true, (f64::MAX, f64::MAX))
}

/// A drawing with its corner at `to`: what of it has to be on the screen, from there on.
pub fn placed(d: Drawing, seen: Bounds, to: (f64, f64)) -> Drawing {
    Drawing { seen: (to.0 + seen.0, to.1 + seen.1, to.0 + seen.2, to.1 + seen.3), ..d }
}

/// How alike two rows' words are by where they stand: 1 the same, near 0 (or under) for other words. Over the
/// squares where either has ink: how the two go up and down together there. (Over all squares, any two rows' words
/// are alike: both are ink in the same band.)
pub fn alike(a: &[u8], b: &[u8]) -> f32 {
    let (mut n, mut sa, mut sb) = (0f32, 0f32, 0f32);
    for (x, y) in a.iter().zip(b) {
        if *x > 0 || *y > 0 {
            n += 1.0;
            sa += f32::from(*x);
            sb += f32::from(*y);
        }
    }
    if n < 8.0 {
        return 0.0;
    }
    let (ma, mb) = (sa / n, sb / n);
    let (mut ab, mut aa, mut bb) = (0f32, 0f32, 0f32);
    for (x, y) in a.iter().zip(b) {
        if *x > 0 || *y > 0 {
            let (x, y) = (f32::from(*x) - ma, f32::from(*y) - mb);
            ab += x * y;
            aa += x * x;
            bb += y * y;
        }
    }
    if aa < 1.0 || bb < 1.0 { 0.0 } else { ab / (aa * bb).sqrt() }
}

/// Places in a row's words that say whether it still stands as it stood, without lifting it again: pixels that were
/// nearly all ink (in groups along the words, so that one changed letter or digit tells), and pixels with no ink in or
/// beside them, in the words and a little past their end. (Box pixels.)
struct Probe {
    /// Each with its group, and how bright it is at the least while it is ink.
    ink: Vec<(u16, u16, u8, u8)>,
    clear: Vec<(u16, u16, u8)>,
    groups: usize,
    /// The words' brightest places, each with how much of it is ink (`says_enough`).
    words: Vec<(u16, u16, u8)>,
    /// A stroke of the words is narrower than this (pixels): what is as bright as ink this far to both sides, and
    /// this far up and down, is the world behind the row, not a letter.
    stroke: i32,
}

/// A pixel of the words is ink at this brightness (`Tint::ink`) and over, whatever is behind it. The world under the
/// strip stays darker than this where the strip is at its full strength.
const INK_SEEN: u8 = 225;

impl Probe {
    fn of(r: &Lifted, k: f64) -> Probe {
        let (pw, ph) = (r.words.w, r.words.h);
        // all ink: up to eight for every 20 units along the words, spread through each
        let group = ((20.0 * k).ceil() as usize).max(4);
        let step = ((6.0 * k).round() as usize).max(2);
        let past = (pw + (60.0 * k) as usize).min(r.size.0 - r.words.x);
        let groups = past.div_ceil(group).clamp(1, 250);
        // (on a small picture a stroke may lie half on one pixel and half on the next, and none of it is all ink: those
        // pixels are as bright as they are ink at the least, whatever is behind them. Without them such a stroke, a
        // digit's, could go and nothing would be missed.)
        let mut by: Vec<Vec<(u16, u16, u8)>> = vec![vec![]; groups];
        for y in 0..ph {
            for x in 0..pw {
                let a = r.ink[y * pw + x];
                if a >= 140 {
                    by[(x / group).min(groups - 1)].push(((r.words.x + x) as u16, (r.words.y + y) as u16, if a >= 230 { INK_SEEN } else { a - 30 }));
                }
            }
        }
        // (for the words alone, without a bar: the brightest places there are, each as bright as it was. On a small
        // picture hardly a pixel of a stroke is all ink.)
        let mut best: Vec<(u8, u16, u16)> = (0..pw * ph).filter(|i| r.ink[*i] >= 150).map(|i| (r.ink[i], (r.words.x + i % pw) as u16, (r.words.y + i / pw) as u16)).collect();
        best.sort_by(|a, b| b.0.cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        best.truncate((best.len() / 3).max(24));
        let every = best.len().div_ceil(96).max(1);
        let words: Vec<(u16, u16, u8)> = best.into_iter().step_by(every).map(|(a, x, y)| (x, y, a)).collect();
        let mut ink = vec![];
        for (g, all) in by.iter().enumerate() {
            let n = all.len().min(8);
            ink.extend((0..n).map(|i| all[i * all.len() / n]).map(|(x, y, least)| (x, y, g as u8, least)));
        }
        // no ink: every 6 units across and down, in the words' part and 60 units past its end (where a longer name
        // or another count would go on)
        // (every second line's lie between those of the line above it: a stroke more stands on some of them wherever it is,
        // though it is hardly wider than a pixel)
        let mut clear = vec![];
        for (n, y) in (step / 2..ph).step_by(step).enumerate() {
            for x in (step / 2 + n % 2 * (step / 2)..past).step_by(step) {
                let none = (y.saturating_sub(1)..=(y + 1).min(ph - 1)).all(|ny| (x.saturating_sub(1)..=x + 1).all(|nx| nx >= pw || r.ink[ny * pw + nx] == 0));
                if none {
                    clear.push(((r.words.x + x) as u16, (r.words.y + y) as u16, (x / group).min(groups - 1) as u8));
                }
            }
        }
        Probe { ink, clear, groups, stroke: ((6.0 * k).round() as i32).max(2), words }
    }

    /// Whether the words by themselves say that the row is there: nine in ten of their brightest places are as bright
    /// as they were, and clearly brighter than the places between the letters.
    fn says_enough(&self, m: &Mat, at: (i32, i32), r: &Lifted) -> bool {
        let seen = |x: u16, y: u16| {
            let (x, y) = (r.at.0 + i32::from(x) - at.0, r.at.1 + i32::from(y) - at.1);
            (x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32).then(|| r.tint.ink(&m.data[(y as usize * m.w + x as usize) * m.c..][..3]))
        };
        if self.words.len() < 12 {
            return false;
        }
        let (mut there, mut bright) = (0, 0u32);
        for (x, y, a) in &self.words {
            let Some(v) = seen(*x, *y) else { return false };
            there += usize::from(v >= a.saturating_sub(30));
            bright += u32::from(v);
        }
        let (mut dark, mut n) = (0u32, 0u32);
        for (x, y, _) in self.clear.iter().step_by((self.clear.len() / 96).max(1)) {
            if let Some(v) = seen(*x, *y) {
                (dark, n) = (dark + u32::from(v), n + 1);
            }
        }
        there * 10 >= self.words.len() * 9 && n > 0 && bright / self.words.len() as u32 >= dark / n + 45
    }

    /// Whether the row still shows these words in a part of the game's picture (its corner at `at`).
    fn holds(&self, m: &Mat, at: (i32, i32), r: &Lifted) -> bool {
        let seen = |x: i32, y: i32| {
            let (x, y) = (r.at.0 + x - at.0, r.at.1 + y - at.1);
            (x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32).then(|| {
                let px = &m.data[(y as usize * m.w + x as usize) * m.c..][..3];
                r.tint.ink(px)
            })
        };
        // three of four of each group's are ink still
        let mut groups = vec![(0u32, 0u32); self.groups];
        for (x, y, g, least) in &self.ink {
            let Some(v) = seen(i32::from(*x), i32::from(*y)) else { return false };
            groups[usize::from(*g)].0 += u32::from(v >= *least);
            groups[usize::from(*g)].1 += 1;
        }
        if groups.iter().any(|(ink, all)| *all >= 4 && ink * 4 < all * 3) {
            return false;
        }
        // and where there was none there is none: no more than one place in a group that is as bright as ink and as
        // narrow as a stroke (a letter or a digit more shows in its own group; the world behind the strip's faint
        // end may be as bright as ink, but not as narrow: and where it is, the row is lifted to see, which costs a
        // little and is never wrong)
        groups.fill((0, 0));
        let darker = |x: i32, y: i32| seen(x, y).is_none_or(|v| v < INK_SEEN - 25);
        for (x, y, g) in &self.clear {
            let (x, y) = (i32::from(*x), i32::from(*y));
            let Some(v) = seen(x, y) else { return false };
            let narrow = (darker(x - self.stroke, y) && darker(x + self.stroke, y)) || (darker(x, y - self.stroke) && darker(x, y + self.stroke));
            groups[usize::from(*g)].0 += u32::from(v >= INK_SEEN && narrow);
        }
        groups.iter().all(|(ink, _)| *ink <= 1)
    }
}

/// A row as the looks so far have it.
struct Kept {
    /// What is shown of it: what the last look found, or, once two looks at full strength agreed, what both found.
    row: Rc<Lifted>,
    agreed: bool,
    /// What the last look at full strength found by itself: its words (over the part it had them in) and its
    /// picture's cover.
    ink: Vec<u8>,
    words: Part,
    cover: Vec<u8>,
    probe: Option<Probe>,
    seen: Instant,
    /// Since when it stands here at full strength with these words, without a break.
    since: Instant,
    /// How many times its picture was made less since two looks agreed on it.
    lessened: u8,
    /// It is to be agreed on anew because it crept on by a part of a pixel.
    crept: bool,
    /// This look found a bar at its place; and how many looks in a row did not.
    here: bool,
    missed: u8,
}

/// A row that stands still is lifted anew only every so many looks; in between it is only checked.
const AGAIN: u64 = 5;

/// The game takes a row away after three seconds. What stands still for this long is no row of the game's: something
/// else on the screen that looks like one, or, where a copy of the screen had the feed in it after all, the feed.
const LONGEST: Duration = Duration::from_secs(12);

/// The rows from one look to the next. A row is shown from when two looks have found it standing in its place. One that
/// stands still is lifted at the same corner every time, and what it shows is what two looks in a row both found: a bright line of the world that passes behind the words, or an edge
/// that crosses the picture, is in one look and not in the next, and so never in the row made again. Once two looks
/// agree, the row is only checked (its bar, and its words at a few hundred places) and lifted again now and then:
/// lifting is most of the work, and a row stands for three seconds.
#[derive(Default)]
pub struct Rows {
    kept: Vec<Kept>,
    looks: u64,
    /// How many rows were lifted so far, and how many were only checked.
    pub lifted: u64,
    pub checked: u64,
    /// The bars (their middles, client pixels) of what the last looks took for rows and had to give up as none
    /// (`LONGEST`), for the caller to take.
    pub stuck: Vec<(f64, f64)>,
    /// The rows that are shown, as they were last found, when, how strongly they showed then, and whether they were on
    /// their way out.
    known: Vec<(Was, Instant, f32, bool)>,
    /// What the last look found at full strength at the list's place and did not take for a row yet, since it has not
    /// stood: as it was found, how far left of its place, and in how many looks in a row.
    coming: Vec<(Was, f64, u32)>,
    /// How far down the list's top is (`PUSHES`, units), as the rows say.
    push: f64,
}

/// A row as it was found before: its words (`Lifted::sign`), its quality, and its middle line in the game's picture.
#[derive(Clone)]
struct Was {
    sign: Vec<u8>,
    quality: usize,
    mid: f64,
    /// These were read at its full strength.
    full: bool,
    /// The least and the most it can show by now; and how long ago it was found (seconds).
    shows: (f32, f32),
    ago: f32,
}

impl Was {
    fn of(r: &Lifted) -> Was {
        Was { sign: r.sign.clone(), quality: r.quality, mid: r.mid, full: r.strong == 1.0, shows: (0.0, 1.0), ago: 0.0 }
    }

    /// As it can be by now, so long after it was found this strong: a row fades within a quarter of a second, not from
    /// one look to the next; and one that is on its way out (`going`) does not come back.
    fn after(self, strong: f32, going: bool, since: Duration) -> Was {
        let ago = since.as_secs_f32();
        let by = ago / 0.25;
        Was { shows: (strong - by - 0.15, if going { strong - 0.5 * by + 0.1 } else { 1.0 }), ago, ..self }
    }
}

/// Whether the game is taking this row away: it goes to the left as it fades. (One that only shows weaker has something
/// lying on it, though it may still creep the last 5 units into its place.)
fn leaves(r: &Lifted, p: &Place) -> bool {
    r.strong < 1.0 && (p.left - r.left) / p.k > (60.0 * f64::from(1.0 - r.strong)).max(7.5)
}

/// The place nearest to a row so far under the list's usual first place (units), in a list whose top is so far down and
/// that has room for so many: how far the row is under it.
fn off_place(down: f64, (top, room): (f64, usize)) -> f64 {
    down - top - ((down - top) / ROW.2).round().clamp(0.0, room as f64 - 1.0) * ROW.2
}

/// How far down cards have pushed the list (units), by a row that stands so far under its usual first place: rows stand
/// a whole number of places from its top. None: it stands at no place of any.
fn push_of(down: f64) -> Option<f64> {
    let (top, off) = PUSHES.iter().map(|l| (l.0, off_place(down, *l))).min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))?;
    (off.abs() < 12.0).then(|| if top == 0.0 { 0.0 } else { top + off })
}

/// Whether a row so far under the list's usual first place can be one of that list's (`off_place`).
fn within(down: f64, (top, room): (f64, usize), k: f64) -> bool {
    let near = 12.0f64.max(1.5 / k);
    (top - near..=top + (room as f64 - 1.0) * ROW.2 + near).contains(&down)
}

/// The list whose top is about so far down.
fn list_at(push: f64) -> (f64, usize) {
    let room = PUSHES.iter().min_by(|a, b| (a.0 - push).abs().total_cmp(&(b.0 - push).abs())).map_or(1, |l| l.1);
    (push, room)
}

/// `matched`, for a list whose top was so far down (`push`, units) and that cards may have pushed further since, or that
/// may have come back up: in one frame, all of it, and with it, where there is room for fewer rows, some of them are gone
/// and the others stand that many places higher. And how far down its top is now.
fn pairs(was: &[Was], now: &[Rc<Lifted>], p: &Place, push: f64) -> (Vec<Option<usize>>, f64) {
    let k = p.k;
    let down = |r: &Lifted| (r.mid - p.top) / k - ROW.1;
    let (mut best, mut most, mut to) = (vec![None; now.len()], 0.0, push);
    for list in std::iter::once(list_at(push)).chain(PUSHES.into_iter().filter(|l| (l.0 - push).abs() > 50.0)) {
        let there: Vec<Was> = was.iter().map(|w| Was { mid: w.mid + (list.0 - push) * k, ..w.clone() }).collect();
        let (pair, worth) = matched(&there, now, p, list);
        // (each row that stands where that list has none speaks against it)
        let worth = worth - now.iter().filter(|r| r.strong == 1.0 && !within(down(r), list, k)).count() as f64;
        // (that the list was pushed is told by one of them that stands right at a place of it now: a row on its way up may
        // be anywhere; or by one that is lower than it was: none goes down by itself; and that it has come back up by one
        // that is over the top it had)
        let tells = |j: usize| {
            let there = down(&now[j]);
            let at_place = off_place(there, list).abs() < 6.0f64.max(1.0 / k);
            now[j].strong == 1.0 && pair[j].is_some_and(|i| was[i].full && (at_place || there < push - 12.0 || there > (was[i].mid - p.top) / k - ROW.1 + 12.0))
        };
        if worth > most + if list.0 == push { 0.0 } else { 0.2 } && (list.0 == push || (0..now.len()).any(tells)) {
            (best, most, to) = (pair, worth, list.0);
        }
    }
    // (nothing of what was there is here now: a row that stands over the list's top says that it has come back up)
    let highest = now.iter().filter(|r| r.strong == 1.0).map(|r| down(r)).fold(f64::MAX, f64::min);
    if best.iter().all(Option::is_none) && highest < push - 12.0 {
        to = PUSHES.iter().map(|l| l.0).filter(|top| *top < highest + 12.0).fold(0.0, f64::max);
    }
    (best, to)
}

/// Which of the rows that were there each of the rows that a look found is, as the most likely pairs are all together;
/// and how likely that is. The game's list (its top so far down, with room for so many) keeps its order and its rows only
/// move up: no pair crosses another, and none goes down. (Two rows may say the very same, and the same name with another
/// count is nearly as alike: each row by itself would take the one above it for itself on its way up.)
fn matched(was: &[Was], now: &[Rc<Lifted>], p: &Place, list: (f64, usize)) -> (Vec<Option<usize>>, f64) {
    let k = p.k;
    let mut from: Vec<usize> = (0..was.len()).collect();
    from.sort_by(|a, b| was[*a].mid.total_cmp(&was[*b].mid));
    let mut to: Vec<usize> = (0..now.len()).collect();
    to.sort_by(|a, b| now[*a].mid.total_cmp(&now[*b].mid));
    // (between two places: on its way up)
    let down = |r: &Lifted| (r.mid - p.top) / k - ROW.1;
    let between = |r: &Lifted| off_place(down(r), list).abs() > 12.0;
    let first_moving = now.iter().filter(|r| r.strong == 1.0 && between(r)).map(|r| r.mid).fold(f64::MAX, f64::min);
    let worth = |i: usize, j: usize| -> Option<f64> {
        let (s, row) = (&was[i], &now[j]);
        let up = s.mid - row.mid;
        if up < -(10.0 * k).max(1.5) || up > 3.2 * ROW.2 * k || !within(down(row), list, k) {
            return None;
        }
        // (the rows under one that is on its way up are on their way as well: one that comes in there, at a place of the
        // list, is none of those that were there. Nor is it one that has not been found for a while: that one has left the
        // place it comes in to. One comes in for as long as it is left of its place, at its full strength as well.)
        if (row.strong < 1.0 || p.left - row.left > 6.0 * k) && !between(row) && (row.mid > first_moving || s.ago > 0.15) {
            return None;
        }
        // (a row at its full strength is of the quality it is of, and a faint bar takes on the world's colour, but then
        // the row is where it was; and one that shows weaker than it can by now is another one that comes in)
        // (two rows that can be read lie about a place apart, and a row takes a quarter of a second to fade: one that is
        // found closer than that over the place where another was found later than this one, or further down in the same
        // look, is that other one on its way up, as alike as the two may be.)
        let later = |b: &Was| b.ago < s.ago || b.ago == s.ago && b.mid - s.mid > 0.25 * ROW.2 * k;
        if was.iter().any(|b| later(b) && b.full && b.shows.1 == 1.0 && b.ago < 0.25 && (0.0..0.75 * ROW.2 * k).contains(&(b.mid - row.mid))) {
            return None;
        }
        let (full, here) = (row.strong == 1.0, up.abs() < (4.0 * k).max(1.0));
        // (one that was there at its full strength and has not been found since the look before the last is not the
        // weaker one further up either, whatever that one says: one that comes in while the list moves up goes up with
        // it, close under the one before it and over its words.)
        if s.full && s.shows.1 == 1.0 && !full && !here && s.ago > 0.08 {
            return None;
        }
        if s.full && s.quality != row.quality && (full || !here) || row.strong < s.shows.0 || row.strong > s.shows.1 {
            return None;
        }
        let like = f64::from(alike(&s.sign, &row.sign));
        // (one that fades is the one that stood there a moment ago, though the world shows through its words. And one that
        // is found between two places is on its way up: it was there before. But only a moment before: what is found there
        // later with other words is the next one, and the one that was there has gone.)
        let fades = s.quality == row.quality && (here && !full || between(row) && s.ago < 0.25) && like > 0.5;
        // (as many pairs as there can be; then the more alike ones, and the ones that have less far to go. The same
        // words a part of a pixel further on are 0.92 alike or more, and another count of the same thing may be as
        // alike: likeness alone does not tell them.)
        (like > f64::from(SAME) || fades).then(|| 1.0 + ((like - 0.8) / 0.2).max(0.0) - 0.3 * up.abs() / (ROW.2 * k) - if s.quality == row.quality { 0.0 } else { 0.5 })
    };
    // (the best there is of the first so many that were there and the first so many found; and whether one at its full
    // strength is passed over in that, under the last pair. A row comes in under all the others: one that is passed over
    // is hardly a new one when one that was there is found under it, and less so when that one shows weaker, as the one
    // does that comes in where another has just left for the place over it.)
    let (n, m) = (from.len(), to.len());
    let mut best = vec![0.0f64; (n + 1) * (m + 1)];
    let mut passed = vec![false; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in 0..=n {
        for j in 1..=m {
            let row = &now[to[j - 1]];
            (best[at(i, j)], passed[at(i, j)]) = (best[at(i, j - 1)], passed[at(i, j - 1)] || row.strong == 1.0);
            if i == 0 {
                continue;
            }
            if best[at(i - 1, j)] >= best[at(i, j)] {
                (best[at(i, j)], passed[at(i, j)]) = (best[at(i - 1, j)], passed[at(i - 1, j)]);
            }
            let less = if !passed[at(i - 1, j - 1)] { 0.0 } else if row.strong < 1.0 { 1.0 } else { 0.1 };
            let with = worth(from[i - 1], to[j - 1]).map_or(f64::MIN, |w| best[at(i - 1, j - 1)] + w - less);
            if with > best[at(i, j)] {
                (best[at(i, j)], passed[at(i, j)]) = (with, false);
            }
        }
    }
    let (mut pair, mut i, mut j) = (vec![None; m], n, m);
    let worth = best[at(n, m)];
    while i > 0 && j > 0 {
        if best[at(i, j)] == best[at(i - 1, j)] {
            i -= 1;
        } else if best[at(i, j)] == best[at(i, j - 1)] {
            j -= 1;
        } else {
            pair[to[j - 1]] = Some(from[i - 1]);
            (i, j) = (i - 1, j - 1);
        }
    }
    (pair, worth)
}

/// The least of two rows' ink where both have their words: `a`'s part, with `b`'s ink at the same pixels of the box.
fn least_ink(a: &[u8], pa: &Part, b: &[u8], pb: &Part) -> Vec<u8> {
    let mut out = a.to_vec();
    for y in 0..pa.h {
        for x in 0..pa.w {
            let (bx, by) = (pa.x + x, pa.y + y);
            let other = if bx >= pb.x && by >= pb.y && bx < pb.x + pb.w && by < pb.y + pb.h { b[(by - pb.y) * pb.w + bx - pb.x] } else { 0 };
            let o = &mut out[y * pa.w + x];
            *o = (*o).min(other);
        }
    }
    out
}

/// A plane `w` pixels wide, each pixel as much as the most of it and its neighbours to both sides (`by.0`), above and
/// under it (`by.1`).
fn widened(a: &[u8], w: usize, by: (bool, bool)) -> Vec<u8> {
    let mut out = a.to_vec();
    if w == 0 {
        return out;
    }
    if by.0 {
        for (line, from) in out.chunks_exact_mut(w).zip(a.chunks_exact(w)) {
            (0..w).for_each(|x| line[x] = from[x.saturating_sub(1)..(x + 2).min(w)].iter().copied().max().unwrap_or(0));
        }
    }
    if by.1 {
        let from = out.clone();
        (0..out.len()).for_each(|i| out[i] = out[i].max(if i >= w { from[i - w] } else { 0 }).max(from.get(i + w).copied().unwrap_or(0)));
    }
    out
}

/// How many pixels are ink in the first of two planes and none in the second (the planes pixel on pixel).
fn only_in(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).filter(|(a, b)| **a > 128 && **b < 64).count()
}

impl Rows {
    /// What is kept, for the tests' log.
    #[cfg(test)]
    pub fn told(&self) -> String {
        self.kept.iter().map(|k| format!("kept q{} mid {:.1} left {:.1} {}{}missed {}", k.row.quality, k.row.mid, k.row.left, if k.agreed { "agreed " } else { "" }, if k.crept { "crept " } else { "" }, k.missed)).collect::<Vec<_>>().join("; ")
    }

    /// A row that one look has found and that is to be agreed on by another: a picture that stands still says as much
    /// as another one would.
    pub fn waits(&self) -> bool {
        self.kept.iter().any(|k| !k.agreed && k.missed == 0)
    }

    /// What is known of the row with this bar from before, if it stands where it stood.
    pub fn before(&self, b: &Bar, p: &Place) -> Option<Known> {
        self.at(b, p).map(|i| &self.kept[i].row).map(|r| Known { at: r.at, half: r.half, quality: r.quality, pic: r.pic })
    }

    fn at(&self, b: &Bar, p: &Place) -> Option<usize> {
        let left = b.x - BAR.0 * p.k;
        self.kept.iter().position(|r| (r.row.left - left).abs() < 0.75 && (r.row.mid - b.y).abs() < 0.75)
    }

    /// A look: the rows with these bars in a part of the game's picture (its corner at `at`), each as it is to be
    /// shown, from the top. `unbroken`: the look before this one was a moment ago (after a longer while, anything may
    /// have changed: every row is lifted anew).
    pub fn look(&mut self, m: &Mat, at: (i32, i32), p: &Place, bars: &[Bar], now: Instant, unbroken: bool) -> Vec<Rc<Lifted>> {
        self.looks += 1;
        self.kept.iter_mut().for_each(|k| k.here = false);
        // Two bars at one height are a row's bar and a thing of the world beside it that looks like one. The row is
        // the one further right that is a row: a row stands at the list's place, or comes in from the left of it.
        let mut order: Vec<usize> = (0..bars.len()).collect();
        order.sort_by(|a, b| bars[*b].x.total_cmp(&bars[*a].x));
        let (mut out, mut taken): (Vec<Rc<Lifted>>, Vec<f64>) = (vec![], vec![]);
        for n in order {
            let b = &bars[n];
            if taken.iter().any(|y| (y - b.y).abs() < BAR.2 * p.k / 2.0) {
                continue;
            }
            if let Some(row) = self.one(m, at, p, b, n, now, unbroken) {
                taken.push(b.y);
                out.push(row);
            }
        }
        // A row whose bar this look did not find (a flower behind its edge, a thing of the world that passes): it is there
        // for as long as its words are. (But not one that is found over its place now, as it was not before: it has moved up,
        // and what says its words here is another row on its way through; nor one that the look before did not have.)
        for k in &mut self.kept {
            let moved = out.iter().any(|r| !r.settled && r.strong == 1.0 && r.mid < k.row.mid && r.quality == k.row.quality && alike(&r.sign, &k.row.sign) > SAME);
            if !k.here && k.agreed && k.missed == 0 && unbroken && !moved && !taken.iter().any(|y| (y - k.row.mid).abs() < BAR.2 * p.k / 2.0) && k.probe.as_ref().is_some_and(|probe| probe.says_enough(m, at, &k.row) && probe.holds(m, at, &k.row)) {
                (k.here, k.seen) = (true, now);
                self.checked += 1;
                taken.push(k.row.mid);
                out.push(k.row.clone());
            }
        }
        out.sort_by(|a, b| a.mid.total_cmp(&b.mid));
        // What is new is a row only once it stands: at the list's place, its bar at full strength in its colour, and
        // two looks agreed on it. (On its way in, a bar in a mix of its colour and the world's is much like many a
        // thing of the world: in play a yellow blade of grass was a gold row coming in, look after look.) From then
        // on it is known by its words, and followed as it moves up, slides out and fades. One that comes while the list
        // moves up does not stand before the list does (and a flower behind a bar's end moves the bar by a pixel, look by
        // look): it is one, too, when three looks in a row have found it at full strength, of one quality and with the same
        // words, at the list's place across.
        self.known.retain(|w| now.duration_since(w.1) < Duration::from_millis(700));
        // (each of them is one row's)
        let was: Vec<Was> = self.known.iter().map(|w| w.0.clone().after(w.2, w.3, now.duration_since(w.1))).collect();
        let (of, push) = pairs(&was, &out, p, self.push);
        self.known.iter_mut().for_each(|w| w.0.mid += (push - self.push) * p.k);
        let new: Vec<Rc<Lifted>> = out.iter().zip(&of).filter(|(r, of)| of.is_none() && r.strong == 1.0 && r.quality > 0 && (r.left - p.left).abs() < 6.0 * p.k).map(|(r, _)| r.clone()).collect();
        let before: Vec<Was> = self.coming.iter().map(|c| c.0.clone()).collect();
        let (again, _) = pairs(&before, &new, p, self.push);
        self.push = out.iter().filter(|r| r.settled && r.strong == 1.0).find_map(|r| push_of((r.mid - p.top) / p.k - ROW.1)).unwrap_or(push);
        self.coming = new
            .iter()
            .zip(again)
            .map(|(r, i)| {
                let looks = i.map(|i| &self.coming[i]).filter(|c| unbroken && (c.1 - r.left).abs() < 1.5 && c.0.quality == r.quality && alike(&c.0.sign, &r.sign) > 0.88).map_or(0, |c| c.2);
                (Was::of(r), r.left, looks + 1)
            })
            .collect();
        let moving: Vec<f64> = self.coming.iter().filter(|c| c.2 >= 3).map(|c| c.0.mid).collect();
        let mut j = 0;
        out.retain(|r| {
            j += 1;
            if let Some((w, last, strong, going)) = of[j - 1].map(|i| &mut self.known[i]) {
                // (on its way out: the second look in a row that finds it weaker says so. A new one of the same thing that
                // comes in where it stood is weaker and left of its place as well.)
                (w.mid, *last, *going, *strong) = (r.mid, now, leaves(r, p) && *strong < 1.0, r.strong);
                if r.settled {
                    *w = Was::of(r);
                }
                return true;
            }
            let stands = r.settled && r.strong == 1.0 && (r.left - p.left).abs() < 6.0 * p.k || moving.contains(&r.mid);
            if stands {
                self.known.push((Was::of(r), now, r.strong, false));
            }
            stands
        });
        // (what has stood for far longer than any row does is none)
        let kept = &self.kept;
        out.retain(|r| {
            let long = kept.iter().any(|k| Rc::ptr_eq(&k.row, r) && now.duration_since(k.since) > LONGEST);
            if long {
                self.stuck.push((r.left + BAR.0 * p.k, r.mid));
            }
            !long
        });
        // (a row with no bar at its place in two looks in a row is gone: one that comes to its place a moment later
        // is another row, whatever it says)
        self.kept.iter_mut().for_each(|k| k.missed = if k.here { 0 } else { k.missed + 1 });
        self.kept.retain(|k| k.missed < 2 && now.duration_since(k.seen) < Duration::from_millis(400));
        out
    }

    /// The row with this bar (the look's bar number `n`) as it is to be shown; None where there is no row.
    fn one(&mut self, m: &Mat, at: (i32, i32), p: &Place, b: &Bar, n: usize, now: Instant, unbroken: bool) -> Option<Rc<Lifted>> {
        let i = self.at(b, p);
        if let Some(i) = i {
            self.kept[i].here = true;
        }
        // a row that stands as it stood: checked, not lifted. (Only one that the look before had here too: where a row went
        // up and the next one has come to its place, one stroke more is told by lifting it, not by a check.)
        let due = (self.looks + n as u64) % AGAIN == 0;
        if let Some(i) = i.filter(|i| unbroken && !due && self.kept[*i].agreed && self.kept[*i].missed == 0 && self.stands(*i, m, at, p, b)) {
            self.kept[i].seen = now;
            self.checked += 1;
            return Some(self.kept[i].row.clone());
        }
        self.lifted += 1;
        let Some(mut row) = lift(m, at, p, b, self.before(b, p)) else {
            // (a row that stands, and that this look could not lift for once)
            if let Some(i) = i.filter(|i| unbroken && self.kept[*i].agreed && self.stands(*i, m, at, p, b)) {
                self.kept[i].seen = now;
                return Some(self.kept[i].row.clone());
            }
            return None;
        };
        // a row that fades in or out: shown as it is now. (Its bar is a mix with the ground behind it, and its
        // hue may be another quality's: it has the quality it had at full strength.)
        if row.strong < 1.0 {
            if let Some(i) = i {
                let k = &mut self.kept[i];
                (k.agreed, k.since) = (false, now);
                let q = k.row.quality;
                if q != row.quality && (1..=RAINBOW).contains(&q) && alike(&k.row.sign, &row.sign) > SAME {
                    (row.quality, row.bar) = (q, colour_of(q));
                }
            }
            return Some(Rc::new(row));
        }
        let cover: Vec<u8> = row.picture.iter().map(|p| p[3]).collect();
        // the same row as the look before had here: the same words (another name, or another count behind the
        // same name, is another row)
        // (nor is it one that was not here at the look before, and that does not stand as it stood: the row that stood
        // here has moved up, and the next one has come to its place)
        let same = i.filter(|i| {
            let k = &self.kept[*i];
            k.missed == 0 && k.row.strong == 1.0 && k.row.at == row.at && k.row.size == row.size && k.row.pic == row.pic && k.row.quality == row.quality && alike(&k.row.sign, &row.sign) > SAME
        });
        // (one that stands as it stood is there still, though this look found other words: on a meadow that passes, patches as
        // light as a rainbow row's words, and larger than a letter, are taken for ink. Its own words are all where they were,
        // and there is no stroke more.)
        if let Some(i) = i.filter(|i| same.is_none() && unbroken && self.kept[*i].row.settled && self.kept[*i].missed == 0 && self.stands(*i, m, at, p, b)) {
            self.kept[i].seen = now;
            return Some(self.kept[i].row.clone());
        }
        Some(match same {
            Some(i) => {
                let k = &mut self.kept[i];
                let mut given = None;
                if k.agreed {
                    // Looked at again. It is taken to be another row's making, to be agreed on by this look and
                    // the next as at first, where it has crept on by a part of a pixel (two looks a part of a
                    // pixel apart would thin its strokes: the row stays as it is shown meanwhile, where it is
                    // seen now), where this look has ink that the row has not (more words than before: or a
                    // thing of the world behind them, for this look), and where its picture is another.
                    let had = k.row.ink.iter().filter(|a| **a > 128).count();
                    // (a letter or a digit is a good part of a row's ink: a fiftieth of it is far less than any)
                    let some = |n: usize, of: usize| n > (of / 48).max(3);
                    let crept = (k.row.left - row.left).abs() > 0.25 || (k.row.mid - row.mid).abs() > 0.25;
                    let more = some(only_in(&row.ink, &least_ink(&row.ink, &row.words, &k.row.ink, &k.row.words)), had);
                    // (or the row that stood here has gone up, and the next one stands here now, with a count that is one digit
                    // more, or less: these words are not that one's. Until the next look says which it is, what this look has
                    // found is given out as such: what is shown of a row stays as it is meanwhile. A row that crept on is
                    // compared with its strokes a pixel wider.)
                    let apart = ((k.row.left - row.left).abs() > 0.2, (k.row.mid - row.mid).abs() > 0.2);
                    let beyond = |a: &[u8], pa: &Part, b: &[u8], pb: &Part| only_in(a, &least_ink(a, pa, &widened(b, pb.w, apart), pb));
                    let another = some(beyond(&row.ink, &row.words, &k.row.ink, &k.row.words).max(beyond(&k.row.ink, &k.row.words, &row.ink, &row.words)), had);
                    let was: Vec<u8> = k.row.picture.iter().map(|p| p[3]).collect();
                    // (another picture: much of the one shown is not there now. That there is more now says nothing:
                    // the world behind has moved)
                    let (solid, gone) = (was.iter().filter(|a| **a > 128).count(), only_in(&was, &cover));
                    let other = gone * 4 > solid;
                    if crept {
                        let mut on = (*k.row).clone();
                        // (its ink is where it was, though: nothing is told by it, `counts_on`)
                        (on.left, on.mid, on.agreed) = (row.left, row.mid, 0);
                        k.row = Rc::new(on);
                    }
                    if crept || more || other {
                        (k.agreed, k.crept) = (false, crept);
                        (k.ink, k.words) = (row.ink.clone(), row.words);
                        given = (another || other).then(|| Rc::new(row));
                    } else {
                        // and it changes only where this look takes away what both first looks had (a thing of
                        // the world that stood behind the words in both)
                        let both = least_ink(&k.row.ink, &k.row.words, &row.ink, &row.words);
                        let words = some(only_in(&k.row.ink, &both), had);
                        // (and the bits of the world around the thing's picture, three times at the most: each time a
                        // little of the thing goes too, where the world behind it is of its colour)
                        let bits = k.lessened < 3 && gone * 60 > solid;
                        if words || bits {
                            let mut less = (*k.row).clone();
                            if words {
                                less.ink = both;
                                less.settle(p.k);
                                k.probe = Some(Probe::of(&less, p.k));
                            }
                            if bits {
                                less.picture.iter_mut().zip(&cover).for_each(|(p, b)| p[3] = p[3].min(*b));
                                clean(&mut less.picture, less.pic.w);
                                k.lessened += 1;
                            }
                            k.row = Rc::new(less);
                        }
                    }
                } else if k.row.settled && !k.crept && {
                    // The look before had something the row has not (more words, another picture): was it more than a
                    // thing of the world that passed? Only what both looks have would be the row's.
                    let both = least_ink(&row.ink, &row.words, &k.ink, &k.words);
                    let had = k.row.ink.iter().filter(|a| **a > 128).count();
                    let more = only_in(&both, &least_ink(&row.ink, &row.words, &k.row.ink, &k.row.words)) > (had / 48).max(3);
                    let lost = only_in(&k.row.ink, &least_ink(&k.row.ink, &k.row.words, &row.ink, &row.words)) > (had / 48).max(3);
                    let solid = k.row.picture.iter().filter(|p| p[3] > 128).count();
                    let gone = k.row.picture.iter().zip(&cover).zip(&k.cover).filter(|((p, a), b)| p[3] > 128 && **a < 64 && **b < 64).count();
                    !more && !lost && gone * 4 <= solid
                } {
                    // (it was: the row is what it was)
                    k.agreed = true;
                    (k.ink, k.words) = (row.ink.clone(), row.words);
                } else {
                    // the second look at it: what both found. (As tall as both say, else as rows are.)
                    k.crept = false;
                    let (own_ink, own_words) = (row.ink.clone(), row.words);
                    // (a row that still slides in is a part of a pixel further at this look: every stroke of the look
                    // before is taken a pixel wider then, or both together would lose a good part of it)
                    let apart = ((k.row.left - row.left).abs() > 0.1, (k.row.mid - row.mid).abs() > 0.1);
                    row.ink = least_ink(&row.ink, &row.words, &widened(&k.ink, k.words.w, apart), &k.words);
                    row.picture.iter_mut().zip(&k.cover).for_each(|(p, b)| p[3] = p[3].min(*b));
                    clean(&mut row.picture, row.pic.w);
                    if row.half != k.row.half {
                        row.half = ROW.1;
                    }
                    row.settle(p.k);
                    row.agreed = another();
                    k.probe = Some(Probe::of(&row, p.k));
                    (k.row, k.agreed) = (Rc::new(row), true);
                    (k.ink, k.words) = (own_ink, own_words);
                }
                (k.cover, k.seen) = (cover, now);
                given.unwrap_or_else(|| k.row.clone())
            }
            None => {
                self.kept.retain(|k| k.row.at != row.at && !((k.row.left - row.left).abs() < 0.75 && (k.row.mid - row.mid).abs() < 0.75));
                let (ink, words) = (row.ink.clone(), row.words);
                let row = Rc::new(row);
                self.kept.push(Kept { row: row.clone(), agreed: false, ink, words, cover, probe: None, seen: now, since: now, lessened: 0, crept: false, here: true, missed: 0 });
                row
            }
        })
    }

    /// Whether the kept row `i` stands as it stood: its bar at full strength in its colour, its words where they were.
    fn stands(&self, i: usize, m: &Mat, at: (i32, i32), p: &Place, b: &Bar) -> bool {
        let k = &self.kept[i];
        // (where it stood, to a third of a pixel: a row creeps the last pixels into its place for half a second)
        if (k.row.left - (b.x - BAR.0 * p.k)).abs() > 0.3 || (k.row.mid - b.y).abs() > 0.3 {
            return false;
        }
        let Some((quality, strong, _)) = bar_shows(m, at, p, b) else { return false };
        let bar = if (1..=RAINBOW).contains(&k.row.quality) { quality == k.row.quality && strong > 0.93 } else { far(b.colour, k.row.bar) < 30.0 };
        bar && k.probe.as_ref().is_some_and(|probe| probe.holds(m, at, &k.row))
    }

    /// The look gave the very picture of the look before: every row that was there is as it was.
    pub fn same(&mut self, now: Instant) {
        self.kept.iter_mut().filter(|k| k.missed == 0).for_each(|k| k.seen = now);
        self.known.iter_mut().for_each(|w| w.1 = now);
    }

    pub fn clear(&mut self) {
        self.kept.clear();
        self.known.clear();
        self.coming.clear();
        self.push = 0.0;
    }
}

/// A row on the screen, on its way to what the last look found of it.
struct Showing {
    /// What is shown of it, made into a picture, and that at the size it is wanted at.
    row: Rc<Lifted>,
    made: Rc<Made>,
    sized: Sized<Lifted>,
    /// Its number, and how many times it has said something else since (another count): for stage.rs.
    id: u32,
    turn: u32,
    /// How strongly it shows now, and how strongly the game's row showed at the last look.
    strong: f32,
    aim: f32,
    /// How far it is drawn from where `row` was lifted (pixels), and how far it is to be.
    off: (f64, f64),
    to: (f64, f64),
    /// Where a look last found it: its middle line, from the feed's top as the game's list has it. And when.
    last: f64,
    seen: Instant,
    /// When a look first did not find it, and whether it goes along with the others meanwhile (`CARRIED`); and, once it
    /// is taken to be gone: the game has taken it away, it fades out.
    missed: Option<Instant>,
    carried: bool,
    gone: bool,
    /// Since when it has not been found at its full strength.
    fades: Option<Instant>,
    /// The last looks found it weaker than before: the game is taking it away. And whether the last one alone did.
    going: bool,
    leaves: bool,
    /// The place of the list it was last found at (0: the first; -1: it had just moved), and the fewest free places over it
    /// while it was there: a gold row that cannot be read yet, under its flash, may have one.
    place: f64,
    free: f64,
    /// How far the others have made room for it at the picture's edge (0 to 1): with it, as it comes and goes.
    there: f64,
}

impl Showing {
    /// Where it is drawn now: its left edge and middle line (in the feed: higher than on the game's picture by how far
    /// the game's list is pushed down).
    fn drawn(&self) -> (f64, f64) {
        (self.row.left + self.off.0, self.row.mid + self.off.1)
    }
}

/// A row of the feed's own, over the game's (`Shown::own`).
struct Own {
    row: Rc<Lifted>,
    made: Made,
    sized: Sized<Lifted>,
    /// How strongly it shows now, and whether it is to go.
    strong: f32,
    gone: bool,
    /// How far it is drawn from where `row` was made (pixels), and how far down it is to be.
    off: (f64, f64),
    down: f64,
}

/// So much of the way on (`by`, 0 to 1), and all of it where hardly any is left (`end`).
pub fn eased(now: f64, to: f64, by: f64, end: f64) -> f64 {
    if (to - now).abs() < end { to } else { now + (to - now) * by }
}

/// Whether something on its way to there is to be drawn anew: it has gone far enough (pixels; it may be shown twice as large),
/// or has just come to rest.
pub fn moved(now: (f64, f64), was: (f64, f64), to: (f64, f64)) -> bool {
    now != was && (now == to || (now.0 - was.0).abs().max((now.1 - was.1).abs()) > 0.1)
}

/// A row that one look did not find is taken to be gone when the next look does not find it either, or this long
/// after (the game's picture may stand still meanwhile, and then no look says anything new).
const MISSED: Duration = Duration::from_millis(120);
/// While the list moves up, a row that comes under the others may lie on one that is still on its way, and neither can
/// be read then: a row that stood at full strength is given this long to be found again, and goes along meanwhile.
const CARRIED: Duration = Duration::from_millis(300);
/// Where all of them went from one look to the next, each at its full strength: a card may have pushed them down under the
/// part that is looked at. They are given this long to come up into it again.
const VANISHED: Duration = Duration::from_millis(180);
/// The game's list has a row for a quarter of a second after it began to take it away; seen a look later at the most.
const LISTED: Duration = Duration::from_millis(200);

/// The rows as they are shown from one look to the next. The game's picture is looked at twenty times a second; the
/// rows on the screen come, go and move up evenly all the same, each on its way to what the last look found.
///
/// The feed begins at its own top: where a card for using a thing at once has pushed the game's list down, the first
/// row still stands where the player put the feed, not three rows lower.
#[derive(Default)]
pub struct Shown {
    rows: Vec<Showing>,
    changed: bool,
    /// How far under its usual top the game's list begins now (pixels): the rows are drawn that much higher.
    push: f64,
    /// The feed's own rows, over the game's; how much lower the game's are drawn for them now, and how much they are to be
    /// (pixels); and how far it is from one row to the next.
    own: Vec<Own>,
    under: (f64, f64),
    next: f64,
    /// The rows that have gone and whose room the others are still taking; and the scale of the game's list.
    left: Leaving,
    k: f64,
}

impl Shown {
    /// Which of the shown rows each of the rows that a look found is, and how far down the list's top is now (`pairs`).
    /// One that the game has taken away is no other row's match. One that was only lost (a row that comes in may lie on it
    /// all its way up) is still there: found again, at its place or further up, it is that row and not a second one.
    fn pairs(&self, lifted: &[Rc<Lifted>], p: &Place, now: Instant) -> (Vec<Option<usize>>, f64) {
        let of: Vec<usize> = (0..self.rows.len()).filter(|i| !self.rows[*i].gone).collect();
        let was: Vec<Was> = of.iter().map(|i| &self.rows[*i]).map(|s| Was { mid: s.last + self.push, ..Was::of(&s.row) }.after(s.aim, s.going, now.duration_since(s.seen))).collect();
        let (pair, mut push) = pairs(&was, lifted, p, self.push / p.k);
        let mut pair: Vec<Option<usize>> = pair.into_iter().map(|i| i.map(|i| of[i])).collect();
        let new: Vec<usize> = (0..lifted.len()).filter(|j| pair[*j].is_none() && lifted[*j].strong == 1.0).collect();
        let of: Vec<usize> = (0..self.rows.len()).filter(|i| self.rows[*i].gone && !self.rows[*i].going).collect();
        let was: Vec<Was> = of.iter().map(|i| &self.rows[*i]).map(|s| Was { mid: s.last + push * p.k, ago: now.duration_since(s.seen).as_secs_f32(), ..Was::of(&s.row) }).collect();
        let found: Vec<Rc<Lifted>> = new.iter().map(|j| lifted[*j].clone()).collect();
        // (where none of the others is found, these may say how far down the list is now)
        let back = if pair.iter().all(Option::is_none) {
            let was: Vec<Was> = was.iter().map(|w| Was { mid: w.mid - push * p.k + self.push, ..w.clone() }).collect();
            let (back, to) = pairs(&was, &found, p, self.push / p.k);
            if back.iter().any(Option::is_some) {
                push = to;
            }
            back
        } else {
            matched(&was, &found, p, list_at(push)).0
        };
        for (j, i) in new.iter().zip(back) {
            pair[*j] = i.map(|i| of[i]);
        }
        (pair, push)
    }

    /// What a look found: the rows that are there now, each with its words and where it stands.
    pub fn found(&mut self, lifted: &[Rc<Lifted>], p: &Place, now: Instant) {
        let k = p.k;
        self.k = k;
        // Whether a card has pushed the list down is told by any row that stands; and, in the look it comes in, by the
        // rows that are found that much lower. (A place above the uppermost row that is not read yet, a gold row's under
        // its flash, is left free.)
        let (before, (mut pair, push)) = (self.push, self.pairs(lifted, p, now));
        self.push = push * k;
        // (none of them is one that is shown: nothing else says where the list is)
        let unknown = pair.iter().all(Option::is_none);
        if let Some(push) = lifted.iter().filter(|r| (r.settled || unknown) && r.strong == 1.0).find_map(|r| push_of((r.mid - p.top) / k - ROW.1)) {
            self.push = push * k;
        }
        let push = self.push;
        // How far from where it was lifted a row belongs. What is read of one is a tenth of a pixel off, now this way, now that,
        // and it would go to and fro by a whole one for that. But where the game has its rows is known to the last digit, and
        // those that move go up together, as far from one another as ever: they go by the lowest of them, and by what the others
        // say of where that one is.
        let (next, near) = (ROW.2 * k, (1.5 * k).max(0.5));
        let stands = |down: f64| {
            let place = p.top + (ROW.1 + (((down - p.top) / k - ROW.1) / ROW.2).round().max(0.0) * ROW.2) * k;
            if (down - place).abs() < near { place } else { down }
        };
        let over = |down: f64, low: f64| {
            let places = ((low - down) / next).round();
            (places, down - (low - places * next))
        };
        let low = lifted.iter().map(|r| r.mid - push).fold(f64::MIN, f64::max);
        let said: Vec<f64> = lifted.iter().map(|r| over(r.mid - push, low).1).filter(|off| off.abs() < near).collect();
        let low = stands(low + said.iter().sum::<f64>() / said.len().max(1) as f64);
        let belongs = |row: &Lifted| {
            let down = row.mid - push;
            let (places, off) = over(down, low);
            (if (row.left - p.left).abs() < near { p.left - row.left } else { 0.0 }, if off.abs() < near { low - places * next } else { stands(down) } - row.mid)
        };
        let mut taken = vec![false; self.rows.len()];
        pair.iter().flatten().for_each(|i| taken[*i] = true);
        // a row with other words where one is shown: that one says something else now (not a second row over it)
        let mut in_place = vec![false; lifted.len()];
        for (j, row) in lifted.iter().enumerate() {
            if pair[j].is_some() {
                continue;
            }
            let here = (0..self.rows.len()).find(|i| {
                let at = self.rows[*i].drawn();
                !taken[*i] && !self.rows[*i].gone && (at.1 - row.mid + push).abs() < 0.5 * ROW.2 * k && (at.0 - row.left).abs() < 6.0 * k
            });
            if let Some(i) = here {
                (pair[j], taken[i], in_place[j]) = (Some(i), true, true);
            }
        }
        // (a card that has just come takes the place of the oldest rows: what was over the ones that are left is gone at once)
        let cut = pair.iter().flatten().filter(|_| push > before + 100.0 * k).map(|i| self.rows[*i].last).fold(f64::MIN, f64::max);
        let mut moved: Vec<(usize, f64)> = vec![];
        // (those that come first of all come up where they stand)
        let first = self.rows.is_empty();
        for (j, row) in lifted.iter().enumerate() {
            let Some(i) = pair[j] else {
                // (every row comes at its full strength: one that shows weaker, and is none of these, is one of them all the
                // same, on its way out. It fades here by itself: it does not come in a second time. Nor is one shown that is
                // on its way up outside the list: a card has pushed it down, how far is told as soon as this row stands.)
                if row.strong < 1.0 || !row.settled && !within((row.mid - p.top) / k - ROW.1, list_at(push / k), k) {
                    continue;
                }
                self.rows.push(Showing { row: row.clone(), made: Rc::new(make(row, k)), sized: Sized::default(), id: another(), turn: 0, there: if first { 1.0 } else { 0.0 }, strong: row.strong * 0.35, aim: row.strong, off: belongs(row), to: belongs(row), last: row.mid - push, seen: now, missed: None, carried: false, gone: false, fades: None, going: false, leaves: false, place: -1.0, free: 0.0 });
                self.changed = true;
                continue;
            };
            let s = &mut self.rows[i];
            self.changed |= s.gone;
            s.leaves = !in_place[j] && leaves(row, p) && (s.going || row.strong < s.aim - 0.05);
            (s.missed, s.carried, s.gone, s.going) = (None, false, false, s.leaves && (s.going || s.fades.is_some()));
            s.fades = if row.strong < 1.0 { s.fades.or(Some(now)) } else { None };
            if s.last + push - row.mid > 3.0 * k {
                moved.push((i, s.last));
            }
            (s.last, s.seen) = (row.mid - push, now);
            let to = belongs(row);
            if Rc::ptr_eq(&s.row, row) {
                s.to = to;
                continue;
            }
            self.changed = true;
            // (one that only shows weaker, and does not go to the left, has another lying on it: it is as strong as it was)
            let aim = if row.strong == 1.0 || in_place[j] || leaves(row, p) { row.strong } else { s.aim };
            if in_place[j] {
                // (another count of the same thing; or another thing, where that one was)
                let it = (row.quality == s.row.quality || row.quality == 0 || s.row.quality == 0) && alike(&row.sign, &s.row.sign) > 0.5;
                (s.id, s.turn) = if it { (s.id, s.turn + u32::from(row.stands_as(&s.row, k))) } else { (another(), 0) };
                (s.made, s.row, s.off, s.to, s.aim) = (Rc::new(make(row, k)), row.clone(), to, to, aim);
            } else if s.row.settled && !row.settled {
                // What two looks agreed on is kept while the row fades or moves: one look alone has whatever passes
                // behind the words in it, and a faint bar takes on the world's colour (a grey row became a rainbow one as
                // it left). Only where the row is to stand and how strongly it shows follow the look.
                (s.to, s.aim) = ((row.left + to.0 - s.row.left, row.mid + to.1 - s.row.mid), aim);
            } else {
                // (it goes on from where it is drawn)
                let at = s.drawn();
                (s.off, s.to, s.aim) = ((at.0 - row.left, at.1 - row.mid), to, aim);
                s.turn += u32::from(row.counts_on(&s.row, k));
                (s.made, s.row) = (Rc::new(make(row, k)), row.clone());
            }
        }
        // (how many places over each row are free; those over one that has just moved are what it is on its way into)
        let on: Vec<f64> = self.rows.iter().filter(|s| !s.gone).map(|s| s.last).collect();
        for (i, s) in self.rows.iter_mut().enumerate().filter(|(i, _)| taken.get(*i) != Some(&false)) {
            let place = (((s.last - p.top) / k - ROW.1) / ROW.2).round();
            let free = (place - on.iter().filter(|l| **l < s.last - 0.5 * ROW.2 * k).count() as f64).max(0.0);
            (s.place, s.free) = if moved.iter().any(|m| m.0 == i) { (-1.0, 0.0) } else { (place, if place == s.place { s.free.min(free) } else { free }) };
        }
        // A row one look did not find is still there: the look may have missed it. At the next look that does not
        // find it either, it is gone; at once, where it was on its way out already; a little later where all of them went
        // without fading and nothing is found (a card may have pushed them down under the part that is looked at, they
        // come up into it again); and a little later while it moves up
        // (`CARRIED`): where it was between two places, where one over it is moving, and where there is more room above it
        // than there was as it stood (the game keeps a row in its list for a quarter of a second after it began to take it
        // away). What moves under it goes up into room that is under it as well. It goes on to the next place meanwhile,
        // where every row comes to stand; unless another was found there. (All of that when it is first not found: nothing
        // over it had left the list then, so it goes itself.)
        let there: Vec<(usize, f64)> = self.rows.iter().enumerate().filter(|(_, s)| s.fades.is_none_or(|t| now.duration_since(t) < LISTED)).map(|(i, s)| (i, s.row.mid + s.to.1)).collect();
        let all = lifted.is_empty();
        for (n, s) in self.rows.iter_mut().zip(&taken).enumerate().filter(|(_, (s, taken))| !**taken && !s.gone).map(|(n, (s, _))| (n, s)) {
            let first = *s.missed.get_or_insert(now);
            s.fades = s.fades.or(Some(first));
            if s.last < cut - 0.5 * ROW.2 * k {
                (s.gone, s.going, self.changed) = (true, true, true);
                continue;
            }
            let down = ((s.last - p.top) / k - ROW.1) / ROW.2;
            let (stood, over) = ((down - down.round()).abs() < 0.05, there.iter().filter(|(i, l)| *i != n && *l < s.last - 0.5 * ROW.2 * k).count() as f64);
            let next = if !stood { down.max(0.0).floor() } else if moved.iter().any(|m| m.1 < s.last) || down.round() - over > s.free { (down.round() - 1.0).max(0.0) } else { down.round() };
            let to = p.top + (ROW.1 + next * ROW.2) * k;
            // (one that is over that place by more than a little has only passed it, on its own way up: where it is surely
            // another one, not this one taken for the one before it)
            let other = lifted.iter().any(|r| {
                let under = (r.mid - push - to) / (ROW.2 * k);
                let maybe_it = r.strong < 1.0 || r.quality == s.row.quality && alike(&r.sign, &s.row.sign) > 0.5;
                under < 0.5 && under > if maybe_it { -0.5 } else { -0.1 }
            });
            s.carried = (first == now || s.carried) && down - next > 0.05 && !other && !s.going && now.duration_since(first) < CARRIED;
            if s.carried {
                s.to.1 = to - s.row.mid;
                self.changed = true;
            } else if first != now && !(all && now.duration_since(first) < VANISHED) || s.going || s.aim < 1.0 {
                s.gone = true;
                self.changed = true;
            }
        }
    }

    /// A look that said nothing new (the game's picture stood still, or there was none): a row that the look before
    /// did not find is gone once that is a moment ago.
    pub fn still(&mut self, now: Instant) {
        for s in &mut self.rows {
            if !s.gone && s.missed.is_some_and(|first| now.duration_since(first) > if s.carried { CARRIED } else { MISSED }) {
                s.gone = true;
                self.changed = true;
            }
        }
    }

    /// Every row is to go (there has been no picture of the game for a while).
    pub fn go(&mut self) {
        for gone in self.rows.iter_mut().map(|s| &mut s.gone).chain(self.own.iter_mut().map(|o| &mut o.gone)) {
            self.changed |= !*gone;
            *gone = true;
        }
    }

    /// The feed's own rows: these stand now, from the feed's top down and the game's rows under them. The same one (`Rc`)
    /// as before stands still; another one comes in; and one that is not among them any more goes as the game's rows do:
    /// what is under it moves up once it has faded. (Where a row only says something else than the one that was at its
    /// place, another count of the same thing, it is still that row.) Nothing gives it any yet: only the tests.
    #[cfg(test)]
    pub fn own(&mut self, rows: &[Rc<Lifted>], p: &Place) {
        let k = p.k;
        self.next = ROW.2 * k;
        let here = |o: &Own| rows.iter().any(|r| Rc::ptr_eq(r, &o.row));
        for (n, row) in rows.iter().enumerate() {
            if let Some(o) = self.own.iter_mut().find(|o| Rc::ptr_eq(&o.row, row)) {
                self.changed |= o.gone;
                o.gone = false;
                continue;
            }
            self.changed = true;
            if let Some(o) = self.own.iter_mut().find(|o| !o.gone && !here(o) && o.row.quality == row.quality && alike(&o.row.sign, &row.sign) > SAME) {
                o.off.1 += o.row.mid - row.mid;
                (o.made, o.row) = (make(row, k), row.clone());
                continue;
            }
            // (under the one that is over it, and under those there that are on their way out)
            let mut at = rows[..n].iter().rev().find_map(|r| self.own.iter().position(|o| Rc::ptr_eq(&o.row, r))).map_or(0, |i| i + 1);
            while self.own.get(at).is_some_and(|o| o.gone || !here(o)) {
                at += 1;
            }
            let down = p.top + (ROW.1 + at as f64 * ROW.2) * k - row.mid;
            self.own.insert(at, Own { row: row.clone(), made: make(row, k), sized: Sized::default(), strong: 0.0, gone: false, off: (-COMES * k, down), down });
        }
        for i in 0..self.own.len() {
            let gone = !here(&self.own[i]);
            let o = &mut self.own[i];
            self.changed |= gone && !o.gone;
            (o.gone, o.down) = (o.gone || gone, p.top + (ROW.1 + i as f64 * ROW.2) * k - o.row.mid);
        }
        self.under.1 = self.own.len() as f64 * self.next;
    }

    /// A step on, `dt` seconds after the last, with a look every `pace` seconds. True where what is to be drawn has
    /// changed since the last step.
    pub fn step(&mut self, dt: f64, pace: f64) -> bool {
        // (most of the way there in the time between two looks, never slower than the game's own quarter second)
        let a = 1.0 - (-dt / pace.clamp(0.03, 0.09)).exp();
        let mut changed = std::mem::take(&mut self.changed);
        for s in &mut self.rows {
            let (was, to) = ((s.strong, s.off, s.there), if s.gone { 0.0 } else { s.aim });
            s.strong += (to - s.strong) * a as f32;
            s.there = roomed(s.there, s.gone, dt);
            if (to - s.strong).abs() < 0.004 {
                s.strong = to;
            }
            s.off = (s.off.0 + (s.to.0 - s.off.0) * a, s.off.1 + (s.to.1 - s.off.1) * a);
            if (s.to.0 - s.off.0).abs() < 0.05 && (s.to.1 - s.off.1).abs() < 0.05 {
                s.off = s.to;
            }
            changed |= (s.strong - was.0).abs() > 0.0005 || moved(s.off, was.1, s.to) || s.there != was.2;
        }
        // (the feed's own rows come and go as the game's do, from the left and to the left in a quarter of a second)
        let slow = 1.0 - (-dt / 0.08).exp();
        let near = |now: f64, to: f64, by: f64| eased(now, to, by, 0.05);
        for o in &mut self.own {
            let was = (o.strong, o.off);
            let (strong, across) = if o.gone { (0.0, -COMES / ROW.2 * self.next) } else { (o.row.strong, 0.0) };
            o.strong += (strong - o.strong) * slow as f32;
            if (strong - o.strong).abs() < 0.004 {
                o.strong = strong;
            }
            o.off = (near(o.off.0, across, slow), near(o.off.1, o.down, a));
            changed |= (o.strong - was.0).abs() > 0.0005 || moved(o.off, was.1, (across, o.down));
        }
        let mut out = 0.0;
        self.own.retain_mut(|o| {
            o.down -= out;
            let left = o.gone && o.strong < 0.03;
            out += if left { self.next } else { 0.0 };
            !left
        });
        self.under.1 -= out;
        let was = self.under.0;
        self.under.0 = near(self.under.0, self.under.1, a);
        changed |= out > 0.0 || moved((0.0, self.under.0), (0.0, was), (0.0, self.under.1));
        let (before, any) = (self.rows.len(), self.rows.iter().any(|s| !s.gone));
        changed |= self.left.step(dt, any);
        let (left, k, under) = (&mut self.left, self.k, self.under.0);
        self.rows.retain(|s| {
            let out = s.gone && s.strong < 0.03;
            if out && any {
                let mid = s.row.mid + s.off.1 + under;
                left.take((s.row.left, mid - ROW.1 * k, s.row.words_end(), mid + ROW.1 * k), s.there);
            }
            !out
        });
        changed | (self.rows.len() != before)
    }

    /// The rows to draw now: the feed's own, and the game's.
    fn laid(&self) -> impl Iterator<Item = Laid<'_>> {
        let own = self.own.iter().map(|o| Laid { row: &o.row, made: &o.made, kept: Some((&o.row, &o.sized)), strong: o.strong, off: o.off, there: 1.0 });
        own.chain(self.rows.iter().map(|s| Laid { row: &s.row, made: &s.made, kept: Some((&s.row, &s.sized)), strong: s.strong, off: (s.off.0, s.off.1 + self.under.0), there: s.there }))
    }

    /// What of them has to be on the screen, from the list's corner on, so many times as large (left, top, right, foot; pixels).
    pub fn seen(&self, p: &Place, by: f64) -> Option<Bounds> {
        holds(seen(self.laid(), p, by).chain(self.left.boxes(p, by)))
    }

    /// Where each of them is, from the list's corner on, and how strongly it shows.
    #[cfg(test)]
    pub fn each(&self, p: &Place, by: f64) -> Vec<(Bounds, f32)> {
        seen(self.laid(), p, by).zip(self.laid()).map(|((b, _), l)| (b, l.strong)).collect()
    }

    /// The rows as they show now, drawn there.
    pub fn drawn(&self, p: &Place, goes: Goes) -> Option<Drawing> {
        lay(self.laid(), p, goes)
    }

    /// What each of the game's rows is shown from.
    #[cfg(test)]
    pub fn from(&self) -> Vec<Rc<Lifted>> {
        self.rows.iter().map(|s| s.row.clone()).collect()
    }

    #[cfg(test)]
    pub fn views(&self) -> Vec<View<'_>> {
        let own = self.own.iter().map(|o| View { row: &o.row, strong: o.strong, moved: (o.off.0.round() as i32, o.off.1.round() as i32) });
        own.chain(self.rows.iter().map(|s| View { row: &s.row, strong: s.strong, moved: (s.off.0.round() as i32, (s.off.1 + self.under.0).round() as i32) })).collect()
    }

    /// The rows as they show now, drawn where the game has them.
    #[cfg(test)]
    pub fn draw(&self, p: &Place) -> Option<Drawing> {
        self.drawn(p, Goes::as_it_is(p)).zip(self.seen(p, 1.0)).map(|(d, seen)| placed(d, seen, (p.left, p.top)))
    }

    /// What of each of the game's rows says something, on the game's own picture: from its bar to the end of its words, as
    /// high as the bar (left, top, width, height). The rest of its strip is empty and fades out.
    pub fn boxes(&self, p: &Place) -> Vec<(i32, i32, i32, i32)> {
        let from = (BAR.0 - BAR.1) * p.k;
        let of = |s: &Showing| {
            let to = f64::from(s.row.at.0) - s.row.left + (s.row.words.x + s.row.words.w) as f64;
            ((p.left + from).round() as i32, (s.last + self.push - BAR.2 / 2.0 * p.k).round() as i32, (to - from).max(1.0).round() as i32, (BAR.2 * p.k).round() as i32)
        };
        self.rows.iter().map(of).collect()
    }

    /// Each of the game's rows as stage.rs shows it, from the first to the last.
    pub fn tells(&self, p: &Place) -> Vec<Told> {
        let of = |s: &Showing| {
            let (r, high) = (&s.row, 2.0 * ROW.1 * p.k);
            let wide = r.words_end() - r.left;
            Told {
                id: s.id,
                turn: s.turn,
                live: !s.gone && !s.going,
                // (the last look that found it saw it go: it was not lost by chance)
                fades: s.going || s.gone && s.leaves,
                sure: r.settled,
                missed: s.missed.is_some(),
                face: Face::Row(r.clone(), s.made.clone()),
                at: r.at,
                size: (s.made.w, r.size.1),
                most: s.made.most,
                hints: None,
                hint: 0.0,
                ring: 0.0,
                from: (r.left, r.mid - ROW.1 * p.k),
                seen: (0.0, 0.0, wide, high),
                wide,
                next: ROW.2 * p.k,
            }
        };
        self.rows.iter().map(of).collect()
    }

    /// How many rows there are to draw.
    pub fn len(&self) -> usize {
        self.own.len() + self.rows.len()
    }

    /// How many of them are the game's.
    #[cfg(test)]
    pub fn of_the_game(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether the game's rows stand further down than usual: a card for using a thing at once has pushed them there.
    pub fn pushed(&self) -> bool {
        !self.rows.is_empty() && self.push > 0.0
    }

    pub fn clear(&mut self) {
        self.rows.clear();
        self.own.clear();
        self.under = (0.0, 0.0);
        self.changed = true;
    }
}

/// Red, green, blue and cover of each pixel as a PNG (for the by-hand tests).
#[cfg(test)]
pub fn write_png(path: &std::path::Path, w: usize, h: usize, rgba: &[u8]) {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A row as the game draws it, put on a picture (red, green, blue of each pixel): its strip, its bar in `colour`
    /// (with the glow, when that is the gold quality's; the rainbow quality's bar, glow and words when it is
    /// `RAINBOW_MEAN`), a picture (a disc of two colours) and words (white bars), `strong` of 1, `slid` units left
    /// of its place.
    fn put(pic: &mut [f32], (w, h): (usize, usize), p: &Place, mid: f64, colour: [f32; 3], words: &[(f64, f64)], strong: f32, slid: f64) {
        put_with(pic, (w, h), p, mid, colour, words, strong, slid, &[(0.0, 17.0)]);
    }

    /// `put`, the words on these lines: each one's middle from the row's, and half the height of its letters.
    #[allow(clippy::too_many_arguments)]
    pub fn put_with(pic: &mut [f32], (w, h): (usize, usize), p: &Place, mid: f64, colour: [f32; 3], words: &[(f64, f64)], strong: f32, slid: f64, lines: &[(f64, f64)]) {
        let words: Vec<_> = lines.iter().flat_map(|line| words.iter().map(|word| (*word, *line))).collect();
        put_wide(pic, (w, h), p, mid, colour, &words, strong, slid, ROW.0);
    }

    /// `put`, each word on a line of its own, and the strip this long (units).
    #[allow(clippy::too_many_arguments)]
    fn put_wide(pic: &mut [f32], (w, h): (usize, usize), p: &Place, mid: f64, colour: [f32; 3], words: &[((f64, f64), (f64, f64))], strong: f32, slid: f64, wide: f64) {
        let left = p.left - slid * p.k;
        let half = ROW.1;
        for y in 0..h {
            let v = (y as f64 + 0.5 - mid) / p.k;
            if v.abs() > half + AROUND {
                continue;
            }
            for x in 0..w {
                let u = (x as f64 + 0.5 - left) / p.k;
                let c = &mut pic[(y * w + x) * 3..][..3];
                let mut over = |col: [f32; 3], a: f32| (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + col[i] * a);
                over(STRIP, strip(u, v, wide, half, p.k) * strong);
                if colour == QUALITY[GOLD - 1] {
                    over(GOLD_GLOW, glow(u, v, half, p.k) * strong);
                }
                if colour == RAINBOW_MEAN {
                    let (glow, a) = rainbow_glow(u, v, half, p.k);
                    over(glow, a * strong);
                    over(rainbow_bar(v), bar(u, v, p.k) * strong);
                } else {
                    over(colour, bar(u, v, p.k) * strong);
                }
                let from = (u - PICTURE.0).hypot(v);
                over(if v < 0.0 { [240.0, 215.0, 150.0] } else { [70.0, 130.0, 220.0] }, ((40.0 - from) * p.k + 0.5).clamp(0.0, 1.0) as f32 * strong);
                for ((from, to), (line, tall)) in words {
                    // (strokes: upright bars 5 units wide, 8 apart, each word's from its own beginning)
                    let stroke = ((u - from) / 13.0).fract() * 13.0;
                    if (v - line).abs() < *tall && u >= *from && u < *to {
                        let down = (((v - line) / tall + 1.0) / 2.0) as f32;
                        let ink = if colour == RAINBOW_MEAN { [0, 1, 2].map(|i| RAINBOW_WORDS[0][i] * (1.0 - down) + RAINBOW_WORDS[1][i] * down) } else { [255.0; 3] };
                        over(ink, ((2.5 - (stroke - 2.5).abs()) * p.k + 0.5).clamp(0.0, 1.0) as f32 * strong);
                    }
                }
            }
        }
    }

    /// White strokes, each from one point to another (units from the row's left edge and its middle), as wide as the ones of
    /// the game's letters: 6.0 units upright, 5.2 else, and on a small picture up to a fifth of a pixel less.
    fn strokes(pic: &mut [f32], (w, h): (usize, usize), p: &Place, mid: f64, lines: &[[(f64, f64); 2]]) {
        for y in 0..h {
            let v = (y as f64 + 0.5 - mid) / p.k;
            if v.abs() > ROW.1 {
                continue;
            }
            for x in 0..w {
                let u = (x as f64 + 0.5 - p.left) / p.k;
                let off = |[(u0, v0), (u1, v1)]: &[(f64, f64); 2]| {
                    let (du, dv) = (u1 - u0, v1 - v0);
                    let along = (((u - u0) * du + (v - v0) * dv) / (du * du + dv * dv)).clamp(0.0, 1.0);
                    (u - u0 - du * along).hypot(v - v0 - dv * along) - if du == 0.0 { 3.0 - 0.05 / p.k } else { 2.6 - 0.09 / p.k }
                };
                let a = lines.iter().map(|line| (0.5 - off(line) * p.k).clamp(0.0, 1.0)).fold(0.0, f64::max) as f32;
                pic[(y * w + x) * 3..][..3].iter_mut().for_each(|c| *c = *c * (1.0 - a) + 255.0 * a);
            }
        }
    }

    /// A count's signs from there on, and where the last one ends.
    fn count_signs(mut u: f64, digits: &str) -> (Vec<[(f64, f64); 2]>, f64) {
        let (mut lines, mut end) = (vec![[(u + 3.0, -5.5), (u + 23.0, 17.5)], [(u + 23.0, -5.5), (u + 3.0, 17.5)]], 0.0);
        u += 27.0;
        for c in digits.chars() {
            let (wide, sign): (f64, &[[(f64, f64); 2]]) = match c {
                '1' => (24.0, &[[(9.0, -14.0), (16.0, -17.5)], [(16.0, -17.5), (16.0, 17.5)]]),
                '3' => (29.0, &[[(6.0, -17.0), (22.0, -17.0)], [(22.0, -17.0), (22.0, 17.0)], [(9.0, 0.0), (22.0, 0.0)], [(6.0, 17.0), (22.0, 17.0)]]),
                '4' => (29.0, &[[(19.0, -17.5), (19.0, 17.5)], [(19.0, -17.5), (4.0, 9.0)], [(4.0, 9.0), (26.0, 9.0)]]),
                _ => (29.0, &[[(6.0, -17.0), (6.0, 17.0)], [(6.0, 17.0), (23.0, 17.0)], [(23.0, 17.0), (23.0, -17.0)], [(23.0, -17.0), (6.0, -17.0)]]),
            };
            lines.extend(sign.iter().map(|line| line.map(|(x, v)| (u + x, v))));
            end = u + sign.iter().flatten().map(|at| at.0).fold(0.0, f64::max);
            u += wide;
        }
        (lines, end)
    }

    /// The game takes a row away within a quarter of a second, and only one look may fall into that: it was seen to go all the
    /// same. One that is not found any more though no look saw it weaker may have been lost by chance.
    #[test]
    fn one_look_is_enough_to_see_a_row_go() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let look = |strong: f32, slid: f64| {
            let mut pic = world(w, h, 80.0);
            put(&mut pic, (w, h), &p, p.top + 56.0 * p.k, QUALITY[3], &WORDS_A, strong, slid);
            let m = mat(&pic, w, h);
            let found = bars(&m, (0, 0), &p);
            vec![Rc::new(lift(&m, (0, 0), &p, &found[0], None).unwrap())]
        };
        for (weaker, back) in [(true, false), (false, false), (true, true)] {
            let (mut shown, t0) = (Shown::default(), Instant::now());
            let mut told = vec![];
            for n in 0..11u64 {
                let found = match n {
                    0..=3 => look(1.0, 0.0),
                    4 if weaker => look(0.6, 40.0),
                    5 if back => look(1.0, 0.0),
                    _ => vec![],
                };
                shown.found(&found, &p, t0 + Duration::from_millis(125 * n));
                told.push(shown.tells(&p).iter().map(|t| (t.live, t.fades)).collect::<Vec<_>>());
            }
            assert_eq!(told[3], [(true, false)]);
            let gone = told.iter().flatten().find(|t| !t.0);
            assert_eq!(gone, Some(&(false, weaker && !back)), "weaker {weaker}, back {back}: {told:?}");
        }
    }

    /// A row that has crept into its place and stands says something new when its count goes up, and only then: not while it
    /// creeps, not as the world behind it passes, and not when the words before the count are others.
    #[test]
    fn another_count_is_told_from_what_passes() {
        // (all of them at the small sizes, where a digit is the fewest pixels)
        const COUNTS: [(&str, &str); 6] = [("4", "3"), ("1", "3"), ("3", "0"), ("13", "14"), ("10", "11"), ("4", "13")];
        for (cw, ch, counts) in [(1280, 720, &COUNTS[..]), (1600, 900, &COUNTS[..]), (1920, 1080, &COUNTS[..3]), (3840, 2160, &COUNTS[3..4])] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + 56.0 * p.k;
            let picture = |digits: &str, words: &[(f64, f64)], slid: f64, light: f32| {
                let mut pic = world(w, h, light);
                put(&mut pic, (w, h), &p, mid, QUALITY[3], words, 1.0, slid);
                strokes(&mut pic, (w, h), &p, mid, &count_signs(516.0 - slid, digits).0);
                mat(&pic, w, h)
            };
            let words = [(170.0, 400.0), (420.0, 490.0)];
            for (from, to) in counts {
                let (mut rows, mut shown, t0) = (Rows::default(), Shown::default(), Instant::now());
                let mut turns = vec![];
                for n in 0..60u64 {
                    // (it creeps the last pixels in; the count goes up at the 30th look, another word from the 45th on)
                    let slid = if n < 12 { 5.0 * (1.0 - n as f64 / 12.0) } else { 0.0 };
                    let digits = if n < 30 { from } else { to };
                    let other = [(170.0, 330.0), (350.0, 490.0)];
                    let m = picture(digits, if n < 45 { &words } else { &other }, slid, 60.0 + 25.0 * (n as f32 * 0.7).sin());
                    let now = t0 + Duration::from_millis(60 * n);
                    let found = rows.look(&m, (0, 0), &p, &bars(&m, (0, 0), &p), now, true);
                    shown.found(&found, &p, now);
                    turns.push(shown.tells(&p).iter().map(|t| (t.id, t.turn)).collect::<Vec<_>>());
                }
                let of = |n: usize| (turns[n].len(), turns[n][0]);
                let name = format!("{cw}: x{from} to x{to}");
                assert_eq!((of(5), of(28)), ((1, (of(5).1.0, 0)), (1, (of(5).1.0, 0))), "{name}: it said something new as it stood");
                assert_eq!(of(40), (1, (of(5).1.0, 1)), "{name}: its new count is none");
            }
        }
    }

    /// The light that lies over a gold or rainbow row while it comes in, `a` of it: the strip's shape, white.
    pub fn flash(pic: &mut [f32], (w, h): (usize, usize), p: &Place, mid: f64, slid: f64, a: f32) {
        let left = p.left - slid * p.k;
        for y in 0..h {
            let v = (y as f64 + 0.5 - mid) / p.k;
            if v.abs() > ROW.1 + AROUND {
                continue;
            }
            for x in 0..w {
                let u = (x as f64 + 0.5 - left) / p.k;
                // (as strong against the strip as the strip is against its strongest)
                let a = a * (strip(u, v, ROW.0, ROW.1, p.k) / 0.427).min(1.0) * 0.9;
                let c = &mut pic[(y * w + x) * 3..][..3];
                (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + 255.0 * a);
            }
        }
    }

    /// A world that is not plain: stripes that slant, darker and lighter.
    pub fn world(w: usize, h: usize, light: f32) -> Vec<f32> {
        let mut pic = vec![0f32; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let wave = ((x as f32 * 0.7 + y as f32 * 1.3) / 37.0).sin() * 12.0 + ((x as f32 - y as f32 * 2.0) / 91.0).cos() * 9.0;
                pic[(y * w + x) * 3..][..3].copy_from_slice(&[light + wave, light * 0.8 + wave, light * 0.74 + wave * 0.5]);
            }
        }
        pic
    }

    /// How far a row's ink is from these words' (0: the very same; 1: as much of it wrong as they have in all): along the
    /// row, stroke by stroke as `put_with` draws them: upright, so the mean down a column says it, and specks of the world
    /// say little. (Its place is known to a part of a pixel, and a stroke is hardly more than one: as the words fit best
    /// within that.)
    pub fn unlike(row: &Lifted, words: &[(f64, f64)], k: f64) -> f32 {
        let middle: Vec<usize> = (0..row.size.1).filter(|y| ((f64::from(row.at.1) + *y as f64 + 0.5 - row.mid) / k).abs() < 12.0).collect();
        let seen: Vec<f32> = (0..(LIST_WIDE * k) as usize).map(|x| if x < row.size.0 { middle.iter().map(|y| f32::from(row.ink_at(x, *y))).sum::<f32>() / middle.len() as f32 / 255.0 / row.strong } else { 0.0 }).collect();
        let off_by = |off: f64| {
            let (mut wrong, mut all) = (0.0, 0.0);
            for (x, seen) in seen.iter().enumerate() {
                let u = (f64::from(row.at.0) + x as f64 + 0.5 - row.left + off) / k;
                if u < WORDS {
                    continue;
                }
                let word = words.iter().find(|(from, to)| u >= *from && u < *to);
                let drawn = word.map_or(0.0, |(from, _)| ((2.5 - (((u - from) / 13.0).fract() * 13.0 - 2.5).abs()) * k + 0.5).clamp(0.0, 1.0) as f32);
                wrong += (seen - drawn).abs();
                all += drawn;
            }
            wrong / all
        };
        (-4..=4).map(|n| off_by(0.25 * f64::from(n))).min_by(f32::total_cmp).unwrap()
    }

    /// What the picture says of the strip around a bar, and how strongly the bar shows (for the plays' log).
    pub fn why(m: &Mat, at: (i32, i32), p: &Place, b: &Bar) -> String {
        let place = (b.x - BAR.0 * p.k, b.y);
        let shows = bar_shows(m, at, p, b).map_or("cut off".into(), |(q, s, g)| format!("quality {q} {s:.2} on {g:.0?}"));
        let strips: Vec<String> = [[1.0, 2.0], [2.0, 3.0], [3.0, 4.0]].map(|off| format!("{:?}", strip_at(m, at, place, 1.0, p.k, WORDS + 7.0, off))).to_vec();
        format!("{shows}, strip {}", strips.join(" "))
    }

    /// A PNG as a picture (blue first), or None.
    fn read_png(path: &std::path::Path) -> Option<Mat> {
        let mut d = png::Decoder::new(std::fs::File::open(path).ok()?);
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).ok()?;
        let (w, h) = (info.width as usize, info.height as usize);
        let c = match info.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            _ => return None,
        };
        let mut m = Mat::new(w, h, 3);
        for (to, from) in m.data.chunks_exact_mut(3).zip(buf[..w * h * c].chunks_exact(c)) {
            to.copy_from_slice(&[from[2], from[1], from[0]]);
        }
        Some(crate::looks::as_told(m))
    }

    /// A part of a picture as one of its own.
    fn part(m: &Mat, (x, y, w, h): (usize, usize, usize, usize)) -> Mat {
        let mut o = Mat::new(w, h, m.c);
        for row in 0..h {
            o.data[row * w * m.c..(row + 1) * w * m.c].copy_from_slice(&m.data[((y + row) * m.w + x) * m.c..][..w * m.c]);
        }
        o
    }

    pub fn mat(pic: &[f32], w: usize, h: usize) -> Mat {
        let mut m = Mat::new(w, h, 3);
        for (to, c) in m.data.chunks_exact_mut(3).zip(pic.chunks_exact(3)) {
            to.copy_from_slice(&[c[2].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[0].clamp(0.0, 255.0) as u8]);
        }
        m
    }

    /// The drawing laid over a picture.
    fn over(pic: &mut [f32], w: usize, d: &Drawing) {
        for y in 0..d.size.1 {
            for x in 0..d.size.0 {
                let s = &d.rgba[(y * d.size.0 + x) * 4..][..4];
                let to = &mut pic[((d.at.1 as usize + y) * w + d.at.0 as usize + x) * 3..][..3];
                (0..3).for_each(|i| to[i] = to[i] * (1.0 - f32::from(s[3]) / 255.0) + f32::from(s[i]));
            }
        }
    }

    const WORDS_A: [(f64, f64); 2] = [(170.0, 400.0), (440.0, 500.0)];
    const WORDS_B: [(f64, f64); 2] = [(183.0, 250.0), (300.0, 330.0)];

    #[test]
    fn the_list_is_where_the_game_has_it() {
        // 1080p: 47.2 from the left, its top 595.2 down; a unit is 0.4 of a pixel. 4K: twice that
        let p = Place::of(1920, 1080);
        assert!((p.k - 0.4).abs() < 1e-9 && (p.left - 47.2).abs() < 1e-9 && (p.top - 595.2).abs() < 1e-9, "{p:?}");
        let p4 = Place::of(3840, 2160);
        assert!((p4.k - 0.8).abs() < 1e-9 && (p4.left - 94.4).abs() < 1e-9 && (p4.top - 1190.4).abs() < 1e-9, "{p4:?}");
        // (what README.md says of what is looked at while nothing is there: about 110 by 600 pixels at 4K)
        let (_, _, wide, high) = p4.column();
        assert!((100..=120).contains(&wide) && (585..=615).contains(&high), "{wide} x {high}");
        // the places looked at in a picture: exactly these (pixels to a unit, the list's left edge, its top)
        let are = |cw: i32, ch: i32, want: &[(f64, f64, f64)]| {
            let all = Place::all(cw, ch);
            assert_eq!(all[0], Place::of(cw, ch));
            let there = |w: &(f64, f64, f64)| all.iter().any(|p| (p.k - w.0).abs() < 1e-4 && (p.left - w.1).abs() < 0.1 && (p.top - w.2).abs() < 0.1);
            assert!(all.len() == want.len() && want.iter().all(there), "{cw}x{ch}: {all:?}, not {want:?}");
        };
        // 16:9: as it is; and a 4:3 drawing in its middle, its interface by the drawing's width or by its height
        are(1920, 1080, &[(0.4, 47.2, 595.2), (0.3, 240.0 + 35.4, 1080.0 - 363.6), (0.4, 240.0 + 47.2, 595.2)]);
        // a wider picture: at its own left edge, as the game's files have it; and, looked at too, at the left of a
        // 16:9 drawing in its middle and of a 4:3 one
        let k = 1440.0 / 2700.0;
        are(3440, 1440, &[(k, 118.0 * k, 1440.0 - 1212.0 * k), (k, 440.0 + 118.0 * k, 1440.0 - 1212.0 * k), (0.4, 760.0 + 47.2, 1440.0 - 484.8), (k, 760.0 + 118.0 * k, 1440.0 - 1212.0 * k)]);
        // a narrower one (4:3, the game's own 1440 x 1080): scaled by its width, the list measured up from its
        // bottom; or by its height; or a 16:9 drawing in its middle, with bars above and under
        are(1440, 1080, &[(0.3, 35.4, 716.4), (0.4, 47.2, 595.2), (0.3, 35.4, 135.0 + 810.0 - 363.6)]);
        // 16:10: the same, and a 4:3 drawing in its middle
        let (k, by) = (1600.0 / 4800.0, 1200.0 / 2700.0);
        are(1920, 1200, &[(0.4, 47.2, 715.2), (by, 118.0 * by, 1200.0 - 1212.0 * by), (0.4, 47.2, 60.0 + 595.2), (k, 160.0 + 118.0 * k, 1200.0 - 1212.0 * k), (by, 160.0 + 118.0 * by, 1200.0 - 1212.0 * by)]);
        // 5:4: a 4:3 drawing in it has bars above and under too
        let (k, by, inner) = (1280.0 / 4800.0, 1024.0 / 2700.0, 960.0 / 2700.0);
        are(1280, 1024, &[(k, 118.0 * k, 1024.0 - 1212.0 * k), (by, 118.0 * by, 1024.0 - 1212.0 * by), (k, 118.0 * k, 152.0 + 720.0 - 1212.0 * k), (k, 118.0 * k, 32.0 + 960.0 - 1212.0 * k), (inner, 118.0 * inner, 32.0 + 960.0 - 1212.0 * inner)]);
        // a very wide one (32:9): seven
        let (part, wide) = (3840.0 / 7020.0, 0.8);
        are(3840, 1080, &[
            (0.4, 47.2, 595.2), (0.4, 960.0 + 47.2, 595.2), (0.3, 1200.0 + 35.4, 1080.0 - 363.6), (0.4, 1200.0 + 47.2, 595.2), (0.4, 516.0 + 47.2, 595.2),
            (part, 118.0 * part, 1080.0 - 1212.0 * part), (wide, 94.4, 1080.0 - 969.6),
        ]);
        // (a place kept from an earlier run is known again, rounded as it was)
        assert!(p.near(&Place { k: 0.4, left: 47.2001, top: 595.1999 }, 0.01, 6.0) && !p.near(&Place::all(1920, 1080)[2], 0.01, 6.0));
        // the narrow part holds a bar that has only begun to come in, and the ground on both sides of one at its place
        let c = p.column();
        assert!(f64::from(c.0) < p.left + (BESIDE.0 - COMES) * p.k && f64::from(c.0 + c.2) > p.left + BESIDE.1 * p.k + 1.0);
    }

    /// A prompt for using a thing at once pushes the game's list down: the feed still begins at its own top, and its
    /// rows stand still when the prompt goes and the game's rows jump up.
    #[test]
    fn the_feed_begins_at_its_top_where_the_games_list_is_pushed_down() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let lifted_at = |down: f64, words: &[(f64, f64)]| {
            let mut pic = world(w, h, 90.0);
            put(&mut pic, (w, h), &p, p.top + down * p.k, QUALITY[2], words, 1.0, 0.0);
            let m = mat(&pic, w, h);
            // (as the reader hands them on: agreed on by two looks)
            let mut row = lift(&m, (0, 0), &p, &bars(&m, (0, 0), &p)[0], None).unwrap();
            row.settle(p.k);
            Rc::new(row)
        };
        let tops = |shown: &Shown| shown.views().iter().map(|v| v.row.mid + f64::from(v.moved.1) - p.top).collect::<Vec<_>>();
        let settle = |shown: &mut Shown| (0..60).for_each(|_| { shown.step(1.0 / 60.0, 0.05); });
        let (t0, first, second) = (Instant::now(), ROW.1 * p.k, (ROW.1 + ROW.2) * p.k);
        let when = |n: u64| t0 + Duration::from_millis(50 * n);
        // two rows under a prompt, 320 units lower than usual: shown at the feed's first and second place
        let mut shown = Shown::default();
        let pushed = [lifted_at(ROW.1 + 320.0, &WORDS_A), lifted_at(ROW.1 + 320.0 + ROW.2, &WORDS_B)];
        shown.found(&pushed, &p, when(0));
        let at = tops(&shown);
        assert!((at[0] - first).abs() < 1.0 && (at[1] - second).abs() < 1.0, "{at:?}");
        // the prompt goes and the game's rows jump up: the feed's stay where they are
        shown.found(&[lifted_at(ROW.1, &WORDS_A), lifted_at(ROW.1 + ROW.2, &WORDS_B)], &p, when(1));
        let at = tops(&shown);
        assert!(shown.len() == 2 && (at[0] - first).abs() < 1.5 && (at[1] - second).abs() < 1.5, "{at:?}");
        settle(&mut shown);
        let at = tops(&shown);
        assert!(shown.len() == 2 && (at[0] - first).abs() < 1.0 && (at[1] - second).abs() < 1.0, "{at:?}");
        // the uppermost row leaves while the other has not moved up yet: that one stays at its own place
        shown.found(&[lifted_at(ROW.1 + ROW.2, &WORDS_B)], &p, when(2));
        shown.found(&[lifted_at(ROW.1 + ROW.2, &WORDS_B)], &p, when(3));
        settle(&mut shown);
        assert!(shown.len() == 1 && (tops(&shown)[0] - second).abs() < 1.0, "{:?}", tops(&shown));
    }

    /// Rows of the feed's own stand over the game's, which go down for them; when one goes, what is under it moves up once
    /// it has faded. One whose count changes stays what it is.
    #[test]
    fn the_feeds_own_rows_stand_over_the_games() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let row = |quality: usize, place: f64, words: &[(f64, f64)]| {
            let mid = p.top + (ROW.1 + place * ROW.2) * p.k;
            let mut pic = world(w, h, 80.0);
            put(&mut pic, (w, h), &p, mid, colour_of(quality), words, 1.0, 0.0);
            let m = mat(&pic, w, h);
            let b = bars(&m, (0, 0), &p).into_iter().find(|b| (b.y - mid).abs() < 1.0).unwrap();
            Rc::new(Lifted { settled: true, ..lift(&m, (0, 0), &p, &b, None).unwrap() })
        };
        // (where each row is, in places from the top, and how strongly it shows)
        let places = |shown: &Shown| shown.views().iter().map(|v| (v.row.quality, ((v.row.mid + f64::from(v.moved.1) - p.top) / p.k - ROW.1) / ROW.2, v.strong)).collect::<Vec<_>>();
        let there = |shown: &Shown, all: &[(usize, f64)], when: &str| {
            let now = places(shown);
            assert!(now.len() == all.len() && all.iter().all(|a| now.iter().any(|n| n.0 == a.0 && (n.1 - a.1).abs() < 0.03 && n.2 > 0.95)), "{when}: {now:?}");
        };
        let games = [row(1, 0.0, &WORDS_A), row(3, 1.0, &WORDS_B)];
        let own = [row(4, 0.0, &[(170.0, 400.0), (440.0, 466.0)]), row(2, 2.0, &WORDS_B)];
        let other = row(4, 3.0, &[(170.0, 400.0), (440.0, 479.0)]);
        let t0 = Instant::now();
        let mut shown = Shown::default();
        let mut n = 0;
        let mut play = |shown: &mut Shown, own: &[Rc<Lifted>], ms: u64| {
            for _ in 0..ms / 50 {
                n += 1;
                shown.found(&games, &p, t0 + Duration::from_millis(50 * n));
                shown.own(own, &p);
                (0..3).for_each(|_| { shown.step(1.0 / 60.0, 0.05); });
            }
        };
        play(&mut shown, &[], 500);
        there(&shown, &[(1, 0.0), (3, 1.0)], "none of its own");
        play(&mut shown, &own[..1], 500);
        there(&shown, &[(4, 0.0), (1, 1.0), (3, 2.0)], "one");
        play(&mut shown, &own, 500);
        there(&shown, &[(4, 0.0), (2, 1.0), (1, 2.0), (3, 3.0)], "two");
        // another count: at once, and nothing moves or fades
        play(&mut shown, &[other.clone(), own[1].clone()], 50);
        there(&shown, &[(4, 0.0), (2, 1.0), (1, 2.0), (3, 3.0)], "another count");
        assert!(Rc::ptr_eq(&shown.own[0].row, &other) && shown.of_the_game() == 2 && shown.len() == 4);
        // the upper one goes: for as long as it can be seen nothing moves into its place
        play(&mut shown, &own[1..], 150);
        let now = places(&shown);
        assert!(now.len() == 4 && now[0].2 < 0.4 && now[1..].iter().zip([1.0, 2.0, 3.0]).all(|(n, at)| (n.1 - at).abs() < 0.03), "{now:?}");
        play(&mut shown, &own[1..], 600);
        there(&shown, &[(2, 0.0), (1, 1.0), (3, 2.0)], "the first gone");
        // it goes and another one comes: that one comes under it, and moves up
        play(&mut shown, std::slice::from_ref(&other), 100);
        assert!(places(&shown).iter().any(|n| n.0 == 4 && (n.1 - 1.0).abs() < 0.03), "{:?}", places(&shown));
        play(&mut shown, std::slice::from_ref(&other), 700);
        there(&shown, &[(4, 0.0), (1, 1.0), (3, 2.0)], "another one");
        play(&mut shown, &[], 700);
        there(&shown, &[(1, 0.0), (3, 1.0)], "none again");
        // (and no picture for a while: they all go)
        play(&mut shown, &own, 500);
        shown.go();
        (0..60).for_each(|_| { shown.step(1.0 / 60.0, 0.05); });
        assert!(shown.is_empty() && !shown.step(1.0 / 60.0, 0.05), "{:?}", places(&shown));
    }

    /// The game takes a row away after three seconds. What stands for more than twelve is none: it is given up, and
    /// said to be so. The same words again and again, each with its coming and going, are rows.
    #[test]
    fn what_stands_far_longer_than_a_row_is_given_up() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let mid = p.top + ROW.1 * p.k;
        let picture = |strong: f32| {
            let mut pic = world(w, h, 90.0);
            put(&mut pic, (w, h), &p, mid, QUALITY[2], &WORDS_A, strong, 0.0);
            mat(&pic, w, h)
        };
        let (still, going) = (picture(1.0), picture(0.6));
        let look = |rows: &mut Rows, m: &Mat, when: Instant| rows.look(m, (0, 0), &p, &bars(m, (0, 0), &p), when, true).len();
        let t0 = Instant::now();
        let mut rows = Rows::default();
        for n in 0..160 {
            let there = look(&mut rows, &still, t0 + Duration::from_millis(100 * n));
            assert_eq!(there, usize::from((1..=120).contains(&n)), "after {} ms", 100 * n);
        }
        assert!(!rows.stuck.is_empty() && (rows.stuck[0].1 - mid).abs() < 0.5 && (rows.stuck[0].0 - (p.left + BAR.0 * p.k)).abs() < 0.5, "{:?}", rows.stuck);
        // (a row of three seconds, faded out, and the next one with the same words at once: for a minute)
        let mut rows = Rows::default();
        for n in 0..600 {
            assert_eq!(look(&mut rows, if n % 32 < 30 { &still } else { &going }, t0 + Duration::from_millis(100 * n)), usize::from(n > 0), "after {} ms", 100 * n);
        }
        assert!(rows.stuck.is_empty());
    }

    /// A meadow: patches of blue, green and near black, a few pixels to a few tens across, as unlike each other as the
    /// colours of a world get. (Numbers that look random and are the same every time, `seed` apart.)
    pub fn meadow(w: usize, h: usize, k: f64, seed: u32) -> Vec<f32> {
        let mut n = seed.wrapping_mul(7919).wrapping_add(12345);
        let mut next = move || {
            n = n.wrapping_mul(1664525).wrapping_add(1013904223);
            f64::from(n >> 8) / f64::from(1u32 << 24)
        };
        let mut pic: Vec<f32> = (0..w * h).flat_map(|_| [34.0, 58.0, 24.0]).collect();
        let kinds = [[92.0, 124.0, 30.0], [74.0, 72.0, 206.0], [38.0, 36.0, 150.0], [18.0, 34.0, 22.0], [120.0, 140.0, 40.0], [96.0, 90.0, 230.0], [44.0, 70.0, 26.0]];
        for _ in 0..(w * h) as i32 / (130.0 * k * k) as i32 {
            let (cx, cy, r) = (next() * w as f64, next() * h as f64, (5.0 + 17.0 * next()) * k);
            let (colour, thin) = (kinds[(next() * 7.0) as usize % 7], 0.35 + next());
            for y in (cy - r).max(0.0) as usize..((cy + r) as usize).min(h) {
                for x in (cx - r).max(0.0) as usize..((cx + r) as usize).min(w) {
                    if ((x as f64 - cx) / thin.min(1.0)).hypot(y as f64 - cy) < r {
                        pic[(y * w + x) * 3..][..3].copy_from_slice(&colour);
                    }
                }
            }
        }
        pic
    }

    /// On a world as unruly as a meadow of flowers a row is lifted at every look by itself (its strip is told at its
    /// edges), where there is none no strip is seen, and the thing's picture has no bits of the world around it.
    #[test]
    fn a_row_is_told_on_a_meadow_and_nothing_else_is() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k;
            let (mut flecks, mut whole, mut strips) = (0, 0, 0);
            for seed in 0..if ch > 1100 { 12 } else { 40 } {
                let mut pic = meadow(w, h, p.k, seed);
                put(&mut pic, (w, h), &p, mid, QUALITY[2], &WORDS_A, 1.0, 0.0);
                let m = mat(&pic, w, h);
                let b = bars(&m, (0, 0), &p).into_iter().find(|b| (b.y - mid).abs() < 1.0 && (b.x - p.left - BAR.0 * p.k).abs() < 1.0);
                // (a flower that touches the bar can hide it for a look: seldom)
                let Some(b) = b else { continue };
                whole += 1;
                let row = lift(&m, (0, 0), &p, &b, None).unwrap_or_else(|| panic!("{cw}, meadow {seed}: the row was not lifted"));
                assert_eq!((row.quality, row.strong), (3, 1.0), "{cw}, meadow {seed}");
                for slot in 1..5 {
                    strips += usize::from(strip_there(&m, (0, 0), (p.left, mid + ROW.2 * f64::from(slot) * p.k), 1.0, p.k, WORDS + 7.0) != Strip::Not);
                }
                // (the disc is 80 units across: what is covered well outside it is the world's)
                let far_out = |i: usize| {
                    let (x, y) = ((row.at.0 as usize + row.pic.x + i % row.pic.w) as f64 + 0.5, (row.at.1 as usize + row.pic.y + i / row.pic.w) as f64 + 0.5);
                    ((x - p.left) / p.k - PICTURE.0).hypot((y - mid) / p.k) > 48.0
                };
                flecks += usize::from(row.picture.iter().enumerate().filter(|(i, c)| c[3] > 128 && far_out(*i)).count() * 20 > row.picture.iter().filter(|c| c[3] > 128).count());
            }
            assert!(whole >= if ch > 1100 { 10 } else { 34 }, "{cw}: the bar was found on {whole} meadows");
            println!("{cw}: found on {whole} meadows; with more than a twentieth of its picture the world's: {flecks}; a strip where there is none: {strips} of {}", 4 * whole);
            // (on a small picture a flower is a few pixels, and the next line is another one: a strip may seem to be
            // there now and then. A row takes its bar and its words too.)
            assert!(strips * if ch < 1000 { 2 } else { 6 } <= 4 * whole, "{cw}: a strip was seen {strips} times where there is none");
        }
    }

    /// A row is shown from when two looks have found it standing in its place, not while it comes in; from then on it
    /// is followed as it fades and slides out. A yellow blade on its way to a gold bar's colour is never one, nor is
    /// anything lower than the list goes.
    #[test]
    fn a_row_is_shown_once_it_stands_and_followed_till_it_is_gone() {
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k;
            let (mut rows, t0, mut n) = (Rows::default(), Instant::now(), 0);
            let mut look = |strong: f32, slid: f64| {
                let mut pic = world(w, h, 90.0);
                put(&mut pic, (w, h), &p, mid, QUALITY[2], &WORDS_A, strong, slid);
                let m = mat(&pic, w, h);
                n += 1;
                rows.look(&m, (0, 0), &p, &bars(&m, (0, 0), &p), t0 + Duration::from_millis(50 * n), true).len()
            };
            let coming: Vec<usize> = [(0.3, 70.0), (0.6, 40.0), (0.85, 20.0), (1.0, 5.0)].iter().map(|(s, u)| look(*s, *u)).collect();
            assert_eq!(coming, [0, 0, 0, 0], "{cw}: shown while it came in");
            assert_eq!([look(1.0, 4.5), look(1.0, 4.0), look(1.0, 0.0), look(1.0, 0.0)], [1; 4], "{cw}: not shown while it stood");
            assert_eq!([look(0.8, 20.0), look(0.5, 45.0)], [1; 2], "{cw}: not followed as it went");
            // the blade: a bar's shape, half way to gold, with bright things where words would be, look after look
            let mut rows = Rows::default();
            for n in 0..8 {
                let mut pic = meadow(w, h, p.k, 3);
                for y in (mid - 36.0 * p.k) as usize..(mid + 36.0 * p.k) as usize {
                    for x in (p.left + 18.0 * p.k) as usize..(p.left + 30.0 * p.k) as usize {
                        pic[(y * w + x) * 3..][..3].copy_from_slice(&[150.0, 130.0, 50.0]);
                    }
                }
                let m = mat(&pic, w, h);
                assert!(rows.look(&m, (0, 0), &p, &bars(&m, (0, 0), &p), t0 + Duration::from_millis(50 * n), true).is_empty(), "{cw}: a blade was taken for a row");
            }
            // and a row where the game can show none: lower than its list goes
            let mut pic = world(w, h, 90.0);
            put(&mut pic, (w, h), &p, p.top + 770.0 * p.k, QUALITY[4], &WORDS_A, 1.0, 0.0);
            let m = mat(&pic, w, h);
            assert!(spot(&m, (0, 0), &[p]).is_none(), "{cw}: looked for a row under the list");
        }
    }

    /// A dark spot of a light thing (an eye, a keyhole) keeps the colour it has, also where it is nearly the ground's: it
    /// is filled as part of the thing, and not with a colour reckoned for a pixel that shows the ground.
    #[test]
    fn a_dark_spot_of_a_thing_keeps_its_colour() {
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k + 0.3;
            for spot in [[35.0, 62.0, 40.0], [75.0, 38.0, 45.0]] {
                let mut pic: Vec<f32> = (0..w * h).flat_map(|_| [30.0, 32.0, 40.0]).collect();
                put(&mut pic, (w, h), &p, mid, QUALITY[2], &WORDS_A, 1.0, 0.0);
                let from_spot = |x: usize, y: usize| ((x as f64 + 0.5 - p.left) / p.k - PICTURE.0 + 12.0).hypot((y as f64 + 0.5 - mid) / p.k + 8.0);
                for y in 0..h {
                    for x in 0..w {
                        let out = ((x as f64 + 0.5 - p.left) / p.k - PICTURE.0).hypot((y as f64 + 0.5 - mid) / p.k);
                        for (colour, room) in [([235.0, 225.0, 205.0], 46.0 - out), (spot, 9.0 - from_spot(x, y))] {
                            let a = (room * p.k + 0.5).clamp(0.0, 1.0) as f32;
                            let c = &mut pic[(y * w + x) * 3..][..3];
                            (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + colour[i] * a);
                        }
                    }
                }
                let m = mat(&pic, w, h);
                let row = lift(&m, (0, 0), &p, &bars(&m, (0, 0), &p)[0], None).unwrap_or_else(|| panic!("{cw}: not lifted"));
                let (mut full, mut worst) = (0, 0.0f32);
                for (i, c) in row.picture.iter().enumerate() {
                    let (x, y) = (row.at.0 as usize + row.pic.x + i % row.pic.w, row.at.1 as usize + row.pic.y + i / row.pic.w);
                    if c[3] == 255 && from_spot(x, y) < 9.0 {
                        full += 1;
                        worst = worst.max(far([0, 1, 2].map(|n| f32::from(c[n])), rgb(&m, x as i32, y as i32)));
                    }
                }
                assert!(f64::from(full) > 150.0 * p.k * p.k && worst <= 6.0, "{cw}: a spot of {spot:?}: {full} pixels of it filled, off by up to {worst} levels");
            }
        }
    }

    /// A thing in the colours of its row's own glow (a brown box in a gold row, a pink one in a rainbow row) is lifted
    /// whole where the world is calm: the glow is not the world, and makes it no unruly one.
    #[test]
    fn a_thing_in_its_glows_colours_is_lifted_whole() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let mid = p.top + ROW.1 * p.k + 0.3;
        for (q, colour) in [(GOLD, [140.0, 95.0, 55.0]), (RAINBOW, [225.0, 150.0, 225.0])] {
            let before = world(w, h, 45.0);
            let mut with = before.clone();
            put(&mut with, (w, h), &p, mid, colour_of(q), &WORDS_A, 1.0, 0.0);
            // (the thing: a square 100 units across, in place of the disc)
            for y in 0..h {
                for x in 0..w {
                    let (u, v) = ((x as f64 + 0.5 - p.left) / p.k - PICTURE.0, (y as f64 + 0.5 - mid) / p.k);
                    let a = ((50.0 - u.abs().max(v.abs())) * p.k + 0.5).clamp(0.0, 1.0) as f32;
                    let c = &mut with[(y * w + x) * 3..][..3];
                    (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + colour[i] * a);
                }
            }
            let m = mat(&with, w, h);
            let found = bars(&m, (0, 0), &p);
            let row = lift(&m, (0, 0), &p, &found[0], None).unwrap_or_else(|| panic!("quality {q}: not lifted"));
            assert_eq!(row.quality, q);
            let (x0, y0, part) = (row.at.0 as usize + row.pic.x, row.at.1 as usize + row.pic.y, row.pic);
            let d = draw(&as_lifted(&[row]), &p).unwrap();
            let mut made = before.clone();
            over(&mut made, w, &d);
            let mut off = 0.0;
            for y in y0..y0 + part.h {
                for i in (y * w + x0) * 3..(y * w + x0 + part.w) * 3 {
                    off += (made[i] - with[i]).abs();
                }
            }
            let off = off / (part.w * part.h) as f32;
            assert!(off < 8.0, "quality {q}: its picture is off by {off:.1} levels (red, green and blue together)");
        }
    }

    /// To find out what is not repeated: a row with no bar to be found is told by its strip and its words, and so is
    /// the row for Research Points as the game's files have it; words on the world as it is are not.
    #[test]
    fn a_row_without_a_bar_is_told_by_its_strip() {
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let lines = |pic: &mut [f32], slot: f64, from: f64, strip_of: &dyn Fn(f64, f64) -> ([f32; 3], f32)| {
                let mid = p.top + (ROW.1 + ROW.2 * slot) * p.k;
                for y in 0..h {
                    for x in 0..w {
                        let (u, v) = ((x as f64 + 0.5 - p.left) / p.k, (y as f64 + 0.5 - mid) / p.k);
                        let c = &mut pic[(y * w + x) * 3..][..3];
                        let (colour, a) = strip_of(u, v);
                        (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + colour[i] * a);
                        if u >= from && u < from + 300.0 && v.abs() < 17.0 && ((u - from) / 13.0).fract() * 13.0 < 5.0 {
                            c.copy_from_slice(&[255.0; 3]);
                        }
                    }
                }
            };
            for light in [80.0, 160.0] {
                let none = |_: f64, _: f64| ([0.0; 3], 0.0);
                let ordinary = |u: f64, v: f64| (STRIP, strip(u, v, ROW.0, ROW.1, p.k));
                let points = |u: f64, v: f64| ([51.0; 3], if (-9.0..430.0).contains(&u) && v.abs() < 49.0 { 0.5 } else { 0.0 });
                let mut pic = world(w, h, light);
                lines(&mut pic, 0.0, 170.0, &none);
                assert!(strips(&mat(&pic, w, h), (0, 0), &p).is_empty(), "{cw} on {light}: words with no strip");
                lines(&mut pic, 1.0, 170.0, &ordinary);
                lines(&mut pic, 2.0, 232.0, &points);
                let found = strips(&mat(&pic, w, h), (0, 0), &p);
                assert_eq!(found.iter().map(|f| f.1).collect::<Vec<_>>(), ["an ordinary row", "Research Points"], "{cw} on {light}: {found:?}");
                assert!((found[0].0 - ROW.1 - ROW.2).abs() < 0.1 && (found[1].0 - ROW.1 - 2.0 * ROW.2).abs() < 0.1);
            }
        }
    }

    /// Every size of the game's picture a player's PC may give, and every place the list may be at in it: the rows
    /// are found there, at that place and no other, and made again as they are.
    #[test]
    fn the_list_is_found_wherever_it_may_be_at_every_size() {
        // 16:9 from 720p to 4K; the game's own 4:3 sizes; 16:10 and 5:4 screens; 21:9 and wider; a window of no
        // round size
        let sizes = [
            (1280, 720), (1366, 768), (1600, 900), (1920, 1080), (2560, 1440), (3200, 1800), (3840, 2160),
            (1440, 1080), (1280, 960), (1024, 768), (1280, 800), (1440, 900), (1680, 1050), (1920, 1200), (2560, 1600), (1280, 1024),
            (2560, 1080), (3440, 1440), (3840, 1600), (3840, 1080), (1287, 731), (1600, 837), (2560, 1369),
        ];
        let mut tried = 0;
        for (cw, ch) in sizes {
            let places = Place::all(cw, ch);
            // (the picture's left part, as far as any of the lists reaches)
            let (w, h) = ((places.iter().map(|p| (p.left + (LIST_WIDE + 60.0) * p.k).ceil() as usize).max().unwrap()).min(cw as usize), ch as usize);
            for (i, p) in places.iter().enumerate() {
                // (a list that would not be whole on the picture is none)
                if p.top < 0.0 || p.left + 600.0 * p.k > f64::from(cw) {
                    continue;
                }
                let before = world(w, h, 90.0);
                let mut with = before.clone();
                let mids = [p.top + ROW.1 * p.k, p.top + (ROW.1 + ROW.2) * p.k];
                put(&mut with, (w, h), p, mids[0], QUALITY[3], &WORDS_A, 1.0, 0.0);
                put(&mut with, (w, h), p, mids[1], QUALITY[1], &WORDS_B, 1.0, 0.0);
                let m = mat(&with, w, h);
                // as the feed looks while no row is there: the box around every place's narrow part
                let columns: Vec<Rect> = places.iter().map(Place::column).collect();
                let (x0, y0) = (columns.iter().map(|c| c.0).min().unwrap().max(0), columns.iter().map(|c| c.1).min().unwrap().max(0));
                let (x1, y1) = (columns.iter().map(|c| c.0 + c.2).max().unwrap().min(w as i32), columns.iter().map(|c| c.1 + c.3).max().unwrap().min(h as i32));
                let narrow = part(&m, (x0 as usize, y0 as usize, (x1 - x0) as usize, (y1 - y0) as usize));
                let (at, found) = spot(&narrow, (x0, y0), &places).unwrap_or_else(|| panic!("{cw}x{ch}: no bar found for the list at place {i}, {p:?}"));
                assert_eq!((at, found.len()), (i, 2), "{cw}x{ch}: the list at place {i} ({p:?}) was taken to be at place {at}: {found:?}");
                for (b, mid) in found.iter().zip(&mids) {
                    assert!((b.y - mid).abs() < 0.4 && (b.x - (p.left + BAR.0 * p.k)).abs() < 0.4, "{cw}x{ch}, place {i}: {b:?}, its middle at {mid}");
                }
                // and from the rows' own part: lifted, and made again as they are
                let band = p.band(p.reach(&found));
                let (bx, by) = (band.0.max(0), band.1.max(0));
                let rows_part = part(&m, (bx as usize, by as usize, ((band.0 + band.2).min(w as i32) - bx) as usize, ((band.1 + band.3).min(h as i32) - by) as usize));
                let again = bars(&rows_part, (bx, by), p);
                let lifted: Vec<Lifted> = again.iter().filter_map(|b| lift(&rows_part, (bx, by), p, b, None)).collect();
                assert_eq!(lifted.iter().map(|r| (r.quality, r.strong)).collect::<Vec<_>>(), [(4, 1.0), (2, 1.0)], "{cw}x{ch}, place {i} ({p:?}): {again:?}");
                let d = draw(&as_lifted(&lifted), p).unwrap();
                let mut made = before.clone();
                over(&mut made, w, &d);
                let off: f32 = made.iter().zip(&with).map(|(a, b)| (a - b).abs()).sum::<f32>() / (d.size.0 * d.size.1 * 3) as f32;
                // (the smaller the picture, the less of a stroke that is hardly a pixel wide can be told from the ground)
                assert!(off < if p.k < 0.39 { 2.4 } else { 1.2 }, "{cw}x{ch}, place {i}: off by {off:.2} levels on average");
                tried += 1;
            }
        }
        assert!(tried >= 40, "{tried}");
    }

    #[test]
    fn rows_are_found_whatever_their_colour_and_made_again_as_they_are() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            for light in [45.0, 110.0, 205.0] {
                let before = world(w, h, light);
                let mut with = before.clone();
                let mids: Vec<f64> = (0..4).map(|i| p.top + (56.0 + ROW.2 * f64::from(i)) * p.k + 0.3).collect();
                for (i, mid) in mids.iter().enumerate() {
                    put(&mut with, (w, h), &p, *mid, QUALITY[[3, 1, 4, 0][i]], if i % 2 == 0 { &WORDS_A } else { &WORDS_B }, 1.0, 0.0);
                }
                let m = mat(&with, w, h);
                // by the narrow part alone, as it is looked at while no row is there
                let c = p.column();
                let narrow = part(&m, (c.0.max(0) as usize, c.1.max(0) as usize, c.2 as usize, c.3 as usize));
                let found = bars(&narrow, (c.0.max(0), c.1.max(0)), &p);
                assert_eq!(found.len(), 4, "{cw}x{ch} on {light}: {found:?}");
                for (b, mid) in found.iter().zip(&mids) {
                    assert!((b.y - mid).abs() < 0.35 && (b.x - (p.left + BAR.0 * p.k)).abs() < 0.35, "{cw}x{ch} on {light}: {b:?}, its middle at {mid}");
                }
                // the rows whole, made again and laid over the world as it was: the picture with the rows
                let lifted: Vec<Lifted> = found.iter().filter_map(|b| lift(&m, (0, 0), &p, b, None)).collect();
                assert_eq!(lifted.len(), 4, "{cw}x{ch} on {light}");
                assert_eq!(lifted.iter().map(|r| (r.quality, r.strong)).collect::<Vec<_>>(), [(4, 1.0), (2, 1.0), (5, 1.0), (1, 1.0)], "{cw}x{ch} on {light}: {found:?}");
                let d = draw(&as_lifted(&lifted), &p).unwrap();
                let mut made = before.clone();
                over(&mut made, w, &d);
                let (mut sum, mut n, mut worst) = (0f64, 0f64, 0f32);
                for y in d.at.1 as usize..d.at.1 as usize + d.size.1 {
                    for x in d.at.0 as usize..d.at.0 as usize + d.size.0 {
                        for i in 0..3 {
                            let off = (made[(y * w + x) * 3 + i] - with[(y * w + x) * 3 + i]).abs();
                            sum += f64::from(off);
                            n += 1.0;
                            worst = worst.max(off);
                        }
                    }
                }
                println!("{cw}x{ch} on {light}: off by {:.2} levels on average (worst {worst:.0})", sum / n);
                // (by hand, with `LOOT_OUT`: the picture with the rows, the rows made again, and four times what is between them)
                if let Ok(out) = std::env::var("LOOT_OUT") {
                    let (dw, dh) = d.size;
                    let mut sheet = vec![255u8; dw * dh * 3 * 4];
                    for y in 0..dh {
                        for x in 0..dw {
                            let i = ((d.at.1 as usize + y) * w + d.at.0 as usize + x) * 3;
                            for n in 0..3 {
                                sheet[(y * dw + x) * 4 + n] = with[i + n].clamp(0.0, 255.0) as u8;
                                sheet[((dh + y) * dw + x) * 4 + n] = made[i + n].clamp(0.0, 255.0) as u8;
                                sheet[((2 * dh + y) * dw + x) * 4 + n] = ((made[i + n] - with[i + n]).abs() * 4.0).min(255.0) as u8;
                            }
                        }
                    }
                    write_png(&std::path::Path::new(&out).join(format!("made-{ch}-{light}.png")), dw, dh * 3, &sheet);
                }
                // (a 720p picture's strokes are hardly more than a pixel wide: less of them can be told from the ground)
                assert!(sum / n < if ch < 1000 { 2.0 } else { 1.2 }, "{cw}x{ch} on {light}: off by {:.2} levels on average (worst {worst:.0})", sum / n);
            }
        }
    }

    /// The rainbow quality's row: its bar runs through colours (in steps from line to line that grow as the picture
    /// gets smaller), a glow lies over the strip's left end, and its words run from blue to pink. It is found, told
    /// as the sixth quality and made again; and found while it fades in.
    #[test]
    fn the_rainbow_qualitys_row_is_found_and_made_again() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            for light in [45.0, 110.0, 205.0] {
                let before = world(w, h, light);
                let mut with = before.clone();
                let mids = [p.top + 56.0 * p.k + 0.3, p.top + (56.0 + ROW.2) * p.k + 0.3];
                put(&mut with, (w, h), &p, mids[0], RAINBOW_MEAN, &WORDS_A, 1.0, 0.0);
                put(&mut with, (w, h), &p, mids[1], QUALITY[0], &WORDS_B, 1.0, 0.0);
                let m = mat(&with, w, h);
                let found = bars(&m, (0, 0), &p);
                assert_eq!(found.len(), 2, "{cw} on {light}: {found:?}");
                let lifted: Vec<Lifted> = found.iter().filter_map(|b| lift(&m, (0, 0), &p, b, None)).collect();
                assert_eq!(lifted.iter().map(|r| (r.quality, r.strong)).collect::<Vec<_>>(), [(RAINBOW, 1.0), (1, 1.0)], "{cw} on {light}: {found:?}");
                // its words keep their colours: blue above, pink under
                let r = &lifted[0];
                let (top, foot) = (r.ink_colour[r.words.h / 2 - (12.0 * p.k) as usize], r.ink_colour[r.words.h / 2 + (12.0 * p.k) as usize]);
                assert!(top[2] > top[0] && foot[0] > foot[1], "{cw} on {light}: its words are {top:?} above and {foot:?} under");
                let d = draw(&as_lifted(&lifted), &p).unwrap();
                let mut made = before.clone();
                over(&mut made, w, &d);
                let off: f32 = made.iter().zip(&with).map(|(a, b)| (a - b).abs()).sum::<f32>() / (d.size.0 * d.size.1 * 3) as f32;
                assert!(off < if ch < 1000 { 2.4 } else { 1.4 }, "{cw} on {light}: off by {off:.2} levels on average");
                // half faded in, a little left of its place: found and lifted
                let mut with = before.clone();
                put(&mut with, (w, h), &p, mids[0], RAINBOW_MEAN, &WORDS_A, 0.6, 20.0);
                let m = mat(&with, w, h);
                let found = bars(&m, (0, 0), &p);
                assert_eq!(found.len(), 1, "{cw} on {light}, fading: {found:?}");
                assert!(lift(&m, (0, 0), &p, &found[0], None).is_some(), "{cw} on {light}: not lifted while it fades in");
            }
        }
    }

    /// The rainbow quality's row on snow and on a white wall: its glow and the pink middle of its bar are then nearly
    /// one colour, and it is found all the same, in each of the list's places.
    #[test]
    fn the_rainbow_qualitys_row_is_found_on_a_white_world() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mut lost = vec![];
            for white in [[255.0; 3], [240.0; 3], [235.0, 240.0, 248.0]] {
                let mut pic: Vec<f32> = (0..w * h).flat_map(|_| white).collect();
                let mids: Vec<f64> = (0..4).map(|n| p.top + (ROW.1 + ROW.2 * f64::from(n)) * p.k + 0.3).collect();
                for mid in &mids {
                    put(&mut pic, (w, h), &p, *mid, RAINBOW_MEAN, &WORDS_A, 1.0, 0.0);
                }
                let m = mat(&pic, w, h);
                let found = bars(&m, (0, 0), &p);
                for (n, mid) in mids.iter().enumerate() {
                    let row = found.iter().find(|b| (b.y - mid).abs() < 1.0).and_then(|b| lift(&m, (0, 0), &p, b, None));
                    if row.is_none_or(|r| (r.quality, r.strong) != (RAINBOW, 1.0)) {
                        lost.push((white[0], n));
                    }
                }
            }
            assert!(lost.is_empty(), "{cw}: not found: (the world's red, the row's place) {lost:?}");
        }
    }

    #[test]
    fn a_row_is_followed_as_it_comes_in_and_goes() {
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + 56.0 * p.k;
            for (slid, strong) in [(0.0, 1.0f32), (4.0, 1.0), (30.0, 0.7), (60.0, 0.4), (90.0, 0.25)] {
                let mut pic = world(w, h, 80.0);
                put(&mut pic, (w, h), &p, mid, QUALITY[3], &WORDS_A, strong, slid);
                let m = mat(&pic, w, h);
                let found = bars(&m, (0, 0), &p);
                assert_eq!(found.len(), 1, "{cw}: slid {slid}, strong {strong}: {found:?}");
                assert!((found[0].x - (p.left + (BAR.0 - slid) * p.k)).abs() < 0.6, "{cw}: slid {slid}: {:?}", found[0]);
                let row = lift(&m, (0, 0), &p, &found[0], None).unwrap_or_else(|| panic!("{cw}: slid {slid}, strong {strong}: not lifted"));
                assert!((row.strong - strong).abs() < 0.08, "{cw}: slid {slid}: strong {} for {strong}", row.strong);
                // nothing is drawn left of where the strip stands at its place
                let d = draw(&as_lifted(&[row]), &p).unwrap();
                assert!(f64::from(d.at.0) >= p.left - (AROUND + 4.0) * p.k - 2.0, "{cw}: slid {slid}: {:?}", d.at);
            }
        }
    }

    #[test]
    fn nothing_is_taken_for_a_row_that_is_not_one() {
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            // the world alone
            for light in [45.0, 110.0, 205.0] {
                assert!(bars(&mat(&world(w, h, light), w, h), (0, 0), &p).is_empty(), "{cw} on {light}");
            }
            // a bar with no words beside it: found as a bar, not lifted as a row
            let mut pic = world(w, h, 80.0);
            put(&mut pic, (w, h), &p, p.top + 56.0 * p.k, QUALITY[2], &[], 1.0, 0.0);
            let m = mat(&pic, w, h);
            let found = bars(&m, (0, 0), &p);
            assert_eq!(found.len(), 1);
            assert!(lift(&m, (0, 0), &p, &found[0], None).is_none());
            // a line of another height, or one that is not one colour, is no bar
            let mut pic = world(w, h, 80.0);
            let x = (p.left + BAR.0 * p.k) as usize;
            for y in 0..(120.0 * p.k) as usize {
                let c = &mut pic[((p.top as usize + y) * w + x - 1) * 3..][..9];
                c.copy_from_slice(&[250.0, 90.0, 250.0].repeat(3));
            }
            for y in 0..(72.0 * p.k) as usize {
                let c = &mut pic[((p.top as usize + (200.0 * p.k) as usize + y) * w + x - 1) * 3..][..9];
                c.copy_from_slice(&[if y % 9 < 4 { 250.0 } else { 40.0 }, 90.0, 250.0].repeat(3));
            }
            assert!(bars(&mat(&pic, w, h), (0, 0), &p).is_empty(), "{cw}");
        }
    }

    /// A row at full strength is found where the world is far lighter on one side of its bar than on the other (the edge
    /// of a trunk or a wall right behind it), in its place and on its way there.
    #[test]
    fn a_bar_is_found_over_an_upright_edge_of_the_world() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k + 0.3;
            let mut lost = vec![];
            for (q, left, right) in [(1, 200.0, 110.0), (2, 200.0, 110.0), (2, 200.0, 140.0), (3, 200.0, 110.0), (3, 230.0, 150.0), (4, 200.0, 110.0), (4, 230.0, 150.0), (5, 200.0, 110.0), (5, 230.0, 110.0)] {
                for slid in [0.0, 3.0, 15.0] {
                    let middle = (p.left + (BAR.0 - slid) * p.k).floor() as usize;
                    let mut pic: Vec<f32> = (0..w * h).flat_map(|i| [if i % w < middle { left } else { right }; 3]).collect();
                    put(&mut pic, (w, h), &p, mid, colour_of(q), &WORDS_A, 1.0, slid);
                    let m = mat(&pic, w, h);
                    let found = bars(&m, (0, 0), &p);
                    let there = |b: &&Bar| (b.y - mid).abs() < 1.0 && (b.x - p.left - (BAR.0 - slid) * p.k).abs() < 1.2;
                    if found.iter().find(there).and_then(|b| lift(&m, (0, 0), &p, b, None)).is_none_or(|r| r.quality != q) {
                        lost.push((q, left, right, slid));
                    }
                }
            }
            assert!(lost.is_empty(), "{cw}: not found: (quality, left, right, slid) {lost:?}");
        }
    }

    /// A light thing of the world that touches the bar's end, in its column (a stalk, a post), hides it at no length and
    /// moves its middle by little.
    #[test]
    fn a_bar_is_found_where_a_thing_of_the_world_touches_its_end() {
        for (cw, ch) in [(1280, 720), (1600, 900), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let mid = p.top + ROW.1 * p.k + 0.3;
            let (w, h) = ((p.left + 80.0 * p.k) as usize, (mid + 90.0 * p.k) as usize);
            let (mut lost, mut worst) = (vec![], 0.0f64);
            for q in [1, 3] {
                for side in [-1.0, 1.0] {
                    for lines in 0..=8 {
                        let mut pic: Vec<f32> = (0..w * h).flat_map(|_| [70.0, 90.0, 60.0]).collect();
                        // (3 pixels wide, from the bar's middle to so many lines past its end)
                        let (end, xc) = ((mid + side * BAR.2 / 2.0 * p.k).round() as i32, (p.left + BAR.0 * p.k).floor() as usize);
                        let (y0, y1) = if side > 0.0 { (mid as i32, end + lines) } else { (end - lines, mid as i32) };
                        for y in y0.max(0) as usize..(y1.max(0) as usize).min(h) {
                            for x in xc - 1..xc + 2 {
                                pic[(y * w + x) * 3..][..3].copy_from_slice(&[240.0, 235.0, 220.0]);
                            }
                        }
                        put(&mut pic, (w, h), &p, mid, colour_of(q), &[], 1.0, 0.0);
                        let found = bars(&mat(&pic, w, h), (0, 0), &p);
                        match found.iter().find(|b| (b.y - mid).abs() < 6.0 && (b.x - p.left - BAR.0 * p.k).abs() < 1.2) {
                            Some(b) => worst = worst.max((b.y - mid).abs()),
                            None => lost.push((q, side, lines)),
                        }
                    }
                }
            }
            assert!(lost.is_empty() && worst < 0.5, "{cw}: not found: (quality, side, lines) {lost:?}; the middle off by up to {worst:.2} pixels");
        }
    }

    /// A row comes in where a level edge of the world lies along its strip's edge (the top of a wall, a step, a shore):
    /// half of what is looked at says nothing sensible then, and the other half says the strip is there.
    #[test]
    fn a_row_is_told_where_an_edge_of_the_world_lies_along_its_own() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k + 0.3;
            let mut lost = vec![];
            for (side, above, under) in [(-1.0, 200.0, 60.0), (1.0, 60.0, 200.0), (-1.0, 60.0, 200.0), (1.0, 200.0, 60.0)] {
                for by in [-1, 0, 1] {
                    let edge = (mid + side * ROW.1 * p.k).floor() as i32 + by;
                    let mut pic: Vec<f32> = (0..w * h).flat_map(|i| [if ((i / w) as i32) < edge { above } else { under }; 3]).collect();
                    put(&mut pic, (w, h), &p, mid, QUALITY[2], &WORDS_A, 1.0, 0.0);
                    let m = mat(&pic, w, h);
                    if bars(&m, (0, 0), &p).iter().find(|b| (b.y - mid).abs() < 1.0).and_then(|b| lift(&m, (0, 0), &p, b, None)).is_none() {
                        lost.push((side, above, under, by));
                    }
                }
            }
            assert!(lost.is_empty(), "{cw}: not lifted: (which edge, the world above it, under it, moved by) {lost:?}");
        }
    }

    /// As many rows as have room down the list are found and made again at once: five, where the game shows four in
    /// its own list and five in the lucky-catch one.
    #[test]
    fn five_rows_at_once_are_all_found_and_made_again() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let before = world(w, h, 90.0);
            let mut with = before.clone();
            let mids: Vec<f64> = (0..5).map(|i| p.top + (ROW.1 + ROW.2 * f64::from(i)) * p.k).collect();
            for (i, mid) in mids.iter().enumerate() {
                put(&mut with, (w, h), &p, *mid, QUALITY[i % 5], if i % 2 == 0 { &WORDS_A } else { &WORDS_B }, 1.0, 0.0);
            }
            let m = mat(&with, w, h);
            // the narrow part holds every one of them, and so does the rows' own part
            let c = p.column();
            let narrow = part(&m, (c.0.max(0) as usize, c.1.max(0) as usize, c.2 as usize, (c.3 as usize).min(h - c.1.max(0) as usize)));
            let found = bars(&narrow, (c.0.max(0), c.1.max(0)), &p);
            assert_eq!(found.len(), 5, "{cw}: {found:?}");
            let band = p.band(p.reach(&found));
            let (bx, by) = (band.0.max(0), band.1.max(0));
            let rows_part = part(&m, (bx as usize, by as usize, ((band.0 + band.2).min(w as i32) - bx) as usize, ((band.1 + band.3).min(h as i32) - by) as usize));
            let again = bars(&rows_part, (bx, by), &p);
            let lifted: Vec<Lifted> = again.iter().filter_map(|b| lift(&rows_part, (bx, by), &p, b, None)).collect();
            assert_eq!(lifted.iter().map(|r| r.quality).collect::<Vec<_>>(), [1, 2, 3, 4, 5], "{cw}: {} bars in the rows' part", again.len());
            let d = draw(&as_lifted(&lifted), &p).unwrap();
            let mut made = before.clone();
            over(&mut made, w, &d);
            let off: f32 = made.iter().zip(&with).map(|(a, b)| (a - b).abs()).sum::<f32>() / (d.size.0 * d.size.1 * 3) as f32;
            assert!(off < if ch < 1000 { 2.4 } else { 1.2 }, "{cw}: off by {off:.2} levels on average");
        }
    }

    /// Things of the world that look like a bar do not hide a row: a brighter bar-shaped thing left of the row at its
    /// height is found beside the row's own bar, and only the row is lifted; a thin upright line of the world right
    /// behind the row's bar, longer than the bar, leaves the bar found.
    #[test]
    fn a_row_is_found_beside_and_before_things_that_look_like_its_bar() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k;
            let paint = |pic: &mut [f32], (u0, u1): (f64, f64), (v0, v1): (f64, f64), colour: [f32; 3]| {
                for y in (mid + v0 * p.k) as usize..(mid + v1 * p.k) as usize {
                    for x in (p.left + u0 * p.k).round() as usize..(p.left + u1 * p.k).round() as usize {
                        pic[(y * w + x) * 3..][..3].copy_from_slice(&colour);
                    }
                }
            };
            // a white bar-shaped thing 60 units left of the grey row's bar, at its height
            let mut pic = world(w, h, 60.0);
            put(&mut pic, (w, h), &p, mid, QUALITY[0], &WORDS_A, 1.0, 0.0);
            paint(&mut pic, (-42.0, -30.0), (-36.0, 36.0), [255.0, 255.0, 250.0]);
            let m = mat(&pic, w, h);
            let found = bars(&m, (0, 0), &p);
            assert_eq!(found.len(), 2, "{cw}: {found:?}");
            let (mut rows, now) = (Rows::default(), Instant::now());
            rows.look(&m, (0, 0), &p, &found, now, true);
            let lifted = rows.look(&m, (0, 0), &p, &found, now + Duration::from_millis(50), true);
            assert!(lifted.len() == 1 && (lifted[0].left - p.left).abs() < 0.6 && lifted[0].quality == 1, "{cw}: {:?}", lifted.iter().map(|r| (r.left, r.quality)).collect::<Vec<_>>());
            // a pale line of the world, 10 units wide, right behind the purple row's bar and far longer than it
            let mut pic = world(w, h, 60.0);
            paint(&mut pic, (19.0, 29.0), (-150.0, 150.0), [250.0, 245.0, 235.0]);
            put(&mut pic, (w, h), &p, mid, QUALITY[3], &WORDS_A, 1.0, 0.0);
            let m = mat(&pic, w, h);
            let found = bars(&m, (0, 0), &p);
            assert!(found.len() == 1 && (found[0].y - mid).abs() < 0.6, "{cw}: {found:?}");
            let row = lift(&m, (0, 0), &p, &found[0], None).unwrap_or_else(|| panic!("{cw}: the row before the line was not lifted"));
            assert_eq!((row.quality, row.strong), (4, 1.0), "{cw}");
        }
    }

    /// A bar with words beside it and no strip around them is no row (a bar that shows beside a map of ours, the map
    /// itself where the words would be); a row whose name is on two lines (in smaller letters, inside the row: the
    /// game makes no row taller for it) is one, and lifted whole.
    #[test]
    fn a_row_has_its_strip_and_a_name_on_two_lines_stays_inside_it() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + 80.0 * p.k;
            for light in [70.0, 150.0, 220.0] {
                // the bar and bright strokes where words would be, on the world as it is: no strip
                let mut pic = world(w, h, light);
                let left = p.left;
                for y in 0..h {
                    let v = (y as f64 + 0.5 - mid) / p.k;
                    for x in 0..w {
                        let u = (x as f64 + 0.5 - left) / p.k;
                        let c = &mut pic[(y * w + x) * 3..][..3];
                        let a = bar(u, v, p.k);
                        (0..3).for_each(|i| c[i] = c[i] * (1.0 - a) + QUALITY[3][i] * a);
                        if (170.0..500.0).contains(&u) && v.abs() < 17.0 && ((u - 170.0) / 13.0).fract() * 13.0 < 5.0 {
                            c.copy_from_slice(&[255.0; 3]);
                        }
                    }
                }
                let m = mat(&pic, w, h);
                let found = bars(&m, (0, 0), &p);
                assert_eq!(found.len(), 1, "{cw} on {light}");
                assert!(lift(&m, (0, 0), &p, &found[0], None).is_none(), "{cw} on {light}: taken for a row with no strip there");
                // a real row, its name on one line and on two
                for lines in [&[(0.0, 17.0)][..], &[(-24.0, 14.0), (24.0, 14.0)][..]] {
                    let before = world(w, h, light);
                    let mut with = before.clone();
                    put_with(&mut with, (w, h), &p, mid, QUALITY[3], &WORDS_A, 1.0, 0.0, lines);
                    let m = mat(&with, w, h);
                    let found = bars(&m, (0, 0), &p);
                    assert_eq!(found.len(), 1, "{cw} on {light}, {} lines", lines.len());
                    let row = lift(&m, (0, 0), &p, &found[0], None).unwrap_or_else(|| panic!("{cw} on {light}, {} lines: not lifted", lines.len()));
                    assert_eq!((row.half, row.wide), (ROW.1, ROW.0), "{cw} on {light}, {} lines", lines.len());
                    let d = draw(&as_lifted(&[row]), &p).unwrap();
                    let mut made = before.clone();
                    over(&mut made, w, &d);
                    let off: f32 = made.iter().zip(&with).map(|(a, b)| (a - b).abs()).sum::<f32>() / (d.size.0 * d.size.1 * 3) as f32;
                    assert!(off < if ch < 1000 { 2.0 } else { 1.2 }, "{cw} on {light}, {} lines: off by {off:.2} levels on average", lines.len());
                }
            }
        }
    }

    /// A name too wide for one line is on two, and its count stands where it would behind a name as wide as the name's
    /// box: 32 units right of its 700, on the row's middle line, however short the two lines are. It is lifted with
    /// the name, on a strip as long as the game's, and nothing that is between them. And on one line a count 66 units
    /// behind the name is its (a full-width bracket has a blank of its own), a bright thing of the world there is not.
    #[test]
    fn the_count_behind_a_name_on_two_lines_is_lifted_with_it() {
        let (upper, lower, middle) = ((-24.0, 14.0), (24.0, 14.0), (0.0, 17.0));
        let name = [((170.0, 560.0), upper), ((170.0, 430.0), lower)];
        let with_count = [name[0], name[1], ((895.0, 980.0), middle)];
        // (one line, its last stroke's end 396 units along; and a count's low "x" and its digits)
        let bracket = [((170.0, 400.0), middle), ((462.0, 480.0), (6.0, 14.0)), ((488.0, 527.0), middle)];
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + ROW.1 * p.k + 0.3;
            for q in [3, GOLD, RAINBOW] {
                // (`line`: an upright line of the world, 8 units wide, how far along the row and how light)
                let look = |words: &[((f64, f64), (f64, f64))], wide: f64, line: (f64, f32)| {
                    let mut pic = world(w, h, 70.0);
                    for y in 0..h {
                        for x in (p.left + line.0 * p.k).round() as usize..(p.left + (line.0 + 8.0) * p.k).round() as usize {
                            pic[(y * w + x) * 3..][..3].copy_from_slice(&[line.1; 3]);
                        }
                    }
                    put_wide(&mut pic, (w, h), &p, mid, colour_of(q), words, 1.0, 0.0, wide);
                    let m = mat(&pic, w, h);
                    let found = bars(&m, (0, 0), &p);
                    let b = found.iter().find(|b| (b.y - mid).abs() < 1.0).unwrap_or_else(|| panic!("{cw}, quality {q}: no bar: {found:?}"));
                    lift(&m, (0, 0), &p, b, None).unwrap_or_else(|| panic!("{cw}, quality {q}: not lifted"))
                };
                let ink = |r: &Lifted, u: f64| (0..r.size.1).map(|y| r.ink_at((p.left + u * p.k) as usize - r.at.0 as usize, y)).max().unwrap();
                // (the count's last stroke ends 978 units along; the pale line between it and the name is no word)
                let r = look(&with_count, 978.0 + AFTER_WORDS, (720.0, 150.0));
                assert!(ink(&r, 975.5) > 150, "{cw}, quality {q}: the count's last stroke: {}", ink(&r, 975.5));
                assert!((r.wide - 978.0 - AFTER_WORDS).abs() < 5.0, "{cw}, quality {q}: the strip is {} long", r.wide);
                assert!(ink(&r, 549.5) > 150 && ink(&r, 724.0) < 20, "{cw}, quality {q}: the name's end {}, the pale line {}", ink(&r, 549.5), ink(&r, 724.0));
                assert_eq!(look(&name, ROW.0, (720.0, 150.0)).wide, ROW.0, "{cw}, quality {q}: the name alone");
                let r = look(&bracket, ROW.0, (1200.0, 70.0));
                assert!(ink(&r, 464.5) > 150 && ink(&r, 516.5) > 150, "{cw}, quality {q}: a count 66 units behind the name: {}, {}", ink(&r, 464.5), ink(&r, 516.5));
                let r = look(&bracket[..1], ROW.0, (460.0, 250.0));
                assert!(ink(&r, 393.5) > 150 && ink(&r, 464.0) == 0, "{cw}, quality {q}: a thing of the world 64 units behind the name: {}", ink(&r, 464.0));
            }
        }
    }

    /// On a small picture a stroke is hardly wider than a pixel, and one between two of them is faint in both. A dash in a name
    /// and the "1" and the "4" of a count are the words' all the same, wherever in a pixel they lie.
    #[test]
    fn a_count_is_lifted_whole_on_a_small_picture() {
        for (cw, ch, places) in [(1280, 720, 256), (1360, 768, 32), (1600, 900, 32), (1920, 1080, 32)] {
            // (only as much of the picture as a row needs)
            let whole = Place::of(cw, ch);
            let p = Place { top: 2.0 * AROUND * whole.k, ..whole };
            let (w, h) = (cw as usize * 2 / 5, ((2.0 * ROW.1 + 4.0 * AROUND) * p.k) as usize + 2);
            let mut cut = Vec::new();
            for n in 0..places {
                // (in an order that spreads the first few of them all over the pixel)
                let at = n * 33 % 256;
                let (across, down) = (f64::from(at % 16) / 16.0, f64::from(at / 16) / 16.0);
                let (mid, on) = (p.top + ROW.1 * p.k + down, across / p.k);
                let digits = ["4", "41", "340", "1111"][((n + n / 16) % 4) as usize];
                let (mut lines, end) = count_signs(516.0 + on, digits);
                lines.push([(330.0 + on, 1.0), (347.0 + on, 1.0)]);
                let mut pic = world(w, h, 110.0);
                put(&mut pic, (w, h), &p, mid, QUALITY[2], &[(170.0 + on, 305.0 + on), (374.0 + on, 487.0 + on)], 1.0, 0.0);
                strokes(&mut pic, (w, h), &p, mid, &lines);
                let m = mat(&pic, w, h);
                let found = bars(&m, (0, 0), &p);
                let b = found.iter().find(|b| (b.y - mid).abs() < 1.0).unwrap_or_else(|| panic!("{cw}: no bar: {found:?}"));
                let row = lift(&m, (0, 0), &p, b, None).unwrap_or_else(|| panic!("{cw}, x{digits}, {across} on, {down} down: not lifted"));
                let last = (0..row.size.0).rev().find(|x| (0..row.size.1).any(|y| row.ink_at(*x, y) > 90)).unwrap_or(0);
                let off = (f64::from(row.at.0) + last as f64 + 0.5 - p.left) / p.k - end;
                if off.abs() > 2.5 + 1.0 / p.k {
                    cut.push(format!("x{digits}, {across} on, {down} down: {off:.0}"));
                }
            }
            assert!(cut.is_empty(), "{cw}: {} of {places} end elsewhere: {}", cut.len(), cut.join("; "));
        }
    }

    /// What is in one look and not in the next (a bright line of the world that passes behind the words) is not in
    /// the row made again; the words are.
    #[test]
    fn what_passes_behind_a_row_is_not_part_of_it() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let mid = p.top + 56.0 * p.k;
        let mut rows = Rows::default();
        let t0 = Instant::now();
        let look = |rows: &mut Rows, line_at: Option<usize>, at: Instant| {
            let mut pic = world(w, h, 80.0);
            if let Some(x) = line_at {
                // a thin bright line down through where the words are
                for y in (mid - 30.0) as usize..(mid + 30.0) as usize {
                    pic[(y * w + x) * 3..][..3].copy_from_slice(&[250.0, 250.0, 240.0]);
                }
            }
            put(&mut pic, (w, h), &p, mid, QUALITY[3], &WORDS_A, 1.0, 0.0);
            let m = mat(&pic, w, h);
            let found = bars(&m, (0, 0), &p);
            rows.look(&m, (0, 0), &p, &found, at, true)
        };
        let ink_at = |row: &Lifted, x: usize| (0..row.size.1).map(|y| row.ink_at(x - row.at.0 as usize, y)).max().unwrap();
        // (a place between two words, where the line passes, and a stroke of the first word)
        let (between, stroke) = ((p.left + 420.0 * p.k) as usize, (p.left + 172.5 * p.k) as usize);
        assert!(look(&mut rows, None, t0).is_empty(), "shown from one look");
        let with_line = look(&mut rows, Some(between), t0 + Duration::from_millis(33));
        assert!(ink_at(&with_line[0], between) < 20, "the line was taken for ink: {}", ink_at(&with_line[0], between));
        assert!(ink_at(&with_line[0], stroke) > 200, "the words went with it");
        // (such looks alone do take it: it is two different ones together that tell)
        let mut alone = Rows::default();
        look(&mut alone, Some(between), t0);
        assert!(ink_at(&look(&mut alone, Some(between), t0 + Duration::from_millis(33))[0], between) > 100);
        // a row that has gone is forgotten
        rows.look(&Mat::new(1, 1, 3), (0, 0), &p, &[], t0 + Duration::from_secs(1), true);
        assert!(rows.kept.is_empty());
    }

    /// A row that stands is not lifted again at every look, only checked; and the moment it says something else
    /// (other words, or the same name with another count) at the very same place, that is what is shown.
    #[test]
    fn a_row_that_stands_is_only_checked_and_other_words_are_seen_at_once() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let (w, h) = (cw as usize * 2 / 5, ch as usize);
            let mid = p.top + 56.0 * p.k;
            let picture = |words: &[(f64, f64)], light: f32| {
                let mut pic = world(w, h, light);
                put(&mut pic, (w, h), &p, mid, QUALITY[3], words, 1.0, 0.0);
                mat(&pic, w, h)
            };
            let ink_at = |row: &Lifted, u: f64| {
                let x = (p.left + u * p.k) as usize - row.at.0 as usize;
                (0..row.size.1).map(|y| row.ink_at(x, y)).max().unwrap()
            };
            let (mut rows, t0) = (Rows::default(), Instant::now());
            let look = |rows: &mut Rows, m: &Mat, n: u64| rows.look(m, (0, 0), &p, &bars(m, (0, 0), &p), t0 + Duration::from_millis(50 * n), true);
            // two looks agree; from then on the row is the same one, look after look, whatever the world behind does
            let first = look(&mut rows, &picture(&WORDS_A, 80.0), 0);
            let second = look(&mut rows, &picture(&WORDS_A, 80.0), 1);
            assert_eq!((first.len(), second.len()), (0, 1), "{cw}");
            let (mut lifted, mut n) = (rows.lifted, 2);
            for light in [80.0, 95.0, 60.0, 120.0, 80.0, 70.0, 200.0, 35.0] {
                let now = look(&mut rows, &picture(&WORDS_A, light), n);
                assert!(now.len() == 1 && Rc::ptr_eq(&now[0], &second[0]), "{cw}: the row changed over a world of {light}");
                n += 1;
            }
            assert!(rows.lifted - lifted <= 2 && rows.checked >= 6, "{cw}: lifted {} times in eight looks, checked {}", rows.lifted - lifted, rows.checked);
            // one stroke more at its end (another count): seen at the next look, and shown
            let longer = [WORDS_A[0], (WORDS_A[1].0, WORDS_A[1].1 + 26.0)];
            lifted = rows.lifted;
            let now = look(&mut rows, &picture(&longer, 80.0), n);
            assert!(rows.lifted > lifted, "{cw}: a longer row was taken for the one that stood");
            let now = if now.first().is_some_and(|r| ink_at(r, 520.5) > 150) { now } else { look(&mut rows, &picture(&longer, 80.0), n + 1) };
            assert!(ink_at(&now[0], 520.5) > 150, "{cw}: the longer row's last stroke is not shown: {}", ink_at(&now[0], 520.5));
            n += 2;
            // other words altogether: another row, shown when two looks agree on it
            assert!(look(&mut rows, &picture(&WORDS_B, 80.0), n).is_empty(), "{cw}");
            n += 1;
            let now = look(&mut rows, &picture(&WORDS_B, 80.0), n);
            assert!(ink_at(&now[0], 185.5) > 150 && ink_at(&now[0], 380.0) < 30, "{cw}: the old words stayed: {} {}", ink_at(&now[0], 185.5), ink_at(&now[0], 380.0));
            // after a while without a look nothing is taken for granted: the row is lifted anew
            let m = picture(&WORDS_B, 80.0);
            look(&mut rows, &m, n + 1);
            look(&mut rows, &m, n + 2);
            let found = bars(&m, (0, 0), &p);
            lifted = rows.lifted;
            rows.look(&m, (0, 0), &p, &found, t0 + Duration::from_millis(50 * (n + 3)), false);
            assert_eq!(rows.lifted, lifted + 1, "{cw}");
        }
    }

    /// The quick ways give what the plain ways give: the least and greatest over a square, the strip's strength at
    /// every pixel of a row's box, a number as a byte.
    #[test]
    fn the_quick_ways_are_the_plain_ways() {
        // (numbers that look random and are the same every time)
        let mut seed = 12345u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        };
        for (w, h) in [(1, 1), (3, 7), (40, 9), (9, 40), (123, 31)] {
            for r in 1..=6 {
                let plane: Vec<u8> = (0..w * h).map(|_| next()).collect();
                for least in [true, false] {
                    let pick = |a: u8, b: u8| if least { a.min(b) } else { a.max(b) };
                    let mut quick = plane.clone();
                    if least { spread(&mut quick, w, h, r, u8::min, 255) } else { spread(&mut quick, w, h, r, u8::max, 0) }
                    // plainly: across, then down
                    let mut across = plane.clone();
                    for y in 0..h {
                        for x in 0..w {
                            across[y * w + x] = (x.saturating_sub(r)..=(x + r).min(w - 1)).map(|n| plane[y * w + n]).reduce(pick).unwrap();
                        }
                    }
                    let mut plain = across.clone();
                    for y in 0..h {
                        for x in 0..w {
                            plain[y * w + x] = (y.saturating_sub(r)..=(y + r).min(h - 1)).map(|n| across[n * w + x]).reduce(pick).unwrap();
                        }
                    }
                    assert_eq!(quick, plain, "{w}x{h}, {r} away, least {least}");
                }
            }
        }
        for k in [0.2133, 0.2667, 0.31, 0.4, 0.5333, 0.8] {
            for (wide, half) in [(ROW.0, ROW.1), (1100.0, BOX_HALF), (LIST_WIDE, ROW.1)] {
                let (u_of, v_of) = (|x: usize| (x as f64 + 0.5) / k - AROUND - 2.3, |y: usize| (y as f64 + 0.5) / k - half - AROUND - 3.1);
                let (w, h) = (((wide + 60.0) * k) as usize, ((2.0 * (half + AROUND) + 8.0) * k) as usize);
                let strips = Strips::new(k, wide, half, &u_of, &v_of, w, h);
                for y in 0..h {
                    for x in 0..w {
                        assert_eq!(strips.at(x, y), strip(u_of(x), v_of(y), wide, half, k), "at {x}, {y} of a row {wide} wide, {half} half, {k} to a unit");
                    }
                }
            }
        }
        for n in 0..=25500 {
            let x = n as f32 / 100.0;
            assert_eq!(byte(x), x.round() as u8, "{x}");
        }
    }

    /// With a look only every eighth of a second, a row comes in, moves up and goes evenly on the screen: never more
    /// than a little stronger or fainter, or a few pixels further, from one drawing to the next.
    #[test]
    fn rows_come_move_and_go_evenly_between_looks() {
        let p = Place::of(1920, 1080);
        let (w, h) = (768, 1080);
        let lifted_at = |slot: f64, words: &[(f64, f64)]| {
            let mut pic = world(w, h, 90.0);
            put(&mut pic, (w, h), &p, p.top + (56.0 + ROW.2 * slot) * p.k, QUALITY[3], words, 1.0, 0.0);
            let m = mat(&pic, w, h);
            let found = bars(&m, (0, 0), &p);
            Rc::new(lift(&m, (0, 0), &p, &found[0], None).unwrap())
        };
        let mut shown = Shown::default();
        // (each look an eighth of a second after the one before)
        let (t0, mut looks) = (Instant::now(), 0u64);
        let mut when = move || {
            looks += 1;
            t0 + Duration::from_millis(125 * looks)
        };
        let (mut strongest_step, mut furthest_step, mut was): (f32, i32, Vec<(f32, i32)>) = (0.0, 0, vec![]);
        let mut frame = |shown: &mut Shown, strongest_step: &mut f32, furthest_step: &mut i32| {
            shown.step(1.0 / 60.0, 0.125);
            let now: Vec<(f32, i32)> = shown.views().iter().map(|v| (v.strong, v.row.at.1 + v.moved.1)).collect();
            if now.len() == was.len() {
                for (a, b) in now.iter().zip(&was) {
                    *strongest_step = strongest_step.max((a.0 - b.0).abs());
                    *furthest_step = (*furthest_step).max((a.1 - b.1).abs());
                }
            }
            was = now;
        };
        // two rows come; an eighth of a second on they are still there
        for _ in 0..3 {
            shown.found(&[lifted_at(0.0, &WORDS_A), lifted_at(1.0, &WORDS_B)], &p, when());
            (0..8).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        }
        assert_eq!(shown.views().len(), 2);
        assert!(shown.views().iter().all(|v| v.strong > 0.97 && v.moved == (0, 0)), "not there after three looks");
        // the upper one goes and the lower one is found in its place: it moves up, it does not jump
        let before = shown.views()[1].row.at.1;
        shown.found(&[lifted_at(0.0, &WORDS_B)], &p, when());
        frame(&mut shown, &mut strongest_step, &mut furthest_step);
        let v = shown.views();
        assert_eq!(v.len(), 2, "the row that went is gone at once");
        assert!((v[1].row.at.1 + v[1].moved.1 - before).abs() <= 12 && v[1].moved.1 > 30, "it jumped: {:?}", v[1].moved);
        for _ in 0..3 {
            (0..8).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
            shown.found(&[lifted_at(0.0, &WORDS_B)], &p, when());
        }
        (0..8).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        assert_eq!(shown.views().len(), 1);
        assert!(shown.views()[0].moved.1.abs() <= 1 && shown.views()[0].moved.0 == 0, "{:?}", shown.views()[0].moved);
        // one look that does not find it: it is still there, as strong as it was (the look may have missed it)
        shown.found(&[], &p, when());
        (0..8).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        assert!(shown.len() == 1 && shown.views()[0].strong > 0.97, "one missed look and the row blinks");
        shown.found(&[lifted_at(0.0, &WORDS_B)], &p, when());
        (0..8).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        assert!(shown.len() == 1 && shown.views()[0].strong > 0.97);
        // a look that misses it, and then a picture that stands still (no look says anything new): it goes all the same
        shown.found(&[], &p, when());
        shown.still(when());
        (0..40).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        assert!(shown.is_empty(), "a row stays on a picture that stands still");
        // the last goes: two looks in a row do not find it
        shown.found(&[lifted_at(0.0, &WORDS_B)], &p, when());
        (0..30).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        (0..6).for_each(|_| shown.found(&[], &p, when()));
        (0..40).for_each(|_| frame(&mut shown, &mut strongest_step, &mut furthest_step));
        assert!(shown.is_empty());
        assert!(strongest_step < 0.3 && furthest_step <= 16, "a step of {strongest_step} in strength, {furthest_step} pixels");
        // and nothing is drawn again while nothing changes: not between looks, and not at a look that finds the row
        // as it was
        let row = lifted_at(0.0, &WORDS_A);
        shown.found(&[row.clone()], &p, when());
        (0..90).for_each(|_| { shown.step(1.0 / 60.0, 0.125); });
        assert!(!shown.step(1.0 / 60.0, 0.125));
        shown.found(&[row], &p, when());
        assert!(!shown.step(1.0 / 60.0, 0.125), "a row that stands was drawn again");
        assert!(shown.draw(&p).is_some());
    }

    /// By hand: how long the search for bars takes on the narrow part of a 4K picture: over a smooth world, and over
    /// one full of small bright and dark things (where many runs of lines have to be looked at more closely).
    #[test]
    #[ignore]
    fn the_search_for_bars_timed() {
        let p = Place::of(3840, 2160);
        let c = p.column();
        let (w, h) = (c.2 as usize, c.3 as usize);
        let mut seed = 99u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as u8
        };
        for busy in [0u8, 6, 20, 60] {
            let mut pic = world(w, h, 110.0);
            for px in pic.chunks_exact_mut(3) {
                // (blocks of a few pixels, some of them far brighter or darker than the rest)
                if busy > 0 && next() < busy {
                    let v = if next() < 128 { 235.0 } else { 20.0 };
                    px.copy_from_slice(&[v, v * 0.9, v * 0.8]);
                }
            }
            let m = mat(&pic, w, h);
            let t = Instant::now();
            let mut found = 0;
            for _ in 0..200 {
                found += bars(&m, (c.0, c.1), &p).len();
            }
            println!("{w} x {h}, {busy} of 256 pixels odd: {:.3} ms a search ({found} bars in 200)", t.elapsed().as_secs_f64() * 5.0);
        }
    }

    /// By hand, on rows drawn for the purpose (`LOOT_PICS`, `LOOT_SIZE`, `LOOT_AT` as below; `LOOT_TRUTH`: a list of
    /// what was drawn, each with its picture's name `f`, its place `slot` in the list and the thing's picture `icon`,
    /// a file in `LOOT_ICONS`): how well the thing's picture is lifted: what of it is missing, and what of the world is
    /// in it, both as shares of the thing.
    #[test]
    #[ignore]
    fn the_things_pictures_by_hand() {
        let env = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name}"));
        let pair = |name: &str, by: char| env(name).split_once(by).map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap())).unwrap();
        let ((cw, ch), at) = (pair("LOOT_SIZE", 'x'), pair("LOOT_AT", ','));
        let p = Place::of(cw, ch);
        let truth: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(env("LOOT_TRUTH")).unwrap()).unwrap();
        let (mut missing, mut extra, mut none, mut file, mut m) = (vec![], vec![], 0, String::new(), None);
        for t in &truth {
            let (f, slot, icon) = (t["f"].as_str().unwrap(), t["slot"].as_f64().unwrap(), t["icon"].as_str().unwrap());
            if f != file {
                (file, m) = (f.to_string(), read_png(&std::path::Path::new(&env("LOOT_PICS")).join(format!("{f}.png"))));
            }
            let Some(m) = &m else { continue };
            let mid = p.top + (ROW.1 + ROW.2 * slot) * p.k;
            let row = bars(m, at, &p).iter().filter(|b| (b.y - mid).abs() < 4.0).find_map(|b| lift(m, at, &p, b, None));
            let Some(row) = row else {
                none += 1;
                continue;
            };
            // the thing's own cover in the row's box: its picture 120 units along its longer side, around its middle
            let mut d = png::Decoder::new(std::fs::File::open(std::path::Path::new(&env("LOOT_ICONS")).join(icon)).unwrap());
            d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
            let mut r = d.read_info().unwrap();
            let mut buf = vec![0; r.output_buffer_size()];
            let info = r.next_frame(&mut buf).unwrap();
            let (iw, ih, c) = (info.width as usize, info.height as usize, info.color_type.samples());
            let alpha = |x: usize, y: usize| if c == 4 { f32::from(buf[(y * iw + x) * 4 + 3]) } else { 255.0 };
            let per = iw.max(ih) as f64 / (120.0 * p.k); // (its pixels to one of the game's picture)
            let (mut all, mut off, mut more) = (0.0, 0.0, 0.0);
            for (i, px) in row.picture.iter().enumerate() {
                let (x, y) = ((row.at.0 as usize + row.pic.x + i % row.pic.w) as f64, (row.at.1 as usize + row.pic.y + i / row.pic.w) as f64);
                let (ix, iy) = ((x - p.left - PICTURE.0 * p.k) * per + iw as f64 / 2.0, (y - mid) * per + ih as f64 / 2.0);
                let (mut sum, mut n) = (0.0, 0.0);
                for sy in 0..4 {
                    for sx in 0..4 {
                        let (ax, ay) = (ix + (f64::from(sx) + 0.5) * per / 4.0, iy + (f64::from(sy) + 0.5) * per / 4.0);
                        n += 1.0;
                        if ax >= 0.0 && ay >= 0.0 && (ax as usize) < iw && (ay as usize) < ih {
                            sum += alpha(ax as usize, ay as usize);
                        }
                    }
                }
                let (own, got) = (sum / n / 255.0, f32::from(px[3]) / 255.0);
                all += own;
                off += (own - got).max(0.0);
                more += (got - own).max(0.0);
            }
            if all > 20.0 {
                missing.push(off / all);
                extra.push(more / all);
            }
        }
        for v in [&mut missing, &mut extra] {
            v.sort_by(f32::total_cmp);
        }
        let at = |v: &[f32], q: f64| v[((v.len() - 1) as f64 * q) as usize] * 100.0;
        println!(
            "{} things, {none} rows not lifted; missing of the thing: {:.0}% in the middle, {:.0}% at nine in ten, {:.0}% at most; the world's in it: {:.0}%, {:.0}%, {:.0}%; more than a tenth missing in {}, more than a tenth the world's in {}",
            missing.len(), at(&missing, 0.5), at(&missing, 0.9), at(&missing, 1.0), at(&extra, 0.5), at(&extra, 0.9), at(&extra, 1.0),
            missing.iter().filter(|v| **v > 0.1).count(), extra.iter().filter(|v| **v > 0.1).count()
        );
    }

    /// By hand, on rows drawn for the purpose (as `the_things_pictures_by_hand`; each with its `text`): how alike the
    /// words of two rows are that say the same, and that say something else.
    #[test]
    #[ignore]
    fn how_alike_words_are_by_hand() {
        let env = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name}"));
        let pair = |name: &str, by: char| env(name).split_once(by).map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap())).unwrap();
        let ((cw, ch), at) = (pair("LOOT_SIZE", 'x'), pair("LOOT_AT", ','));
        let p = Place::of(cw, ch);
        let truth: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(env("LOOT_TRUTH")).unwrap()).unwrap();
        let (mut signs, mut file, mut m): (Vec<(String, Vec<u8>)>, String, Option<Mat>) = (vec![], String::new(), None);
        for t in truth.iter().take(450) {
            let (f, slot, text) = (t["f"].as_str().unwrap(), t["slot"].as_f64().unwrap(), t["text"].as_str().unwrap());
            if f != file {
                (file, m) = (f.to_string(), read_png(&std::path::Path::new(&env("LOOT_PICS")).join(format!("{f}.png"))));
            }
            let Some(m) = &m else { continue };
            let mid = p.top + (ROW.1 + ROW.2 * slot) * p.k;
            if let Some(r) = bars(m, at, &p).iter().filter(|b| (b.y - mid).abs() < 4.0).find_map(|b| lift(m, at, &p, b, None)) {
                signs.push((text.to_string(), r.sign));
            }
        }
        let (mut same, mut other): (Vec<f32>, Vec<(f32, String)>) = (vec![], vec![]);
        for (i, a) in signs.iter().enumerate() {
            for b in &signs[..i] {
                let v = alike(&a.1, &b.1);
                if a.0 == b.0 { same.push(v) } else { other.push((v, format!("{} / {}", a.0, b.0))) }
            }
        }
        same.sort_by(f32::total_cmp);
        other.sort_by(|a, b| b.0.total_cmp(&a.0));
        other.dedup_by(|a, b| a.1 == b.1);
        println!(
            "{} rows; the same words: least alike {:.3}, one in a hundred under {:.3}; other words: most alike {}",
            signs.len(), same.first().unwrap_or(&0.0), same.get(same.len() / 100).unwrap_or(&0.0), other.iter().take(6).map(|o| format!("{:.3} ({})", o.0, o.1)).collect::<Vec<_>>().join(", ")
        );
    }

    /// By hand: pictures of the game with rows in them (`LOOT_PICS`: PNGs of the picture's left part from `LOOT_TOP`
    /// of its height down, at `LOOT_SCALE` of a 1080p picture's size; or, for any size of the game's picture, `LOOT_SIZE`
    /// as `3440x1440` with `LOOT_AT` as `440,504`, the PNGs' corner on it; never commit them): when rows come and go, how
    /// long a look takes, and into `LOOT_OUT` a sheet of each change: the picture, and the rows made again over grounds
    /// of their own.
    #[test]
    #[ignore]
    fn rows_in_pictures() {
        let dir = std::env::var("LOOT_PICS").expect("LOOT_PICS");
        let top: f64 = std::env::var("LOOT_TOP").ok().and_then(|t| t.parse().ok()).unwrap_or(0.35);
        let scale: f64 = std::env::var("LOOT_SCALE").ok().and_then(|t| t.parse().ok()).unwrap_or(1.0);
        let out = std::env::var("LOOT_OUT").ok();
        let pair = |name: &str, by: char| std::env::var(name).ok().and_then(|t| t.split_once(by).and_then(|(a, b)| Some((a.trim().parse::<i32>().ok()?, b.trim().parse::<i32>().ok()?))));
        let (cw, ch) = pair("LOOT_SIZE", 'x').unwrap_or(((1920.0 * scale) as i32, (1080.0 * scale) as i32));
        let mut p = Place::of(cw, ch);
        let (x_off, y_off) = pair("LOOT_AT", ',').unwrap_or((0, (top * f64::from(ch)).round() as i32));
        // (`LOOT_PLACES`: each picture at the place where the plug-in finds the list, of all it may be at)
        let places = if std::env::var("LOOT_PLACES").is_ok() { Place::all(cw, ch) } else { vec![] };
        let mut at_place = vec![0; places.len()];
        // (`LOOT_LIST`: a line for each picture into this file: its rows in the game's units, to compare sizes with)
        let mut list = std::env::var("LOOT_LIST").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
        let mut inks = std::env::var("LOOT_INK").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "png")).collect();
        files.sort();
        let (mut was, mut rows, mut spent, mut looks, mut with, mut saved) = (vec![], Rows::default(), Duration::ZERO, 0u32, 0u32, 0);
        let (mut on_screen, mut drawing, mut drawings) = (Shown::default(), Duration::ZERO, 0u32);
        // (how alike a row's words are from one look to the next, where it stands still; and two rows' to each other)
        let (mut before, mut same, mut other): (Vec<Lifted>, Vec<f32>, Vec<f32>) = (vec![], vec![], vec![]);
        let t0 = Instant::now();
        // (`LOOT_EACH`: every picture by itself, nothing remembered from the one before: for pictures that are not a
        // recording)
        let each = std::env::var("LOOT_EACH").is_ok();
        // (`LOOT_STRIPS`: where a picture shows a row's strip without a bar, `strips`)
        let bare = std::env::var("LOOT_STRIPS").is_ok();
        for (n, f) in files.iter().enumerate() {
            let Some(m) = read_png(f) else { continue };
            if each {
                (rows, on_screen) = (Rows::default(), Shown::default());
            }
            let allowed: Vec<usize> = (0..places.len()).filter(|i| *i == 0 || places[*i].framed(&m, (x_off, y_off), (cw, ch))).collect();
            if let Some((i, _)) = spot(&m, (x_off, y_off), &allowed.iter().map(|i| places[*i]).collect::<Vec<_>>()) {
                p = places[allowed[i]];
                at_place[allowed[i]] += 1;
            }
            let found = bars(&m, (x_off, y_off), &p);
            if bare && found.is_empty() {
                let strips = strips(&m, (x_off, y_off), &p);
                if !strips.is_empty() {
                    println!("a strip with no bar in {}: {strips:?}", f.file_stem().unwrap().to_string_lossy());
                }
            }
            let lifted: Vec<Lifted> = found.iter().filter_map(|b| lift(&m, (x_off, y_off), &p, b, rows.before(b, &p))).collect();
            // (`LOOT_INK`: the words of every row as they were lifted, into this file, to be compared with what was drawn:
            // the picture's number, the words' corner on the game's picture, their size, how much of each pixel they cover)
            if let Some(file) = &mut inks {
                use std::io::Write;
                for r in &lifted {
                    for v in [n as i32, r.at.0 + r.words.x as i32, r.at.1 + r.words.y as i32, r.words.w as i32, r.words.h as i32] {
                        file.write_all(&v.to_le_bytes()).unwrap();
                    }
                    file.write_all(&r.ink).unwrap();
                }
            }
            if let Some(list) = &mut list {
                use std::io::Write;
                // (what one look alone finds: where each row is from the list's corner, its quality, how strong, how
                // wide, how tall, and how much of it is words)
                let said: Vec<String> = lifted
                    .iter()
                    .map(|r| format!("{:.1} {:.1} {} {:.2} {:.0} {:.1} {} {}", (r.mid - p.top) / p.k, (r.left - p.left) / p.k, r.quality, r.strong, r.wide, r.half, r.ink.iter().filter(|a| **a > 128).count() as f64 / (p.k * p.k), r.picture.iter().filter(|c| c[3] > 128).count() as f64 / (p.k * p.k)))
                    .collect();
                writeln!(list, "{}\t{}\t{}", f.file_stem().unwrap().to_string_lossy(), found.len(), said.join("\t")).unwrap();
            }
            for r in &lifted {
                if r.strong == 1.0 {
                    same.extend(before.iter().filter(|b| (b.mid - r.mid).abs() < 1.2 && (b.left - r.left).abs() < 2.0 && b.strong == 1.0).map(|b| alike(&b.sign, &r.sign)));
                    other.extend(lifted.iter().filter(|o| o.at != r.at).map(|o| alike(&o.sign, &r.sign)));
                }
            }
            before = lifted;
            // the look as the plug-in does it: the bars, then the rows (lifted, or only checked), timed
            let t = Instant::now();
            let found = bars(&m, (x_off, y_off), &p);
            let shown = rows.look(&m, (x_off, y_off), &p, &found, t0 + Duration::from_millis(50 * n as u64), true);
            spent += t.elapsed();
            // and what is drawn for it: only where a look changed something
            let t = Instant::now();
            on_screen.found(&shown, &p, t0 + Duration::from_millis(50 * n as u64));
            if on_screen.step(0.05, 0.05) {
                drawings += u32::from(on_screen.draw(&p).is_some());
            }
            drawing += t.elapsed();
            let d = draw(&shown.iter().map(|row| View { row, strong: row.strong, moved: (0, 0) }).collect::<Vec<_>>(), &p);
            looks += 1;
            with += u32::from(!shown.is_empty());
            let now: Vec<(i32, i32, usize, u8)> = shown.iter().map(|r| (r.mid.round() as i32, (r.left - p.left).round() as i32, r.quality, (r.strong * 10.0) as u8)).collect();
            if now != was {
                println!("{}: {now:?}", f.file_stem().unwrap().to_string_lossy());
                if let (Some(out), Some(d)) = (&out, &d) {
                    // the picture's own rows; the rows made again over the game's picture further down, where no row
                    // is; and over a light ground and a dark one
                    let (w, h) = (d.size.0, d.size.1);
                    let mut sheet = vec![255u8; w * (h * 4 + 12) * 4];
                    let lower = h + (60.0 * p.k) as usize;
                    for y in 0..h {
                        for x in 0..w {
                            let (sx, sy) = ((d.at.0 - x_off).max(0) as usize + x, (d.at.1 - y_off) as usize + y);
                            let s = &d.rgba[(y * w + x) * 4..][..4];
                            if sx < m.w && sy < m.h {
                                let c = rgb(&m, sx as i32, sy as i32);
                                sheet[(y * w + x) * 4..][..3].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8]);
                            }
                            if sx < m.w && sy + lower < m.h {
                                let c = rgb(&m, sx as i32, (sy + lower) as i32);
                                let to = &mut sheet[((h + 4 + y) * w + x) * 4..][..3];
                                (0..3).for_each(|i| to[i] = (f32::from(s[i]) + c[i] * (255.0 - f32::from(s[3])) / 255.0).min(255.0) as u8);
                            }
                            for (k, ground) in [(2, 215u16), (3, 28)] {
                                let stripe = if (y / 8) % 2 == 0 { ground } else { ground * 4 / 5 };
                                let to = &mut sheet[(((h + 4) * k + y) * w + x) * 4..][..3];
                                (0..3).for_each(|i| to[i] = (u16::from(s[i]) + stripe * (255 - u16::from(s[3])) / 255).min(255) as u8);
                            }
                        }
                    }
                    write_png(&std::path::Path::new(out).join(format!("rows{saved:03}.png")), w, h * 4 + 12, &sheet);
                    saved += 1;
                }
                was = now;
            }
        }
        println!("{looks} pictures, {with} with rows, {:.2} ms a look", spent.as_secs_f64() * 1000.0 / f64::from(looks.max(1)));
        if !places.is_empty() {
            println!("bars at each of the {} places: {at_place:?}", places.len());
        }
        println!(
            "in all {:.0} ms of looking ({} rows lifted, {} only checked) and {:.0} ms of making and drawing ({drawings} drawings)",
            spent.as_secs_f64() * 1000.0, rows.lifted, rows.checked, drawing.as_secs_f64() * 1000.0
        );
        same.sort_by(f32::total_cmp);
        other.sort_by(f32::total_cmp);
        println!(
            "a row's words from one look to the next ({} pairs): least alike {:.3}, one in ten under {:.3}; two rows' words ({} pairs): most alike {:.3}, in the middle {:.3}",
            same.len(), same.first().copied().unwrap_or(1.0), same.get(same.len() / 10).copied().unwrap_or(1.0), other.len(), other.last().copied().unwrap_or(0.0), other.get(other.len() / 2).copied().unwrap_or(0.0)
        );
    }
}
