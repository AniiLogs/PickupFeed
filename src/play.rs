//! Whole pickups played through in a time of their own: a game that shows its rows as Aniimo does (how they come, stand,
//! go and move up is from the game's own files; how fast they move up is a guess), an app that serves a reader as
//! aLogs does, and the feed's own loop between them. What the feed has on the screen is held against what the game has
//! on its own, every sixtieth of a second: every row is there soon after it stands, once, where it belongs, without a
//! break, and gone soon after the game takes it away; and nothing else is.

use super::*;
use crate::capture::MadeUp;
use crate::rows::tests::{flash, mat, meadow, put_with, world};
use std::cell::RefCell;
use std::collections::VecDeque;

#[path = "steady.rs"]
mod steady;

#[path = "motion.rs"]
pub mod motion;

/// The game's steps are worked out this often (ms).
const STEP: u64 = 4;

/// Something picked up: its words and quality, when the game's row for it comes (ms), and how long it stays.
#[derive(Clone, PartialEq)]
struct Pickup {
    words: Vec<(f64, f64)>,
    quality: usize,
    comes: u64,
    stays: u64,
}

/// A row of the game at one moment: which pickup's, how far under the list's usual top (units), how far left of its
/// place, how strongly it shows, how much of the flash lies over it, and how long ago it came. `push`: how much of `down`
/// is the doing of cards for using a thing at once (`Cards`).
#[derive(Clone, Copy, Debug)]
struct Row {
    of: usize,
    down: f64,
    push: f64,
    slid: f64,
    strong: f64,
    flash: f64,
    since: u64,
    going: bool,
}

/// The cards for using a thing at once that stand over the game's list: how far down its top is at a time (0; 320 under
/// one, 530 under two: rows.rs, `PUSHES`), how many rows there is room for under two of them, and whether the rows that
/// stay are at their new places at once when there is room for fewer than there are (the game's files tell neither).
#[derive(Clone, Copy)]
struct Cards<'a> {
    push: &'a dyn Fn(u64) -> f64,
    two: usize,
    jump: bool,
}

/// The game's list, step by step.
fn game(pickups: &[Pickup], cards: Cards, until: u64) -> Vec<Vec<Row>> {
    // (which pickup, how far down the list it is, and when it came)
    let mut list: Vec<(usize, f64, u64)> = vec![];
    let (mut waits, mut next, mut all): (VecDeque<usize>, u64, Vec<Vec<Row>>) = (VecDeque::new(), 0, vec![]);
    for t in (0..until).step_by(STEP as usize) {
        let push = (cards.push)(t);
        let room = if push == 0.0 { 4 } else if push < 400.0 { 2 } else { cards.two };
        list.retain(|(of, _, came)| t < came + pickups[*of].stays + 250);
        // (where there is room for fewer than there are, the oldest are gone at once)
        if list.len() > room {
            list.drain(..list.len() - room);
            if cards.jump {
                list.iter_mut().enumerate().for_each(|(n, row)| row.1 = 136.0 * n as f64);
            }
        }
        // (what finds no room waits for it, and then comes, one every twentieth of a second)
        waits.extend((0..pickups.len()).filter(|i| (t..t + STEP).contains(&pickups[*i].comes)));
        while let Some(of) = waits.front().copied().filter(|_| list.len() < room && t >= next) {
            waits.pop_front();
            list.push((of, 136.0 * list.len() as f64, t.max(pickups[of].comes)));
            if pickups[of].comes < t {
                next = t + 50;
            }
        }
        // (a row that has more room above it moves up, a place in an eighth of a second)
        for (n, row) in list.iter_mut().enumerate() {
            let to = 136.0 * n as f64;
            row.1 -= (row.1 - to).clamp(0.0, 136.0 * STEP as f64 / 125.0);
        }
        let shown = list.iter().map(|(of, down, came)| {
            let p = &pickups[*of];
            let since = t.saturating_sub(*came);
            let s = since as f64;
            let slid = if s < 333.0 { 100.0 - 95.0 * (1.0 - (1.0 - s / 333.0).powi(2)) } else { (5.0 * (1.0 - (s - 333.0) / 500.0)).max(0.0) };
            let flash = if p.quality < 5 {
                0.0
            } else if s < 83.0 {
                s / 83.0
            } else if s < 333.0 {
                1.0 - 0.2 * (s - 83.0) / 250.0
            } else {
                (0.8 * (1.0 - (s - 333.0) / 500.0)).max(0.0)
            };
            let gone = (since as f64 - p.stays as f64) / 250.0;
            let (strong, slid) = if gone > 0.0 { ((1.0 - gone).max(0.0), 100.0 * gone) } else { ((s / 250.0).min(1.0), slid) };
            Row { of: *of, down: 56.2 + down + push, push, slid, strong, flash, since, going: gone > 0.0 }
        });
        all.push(shown.collect());
    }
    all
}

/// One of the game's other messages: which and at which place from the top (as notices.rs counts them), when it comes and
/// for how long it stands (ms). It slides and fades in, and fades out.
#[derive(Clone, Copy)]
struct Said {
    which: (usize, usize),
    comes: u64,
    stays: u64,
}

const COMES_IN: u64 = 300;
const GOES_OUT: u64 = 200;

impl Said {
    /// How strongly it shows at this time, and how far from its place (units).
    fn now(&self, t: u64) -> Option<(f32, f64)> {
        let (stands, goes) = (self.comes + COMES_IN, self.comes + COMES_IN + self.stays);
        match t {
            t if t < self.comes || t >= goes + GOES_OUT => None,
            t if t < stands => {
                let done = (t - self.comes) as f64 / COMES_IN as f64;
                Some((done as f32, -160.0 * (1.0 - done).powi(2)))
            }
            t if t < goes => Some((1.0, 0.0)),
            t => Some((1.0 - (t - goes) as f32 / GOES_OUT as f32, 0.0)),
        }
    }
}

/// aLogs, made up: it takes a reader's part at the pace asked for, counted from the last one, a few milliseconds late.
struct App {
    t: u64,
    p: Place,
    pickups: Vec<Pickup>,
    game: Vec<Vec<Row>>,
    said: Vec<Said>,
    /// The world behind the rows (red, green, blue), how large, and how fast it passes (pixels a second).
    world: (Vec<f32>, usize, usize),
    pan: (f64, f64),
    /// Times in which the app takes no pictures.
    gaps: Vec<(u64, u64)>,
    asked: Option<(Rect, u64)>,
    every: u64,
    served: Option<u64>,
    handed: Option<u64>,
    last: Option<rows::Mat>,
    /// How many times it had to take a picture.
    taken: u64,
    /// The row of hints under a message, and from when to when it can be seen.
    under: Option<(std::rc::Rc<crate::hints::Hints>, Vec<(u64, u64)>)>,
}

