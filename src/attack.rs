//! What was tried on the placing and the state of the samples. Each test here says how it should be: one that fails shows a
//! fault. The mouse, the game's window and the settings are given by hand, and nothing comes up on the screen.

use super::*;

/// Far from every screen: no window of this PC counts as one over the game.
const FAR: (i32, i32) = (100_000, 100_000);

const PICTURES: [(i32, i32); 11] = [(640, 360), (800, 600), (1024, 576), (1024, 768), (1280, 720), (1280, 1024), (1920, 1080), (1920, 1200), (3440, 1440), (5120, 1440), (3840, 2160)];

/// A player at a sample: the program's loop as main.rs has it, with what is kept.
struct Hand {
    feed: Feed,
    size: (i32, i32),
    wanted: Wanted,
}

fn plain() -> Wanted {
    Wanted { rows: true, catch: true, others: true, always: true, rows_at: None, catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET }
}

fn put(wanted: &mut Wanted, what: What, at: Option<(f64, f64)>) {
    // (as `place_into` in main.rs keeps it)
    let round = |v: f64| (v * 10000.0).round() / 10000.0;
    let at = at.map(|(x, y)| (round(x), round(y)));
    match what {
        What::Rows => wanted.rows_at = at,
        What::Catch => wanted.catch_at = at,
        What::Others => wanted.others_at = at,
    }
}

fn front() -> usize {
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as usize
}

impl Hand {
    fn new(what: What, size: (i32, i32), wanted: Wanted) -> Hand {
        let mut feed = Feed::with(None, Window::none());
        feed.moving = Some(Moving::new(what));
        let mut h = Hand { feed, size, wanted };
        h.turn(vec![]);
        h
    }

    /// A turn with what the mouse did (places on the game's picture), the game in front or not. What is to be kept is kept.
    fn turn_as(&mut self, there: bool, mouse: Vec<Mouse>) -> Option<Moved> {
        let mouse = mouse.into_iter().map(|e| match e {
            Mouse::Down(x, y) => Mouse::Down(x + FAR.0, y + FAR.1),
            Mouse::Move(x, y) => Mouse::Move(x + FAR.0, y + FAR.1),
            Mouse::Wheel(by, x, y) => Mouse::Wheel(by, x + FAR.0, y + FAR.1),
            e => e,
        });
        let mouse: Vec<Mouse> = mouse.collect();
        let window = if there { front() } else { front() + 2 };
        let game = Game { window, size: self.size, pictured: true, screen_copy: false, source: 3, clean: false, burst: false };
        let (_, moved) = self.feed.move_turn(mouse, &self.wanted, game, (FAR.0, FAR.1, self.size.0, self.size.1), Instant::now());
        if let Some(m) = &moved {
            if let Some(size) = m.size {
                self.wanted.sizes[m.what as usize] = size;
            }
            if m.at.is_some() {
                put(&mut self.wanted, m.what, m.at);
            }
        }
        moved
    }

    fn turn(&mut self, mouse: Vec<Mouse>) -> Option<Moved> {
        self.turn_as(true, mouse)
    }

    /// Nothing is done for a while: its size has come to rest.
    fn rest(&mut self) -> Option<Moved> {
        if let Some(t) = self.feed.moving.as_mut().and_then(|m| m.turned.as_mut()) {
            *t -= Duration::from_millis(400);
        }
        self.turn(vec![])
    }

    fn m(&self) -> &Moving {
        self.feed.moving.as_ref().expect("a sample")
    }

    fn p(&self) -> Place {
        Place::of(self.size.0, self.size.1)
    }

    /// The sample's frame on the game's picture: left, top, right, foot.
    fn frame(&self) -> [f64; 4] {
        let (m, p) = (self.m(), self.p());
        let s = m.seen(&p);
        [m.at.0 + s.0, m.at.1 + s.1, m.at.0 + s.2, m.at.1 + s.3]
    }

    fn middle(&self) -> (i32, i32) {
        let f = self.frame();
        (((f[0] + f[2]) / 2.0) as i32, ((f[1] + f[3]) / 2.0) as i32)
    }

    /// The game's message as the feed shows it with what is kept now (`Feed::turn`), if it is as large as the sample.
    fn message(&self, what: What) -> [f64; 4] {
        message(what, &self.wanted, self.size, &[])
    }
}

fn message(what: What, wanted: &Wanted, size: (i32, i32), maps: &[Rect]) -> [f64; 4] {
    let (p, by) = (Place::of(size.0, size.1), wanted.size(what));
    // (as wide as the sample's own words are at this size)
    let seen = seen_from(&sample(what, &Place { k: p.k * by, ..p }).unwrap(), &p);
    let at = held_on(corner(what, wanted.at(what), &p, size, maps, by), seen, size);
    [at.0 + seen.0, at.1 + seen.1, at.0 + seen.2, at.1 + seen.3]
}

