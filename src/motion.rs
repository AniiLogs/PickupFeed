//! Whole plays with every way for things to come, to stay and to go (stage.rs): what the feed reads of the made-up game is
//! filmed once, and then shown in every combination.

use super::*;
use crate::stage::Way;
use std::collections::BTreeMap;

const SIZE: (i32, i32) = (1920, 1080);

/// What the game says at every step (16 ms) of a play, as the feed's own reading has it.
pub struct Film {
    size: (i32, i32),
    p: Place,
    all: Vec<[Vec<Told>; 3]>,
}

/// A play, filmed: `on` sets the made-up game's time.
pub fn film(size: (i32, i32), app: std::rc::Rc<RefCell<impl MadeUp + 'static>>, on: impl Fn(u64), until: u64) -> Film {
    let mut feed = Feed::with(None, Window::none());
    feed.reader.made_up = Some(app);
    feed.resized(size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look) = (t0, t0, t0);
    let game = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let (mut due, mut all) = (0, vec![]);
    for t in (0..until).step_by(2) {
        on(t);
        let now = t0 + Duration::from_millis(t);
        if t >= due {
            due = t + (feed.look(game, (0, 0, size.0, size.1), &BOTH, now).as_millis() as u64).max(2);
        }
        if t % 16 == 0 {
            feed.ease(now);
            let p = feed.places[feed.at];
            all.push([feed.on_screen.tells(&p), feed.on_card.tells(&p), feed.on_notice.tells(&p)]);
        }
    }
    Film { size, p: feed.places[feed.at], all }
}

fn app(size: (i32, i32), pickups: &[Pickup], said: &[Said], until: u64) -> std::rc::Rc<RefCell<App>> {
    app_on(1, size, pickups, said, until)
}

/// The same, over another ground (`grounds`).
fn app_on(ground: usize, size: (i32, i32), pickups: &[Pickup], said: &[Said], until: u64) -> std::rc::Rc<RefCell<App>> {
    let p = Place::of(size.0, size.1);
    let (_, world, pan) = grounds(p.k).swap_remove(ground);
    std::rc::Rc::new(RefCell::new(App {
        t: 0, p, pickups: pickups.to_vec(), game: game(pickups, NO_CARDS, until + 100), said: said.to_vec(), world, pan, gaps: vec![], asked: None, every: 200, served: None, handed: None, last: None, taken: 0, under: None,
    }))
}

fn filmed(size: (i32, i32), pickups: &[Pickup], said: &[Said], until: u64) -> Film {
    let app = app(size, pickups, said, until);
    film(size, app.clone(), |t| app.borrow_mut().t = t, until)
}

/// One copy as it was on the screen: from which step to which, for how many of them it stood there whole, and the farthest it
/// was from its place (its own width and height).
#[derive(Default)]
struct Life {
    from: usize,
    to: usize,
    whole: usize,
}

/// The film in one combination: every copy's life, with all that must hold at every step.
fn shown(film: &Film, what: What, motion: Motion, place: Option<(f64, f64)>, name: &str) -> BTreeMap<u32, Life> {
    let mut feed = Feed::with(None, Window::none());
    let mut wanted = Wanted { motion, ..BOTH };
    match what {
        What::Rows => wanted.rows_at = place,
        What::Catch => wanted.catch_at = place,
        What::Others => wanted.others_at = place,
    }
    let (t0, p) = (Instant::now(), film.p);
    (feed.stirred.0, feed.staged) = (t0, true);
    let mut lives = BTreeMap::<u32, Life>::new();
    let mut last: Vec<(u32, Bounds, f64, f32)> = vec![];
    let none = vec![];
    // (on after the film's end, with nothing said, until all is gone)
    for n in 0..film.all.len() + 1100 {
        let now = t0 + Duration::from_millis(16 * n as u64);
        let there = film.all.get(n).map_or(&none, |all| &all[what as usize]);
        feed.puts(what, there, true, &wanted, &p, film.size, now);
        let steps = feed.steps(&wanted, &p, film.size, now);
        let stage = &feed.stages[what as usize];
        let each = stage.each();
        let on: Vec<&(u32, Bounds, f64, f32)> = each.iter().filter(|c| c.2 > 0.0).collect();
        for c in &on {
            let life = lives.entry(c.0).or_insert(Life { from: n, to: n, whole: 0 });
            assert!(n <= life.to + 1, "{name}: {} came back at step {n}, {} after it had gone", c.0, n - life.to);
            life.to = n;
            life.whole += usize::from(c.2 >= 1.0);
        }
        // (in the order they came, and none over another once they stand)
        assert!(on.windows(2).all(|w| w[0].0 < w[1].0), "{name}: out of order at step {n}");
        // (a hint only while the game still takes the button, or for a moment after)
        for c in on.iter().filter(|c| c.3 > 0.0) {
            let own = (n.saturating_sub(8)..=n).any(|n| film.all.get(n).is_some_and(|all| all[what as usize].iter().any(|t| t.id == c.0 && t.hints.is_some())));
            assert!(own, "{name}: a hint at step {n} for what the game no longer has");
        }
        // (what is there moves on without a leap: no farther in a step than the fastest of its ways allows)
        for (c, was) in on.iter().filter_map(|c| Some((c, last.iter().find(|l| l.0 == c.0)?))) {
            let far = (c.1.2 - c.1.0).max(1300.0 * p.k);
            let most = 3.0 * 0.016 / motion.moves.unwrap_or(0.25).min(0.25) + 0.01;
            let (dx, dy) = ((c.1.0 - was.1.0).abs(), (c.1.1 - was.1.1).abs());
            assert!(dx <= most * far && dy <= most * far + 60.0 * p.k, "{name}: {} leapt {dx:.0}, {dy:.0} at step {n}", c.0);
        }
        // (and nothing of it is cut off by its window, but by the picture's own edges)
        if let Some(at) = steps[what as usize].1.filter(|_| n % 5 == 0) {
            let ways = room_at(stage, &motion, &p, 1.0, at, film.size);
            let all = stage.drawn(1.0, at, (0, 0, film.size.0, film.size.1)).map(|d| (d.at.0, d.at.1, d.size.0 as i32, d.size.1 as i32));
            assert!(all.is_none_or(|all| both(all, ways) == all), "{name}: outside its ways at step {n}: {all:?} of {ways:?}");
            assert!(ways.0 >= 0 && ways.1 >= 0 && ways.0 + ways.2 <= film.size.0 && ways.1 + ways.3 <= film.size.1, "{name}: past the picture's edge");
        }
        last = each;
        if n > film.all.len() && feed.stages.iter().all(Stage::is_empty) {
            return lives;
        }
    }
    panic!("{name}: something is left on the screen");
}

