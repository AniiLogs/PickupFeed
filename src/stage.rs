//! What the feed shows once the player has said how it comes, how long it stays and how it goes: a stage for each of the
//! three kinds, with copies of what the game says on it. A copy comes when the game's own is there (and covered), in the way
//! that was chosen; it stands as long as that was asked for, also after the game's has gone, or goes before it; and it goes
//! in the way chosen for that. (With nothing chosen none of this is used: rows.rs, cards.rs and notices.rs show what the
//! game does as it does it.)
//!
//! What is there of the game's own is told anew at every step (`Told`), each with a number that it keeps for as long as it
//! is there. That way a copy is never shown twice, one that has gone early does not come back while the game's still
//! stands, and one that says something new (another count) does.

use crate::canvas::{Bounds, Canvas, Goes, Pixels, Sized, holds, roomed};
use crate::feed::{What, held_on};
use crate::hints::Hints;
use crate::rows::{self, Drawing, Lifted, Made, Place, Rect};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How one comes, or goes: slides in from (out to) that side and fades on the way (`Edge`: the side of the game's picture that
/// it stands nearest to), fades where it stands, or is there (gone) at once. (All of this as aLogs' own notices do it, its
/// crates/alogs-meter/src/notice_motion.rs: how far they slide, which edge is the nearest, how they fade.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Edge,
    Left,
    Right,
    Top,
    Bottom,
    Fade,
    Pop,
}

impl Way {
    pub const ALL: [Way; 7] = [Way::Edge, Way::Left, Way::Right, Way::Top, Way::Bottom, Way::Fade, Way::Pop];

    /// What the page and the settings call it (aLogs' own notices have the same names).
    pub fn name(self) -> &'static str {
        match self {
            Way::Edge => "edge",
            Way::Left => "left",
            Way::Right => "right",
            Way::Top => "top",
            Way::Bottom => "bottom",
            Way::Fade => "fade",
            Way::Pop => "pop",
        }
    }
}

/// What the player has set of it (None: as it was before there was anything to set): how they come and go, how long that
/// takes, and how long they stand in between (None: as long as the game's own; seconds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub comes: Option<Way>,
    pub goes: Option<Way>,
    pub moves: Option<f64>,
    pub stays: Option<f64>,
}

/// How long the player may have it take, and have them stay (seconds).
pub const MOVES: std::ops::RangeInclusive<f64> = 0.1..=1.5;
pub const STAYS: std::ops::RangeInclusive<f64> = 1.0..=15.0;
/// A slide goes on until nothing of it is on the game's picture any more, but at most as far as it is wide itself, and this
/// much more (units: aLogs' 18 pixels at 1920 x 1080), sideways and up and down alike.
const MARGIN: f64 = 45.0;
/// How long it takes where only something else was set: the game's own quarter of a second.
const MOVES_ELSE: f64 = 0.25;
/// One that has to make room, or that the map no longer covers, is gone within this (seconds).
const QUICK: f64 = 0.25;
/// How long the hints under one take to go once the game does not take those buttons any more (seconds).
const HINTS_GO: f64 = 0.1;
/// One of the game's own that was lost without being seen to fade, and is found again within this, is the same one.
const FOUND: Duration = Duration::from_millis(600);
/// A row is so for as long as the game's own can be there, since it came or last said something new: the three seconds that
/// the game gives each (a menu may have hidden it meanwhile); and for this long after it was lost.
const LIVES: Duration = Duration::from_millis(3000);
const ROW_FOUND: Duration = Duration::from_millis(250);
/// What one says as the game takes it away is none of its own: the game fades it out, and a look or two may still have found
/// it, grey, with the world showing through. Its picture is the one from before what changed so shortly before it was gone.
const LAST_LOOKS: Duration = Duration::from_millis(500);
/// What the looks don't agree on yet (it still slides in) is shown once they have all seen it for this long: more than one of
/// them. What only one look took for something is not shown: it might stay for a quarter of a minute.
const UNSURE: Duration = Duration::from_millis(90);

impl Motion {
    /// Nothing set.
    pub const UNSET: Motion = Motion { comes: None, goes: None, moves: None, stays: None };

    /// How long one of the two ways takes (seconds).
    fn takes(&self, way: Option<Way>) -> f64 {
        if way == Some(Way::Pop) { 0.0 } else { self.moves.unwrap_or(MOVES_ELSE) }
    }
}

/// The picture of one, with nothing under it.
#[derive(Clone)]
pub enum Face {
    Row(Rc<Lifted>, Rc<Made>),
    Flat(Rc<Vec<u8>>),
}

/// One of the things that the game says now.
#[derive(Clone)]
pub struct Told {
    /// The same for as long as it is there; and how many times it has said something else since (another count).
    pub id: u32,
    pub turn: u32,
    /// The game has it, and is not taking it away; it was seen to fade; two looks agreed on what it says; the last look did not
    /// see it.
    pub live: bool,
    pub fades: bool,
    pub sure: bool,
    pub missed: bool,
    /// Its picture: where that was in the game's, its size, and the most it may be shown of it.
    pub face: Face,
    pub at: (i32, i32),
    pub size: (usize, usize),
    pub most: f32,
    /// The button hints under it, how strongly they show, and how far the ring round a button that is held is.
    pub hints: Option<Rc<Hints>>,
    pub hint: f32,
    pub ring: f64,
    /// Its own corner on the game's picture; from there on (pixels there): what of it has to be on the screen, how wide it is
    /// itself, and how far down the next one stands under it.
    pub from: (f64, f64),
    pub seen: Bounds,
    pub wide: f64,
    pub next: f64,
}

impl Told {
    /// Until when it may be found again that was lost then, without being seen to fade; it came at `since`.
    fn found_until(&self, lost: Instant, since: Instant) -> Instant {
        match self.face {
            Face::Row(..) => (lost + ROW_FOUND).max(since + LIVES),
            Face::Flat(_) => lost + FOUND,
        }
    }

    /// Whether that is this one, found again: it says the same, at its place or further up.
    fn found_as(&self, t: &Told) -> bool {
        t.from.1 < self.from.1 + 0.3 * t.next && self.says_as(t)
    }

    /// Whether another one says the same.
    fn says_as(&self, other: &Told) -> bool {
        match (&self.face, &other.face) {
            (Face::Row(a, _), Face::Row(b, _)) => rows::same(a, b),
            (Face::Flat(a), Face::Flat(b)) => {
                let ((w, h), (ow, oh)) = (self.size, other.size);
                if w.abs_diff(ow) > 4 || h.abs_diff(oh) > 4 {
                    return false;
                }
                let (mut all, mut off) = (0, 0);
                for y in (0..h.min(oh)).step_by(3) {
                    for x in (0..w.min(ow)).step_by(3) {
                        let (p, q) = (&a[(y * w + x) * 4..][..4], &b[(y * ow + x) * 4..][..4]);
                        if p[3].max(q[3]) > 100 {
                            all += 1;
                            off += u32::from((0..4).any(|c| p[c].abs_diff(q[c]) > 48));
                        }
                    }
                }
                off * 12 < all
            }
            _ => false,
        }
    }
}