fn say(f: [f64; 4]) -> String {
    format!("{:.0},{:.0} to {:.0},{:.0}", f[0], f[1], f[2], f[3])
}

/// How far the upper left corner of one frame is from another's.
fn off(a: [f64; 4], b: [f64; 4]) -> (f64, f64) {
    (a[0] - b[0], a[1] - b[1])
}

fn faults(wrong: Vec<String>) {
    wrong.iter().for_each(|w| println!("  WRONG: {w}"));
    assert!(wrong.is_empty(), "{} wrong", wrong.len());
}

/// Pulled to another size and back between two turns, let go, dragged elsewhere, then turned larger with the wheel or on the
/// page: it stays where it was dragged to.
#[test]
fn a_pull_there_and_back_leaves_nothing_behind() {
    let mut wrong = vec![];
    for size in [(1920, 1080), (3840, 2160)] {
        for by_page in [false, true] {
            let mut w = plain();
            put(&mut w, What::Rows, Some((0.3, 0.3)));
            let mut h = Hand::new(What::Rows, size, w);
            let f = h.frame();
            let (x, y) = (f[2] as i32, f[3] as i32);
            h.turn(vec![Mouse::Down(x, y)]);
            h.turn(vec![Mouse::Move(x + 24, y + 14), Mouse::Move(x, y), Mouse::Up]);
            let same = h.m().size == 100 && off(h.frame(), f).0.abs() <= 1.0 && off(h.frame(), f).1.abs() <= 1.0;
            let (mx, my) = h.middle();
            h.turn(vec![Mouse::Down(mx, my)]);
            h.turn(vec![Mouse::Move(mx + 400, my + 250)]);
            h.turn(vec![Mouse::Up]);
            h.rest();
            let dragged = h.frame();
            if by_page {
                h.wanted.sizes[0] = 110;
                h.turn(vec![]);
            } else {
                let (mx, my) = h.middle();
                h.turn(vec![Mouse::Wheel(1.0, mx, my)]);
            }
            let after = h.frame();
            let d = off(after, dragged);
            println!("{size:?}, {}: pulled there and back: {}, dragged to {}, then at {} %: {}", if by_page { "the page's slider" } else { "the wheel" }, say(f), say(dragged), h.m().size, say(after));
            assert!(same, "the pull there and back did something");
            if d.0.abs() > 40.0 || d.1.abs() > 40.0 {
                wrong.push(format!("{size:?} by the {}: jumps by {:.0}, {:.0}", if by_page { "page" } else { "wheel" }, d.0, d.1));
            }
        }
    }
    faults(wrong);
}

/// Another size by the wheel or the page's slider, nothing dragged: the game's message comes up where the sample stood.
#[test]
fn what_was_only_resized_comes_up_where_the_sample_stood() {
    let mut wrong = vec![];
    for size in PICTURES {
        let p = Place::of(size.0, size.1);
        for what in What::ALL {
            for (name, place) in [("at its first place", None), ("kept in the lower right corner", Some((0.95, 0.95)))] {
                for to in [&[50][..], &[150], &[200], &[200, 100], &[200, 50]] {
                    let mut w = plain();
                    if place.is_some() {
                        // (dragged there before, and kept)
                        put(&mut w, what, place);
                        let f = message(what, &w, size, &[]);
                        let seen = seen_from(&sample(what, &p).unwrap(), &p);
                        put(&mut w, what, Some(((f[0] - seen.0) / f64::from(size.0), (f[1] - seen.1) / f64::from(size.1))));
                    }
                    let mut h = Hand::new(what, size, w);
                    let first = off(h.frame(), h.message(what));
                    assert!(first.0.abs() < 1.5 && first.1.abs() < 1.5, "{size:?} {what:?} {name}: comes up {first:?} from there");
                    for t in to {
                        h.wanted.sizes[what as usize] = *t;
                        h.turn(vec![]);
                    }
                    let (stood, scale) = (h.frame(), p.k);
                    assert!(h.turn(vec![Mouse::Right]).is_none(), "nothing was dragged");
                    let d = off(stood, h.message(what));
                    if d.0.abs() > 3.0 || d.1.abs() > 3.0 {
                        wrong.push(format!("{size:?} {what:?} {name}, slider to {to:?}: the sample stood {:.0} px across and {:.0} down from where the message comes up ({:.0}, {:.0} units)", d.0, d.1, d.0 / scale, d.1 / scale));
                    }
                }
            }
        }
    }
    faults(wrong);
}

