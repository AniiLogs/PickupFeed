//! What is shown stands still, and moves evenly, at every size and right at the picture's edges: by what comes to the window,
//! pixel by pixel. And what all of that costs (by hand).

use super::*;

const SIZES_TRIED: [f64; 9] = [0.5, 0.6, 0.65, 0.8, 1.0, 1.25, 1.3, 1.5, 2.0];

/// Where the player's sample is kept that was dragged as far as it goes there.
fn dragged_to(what: What, by: f64, to: (f64, f64), p: &Place, size: (i32, i32)) -> (f64, f64) {
    let mut m = Moving { size: (by * 100.0).round() as u32, ..Moving::new(what) };
    m.draw(p);
    let at = held_on(to, m.seen(p), size);
    let kept = |v: f64, of: i32| (v / f64::from(of) * 1e4).round() / 1e4;
    corner(what, Some((kept(at.0, size.0), kept(at.1, size.1))), p, size, &[], by)
}

/// What is on the game's picture now of one of them that was put there.
struct Seen {
    what: What,
    by: f64,
    place: (f64, f64),
    sheet: Sheet,
    up: bool,
}

impl Seen {
    fn new(what: What, by: f64, to: (f64, f64), p: &Place, size: (i32, i32)) -> Seen {
        Seen { what, by, place: dragged_to(what, by, to, p, size), sheet: Sheet::default(), up: false }
    }

    /// As `Feed::turn` puts it on the window.
    fn now(&mut self, feed: &mut Feed, p: &Place, size: (i32, i32)) -> Option<Shot> {
        std::mem::swap(&mut feed.sheets[0], &mut self.sheet);
        let all = feed.laid(0, (self.what, self.place), self.by, p, size, !self.up);
        std::mem::swap(&mut feed.sheets[0], &mut self.sheet);
        self.up = all.is_some();
        all.map(|(rgba, size, at)| Shot { rgba, size, at })
    }
}

/// Pixels with their corner on the game's picture.
struct Shot {
    rgba: Vec<u8>,
    size: (usize, usize),
    at: (i32, i32),
}

impl Shot {
    /// The pixels of a box of the game's picture (left, top, right, foot), nothing where nothing is drawn.
    fn of(&self, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> Vec<u8> {
        let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4).max(0) as usize);
        for y in y0..y1 {
            for x in x0..x1 {
                let (a, b) = (x - self.at.0, y - self.at.1);
                let there = a >= 0 && b >= 0 && (a as usize) < self.size.0 && (b as usize) < self.size.1;
                out.extend_from_slice(if there { &self.rgba[(b as usize * self.size.0 + a as usize) * 4..][..4] } else { &[0; 4] });
            }
        }
        out
    }

    /// From which line of the game's picture to which this column is covered, from top to foot.
    fn bars(&self, column: i32) -> Vec<(i32, i32)> {
        let c = (column - self.at.0).clamp(0, self.size.0 as i32 - 1) as usize;
        let on = |l: usize| self.rgba[(l * self.size.0 + c) * 4 + 3] > 190;
        let (mut all, mut from) = (vec![], None);
        for l in 0..=self.size.1 {
            match (l < self.size.1 && on(l), from) {
                (true, None) => from = Some(l),
                (false, Some(f)) => {
                    all.push((self.at.1 + f as i32, self.at.1 + l as i32));
                    from = None;
                }
                _ => {}
            }
        }
        all
    }
}

/// How many bytes of one are not as in the other, and by how much at the most.
fn differ(a: &[u8], b: &[u8]) -> (usize, u8) {
    a.iter().zip(b).fold((0, 0), |(n, most), (a, b)| (n + usize::from(a != b), most.max(a.abs_diff(*b))))
}

