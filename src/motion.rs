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
    let p = Place::of(size.0, size.1);
    let (_, world, pan) = grounds(p.k).swap_remove(1);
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
            let (wide, high) = (c.1.2 - c.1.0, c.1.3 - c.1.1);
            let most = 3.0 * 0.016 / motion.moves.unwrap_or(0.25).min(0.25) + 0.01;
            let (dx, dy) = ((c.1.0 - was.1.0).abs(), (c.1.1 - was.1.1).abs());
            assert!(dx <= most * wide.max(1300.0 * p.k) && dy <= most * high.max(300.0 * p.k) + 60.0 * p.k, "{name}: {} leapt {dx:.0}, {dy:.0} at step {n}", c.0);
        }
        // (and nothing of it is cut off by its window, but by the picture's own edges)
        if let Some(at) = steps[what as usize].1.filter(|_| n % 5 == 0) {
            let (room, stands) = room_at(stage, &motion, &p, 1.0, at, film.size);
            let within = stage.drawn(1.0, at, (stands.0, stands.1, room.0 as i32, room.1 as i32));
            let all = stage.drawn(1.0, at, (0, 0, film.size.0, film.size.1));
            assert_eq!(within.map(|d| (d.at, d.size)), all.map(|d| (d.at, d.size)), "{name}: cut off at step {n}");
            assert!(stands.0 >= 0 && stands.1 >= 0 && stands.0 + room.0 as i32 <= film.size.0 && stands.1 + room.1 as i32 <= film.size.1, "{name}: past the picture's edge");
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
                let wide = there[0].own.0;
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