/// The slider moved up and down again, the sample in the lower right corner by the player's own hand: it is there again.
#[test]
fn larger_and_smaller_again_is_the_same_place() {
    let mut wrong = vec![];
    for size in [(1920, 1080), (3840, 2160), (1280, 1024)] {
        for what in What::ALL {
            let mut h = Hand::new(what, size, plain());
            let (x, y) = h.middle();
            h.turn(vec![Mouse::Down(x, y)]);
            h.turn(vec![Mouse::Move(x + 9000, y + 9000)]);
            h.turn(vec![Mouse::Up]);
            let stood = h.frame();
            for to in [120, 150, 200, 150, 120, 100] {
                h.wanted.sizes[what as usize] = to;
                h.turn(vec![]);
            }
            let d = off(h.frame(), stood);
            h.turn(vec![Mouse::Right]);
            println!("{size:?} {what:?}: dragged to {}, after 100 to 200 and back {}; kept: the message at {}", say(stood), say([stood[0] + d.0, stood[1] + d.1, stood[2] + d.0, stood[3] + d.1]), say(h.message(what)));
            if d.0.abs() > 3.0 || d.1.abs() > 3.0 {
                wrong.push(format!("{size:?} {what:?}: {:.0}, {:.0} from where it was dragged to", d.0, d.1));
            }
        }
    }
    faults(wrong);
}

/// The sample stands while the page's slider is used, for longer than a minute after the mouse last touched it.
#[test]
fn the_sample_stays_while_the_pages_slider_is_used() {
    let mut h = Hand::new(What::Rows, (1920, 1080), plain());
    for n in 0..14 {
        // (five seconds later the slider says another size)
        h.feed.moving.as_mut().unwrap().touched -= Duration::from_secs(5);
        h.wanted.sizes[0] = 110 + n;
        h.turn(vec![]);
        assert!(h.feed.moving.is_some(), "gone {} seconds after it came up, with the slider in use", (n + 1) * 5);
    }
}

/// A corner held while another program comes to the front, let go there, and the page's slider used after: the sample is as
/// large as the slider says.
#[test]
fn a_corner_let_go_elsewhere_is_let_go() {
    for turns in 0..4 {
        let mut h = Hand::new(What::Rows, (1920, 1080), plain());
        let f = h.frame();
        h.turn(vec![Mouse::Down(f[2] as i32, f[3] as i32)]);
        h.turn(vec![Mouse::Move(f[2] as i32 + 40, f[3] as i32 + 20)]);
        let pulled = h.m().size;
        h.rest();
        // (another program is in front: the window lets the mouse go, and says so at the next turn)
        for n in 0..turns {
            h.turn_as(false, if n == 1 { vec![Mouse::Up] } else { vec![] });
        }
        h.turn(if turns < 2 { vec![Mouse::Up] } else { vec![] });
        h.wanted.sizes[0] = 60;
        h.turn(vec![]);
        println!("{turns} turns with another program in front: pulled to {pulled}, the slider says 60, the sample is {} (held: {})", h.m().size, h.m().grip.is_some());
        assert_eq!(h.m().size, 60, "after {turns} turns with another program in front");
    }
}

/// The game goes to the back right after a pull, and the page's slider is used meanwhile: what the slider says is kept.
#[test]
fn a_size_from_the_page_is_not_undone_by_an_older_pull() {
    let mut h = Hand::new(What::Rows, (1920, 1080), plain());
    let f = h.frame();
    h.turn(vec![Mouse::Down(f[2] as i32, f[3] as i32)]);
    h.turn(vec![Mouse::Move(f[2] as i32 + 90, f[3] as i32 + 45), Mouse::Up]);
    let pulled = h.m().size;
    h.turn_as(false, vec![]);
    std::thread::sleep(Duration::from_millis(350));
    h.turn_as(false, vec![]);
    let kept = h.wanted.sizes[0];
    h.wanted.sizes[0] = 60;
    h.turn_as(false, vec![]);
    let said = h.turn(vec![]);
    println!("pulled to {pulled}; kept while the game was away: {kept}; the slider then said 60; back in the game: {said:?}, kept {}", h.wanted.sizes[0]);
    assert_eq!(h.wanted.sizes[0], 60);
}

