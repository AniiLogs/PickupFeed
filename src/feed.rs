//! The feed at work: looks at the game's picture, keeps what the game says you picked up or caught on the screen where
//! the player wants it, and lets them move it there.
//!
//! What it costs is kept small on purpose, because it runs while the player plays:
//! - While no row is there it looks five times a second at a narrow part of the picture (where a row's bar is, and a
//!   message's left end): just under a megabyte at 4K once it is sure where the game's list is (until then, and every
//!   few seconds after, the box around every place the list may be at: about two), and there is no window on the
//!   screen. A look is timed by when the app took its last picture, so it finds the next one while that is new: a
//!   row is seen as soon as with twice as many looks at any time.
//! - While rows are there it looks twenty times a second at their part, eight times while they all stand. A row is
//!   lifted out of the picture while it comes, moves or goes; one that stands is only checked (rows.rs `Rows`), and
//!   lifted again now and then.
//! - The game's notices of a catch come up in the same corner, never together with rows: they are told in the same
//!   narrow part, and then their own part is looked at in the same way (cards.rs). So are the other messages of that
//!   corner: a friend came online, and so on (notices.rs). One of them the game has together with rows: something to use,
//!   which they stand under; while it is there both are read from the rows' part, five times a second while nothing moves.
//! - What the game says is shown again only while a window of aLogs or a plug-in lies on it (a map: `Cover`), unless the
//!   player wants it always. Otherwise it is read all the same, so that it is there the moment a map comes over it, and
//!   nothing is drawn.
//! - The rows on the screen come, go and move evenly between looks (rows.rs `Shown`), and the window is drawn again
//!   only when something on it changed: not at all while the rows stand.
//! - It does not look at all while the game is not the window in front, or, where aLogs copies the screen, while the
//!   meter has it copy the game's window for a result or menu screen (capture.rs).

use crate::canvas::{Bounds, Goes};
use crate::capture::{self, Game, Look, Reader, Rect};
use crate::cards::{self, Card, Cards};
use crate::notices::{self, Notice, Notices};
use crate::rows::{self, Bar, Drawing, Lifted, Place, Rows, Shown};
use crate::stage::{self, Motion, Stage, Told};
use crate::window::{Mouse, Pointer, Window};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A look every 200 ms while no row is there; every 50 ms while rows come, move or go, and every 125 ms while all of
/// them stand; right after the first bar is seen the rows' own part is asked for at once, and looked for every 10 ms
/// until the app has it (a tenth of a second at the most).
const IDLE_MS: u64 = 200;
const BUSY_MS: u64 = 50;
const STAND_MS: u64 = 125;
const SOON_MS: u64 = 10;
const SOON: Duration = Duration::from_millis(100);
/// The app takes a reader's next picture at the pace asked for, counted from the last one, and up to this much later
/// (its own turn, the graphics card's). A look is due then; where the picture is not there yet, again a moment later,
/// a few times.
const LAG_MS: u64 = 12;
const LATE_MS: u64 = 8;
const LATE_TRIES: u32 = 3;
/// A drawing every 16 ms while something on the screen is on its way; every 33 ms where one takes long.
const DRAW_MS: u64 = 16;
const SLOW_DRAW_MS: u64 = 33;
const LONG_DRAW: Duration = Duration::from_millis(8);
/// A bar that is let be, and was not seen for this long, has gone: one that comes there next is another. (Longer than
/// three looks at the slow pace, and a picture that comes late.)
const GONE: Duration = Duration::from_millis(700);
/// With no picture for this long, what is shown goes. (aLogs' own button on the game blinked with a shorter one: on a
/// busy PC a picture is now and then half a second late, and that says nothing of the game.)
const HOLD: Duration = Duration::from_millis(750);
/// A bar that has not become a row this long after it was first seen is not a row's (a gold row can only be read
/// once the flash it comes with has gone, 0.8 s, and is then shown when two looks agree). Such a bar is not looked at
/// again for a few seconds.
const GRACE: Duration = Duration::from_millis(1600);
const DULL: Duration = Duration::from_secs(3);
/// With no bar at all for this long, and no row, it was nothing: back to the narrow part at once.
const NOTHING: Duration = Duration::from_millis(250);
/// What stood for far longer than a row does (rows.rs `LONGEST`) is let be this long, or until it has gone.
const STUCK: Duration = Duration::from_secs(600);
/// Once the list's place is sure, every place it may be at is looked at again every so many looks.
const ALL_EVERY: u64 = 24;
/// After a look longer ago than this, no row is taken to stand as it stood.
const UNBROKEN: Duration = Duration::from_millis(260);
/// The windows over the game's rows are looked for this often, where a copy of the screen has them in it.
const OVER: Duration = Duration::from_secs(2);
/// While the game says something, the windows on it are looked for this often; and only when there was none for this
/// long does nothing lie on it any more (Idyll Helper's map goes from one of its windows to the other).
const COVER: Duration = Duration::from_millis(50);
const UNCOVERED: Duration = Duration::from_millis(200);
/// With `keep_misses`: no more than one picture is kept in so long.
const MISS_EVERY: Duration = Duration::from_secs(4);
/// The feed left alone this long while it is being moved stays where it is.
const MOVE_IDLE: Duration = Duration::from_secs(60);
/// aLogs 0.1.46 takes no picture of a game window larger than this (AniiLogs/aLogs issue 489). Asked for one all the same it
/// goes round without a pause, for as long as it is asked; one that takes them gives the picture. Nothing says beforehand
/// which of the two it is, so it is asked for a while, and again after pauses that grow (`Large`).
const LARGEST: (i32, i32) = (3840, 2160);
/// How long it is asked each time: aLogs may need a few seconds to begin (a way of copying that shows only black is given up
/// after five).
const LARGE_ASK: Duration = Duration::from_secs(8);
/// The pauses after the first asks; the last one after every later one, too.
const LARGE_PAUSES: [Duration; 4] = [Duration::from_secs(10), Duration::from_secs(30), Duration::from_secs(60), Duration::from_secs(300)];

/// What the feed is doing, for its page.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// aLogs shares no picture of the game (no game, or aLogs' capture is not running).
    NoPicture,
    /// The game is not the window in front.
    NotInFront,
    /// aLogs is reading a result or menu screen from the game's window alone: nobody else looks meanwhile.
    Waiting,
    /// Nothing is wanted: nothing is looked at.
    Off,
    /// Watching; so many rows and notices are shown.
    Watching(usize),
    /// The player is moving it (`Feed::waiting`: the sample rows wait for the game to be on the screen).
    Moving,
    /// It shows the player how things come, stay and go (`Feed::waiting` as above).
    Trying,
    /// aLogs copies the screen to see the game, and Windows will not keep the feed's window out of that copy: shown,
    /// it would be read back as the game's own rows. So it is not shown.
    CantHide,
    /// The game's window is larger than this aLogs takes pictures of (`LARGEST`).
    TooLarge,
    /// No window can be made on this PC, and why.
    NoWindow(String),
}

impl State {
    /// Its name for the page (page/index.html has a line for each).
    pub fn name(&self) -> &'static str {
        match self {
            State::NoPicture => "no-picture",
            State::NotInFront => "not-in-front",
            State::Waiting => "waiting",
            State::Off => "off",
            State::Watching(_) => "watching",
            State::Moving => "moving",
            State::Trying => "trying",
            State::CantHide => "cant-hide",
            State::TooLarge => "too-large",
            State::NoWindow(_) => "no-window",
        }
    }

    /// One of each, for checking the page against.
    #[cfg(test)]
    pub fn all() -> Vec<State> {
        vec![State::NoPicture, State::NotInFront, State::Waiting, State::Off, State::Watching(0), State::Moving, State::Trying, State::CantHide, State::TooLarge, State::NoWindow(String::new())]
    }
}

/// What is shown: the rows of what was picked up, the game's notice of a catch, or one of its other messages (a friend came
/// online). The game has only one of these on its screen at a time, but for something to use, which rows come under. Each
/// has a place of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Rows,
    Catch,
    Others,
}

impl What {
    pub const ALL: [What; 3] = [What::Rows, What::Catch, What::Others];

    /// What the page and the settings call it.
    pub fn name(self) -> &'static str {
        match self {
            What::Rows => "rows",
            What::Catch => "catch",
            What::Others => "others",
        }
    }

    /// Its measures in the game's units: how far right of the map it is beside, and under that map's top, it begins until the
    /// player moves it; how far left of and above its corner it begins (as large as the game's own); how large it is there.
    fn measures(self) -> [(f64, f64); 3] {
        match self {
            What::Rows => [(17.7, 9.6), (0.0, 0.0), (934.0, 3.0 * 136.0)],
            What::Catch => [(15.5, 9.3), (16.1, 0.0), (976.0, 592.0)],
            What::Others => [(13.6, 9.3), (31.5, 85.9), (962.0, 490.0)],
        }
    }
}

/// The upper right corner of Idyll Helper's map where that starts, from the corner of the game's own list (units). With the
/// measures above that is where the owner of aLogs has all of them on a 4K screen (25 December 2026), and the same on
/// every other: the game's interface, this map and these places all grow with the game's picture, from its lower left corner.
const MAP: (f64, f64) = (984.6, -318.2);

/// How large each may be shown, in percent of the game's own, and by how much one notch of the mouse's wheel changes it.
pub const SIZES: std::ops::RangeInclusive<u32> = 50..=200;
const NOTCH: f64 = 5.0;

/// What the player moved or gave another size: where it stands now (shares of the game's picture; None: where it stood),
/// and how large it is (percent; None: as before).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moved {
    pub what: What,
    pub at: Option<(f64, f64)>,
    pub size: Option<u32>,
}

/// Where the player put each of them (shares of the game's picture, of the first row's left edge and the list's top; for
/// a catch of the notice's own corner), None for beside the game's own; whether each is wanted at all; and whether they
/// are shown again while nothing lies on the game's own, too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wanted {
    pub rows: bool,
    pub catch: bool,
    pub others: bool,
    pub always: bool,
    pub rows_at: Option<(f64, f64)>,
    pub catch_at: Option<(f64, f64)>,
    pub others_at: Option<(f64, f64)>,
    /// How large each is shown, in percent of the game's own (rows, catches, the other messages).
    pub sizes: [u32; 3],
    /// How they come, how long they stay and how they go (nothing set: as the game's own do).
    pub motion: Motion,
}

impl Wanted {
    /// How large one of them is shown (1.0: as the game's own).
    fn size(&self, what: What) -> f64 {
        f64::from(self.sizes[what as usize]) / 100.0
    }

    fn at(&self, what: What) -> Option<(f64, f64)> {
        match what {
            What::Rows => self.rows_at,
            What::Catch => self.catch_at,
            What::Others => self.others_at,
        }
    }

    /// Whether any of them is wanted.
    fn any(&self) -> bool {
        self.rows || self.catch || self.others
    }

    fn has(&self, what: What) -> bool {
        [self.rows, self.catch, self.others][what as usize]
    }
}

/// The feed while the player moves it: three rows of our own to drag, or a notice of our own, in a frame whose corners pull
/// it larger and smaller.
struct Moving {
    what: What,
    /// The sample drawn, for a size of the game's picture, and how large (percent).
    drawing: Option<Drawing>,
    made_for: (i32, i32),
    drawn: u32,
    /// How large it is to be; when the player last changed that, until it is kept; and what is left of a notch of the wheel.
    size: u32,
    turned: Option<Instant>,
    notch: f64,
    /// Where the mouse took hold of it: from the feed's corner (pixels); or which corner of its frame it has hold of.
    held: Option<(f64, f64)>,
    grip: Option<Grip>,
    /// Pulled, and not drawn at that size yet: the corner that stays where it is.
    pulled: Option<Grip>,
    /// The feed's corner on the game's picture now; whether the player has dragged it; when the mouse last did
    /// something (or the sample came up); where on the screen the sample was last put.
    at: (f64, f64),
    /// Where the player has its corner (or its first place is): `at` is that, or as far from it as the sample needs at the
    /// picture's edge while it is so large.
    stood: (f64, f64),
    /// At its first place so far: nothing was kept for it when it came up.
    first: bool,
    dragged: bool,
    touched: Instant,
    shown_at: Option<(i32, i32)>,
    /// All of it is on the game's picture there.
    whole: bool,
}

/// A corner of the sample's frame that the player has hold of. As with a window the opposite corner stays where it is, and
/// the sample is as large as the mouse is far from there; its shape stays the same.
#[derive(Clone, Copy, Debug)]
struct Grip {
    /// Where the opposite corner is on the game's picture; whether the one held is right of it, and under it.
    stays: (f64, f64),
    right: bool,
    under: bool,
    /// From there to where the mouse took hold, and how large the sample was then (percent).
    from: (f64, f64),
    size: u32,
    /// The largest there is room for up to the picture's edge, once that has shown (percent).
    most: u32,
}

/// How near to a corner of the frame the mouse has it, and how far round the frame the sample's window goes (units).
const REACH: f64 = 34.0;

impl Moving {
    fn new(what: What) -> Moving {
        Moving { what, drawing: None, made_for: (0, 0), drawn: 100, size: 100, turned: None, notch: 0.0, held: None, grip: None, pulled: None, at: (0.0, 0.0), stood: (0.0, 0.0), first: false, dragged: false, touched: Instant::now(), shown_at: None, whole: false }
    }

    /// The sample as large as it is to be (its words are drawn for that size), in its frame.
    fn draw(&mut self, p: &Place) {
        let by = f64::from(self.size) / 100.0;
        self.drawing = sample(self.what, &Place { k: p.k * by, ..*p }).map(|d| framed(d, p.k));
        (self.drawn, self.shown_at) = (self.size, None);
        // (words at another size are not quite as much wider: the corner that stays is where it was all the same)
        if let Some(g) = self.pulled.take() {
            self.stand(g, p);
        }
    }

    /// Put where the corner that stays is where it was.
    fn stand(&mut self, g: Grip, p: &Place) {
        let s = self.seen(p);
        // (in whole pixels, as it is drawn: else that corner goes to and fro by one)
        let whole = |v: f64, from: f64| (v + from).round() - from;
        self.at = (g.stays.0 - whole(if g.right { s.0 } else { s.2 }, p.left), g.stays.1 - whole(if g.under { s.1 } else { s.3 }, p.top));
        self.stood = self.at;
    }

    /// Where the drawing's corner is on the game's picture.
    fn there(&self, d: &Drawing, p: &Place) -> (i32, i32) {
        (d.at.0 + (self.at.0 - p.left).round() as i32, d.at.1 + (self.at.1 - p.top).round() as i32)
    }

    /// What of it has to be on the screen, from its corner, as large as it is to be. That is where its frame is, too.
    fn seen(&self, p: &Place) -> Bounds {
        let by = f64::from(self.size) / f64::from(self.drawn);
        let (left, top, right, foot) = self.drawing.as_ref().map_or((0.0, 0.0, 0.0, 0.0), |d| seen_from(d, p));
        (left * by, top * by, right * by, foot * by)
    }

    /// The corner of its frame that is under the mouse (a place on the game's picture).
    fn grip_at(&self, (x, y): (f64, f64), p: &Place) -> Option<Grip> {
        let s = self.seen(p);
        let (left, top, right, foot) = (self.at.0 + s.0, self.at.1 + s.1, self.at.0 + s.2, self.at.1 + s.3);
        // (the middle of a small one is still for moving it)
        let near = (REACH * p.k).max(10.0).min((right - left) * 0.3).min((foot - top) * 0.3);
        let by = |v: f64, one: f64, other: f64| if (v - one).abs() <= near { Some(true) } else { ((v - other).abs() <= near).then_some(false) };
        let (on_right, under) = (by(x, right, left)?, by(y, foot, top)?);
        // (where it is drawn: in whole pixels)
        let drawn = |at: f64, from: f64, v: f64| (at - from).round() + (v + from).round();
        let stays = (drawn(self.at.0, p.left, if on_right { s.0 } else { s.2 }), drawn(self.at.1, p.top, if under { s.1 } else { s.3 }));
        Some(Grip { stays, right: on_right, under, from: (x - stays.0, y - stays.1), size: self.size, most: *SIZES.end() })
    }

    /// Another size (percent), as far as there is one: whether it is another.
    fn sized(&mut self, to: f64) -> bool {
        let to = to.clamp(f64::from(*SIZES.start()), f64::from(*SIZES.end())) as u32;
        let new = to != self.size;
        if new {
            (self.size, self.turned) = (to, Some(Instant::now()));
        }
        new
    }

    /// The mouse was moved to there with a corner of the frame in its hand.
    fn pull(&mut self, g: Grip, (x, y): (f64, f64), p: &Place, (cw, ch): (i32, i32)) {
        // as far as it is along the line between the two corners
        let ((ax, ay), (bx, by)) = (g.from, (x - g.stays.0, y - g.stays.1));
        let to = f64::from(g.size) * (ax * bx + ay * by) / (ax * ax + ay * ay).max(1.0);
        // (no further than the game's picture goes: the corner that stays would have to give way. Never smaller for that: as large
        // as it is now there is room for it)
        let (s, now) = (self.seen(p), f64::from(self.size));
        let across = if g.right { f64::from(cw) - g.stays.0 } else { g.stays.0 } / ((s.2 - s.0) / now).max(0.01);
        let down = if g.under { f64::from(ch) - g.stays.1 } else { g.stays.1 } / ((s.3 - s.1) / now).max(0.01);
        let room = (across + 0.01).floor().min((down + 0.01).floor()).max(now).min(f64::from(g.most));
        if self.sized(to.round().min(room)) {
            // (pulled at its lower right corner it is still at its first place)
            self.dragged |= !(self.first && g.right && g.under);
            self.pulled = Some(g);
            self.stand(g, p);
        }
    }

    /// The wheel was turned over it: it grows and shrinks from its corner, but not away from under the mouse.
    fn wheel(&mut self, by: f64, (x, y): (f64, f64), p: &Place, size: (i32, i32)) {
        let far = self.notch + by;
        self.notch = far.fract();
        // (beside its frame the mouse is at the frame's edge: it does not leap to the mouse)
        let was = self.seen(p);
        let (x, y) = (x.max(self.at.0 + was.0).min(self.at.0 + was.2), y.max(self.at.1 + was.1).min(self.at.1 + was.3));
        if self.sized(f64::from(self.size) + far.trunc() * NOTCH) {
            let s = self.seen(p);
            let at = held_on(self.stood, s, size);
            let under = |at: f64, mouse: f64, from: f64, to: f64| at.max(mouse - to + 6.0).min(mouse - from - 6.0);
            let to = (under(at.0, x, s.0, s.2), under(at.1, y, s.1, s.3));
            if to != at {
                (self.dragged, self.stood) = (true, to);
            }
            self.at = to;
            self.held = self.held.map(|_| (x - self.at.0, y - self.at.1));
        }
    }

    /// What the mouse did, in the order it did it (`corner`: the game's picture's on the screen). Whether that was all: a
    /// right click ends it.
    fn take(&mut self, mouse: Vec<Mouse>, corner: (i32, i32), p: &Place, size: (i32, i32)) -> bool {
        let on = |x: i32, y: i32| (f64::from(x - corner.0), f64::from(y - corner.1));
        for e in mouse {
            self.touched = Instant::now();
            match e {
                Mouse::Down(x, y) => {
                    let at = on(x, y);
                    self.pulled = None;
                    self.grip = self.grip_at(at, p);
                    self.held = self.grip.is_none().then_some((at.0 - self.at.0, at.1 - self.at.1));
                }
                Mouse::Move(x, y) => {
                    let at = on(x, y);
                    if let Some(g) = self.grip {
                        self.pull(g, at, p, size);
                    } else if let Some(h) = self.held {
                        let to = held_on((at.0 - h.0, at.1 - h.1), self.seen(p), size);
                        self.dragged |= to != self.at;
                        (self.at, self.stood) = (to, to);
                    }
                }
                Mouse::Up => (self.held, self.grip) = (None, None),
                Mouse::Right => return true,
                Mouse::Wheel(by, x, y) => self.wheel(by, on(x, y), p, size),
            }
        }
        false
    }
}

/// What the mouse looks like where it is.
fn looks(g: Option<Grip>) -> Pointer {
    g.map_or(Pointer::Moves, |g| if g.right == g.under { Pointer::Falls } else { Pointer::Rises })
}