thread_local! {
    /// How long the made-up pictures took to make (steady.rs takes it off).
    static PICTURED: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

impl App {
    fn picture(&self, at: u64, part: Rect) -> rows::Mat {
        let began = Instant::now();
        let m = self.picture_of(at, part);
        PICTURED.set(PICTURED.get() + began.elapsed());
        m
    }

    fn picture_of(&self, at: u64, part: Rect) -> rows::Mat {
        let (w, h) = (part.2 as usize, part.3 as usize);
        let (canvas, cw, ch) = &self.world;
        let (ox, oy) = ((self.pan.0 * at as f64 / 1000.0) as usize, (self.pan.1 * at as f64 / 1000.0) as usize);
        let mut pic = vec![0f32; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let from = ((part.1 as usize + y + oy) % ch * cw + (part.0 as usize + x + ox) % cw) * 3;
                pic[(y * w + x) * 3..][..3].copy_from_slice(&canvas[from..from + 3]);
            }
        }
        let p = Place { left: self.p.left - f64::from(part.0), top: self.p.top - f64::from(part.1), ..self.p };
        for row in &self.game[(at / STEP) as usize] {
            let of = &self.pickups[row.of];
            let mid = p.top + row.down * p.k;
            put_with(&mut pic, (w, h), &p, mid, rows::colour_of(of.quality), &of.words, row.strong as f32, row.slid, &[(0.0, 17.0)]);
            if row.flash > 0.0 {
                flash(&mut pic, (w, h), &p, mid, row.slid, (row.flash * row.strong) as f32);
            }
        }
        for (i, s) in self.said.iter().enumerate() {
            if let Some((strong, slid)) = s.now(at) {
                notices::tests::put(&mut pic, (w, h), &p, s.which.0, s.which.1, strong, (slid, 0.0), i as u32);
            }
        }
        if let Some((row, when)) = &self.under
            && when.iter().any(|(a, b)| at >= *a && at < *b)
        {
            for (i, c) in row.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (row.at.0 - part.0 + (i % row.size.0) as i32, row.at.1 - part.1 + (i / row.size.0) as i32);
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                    let to = &mut pic[(y as usize * w + x as usize) * 3..][..3];
                    (0..3).for_each(|n| to[n] = to[n] * (1.0 - f32::from(c[3]) / 255.0) + f32::from(c[n]));
                }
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
            let mut due = match self.served {
                None => since + 9 + since % 13,
                Some(s) => s + self.every + s % 11,
            };
            if let Some(gap) = self.gaps.iter().find(|g| due >= g.0 && due < g.1) {
                due = gap.1;
            }
            if due > self.t {
                break;
            }
            (self.served, self.taken) = (Some(due), self.taken + 1);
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

/// What a play gave: for each pickup how long after it came its row was on the screen, and how long after the game
/// began to take it away it was gone (ms), and the least it showed in between; what was wrong; and what it cost.
struct Played {
    came: Vec<Option<u64>>,
    went: Vec<Option<u64>>,
    least: Vec<f32>,
    wrong: Vec<String>,
    looks: u64,
    taken: u64,
    lifted: u64,
    drawings: u64,
}

fn play(size: (i32, i32), pickups: &[Pickup], world: (Vec<f32>, usize, usize), pan: (f64, f64), cards: Cards, gaps: &[(u64, u64)], until: u64) -> Played {
    let list = game(pickups, cards, until + 100);
    // (when each pickup's row comes and begins to go in the game: later than it was picked up where it had to wait, and
    // sooner where a card took its place)
    let step = |i: usize, on: &dyn Fn(&Row) -> bool| list.iter().map(|rows| rows.iter().any(|r| r.of == i && on(r))).collect::<Vec<bool>>();
    let stands: Vec<Option<(u64, u64)>> = (0..pickups.len())
        .map(|i| step(i, &|r| !r.going))
        .map(|on| Some((on.iter().position(|on| *on)? as u64 * STEP, on.iter().rposition(|on| *on)? as u64 * STEP + STEP)))
        .collect();
    let p = Place::of(size.0, size.1);
    let app = std::rc::Rc::new(RefCell::new(App {
        t: 0, p, pickups: pickups.to_vec(), game: list, said: vec![], world, pan, gaps: gaps.to_vec(), asked: None, every: 200, served: None, handed: None, last: None, taken: 0, under: None,
    }));
    let mut feed = Feed::with(None, Window::none());
    feed.reader.made_up = Some(app.clone());
    feed.resized(size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
    let on = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let (mut due, mut step) = (0, 0);
    let mut out = Played { came: vec![None; pickups.len()], went: vec![None; pickups.len()], least: vec![1.0; pickups.len()], wrong: vec![], looks: 0, taken: 0, lifted: 0, drawings: 0 };
    // (from when on each pickup's row could be read: at full strength, no light over it, not on its way up and with nothing
    // over it for three tenths of a second. Before that nobody can read it in the game either.)
    let ready: Vec<u64> = (0..pickups.len())
        .map(|i| {
            let (mut clear, mut before) = (0, None);
            for (n, list) in app.borrow().game.iter().enumerate() {
                let Some(r) = list.iter().find(|r| r.of == i) else { continue };
                let still = before.is_some_and(|down: f64| (down - r.down).abs() < 0.5) && r.strong == 1.0 && r.flash < 0.05 && r.slid < 6.0;
                clear = if still && !list.iter().any(|o| o.of != i && (o.down - r.down).abs() < 130.0) { clear + STEP } else { 0 };
                before = Some(r.down);
                if clear >= 300 {
                    return n as u64 * STEP;
                }
            }
            u64::MAX
        })
        .collect();
    // (and since when each row of the game is where the reader looks: one that a card has pushed under that part is not
    // seen until it has come up again, and may be gone from the screen meanwhile)
    let mut under = vec![0; pickups.len()];
    // (which pickups look the same, quality and words: told apart only by how many there are. Words are as many strokes
    // as are drawn of them, a last one that is cut short with them: `put_with`.)
    let strokes = |of: usize| pickups[of].words.iter().map(|(from, to)| (*from, ((to - from - 2.5) / 13.0).ceil())).collect::<Vec<(f64, f64)>>();
    let same = |a: usize, b: usize| pickups[a].quality == pickups[b].quality && strokes(a) == strokes(b);
    for t in (0..until).step_by(2) {
        app.borrow_mut().t = t;
        let now = t0 + Duration::from_millis(t);
        if t >= due {
            due = t + (feed.look(on, (0, 0, size.0, size.1), &BOTH, now).as_millis() as u64).max(2);
            // (`PLAY_LOG`: from and to which time every look is told of, "900-1100")
            if let Some((a, b)) = std::env::var("PLAY_LOG").ok().and_then(|v| v.split_once('-').map(|(a, b)| (a.parse::<u64>().unwrap_or(0), b.parse::<u64>().unwrap_or(0))))
                && (a..b).contains(&t)
            {
                let there: Vec<String> = app.borrow().game[(t / STEP) as usize].iter().map(|r| format!("{} at {:.0} slid {:.1} {:.2}", r.of, r.down, r.slid, r.strong)).collect();
                let last: Vec<String> = feed.last.iter().map(|r| format!("q{} at {:.1} left {:.1} {:.2}{}", r.quality, (r.mid - p.top) / p.k, (p.left - r.left) / p.k, r.strong, if r.settled { " settled" } else { "" })).collect();
                let on: Vec<String> = feed.on_screen.views().iter().map(|v| format!("q{} at {:.0} {:.2}", v.row.quality, (v.row.mid + f64::from(v.moved.1) - p.top) / p.k, v.strong)).collect();
                // (the bars of the picture it looked at, and what is lifted beside each; `PLAY_SHOT`: a folder for the pictures)
                let app = app.borrow();
                let bars: Vec<String> = app.last.iter().zip(&app.asked).flat_map(|(m, (part, _))| {
                    if let Ok(to) = std::env::var("PLAY_SHOT") {
                        let rgba: Vec<u8> = m.data.chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], 255]).collect();
                        rows::write_png(&std::path::Path::new(&to).join(format!("{t}.png")), m.w, m.h, &rgba);
                        // (and what the feed shows, on black)
                        if let Some(d) = feed.on_screen.draw(&p) {
                            let rgba: Vec<u8> = d.rgba.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2], 255]).collect();
                            rows::write_png(&std::path::Path::new(&to).join(format!("{t}-feed.png")), d.size.0, d.size.1, &rgba);
                        }
                    }
                    rows::bars(m, (part.0, part.1), &p).into_iter().map(move |b| {
                        let row = rows::lift(m, (part.0, part.1), &p, &b, None);
                        format!("at {:.1} left {:.1} clear {:.0} colour {:.0?}: {}", (b.y - p.top) / p.k, (p.left - b.x) / p.k + 24.0, b.clear, b.colour, row.map_or_else(|| format!("no row ({})", rows::tests::why(m, (part.0, part.1), &p, &b)), |r| format!("q{} {:.2}", r.quality, r.strong)))
                    }).collect::<Vec<_>>()
                }).collect();
                println!("  {t}: {:?} asked {:?}; next in {} ms; the game: {} | rows found: {} | on the screen: {} | {} | bars: {}", feed.part, app.asked, due - t, there.join(", "), last.join(", "), on.join(", "), feed.rows.told(), bars.join("; "));
            }
        }
        if t < step {
            continue;
        }
        step = t + 16;
        out.drawings += u64::from(feed.ease(now));
        // what is on the screen now, each as one of the pickups (the most alike), and what the game shows
        // (the most alike by its strokes: another count of the same name is one stroke more or less)
        let shown: Vec<(Option<usize>, f64, f32)> = feed
            .on_screen
            .views()
            .iter()
            .map(|v| {
                // (a gold or rainbow row may be read under the last of the light over it, its bar still white: so it is in
                // the game)
                let lately = &app.borrow().game[(t.saturating_sub(300) / STEP) as usize..=(t / STEP) as usize];
                let lit = |i: usize| v.row.quality == 0 && lately.iter().flatten().any(|r| r.of == i && r.flash > 0.0);
                let like = (0..pickups.len()).filter(|i| pickups[*i].quality == v.row.quality || lit(*i)).map(|i| (i, rows::tests::unlike(v.row, &pickups[i].words, p.k)));
                let of = like.min_by(|a, b| a.1.total_cmp(&b.1)).filter(|m| m.1 < 0.8);
                if let (Some(m), Ok(_)) = (of, std::env::var("PLAY_LIKE")) {
                    println!("  like {:.2} settled {} strong {:.2}", m.1, v.row.settled, v.row.strong);
                }
                (of.map(|m| m.0), (v.row.mid + f64::from(v.moved.1) - p.top) / p.k, v.strong)
            })
            .collect();
        let game = &app.borrow().game;
        let there = &game[(t / STEP) as usize];
        for (of, down, strong) in &shown {
            if of.is_none() && *strong > 0.3 {
                out.wrong.push(format!("{t}: something on the screen that is no pickup, {down:.0} units down"));
            }
        }
        for r in there.iter().filter(|r| r.down > 650.0) {
            under[r.of] = t;
        }
        for i in (0..pickups.len()).filter(|i| !(0..*i).any(|j| same(j, *i))) {
            // (all pickups with these words: how many must be there, how many may be)
            let soon = if pickups[i].quality >= 5 { 1150 } else { 620 };
            let blind = gaps.iter().any(|g| t >= g.0 && t < g.1 + 400);
            let must = there.iter().filter(|r| same(r.of, i) && !r.going && r.since > soon && t >= ready[r.of] && (under[r.of] == 0 || t > under[r.of] + 700)).count();
            let past = &game[(t.saturating_sub(420) / STEP) as usize..=(t / STEP) as usize];
            // (and where they will be in a moment: a row that goes up a few pictures before the game's does is not seen to)
            let around = &game[(t.saturating_sub(420) / STEP) as usize..=((t + 60) / STEP) as usize];
            // (every one of them that was there within the last moment: one may still be fading while the next has come)
            let may = past.iter().flatten().filter(|r| same(r.of, i)).map(|r| r.of).collect::<std::collections::HashSet<_>>().len();
            let on: Vec<&(Option<usize>, f64, f32)> = shown.iter().filter(|s| s.0.is_some_and(|of| same(of, i))).collect();
            let clearly = on.iter().filter(|s| s.2 > 0.5).count();
            if clearly < must && !blind {
                out.wrong.push(format!("{t}: {clearly} of {must} rows of pickup {i} on the screen"));
            }
            if on.iter().filter(|s| s.2 > 0.3).count() > may && !blind {
                out.wrong.push(format!("{t}: {} rows of pickup {i} on the screen, the game has {may}", on.len()));
            }
            // (where it belongs: at a place the game had one of these rows at within the last moment, wherever a prompt has
            // pushed them all: the feed begins at its own top)
            // (or on its way between two: where a card takes the oldest rows' places, the others may be at theirs at once. One
            // that the game takes away on its way up, in one frame, goes on to its place here: that it is gone and not only
            // missed is told by the next looks)
            for s in on.iter().filter(|s| s.2 > 0.5) {
                let near = (0..pickups.len()).filter(|j| same(*j, i)).any(|j| {
                    let at = around.iter().flatten().filter(|r| r.of == j).map(|r| r.down - r.push);
                    let (least, most) = at.fold((f64::MAX, f64::MIN), |m, down| (m.0.min(down), m.1.max(down)));
                    let way = if there.iter().any(|r| r.of == j) { 0.0 } else { (least - 56.2).rem_euclid(136.0) };
                    (least - way - 24.0..most + 24.0).contains(&s.1)
                });
                if !near && !blind {
                    out.wrong.push(format!("{t}: pickup {i} is shown {:.0} units down, where the game has none of it", s.1));
                }
            }
        }
        for (i, (comes, goes)) in stands.iter().enumerate().filter_map(|(i, s)| Some((i, (*s)?))) {
            let on = shown.iter().any(|s| s.0.is_some_and(|of| same(of, i)) && s.2 > 0.5);
            if on && t >= comes && out.came[i].is_none() {
                out.came[i] = Some(t - comes);
            }
            if !on && t > goes && out.came[i].is_some() && out.went[i].is_none() {
                out.went[i] = Some(t - goes);
            }
            // (once it is all there it stays so till the game takes it away; or till a card has pushed it out of the part that
            // is looked at)
            if out.came[i].is_some_and(|c| t > comes + c + 300) && t < goes && (under[i] == 0 || t > under[i] + 700) {
                let strongest = shown.iter().filter(|s| s.0.is_some_and(|of| same(of, i))).map(|s| s.2).fold(0.0, f32::max);
                out.least[i] = out.least[i].min(strongest);
            }
        }
    }
    (out.looks, out.taken, out.lifted) = (feed.looks, app.borrow().taken, feed.work().0);
    let had = (until.saturating_sub(420)..until).step_by(STEP as usize).map(|t| app.borrow().game[(t / STEP) as usize].len()).max().unwrap_or(0);
    if feed.on_screen.len() > had {
        out.wrong.push(format!("{} rows are left on the screen at the end", feed.on_screen.len()));
    }
    out
}