/// The first place is beside the map: a map that comes back with the game, after the sample came up without it (Idyll Helper
/// takes its map off while aLogs' page, where Move it is, is in front).
#[test]
fn the_sample_stands_beside_the_map_that_comes_back() {
    let (size, mut wrong) = ((3840, 2160), vec![]);
    // (640 px at 77, 1037: a player's map in an older test here; and one larger and higher up)
    for map in [(77, 1037, 640, 640), (40, 700, 1280, 1280)] {
        for what in What::ALL {
            let mut h = Hand::new(what, size, plain());
            // (the game is in front again, and its map with it, as `maps_now` finds it then)
            for _ in 0..3 {
                (h.feed.sheets[0].maps, h.feed.maps_at) = (vec![map], Some(Instant::now()));
                h.turn(vec![]);
            }
            let stood = h.frame();
            (h.feed.sheets[0].maps, h.feed.maps_at) = (vec![map], Some(Instant::now()));
            assert!(h.turn(vec![Mouse::Right]).is_none());
            let comes = message(what, &h.wanted, size, &[map]);
            let d = off(stood, comes);
            println!("{what:?}, the map at {map:?}: the sample at {}, the message then at {}", say(stood), say(comes));
            if d.0.abs() > 3.0 || d.1.abs() > 3.0 {
                wrong.push(format!("{what:?}, the map at {map:?}: the sample stood {:.0}, {:.0} from where the message comes up", d.0, d.1));
            }
        }
    }
    faults(wrong);
}

/// What the sample's window covers past the game's picture (pixels at each edge) when it stands at the edges.
#[test]
fn the_samples_window_stays_on_the_games_picture() {
    let mut wrong = vec![];
    for size in [(1920, 1080), (3840, 2160)] {
        for what in What::ALL {
            for (name, dx, dy) in [("upper left", -9000, -9000), ("lower right", 9000, 9000)] {
                let mut h = Hand::new(what, size, plain());
                let (x, y) = h.middle();
                h.turn(vec![Mouse::Down(x, y)]);
                h.turn(vec![Mouse::Move(x + dx, y + dy)]);
                h.turn(vec![Mouse::Up]);
                let (m, p) = (h.m(), h.p());
                let d = m.drawing.as_ref().unwrap();
                // (as the turn shows it)
                let (rgba, part, to) = cut(Drawing { rgba: d.rgba.clone(), ..*d }, m.there(d, &p), size);
                let d = Drawing { rgba, size: part, ..*d };
                let past = [-to.0, -to.1, to.0 + d.size.0 as i32 - size.0, to.1 + d.size.1 as i32 - size.1];
                // (how much of that is painted, and how strongly at the most)
                let (mut n, mut most) = (0, 0);
                for (i, c) in d.rgba.chunks_exact(4).enumerate().filter(|(_, c)| c[3] > 0) {
                    let (x, y) = (to.0 + (i % d.size.0) as i32, to.1 + (i / d.size.0) as i32);
                    if x < 0 || y < 0 || x >= size.0 || y >= size.1 {
                        (n, most) = (n + 1, most.max(c[3]));
                    }
                }
                if past.iter().any(|v| *v > 0) {
                    wrong.push(format!("{size:?} {what:?} at the {name}: past the left {}, top {}, right {}, foot {} px; {n} painted pixels there, the strongest {most} of 255", past[0].max(0), past[1].max(0), past[2].max(0), past[3].max(0)));
                }
            }
        }
    }
    faults(wrong);
}

/// The lower right corner pulled at the first place: its upper left corner stays where it was, beside the map.
#[test]
fn the_lower_right_corner_does_not_take_it_from_the_map() {
    let size = (3840, 2160);
    for what in What::ALL {
        let mut h = Hand::new(what, size, plain());
        let was = h.frame();
        h.turn(vec![Mouse::Down(was[2] as i32, was[3] as i32)]);
        h.turn(vec![Mouse::Move(was[2] as i32 + 120, was[3] as i32 + 70)]);
        h.turn(vec![Mouse::Up]);
        h.rest();
        let is = h.frame();
        h.turn(vec![Mouse::Right]);
        println!("{what:?}: {} to {} at {} %; kept: {:?}", say(was), say(is), h.wanted.sizes[what as usize], h.wanted.at(what));
        assert!(off(was, is).0.abs() <= 1.0 && off(was, is).1.abs() <= 1.0);
        // (the map is moved or made larger later: does it still stand beside it?)
        let map = (40, 700, 1280, 1280);
        let comes = message(what, &h.wanted, size, &[map]);
        println!("   with a map at {map:?} later: {}", say(comes));
    }
}

/// The largest the sample's window gets is what its room was made for (else a new picture on the card is made at each step).
#[test]
fn the_sample_fits_the_room_made_for_it() {
    let mut wrong = vec![];
    for size in PICTURES {
        let p = Place::of(size.0, size.1);
        let room = room(&p, &What::ALL, [*SIZES.end(); 3]);
        for what in What::ALL {
            for percent in [50, 100, 150, 180, 190, 195, 200] {
                let mut m = Moving { size: percent, ..Moving::new(what) };
                m.draw(&p);
                let d = m.drawing.unwrap();
                if d.size.0 > room.0 || d.size.1 > room.1 {
                    wrong.push(format!("{size:?} {what:?} at {percent}: {:?}, the room {room:?}", d.size));
                }
            }
        }
    }
    faults(wrong);
}