/// The sample with a thin line round what of it stays on the screen, and a mark at each corner: there it can be pulled
/// larger and smaller. `k`: pixels to a unit (the frame is as thick round a small sample as round a large one).
fn framed(d: Drawing, k: f64) -> Drawing {
    let edge = |v: f64| v.round() as i32;
    let (left, top, right, foot) = (edge(d.seen.0), edge(d.seen.1), edge(d.seen.2), edge(d.seen.3));
    // (round it as much room as the mouse has a corner from outside of it)
    let out = (REACH * k).max(10.0).round() as i32;
    let (x0, y0) = (d.at.0.min(left - out), d.at.1.min(top - out));
    let (x1, y1) = ((d.at.0 + d.size.0 as i32).max(right + out), (d.at.1 + d.size.1 as i32).max(foot + out));
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut rgba = vec![0u8; w * h * 4];
    for (y, line) in d.rgba.chunks_exact(d.size.0 * 4).enumerate() {
        let to = ((d.at.1 - y0) as usize + y) * w + (d.at.0 - x0) as usize;
        rgba[to * 4..to * 4 + line.len()].copy_from_slice(line);
    }
    let mut fill = |(a, b, c, e): (i32, i32, i32, i32), cover: f32| {
        for y in b.max(y0)..e.min(y1) {
            for x in a.max(x0)..c.min(x1) {
                let px = &mut rgba[((y - y0) as usize * w + (x - x0) as usize) * 4..][..4];
                px.iter_mut().zip([98.0, 217.0, 179.0, 255.0]).for_each(|(v, own)| *v = (own * cover + f32::from(*v) * (1.0 - cover)).round() as u8);
            }
        }
    };
    let (thin, thick, long) = ((2.2 * k).round().max(1.0) as i32, (7.0 * k).round().max(3.0) as i32, (44.0 * k).round().max(12.0) as i32);
    fill((left, top, right, top + thin), 0.7);
    fill((left, foot - thin, right, foot), 0.7);
    fill((left, top + thin, left + thin, foot - thin), 0.7);
    fill((right - thin, top + thin, right, foot - thin), 0.7);
    let (long_x, long_y) = (long.min((right - left) / 3), long.min((foot - top) / 3));
    for (x, dx) in [(left, 1), (right, -1)] {
        for (y, dy) in [(top, 1), (foot, -1)] {
            let span = |from: i32, d: i32, far: i32| (from.min(from + d * far), from.max(from + d * far));
            let ((a, c), (b, e)) = (span(x, dx, long_x), span(y, dy, thick));
            fill((a, b, c, e), 1.0);
            let ((a, c), (b, e)) = (span(x, dx, thick), span(y, dy, long_y));
            fill((a, b, c, e), 1.0);
        }
    }
    Drawing { rgba, size: (w, h), at: (x0, y0), seen: d.seen }
}

/// A window's picture has room for any of these, as large as they are wanted: so it is made once, and again for other sizes.
fn room(p: &Place, of: &[What], sizes: [u32; 3]) -> (usize, usize) {
    of.iter().fold((0, 0), |most: (usize, usize), what| {
        let (r, size) = (
            match what {
                What::Rows => rows::room(p),
                What::Catch => cards::room(p),
                What::Others => (notices::room(p).2 as usize, notices::room(p).3 as usize),
            },
            sizes[*what as usize],
        );
        let as_large = |v: usize| if size == 100 { v } else { v * size as usize / 100 + 3 };
        (most.0.max(as_large(r.0)), most.1.max(as_large(r.1)))
    })
}

/// What each of the feed's two windows shows, one at a time: the messages have one of their own, since rows come under
/// something to use and both are there then. (What the player drags is on the first, whatever it is.)
const ON: [&[What]; 2] = [&[What::Rows, What::Catch], &[What::Others]];

/// Which window each kind has once the player has set how they come, stay and go: each its own, since what stays longer than
/// the game's own may be there with any other.
fn window_of(what: What) -> usize {
    match what {
        What::Rows => 0,
        What::Others => 1,
        What::Catch => 2,
    }
}

/// Nothing has moved for this long: it rests (`sheet`).
const RESTS: Duration = Duration::from_millis(300);

/// From one kind's block to the next where they would lie on each other (units).
const APART: f64 = 16.0;

/// The player wants to see how things come, stay and go: samples of what they have ticked, each at its place, as if the game
/// said it now.
struct Trying {
    /// When it was asked for; when it began (none: the game is not on the screen yet); for which size of the game's picture.
    asked: Instant,
    began: Option<Instant>,
    made_for: (i32, i32),
    /// When a map was last looked for that they stand beside.
    looked: Option<Instant>,
    /// The samples: of which kind, and from when to when the game would have it (seconds).
    all: Vec<(What, Told, (f64, f64))>,
}

/// What one of the windows shows, and where.
#[derive(Default)]
struct Sheet {
    what: Option<What>,
    /// Where the window's corner is on the game's picture, while it shows; and where what is drawn there was to have its own.
    corner: Option<(i32, i32)>,
    at: (f64, f64),
    /// Once the player has set how they come, stay and go: the part of the game's picture that is drawn on (`sheet`), the part
    /// of that with something on it, and when something there last moved.
    lies: Option<(Rect, Rect)>,
    moved: Option<Instant>,
    /// How far right of its corner what is drawn there had to be seen, at most, since the window came up (pixels).
    widest: f64,
    /// Windows of aLogs and its plug-ins over the game (on the game's picture), as they were when this one last came up:
    /// until the player puts it somewhere, it stands clear of them.
    maps: Vec<Rect>,
    /// Whether a window of aLogs or a plug-in lies on what the game says here.
    cover: Cover,
}

impl Sheet {
    /// Where the corner of what is shown goes that is to stand at `at` (`held_on`; `anew`: it comes up there, or at another
    /// size). More room to its right it keeps until all of them are gone.
    fn stands(&mut self, at: (f64, f64), mut seen: Bounds, size: (i32, i32), anew: bool) -> (f64, f64) {
        self.widest = if anew { seen.2 } else { self.widest.max(seen.2) };
        seen.2 = self.widest;
        held_on(at, seen, size)
    }
}

/// Where the window stands that shows something from there on (its corner on the game's picture): right there, or as far left
/// of and above it as it is larger than the rest of the picture. So it stays where it is while what it shows is moved at an
/// edge of the picture, and lies over no other screen.
fn window_at((x, y): (i32, i32), room: (usize, usize), (cw, ch): (i32, i32)) -> (i32, i32) {
    (x.min(cw - room.0 as i32).max(0), y.min(ch - room.1 as i32).max(0))
}

/// The part of the game's picture that copies are drawn on which come, stay and go as the player chose (`Window::lay`): Windows
/// lays all of it over every frame of the game. `was`: the one so far; `needs`: where there is something to see now. While one
/// of them is on its way (`moves`) it is large enough for all of their ways, made once. What stands has no more than it needs,
/// once it `rests`.
fn sheet(was: Option<Rect>, needs: Rect, ways: Rect, moves: bool, rests: bool) -> Rect {
    match was.filter(|was| both(*was, needs) == needs) {
        Some(was) if moves || !rests || !is_large(was, needs) => was,
        None if moves => {
            let (x, y) = (needs.0.min(ways.0), needs.1.min(ways.1));
            (x, y, (needs.0 + needs.2).max(ways.0 + ways.2) - x, (needs.1 + needs.3).max(ways.1 + ways.3) - y)
        }
        _ => needs,
    }
}

/// Whether a sheet is much larger than what is on it.
fn is_large(sheet: Rect, needs: Rect) -> bool {
    area(sheet) * 2 > area(needs) * 3
}

/// The part of the game's picture that is looked at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// While nothing is there: the narrow parts of the places the list may be at.
    Narrow,
    /// While rows are there, or something to use, which they come under: down to so many units under the list's top.
    Rows(f64),
    /// While a notice of a catch is there.
    Catch,
    /// While another of the game's messages is there.
    Others,
}

pub struct Feed {
    reader: Reader,
    window: Window,
    /// The second window and the third, each made when it is first needed; and what each of the three shows.
    more: [Option<Window>; 2],
    sheets: [Sheet; 3],
    /// Once the player has set how they come, stay and go: what is shown of each kind, whether that is so now, when their last
    /// step was and whether anything moved in it.
    stages: [Stage; 3],
    staged: bool,
    stirred: (Instant, bool),
    trying: Option<Trying>,
    rows: Rows,
    on_screen: Shown,
    cards: Cards,
    on_card: cards::Shown,
    notices: Notices,
    on_notice: notices::Shown,
    /// The other messages are wanted: their part is looked at too while nothing is there.
    others: bool,
    /// aLogs' own process: the sample may be dragged while its window is in front too (that is where Move it is).
    parent: Option<u32>,
    part: Part,
    /// When the rows' or the notice's part was asked for, while no picture of it has come yet.
    asked: Option<Instant>,
    /// When a bar was last seen in the rows' part (a notice in its own); and the bars there at which no row is shown
    /// (yet): where each is, since when, and when it was last seen.
    barred: Instant,
    comers: Vec<Comer>,
    /// Since when a notice is there that could not be read yet; until when such a one is let be; and how many there
    /// were since the last that could be read (each is let be twice as long as the one before).
    card_coming: Option<Instant>,
    /// What only looked like one: until when it is let be, and when it was last seen.
    card_dull: Option<(Instant, Instant)>,
    card_fails: u32,
    /// The same for the other messages.
    notice_coming: Option<Instant>,
    notice_dull: Option<(Instant, Instant)>,
    notice_fails: u32,
    /// Whether a row (a notice) was lifted since its part is looked at; those of the look before, and whether this look
    /// found the very same.
    lifted: bool,
    last: Vec<Rc<Lifted>>,
    last_cards: Vec<Rc<Card>>,
    last_notices: Vec<Rc<Notice>>,
    standing: bool,
    /// When a look last gave a picture; when the next look is due; the last step, whether it changed anything, and
    /// how long the last drawing took.
    pictured: Instant,
    next_look: Instant,
    stepped: Instant,
    eased: bool,
    drew: Duration,
    /// The size of the game's picture, every place the list may be at in it (rows.rs `Place::all`), and the one its
    /// rows were last found at. Another size, and everything known is of no use.
    size: (i32, i32),
    places: Vec<Place>,
    at: usize,
    /// How many looks at the narrow parts gave a picture; how many times in a row a look came before its picture.
    rounds: u64,
    late: u32,
    /// How many looks in a row have shown rows at that place; and, after a few: the list is there for sure. From then
    /// on that place alone is looked at (and the ones right by it), and all of them only every few seconds (the
    /// player may have the game draw in another shape meanwhile).
    held: u32,
    sure: bool,
    /// Where the list was found for sure, by the size of the game's picture: kept with the settings, so that the next
    /// run looks there from the start. `learned`: there is something new in it to keep.
    pub known: HashMap<(i32, i32), Place>,
    pub learned: bool,
    /// Two rows were seen to stand one place apart as this place's scale has them (said once in the log).
    checked: bool,
    /// Bars that were no rows': not looked at again for a while.
    dull: Vec<Dull>,
    /// Asking for a picture of a window larger than `LARGEST`.
    large: Large,
    /// When the windows over the game's rows were last looked for.
    looked_over: Option<Instant>,
    /// When that last look was, if it found one.
    found_over: Option<Instant>,
    /// The windows found then that are kept out of copies of the screen.
    kept_out: Vec<Rect>,
    /// With `keep_misses`: when a picture was last kept, when a row's strip without a bar was last looked for, and when
    /// one was last seen at each of the list's places.
    kept_miss: Option<Instant>,
    scanned: Option<Instant>,
    bare: [Option<Instant>; 6],
    /// When the maps were last looked for while the sample stands at its first place.
    maps_at: Option<Instant>,
    /// How large each was wanted at the last turn; which of them the last step changed; and what is shown now, while
    /// there is more than one that are not shown together.
    sizes: [u32; 3],
    changes: [bool; 3],
    showing: What,
    moving: Option<Moving>,
    /// aLogs was seen copying the screen: from then on the feed stays out of copies of the screen for as long as this
    /// runs (a feed that is in the copy would be read back as the game's own rows, and be in other readers' way).
    copied: bool,
    /// Whether the app copies the screen now, but for the moments in which it takes the game's window alone
    /// (`copies_now`); and the screen the game is on, for a place of its window.
    copies: bool,
    screen: Option<(Rect, Rect)>,
    pub state: State,
    /// What happened, in words, for the plug-in's own log in its data folder (main.rs writes them out): where the
    /// list was found, rows that came and went, bars that were no rows. Nothing of what a row says is in them.
    pub notes: Vec<String>,
    /// With `keep_misses` (a setting for finding out why something was not repeated): the part of the game's
    /// picture in which a bar was seen that never became a row, for main.rs to keep in the data folder.
    pub keep_misses: bool,
    pub miss: Option<rows::Mat>,
    /// Where aLogs copies the screen: a window of aLogs or a plug-in lies on the game's rows, which nobody can read
    /// under it.
    pub over_rows: bool,
    /// What the game says now is shown again (or would be, once it is drawn): a window lies on it, or the player wants
    /// it always.
    pub repeats: bool,
    /// It was, for as long as the player chose, and has gone before the game's own.
    pub was_shown: bool,
    /// The sample rows wait for the game to be on the screen.
    pub waiting: bool,
    /// Windows would not keep the feed's window out of copies of the screen when that was last needed (it then does
    /// not show while aLogs copies the screen): said on the page whatever else is going on.
    pub cant_hide: bool,
    /// For the page: looks so far, looks that had a new picture, rows shown so far; the game's picture; a copy of the screen.
    pub looks: u64,
    pub pictures: u64,
    pub shown_rows: u64,
    pub shown_catches: u64,
    pub shown_others: u64,
    /// For the log: how many times the window was drawn.
    pub drawings: u64,
    pub game: Option<Game>,
    pub screen_copy: bool,
    /// For the by-hand test that looks along while someone plays: nothing is shown on the screen, and the part of the
    /// game's picture with rows that have just come to stand is handed over with them.
    #[cfg(test)]
    unseen: bool,
    /// For the made-up plays: whether a map lies on what the game says.
    #[cfg(test)]
    lies: Option<bool>,
    /// Which windows of aLogs and its plug-ins lie over the game there.
    #[cfg(test)]
    maps: Vec<Rect>,
    /// And when the next step is, in the play's own time.
    #[cfg(test)]
    steps_at: Option<Instant>,
    #[cfg(test)]
    stood: Option<(rows::Mat, Rect, Option<Drawing>, &'static str)>,
}

/// A bar at which no row is shown: one is coming, or it is no row's.
struct Comer {
    x: f64,
    y: f64,
    since: Instant,
    seen: Instant,
}

/// A bar that was no row's: let be until it has been gone for a moment, or `until`.
struct Dull {
    x: f64,
    y: f64,
    seen: Instant,
    until: Instant,
}

/// Whether a window of aLogs or a plug-in lies on what the game says. (The owner, 25 Dec 2026: Idyll Helper's map is
/// taken off while the game plays a catch, and the notice was shown twice until it came back three seconds later.)
#[derive(Default)]
struct Cover {
    is: bool,
    /// When one was last seen on it, when one was last looked for, and what the log was last told of it.
    seen: Option<Instant>,
    looked: Option<Instant>,
    told: Option<bool>,
}

impl Cover {
    /// Looked just now: one lies there, or none.
    fn found(&mut self, lies: bool, now: Instant) {
        self.seen = if lies { Some(now) } else { self.seen };
        (self.looked, self.is) = (Some(now), self.seen.is_some_and(|t| now.duration_since(t) < UNCOVERED));
    }

    /// The game says nothing (any more).
    fn nothing(&mut self) {
        *self = Cover::default();
    }
}

/// A window of aLogs or one of its plug-ins in front of the game: where it is on the screen, whether it stays out of
/// copies of the screen, and whose it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Over {
    at: Rect,
    kept_out: bool,
    process: u32,
}

#[cfg(windows)]
mod win {
    use super::{Over, Rect};
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    use windows::Win32::UI::WindowsAndMessaging::{
        GW_HWNDPREV, GetClassNameW, GetClientRect, GetForegroundWindow, GetWindow, GetWindowDisplayAffinity, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, WDA_EXCLUDEFROMCAPTURE,
    };

    /// The kinds of window aLogs and its plug-ins draw over the game: its own (the DPS window, its notices, Sanctum
    /// Helper's and Idyll Helper's maps), and the one Idyll Helper keeps out of copies of the screen. (Not aLogs' button
    /// for a picture of the game, which has a kind of its own: it is smaller than anything the game says.)
    const KINDS: [&str; 2] = ["aLogsOverlay", "IdyllHelperOnMap"];

    fn hwnd(window: usize) -> HWND {
        HWND(window as *mut core::ffi::c_void)
    }

    pub fn is_window(window: usize) -> bool {
        unsafe { IsWindow(Some(hwnd(window))).as_bool() }
    }

    /// The game's picture on the screen (its client area: left, top, width, height), or None for no such window or
    /// one that is minimised.
    pub fn on_screen(window: usize) -> Option<Rect> {
        unsafe {
            if !IsWindow(Some(hwnd(window))).as_bool() || IsIconic(hwnd(window)).as_bool() {
                return None;
            }
            let mut r = RECT::default();
            GetClientRect(hwnd(window), &mut r).ok()?;
            let mut p = POINT::default();
            ClientToScreen(hwnd(window), &mut p).ok().ok()?;
            Some((p.x, p.y, r.right - r.left, r.bottom - r.top))
        }
    }

    pub fn in_front(window: usize) -> bool {
        unsafe { GetForegroundWindow().0 as usize == window }
    }

    /// The screen this window is on (the most of it): the one aLogs copies.
    pub fn screen(window: usize) -> Option<Rect> {
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd(window), MONITOR_DEFAULTTONEAREST), &mut info) }.as_bool().then(|| {
            let r = info.rcMonitor;
            (r.left, r.top, r.right - r.left, r.bottom - r.top)
        })
    }

    /// The window in front is this program's (by its process).
    pub fn front_is(process: u32) -> bool {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
        pid == process
    }

    fn kind(window: HWND) -> String {
        let mut name = [0u16; 64];
        let n = unsafe { GetClassNameW(window, &mut name) };
        String::from_utf16_lossy(&name[..n.max(0) as usize])
    }

    /// The window of the game in front (one of the kind Aniimo's is, made with Unity) and the size of its picture, if one is.
    pub fn front_game() -> Option<(usize, (i32, i32))> {
        let front = unsafe { GetForegroundWindow() };
        (kind(front) == "UnityWndClass").then(|| on_screen(front.0 as usize)).flatten().map(|c| (front.0 as usize, (c.2, c.3)))
    }

    /// The windows of aLogs and its plug-ins in front of the game's (not this program's own), whose picture is there on
    /// the screen. Not one that lies over more than half of it: that is a see-through sheet with little on it, as the
    /// DPS meter has one over the whole game.
    pub fn over(game: usize, client: Rect) -> Vec<Over> {
        let (mut all, mut w) = (vec![], hwnd(game));
        // (from the game's window up, one after another; no more than there can sensibly be)
        for _ in 0..400 {
            unsafe {
                let Ok(up) = GetWindow(w, GW_HWNDPREV) else { break };
                w = up;
                if !IsWindowVisible(w).as_bool() || !KINDS.contains(&kind(w).as_str()) {
                    continue;
                }
                let (mut r, mut process, mut said) = (RECT::default(), 0u32, 0u32);
                GetWindowThreadProcessId(w, Some(&mut process));
                if process == std::process::id() || GetWindowRect(w, &mut r).is_err() || r.right <= r.left || r.bottom <= r.top {
                    continue;
                }
                let at = (r.left, r.top, r.right - r.left, r.bottom - r.top);
                if super::area(super::both(at, client)) * 2 > super::area(client) || super::a_sheet(at, client) {
                    continue;
                }
                let kept_out = GetWindowDisplayAffinity(w, &mut said).is_ok() && said == WDA_EXCLUDEFROMCAPTURE.0;
                all.push(Over { at, kept_out, process });
            }
        }
        all
    }
}

#[cfg(not(windows))]
mod win {
    use super::{Over, Rect};
    pub fn over(_: usize, _: Rect) -> Vec<Over> {
        vec![]
    }
    pub fn is_window(_: usize) -> bool {
        false
    }
    pub fn on_screen(_: usize) -> Option<Rect> {
        None
    }
    pub fn in_front(_: usize) -> bool {
        false
    }
    pub fn screen(_: usize) -> Option<Rect> {
        None
    }
    pub fn front_is(_: u32) -> bool {
        false
    }
    pub fn front_game() -> Option<(usize, (i32, i32))> {
        None
    }
}

fn too_large((w, h): (i32, i32)) -> bool {
    w > LARGEST.0 || h > LARGEST.1
}

/// Asking aLogs for a picture of a window that it may take none of (`LARGEST`).
#[derive(Default)]
struct Large {
    /// It takes them: it has said the size of a picture that is larger. From then on no window is too large.
    taken: bool,
    /// The window it is asked for, how long since the last pause, and when last (a turn without an ask doesn't count).
    window: usize,
    asked: Duration,
    last: Option<Instant>,
    /// How many pauses there were, and when the last one ends.
    pauses: usize,
    until: Option<Instant>,
}

impl Large {
    /// Whether a window of this size may be too large for aLogs.
    fn is(&self, size: (i32, i32)) -> bool {
        !self.taken && too_large(size)
    }

    /// Whether to ask for a picture of this window now.
    fn ask(&mut self, window: usize, now: Instant) -> bool {
        if self.window != window {
            self.anew();
            self.window = window;
        }
        if self.until.is_some_and(|t| now < t) {
            return false;
        }
        self.asked += self.last.replace(now).map_or(Duration::ZERO, |t| now.duration_since(t).min(Duration::from_millis(500)));
        if self.asked < LARGE_ASK {
            return true;
        }
        self.until = Some(now + LARGE_PAUSES[self.pauses.min(LARGE_PAUSES.len() - 1)]);
        (self.asked, self.last, self.pauses) = (Duration::ZERO, None, self.pauses + 1);
        false
    }

    /// It was asked for a while, and no picture came.
    fn in_vain(&self) -> bool {
        !self.taken && self.pauses > 0
    }

    /// Asked for again at once, and as long as the first time. (That it was in vain so far still holds.)
    fn again(&mut self) {
        (self.asked, self.last, self.until) = (Duration::ZERO, None, None);
    }