/// The rows of a made-up play, at every step in which something changed (the time; none of them there any more: false).
fn follow(size: (i32, i32), pickups: &[Pickup], until: u64, mut each: impl FnMut(u64, &mut Feed, &Place, bool)) {
    let p = Place::of(size.0, size.1);
    let (_, world, pan) = grounds(p.k).swap_remove(0);
    let app = std::rc::Rc::new(RefCell::new(App {
        t: 0, p, pickups: pickups.to_vec(), game: game(pickups, NO_CARDS, until + 100), said: vec![], world, pan, gaps: vec![], asked: None, every: 200, served: None, handed: None, last: None, taken: 0, under: None,
    }));
    let mut feed = Feed::with(None, Window::none());
    feed.reader.made_up = Some(app.clone());
    feed.resized(size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
    let on = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let (mut due, mut step) = (0, 0);
    for t in (0..until).step_by(2) {
        app.borrow_mut().t = t;
        let now = t0 + Duration::from_millis(t);
        if t >= due {
            due = t + (feed.look(on, (0, 0, size.0, size.1), &BOTH, now).as_millis() as u64).max(2);
        }
        if t >= step {
            step = t + 16;
            if feed.ease(now) {
                let there = !feed.on_screen.is_empty();
                each(t, &mut feed, &p, there);
            }
        }
    }
}

/// Four rows at the foot of the picture, where there is room for three. The fourth pushes the others up: evenly, never back.
/// Then the first goes, and in the list the others go up its place, while the list comes down as much: on the screen not a pixel
/// of them changes, as long as they are the same rows (they are lifted anew as they move in the game).
fn rows_at_the_foot(size: (i32, i32)) {
    struct Told {
        tops: Vec<(u64, i32)>,
        bars: Vec<(i32, i32)>,
        was: Option<(Vec<Rc<Lifted>>, Vec<u8>)>,
        same: u32,
        other: u32,
        most: u8,
        anew: u32,
    }
    let four: Vec<Pickup> = [(0, 3, 300, 3000), (1, 4, 700, 5000), (2, 2, 1100, 5000), (3, 1, 1500, 5000)].map(|(n, q, c, s)| pickup(n, q, c, s)).to_vec();
    let p = Place::of(size.0, size.1);
    let to = (500.0 / 3840.0 * f64::from(size.0), 9e9);
    let mut all: Vec<(Seen, Told)> = SIZES_TRIED.iter().map(|by| (Seen::new(What::Rows, *by, to, &p, size), Told { tops: vec![], bars: vec![], was: None, same: 0, other: 0, most: 0, anew: 0 })).collect();
    follow(size, &four, 4300, |t, feed, p, there| {
        for (seen, told) in &mut all {
            let Some(shot) = seen.now(feed, p, size) else { continue };
            assert!(there);
            let (by, x) = (seen.by, seen.place.0.round() as i32);
            // (the bars, 24 units from the rows' left edge, that are there for the most part)
            let (tall, place) = (72.0 * p.k * by, 136.0 * p.k * by);
            let bars: Vec<(i32, i32)> = shot.bars(x + (24.0 * p.k * by) as i32).into_iter().filter(|b| f64::from(b.1 - b.0) > 0.8 * tall).collect();
            if t < 2700 {
                told.tops.extend(bars.first().map(|b| (t, b.0)));
                // (as the other three stand once all four are there)
                if bars.len() == 4 {
                    told.bars = bars[1..].to_vec();
                }
                continue;
            }
            // (the last three rows, without the shadow that the first has over the second)
            let part = shot.of((x, size.1 - (2.0 * place + 90.0 * p.k * by) as i32, x + (900.0 * p.k * by) as i32, size.1));
            let rows: Vec<Rc<Lifted>> = feed.on_screen.from().into_iter().rev().take(3).collect();
            if let Some((was, pixels)) = &told.was {
                if was.iter().zip(&rows).all(|(a, b)| Rc::ptr_eq(a, b)) {
                    let d = differ(pixels, &part);
                    told.same += 1;
                    (told.other, told.most) = (told.other + u32::from(d.1 > 2), told.most.max(d.1));
                } else {
                    told.anew += 1;
                }
            }
            told.was = Some((rows, part));
            let still = |b: &(i32, i32)| bars.iter().any(|a| (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1);
            assert!(told.bars.iter().all(still), "{size:?} at {by}, {t} ms: bars at {bars:?}, before that at {:?}", told.bars);
        }
    });
    let mut wrong = 0;
    for (seen, told) in &all {
        let steps: Vec<i32> = told.tops.windows(2).map(|w| w[1].1 - w[0].1).collect();
        let (up, back, most) = (f64::from(told.tops[0].1 - told.tops[told.tops.len() - 1].1), steps.iter().filter(|s| **s > 1).count(), steps.iter().map(|s| s.abs()).max().unwrap_or(0));
        let place = 136.0 * p.k * seen.by;
        println!(
            "{size:?} at {}: as rows come the first goes up {up} px ({:.2} places), {most} px at a time at the most, {back} times back; as the first goes {} drawings of the same rows, {} of them other than the one before ({} levels at the most), {} times a row lifted anew",
            seen.by, up / place, told.same, told.other, told.most, told.anew
        );
        wrong += usize::from(back > 0 || f64::from(most) > 0.35 * place + 1.0 || (up - place).abs() > 0.1 * place + 1.0 || told.same < 10 || told.other > 0 || told.bars.is_empty());
    }
    assert_eq!(wrong, 0);
}

#[test]
fn rows_at_the_foot_stand_to_the_pixel_at_4k() {
    rows_at_the_foot((3840, 2160));
}

#[test]
fn rows_at_the_foot_stand_to_the_pixel_at_1080p() {
    rows_at_the_foot((1920, 1080));
}

#[test]
fn rows_at_the_foot_stand_to_the_pixel_at_odd_sizes() {
    rows_at_the_foot((1366, 768));
    rows_at_the_foot((2560, 1440));
}

/// Catches or messages at the foot of the picture, the first of them goes and the others go up its place: on the screen their
/// plates stand where they stood, and not a pixel of one changes that is still the same picture. The sample stood as low as
/// they do, with hints under them or without.
#[test]
fn catches_and_messages_at_the_foot_stand_still() {
    let start = Instant::now();
    let mut wrong = 0;
    for size in [(3840, 2160), (1920, 1080), (1366, 768)] {
        let p = Place::of(size.0, size.1);
        for by in SIZES_TRIED {
            for (what, many) in [(What::Catch, 3), (What::Others, 2)] {
                for hints in [false, true] {
                    let mut seen = Seen::new(what, by, (500.0 / 3840.0 * f64::from(size.0), 9e9), &p, size);
                    // (the panel of the sample is about as tall as three cards: lower than it can be dragged, two reach the foot too)
                    seen.place.1 += if what == What::Catch { 256.0 * p.k * by } else { 0.0 };
                    let mut feed = Feed::with(None, Window::none());
                    // (`gone`: how many have gone already; each keeps its number)
                    let found = |feed: &mut Feed, gone: usize, after: u64| {
                        let now = start + Duration::from_millis(after);
                        let last = many - 1;
                        match what {
                            What::Catch => feed.on_card.found(&(gone..many).map(|n| Rc::new(Card::blank(&p, cards::Kind::Single, n - gone, hints && n == last, n as u32 + 1))).collect::<Vec<_>>(), &p, now),
                            _ => feed.on_notice.found(&(gone..many).map(|n| Rc::new(Notice::blank(&p, n - gone, hints && n == last, n as u32 + 1))).collect::<Vec<_>>(), now),
                        }
                    };
                    let step = |feed: &mut Feed| match what {
                        What::Catch => feed.on_card.step(0.016, 0.05),
                        _ => feed.on_notice.step(0.016, 0.05),
                    };
                    found(&mut feed, 0, 0);
                    (0..60).for_each(|_| { step(&mut feed); });
                    let column = seen.place.0 as i32 + (400.0 * p.k * by) as i32;
                    let before = seen.now(&mut feed, &p, size).unwrap().bars(column);
                    found(&mut feed, 1, 50);
                    found(&mut feed, 1, 100);
                    let (mut tops, mut was, mut other) = (vec![], None::<Vec<u8>>, 0);
                    let last = *before.last().unwrap();
                    for n in 0..60 {
                        if !step(&mut feed) {
                            continue;
                        }
                        let Some(shot) = seen.now(&mut feed, &p, size) else { continue };
                        let bars = shot.bars(column);
                        tops.push(bars.iter().map(|b| b.0).min_by_key(|b| (b - last.0).abs()).unwrap_or(-1));
                        // (the last one's plate, and what is under it; without the edge over it, where the first may still show)
                        let part = shot.of((seen.place.0 as i32, last.0 + 2, seen.place.0 as i32 + (600.0 * p.k * by) as i32, size.1));
                        other += was.as_ref().map_or(0, |w| u32::from(differ(w, &part).1 > 2 && n > 0));
                        was = Some(part);
                    }
                    let (lo, hi) = (tops.iter().min().unwrap(), tops.iter().max().unwrap());
                    // (where each one is in the game is read to the whole pixel: at twice the size that can be two, once)
                    let off = 1 + by.ceil() as i32;
                    let bad = (lo - last.0).abs() > off || (hi - last.0).abs() > off || tops.len() < 8 || other > 0;
                    if bad || by == 1.3 {
                        println!("{size:?} {what:?} at {by}, hints {hints}: the last one's plate began at {}, then at {lo} to {hi} in {} drawings, {other} of them other than the one before", last.0, tops.len());
                    }
                    wrong += usize::from(bad);
                }
            }
        }
    }
    assert_eq!(wrong, 0);
}

/// Far from every screen: the window is there, and nobody sees it.
const FAR: (i32, i32) = (-31000, -31000);

/// The middle one, one of twenty, the most.
fn parts(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let at = |s: f64| v.get((v.len().saturating_sub(1) as f64 * s) as usize).copied().unwrap_or(0.0);
    format!("{:.1} / {:.1} / {:.1}", at(0.5), at(0.95), at(1.0))
}

/// By hand: a run of pickups at 4K with the feed's own loop, in a time that is as long as its work really takes (the made-up
/// pictures' own making taken off): how often a drawing is made, and how much of a core that takes.
#[test]
#[ignore]
fn what_a_run_of_pickups_costs_by_hand() {
    let size = (3840, 2160);
    let p = Place::of(size.0, size.1);
    let run: Vec<Pickup> = (0..12).map(|n| pickup(n as usize, [4, 1, 3, 2, 3][n as usize % 5], 500 + 550 * n, 2300)).collect();
    let until = 9_000u64;
    let (_, world, pan) = grounds(p.k).swap_remove(0);
    for (n, by) in [100, 60, 100, 125, 150, 200].into_iter().enumerate() {
        let app = std::rc::Rc::new(RefCell::new(App {
            t: 0, p, pickups: run.clone(), game: game(&run, NO_CARDS, until + 3000), said: vec![], world: world.clone(), pan, gaps: vec![], asked: None, every: 200, served: None, handed: None, last: None, taken: 0, under: None,
        }));
        let mut feed = Feed::with(None, Window::none());
        feed.reader.made_up = Some(app.clone());
        feed.resized(size);
        let mut window = Window::new();
        let t0 = Instant::now();
        (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
        let on = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
        let (mut clock, mut drew, mut up) = (Duration::ZERO, Duration::ZERO, false);
        let (mut looks, mut draws, mut shows, mut steps, mut last) = (vec![], vec![], vec![], vec![], None::<Duration>);
        while clock < Duration::from_millis(until) {
            let began = clock;
            app.borrow_mut().t = clock.as_millis() as u64 / 2 * 2;
            if t0 + clock >= feed.next_look {
                PICTURED.set(Duration::ZERO);
                let real = Instant::now();
                let wait = feed.look(on, (0, 0, size.0, size.1), &BOTH, t0 + clock);
                let spent = real.elapsed().saturating_sub(PICTURED.get());
                looks.push(spent.as_secs_f64() * 1e3);
                clock += spent;
                feed.next_look = t0 + clock + wait;
            }
            let changed = feed.ease(t0 + clock);
            if feed.on_screen.is_empty() {
                window.hide();
                (last, up) = (None, false);
            } else if changed {
                if let Some(l) = last {
                    steps.push((clock - l).as_secs_f64() * 1e3);
                }
                last = Some(clock);
                let real = Instant::now();
                if let Some((rgba, wh, at)) = feed.laid(0, (What::Rows, (0.3 * f64::from(size.0), 0.3 * f64::from(size.1))), f64::from(by) / 100.0, &p, size, !up) {
                    let room = room(&p, ON[0], [by; 3]);
                    let stands = window_at(at, room, size);
                    let one = Instant::now();
                    window.show(&rgba, wh, ((at.0 - stands.0) as usize, (at.1 - stands.1) as usize), (FAR.0 + stands.0, FAR.1 + stands.1), room);
                    shows.push(one.elapsed().as_secs_f64() * 1e3);
                    up = true;
                }
                drew = real.elapsed();
                draws.push(drew.as_secs_f64() * 1e3);
                clock += drew;
            } else {
                last = None;
            }
            let step = Duration::from_millis(if drew > LONG_DRAW { SLOW_DRAW_MS } else { DRAW_MS });
            let until = if changed { (t0 + began + step).min(feed.next_look) } else { feed.next_look };
            clock = until.duration_since(t0).max(clock + Duration::from_millis(2));
        }
        window.hide();
        if n == 0 {
            continue; // (the first: warming up)
        }
        let (sum, all): (f64, f64) = (draws.iter().sum(), draws.iter().chain(&looks).sum());
        println!(
            "4K at {by} %, {} pickups in {} s: {} drawings, {:.0} ms of a core for each pickup, {:.0} % of a core with the looks; a drawing (in the middle / one in twenty / most) {} ms, showing it {} ms; from one step to the next {} ms; {} looks of {} ms",
            run.len(), until / 1000, draws.len(), sum / run.len() as f64, all / until as f64 * 100.0, parts(&mut draws), parts(&mut shows), parts(&mut steps), looks.len(), parts(&mut looks)
        );
    }
}

/// By hand: where the time goes in making the sample of the rows and of the catches at 4K, twice as large.
#[test]
#[ignore]
fn where_the_time_of_a_sample_goes_by_hand() {
    let p = Place { k: 1.6, ..Place::of(3840, 2160) };
    let tall = 56.0 * p.k;
    for _ in 0..3 {
        let t = Instant::now();
        let words = ["Hold Alt and drag me", "Pull a corner to resize me", "Right-click me when done"].map(|say| crate::words::cover(say, tall));
        let a = t.elapsed();
        let rows: Vec<Lifted> = words.iter().enumerate().map(|(i, w)| rows::sample(&p, i, [4, 3, 2][i], (&w.0, w.1, w.2))).collect();
        let b = t.elapsed();
        let lifted = rows::as_lifted(&rows);
        let c = t.elapsed();
        let d = rows::draw(&lifted, &p).unwrap();
        let e = t.elapsed();
        let size = d.size;
        framed(d, p.k);
        println!("rows {size:?}: words {:.1}, made {:.1}, lifted {:.1}, drawn {:.1}, framed {:.1} ms", a.as_secs_f64() * 1e3, (b - a).as_secs_f64() * 1e3, (c - b).as_secs_f64() * 1e3, (e - c).as_secs_f64() * 1e3, (t.elapsed() - e).as_secs_f64() * 1e3);
        let t = Instant::now();
        let [a, b] = ["Catches show here", "Alt + drag, corners: size, right-click: done"].map(|say| crate::words::cover_in(say, tall * 0.8, cards::SAMPLE_WORDS * p.k));
        let c = t.elapsed();
        let d = cards::sample(&p, [(&a.0, a.1, a.2), (&b.0, b.1, b.2)]);
        let e = t.elapsed();
        let size = d.size;
        framed(d, p.k);
        println!("catches {size:?}: words {:.1}, made {:.1}, framed {:.1} ms", c.as_secs_f64() * 1e3, (e - c).as_secs_f64() * 1e3, (t.elapsed() - e).as_secs_f64() * 1e3);
    }
}

/// By hand: what one step of pulling a corner costs: the sample made at its new size, in its frame, and put on the window.
#[test]
#[ignore]
fn what_a_step_of_pulling_costs_by_hand() {
    for size in [(3840, 2160), (1920, 1080)] {
        let p = Place::of(size.0, size.1);
        let mut window = Window::new();
        window.takes_mouse(true);
        for what in What::ALL {
            for by in [50, 100, 150, 200] {
                let mut m = Moving { size: by, ..Moving::new(what) };
                let (mut made, mut all) = (vec![], vec![]);
                for n in 0..14 {
                    // (each a little off the size before, as in a pull)
                    m.size = (by + n % 2).min(200);
                    let one = Instant::now();
                    m.draw(&p);
                    let two = Instant::now();
                    let d = m.drawing.as_ref().unwrap();
                    window.show(&d.rgba, d.size, (0, 0), (FAR.0 + n as i32, FAR.1), room(&p, &What::ALL, [*SIZES.end(); 3]));
                    if n > 1 {
                        made.push((two - one).as_secs_f64() * 1e3);
                        all.push(one.elapsed().as_secs_f64() * 1e3);
                    }
                }
                let of = parts(&mut all);
                println!("{size:?} {what:?} at {by} %: the sample made in {} ms, with showing it {of} ms: {:.0} pictures a second", parts(&mut made), 1000.0 / (all[all.len() / 2] + 2.0).max(16.0));
            }
        }
        window.hide();
    }
}