/// A notch of the wheel with the mouse on the part of the sample's window that is right of its frame, or under it: it grows
/// from its corner and does not leap to the mouse.
#[test]
fn the_wheel_beside_the_frame_does_not_move_it() {
    let mut wrong = vec![];
    for size in [(1920, 1080), (3840, 2160)] {
        for what in What::ALL {
            for by in [1.0, -1.0] {
                let mut w = plain();
                put(&mut w, what, Some((0.3, 0.3)));
                let mut h = Hand::new(what, size, w);
                let (m, p) = (h.m(), h.p());
                let d = m.drawing.as_ref().unwrap();
                // (the last column of its window, half way down)
                let right = d.at.0 + (m.at.0 - p.left).round() as i32 + d.size.0 as i32 - 2;
                let was = h.frame();
                h.turn(vec![Mouse::Wheel(by, right, h.middle().1)]);
                let is = h.frame();
                let d = off(is, was);
                println!("{size:?} {what:?}, a notch of {by} with the mouse {:.0} px right of the frame: moved by {:.0}, {:.0}", f64::from(right) - was[2], d.0, d.1);
                if by > 0.0 && d.0.abs() > 3.0 {
                    wrong.push(format!("{size:?} {what:?}: {:.0} px to the side while it grows", d.0));
                }
            }
        }
    }
    faults(wrong);
}

/// Numbers that look thrown, the same each time.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[((self.next() * of.len() as f64) as usize).min(of.len() - 1)]
    }

    fn chance(&mut self, p: f64) -> bool {
        self.next() < p
    }

    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