    /// Nothing was asked for yet.
    fn anew(&mut self) {
        *self = Large { taken: self.taken, ..Large::default() };
    }
}

/// The box around these.
fn around(boxes: impl Iterator<Item = Rect>) -> Rect {
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for b in boxes {
        (x0, y0, x1, y1) = (x0.min(b.0), y0.min(b.1), x1.max(b.0 + b.2), y1.max(b.1 + b.3));
    }
    if x1 <= x0 || y1 <= y0 { (0, 0, 0, 0) } else { (x0, y0, x1 - x0, y1 - y0) }
}

fn clipped(r: Rect, (w, h): (i32, i32)) -> Rect {
    let (x0, y0) = (r.0.max(0), r.1.max(0));
    (x0, y0, (r.0 + r.2).min(w) - x0, (r.1 + r.3).min(h) - y0)
}

/// Two boxes on each other: the part both have (nothing: a width or height of 0 or less).
fn both(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.0.max(b.0), a.1.max(b.1));
    (x0, y0, (a.0 + a.2).min(b.0 + b.2) - x0, (a.1 + a.3).min(b.1 + b.3) - y0)
}

fn area(r: Rect) -> i64 {
    i64::from(r.2.max(0)) * i64::from(r.3.max(0))
}

/// Whether the app copies the screen to see the game: `was`, and what it says of its newest picture. A copy of the game's
/// window alone, made for a moment while a result or menu screen is read, says nothing of the rest of the time.
fn copies_now(was: bool, game: &Game) -> bool {
    game.screen_copy || (was && (game.burst || game.source != capture::WINDOW_CAPTURE))
}

/// Whether one of these windows hides the game's rows (their box on the screen) from a copy of the screen: it lies on
/// a good part of them, or on their bars at the left (without its bar no row is found), and is in such copies. (Idyll
/// Helper leaves its ordinary window, all but unseen, under the one it keeps out of copies: that one is no window over
/// the rows.)
fn hides(rows: Rect, over: &[Over]) -> bool {
    let bars = (rows.0, rows.1, (rows.2 * 35 / 934).max(1), rows.3);
    over.iter().any(|o| {
        !o.kept_out
            && (area(both(o.at, rows)) * 100 >= area(rows) * 15 || area(both(o.at, bars)) * 2 >= area(bars))
            && !over.iter().any(|k| k.kept_out && k.process == o.process && lies_in(o.at, k.at))
    })
}

/// Whether a window is said to hide the rows: `was` it said so far, `found` one now, and how long before this look the
/// last one was, if that found one too. It takes two looks in a row: a map that comes back, as it does each time the
/// game comes to the front, has its ordinary window there a moment before the one it keeps out of copies.
fn in_the_way(was: bool, found: bool, before: Option<Duration>) -> bool {
    found && (was || before.is_some_and(|ago| ago < OVER * 2))
}

/// Whether one of these windows lies on what the game says: on a fifth of one of its rows or notices at the least (their
/// boxes, and the windows', on the game's picture).
fn covers(windows: &[Rect], said: &[Rect]) -> bool {
    said.iter().any(|s| area(*s) > 0 && windows.iter().any(|w| area(both(*w, *s)) * 5 >= area(*s)))
}

/// A sheet as large as the game's picture once was, with nothing on it: the DPS meter's for "You're being attacked" stays
/// where it was for the rest of its run. By its shape: no map, notice or DPS window is this large and this wide.
fn a_sheet(at: Rect, client: Rect) -> bool {
    area(at) * 10 >= area(client) && (1.3..=3.6).contains(&(f64::from(at.2) / f64::from(at.3.max(1))))
}

/// What of such a window hides the game, on the game's picture: of Sanctum Helper's map without the empty border round it
/// (175 units on each side, 30 where the game's edge cuts it off), of Idyll Helper's without the room for words under it
/// (the map is a square at the top of its window). `owners`: the processes of the DPS meter and of Sanctum Helper.
fn solid(o: &Over, owners: (u32, u32), client: Rect, k: f64) -> Rect {
    let (x, y, w, h) = (o.at.0 - client.0, o.at.1 - client.1, o.at.2, o.at.3);
    if o.process == owners.0 {
        return (x, y, w, h);
    }
    if o.process != owners.1 {
        return (x, y, w, h.min(w));
    }
    let empty = |cut_off: bool| (if cut_off { 30.0 * k } else { 175.0 * k }).round() as i32;
    let (left, top, right, foot) = (empty(x <= 0), empty(y <= 0), empty(x + w >= client.2), empty(y + h >= client.3));
    (x + left, y + top, (w - left - right).max(0), (h - top - foot).max(0))
}

/// Whether as good as all of a box lies in another one.
fn lies_in(o: Rect, other: Rect) -> bool {
    area(both(other, o)) * 10 >= area(o) * 9
}

/// The first two of the game's own rows, from the list's corner on (left, top, right, foot; units).
const GAMES_OWN: (f64, f64, f64, f64) = (0.0, 0.0, 934.0, 248.0);

/// Where the corner of the feed (the first row's left edge, the list's top) or of the notice of a catch is on a game
/// picture `size`: where the player put it (`place`: shares of the picture across and down), else to the right of the map
/// that lies over the game's own, along its top (`maps`: such windows on the game's picture), or, where none does, where
/// that is with Idyll Helper's map as it starts. `by`: how large it is shown. What is drawn there is kept on the picture
/// (`held_on`).
pub fn corner(what: What, place: Option<(f64, f64)>, p: &Place, (cw, ch): (i32, i32), maps: &[Rect], by: f64) -> (f64, f64) {
    let [(right, down), begins, (wide, high)] = what.measures();
    match place {
        Some((x, y)) => (x * f64::from(cw), y * f64::from(ch)),
        None => {
            // (what is seen of it first, its corner last)
            let of = |(x, y): (f64, f64)| (x + begins.0 * by * p.k, y + begins.1 * by * p.k);
            let first = (p.left + (MAP.0 + right) * p.k, p.top + (MAP.1 + down) * p.k);
            // (the largest of those that lie over the first two of the game's own rows)
            let own = p.boxed(GAMES_OWN, 0);
            let map = maps.iter().filter(|m| area(both(**m, own)) * 5 >= area(own)).max_by_key(|m| area(**m));
            let (mut x, y) = map.map_or(first, |m| (f64::from(m.0 + m.2) + right * p.k, f64::from(m.1) + down * p.k));
            // (as large as three rows are, or a notice; right of whatever else is there, and of what is there then)
            for _ in 0..4 {
                let feed = (x as i32, y as i32, (wide * by * p.k) as i32, (high * by * p.k) as i32);
                let Some(edge) = maps.iter().filter(|m| area(both(**m, feed)) > 0).map(|m| m.0 + m.2).max() else { break };
                x = f64::from(edge) + right * p.k;
            }
            // (no room beside it on the picture: where it would be without it)
            of(if x + wide * by * p.k > f64::from(cw) { first } else { (x, y) })
        }
    }
}

/// Rows and something to use (`cards` of them), both shown, each with its corner on the game's picture `high` pixels tall and
/// how large it is shown. Where one would lie on the other the rows stand under it, as far down as in the game; or, where
/// the picture has no room for them there, it stands over them.
fn apart(rows: ((f64, f64), f64), card: ((f64, f64), f64), cards: usize, p: &Place, high: i32) -> ((f64, f64), (f64, f64)) {
    let (down, many) = rows::under(cards);
    let ((rx, ry), (cx, cy), rk, ck) = (rows.0, card.0, rows.1 * p.k, card.1 * p.k);
    let (wide, list, tall, high) = (934.0, many as f64 * 136.0 * rk, down * ck, f64::from(high));
    if rx >= cx + wide * ck || cx >= rx + wide * rk || ry >= cy + tall || cy + 40.0 * ck >= ry + list {
        return (rows.0, card.0);
    }
    if cy + tall + list <= high {
        return ((rx, cy + tall), card.0);
    }
    let ry = ry.min(high - list);
    ((rx, ry), (cx, ry - tall))
}

/// What the player drags to where one of them is to stand: three rows of our own, or a notice of our own, with what to do.
fn sample(what: What, p: &Place) -> Option<Drawing> {
    let tall = 56.0 * p.k;
    match what {
        What::Rows => {
            let words = ["Hold Alt and drag me", "Pull a corner to resize me", "Right-click me when done"].map(|say| crate::words::cover(say, tall));
            let rows: Vec<Lifted> = words.iter().enumerate().map(|(i, w)| rows::sample(p, i, [4, 3, 2][i], (&w.0, w.1, w.2))).collect();
            // (the frame a little way from the words)
            rows::draw(&rows::as_lifted(&rows), p).map(|d| Drawing { seen: (d.seen.0, d.seen.1, d.seen.2 + 16.0 * p.k, d.seen.3), ..d })
        }
        What::Catch => {
            let [a, b] = ["Catches show here", "Alt + drag, corners: size, right-click: done"].map(|say| crate::words::cover_in(say, tall * 0.8, cards::SAMPLE_WORDS * p.k));
            Some(cards::sample(p, [(&a.0, a.1, a.2), (&b.0, b.1, b.2)]))
        }
        What::Others => {
            let [a, b] = ["Messages show here", "Alt + drag, corners: size, right-click: done"].map(|say| crate::words::cover_in(say, tall * 0.8, notices::SAMPLE_WORDS * p.k));
            Some(notices::sample(p, [(&a.0, a.1, a.2), (&b.0, b.1, b.2)]))
        }
    }
}

/// What shows the player how things come, stay and go: of each kind that is wanted something of our own, from when to when the
/// game would have it (seconds): as long as its rows stand, and rows one after another.
fn samples(wanted: &Wanted, p: &Place) -> Vec<(What, Told, (f64, f64))> {
    const STANDS: f64 = 3.0;
    let tall = 56.0 * p.k;
    let mut out = vec![];
    if wanted.rows {
        for (i, say) in ["This is how they come", "how long they stay", "and how they go"].into_iter().enumerate() {
            let w = crate::words::cover(say, tall);
            let from = 0.7 * i as f64;
            out.push((What::Rows, rows::told(rows::sample(p, i, [4, 3, 2][i], (&w.0, w.1, w.2)), crate::canvas::another(), p), (from, from + STANDS)));
        }
    }
    if wanted.catch {
        let [a, b] = ["What you catch", "comes, stays and goes like this"].map(|say| crate::words::cover_in(say, tall * 0.8, cards::SAMPLE_WORDS * p.k));
        out.push((What::Catch, flat(cards::sample(p, [(&a.0, a.1, a.2), (&b.0, b.1, b.2)]), Some(p.top), p), (0.0, STANDS)));
    }
    if wanted.others {
        let [a, b] = ["The game's messages", "come, stay and go like this"].map(|say| crate::words::cover_in(say, tall * 0.8, notices::SAMPLE_WORDS * p.k));
        out.push((What::Others, flat(notices::sample(p, [(&a.0, a.1, a.2), (&b.0, b.1, b.2)]), None, p), (0.0, STANDS)));
    }
    out
}

/// A sample that is drawn in one, for its stage. `top`: where its own corner is, if something sticks out over that.
fn flat(d: Drawing, top: Option<f64>, p: &Place) -> Told {
    let from = (p.left, top.unwrap_or(d.seen.1));
    let seen = (d.seen.0 - from.0, d.seen.1 - from.1, d.seen.2 - from.0, d.seen.3 - from.1);
    Told {
        id: crate::canvas::another(), turn: 0, live: true, fades: false, sure: true, missed: false, at: d.at, size: d.size, most: 1.0, hints: None, hint: 0.0, ring: 0.0,
        from, seen, wide: seen.2 - seen.0, next: seen.3 + APART * p.k, face: stage::Face::Flat(Rc::new(d.rgba)),
    }
}

/// Where on the game's picture what is on a stage may be as it comes, stands and goes with its corner there: no part of that is
/// past the picture's edges.
fn room_at(s: &Stage, m: &Motion, p: &Place, by: f64, at: (f64, f64), (cw, ch): (i32, i32)) -> Rect {
    let ((right, down), (w, h)) = s.room(m, p, by);
    both(((at.0 - right).floor() as i32, (at.1 - down).floor() as i32, w.ceil() as i32 + 1, h.ceil() as i32 + 1), (0, 0, cw, ch))
}