/// The game's other messages, and pickups before or after them, over each ground: every message is on the screen from half
/// a second after it stands until it begins to go, and gone a third of a second after it is; none is taken for a row or a
/// catch; the rows after it come as they do else; and the feed looks at its narrow part again soon after. `push`: how far
/// something to use pushes the game's rows down at a time; it and they are shown together then.
fn tells(size: (i32, i32), said: &[Said], pickups: &[Pickup], push: &dyn Fn(u64) -> f64, until: u64, name: &str) {
    let mut wrong: Vec<String> = vec![];
    for (ground, world, pan) in grounds(Place::of(size.0, size.1).k) {
        let list = game(pickups, Cards { push, ..NO_CARDS }, until + 100);
        let app = std::rc::Rc::new(RefCell::new(App {
            t: 0, p: Place::of(size.0, size.1), pickups: pickups.to_vec(), game: list, said: said.to_vec(), world, pan, gaps: vec![], asked: None, every: 200, served: None, handed: None, last: None, taken: 0, under: None,
        }));
        let mut feed = Feed::with(None, Window::none());
        feed.reader.made_up = Some(app.clone());
        feed.resized(size);
        let t0 = Instant::now();
        (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
        let on = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
        let (mut due, mut step, mut faults, mut came) = (0, 0, vec![], vec![None; said.len()]);
        let mut gone = 0;
        for t in (0..until).step_by(2) {
            app.borrow_mut().t = t;
            let now = t0 + Duration::from_millis(t);
            if t >= due {
                due = t + (feed.look(on, (0, 0, size.0, size.1), &BOTH, now).as_millis() as u64).max(2);
            }
            if t < step {
                continue;
            }
            step = t + 16;
            feed.ease(now);
            let there = |from: u64, to: u64| said.iter().filter(|s| t >= s.comes + COMES_IN + from && t < s.comes + COMES_IN + s.stays + to).count();
            // (it may come as soon as it is nearly there, and one that goes may still be fading)
            let must = there(500, 0);
            let may = said.iter().filter(|s| t >= s.comes && t < s.comes + COMES_IN + s.stays + GOES_OUT + 330).count();
            let n = feed.others_on_screen();
            if n < must || n > may {
                faults.push(format!("{t}: {n} messages on the screen, the game has {must} to {may}"));
            }
            for (i, s) in said.iter().enumerate() {
                if came[i].is_none() && t >= s.comes && n >= there(0, 0).max(1) {
                    came[i] = Some(t as i64 - (s.comes + COMES_IN) as i64);
                }
            }
            let (rows, catches) = feed.on_screen();
            let game = &app.borrow().game;
            let had = |ms: u64| game[(t.saturating_sub(ms) / STEP) as usize..=(t / STEP) as usize].iter().flatten().map(|r| r.of).collect::<std::collections::HashSet<_>>().len();
            let stand = game[(t / STEP) as usize].iter().filter(|r| !r.going && r.since > 620).count();
            if rows > had(420) || rows < stand || catches > 0 {
                faults.push(format!("{t}: {rows} rows and {catches} catches on the screen, the game has {stand} to {} rows", had(420)));
            }
            // (each on its own window, both seen)
            if must > 0 && stand > 0 && feed.shows() != [Some(What::Rows), Some(What::Others)] {
                faults.push(format!("{t}: shown are only {:?}", feed.shows()));
            }
            if n + rows + catches > 0 || may > 0 || had(420) > 0 {
                gone = t;
            } else if t > gone + 1500 && feed.part != super::Part::Narrow {
                faults.push(format!("{t}: still looks at more than the narrow part"));
            }
        }
        if feed.shown_others != said.len() as u64 {
            faults.push(format!("{} counted, there were {}", feed.shown_others, said.len()));
        }
        println!("{name}, {} high, {ground}: came {came:?} ms after they stood; {} looks; wrong: {}", size.1, feed.looks, faults.len());
        if !faults.is_empty() {
            wrong.push(format!("{name}, {} high, {ground}: {} times, first:\n    {}", size.1, faults.len(), faults.iter().take(6).cloned().collect::<Vec<_>>().join("\n    ")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every kind of message at every place it can have, one after the other.
#[test]
fn each_of_the_other_messages() {
    let said: Vec<Said> = notices::tests::all().into_iter().enumerate().map(|(i, which)| Said { which, comes: 500 + 3000 * i as u64, stays: 1700 }).collect();
    let until = 500 + 3000 * said.len() as u64 + 800;
    tells((1920, 1080), &said, &[], NONE, until, "each of the other messages");
}

#[test]
fn other_messages_at_720p_and_4k() {
    for size in [(1280, 720), (3840, 2160)] {
        let said: Vec<Said> = notices::tests::all().into_iter().enumerate().map(|(i, which)| Said { which, comes: 400 + 2300 * i as u64, stays: 1100 }).collect();
        let until = 400 + 2300 * said.len() as u64 + 700;
        tells(size, &said, &[], NONE, until, "the other messages");
    }
}

/// Two friends come online, one a moment after the other: both are shown, one under the other.
#[test]
fn two_friends_at_once() {
    let two = [Said { which: (0, 0), comes: 500, stays: 4000 }, Said { which: (0, 1), comes: 900, stays: 3600 }];
    tells((1920, 1080), &two, &[], NONE, 7000, "two friends at once");
}

/// A pickup's row goes, a message comes, and right after it the next rows.
#[test]
fn a_message_between_pickups() {
    let said = [Said { which: (0, 0), comes: 3400, stays: 2500 }];
    let pickups = [pickup(0, 3, 400, 2300), pickup(1, 4, 6400, 2500), pickup(2, 2, 6500, 2500)];
    tells((1920, 1080), &said, &pickups, NONE, 11200, "a message between pickups");
}

/// Something to use stands for as long as the player lets it, and what is picked up meanwhile comes under it: both are
/// shown, the rows as soon as ever, and the card all the time.
#[test]
fn pickups_under_something_to_use() {
    let said = [Said { which: (4, 0), comes: 400, stays: 9000 }];
    let pickups = [pickup(0, 3, 2500, 2000), pickup(1, 4, 2900, 2000), pickup(2, 2, 6200, 2000)];
    for size in [(1920, 1080), (1280, 720)] {
        tells(size, &said, &pickups, &|_| 320.0, 10600, "pickups under something to use");
    }
}

/// It comes while rows stand, which it pushes down, and goes again before they do.
#[test]
fn something_to_use_that_comes_over_rows() {
    let said = [Said { which: (4, 0), comes: 1500, stays: 1600 }];
    let pickups = [pickup(0, 3, 400, 4500), pickup(1, 4, 450, 4500)];
    for (n, size) in [(1920, 1080), (1280, 720), (3840, 2160)].into_iter().enumerate() {
        let push = |t: u64| if (1500..3600).contains(&t) { 320.0 } else { 0.0 };
        tells(size, &said, &pickups[..if n == 2 { 1 } else { 2 }], &push, 7200, "something to use that comes over rows");
    }
}

/// Two things to use, one under the other, and the one row there is room for under both.
#[test]
fn pickups_under_two_things_to_use() {
    let said = [Said { which: (4, 0), comes: 400, stays: 7000 }, Said { which: (4, 1), comes: 1400, stays: 3700 }];
    let push = |t: u64| match t { 0..400 => 0.0, 400..1400 | 5600..7900 => 320.0, 1400..5600 => 530.0, _ => 0.0 };
    let list = Cards { push: &push, two: 1, jump: false };
    let pickups = [pickup(0, 3, 2600, 2000)];
    assert!(game(&pickups, list, 3000).last().unwrap().len() == 1);
    tells((1920, 1080), &said, &pickups, &push, 9000, "pickups under two things to use");
}

fn pickup(n: usize, quality: usize, comes: u64, stays: u64) -> Pickup {
    // (words that differ from one pickup to the next)
    const WORDS: [&[(f64, f64)]; 6] = [
        &[(170.0, 400.0), (440.0, 500.0)],
        &[(183.0, 250.0), (300.0, 330.0)],
        &[(170.0, 235.0), (268.0, 420.0), (460.0, 486.0)],
        &[(176.0, 330.0), (370.0, 409.0)],
        &[(170.0, 560.0), (600.0, 652.0)],
        &[(190.0, 216.0), (250.0, 380.0), (420.0, 472.0)],
    ];
    Pickup { words: WORDS[n % 6].to_vec(), quality, comes, stays }
}

fn grounds(k: f64) -> Vec<(&'static str, (Vec<f32>, usize, usize), (f64, f64))> {
    let (w, h) = ((2250.0 * k) as usize, (1750.0 * k) as usize);
    vec![
        ("a calm world, standing still", (world(w, h, 80.0), w, h), (0.0, 0.0)),
        ("a calm world, passing", (world(w, h, 110.0), w, h), (650.0 * k, 100.0 * k)),
        ("a meadow, standing still", (meadow(w, h, k, 5), w, h), (0.0, 0.0)),
        ("a meadow, passing", (meadow(w, h, k, 9), w, h), (750.0 * k, 175.0 * k)),
    ]
}

/// Each play over each ground; everything that was wrong, said at once.
fn plays(pickups: &[Pickup], push: &dyn Fn(u64) -> f64, gaps: &[(u64, u64)], until: u64, name: &str) -> Vec<Played> {
    plays_at((1920, 1080), pickups, push, gaps, until, name)
}

fn plays_at(size: (i32, i32), pickups: &[Pickup], push: &dyn Fn(u64) -> f64, gaps: &[(u64, u64)], until: u64, name: &str) -> Vec<Played> {
    let (mut all, mut wrong) = (vec![], vec![]);
    for (n, (ground, world, pan)) in grounds(Place::of(size.0, size.1).k).into_iter().enumerate() {
        let g = play(size, pickups, world, pan, Cards { push, two: n % 2, jump: n < 2 }, gaps, until);
        let ms = |v: &[Option<u64>]| v.iter().map(|m| m.map_or("never".into(), |m| m.to_string())).collect::<Vec<String>>().join(" ");
        println!(
            "{name}, {ground}: came after {} ms, went after {} ms; {} looks, {} pictures taken, {} rows lifted, {} drawings; wrong: {}",
            ms(&g.came), ms(&g.went), g.looks, g.taken, g.lifted, g.drawings, g.wrong.len()
        );
        if !g.wrong.is_empty() {
            wrong.push(format!("{name}, {ground}: {} times, first:\n    {}", g.wrong.len(), g.wrong.iter().take(6).cloned().collect::<Vec<_>>().join("\n    ")));
        }
        all.push(g);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    all
}

const BOTH: Wanted = Wanted { rows: true, catch: true, others: true, always: true, rows_at: None, catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET };
const NONE: &dyn Fn(u64) -> f64 = &|_| 0.0;
const NO_CARDS: Cards = Cards { push: NONE, two: 1, jump: false };

/// A play at two sizes, each at three moments of the looks' beat (they come every 50 ms while rows come): what goes wrong
/// only where a look falls on one moment of a row's way is seen as well. (And no row grows any weaker while the game's
/// stands.)
fn at_any_beat(pickups: &[Pickup], push: &dyn Fn(u64) -> f64, until: u64, name: &str) {
    let mut wrong = vec![];
    for size in [(1920, 1080), (1280, 720)] {
        for late in [0, 17, 33] {
            let later: Vec<Pickup> = pickups.iter().map(|p| Pickup { comes: p.comes + late, ..p.clone() }).collect();
            let (_, world, pan) = grounds(Place::of(size.0, size.1).k).swap_remove(1);
            let mut g = play(size, &later, world, pan, Cards { push, two: usize::from(late != 17), jump: (size.0 == 1920) != (late == 33) }, &[], until + late);
            println!("{name}, {} high, {late} ms late: {} looks, the weakest of each {:.2?}; wrong: {}", size.1, g.looks, g.least, g.wrong.len());
            g.wrong.extend(g.least.iter().enumerate().filter(|(_, l)| **l < 0.9).map(|(i, l)| format!("pickup {i} shows only {l:.2} for a moment while the game has it")));
            if !g.wrong.is_empty() {
                wrong.push(format!("{name}, {} high, {late} ms late: {} times, first:\n    {}", size.1, g.wrong.len(), g.wrong.iter().take(6).cloned().collect::<Vec<_>>().join("\n    ")));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn one_pickup() {
    plays(&[pickup(0, 3, 500, 3000)], NONE, &[], 4600, "one pickup");
}

#[test]
fn four_pickups_at_once() {
    let four: Vec<Pickup> = (0..4).map(|n| pickup(n, [4, 1, 3, 2][n], 500 + 50 * n as u64, 3000)).collect();
    plays(&four, NONE, &[], 5000, "four pickups at once");
}

#[test]
fn the_same_thing_twice_at_once() {
    let two = [pickup(0, 3, 500, 3000), pickup(0, 3, 550, 3000)];
    plays(&two, NONE, &[], 4900, "the same thing twice at once");
}

#[test]
fn the_same_thing_again_and_again() {
    let many: Vec<Pickup> = (0..12).map(|n| pickup(0, 3, 500 + 1100 * n, 3000)).collect();
    plays(&many, NONE, &[], 17000, "the same thing again and again");
}

#[test]
fn a_long_run_of_pickups() {
    // (more than fit at once wait in the game; here they come as room is made)
    let many: Vec<Pickup> = (0..14).map(|n| pickup(n as usize, [4, 1, 3, 2, 5][n as usize % 5], 500 + 800 * n, 2300)).collect();
    plays(&many, NONE, &[], 14600, "a long run of pickups");
}

#[test]
fn a_gold_pickup() {
    plays(&[pickup(2, 5, 500, 3000), pickup(3, 6, 900, 3000)], NONE, &[], 5000, "a gold and a rainbow pickup");
}

#[test]
fn pickups_under_a_prompt_that_goes() {
    let two = [pickup(0, 3, 500, 3000), pickup(1, 4, 560, 3000)];
    plays(&two, &|t| if t < 1900 { 320.0 } else { 0.0 }, &[], 4900, "under a prompt that goes");
}

#[test]
fn pictures_that_do_not_come_for_a_moment() {
    plays(&[pickup(0, 3, 500, 3000), pickup(1, 2, 540, 3000)], NONE, &[(1500, 1800), (2600, 2950)], 4900, "pictures missing for a third of a second");
}

/// The same name with another count each time, one after the other in the same place: the count that is shown is the
/// row's own.
#[test]
fn the_same_name_with_other_counts() {
    let counts = [466.0, 479.0, 492.0, 466.0, 505.0, 479.0];
    let many: Vec<Pickup> = counts.iter().enumerate().map(|(n, end)| Pickup { words: vec![(170.0, 400.0), (440.0, *end)], quality: 3, comes: 500 + 1300 * n as u64, stays: 3000 }).collect();
    plays(&many, NONE, &[], 11500, "the same name with other counts");
}

/// No pictures for most of a second, and for three: what stood is gone from the screen meanwhile (nobody knows), and
/// what stands after is back.
#[test]
fn pictures_that_do_not_come_for_long() {
    plays(&[pickup(0, 3, 500, 3000), pickup(1, 2, 540, 3000), pickup(2, 4, 5200, 3000)], NONE, &[(1500, 2300), (6000, 7100)], 9200, "pictures missing for most of a second");
}

#[test]
fn four_pickups_at_once_at_720p() {
    let four: Vec<Pickup> = (0..4).map(|n| pickup(n, [4, 1, 3, 2][n], 500 + 50 * n as u64, 3000)).collect();
    plays_at((1280, 720), &four, NONE, &[], 5000, "four pickups at once, 720p");
}

#[test]
fn pickups_one_after_another_at_720p() {
    let many: Vec<Pickup> = (0..6).map(|n| pickup(n as usize, [4, 1, 3, 2, 5][n as usize % 5], 500 + 800 * n, 2300)).collect();
    plays_at((1280, 720), &many, NONE, &[], 8200, "pickups one after another, 720p");
}

#[test]
fn four_pickups_at_once_at_4k() {
    let four: Vec<Pickup> = (0..4).map(|n| pickup(n, [4, 1, 3, 2][n], 300 + 50 * n as u64, 2200)).collect();
    plays_at((3840, 2160), &four, NONE, &[], 3500, "four pickups at once, 4K");
}

/// The same words in two qualities, one under the other, while the rows over them go: each is shown for itself.
#[test]
fn the_same_words_in_two_qualities_move_up() {
    let four = [pickup(2, 2, 400, 2000), pickup(2, 2, 500, 3000), pickup(0, 4, 600, 3000), pickup(0, 3, 2300, 1500)];
    at_any_beat(&four, NONE, 4900, "the same words in two qualities");
}

/// A plain row that comes together with two rainbow rows: it is there as soon as any other, not only once the light over
/// those is gone and their bars can be read.
#[test]
fn a_plain_pickup_under_two_rainbow_ones_is_not_late() {
    let three = [pickup(5, 6, 400, 3000), pickup(4, 6, 400, 3000), pickup(1, 2, 400, 1500)];
    at_any_beat(&three, NONE, 4200, "a plain pickup under two rainbow ones");
}

/// A row comes at its place while the one before it is still on its way up from there: for a moment they lie on each
/// other and neither can be read. The one that was there stays on the screen.
#[test]
fn a_row_that_comes_over_one_that_moves_up() {
    let mut five = [pickup(5, 4, 400, 3000), pickup(5, 3, 400, 3000), pickup(5, 5, 500, 3000), pickup(5, 4, 3100, 3000), pickup(0, 3, 3700, 1500)];
    five[1].words[2].1 = 459.0;
    five[3].words[2].1 = 459.0;
    at_any_beat(&five, NONE, 6900, "a row that comes over one that moves up");
}

/// The rows over it go, and a row goes itself soon after it has come to the first place: it is not kept, and not sent on
/// over the one that takes its place.
#[test]
fn a_row_that_goes_just_as_it_has_come_up() {
    let mut three = [pickup(4, 6, 400, 3000), pickup(4, 4, 450, 3000), pickup(3, 3, 3050, 2000)];
    three[1].words[1].1 = 639.0;
    at_any_beat(&three, NONE, 5900, "a row that goes just as it has come up");
}

/// Rows that come while the list moves up do not stand before the list does: they are shown all the same.
#[test]
fn rows_that_come_while_the_list_moves_up() {
    let mut seven = [
        pickup(1, 1, 400, 1500), pickup(1, 5, 400, 1500), pickup(0, 4, 500, 1500), pickup(3, 4, 1100, 1500), pickup(3, 1, 2200, 1500), pickup(3, 2, 2200, 2000), pickup(3, 4, 2300, 1500),
    ];
    seven[5].words[1].1 = 396.0;
    seven[6].words[1].1 = 435.0;
    at_any_beat(&seven, NONE, 5000, "rows that come while the list moves up");
}

/// A row that has come three places down, with nothing over it any more, goes all the way up in one.
#[test]
fn a_row_left_alone_goes_all_the_way_up() {
    let five = [pickup(0, 1, 400, 3000), pickup(0, 4, 750, 2500), pickup(4, 2, 1100, 2000), pickup(0, 2, 1200, 1500), pickup(5, 1, 3000, 2000)];
    at_any_beat(&five, NONE, 5900, "a row left alone goes all the way up");
}

/// A card for using a thing at once comes while rows stand: the game's list jumps 320 units down in one frame. In the
/// feed they stay where they are, and stay there when it goes again.
#[test]
fn a_prompt_that_comes_while_a_row_stands() {
    at_any_beat(&[pickup(0, 3, 400, 3000)], &|t| if (1500..2600).contains(&t) { 320.0 } else { 0.0 }, 4300, "a prompt that comes while a row stands");
}

#[test]
fn a_prompt_that_comes_while_two_rows_stand() {
    let two = [pickup(0, 3, 400, 3000), pickup(1, 4, 450, 3000)];
    at_any_beat(&two, &|t| if (1500..2600).contains(&t) { 320.0 } else { 0.0 }, 4400, "a prompt that comes while two rows stand");
}

/// A second card: the list is 530 units down, and there is room for one row at the most. That one stays, or none does; and
/// they are all back where the list is.
#[test]
fn a_second_prompt_while_rows_stand() {
    let two = [pickup(0, 3, 400, 3000), pickup(1, 4, 450, 3000), pickup(2, 2, 3600, 2000)];
    let push = |t: u64| match t { 0..1300 => 0.0, 1300..1900 => 320.0, 1900..2500 | 3000..4500 => 530.0, 2500..3000 => 320.0, _ => 0.0 };
    at_any_beat(&two, &push, 7200, "a second prompt while rows stand");
}

/// Cards that come while four rows stand: there is room for two under one, the older two are gone at once and the others
/// go up to their places.
#[test]
fn a_prompt_that_comes_while_four_rows_stand() {
    let four: Vec<Pickup> = (0..4).map(|n| pickup(n, [4, 1, 3, 2][n], 400 + 50 * n as u64, 3000)).collect();
    at_any_beat(&four, &|t| if (1700..2700).contains(&t) { 320.0 } else { 0.0 }, 4500, "a prompt that comes while four rows stand");
    at_any_beat(&four, &|t| if t >= 1700 { 530.0 } else { 0.0 }, 4500, "two prompts that come while four rows stand");
}

/// Rows that come while a card or two stand: from the first look on they are at the feed's own top. Those that have no
/// room wait in the game, and come as soon as a card goes.
#[test]
fn pickups_under_prompts_that_stay() {
    let some = [pickup(0, 3, 500, 2000), pickup(1, 5, 550, 2500), pickup(2, 2, 600, 2000), pickup(3, 4, 5200, 2000)];
    at_any_beat(&some, &|_| 320.0, 8200, "pickups under a prompt that stays");
    at_any_beat(&some, &|t| if t < 2300 { 530.0 } else { 0.0 }, 8200, "pickups under two prompts that go");
}

/// The game puts the best thing of a pickup on top, and its bar is the last one that can be read (the light lies over it):
/// the rows under it are at their own places from the start.
#[test]
fn a_gold_pickup_over_two_others() {
    for quality in [5, 6] {
        at_any_beat(&[pickup(2, quality, 400, 2500), pickup(0, 3, 450, 2500), pickup(1, 1, 500, 2500)], NONE, 3900, "a gold or rainbow pickup over two others");
    }
}

/// The same thing twice, a moment apart: as the first one goes, the second moves up to its place. The one that goes does
/// not come back, and the other does not fade.
#[test]
fn the_same_thing_again_a_moment_later() {
    at_any_beat(&[pickup(0, 3, 400, 2500), pickup(0, 3, 700, 2500)], NONE, 4100, "the same thing again a moment later");
}

/// A thing picked up just as the last row leaves is there as soon as any other: a plain one, and a gold one with the light
/// over it.
#[test]
fn a_pickup_just_as_the_last_row_leaves() {
    for (quality, after) in [(3, 1700), (3, 1850), (3, 2000), (5, 1600), (5, 1800), (5, 2000)] {
        at_any_beat(&[pickup(0, 1, 400, 1500), pickup(1, quality, after, 1500)], NONE, after + 2200, &format!("a pickup of quality {quality} {} ms after the last row began to leave", after as i64 - 1900));
    }
}

/// Pickups a part of a second apart, each there for three seconds: when a row leaves the list, the next one is on its way
/// out already as it moves up. It fades where it goes, and none comes in a second time.
#[test]
fn rows_that_move_up_while_they_fade() {
    for (rows, apart) in [(3, 300), (2, 100), (4, 400), (5, 500), (3, 550), (4, 150)] {
        let some: Vec<Pickup> = (0..rows).map(|n| pickup(n as usize, [4, 3, 2, 1, 4][n as usize], 400 + apart * n, 3000)).collect();
        // (a fifth waits until the first is gone)
        at_any_beat(&some, NONE, if rows > 4 { 7600 } else { 4300 + apart * rows }, &format!("{rows} pickups {apart} ms apart"));
    }
}

/// By hand: the same at every distance from 0.1 to 0.6 seconds, two to five rows, over every ground.
#[test]
#[ignore]
fn rows_that_move_up_while_they_fade_by_hand() {
    let mut wrong = vec![];
    for rows in 2..=5u64 {
        for apart in (100..=600).step_by(50) {
            for size in [(1920, 1080), (1280, 720)] {
                for (n, (ground, world, pan)) in grounds(Place::of(size.0, size.1).k).into_iter().enumerate() {
                    let late = [0, 13, 29, 41][(n + rows as usize + apart as usize / 50) % 4];
                    let some: Vec<Pickup> = (0..rows).map(|n| pickup(n as usize, [4, 3, 2, 1, 4][n as usize], 400 + late + apart * n, 3000)).collect();
                    let g = play(size, &some, world, pan, NO_CARDS, &[], if rows > 4 { 7600 } else { 4300 + late + apart * rows });
                    if !g.wrong.is_empty() {
                        wrong.push(format!("{rows} rows {apart} ms apart, {} high, {late} ms late, {ground}: {} times, first:\n    {}", size.1, g.wrong.len(), g.wrong.iter().take(4).cloned().collect::<Vec<_>>().join("\n    ")));
                    }
                }
            }
        }
    }
    println!("wrong: {} of 352\n{}", wrong.len(), wrong.join("\n"));
}

/// By hand: the size of the game's picture for the plays at random, instead of theirs (`PLAY_SIZE`: "5120x1440").
pub fn size_by_hand() -> Option<(i32, i32)> {
    std::env::var("PLAY_SIZE").ok().and_then(|v| v.split_once('x').map(|(w, h)| (w.parse().unwrap(), h.parse().unwrap())))
}

/// By hand: pickups at random times, of random things, over random worlds (`PLAY_SEEDS`: "from-to"; `size_by_hand`). Says
/// which went wrong and how, for a test of its own.
#[test]
#[ignore]
fn plays_at_random_by_hand() {
    let (from, to) = std::env::var("PLAY_SEEDS").ok().and_then(|v| v.split_once('-').map(|(a, b)| (a.parse::<u32>().unwrap(), b.parse::<u32>().unwrap()))).unwrap_or((0, 20));
    let bad = std::sync::Mutex::new(vec![]);
    let next = std::sync::atomic::AtomicU32::new(from);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed >= to {
                        break;
                    }
                    let mut n = seed.wrapping_mul(2_654_435_761).wrapping_add(7);
                    let mut any = |below: u32| {
                        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        (n >> 9) % below
                    };
                    let how_many = 1 + any(9) as usize;
                    let (mut t, mut pickups): (u64, Vec<Pickup>) = (400, vec![]);
                    // (the game shows four at once and lets the others wait: none comes while four are there)
                    for _ in 0..how_many {
                        t += [0u64, 50, 50, 100, 350, 900, 1700, 2600][any(8) as usize];
                        let stays = [1500u64, 2000, 2500, 3000, 3000][any(5) as usize];
                        while pickups.iter().filter(|p: &&Pickup| p.comes + p.stays + 260 > t).count() >= 4 {
                            t += 50;
                        }
                        // (a third of them the thing before once more, or the same name with another count)
                        let words = match (pickups.last(), any(6)) {
                            (Some(last), 0) => last.words.clone(),
                            (Some(last), 1) => {
                                let mut w = last.words.clone();
                                let end = w.last_mut().unwrap();
                                end.1 = end.0 + 13.0 * f64::from(2 + any(4));
                                w
                            }
                            _ => pickup(any(6) as usize, 1, 0, 0).words,
                        };
                        let quality = if any(5) == 0 { 5 + any(2) as usize } else { 1 + any(4) as usize };
                        pickups.push(Pickup { words, quality, comes: t, stays });
                    }
                    let until = pickups.iter().map(|p| p.comes + p.stays).max().unwrap() + 900;
                    let gaps: Vec<(u64, u64)> = if any(4) == 0 { let at = 600 + u64::from(any(3000)); vec![(at, at + 100 + u64::from(any(500)))] } else { vec![] };
                    let size = [(1280, 720), (1920, 1080), (1920, 1080), (1920, 1080)][any(4) as usize];
                    let size = size_by_hand().unwrap_or(size);
                    let k = Place::of(size.0, size.1).k;
                    let (w, h) = ((2250.0 * k) as usize, (1750.0 * k) as usize);
                    let ground = if any(2) == 0 { meadow(w, h, k, seed) } else { world(w, h, 45.0 + any(150) as f32) };
                    let pan = if any(3) == 0 { (0.0, 0.0) } else { (f64::from(any(900)) * k, f64::from(any(300)) * k) };
                    // (`PLAY_CARDS`: with cards that come and go over the list, up to two at once, each time after a while)
                    let (mut n, mut changes, mut at) = (seed.wrapping_mul(2_246_822_519).wrapping_add(11), vec![(0u64, 0.0f64)], 300u64);
                    let mut any = |below: u32| {
                        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        (n >> 9) % below
                    };
                    while std::env::var("PLAY_CARDS").is_ok() && at < until {
                        let other: Vec<f64> = [0.0, 320.0, 530.0].into_iter().filter(|p| *p != changes.last().unwrap().1).collect();
                        changes.push((at, other[any(2) as usize]));
                        at += 400 + u64::from(any(2600));
                    }
                    let push = |t: u64| changes.iter().rev().find(|c| c.0 <= t).map_or(0.0, |c| c.1);
                    let cards = Cards { push: &push, two: any(2) as usize, jump: any(2) == 0 };
                    let g = play(size, &pickups, (ground, w, h), pan, cards, &gaps, until);
                    if !g.wrong.is_empty() {
                        let what: Vec<String> = pickups.iter().map(|p| format!("q{} {:?} at {} for {}", p.quality, p.words, p.comes, p.stays)).collect();
                        let cards = if changes.len() > 1 { format!(", cards {changes:?}, {} under two, jump {}", cards.two, cards.jump) } else { String::new() };
                        bad.lock().unwrap().push((seed, format!("seed {seed} ({}x{}, pan {:.0} {:.0}, gaps {gaps:?}{cards}): {} times: {} | {}", size.0, size.1, pan.0, pan.1, g.wrong.len(), g.wrong.iter().take(3).cloned().collect::<Vec<_>>().join("; "), what.join("; "))));
                    }
                }
            });
        }
    });
    let mut bad = bad.into_inner().unwrap();
    bad.sort();
    println!("random plays {from} to {to}: {} of {} went wrong", bad.len(), to - from);
    bad.iter().for_each(|b| println!("  {}", b.1));
}

/// Where the player dragged its sample to an edge of the picture (`to`: as far as the mouse went), and real messages come:
/// how far all that is shown is pushed at once, from one picture to the next (`(when, across, down)`, pixels). Placed as
/// `Feed::turn` places it; `under`: when hints can be seen under a friend's message.
fn at_an_edge(size: (i32, i32), to: (f64, f64), what: What, by: u32, pickups: &[Pickup], said: &[Said], under: &[(u64, u64)], ground: usize, until: u64) -> Vec<(u64, f64, f64)> {
    let p = Place::of(size.0, size.1);
    let (name, world, pan) = grounds(p.k).swap_remove(ground);
    // (a friend's message has its hints 229 units under its corner, their right end 950 right of it)
    let row = crate::hints::tests::two_keys(p.k, (p.left + (-36.5 + 950.3) * p.k, p.top + (-90.0 + 229.0) * p.k));
    let app = std::rc::Rc::new(RefCell::new(App {
        t: 0, p, pickups: pickups.to_vec(), game: game(pickups, NO_CARDS, until + 100), said: said.to_vec(), world, pan, gaps: vec![], asked: None, every: 200, served: None, handed: None, last: None, taken: 0, under: Some((std::rc::Rc::new(row), under.to_vec())),
    }));
    let mut feed = Feed::with(None, Window::none());
    feed.reader.made_up = Some(app.clone());
    feed.resized(size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
    let on = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let mut edge = Edge::new(what, size, to, by);
    let (mut due, mut step) = (0, 0);
    for t in (0..until).step_by(2) {
        app.borrow_mut().t = t;
        let now = t0 + Duration::from_millis(t);
        if t >= due {
            due = t + (feed.look(on, (0, 0, size.0, size.1), &BOTH, now).as_millis() as u64).max(2);
        }
        if t >= step {
            step = t + 16;
            if feed.ease(now) || edge.corner.is_none() {
                edge.drawn(&mut feed, t);
            }
        }
    }
    edge.says(name);
    edge.pushed
}

/// What the player put at an edge, drawn step by step (`at_an_edge`; play_catch.rs has the catches').
pub struct Edge {
    what: What,
    size: (i32, i32),
    by: f64,
    place: (f64, f64),
    pub corner: Option<(f64, f64)>,
    /// How far down the picture each that is shown stood at the last drawing.
    each: Vec<f64>,
    pub pushed: Vec<(u64, f64, f64)>,
    /// How far from where the sample was put all of it stood, whenever that changed (pixels, down).
    stood: Vec<i64>,
}

impl Edge {
    /// The sample dragged as far as it goes there, and what is kept of that (as main.rs keeps it).
    pub fn new(what: What, size: (i32, i32), to: (f64, f64), by: u32) -> Edge {
        let (p, by) = (Place::of(size.0, size.1), f64::from(by) / 100.0);
        let kept = held_on(to, seen_from(&sample(what, &Place { k: p.k * by, ..p }).unwrap(), &p), size);
        let round = |v: f64| (v * 10000.0).round() / 10000.0;
        Edge { what, size, by, place: (round(kept.0 / f64::from(size.0)), round(kept.1 / f64::from(size.1))), corner: None, each: vec![], pushed: vec![], stood: vec![] }
    }

    /// The lines of `Feed::turn` that say where a drawing goes.
    pub fn drawn(&mut self, feed: &mut Feed, t: u64) {
        let p = Place::of(self.size.0, self.size.1);
        let Some(seen) = feed.seen(self.what, &p, self.by) else {
            self.corner = None;
            return;
        };
        let sheet = &mut feed.sheets[usize::from(self.what == What::Others)];
        let at = sheet.stands(corner(self.what, Some(self.place), &p, self.size, &[], self.by), seen, self.size, self.corner.is_none());
        // (what counts is what is on the screen: where the list goes up in the game while all of it comes down, that stands still.
        // One more or one fewer at an end of it is none that has leapt.)
        let mut each: Vec<f64> = feed.each(self.what, &p, self.by).into_iter().filter(|e| e.1 > 0.3).map(|e| at.1 + e.0.1).collect();
        each.sort_by(f64::total_cmp);
        let (few, many) = if each.len() < self.each.len() { (&each, &self.each) } else { (&self.each, &each) };
        let way = if few.is_empty() { 0.0 } else {
            (0..=many.len() - few.len()).map(|s| few.iter().zip(&many[s..]).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)).fold(f64::MAX, f64::min)
        };
        if let Some(was) = self.corner
            && ((at.0 - was.0).abs() > 60.0 * p.k || way > 60.0 * p.k)
        {
            self.pushed.push((t, at.0 - was.0, way));
        }
        (self.corner, self.each) = (Some(at), each);
        self.stood.push((at.1 - self.place.1 * f64::from(self.size.1)).round() as i64);
        self.stood.dedup();
    }

    pub fn says(&self, name: &str) {
        let pushes: Vec<String> = self.pushed.iter().map(|(t, x, y)| format!("at {t} ms {x:+.0}, {y:+.0} px")).collect();
        println!("{:?} {:?} at {} %, {name}, put at {:?}: {}; it stood so far from there: {:?}", self.size, self.what, self.by * 100.0, self.place, if pushes.is_empty() { "never pushed at once".into() } else { pushes.join("; ") }, &self.stood[..self.stood.len().min(12)]);
    }
}

/// As far down as the sample goes.
fn foot(size: (i32, i32)) -> (f64, f64) {
    (900.0 * Place::of(size.0, size.1).k, 9e9)
}

/// Four things picked up one after another, the rows put at the foot of the picture.
#[test]
fn attack_rows_at_the_foot_do_not_jump() {
    let four: Vec<Pickup> = (0..4).map(|n| pickup(n, [4, 1, 3, 2][n], 500 + 500 * n as u64, 3000)).collect();
    let all: usize = [((1920, 1080), 100), ((3840, 2160), 100), ((1920, 1080), 200), ((1920, 1080), 50)].into_iter().map(|(size, by)| at_an_edge(size, foot(size), What::Rows, by, &four, &[], &[], 0, 6000).len()).sum();
    assert_eq!(all, 0);
}

/// Friends who come online, their messages put at the foot of the picture: one alone, whose hints can always be seen, and
/// whose hints can't be for a moment; two at once; and one before a meadow that passes.
#[test]
fn attack_messages_at_the_foot_do_not_jump() {
    let one = [Said { which: (0, 0), comes: 500, stays: 4000 }];
    let two = [Said { which: (0, 0), comes: 500, stays: 4000 }, Said { which: (0, 1), comes: 1500, stays: 2000 }];
    let mut all = 0;
    for size in [(1920, 1080), (3840, 2160)] {
        for (name, said, under, ground) in [("its hints always there", &one[..], &[(0, 9000)][..], 0), ("its hints can't be read from 2000 to 2500", &one, &[(0, 2000), (2500, 9000)], 1), ("no hints", &one, &[], 0), ("two of them, no hints", &two, &[], 0), ("before a meadow that passes", &one, &[(0, 9000)], 3), ("before a meadow that stands", &one, &[(0, 9000)], 2)] {
            print!("{name}: ");
            all += at_an_edge(size, foot(size), What::Others, 100, &[], said, under, ground, 5600).len();
        }
    }
    assert_eq!(all, 0);
}

/// A friend's message comes up where its sample was put at the foot of the picture.
#[test]
fn attack_a_friends_message_stands_where_its_sample_did() {
    let one = [Said { which: (0, 0), comes: 500, stays: 3000 }];
    for size in [(1920, 1080), (3840, 2160)] {
        at_an_edge(size, foot(size), What::Others, 100, &[], &one, &[(0, 9000)], 0, 4500);
    }
    let p = Place::of(3840, 2160);
    let theirs = seen_from(&sample(What::Others, &p).unwrap(), &p);
    assert!(theirs.3 >= (187.0 - 1.0) * p.k, "the sample's foot counts for {:.0} units, a message with its hints for 187", theirs.3 / p.k);
}

/// The same at the other edges: at the upper left corner, and at the right edge.
#[test]
fn attack_rows_at_the_other_edges_do_not_jump() {
    let mut all = 0;
    for size in [(1920, 1080), (3840, 2160)] {
        for to in [(-9e9, -9e9), (9e9, 300.0 * Place::of(size.0, size.1).k)] {
            for first in [0, 4] {
                let four: Vec<Pickup> = (0..4).map(|n| pickup(first + n, [4, 1, 3, 2][n], 500 + 500 * n as u64, 3000)).collect();
                all += at_an_edge(size, to, What::Rows, 100, &four, &[], &[], 0, 6000).len();
            }
        }
    }
    assert_eq!(all, 0);
}
