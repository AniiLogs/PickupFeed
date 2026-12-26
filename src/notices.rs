//! The game's other messages of the corner that the rows (rows.rs) and the catches (cards.rs) come up in: a friend came
//! online, an invitation, something to use and so on. Found in a picture of the game, and shown again as they are.
//!
//! None of their words is read, and nothing of what they say goes anywhere but on the screen (they name other players).
//! What a message is, is known only from its plate, and from the signs that every message of its kind has. Each kind has a
//! plate of its own size at its own place, see-through, with round ends (the game's own interface files, build 4238634 of
//! 24 Dec 2026; the numbers in `FORMS`, in the units of rows.rs from the same corner). So a message is there when, all the
//! way round that outline, the picture inside is the known mix of the plate's colour and of what is right outside, and
//! stands out from it, on every side of it. One that waits for the player has its cross and tick, or its button, as well.
//!
//! What is shown again: the plate drawn anew, as see-through as the game's; on it what is brighter (on a light plate:
//! darker) than any world showing through it could be, in the colour it has, which is the words and the signs; and the
//! pictures, by their known outlines, as they are. A plate that hides nearly all of the world is taken as it is, whole.
//!
//! None of these was seen in the game itself yet: all of it is measured on the game's own pictures of the plates and
//! checked on drawings made from its files.

use crate::canvas::{Bounds, Canvas, Goes, Leaving, Pixels, Sized, another, holds, roomed};
use crate::cards::{self, outside_box, outside_head};
use crate::hints::{self, Hints};
use crate::rows::{self, Drawing, Mat, Place, Rect, byte, far, moved, rgb, spread};
use crate::stage::{Face, Told};
use std::array::from_fn;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Friend,
    /// To a team, to somebody's world, to a battle: with a cross and a tick.
    Invite,
    /// Something new in the bag, with a button to use it at once.
    Use,
    /// Something found out about an Aniimo.
    Research,
    /// One of the player's Aniimo may evolve now.
    Evolve,
    /// Another Aniimo does better here than the one that is out: to fly, to climb, to swim.
    Swap,
    /// From a friend.
    Gift,
    /// A thing for the player's home that it did not have yet.
    Home,
    /// The picture that the player just took.
    Shot,
}

impl Kind {
    /// What it is, for the log and the page. (Never who or what it speaks of.)
    pub fn told(self) -> &'static str {
        match self {
            Kind::Friend => "a friend came online",
            Kind::Invite => "an invitation",
            Kind::Use => "something to use",
            Kind::Research => "research progress",
            Kind::Evolve => "an Aniimo that can evolve",
            Kind::Swap => "an Aniimo that suits better",
            Kind::Gift => "a gift",
            Kind::Home => "a new entry of the home collection",
            Kind::Shot => "a screenshot",
        }
    }
}

/// Something on a plate, or sticking out of it, that hides the world: taken as it is in the picture.
#[derive(Clone, Copy)]
enum Solid {
    /// Its middle and how far round it.
    Disc(f64, f64, f64),
    /// A box and how round its corners are.
    Box((f64, f64, f64, f64), f64),
    /// The six-sided frame of an Aniimo's picture: its middle, and how large it is against a catch's.
    Head(f64, f64, f64),
    /// A label that is as long as its words make it, to the left: the longest there may be, how round its ends are, its colour.
    Label((f64, f64, f64, f64), f64, [f32; 3]),
}

impl Solid {
    fn outside(&self, u: f64, v: f64) -> f64 {
        match *self {
            Solid::Disc(cu, cv, r) => ((u - cu) * (u - cu) + (v - cv) * (v - cv)).sqrt() - r,
            Solid::Box(all, round) | Solid::Label(all, round, _) => outside_box(u, v, all, round),
            Solid::Head(cu, cv, by) => outside_head((u - cu) / by, (v - cv) / by) * by,
        }
    }

    fn bounds(&self) -> (f64, f64, f64, f64) {
        match *self {
            Solid::Disc(u, v, r) => (u - r, v - r, u + r, v + r),
            Solid::Box(all, _) | Solid::Label(all, ..) => all,
            Solid::Head(u, v, by) => (u - 112.0 * by, v - 126.1 * by, u + 112.0 * by, v + 118.1 * by),
        }
    }

    /// The same as it is in this picture: a label only as long as it is there. (It is followed from its right end along a line
    /// over its words and one under them; a letter may reach into those.)
    fn as_seen(&self, m: &Mat, here: (f64, f64), k: f64) -> Solid {
        const FROM_EDGE: f64 = 7.0;
        const LETTER: f64 = 24.0;
        let Solid::Label((u0, v0, u1, v1), round, colour) = *self else { return *self };
        let ends = [v0 + FROM_EDGE, v1 - FROM_EDGE].map(|v| {
            let (mut u, mut last) = (u1 - round, u1 - round);
            while u > u0 && last - u < LETTER {
                u -= 0.5 / k;
                if pixel(m, here, k, (u, v)).is_some_and(|c| (0..3).all(|i| (c[i] - colour[i]).abs() <= 40.0)) {
                    last = u;
                }
            }
            last
        });
        // (at those lines its round end has begun already)
        let round_off = round - (round * round - (round - FROM_EDGE) * (round - FROM_EDGE)).sqrt();
        Solid::Box(((ends[0].min(ends[1]) - round_off).max(u0), v0, u1, v1), round)
    }
}

/// What a plate is at a place of it: its colour, already times how much of the world it covers there, and that share.
type Paint = ([f32; 3], f32);

/// A kind of message as the game lays it out. All in units from its own corner, but for `at`.
struct Form {
    kind: Kind,
    /// Its corner from the corner of the rows' list, at each place that it may have, from the top down.
    at: &'static [(f64, f64)],
    /// Its plate: the box, and how round its corners are.
    plate: (f64, f64, f64, f64),
    round: f64,
    /// What the plate is at a place of it: in which of its `looks`, where, and with what share of its time left. Into so many
    /// `steps` that time is parted to find it (1: nothing in the plate runs). And at which heights the plate has to be asked:
    /// it goes over evenly from one to the next.
    paint: fn(usize, f64, f64, f64) -> Paint,
    looks: usize,
    steps: usize,
    rows: &'static [f64],
    /// How far inside its edge the picture is looked at: two places.
    inside: [f64; 2],
    /// The line round it: its colour and cover (it is `LINE` wide, inside the box). None: it is taken as it is.
    line: Option<([f32; 3], f32)>,
    /// The most light there may be on it near its edge (it wanders along there).
    light: [f32; 3],
    solid: &'static [Solid],
    /// Something solid that only some of them have, and the sign on it.
    more: Option<(Solid, Mark)>,
    /// Lines and boxes on it that hardly show: where, how round their corners are, colour, cover.
    thin: &'static [((f64, f64, f64, f64), f64, [f32; 3], f32)],
    /// Boxes in which something may lie over the plate's outline.
    over: &'static [(f64, f64, f64, f64)],
    /// The box its row of key hints stands in, and how strongly the words in it show (1: wholly).
    hints: Option<(f64, f64, f64, f64)>,
    said: f32,
    /// The signs that every one of them has: with these it is known also before a world as dark (or as light) as the plate,
    /// where its outline says nothing. So many of them have to be seen at least.
    marks: &'static [Mark],
    least: usize,
    /// Whether the world may look like those signs, too: then the outline has to stand out as well, or the words be there.
    weak: bool,
    /// Whether its outline hides the world wholly: then next to nothing of it may look any other than it does.
    sure: bool,
    /// A box in which words begin: white ones, or dark ones on a light plate; and what other colours they may have.
    words: Option<(f64, f64, f64, f64)>,
    tints: &'static [[f32; 3]],
    /// Whether something on it runs: then it is made again every so often, and is still the same message.
    runs: bool,
    /// Where its number is, if nothing else on it ever changes: then it is made again when that does.
    number: Option<(f64, f64, f64, f64)>,
    /// Where a bar that is the plate's own ground ends while all of the time is left, and how far it has gone to the left when
    /// none is.
    ends: (f64, f64),
    /// Longer than any of them stands: what does is none. (None: it waits for the player.)
    lasts: Option<Duration>,
}

/// Most kinds' forms, but for what is their own.
const FORM: Form = Form {
    kind: Kind::Friend,
    at: &[(0.0, 0.0)],
    plate: (0.0, 0.0, 0.0, 0.0),
    round: 0.0,
    paint: dark,
    looks: 1,
    steps: 1,
    rows: &[88.0],
    inside: [8.0, 12.0],
    line: None,
    light: [0.0; 3],
    solid: &[],
    more: None,
    thin: &[],
    over: &[],
    hints: None,
    said: 1.0,
    marks: &[],
    least: 1,
    weak: false,
    sure: false,
    words: None,
    tints: &[],
    runs: false,
    number: None,
    ends: (0.0, 0.0),
    lasts: Some(Duration::from_secs(30)),
};

/// A sign on a plate: its colour, places well inside it, places in small holes in it, and places of the plate right beside
/// it; and by how much the picture beside it has to differ from its colour, in one of the three colours at least.
struct Mark {
    colour: [f32; 3],
    inside: &'static [(f64, f64)],
    holes: &'static [(f64, f64)],
    beside: &'static [(f64, f64)],
    apart: f32,
    /// How far each colour may be off inside it, and at how many of those places something may lie over it.
    like: f32,
    hidden: usize,
}

const MARK: Mark = Mark { colour: WHITE, inside: &[], holes: &[], beside: &[], apart: 56.0, like: 50.0, hidden: 1 };

const LINE: f64 = 4.0;
/// The plain dark plate: its colour, and how much of the world it covers.
const DARK: [f32; 3] = [42.0, 43.0, 63.0];
const DARK_COVERS: f32 = 0.60;
const WHITE: [f32; 3] = [255.0; 3];
/// The tick of an invitation.
const TICK: [f32; 3] = [185.0, 253.0, 255.0];

/// What a table says at a place: between the entries on both sides of it, and past its ends the last one.
fn along<const N: usize>(table: &[(f64, [f32; N])], at: f64) -> [f32; N] {
    let i = table.partition_point(|t| t.0 <= at).clamp(1, table.len() - 1);
    let ((a, x), (b, y)) = (table[i - 1], table[i]);
    let s = ((at - a) / (b - a)).clamp(0.0, 1.0) as f32;
    from_fn(|n| x[n] + (y[n] - x[n]) * s)
}