/// Thousands of players who press, pull, drag, turn the wheel, use the slider, leave and come back in any order (`ATTACK_N`):
/// the frame stays on the picture; nothing moves by itself; the corner that is to stay stays; what is dragged follows the
/// mouse; and what was dragged comes up where it stood.
#[test]
fn any_order_of_things() {
    let n: u64 = std::env::var("ATTACK_N").ok().and_then(|n| n.parse().ok()).unwrap_or(300);
    let only: Option<u64> = std::env::var("ATTACK_ONLY").ok().and_then(|n| n.parse().ok());
    let mut wrong: std::collections::BTreeMap<&str, (u32, String)> = Default::default();
    let mut turns = 0u64;
    for seed in only.map_or(1..n + 1, |s| s..s + 1) {
        let mut d = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        (0..5).for_each(|_| { d.next(); });
        let size = d.one(&[(1024, 768), (1280, 720), (1280, 1024), (1024, 576), (1920, 1080), (1920, 1200), (3440, 1440)]);
        let what = d.one(&What::ALL);
        let mut w = plain();
        if d.chance(0.6) {
            put(&mut w, what, Some((d.within(-0.1, 1.0), d.within(-0.1, 1.0))));
        }
        w.sizes[what as usize] = d.one(&[50, 73, 100, 100, 131, 200]);
        let mut h = Hand::new(what, size, w);
        let mut told: Vec<String> = vec![format!("{size:?} {what:?} {:?} at {}: {}", h.wanted.at(what), h.wanted.sizes[what as usize], say(h.frame()))];
        let mut bad = |what: &'static str, told: &[String], more: String| {
            let e = wrong.entry(what).or_insert((0, String::new()));
            e.0 += 1;
            if e.1.is_empty() || told.len() < e.1.lines().count() {
                e.1 = format!("seed {seed}: {more}\n      {}", told.join("\n      "));
            }
        };
        // what the hand has: nothing, the sample (where from), or a corner (which stays)
        #[derive(Clone, Copy, Debug)]
        enum Has {
            Nothing,
            All { mouse: (i32, i32), stood: [f64; 4] },
            Corner { stays: (f64, f64), right: bool, under: bool },
        }
        let (mut has, mut at) = (Has::Nothing, h.middle());
        let (mut dragged, mut by_page) = (false, false);
        for _ in 0..40 {
            turns += 1;
            let was = h.frame();
            let size_was = h.m().size;
            let near = |a: [f64; 4], b: [f64; 4], d: f64| a.iter().zip(&b).all(|(a, b)| (a - b).abs() <= d);
            match has {
                Has::Nothing => match (d.next() * 10.0) as u32 {
                    0 => {
                        h.turn(vec![]);
                        told.push(format!("nothing: {} at {}", say(h.frame()), h.m().size));
                        if !near(h.frame(), was, 0.01) || h.m().size != size_was {
                            bad("moves by itself", &told, format!("{} was {}", say(h.frame()), say(was)));
                        }
                    }
                    1 | 2 => {
                        let c = (d.chance(0.5), d.chance(0.5));
                        let inside = |v: f64, right: bool| if right { v - 1.0 } else { v + 1.0 };
                        at = (inside(if c.0 { was[2] } else { was[0] }, c.0).round() as i32, inside(if c.1 { was[3] } else { was[1] }, c.1).round() as i32);
                        h.turn(vec![Mouse::Up, Mouse::Move(at.0, at.1), Mouse::Down(at.0, at.1)]);
                        told.push(format!("takes the corner {c:?} at {at:?}: {} at {}", say(h.frame()), h.m().size));
                        if !near(h.frame(), was, 0.01) || h.m().size != size_was {
                            bad("moves when it is taken hold of", &told, format!("{} was {}", say(h.frame()), say(was)));
                        }
                        let stays = (if c.0 { was[0] } else { was[2] }, if c.1 { was[1] } else { was[3] });
                        has = Has::Corner { stays, right: c.0, under: c.1 };
                        if h.m().grip.is_none_or(|g| (g.right, g.under) != c) {
                            bad("a corner that is not one", &told, format!("{:?}", h.m().grip));
                            has = Has::Nothing;
                            h.turn(vec![Mouse::Up]);
                        }
                    }
                    3 | 4 => {
                        at = h.middle();
                        h.turn(vec![Mouse::Up, Mouse::Move(at.0, at.1), Mouse::Down(at.0, at.1)]);
                        told.push(format!("takes the middle at {at:?}: {} at {}", say(h.frame()), h.m().size));
                        if h.m().held.is_none() || !near(h.frame(), was, 0.01) {
                            bad("the middle does not move it", &told, format!("{} was {}", say(h.frame()), say(was)));
                        }
                        has = Has::All { mouse: at, stood: was };
                    }
                    5 => {
                        at = (d.within(was[0], was[2]) as i32, d.within(was[1], was[3]) as i32);
                        let by = d.one(&[1.0, -1.0, 2.0, -3.0, 0.25]);
                        let before = h.m().at;
                        h.turn(vec![Mouse::Wheel(by, at.0, at.1)]);
                        told.push(format!("wheel {by} at {at:?}: {} at {}", say(h.frame()), h.m().size));
                        dragged |= h.m().at != before && h.m().dragged;
                    }
                    6 => {
                        let to = d.one(&[50, 60, 80, 100, 120, 160, 200]);
                        h.rest();
                        let before = (h.m().stood, h.m().first && !h.m().dragged);
                        h.wanted.sizes[what as usize] = to;
                        h.turn(vec![]);
                        by_page = true;
                        told.push(format!("the page says {to}: {} at {}", say(h.frame()), h.m().size));
                        let p = h.p();
                        let seen = h.m().seen(&p);
                        let should = if before.1 { h.m().at } else { held_on(before.0, seen, h.size) };
                        if h.m().size != to {
                            bad("the page's size is not taken", &told, format!("{} for {to}", h.m().size));
                        }
                        if (h.m().at.0 - should.0).abs() > 0.01 || (h.m().at.1 - should.1).abs() > 0.01 {
                            bad("moves with the page's size", &told, format!("{:?}, should be {should:?}", h.m().at));
                        }
                    }
                    7 => {
                        h.rest();
                        told.push(format!("rests: {} at {}", say(h.frame()), h.m().size));
                        if !near(h.frame(), was, 0.01) || h.m().size != size_was || h.wanted.sizes[what as usize] != size_was {
                            bad("not kept as it rests", &told, format!("{} was {}, kept {:?}", say(h.frame()), say(was), h.wanted.sizes));
                        }
                    }
                    8 => {
                        for i in 0..3 {
                            h.turn_as(false, if i == 1 { vec![Mouse::Up] } else { vec![] });
                        }
                        h.turn(vec![]);
                        told.push(format!("away and back: {} at {}", say(h.frame()), h.m().size));
                        if !near(h.frame(), was, 0.01) {
                            bad("moves while the game is away", &told, format!("{} was {}", say(h.frame()), say(was)));
                        }
                    }
                    _ => {
                        if d.chance(0.3) {
                            h.size = d.one(&[(1280, 720), (1024, 768), (1920, 1080), (2560, 1080)]);
                            h.turn(vec![]);
                            told.push(format!("the picture is {:?} now: {} at {}", h.size, say(h.frame()), h.m().size));
                        }
                    }
                },
                // (the game's picture gets another size while the player has hold of it: let go, though the button is down)
                Has::All { .. } | Has::Corner { .. } if d.chance(0.05) => {
                    h.size = d.one(&[(1280, 720), (1024, 768), (1920, 1080), (2560, 1080)].into_iter().filter(|s| *s != h.size).collect::<Vec<_>>());
                    h.turn(vec![Mouse::Move(at.0 + 30, at.1 - 20)]);
                    let is = h.frame();
                    told.push(format!("the picture is {:?} now, with the button down: {} at {}", h.size, say(is), h.m().size));
                    for i in 1..3 {
                        h.turn(vec![Mouse::Move(at.0 + 90 * i, at.1 - 50 * i)]);
                    }
                    if !near(h.frame(), is, 0.01) || h.m().size != size_was {
                        bad("sticks to the mouse in a picture of another size", &told, format!("{} was {}", say(h.frame()), say(is)));
                    }
                    h.turn(vec![Mouse::Up]);
                    has = Has::Nothing;
                }
                Has::All { mouse, stood } => {
                    if d.chance(0.3) {
                        h.turn(vec![Mouse::Up]);
                        told.push(format!("lets go: {}", say(h.frame())));
                        has = Has::Nothing;
                        if !near(h.frame(), was, 0.01) {
                            bad("moves as it is let go", &told, format!("{} was {}", say(h.frame()), say(was)));
                        }
                        continue;
                    }
                    let by = d.one(&[4.0, 60.0, 900.0]);
                    at = (at.0 + d.within(-by, by) as i32, at.1 + d.within(-by, by) as i32);
                    let moves = if d.chance(0.3) { vec![Mouse::Move(at.0 + 7, at.1 - 9), Mouse::Move(at.0, at.1)] } else { vec![Mouse::Move(at.0, at.1)] };
                    h.turn(moves);
                    dragged = true;
                    let (wide, high) = (stood[2] - stood[0], stood[3] - stood[1]);
                    let should = ((stood[0] + f64::from(at.0 - mouse.0)).min(f64::from(h.size.0) - wide).max(0.0), (stood[1] + f64::from(at.1 - mouse.1)).min(f64::from(h.size.1) - high).max(0.0));
                    told.push(format!("drags to {at:?}: {}", say(h.frame())));
                    let is = h.frame();
                    if (is[0] - should.0).abs() > 1.0 || (is[1] - should.1).abs() > 1.0 || h.m().size != size_was {
                        bad("does not follow the mouse", &told, format!("{} should be at {should:?}", say(is)));
                    }
                }
                Has::Corner { stays, right, under } => {
                    if d.chance(0.25) {
                        h.turn(vec![Mouse::Up]);
                        told.push(format!("lets go: {} at {}", say(h.frame()), h.m().size));
                        has = Has::Nothing;
                        // (never moved: it goes to its first place at this size)
                        if !near(h.frame(), was, if h.m().first && !h.m().dragged { 40.0 } else { 0.01 }) || h.m().size != size_was {
                            bad("moves as it is let go", &told, format!("{} was {}", say(h.frame()), say(was)));
                        }
                        continue;
                    }
                    let by = d.one(&[3.0, 40.0, 700.0]);
                    at = (at.0 + d.within(-by, by) as i32, at.1 + d.within(-by, by) as i32);
                    h.turn(vec![Mouse::Move(at.0, at.1)]);
                    dragged |= h.m().dragged;
                    let is = h.frame();
                    told.push(format!("pulls to {at:?}: {} at {}", say(is), h.m().size));
                    let there = (if right { is[0] } else { is[2] }, if under { is[1] } else { is[3] });
                    let d = (there.0 - stays.0).abs().max((there.1 - stays.1).abs());
                    // (drawn in whole pixels: the place and the frame are each rounded)
                    if d > 1.6 {
                        bad(if d > 4.0 { "the corner that stays moves far" } else { "the corner that stays moves by 1 to 4 px" }, &told, format!("{there:?} stood at {stays:?}"));
                    }
                }
            }
            let f = h.frame();
            if f[0] < -1.0 || f[1] < -1.0 || f[2] > f64::from(h.size.0) + 1.0 || f[3] > f64::from(h.size.1) + 1.0 {
                bad("not on the picture", &told, say(f));
            }
        }
        h.turn(vec![Mouse::Up]);
        h.rest();
        let (stood, there) = (h.frame(), h.m().size);
        h.turn(vec![Mouse::Right]);
        let comes = h.message(what);
        told.push(format!("done: {} at {there}; the message: {} at {}, kept {:?}", say(stood), say(comes), h.wanted.sizes[what as usize], h.wanted.at(what)));
        let d = off(stood, comes);
        if h.wanted.sizes[what as usize] != there {
            bad("another size is kept", &told, format!("{} was {there}", h.wanted.sizes[what as usize]));
        }
        if d.0.abs() > 3.0 || d.1.abs() > 3.0 {
            bad(if dragged { "dragged, and comes up elsewhere" } else if by_page { "resized only, and comes up elsewhere" } else { "comes up elsewhere" }, &told, format!("{:.0}, {:.0} from where the sample stood", d.0, d.1));
        }
    }
    println!("{turns} turns");
    for (what, (n, first)) in &wrong {
        println!("  WRONG {n} times: {what}: {first}");
    }
    assert!(wrong.is_empty());
}