/// Why one goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Why {
    /// The game has taken its own away; or its time is up; or newer ones need the room.
    Taken,
    Over,
    Room,
    /// Nothing covers the game's own any more: it is not shown twice.
    Bare,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Comes,
    /// Since when.
    Stands(Instant),
    Goes(Why),
    /// Not there any more; those under it move up into its place.
    Closes,
}

/// A copy of something the game says.
struct One {
    told: Told,
    /// The game still has it. If not: since when, and whether it was seen to fade.
    own: bool,
    lost: Option<(Instant, bool)>,
    /// When it came, or last said something new. And what it was before its picture last changed, and when that was.
    since: Instant,
    before: Option<(Told, Instant)>,
    phase: Phase,
    /// How far it is on its way (0 to 1), how long all of that takes (seconds), where it set out from and how strongly it
    /// showed there, and how much further it goes.
    on: f64,
    takes: f64,
    from: ((f64, f64), f64),
    to: (f64, f64),
    /// How strongly its hints show.
    hint: f32,
    /// How much of its place it takes from those under it, and how far the others have made room for it at the picture's edge
    /// (0 to 1).
    room: f64,
    there: f64,
    sized: (Sized<Made>, Sized<Vec<u8>>, Sized<Hints>),
}

impl One {
    /// How far from its place it is now (pixels of the game's picture), and how strongly it shows.
    fn now(&self) -> ((f64, f64), f64) {
        let ((x, y), strong) = self.from;
        let on = self.on.clamp(0.0, 1.0);
        match self.phase {
            // (fast at first, then slowly the last of it)
            Phase::Comes => {
                let left = (1.0 - on).powi(3);
                ((x * left, y * left), strong + (1.0 - strong) * (1.0 - left))
            }
            Phase::Stands(_) => ((0.0, 0.0), 1.0),
            // (and the other way round)
            Phase::Goes(_) => {
                let far = on.powi(3);
                ((x + self.to.0 * far, y + self.to.1 * far), strong * (1.0 - far))
            }
            Phase::Closes => ((0.0, 0.0), 0.0),
        }
    }

    fn is_there(&self) -> bool {
        matches!(self.phase, Phase::Comes | Phase::Stands(_))
    }

    /// On its way in (again, from where it is).
    fn comes(&mut self, m: &Motion) {
        (self.from, self.on, self.takes, self.phase) = (self.now(), 0.0, m.takes(m.comes), Phase::Comes);
    }

    /// Until when one like it, at its place or further up, is this one found again: its own was lost, but not seen to go.
    fn found_until(&self) -> Option<Instant> {
        self.lost.filter(|(_, faded)| !faded).map(|(when, _)| self.told.found_until(when, self.since))
    }

    /// It makes room at once, while it goes.
    fn makes_room(&self) -> bool {
        matches!(self.phase, Phase::Closes | Phase::Goes(Why::Room))
    }
}

/// One that has gone before the game's own did: not shown again as long as the game has it.
struct Done {
    told: Told,
    since: Instant,
    /// Until when it may be found again, while the game does not seem to have it.
    until: Option<Instant>,
}

/// The copies of one kind, from the first (the oldest) to the last.
pub struct Stage {
    what: What,
    all: Vec<One>,
    changed: bool,
    done: Vec<Done>,
    /// What only one look has seen so far, and since when.
    unsure: Vec<(u32, Instant)>,
    /// The place of the game's list that the copies are told from; how far under its top the first one stands; and which
    /// side that one is nearest to: they all come from there and go there, also those under it that may be nearer to another.
    /// All of that from when the first one comes until the last has gone.
    p: Place,
    first: f64,
    pub nearest: Way,
    /// Where the game's list was when it last said something of this kind.
    pub last: Place,
    /// Where their corner stands on the game's picture, whether that is certain yet (`stands_at`), how large they are shown,
    /// and the size of the picture.
    at: (f64, f64),
    placed: bool,
    by: f64,
    size: (i32, i32),
    /// When the first one came; how far right they have needed room so far; and how far from their own place they stand, so
    /// that they don't lie on another kind.
    pub came: Option<Instant>,
    widest: f64,
    pub aside: Option<f64>,
    /// How far they still are from where they are to stand since the map beside which they stand has moved (pixels).
    pub drifts: (f64, f64),
}

impl Stage {
    pub fn new(what: What) -> Stage {
        Stage { what, all: vec![], changed: false, done: vec![], unsure: vec![], p: Place { k: 1.0, left: 0.0, top: 0.0 }, last: Place { k: 1.0, left: 0.0, top: 0.0 }, first: 0.0, nearest: Way::Left, at: (0.0, 0.0), placed: false, by: 1.0, size: (0, 0), came: None, widest: 0.0, aside: None, drifts: (0.0, 0.0) }
    }