/// The colours of a plate, told in rows from the top down, each from left to right.
type Rows = [(f64, &'static [(f64, [f32; 3])])];

fn between(rows: &Rows, u: f64, v: f64) -> [f32; 3] {
    let i = rows.partition_point(|r| r.0 <= v).clamp(1, rows.len() - 1);
    let ((a, over), (b, under)) = (rows[i - 1], rows[i]);
    let s = ((v - a) / (b - a)).clamp(0.0, 1.0) as f32;
    let (x, y) = (along(over, u), along(under, u));
    from_fn(|n| x[n] + (y[n] - x[n]) * s)
}

/// Something see-through on the dark plate: its colour, already times its cover, and that cover.
fn on_dark(colour: [f32; 3], cover: f32) -> Paint {
    (from_fn(|n| DARK[n] * DARK_COVERS * (1.0 - cover) + colour[n]), 1.0 - (1.0 - DARK_COVERS) * (1.0 - cover))
}

fn dark(_: usize, _: f64, _: f64, _: f64) -> Paint {
    on_dark([0.0; 3], 0.0)
}

/// Where the blue on a small invitation ends while all of its time is left, and how far to the left it has moved when none
/// is.
const FULL: f64 = 959.0;
const RUNS: f64 = 952.2;

/// A small invitation: the dark plate, and on it a blue that shows how much time is left: one picture as wide as the plate,
/// stronger towards its end and with a light there, which moves out to the left.
fn running(_: usize, u: f64, _: f64, left: f64) -> Paint {
    // (how much it covers, its colour, and the light on it)
    const BLUE: [(f64, [f32; 7]); 22] = [
        (10.0, [0.0, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (60.0, [0.02, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (110.0, [0.039, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (160.0, [0.067, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (210.0, [0.101, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (260.0, [0.141, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (310.0, [0.187, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (360.0, [0.235, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (410.0, [0.282, 87.0, 148.0, 239.0, 0.0, 0.0, 0.0]),
        (460.0, [0.322, 87.0, 148.0, 239.0, 2.0, 2.0, 2.0]),
        (510.0, [0.349, 87.0, 148.0, 239.0, 3.0, 4.0, 4.0]),
        (560.0, [0.353, 87.0, 150.0, 241.0, 4.0, 5.0, 6.0]),
        (610.0, [0.365, 89.0, 153.0, 243.0, 5.0, 6.0, 7.0]),
        (660.0, [0.38, 90.0, 159.0, 247.0, 6.0, 8.0, 9.0]),
        (710.0, [0.404, 92.0, 165.0, 250.0, 7.0, 10.0, 11.0]),
        (760.0, [0.431, 94.0, 171.0, 255.0, 9.0, 13.0, 14.0]),
        (810.0, [0.459, 96.0, 178.0, 255.0, 12.0, 17.0, 18.0]),
        (860.0, [0.49, 98.0, 184.0, 255.0, 16.0, 22.0, 24.0]),
        (910.0, [0.518, 100.0, 190.0, 254.0, 23.0, 31.0, 34.0]),
        (930.0, [0.531, 100.0, 193.0, 255.0, 28.0, 38.0, 41.0]),
        (950.0, [0.545, 100.0, 197.0, 255.0, 40.0, 55.0, 59.0]),
        (FULL, [0.55, 101.0, 198.0, 255.0, 46.0, 63.0, 68.0]),
    ];
    let at = u + RUNS * (1.0 - left);
    if at >= FULL {
        return on_dark([0.0; 3], 0.0);
    }
    let q = along(&BLUE, at);
    on_dark(from_fn(|n| q[1 + n] * q[0] + q[4 + n]), q[0])
}

/// A large invitation, blue or violet: dark at the top and bright at the foot, the more so to the right. (Told near its
/// edge; inside it there is a sign of what it is to.)
fn large(look: usize, u: f64, v: f64, _: f64) -> Paint {
    const BLUE: &Rows = &[
        (10.0, &[(60.0, [48.0, 56.0, 74.0]), (380.0, [49.0, 57.0, 77.0]), (580.0, [49.0, 59.0, 80.0]), (700.0, [50.0, 60.0, 82.0]), (900.0, [51.0, 63.0, 89.0]), (1020.0, [53.0, 65.0, 95.0]), (1140.0, [54.0, 69.0, 102.0])]),
        (74.0, &[(10.0, [48.0, 57.0, 75.0]), (1190.0, [64.0, 86.0, 140.0])]),
        (148.0, &[(10.0, [51.0, 62.0, 86.0]), (1190.0, [72.0, 103.0, 178.0])]),
        (222.0, &[(10.0, [57.0, 74.0, 114.0]), (1190.0, [79.0, 127.0, 213.0])]),
        (
            286.0,
            &[
                (60.0, [66.0, 91.0, 150.0]),
                (140.0, [68.0, 94.0, 159.0]),
                (220.0, [70.0, 99.0, 170.0]),
                (300.0, [72.0, 106.0, 182.0]),
                (380.0, [76.0, 114.0, 196.0]),
                (460.0, [78.0, 125.0, 211.0]),
                (540.0, [80.0, 137.0, 223.0]),
                (620.0, [82.0, 148.0, 231.0]),
                (700.0, [82.0, 158.0, 238.0]),
                (860.0, [82.0, 168.0, 244.0]),
            ],
        ),
    ];
    const VIOLET: &Rows = &[
        (10.0, &[(60.0, [48.0, 56.0, 74.0]), (380.0, [49.0, 57.0, 77.0]), (580.0, [50.0, 58.0, 79.0]), (700.0, [51.0, 59.0, 82.0]), (900.0, [52.0, 60.0, 86.0]), (1020.0, [55.0, 62.0, 93.0]), (1140.0, [58.0, 65.0, 101.0])]),
        (74.0, &[(10.0, [48.0, 57.0, 75.0]), (1190.0, [70.0, 76.0, 134.0])]),
        (148.0, &[(10.0, [52.0, 60.0, 85.0]), (1190.0, [83.0, 88.0, 169.0])]),
        (222.0, &[(10.0, [62.0, 68.0, 110.0]), (1190.0, [104.0, 104.0, 204.0])]),
        (
            286.0,
            &[
                (60.0, [73.0, 79.0, 143.0]),
                (140.0, [76.0, 82.0, 153.0]),
                (220.0, [80.0, 85.0, 162.0]),
                (300.0, [85.0, 89.0, 173.0]),
                (380.0, [93.0, 95.0, 186.0]),
                (460.0, [103.0, 103.0, 201.0]),
                (540.0, [115.0, 110.0, 211.0]),
                (620.0, [126.0, 117.0, 219.0]),
                (700.0, [137.0, 124.0, 226.0]),
                (780.0, [148.0, 130.0, 234.0]),
            ],
        ),
    ];
    (between(if look == 1 { VIOLET } else { BLUE }, u, v).map(|c| c * 0.80), 0.80)
}

/// The invitation to a battle: a large violet one, a little larger still.
fn battle(_: usize, u: f64, v: f64, left: f64) -> Paint {
    large(1, u - 3.0, v - 3.5, left)
}

/// Something to use: the dark plate, with the colour of how rare it is from the left (white, green, blue, violet, gold), or
/// all in the colours of the rainbow.
fn rare(look: usize, u: f64, v: f64, _: f64) -> Paint {
    // (how strong the colour is, and how much it covers)
    const FROM_LEFT: [(f64, [f32; 2]); 14] = [
        (-10.0, [118.0, 0.6975]),
        (28.0, [103.0, 0.6325]),
        (70.0, [86.4, 0.5525]),
        (100.0, [74.0, 0.4925]),
        (130.0, [64.0, 0.4375]),
        (160.0, [53.3, 0.3775]),
        (200.0, [40.0, 0.30]),
        (240.0, [31.0, 0.2375]),
        (280.0, [23.8, 0.1825]),
        (320.0, [17.0, 0.1325]),
        (360.0, [11.0, 0.0875]),
        (400.0, [5.7, 0.0475]),
        (440.0, [1.4, 0.0125]),
        (480.0, [0.0, 0.0]),
    ];
    const OF: [[f32; 3]; 5] = [[1.0, 1.0, 1.0], [0.665, 1.357, 0.70], [0.50, 1.02, 1.505], [1.144, 0.68, 1.507], [1.5, 1.208, 0.358]];
    const RAINBOW: &Rows = &[
        (
            10.0,
            &[
                (70.0, [139.0, 138.0, 235.0]),
                (100.0, [143.0, 132.0, 232.0]),
                (130.0, [142.0, 117.0, 224.0]),
                (160.0, [141.0, 102.0, 220.0]),
                (200.0, [133.0, 86.0, 212.0]),
                (240.0, [117.0, 83.0, 203.0]),
                (280.0, [101.0, 82.0, 194.0]),
                (320.0, [94.0, 78.0, 185.0]),
                (360.0, [89.0, 73.0, 176.0]),
                (400.0, [84.0, 69.0, 168.0]),
                (440.0, [79.0, 66.0, 160.0]),
                (480.0, [73.0, 63.0, 151.0]),
                (560.0, [60.0, 59.0, 130.0]),
                (640.0, [51.0, 55.0, 108.0]),
                (720.0, [46.0, 48.0, 86.0]),
                (800.0, [42.0, 43.0, 67.0]),
            ],
        ),
        (
            88.0,
            &[
                (70.0, [227.0, 124.0, 234.0]),
                (160.0, [201.0, 104.0, 221.0]),
                (200.0, [170.0, 95.0, 213.0]),
                (240.0, [142.0, 84.0, 207.0]),
                (280.0, [118.0, 76.0, 198.0]),
                (320.0, [101.0, 72.0, 190.0]),
                (360.0, [88.0, 71.0, 179.0]),
                (400.0, [78.0, 70.0, 169.0]),
                (440.0, [72.0, 70.0, 160.0]),
                (480.0, [66.0, 68.0, 151.0]),
                (560.0, [56.0, 64.0, 130.0]),
                (640.0, [50.0, 57.0, 108.0]),
                (720.0, [46.0, 50.0, 85.0]),
                (800.0, [43.0, 44.0, 67.0]),
            ],
        ),
        (
            166.0,
            &[
                (70.0, [184.0, 137.0, 234.0]),
                (100.0, [173.0, 139.0, 232.0]),
                (130.0, [149.0, 135.0, 227.0]),
                (160.0, [127.0, 127.0, 222.0]),
                (200.0, [105.0, 122.0, 211.0]),
                (240.0, [89.0, 115.0, 201.0]),
                (280.0, [80.0, 110.0, 188.0]),
                (320.0, [73.0, 106.0, 179.0]),
                (360.0, [69.0, 100.0, 169.0]),
                (400.0, [65.0, 96.0, 160.0]),
                (440.0, [63.0, 91.0, 151.0]),
                (480.0, [60.0, 86.0, 142.0]),
                (560.0, [55.0, 76.0, 123.0]),
                (640.0, [51.0, 65.0, 103.0]),
                (720.0, [46.0, 54.0, 83.0]),
                (800.0, [43.0, 45.0, 67.0]),
            ],
        ),
    ];
    const COVERS: [(f64, [f32; 1]); 17] = [
        (70.0, [0.947]),
        (100.0, [0.938]),
        (130.0, [0.928]),
        (160.0, [0.918]),
        (200.0, [0.90]),
        (240.0, [0.878]),
        (280.0, [0.855]),
        (320.0, [0.832]),
        (360.0, [0.809]),
        (400.0, [0.787]),
        (440.0, [0.766]),
        (480.0, [0.745]),
        (560.0, [0.704]),
        (640.0, [0.665]),
        (720.0, [0.631]),
        (800.0, [0.606]),
        (830.0, [0.60]),
    ];
    if look == OF.len() {
        let [covers] = along(&COVERS, u);
        return (between(RAINBOW, u, v).map(|c| c * covers), covers);
    }
    let [strong, cover] = along(&FROM_LEFT, u);
    on_dark(OF[look].map(|c| c * strong), cover)
}

/// A light plate that hides nearly all of the world: taken as it is.
fn pale(_: usize, _: f64, _: f64, _: f64) -> Paint {
    ([204.0; 3], 0.80)
}

/// A gift: the dark plate, and on it a yellow that shows how much time is left: always the same, cut off straight.
fn given(_: usize, u: f64, _: f64, left: f64) -> Paint {
    const COLOUR: [f32; 3] = [255.0, 222.0, 67.0];
    // (how much it covers, and the light on it)
    const YELLOW: [(f64, [f32; 4]); 23] = [
        (10.0, [0.015, 0.0, 0.0, 0.0]),
        (60.0, [0.031, 0.0, 0.0, 0.0]),
        (110.0, [0.053, 1.0, 1.0, 0.0]),
        (160.0, [0.082, 1.0, 1.0, 1.0]),
        (210.0, [0.118, 1.0, 1.0, 1.0]),
        (260.0, [0.157, 2.0, 2.0, 1.0]),
        (310.0, [0.202, 2.0, 2.0, 1.0]),
        (360.0, [0.247, 3.0, 3.0, 1.0]),
        (410.0, [0.29, 4.0, 4.0, 1.0]),
        (460.0, [0.327, 6.0, 5.0, 2.0]),
        (510.0, [0.349, 8.0, 7.0, 2.0]),
        (560.0, [0.353, 10.0, 9.0, 3.0]),
        (610.0, [0.365, 13.0, 11.0, 3.0]),
        (660.0, [0.38, 16.0, 14.0, 4.0]),
        (710.0, [0.404, 20.0, 17.0, 5.0]),
        (760.0, [0.424, 25.0, 22.0, 7.0]),
        (810.0, [0.454, 33.0, 29.0, 9.0]),
        (860.0, [0.479, 43.0, 38.0, 11.0]),
        (910.0, [0.51, 64.0, 56.0, 17.0]),
        (930.0, [0.518, 92.0, 80.0, 24.0]),
        (945.0, [0.529, 18.0, 16.0, 4.0]),
        (950.0, [0.533, 0.0, 0.0, 0.0]),
        (955.0, [0.537, 0.0, 0.0, 0.0]),
    ];
    if u >= 960.0 * left {
        return on_dark([0.0; 3], 0.0);
    }
    let q = along(&YELLOW, u);
    on_dark(from_fn(|n| COLOUR[n] * q[0] + q[1 + n]), q[0])
}

/// A new thing for the home: a light plate that a good part of the world shows through, without a line.
const MIST: ([f32; 3], f32) = ([243.0, 245.0, 255.0], 0.698);

fn misty(_: usize, _: f64, _: f64, _: f64) -> Paint {
    (MIST.0.map(|c| c * MIST.1), MIST.1)
}

/// The white frame of a picture that was just taken.
fn framed(_: usize, _: f64, _: f64, _: f64) -> Paint {
    (WHITE, 1.0)
}

/// The labels of an Aniimo that can evolve and of a gift; and the points that a new thing for the home gives.
const LABEL: [f32; 3] = [255.0, 253.0, 110.0];
const POINTS: [f32; 3] = [255.0, 155.0, 63.0];

static FORMS: [Form; 11] = [
    // UI_Node_ChatFriend_OnLine_Tips on UI_Img_Friend_Online_Tips_Bg; a list of two, 116 apart
    Form {
        kind: Kind::Friend,
        at: &[(-36.5, -90.0), (-36.5, 211.0)],
        plate: (5.0, 4.1, 967.0, 180.9),
        round: 88.4,
        rows: &[92.5],
        line: Some((DARK, 0.68)),
        solid: &[Solid::Disc(96.0, 96.0, 77.0)],
        over: &[(872.0, 108.0, 990.0, 192.0)],
        hints: Some((-116.0, 161.0, 955.0, 297.0)),
        // (the button to write to them: a speech bubble with three dots in it, UI_Img_Friend_Online_Tips_Chat)
        marks: &[Mark {
            colour: WHITE,
            inside: &[(894.0, 79.0), (844.0, 76.0), (912.0, 104.0), (870.0, 62.0), (864.5, 104.0), (838.0, 101.0), (888.0, 104.0), (867.0, 83.0), (868.0, 125.0), (913.0, 85.0), (887.0, 63.0), (850.0, 111.0), (856.0, 67.0)],
            holes: &[(853.5, 94.0), (876.5, 94.0), (899.5, 94.0)],
            beside: &[(829.0, 143.0), (829.0, 53.0), (829.0, 123.0), (842.0, 56.0), (830.0, 66.0), (840.0, 143.0), (909.0, 53.0), (923.0, 67.0), (830.0, 133.0), (923.0, 53.0), (836.0, 53.0), (918.0, 58.0)],
            apart: 85.0,
            ..MARK
        }],
        least: 0,
        words: Some((202.0, 66.0, 286.0, 126.0)),
        ..FORM
    },
    // UI_Node_Popup_FriendInvent_Mini: in one list with the large ones, three at most, 40 apart, all in the middle of the
    // widest; so it stands further to the right while there is a large one
    Form {
        kind: Kind::Invite,
        at: &[(0.0, 0.0), (117.5, 0.0), (0.0, 216.0), (117.5, 216.0), (117.5, 336.0), (0.0, 432.0), (117.5, 552.0), (117.5, 672.0)],
        plate: (6.9, 1.7, 963.0, 174.3),
        round: 86.3,
        paint: running,
        steps: 24,
        line: Some((DARK, 0.68)),
        solid: &[Solid::Disc(95.0, 88.0, 78.0)],
        thin: &[((797.0, 44.0, 801.0, 132.0), 0.0, WHITE, 0.2)],
        // (the frames that players have round their pictures: some have ears)
        over: &[(-19.0, -26.0, 209.0, 202.0)],
        hints: Some((-116.0, 153.0, 952.0, 289.0)),
        marks: &[
            Mark {
                colour: WHITE,
                inside: &[(718.0, 87.0), (743.0, 112.0), (743.0, 64.0), (695.0, 112.0), (696.0, 64.0), (732.0, 77.0), (708.0, 101.0), (708.0, 75.0), (731.0, 103.0), (725.0, 82.0), (713.0, 94.0), (737.0, 70.0), (701.0, 106.0), (700.0, 71.0)],
                beside: &[(721.0, 70.0), (724.0, 118.0), (690.0, 96.0), (749.0, 92.0), (710.0, 59.0), (732.0, 59.0), (690.0, 83.0), (721.0, 59.0), (699.0, 93.0), (715.0, 64.0), (726.0, 64.0), (693.0, 89.0)],
                ..MARK
            },
            Mark {
                colour: TICK,
                inside: &[(882.0, 94.0), (913.0, 68.0), (848.0, 86.0), (863.0, 103.0), (897.0, 80.0), (876.0, 106.0), (858.0, 92.0), (891.0, 89.0), (905.0, 74.0), (869.0, 109.0), (877.0, 99.0), (852.0, 91.0), (862.0, 97.0), (870.0, 103.0)],
                beside: &[(876.0, 80.0), (918.0, 115.0), (843.0, 115.0), (843.0, 61.0), (886.0, 115.0), (918.0, 84.0), (895.0, 61.0), (865.0, 61.0), (902.0, 100.0), (854.0, 72.0), (880.0, 65.0), (917.0, 99.0)],
                ..MARK
            },
        ],
        words: Some((200.0, 26.0, 290.0, 104.0)),
        runs: true,
        ends: (FULL, RUNS),
        lasts: None,
        ..FORM
    },
    // UI_Node_Hud_SideInvent: to a dungeon, a match, somebody's world and so on; blue, or violet for a battle
    Form {
        kind: Kind::Invite,
        at: &[(0.0, 0.0), (0.0, 216.0), (0.0, 336.0), (0.0, 432.0), (0.0, 552.0), (0.0, 672.0)],
        plate: (0.0, 0.0, 1200.0, 296.0),
        round: 64.2,
        paint: large,
        looks: 2,
        rows: &[148.0],
        light: [18.0, 22.0, 36.0],
        // (the sign of what it is to reaches the edge at the top and at the foot)
        over: &[(640.0, -20.0, 900.0, 30.0), (600.0, 266.0, 740.0, 316.0)],
        hints: Some((-116.0, 283.0, 1187.0, 419.0)),
        marks: &[
            Mark {
                colour: WHITE,
                inside: &[(830.0, 217.0), (871.0, 256.0), (871.0, 181.0), (794.0, 258.0), (794.0, 179.0), (848.0, 241.0), (849.0, 197.0), (810.0, 236.0), (809.0, 201.0), (844.0, 211.0), (824.0, 231.0), (863.0, 244.0), (823.0, 204.0), (858.0, 186.0)],
                beside: &[(833.0, 194.0), (842.0, 265.0), (785.0, 236.0), (878.0, 224.0), (785.0, 172.0), (855.0, 172.0), (814.0, 172.0), (785.0, 207.0), (835.0, 174.0), (801.0, 224.0), (787.0, 221.0), (824.0, 182.0)],
                ..MARK
            },
            Mark {
                colour: TICK,
                inside: &[(1081.0, 225.0), (1129.0, 183.0), (1026.0, 213.0), (1049.0, 241.0), (1109.0, 209.0), (1072.0, 248.0), (1043.0, 222.0), (1114.0, 192.0), (1093.0, 213.0), (1059.0, 252.0), (1071.0, 235.0), (1095.0, 225.0), (1083.0, 237.0), (1125.0, 194.0)],
                beside: &[(1072.0, 207.0), (1137.0, 261.0), (1019.0, 261.0), (1019.0, 175.0), (1085.0, 260.0), (1137.0, 209.0), (1104.0, 175.0), (1111.0, 235.0), (1055.0, 175.0), (1038.0, 195.0), (1137.0, 235.0), (1111.0, 261.0)],
                ..MARK
            },
        ],
        runs: true,
        lasts: None,
        ..FORM
    },
    // UI_Node_PvpBattle_InvitationCard: to a match against another player; by itself, and without hints
    Form {
        kind: Kind::Invite,
        plate: (2.5, 3.5, 1205.5, 300.5),
        round: 64.2,
        paint: battle,
        rows: &[148.0],
        light: [76.0, 58.0, 118.0],
        over: &[(600.0, -20.0, 940.0, 34.0), (590.0, 270.0, 940.0, 330.0)],
        marks: &[
            Mark {
                colour: WHITE,
                inside: &[(833.0, 220.0), (874.0, 261.0), (875.0, 184.0), (796.0, 261.0), (796.0, 183.0), (818.0, 244.0), (857.0, 206.0), (817.0, 199.0), (857.0, 241.0), (861.0, 191.0), (822.0, 230.0), (804.0, 248.0), (843.0, 209.0), (803.0, 195.0)],
                beside: &[(845.0, 235.0), (812.0, 175.0), (788.0, 245.0), (882.0, 199.0), (822.0, 269.0), (851.0, 175.0), (788.0, 206.0), (882.0, 245.0), (857.0, 269.0), (834.0, 198.0), (811.0, 223.0), (868.0, 222.0)],
                ..MARK
            },
            Mark {
                colour: TICK,
                inside: &[(1080.0, 230.0), (1135.0, 182.0), (1020.0, 217.0), (1046.0, 249.0), (1113.0, 212.0), (1072.0, 256.0), (1040.0, 227.0), (1100.0, 227.0), (1118.0, 192.0), (1057.0, 260.0), (1098.0, 212.0), (1070.0, 241.0), (1085.0, 243.0), (1026.0, 229.0)],
                beside: &[(1072.0, 210.0), (1143.0, 269.0), (1013.0, 269.0), (1013.0, 175.0), (1143.0, 212.0), (1086.0, 269.0), (1107.0, 175.0), (1053.0, 175.0), (1115.0, 240.0), (1033.0, 196.0), (1080.0, 183.0), (1114.0, 268.0)],
                ..MARK
            },
        ],
        runs: true,
        lasts: None,
        ..FORM
    },
    // UI_Node_Hud_Recommended_Props: something new to use, or an important letter to open; two at once at most, 210 apart
    Form {
        kind: Kind::Use,
        at: &[(18.0, 40.0), (18.0, 250.0)],
        plate: (-20.6, 0.0, 920.3, 176.6),
        round: 88.3,
        paint: rare,
        looks: 6,
        rows: &[10.0, 88.0, 166.0],
        solid: &[Solid::Disc(70.0, 86.0, 78.0), Solid::Box((613.0, 41.0, 874.0, 139.0), 49.0)],
        // (the button that closes it, which it has while the player uses no pad)
        more: Some((
            Solid::Disc(0.0, 26.0, 40.0),
            Mark { colour: WHITE, inside: &[(-0.5, 25.5), (12.5, 38.5), (12.5, 13.5), (-12.5, 38.5), (-12.5, 13.5), (-6.5, 19.5), (6.5, 19.5), (-6.5, 32.5)], beside: &[(-0.5, 7.0), (-0.5, 45.0), (-19.0, 26.0), (18.0, 26.0), (-0.5, 13.0), (-13.0, 26.0)], apart: 85.0, ..MARK },
        )),
        over: &[(-46.0, -20.0, 46.0, 72.0)],
        hints: Some((-116.0, 157.0, 874.0, 293.0)),
        // (its button, white with a dark word)
        marks: &[Mark {
            colour: WHITE,
            inside: &[(743.0, 53.0), (619.0, 108.0), (867.0, 108.0), (706.0, 136.0), (789.0, 136.0), (665.0, 44.0), (821.0, 44.0), (658.0, 136.0), (862.0, 63.0), (625.0, 64.0), (833.0, 135.0), (747.0, 127.0), (704.0, 48.0), (782.0, 48.0)],
            beside: &[(843.0, 40.0), (612.0, 140.0), (875.0, 140.0), (643.0, 40.0), (875.0, 74.0), (612.0, 71.0), (875.0, 107.0), (875.0, 41.0), (843.0, 140.0), (612.0, 40.0), (612.0, 109.0), (643.0, 140.0)],
            ..MARK
        }],
        number: Some((158.0, 104.0, 340.0, 156.0)),
        lasts: None,
        ..FORM
    },
    // UI_Node_Hud_PetManual_TopicUnlock: something found out about an Aniimo, or done for its research; three at most, 220
    // apart
    Form {
        kind: Kind::Research,
        at: &[(0.0, 0.0), (0.0, 220.0), (0.0, 440.0)],
        plate: (0.0, 0.0, 960.0, 176.0),
        round: 88.0,
        line: Some((DARK, 0.68)),
        solid: &[Solid::Disc(91.0, 88.0, 89.5)],
        // (the ground of the sign beside its title, and the line under that)
        thin: &[((202.0, 11.0, 298.0, 75.0), 24.7, [61.0, 61.0, 80.0], 0.80), ((202.0, 86.0, 906.0, 90.0), 0.0, WHITE, 0.10)],
        over: &[(198.0, -20.0, 302.0, 20.0)],
        hints: Some((-116.0, 153.0, 948.0, 289.0)),
        marks: &[
            // (the violet ring round its Aniimo, or round what the badges' tasks have there: of all 665 pictures none hides more
            // than ten of these)
            Mark { colour: [87.0, 88.0, 181.0], inside: &[(177.0, 88.0), (174.1, 110.3), (165.5, 131.0), (151.8, 148.8), (134.0, 162.5), (113.3, 171.1), (91.0, 174.0), (68.7, 171.1), (48.0, 162.5), (30.2, 148.8), (16.5, 131.0), (7.9, 110.3), (5.0, 88.0), (7.9, 65.7), (16.5, 45.0), (30.2, 27.2), (48.0, 13.5), (68.7, 4.9), (91.0, 2.0), (113.3, 4.9), (134.0, 13.5), (151.8, 27.2), (165.5, 45.0), (174.1, 65.7)], like: 45.0, hidden: 10, ..MARK },
            // (that ground, on both sides of the sign)
            Mark { colour: [64.0, 64.0, 82.0], inside: &[(207.0, 37.0), (207.0, 49.0), (211.0, 29.0), (211.0, 43.0), (211.0, 57.0), (216.0, 22.0), (216.0, 36.0), (216.0, 50.0), (216.0, 64.0), (286.0, 22.0), (286.0, 36.0), (286.0, 50.0), (286.0, 64.0), (290.0, 29.0), (290.0, 43.0), (290.0, 57.0), (293.0, 37.0), (293.0, 49.0)], like: 18.0, hidden: 3, ..MARK },
        ],
        least: 2,
        weak: true,
        words: Some((202.0, 112.0, 292.0, 158.0)),
        ..FORM
    },
    // UI_Node_Evolution_SideBar: an Aniimo that may evolve; its picture lies right behind the edge at the left, on yellow, and
    // a glow round its label
    Form {
        kind: Kind::Evolve,
        plate: (-4.0, 0.0, 956.0, 176.0),
        round: 87.6,
        paint: pale,
        solid: &[Solid::Label((589.0, -6.0, 969.0, 58.0), 31.0, LABEL)],
        over: &[(-20.0, -20.0, 335.0, 200.0), (560.0, -100.0, 1040.0, 135.0)],
        hints: Some((-116.0, 153.0, 932.0, 289.0)),
        // (the right end of its label, and the plate under it)
        marks: &[Mark {
            colour: LABEL,
            inside: &[(954.0, 26.0), (948.0, 3.0), (948.0, 49.0), (960.0, 13.0), (960.0, 39.0), (948.0, 15.0), (948.0, 37.0), (964.0, 25.0), (954.0, 8.0), (953.0, 43.0), (962.0, 32.0), (956.0, 19.0), (955.0, 33.0), (948.0, 22.0)],
            beside: &[(945.0, 68.0), (930.0, 67.0), (915.0, 67.0), (900.0, 67.0), (885.0, 67.0), (870.0, 67.0)],
            apart: 36.0,
            ..MARK
        }],
        weak: true,
        words: Some((340.0, 26.0, 430.0, 78.0)),
        ..FORM
    },
    // UI_Node_Hud_PetAbility_Assemble: another Aniimo to take out here, with what it is good at
    Form {
        kind: Kind::Swap,
        plate: (0.0, 0.0, 944.0, 176.0),
        round: 88.0,
        paint: pale,
        solid: &[Solid::Head(74.5, 91.3, 0.835)],
        // (the shadow of its picture)
        over: &[(-40.0, -30.0, 195.0, 230.0)],
        hints: Some((-116.0, 153.0, 932.0, 289.0)),
        // (the first of the dark pills, with its sign and its level left out)
        marks: &[Mark {
            colour: [61.0, 61.0, 80.0],
            inside: &[(255.0, 142.0), (186.0, 118.0), (312.0, 118.0), (231.0, 103.0), (273.0, 103.0), (213.0, 145.0), (291.0, 145.0), (252.0, 115.0), (207.0, 106.0), (288.0, 121.0), (192.0, 139.0), (297.0, 103.0), (204.0, 124.0)],
            beside: &[(190.0, 166.0), (215.0, 166.0), (240.0, 166.0), (265.0, 166.0), (290.0, 166.0), (310.0, 166.0), (329.0, 110.0), (329.0, 124.0), (329.0, 140.0)],
            hidden: 2,
            ..MARK
        }],
        ..FORM
    },
    // UI_Node_HUD_ReceivedGift: from a friend; over all the others' places, and a light runs round its edge
    Form {
        kind: Kind::Gift,
        at: &[(0.0, -192.0)],
        plate: (0.0, 0.0, 960.0, 176.0),
        round: 87.8,
        paint: given,
        steps: 24,
        line: Some(([50.0, 50.0, 70.0], 1.0)),
        light: [127.0, 86.0, 0.0],
        solid: &[Solid::Box((38.0, 30.0, 154.0, 146.0), 19.5), Solid::Label((341.0, -31.0, 968.0, 35.0), 33.0, LABEL)],
        over: &[(327.0, -45.0, 985.0, 49.0)],
        hints: Some((-116.0, 161.0, 897.0, 297.0)),
        said: 0.8,
        marks: &[Mark {
            colour: LABEL,
            inside: &[(954.0, 2.0), (948.0, -21.0), (948.0, 25.0), (959.0, -12.0), (959.0, 16.0), (948.0, -8.0), (948.0, 12.0), (962.0, -3.0), (962.0, 7.0), (952.0, -15.0), (955.0, -6.0), (955.0, 10.0), (952.0, 18.0), (948.0, -1.0)],
            beside: &[(905.0, 52.0), (915.0, 54.0), (925.0, 56.0), (935.0, 58.0), (943.0, 60.0), (930.0, 50.0)],
            ..MARK
        }],
        weak: true,
        // (the friend's name, and the gift's)
        words: Some((184.0, 34.0, 300.0, 142.0)),
        tints: &[[110.0, 243.0, 255.0], [255.0, 231.0, 71.0]],
        runs: true,
        ends: (960.0, 960.0),
        ..FORM
    },
    // UI_Node_Hud_HomeCollection_Unlock: a new thing for the home; two at once at most, 232 apart; nothing to press
    Form {
        kind: Kind::Home,
        at: &[(0.0, 0.0), (0.0, 232.0)],
        plate: (0.0, 0.3, 976.0, 207.7),
        round: 103.7,
        paint: misty,
        rows: &[104.0],
        line: Some(MIST),
        solid: &[Solid::Disc(104.0, 103.5, 91.5), Solid::Label((700.0, 112.0, 911.0, 176.0), 16.4, POINTS)],
        // (the right end of the label with the points, behind their last figure; two of its corners are cut off)
        marks: &[Mark {
            colour: POINTS,
            inside: &[(900.0, 141.0), (894.0, 118.0), (908.0, 122.0), (903.0, 157.0), (896.0, 131.0), (896.0, 160.0), (906.0, 133.0), (902.0, 117.0), (899.0, 151.0), (907.0, 145.0), (900.0, 125.0), (893.0, 165.0)],
            beside: &[(919.0, 124.0), (919.0, 144.0), (919.0, 164.0), (885.0, 104.0), (903.0, 104.0), (870.0, 185.0), (890.0, 185.0)],
            ..MARK
        }],
        words: Some((238.0, 36.0, 330.0, 92.0)),
        ..FORM
    },
    // UI_Node_Hud_ScreenCaptureShare_Card: the picture in a white frame, with a button to share it; no hints
    Form {
        kind: Kind::Shot,
        at: &[(0.0, -46.0)],
        plate: (-2.0, 2.0, 592.0, 338.0),
        round: 32.8,
        paint: framed,
        // (the frame is no wider than eight units, and six at the top)
        inside: [3.0, 3.0],
        solid: &[Solid::Disc(547.0, 42.5, 48.5)],
        // (the button, and the dark sign on it)
        marks: &[
            Mark {
                colour: [245.0; 3],
                inside: &[(544.0, 71.0), (550.0, -3.0), (592.0, 39.0), (504.0, 31.0), (580.0, 72.0), (510.0, 65.0), (578.0, 10.0), (521.0, 6.0), (562.0, 84.0), (525.0, 81.0), (513.0, 47.0), (538.0, 10.0), (585.0, 55.0), (561.0, 10.0)],
                ..MARK
            },
            Mark {
                colour: [61.0, 61.0, 80.0],
                inside: &[(564.0, 29.0), (549.0, 31.0), (574.0, 29.0), (556.0, 28.0), (569.0, 33.0), (566.0, 23.0)],
                beside: &[(552.0, 40.0), (529.0, 55.0), (579.0, 40.0), (532.0, 35.0), (561.0, 55.0), (545.0, 55.0), (531.0, 18.0), (578.0, 53.0)],
                ..MARK
            },
        ],
        least: 2,
        sure: true,
        ..FORM
    },
];

/// How far outside the plate's edge the picture is looked at: two places. (Inside: the form's own, past its line.)
const OUTSIDE: [f64; 2] = [6.0, 10.0];
/// From one place on the outline to the next, and over how many of them to either side the picture is taken together (the
/// world inside is not quite the one outside: flowers and leaves are as small as the step between the two).
const STEP: f64 = 14.0;
const TOGETHER: usize = 4;
/// How far the picture inside may be from what it has to be; and how far that is at least from what is outside, for it to
/// say anything (three colours together, 0 to 765).
const LIKE: f32 = 40.0;
const DULL: f32 = 24.0;

/// A point of a plate's outline: where, which way is out, the side it is on (left, over it, right, under it), and the
/// points next to it (itself too) that the picture is taken together with.
struct Point {
    at: (f64, f64),
    out: (f64, f64),
    side: usize,
    near: Vec<usize>,
}

/// The points of a kind's outline that nothing else lies over, in order round it.
fn points(n: usize) -> &'static [Point] {
    static ALL: OnceLock<Vec<Vec<Point>>> = OnceLock::new();
    &ALL.get_or_init(|| FORMS.iter().map(outline_of).collect())[n]
}

fn outline_of(form: &Form) -> Vec<Point> {
    let ((u0, v0, u1, v1), r) = (form.plate, form.round);
    // from the middle of the left side on, over the top: sides and corners in turn
    let (wide, high, turn) = (u1 - u0 - 2.0 * r, v1 - v0 - 2.0 * r, r * std::f64::consts::FRAC_PI_2);
    let long = 2.0 * (wide + high) + 4.0 * turn;
    let place = |s: f64| {
        let corner = |(cu, cv): (f64, f64), from: f64, s: f64| {
            let (sin, cos) = (from + s / r).sin_cos();
            ((cu + r * cos, cv + r * sin), (cos, sin))
        };
        let (pi, mut s) = (std::f64::consts::PI, s);
        for part in 0..8 {
            let own = match part {
                0 | 4 => high,
                2 | 6 => wide,
                _ => turn,
            };
            if s > own && part < 7 {
                s -= own;
                continue;
            }
            return match part {
                0 => ((u0, v1 - r - s), (-1.0, 0.0)),
                1 => corner((u0 + r, v0 + r), pi, s),
                2 => ((u0 + r + s, v0), (0.0, -1.0)),
                3 => corner((u1 - r, v0 + r), -pi / 2.0, s),
                4 => ((u1, v0 + r + s), (1.0, 0.0)),
                5 => corner((u1 - r, v1 - r), 0.0, s),
                6 => ((u1 - r - s, v1), (0.0, 1.0)),
                _ => corner((u0 + r, v1 - r), pi / 2.0, s),
            };
        }
        unreachable!()
    };
    let many = (long / STEP).round() as usize;
    let all: Vec<((f64, f64), (f64, f64))> = (0..many)
        .map(|i| place((i as f64 + 0.5) * long / many as f64))
        .filter(|(at, out)| {
            let under = |b: &(f64, f64, f64, f64)| (b.0..b.2).contains(&at.0) && (b.1..b.3).contains(&at.1);
            let on = |d: f64| (at.0 + out.0 * d, at.1 + out.1 * d);
            let hidden = form.solid.iter().any(|s| [-form.inside[1], -form.inside[0], 0.0, OUTSIDE[0], OUTSIDE[1]].iter().any(|d| s.outside(on(*d).0, on(*d).1) < 4.0));
            !form.over.iter().any(under) && !hidden
        })
        .collect();
    let near = |i: usize| {
        let beside = (i as i32 - TOGETHER as i32..=(i + TOGETHER) as i32).map(|j| j.rem_euclid(all.len() as i32) as usize);
        beside.filter(|j| (all[*j].0.0 - all[i].0.0).abs() + (all[*j].0.1 - all[i].0.1).abs() < STEP * (TOGETHER as f64 + 1.0) * 1.5).collect()
    };
    let side = |out: (f64, f64)| if out.0 < -0.5 { 0 } else if out.0 > 0.5 { 2 } else if out.1 < 0.0 { 1 } else { 3 };
    all.iter().enumerate().map(|(i, (at, out))| Point { at: *at, out: *out, side: side(*out), near: near(i) }).collect()
}

/// What a kind's plate is just inside its outline, at each of those points: in every look, and in each with every share of
/// the time left (as `look_of` counts them).
fn paints(n: usize) -> &'static [Vec<Paint>] {
    static ALL: OnceLock<Vec<Vec<Vec<Paint>>>> = OnceLock::new();
    let at = |form: &Form, i: usize, q: &Point| {
        let (look, left) = look_of(form, i);
        let [(a, x), (b, y)] = form.inside.map(|d| (form.paint)(look, q.at.0 - q.out.0 * d, q.at.1 - q.out.1 * d, left));
        (from_fn(|c| (a[c] + b[c]) / 2.0), (x + y) / 2.0)
    };
    &ALL.get_or_init(|| FORMS.iter().enumerate().map(|(n, form)| (0..form.looks * form.steps).map(|i| points(n).iter().map(|q| at(form, i, q)).collect()).collect()).collect())[n]
}

/// The look, and the share of the time left, that the i-th of them all is.
fn look_of(form: &Form, i: usize) -> (usize, f64) {
    (i / form.steps, if form.steps > 1 { ((i % form.steps) as f64 + 0.5) / form.steps as f64 } else { 1.0 })
}

/// What an outline's points say, side by side: how many fit and stand out, how many fit but could be the world itself, and
/// how many do not fit; and how far off they are, all together.
#[derive(Clone, Copy, Debug, Default)]
struct Round {
    fits: [u32; 4],
    dull: [u32; 4],
    wrong: [u32; 4],
    off: f32,
}

impl Round {
    fn all(&self) -> (u32, u32, u32) {
        (self.fits.iter().sum(), self.dull.iter().sum(), self.wrong.iter().sum())
    }

    /// Whether next to nothing speaks against a plate here. (Without one three quarters of the points do, but before a
    /// world just as dark as it.)
    fn may(&self) -> bool {
        let (fits, dull, wrong) = self.all();
        fits + dull + wrong >= 20 && wrong * 4 <= fits + dull + wrong
    }

    /// Whether this is a message's plate: next to nothing speaks against it, and enough of it stands out, over it and
    /// under it.
    fn holds(&self) -> bool {
        let (fits, dull, wrong) = self.all();
        self.may() && fits * 5 >= fits + dull + wrong && self.fits[1] >= 4 && self.fits[3] >= 4
    }
}

/// The colour of the pixel that a place of a message is in, with the message's corner here.
fn pixel(m: &Mat, (left, top): (f64, f64), k: f64, (u, v): (f64, f64)) -> Option<[f32; 3]> {
    let (x, y) = ((left + u * k).floor(), (top + v * k).floor());
    (x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64).then(|| rgb(m, x as i32, y as i32))
}

/// Whether a sign that every message of a kind has is on the picture, with the message's corner here.
fn marked(m: &Mat, mark: &Mark, here: (f64, f64), k: f64) -> bool {
    let off = |q: &(f64, f64)| pixel(m, here, k, *q).map(|c| [0, 1, 2].map(|i| (c[i] - mark.colour[i]).abs()));
    let (is, is_not) = (|q: &&(f64, f64)| off(q).is_some_and(|d| d.iter().all(|d| *d <= mark.like)), |by: f32| move |d: [f32; 3]| d.iter().any(|d| *d >= by));
    // (one place of each group may be hidden, by the mouse or by a glint; more where a picture lies over it)
    let inside = mark.inside.iter().filter(is).count();
    let beside = mark.beside.iter().filter_map(off).filter(|d| is_not(mark.apart)(*d)).count();
    inside + mark.hidden >= mark.inside.len() && beside + 1 >= mark.beside.len() && mark.holes.iter().all(|q| off(q).is_some_and(is_not(55.0)))
}

/// Whether words begin on this message where they do on every one of its kind.
fn worded(m: &Mat, form: &Form, (left, top): (f64, f64), k: f64) -> bool {
    let Some(q) = form.words else { return false };
    let (plate, covers) = (form.paint)(0, q.0, q.1, 1.0);
    let light = plate.iter().sum::<f32>() > 384.0 * covers;
    let (x0, y0) = ((left + q.0 * k).max(0.0) as i32, (top + q.1 * k).max(0.0) as i32);
    let (x1, y1) = (((left + q.2 * k) as i32).min(m.w as i32), ((top + q.3 * k) as i32).min(m.h as i32));
    let (mut all, mut ink) = (0, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let c = rgb(m, x, y);
            all += 1;
            let tint = form.tints.iter().any(|t| (0..3).all(|i| (c[i] - t[i]).abs() <= 45.0));
            ink += i32::from(tint || if light { c[0].max(c[1]).max(c[2]) <= 120.0 } else { c[0].min(c[1]).min(c[2]) >= 190.0 });
        }
    }
    all > 40 && ink * 25 >= all && ink * 10 <= all * 7
}

/// What the picture has just inside and just outside a point of an outline (none: the point lies outside the picture).
type Seen = Option<([f32; 3], [f32; 3])>;

/// How a kind's outline fits with its corner here (pixels of this picture; points outside it say nothing), and in which look
/// and with what time left it does so best (as `look_of` counts them; where its time runs, only every so manieth is asked; of
/// several that fit as well, with the most time: what runs on it then ends where the player's picture lies over it).
fn round(m: &Mat, n: usize, here: (f64, f64), k: f64, every: usize) -> (Round, usize) {
    let both = |q: &Point, far: [f64; 2]| {
        let [a, b] = far.map(|d| pixel(m, here, k, (q.at.0 + q.out.0 * d, q.at.1 + q.out.1 * d)));
        let (a, b) = (a?, b?);
        Some([0, 1, 2].map(|c| (a[c] + b[c]) / 2.0))
    };
    let seen: Vec<Seen> = points(n).iter().map(|q| Some((both(q, FORMS[n].inside.map(|d| -d))?, both(q, OUTSIDE)?))).collect();
    if seen.iter().flatten().count() < 12 {
        return Default::default();
    }
    let asked = paints(n).iter().enumerate().rev().filter(|(i, _)| FORMS[n].steps == 1 || i % every == every / 2);
    asked.map(|(i, by)| (fits(n, &seen, by), i)).min_by(|a, b| a.0.off.total_cmp(&b.0.off)).unwrap_or_default()
}

/// How it fits in one look: with what the plate would be there at every point.
fn fits(n: usize, seen: &[Seen], by: &[Paint]) -> Round {
    let (light, mut r) = (FORMS[n].light, Round::default());
    // (a frame is no more than two pixels wide at 720p: the one looked at has some of what is beside it, too)
    let loose = if FORMS[n].sure { 3.0 } else { 1.0 };
    let bright: f32 = light.iter().map(|l| l * l).sum();
    for (i, q) in points(n).iter().enumerate() {
        let Some((a, _)) = seen[i] else { continue };
        // (no part of the plate is darker, or brighter, than its colour makes the darkest and the brightest world there is)
        let (least, through) = (by[i].0, 255.0 * (1.0 - by[i].1));
        let possible = (0..3).all(|c| a[c] >= least[c] - 14.0 * loose && a[c] <= least[c] + through + light[c] + 14.0);
        // how far the picture inside is from what it has to be, how far that is from what is outside, and how far the picture
        // itself is from that
        let (mut off, mut apart, mut moved, mut count) = ([0f32; 3], [0f32; 3], [0f32; 3], 0f32);
        for (a, b, (colour, covers)) in q.near.iter().filter_map(|j| seen[*j].map(|(a, b)| (a, b, by[*j]))) {
            for c in 0..3 {
                let mix = colour[c] + b[c] * (1.0 - covers);
                off[c] += a[c] - mix;
                apart[c] += mix - b[c];
                moved[c] += a[c] - b[c];
            }
            count += 1.0;
        }
        if bright > 0.0 {
            // (as much of the light that wanders along its edge as there may be)
            let share = ((0..3).map(|c| off[c] * light[c]).sum::<f32>() / (bright * count)).clamp(0.0, 1.0);
            (0..3).for_each(|c| off[c] -= light[c] * share * count);
        }
        let [off, apart, moved] = [off, apart, moved].map(|d| (d[0].abs() + d[1].abs() + d[2].abs()) / count);
        // (nearer to what a plate makes of the world outside than to that world itself: as near as the two are apart)
        if !possible || off > LIKE * loose || apart > DULL && moved < off {
            r.wrong[q.side] += 1;
        } else if apart > DULL && off < apart * 0.4 {
            r.fits[q.side] += 1;
        } else {
            r.dull[q.side] += 1;
        }
        r.off += if possible { off.min(80.0) } else { 80.0 };
    }
    r
}

/// How far the picture right at a plate's edge is from what it is a little further in, and a little further out: of two
/// plates that are nearly the same the one that is there has the least.
fn rim(m: &Mat, n: usize, here: (f64, f64), k: f64) -> f32 {
    let (mut sum, mut count) = (0.0, 0.0);
    for q in points(n) {
        let [far_in, just_in, just_out, far_out] = [-9.0, -2.0, 2.0, 7.0].map(|d| pixel(m, here, k, (q.at.0 + q.out.0 * d, q.at.1 + q.out.1 * d)));
        if let (Some(a), Some(b), Some(c), Some(d)) = (far_in, just_in, just_out, far_out) {
            sum += far(a, b) + far(c, d);
            count += 1.0;
        }
    }
    if count > 0.0 { sum / count } else { f32::MAX }
}

/// Where the message of this kind that stands at the so manieth of its places has its corner (client pixels).
fn corner(n: usize, down: usize, p: &Place) -> (f64, f64) {
    let at = FORMS[n].at[down];
    (p.left + at.0 * p.k, p.top + at.1 * p.k)
}

/// Its plate there: left, top, right, foot (client pixels).
fn plate(n: usize, down: usize, p: &Place) -> (f64, f64, f64, f64) {
    let ((x, y), q) = (corner(n, down, p), FORMS[n].plate);
    (x + q.0 * p.k, y + q.1 * p.k, x + q.2 * p.k, y + q.3 * p.k)
}

/// Where the number of one that has one is (client pixels).
fn number((n, down): (usize, usize), p: &Place) -> Option<(f64, f64, f64, f64)> {
    let ((x, y), q) = (corner(n, down, p), FORMS[n].number?);
    Some((x + q.0 * p.k, y + q.1 * p.k, x + q.2 * p.k, y + q.3 * p.k))
}

/// How far down it goes there with the row of hints that belongs under it (client pixels; the row is 90 high, what is drawn of
/// it up to 6 more, and it stands in the middle of its box).
fn foot(n: usize, down: usize, p: &Place) -> f64 {
    corner(n, down, p).1 + FORMS[n].hints.map_or(FORMS[n].plate.3, |h| (h.1 + h.3) / 2.0 + 48.0) * p.k
}

/// How far down that place is.
fn low((n, down): (usize, usize)) -> f64 {
    FORMS[n].at[down].1
}

/// Every kind at every place it may stand in.
fn places() -> impl Iterator<Item = (usize, usize)> {
    FORMS.iter().enumerate().flat_map(|(n, f)| (0..f.at.len()).map(move |down| (n, down)))
}

/// Whether one may stand at this place with none over it: there it is the first of its list (those under it move up). A
/// friend's may at either.
fn alone((n, down): (usize, usize)) -> bool {
    FORMS[n].kind == Kind::Friend || low((n, down)) == low((n, 0))
}

/// The left part of every kind's plate: from how far left to how far right of the rows' corner, and how far up and down
/// (so far to the right that the plate's edges are seen beside the picture on it, too, also where it stands to the side).
const LEFT_ENDS: (f64, f64, f64, f64) = (-52.0, -208.0, 480.0, 412.0);

/// The narrow part of the picture that a message is first seen in: the left part of every kind's plate.
pub fn part(p: &Place) -> Rect {
    p.boxed(LEFT_ENDS, 3)
}

/// The part that holds any of the messages whole, three large invitations under one another too, and the hints under them.
pub fn room(p: &Place) -> Rect {
    p.boxed((-156.0, -240.0, 1216.0, 1096.0), 3)
}

/// Whether a message is there, or may be, in a picture that has the narrow part in it: by the left part of its plate, or
/// (before a world as dark as that) by white words where a message's begin.
pub fn glimpse(m: &Mat, at: (i32, i32), p: &Place) -> bool {
    m.c >= 3 && places().filter(|w| alone(*w)).any(|w| may_be(m, at, p, w))
}

/// Whether one of this kind may be there, by what the narrow part shows of it.
fn may_be(m: &Mat, at: (i32, i32), p: &Place, (n, down): (usize, usize)) -> bool {
    let (form, (x, y)) = (&FORMS[n], corner(n, down, p));
    let here = (x - f64::from(at.0), y - f64::from(at.1));
    // (one that begins past the picture's edge says nothing)
    if here.0 + form.plate.0 * p.k > m.w as f64 || here.1 + form.plate.1 * p.k > m.h as f64 {
        return false;
    }
    // (a sign that lies in this part has to be seen)
    let mut signs = form.marks.iter().filter(|q| q.inside.iter().all(|c| form.at[down].0 + c.0 < LEFT_ENDS.2 - 8.0)).peekable();
    let signed = signs.peek().is_some();
    if !signs.all(|q| marked(m, q, here, p.k)) {
        return false;
    }
    let (r, i) = round(m, n, here, p.k, 2);
    let (fits, dull, wrong) = r.all();
    let all = fits + dull + wrong;
    // (most of one side wrong, however well the other fits: a floor's edge, or a row's)
    if all < 12 || [1, 3].iter().any(|side| r.wrong[*side] > r.fits[*side] + r.dull[*side]) {
        return false;
    }
    let clear = wrong * 3 <= all && fits * 5 >= all;
    if wrong * 2 > all || (!clear || form.weak && !signed) && !worded(m, form, here, p.k) {
        return false;
    }
    // (a row's words and the edges of its strip are much like that: but it has its bar beside them, where an invitation has
    // nothing but its dark plate. On a friend's picture something may look like one)
    let row = |b: &rows::Bar| b.colour.iter().any(|c| *c > 150.0) && (form.plate.1..form.plate.3).contains(&((b.y - y) / p.k));
    if !signed && (!clear || form.kind == Kind::Invite) && rows::bars(m, at, p).iter().any(row) {
        return false;
    }
    // (a catch's plate is as dark, and as high as that of an invitation whose time is nearly over: but it has an Aniimo's
    // picture at its left end)
    signed || clear && (form.steps == 1 || look_of(form, i).1 > 0.5) || !cards::glimpse(m, at, p)
}

/// A message found: which kind, at which of its places; in which of its looks, and how much of its time is left.
#[derive(Clone, Copy, Debug, PartialEq)]
struct There {
    which: (usize, usize),
    look: usize,
    left: f64,
}

/// The messages that stand in this part of the picture.
fn find(m: &Mat, at: (i32, i32), p: &Place) -> Vec<There> {
    // (each with how many of its signs are seen, and how much of its outline fits)
    let mut found: Vec<(There, (usize, u32))> = places()
        .filter_map(|(n, down)| {
            let (form, (x, y)) = (&FORMS[n], corner(n, down, p));
            let here = (x - f64::from(at.0), y - f64::from(at.1));
            let signs = form.marks.iter().filter(|q| marked(m, q, here, p.k)).count();
            if signs < form.least {
                return None;
            }
            let (r, i) = round(m, n, here, p.k, 1);
            let ((fits, dull, wrong), (look, left)) = (r.all(), look_of(form, i));
            // (with a sign the world inside may be another than outside, here and there: flowers and stones. In 3,064 pictures
            // of the game without a message not one sign was seen at any of the places)
            let all = fits + dull + wrong;
            let signed = signs > 0
                && match (form.sure, form.weak) {
                    (true, _) => wrong * 10 <= all,
                    (_, true) => wrong * 5 <= all * 2 && (fits * 5 >= all || worded(m, form, here, p.k)),
                    _ => wrong * 5 <= all * 3,
                };
            (signed || !form.sure && r.holds()).then_some((There { which: (n, down), look, left }, (signs, fits)))
        })
        .collect();
    // (the second friend's plate is nearly where other kinds have theirs: without its sign only under the first)
    let first: Vec<usize> = found.iter().filter(|(f, _)| f.which.1 == 0).map(|(f, _)| f.which.0).collect();
    found.retain(|(f, (signs, _))| *signs > 0 || f.which.1 == 0 || first.contains(&f.which.0));
    let over = |a: &There, b: &There| {
        let (a, b) = (plate(a.which.0, a.which.1, p), plate(b.which.0, b.which.1, p));
        a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
    };
    // (of two of one kind that lie over one another, a large invitation and the one to a battle, the one whose edge is
    // where the picture has it)
    let edge = |t: &There| {
        let (x, y) = corner(t.which.0, t.which.1, p);
        rim(m, t.which.0, (x - f64::from(at.0), y - f64::from(at.1)), p.k)
    };
    let worse = |a: &There| found.iter().any(|(b, _)| b != a && FORMS[a.which.0].kind == FORMS[b.which.0].kind && over(a, b) && edge(b) < edge(a));
    let good: Vec<bool> = found.iter().map(|(a, _)| !worse(a)).collect();
    let mut good = good.into_iter();
    found.retain(|_| good.next() == Some(true));
    // (of two others only the one with more of its signs, or else the one that fits better)
    found.sort_by(|a, b| b.1.cmp(&a.1));
    let mut kept: Vec<There> = vec![];
    for (f, _) in found {
        // (and the game never has two kinds at once)
        if kept.iter().all(|b| !over(&f, b) && FORMS[f.which.0].kind == FORMS[b.which.0].kind) {
            kept.push(f);
        }
    }
    kept
}

/// A message made again.
#[derive(Clone)]
pub struct Notice {
    pub kind: Kind,
    /// Its picture's corner on the game's picture, its size, and the picture: red, green, blue (already times the cover)
    /// and how much of each pixel is covered.
    pub at: (i32, i32),
    pub size: (usize, usize),
    pub rgba: Rc<Vec<u8>>,
    /// The row of hints under it, as far as it could be read (the lowest message has it).
    pub hints: Option<Rc<Hints>>,
    /// Its plate on the game's picture: left, top, right, foot; and how far down it goes with the row of hints that belongs
    /// under it.
    pub plate: (f64, f64, f64, f64),
    pub foot: f64,
    /// The same in all pictures of one message, wherever it moves.
    id: u32,
}

impl Notice {
    /// At how many places of a part of it (client pixels: left, top, right, foot) the picture is another than this one says:
    /// where it hides the world, by its colour; elsewhere by what no world behind it could make of it.
    fn off(&self, m: &Mat, at: (i32, i32), (x0, y0, x1, y1): (f64, f64, f64, f64)) -> usize {
        const APART: f32 = 64.0;
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let (x0, x1) = ((x0 as i32).max(self.at.0).max(at.0), (x1 as i32).min(self.at.0 + w).min(at.0 + m.w as i32));
        let (y0, y1) = ((y0 as i32).max(self.at.1).max(at.1), (y1 as i32).min(self.at.1 + h).min(at.1 + m.h as i32));
        let other = |x: i32, y: i32| {
            let q = &self.rgba[((y - self.at.1) * w + x - self.at.0) as usize * 4..][..4];
            let (c, world) = (rgb(m, x - at.0, y - at.1), 255.0 - f32::from(q[3]));
            (0..3).any(|i| c[i] < f32::from(q[i]) - APART || c[i] > f32::from(q[i]) + world + APART)
        };
        (y0..y1).map(|y| (x0..x1).filter(|x| other(*x, y)).count()).sum()
    }
}

/// Where the words and pictures of a message are and what they look like, square by square, without the world that shows
/// through its plate: to tell whether something on it changed.
#[derive(Clone, Debug, Default)]
struct Sign(Vec<u8>);

impl Sign {
    fn differs(&self, other: &Sign) -> bool {
        self.0.len() != other.0.len() || self.0.iter().zip(&other.0).filter(|(a, b)| a.abs_diff(**b) > 40).count() > 1
    }
}

/// Points of a message that hide the world: where, and their colour. They say whether it still stands when the world
/// behind it is as dark as its plate, and where it has gone.
type Probe = Vec<(i32, i32, [f32; 3])>;

/// What share of them is as it was, with the message this far from where it stood then (none where too few are seen).
fn like(probe: &Probe, m: &Mat, at: (i32, i32), by: (i32, i32)) -> f32 {
    let (mut all, mut good) = (0, 0);
    for (x, y, c) in probe {
        let (x, y) = (x + by.0 - at.0, y + by.1 - at.1);
        if x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32 {
            all += 1;
            good += u32::from(far(rgb(m, x, y), *c) < 60.0);
        }
    }
    if all > 40 { good as f32 / all as f32 } else { 0.0 }
}

/// So much of it for one that stands where it stood; and for one that is another place's, moved there (between the pixels
/// it was drawn on).
const STANDS: f32 = 0.8;
const MOVED: f32 = 0.6;

fn stands(probe: &Probe, m: &Mat, at: (i32, i32)) -> bool {
    like(probe, m, at, (0, 0)) >= STANDS
}

/// How much of its time is left, to the pixel: near where its outline said that the bar on it ends, the place where the
/// picture gets darker and loses the bar's colour at once, in most of the rows of pixels that nothing solid lies over. (At
/// the edge of a letter only some of them do.) Not in its right end. A gift's bar is faint at its left, and a light lies on
/// its edge, so that the outline hardly says how far it goes: its end is looked for all along the plate.
fn time_left(m: &Mat, form: &Form, here: (f64, f64), k: f64, about: f64) -> f64 {
    const FROM: f64 = 9.0;
    const ROWS: usize = 40;
    const BLOCK: f64 = 8.0;
    let (end, near) = (|left: f64| form.ends.0 - form.ends.1 * (1.0 - left), if form.kind == Kind::Gift { 1.0 } else { 0.10 });
    // by how much it gets darker and loses its colour, at least, where it ends (that is before a white world)
    let expected = |left: f64| {
        let white = |u: f64| {
            let (c, covers) = (form.paint)(0, u, 88.0, left);
            c.map(|c| (c + 255.0 * (1.0 - covers)).min(255.0))
        };
        let (on, off) = (white(end(left) - 4.0), white(end(left) + 4.0));
        let light = (0..3).map(|c| on[c] - off[c]).sum::<f32>();
        let hue: [f32; 3] = from_fn(|c| on[c] - off[c] - light / 3.0);
        (light, hue, hue.iter().map(|c| c * c).sum::<f32>())
    };
    let clear = |u: f64, v: f64| outside_box(u, v, form.plate, form.round) < -6.0 && form.solid.iter().all(|s| s.outside(u, v) > 4.0);
    let rows: Vec<f64> = (0..ROWS).map(|i| form.plate.1 + FROM + (form.plate.3 - form.plate.1 - 2.0 * FROM) * (i as f64 + 0.5) / ROWS as f64).collect();
    let middle = |all: &mut [f32]| *all.select_nth_unstable_by(all.len() / 2, f32::total_cmp).1;
    // (each place where it may end, with how much of the bar's colour goes there, in levels)
    let from = form.solid[0].bounds().2 + 19.0;
    let (mut steps, mut darker, mut less) = (Vec::<(f64, f32)>::new(), vec![], vec![]);
    let (mut u, to) = (end(about - near).max(from), end(about + near).min(form.ends.0 - 14.0));
    while u < to {
        let (light, hue, own) = expected(if near < 0.5 { about } else { 1.0 - (form.ends.0 - u) / form.ends.1 });
        let rows: Vec<f64> = rows.iter().copied().filter(|v| clear(u - 4.0, *v) && clear(u + BLOCK + 8.0, *v)).collect();
        let next = u + BLOCK;
        while u < next.min(to) {
            (darker.clear(), less.clear());
            for v in &rows {
                if let (Some(a), Some(b)) = (pixel(m, here, k, (u - 1.5 / k, *v)), pixel(m, here, k, (u + 1.5 / k, *v))) {
                    darker.push((0..3).map(|c| a[c] - b[c]).sum::<f32>());
                    less.push((0..3).map(|c| (a[c] - b[c]) * hue[c]).sum::<f32>());
                }
            }
            if less.len() > 7 && middle(&mut darker) > light * 0.6 {
                let less = middle(&mut less);
                if less > own * 0.6 {
                    steps.push((u, less / own.sqrt()));
                }
            }
            u += 0.5 / k;
        }
    }
    match steps.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)) {
        // (so far to both sides of a straight edge the picture steps down as much as at it: the middle of those places)
        Some((most, strong)) => {
            let near: Vec<f64> = steps.iter().filter(|s| (s.0 - most).abs() < 3.5 / k && s.1 > strong * 0.9).map(|s| s.0).collect();
            1.0 - (form.ends.0 - near.iter().sum::<f64>() / near.len() as f64) / form.ends.1
        }
        // (none all along the plate: all of it is left, or next to nothing. By how much of the bar's colour is on the right half)
        None if near > 0.5 => {
            const RIGHT: [f64; 3] = [700.0, 760.0, 820.0];
            let mut share = vec![];
            for u in RIGHT {
                let hue = expected(1.0 - (form.ends.0 - u) / form.ends.1).1;
                let of = |c: [f32; 3]| (0..3).map(|i| c[i] * hue[i]).sum::<f32>();
                let (bare, full) = (of((form.paint)(0, u, 88.0, 0.0).0), of((form.paint)(0, u, 88.0, 1.0).0));
                share.extend(rows.iter().filter(|v| clear(u, **v)).filter_map(|v| pixel(m, here, k, (u, *v))).map(|c| (of(c) - bare) / (full - bare)));
            }
            if !share.is_empty() && middle(&mut share) > 0.6 { 1.0 } else { 0.1 }
        }
        // (none, and it would be right beside the picture on it: then it is under that)
        None if end(about) < from + 8.0 => 0.1,
        None => about,
    }
}

/// How much of a place of a plate is taken as it is in the picture: all where it hides nearly all of the world, nothing
/// where a good part of that shows through.
fn as_it_is(covers: f32) -> f32 {
    ((covers - 0.70) / 0.08).clamp(0.0, 1.0)
}

/// Lifts the message that stands there out of the picture.
fn lift(m: &Mat, at: (i32, i32), p: &Place, there: &There, id: u32) -> Option<(Notice, Sign, Probe)> {
    let (n, down) = there.which;
    let (form, k, (left, top)) = (&FORMS[n], p.k, corner(n, down, p));
    let here = (left - f64::from(at.0), top - f64::from(at.1));
    let solid: Vec<Solid> = form.solid.iter().chain(form.more.iter().filter(|(_, mark)| marked(m, mark, here, k)).map(|(s, _)| s)).map(|s| s.as_seen(m, here, k)).collect();
    let b = solid.iter().map(Solid::bounds).fold(form.plate, |a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    let x0 = ((left + b.0 * k).floor() as i32 - 1).max(at.0);
    let y0 = ((top + b.1 * k).floor() as i32 - 1).max(at.1);
    let x1 = ((left + b.2 * k).ceil() as i32 + 1).min(at.0 + m.w as i32);
    let y1 = ((top + b.3 * k).ceil() as i32 + 1).min(at.1 + m.h as i32);
    if x1 - x0 < 8 || y1 - y0 < 8 {
        return None;
    }
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let (u, v) = (|x: usize| (f64::from(x0) + x as f64 + 0.5 - left) / k, |y: usize| (f64::from(y0) + y as f64 + 0.5 - top) / k);
    let seen = |x: usize, y: usize| rgb(m, x0 - at.0 + x as i32, y0 - at.1 + y as i32);

    // what the plain plate is at each pixel: across at the heights it is told at, and between those
    let time = if form.steps > 1 { time_left(m, form, here, k, there.left) } else { there.left };
    let told: Vec<Vec<Paint>> = form.rows.iter().map(|v| (0..w).map(|x| (form.paint)(there.look, u(x), *v, time)).collect()).collect();
    let lies = |y: usize| {
        let i = form.rows.partition_point(|r| *r <= v(y)).saturating_sub(1);
        (i, form.rows.get(i + 1).map_or(0.0, |next| ((v(y) - form.rows[i]) / (next - form.rows[i])).clamp(0.0, 1.0) as f32))
    };
    let lies: Vec<(usize, f32)> = (0..h).map(lies).collect();
    let plain = |x: usize, y: usize| -> Paint {
        let (i, s) = lies[y];
        let a = told[i][x];
        if s == 0.0 {
            return a;
        }
        let b = told[i + 1][x];
        (from_fn(|c| a.0[c] + (b.0[c] - a.0[c]) * s), a.1 + (b.1 - a.1) * s)
    };
    let whole = told.iter().flatten().all(|q| as_it_is(q.1) == 1.0);
    let solid_all = told.iter().flatten().all(|q| q.1 == 1.0);

    // how far each pixel is from the ink's side: the brightest of its three colours on a dark plate, the darkest on a light
    // one (told by the plate itself, whatever runs on it: the words are the same on that)
    let light = {
        let (c, covers) = (form.paint)(there.look, (form.plate.0 + form.plate.2) / 2.0, (form.plate.1 + form.plate.3) / 2.0, 0.0);
        c.iter().sum::<f32>() > 384.0 * covers
    };
    let ink_side = |c: [f32; 3]| if light { 255.0 - c[0].min(c[1]).min(c[2]) } else { c[0].max(c[1]).max(c[2]) };
    let deep: Vec<f32> = (0..w * h).map(|i| -outside_box(u(i % w), v(i / w), form.plate, form.round) as f32).collect();
    let (mut value, mut hard) = (vec![0u8; w * h], vec![0u8; w * h]);
    let rim = if form.line.is_some() && form.light != [0.0; 3] { 20.0 } else { LINE };
    for i in 0..w * h {
        let (x, y) = (i % w, i / w);
        let near = solid.iter().map(|s| -s.outside(u(x), v(y)) * k).fold(f64::MIN, f64::max);
        hard[i] = (near.clamp(0.0, 1.0) * 255.0) as u8;
        // (the line round the plate is no ink, nor is the light that runs along it)
        value[i] = if hard[i] == 255 || f64::from(deep[i]) < rim + 1.5 / k { 0 } else { ink_side(seen(x, y)) as u8 };
    }
    // the ground: what is left when all that is narrower than a letter's stroke is gone; and the strongest near by (nothing
    // of that for a plate that is taken as it is)
    let (mut ground, mut full) = (value.clone(), value.clone());
    let near = ((4.0 * k).ceil() as usize).max(1);
    if !whole {
        let wide = ((9.0 * k).ceil() as usize).max(2);
        spread(&mut ground, w, h, wide, u8::min, 255);
        spread(&mut ground, w, h, wide, u8::max, 0);
        spread(&mut full, w, h, near, u8::max, 0);
    }

    let mut rgba = vec![0u8; w * h * 4];
    let (across, tall) = ((w as f64 / (16.0 * k)).ceil() as usize + 1, (h as f64 / (16.0 * k)).ceil() as usize + 1);
    let (mut sums, mut counts, mut inked) = (vec![0f32; across * tall], vec![0f32; across * tall], vec![]);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let cover = (f64::from(deep[i]) * k + 0.5).clamp(0.0, 1.0) as f32;
            let (mut o, mut mark) = ([0f32; 4], 0.0);
            let over = |o: &mut [f32; 4], c: [f32; 3], a: f32| {
                (0..3).for_each(|n| o[n] = o[n] * (1.0 - a) + c[n] * a);
                o[3] = o[3] * (1.0 - a) + a;
            };
            if whole {
                let c = seen(x, y);
                over(&mut o, c, cover);
                mark = (c[0] + c[1] + c[2]) / 3.0 * cover;
                // (its words and signs hide the world: on a dark plate what is nearly white, on a light one what is dark; a
                // picture hides it everywhere)
                let ink = if solid_all { (x + y) % 5 == 0 } else if light { c[0].max(c[1]).max(c[2]) < 110.0 } else { c[0].min(c[1]).min(c[2]) > 180.0 };
                if ink && deep[i] > 24.0 {
                    inked.push((x, y));
                }
            } else if cover > 0.0 {
                let (colour, covers) = plain(x, y);
                let line = ((LINE - f64::from(deep[i])) * k + 0.5).clamp(0.0, 1.0) as f32;
                let (c, a) = form.line.map_or((colour, covers), |(own, by)| (from_fn(|n| colour[n] + (own[n] * by - colour[n]) * line), covers + (by - covers) * line));
                o = [c[0] * cover, c[1] * cover, c[2] * cover, a * cover];
                for (q, round, c, a) in form.thin {
                    over(&mut o, *c, a * (-outside_box(u(x), v(y), *q, *round) * k + 0.5).clamp(0.0, 1.0) as f32);
                }
                // the furthest the world can take a plain part of the plate to the ink's side; and what is ink for sure
                let most = ink_side(if light { colour } else { colour.map(|c| c + 255.0 * (1.0 - covers)) }).min(254.0);
                // (small grey words on a light plate are not much more than that)
                let (strong, strongest) = (f32::from(full[i]), most + if light { 0.12 } else { 0.30 } * (255.0 - most));
                if hard[i] < 255 && strong >= strongest && value[i] > 0 {
                    let g = f32::from(ground[i]).min(most);
                    let a = (((f32::from(value[i]) - g) / (strong - g).max(1.0) - 0.15) / 0.70).clamp(0.0, 1.0);
                    if a > 0.0 {
                        // (its colour is that of the strongest pixel beside it: at a letter's edge the plate is mixed in)
                        let mut own = seen(x, y);
                        if a < 0.95 {
                            let (mut best, r) = (value[i], near.min(3));
                            for ny in y.saturating_sub(r)..=(y + r).min(h - 1) {
                                for nx in x.saturating_sub(r)..=(x + r).min(w - 1) {
                                    if value[ny * w + nx] > best {
                                        (best, own) = (value[ny * w + nx], seen(nx, ny));
                                    }
                                }
                            }
                        }
                        over(&mut o, own, a);
                        mark = a * 255.0;
                        if a >= 1.0 {
                            inked.push((x, y));
                        }
                    }
                }
                let same = if form.line.is_none() { as_it_is(covers).max(line) } else { as_it_is(covers) };
                if same > 0.0 {
                    let c = seen(x, y);
                    (0..3).for_each(|n| o[n] = o[n] * (1.0 - same) + c[n] * cover * same);
                    o[3] = o[3] * (1.0 - same) + cover * same;
                }
            }
            if hard[i] > 0 {
                let c = seen(x, y);
                over(&mut o, c, f32::from(hard[i]) / 255.0);
                mark = (c[0] + c[1] + c[2]) / 3.0;
                if hard[i] == 255 && (x + y) % 3 == 0 {
                    inked.push((x, y));
                }
            }
            let cell = ((y as f64 / (16.0 * k)) as usize).min(tall - 1) * across + ((x as f64 / (16.0 * k)) as usize).min(across - 1);
            sums[cell] += mark;
            counts[cell] += 1.0;
            rgba[i * 4..][..4].copy_from_slice(&[byte(o[0]), byte(o[1]), byte(o[2]), byte(o[3] * 255.0)]);
        }
    }
    let probe = inked.iter().step_by((inked.len() / 200).max(1)).map(|(x, y)| (x0 + *x as i32, y0 + *y as i32, seen(*x, *y))).collect();
    let sign = Sign(sums.iter().zip(&counts).map(|(s, c)| (s / c.max(1.0)) as u8).collect());
    Some((Notice { kind: form.kind, at: (x0, y0), size: (w, h), rgba: Rc::new(rgba), hints: None, plate: plate(n, down, p), foot: foot(n, down, p), id }, sign, probe))
}

/// The part of the picture that a row of hints stands in, whose words show only in part (`said`), as if they showed wholly:
/// what is as thin as their strokes, and lighter than all round it, is that much lighter. (`under`: units from `corner`, the
/// message's own on the game's picture; what comes with the part is its corner there.)
fn all_said(m: &Mat, at: (i32, i32), corner: (f64, f64), under: (f64, f64, f64, f64), k: f64, said: f32) -> (Mat, (i32, i32)) {
    const ROUND: f64 = 24.0;
    let x0 = ((corner.0 + (under.0 - ROUND) * k) as i32).max(at.0);
    let y0 = ((corner.1 + (under.1 - ROUND) * k) as i32).max(at.1);
    let w = (((corner.0 + (under.2 + ROUND) * k) as i32).min(at.0 + m.w as i32) - x0).max(0) as usize;
    let h = (((corner.1 + (under.3 + ROUND) * k) as i32).min(at.1 + m.h as i32) - y0).max(0) as usize;
    let mut part = Mat::new(w, h, m.c);
    for (y, row) in part.data.chunks_exact_mut((w * m.c).max(1)).enumerate() {
        let from = (((y0 - at.1) as usize + y) * m.w + (x0 - at.0) as usize) * m.c;
        row.copy_from_slice(&m.data[from..from + w * m.c]);
    }
    let r = (4.6 * k).ceil() as usize;
    for c in 0..3 {
        let own: Vec<u8> = part.data.iter().skip(c).step_by(m.c).copied().collect();
        let mut behind = own.clone();
        spread(&mut behind, w, h, r, u8::min, 255);
        spread(&mut behind, w, h, r, u8::max, 0);
        for ((to, own), behind) in part.data.iter_mut().skip(c).step_by(m.c).zip(own).zip(behind) {
            *to = byte(f32::from(behind) + f32::from(own.saturating_sub(behind)) / said);
        }
    }
    (part, (x0, y0))
}

/// When a message is lifted again after it was first: some of it comes in after the rest; and then every so long, since
/// something on it may change. One on which a bar runs so often that it is seen to run. One that has a number and nothing
/// else that changes may stand for minutes, and lifting it is the dearest part of a look: only when the number is another
/// now, and else every so long to be sure.
const AGAIN: [Duration; 4] = [Duration::from_millis(120), Duration::from_millis(350), Duration::from_millis(800), Duration::from_millis(1300)];
const RUNNING: Duration = Duration::from_millis(440);
const EVERY: Duration = Duration::from_millis(600);
const STANDING: Duration = Duration::from_secs(10);
/// At so many places at least the picture is another then.
const ANOTHER: usize = 5;
/// How long one is taken to stand by its words and pictures alone, with nothing seen of its plate.
const UNSEEN: Duration = Duration::from_secs(4);
/// How long one that is not found any more is remembered: it may be on its way to another place of its list.
const MOVES: Duration = Duration::from_millis(600);

/// A message that is there.
struct Kept {
    id: u32,
    there: There,
    first: Instant,
    /// When its plate was last seen, and when it was last found at all.
    seen: Instant,
    found: Instant,
    notice: Option<Rc<Notice>>,
    sign: Sign,
    probe: Probe,
    lifted: Instant,
    again: usize,
    missed: u32,
}

impl Kept {
    /// Whether it is time to lift it again, by the time alone.
    fn due(&self, now: Instant) -> bool {
        let form = &FORMS[self.there.which.0];
        let every = if form.runs { RUNNING } else if form.number.is_some() { STANDING } else { EVERY };
        let next = AGAIN.get(self.again).map_or(every, |t| t.saturating_sub(if self.again > 0 { AGAIN[self.again - 1] } else { Duration::ZERO }));
        self.notice.is_none() || now.duration_since(self.lifted) >= next.min(every)
    }

    /// Whether the number on it is another now than the one that was lifted.
    fn changed(&self, m: &Mat, at: (i32, i32), p: &Place, now: Instant) -> bool {
        let (Some(there), Some(notice)) = (number(self.there.which, p), &self.notice) else { return false };
        now.duration_since(self.lifted) >= EVERY && notice.off(m, at, there) >= ANOTHER
    }
}

/// The messages that are there, from look to look.
#[derive(Default)]
pub struct Notices {
    kept: Vec<Kept>,
    row: hints::Row,
    hints: Option<Rc<Hints>>,
    unread: u32,
    ids: u32,
    /// Where something stood for longer than any message does: none, until a look finds nothing there.
    worn: Vec<(usize, usize)>,
}

impl Notices {
    /// The messages in this part of the picture (`room`), to be shown: each from the second look on that found it.
    pub fn look(&mut self, m: &Mat, at: (i32, i32), p: &Place, now: Instant) -> Vec<Rc<Notice>> {
        if m.c < 3 || m.w == 0 || m.h == 0 {
            return vec![];
        }
        // (each with whether this picture shows its plate)
        let mut found: Vec<(There, bool)> = find(m, at, p).into_iter().map(|f| (f, true)).collect();
        self.worn.retain(|w| found.iter().any(|(f, _)| f.which == *w));
        found.retain(|(f, _)| !self.worn.contains(&f.which));
        // (one that is there already still stands where its words and pictures are as they were, whatever is behind it now)
        for b in &self.kept {
            if !found.iter().any(|(f, _)| f.which == b.there.which) && b.notice.is_some() && now.duration_since(b.seen) < UNSEEN && stands(&b.probe, m, at) {
                found.push((b.there, false));
            }
        }
        // Which of those that were there each of them is: the one whose words and pictures it has, wherever that stood (a new
        // invitation comes in at the top, and the others go down under it, and to the side beside a large one; when one is
        // answered those under it go up). What stands where one has just stood, with other words, is the next, in its place.
        let mut pairs: Vec<(f32, usize, usize)> = vec![];
        for (i, (f, _)) in found.iter().enumerate() {
            for (j, b) in self.kept.iter().enumerate().filter(|(_, b)| b.there.which.0 == f.which.0) {
                let (here, from, to) = (b.there.which == f.which, plate(b.there.which.0, b.there.which.1, p), plate(f.which.0, f.which.1, p));
                let is = if b.notice.is_none() { f32::from(u8::from(here)) } else { like(&b.probe, m, at, ((to.0 - from.0).round() as i32, (to.1 - from.1).round() as i32)) };
                if is >= MOVED {
                    pairs.push((if here { 1.0 + is } else { is }, i, j));
                } else if here && b.missed < 2 {
                    pairs.push((0.0, i, j));
                }
            }
        }
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut was: Vec<Option<usize>> = vec![None; found.len()];
        for (_, i, j) in pairs {
            if was[i].is_none() && !was.contains(&Some(j)) {
                was[i] = Some(j);
            }
        }
        let mut before: Vec<Option<Kept>> = std::mem::take(&mut self.kept).into_iter().map(Some).collect();
        for ((there, seen), was) in found.into_iter().zip(was) {
            let which = there.which;
            let Some(mut b) = was.and_then(|j| before[j].take()) else {
                self.ids += 1;
                self.kept.push(Kept { id: self.ids, there, first: now, seen: now, found: now, notice: None, sign: Sign::default(), probe: vec![], lifted: now, again: 0, missed: 0 });
                continue;
            };
            let form = &FORMS[which.0];
            if form.lasts.is_some_and(|t| now.duration_since(b.first) > t) {
                self.worn.push(which);
                continue;
            }
            (b.missed, b.found) = (0, now);
            // (lifted again only where its plate is seen: else what is the world's now would be taken for its words)
            if seen {
                b.seen = now;
            }
            // (at once where it moved, or where what was on it is not there any more: the next one took its place)
            let moved = b.there.which != which;
            let other = moved || now.duration_since(b.lifted) >= AGAIN[0] && b.probe.len() > 40 && !stands(&b.probe, m, at);
            let changed = seen && !other && b.changed(m, at, p, now);
            if seen
                && (other || changed || b.due(now))
                && now > b.first
                && let Some((notice, sign, probe)) = lift(m, at, p, &there, b.id)
            {
                b.again = if other || b.notice.is_none() { 0 } else { b.again + 1 };
                b.lifted = now;
                // (each time while it may still be coming in, and where something on it runs)
                if b.again <= AGAIN.len() || form.runs || changed || b.sign.differs(&sign) {
                    b.notice = Some(Rc::new(Notice { hints: b.notice.as_ref().filter(|_| !moved).and_then(|n| n.hints.clone()), ..notice }));
                    b.sign = sign;
                }
                b.probe = probe;
                b.there = there;
            }
            self.kept.push(b);
        }
        // (one that this look did not find is remembered for a while)
        for mut b in before.into_iter().flatten() {
            b.missed += 1;
            if b.notice.is_some() && now.duration_since(b.found) < MOVES {
                self.kept.push(b);
            }
        }
        self.kept.sort_by_key(|b| b.there.which);
        self.read_hints(m, at, p);
        self.kept.iter().filter(|b| b.missed == 0).filter_map(|b| b.notice.clone()).collect()
    }

    /// The hints under the lowest message, looked at at every look: they are others as soon as the player takes another
    /// device, and a ring fills round a button that is held.
    fn read_hints(&mut self, m: &Mat, at: (i32, i32), p: &Place) {
        let down = |i: &usize| low(self.kept[*i].there.which);
        let lowest = (0..self.kept.len()).filter(|i| self.kept[*i].missed == 0 && self.kept[*i].notice.is_some()).max_by(|a, b| down(a).total_cmp(&down(b)));
        let Some(lowest) = lowest else {
            if !self.any() {
                (self.hints, self.unread, self.row) = (None, 0, hints::Row::default());
            }
            return;
        };
        let (n, down) = self.kept[lowest].there.which;
        if let Some(under) = FORMS[n].hints {
            let whole = (FORMS[n].said < 1.0).then(|| all_said(m, at, corner(n, down, p), under, p.k, FORMS[n].said));
            let (m, at) = whole.as_ref().map_or((m, at), |(m, at)| (m, *at));
            match self.row.look(m, at, p, corner(n, down, p), under) {
                Some(read) => (self.hints, self.unread) = (Some(read), 0),
                None => {
                    self.unread += 1;
                    if self.unread > 2 {
                        self.hints = None;
                    }
                }
            }
        } else {
            self.hints = None;
        }
        for (i, b) in self.kept.iter_mut().enumerate().filter(|(_, b)| b.missed == 0) {
            let hints = self.hints.clone().filter(|_| i == lowest);
            if let Some(notice) = &mut b.notice
                && notice.hints.as_ref().map(Rc::as_ptr) != hints.as_ref().map(Rc::as_ptr)
            {
                *notice = Rc::new(Notice { hints, ..(**notice).clone() });
            }
        }
    }

    /// Whether looks have to come fast: a button under a message has the ring of one that is held.
    pub fn ring(&self) -> bool {
        self.waits() || self.hints.as_ref().is_some_and(|h| h.ring.is_some())
    }

    /// Whether a look at the very same picture would say more: a message was found once only.
    pub fn waits(&self) -> bool {
        self.kept.iter().any(|b| b.notice.is_none())
    }

    /// Whether any is there, found once or lifted; or was one look ago.
    pub fn any(&self) -> bool {
        self.kept.iter().any(|b| b.missed < 2)
    }

    /// Where something to use is there (or was one look ago), which the game's rows stand under: how far down the game's
    /// picture the lowest of them reaches.
    pub fn to_use(&self, p: &Place) -> Option<f64> {
        let there = self.kept.iter().filter(|b| b.missed < 2 && FORMS[b.there.which.0].kind == Kind::Use);
        there.map(|b| plate(b.there.which.0, b.there.which.1, p).3).reduce(f64::max)
    }

    pub fn clear(&mut self) {
        *self = Notices { ids: self.ids, ..Notices::default() };
    }
}

/// How long a message that one look did not find is still shown.
const MISSED: Duration = Duration::from_millis(120);
/// How long the ring round a button that is held takes to fill (seconds).
const FILLS: f64 = 0.30;

struct Showing {
    notice: Rc<Notice>,
    /// Its number, for stage.rs.
    id: u32,
    /// How strongly it shows, how far from its place, how strongly its hints show of that, and how far their ring is.
    strong: f32,
    off: (f64, f64),
    hints: f32,
    ring: f64,
    missed: Option<Instant>,
    gone: bool,
    /// How far the others have made room for it at the picture's edge (0 to 1): with it, as it comes and goes.
    there: f64,
    /// It and its hints at the size they are wanted at.
    sized: (Sized<Vec<u8>>, Sized<Hints>),
}

/// The messages on the screen: they come, move and go evenly between looks.
#[derive(Default)]
pub struct Shown {
    all: Vec<Showing>,
    changed: bool,
    /// Those that have gone and whose room the others are still taking.
    left: Leaving,
}

impl Showing {
    /// What of it has to be on the screen, from the corner of the rows' list on, so many times as large.
    fn box_of(&self, p: &Place, by: f64) -> Bounds {
        let (n, down) = (&self.notice, self.off.1 - p.top);
        let (left, right) = (f64::from(n.at.0) - p.left, f64::from(n.at.0) + n.size.0 as f64 - p.left);
        let foot = (f64::from(n.at.1) + n.size.1 as f64).max(n.foot);
        (left * by, (f64::from(n.at.1) + down) * by, right * by, (foot + down) * by)
    }
}

impl Shown {
    /// What a look found.
    pub fn found(&mut self, notices: &[Rc<Notice>], now: Instant) {
        // (those that come first of all come up where they stand)
        let (mut taken, first) = (vec![false; self.all.len()], self.all.is_empty());
        for notice in notices {
            let ring = notice.hints.as_ref().and_then(|h| h.ring).unwrap_or(0.0);
            // (one that was going is taken up again where it is: the same, or the next of its kind at its place)
            let place = |s: &Showing| s.gone && s.notice.kind == notice.kind && (s.notice.plate.1 - notice.plate.1).abs() < 8.0;
            let free = || (0..taken.len()).filter(|i| !taken[*i]);
            let Some(i) = free().find(|i| self.all[*i].notice.id == notice.id).or_else(|| free().find(|i| place(&self.all[*i]))) else {
                self.all.push(Showing { notice: notice.clone(), id: another(), strong: 0.0, off: (0.0, 0.0), hints: 1.0, ring, missed: None, gone: false, there: if first { 1.0 } else { 0.0 }, sized: Default::default() });
                self.changed = true;
                continue;
            };
            taken[i] = true;
            let s = &mut self.all[i];
            self.changed |= s.gone;
            (s.missed, s.gone) = (None, false);
            if !Rc::ptr_eq(&s.notice, notice) {
                // (it goes on from where it is drawn)
                s.off = (s.off.0 + s.notice.plate.0 - notice.plate.0, s.off.1 + s.notice.plate.1 - notice.plate.1);
                if s.notice.hints.is_none() {
                    s.hints = 0.0;
                }
                if ring == 0.0 || !(0.0..0.2).contains(&(s.ring - ring)) {
                    s.ring = ring;
                }
                // (the next of its kind, where that one was)
                if s.notice.id != notice.id {
                    s.id = another();
                }
                s.notice = notice.clone();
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
            let (was, to) = ((s.strong, s.off, s.there), if s.gone { 0.0 } else { 1.0 });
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
            if let Some(hints) = &s.notice.hints {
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
                left.take(s.box_of(&Place { k: 1.0, left: 0.0, top: 0.0 }, 1.0), s.there);
            }
            !out
        });
        changed | (self.all.len() != before)
    }

    /// Each of them as stage.rs shows it, from the first to the last.
    pub fn tells(&self, p: &Place) -> Vec<Told> {
        // (from one plate's foot to the next one's top)
        const NEXT: f64 = 40.0;
        let of = |s: &Showing| {
            let (n, top) = (&s.notice, s.notice.plate.1);
            let (left, right) = (f64::from(n.at.0) - p.left, f64::from(n.at.0) + n.size.0 as f64 - p.left);
            let (over, foot) = (f64::from(n.at.1) - top, f64::from(n.at.1) + n.size.1 as f64 - top);
            let (hint, ring) = (if n.hints.is_some() { s.hints } else { 0.0 }, s.ring);
            Told {
                id: s.id,
                turn: 0,
                live: !s.gone,
                fades: false,
                sure: true,
                missed: false,
                face: Face::Flat(n.rgba.clone()),
                at: n.at,
                size: n.size,
                most: 1.0,
                hints: n.hints.clone(),
                hint,
                ring,
                from: (p.left, top),
                seen: (left, over, right, foot.max(n.foot - top)),
                own: (right - left, foot - over),
                next: foot.max(n.plate.3 - top) + NEXT * p.k,
            }
        };
        self.all.iter().map(of).collect()
    }

    /// Where each message that is shown lies in the game's picture (left, top, right, foot), whatever covers it there: one
    /// that is going too, until it is gone.
    pub fn boxes(&self) -> Vec<(i32, i32, i32, i32)> {
        self.all.iter().map(|s| s.notice.plate).map(|b| (b.0.floor() as i32, b.1.floor() as i32, b.2.ceil() as i32, b.3.ceil() as i32)).collect()
    }

    /// What of them has to be on the screen, from the corner of the rows' list on, so many times as large (left, top, right, foot;
    /// pixels): each as it stands across, its plate with what sticks out of it, and the room of the hints under it, also while
    /// they can't be read: it does not go up and down with them.
    pub fn seen(&self, p: &Place, by: f64) -> Option<Bounds> {
        holds(self.all.iter().map(|s| (s.box_of(p, by), s.there)).chain(self.left.boxes(p, by)))
    }

    /// Where each of them is, from the list's corner on, and how strongly it shows.
    #[cfg(test)]
    pub fn each(&self, p: &Place, by: f64) -> Vec<(Bounds, f32)> {
        self.all.iter().map(|s| (s.box_of(p, by), s.strong)).collect()
    }

    /// The messages as they show now, drawn there.
    pub fn drawn(&self, p: &Place, goes: Goes) -> Option<Drawing> {
        let mut canvas = Canvas::new(p, goes);
        for s in &self.all {
            let by = s.strong.min(1.0);
            canvas.put(Pixels::As(&s.notice.rgba), s.notice.at, s.notice.size, Some((&s.notice.rgba, &s.sized.0)), s.off, by);
            if let Some(hints) = &s.notice.hints {
                let (pixels, kept) = if hints.ring.is_some() { (Pixels::Own(hints.with_ring(s.ring)), None) } else { (Pixels::As(&hints.rgba), Some((hints, &s.sized.1))) };
                canvas.put(pixels, hints.at, hints.size, kept, s.off, by * s.hints);
            }
        }
        // (from the corner of `room`, so that the window stands still while they come and go)
        let (x0, y0, wide, high) = room(p);
        canvas.done((f64::from(x0), f64::from(y0)), false, (f64::from(wide), f64::from(high)))
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    /// How many cards for using something are shown, where nothing else is: rows may be there with them.
    pub fn to_use(&self) -> usize {
        if self.all.iter().all(|s| s.notice.kind == Kind::Use) { self.all.len() } else { 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn clear(&mut self) {
        self.all.clear();
        self.changed = true;
    }
}

/// How long a line of the sample's words may be (units).
pub const SAMPLE_WORDS: f64 = 590.0;

/// A message of our own making, as large as a friend's coming online: for the player to drag to where they are to stand.
/// Two lines of words (how much of each pixel they cover, 0 to 255, `w` x `h`), no longer than `SAMPLE_WORDS`.
pub fn sample(p: &Place, say: [(&[u8], usize, usize); 2]) -> Drawing {
    let (form, k, (left, top)) = (&FORMS[0], p.k, corner(0, 0, p));
    let q = form.plate;
    let at = ((left + q.0 * k).floor() as i32 - 1, (top + q.1 * k).floor() as i32 - 1);
    let size = (((q.2 - q.0) * k).ceil() as usize + 3, ((q.3 - q.1) * k).ceil() as usize + 3);
    let mut rgba = vec![0u8; size.0 * size.1 * 4];
    for y in 0..size.1 {
        for x in 0..size.0 {
            let (u, v) = ((f64::from(at.0) + x as f64 + 0.5 - left) / k, (f64::from(at.1) + y as f64 + 0.5 - top) / k);
            let mut o = [0f32; 4];
            let mut over = |c: [f32; 3], a: f32| {
                (0..3).for_each(|n| o[n] = o[n] * (1.0 - a) + c[n] * a);
                o[3] = o[3] * (1.0 - a) + a;
            };
            let deep = -outside_box(u, v, q, form.round);
            over(DARK, DARK_COVERS * (deep * k + 0.5).clamp(0.0, 1.0) as f32);
            // (a pale face in the place of the friend's picture)
            for (r, c) in [(77.0, [98.0, 106.0, 132.0]), (70.0, [60.0, 67.0, 87.0]), (30.0, [98.0, 106.0, 132.0])] {
                over(c, (-Solid::Disc(96.0, 96.0, r).outside(u, v) * k + 0.5).clamp(0.0, 1.0) as f32);
            }
            for (n, (text, w, h)) in say.iter().enumerate() {
                let (tx, ty) = (left + 206.0 * k - f64::from(at.0), top + [66.0, 126.0][n] * k - f64::from(at.1) - *h as f64 / 2.0);
                let (tx, ty) = (x as i32 - tx.round() as i32, y as i32 - ty.round() as i32);
                if tx >= 0 && ty >= 0 && (tx as usize) < *w && (ty as usize) < *h {
                    over([243.0, 245.0, 255.0], f32::from(text[ty as usize * w + tx as usize]) / 255.0);
                }
            }
            rgba[(y * size.0 + x) * 4..][..4].copy_from_slice(&[byte(o[0]), byte(o[1]), byte(o[2]), byte(o[3] * 255.0)]);
        }
    }
    // (with the room of the hints that are under every one of them)
    let seen = (left + q.0 * k, top + q.1 * k, left + q.2 * k, foot(0, 0, p));
    Drawing { rgba, size, at, seen }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::cards::tests::{crop, read_png};
    use crate::rows::tests::{mat, meadow, put_with, world};
    use crate::rows::write_png;

    const SIZES: [(i32, i32); 7] = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160), (1920, 1200), (3440, 1440)];

    /// The look and the share of its time left that `put` draws a message with.
    fn drawn(n: usize, which: u32) -> (usize, f64) {
        (which as usize % FORMS[n].looks, if FORMS[n].runs { [0.62, 0.93, 0.34, 0.21, 0.78][which as usize % 5] } else { 1.0 })
    }

    /// A message as the game draws it, put on a picture: its plate with the line and the soft shadow, its solid parts (two
    /// colours each), its signs, and words (bars). `strong` of 1, moved by so many units. What the words are, how the plate
    /// looks and how much time is left is told by `which`.
    #[allow(clippy::too_many_arguments)]
    pub fn put(pic: &mut [f32], size: (usize, usize), p: &Place, n: usize, down: usize, strong: f32, slid: (f64, f64), which: u32) {
        put_so(pic, size, p, &There { which: (n, down), look: drawn(n, which).0, left: drawn(n, which).1 }, strong, slid, which);
    }

    fn put_so(pic: &mut [f32], (w, h): (usize, usize), p: &Place, there: &There, strong: f32, slid: (f64, f64), which: u32) {
        let (n, down) = there.which;
        let (form, (left, top), k) = (&FORMS[n], corner(n, down, p), p.k);
        let (left, top) = (left + slid.0 * k, top + slid.1 * k);
        let q = form.plate;
        // (the large invitations: with a bar, and with light along their edge)
        let large = form.kind == Kind::Invite && form.steps == 1;
        // (words are dark on a light plate)
        let (middle, covers) = (form.paint)(0, (q.0 + q.2) / 2.0, (q.1 + q.3) / 2.0, 0.0);
        let ink = if middle.iter().sum::<f32>() > 384.0 * covers { [61.0, 61.0, 80.0] } else { WHITE };
        let words = match form.kind {
            Kind::Research => 135.0,
            Kind::Swap => 50.0,
            Kind::Evolve => 52.0,
            _ if large => 170.0,
            _ => 92.0,
        };
        let to = match form.kind {
            Kind::Friend => 700.0,
            Kind::Shot => 0.0,
            _ => 590.0,
        };
        // (each sign with a box round it: only there is asked how near its places are)
        let boxed = |q: &'static Mark| {
            let ((u0, v0), (u1, v1)) = q.inside.iter().fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(a, b), c| ((a.0.min(c.0), a.1.min(c.1)), (b.0.max(c.0), b.1.max(c.1))));
            (q, (u0 - 9.0, v0 - 9.0, u1 + 9.0, v1 + 9.0))
        };
        let marks: Vec<(&Mark, (f64, f64, f64, f64))> = form.marks.iter().map(boxed).collect();
        let more = form.more.as_ref().filter(|_| which % 2 == 1).map(|(s, q)| (s, boxed(q)));
        for y in ((top + (q.1 - 60.0) * k).max(0.0) as usize)..((top + (q.3 + 60.0) * k) as usize).min(h) {
            for x in ((left + (q.0 - 60.0) * k).max(0.0) as usize)..((left + (q.2 + 60.0) * k) as usize).min(w) {
                let (u, v) = ((x as f64 + 0.5 - left) / k, (y as f64 + 0.5 - top) / k);
                let c = &mut pic[(y * w + x) * 3..][..3];
                // (a colour that is already times its cover, and that)
                let mut lay = |col: [f32; 3], a: f32, on: f32| (0..3).for_each(|i| c[i] = c[i] * (1.0 - a * on * strong) + col[i] * on * strong);
                let on = |deep: f64| (deep * k + 0.5).clamp(0.0, 1.0) as f32;
                let deep = -outside_box(u, v, q, form.round);
                // (nothing of it is so far out but the button that closes it, and a label)
                if deep < -16.0 && more.iter().map(|(s, _)| *s).chain(form.solid).all(|s| s.outside(u, v) > 8.0) {
                    continue;
                }
                if deep < 0.0 {
                    lay([0.0; 3], (0.09 * (1.0 + deep / 16.0).max(0.0).powi(2)) as f32, 1.0 - on(deep));
                }
                let (colour, covers) = match form.kind {
                    // (its Aniimo's picture, on yellow)
                    Kind::Evolve if u < 300.0 && (u - 150.0).hypot(v - 90.0) < 70.0 => ([72.0, 96.0, 128.0], 0.80),
                    Kind::Evolve if u < 300.0 => ([203.0, 176.0, 88.0], 0.80),
                    _ => (form.paint)(there.look, u, v, there.left),
                };
                let own = if form.kind == Kind::Use { (colour.map(|c| (c / covers + 70.0).min(255.0)), 0.9) } else { (colour.map(|c| c / covers), covers) };
                let ((rim, by), line) = (form.line.unwrap_or(own), on(LINE - deep));
                lay([0, 1, 2].map(|i| colour[i] + (rim[i] * by - colour[i]) * line), covers + (by - covers) * line, on(deep));
                if large {
                    let glow = 0.7 * (1.0 - deep / 30.0).clamp(0.0, 1.0) * (0.5 + 0.5 * (u / 70.0 + v / 50.0).sin());
                    lay(form.light.map(|l| l * glow as f32), 0.0, on(deep));
                    if (33.0..1167.0).contains(&u) && (108.0..116.0).contains(&v) {
                        if u < 33.0 + 1134.0 * there.left { lay([110.0, 243.0, 255.0], 1.0, 1.0) } else { lay([51.0; 3], 0.2, 1.0) }
                    }
                }
                for (q, round, c, a) in form.thin {
                    lay(c.map(|c| c * a), *a, on(-outside_box(u, v, *q, *round)));
                }
                if form.kind == Kind::Shot {
                    lay(if ((u + v) / 40.0).sin() > 0.0 { [90.0, 140.0, 70.0] } else { [160.0, 170.0, 190.0] }, 1.0, on(deep - 7.5));
                }
                // (letters: upright strokes nine units wide, in words)
                let (cell, word) = (((u - 206.0) / 26.0).floor(), ((u - 206.0) / 182.0).floor());
                let stroke = u > 206.0 && u < to && (u - 206.0) - cell * 26.0 < 9.0 && (cell as i64 + word as i64 + i64::from(which)) % 7 != 0;
                if stroke && (v - words).abs() < 24.0 {
                    lay(ink, 1.0, 1.0);
                }
                let near = |all: &[(f64, f64)]| all.iter().map(|(a, b)| (u - a).hypot(v - b)).fold(f64::MAX, f64::min);
                let sign = |(q, b): &(&Mark, (f64, f64, f64, f64))| (b.0..b.2).contains(&u) && (b.1..b.3).contains(&v) && near(q.inside) < near(q.beside).min(9.0);
                if form.kind == Kind::Friend {
                    // (the speech bubble with its three dots)
                    let dot = [853.5, 876.5, 899.5].iter().map(|c| 6.5 - ((u - c) * (u - c) + (v - 94.0) * (v - 94.0)).sqrt()).fold(f64::MIN, f64::max);
                    lay(WHITE, 1.0, on(-outside_box(u, v, (828.0, 56.0, 922.0, 132.0), 33.0)) * (1.0 - on(dot)));
                } else {
                    // (what is part of a label comes with that)
                    let own = |q: &Mark| form.kind != Kind::Research && !form.solid.iter().any(|s| matches!(s, Solid::Label(_, _, c) if *c == q.colour));
                    marks.iter().filter(|q| own(q.0) && sign(q)).for_each(|q| lay(q.0.colour, 1.0, 1.0));
                }
                for s in form.solid {
                    // (a label, as long as one of three words makes it)
                    let s = &match *s {
                        Solid::Label((u0, v0, u1, v1), round, colour) => Solid::Label((u0 + f64::from(which % 3) * 0.2 * (u1 - u0), v0, u1, v1), round, colour),
                        _ => *s,
                    };
                    let two = match s {
                        Solid::Label(b, ..) if (v - (b.1 + b.3) / 2.0).abs() < 15.0 && u > b.0 + 30.0 && u < b.2 - 60.0 && (u / 12.0) as i32 % 2 == 0 => [197.0, 134.0, 0.0],
                        Solid::Label(_, _, colour) => *colour,
                        // (a button with a dark word)
                        Solid::Box(..) if (v - 90.0).abs() < 18.0 && (690.0..800.0).contains(&u) && (u / 12.0) as i32 % 2 == 0 => [61.0, 61.0, 80.0],
                        Solid::Box(..) => WHITE,
                        _ if form.kind == Kind::Shot => [245.0; 3],
                        // (the violet ring, and what the Aniimo in it hides of that)
                        _ if form.kind == Kind::Research && s.outside(u, v) > -30.0 && ((v - 88.0).atan2(u - 91.0) + f64::from(which)).sin() < 0.6 => [87.0, 88.0, 181.0],
                        _ if ((u + v * 2.0) / 37.0 + f64::from(which)).sin() > 0.0 => [210.0, 150.0, 90.0],
                        _ => [70.0, 120.0, 190.0],
                    };
                    lay(two, 1.0, on(-s.outside(u, v)));
                }
                if form.kind == Kind::Shot && sign(&marks[1]) {
                    lay(marks[1].0.colour, 1.0, 1.0);
                }
                if let Some((s, q)) = &more {
                    lay([48.8, 48.8, 64.0], 0.8, on(-s.outside(u, v)));
                    if sign(q) {
                        lay(q.0.colour, 1.0, 1.0);
                    }
                }
            }
        }
    }

    /// Every kind at every place that one of it can have by itself (as `put` takes them).
    pub fn all() -> Vec<(usize, usize)> {
        places().filter(|w| alone(*w)).collect()
    }

    fn part_of(m: &Mat, r: Rect) -> (Mat, (i32, i32)) {
        crop(m, r)
    }

    /// Only what the messages can lie on, and a little round it, of a picture; and the place as it is in that part.
    fn around(pic: &[f32], (w, h): (usize, usize), p: &Place) -> (Vec<f32>, (usize, usize), Place) {
        let r = p.boxed((-230.0, -330.0, 1300.0, 1180.0), 4);
        let ((x0, y0), (x1, y1)) = ((r.0.max(0) as usize, r.1.max(0) as usize), (((r.0 + r.2) as usize).min(w), ((r.1 + r.3) as usize).min(h)));
        let part = (y0..y1).flat_map(|y| pic[(y * w + x0) * 3..(y * w + x1) * 3].iter().copied()).collect();
        (part, (x1 - x0, y1 - y0), Place { k: p.k, left: p.left - x0 as f64, top: p.top - y0 as f64 })
    }

    /// What a message found has to be, for one that `put` drew.
    fn is_it(there: &There, (n, down): (usize, usize), which: u32) -> bool {
        let (look, left) = drawn(n, which);
        // (a gift's time is read off its bar alone)
        there.which == (n, down) && there.look == look && (FORMS[n].steps == 1 || FORMS[n].kind == Kind::Gift || (there.left - left).abs() < 0.04)
    }

    /// A look at the narrow part, and two at the whole.
    fn seen(m: &Mat, p: &Place, now: Instant) -> (bool, Vec<Rc<Notice>>) {
        let (narrow, at) = part_of(m, part(p));
        let glimpsed = glimpse(&narrow, at, p);
        let (whole, at) = part_of(m, room(p));
        let mut reader = Notices::default();
        reader.look(&whole, at, p, now);
        (glimpsed, reader.look(&whole, at, p, now + Duration::from_millis(50)))
    }

    /// How far a message made again, laid over the picture without it, is from the picture with it (levels, on average over
    /// its picture's box).
    fn off(f: &Notice, empty: &[f32], pic: &[f32], w: usize) -> f32 {
        let (mut sum, mut count) = (0.0, 0);
        for y in 0..f.size.1 {
            for x in 0..f.size.0 {
                let i = ((f.at.1 as usize + y) * w + f.at.0 as usize + x) * 3;
                let s = &f.rgba[(y * f.size.0 + x) * 4..][..4];
                for c in 0..3 {
                    sum += (empty[i + c] * (1.0 - f32::from(s[3]) / 255.0) + f32::from(s[c]) - pic[i + c].min(255.0)).abs();
                    count += 1;
                }
            }
        }
        sum / count as f32
    }

    #[test]
    fn a_message_is_found_and_made_again_at_every_size() {
        let now = Instant::now();
        for (s, (cw, ch)) in SIZES.into_iter().enumerate() {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            for (g, (ground, light)) in [(0, 110.0f32), (0, 190.0), (1, 0.0)].into_iter().enumerate() {
                let empty = if ground == 0 { world(w, h, light) } else { meadow(w, h, p.k, s as u32) };
                let (empty, (w, h), p) = around(&empty, (w, h), &p);
                // (at every place over one ground, over the others at those only where one may be alone)
                for (i, (n, down)) in places().enumerate().filter(|(_, w)| g == 0 || alone(*w)) {
                    let which = (s + g + i) as u32;
                    let mut pic = empty.clone();
                    put(&mut pic, (w, h), &p, n, down, 1.0, (0.0, 0.0), which);
                    let m = mat(&pic, w, h);
                    let (glimpsed, found) = seen(&m, &p, now);
                    let why = || format!("{:?} {n} {down} {which} at {cw}x{ch} on {ground} {light}: {:?}; {:?}", FORMS[n].kind, find(&m, (0, 0), &p), round(&m, n, corner(n, down, &p), p.k, 1));
                    assert!(glimpsed || !alone((n, down)), "not seen in the narrow part: {}", why());
                    assert_eq!(found.iter().map(|f| f.kind).collect::<Vec<_>>(), [FORMS[n].kind], "{}", why());
                    assert!(matches!(&find(&m, (0, 0), &p)[..], [t] if is_it(t, (n, down), which)), "{}", why());
                    // laid over the picture without it, it is the real one
                    let off = off(&found[0], &empty, &pic, w);
                    if let (true, Ok(out)) = (off >= 4.0, std::env::var("NOTICE_OUT")) {
                        sheet(&format!("{out}/off-{ch}-{n}-{down}-{which}.png"), &m, (0, 0), &found);
                    }
                    assert!(off < 4.0, "{off:.1} levels off: {}", why());
                }
            }
        }
    }

    #[test]
    fn a_world_without_a_message_has_none() {
        let now = Instant::now();
        for (cw, ch) in SIZES {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            for seed in 0..4 {
                for pic in [world(w, h, 40.0 + 50.0 * seed as f32), meadow(w, h, p.k, seed)] {
                    let (glimpsed, found) = seen(&mat(&pic, w, h), &p, now);
                    assert!(!glimpsed && found.is_empty(), "{cw}x{ch}, {seed}: {:?}", found.iter().map(|f| f.kind).collect::<Vec<_>>());
                }
            }
        }
    }

    #[test]
    fn rows_and_catches_are_none_of_them() {
        let now = Instant::now();
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            for light in [90.0, 170.0] {
                let mut pic = world(w, h, light);
                for n in 0..5 {
                    let mid = p.top + (56.2 + 136.0 * f64::from(n)) * p.k;
                    put_with(&mut pic, (w, h), &p, mid, [[81.0, 187.0, 255.0], [255.0, 198.0, 75.0]][n as usize % 2], &[(170.0, 400.0), (440.0, 600.0)], 1.0, 0.0, &[(0.0, 17.0)]);
                }
                let (_, found) = seen(&mat(&pic, w, h), &p, now);
                assert!(found.is_empty(), "rows at {cw}x{ch} on {light}: {:?}", found.iter().map(|f| f.kind).collect::<Vec<_>>());
                for (kind, many) in [(crate::cards::Kind::Single, 1), (crate::cards::Kind::Many, 8)] {
                    let mut pic = world(w, h, light);
                    crate::cards::tests::put(&mut pic, (w, h), &p, crate::cards::tests::Fake { kind, many, signs: 1, which: 4 }, 0.0, 1.0, 0.0);
                    let (_, found) = seen(&mat(&pic, w, h), &p, now);
                    assert!(found.is_empty(), "{kind:?} at {cw}x{ch} on {light}: {:?}", found.iter().map(|f| f.kind).collect::<Vec<_>>());
                }
            }
        }
    }

    /// Something to use stands together with rows, which come under it: both are read from the one picture, the card and
    /// nothing else here, and the rows there.
    #[test]
    fn a_card_and_the_rows_under_it() {
        let now = Instant::now();
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            for (cards, down) in [(1, 319.7), (2, 529.3)] {
                for light in [90.0, 170.0] {
                    let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
                    let (mut pic, (w, h), p) = around(&world(w, h, light), (w, h), &p);
                    (0..cards).for_each(|i| put(&mut pic, (w, h), &p, 4, i, 1.0, (0.0, 0.0), 3 + i as u32));
                    let mids: Vec<f64> = (0..3).map(|n| p.top + (down + 56.2 + 136.0 * f64::from(n)) * p.k).collect();
                    for (n, mid) in mids.iter().enumerate() {
                        put_with(&mut pic, (w, h), &p, *mid, [[81.0, 187.0, 255.0], [255.0, 198.0, 75.0]][n % 2], &[(170.0, 400.0), (440.0, 600.0)], 1.0, 0.0, &[(0.0, 17.0)]);
                    }
                    let m = mat(&pic, w, h);
                    let (glimpsed, found) = seen(&m, &p, now);
                    assert!(glimpsed && found.len() == cards && found.iter().all(|f| f.kind == Kind::Use), "{cards} at {cw}x{ch} on {light}: {glimpsed}, {:?}", found.iter().map(|f| f.kind).collect::<Vec<_>>());
                    let (whole, at) = part_of(&m, room(&p));
                    let bars = rows::bars(&whole, at, &p);
                    let read = bars.iter().filter(|b| mids.iter().any(|mid| (b.y - mid).abs() < 2.0) && rows::lift(&whole, at, &p, b, None).is_some()).count();
                    assert_eq!(read, 3, "rows under {cards} at {cw}x{ch} on {light}: {:?}", bars.iter().map(|b| (b.y - p.top) / p.k).collect::<Vec<_>>());
                }
            }
        }
    }

    /// Each comes and goes with the game's: not while it still slides or fades in, once it stands, and no longer once it
    /// fades; and it stays while the world behind it is as dark as its plate.
    #[test]
    fn it_is_shown_while_it_stands() {
        let (cw, ch) = (1920, 1080);
        let now = Instant::now();
        for n in 0..FORMS.len() {
            let look = |reader: &mut Notices, i: u64, light: f32, message: Option<(f32, f64)>| {
                let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
                let (mut pic, (w, h), p) = around(&world(w, h, light), (w, h), &p);
                if let Some((strong, slid)) = message {
                    put(&mut pic, (w, h), &p, n, 0, strong, (slid, 0.0), 3);
                }
                let (m, at) = part_of(&mat(&pic, w, h), room(&p));
                reader.look(&m, at, &p, now + Duration::from_millis(50 * i)).len()
            };
            let mut reader = Notices::default();
            assert_eq!(look(&mut reader, 0, 150.0, None), 0, "{n}");
            assert_eq!(look(&mut reader, 1, 150.0, Some((0.3, -160.0))), 0, "{n}");
            assert_eq!(look(&mut reader, 2, 150.0, Some((0.7, -60.0))), 0, "{n}");
            assert_eq!(look(&mut reader, 3, 150.0, Some((1.0, 0.0))), 0, "{n}: found once");
            assert_eq!(look(&mut reader, 4, 150.0, Some((1.0, 0.0))), 1, "{n}");
            assert_eq!(look(&mut reader, 5, 30.0, Some((1.0, 0.0))), 1, "{n}: before a dark world");
            assert_eq!(look(&mut reader, 6, 150.0, Some((1.0, 0.0))), 1, "{n}");
            assert_eq!(look(&mut reader, 7, 150.0, Some((0.5, 0.0))), 0, "{n}");
            assert_eq!(look(&mut reader, 8, 150.0, None), 0, "{n}");
            assert!(!reader.any(), "{n}");
        }
    }

    /// A message that goes fades out on the screen: until it is gone it has its place, and one that comes there meanwhile (the
    /// same again after a pause, or the next friend's) is taken up as it stands.
    #[test]
    fn one_that_goes_fades_and_is_taken_up_again() {
        let (p, start, ms) = (Place::of(1920, 1080), Instant::now(), Duration::from_millis);
        let of = |id: u32, down: f64| {
            let q = FORMS[0].plate;
            let plate = (100.0 + q.0 * p.k, down + q.1 * p.k, 100.0 + q.2 * p.k, down + q.3 * p.k);
            Rc::new(Notice { kind: FORMS[0].kind, at: (60, down as i32), size: (40, 40), rgba: Rc::new(vec![128; 6400]), hints: None, plate, foot: plate.3, id })
        };
        let mut shown = Shown::default();
        shown.found(&[of(1, 600.0)], start);
        (0..30).for_each(|_| { shown.step(0.02, 0.05); });
        shown.go();
        shown.step(0.02, 0.05);
        assert!(shown.len() == 1 && shown.boxes().len() == 1, "it fades where it was");
        let strong = shown.all[0].strong;
        assert!((0.3..1.0).contains(&strong));
        shown.found(&[of(1, 600.0)], start + ms(700));
        assert!(shown.len() == 1 && !shown.all[0].gone && shown.all[0].strong == strong, "the same again");
        shown.go();
        shown.step(0.02, 0.05);
        shown.found(&[of(2, 600.0)], start + ms(740));
        assert!(shown.len() == 1 && shown.all[0].notice.id == 2, "the next at its place");
        shown.go();
        shown.step(0.02, 0.05);
        shown.found(&[of(3, 693.0)], start + ms(780));
        assert_eq!(shown.len(), 2, "one at the other place is another");
        shown.go();
        (0..60).for_each(|_| { shown.step(0.02, 0.05); });
        assert!(shown.is_empty() && shown.boxes().is_empty());
    }

    /// Something that stands for far longer than any message does is none, for as long as it stays. But what waits for the
    /// player waits as long as they let it.
    #[test]
    fn what_never_goes_is_none() {
        let (w, h) = (1920usize, 1080usize);
        let (p, start) = (Place::of(w as i32, h as i32), Instant::now());
        let bare: Vec<f32> = (0..w * h * 3).map(|i| 70.0 + ((i / 3 % w) / 40 % 3) as f32 * 12.0).collect();
        for n in 0..FORMS.len() {
            let mut pic = bare.clone();
            put(&mut pic, (w, h), &p, n, 0, 1.0, (0.0, 0.0), 1);
            let ((with, at), (without, _)) = (part_of(&mat(&pic, w, h), room(&p)), part_of(&mat(&bare, w, h), room(&p)));
            let mut reader = Notices::default();
            let mut look = |m: &Mat, s: f64| reader.look(m, at, &p, start + Duration::from_secs_f64(s)).len();
            assert_eq!((look(&with, 0.0), look(&with, 0.1)), (0, 1), "{n}");
            assert!((1..58).all(|s| look(&with, 0.1 + f64::from(s) * 0.5) == 1), "{n}: as long as a message may stand");
            let after = usize::from(FORMS[n].lasts.is_none());
            assert!((62..90).all(|s| look(&with, 0.1 + f64::from(s) * 0.5) == after), "{n}: and longer");
            assert_eq!((look(&without, 46.0), look(&with, 47.0), look(&with, 47.1)), (0, 0, 1), "{n}: the next one there is one again");
        }
    }

    /// The time that is left is read off a small invitation and off a gift, to the pixel; and what runs on a message is shown running: a new
    /// picture at least every six tenths of a second, of one and the same message.
    #[test]
    fn what_runs_on_a_message_is_shown_running() {
        let gift = FORMS.iter().position(|f| f.kind == Kind::Gift).unwrap();
        for (n, cw, ch) in [(1, 1280, 720), (1, 1920, 1080), (1, 3840, 2160), (2, 1920, 1080), (3, 1920, 1080), (gift, 1280, 720), (gift, 1920, 1080), (gift, 3840, 2160)] {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            let (bare, (w, h), p) = around(&meadow(w, h, p.k, 5), (w, h), &p);
            let (mut reader, start) = (Notices::default(), Instant::now());
            let (mut last, mut since, mut id, mut new) = (None::<Rc<Notice>>, 0, 0, 0);
            for i in 0..40 {
                let left = 0.9 - if n == gift { 0.011 } else { 0.016 } * f64::from(i);
                let mut pic = bare.clone();
                put_so(&mut pic, (w, h), &p, &There { which: (n, 0), look: 0, left }, 1.0, (0.0, 0.0), 2);
                let (m, at) = part_of(&mat(&pic, w, h), room(&p));
                let found = reader.look(&m, at, &p, start + Duration::from_millis(100 * i as u64));
                if FORMS[n].steps > 1 {
                    let (form, here) = (&FORMS[n], (corner(n, 0, &p).0 - f64::from(at.0), corner(n, 0, &p).1 - f64::from(at.1)));
                    let about = find(&m, at, &p)[0].left;
                    let read = time_left(&m, form, here, p.k, about);
                    // (a gift's bar shows less against the plate than the blue of an invitation)
                    assert!((read - left).abs() * form.ends.1 * p.k < if n == gift { 2.6 } else { 1.6 }, "{ch} {n}: {read:.4} of {left:.4} left, about {about:.3}");
                }
                if i == 0 {
                    continue;
                }
                assert_eq!(found.len(), 1, "{ch} {n} {i}");
                if last.as_ref().is_none_or(|l| !Rc::ptr_eq(&l.rgba, &found[0].rgba)) {
                    (since, new) = (0, new + 1);
                    let off = off(&found[0], &bare, &pic, w);
                    if let (true, Ok(out)) = (off >= 4.0, std::env::var("NOTICE_OUT")) {
                        sheet(&format!("{out}/off-{ch}-{n}-runs-{i}.png"), &m, at, &found);
                    }
                    assert!(off < 4.0, "{ch} {n} {i}: {off:.1} levels off");
                }
                since += 100;
                assert!(since <= 600, "{ch} {n} {i}: the same picture for {since} ms");
                assert!(id == 0 || id == found[0].id, "{ch} {n} {i}: another message");
                id = found[0].id;
                last = Some(found[0].clone());
            }
            assert!((6..24).contains(&new), "{ch} {n}: {new} pictures");
        }
    }

    /// One with something to use is made again a few times, as long as it may still be coming in; then only when its number is
    /// another (one more of it came into the bag), and at once. The world behind it is another at every look.
    #[test]
    fn a_standing_card_is_made_again_when_something_on_it_changes() {
        let n = FORMS.iter().position(|f| f.kind == Kind::Use).unwrap();
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let (whole, start) = (Place::of(cw, ch), Instant::now());
            let p = around(&world(cw as usize, ch as usize, 90.0), (cw as usize, ch as usize), &whole).2;
            // (a figure's stroke, nine units wide)
            let ((x0, y0), (x1, y1)) = [(170.0, 112.0), (179.0, 142.0)].map(|(u, v)| ((corner(n, 0, &p).0 + u * p.k).round() as i32, (corner(n, 0, &p).1 + v * p.k).round() as i32)).into();
            let on = |light: f32, stroke: bool| {
                let (mut pic, (w, h), p) = around(&world(cw as usize, ch as usize, light), (cw as usize, ch as usize), &whole);
                put(&mut pic, (w, h), &p, n, 0, 1.0, (0.0, 0.0), 3);
                for y in (y0..y1).filter(|_| stroke) {
                    pic[(y as usize * w + x0 as usize) * 3..(y as usize * w + x1 as usize) * 3].fill(255.0);
                }
                part_of(&mat(&pic, w, h), room(&p))
            };
            let looks = [90.0, 190.0, 60.0, 140.0].map(|light| [on(light, false), on(light, true)]);
            let (mut reader, mut made, mut seen_at) = (Notices::default(), vec![], None);
            for i in 0..60u32 {
                let (m, at) = &looks[i as usize % 4][usize::from(i >= 34)];
                let found = reader.look(m, *at, &p, start + Duration::from_millis(125 * u64::from(i)));
                assert_eq!(found.len(), usize::from(i > 0), "{ch} {i}");
                if reader.kept[0].lifted == start + Duration::from_millis(125 * u64::from(i)) && i > 0 {
                    made.push(i);
                }
                let white = |f: &Rc<Notice>| {
                    let i = ((y0 + y1) / 2 - f.at.1) as usize * f.size.0 + ((x0 + x1) / 2 - f.at.0) as usize;
                    f.rgba[i * 4..][..4].iter().all(|c| *c > 235)
                };
                if seen_at.is_none() && found.first().is_some_and(white) {
                    seen_at = Some(i);
                }
            }
            assert!(made.iter().filter(|i| **i < 34).count() == 5 && made.iter().all(|i| *i < 14 || *i >= 34), "{ch}: made again at {made:?}");
            assert_eq!(seen_at, Some(34), "{ch}: {made:?}");
            assert!(made.iter().filter(|i| **i >= 34).count() < 3, "{ch}: {made:?}");
        }
    }

    /// Invitations stand in one list: a new one comes in at the top, those that were there go down under it, and a small one to
    /// the side while there is a large one; when one is answered those under it go up. Each stays the one it is.
    #[test]
    fn the_invitations_go_down_and_up() {
        let (cw, ch) = (1920, 1080);
        let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
        let (bare, (w, h), p) = around(&world(w, h, 120.0), (w, h), &p);
        let (mut reader, start) = (Notices::default(), Instant::now());
        // (each as its kind, its place and its words; what comes back: which message stands where, and whether all of them look
        // as they do in the picture)
        let mut look = |i: u64, all: &[(usize, usize, u32)]| {
            let mut pic = bare.clone();
            all.iter().for_each(|(n, down, which)| put(&mut pic, (w, h), &p, *n, *down, 1.0, (0.0, 0.0), *which));
            let (m, at) = part_of(&mat(&pic, w, h), room(&p));
            let found = reader.look(&m, at, &p, start + Duration::from_millis(100 * i));
            let good = found.iter().all(|f| off(f, &bare, &pic, w) < 4.0);
            (found.iter().map(|f| (f.id, f.plate.0.round() as i32, f.plate.1.round() as i32)).collect::<Vec<_>>(), good)
        };
        let is = |id: u32, n: usize, down: usize| (id, plate(n, down, &p).0.round() as i32, plate(n, down, &p).1.round() as i32);
        assert!(look(0, &[(1, 0, 1)]).0.is_empty());
        assert_eq!(look(1, &[(1, 0, 1)]), (vec![is(1, 1, 0)], true));
        // a large one comes: the small one goes down, and to the side (on the way it is at none of its places)
        assert!((2..5).all(|i| look(i, &[]).0.is_empty()));
        assert_eq!(look(5, &[(2, 0, 2), (1, 4, 1)]), (vec![is(1, 1, 4)], true), "it has moved");
        assert_eq!(look(6, &[(2, 0, 2), (1, 4, 1)]), (vec![is(1, 1, 4), is(2, 2, 0)], true));
        // and another small one over both
        look(7, &[(1, 1, 3), (2, 1, 2), (1, 6, 1)]);
        assert_eq!(look(8, &[(1, 1, 3), (2, 1, 2), (1, 6, 1)]), (vec![is(3, 1, 1), is(1, 1, 6), is(2, 2, 1)], true));
        // the lowest is answered: the others stay. Then the one at the top is: the large one goes up
        assert_eq!(look(9, &[(1, 1, 3), (2, 1, 2)]), (vec![is(3, 1, 1), is(2, 2, 1)], true));
        look(10, &[]);
        assert_eq!(look(11, &[(2, 0, 2)]), (vec![is(2, 2, 0)], true));
        // another at the very same place: soon its words are there
        look(12, &[(2, 0, 4)]);
        assert!((16..20).all(|i| look(i, &[(2, 0, 4)]).1), "the next one's words");
    }

    /// On calm worlds from dark to bright and on meadows: whether each is found, and not without a message.
    #[test]
    fn it_is_found_before_any_world() {
        let (mut missed, mut all) = (vec![], 0);
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160)] {
            let (p, w, h) = (Place::of(cw, ch), cw as usize, ch as usize);
            let worlds = [15.0f32, 40.0, 60.0, 80.0, 110.0, 150.0, 190.0, 230.0].map(|l| (format!("calm {l}"), world(w, h, l))).into_iter();
            for (g, (name, empty)) in worlds.chain((0..12).map(|s| (format!("meadow {s}"), meadow(w, h, p.k, s)))).enumerate() {
                let (empty, (w, h), p) = around(&empty, (w, h), &p);
                let look = |m: &Mat| {
                    let ((narrow, at), (whole, by)) = (crop(m, part(&p)), crop(m, room(&p)));
                    (glimpse(&narrow, at, &p), find(&whole, by, &p))
                };
                let (glimpsed, found) = look(&mat(&empty, w, h));
                assert!(found.is_empty(), "{ch} {name}: found {found:?} without one");
                if glimpsed {
                    println!("{ch} {name}: glimpsed without one");
                }
                for (i, (n, down)) in places().enumerate().filter(|(_, w)| ch == 1080 || alone(*w)) {
                    let (mut pic, which) = (empty.clone(), (g + i) as u32);
                    put(&mut pic, (w, h), &p, n, down, 1.0, (0.0, 0.0), which);
                    let m = mat(&pic, w, h);
                    let (glimpsed, found) = look(&m);
                    all += 1;
                    if !glimpsed && alone((n, down)) || !matches!(&found[..], [t] if is_it(t, (n, down), which)) {
                        missed.push(format!("{ch} {name} {:?} {n} {down} {which}: glimpsed {glimpsed}, found {found:?}; {:?}", FORMS[n].kind, round(&m, n, corner(n, down, &p), p.k, 1)));
                    }
                }
            }
        }
        println!("{} of {all} missed", missed.len());
        missed.iter().for_each(|m| println!("  {m}"));
        assert!(missed.len() * 100 <= all, "{} missed", missed.len());
    }

    /// Pictures of the game, whole or a part of one: folders after one another (`NOTICE_NONE`, with none of these messages in
    /// them; each `folder|WxH|x,y`: the size of the whole picture, and where the part begins). Told: what is wrongly found,
    /// what of messages painted on them (on every `NOTICE_EVERY`-th) is found, and how long a look takes; into `NOTICE_OUT` a
    /// sheet of some that were found.
    #[test]
    #[ignore]
    fn notices_in_pictures_by_hand() {
        let out = std::env::var("NOTICE_OUT").ok();
        let (mut looks, mut took, mut glanced, mut glimpsed, mut wrong) = (0u32, 0.0, 0.0, 0u32, 0u32);
        let mut near: Vec<(f64, String, String, u32)> = vec![];
        let mut lifted = vec![];
        let mut painted: std::collections::BTreeMap<(String, String), [u32; 4]> = Default::default();
        // (of each kind at each place, without a message there: how often it is glimpsed, at least one of its signs seen, all
        // of them; and how often no more than 40, 50 and 60 in a hundred of its outline are wrong)
        let mut bare_of: std::collections::BTreeMap<(usize, usize), [u32; 6]> = Default::default();
        for set in std::env::var("NOTICE_NONE").unwrap_or_default().split(';').filter(|s| !s.is_empty()) {
            let part: Vec<&str> = set.split('|').collect();
            let ((cw, ch), at) = (two(part[1], 'x'), two(part[2], ','));
            let p = Place::of(cw, ch);
            for file in pictures(part[0]) {
                let Some(m) = read_png(&file) else { continue };
                let (narrow, narrow_at) = crop(&m, moved(super::part(&p), at));
                let (whole, whole_at) = crop(&m, moved(room(&p), at));
                let began = Instant::now();
                let g = glimpse(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p);
                glanced += began.elapsed().as_secs_f64() * 1000.0;
                let began = Instant::now();
                let found = find(&whole, (whole_at.0 + at.0, whole_at.1 + at.1), &p);
                took += began.elapsed().as_secs_f64() * 1000.0;
                looks += 1;
                glimpsed += u32::from(g);
                if g || !found.is_empty() {
                    println!("  {}: glimpsed {g}, found {:?}", file.file_name().unwrap().to_string_lossy(), found.iter().map(|t| (FORMS[t.which.0].kind, t)).collect::<Vec<_>>());
                }
                wrong += u32::from(!found.is_empty());
                for (n, down) in places() {
                    let (x, y) = corner(n, down, &p);
                    let here = (x - f64::from(whole_at.0 + at.0), y - f64::from(whole_at.1 + at.1));
                    let signs = FORMS[n].marks.iter().filter(|q| marked(&whole, q, here, p.k)).count();
                    let (fits, dull, off) = super::round(&whole, n, here, p.k, 1).0.all();
                    let t = bare_of.entry((n, down)).or_default();
                    if alone((n, down)) && may_be(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p, (n, down)) {
                        t[0] += 1;
                        let here = (x - f64::from(narrow_at.0 + at.0), y - f64::from(narrow_at.1 + at.1));
                        let bars = crate::rows::bars(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p);
                        println!(
                            "  glimpsed {n} {down}: {:?}, words {:?}, bars {:.0?}, a card {}",
                            super::round(&narrow, n, here, p.k, 2), worded(&narrow, &FORMS[n], here, p.k), bars.iter().map(|b| (b.y - y) / p.k).collect::<Vec<_>>(), cards::glimpse(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p)
                        );
                    }
                    (t[1], t[2]) = (t[1] + u32::from(signs > 0), t[2] + u32::from(signs > 0 && signs == FORMS[n].marks.len()));
                    (3..6).for_each(|i| t[i] += u32::from(off * 10 <= (fits + dull + off) * (i as u32 + 1)));
                }
                // (as it is seen, and made again on another ground; every fifth)
                if let (Some(out), Some(there), 1) = (&out, found.first(), looks % 5) {
                    let (whole_at, began) = ((whole_at.0 + at.0, whole_at.1 + at.1), Instant::now());
                    if let Some((made, ..)) = lift(&whole, whole_at, &p, there, 0) {
                        lifted.push(began.elapsed().as_secs_f64() * 1000.0);
                        sheet(&format!("{out}/{ch}-{}", file.file_name().unwrap().to_string_lossy()), &whole, whole_at, &[Rc::new(made)]);
                    }
                }
                let bare = whole;
                // (painting takes long: on every so manieth only)
                let every = std::env::var("NOTICE_EVERY").ok().and_then(|n| n.parse().ok()).unwrap_or(1u32);
                for (n, down) in places().filter(|_| looks % every == 0) {
                    // (the same picture with a message painted on it)
                    let mut pic: Vec<f32> = (0..m.w * m.h).flat_map(|i| rgb(&m, (i % m.w) as i32, (i / m.w) as i32)).collect();
                    let here = Place { left: p.left - f64::from(at.0), top: p.top - f64::from(at.1), ..p };
                    put(&mut pic, (m.w, m.h), &here, n, down, 1.0, (0.0, 0.0), looks);
                    let with = mat(&pic, m.w, m.h);
                    let (whole, _) = crop(&with, moved(room(&p), at));
                    let (narrow, _) = crop(&with, moved(super::part(&p), at));
                    let got = find(&whole, (whole_at.0 + at.0, whole_at.1 + at.1), &p);
                    let good = matches!(&got[..], [t] if is_it(t, (n, down), looks));
                    let t = painted.entry((format!("{:?} {n} {down}", FORMS[n].kind), part[1].to_string())).or_default();
                    t[0] += u32::from(good);
                    t[1] += u32::from(got.is_empty());
                    t[2] += u32::from(!got.is_empty() && !good);
                    t[3] += u32::from(glimpse(&narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1), &p));
                    if !got.is_empty() && !good {
                        println!("  {} with {:?} {n} {down} {:?} painted on it: found {got:?}", file.file_name().unwrap().to_string_lossy(), FORMS[n].kind, drawn(n, looks));
                    }
                    let (x, y) = corner(n, down, &p);
                    let (r, _) = super::round(&bare, n, (x - f64::from(whole_at.0 + at.0), y - f64::from(whole_at.1 + at.1)), p.k, 1);
                    let (fits, dull, off) = r.all();
                    near.push(((f64::from(fits) - 2.0 * f64::from(off)) / f64::from((fits + dull + off).max(60)), format!("{:?} {down} fits {:?} dull {:?} wrong {:?}", FORMS[n].kind, r.fits, r.dull, r.wrong), file.file_name().unwrap().to_string_lossy().into_owned(), fits + dull + off));
                }
            }
        }
        println!("{looks} pictures without a message: {wrong} with one found, {glimpsed} glimpsed; the outlines {:.3} ms a picture, a glimpse {:.4} ms", took / f64::from(looks.max(1)), glanced / f64::from(looks.max(1)));
        for ((n, down), [glimpsed, one, every, a, b, c]) in &bare_of {
            println!("  {:?} {n} {down}, none there: glimpsed {glimpsed}, a sign {one}, all its signs {every}; at most 40, 50, 60 of 100 wrong: {a}, {b}, {c}", FORMS[*n].kind);
        }
        for ((kind, size), [good, missed, wrong, seen]) in &painted {
            println!("{kind:>28} painted on them, {size}: found {good}, missed {missed}, another found {wrong}; seen in the narrow part {seen}");
        }
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, how, name, all) in near.iter().filter(|n| !n.1.contains("fits [0, 0, 0, 0]")).take(6) {
            println!("  nearest to one: {name}: {how} of {all}");
        }
        if !lifted.is_empty() {
            println!("made again: {:.2} ms each", lifted.iter().sum::<f64>() / lifted.len() as f64);
        }
    }

    fn two(s: &str, by: char) -> (i32, i32) {
        s.split_once(by).map(|(a, b)| (a.trim().parse::<f64>().unwrap() as i32, b.trim().parse::<f64>().unwrap() as i32)).unwrap()
    }

    fn moved(r: Rect, at: (i32, i32)) -> Rect {
        (r.0 - at.0, r.1 - at.1, r.2, r.3)
    }

    fn pictures(folder: &str) -> Vec<std::path::PathBuf> {
        let mut files: Vec<_> = std::fs::read_dir(folder).unwrap().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "png")).collect();
        files.sort();
        files
    }

    /// A picture with messages, and under it what was made of them, on a checked ground.
    fn sheet(file: &str, m: &Mat, at: (i32, i32), made: &[Rc<Notice>]) {
        let (w, h) = (m.w, m.h);
        let mut sheet = vec![255u8; w * h * 2 * 4];
        for y in 0..h {
            for x in 0..w {
                sheet[(y * w + x) * 4..][..3].copy_from_slice(&rgb(m, x as i32, y as i32).map(byte));
                let mut c = [if (x / 24 + y / 24) % 2 == 0 { 210.0 } else { 90.0 }; 3];
                let pictures = made.iter().flat_map(|n| [Some((&n.rgba[..], n.at, n.size)), n.hints.as_ref().map(|h| (&h.rgba[..], h.at, h.size))]).flatten();
                for (rgba, corner, size) in pictures {
                    let (mx, my) = (at.0 + x as i32 - corner.0, at.1 + y as i32 - corner.1);
                    if mx >= 0 && my >= 0 && (mx as usize) < size.0 && (my as usize) < size.1 {
                        let q = &rgba[(my as usize * size.0 + mx as usize) * 4..][..4];
                        c = [0, 1, 2].map(|i| f32::from(q[i]) + c[i] * (1.0 - f32::from(q[3]) / 255.0));
                    }
                }
                sheet[((y + h) * w + x) * 4..][..3].copy_from_slice(&c.map(byte));
            }
        }
        write_png(std::path::Path::new(file), w, h * 2, &sheet);
    }

    /// What the lists of drawn messages call each of the forms.
    const NAMES: [&str; FORMS.len()] = ["friend", "invite_mini", "invite_big", "pvp", "use", "topic", "evolve", "swap", "gift", "home", "shot"];

    /// Pictures with messages drawn on them by another hand than `put`'s (`NOTICE_PICS`: a folder with a list
    /// `truth-<kind>.json` for each kind, and its pictures in `<kind>/`: parts of the game's; `NOTICE_KINDS`). Told by kind and
    /// size: how many of those that stand are found, missed and taken for another, and what is made of those that come or go.
    #[test]
    #[ignore]
    fn pictures_with_messages_by_hand() {
        let of = |name: &str| std::env::var(name).unwrap_or_default();
        let (folder, out, kinds) = (of("NOTICE_PICS"), std::env::var("NOTICE_OUT").ok(), of("NOTICE_KINDS"));
        for kind in kinds.split(',') {
            let (dir, n) = kind.split_once('=').unwrap_or((kind, kind));
            let n = NAMES.iter().position(|k| *k == n).unwrap();
            let list: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(format!("{folder}/truth-{dir}.json")).unwrap()).unwrap();
            // (by the picture's height: those that stand, found, missed, others found; pictures, glimpsed, with hints, hints read;
            // taken for a row, for a catch)
            let mut told: std::collections::BTreeMap<i32, [u32; 10]> = Default::default();
            for e in &list {
                let num = |v: &serde_json::Value| v.as_f64().unwrap();
                let (name, at) = (e["name"].as_str().unwrap(), (num(&e["part"][0]) as i32, num(&e["part"][1]) as i32));
                let p = Place::of(num(&e["size"][0]) as i32, num(&e["size"][1]) as i32);
                let m = read_png(&std::path::PathBuf::from(format!("{folder}/{dir}/{name}.png"))).unwrap();
                let ((narrow, narrow_at), (whole, whole_at)) = (crop(&m, moved(super::part(&p), at)), crop(&m, moved(room(&p), at)));
                let (narrow_at, whole_at) = ((narrow_at.0 + at.0, narrow_at.1 + at.1), (whole_at.0 + at.0, whole_at.1 + at.1));
                // which of the form's places each of them is at (none: it is on its way)
                let stand: Vec<(usize, usize)> = e["notices"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|q| q["move"] == "stand")
                    .map(|q| {
                        let far = |down: &usize| (FORMS[n].at[*down].0 + FORMS[n].plate.0 - num(&q["x"])).abs() + (low((n, *down)) + FORMS[n].plate.1 - num(&q["y"])).abs();
                        (n, (0..FORMS[n].at.len()).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap())
                    })
                    .collect();
                let found = find(&whole, whole_at, &p);
                let t = told.entry(num(&e["size"][1]) as i32).or_default();
                let got = |w: &(usize, usize)| found.iter().any(|f| f.which == *w);
                t[0] += stand.len() as u32;
                t[1] += stand.iter().filter(|w| got(w)).count() as u32;
                t[2] += stand.iter().filter(|w| !got(w)).count() as u32;
                t[3] += found.iter().filter(|f| !stand.contains(&f.which) && !(stand.is_empty() && f.which.0 == n)).count() as u32;
                let glimpsed = glimpse(&narrow, narrow_at, &p);
                (t[4], t[5]) = (t[4] + 1, t[5] + u32::from(glimpsed));
                let (mut reader, now) = (Notices::default(), Instant::now());
                reader.look(&whole, whole_at, &p, now);
                let shown = reader.look(&whole, whole_at, &p, now + Duration::from_millis(50));
                let (has, read) = (e["hints"].as_array().is_some_and(|h| !h.is_empty()) && !stand.is_empty(), shown.iter().any(|n| n.hints.is_some()));
                (t[6], t[7]) = (t[6] + u32::from(has), t[7] + u32::from(has && read));
                let others = taken(&whole, whole_at, &p);
                (t[8], t[9]) = (t[8] + u32::from(others[0]), t[9] + u32::from(others[1]));
                if others != [false; 2] {
                    println!("  {dir} {name}: taken for a row, a catch: {others:?}");
                }
                if !glimpsed && !stand.is_empty() || stand.iter().any(|w| !got(w)) || found.len() != stand.len() {
                    println!("  {dir} {name}: glimpsed {glimpsed}, found {found:?}, there {stand:?}");
                    for (n, down) in &stand {
                        let here = (corner(*n, *down, &p).0 - f64::from(whole_at.0), corner(*n, *down, &p).1 - f64::from(whole_at.1));
                        println!("     {n} {down}: signs {:?}, {:?}", FORMS[*n].marks.iter().map(|q| why(&whole, q, here, p.k)).collect::<Vec<_>>(), super::round(&whole, *n, here, p.k, 1));
                    }
                }
                if let Some(out) = &out {
                    sheet(&format!("{out}/{dir}-{name}.png"), &whole, whole_at, &shown);
                }
            }
            for (ch, [all, good, missed, wrong, pictures, glimpsed, has, read, row, catch]) in told {
                println!("{ch} {dir:<12} {pictures} pictures, {all} messages stand: found {good}, missed {missed}, another found {wrong}; taken for a row {row}, for a catch {catch}; glimpsed {glimpsed}; hints read {read} of {has}");
            }
        }
    }

    /// Messages drawn from the game's own files, as see-through layers (`NOTICE_LAYERS`: a folder with one folder for each
    /// height, `<height>/<name>.raw`, and lists `<height>-<kind>.txt` that tell of each what stands where) laid on real
    /// pictures (`NOTICE_GROUNDS`, as in `NOTICE_NONE`), `NOTICE_EACH` for each size (`NOTICE_TALL`: only that one) and list (`NOTICE_KINDS`). Told by size
    /// and kind: how many are found, missed and taken for another, how far what is made again is from what it was made of,
    /// and whether the row of hints is read; into `NOTICE_OUT` a sheet of some.
    #[test]
    #[ignore]
    fn drawn_messages_on_real_pictures_by_hand() {
        let of = |name: &str| std::env::var(name).unwrap_or_default();
        let (folder, out) = (of("NOTICE_LAYERS"), std::env::var("NOTICE_OUT").ok());
        let each: usize = of("NOTICE_EACH").parse().unwrap_or(48);
        let grounds = of("NOTICE_GROUNDS");
        let grounds: Vec<&str> = grounds.split('|').collect();
        let ((gw, gh), from, files) = (two(grounds[1], 'x'), two(grounds[2], ','), pictures(grounds[0]));
        for (s, tall) in [720usize, 1080, 1440, 2160].into_iter().enumerate().filter(|(_, tall)| of("NOTICE_TALL").is_empty() || of("NOTICE_TALL") == tall.to_string()) {
            let p = Place::of(tall as i32 * 16 / 9, tall as i32);
            for kind in of("NOTICE_KINDS").split(',') {
                let Ok(list) = std::fs::read_to_string(format!("{folder}/{tall}-{kind}.txt")) else { continue };
                let list: Vec<&str> = list.lines().filter(|l| !l.is_empty()).collect();
                let (mut all, mut good, mut missed, mut wrong, mut glimpsed, mut hints, mut others) = (0, 0, 0, 0, 0, 0, [0; 2]);
                let (mut offs, mut took, mut lifts): (Vec<f32>, f64, Vec<f64>) = (vec![], 0.0, vec![]);
                for i in 0..each {
                    let (name, stand) = list[i % list.len()].split_once('|').unwrap();
                    // (the ground: the next picture without a row in it, which the game never has under one of these)
                    let mut next = (i * 97 + s * 31 + kind.len() * 7) % files.len();
                    let (file, bare) = loop {
                        let bare = read_png(&files[next]).unwrap();
                        if rows::bars(&bare, from, &Place::of(gw, gh)).iter().all(|b| b.colour.iter().all(|c| *c < 150.0)) {
                            break (&files[next], bare);
                        }
                        next = (next + 1) % files.len();
                    };
                    // the layer: its size, where it lies on the picture, and that picture's size
                    let raw = std::fs::read(format!("{folder}/{tall}/{name}.raw")).unwrap();
                    let head: Vec<i32> = raw[..24].chunks_exact(4).map(|b| i32::from_le_bytes(b.try_into().unwrap())).collect();
                    // the ground as large as the picture is, and the layer on it
                    let by = tall as f64 / f64::from(gh);
                    assert_eq!(gw * tall as i32, head[4] * gh);
                    let at = ((f64::from(from.0) * by).ceil() as i32, (f64::from(from.1) * by).ceil() as i32);
                    let (w, h) = ((bare.w as f64 * by) as usize - 1, (bare.h as f64 * by) as usize - 1);
                    let ground = scaled(&bare, by, (w, h));
                    let mut pic = ground.clone();
                    lay_on(&mut pic, (w, h), at, &raw);
                    let m = mat(&pic, w, h);
                    let (narrow, narrow_at) = crop(&m, moved(super::part(&p), at));
                    let (whole, whole_at) = crop(&m, moved(room(&p), at));
                    let (narrow_at, whole_at) = ((narrow_at.0 + at.0, narrow_at.1 + at.1), (whole_at.0 + at.0, whole_at.1 + at.1));
                    // what has to be found: of those kinds only that are known here
                    let want: Vec<(usize, usize)> = stand
                        .split(';')
                        .filter_map(|q| {
                            let q: Vec<&str> = q.split(',').collect();
                            let (n, u, v) = (NAMES.iter().position(|k| *k == q[0])?, q[1].parse::<f64>().unwrap(), q[2].parse::<f64>().unwrap());
                            Some((n, FORMS[n].at.iter().position(|at| (at.0 - u).abs() < 2.0 && (at.1 - v).abs() < 2.0).unwrap()))
                        })
                        .collect();
                    let began = Instant::now();
                    let found = find(&whole, whole_at, &p);
                    took += began.elapsed().as_secs_f64() * 1000.0;
                    let seen = glimpse(&narrow, narrow_at, &p);
                    glimpsed += u32::from(seen);
                    if !seen {
                        let (bare, bare_at) = crop(&mat(&ground, w, h), moved(super::part(&p), at));
                        let bars = rows::bars(&bare, (bare_at.0 + at.0, bare_at.1 + at.1), &p);
                        println!("  {tall} {name} on {}: not glimpsed; rows that are in the picture itself: {}", file.file_name().unwrap().to_string_lossy(), bars.len());
                        for (n, down) in &want {
                            let (x, y) = corner(*n, *down, &p);
                            let here = (x - f64::from(narrow_at.0), y - f64::from(narrow_at.1));
                            let bars: Vec<String> = rows::bars(&narrow, narrow_at, &p).iter().map(|b| format!("{:.0} {:.0?}", (b.y - y) / p.k, b.colour)).collect();
                            println!("     {n} {down}: {:?}, words {:?}, bars {bars:?}", super::round(&narrow, *n, here, p.k, 2), worded(&narrow, &FORMS[*n], here, p.k));
                        }
                    }
                    all += want.len();
                    let got = |w: &(usize, usize)| found.iter().any(|f| f.which == *w);
                    good += want.iter().filter(|w| got(w)).count();
                    missed += want.iter().filter(|w| !got(w)).count();
                    wrong += found.iter().filter(|f| !want.contains(&f.which)).count();
                    if want.iter().any(|w| !got(w)) || found.len() != want.len() {
                        println!("  {tall} {name} on {}: found {found:?}", file.file_name().unwrap().to_string_lossy());
                        for (n, down) in &want {
                            let (x, y) = corner(*n, *down, &p);
                            let here = (x - f64::from(whole_at.0), y - f64::from(whole_at.1));
                            println!("     {n} {down}: signs {:?}, {:?}", FORMS[*n].marks.iter().map(|q| why(&whole, q, here, p.k)).collect::<Vec<_>>(), super::round(&whole, *n, here, p.k, 1));
                        }
                    }
                    // (what the picture itself has of rows and catches does not count)
                    let now_taken = taken(&whole, whole_at, &p);
                    if now_taken != [false; 2] {
                        let (bare, bare_at) = crop(&mat(&ground, w, h), moved(room(&p), at));
                        let before = taken(&bare, (bare_at.0 + at.0, bare_at.1 + at.1), &p);
                        let new = [0, 1].map(|i| now_taken[i] && !before[i]);
                        others = [0, 1].map(|i| others[i] + u32::from(new[i]));
                        if new != [false; 2] {
                            println!("  {tall} {name} on {}: taken for a row, a catch: {new:?}", file.file_name().unwrap().to_string_lossy());
                        }
                    }
                    for there in &found {
                        let began = Instant::now();
                        drop(lift(&whole, whole_at, &p, there, 0));
                        lifts.push(began.elapsed().as_secs_f64() * 1000.0);
                    }
                    let mut reader = Notices::default();
                    let now = Instant::now();
                    reader.look(&whole, whole_at, &p, now);
                    let shown = reader.look(&whole, whole_at, &p, now + Duration::from_millis(50));
                    hints += u32::from(shown.iter().any(|n| n.hints.is_some()));
                    for n in &shown {
                        let there = Notice { at: (n.at.0 - at.0, n.at.1 - at.1), ..(**n).clone() };
                        offs.push(off(&there, &ground, &pic, w));
                    }
                    if let Some(out) = out.as_ref().filter(|_| i < 2 * list.len()) {
                        sheet(&format!("{out}/{tall}-{name}-{i}.png"), &whole, whole_at, &shown);
                    }
                }
                offs.sort_by(f32::total_cmp);
                let (middle, most) = (offs.get(offs.len() / 2).copied().unwrap_or(0.0), offs.last().copied().unwrap_or(0.0));
                println!(
                    "{tall} {kind:<12} {each} pictures, {all} messages: found {good}, missed {missed}, taken for another {wrong}, for a row {}, for a catch {}; glimpsed {glimpsed}; hints read {hints}; made again {middle:.1} levels off, at most {most:.1}; found in {:.3} ms, lifted in {:.2} ms",
                    others[0],
                    others[1],
                    took / each as f64,
                    lifts.iter().sum::<f64>() / lifts.len().max(1) as f64
                );
            }
        }
    }

    /// By hand: what a look costs that finds nothing (`NOTICE_GROUNDS` as above): for a friend's message alone, for the first
    /// five kinds, and for all; at 1080p, where the pictures are as they are, and at 4K, where they are made larger.
    #[test]
    #[ignore]
    fn what_a_look_costs_by_hand() {
        let grounds = std::env::var("NOTICE_GROUNDS").expect("NOTICE_GROUNDS");
        let grounds: Vec<&str> = grounds.split('|').collect();
        let ((_, gh), from, files) = (two(grounds[1], 'x'), two(grounds[2], ','), pictures(grounds[0]));
        for tall in [1080usize, 2160] {
            let (p, by) = (Place::of(tall as i32 * 16 / 9, tall as i32), tall as f64 / f64::from(gh));
            let at = ((f64::from(from.0) * by).ceil() as i32, (f64::from(from.1) * by).ceil() as i32);
            let parts: Vec<(Mat, (i32, i32))> = files
                .iter()
                .step_by((files.len() / 200).max(1))
                .map(|f| {
                    let bare = read_png(f).unwrap();
                    let (w, h) = ((bare.w as f64 * by) as usize - 1, (bare.h as f64 * by) as usize - 1);
                    let (narrow, narrow_at) = crop(&mat(&scaled(&bare, by, (w, h)), w, h), moved(super::part(&p), at));
                    (narrow, (narrow_at.0 + at.0, narrow_at.1 + at.1))
                })
                .collect();
            for kinds in [1, 5, FORMS.len()] {
                let mut spent: Vec<f64> = vec![];
                for (m, at) in &parts {
                    let look = |_| {
                        let began = Instant::now();
                        std::hint::black_box(places().filter(|w| w.0 < kinds && alone(*w)).any(|w| may_be(m, *at, &p, w)));
                        began.elapsed().as_secs_f64() * 1000.0
                    };
                    spent.push((0..7).map(look).fold(f64::MAX, f64::min));
                }
                spent.sort_by(f64::total_cmp);
                println!("{tall}, {kinds} kinds: {:.4} ms a look on average, the dearest of {}: {:.4} ms", spent.iter().sum::<f64>() / spent.len() as f64, spent.len(), spent[spent.len() - 1]);
            }
        }
    }

    /// By hand: cards that differ in their number alone (`NOTICE_LAYERS`, `NOTICE_GROUNDS` and `NOTICE_TALL` as above, the
    /// list `<height>-counts.txt`): at how many places the picture is another than what was made of it where only the
    /// world behind it is, and where the number is.
    #[test]
    #[ignore]
    fn a_number_that_changes_by_hand() {
        let of = |name: &str| std::env::var(name).unwrap_or_default();
        let grounds = of("NOTICE_GROUNDS");
        let grounds: Vec<&str> = grounds.split('|').collect();
        let ((_, gh), from, files) = (two(grounds[1], 'x'), two(grounds[2], ','), pictures(grounds[0]));
        for tall in [720usize, 1080, 2160].into_iter().filter(|tall| of("NOTICE_TALL").is_empty() || of("NOTICE_TALL") == tall.to_string()) {
            let p = Place::of(tall as i32 * 16 / 9, tall as i32);
            let list = std::fs::read_to_string(format!("{}/{tall}-counts.txt", of("NOTICE_LAYERS"))).unwrap();
            let names: Vec<&str> = list.lines().filter_map(|l| Some(l.split_once('|')?.0)).collect();
            let by = tall as f64 / f64::from(gh);
            let at = ((f64::from(from.0) * by).ceil() as i32, (f64::from(from.1) * by).ceil() as i32);
            let worlds: Vec<(Vec<f32>, (usize, usize))> = (0..8)
                .map(|i| {
                    let bare = read_png(&files[(i * 197 + 5) % files.len()]).unwrap();
                    let size = ((bare.w as f64 * by) as usize - 1, (bare.h as f64 * by) as usize - 1);
                    (scaled(&bare, by, size), size)
                })
                .chain([[250.0f32, 252.0, 255.0], [6.0, 6.0, 10.0]].map(|c| ([c; 1].repeat((600.0 * by) as usize * (640.0 * by) as usize).concat(), ((600.0 * by) as usize, (640.0 * by) as usize))))
                .collect();
            // (each card on each world)
            let on = |name: &str, i: usize| {
                let raw = std::fs::read(format!("{}/{tall}/{name}.raw", of("NOTICE_LAYERS"))).unwrap();
                let (mut pic, (w, h)) = (worlds[i].0.clone(), worlds[i].1);
                lay_on(&mut pic, (w, h), at, &raw);
                mat(&pic, w, h)
            };
            let (mut same, mut other) = (vec![], vec![]);
            for (n, name) in names.iter().enumerate() {
                let next = names.get(n + 1).filter(|o| o.split_once('-').unwrap().0 == name.split_once('-').unwrap().0);
                for i in 0..worlds.len() {
                    let (m, other_world) = (on(name, i), (i + 1 + n % 7) % worlds.len());
                    let there = find(&m, at, &p);
                    assert_eq!(there.len(), 1, "{tall} {name} on {i}");
                    let ((made, ..), its) = (lift(&m, at, &p, &there[0], 0).unwrap(), number(there[0].which, &p).unwrap());
                    same.push((made.off(&on(name, other_world), at, its), format!("{name} on {i}, then on {other_world}")));
                    if let Some(next) = next {
                        for w in [i, other_world] {
                            other.push((made.off(&on(next, w), at, its), format!("{name} on {i}, then {next} on {w}")));
                        }
                    }
                }
            }
            same.sort();
            other.sort();
            println!("{tall}: the same number, another world: at most {:?}; {} of {} at {ANOTHER} and more", &same[same.len().saturating_sub(4)..], same.iter().filter(|s| s.0 >= ANOTHER).count(), same.len());
            println!("{tall}: another number: at least {:?}; {} of {} under {ANOTHER}", &other[..4], other.iter().filter(|s| s.0 < ANOTHER).count(), other.len());
        }
    }

    /// By hand: what a minute costs in which a card with something to use stands (`NOTICE_LAYERS`, `NOTICE_GROUNDS` and
    /// `NOTICE_TALL` as above), looked at as often as the feed does, before a world that stands still and one that is
    /// another at every look; and how much of that is making it again.
    #[test]
    #[ignore]
    fn a_minute_of_a_standing_card_by_hand() {
        const LOOKS: u32 = 480;
        let of = |name: &str| std::env::var(name).unwrap_or_default();
        let grounds = of("NOTICE_GROUNDS");
        let grounds: Vec<&str> = grounds.split('|').collect();
        let ((_, gh), from, files) = (two(grounds[1], 'x'), two(grounds[2], ','), pictures(grounds[0]));
        for tall in [1080usize, 2160].into_iter().filter(|tall| of("NOTICE_TALL").is_empty() || of("NOTICE_TALL") == tall.to_string()) {
            let p = Place::of(tall as i32 * 16 / 9, tall as i32);
            let list = std::fs::read_to_string(format!("{}/{tall}-use.txt", of("NOTICE_LAYERS"))).unwrap();
            let name = list.lines().next().unwrap().split_once('|').unwrap().0;
            let raw = std::fs::read(format!("{}/{tall}/{name}.raw", of("NOTICE_LAYERS"))).unwrap();
            let by = tall as f64 / f64::from(gh);
            let at = ((f64::from(from.0) * by).ceil() as i32, (f64::from(from.1) * by).ceil() as i32);
            // (the card on eight pictures of the game)
            let worlds: Vec<(Mat, (i32, i32))> = (0..8)
                .map(|i| {
                    let bare = read_png(&files[(i * 197 + 5) % files.len()]).unwrap();
                    let (w, h) = ((bare.w as f64 * by) as usize - 1, (bare.h as f64 * by) as usize - 1);
                    let mut pic = scaled(&bare, by, (w, h));
                    lay_on(&mut pic, (w, h), at, &raw);
                    let (whole, whole_at) = crop(&mat(&pic, w, h), moved(room(&p), at));
                    (whole, (whole_at.0 + at.0, whole_at.1 + at.1))
                })
                .collect();
            for (what, another) in [("a world that stands still", false), ("another world at every look", true)] {
                let (mut reader, t0) = (Notices::default(), Instant::now());
                let (mut spent, mut lifts, mut lifting, mut last, mut most) = (Duration::ZERO, 0u32, Duration::ZERO, None, [0f64; 8]);
                for i in 0..LOOKS {
                    let (m, at) = &worlds[if another { i as usize % worlds.len() } else { 0 }];
                    let began = Instant::now();
                    let shown = reader.look(m, *at, &p, t0 + Duration::from_millis(125 * u64::from(i)));
                    let took = began.elapsed();
                    spent += took;
                    let lifted = reader.kept.first().map(|b| b.lifted);
                    if lifted != last {
                        (lifts, lifting, last) = (lifts + 1, lifting + took, lifted);
                        let most = &mut most[i as usize % 8];
                        *most = most.max(took.as_secs_f64() * 1000.0);
                    }
                    assert!(i == 0 || shown.len() == 1, "{tall}: look {i}: {}", shown.len());
                }
                println!(
                    "{tall}, {what}: {:.0} ms in a minute ({:.2} % of a core); {lifts} times made again, those looks {:.1} ms each (at most {most:.1?} on each world), the others {:.2} ms",
                    spent.as_secs_f64() * 1000.0, spent.as_secs_f64() / 0.6, lifting.as_secs_f64() * 1000.0 / f64::from(lifts.max(1)), (spent - lifting).as_secs_f64() * 1000.0 / f64::from(LOOKS - lifts)
                );
            }
        }
    }

    /// Whether the reader of rows, and that of catches, takes something in a picture for one of theirs.
    fn taken(m: &Mat, at: (i32, i32), p: &Place) -> [bool; 2] {
        let (mut cards, now) = (cards::Cards::default(), Instant::now());
        let row = rows::bars(m, at, p).iter().any(|b| rows::lift(m, at, p, b, None).is_some());
        [row, (0..4).any(|i| !cards.look(m, at, p, now + Duration::from_millis(60 * i), i > 0).is_empty())]
    }

    /// How many places of a sign are as they have to be: well inside it, and beside it.
    fn why(m: &Mat, mark: &Mark, here: (f64, f64), k: f64) -> String {
        let off = |q: &(f64, f64)| pixel(m, here, k, *q).map_or([0.0; 3], |c| [0, 1, 2].map(|i| (c[i] - mark.colour[i]).abs()));
        let most = |d: [f32; 3]| d[0].max(d[1]).max(d[2]);
        let (inside, beside): (Vec<f32>, Vec<f32>) = (mark.inside.iter().map(|q| most(off(q))).collect(), mark.beside.iter().map(|q| most(off(q))).collect());
        format!("in {}/{} {:.0?} beside {}/{} {:.0?}", inside.iter().filter(|d| **d <= mark.like).count(), inside.len(), inside, beside.iter().filter(|d| **d >= mark.apart).count(), beside.len(), beside)
    }

    /// A see-through layer (its size, where it lies on the game's picture, that picture's size, its pixels) laid on a part of
    /// such a picture that begins there.
    fn lay_on(pic: &mut [f32], (w, h): (usize, usize), at: (i32, i32), raw: &[u8]) {
        let [lw, lh, lx, ly] = [0, 1, 2, 3].map(|i| i32::from_le_bytes(raw[i * 4..][..4].try_into().unwrap()));
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let (x1, y1) = (x + at.0 - lx, y + at.1 - ly);
                if x1 >= 0 && y1 >= 0 && x1 < lw && y1 < lh {
                    let q = &raw[24 + (y1 * lw + x1) as usize * 4..][..4];
                    let c = &mut pic[(y as usize * w + x as usize) * 3..][..3];
                    (0..3).for_each(|n| c[n] = (c[n] * (1.0 - f32::from(q[3]) / 255.0) + f32::from(q[n])).min(255.0));
                }
            }
        }
    }

    /// A picture made larger or smaller (red first), taken between its pixels' middles; made smaller, over what a pixel
    /// takes in.
    fn scaled(m: &Mat, by: f64, (w, h): (usize, usize)) -> Vec<f32> {
        let tap = |x: f64, y: f64| {
            let (x, y) = ((x - 0.5).clamp(0.0, m.w as f64 - 1.001), (y - 0.5).clamp(0.0, m.h as f64 - 1.001));
            let ((x0, y0), (fx, fy)) = ((x as i32, y as i32), (x.fract() as f32, y.fract() as f32));
            let [a, b, c, d] = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| rgb(m, x0 + dx, y0 + dy));
            [0, 1, 2].map(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
        };
        let mut pic = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let (cx, cy) = ((x as f64 + 0.5) / by, (y as f64 + 0.5) / by);
                let c = if by < 1.0 {
                    let d = 0.25 / by;
                    let four = [(-d, -d), (d, -d), (-d, d), (d, d)].map(|(dx, dy)| tap(cx + dx, cy + dy));
                    [0, 1, 2].map(|i| four.iter().map(|c| c[i]).sum::<f32>() / 4.0)
                } else {
                    tap(cx, cy)
                };
                pic.extend(c);
            }
        }
        pic
    }
}

#[cfg(test)]
impl Notice {
    /// A friend's message with a plain plate, at the first or the second place, with a row of hints or none (steady.rs).
    pub fn blank(p: &Place, down: usize, hints: bool, id: u32) -> Notice {
        let (k, plate) = (p.k, plate(0, down, p));
        let at = (plate.0.floor() as i32, plate.1.floor() as i32);
        let size = ((plate.2.ceil() as i32 - at.0) as usize, (plate.3.ceil() as i32 - at.1) as usize);
        let row = Rc::new(Hints::blank(((plate.2 - 500.0 * k) as i32, (corner(0, down, p).1 + 184.0 * k) as i32), ((500.0 * k) as usize, (90.0 * k) as usize), k));
        Notice { kind: FORMS[0].kind, at, size, rgba: Rc::new([42u8, 43, 63, 255].repeat(size.0 * size.1)), hints: hints.then_some(row), plate, foot: foot(0, down, p), id }
    }
}