/// A corner pulled to the picture's edge, and the mouse going on along it: the sample is as large as there is room for and
/// stands still there. From many places and sizes: how often it does not, and how far the corner that is to stay goes
/// (`EDGE_N` pulls at each size of the picture).
#[test]
fn at_the_edge_from_anywhere() {
    let n: u64 = std::env::var("EDGE_N").ok().and_then(|n| n.parse().ok()).unwrap_or(60);
    let mut all_wrong = 0;
    for size in [(1024, 768), (1280, 720), (1280, 1024), (1920, 1080), (1920, 1200), (3440, 1440), (3840, 2160)] {
        for what in What::ALL {
            let (mut restless, mut off, mut most_off, mut worst) = (0, 0, 0f64, (0, String::new()));
            for seed in 0..n {
                let mut d = Dice((seed + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                (0..5).for_each(|_| { d.next(); });
                let mut w = plain();
                put(&mut w, what, Some((d.within(0.4, 0.8), d.within(0.3, 0.6))));
                w.sizes[what as usize] = d.within(55.0, 120.0) as u32;
                let mut h = Hand::new(what, size, w);
                let f = h.frame();
                h.turn(vec![Mouse::Down(f[2] as i32 - 1, f[3] as i32 - 1)]);
                let mut sizes = vec![];
                let mut most = 0f64;
                for i in 0..30 {
                    // (the mouse at the screen's right edge, down there and moving on by a pixel)
                    h.turn(vec![Mouse::Move(size.0 - 1, (f[3] as i32 + size.1 / 4 + i).min(size.1 - 1))]);
                    let g = h.frame();
                    most = most.max((g[0] - f[0]).abs()).max((g[1] - f[1]).abs());
                    sizes.push(h.m().size);
                }
                let back = sizes[3..].windows(2).filter(|w| w[1] < w[0]).count();
                if back > 0 {
                    restless += 1;
                }
                if most > 1.5 {
                    off += 1;
                }
                most_off = most_off.max(most);
                if back > worst.0 {
                    worst = (back, format!("{:?} from {:?} at {}: {:?}", h.wanted.at(what), say(f), h.wanted.sizes[what as usize], &sizes[..20]));
                }
            }
            if restless + off > 0 {
                println!("{size:?} {what:?}: of {n} pulls to the edge {restless} do not come to rest; in {off} the corner that stays goes more than 1.5 px, {most_off:.1} at the most; the worst: {}", worst.1);
            }
            all_wrong += restless + off;
        }
    }
    assert_eq!(all_wrong, 0);
}

/// The corner that stays, as it is drawn: in one place on the screen, to the pixel, while the other is pulled in and out.
#[test]
fn the_corner_that_stays_is_drawn_in_one_place() {
    let mut wrong = vec![];
    for size in [(1024, 768), (1280, 720), (1920, 1080), (3440, 1440), (3840, 2160)] {
        for what in What::ALL {
            for (name, right, under) in [("lower right", true, true), ("upper left", false, false)] {
                let mut w = plain();
                put(&mut w, what, Some((0.41, 0.43)));
                let mut h = Hand::new(what, size, w);
                let f = h.frame();
                let (x, y) = (if right { f[2] - 1.0 } else { f[0] + 1.0 }, if under { f[3] - 1.0 } else { f[1] + 1.0 });
                h.turn(vec![Mouse::Down(x as i32, y as i32)]);
                let (mut places, mut changes, mut turns) = (std::collections::BTreeMap::<(i32, i32), u32>::new(), 0, 0);
                let mut last = None;
                for n in 0..120 {
                    let out = if right { n } else { -n };
                    h.turn(vec![Mouse::Move(x as i32 + out, y as i32 + out / 3)]);
                    let (m, p) = (h.m(), h.p());
                    let d = m.drawing.as_ref().unwrap();
                    // (as `move_turn` and `framed` put them: each to the nearest pixel by itself)
                    let at = ((m.at.0 - p.left).round() as i32, (m.at.1 - p.top).round() as i32);
                    let edge = |v: f64| v.round() as i32;
                    let there = (at.0 + if right { edge(d.seen.0) } else { edge(d.seen.2) }, at.1 + if under { edge(d.seen.1) } else { edge(d.seen.3) });
                    *places.entry(there).or_default() += 1;
                    changes += u32::from(last.is_some_and(|l| l != there));
                    turns += 1;
                    last = Some(there);
                }
                if places.len() > 1 {
                    wrong.push(format!("{size:?} {what:?}, the {name} corner pulled by 120 px: the one that stays is drawn at {:?}, and changes {changes} times in {turns} turns", places));
                }
            }
        }
    }
    faults(wrong);
}