    /// How many there may be, and how high all of them together (units).
    fn most(&self) -> (usize, f64) {
        match self.what {
            // (as many as the game's own list has)
            What::Rows => (5, 5.0 * 136.0),
            // (a panel and two cards, or three cards)
            What::Catch => (3, 1180.0),
            What::Others => (3, 1000.0),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// How many are on the screen.
    pub fn len(&self) -> usize {
        self.all.iter().filter(|c| c.phase != Phase::Closes).count()
    }

    /// Whether one of them is on its way in or out.
    pub fn moves(&self) -> bool {
        self.all.iter().any(|c| matches!(c.phase, Phase::Comes | Phase::Goes(_)))
    }

    /// Whether the game still has something that has had its time here.
    pub fn has_shown(&self) -> bool {
        self.done.iter().any(|d| d.until.is_none())
    }

    pub fn clear(&mut self) {
        *self = Stage { changed: true, ..Stage::new(self.what) };
    }

    /// Whether one of these is to come up here.
    pub fn takes(&self, there: &[Told]) -> bool {
        there.iter().any(|t| t.live && !self.is_done(t) && !self.all.iter().any(|c| c.told.id == t.id))
    }

    fn is_done(&self, t: &Told) -> bool {
        self.done.iter().any(|d| (d.told.id, d.told.turn) == (t.id, t.turn))
    }

    /// Where the game's list is for what is here: where it is looked for now (`p`), or, while the game says nothing of this
    /// kind, where that was when it last did (the looks go through the other places the list may be at meanwhile).
    pub fn place(&self, there: &[Told], p: &Place) -> Place {
        if self.all.is_empty() || there.iter().any(|t| t.live) { *p } else { self.last }
    }

    /// Where one stands that is so far under the list's top: left, top, right, foot, on the screen's own pixels.
    fn frame(&self, t: &Told, down: f64) -> Bounds {
        let (l, top, r, f) = (t.seen.0 * self.by, (down + t.seen.1) * self.by, t.seen.2 * self.by, (down + t.seen.3) * self.by);
        // (one under the last that there is room for: the others move up for it)
        let (x, y) = held_on(self.at, (l, top, r, f), self.size);
        (x + l, y + top, x + r, y + f)
    }

    /// The side of the game's picture that one is nearest to: as near to the left or the right as to the top or the foot, that
    /// one.
    fn near(&self, t: &Told, down: f64) -> Way {
        let ((l, top, r, f), (cw, ch)) = (self.frame(t, down), self.size);
        let far = [(l, Way::Left), (f64::from(cw) - r, Way::Right), (top, Way::Top), (f64::from(ch) - f, Way::Bottom)];
        // (to a hundredth of a pixel: what is right at two edges is at both)
        far.into_iter().min_by_key(|(d, _)| (d * 100.0).round() as i64).map_or(Way::Left, |f| f.1)
    }

    /// How far from its place one begins, or ends, that stands so far under the list's top (pixels of the game's picture).
    fn far(&self, way: Option<Way>, t: &Told, down: f64, leaves: bool) -> (f64, f64) {
        let ((l, top, r, f), (cw, ch)) = (self.frame(t, down), self.size);
        let off = |until_outside: f64| (until_outside / self.by).min(t.wide + MARGIN * self.p.k).max(0.0);
        match way.map(|w| if w == Way::Edge { self.nearest } else { w }) {
            Some(Way::Left) => (-off(r), 0.0),
            Some(Way::Right) => (off(f64::from(cw) - l), 0.0),
            Some(Way::Top) => (0.0, -off(f)),
            Some(Way::Bottom) => (0.0, off(f64::from(ch) - top)),
            // (the game's rows go to the left as they fade, a little way)
            None if leaves && self.what == What::Rows => (-rows::COMES * self.p.k, 0.0),
            _ => (0.0, 0.0),
        }
    }

    /// Where the corner of all of them stands now (feed.rs: no kind on another, and all of it on the picture). The first time that
    /// is said, what has only just set out does so from there.
    pub fn stands_at(&mut self, at: (f64, f64), m: &Motion) {
        self.at = at;
        if !std::mem::replace(&mut self.placed, true) && !self.all.is_empty() {
            self.nearest = self.near(&self.all[0].told, self.first);
            for i in 0..self.all.len() {
                if self.all[i].phase == Phase::Comes {
                    self.all[i].from.0 = self.far(m.comes, &self.all[i].told, self.down(i), false);
                }
            }
        }
    }

    /// How far under the list's top one of them stands (pixels of the game's picture).
    fn down(&self, i: usize) -> f64 {
        self.first + self.all[..i].iter().map(|c| c.told.next * c.room).sum::<f64>()
    }

    /// One of them is to go.
    fn leave(&mut self, i: usize, why: Why, m: &Motion) {
        let to = self.far(m.goes, &self.all[i].told, self.down(i), true);
        let c = &mut self.all[i];
        let takes = if matches!(why, Why::Room | Why::Bare) { m.takes(m.goes).min(QUICK) } else { m.takes(m.goes) };
        let from = c.now();
        // (one that has not come all the way yet is on that side already, or on the other)
        let left = |to: f64, from: f64| if to == 0.0 { 0.0 } else { to - from };
        let to = (left(to.0, from.0.0), left(to.1, from.0.1));
        (c.from, c.to, c.on, c.takes, c.phase) = (from, to, 0.0, takes, Phase::Goes(why));
        if matches!(why, Why::Over | Why::Room) && (c.own || c.found_until().is_some()) {
            self.done.push(Done { told: c.told.clone(), since: c.since, until: c.found_until() });
        }
        self.changed = true;
    }

    /// What the game says of this kind now, from the first to the last, and whether that is to be shown here (it is covered, or
    /// always wanted). `p`: the place of its list. `at`: where the first one's corner would be, how large they are shown, and
    /// the size of the game's picture.
    pub fn sees(&mut self, there: &[Told], shown: bool, m: &Motion, now: Instant, p: &Place, (at, by, (cw, ch)): ((f64, f64), f64, (i32, i32))) {
        let p = &self.place(there, p);
        // (the game draws in another size now: nothing of before fits)
        if !self.all.is_empty() && (self.p.k / p.k - 1.0).abs() > 0.002 {
            self.clear();
        }
        self.last = *p;
        if self.all.is_empty() {
            (self.p, self.widest, self.came, self.aside, self.drifts, self.at, self.placed) = (*p, 0.0, None, None, (0.0, 0.0), at, false);
        }
        (self.by, self.size) = (by, (cw, ch));
        let by_so_much = ((self.p.left - p.left).round(), (self.p.top - p.top).round());
        let here = |t: &Told| Told { at: (t.at.0 + by_so_much.0 as i32, t.at.1 + by_so_much.1 as i32), from: (t.from.0 + by_so_much.0, t.from.1 + by_so_much.1), ..t.clone() };
        for d in &mut self.done {
            let of = there.iter().find(|t| t.id == d.told.id);
            d.until = match (of, d.until) {
                (Some(t), _) if t.live => None,
                (Some(t), _) if t.fades => Some(now),
                (_, None) => Some(d.told.found_until(now, d.since)),
                (_, until) => until,
            };
        }
        // (one that the game takes away has its number until it is gone: it does not come back under that)
        self.done.retain(|d| there.iter().any(|t| t.id == d.told.id) || d.until.is_none_or(|until| now < until));
        self.unsure.retain(|(id, _)| there.iter().any(|t| t.id == *id));
        for c in self.all.iter_mut().filter(|c| c.own) {
            let of = there.iter().find(|t| t.id == c.told.id);
            if !of.is_some_and(|t| t.live) {
                (c.own, c.lost, self.changed) = (false, Some((now, of.is_some_and(|t| t.fades))), true);
                if let Some((told, _)) = c.before.take_if(|(_, when)| now.duration_since(*when) < LAST_LOOKS) {
                    c.told = Told { id: c.told.id, turn: c.told.turn, ..told };
                }
            }
        }
        for t in there.iter().filter(|t| t.live) {
            let t = here(t);
            // (the same as before; or one that was lost for a moment, at its place or further up)
            let known = self.all.iter().position(|c| c.told.id == t.id && c.phase != Phase::Closes).or_else(|| {
                let lost = |c: &One| !c.own && c.phase != Phase::Closes && c.found_until().is_some_and(|until| now < until);
                self.all.iter().position(|c| lost(c) && c.told.found_as(&t))
            });
            if let Some(i) = known {
                self.again(i, t, shown, m, now);
                continue;
            }
            // (nor is one that has had its time already another one because it was lost for a moment)
            if let Some(d) = self.done.iter_mut().find(|d| d.until.is_some_and(|until| now < until) && d.told.id != t.id && d.told.found_as(&t)) {
                (d.told.id, d.told.turn, d.until) = (t.id, t.turn, None);
            }
            if !shown || self.is_done(&t) {
                continue;
            }
            if !t.sure {
                if t.missed {
                    self.unsure.retain(|u| u.0 != t.id);
                    continue;
                }
                let since = self.unsure.iter().find(|u| u.0 == t.id).map(|u| u.1);
                if since.is_none() {
                    self.unsure.push((t.id, now));
                }
                if since.is_none_or(|since| now.duration_since(since) < UNSURE) {
                    continue;
                }
            }
            self.done.retain(|d| d.told.id != t.id);
            self.adds(t, m, now);
        }
        // (no more than there is room for: the oldest make way for the newest)
        let (most, high) = self.most();
        let high = (high * self.p.k).min(f64::from(ch) / by);
        loop {
            let standing: Vec<usize> = (0..self.all.len()).filter(|i| self.all[*i].is_there()).collect();
            if standing.len() < 2 || standing.len() <= most && standing.iter().map(|i| self.all[*i].told.next).sum::<f64>() <= high + 1.0 {
                break;
            }
            self.leave(standing[0], Why::Room, m);
        }
        // (nor do those that go keep the newest from their places: a slow way out may take longer than the next ones to come)
        while self.all.iter().filter(|c| !c.makes_room()).map(|c| c.told.next * c.room).sum::<f64>() > high + 1.0
            && let Some(c) = self.all.iter_mut().find(|c| matches!(c.phase, Phase::Goes(Why::Taken | Why::Over)))
        {
            c.phase = Phase::Goes(Why::Room);
        }
    }

    /// One that is here already, as the game has it now.
    fn again(&mut self, i: usize, t: Told, shown: bool, m: &Motion, now: Instant) {
        let c = &mut self.all[i];
        let same = match (&c.told.face, &t.face) {
            (Face::Row(_, a), Face::Row(_, b)) => Rc::ptr_eq(a, b),
            (Face::Flat(a), Face::Flat(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        let hints = match (&c.told.hints, &t.hints) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        self.changed |= !same || !hints || c.told.ring != t.ring || c.told.hint != t.hint;
        let new = c.told.id == t.id && c.told.turn != t.turn;
        if new {
            c.since = now;
        }
        if !same && matches!(t.face, Face::Flat(_)) && c.before.as_ref().is_none_or(|(_, when)| now.duration_since(*when) >= LAST_LOOKS) {
            c.before = Some((c.told.clone(), now));
        }
        // (found again under another number: what has had its time has it under that one)
        for d in self.done.iter_mut().filter(|d| c.told.id != t.id && d.told.id == c.told.id) {
            (d.told.id, d.told.turn, d.until) = (t.id, t.turn, None);
        }
        (c.told, c.own, c.lost) = (t, true, None);
        match c.phase {
            // (it says something new: its time begins again)
            Phase::Stands(_) if new => c.phase = Phase::Stands(now),
            Phase::Goes(Why::Over) if new => {
                let id = c.told.id;
                c.comes(m);
                self.done.retain(|d| d.told.id != id);
            }
            Phase::Goes(Why::Taken | Why::Bare) if shown => c.comes(m),
            _ => {}
        }
        if !shown && self.all[i].is_there() {
            self.leave(i, Why::Bare, m);
        }
    }

    /// A new one: under those that are here, or where the game has it among those that it still has.
    fn adds(&mut self, t: Told, m: &Motion, now: Instant) {
        let alone = self.all.is_empty();
        if alone {
            // (where the first one stands: the messages have places of their own, the others begin at the list's top)
            self.first = if self.what == What::Others { t.from.1 - self.p.top } else { 0.0 };
            self.came = Some(now);
            self.nearest = self.near(&t, self.first);
        }
        let i = self.all.iter().position(|c| c.own && c.told.from.1 > t.from.1 + 0.5).unwrap_or(self.all.len());
        // (one that is older than all of those there is room for: it has had its time)
        if i == 0 && self.all.iter().filter(|c| c.is_there()).count() >= self.most().0 {
            self.done.push(Done { told: t, since: now, until: None });
            return;
        }
        let from = self.far(m.comes, &t, self.down(i), false);
        // (with nothing said, a row comes up as it always did: from a third of its strength)
        let strong = if m.comes.is_none() && self.what == What::Rows { 0.35 } else { 0.0 };
        self.all.insert(i, One {
            own: true,
            lost: None,
            since: now,
            before: None,
            phase: Phase::Comes,
            on: 0.0,
            takes: m.takes(m.comes),
            from: (from, strong),
            to: (0.0, 0.0),
            hint: t.hint,
            room: if i == self.all.len() { 1.0 } else { 0.0 },
            there: if alone { 1.0 } else { 0.0 },
            sized: Default::default(),
            told: t,
        });
        self.changed = true;
    }

    /// A step on, `dt` seconds after the last: whether anything on the screen changed.
    pub fn step(&mut self, dt: f64, now: Instant, m: &Motion) -> bool {
        let mut changed = std::mem::take(&mut self.changed);
        for i in 0..self.all.len() {
            let c = &mut self.all[i];
            match c.phase {
                Phase::Comes => {
                    c.on = if c.takes > 0.0 { c.on + dt / c.takes } else { 1.0 };
                    if c.on >= 1.0 {
                        c.phase = Phase::Stands(now);
                    }
                    changed = true;
                }
                Phase::Goes(_) => {
                    c.on = if c.takes > 0.0 { c.on + dt / c.takes } else { 1.0 };
                    if c.on >= 1.0 {
                        c.phase = Phase::Closes;
                    }
                    changed = true;
                }
                _ => {}
            }
            // (the hints go with the game's own, whatever else stays)
            let hint = if c.own && c.told.hints.is_some() { c.told.hint } else { (c.hint - (dt / HINTS_GO) as f32).max(0.0) };
            changed |= hint != c.hint;
            c.hint = hint;
            let over = match (c.phase, m.stays) {
                (Phase::Stands(since), Some(stays)) => (now.duration_since(since).as_secs_f64() >= stays - 0.002).then_some(Why::Over),
                (Phase::Stands(_), None) => (!c.own).then_some(Why::Taken),
                _ => None,
            };
            if let Some(why) = over {
                self.leave(i, why, m);
                changed = true;
                // (at once is at once, not a step later)
                if self.all[i].takes == 0.0 {
                    self.all[i].phase = Phase::Closes;
                }
            }
        }
        // (nobody makes room, or moves up, while none is there to stay: the last ones go where they are)
        if self.all.iter().any(One::is_there) {
            for c in &mut self.all {
                let was = (c.room, c.there);
                (c.room, c.there) = (roomed(c.room, c.makes_room(), dt), roomed(c.there, c.makes_room(), dt));
                changed |= was != (c.room, c.there);
            }
        }
        let (before, any) = (self.all.len(), self.all.iter().any(|c| c.phase != Phase::Closes));
        self.all.retain(|c| any && (c.phase != Phase::Closes || c.room > 0.0));
        self.changed = false;
        changed | (self.all.len() != before)
    }

    /// When something is to happen here next though nothing is said and nothing moves: the first one's time is up.
    pub fn due(&self, m: &Motion) -> Option<Instant> {
        let stays = Duration::from_secs_f64(m.stays?);
        self.all.iter().filter_map(|c| if let Phase::Stands(since) = c.phase { Some(since + stays) } else { None }).min()
    }

    /// Each with how far its corner is under the list's top (pixels of the game's picture).
    fn placed(&self) -> impl Iterator<Item = (&One, f64)> {
        self.all.iter().scan(self.first, |down, c| {
            let here = *down;
            *down += c.told.next * c.room;
            Some((c, here))
        })
    }

    /// What of them has to be on the screen, from the list's corner on, so many times as large: each as it stands, not where one
    /// that slides is just now.
    pub fn seen(&mut self, by: f64) -> Option<Bounds> {
        let of = |(c, down): (&One, f64)| {
            let (l, t, r, f) = c.told.seen;
            ((l * by, (down + t) * by, r * by, (down + f) * by), c.there)
        };
        let mut all = holds(self.placed().map(of))?;
        // (one that needed more room to its right keeps it until all of them are gone: they don't go back and forth)
        self.widest = self.widest.max(all.2);
        all.2 = self.widest;
        Some(all)
    }

    /// Where each of them is now, from the list's corner on, as large as the game's own: left, top, right, foot; and how
    /// strongly it shows, and its hints.
    #[cfg(test)]
    pub fn each(&self) -> Vec<(u32, Bounds, f64, f32)> {
        let of = |(c, down): (&One, f64)| {
            let ((x, y), strong) = c.now();
            let (l, t, r, f) = c.told.seen;
            (c.told.id, (x + l, down + y + t, x + r, down + y + f), strong, c.hint)
        };
        self.placed().map(of).collect()
    }

    /// The copies as they show now, their corner at `to` and so many times as large, as far as they are within `all` (left, top,
    /// right, foot of a part of the game's picture).
    pub fn drawn(&self, by: f64, to: (f64, f64), all: Rect) -> Option<Drawing> {
        let mut canvas = Canvas::new(&self.p, Goes { by, to });
        // (what goes is behind what stays)
        for there in [false, true] {
            for (c, down) in self.placed().filter(|(c, _)| c.is_there() == there) {
                let ((x, y), strong) = c.now();
                let (t, strong) = (&c.told, strong as f32);
                let moved = (self.p.left - t.from.0 + x, self.p.top + down - t.from.1 + y);
                match &t.face {
                    Face::Row(_, made) => canvas.put(Pixels::As(made.pixels()), t.at, t.size, Some((made, &c.sized.0)), moved, strong * t.most.min(1.0)),
                    Face::Flat(rgba) => canvas.put(Pixels::As(rgba), t.at, t.size, Some((rgba, &c.sized.1)), moved, strong),
                }
                if let Some(hints) = &t.hints {
                    let (pixels, kept) = if hints.ring.is_some() { (Pixels::Own(hints.with_ring(t.ring)), None) } else { (Pixels::As(&hints.rgba), Some((hints, &c.sized.2))) };
                    canvas.put(pixels, hints.at, hints.size, kept, moved, strong * c.hint);
                }
            }
        }
        canvas.within((all.0, all.1, all.0 + all.2, all.1 + all.3))
    }

    /// How large the part of the picture is that they may be in as they come, stand and go (pixels), and how far right of and
    /// under its corner theirs is.
    pub fn room(&self, m: &Motion, p: &Place, by: f64) -> ((f64, f64), (f64, f64)) {
        // (from their corner on, with the soft shadows and what sticks out: left, top, right, foot; and how wide one is)
        let ((x0, y0, x1, y1), wide) = match self.what {
            What::Rows => ((-24.0, -40.0, 1324.0, 6.0 * 136.0 + 16.0), 1300.0),
            What::Catch => ((-116.0, -46.0, 1000.0, 1180.0 + 256.0 + 100.0), 1000.0),
            What::Others => ((-156.0, -240.0, 1216.0, 1500.0), 1240.0),
        };
        let far = wide + MARGIN;
        let mut more = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for way in [m.comes, m.goes] {
            match way.map(|w| if w == Way::Edge { self.nearest } else { w }) {
                Some(Way::Left) => more.0 = far,
                Some(Way::Top) => more.1 = far,
                Some(Way::Right) => more.2 = far,
                Some(Way::Bottom) => more.3 = far,
                None if self.what == What::Rows => more.0 = more.0.max(rows::COMES),
                _ => {}
            }
        }
        let k = p.k * by;
        (((more.0 - x0) * k + 2.0, (more.1 - y0) * k + 2.0), ((more.0 + x1 - x0 + more.2) * k + 4.0, (more.1 + y1 - y0 + more.3) * k + 4.0))
    }
}

/// How far from its own place a block stands now, on its way to where it does not lie on another (pixels), `dt` seconds on.
pub fn aside(now: Option<f64>, to: f64, dt: f64) -> f64 {
    now.map_or(to, |now| rows::eased(now, to, 1.0 - (-dt / 0.09).exp(), 0.3))
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Place = Place { k: 1.0, left: 100.0, top: 200.0 };

    /// Something the game says, a plain box 300 x 100, so many places down; more under it after 120.
    fn told(id: u32, place: usize) -> Told {
        let from = (P.left, P.top + 120.0 * place as f64);
        let rgba = Rc::new([(id * 67) as u8, 80, 90, 255].repeat(300 * 100));
        Told { id, turn: 0, live: true, fades: false, sure: true, missed: false, face: Face::Flat(rgba), at: (from.0 as i32, from.1 as i32), size: (300, 100), most: 1.0, hints: None, hint: 0.0, ring: 0.0, from, seen: (0.0, 0.0, 300.0, 100.0), wide: 300.0, next: 120.0 }
    }

    /// A stage in a time of its own: 16 ms a step.
    struct Play {
        s: Stage,
        m: Motion,
        at: (f64, f64),
        t0: Instant,
        ms: u64,
        shown: bool,
    }

    impl Play {
        fn new(what: What, m: Motion) -> Play {
            Play { s: Stage::new(what), m, at: (500.0, 400.0), t0: Instant::now(), ms: 0, shown: true }
        }

        /// So many milliseconds on, with this from the game: what is on the stage at each step.
        fn on(&mut self, ms: u64, there: &[Told]) -> Vec<Vec<(u32, Bounds, f64, f32)>> {
            let until = self.ms + ms;
            let mut out = vec![];
            while self.ms < until {
                self.ms += 16;
                let now = self.t0 + Duration::from_millis(self.ms);
                self.s.sees(there, self.shown, &self.m, now, &P, (self.at, 1.0, (1920, 1080)));
                self.s.step(0.016, now, &self.m);
                out.push(self.s.each());
            }
            out
        }
    }

    fn motion(comes: Way, goes: Way, moves: f64, stays: Option<f64>) -> Motion {
        Motion { comes: Some(comes), goes: Some(goes), moves: Some(moves), stays }
    }

    /// Every way in with every way out: it sets out as far as it is wide and a little more, on that side, comes to its place without
    /// going past it, stands there, and goes as far on the side that was chosen for that, always nearer to its end and always
    /// weaker; and it takes as long as was said.
    #[test]
    fn every_way_in_and_out() {
        for comes in Way::ALL {
            for goes in Way::ALL {
                for moves in [0.1, 0.5, 1.5] {
                    let mut p = Play::new(What::Catch, motion(comes, goes, moves, None));
                    let name = format!("{comes:?}, {goes:?}, {moves}");
                    let one = [told(1, 0)];
                    // (at 500, 400 of 1920 x 1080 the upper edge is nearest)
                    let side = |w: Way| match w {
                        Way::Edge | Way::Top => (0.0, -345.0),
                        Way::Left => (-345.0, 0.0),
                        Way::Right => (345.0, 0.0),
                        Way::Bottom => (0.0, 345.0),
                        Way::Fade | Way::Pop => (0.0, 0.0),
                    };
                    let steps = |w: Way| if w == Way::Pop { 1 } else { (moves / 0.016).ceil() as usize };
                    let came = p.on(moves as u64 * 1000 + 1200, &one);
                    let far = side(comes);
                    let mut before = (f64::MAX, -1.0);
                    for (n, now) in came.iter().enumerate() {
                        assert_eq!(now.len(), 1, "{name}");
                        let (_, (l, t, ..), strong, _) = now[0];
                        let off = l.hypot(t);
                        assert!(off <= before.0 && strong >= before.1, "{name}: back at step {n}");
                        assert!(l * far.0 >= 0.0 && t * far.1 >= 0.0 && l.abs() <= far.0.abs() && t.abs() <= far.1.abs(), "{name}: {l}, {t} at step {n}");
                        assert_eq!(strong == 1.0, n + 1 >= steps(comes), "{name}: {strong} at step {n}");
                        before = (off, strong);
                    }
                    assert_eq!(before, (0.0, 1.0), "{name}");
                    let went = p.on(moves as u64 * 1000 + 1200, &[]);
                    let far = side(goes);
                    let mut before = (-1.0, 2.0);
                    for (n, now) in went.iter().enumerate() {
                        // (the first step says that it is to go)
                        let gone = n >= if goes == Way::Pop { 0 } else { steps(goes) };
                        assert_eq!(now.is_empty(), gone, "{name}: step {n} of going");
                        if let Some((_, (l, t, ..), strong, _)) = now.first() {
                            let off = l.hypot(*t);
                            assert!(off >= before.0 && *strong <= before.1 && l * far.0 >= 0.0 && t * far.1 >= 0.0 && l.abs() <= far.0.abs() && t.abs() <= far.1.abs(), "{name}: {l}, {t}, {strong} at step {n} of going");
                            before = (off, *strong);
                        }
                    }
                    assert!(p.s.is_empty());
                }
            }
        }
    }

    /// Wherever it stands, however large it is shown: a slide begins and ends just outside the game's picture, or nearer where
    /// that is farther than it is wide, with a little more; as strong at every moment as it has come of its way. And the nearest
    /// edge is the one that its own frame is nearest to; as near to a side as to the top or the foot: the side.
    #[test]
    fn a_slide_ends_just_outside() {
        let (w, h) = (1920.0, 1080.0);
        for by in [0.5, 1.0, 2.0] {
            let (wide, high) = (300.0 * by, 100.0 * by);
            for (at, near) in [
                ((0.0, 0.0), Way::Left), ((9e9, 0.0), Way::Right), ((0.0, 9e9), Way::Left), ((9e9, 9e9), Way::Right),
                ((700.0, 40.0), Way::Top), ((700.0, h - high - 40.0), Way::Bottom), ((40.0, 40.0), Way::Left), ((w - wide - 30.0, h - high - 30.0), Way::Right),
                ((90.0, 400.0), Way::Left), ((w - wide - 90.0, 300.0), Way::Right), ((41.0, 40.0), Way::Top),
            ] {
                for way in Way::ALL {
                    let mut p = Play::new(What::Catch, motion(way, way, 0.5, None));
                    p.at = at;
                    let (mut s, t0) = (Stage::new(What::Catch), Instant::now());
                    let stands = held_on(at, (0.0, 0.0, wide, high), (1920, 1080));
                    let one = [told(1, 0)];
                    s.sees(&one, true, &p.m, t0, &P, (at, by, (1920, 1080)));
                    s.stands_at(stands, &p.m);
                    assert_eq!(s.nearest, near, "{at:?}, {by} times as large");
                    let side = if way == Way::Edge { near } else { way };
                    let most = (300.0 + MARGIN) * by;
                    let outside = match side {
                        Way::Left => (-(stands.0 + wide).min(most), 0.0),
                        Way::Right => ((w - stands.0).min(most), 0.0),
                        Way::Top => (0.0, -(stands.1 + high).min(most)),
                        Way::Bottom => (0.0, (h - stands.1).min(most)),
                        _ => (0.0, 0.0),
                    };
                    let is = |s: &Stage| { let (_, (x, y, ..), strong, _) = s.each()[0]; (x * by, y * by, strong) };
                    let (x, y, strong) = is(&s);
                    assert!((x - outside.0).abs() < 0.01 && (y - outside.1).abs() < 0.01 && strong == 0.0, "{at:?}, {way:?}, {by}: {x}, {y}, not {outside:?}");
                    let mut now = t0;
                    for there in [&one[..], &[]] {
                        for _ in 0..40 {
                            now += Duration::from_millis(16);
                            s.sees(there, true, &p.m, now, &P, (at, by, (1920, 1080)));
                            s.step(0.016, now, &p.m);
                            s.stands_at(stands, &p.m);
                            if s.is_empty() {
                                break;
                            }
                            let (x, y, strong) = is(&s);
                            assert!((x - outside.0 * (1.0 - strong)).abs() < 0.01 && (y - outside.1 * (1.0 - strong)).abs() < 0.01, "{at:?}, {way:?}, {by}: {x}, {y} at {strong}");
                        }
                    }
                    assert!(s.is_empty());
                }
            }
        }
    }

    /// A row under others that has not come all the way yet, and has to go: never farther than just outside.
    #[test]
    fn it_never_goes_farther_than_outside() {
        for (comes, goes) in [(Way::Left, Way::Left), (Way::Right, Way::Right), (Way::Top, Way::Top), (Way::Left, Way::Right), (Way::Bottom, Way::Top)] {
            let mut p = Play::new(What::Catch, motion(comes, goes, 1.0, None));
            let mut all = p.on(200, &[told(1, 0)]);
            p.shown = false;
            all.extend(p.on(600, &[told(1, 0)]));
            assert!(p.s.is_empty() && all.iter().flatten().all(|c| c.1.0.abs().max(c.1.1.abs()) <= 345.0 + 1e-6), "{comes:?} {goes:?}");
        }
    }

    /// How long it stays: as long as the game's, longer, and shorter; one that left early does not come back while the game's
    /// own still stands, and comes again when that says something new.
    #[test]
    fn it_stays_as_long_as_was_said() {
        for goes in [Way::Left, Way::Fade, Way::Pop] {
            for (stays, game) in [(1.0, 3000), (4.0, 1500), (15.0, 600), (2.5, 2500)] {
                let mut p = Play::new(What::Rows, motion(Way::Right, goes, 0.3, Some(stays)));
                let mut all = p.on(game, &[told(7, 0)]);
                all.extend(p.on(16_500, &[]));
                let there = all.iter().filter(|s| s.first().is_some_and(|c| c.2 == 1.0)).count() as f64 * 0.016;
                assert!((there - stays).abs() < 0.04, "{goes:?}, {stays} s of {game} ms: stood {there} s");
                let first = all.iter().position(Vec::is_empty).unwrap();
                assert!(all[first..].iter().all(Vec::is_empty), "it came back");
            }
        }
        let mut p = Play::new(What::Rows, motion(Way::Fade, Way::Fade, 0.1, Some(1.0)));
        p.on(2000, &[told(7, 0)]);
        assert!(p.s.is_empty());
        let more = Told { turn: 1, ..told(7, 0) };
        p.on(500, std::slice::from_ref(&more));
        assert_eq!(p.s.len(), 1);
        p.on(1500, &[more]);
        assert!(p.s.is_empty());
    }

    /// What only one look took for something is never shown; what the looks see but don't agree on yet is, after a moment.
    #[test]
    fn one_look_is_not_enough() {
        let mut p = Play::new(What::Rows, motion(Way::Pop, Way::Pop, 0.1, Some(15.0)));
        let unsure = Told { sure: false, ..told(1, 0) };
        p.on(48, std::slice::from_ref(&unsure));
        p.on(400, &[Told { missed: true, ..unsure.clone() }]);
        assert!(p.s.is_empty());
        p.on(80, std::slice::from_ref(&unsure));
        assert!(p.s.is_empty());
        p.on(32, &[unsure]);
        assert_eq!(p.s.len(), 1);
    }

    /// Another count while it stands: its time begins again. The game's own gone meanwhile, the next one like it is a new one.
    #[test]
    fn another_count_begins_its_time_again() {
        let mut p = Play::new(What::Rows, motion(Way::Fade, Way::Fade, 0.1, Some(2.0)));
        p.on(1500, &[told(1, 0)]);
        p.on(1500, &[Told { turn: 1, ..told(1, 0) }]);
        assert_eq!(p.s.len(), 1, "3 s after it came, 1.5 after it said something new");
        p.on(1000, &[]);
        assert!(p.s.is_empty());
        // (seen to fade: the next is another one, though it says the same)
        p.on(500, &[told(2, 0)]);
        p.on(100, &[Told { live: false, fades: true, ..told(2, 0) }]);
        p.on(300, &[Told { id: 3, ..told(2, 0) }]);
        assert_eq!(p.s.len(), 2);
    }

    /// The game's own lost for a moment without being seen to fade, and found under another number: it is the same one.
    #[test]
    fn one_lost_for_a_moment_is_not_shown_twice() {
        for stays in [None, Some(5.0)] {
            let mut p = Play::new(What::Catch, motion(Way::Left, Way::Left, 0.5, stays));
            p.on(1000, &[told(1, 0)]);
            p.on(200, &[]);
            let back = p.on(1000, &[Told { id: 2, ..told(1, 0) }]);
            assert!(back.iter().all(|s| s.len() == 1) && back.last().unwrap()[0].2 == 1.0, "{stays:?}");
            // (another one is another one)
            p.on(200, &[]);
            p.on(1000, &[told(3, 0)]);
            assert_eq!(p.s.len(), if stays.is_some() { 2 } else { 1 });
        }
    }

    /// A row of the game's list, with words of its own.
    fn row(id: u32, words: usize, place: usize) -> Told {
        let mut r = rows::sample(&P, place, 3, (&[255; 200 * 20], 200, 20));
        r.sign.iter_mut().enumerate().for_each(|(i, s)| *s = ((i * (words + 3) * 7919) % 251) as u8);
        rows::told(r, id, &P)
    }

    /// What has had its time does not come back while the game's own still stands, though that was lost for a moment meanwhile,
    /// was read as something else for a look, or was lost just as the copy left; the next one like it comes.
    #[test]
    fn what_has_had_its_time_does_not_come_back() {
        let m = motion(Way::Fade, Way::Fade, 0.1, Some(1.0));
        for (away, with) in [(320, vec![]), (48, vec![Told { sure: false, ..row(8, 5, 0) }]), (1200, vec![])] {
            let mut p = Play::new(What::Rows, m);
            p.on(1500, &[row(1, 2, 0)]);
            assert!(p.s.is_empty() && p.s.has_shown());
            p.on(away, &with);
            let back = p.on(2700 - away, &[row(3, 2, 0)]);
            assert!(back.iter().all(Vec::is_empty) && p.s.has_shown(), "away for {away} ms: it came back");
            // (seen to go; the next one says the same)
            p.on(100, &[Told { live: false, fades: true, ..row(3, 2, 0) }]);
            assert!(!p.s.has_shown());
            p.on(200, &[row(4, 2, 0)]);
            assert_eq!(p.s.len(), 1, "away for {away} ms: the next one");
        }
        // (the copy goes while the game's own is lost, and that is found again after it, or on its way)
        for back in [1300, 1160] {
            let mut p = Play::new(What::Rows, m);
            p.on(1000, &[row(1, 2, 0)]);
            p.on(back - 1000, &[]);
            let back = p.on(1200, &[row(2, 2, 0)]);
            assert!(back.iter().skip(8).all(Vec::is_empty), "it came back");
            // (what says something else is another one)
            p.on(200, &[row(2, 2, 0), row(5, 9, 1)]);
            assert_eq!(p.s.len(), 1);
        }
        // (a card or a message: for a moment, as before)
        let mut p = Play::new(What::Catch, m);
        p.on(1500, &[told(1, 0)]);
        p.on(300, &[]);
        assert!(p.on(1000, &[Told { id: 2, ..told(1, 0) }]).iter().all(Vec::is_empty));
        p.on(700, &[]);
        p.on(200, &[Told { id: 3, ..told(1, 0) }]);
        assert_eq!(p.s.len(), 1);
    }

    /// A menu hides the game's row for a second while its copy stands: it is the same row after that. One that comes when the
    /// first one can't be there any more is another.
    #[test]
    fn a_row_out_of_sight_for_a_second_is_not_there_twice() {
        let mut p = Play::new(What::Rows, motion(Way::Left, Way::Left, 0.3, Some(15.0)));
        p.on(1000, &[row(1, 2, 0)]);
        p.on(1100, &[]);
        assert!(p.on(800, &[row(2, 2, 0)]).iter().all(|s| s.len() == 1), "it stands there twice");
        p.on(500, &[]);
        p.on(500, &[row(3, 2, 0)]);
        assert_eq!(p.s.len(), 2);
        // (nor is one under it that says the same it)
        let mut p = Play::new(What::Rows, motion(Way::Left, Way::Left, 0.3, Some(15.0)));
        p.on(1000, &[row(1, 2, 0)]);
        p.on(500, &[]);
        p.on(500, &[row(2, 2, 1)]);
        assert_eq!(p.s.len(), 2);
    }

    /// The last look or two found it as the game took it away, grey: it stands there as it was before. What it has said for a
    /// while it goes on saying.
    #[test]
    fn it_does_not_stay_grey() {
        let own = |s: &Stage| if let Face::Flat(rgba) = &s.all[0].told.face { rgba[0] } else { 0 };
        let grey = |by: u8| Told { face: Face::Flat(Rc::new([by, 80, 90, 160].repeat(300 * 100))), ..told(1, 0) };
        for (looks, stays) in [(vec![(120, 9)], 67), (vec![(48, 9), (120, 10)], 67), (vec![(120, 9), (120, 10), (120, 11)], 67), (vec![(700, 9)], 9), (vec![(700, 9), (100, 10)], 9)] {
            let mut p = Play::new(What::Others, motion(Way::Fade, Way::Fade, 0.1, Some(6.0)));
            p.on(1500, &[told(1, 0)]);
            for (ms, by) in &looks {
                p.on(*ms, &[grey(*by)]);
            }
            p.on(1000, &[]);
            assert_eq!(own(&p.s), stays, "{looks:?}");
        }
    }

    /// More than there is room for: the oldest goes, quickly, the others move up without a leap, and there are never more than
    /// five to be read; new ones come up under the last.
    #[test]
    fn the_oldest_makes_room() {
        for goes in Way::ALL {
            let mut p = Play::new(What::Rows, motion(Way::Edge, goes, 1.0, Some(15.0)));
            let (mut last, mut most) = (std::collections::HashMap::new(), 0);
            for n in 1..=12u32 {
                // (the game has one of them at a time, each for a second)
                for now in p.on(700, &[told(n, 0)]) {
                    most = most.max(now.iter().filter(|c| c.2 > 0.9).count());
                    for (n, (id, b, strong, _)) in now.iter().enumerate() {
                        if let Some(was) = last.insert(*id, *b) {
                            assert!((was.1 - b.1).abs() < 40.0 || *strong < 0.05 || goes == Way::Top || goes == Way::Bottom || goes == Way::Edge, "{goes:?}: {id} leaps from {} to {}", was.1, b.1);
                        }
                        assert!(n == 0 || now[n - 1].0 < *id, "they stand in the order they came");
                    }
                }
            }
            assert!(most <= 5, "{most} at once");
            let ids: Vec<u32> = p.s.each().iter().map(|c| c.0).collect();
            assert_eq!(ids, [8, 9, 10, 11, 12], "{goes:?}");
            // (each at its place again)
            let tops: Vec<f64> = p.on(1000, &[]).last().unwrap().iter().map(|c| c.1.1).collect();
            assert_eq!(tops, [0.0, 120.0, 240.0, 360.0, 480.0]);
        }
    }

    /// The map goes while the game's own still stands: that one goes, quickly, and comes back with the map; one whose own is gone
    /// stays to the end of its time.
    #[test]
    fn what_is_not_covered_any_more_is_not_shown_twice() {
        let mut p = Play::new(What::Rows, motion(Way::Left, Way::Right, 1.5, Some(6.0)));
        p.on(400, &[told(1, 0)]);
        p.on(1600, &[told(2, 0)]);
        assert_eq!(p.s.len(), 2);
        p.shown = false;
        p.on(300, &[told(2, 0)]);
        assert_eq!(p.s.each().iter().filter(|c| c.2 > 0.0).map(|c| c.0).collect::<Vec<_>>(), [1]);
        p.on(700, &[told(2, 0), told(3, 1)]);
        assert_eq!(p.s.len(), 1, "a new one that nothing covers");
        p.shown = true;
        p.on(100, &[told(2, 0), told(3, 1)]);
        assert_eq!(p.s.each().iter().map(|c| c.0).collect::<Vec<_>>(), [1, 2, 3]);
        p.on(10_000, &[]);
        assert!(p.s.is_empty());
    }

    /// One that turns back on its way does so from where it is, without a leap.
    #[test]
    fn it_turns_back_from_where_it_is() {
        for (comes, goes) in [(Way::Left, Way::Right), (Way::Top, Way::Bottom), (Way::Fade, Way::Left), (Way::Edge, Way::Edge)] {
            let mut p = Play::new(What::Catch, motion(comes, goes, 1.0, None));
            let mut all = p.on(1500, &[told(1, 0)]);
            for (ms, live) in [(500, false), (300, true), (900, false), (64, true), (200, false), (2000, true)] {
                all.extend(p.on(ms, &[Told { live, ..told(1, 0) }]));
            }
            for (a, b) in all.iter().zip(&all[1..]).filter(|(a, b)| !a.is_empty() && !b.is_empty()) {
                let (a, b) = (&a[0], &b[0]);
                assert!((a.1.0 - b.1.0).abs().max((a.1.1 - b.1.1).abs()) < 40.0 && (a.2 - b.2).abs() < 0.08, "{comes:?} {goes:?}: from {:?} {} to {:?} {}", a.1, a.2, b.1, b.2);
            }
            assert_eq!(all.last().unwrap()[0].2, 1.0);
        }
    }

    /// The hints go with the game's own; the rest stays its time.
    #[test]
    fn hints_go_with_the_games_own() {
        let row = Rc::new(Hints::blank((120, 330), (80, 30), 1.0));
        let with = |t: Told| Told { hints: Some(row.clone()), hint: 1.0, ..t };
        let mut p = Play::new(What::Catch, motion(Way::Fade, Way::Fade, 0.2, Some(3.0)));
        p.on(1000, &[with(told(1, 0))]);
        assert_eq!(p.s.each()[0].3, 1.0);
        p.on(130, &[with(Told { live: false, ..told(1, 0) })]);
        let now = p.s.each();
        assert_eq!((now[0].2, now[0].3), (1.0, 0.0), "the card stays, its hints are gone");
        let d = p.s.drawn(1.0, (P.left, P.top), (0, 0, 1920, 1080)).unwrap();
        assert_eq!((d.at, d.size), ((100, 200), (300, 100)));
    }

    /// Nothing is ever drawn outside the room that its window has for it, whatever the ways, for as many as there may be.
    #[test]
    fn all_of_it_is_within_its_room() {
        let k = 0.4;
        let p = Place { k, left: 100.0, top: 300.0 };
        let rows: Vec<Told> = (0..5).map(|n| rows::told(rows::sample(&p, n, 3, (&[255; 200 * 20], 200, 20)), 100 + n as u32, &p)).collect();
        for comes in Way::ALL {
            for goes in Way::ALL {
                let m = motion(comes, goes, 0.3, None);
                for by in [0.5, 1.0, 2.0] {
                    let (mut s, t0) = (Stage::new(What::Rows), Instant::now());
                    let at = (600.0, 400.0);
                    for n in 0..60 {
                        let now = t0 + Duration::from_millis(16 * n);
                        s.sees(if n < 30 { &rows } else { &[] }, true, &m, now, &p, (at, by, (1920, 1080)));
                        s.step(0.016, now, &m);
                        let ((x, y), (w, h)) = s.room(&m, &p, by);
                        let Some(d) = s.drawn(by, at, (-5000, -5000, 10_000, 10_000)) else { continue };
                        let (x0, y0) = (at.0 - x, at.1 - y);
                        let (x1, y1) = (x0 + w, y0 + h);
                        let (dx, dy) = (f64::from(d.at.0), f64::from(d.at.1));
                        assert!(dx >= x0 && dy >= y0 && dx + d.size.0 as f64 <= x1 && dy + d.size.1 as f64 <= y1, "{comes:?} {goes:?} at {by}: {:?} {:?} of {x0}, {y0} to {x1}, {y1}", d.at, d.size);
                    }
                }
            }
        }
    }
}