/// Every way in with every way out, quick and slow, as long as the game's own, shorter and longer: each of the `many` things
/// that the game says is there once, never comes back, and stands as long as was asked for.
pub fn every_way(film: &Film, what: What, many: usize, name: &str) {
    // (which steps the game had each at)
    let mut own = BTreeMap::<u32, (usize, usize)>::new();
    for (n, all) in film.all.iter().enumerate() {
        for t in all[what as usize].iter().filter(|t| t.live) {
            own.entry(t.id).or_insert((n, n)).1 = n;
        }
    }
    assert_eq!(own.len(), many, "{name}: read of the game");
    let mut plays = 0;
    for comes in Way::ALL.map(Some).into_iter().chain([None]) {
        for goes in Way::ALL.map(Some).into_iter().chain([None]) {
            for (moves, stays) in [(Some(0.1), None), (Some(0.4), Some(1.0)), (Some(1.5), None), (None, Some(6.0)), (Some(0.25), Some(15.0))] {
                let motion = Motion { comes, goes, moves, stays };
                let name = format!("{name}: {comes:?}, {goes:?}, {moves:?} s, stays {stays:?}");
                let lives = shown(film, what, motion, None, &name);
                assert_eq!(lives.len(), many, "{name}");
                let numbers: Vec<&u32> = lives.keys().collect();
                for (i, (id, life)) in lives.iter().enumerate() {
                    let (from, to) = own[id];
                    let way = |w: Option<Way>| if w == Some(Way::Pop) { 0.0 } else { moves.unwrap_or(0.25) };
                    let whole = life.whole as f64 * 0.016;
                    // (that it comes at once, and goes when the game's goes, or once it is there)
                    assert!(life.from.abs_diff(from) <= 20, "{name}: {id} came {} steps after the game's", life.from as i64 - from as i64);
                    // (more than there is room for came after it: it may have had to go for them)
                    let pushed = numbers.iter().skip(i + 1).filter(|n| lives[n].from <= life.to + 1).count() >= if what == What::Rows { 5 } else { 1 };
                    match stays {
                        None => {
                            let stood = ((to - from) as f64 * 0.016 - way(comes)).max(0.0);
                            assert!((whole - stood).abs() < 0.12 || pushed && whole < stood, "{name}: {id} stood {whole:.2} s, the game's {stood:.2}");
                        }
                        Some(stays) => assert!((whole - stays).abs() < 0.05 || pushed && whole < stays, "{name}: {id} stood {whole:.2} s"),
                    }
                    let gone = (life.to - life.from) as f64 * 0.016;
                    assert!(gone <= whole + way(comes) + way(goes) + 0.12, "{name}: {id} was there {gone:.2} s, {whole:.2} of it whole");
                }
                plays += 1;
            }
        }
    }
    println!("{name}: {plays} plays of {} steps", film.all.len());
}

/// Pickups one after another, two of them alike, and a gold one.
#[test]
fn rows_come_stay_and_go() {
    let run: Vec<Pickup> = (0..7).map(|n| pickup([0, 1, 1, 2, 3, 4, 5][n], [4, 1, 1, 3, 2, 5, 3][n], 400 + 650 * n as u64, 2200)).collect();
    every_way(&filmed(SIZE, &run, &[], 8000), What::Rows, run.len(), "rows");
}

#[test]
fn messages_come_stay_and_go() {
    let said = [Said { which: (0, 0), comes: 400, stays: 2500 }, Said { which: (0, 1), comes: 900, stays: 2600 }, Said { which: (4, 0), comes: 4800, stays: 2000 }];
    every_way(&filmed(SIZE, &[], &said, 8200), What::Others, said.len(), "messages");
}

/// Wherever the player has put them, up to the picture's very edges, at three sizes of the game: nothing is cut off, and the
/// nearest edge is that one.
#[test]
fn at_every_edge() {
    for size in [(1280, 720), (1920, 1080), (3840, 2160)] {
        let run: Vec<Pickup> = (0..4).map(|n| pickup(n, [4, 1, 3, 2][n], 300 + 500 * n as u64, 1500)).collect();
        let film = filmed(size, &run, &[], 4200);
        for (place, side) in [((0.0, 0.5), Way::Left), ((1.0, 0.5), Way::Right), ((0.4, 0.0), Way::Top), ((0.4, 1.0), Way::Bottom), ((1.0, 1.0), Way::Right), ((0.2, 0.5), Way::Left)] {
            for (comes, goes) in [(Way::Edge, Way::Edge), (Way::Left, Way::Bottom), (Way::Top, Way::Right), (Way::Right, Way::Top), (Way::Bottom, Way::Left)] {
                let name = format!("{size:?} at {place:?}, {comes:?}, {goes:?}");
                let motion = Motion { comes: Some(comes), goes: Some(goes), moves: Some(0.5), stays: Some(5.0) };
                assert_eq!(shown(&film, What::Rows, motion, Some(place), &name).len(), 4, "{name}");
                let mut s = Stage::new(What::Rows);
                let there = film.all.iter().map(|all| &all[0]).find(|t| t.iter().any(|t| t.live && t.sure)).unwrap();
                let at = corner(What::Rows, Some(place), &film.p, size, &[], 1.0);
                let wide = there[0].wide;
                s.sees(there, true, &motion, Instant::now(), &film.p, (held_on(at, there[0].seen, size), 1.0, size));
                assert!(s.nearest == side || place == (1.0, 1.0) && s.nearest == Way::Bottom, "{name}: {:?} is nearest ({wide} wide)", s.nearest);
            }
        }
    }
}