/// Blocks of several kinds, in the order they came up: each one's corner, and what is seen of it from there. Where each stands
/// so that none lies on one that was there before it: right under that, or, where the picture has no room for it there, over
/// it; and where it was to stand, if there is room neither way.
fn clear_of(blocks: &[((f64, f64), Bounds)], (_, ch): (i32, i32), gap: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = vec![];
    for (at, seen) in blocks {
        // (from where to where up and down those before it reach that it would lie on, standing so far down)
        let on = |y: f64| {
            let lies = out.iter().zip(blocks).filter(|((ox, oy), (_, s))| at.0 + seen.0 < ox + s.2 && ox + s.0 < at.0 + seen.2 && y + seen.1 < oy + s.3 && oy + s.1 < y + seen.3);
            lies.map(|((_, oy), (_, s))| (oy + s.1, oy + s.3)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        };
        let clear = |down: bool| {
            let mut y = at.1;
            for _ in 0..blocks.len() {
                let Some((top, foot)) = on(y) else { break };
                y = if down { foot + gap - seen.1 } else { top - gap - seen.3 };
            }
            y
        };
        let (under, over) = (clear(true), clear(false));
        out.push((at.0, if under + seen.3 <= f64::from(ch) { under } else if over + seen.1 >= 0.0 { over } else { at.1 }));
    }
    out
}

/// What of a drawing has to be on the screen, from the corner of the game's own on.
fn seen_from(d: &Drawing, p: &Place) -> Bounds {
    (d.seen.0 - p.left, d.seen.1 - p.top, d.seen.2 - p.left, d.seen.3 - p.top)
}

/// A corner, anywhere on the picture: moved only as far as what has to be seen of the drawing (`seen`, from the corner:
/// left, top, right, foot) would be past the picture's edge. (More than there is room for: its left and its top are seen.)
/// So rows that come under the last one there is room for push those above them up, as the game's own do.
pub fn held_on((x, y): (f64, f64), seen: Bounds, (cw, ch): (i32, i32)) -> (f64, f64) {
    (x.min(f64::from(cw) - seen.2).max(-seen.0), y.min(f64::from(ch) - seen.3).max(-seen.1))
}

/// The part of a drawing that is on the game's picture when it is put there: its pixels, its size, its corner. (Beyond the
/// picture there may be another screen, which its shadows have no business on.)
fn cut(d: Drawing, (x, y): (i32, i32), (cw, ch): (i32, i32)) -> (Vec<u8>, (usize, usize), (i32, i32)) {
    let (w, h) = (d.size.0 as i32, d.size.1 as i32);
    let (x0, y0) = (x.max(0), y.max(0));
    let (wide, high) = (((x + w).min(cw) - x0).max(0) as usize, ((y + h).min(ch) - y0).max(0) as usize);
    if (wide, high) == d.size {
        return (d.rgba, d.size, (x, y));
    }
    let mut rgba = Vec::with_capacity(wide * high * 4);
    for line in 0..if wide > 0 { high } else { 0 } {
        let from = (((y0 - y) as usize + line) * d.size.0 + (x0 - x) as usize) * 4;
        rgba.extend_from_slice(&d.rgba[from..from + wide * 4]);
    }
    (rgba, (wide, high), (x0, y0))
}

/// The places whose narrow parts lie where this one's does (the same scale, the list higher, lower or a little to
/// the side): looked at together with it, since one's rows may show in the other's part.
fn beside(places: &[Place], at: usize) -> Vec<usize> {
    let c = places[at].column();
    (0..places.len())
        .filter(|i| {
            let o = places[*i].column();
            *i == at || ((places[*i].k / places[at].k - 1.0).abs() < 0.04 && o.0 < c.0 + c.2 && c.0 < o.0 + o.2)
        })
        .collect()
}

/// What only looked like a notice is let be (`dull`: until when, and when it was last seen) for as long as it is there:
/// what comes after it has gone is another. `there`: where one is in this picture.
fn not_dull(dull: &mut Option<(Instant, Instant)>, there: Option<usize>, now: Instant) -> Option<usize> {
    match dull {
        Some((until, seen)) if now < *until && now.duration_since(*seen) < GONE => {
            if there.is_some() {
                *seen = now;
            }
            None
        }
        _ => {
            *dull = None;
            there
        }
    }
}

#[cfg(test)]
impl Feed {
    /// Where each of what is shown there is, from the list's corner on, and how strongly it shows.
    pub fn each(&self, what: What, p: &Place, by: f64) -> Vec<(Bounds, f32)> {
        match what {
            What::Rows => self.on_screen.each(p, by),
            What::Catch => self.on_card.each(p, by),
            What::Others => self.on_notice.each(p, by),
        }
    }
}

impl Feed {
    /// `parent`: aLogs' process, if it started this.
    pub fn new(parent: Option<u32>) -> Feed {
        Feed::with(parent, Window::new())
    }

    fn with(parent: Option<u32>, window: Window) -> Feed {
        let now = Instant::now();
        let state = window.why_not().map_or(State::NoPicture, |why| State::NoWindow(why.to_string()));
        Feed {
            reader: Reader::new(), window, more: [None, None], sheets: Default::default(), stages: What::ALL.map(Stage::new), staged: false, stirred: (now, false), trying: None, rows: Rows::default(), on_screen: Shown::default(), cards: Cards::default(), on_card: cards::Shown::default(), notices: Notices::default(), on_notice: notices::Shown::default(), others: false, parent, part: Part::Narrow,
            asked: None, barred: now, comers: vec![], card_coming: None, card_dull: None, card_fails: 0, notice_coming: None, notice_dull: None, notice_fails: 0, lifted: false, last: vec![], last_cards: vec![], last_notices: vec![], standing: false, pictured: now, next_look: now, stepped: now, eased: false, drew: Duration::ZERO, size: (0, 0), places: vec![], at: 0, rounds: 0, late: 0, held: 0,
            sure: false, known: HashMap::new(), learned: false, checked: false, dull: vec![], large: Large::default(), looked_over: None, found_over: None, kept_out: vec![], kept_miss: None, scanned: None, bare: [None; 6], maps_at: None, sizes: [100; 3], changes: [false; 3], showing: What::Rows, moving: None,
            copied: false, copies: false, screen: None, state, notes: vec![], keep_misses: false, miss: None, over_rows: false, repeats: false, was_shown: false, waiting: false, cant_hide: false, looks: 0, pictures: 0, shown_rows: 0, shown_catches: 0, shown_others: 0,
            drawings: 0, game: None, screen_copy: false,
            #[cfg(test)]
            unseen: false,
            #[cfg(test)]
            lies: None,
            #[cfg(test)]
            maps: vec![],
            #[cfg(test)]
            steps_at: None,
            #[cfg(test)]
            stood: None,
        }
    }

    pub fn moving(&self) -> Option<What> {
        self.moving.as_ref().map(|m| m.what)
    }

    /// How many rows are on the screen, and how many notices of a catch (or what the game has of them, if that is more: while
    /// nothing covers those they are not shown again).
    pub fn on_screen(&self) -> (usize, usize) {
        (self.on_screen.len().max(self.stages[0].len()), self.on_card.len().max(self.stages[1].len()))
    }

    /// How many of the game's other messages.
    pub fn others_on_screen(&self) -> usize {
        self.on_notice.len().max(self.stages[2].len())
    }

    /// Whether there is anything of this kind to show.
    fn has(&self, what: What) -> bool {
        !match what {
            What::Rows => self.on_screen.is_empty(),
            What::Catch => self.on_card.is_empty(),
            What::Others => self.on_notice.is_empty(),
        }
    }

    /// For the log: how many rows were lifted out of a picture so far, and how many were only checked.
    pub fn work(&self) -> (u64, u64) {
        (self.rows.lifted, self.rows.checked)
    }

    /// What hides the game of the windows of aLogs and its plug-ins over it, on its picture (`k`: pixels to a unit there).
    fn maps_now(&mut self, game: usize, client: Rect, k: f64) -> Vec<Rect> {
        #[cfg(test)]
        if self.lies.is_some() {
            return self.maps.clone();
        }
        let owners = self.reader.owners();
        win::over(game, client).iter().map(|o| solid(o, owners, client, k)).filter(|m| area(*m) > 0).collect()
    }

    /// Whether what the game says now, of what the so manieth window shows (its boxes on the game's picture), is to be shown
    /// again.
    fn again(&mut self, n: usize, said: &[Rect], always: bool, game: usize, client: Rect, now: Instant) -> bool {
        #[cfg(test)]
        if let Some(lies) = self.lies {
            return lies && !said.is_empty();
        }
        if said.is_empty() || always {
            self.sheets[n].cover.nothing();
            return always && !said.is_empty();
        }
        if self.sheets[n].cover.looked.is_none_or(|t| now.duration_since(t) >= COVER) {
            let there = self.maps_now(game, client, self.places[self.at].k);
            let cover = &mut self.sheets[n].cover;
            cover.found(covers(&there, said), now);
            if cover.told.replace(cover.is) != Some(cover.is) {
                self.notes.push(format!("{} what the game says: {}", if cover.is { "a window of aLogs or a plug-in lies on" } else { "nothing lies on" }, if cover.is { "shown again" } else { "not shown again" }));
            }
        }
        self.sheets[n].cover.is
    }

    /// One of the windows, if it has been made.
    fn window(&mut self, n: usize) -> Option<&mut Window> {
        if n == 0 { Some(&mut self.window) } else { self.more[n - 1].as_mut() }
    }

    /// One of the windows not seen any more; it comes up anew when there is something to show on it.
    fn put_away(&mut self, n: usize) {
        if let Some(window) = self.window(n) {
            window.hide();
        }
        (self.sheets[n].corner, self.sheets[n].lies) = (None, None);
    }

    /// The boxes on the game's picture of what the game says of this kind now.
    fn said(&self, what: What, p: &Place) -> Vec<Rect> {
        match what {
            What::Rows => self.on_screen.boxes(p),
            What::Catch => self.on_card.boxes(p),
            What::Others => self.on_notice.boxes().iter().map(|b| (b.0, b.1, b.2 - b.0, b.3 - b.1)).collect(),
        }
    }

    /// What of it has to be on the screen, from its corner on, so many times as large.
    fn seen(&self, what: What, p: &Place, by: f64) -> Option<Bounds> {
        match what {
            What::Rows => self.on_screen.seen(p, by),
            What::Catch => self.on_card.seen(p, by),
            What::Others => self.on_notice.seen(p, by),
        }
    }

    fn drawn(&self, what: What, p: &Place, goes: Goes) -> Option<Drawing> {
        match what {
            What::Rows => self.on_screen.drawn(p, goes),
            What::Catch => self.on_card.drawn(p, goes),
            What::Others => self.on_notice.drawn(p, goes),
        }
    }

    /// What is shown of this kind on one of the two windows, its corner to stand at `place` (`Sheet::stands`): its pixels, how
    /// many across and down, and its corner on the game's picture.
    fn laid(&mut self, n: usize, (what, place): (What, (f64, f64)), by: f64, p: &Place, size: (i32, i32), anew: bool) -> Option<(Vec<u8>, (usize, usize), (i32, i32))> {
        let seen = self.seen(what, p, by)?;
        // (all that says something on the game's picture: where it would be past an edge, moved that far. One that needed more
        // room to its right keeps it until all of them are gone: they don't go back and forth)
        let to = self.sheets[n].stands(place, seen, size, anew);
        let d = self.drawn(what, p, Goes { by, to })?;
        let at = d.at;
        Some(cut(d, at, size))
    }

    /// What is shown now, on each of the two windows. What shows goes first, then the next comes, at its own place; only
    /// rows and something to use are there together.
    fn shows(&mut self) -> [Option<What>; 2] {
        if !self.has(self.showing) {
            self.showing = What::ALL.into_iter().find(|w| self.has(*w)).unwrap_or(self.showing);
        }
        let together = self.showing != What::Catch && self.has(What::Rows) && self.on_notice.to_use() > 0;
        ON.map(|on| on.iter().copied().find(|w| self.has(*w) && (*w == self.showing || together && *w != What::Catch)))
    }

    /// The first of the places the list may be at that is this one.
    fn place_of(&self, p: &Place) -> Option<usize> {
        self.places.iter().position(|q| q.near(p, 0.01, 6.0))
    }

    /// The player wants to move the feed, or the notice of a catch: one of our own comes up where it stands, to drag.
    pub fn begin_move(&mut self, what: What) {
        if self.moving.is_none() && self.window.why_not().is_none() {
            self.trying = None;
            (self.moving, self.maps_at) = (Some(Moving::new(what)), None);
            self.large.again();
            self.forget();
        }
    }

    /// Moving is over. With `keep`, and if the player dragged it or gave it another size: what it was, and where it stands
    /// and how large it is now (to be saved).
    pub fn end_move(&mut self, keep: bool) -> Option<Moved> {
        let m = self.moving.take()?;
        self.window.takes_mouse(false);
        self.window.hide();
        self.waiting = false;
        let (cw, ch) = m.made_for;
        let at = (keep && m.dragged && cw > 0 && ch > 0).then(|| (m.stood.0 / f64::from(cw), m.stood.1 / f64::from(ch)));
        let size = (keep && m.turned.is_some()).then_some(m.size);
        (at.is_some() || size.is_some()).then_some(Moved { what: m.what, at, size })
    }

    /// A move while the game is not on the screen (the player pressed Move it on aLogs' page with the game minimised,
    /// or before aLogs had a picture of it): the sample waits, unseen, until the game is back or a minute has passed.
    fn wait_move(&mut self) -> Option<Moved> {
        let Some(m) = &mut self.moving else {
            // (and so do the samples that show how things come and go)
            let late = |t: &Trying| t.began.is_some() || t.asked.elapsed() > MOVE_IDLE;
            if self.trying.as_ref().is_some_and(late) {
                self.trying = None;
            }
            self.waiting = self.trying.is_some();
            return None;
        };
        m.shown_at = None;
        // (its window lets go of the mouse, and nobody hears of that while it waits; what it was pulled to is kept now)
        (m.held, m.grip) = (None, None);
        let over = m.touched.elapsed() > MOVE_IDLE;
        let size = if over { None } else { m.turned.take().map(|_| Moved { what: m.what, at: None, size: Some(m.size) }) };
        self.window.takes_mouse(false);
        self.window.hide();
        self.waiting = true;
        if over { self.end_move(true) } else { size }
    }

    /// What to say while there is no picture of the game to look at. `large`: a window that may be too large is before
    /// the player. `some`: a look, or a move, is wanted.
    fn unseen(&self, large: bool, some: bool, otherwise: State) -> State {
        if self.large.in_vain() {
            // (also at the page, with the game minimised, and after Move it: no sample comes up over such a window)
            State::TooLarge
        } else if self.moving.is_some() {
            State::Moving
        } else if self.trying.is_some() {
            State::Trying
        } else if large && !some {
            // (nobody asks for a picture, so none is waited for)
            State::Off
        } else {
            otherwise
        }
    }

    /// The game's picture has another size: nothing lifted before fits it.
    fn resized(&mut self, size: (i32, i32)) {
        self.forget();
        (self.size, self.places, self.at, self.held, self.sure) = (size, Place::all(size.0, size.1), 0, 0, false);
        (self.rounds, self.checked, self.looked_over) = (0, false, None);
        self.dull.clear();
        if let Some(at) = self.known.get(&size).and_then(|p| self.place_of(p)) {
            (self.at, self.sure) = (at, true);
        }
        // (at 16:9 the list was seen where the game's files have it: there from the start, unless rows say otherwise)
        self.sure |= (f64::from(size.0) * 9.0 / (f64::from(size.1) * 16.0) - 1.0).abs() < 0.01;
        self.notes.push(format!(
            "the game's picture is {} x {}: the list may be at {} places{}",
            size.0, size.1, self.places.len(), if self.sure { format!("; it is taken to be at place {}", self.at) } else { String::new() }
        ));
    }

    /// Nothing shown and nothing remembered of the rows: the next look starts anew.
    fn blank(&mut self) {
        self.on_screen.clear();
        self.on_card.clear();
        self.on_notice.clear();
        for n in 0..self.sheets.len() {
            self.put_away(n);
            self.sheets[n].cover.nothing();
        }
        self.stages.iter_mut().filter(|s| !s.is_empty()).for_each(Stage::clear);
        // (what comes next sets out from the beginning of its way)
        (self.eased, self.stirred.1) = (false, false);
        (self.repeats, self.was_shown) = (false, false);
        self.anew();
    }

    /// Nothing is there (any more): the narrow parts again.
    fn anew(&mut self) {
        self.rows.clear();
        self.cards.clear();
        self.notices.clear();
        self.last.clear();
        self.last_cards.clear();
        self.last_notices.clear();
        self.comers.clear();
        (self.part, self.asked, self.card_coming, self.notice_coming, self.lifted, self.standing) = (Part::Narrow, None, None, None, false, false);
        self.at = self.known.get(&self.size).and_then(|p| self.place_of(p)).unwrap_or(0);
    }

    /// `blank`, and nothing asked of the app either.
    fn forget(&mut self) {
        self.blank();
        self.reader.rest();
    }

    /// A speck of the picture is asked for, so that aLogs takes one; or nothing is.
    fn ask_for_a_speck(&mut self, ask: bool) {
        if ask {
            self.reader.wake();
        } else {
            self.reader.rest();
        }
    }

    /// How long from one look to the next, as things are (ms).
    fn every(&self) -> u64 {
        match self.part {
            Part::Narrow => IDLE_MS,
            // (something to use alone, which may stand for minutes: a row under it is seen as soon as any other)
            Part::Rows(_) if self.standing && self.last.is_empty() => IDLE_MS,
            _ if self.standing => STAND_MS,
            _ => BUSY_MS,
        }
    }

    /// One turn. How long until the next one is wanted, and, once the player has finished moving something, what, and
    /// its new place.
    pub fn turn(&mut self, wanted: &Wanted) -> (Duration, Option<Moved>) {
        let now = Instant::now();
        let mouse = self.window.pump();
        self.window.again();
        if let Some(why) = self.window.why_not() {
            self.state = State::NoWindow(why.to_string());
            let saved = self.end_move(true);
            self.forget();
            return (Duration::from_millis(500), saved);
        }
        self.game = self.reader.game();
        // (its header has the size of what it took a picture of, and of nothing else)
        self.large.taken |= self.game.is_some_and(|g| too_large(g.size));
        // the game as the app has it: none while it has not said (it does with the first picture it takes for
        // anyone), or names a window that is no more (the game was closed, and maybe started again)
        let game = self.game.filter(|g| g.window != 0 && g.size.0 > 200 && g.size.1 > 200 && win::is_window(g.window));
        self.copied |= game.is_some_and(|g| g.screen_copy);
        self.copies = game.map_or(self.copies, |g| copies_now(self.copies, &g));
        let some = wanted.any() || self.moving.is_some() || self.trying.is_some();
        let Some(game) = game else {
            let front = win::front_game();
            let large = front.is_some_and(|(_, size)| self.large.is(size));
            if front.is_some() && !large {
                self.large.anew();
            }
            self.blank();
            // (with a game in front, and nobody asking yet: this asks for a speck of it)
            let ask = self.game.is_some() && front.is_some_and(|(window, _)| !large || some && self.large.ask(window, now));
            self.ask_for_a_speck(ask);
            self.state = self.unseen(large, some, State::NoPicture);
            return (Duration::from_millis(500), self.wait_move());
        };
        let there = win::on_screen(game.window);
        let Some(client) = there.filter(|c| !self.large.is((c.2, c.3))) else {
            // (minimised; or larger than aLogs may take pictures of: it is asked while a look would be wanted)
            self.blank();
            let front = there.is_some() && win::in_front(game.window);
            let ask = front && some && self.large.ask(game.window, now);
            self.ask_for_a_speck(ask);
            self.state = self.unseen(front, some, if front { State::NoPicture } else { State::NotInFront });
            return (Duration::from_millis(500), self.wait_move());
        };
        self.large.anew();
        if self.moving.is_some() {
            return self.move_turn(mouse, wanted, game, client, now);
        }
        if self.trying.is_some() {
            return (self.try_turn(wanted, game, client, now), None);
        }
        if self.size != game.size {
            self.resized(game.size);
        }
        // (While the meter has the app copy the game's window alone, a look costs the game a held frame, but only where
        // the app copies the screen otherwise: with the game's window alone at all times, rows go on being read.)
        let burst = game.burst && self.copies;
        if !win::in_front(game.window) || burst {
            self.state = if burst { State::Waiting } else { State::NotInFront };
            self.forget();
            return (Duration::from_millis(250), None);
        }
        if !wanted.any() {
            self.state = State::Off;
            self.forget();
            return (Duration::from_millis(250), None);
        }
        // (The app copies the one screen the game is on. Where the part wanted is not on it, as with a window that hangs
        // over the screen's left edge, there is no picture of it, and the app, asked for one, would go round without a
        // pause.)
        if self.copies {
            if self.screen.is_none_or(|s| s.0 != client) {
                self.screen = win::screen(game.window).map(|s| (client, s));
            }
            let (part, _) = self.part_now(game.size);
            if self.screen.is_some_and(|s| area(both((client.0 + part.0, client.1 + part.1, part.2, part.3), s.1)) == 0) {
                // (asked anew at the next turn: the screen may have changed its size while the game's window stayed where it is)
                self.screen = None;
                self.state = State::NoPicture;
                self.forget();
                return (Duration::from_millis(500), None);
            }
        }
        // (switched off on the page while it is on the screen)
        let others = self.part == Part::Others || self.notices.any() || self.has(What::Others);
        if (!wanted.rows && matches!(self.part, Part::Rows(_))) || (!wanted.catch && self.part == Part::Catch) || (!wanted.others && others) {
            self.blank();
        }

        // a look
        if now >= self.next_look {
            let wait = self.look(game, client, wanted, now);
            self.next_look = Instant::now() + wait;
        }
        let p = self.places[self.at];
        // (a window over the game's rows, where aLogs copies the screen: nobody can read under it, and the page says so)
        if self.over_rows && !self.copies {
            self.over_rows = false;
            self.notes.push("aLogs sees the game's window alone now: what lies over it is not in the picture".to_string());
        }
        if self.copies && self.looked_over.is_none_or(|t| now.duration_since(t) > OVER) {
            self.looked_over = Some(now);
            let rows = (client.0 + p.left as i32, client.1 + p.top as i32, (934.0 * p.k) as i32, (2.0 * 136.0 * p.k) as i32);
            let over = win::over(game.window, client);
            self.kept_out = over.iter().filter(|o| o.kept_out).map(|o| o.at).collect();
            let found = hides(rows, &over);
            let hidden = in_the_way(self.over_rows, found, self.found_over.map(|t| now.duration_since(t)));
            self.found_over = found.then_some(now);
            if hidden != self.over_rows {
                self.over_rows = hidden;
                self.notes.push(format!("a window of aLogs or a plug-in lies on the game's rows, and in the copy of the screen: {}", if hidden { "yes" } else { "no more" }));
            }
        }

        (self.presents(wanted, game, client, now), None)
    }

    /// What the looks have found so far, a step on, on the screen; and how long until the next turn.
    fn presents(&mut self, wanted: &Wanted, game: Game, client: Rect, now: Instant) -> Duration {
        let p = self.places[self.at];
        // (how they come and go was set, or is as it was again, while something stands there)
        let staged = wanted.motion != Motion::UNSET;
        if std::mem::replace(&mut self.staged, staged) != staged {
            self.changes_over();
        }
        // (another size asked for on the page while it stands there: drawn anew)
        let sized = std::mem::replace(&mut self.sizes, wanted.sizes) != wanted.sizes;
        let changed = self.ease(self.clock()) || sized;
        let shows = self.shows();
        // Where aLogs copies the screen, the feed is not in the copy, or it is not shown: in the copy it would be
        // read back as the game's own rows. (Seen to at every turn: the app may begin to copy the screen, or a proof
        // picture may be taken, while the rows stand.)
        let out = self.copied || game.clean;
        let mut hidden = false;
        #[cfg(test)]
        if self.unseen {
            self.state = State::Watching(self.on_screen.len() + self.on_card.len() + self.on_notice.len());
            self.drawings += u64::from(changed && shows.into_iter().flatten().any(|w| self.drawn(w, &p, Goes::as_it_is(&p)).is_some()));
            let until = if changed { (now + Duration::from_millis(DRAW_MS)).min(self.next_look) } else { self.next_look };
            return until.saturating_duration_since(Instant::now()).max(Duration::from_millis(2));
        }
        if staged {
            self.sees(wanted, game, client, now);
            let (stirs, hidden) = self.plays(wanted, game, client, out, sized);
            self.repeats = self.stages.iter().any(|s| !s.is_empty());
            self.was_shown = !self.repeats && self.stages.iter().any(Stage::has_shown);
            return self.rests(now, stirs, hidden, &wanted.motion);
        }
        // What is shown again, and where its corner is to be: its own place; rows under something to use, where one would lie on
        // the other.
        let mut to: [Option<(What, (f64, f64))>; 2] = [None; 2];
        for (n, what) in shows.into_iter().enumerate() {
            if self.sheets[n].what != what {
                self.put_away(n);
                self.sheets[n].what = what;
            }
            let said = what.map_or(vec![], |w| self.said(w, &p));
            if self.again(n, &said, wanted.always, game.window, client, now)
                && let Some(what) = what
            {
                let place = wanted.at(what);
                if self.sheets[n].corner.is_none() && place.is_none() {
                    self.sheets[n].maps = self.maps_now(game.window, client, p.k);
                }
                to[n] = Some((what, corner(what, place, &p, game.size, &self.sheets[n].maps, wanted.size(what))));
            }
        }
        if let [Some((What::Rows, rows)), Some((What::Others, card))] = &mut to {
            (*rows, *card) = apart((*rows, wanted.size(What::Rows)), (*card, wanted.size(What::Others)), self.on_notice.to_use(), &p, game.size.1);
        }
        self.repeats = to.iter().any(Option::is_some);
        let began = Instant::now();
        let mut drew = false;
        for (n, to) in to.into_iter().enumerate() {
            let Some((what, place)) = to else {
                self.put_away(n);
                continue;
            };
            let window = if n == 0 { &mut self.window } else { self.more[n - 1].get_or_insert_with(|| self.window.another()) };
            window.again();
            if window.why_not().is_some() {
                // (no second window on this PC: tried again in a moment)
                self.put_away(n);
            } else if out && !window.out_of_copies(true) && (self.copies || game.clean) {
                self.put_away(n);
                (hidden, self.cant_hide) = (true, true);
            } else if ON[n].iter().any(|w| self.changes[*w as usize]) || sized || self.sheets[n].at != place || !window.shown() {
                self.cant_hide &= !out;
                let anew = self.sheets[n].corner.is_none() || sized;
                let Some((rgba, size, at)) = self.laid(n, (what, place), wanted.size(what), &p, game.size, anew) else { continue };
                let room = room(&p, ON[n], wanted.sizes);
                let stands = window_at(at, room, game.size);
                (self.sheets[n].corner, self.sheets[n].at) = (Some(stands), place);
                if let Some(window) = self.window(n) {
                    if !out {
                        window.out_of_copies(false);
                    }
                    window.show(&rgba, size, ((at.0 - stands.0) as usize, (at.1 - stands.1) as usize), (client.0 + stands.0, client.1 + stands.1), room);
                }
                self.drawings += 1;
                drew = true;
            } else if let Some((x, y)) = self.sheets[n].corner {
                // (the game's window was moved on the screen: the feed goes with it)
                window.move_to((client.0 + x, client.1 + y));
            }
        }
        if drew {
            self.drew = began.elapsed();
        }
        self.rests(now, changed && self.repeats, hidden, &wanted.motion)
    }

    /// What time it is (in a made-up play: that play's).
    fn clock(&self) -> Instant {
        #[cfg(test)]
        if let Some(at) = self.steps_at {
            return at;
        }
        Instant::now()
    }

    /// From one of the two ways to show things to the other: nothing of the one before is left.
    fn changes_over(&mut self) {
        for n in 0..self.sheets.len() {
            self.put_away(n);
            self.sheets[n].cover.nothing();
        }
        self.stages.iter_mut().for_each(Stage::clear);
        (self.stirred.1, self.was_shown) = (false, false);
    }

    /// What the feed is doing, and how long until its next turn: soon while something on the screen moves, else when the next
    /// look is due, a map may have come or gone, or something has stood its time.
    fn rests(&mut self, now: Instant, stirs: bool, hidden: bool, motion: &Motion) -> Duration {
        // (no picture from the app for seconds, though the game is in front: it is not watching anything)
        self.state = if hidden {
            State::CantHide
        } else if now.duration_since(self.pictured) > Duration::from_secs(3) {
            State::NoPicture
        } else {
            State::Watching(self.on_screen.len() + self.on_card.len() + self.on_notice.len())
        };
        self.until(now, stirs, motion).saturating_duration_since(self.clock()).max(Duration::from_millis(2))
    }

    /// When the next turn is wanted.
    fn until(&self, now: Instant, stirs: bool, motion: &Motion) -> Instant {
        let step = Duration::from_millis(if self.drew > LONG_DRAW { SLOW_DRAW_MS } else { DRAW_MS });
        let mut until = if stirs { (now + step).min(self.next_look) } else { self.next_look };
        // (a map may come over what the game says, or go, at any moment)
        for looked in self.sheets.iter().filter_map(|s| s.cover.looked) {
            until = until.min(looked + COVER);
        }
        for due in self.stages.iter().filter_map(|s| s.due(motion)) {
            until = until.min(due);
        }
        until
    }

    /// What the game says of each kind now goes to its stage, and whether something lies on that.
    fn sees(&mut self, wanted: &Wanted, game: Game, client: Rect, now: Instant) {
        let p = self.places[self.at];
        for what in What::ALL {
            let (i, n) = (what as usize, window_of(what));
            if !wanted.has(what) {
                if !self.stages[i].is_empty() {
                    self.stages[i].clear();
                }
                self.sheets[n].cover.nothing();
                continue;
            }
            let said = self.said(what, &p);
            let shown = self.again(n, &said, wanted.always, game.window, client, now);
            let there = match what {
                What::Rows => self.on_screen.tells(&p),
                What::Catch => self.on_card.tells(&p),
                What::Others => self.on_notice.tells(&p),
            };
            // (one of them is about to come up: beside the map that is there now. Where that is another place than before, those
            // that stand there go along)
            if shown && wanted.at(what).is_none() && self.stages[i].takes(&there) {
                let maps = self.maps_now(game.window, client, p.k);
                if self.stages[i].is_empty() || wanted.always || covers(&maps, &said) {
                    self.goes_beside(what, maps, wanted, &p, game.size);
                }
            }
            self.puts(what, &there, shown, wanted, &p, game.size, now);
        }
    }

    /// This kind is to stand beside these maps now: what is there already goes over to that, evenly.
    fn goes_beside(&mut self, what: What, maps: Vec<Rect>, wanted: &Wanted, p: &Place, size: (i32, i32)) {
        let (s, there) = (&mut self.stages[what as usize], &mut self.sheets[window_of(what)].maps);
        if !s.is_empty() {
            let [was, is] = [&*there, &maps].map(|maps| corner(what, None, p, size, maps, wanted.size(what)));
            s.drifts = (s.drifts.0 + was.0 - is.0, s.drifts.1 + was.1 - is.1);
        }
        *there = maps;
    }

    /// The same for one kind: `there` is what the game says of it.
    #[allow(clippy::too_many_arguments)]
    fn puts(&mut self, what: What, there: &[Told], shown: bool, wanted: &Wanted, p: &Place, size: (i32, i32), now: Instant) {
        let (by, p) = (wanted.size(what), self.stages[what as usize].place(there, p));
        let at = corner(what, wanted.at(what), &p, size, &self.sheets[window_of(what)].maps, by);
        self.stages[what as usize].sees(there, shown, &wanted.motion, now, &p, (at, by, size));
    }

    /// A step on for what is on the stages: which of them changed, and where each one's corner is now on the game's picture
    /// (none: nothing is on it). Those that came first stay where they are, and none lies on another.
    fn steps(&mut self, wanted: &Wanted, p: &Place, size: (i32, i32), now: Instant) -> [(bool, Option<(f64, f64)>); 3] {
        let since = now.duration_since(self.stirred.0).as_secs_f64().min(0.25);
        let dt = if self.stirred.1 { since } else { since.min(DRAW_MS as f64 / 1000.0) };
        let mut out = [(false, None); 3];
        for (s, out) in self.stages.iter_mut().zip(&mut out) {
            out.0 = s.step(dt, now, &wanted.motion);
        }
        let mut order: Vec<What> = What::ALL.into_iter().filter(|w| !self.stages[*w as usize].is_empty()).collect();
        order.sort_by_key(|w| self.stages[*w as usize].came);
        let mut blocks: Vec<((f64, f64), Bounds)> = vec![];
        for what in &order {
            let (by, s) = (wanted.size(*what), &mut self.stages[*what as usize]);
            let at = corner(*what, wanted.at(*what), &s.last, size, &self.sheets[window_of(*what)].maps, by);
            let Some(seen) = s.seen(by) else { continue };
            let drifts = s.drifts;
            s.drifts = (stage::aside(Some(drifts.0), 0.0, dt), stage::aside(Some(drifts.1), 0.0, dt));
            out[*what as usize].0 |= s.drifts != drifts;
            blocks.push((held_on((at.0 + s.drifts.0, at.1 + s.drifts.1), seen, size), seen));
        }
        for ((what, own), to) in order.iter().zip(&blocks).zip(clear_of(&blocks, size, APART * p.k)) {
            let s = &mut self.stages[*what as usize];
            let was = s.aside;
            s.aside = Some(stage::aside(was, to.1 - own.0.1, dt));
            let out = &mut out[*what as usize];
            let at = (own.0.0, own.0.1 + s.aside.unwrap_or(0.0));
            s.stands_at(at, &wanted.motion);
            (out.0, out.1) = (out.0 || s.aside != was, Some(at));
        }
        self.stirred = (now, out.iter().any(|o| o.0));
        out
    }

    /// What is on the stages, a step on, on the screen, each kind on its own window. Whether anything moves; and whether it can't
    /// be shown because Windows won't keep it out of copies of the screen.
    fn plays(&mut self, wanted: &Wanted, game: Game, client: Rect, out: bool, sized: bool) -> (bool, bool) {
        let p = if game.size == self.size { self.places[self.at] } else { Place::of(game.size.0, game.size.1) };
        let (began, now) = (Instant::now(), self.clock());
        let steps = self.steps(wanted, &p, game.size, now);
        let (mut drew, mut hidden) = (false, false);
        for what in What::ALL {
            let (n, by, (changed, at)) = (window_of(what), wanted.size(what), steps[what as usize]);
            self.sheets[n].what = Some(what);
            let Some(at) = at else {
                self.put_away(n);
                continue;
            };
            let window = if n == 0 { &mut self.window } else { self.more[n - 1].get_or_insert_with(|| self.window.another()) };
            window.again();
            if window.why_not().is_some() {
                self.put_away(n);
                continue;
            }
            if out && !window.out_of_copies(true) && (self.copies || game.clean) {
                self.put_away(n);
                (hidden, self.cant_hide) = (true, true);
                continue;
            }
            self.cant_hide &= !out;
            let s = &mut self.sheets[n];
            if changed || s.at != at {
                s.moved = Some(now);
            }
            let rests = s.moved.is_none_or(|t| now.duration_since(t) >= RESTS);
            if !changed && !sized && s.at == at && window.shown() && !(rests && s.lies.is_some_and(|(sheet, needs)| is_large(sheet, needs))) {
                window.move_to((client.0, client.1));
                continue;
            }
            let stage = &self.stages[what as usize];
            let drawing = stage.drawn(by, at, (0, 0, game.size.0, game.size.1));
            (s.corner, s.at) = (Some((0, 0)), at);
            if !out {
                window.out_of_copies(false);
            }
            // (nothing of any of them can be seen just now: the first or the last moment of one that fades)
            let Some(d) = drawing else {
                window.hide();
                s.lies = None;
                continue;
            };
            let (needs, ways) = ((d.at.0, d.at.1, d.size.0 as i32, d.size.1 as i32), room_at(stage, &wanted.motion, &stage.last, by, at, game.size));
            // (the game's picture may have another size than when that was made)
            let was = s.lies.map(|l| l.0).filter(|l| both(*l, (0, 0, game.size.0, game.size.1)) == *l);
            let lies = sheet(was, needs, ways, stage.moves(), rests);
            s.lies = Some((lies, needs));
            window.lay(&d.rgba, d.size, ((d.at.0 - lies.0) as usize, (d.at.1 - lies.1) as usize), lies, (client.0, client.1, game.size.0, game.size.1));
            self.drawings += 1;
            drew = true;
        }
        if drew {
            self.drew = began.elapsed();
        }
        (self.stirred.1, hidden)
    }

    /// The player wants to see how things come, stay and go.
    pub fn begin_try(&mut self) {
        if self.moving.is_none() && self.window.why_not().is_none() {
            self.trying = Some(Trying { asked: Instant::now(), began: None, made_for: (0, 0), looked: None, all: vec![] });
            self.large.again();
            self.forget();
        }
    }

    /// A turn while samples show how things come, stay and go.
    fn try_turn(&mut self, wanted: &Wanted, game: Game, client: Rect, now: Instant) -> Duration {
        self.state = State::Trying;
        // (as with Move it: over the game, or over aLogs' own window, where the button is)
        if !(win::in_front(game.window) || self.parent.is_some_and(win::front_is)) {
            self.forget();
            self.wait_move();
            return Duration::from_millis(100);
        }
        self.waiting = false;
        self.tries(wanted, game, client, now)
    }

    /// The samples, a step on.
    fn tries(&mut self, wanted: &Wanted, game: Game, client: Rect, now: Instant) -> Duration {
        let size = (client.2, client.3);
        let p = if size == self.size { self.places[self.at] } else { Place::of(size.0, size.1) };
        // (what has no place of its own stands beside the map. With aLogs' page in front, where Show me is, Idyll Helper has its
        // map off: it is looked for again while they play, and once it was there they stay beside it)
        let (begins, looks) = self.trying.as_ref().map_or((false, false), |t| (t.began.is_none(), t.looked.is_none_or(|t| now.duration_since(t) >= COVER)));
        if begins || looks {
            let maps = self.maps_now(game.window, client, p.k);
            let there = covers(&maps, &[p.boxed(GAMES_OWN, 0)]);
            for what in What::ALL.into_iter().filter(|w| begins || there && wanted.at(*w).is_none()) {
                self.goes_beside(what, maps.clone(), wanted, &p, size);
            }
        }
        let sized = std::mem::replace(&mut self.sizes, wanted.sizes) != wanted.sizes;
        let Some(t) = &mut self.trying else { return Duration::from_millis(DRAW_MS) };
        t.looked = if begins || looks { Some(now) } else { t.looked };
        t.began.get_or_insert(now);
        if t.made_for != size {
            (t.made_for, t.all) = (size, samples(wanted, &p));
            self.stages.iter_mut().for_each(Stage::clear);
        }
        let on = t.began.map_or(0.0, |b| now.duration_since(b).as_secs_f64());
        let over = t.all.iter().all(|(_, _, (_, until))| on > *until);
        let there = What::ALL.map(|what| t.all.iter().filter(|(w, _, (from, until))| *w == what && on >= *from && on <= *until).map(|(_, told, _)| told.clone()).collect::<Vec<Told>>());
        for what in What::ALL {
            self.puts(what, &there[what as usize], true, wanted, &p, size, now);
        }
        let game = Game { size, ..game };
        let (stirs, _) = self.plays(wanted, game, client, true, sized);
        if over && self.stages.iter().all(Stage::is_empty) {
            self.trying = None;
            self.forget();
            return Duration::from_millis(DRAW_MS);
        }
        // (samples that stand still: a step of their game's now and then)
        Duration::from_millis(if stirs { DRAW_MS } else { 50 }).saturating_sub(self.clock().saturating_duration_since(now)).max(Duration::from_millis(2))
    }

    /// What is on the screen, a step on: true where what is to be drawn has changed. (The first step after a while in
    /// which nothing moved is a short one: the time that passed before the change is not its own.)
    fn ease(&mut self, now: Instant) -> bool {
        let since = now.duration_since(self.stepped).as_secs_f64().min(0.25);
        let (since, pace) = (if self.eased { since } else { since.min(DRAW_MS as f64 / 1000.0) }, BUSY_MS as f64 / 1000.0);
        self.changes = [self.on_screen.step(since, pace), self.on_card.step(since, pace), self.on_notice.step(since, pace)];
        let changed = self.changes.contains(&true);
        (self.stepped, self.eased) = (now, changed);
        changed
    }

    /// When the app has this reader's next picture: at the pace of things as they are now, counted from when it took
    /// the last one.
    fn next(&mut self) -> Duration {
        self.late = 0;
        self.reader.pace(self.every() as u32);
        Duration::from_millis(self.every() + LAG_MS).saturating_sub(self.reader.age()).max(Duration::from_millis(4))
    }

    /// A look that said nothing: after a while with no picture, what is shown goes, and the narrow part is looked at
    /// again.
    fn no_news(&mut self, now: Instant) {
        self.on_screen.still(now);
        self.on_card.still(now);
        self.on_notice.still(now);
        if now.duration_since(self.pictured) > HOLD {
            self.on_screen.go();
            self.on_card.go();
            self.on_notice.go();
            if !What::ALL.into_iter().any(|w| self.has(w)) {
                self.anew();
            }
        }
    }

    /// Bars that were no rows' a moment ago are let be. `stuck`: only those that stood for far longer than a row does
    /// (among rows, a bar where a thing of the world was a moment ago may well be a row's).
    fn let_be(&mut self, bars: &mut Vec<Bar>, now: Instant, stuck: bool) {
        self.dull.retain(|d| now.duration_since(d.seen) < GONE && now < d.until);
        bars.retain(|b| match self.dull.iter_mut().find(|d| (d.x - b.x).abs() < 3.0 && (d.y - b.y).abs() < 3.0) {
            Some(d) => {
                d.seen = now;
                stuck && d.until.saturating_duration_since(now) <= DULL
            }
            None => true,
        });
    }

    /// The part of the game's picture to look at as things are, and the places it is looked at for. While nothing is there:
    /// the place the list is at for sure and the ones right by it; every place it may be at while that is not sure, and
    /// once in a while after.
    fn part_now(&self, size: (i32, i32)) -> (Rect, Vec<usize>) {
        let p = self.places[self.at];
        let watch: Vec<usize> = if !self.sure || self.rounds % ALL_EVERY == 0 { (0..self.places.len()).collect() } else { beside(&self.places, self.at) };
        let part = match self.part {
            Part::Rows(down) => p.band(down),
            Part::Catch => cards::part(&p),
            Part::Others => notices::room(&p),
            Part::Narrow => {
                let narrow = around(watch.iter().flat_map(|i| [Some(self.places[*i].column()), self.others.then(|| notices::part(&self.places[*i]))].into_iter().flatten()));
                // (to find out what is not repeated, all of where rows can stand: a row whose bar is not found)
                if self.keep_misses { around([narrow, p.band(4.0 * 136.0)].into_iter()) } else { narrow }
            }
        };
        (clipped(part, size), watch)
    }

    /// A look at the game's picture: while nothing is there the narrow part of the places the list may be at, else the
    /// rows' part or the notice's. How long until the next one.
    fn look(&mut self, game: Game, client: Rect, wanted: &Wanted, now: Instant) -> Duration {
        self.looks += 1;
        self.others = wanted.others;
        let p = self.places[self.at];
        let (part, watch) = self.part_now(game.size);
        // (with nothing found in it, the same picture is looked at as a new one too: after a while that there was nothing,
        // or only what is no row, it is back to the narrow part, also where the game's picture stands quite still)
        self.reader.again = match self.part {
            Part::Narrow => false,
            Part::Rows(_) => self.rows.waits() || self.notices.waits() || self.last.is_empty() && self.last_notices.is_empty(),
            Part::Catch => self.cards.waits() || self.last_cards.is_empty(),
            Part::Others => self.notices.waits() || self.last_notices.is_empty(),
        };
        let mut m = match self.reader.read(game.window, game.size, part, self.every() as u32) {
            Look::Fresh(m) => m,
            // (the very picture of the look before: every row is as it was, and so is what was let be in it)
            Look::Same => {
                for (_, seen) in [&mut self.card_dull, &mut self.notice_dull].into_iter().flatten() {
                    if *seen == self.pictured {
                        *seen = now;
                    }
                }
                self.pictured = now;
                self.rounds += u64::from(self.part == Part::Narrow);
                self.rows.same(now);
                self.cards.same(now);
                // (what that look found is what there is: also for a feed that had let its rows go meanwhile, because no
                // picture came for a while)
                match self.part {
                    Part::Narrow => {}
                    Part::Rows(_) => {
                        self.on_screen.found(&self.last, &p, now);
                        if !self.last_notices.is_empty() {
                            self.on_notice.found(&self.last_notices, now);
                        }
                    }
                    Part::Catch => self.on_card.found(&self.last_cards, &p, now),
                    Part::Others => self.on_notice.found(&self.last_notices, now),
                }
                self.on_screen.still(now);
                self.on_card.still(now);
                self.on_notice.still(now);
                return self.next();
            }
            Look::Late => {
                self.no_news(now);
                self.late += 1;
                return Duration::from_millis(if self.late <= LATE_TRIES { LATE_MS } else { self.every() / 2 });
            }
            Look::None => {
                self.no_news(now);
                return Duration::from_millis(if self.asked.is_some_and(|t| now.duration_since(t) < SOON) { SOON_MS } else { self.every() / 2 });
            }
        };
        self.pictures += 1;
        let unbroken = now.duration_since(self.pictured) < UNBROKEN;
        self.pictured = now;
        self.screen_copy = self.reader.screen_copy;
        self.copied |= self.screen_copy;
        if self.screen_copy {
            // what other aLogs windows cover is not the game: made black, so nothing of theirs is taken for a row (but not
            // where such a window is kept out of copies of the screen: there the game is in the picture; its own box, that
            // is: a smaller one on it is another window's, which is in the copy)
            for o in self.reader.overlays().into_iter().filter(|o| !self.kept_out.iter().any(|k| lies_in(*o, *k) && area(*o) * 2 >= area(*k))) {
                let (x0, y0) = ((o.0 - client.0 - part.0).max(0), (o.1 - client.1 - part.1).max(0));
                let (x1, y1) = ((o.0 + o.2 - client.0 - part.0).min(part.2), (o.1 + o.3 - client.1 - part.1).min(part.3));
                for y in y0..y1 {
                    if x1 > x0 {
                        m.data[(y as usize * m.w + x0 as usize) * m.c..(y as usize * m.w + x1 as usize) * m.c].fill(0);
                    }
                }
            }
        }
        self.asked = None;
        let was = self.part;
        match self.part {
            Part::Narrow => self.watching(game, &m, part, &watch, wanted, now),
            Part::Rows(down) => self.reading(game, &m, part, down, unbroken, wanted, now),
            Part::Catch => self.catching(game, &m, part, unbroken, wanted, now),
            Part::Others => self.noticing(game, &m, part, wanted, now),
        }
        self.reader.done_with(m);
        if self.part == was {
            return self.next();
        }
        // (another part from now on: asked for at once, and looked for until the app has it)
        (self.late, self.asked) = (0, Some(now));
        let (part, _) = self.part_now(game.size);
        let _ = self.reader.read(game.window, game.size, part, self.every() as u32);
        Duration::from_millis(SOON_MS)
    }

    /// Rows are coming, or a notice: their own part from now on.
    fn turn_to(&mut self, part: Part, now: Instant) {
        (self.part, self.barred, self.lifted, self.standing) = (part, now, false, false);
    }

    /// Whether a notice of a catch is in this picture, at one of these places. (Not what was let be a moment ago, for as
    /// long as that is there: what comes after it has gone is another.)
    fn glimpsed(&mut self, m: &rows::Mat, part: Rect, at: &[usize], now: Instant) -> Option<usize> {
        let there = at.iter().copied().find(|i| cards::glimpse(m, (part.0, part.1), &self.places[*i]));
        not_dull(&mut self.card_dull, there, now)
    }

    /// The same for the game's other messages.
    fn noticed(&mut self, m: &rows::Mat, part: Rect, at: &[usize], now: Instant) -> Option<usize> {
        let there = at.iter().copied().find(|i| notices::glimpse(m, (part.0, part.1), &self.places[*i]));
        not_dull(&mut self.notice_dull, there, now)
    }

    /// A new picture of the narrow parts: is a row coming, or a notice of a catch, at any of the places?
    fn watching(&mut self, game: Game, m: &rows::Mat, part: Rect, watch: &[usize], wanted: &Wanted, now: Instant) {
        self.rounds += 1;
        // (not the places that the picture itself rules out)
        let watch: Vec<usize> = watch.iter().copied().filter(|i| *i == self.at || self.places[*i].framed(m, (part.0, part.1), game.size)).collect();
        // (one of the other messages: told by all of its plate's left end, before anything on it is taken for a row's bar)
        if wanted.others
            && let Some(at) = self.noticed(m, part, &watch, now)
        {
            self.held = if at == self.at { self.held } else { 0 };
            self.at = at;
            return self.turn_to(Part::Others, now);
        }
        // (nor one at which there is nothing but bars that are let be: it says nothing of the others)
        let mut left = if wanted.rows { watch.clone() } else { vec![] };
        let mut spot = None;
        while !left.is_empty() {
            let places: Vec<Place> = left.iter().map(|i| self.places[*i]).collect();
            let Some((i, mut bars)) = rows::spot(m, (part.0, part.1), &places) else { break };
            self.let_be(&mut bars, now, false);
            if !bars.is_empty() {
                spot = Some((left[i], bars));
                break;
            }
            left.remove(i);
        }
        // (a notice that stands at another place: the game has one list, and what looks like a bar is the world's)
        let sure = |i: &usize| wanted.catch && self.card_dull.is_none() && cards::stands(m, (part.0, part.1), &self.places[*i]);
        if let Some((at, _)) = &spot
            && watch.iter().any(|i| i != at && sure(i))
        {
            spot = None;
        }
        if let Some((at, found)) = spot {
            let p = self.places[at];
            if at != self.at {
                self.held = 0;
            }
            #[cfg(test)]
            if self.unseen {
                let bars: Vec<String> = found.iter().map(|b| format!("{:.0} units down, {:.0} left of its place", (b.y - p.top) / p.k, (p.left - b.x) / p.k + 24.0)).collect();
                self.notes.push(format!("a bar at place {at}: {}", bars.join("; ")));
            }
            self.at = at;
            return self.turn_to(Part::Rows(p.reach(&found)), now);
        }
        if wanted.catch
            && let Some(at) = self.glimpsed(m, part, &watch, now)
        {
            self.held = if at == self.at { self.held } else { 0 };
            self.at = at;
            return self.turn_to(Part::Catch, now);
        }
        // (only where rows are to be shown: with them switched off no bar was looked for, and every row would be one)
        if self.keep_misses && wanted.rows && self.scanned.is_none_or(|t| now.duration_since(t) > Duration::from_secs(1)) {
            self.scanned = Some(now);
            // (what is there for longer than a row is no row: a line under a map, a list of keys. Said once, until it
            // has been gone for a while)
            let mut strips = rows::strips(m, (part.0, part.1), &self.places[self.at]);
            strips.retain(|(down, _)| {
                let slot = (down / 136.0) as usize % self.bare.len();
                self.bare[slot].replace(now).is_none_or(|t| now.duration_since(t) > Duration::from_secs(8))
            });
            if !strips.is_empty() && self.kept_miss.is_none_or(|t| now.duration_since(t) > MISS_EVERY) {
                (self.kept_miss, self.miss) = (Some(now), Some(m.clone()));
                self.notes.push(format!("a row's strip with no bar at it: {}", strips.iter().map(|(down, what)| format!("{down:.0} units down ({what})")).collect::<Vec<_>>().join("; ")));
            }
        }
    }

    /// A new picture of the rows' part.
    #[allow(clippy::too_many_arguments)]
    fn reading(&mut self, game: Game, m: &rows::Mat, part: Rect, down: f64, unbroken: bool, wanted: &Wanted, now: Instant) {
        let p = self.places[self.at];
        // (something to use that is there already, or was until now: rows stand under it, and nothing on it is one)
        let card = wanted.others && (self.notices.any() || !self.on_notice.is_empty());
        let mut same = if card { self.using(m, part, now) } else { true };
        let mut found = rows::bars(m, (part.0, part.1), &p);
        if let Some(foot) = self.notices.to_use(&p) {
            found.retain(|b| b.y > foot);
        }
        self.let_be(&mut found, now, true);
        if !found.is_empty() {
            self.barred = now;
        }
        let lifted = self.rows.look(m, (part.0, part.1), &p, &found, now, unbroken);
        for (x, y) in std::mem::take(&mut self.rows.stuck) {
            self.dull.push(Dull { x, y, seen: now, until: now + STUCK });
            self.notes.push(format!("what looked like a row {:.0} units down stood for far longer than a row does: let be", (y - p.top) / p.k));
        }
        #[cfg(test)]
        if self.unseen && lifted.iter().any(|r| r.settled && !self.last.iter().any(|l| Rc::ptr_eq(l, r))) {
            let rows: Vec<Lifted> = lifted.iter().map(|r| (**r).clone()).collect();
            self.stood = Some((m.clone(), part, rows::draw(&rows::as_lifted(&rows), &p), "rows"));
        }
        // (what looked like a row's bar was a notice's: the game never has both. Not while a row that one look has read
        // waits for the next to say the same)
        if lifted.is_empty()
            && !self.rows.waits()
            && self.on_screen.is_empty()
            && self.notices.to_use(&p).is_none()
            && wanted.catch
            && self.glimpsed(m, part, &[self.at], now).is_some()
        {
            self.anew_at(self.at);
            return self.turn_to(Part::Catch, now);
        }
        // (a bar with no row shown at it: one is coming, and looked at closely until it stands, or is nothing)
        // (each by itself: one that has been nothing for a while says nothing of the next. A row slides in at its own
        // height; where it comes from the left, it is the same bar still.)
        self.comers.retain(|c| now.duration_since(c.seen) < NOTHING);
        for b in found.iter().filter(|b| !lifted.iter().any(|r| (r.mid - b.y).abs() < 36.0 * p.k)) {
            match self.comers.iter_mut().find(|c| (c.y - b.y).abs() < 10.0 * p.k && b.x > c.x - 4.0 * p.k) {
                Some(c) => (c.x, c.y, c.seen) = (b.x, b.y, now),
                None => self.comers.push(Comer { x: b.x, y: b.y, since: now, seen: now }),
            }
        }
        let busy = self.comers.iter().any(|c| now.duration_since(c.since) < GRACE);
        same &= lifted.len() == self.last.len() && lifted.iter().zip(&self.last).all(|(a, b)| Rc::ptr_eq(a, b));
        self.last.clone_from(&lifted);
        self.lifted |= !lifted.is_empty();
        // (how far apart two rows stand says whether the place's scale is the game's)
        if !self.checked && self.standing && lifted.len() > 1 {
            self.checked = true;
            let gap = lifted[1].mid - lifted[0].mid;
            self.notes.push(format!("two rows stand {gap:.1} px apart, {:.3} of what this place has", gap / (136.0 * p.k)));
        }
        let before = self.on_screen.len();
        self.on_screen.found(&lifted, &p, now);
        self.shown_rows += self.on_screen.len().saturating_sub(before) as u64;
        if self.on_screen.len() > before {
            let rows: Vec<String> = lifted.iter().map(|r| format!("quality {} at {:.0} units down, {:.0} long{}", r.quality, (r.mid - p.top) / p.k, r.wide, if r.strong < 1.0 { ", coming in" } else { "" })).collect();
            self.notes.push(format!("{} on the screen: {}", if self.on_screen.len() == 1 { "a row".to_string() } else { format!("{} rows", self.on_screen.len()) }, rows.join("; ")));
        }
        // (they stand further down than usual: something to use has come, over them)
        if wanted.others && !card && self.on_screen.pushed() {
            same &= self.using(m, part, now);
        }
        let stands = !lifted.is_empty() || !self.last_notices.is_empty();
        self.standing = !busy && stands && same && !self.notices.ring();
        self.holds(stands, game);
        // (the part only grows while rows are there: a row comes under the others, and rows move up)
        let reach = p.reach(&found);
        if reach > down {
            self.part = Part::Rows(reach);
        }
        // No row, none left on the screen, and no bar that may still become one: the narrow parts again. Bars that have
        // been there all along are no rows' (a thing of the world or of the game's interface that looks like one): let
        // be for a while. A row that comes just as the last ones go is not one of them.
        if lifted.is_empty() && self.on_screen.is_empty() && !busy && (!found.is_empty() || now.duration_since(self.barred) > NOTHING) {
            for b in &found {
                self.dull.push(Dull { x: b.x, y: b.y, seen: now, until: now + DULL });
                self.notes.push(format!(
                    "a bar that is no row's ({}): {:.0} units down the list at place {}, its colour {:.0}, {:.0}, {:.0}",
                    if self.lifted { "it stayed when the rows went" } else { "nothing could be lifted beside it" }, (b.y - p.top) / p.k, self.at, b.colour[0], b.colour[1], b.colour[2]
                ));
            }
            if !found.is_empty() {
                self.keep(m, now);
            }
            // (something to use may stand there still, for minutes: the next rows come under it)
            if self.notices.to_use(&p).is_none() && self.on_notice.is_empty() {
                self.anew();
            }
        }
    }

    /// Something to use, in a new picture of the rows' part, which has all of it: found, and shown from now on. True where
    /// it is as it was at the look before.
    fn using(&mut self, m: &rows::Mat, part: Rect, now: Instant) -> bool {
        let mut found = self.notices.look(m, (part.0, part.1), &self.places[self.at], now);
        // (nothing else of the game's stands together with rows)
        found.retain(|n| n.kind == notices::Kind::Use);
        self.say(found, now)
    }

    /// What a look found of the game's other messages, shown from now on. True where they are the ones of the look before.
    fn say(&mut self, found: Vec<Rc<Notice>>, now: Instant) -> bool {
        let same = found.len() == self.last_notices.len() && found.iter().zip(&self.last_notices).all(|(a, b)| Rc::ptr_eq(a, b));
        let before = self.on_notice.len();
        self.on_notice.found(&found, now);
        self.shown_others += self.on_notice.len().saturating_sub(before) as u64;
        if self.on_notice.len() > before {
            // (what it is, never what it says)
            let all: Vec<&str> = found.iter().map(|n| n.kind.told()).collect();
            self.notes.push(format!("a message on the screen: {}", all.join("; ")));
        }
        self.last_notices = found;
        same
    }

    /// With `keep_misses`: a picture in which something was that could not be read, for main.rs to keep.
    fn keep(&mut self, m: &rows::Mat, now: Instant) {
        if self.keep_misses && self.kept_miss.is_none_or(|t| now.duration_since(t) > MISS_EVERY) {
            (self.kept_miss, self.miss) = (Some(now), Some(m.clone()));
        }
    }

    /// Rows or a notice stand at this place (or none does): after a few looks in a row the list is there for sure.
    fn holds(&mut self, stands: bool, game: Game) {
        if !stands {
            self.held = 0;
            return;
        }
        self.held += 1;
        let p = self.places[self.at];
        if self.held == 3 && self.known.get(&game.size) != Some(&p) {
            self.sure = true;
            self.learned |= self.known.insert(game.size, p) != Some(p);
            self.notes.push(format!("the list is at place {} of {} ({:.4} px to a unit, its corner at {:.1}, {:.1})", self.at, self.places.len(), p.k, p.left, p.top));
        }
    }

    /// `anew`, at a place that something was just seen at.
    fn anew_at(&mut self, at: usize) {
        self.anew();
        self.at = at;
    }

    /// A new picture of the part a notice of a catch is in.
    fn catching(&mut self, game: Game, m: &rows::Mat, part: Rect, unbroken: bool, wanted: &Wanted, now: Instant) {
        let p = self.places[self.at];
        let found = self.cards.look(m, (part.0, part.1), &p, now, unbroken);
        #[cfg(test)]
        if self.unseen && found.iter().any(|c| c.settled && !self.last_cards.iter().any(|l| Rc::ptr_eq(l, c))) {
            let mut alone = cards::Shown::default();
            alone.found(&found, &p, now);
            alone.step(10.0, 0.05);
            self.stood = Some((m.clone(), part, alone.draw(&p), "catch"));
        }
        let there = !found.is_empty() || cards::glimpse(m, (part.0, part.1), &p);
        if there {
            self.barred = now;
        }
        // (one that is there and cannot be read yet: looked at closely until it can, or is let be)
        self.card_coming = if there && found.is_empty() { self.card_coming.or(Some(now)) } else { None };
        // (a button's ring fills in 0.3 seconds: as closely looked at as anything that moves)
        self.standing = !self.cards.ring() && !found.is_empty() && found.len() == self.last_cards.len() && found.iter().zip(&self.last_cards).all(|(a, b)| Rc::ptr_eq(a, b));
        self.last_cards.clone_from(&found);
        if !found.is_empty() {
            (self.lifted, self.card_fails) = (true, 0);
        }
        self.holds(!found.is_empty(), game);
        let before = self.on_card.len();
        self.on_card.found(&found, &p, now);
        self.shown_catches += self.on_card.len().saturating_sub(before) as u64;
        if self.on_card.len() > before {
            let all: Vec<String> = found.iter().map(|c| format!("{} at {:.0} units down", if c.kind == cards::Kind::Many { "a panel" } else { "a card" }, (c.top - p.top) / p.k)).collect();
            self.notes.push(format!("a catch on the screen: {}", all.join("; ")));
        }
        if found.is_empty() && self.on_card.is_empty() {
            // (rows may come right after. And the game never shows both at once: a row that is there for sure outranks what
            // only looks like a notice that is coming)
            let mut bars = if wanted.rows { rows::bars(m, (part.0, part.1), &p) } else { vec![] };
            self.let_be(&mut bars, now, false);
            if !bars.is_empty() && (!there || bars.iter().any(|b| rows::lift(m, (part.0, part.1), &p, b, None).is_some())) {
                self.anew_at(self.at);
                return self.turn_to(Part::Rows(p.reach(&bars)), now);
            }
            if self.card_coming.is_some_and(|t| now.duration_since(t) > GRACE) {
                self.card_dull = Some((now + DULL * (1 << self.card_fails.min(4)), now));
                self.card_fails += 1;
                self.notes.push(format!("what looked like the notice of a catch at place {} could not be read: let be", self.at));
                self.keep(m, now);
                self.anew();
            } else if !there && now.duration_since(self.barred) > NOTHING {
                self.anew();
            }
        }
    }

    /// A new picture of the part the game's other messages are in.
    fn noticing(&mut self, game: Game, m: &rows::Mat, part: Rect, wanted: &Wanted, now: Instant) {
        let p = self.places[self.at];
        let found = self.notices.look(m, (part.0, part.1), &p, now);
        let there = !found.is_empty() || self.notices.any() || notices::glimpse(m, (part.0, part.1), &p);
        if there {
            self.barred = now;
        }
        self.notice_coming = if there && found.is_empty() { self.notice_coming.or(Some(now)) } else { None };
        let (none, use_it) = (found.is_empty(), !found.is_empty() && found.iter().all(|n| n.kind == notices::Kind::Use));
        if !none {
            (self.lifted, self.notice_fails) = (true, 0);
        }
        self.standing = self.say(found, now) && !self.notices.ring() && !none;
        if use_it && wanted.rows {
            // (it stands for as long as the player lets it, and what is picked up meanwhile comes under it: from now on the
            // rows' part is looked at, which has all of it)
            self.holds(true, game);
            return self.turn_to(Part::Rows(p.reach(&[])), now);
        }
        if none && self.on_notice.is_empty() {
            // (rows or a catch may come right after; or what only looked like a message is one of them)
            let mut bars = if wanted.rows { rows::bars(m, (part.0, part.1), &p) } else { vec![] };
            self.let_be(&mut bars, now, false);
            if bars.iter().any(|b| rows::lift(m, (part.0, part.1), &p, b, None).is_some()) || !there && !bars.is_empty() {
                self.anew_at(self.at);
                return self.turn_to(Part::Rows(p.reach(&bars)), now);
            }
            if wanted.catch && self.glimpsed(m, part, &[self.at], now).is_some() {
                self.anew_at(self.at);
                return self.turn_to(Part::Catch, now);
            }
            if self.notice_coming.is_some_and(|t| now.duration_since(t) > GRACE) {
                self.notice_dull = Some((now + DULL * (1 << self.notice_fails.min(4)), now));
                self.notice_fails += 1;
                self.notes.push(format!("what looked like one of the game's other messages at place {} could not be read: let be", self.at));
                self.keep(m, now);
                self.anew();
            } else if !there && now.duration_since(self.barred) > NOTHING {
                self.anew();
            }
        } else {
            self.holds(!none, game);
        }
    }

    /// A turn while the player moves the feed: the sample follows the mouse; a right click, or a minute left alone,
    /// ends it.
    fn move_turn(&mut self, mouse: Vec<Mouse>, wanted: &Wanted, game: Game, client: Rect, began: Instant) -> (Duration, Option<Moved>) {
        self.state = State::Moving;
        // (the game's picture as it is on the screen now: nothing is asked of the app while the feed is moved, and
        // the size it last said may be an older one)
        let size = (client.2, client.3);
        let p = if size == self.size { self.places[self.at] } else { Place::of(size.0, size.1) };
        // (only over the game, or over aLogs' own window, where Move it is: not over another program the player has
        // gone to meanwhile)
        if !(win::in_front(game.window) || self.parent.is_some_and(win::front_is)) {
            return (Duration::from_millis(100), self.wait_move());
        }
        self.waiting = false;
        // (a sample at its first place: beside the map that is there now. With aLogs' page in front, where Move it is, Idyll
        // Helper has its map off: it is looked for again while nobody has moved the sample)
        let first = self.moving.as_ref().is_some_and(|m| (m.made_for == (0, 0) || m.first && !m.dragged) && wanted.at(m.what).is_none());
        if first && self.maps_at.is_none_or(|t| t.elapsed() > COVER) {
            (self.sheets[0].maps, self.maps_at) = (self.maps_now(game.window, client, p.k), Some(Instant::now()));
        }
        let Some(m) = self.moving.as_mut() else { return (Duration::from_millis(DRAW_MS), None) };
        // (as large as the settings have it, until the player makes it another size here; and again once that is kept in them: the
        // page has a slider for it, too)
        if m.turned.is_none() && m.grip.is_none() && m.size != wanted.sizes[m.what as usize] {
            (m.size, m.touched) = (wanted.sizes[m.what as usize], Instant::now());
        }
        if m.made_for != size {
            // it comes up (where the player has it, or at its first place), or the game's picture has another size now (the
            // same share of that)
            let stood = if first { None } else if m.made_for == (0, 0) { wanted.at(m.what) } else { Some((m.stood.0 / f64::from(m.made_for.0.max(1)), m.stood.1 / f64::from(m.made_for.1.max(1)))) };
            m.draw(&p);
            m.first |= first;
            m.stood = corner(m.what, stood, &p, size, &self.sheets[0].maps, f64::from(m.size) / 100.0);
            m.at = held_on(m.stood, m.seen(&p), size);
            (m.made_for, m.held, m.grip, m.touched) = (size, None, None, Instant::now());
        }
        let last = mouse.iter().rev().find_map(|e| if let Mouse::Move(x, y) | Mouse::Down(x, y) = e { Some((f64::from(x - client.0), f64::from(y - client.1))) } else { None });
        let done = m.take(mouse, (client.0, client.1), &p, size);
        if done || m.touched.elapsed() > MOVE_IDLE {
            return (Duration::from_millis(DRAW_MS), self.end_move(true));
        }
        if m.drawn != m.size {
            m.draw(&p);
            // (its words came out wider than there is room for: Windows draws letters in whole pixels only. A size smaller, and no
            // larger than that while the corner is held)
            let past = |m: &Moving| { let at = held_on(m.at, m.seen(&p), size); (at.0 - m.at.0).abs().max((at.1 - m.at.1).abs()) > 1.0 };
            while let Some(g) = m.grip && m.size > *SIZES.start() && past(m) {
                let g = Grip { most: m.size - 1, ..g };
                (m.size, m.grip, m.pulled) = (m.size - 1, Some(g), Some(g));
                m.draw(&p);
            }
        }
        if first && !m.dragged && m.held.is_none() && m.grip.is_none() {
            // (where its first place is at this size, and beside this map; a pixel or two are nothing)
            let to = corner(m.what, None, &p, size, &self.sheets[0].maps, f64::from(m.size) / 100.0);
            m.stood = if (to.0 - m.stood.0).abs().max((to.1 - m.stood.1).abs()) > 3.0 { to } else { m.stood };
        }
        // (anywhere on the game's picture, right up to every edge: all that has to be seen of the sample stays on it. As large as
        // it is now: smaller again, it is back where the player has it)
        m.at = held_on(m.stood, m.seen(&p), size);
        if let Some(at) = last {
            self.window.pointer(looks(m.grip.or(if m.held.is_none() { m.grip_at(at, &p) } else { None })));
        }
        if let Some(d) = &m.drawing {
            let there = m.there(d, &p);
            let to = (client.0 + there.0, client.1 + there.1);
            // (past the picture's edge there is nothing of it, as with the messages: drawn anew at each step there)
            let whole = there.0 >= 0 && there.1 >= 0 && there.0 + d.size.0 as i32 <= size.0 && there.1 + d.size.1 as i32 <= size.1;
            if m.shown_at.is_none() || !self.window.shown() || m.shown_at != Some(to) && !(whole && m.whole) {
                // (only as large as the sample: around it clicks go on to the game. Out of copies of the screen: a
                // window that takes the mouse and is in them counts for aLogs as something over the game)
                self.window.out_of_copies(true);
                self.window.takes_mouse(true);
                let (rgba, part, at) = cut(Drawing { rgba: d.rgba.clone(), ..*d }, there, size);
                if self.window.show(&rgba, part, (0, 0), (client.0 + at.0, client.1 + at.1), room(&p, &What::ALL, [*SIZES.end(); 3])) {
                    (m.shown_at, m.whole) = (Some(to), whole);
                }
            } else if m.shown_at != Some(to) {
                self.window.move_to(to);
                m.shown_at = Some(to);
            }
        }
        // (its size has come to rest: it is kept, and the page's slider follows)
        let rests = m.turned.is_some_and(|t| t.elapsed() > Duration::from_millis(300)).then(|| {
            m.turned = None;
            Moved { what: m.what, at: None, size: Some(m.size) }
        });
        // (drawing it took its share of that)
        (Duration::from_millis(DRAW_MS).saturating_sub(began.elapsed()).max(Duration::from_millis(2)), rests)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Until they are moved all three stand to the right of Idyll Helper's map where that starts, along its top: on a 4K
    /// screen just where the owner of aLogs has put them, and the same in the game's own units on every other, whatever its
    /// shape: clear of that map, whole, and none of them off the picture.
    #[test]
    fn all_stand_beside_the_map_until_they_are_moved() {
        // (the owner's settings of 25 December 2026, in shares of a picture of 3840 x 2160)
        let size = (3840, 2160);
        let p = Place::of(size.0, size.1);
        for (what, (x, y)) in [(What::Rows, (0.2334, 0.4368)), (What::Catch, (0.2363, 0.4367)), (What::Others, (0.2391, 0.4685))] {
            let at = corner(what, None, &p, size, &[], 1.0);
            assert!((at.0 - x * 3840.0).abs() < 1.0 && (at.1 - y * 2160.0).abs() < 1.0, "{what:?}: {at:?}");
        }
        for (cw, ch) in [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160), (1920, 1200), (2560, 1600), (1280, 1024), (1024, 768), (2560, 1080), (3440, 1440), (5120, 1440), (1287, 731)] {
            let p = Place::of(cw, ch);
            // (Idyll Helper's map as it starts: 102.6 units from the picture's left, its top 1530.2 above its foot, 1000 wide)
            let map = ((102.6 * p.k).round() as i32, (f64::from(ch) - 1530.2 * p.k).round() as i32, (1000.0 * p.k).round() as i32, (1000.0 * p.k).round() as i32);
            for what in What::ALL {
                for by in [0.5, 1.0, 1.5] {
                    let seen = seen_from(&sample(what, &Place { k: p.k * by, ..p }).unwrap(), &p);
                    let (alone, there) = (corner(what, None, &p, (cw, ch), &[], by), corner(what, None, &p, (cw, ch), &[map], by));
                    assert!((alone.0 - there.0).abs() < 1.5 && (alone.1 - there.1).abs() < 1.5, "{cw}x{ch} {what:?}: {alone:?} without the map, {there:?} with it");
                    let at = held_on(there, seen, (cw, ch));
                    assert_eq!(at, there, "{cw}x{ch} {what:?} at {by}: not on the picture");
                    let gap = at.0 + seen.0 - f64::from(map.0 + map.2);
                    assert!(gap > 6.0 * p.k && gap < 40.0 * p.k, "{cw}x{ch} {what:?} at {by}: {gap} from the map");
                }
            }
            // where the player put it, wherever the picture's size goes
            assert_eq!(corner(What::Rows, Some((0.5, 0.25)), &p, (cw, ch), &[(0, 0, cw, ch)], 1.0), (f64::from(cw) / 2.0, f64::from(ch) / 4.0));
        }
    }

    /// The samples go anywhere on the game's picture, right up to every edge of it, and stay on it whole, however large they
    /// are: their frame stands at the edge they were dragged past, and what is seen of them no more than a little way from it.
    /// That is where they were kept, too, and where they come up again.
    #[test]
    fn a_sample_goes_to_every_edge() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160), (1920, 1200), (1024, 768), (3440, 1440)] {
            for (what, by) in What::ALL.into_iter().flat_map(|w| [(w, 0.5), (w, 1.0), (w, 1.5)]) {
                let p = Place::of(cw, ch);
                let k = p.k * by;
                let plain = sample(what, &Place { k, ..p }).expect("a sample");
                let seen = seen_from(&plain, &p);
                // (what of a sample put there is on the picture: its first and last columns and lines with so much cover)
                let shown_of = |d: &Drawing, place: (f64, f64), cover: u8| {
                    let at = held_on(corner(what, Some(place), &p, (cw, ch), &[], by), seen, (cw, ch));
                    let again = held_on(corner(what, Some((at.0 / f64::from(cw), at.1 / f64::from(ch))), &p, (cw, ch), &[], by), seen, (cw, ch));
                    assert!((again.0 - at.0).abs() < 0.01 && (again.1 - at.1).abs() < 0.01, "{at:?} is kept, and comes up at {again:?}");
                    let to = (d.at.0 + (at.0 - p.left).round() as i32, d.at.1 + (at.1 - p.top).round() as i32);
                    let (rgba, (w, h), (x, y)) = cut(Drawing { rgba: d.rgba.clone(), ..*d }, to, (cw, ch));
                    assert!(x >= 0 && y >= 0 && x + w as i32 <= cw && y + h as i32 <= ch && rgba.len() == w * h * 4, "{cw}x{ch} {what:?}: {w} x {h} at {x}, {y}");
                    let there = |(i, px): (usize, &[u8])| (px[3] >= cover).then_some((x + (i % w) as i32, y + (i / w) as i32));
                    rgba.chunks_exact(4).enumerate().filter_map(there).fold((cw, ch, 0, 0), |b, (x, y)| (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1)))
                };
                // the frame: right at the edges
                let with_frame = framed(Drawing { rgba: plain.rgba.clone(), ..plain }, p.k);
                let (first, last) = (shown_of(&with_frame, (-3.0, -3.0), 170), shown_of(&with_frame, (3.0, 3.0), 170));
                assert!(first.0 <= 1 && first.1 <= 1 && last.2 >= cw - 1 && last.3 >= ch - 1, "{cw}x{ch} {what:?} at {by}: the frame from {first:?} at the upper left to {last:?} at the lower right");
                let shown = |place: (f64, f64), cover: u8| shown_of(&plain, place, cover);
                let near = (3.0 * k).ceil() as i32 + 2;
                // (at the right the rows' longest words are what counts, a little way from their frame: their strip fades out)
                let beside = if what == What::Rows { near + (16.0 * k).ceil() as i32 } else { near };
                let (first, last) = (shown((-3.0, -3.0), 60), shown((3.0, 3.0), if what == What::Rows { 200 } else { 60 }));
                assert!(first.0 <= near && first.1 <= near, "{cw}x{ch} {what:?} at {by}: {first:?} at the upper left");
                // (at the foot the rows' strip fades out, and under a message there is the room of its hints)
                let under = near + match what { What::Rows => (24.0 * k) as i32, What::Others => (97.0 * k) as i32, What::Catch => 0 };
                assert!(cw - last.2 <= beside && ch - last.3 <= under, "{cw}x{ch} {what:?} at {by}: {last:?} at the lower right");
                // (whole at both ends: as large there as in the middle)
                let middle = shown((0.2, 0.2), 60);
                assert!((first.2 - first.0) - (middle.2 - middle.0) >= -2 && (first.3 - first.1) - (middle.3 - middle.1) >= -2, "{cw}x{ch} {what:?} at {by}: {first:?}, {middle:?} in the middle");
            }
        }
    }

    /// A drawing at another size: its corner stays, what is seen of it is that much larger or smaller, one colour stays that
    /// colour, there is never more colour than cover, and a row looks the same whichever rows are drawn with it.
    #[test]
    fn a_drawing_at_another_size() {
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            let words = crate::words::cover("Credits x120", 56.0 * p.k);
            let rows = |n: usize| {
                let rows: Vec<Lifted> = (0..n).map(|i| rows::sample(&p, i, 3, (&words.0, words.1, words.2))).collect();
                rows::draw(&rows::as_lifted(&rows), &p).expect("rows")
            };
            let own = rows(2);
            let same = rows::larger(rows(2), 1.0, &p);
            assert!(same.rgba == own.rgba && same.at == own.at && same.size == own.size);
            for by in [0.5, 0.65, 0.8, 1.25, 2.0] {
                let (one, two) = (rows::larger(rows(1), by, &p), rows::larger(rows(2), by, &p));
                let (was, is) = (seen_from(&own, &p), seen_from(&two, &p));
                assert!((is.2 - was.2 * by).abs() < 0.01 && (is.3 - was.3 * by).abs() < 0.01 && (is.0 - was.0 * by).abs() < 0.01, "{by}: {is:?} of {was:?}");
                assert!((two.size.0 as f64 - own.size.0 as f64 * by).abs() <= 2.0 && (two.size.1 as f64 - own.size.1 as f64 * by).abs() <= 2.0, "{by}: {:?} of {:?}", two.size, own.size);
                assert!(two.rgba.chunks_exact(4).all(|c| c[..3].iter().all(|v| *v <= c[3])), "{by}: more colour than cover");
                // (the first row alone and the same with one under it: the same pixels; the soft shadows meet under it)
                assert_eq!(one.at, two.at);
                let lines = ((p.top + 100.0 * p.k * by) as i32 - one.at.1) as usize;
                for y in 0..lines {
                    let line = |d: &Drawing| d.rgba[y * d.size.0 * 4..][..one.size.0.min(two.size.0) * 4].to_vec();
                    assert!(line(&one) == line(&two), "{by}: line {y} is another");
                }
                // the strip in one colour: as dark, and as see-through
                let at = |d: &Drawing, u: f64, v: f64, by: f64| {
                    let (x, y) = ((p.left + u * p.k * by) as i32 - d.at.0, (p.top + v * p.k * by) as i32 - d.at.1);
                    d.rgba[(y as usize * d.size.0 + x as usize) * 4..][..4].to_vec()
                };
                let (a, b) = (at(&own, 48.0, 20.0, 1.0), at(&two, 48.0, 20.0, by));
                assert!(a[3] > 100 && a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= 2), "{by}: {b:?}, was {a:?}");
            }
        }
    }

    /// Rows and something to use, both shown: apart they stay where the player has them; where one would lie on the other the
    /// rows go under it, as in the game, or it over them. Where they start, that is so on every screen.
    #[test]
    fn rows_stand_under_something_to_use() {
        for size in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160), (1920, 1200), (3440, 1440)] {
            for (by, cards) in [(1.0, 1), (1.0, 2), (0.5, 1), (1.5, 1)] {
                let p = Place::of(size.0, size.1);
                let k = p.k * by;
                let (down, many) = rows::under(cards);
                let box_of = |at: (f64, f64)| (at.1, at.1 + many as f64 * 136.0 * k);
                let place = |what| corner(what, None, &p, size, &[], by);
                let (rows, card) = (place(What::Rows), place(What::Others));
                let (to, stays) = apart((rows, by), (card, by), cards, &p, size.1);
                if stays == card {
                    assert!((to.1 - card.1 - down * k).abs() < 0.01 && to.0 == rows.0, "{size:?} {by} {cards}: under it");
                } else {
                    assert!((stays.1 + down * k - to.1).abs() < 0.01 && stays.0 == card.0, "{size:?} {by} {cards}: over them");
                }
                assert!(box_of(to).1 <= f64::from(size.1) + 0.01, "{size:?} {by} {cards}: no room for the rows");
                // (put elsewhere, beside it, over it or under it: neither gives way)
                for (x, y) in [(960.0 * k, 0.0), (-960.0 * k, 0.0), (0.0, 540.0 * k), (0.0, -700.0 * k)] {
                    let far = (card.0 + x, card.1 + y);
                    assert_eq!(apart((far, by), (card, by), cards, &p, size.1), (far, card), "{size:?} {by} {cards} {x} {y}");
                }
            }
        }
        // (rows that the player has at the foot of the picture stay there)
        let p = Place::of(1920, 1080);
        let (rows, card) = ((900.0, 950.0), (880.0, 860.0));
        let (to, over) = apart((rows, 1.0), (card, 1.0), 1, &p, 1080);
        assert!(to.0 == 900.0 && (to.1 + 3.0 * 136.0 * p.k - 1080.0).abs() < 0.01 && (over.1 + 320.0 * p.k - to.1).abs() < 0.01, "{to:?} {over:?}");
    }

    /// What is drawn is cut at the edges of the game's picture, and only there.
    #[test]
    fn what_is_past_the_edge_is_cut_off() {
        let d = || Drawing { rgba: (0..4 * 3).flat_map(|i| [i as u8; 4]).collect(), size: (4, 3), at: (0, 0), seen: (0.0, 0.0, 4.0, 3.0) };
        let first = |(rgba, size, at): (Vec<u8>, (usize, usize), (i32, i32))| (rgba.chunks_exact(4).map(|p| p[0]).collect::<Vec<_>>(), size, at);
        assert_eq!(first(cut(d(), (5, 6), (9, 9))), ((0..12).collect(), (4, 3), (5, 6)));
        assert_eq!(first(cut(d(), (-1, -2), (9, 9))), (vec![9, 10, 11], (3, 1), (0, 0)));
        assert_eq!(first(cut(d(), (7, 8), (9, 9))), (vec![0, 1], (2, 1), (7, 8)));
        assert_eq!(first(cut(d(), (-1, 0), (2, 9))), (vec![1, 2, 5, 6, 9, 10], (2, 3), (0, 0)));
        assert!(cut(d(), (20, 0), (9, 9)).0.is_empty());
        // a corner is moved only as far as what has to be seen would be past an edge; what is larger than the picture
        // is seen from its left and its top
        assert_eq!(held_on((3.0, 4.0), (-1.0, -2.0, 4.0, 3.0), (9, 9)), (3.0, 4.0));
        assert_eq!(held_on((-3.0, -4.0), (-1.0, -2.0, 4.0, 3.0), (9, 9)), (1.0, 2.0));
        assert_eq!(held_on((30.0, 40.0), (-1.0, -2.0, 4.0, 3.0), (9, 9)), (5.0, 6.0));
        assert_eq!(held_on((3.0, 4.0), (-1.0, -2.0, 40.0, 30.0), (9, 9)), (1.0, 2.0));
    }

    /// A list the player put at the foot of the screen: where a row more comes than there is room for, all stand that much
    /// higher, the newest at the foot; with fewer they stand where they were put.
    #[test]
    fn rows_at_the_foot_of_the_screen_push_the_others_up() {
        let size = (3840, 2160);
        let p = Place::of(size.0, size.1);
        let drawn = |n: usize| {
            let words = crate::words::cover("Credits x120", 56.0 * p.k);
            let rows: Vec<Lifted> = (0..n).map(|i| rows::sample(&p, i, 3, (&words.0, words.1, words.2))).collect();
            rows::draw(&rows::as_lifted(&rows), &p).expect("rows")
        };
        let three = seen_from(&sample(What::Rows, &p).unwrap(), &p);
        let put = held_on((500.0, 9000.0), three, size);
        let at = |n: usize| held_on(put, seen_from(&drawn(n), &p), size);
        for n in 1..=3 {
            assert!((at(n).1 - put.1).abs() < 0.01 && at(n).0 == 500.0, "{n} rows: {:?}, put at {put:?}", at(n));
        }
        for n in 4..=5 {
            assert!((put.1 - at(n).1 - 136.0 * p.k * (n - 3) as f64).abs() < 1.0, "{n} rows: {:?}, put at {put:?}", at(n));
        }
    }

    /// Until the player has moved it, it stands beside whatever map lies over the game's own, along its top; right of other
    /// windows there, one after the other; and where there is no room beside them, where it would be without one. Where the
    /// player put it, it stays, map or not.
    #[test]
    fn the_feed_stands_beside_any_map_until_it_is_moved() {
        let size = (3840, 2160);
        let p = Place::of(size.0, size.1);
        let at = |what: What, maps: &[Rect]| corner(what, None, &p, size, maps, 1.0);
        for what in What::ALL {
            let plain = at(what, &[]);
            let [(right, down), begins, _] = what.measures();
            let (right, down) = ((right + begins.0) * p.k, (down + begins.1) * p.k);
            // (a smaller map lower down, one larger and higher up)
            for map in [(96, 1018, 640, 640), (40, 700, 1280, 1280)] {
                let beside = at(what, &[map]);
                assert!((beside.0 - f64::from(map.0 + map.2) - right).abs() < 0.01 && (beside.1 - f64::from(map.1) - down).abs() < 0.01, "{what:?} beside {map:?}: {beside:?}");
            }
            // (another window where it would be: right of that one)
            let map = (82, 936, 800, 800);
            let beside = at(what, &[map, (950, 900, 600, 500)]);
            assert!((beside.0 - 1550.0 - right).abs() < 0.01 && (beside.1 - 936.0 - down).abs() < 0.01, "{what:?}: {beside:?}");
            // (a map elsewhere, and one that leaves no room beside it)
            assert_eq!(at(what, &[(2800, 40, 900, 900)]), plain);
            assert_eq!(at(what, &[(40, 1190, 3500, 900)]), plain);
        }
        assert_eq!(corner(What::Rows, Some((0.1, 0.6)), &p, size, &[(40, 1190, 1000, 900)], 1.0), (384.0, 1296.0));
    }

    /// By hand (`SIZES_OUT`, a folder): what copies at other sizes look like, over calm ground, and how long making one takes.
    #[test]
    #[ignore]
    fn other_sizes_by_hand() {
        let out = std::env::var("SIZES_OUT").expect("SIZES_OUT: a folder for the pictures");
        for (cw, ch) in [(1920, 1080), (3840, 2160)] {
            let p = Place::of(cw, ch);
            for what in What::ALL {
                for by in [50, 65, 80, 90, 100, 125, 150, 200] {
                    let by = f64::from(by) / 100.0;
                    let mut took: Vec<f64> = (0..15).map(|_| { let d = sample(what, &p).unwrap(); let began = Instant::now(); std::hint::black_box(rows::larger(d, by, &p)); began.elapsed().as_secs_f64() * 1000.0 }).collect();
                    took.sort_by(f64::total_cmp);
                    let mut m = Moving { size: (by * 100.0) as u32, ..Moving::new(what) };
                    let mut drawn: Vec<f64> = (0..5).map(|_| { let began = Instant::now(); m.draw(&p); began.elapsed().as_secs_f64() * 1000.0 }).collect();
                    drawn.sort_by(f64::total_cmp);
                    let framed = std::env::var("SIZES_FRAMED").is_ok();
                    let d = if framed { m.drawing.take().unwrap() } else { rows::larger(sample(what, &p).unwrap(), by, &p) };
                    println!("{cw}x{ch} {what:?} at {by}: {} x {}, {:.2} ms in the middle, {:.2} at most; the sample in its frame {:.1} ms", d.size.0, d.size.1, took[7], took[14], drawn[2]);
                    let over: Vec<u8> = d.rgba.chunks_exact(4).flat_map(|c| [70u8, 110, 90].into_iter().zip(&c[..3]).map(|(g, v)| (f32::from(*v) + f32::from(g) * (1.0 - f32::from(c[3]) / 255.0)).round() as u8).collect::<Vec<_>>()).collect();
                    let file = std::fs::File::create(format!("{out}/{ch}-{}-{:03}.png", what.name(), (by * 100.0) as u32)).unwrap();
                    let mut e = png::Encoder::new(std::io::BufWriter::new(file), d.size.0 as u32, d.size.1 as u32);
                    e.set_color(png::ColorType::Rgb);
                    e.write_header().unwrap().write_image_data(&over).unwrap();
                }
            }
        }
    }

    /// Any corner of the sample's frame can be pulled, as a window's: the sample grows and shrinks with the mouse, the opposite
    /// corner stays where it is, and it goes no further than the sizes there are and the game's picture. Anywhere else on it
    /// the mouse moves it.
    #[test]
    fn a_corner_pulls_it_larger_and_smaller() {
        for (cw, ch) in [(1280, 720), (1920, 1080), (3840, 2160), (3440, 1440)] {
            let p = Place::of(cw, ch);
            for (what, begins) in What::ALL.into_iter().flat_map(|w| [60, 100, 130].map(|s| (w, s))) {
                let new = || {
                    let mut m = Moving { size: begins, made_for: (cw, ch), ..Moving::new(what) };
                    m.draw(&p);
                    m.at = (f64::from(cw) * 0.4, f64::from(ch) * 0.35);
                    m
                };
                let frame = |m: &Moving| { let s = m.seen(&p); [m.at.0 + s.0, m.at.1 + s.1, m.at.0 + s.2, m.at.1 + s.3] };
                for (right, under) in [(true, true), (true, false), (false, true), (false, false)] {
                    let mut m = new();
                    let was = frame(&m);
                    let (wide, high) = (was[2] - was[0], was[3] - was[1]);
                    let held = (if right { was[2] } else { was[0] }, if under { was[3] } else { was[1] });
                    let stays = (if right { was[0] } else { was[2] }, if under { was[1] } else { was[3] });
                    let g = m.grip_at(held, &p).unwrap_or_else(|| panic!("{cw}x{ch} {what:?}: no corner at {held:?}"));
                    assert_eq!(looks(Some(g)), if right == under { Pointer::Falls } else { Pointer::Rises });
                    let screen = |x: f64, y: f64| (x.round() as i32 + 100, y.round() as i32 - 50);
                    let (x, y) = screen(held.0, held.1);
                    assert!(!m.take(vec![Mouse::Down(x, y)], (100, -50), &p, (cw, ch)));
                    for by in [1.1, 1.25, 0.9, 0.7, 1.0] {
                        // (the mouse as far from the corner that stays as the frame would be with that)
                        let to = (stays.0 + if right { wide } else { -wide } * by, stays.1 + if under { high } else { -high } * by);
                        let (x, y) = screen(to.0, to.1);
                        m.take(vec![Mouse::Move(x, y)], (100, -50), &p, (cw, ch));
                        let want = (f64::from(begins) * by).clamp(50.0, 200.0);
                        assert!((f64::from(m.size) - want).abs() <= 1.0 + 300.0 / wide.min(400.0), "{cw}x{ch} {what:?} from {begins}: {} at {by}", m.size);
                        m.draw(&p);
                        let is = frame(&m);
                        let there = (if right { is[0] } else { is[2] }, if under { is[1] } else { is[3] });
                        assert!((there.0 - stays.0).abs() <= 1.5 && (there.1 - stays.1).abs() <= 1.5, "{cw}x{ch} {what:?} at {}: {there:?}, stood at {stays:?}", m.size);
                    }
                    assert!(m.dragged && m.turned.is_some());
                    // (far out: no larger than there are sizes, and no further than the picture goes)
                    let (x, y) = screen(held.0 + if right { 9000.0 } else { -9000.0 }, held.1 + if under { 9000.0 } else { -9000.0 });
                    m.take(vec![Mouse::Move(x, y)], (100, -50), &p, (cw, ch));
                    m.draw(&p);
                    let is = frame(&m);
                    assert!(m.size <= 200 && m.size >= begins && is[0] >= -1.5 && is[1] >= -1.5 && is[2] <= f64::from(cw) + 1.5 && is[3] <= f64::from(ch) + 1.5, "{cw}x{ch} {what:?}: {is:?} at {}", m.size);
                    // (let go: the mouse has nothing any more)
                    let size = m.size;
                    m.take(vec![Mouse::Up, Mouse::Move(x - 300, y)], (100, -50), &p, (cw, ch));
                    assert_eq!(m.size, size);
                }
                // in the middle: it is moved, and as large as before
                let mut m = new();
                let was = frame(&m);
                let middle = ((was[0] + was[2]) / 2.0, (was[1] + was[3]) / 2.0);
                assert!(m.grip_at(middle, &p).is_none());
                let (x, y) = (middle.0 as i32, middle.1 as i32);
                m.take(vec![Mouse::Down(x, y), Mouse::Move(x - 40, y + 25), Mouse::Up], (0, 0), &p, (cw, ch));
                let is = frame(&m);
                assert!(m.size == begins && (is[0] - was[0] + 40.0).abs() < 1.0 && (is[1] - was[1] - 25.0).abs() < 1.0, "{was:?}, {is:?}");
                assert!(m.take(vec![Mouse::Right], (0, 0), &p, (cw, ch)));
            }
        }
    }

    /// The wheel on the sample makes it larger and smaller, in steps, and no further than the page's slider goes.
    #[test]
    fn sizes_go_as_far_as_the_page_says() {
        let page = include_str!("../page/index.html");
        for what in What::ALL {
            assert!(page.contains(&format!("id=\"size-{}\" min=\"{}\" max=\"{}\" step=\"1\"", what.name(), SIZES.start(), SIZES.end())), "{}", what.name());
        }
        assert!(SIZES.contains(&100));
        let p = Place::of(1920, 1080);
        let mut m = Moving { made_for: (1920, 1080), at: (600.0, 400.0), ..Moving::new(What::Rows) };
        m.draw(&p);
        // (half a notch twice is one; and one the other way)
        let turn = |m: &mut Moving, by: f64| { m.take(vec![Mouse::Wheel(by, 700, 450)], (0, 0), &p, (1920, 1080)); m.size };
        assert_eq!([turn(&mut m, 0.5), turn(&mut m, 0.5), turn(&mut m, 2.0), turn(&mut m, -1.0), turn(&mut m, 90.0), turn(&mut m, -90.0)], [100, 105, 115, 110, 200, 50]);
    }

    /// By hand, while someone plays with aLogs running: the feed at work with nothing on the screen, for
    /// `FEED_MINUTES` (10). What it notes goes to `log.txt` in `FEED_OUT`, and there too a picture of every row that
    /// came to stand (the game's own above, the row made again over grey under it) and of whatever looked like a row
    /// and was not read. Those pictures are of someone's game: looked at and deleted, never committed.
    #[test]
    #[ignore]
    fn along_while_someone_plays_by_hand() {
        use std::io::Write;
        let out = std::path::PathBuf::from(std::env::var("FEED_OUT").expect("FEED_OUT"));
        std::fs::create_dir_all(&out).unwrap();
        let minutes: u64 = std::env::var("FEED_MINUTES").ok().and_then(|m| m.parse().ok()).unwrap_or(10);
        let mut log = std::fs::OpenOptions::new().create(true).append(true).open(out.join("log.txt")).unwrap();
        let mut say = |text: &str| {
            let s = crate::capture::now_ms();
            let _ = writeln!(log, "{:02}:{:02}:{:02}.{:03} {text}", s / 3_600_000 % 24, s / 60_000 % 60, s / 1000 % 60, s % 1000);
        };
        let mut feed = Feed::new(None);
        // (`FEED_PLAIN`: as it runs for a player, without looking for what is not repeated: to see what it costs)
        (feed.unseen, feed.keep_misses) = (true, std::env::var("FEED_PLAIN").is_err());
        let (began, mut minute, mut was, mut busy, mut n) = (Instant::now(), Instant::now(), (0, 0, (0, 0), 0), Duration::ZERO, 0);
        while began.elapsed() < Duration::from_secs(60 * minutes) {
            let t = Instant::now();
            let state = feed.state.name();
            let (wait, _) = feed.turn(&Wanted { rows: true, catch: true, others: true, always: true, rows_at: None, catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET });
            busy += t.elapsed();
            if feed.state.name() != state {
                feed.notes.push(format!("now: {}", feed.state.name()));
            }
            feed.notes.drain(..).for_each(|line| say(&line));
            let mut keep = |what: &str, m: &rows::Mat, made: Option<Drawing>, at: Rect| {
                // (the part of the picture; under it what was made again, where it was lifted, over grey)
                let mut rgba = vec![255u8; m.w * m.h * 8];
                for y in 0..m.h {
                    for x in 0..m.w {
                        let i = (y * m.w + x) * m.c;
                        rgba[(y * m.w + x) * 4..][..3].copy_from_slice(&[m.data[i + 2], m.data[i + 1], m.data[i]]);
                        rgba[((m.h + y) * m.w + x) * 4..][..3].copy_from_slice(&[96, 96, 96]);
                    }
                }
                if let Some(d) = made {
                    for y in 0..d.size.1 {
                        for x in 0..d.size.0 {
                            let (px, py) = (d.at.0 - at.0 + x as i32, d.at.1 - at.1 + y as i32);
                            if px >= 0 && py >= 0 && (px as usize) < m.w && (py as usize) < m.h {
                                let s = &d.rgba[(y * d.size.0 + x) * 4..][..4];
                                let to = &mut rgba[((m.h + py as usize) * m.w + px as usize) * 4..][..3];
                                (0..3).for_each(|i| to[i] = (f32::from(to[i]) * (1.0 - f32::from(s[3]) / 255.0) + f32::from(s[i])) as u8);
                            }
                        }
                    }
                }
                n += 1;
                rows::write_png(&out.join(format!("{n:04}-{what}.png")), m.w, m.h * 2, &rgba);
            };
            if let Some((m, at, made, what)) = feed.stood.take() {
                keep(what, &m, made, at);
            }
            if let Some(m) = feed.miss.take() {
                keep("miss", &m, None, (0, 0, 0, 0));
            }
            if minute.elapsed() > Duration::from_secs(60) {
                let (lifted, checked) = feed.work();
                say(&format!(
                    "a minute: {} looks, {} new pictures, {} rows lifted, {} checked, {} drawings, {:.0} ms in its turns",
                    feed.looks - was.0, feed.pictures - was.1, lifted - was.2.0, checked - was.2.1, feed.drawings - was.3, busy.as_secs_f64() * 1e3
                ));
                (minute, was, busy) = (Instant::now(), (feed.looks, feed.pictures, (lifted, checked), feed.drawings), Duration::ZERO);
            }
            std::thread::sleep(wait);
        }
        say(&format!("over: {} rows and {} notices of a catch shown", feed.shown_rows, feed.shown_catches));
    }

    /// A map on the game's rows hides them from a copy of the screen: not one that stays out of such copies, nor the
    /// all but unseen window Idyll Helper leaves under the one it keeps out; nor one that only touches their end.
    #[test]
    fn a_map_on_the_rows_is_told_from_one_that_hides_nothing() {
        let rows = (94, 1190, 747, 218);
        let over = |at: Rect, kept_out: bool, process: u32| Over { at, kept_out, process };
        assert!(hides(rows, &[over((40, 1190, 900, 900), false, 7)]));
        assert!(!hides(rows, &[over((40, 1190, 900, 900), true, 7)]));
        assert!(!hides(rows, &[over((40, 1190, 900, 900), false, 7), over((40, 1190, 900, 900), true, 7)]));
        assert!(hides(rows, &[over((40, 1190, 900, 900), false, 7), over((40, 1190, 900, 900), true, 8)]));
        assert!(!hides(rows, &[over((800, 1190, 900, 900), false, 7), over((2900, 40, 900, 900), false, 9)]));
        // (one that covers no more than the bars hides every row all the same)
        assert!(hides(rows, &[over((0, 1190, 200, 900), false, 7)]) && hides(rows, &[over((0, 1190, 124, 900), false, 7)]));
        assert!(!hides(rows, &[over((0, 1190, 100, 900), false, 7)]));
        assert!(!hides(rows, &[]));
    }

    /// A window is said to hide the rows once two looks in a row find it, not where each of two returns to the game
    /// found the map just coming back; and no more once a look finds none.
    #[test]
    fn a_map_that_comes_back_is_not_said_to_be_in_the_way() {
        assert!(!in_the_way(false, true, None) && !in_the_way(false, true, Some(Duration::from_secs(48))));
        assert!(in_the_way(false, true, Some(OVER)) && in_the_way(true, true, None) && in_the_way(true, true, Some(Duration::from_secs(48))));
        assert!(!in_the_way(true, false, Some(OVER)) && !in_the_way(false, false, None));
    }

    /// A game window larger than 4K: an aLogs that takes no picture of it (0.1.46) is asked for eight seconds at a time,
    /// after pauses that grow to five minutes. One that does says so by the size of its first picture: from then on such a
    /// window is like any other.
    #[test]
    fn only_what_a_window_lies_on_is_shown_again() {
        // 4K, and the owner's map: 640 px, 77 px from the left, 1037 down
        let p = Place::of(3840, 2160);
        let map = (77, 1037, 640, 640);
        let row = |n: i32| (p.left.round() as i32, (p.top + 136.0 * p.k * f64::from(n)).round() as i32, (934.0 * p.k) as i32, (112.4 * p.k) as i32);
        assert!(covers(&[map], &[row(0)]) && covers(&[map], &[row(0), row(4)]));
        assert!(!covers(&[], &[row(0)]) && !covers(&[map], &[]));
        // (taken off, both of Idyll Helper's windows: one hidden, the other far off the screen)
        assert!(!covers(&[(-32000, -32000, 640, 640)], &[row(0)]));
        // a map at the other side, one that ends right over the row, aLogs' button on the row's end
        assert!(!covers(&[(3100, 1400, 640, 640)], &[row(0)]));
        assert!(!covers(&[(77, 540, 640, 640)], &[row(0)]));
        assert!(!covers(&[(p.left as i32 + 700, p.top as i32 + 10, 64, 64)], &[row(0)]));
        // one of several is enough: the list is shown whole or not at all
        assert!(covers(&[(77, 1390, 640, 640)], &[row(0), row(1), row(2)]));
    }

    /// The windows as aLogs, Sanctum Helper and Idyll Helper have them on a 4K picture, and rows and cards as they say
    /// them (from the bar to the last word): the empty parts of either hide nothing.
    #[test]
    fn what_is_empty_hides_nothing() {
        let (client, p) = ((0, 0, 3840, 2160), Place::of(3840, 2160));
        let (meter, sanctum, idyll) = (7, 8, 9);
        let lies = |at: Rect, process: u32, said: Rect| !a_sheet(at, client) && covers(&[solid(&Over { at, kept_out: false, process }, (meter, sanctum), client, p.k)], &[said]);
        // (a row's bar and words; `end`: where the words end, 414 for "Voxel Coin x4", 840 for the longest)
        let row = |n: i32, end: i32| (109, 1206 + 109 * n, end - 109, 58);
        let card = (110, 1190, 512, 141);
        for n in 0..4 {
            for end in [414, 753, 840] {
                assert!(lies((96, 1018, 640, 744), idyll, row(n, end)) && lies((77, 1037, 640, 640), idyll, row(n, end)), "row {n} to {end} under Idyll Helper's map");
            }
        }
        assert!(lies((96, 1018, 640, 744), idyll, card) && lies((0, 1396, 764, 764), sanctum, row(4, 600)));
        // Idyll Helper's map right over the first row: only its room for words lies on it; and right of a short name
        assert!(!lies((96, 510, 640, 744), idyll, row(0, 600)) && !lies((620, 1018, 640, 744), idyll, row(0, 414)));
        assert!(lies((620, 1018, 640, 744), idyll, row(0, 840)), "on the end of a long one");
        // Sanctum Helper's map over the first row, and right of all: its empty border lies on them
        assert!(!lies((160, 410, 880, 880), sanctum, row(0, 600)) && !lies((900, 1100, 880, 880), sanctum, row(0, 840)));
        // aLogs' own notice over a catch's card, its DPS window on the rows, and the sheet of an alert at 1440p
        assert!(!lies((36, 1051, 720, 128), meter, card) && lies((96, 1100, 500, 700), meter, row(0, 600)));
        assert!(!lies((0, 0, 2560, 1440), meter, row(0, 600)) && !lies((640, 360, 2560, 1440), meter, row(0, 840)));
    }

    /// One look without a window on it is a map changing its windows; none for a while, and it is gone. The first look at
    /// something new goes by what is there then.
    #[test]
    fn a_map_is_gone_when_it_stays_away() {
        let (now, ms) = (Instant::now(), Duration::from_millis);
        let mut c = Cover::default();
        c.found(false, now);
        assert!(!c.is);
        c.found(true, now + ms(50));
        assert!(c.is);
        c.found(false, now + ms(100));
        assert!(c.is, "one look without it");
        c.found(true, now + ms(150));
        c.found(false, now + ms(349));
        assert!(c.is);
        c.found(false, now + ms(350));
        assert!(!c.is, "gone for a fifth of a second");
        c.found(true, now + ms(400));
        c.nothing();
        c.found(false, now + ms(420));
        assert!(!c.is, "what comes next is another");
    }

    /// By hand, with the game open: which windows of aLogs and its plug-ins lie over it, and how long looking takes.
    /// The game's window by its number, or the first of the kind the game's is.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn the_windows_over_the_game_by_hand() {
        use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
        let game = unsafe { FindWindowW(windows::core::w!("UnityWndClass"), windows::core::PCWSTR::null()) }.expect("no game").0 as usize;
        let client = win::on_screen(game).unwrap_or((0, 0, 3840, 2160));
        for over in win::over(game, client) {
            println!("{over:?}");
        }
        let began = Instant::now();
        let mut feed = Feed::with(None, Window::none());
        for _ in 0..200 {
            std::hint::black_box(feed.maps_now(game, client, 0.8));
        }
        println!("{:.3} ms a look at the windows over {client:?}", began.elapsed().as_secs_f64() * 5.0);
    }

    #[test]
    fn a_window_larger_than_4k_is_asked_for_now_and_then() {
        let mut large = Large::default();
        for size in [(1920, 1080), (3440, 1440), (3840, 2160)] {
            assert!(!large.is(size), "{size:?}");
        }
        let wide = [(5120, 1440), (3840, 2400), (5120, 2160), (5120, 2880), (7680, 4320)];
        assert!(wide.iter().all(|s| large.is(*s)));
        // a quarter of a second a turn, for an hour: when each ask begins, and how long it is
        let (start, ms) = (Instant::now(), Duration::from_millis);
        let mut asks: Vec<(u64, u64)> = vec![];
        for at in (0..3_600_000u64).step_by(250) {
            let vain = large.in_vain();
            if large.ask(7, start + ms(at)) {
                match asks.last_mut() {
                    Some((from, long)) if *from + *long == at => *long += 250,
                    _ => asks.push((at, 250)),
                }
                assert_eq!(vain, asks.len() > 1, "at {at}: said to be in vain only once an ask has gone by");
            }
        }
        assert_eq!(asks[..5].iter().map(|a| a.0).collect::<Vec<_>>(), [0, 18_000, 56_000, 124_000, 432_000]);
        assert!(asks.iter().all(|a| a.1 == 8_000), "{asks:?}");
        assert_eq!(asks.len(), 15, "{asks:?}");
        // another window of the game, or Move it: at once, as the first time
        assert!(large.ask(8, start + ms(3_600_000)) && !large.in_vain());
        // away from the game after four seconds: that minute doesn't count (but for half a second)
        for at in (0..4_000u64).step_by(250) {
            assert!(large.ask(9, start + ms(at)));
        }
        assert!((60_000..63_750u64).step_by(250).all(|at| large.ask(9, start + ms(at))) && !large.in_vain());
        assert!(!large.ask(9, start + ms(63_750)) && large.in_vain());
        large.anew();
        assert!(!large.in_vain() && large.ask(9, start + ms(64_000)));
        // aLogs has taken a picture of such a window
        large.taken = true;
        assert!(!wide.iter().any(|s| large.is(*s)));
        large.anew();
        assert!(large.taken, "for as long as this runs");
    }

    /// What is said while there is nothing to look at: that the window is too large stays said, on the page, with the
    /// game minimised and after Move it, until aLogs takes a picture of such a window or one that fits is in front.
    #[test]
    fn a_window_too_large_stays_said() {
        let mut feed = Feed::with(None, Window::none());
        let (start, ms) = (Instant::now(), Duration::from_millis);
        // (as `begin_move`, which does nothing where there is no window)
        let moves = |f: &mut Feed| {
            f.moving = Some(Moving { touched: start, ..Moving::new(What::Rows) });
            f.large.again();
        };
        let said = |f: &Feed| [f.unseen(true, true, State::NoPicture), f.unseen(true, false, State::NoPicture), f.unseen(false, true, State::NotInFront), f.unseen(false, false, State::NoPicture)];
        assert_eq!(said(&feed), [State::NoPicture, State::Off, State::NotInFront, State::NoPicture]);
        moves(&mut feed);
        assert_eq!((feed.unseen(true, true, State::NoPicture), feed.unseen(false, true, State::NotInFront)), (State::Moving, State::Moving));
        feed.moving = None;
        // eight seconds in vain
        assert!((0..8_000u64).step_by(250).all(|at| feed.large.ask(7, start + ms(at))) && !feed.large.ask(7, start + ms(8_000)));
        assert_eq!(said(&feed), [const { State::TooLarge }; 4]);
        // Move it: asked at once and for as long again, and still said
        assert!(!feed.large.ask(7, start + ms(9_000)));
        moves(&mut feed);
        assert_eq!(said(&feed), [const { State::TooLarge }; 4]);
        assert!((9_000..17_000u64).step_by(250).all(|at| feed.large.ask(7, start + ms(at))) && !feed.large.ask(7, start + ms(17_000)));
        feed.moving = None;
        assert_eq!(said(&feed), [const { State::TooLarge }; 4]);
        // a picture of it came; or a window that fits is in front
        feed.large.taken = true;
        assert_eq!(said(&feed), [State::NoPicture, State::Off, State::NotInFront, State::NoPicture]);
        feed.large.taken = false;
        feed.large.anew();
        assert_eq!(said(&feed), [State::NoPicture, State::Off, State::NotInFront, State::NoPicture]);
    }

    /// The app copies the screen until it says that it has the game's window alone, at all times: not by a copy of the
    /// window made for a moment, nor by anything it does while the meter wants the window alone.
    #[test]
    fn whether_the_app_copies_the_screen_goes_by_what_it_does_now() {
        let says = |flags: u32, burst: bool| Game { screen_copy: flags & 2 != 0, source: flags >> 4, burst, ..Game::default() };
        assert!(copies_now(false, &says(2 | 3 << 4, false)));
        assert!(copies_now(true, &says(1 << 4, true)) && copies_now(true, &says(4 << 4, true)) && copies_now(true, &says(0, false)));
        assert!(!copies_now(true, &says(4 << 4, false)));
        assert!(!copies_now(false, &says(4 << 4, false)) && !copies_now(false, &says(4 << 4, true)) && !copies_now(false, &says(0, false)));
    }

    /// A bar that was no row's is let be for as long as it stays, up to three seconds, also when the next picture of the
    /// narrow part is a late one; once it has been gone for a moment, a bar at its place is another.
    #[test]
    fn a_bar_that_is_no_rows_is_let_be() {
        let mut feed = Feed::with(None, Window::none());
        let t = Instant::now();
        let bar = || vec![Bar { x: 54.0, y: 640.0, colour: [200.0; 3], clear: 60.0, tall: 40.0, thirds: [[200.0; 3]; 3] }];
        let (after, mut n) = (|ms: u64| t + Duration::from_millis(ms), 0);
        feed.dull.push(Dull { x: 54.0, y: 640.0, seen: t, until: t + DULL });
        while after(n) < t + DULL {
            n += 2 * IDLE_MS + LAG_MS;
            let mut bars = bar();
            feed.let_be(&mut bars, after(n), false);
            assert_eq!(bars.is_empty(), after(n) < t + DULL, "{n} ms after it was let be");
        }
        feed.dull.push(Dull { x: 54.0, y: 640.0, seen: t, until: t + DULL });
        let mut bars = bar();
        feed.let_be(&mut bars, after(900), false);
        assert_eq!(bars.len(), 1);
        // (among rows, only what stood far longer than a row does)
        feed.dull.push(Dull { x: 54.0, y: 640.0, seen: t, until: t + DULL });
        feed.dull.push(Dull { x: 90.0, y: 640.0, seen: t, until: t + STUCK });
        let mut bars = bar();
        bars.push(Bar { x: 90.0, ..bar().remove(0) });
        feed.let_be(&mut bars, after(400), true);
        assert!(bars.len() == 1 && bars[0].x == 54.0, "{bars:?}");
    }

    /// Places whose rows may show in each other's narrow part are looked at together: on a 16:10 picture the list
    /// drawn at the picture's own size and the one of a 16:9 drawing in its middle; never one of another scale.
    #[test]
    fn places_right_by_each_other_are_watched_together() {
        let tall = Place::all(1920, 1200);
        let by: Vec<Place> = beside(&tall, 0).iter().map(|i| tall[*i]).collect();
        assert!(by.len() == 2 && by.iter().all(|p| (p.k - 0.4).abs() < 1e-9) && (by[1].top - by[0].top + 60.0).abs() < 1e-6, "{by:?} of {tall:?}");
        let wide = Place::all(3440, 1440);
        assert_eq!(beside(&wide, 0), vec![0]);
        assert_eq!(beside(&wide, 1), vec![1]);
    }
}

#[cfg(test)]
#[path = "play.rs"]
mod play;

#[cfg(test)]
#[path = "play_catch.rs"]
mod play_catch;

/// What was tried on the placing and the state of the sample (an attack on commit 4513905).
#[cfg(test)]
#[path = "attack.rs"]
mod attack;