/// The feed's own turns, as far apart as it asks for them: what stays, stays as long as was said though nobody looks at every
/// moment; and while all of it only stands there, there are no more turns than without it.
#[test]
fn the_feeds_own_turns() {
    let run = [pickup(0, 4, 500, 1500), pickup(1, 3, 700, 1500), pickup(2, 2, 12_000, 1500)];
    for (motion, stays) in [
        (Motion { comes: Some(Way::Left), goes: Some(Way::Fade), moves: Some(0.3), stays: Some(8.0) }, 8.0),
        (Motion { comes: Some(Way::Pop), goes: Some(Way::Pop), moves: None, stays: Some(1.0) }, 1.0),
        (Motion { stays: Some(4.5), ..Motion::UNSET }, 4.5),
    ] {
        let app = app(SIZE, &run, &[], 24_000);
        let mut feed = Feed::with(None, Window::none());
        feed.reader.made_up = Some(app.clone());
        feed.resized(SIZE);
        let wanted = Wanted { motion, ..BOTH };
        let game = Game { window: 1, size: SIZE, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
        let (t0, client) = (Instant::now(), (0, 0, SIZE.0, SIZE.1));
        (feed.pictured, feed.stepped, feed.next_look, feed.stirred.0, feed.staged, feed.lies) = (t0, t0, t0, t0, true, Some(true));
        let (mut t, mut turns, mut quiet) = (0u64, 0, 0);
        let mut whole = BTreeMap::<u32, (u64, u64)>::new();
        while t < 23_000 {
            app.borrow_mut().t = t / 2 * 2;
            let now = t0 + Duration::from_millis(t);
            if now >= feed.next_look {
                feed.next_look = now + feed.look(game, client, &wanted, now);
            }
            feed.ease(now);
            feed.sees(&wanted, game, client, now);
            feed.steps(&wanted, &feed.places[feed.at].clone(), SIZE, now);
            for c in feed.stages[0].each().iter().filter(|c| c.2 >= 1.0) {
                whole.entry(c.0).or_insert((t, t)).1 = t;
            }
            turns += 1;
            // (from when all of the first two stand there and the game's are long gone)
            quiet += u64::from((4000..5000).contains(&t));
            t += (feed.until(now, feed.stirred.1, &motion).duration_since(now).as_millis() as u64).max(2);
        }
        let stood: Vec<f64> = whole.values().map(|(from, to)| (to - from) as f64 / 1000.0).collect();
        println!("{motion:?}: stood {stood:.2?} s; {turns} turns in 23 s, {quiet} in a quiet second");
        assert_eq!(stood.len(), 3, "{motion:?}");
        // (the last turn at which it stood may be one look before its time was up)
        assert!(stood.iter().all(|s| (s - stays).abs() < 0.26), "{motion:?}: {stood:?}");
        assert!(quiet <= 7 || stays < 5.0, "{motion:?}: {quiet} turns in a second in which nothing moves");
        assert!(feed.stages.iter().all(Stage::is_empty), "{motion:?}");
    }
}

/// The map comes and goes while rows stand: with the game's own to be seen, that one is not repeated; what the game no longer
/// has is.
#[test]
fn the_map_comes_and_goes() {
    let run = [pickup(0, 4, 300, 1500), pickup(1, 3, 2600, 3500)];
    let film = filmed(SIZE, &run, &[], 7000);
    let motion = Motion { comes: Some(Way::Left), goes: Some(Way::Right), moves: Some(1.0), stays: Some(9.0) };
    let wanted = Wanted { motion, ..BOTH };
    let mut feed = Feed::with(None, Window::none());
    let t0 = Instant::now();
    feed.stirred.0 = t0;
    let mut on = vec![];
    for (n, all) in film.all.iter().enumerate() {
        let (now, t) = (t0 + Duration::from_millis(16 * n as u64), 16 * n);
        feed.puts(What::Rows, &all[0], !(4200..5200).contains(&t), &wanted, &film.p, film.size, now);
        feed.steps(&wanted, &film.p, film.size, now);
        on.push((t, feed.stages[0].each().iter().filter(|c| c.2 > 0.0).count()));
    }
    let at = |t: usize| on.iter().find(|o| o.0 >= t).unwrap().1;
    assert_eq!([at(1500), at(4100), at(4500), at(5100), at(5300), at(6900)], [1, 2, 1, 1, 2, 2]);
}

/// Blocks of several kinds never lie on each other: the one that came later stands under or over the other.
#[test]
fn no_kind_lies_on_another() {
    let size = (1920, 1080);
    let block = |x: f64, y: f64, w: f64, h: f64| ((x, y), (0.0, 0.0, w, h));
    let lie = |a: &((f64, f64), Bounds), p: (f64, f64), b: &((f64, f64), Bounds), q: (f64, f64)| p.0 < q.0 + b.1.2 && q.0 < p.0 + a.1.2 && p.1 < q.1 + b.1.3 && q.1 < p.1 + a.1.3;
    for (n, blocks) in [
        vec![block(100.0, 100.0, 400.0, 200.0), block(150.0, 150.0, 400.0, 200.0), block(120.0, 120.0, 400.0, 200.0)],
        vec![block(100.0, 800.0, 400.0, 200.0), block(150.0, 900.0, 400.0, 100.0), block(300.0, 700.0, 300.0, 300.0)],
        vec![block(0.0, 0.0, 400.0, 500.0), block(0.0, 0.0, 400.0, 400.0)],
        vec![block(0.0, 0.0, 400.0, 100.0), block(500.0, 0.0, 400.0, 100.0), block(1000.0, 0.0, 400.0, 100.0)],
    ]
    .into_iter()
    .enumerate()
    {
        let at = clear_of(&blocks, size, 10.0);
        assert_eq!(at[0], blocks[0].0);
        for i in 0..blocks.len() {
            assert!(at[i].1 >= 0.0 && at[i].1 + blocks[i].1.3 <= 1080.0, "{n}: {at:?}");
            for j in 0..i {
                assert!(!lie(&blocks[i], at[i], &blocks[j], at[j]), "{n}: {at:?}");
            }
        }
        if n == 3 {
            assert!(at.iter().zip(&blocks).all(|(a, b)| *a == b.0));
        }
    }
}

/// What "Show me" plays: of every kind that is wanted, all of it comes, stands its time and goes, in every size of the game.
#[test]
fn the_samples_play() {
    for size in [(1280, 720), (1920, 1080), (3840, 2160), (3440, 1440)] {
        let p = Place::of(size.0, size.1);
        for (motion, long) in [(Motion::UNSET, 4.65), (Motion { comes: Some(Way::Right), goes: Some(Way::Top), moves: Some(1.5), stays: Some(2.0) }, 6.4)] {
            let all = samples(&BOTH, &p);
            assert_eq!(all.iter().map(|s| s.0 as usize).collect::<Vec<_>>(), [0, 0, 0, 1, 2]);
            let mut feed = Feed::with(None, Window::none());
            let (wanted, t0) = (Wanted { motion, ..BOTH }, Instant::now());
            feed.stirred.0 = t0;
            let (mut last, mut most) = (0.0, [0; 3]);
            for n in 0..800 {
                let (now, on) = (t0 + Duration::from_millis(16 * n), 0.016 * n as f64);
                for what in What::ALL {
                    let there: Vec<Told> = all.iter().filter(|(w, _, (from, until))| *w == what && on >= *from && on <= *until).map(|s| s.1.clone()).collect();
                    feed.puts(what, &there, true, &wanted, &p, size, now);
                }
                feed.steps(&wanted, &p, size, now);
                for (m, s) in most.iter_mut().zip(&feed.stages) {
                    *m = s.len().max(*m);
                }
                if !feed.stages.iter().all(Stage::is_empty) {
                    last = on;
                }
            }
            assert_eq!(most, [3, 1, 1], "{size:?}");
            assert!((last - long).abs() < 0.15, "{size:?}, {motion:?}: over after {last:.2} s");
        }
    }
}

/// A film, shown with this motion: what is on the stage at every step, until all is gone.
fn steps_of(film: &Film, what: What, motion: Motion, mut each: impl FnMut(usize, &Stage)) {
    let mut feed = Feed::with(None, Window::none());
    let (wanted, t0, none) = (Wanted { motion, ..BOTH }, Instant::now(), vec![]);
    (feed.stirred.0, feed.staged) = (t0, true);
    for n in 0..film.all.len() + 1200 {
        let now = t0 + Duration::from_millis(16 * n as u64);
        feed.puts(what, film.all.get(n).map_or(&none, |all| &all[what as usize]), true, &wanted, &film.p, film.size, now);
        feed.steps(&wanted, &film.p, film.size, now);
        each(n, &feed.stages[what as usize]);
        if n > film.all.len() && feed.stages.iter().all(Stage::is_empty) {
            return;
        }
    }
    panic!("something is left on the screen");
}

/// Many pickups at once and slow ways: those that go don't keep the newest from their places. A moment after it has come up
/// each one stands at one of the five places that the list has room for.
#[test]
fn slow_ways_out_leave_the_newest_their_places() {
    let run: Vec<Pickup> = (0..10).map(|n| pickup(n, [4, 1, 3, 2, 3][n % 5], 400 + 300 * n as u64, 3000)).collect();
    let film = filmed(SIZE, &run, &[], 14_000);
    let place = 136.0 * film.p.k;
    for (moves, stays) in [(1.5, None), (1.5, Some(1.0)), (1.0, Some(3.0)), (0.25, None)] {
        for goes in [Way::Left, Way::Fade, Way::Bottom] {
            let motion = Motion { comes: Some(Way::Fade), goes: Some(goes), moves: Some(moves), stays };
            // (each: when it came, and how strongly it showed at the last step)
            let (mut came, mut far) = (BTreeMap::<u32, (usize, f64)>::new(), 0.0f64);
            steps_of(&film, What::Rows, motion, |n, stage| {
                for (id, (_, top, ..), strong, _) in stage.each() {
                    let one = came.entry(id).or_insert((n, 0.0));
                    // (standing, or on its way in)
                    if n - one.0 > 25 && strong >= one.1 && strong > 0.0 {
                        far = far.max(top / place);
                    }
                    one.1 = strong;
                }
            });
            println!("{moves} s, {stays:?}, {goes:?}: {} rows, the lowest {far:.2} places down", came.len());
            assert_eq!(came.len(), run.len(), "{motion:?}");
            assert!(far < 4.2, "{motion:?}: one stood {far:.2} places down");
        }
    }
}

/// The game counts a row up where it stands: that is something new, whatever has been shown of it by then; and what only
/// stands there never is, whatever passes behind it.
#[test]
fn a_count_that_goes_up_is_something_new() {
    let words = |end: f64| vec![(170.0, 400.0), (440.0, end)];
    let one = |end: f64| Pickup { words: words(end), quality: 3, comes: 400, stays: 4000 };
    for (size, ground) in [SIZE, (1280, 720), (2560, 1440)].into_iter().flat_map(|s| (0..4).map(move |g| (s, g))) {
        for (from, to) in [(466.0, 479.0), (492.0, 505.0), (479.0, 479.0)] {
            let app = app_on(ground, size, &[one(from)], &[], 5200);
            let on = |t: u64| {
                let mut a = app.borrow_mut();
                a.t = t;
                if t >= 2600 {
                    a.pickups[0].words = words(to);
                }
            };
            let film = film(size, app.clone(), on, 5200);
            let rows: Vec<&Told> = film.all.iter().flat_map(|all| &all[0]).collect();
            let (ids, turns) = (rows.iter().map(|r| r.id).max().unwrap() - rows[0].id, rows.iter().map(|r| r.turn).max().unwrap());
            let name = format!("{size:?}, ground {ground}, from {from} to {to}");
            assert_eq!((ids, turns), (0, u32::from(from != to)), "{name}");
            if from == to {
                continue;
            }
            // (1 s: the first has gone by then; 3 s: it stands there, and its time begins again)
            for (stays, times) in [(1.0, 2), (3.0, 1)] {
                let motion = Motion { comes: Some(Way::Pop), goes: Some(Way::Pop), moves: None, stays: Some(stays) };
                let (mut on, mut stood, mut began) = (false, 0, 0);
                steps_of(&film, What::Rows, motion, |_, stage| {
                    began += u32::from(!on && stage.len() > 0);
                    on = stage.len() > 0;
                    stood += u32::from(on);
                });
                let whole = f64::from(stood) * 0.016;
                assert_eq!(began, times, "{name}, stays {stays}");
                assert!(if times == 2 { (whole - 2.0).abs() < 0.1 } else { (4.7..5.4).contains(&whole) }, "{name}, stays {stays}: there for {whole:.2} s");
            }
        }
    }
}

/// Rows that come in and stand, over every ground: none of them says something new. (By hand, over five sizes and 960 rows: one
/// did. Its copy stays up to half a second longer for it.)
#[test]
fn what_stands_says_nothing_new() {
    let mut turned = vec![];
    for (n, size) in [SIZE, (1280, 720), (1600, 900)].into_iter().enumerate() {
        for ground in 0..4 {
            let run: Vec<Pickup> = (0..8).map(|i| pickup(i, [4, 1, 3, 2, 5, 3, 6, 2][i], 400 + 13 * n as u64 + 900 * i as u64, 3000)).collect();
            let app = app_on(ground, size, &run, &[], 11_000);
            let film = film(size, app.clone(), |t| app.borrow_mut().t = t, 11_000);
            let rows: BTreeMap<u32, u32> = film.all.iter().flat_map(|all| &all[0]).map(|t| (t.id, t.turn)).collect();
            assert_eq!(rows.len(), run.len(), "{size:?}, ground {ground}: one of them became another");
            turned.extend(rows.into_iter().filter(|r| r.1 > 0).map(|r| (size, ground, r)));
        }
    }
    assert!(turned.len() < 3, "{turned:?}");
}

/// The same thing picked up again and again, one row at a time, the next right after the game has taken the last one away: each
/// has its own copy, however the looks fall.
#[test]
fn the_next_one_like_it_is_another_one() {
    for beat in 0..12u64 {
        for apart in [3300, 3400] {
            let run: Vec<Pickup> = (0..4).map(|n| pickup(1, 3, 400 + 17 * beat + apart * n, 3000)).collect();
            let film = filmed(SIZE, &run, &[], 400 + 17 * beat + apart * 4 + 400);
            let motion = Motion { comes: Some(Way::Fade), goes: Some(Way::Fade), moves: Some(0.25), stays: Some(15.0) };
            let mut most = 0;
            steps_of(&film, What::Rows, motion, |_, stage| most = most.max(stage.len()));
            assert_eq!(most, 4, "{apart} ms apart, beat {beat}");
        }
    }
}

/// A message that stays longer than the game's own shows what that said while it stood, not what the last looks made of it as
/// it faded out, however the looks fall.
#[test]
fn a_message_stays_as_it_stood() {
    let (mut grey, mut most) = (0, 0.0f64);
    for beat in 0..12u64 {
        let said = [Said { which: (0, 0), comes: 400 + 17 * beat, stays: 1700 }];
        let film = filmed(SIZE, &[], &said, 3000);
        let motion = Motion { comes: Some(Way::Fade), goes: Some(Way::Fade), moves: Some(0.25), stays: Some(6.0) };
        let (mut stood, mut last) = (None, None);
        steps_of(&film, What::Others, motion, |n, stage| {
            let drawn = stage.drawn(1.0, (600.0, 300.0), (0, 0, SIZE.0, SIZE.1)).map(|d| (d.rgba, d.size));
            match n {
                80 => stood = drawn,
                250 => last = drawn,
                _ => {}
            }
        });
        let ((a, size), (b, now)) = (stood.expect("it stands after 1.3 s"), last.expect("it stands after 4 s"));
        assert_eq!(size, now, "beat {beat}");
        let off = a.iter().zip(&b).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / a.len() as f64;
        (grey, most) = (grey + u32::from(off > 1.5), most.max(off));
    }
    assert_eq!(grey, 0, "of 12 beats; the most is {most:.1} levels off");
}

/// A feed that shows what it does on paper, in a time of its own.
fn on_paper(size: (i32, i32)) -> (Feed, Game, Rect, Instant) {
    let mut feed = Feed::with(None, Window::on_paper());
    feed.resized(size);
    let t0 = Instant::now();
    (feed.pictured, feed.stepped, feed.next_look, feed.stirred.0, feed.lies, feed.steps_at) = (t0, t0, t0, t0, Some(true), Some(t0));
    let game = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    (feed, game, (40, 30, size.0, size.1), t0)
}

/// Where the window of this kind shows something: the drawing's corner and size on the game's picture, and its sheet.
fn on_screen(feed: &mut Feed, what: What, client: Rect) -> Option<(Rect, Rect)> {
    let paper = feed.window(window_of(what))?.paper.clone()?;
    let (_, size, at, sheet) = paper.on?;
    Some(((at.0 - client.0, at.1 - client.1, size.0 as i32, size.1 as i32), (sheet.0 - client.0, sheet.1 - client.1, sheet.2, sheet.3)))
}

/// Show me, pressed again and again: every time it plays from the beginning; what is not wanted is not in it; and another size
/// of the game's window half way begins it anew.
#[test]
fn show_me_plays_from_the_beginning_every_time() {
    for moves in [0.25, 0.4, 1.5] {
        let motion = Motion { comes: Some(Way::Left), goes: Some(Way::Right), moves: Some(moves), stays: Some(1.0) };
        let (mut feed, game, client, t0) = on_paper(SIZE);
        let mut ms = 0;
        for (press, wanted) in [Wanted { motion, ..BOTH }, Wanted { motion, ..BOTH }, Wanted { motion, catch: false, ..BOTH }, Wanted { motion, ..BOTH }].iter().enumerate() {
            feed.begin_try();
            assert!(feed.trying.is_some());
            let (mut first, mut most, mut steps) = (true, [0; 3], 0);
            while feed.trying.is_some() {
                let now = t0 + Duration::from_millis(ms);
                feed.steps_at = Some(now);
                // (the game's window is made smaller half way)
                let client = if press == 3 && steps > 60 { (40, 30, 1280, 720) } else { client };
                let wait = feed.tries(wanted, game, client, now);
                if std::mem::take(&mut first) {
                    for s in feed.stages.iter().filter(|s| !s.is_empty()) {
                        let strong = s.each()[0].2;
                        assert!(strong <= 1.0 - (1.0 - 0.017 / moves).powi(3), "{moves} s, press {press}: {strong:.2} of it is there at the first step");
                    }
                }
                for (m, s) in most.iter_mut().zip(&feed.stages) {
                    *m = s.len().max(*m);
                }
                ms += (wait.as_millis() as u64).clamp(2, 50);
                steps += 1;
                assert!(steps < 2000, "it does not end");
            }
            assert_eq!(most, [3, usize::from(wanted.catch), 1], "{moves} s, press {press}");
            assert!(What::ALL.iter().all(|w| on_screen(&mut feed, *w, client).is_none()) && feed.stages.iter().all(Stage::is_empty));
            // (while the player sets something else on the page)
            ms += 1500;
        }
    }
}

/// The size is changed on the page while the samples stand there: they follow at once. And the map that they stand beside is
/// found when it comes up only after they do; when it is off again they stay.
#[test]
fn the_samples_follow_the_page_and_the_map() {
    let motion = Motion { comes: Some(Way::Fade), goes: Some(Way::Fade), moves: Some(0.1), stays: Some(10.0) };
    let (mut feed, game, client, t0) = on_paper(SIZE);
    let mut wanted = Wanted { motion, ..BOTH };
    feed.begin_try();
    let map = (0, 300, 900, 780);
    let mut seen = vec![];
    for n in 0..400u64 {
        let now = t0 + Duration::from_millis(16 * n);
        feed.steps_at = Some(now);
        feed.maps = if (120..180).contains(&n) { vec![map] } else { vec![] };
        if n == 300 {
            wanted.sizes = [150; 3];
        }
        feed.tries(&wanted, game, client, now);
        seen.push(on_screen(&mut feed, What::Others, client));
    }
    let at = |n: usize| seen[n].unwrap().0;
    assert!(at(110).0 < map.2, "beside no map: {:?}", at(110));
    assert!(at(175).0 >= map.2 - 60 && at(290) == at(175), "beside the map, and still there without it: {:?}, {:?}", at(175), at(290));
    let most = (120..175).map(|n| (at(n).0 - at(n - 1).0).abs()).max().unwrap();
    assert!(most < (at(175).0 - at(110).0) / 3, "it leapt {most} pixels to the map");
    assert!(at(300).2 > at(299).2 * 14 / 10 && at(300).2 == at(330).2, "as large as it was: {:?}, {:?}", at(299), at(300));
    // (and where the player has put them, where nothing but their size is another one)
    let (mut feed, game, client, t0) = on_paper(SIZE);
    let mut wanted = Wanted { motion, others_at: Some((0.5, 0.3)), rows_at: Some((0.5, 0.6)), catch_at: Some((0.1, 0.1)), ..BOTH };
    feed.begin_try();
    let mut seen = vec![];
    for n in 0..120u64 {
        let now = t0 + Duration::from_millis(16 * n);
        feed.steps_at = Some(now);
        if n == 100 {
            wanted.sizes = [150; 3];
        }
        feed.tries(&wanted, game, client, now);
        seen.push(What::ALL.map(|w| on_screen(&mut feed, w, client).map(|s| s.0.2)));
    }
    for (w, (was, is)) in seen[99].iter().zip(&seen[100]).enumerate() {
        assert!(is.unwrap() > was.unwrap() * 14 / 10, "{w}: as large as it was: {was:?}, {is:?}");
    }
}

/// The whole feed on paper, with what the game says read from its pictures: `each` sees it after every turn.
fn turns(size: (i32, i32), run: &[Pickup], until: u64, mut wants: impl FnMut(u64, &mut Feed) -> Wanted, mut each: impl FnMut(u64, &mut Feed, Rect)) {
    let app = app(size, run, &[], until + 1000);
    let (mut feed, game, client, t0) = on_paper(size);
    feed.reader.made_up = Some(app.clone());
    let mut t = 0;
    while t < until {
        app.borrow_mut().t = t / 2 * 2;
        let now = t0 + Duration::from_millis(t);
        feed.steps_at = Some(now);
        let wanted = wants(t, &mut feed);
        if now >= feed.next_look {
            feed.next_look = now + feed.look(game, client, &wanted, now);
        }
        let wait = feed.presents(&wanted, game, client, now);
        each(t, &mut feed, client);
        t += (wait.as_millis() as u64).max(2);
    }
}

/// What is drawn on is large while something slides, made once for that, and only as large as what is there once it stands; and
/// whatever it is drawn on, all of it is where it belongs.
#[test]
fn what_stands_has_no_more_than_it_needs() {
    let run = [pickup(0, 4, 500, 3000), pickup(1, 3, 900, 3000), pickup(2, 2, 9000, 3000)];
    for (comes, goes, by) in [(Way::Left, Way::Bottom, 100), (Way::Edge, Way::Top, 200), (Way::Fade, Way::Fade, 100), (Way::Right, Way::Right, 50)] {
        let motion = Motion { comes: Some(comes), goes: Some(goes), moves: Some(0.4), stays: Some(6.0) };
        let wanted = Wanted { motion, rows_at: Some((0.4, 0.4)), sizes: [by; 3], ..BOTH };
        let (mut quiet, mut large) = (0, 0);
        turns(SIZE, &run, 17_500, |_, _| wanted, |t, feed, client| {
            let shows = on_screen(feed, What::Rows, client);
            let (stage, at) = (&feed.stages[0], feed.sheets[0].at);
            let all = stage.drawn(f64::from(by) / 100.0, at, (0, 0, SIZE.0, SIZE.1)).map(|d| (d.at.0, d.at.1, d.size.0 as i32, d.size.1 as i32));
            assert_eq!(shows.map(|s| s.0), all, "{comes:?}, {goes:?}, {t} ms");
            let Some((needs, sheet)) = shows else { return };
            large = large.max(area(sheet));
            // (both stand from 1.5 s on, a look at least every fifth of a second; the last one alone from 9.6 s on)
            if (2200..6500).contains(&t) || (10_500..15_000).contains(&t) {
                assert!(!is_large(sheet, needs), "{comes:?}, {goes:?}, {t} ms: {needs:?} on {sheet:?}");
                quiet += 1;
            }
        });
        let sheets = feed_sheets(&run, wanted);
        println!("{comes:?}, {goes:?}, {by} %: {quiet} turns while they stand; the largest sheet {:.2} million pixels; {sheets} sheets", large as f64 / 1e6);
        assert!(quiet > 20 && sheets <= 14, "{comes:?}, {goes:?}: {quiet} turns, {sheets} sheets");
    }
}

/// How many sheets a run of pickups takes.
fn feed_sheets(run: &[Pickup], wanted: Wanted) -> u32 {
    let mut sheets = 0;
    turns(SIZE, run, 17_500, |_, _| wanted, |_, feed, _| sheets = feed.window(0).and_then(|w| w.paper.as_ref()).map_or(0, |p| p.sheets));
    sheets
}

/// With nothing set nothing is ever on a stage; and from one to the other, with rows standing there, nothing of the one before
/// is left, and the feed rests as before.
#[test]
fn with_nothing_set_nothing_is_staged() {
    let run = [pickup(0, 4, 500, 3000), pickup(1, 3, 900, 3000), pickup(2, 2, 5000, 3000)];
    let set = Motion { comes: Some(Way::Left), goes: Some(Way::Left), moves: Some(0.4), stays: Some(9.0) };
    let mut staged = vec![];
    turns(SIZE, &run, 9000, |t, _| Wanted { motion: if (1500..2500).contains(&t) || (6000..6500).contains(&t) { set } else { Motion::UNSET }, ..BOTH }, |t, feed, client| {
        let on = feed.stages.iter().any(|s| !s.is_empty());
        let set = (1500..2500).contains(&t) || (6000..6500).contains(&t);
        assert!(set || !on, "{t} ms: something is on a stage");
        assert!(set || feed.sheets[2].cover.looked.is_none() && on_screen(feed, What::Catch, client).is_none());
        staged.push((t, on));
        let seen = feed.stages[0].each().iter().any(|c| c.2 > 0.5);
        if set && seen || (1200..1500).contains(&t) || (2520..3400).contains(&t) {
            assert!(on_screen(feed, What::Rows, client).is_some(), "{t} ms: nothing on the screen");
        }
    });
    assert!(staged.iter().filter(|s| s.1).count() > 20);
    // (a map was looked for there that lay on a catch: that is not wanted any more either)
    let (mut feed, .., t0) = on_paper(SIZE);
    feed.sheets[2].cover.found(true, t0);
    feed.staged = true;
    let now = t0 + Duration::from_millis(400);
    (feed.next_look, feed.steps_at) = (now + Duration::from_millis(200), Some(now));
    let game = Game { window: 1, size: SIZE, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
    let wait = feed.presents(&BOTH, game, (0, 0, SIZE.0, SIZE.1), now);
    assert!(wait >= Duration::from_millis(150), "it turns again after {wait:?}");
}

/// A copy that has had its time while the game's own still stands: that is what the page is told, not that nothing covers it.
#[test]
fn the_page_knows_what_was_shown() {
    let motion = Motion { comes: Some(Way::Fade), goes: Some(Way::Fade), moves: Some(0.1), stays: Some(1.0) };
    let mut said = vec![];
    turns(SIZE, &[pickup(0, 4, 500, 3000)], 5000, |_, _| Wanted { motion, ..BOTH }, |t, feed, _| said.push((t, feed.repeats, feed.was_shown)));
    let at = |t: u64| said.iter().rev().find(|s| s.0 <= t).map(|s| (s.1, s.2)).unwrap();
    assert_eq!([at(400), at(1300), at(2700), at(4800)], [(false, false), (true, false), (false, true), (false, false)]);
}

/// The map is moved while something stands beside it, and the next pickup comes: all of them go over to where it is now, evenly.
#[test]
fn they_go_along_with_the_map() {
    let run = [pickup(0, 4, 500, 3000), pickup(1, 3, 3000, 3000)];
    let motion = Motion { comes: Some(Way::Fade), goes: Some(Way::Fade), moves: Some(0.2), stays: Some(9.0) };
    let mut at: Vec<(u64, f64)> = vec![];
    turns(SIZE, &run, 7000, |t, feed| {
        feed.maps = vec![if t < 1800 { (0, 500, 600, 580) } else { (0, 400, 1000, 680) }];
        Wanted { motion, ..BOTH }
    }, |t, feed, _| if feed.sheets[0].corner.is_some() { at.push((t, feed.sheets[0].at.0)) });
    let x = |t: u64| at.iter().rev().find(|a| a.0 <= t).unwrap().1;
    assert!((600.0..700.0).contains(&x(1500)) && x(2900) == x(1500), "beside the first: {}, {}", x(1500), x(2900));
    assert!((1000.0..1100.0).contains(&x(4500)), "beside the other: {}", x(4500));
    let leap = at.windows(2).map(|w| (w[1].1 - w[0].1).abs()).fold(0.0, f64::max);
    assert!(leap < 150.0, "{leap:.0} of 400 pixels at one step");
}

/// While the game says nothing, the list is looked for at the other places it may be at: what still stands there stays where it
/// is, also where such a place has another scale.
#[test]
fn what_stands_does_not_follow_the_search() {
    let size = (2560, 1080);
    let (mut feed, game, client, t0) = on_paper(size);
    let places = feed.places.clone();
    let p = places[feed.at];
    let others: Vec<usize> = (0..places.len()).filter(|i| !places[*i].near(&p, 0.01, 6.0)).collect();
    assert!(others.iter().any(|i| (places[*i].k / p.k - 1.0).abs() > 0.01) || others.iter().any(|i| (places[*i].left - p.left).abs() > 50.0), "{places:?}");
    let wanted = Wanted { motion: Motion { comes: Some(Way::Fade), goes: Some(Way::Fade), moves: Some(0.1), stays: Some(9.0) }, ..BOTH };
    let there: Vec<Told> = samples(&wanted, &p).into_iter().filter(|s| s.0 == What::Rows).map(|s| s.1).collect();
    let mut stood = None;
    for n in 0..300u64 {
        let now = t0 + Duration::from_millis(16 * n);
        feed.steps_at = Some(now);
        if n < 60 {
            feed.puts(What::Rows, &there, true, &wanted, &p, size, now);
        } else {
            // (one place after the other, as something of the world looks like a bar there)
            feed.at = others[(n as usize / 30) % others.len()];
            feed.sees(&wanted, game, client, now);
        }
        feed.plays(&wanted, game, client, false, false);
        let on = on_screen(&mut feed, What::Rows, client).map(|s| s.0);
        if n == 55 {
            stood = on;
        }
        assert!(n < 55 || on == stood && on.is_some(), "step {n}, place {}: {on:?}, not {stood:?}", feed.at);
    }
}

/// By hand: what the run of pickups of steady.rs's cost test takes at 4K once something is chosen, in the same measures.
#[test]
#[ignore = "by hand: a real window, and minutes"]
fn what_it_costs_by_hand() {
    const FAR: (i32, i32) = (-31000, -31000);
    let size = (3840, 2160);
    let run: Vec<Pickup> = (0..12).map(|n| pickup(n as usize, [4, 1, 3, 2, 3][n as usize % 5], 500 + 550 * n, 2300)).collect();
    let way = |comes, goes, moves, stays| Motion { comes: Some(comes), goes: Some(goes), moves: Some(moves), stays };
    let all = [
        ("(warming up)", way(Way::Fade, Way::Fade, 0.25, None)),
        ("fades, 0.25 s, the game's time", way(Way::Fade, Way::Fade, 0.25, None)),
        ("pops, the game's time", way(Way::Pop, Way::Pop, 0.25, None)),
        ("slides, 0.4 s, the game's time", way(Way::Left, Way::Left, 0.4, None)),
        ("slides, 1.5 s, the game's time", way(Way::Right, Way::Bottom, 1.5, None)),
        ("slides, 0.4 s, 1 s", way(Way::Edge, Way::Edge, 0.4, Some(1.0))),
        ("slides, 0.4 s, 6 s", way(Way::Edge, Way::Edge, 0.4, Some(6.0))),
        ("slides, 1.5 s, 15 s", way(Way::Left, Way::Top, 1.5, Some(15.0))),
    ];
    for (name, motion) in all {
        let until = 9_000 + motion.stays.map_or(0, |s| s as u64 * 1000);
        let app = app(size, &run, &[], until + 3000);
        let mut feed = Feed::with(None, Window::new());
        feed.reader.made_up = Some(app.clone());
        feed.resized(size);
        let wanted = Wanted { motion, rows_at: Some((0.3, 0.3)), ..BOTH };
        let game = Game { window: 1, size, pictured: true, screen_copy: true, source: 3, clean: false, burst: false };
        let (t0, client) = (Instant::now(), (FAR.0, FAR.1, size.0, size.1));
        (feed.pictured, feed.stepped, feed.next_look, feed.stirred.0, feed.staged, feed.lies) = (t0, t0, t0, t0, true, Some(true));
        let (mut clock, mut looks, mut draws, mut turns) = (Duration::ZERO, vec![], vec![], 0);
        while clock < Duration::from_millis(until) {
            let began = clock;
            app.borrow_mut().t = clock.as_millis() as u64 / 2 * 2;
            if t0 + clock >= feed.next_look {
                super::PICTURED.set(Duration::ZERO);
                let real = Instant::now();
                let wait = feed.look(game, (0, 0, size.0, size.1), &wanted, t0 + clock);
                let spent = real.elapsed().saturating_sub(super::PICTURED.get());
                looks.push(spent.as_secs_f64() * 1e3);
                clock += spent;
                feed.next_look = t0 + clock + wait;
            }
            let (now, drawings) = (t0 + clock, feed.drawings);
            feed.ease(now);
            let real = Instant::now();
            feed.sees(&wanted, game, client, now);
            // (`plays` takes its own time: the step is as long as it is in this play's)
            feed.steps_at = Some(now);
            let (stirs, _) = feed.plays(&wanted, game, client, false, false);
            let spent = real.elapsed();
            clock += spent;
            if feed.drawings > drawings {
                draws.push(spent.as_secs_f64() * 1e3);
            }
            turns += 1;
            clock = feed.until(t0 + began, stirs, &motion).saturating_duration_since(t0).max(clock + Duration::from_millis(2));
        }
        let (sum, all): (f64, f64) = (draws.iter().sum(), draws.iter().chain(&looks).sum());
        draws.sort_by(f64::total_cmp);
        let at = |s: f64| draws.get((draws.len().saturating_sub(1) as f64 * s) as usize).copied().unwrap_or(0.0);
        println!(
            "4K, {name}: {} drawings in {turns} turns of {} s, {:.0} ms of a core for each pickup, {:.1} % of a core with the looks; a drawing {:.1} / {:.1} / {:.1} ms",
            draws.len(), until / 1000, sum / run.len() as f64, all / until as f64 * 100.0, at(0.5), at(0.95), at(1.0)
        );
    }
}

/// By hand: "Show me" as it plays in one combination, moment by moment under each other, into the picture `STRIP` (where that
/// is `right-bottom.png`, in from the right and out to the bottom).
#[test]
#[ignore = "by hand: writes a picture"]
fn a_strip_of_the_samples_by_hand() {
    let to = std::path::PathBuf::from(std::env::var("STRIP").expect("STRIP"));
    let name = to.file_stem().unwrap().to_string_lossy().into_owned();
    let way = |n: &str| Way::ALL.into_iter().find(|w| w.name() == n);
    let (comes, goes) = name.split_once('-').unwrap();
    let wanted = Wanted { motion: Motion { comes: way(comes), goes: way(goes), moves: Some(0.4), stays: Some(2.0) }, rows_at: Some((0.40, 0.10)), catch_at: Some((0.40, 0.52)), others_at: Some((0.72, 0.10)), ..BOTH };
    let (size, t0) = ((1920, 1080), Instant::now());
    let p = Place::of(size.0, size.1);
    let all = samples(&wanted, &p);
    let mut feed = Feed::with(None, Window::none());
    feed.stirred.0 = t0;
    // (a part of the picture, each moment beside the last)
    let (part, across) = ((560, 60, 1360, 800), 3);
    let moments = [4u64, 10, 20, 50, 100, 145, 152, 160, 205];
    let (w, h) = (part.2 as usize, part.3 as usize);
    let mut sheet = vec![0u8; w * across * h * moments.len().div_ceil(across) * 4];
    let wide = w * across;
    for c in sheet.chunks_exact_mut(4) {
        c.copy_from_slice(&[52, 74, 66, 255]);
    }
    for n in 0..=*moments.last().unwrap() {
        let (now, on) = (t0 + Duration::from_millis(16 * n), 0.016 * n as f64);
        for what in What::ALL {
            let there: Vec<Told> = all.iter().filter(|(w, _, (from, until))| *w == what && on >= *from && on <= *until).map(|s| s.1.clone()).collect();
            feed.puts(what, &there, true, &wanted, &p, size, now);
        }
        let steps = feed.steps(&wanted, &p, size, now);
        let Some(m) = moments.iter().position(|m| *m == n) else { continue };
        let (left, top) = (m % across * w, m / across * h);
        for what in What::ALL {
            let Some(at) = steps[what as usize].1 else { continue };
            let Some(d) = feed.stages[what as usize].drawn(1.0, at, part) else { continue };
            for (y, line) in d.rgba.chunks_exact(d.size.0 * 4).enumerate() {
                for (x, c) in line.chunks_exact(4).enumerate() {
                    let i = ((top + y + (d.at.1 - part.1) as usize) * wide + left + x + (d.at.0 - part.0) as usize) * 4;
                    (0..3).for_each(|n| sheet[i + n] = (u32::from(sheet[i + n]) * (255 - u32::from(c[3])) / 255 + u32::from(c[n])).min(255) as u8);
                }
            }
        }
        for y in top..top + h {
            sheet[(y * wide + left) * 4..][..12].fill(20);
        }
        sheet[(top * wide + left) * 4..][..w * 4].fill(20);
    }
    rows::write_png(&to, wide, sheet.len() / 4 / wide, &sheet);
}
