//! pickup-feed.exe: what the game says you picked up ("Voxel Coin x4"), shown again where you want it.
//!
//! An aLogs plug-in's program (github.com/AniiLogs/aLogs, docs/plugin-makers.md). aLogs starts it while the plug-in's
//! switch is on and the game is open (plugin.json's `runs` is "game"), as
//!
//! ```text
//! pickup-feed.exe --parent <aLogs' process id> --data <its data folder>
//! ```
//!
//! It reads nothing of the game but aLogs' shared picture of it (capture.rs), finds the game's own rows in that
//! picture and makes them again (rows.rs), and shows them in a see-through window of its own (window.rs) where the
//! player put it (feed.rs). It sends nothing anywhere and keeps nothing but where the feed stands.
//!
//! Towards aLogs it does what every plug-in's program does: writes `<data>\hosted\status.json` every two seconds and
//! at every change (its page shows it; one older than 5 s counts as not running), picks up `<data>\hosted\cmd-*.json` (commands from its page,
//! and `quit` from aLogs: gone within a moment), re-reads `<data>\settings.json` when it changes, and ends when aLogs
//! is gone. Everything it writes stays in its data folder.
//!
//! By hand: `cargo run -- --data data` (no --parent: it runs until a quit command or Ctrl+C).

mod canvas;
mod capture;
mod cards;
mod feed;
mod hints;
#[cfg(test)]
mod looks;
mod notices;
mod rows;
mod stage;
mod window;
mod words;

use feed::{Feed, Moved, State, Wanted, What};
use rows::Place;
use serde_json::{Map, Value, json};
use stage::{Motion, Way};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant, SystemTime};

fn main() {
    real_pixels();
    no_dialogs();
    let (parent, data) = args();
    let hosted = data.join("hosted");
    let _ = fs::create_dir_all(&hosted);
    let log = data.clone();
    std::panic::set_hook(Box::new(move |info| note(&log, capture::now_ms(), &[format!("failed: {info}")])));
    // commands left from before this start are not for it (a page's "move" from an hour ago, aLogs' last "quit")
    drop(take_commands(&hosted));
    let mut rank = i32::MIN;
    ordinary_rank(&mut rank);

    let _running = says_it_runs();
    let started = capture::now_ms();
    let settings = Settings::load(&data);
    let mut feed = Feed::new(parent);
    feed.known = settings.list();
    let mut kept = Kept { wanted: settings.wanted(), values: settings.values.clone(), puts: 0 };
    let desk = Desk::new(&data, settings);
    let (mut chores, mut said) = (Instant::now() - Duration::from_secs(1), Instant::now() - Duration::from_secs(9));
    let (mut told, mut minute) = (String::new(), Minute::new());
    ends_when_stuck();

    'run: loop {
        BEAT.fetch_add(1, Ordering::Relaxed);
        // (four times a second: is aLogs still there)
        if chores.elapsed() >= Duration::from_millis(250) {
            chores = Instant::now();
            if parent.is_some_and(|pid| !process_alive(pid)) {
                break;
            }
            ordinary_rank(&mut rank);
        }
        // what the page asks, and the settings where they changed
        loop {
            match desk.news.try_recv() {
                Ok(News::Command(cmd)) => match cmd.get("command").and_then(Value::as_str).unwrap_or("") {
                    "quit" => break 'run,
                    "move" => feed.begin_move(what_of(&cmd)),
                    "move-done" => {
                        if let Some(moved) = feed.end_move(true) {
                            kept.moved(&desk, moved);
                        }
                    }
                    "move-back" => {
                        feed.end_move(false);
                        kept.place(&desk, what_of(&cmd), None);
                    }
                    "show" => feed.begin_try(),
                    _ => {} // (an unknown command: a newer page may ask more than this program knows)
                },
                Ok(News::Settings(puts, values)) => kept.read(puts, values),
                Err(TryRecvError::Empty) => break,
                // (it cannot go on without: aLogs starts the program again)
                Err(TryRecvError::Disconnected) => break 'run,
            }
        }

        feed.keep_misses = kept.values.get("keep_misses").and_then(Value::as_bool).unwrap_or(false);
        let before = feed.state.name();
        let began = Instant::now();
        let (wait, moved_to) = feed.turn(&kept.wanted);
        minute.turn(began.elapsed());
        if feed.state.name() != before {
            feed.notes.push(format!("now: {}", feed.state.name()));
        }
        minute.over(&mut feed);
        if !feed.notes.is_empty() {
            desk.put(Paper::Notes(capture::now_ms(), std::mem::take(&mut feed.notes)));
        }
        if let Some(m) = feed.miss.take() {
            desk.put(Paper::Miss(m));
        }
        if let Some(moved) = moved_to {
            kept.moved(&desk, moved);
        }
        if std::mem::take(&mut feed.learned) {
            kept.puts += 1;
            desk.put(Paper::List(feed.known.clone()));
        }

        // (at once where something the page shows is another, else every two seconds)
        let what = format!("{} {:?} {} {} {} {:?} {} {} {:?}", feed.state.name(), feed.on_screen(), feed.others_on_screen(), feed.repeats, feed.was_shown, feed.moving(), feed.waiting, feed.over_rows, kept.wanted);
        if said.elapsed() >= Duration::from_secs(2) || (what != told && said.elapsed() >= Duration::from_millis(200)) {
            (said, told) = (Instant::now(), what);
            desk.put(Paper::Status(status(&feed, &kept.wanted, started, minute.share).to_string()));
        }

        // until the feed wants its next turn, or the page's commands their next look
        std::thread::sleep(wait.min(Duration::from_millis(250).saturating_sub(chores.elapsed())).max(Duration::from_millis(2)));
    }

    // (a place the player had dragged the feed to and not yet said "done" for is kept all the same)
    if let Some(moved) = feed.end_move(true) {
        kept.moved(&desk, moved);
    }
    // (its window goes first: the files may take a moment)
    drop(feed);
    desk.leave();
    ends_soon();
}

/// The settings as the loop has them: at once what the player did on the screen, soon after what the page wrote.
struct Kept {
    values: Map<String, Value>,
    wanted: Wanted,
    /// How many changes went to the file from here.
    puts: u64,
}

impl Kept {
    fn place(&mut self, desk: &Desk, what: What, at: Option<(f64, f64)>) {
        place_into(&mut self.values, what, at);
        self.wanted = wanted_of(&self.values);
        self.puts += 1;
        desk.put(Paper::Place(what, at));
    }

    /// What the player did to a sample on the screen: where it stands, how large it is.
    fn moved(&mut self, desk: &Desk, m: Moved) {
        if let Some(size) = m.size {
            size_into(&mut self.values, m.what, size);
            self.wanted = wanted_of(&self.values);
            self.puts += 1;
            desk.put(Paper::Size(m.what, size));
        }
        if m.at.is_some() {
            self.place(desk, m.what, m.at);
        }
    }

    /// The file as it was after so many of the changes from here: one that not all of them are in yet is an old one.
    fn read(&mut self, puts: u64, values: Map<String, Value>) {
        if puts == self.puts {
            self.wanted = wanted_of(&values);
            self.values = values;
        }
    }
}

/// What the loop has for the files.
enum Paper {
    /// What the page shows, for `hosted\status.json` (of several that wait, the last).
    Status(String),
    /// Lines for the log, and when they were noted (ms since 1970).
    Notes(i64, Vec<String>),
    /// A picture in which something could not be read.
    Miss(rows::Mat),
    /// Where the player put one of the two (None: back beside the game's own).
    Place(What, Option<(f64, f64)>),
    /// How large the player made one of them (percent of the game's own).
    Size(What, u32),
    /// Where the game's list was found for sure.
    List(std::collections::HashMap<(i32, i32), Place>),
    /// The program ends.
    Leave,
}

/// What the files have for the loop.
enum News {
    /// A command of the page's, or aLogs' `quit`.
    Command(Value),
    /// The settings as they are in the file, and how many of the loop's own changes are in them.
    Settings(u64, Map<String, Value>),
}

/// Everything that touches a file, on a thread of its own. Adding one line to the log took more than a second now and
/// then (a virus scanner looks at it, the disk is the game's just now), and it was done just as rows came or went: the
/// feed stood still that long. The loop itself waits for no file.
struct Desk {
    papers: Sender<Paper>,
    news: Receiver<News>,
}

impl Desk {
    fn new(data: &Path, settings: Settings) -> Desk {
        let ((papers, todo), (tell, news)) = (channel(), channel());
        let data = data.to_path_buf();
        std::thread::Builder::new().name("files".into()).spawn(move || Desk::sit(&data, settings, &todo, &tell)).expect("no thread for the files");
        Desk { papers, news }
    }

    fn put(&self, paper: Paper) {
        let _ = self.papers.send(paper);
    }

    /// The program ends: what waits is written first, but no longer waited for than aLogs waits for the program.
    fn leave(self) {
        self.put(Paper::Leave);
        let until = Instant::now() + Duration::from_millis(1500);
        // (the thread's end closes the channel)
        while self.news.recv_timeout(until.saturating_duration_since(Instant::now())).is_ok() {}
    }

    fn sit(data: &Path, mut settings: Settings, todo: &Receiver<Paper>, tell: &Sender<News>) {
        let status_file = data.join("hosted").join("status.json");
        let (mut looked, mut puts, mut told, mut leaving, mut rank) = (Instant::now(), 0, 0, false, 0);
        while !leaving {
            // (what the page or aLogs says is not to wait for a turn while every core is busy)
            ordinary_rank(&mut rank);
            let mut status = None;
            let mut paper = todo.recv_timeout(Duration::from_millis(250).saturating_sub(looked.elapsed())).ok();
            while let Some(p) = paper {
                match p {
                    Paper::Status(text) => status = Some(text),
                    Paper::Notes(at, lines) => note(data, at, &lines),
                    Paper::Miss(m) => keep_miss(data, &m),
                    Paper::Place(what, at) => {
                        settings.put_place(what, at);
                        puts += 1;
                    }
                    Paper::Size(what, size) => {
                        settings.put(|values| size_into(values, what, size));
                        puts += 1;
                    }
                    Paper::List(list) => {
                        settings.put_list(&list);
                        puts += 1;
                    }
                    Paper::Leave => leaving = true,
                }
                paper = todo.try_recv().ok();
            }
            if let Some(text) = status {
                let _ = write_whole(&status_file, text.as_bytes());
            }
            // four times a second: what does the page ask, did the settings change
            if looked.elapsed() >= Duration::from_millis(250) {
                looked = Instant::now();
                for cmd in take_commands(&data.join("hosted")) {
                    let _ = tell.send(News::Command(cmd));
                }
                if settings.reload_if_changed() || puts != told {
                    told = puts;
                    let _ = tell.send(News::Settings(puts, settings.values.clone()));
                }
            }
        }
        let _ = fs::remove_file(status_file);
    }
}

/// The plug-in's own log, `log.txt` in its data folder: what the feed noted, each line with the time (UTC). Kept
/// short: at a quarter of a megabyte the file becomes `log.txt.1` and a new one is begun.
fn note(data: &Path, at: i64, lines: &[String]) {
    let path = data.join("log.txt");
    if fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
        let _ = fs::rename(&path, data.join("log.txt.1"));
    }
    let s = at / 1000;
    let text: String = lines.iter().map(|line| format!("{:02}:{:02}:{:02} {line}\n", s / 3600 % 24, s / 60 % 60, s % 60)).collect();
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = std::io::Write::write_all(&mut f, text.as_bytes());
    }
}

/// With the setting `keep_misses`: a part of the game's picture in which a bar was seen that never became a row, as
/// a picture in `misses` in the data folder (the last twenty are kept). It stays on this PC.
fn keep_miss(data: &Path, m: &rows::Mat) {
    let dir = data.join("misses");
    if fs::create_dir_all(&dir).is_err() || m.c != 4 || m.w == 0 || m.h == 0 {
        return;
    }
    let mut kept: Vec<PathBuf> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "bmp")).collect();
    kept.sort();
    for old in kept.iter().take(kept.len().saturating_sub(19)) {
        let _ = fs::remove_file(old);
    }
    // (a picture as Windows' own kind of file: four bytes a pixel, the top line first)
    let mut file = Vec::with_capacity(54 + m.data.len());
    file.extend_from_slice(b"BM");
    file.extend_from_slice(&((54 + m.data.len()) as u32).to_le_bytes());
    file.extend_from_slice(&[0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0]);
    file.extend_from_slice(&(m.w as i32).to_le_bytes());
    file.extend_from_slice(&(-(m.h as i32)).to_le_bytes());
    file.extend_from_slice(&[1, 0, 32, 0, 0, 0, 0, 0]);
    file.extend_from_slice(&(m.data.len() as u32).to_le_bytes());
    file.extend_from_slice(&[0; 16]);
    file.extend_from_slice(&m.data);
    let _ = fs::write(dir.join(format!("{}.bmp", capture::now_ms())), file);
}

/// The loop's turns so far: that it goes on.
static BEAT: AtomicU64 = AtomicU64::new(0);

/// Should the loop ever hang for ten seconds (a graphics driver that never answers), the program ends itself: its
/// window would stay on the game with old rows on it otherwise. aLogs starts it again.
fn ends_when_stuck() {
    let _ = std::thread::Builder::new().name("watch".into()).stack_size(64 * 1024).spawn(|| {
        // (counted in this thread's own seconds, not by the clock: a PC that slept is no hang)
        let (mut last, mut still) = (0, 0);
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let now = BEAT.load(Ordering::Relaxed);
            still = if now == last { still + 1 } else { 0 };
            last = now;
            if still >= 10 {
                ends_soon();
                #[cfg(windows)]
                unsafe {
                    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
                    TerminateProcess(GetCurrentProcess(), 3);
                }
                std::process::abort();
            }
        }
    });
}

/// Every thread of this program gets an ordinary rank before the program ends. Windows ends a program only when each of its
/// threads has had a turn to end, and the graphics device's helpers have the lowest rank there is: while every processor
/// core is busy (the game) they get none for seconds, and aLogs waits three for a plug-in to be gone.
fn ends_soon() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
        use windows_sys::Win32::System::Threading::{
            GetCurrentProcess, NORMAL_PRIORITY_CLASS, OpenThread, SetPriorityClass, SetThreadPriority, THREAD_PRIORITY_HIGHEST, THREAD_SET_INFORMATION,
            THREAD_SET_LIMITED_INFORMATION,
        };
        // (aLogs starts it below normal, where the highest rank is no more than an ordinary one)
        SetPriorityClass(GetCurrentProcess(), NORMAL_PRIORITY_CLASS);
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if all == INVALID_HANDLE_VALUE {
            return;
        }
        let mut thread = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..std::mem::zeroed() };
        let mut more = Thread32First(all, &mut thread);
        while more != 0 {
            if thread.th32OwnerProcessID == std::process::id() && thread.tpBasePri < 8 {
                let own = OpenThread(THREAD_SET_INFORMATION | THREAD_SET_LIMITED_INFORMATION, 0, thread.th32ThreadID);
                if !own.is_null() {
                    SetThreadPriority(own, THREAD_PRIORITY_HIGHEST);
                    CloseHandle(own);
                }
            }
            more = Thread32Next(all, &mut thread);
        }
        CloseHandle(all);
    }
}

/// What a minute of play cost: a line for the log, and the share of one processor core for the page.
struct Minute {
    began: Instant,
    /// What the counters were when it began: processor time, looks, pictures, rows lifted and checked, drawings.
    was: [u64; 6],
    longest: Duration,
    /// Of one processor core, in the last whole minute with the game in front (0 to 1).
    share: Option<f64>,
}

impl Minute {
    fn new() -> Minute {
        Minute { began: Instant::now(), was: [0; 6], longest: Duration::ZERO, share: None }
    }

    fn turn(&mut self, took: Duration) {
        self.longest = self.longest.max(took);
    }

    fn over(&mut self, feed: &mut Feed) {
        let took = self.began.elapsed();
        if took < Duration::from_secs(60) {
            return;
        }
        let (lifted, checked) = feed.work();
        let now = [processor_time_us(), feed.looks, feed.pictures, lifted, checked, feed.drawings];
        let n: [u64; 6] = std::array::from_fn(|i| now[i].saturating_sub(self.was[i]));
        // (a minute in which the game was in front for most of it)
        if n[1] > 100 {
            self.share = Some(n[0] as f64 / 1e6 / took.as_secs_f64());
            feed.notes.push(format!(
                "a minute: {:.0} ms of processor time, {} looks ({} new pictures), {} rows lifted and {} only checked, {} drawings; the longest turn {:.1} ms",
                n[0] as f64 / 1e3, n[1], n[2], n[3], n[4], n[5], self.longest.as_secs_f64() * 1e3
            ));
        }
        *self = Minute { began: Instant::now(), was: now, longest: Duration::ZERO, share: self.share };
    }
}

/// The processor time this program has used so far (microseconds).
fn processor_time_us() -> u64 {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut a, mut b, mut kernel, mut user) = (zero, zero, zero, zero);
        if GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut kernel, &mut user) != 0 {
            let us = |t: FILETIME| ((u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)) / 10;
            return us(kernel) + us(user);
        }
    }
    0
}

/// What the page shows of the program. `cost`: the share of one processor core it used in the last minute.
fn status(feed: &Feed, wanted: &Wanted, started: i64, cost: Option<f64>) -> Value {
    let why = if let State::NoWindow(why) = &feed.state { why.as_str() } else { "" };
    let ((rows, catches), others) = if matches!(feed.state, State::Watching(_)) { (feed.on_screen(), feed.others_on_screen()) } else { ((0, 0), 0) };
    let state = feed.state.name();
    json!({
        "time": capture::now_ms(),
        "started": started,
        "state": state,
        "why": why,
        "rows": rows,
        "catches": catches,
        "others": others,
        "repeats": feed.repeats,
        "was_shown": feed.was_shown,
        "moving": feed.moving().map(What::name),
        "waiting": feed.waiting,
        "cant_hide": feed.cant_hide,
        "over_rows": feed.over_rows,
        "cost": cost.map(|c| (c * 10000.0).round() / 10000.0),
        "placed": {"rows": wanted.rows_at.is_some(), "catch": wanted.catch_at.is_some(), "others": wanted.others_at.is_some()},
        "game": feed.game.filter(|g| g.size.0 > 0 && g.size.1 > 0).map(|g| json!({"width": g.size.0, "height": g.size.1})),
        "screen_copy": feed.screen_copy,
        "looks": feed.looks,
        "pictures": feed.pictures,
        "shown": feed.shown_rows,
        "caught": feed.shown_catches,
        "told": feed.shown_others,
    })
}

/// No window of Windows' own over the game should this program fail ("has stopped working"): it ends, and aLogs starts
/// it again.
fn no_dialogs() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode};
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    }
}

/// Tells Windows this program counts in real pixels: without it, a PC with display scaling above 100% reports a
/// smaller game window than there is, and what is drawn lands in the wrong place.
fn real_pixels() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// For the other plug-ins that draw over the game (Idyll Helper's and Sanctum Helper's maps): a named Windows event,
/// `Local\AniiLogs.PickupFeed.Running`, that is there for as long as this program runs (Windows takes it away when
/// the program ends, however it ends). Where aLogs copies the screen to see the game (Windows 10), the rows under such
/// a map are in aLogs' picture only if the map's window stays out of screen copies; a map that looks for this event
/// (OpenEventW) can do so only while someone is there to read under it, and stay in the player's own screenshots and
/// recordings the rest of the time. Nothing is ever signalled through it: that it exists is all it says.
struct Running(#[cfg(windows)] windows_sys::Win32::Foundation::HANDLE);

fn says_it_runs() -> Running {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::CreateEventW;
        let name: Vec<u16> = "Local\\AniiLogs.PickupFeed.Running".encode_utf16().chain([0]).collect();
        Running(unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) })
    }
    #[cfg(not(windows))]
    Running()
}

impl Drop for Running {
    fn drop(&mut self) {
        #[cfg(windows)]
        if !self.0.is_null() {
            unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
        }
    }
}

/// This program's threads get the rank of an ordinary program's, whatever aLogs starts its plug-ins at (below
/// normal, unless General > Priority says otherwise). One step lower, and while the game had every core of the processor
/// busy they got no turn for up to 1.7 seconds: rows the game had long taken away stood that long. A step higher, and it
/// would come before the game. Their turns are over within a few thousandths of a second, so the game loses nothing by
/// them. (`was`: the rank it has; the program's own may change at any time.)
fn ordinary_rank(was: &mut i32) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{
            ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, GetCurrentThread, GetPriorityClass, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
            THREAD_PRIORITY_LOWEST, THREAD_PRIORITY_NORMAL,
        };
        // (the lowest and the highest within a class lie two steps from its middle, as the next classes do)
        let rank = match GetPriorityClass(GetCurrentProcess()) {
            BELOW_NORMAL_PRIORITY_CLASS => THREAD_PRIORITY_HIGHEST,
            ABOVE_NORMAL_PRIORITY_CLASS => THREAD_PRIORITY_LOWEST,
            _ => THREAD_PRIORITY_NORMAL,
        };
        if rank != *was && SetThreadPriority(GetCurrentThread(), rank) != 0 {
            *was = rank;
        }
    }
    #[cfg(not(windows))]
    let _ = was;
}

/// `--parent <pid>` and `--data <folder>` (also ALOGS_PLUGIN_DATA).
fn args() -> (Option<u32>, PathBuf) {
    let mut parent = None;
    let mut data = std::env::var_os("ALOGS_PLUGIN_DATA").map(PathBuf::from);
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--parent" => parent = it.next().and_then(|p| p.parse().ok()),
            "--data" => data = it.next().map(PathBuf::from),
            _ => {}
        }
    }
    (parent, data.unwrap_or_else(|| PathBuf::from("data")))
}

/// Each `cmd-*.json` in `hosted`, read and deleted, in name order (the names sort by time).
fn take_commands(hosted: &Path) -> Vec<Value> {
    let Ok(dir) = fs::read_dir(hosted) else { return Vec::new() };
    let mut files: Vec<PathBuf> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("cmd-") && name.ends_with(".json")
        })
        .collect();
    files.sort();
    let mut out = Vec::new();
    for p in files {
        let cmd = fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let _ = fs::remove_file(&p);
        out.extend(cmd);
    }
    out
}

/// Which of them a command of the page is about (`"what"`), the rows where it says nothing.
fn what_of(cmd: &Value) -> What {
    let name = cmd.get("what").and_then(Value::as_str).unwrap_or("");
    What::ALL.into_iter().find(|w| w.name() == name).unwrap_or(What::Rows)
}

/// The plug-in's settings.json: where the player put the feed (`x`, `y`: shares of the game's picture across and
/// down, of the feed's corner), the notice of a catch (`catch_x`, `catch_y`) and the game's other messages (`others_x`,
/// `others_y`), how large each is shown (`size`, `catch_size`, `others_size`: percent of the game's own, 100 where nothing is
/// said), whether each is wanted (`rows`, `catch`, `others`: true where nothing is said), also while nothing lies on the
/// game's own (`always`: false where nothing is said); and, for all of them, how they come (`comes`), how they go (`goes`:
/// `Way::name`), how long that takes (`moves`, seconds) and how long they stay in between (`stays`, seconds), each as the
/// game's own do where nothing is said. Its page writes it through aLogs too; this program writes it when the
/// player has moved something on the screen, or made it larger or smaller there.
struct Settings {
    path: PathBuf,
    seen: Option<SystemTime>,
    values: Map<String, Value>,
}

impl Settings {
    fn load(data: &Path) -> Settings {
        let mut s = Settings { path: data.join("settings.json"), seen: None, values: Map::new() };
        s.reload_if_changed();
        s
    }

    /// The file as it is now: nothing in it where there is none; None where it is there and cannot be read just now
    /// (aLogs is writing it, something else has it open).
    fn read(&self) -> Option<Map<String, Value>> {
        match fs::read_to_string(&self.path) {
            Ok(t) => serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok().and_then(|v| v.as_object().cloned()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Map::new()),
            Err(_) => None,
        }
    }

    /// Whether it was read again.
    fn reload_if_changed(&mut self) -> bool {
        let modified = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if modified != self.seen
            && let Some(values) = self.read()
        {
            self.seen = modified;
            self.values = values;
            return true;
        }
        false
    }

    /// A change put into the file as it is now, so nothing else in it is lost (what was read last, where it cannot
    /// be read just now).
    fn put(&mut self, change: impl Fn(&mut Map<String, Value>)) {
        let modified = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
        // (another program may have the file open just now, as one that looks for viruses: tried again for a second, each time
        // with what is in the file then: the page may have changed something meanwhile)
        for _ in 0..20 {
            let was = modified(&self.path);
            let mut values = self.read().unwrap_or_else(|| self.values.clone());
            change(&mut values);
            let Ok(text) = serde_json::to_string_pretty(&Value::Object(values.clone())) else { return };
            self.values = values;
            if write_whole_if(&self.path, text.as_bytes(), || modified(&self.path) == was).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        self.seen = modified(&self.path);
    }

    /// Where the game's list was found for sure, by the size of the game's picture ("3840x2160": pixels to one of the
    /// interface's units, the list's left edge, its top): the next run looks there from the start.
    fn list(&self) -> std::collections::HashMap<(i32, i32), Place> {
        let mut out = std::collections::HashMap::new();
        for (size, at) in self.values.get("list").and_then(Value::as_object).into_iter().flatten() {
            let numbers: Vec<f64> = at.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
            if let (Some((w, h)), [k, left, top]) = (size.split_once('x'), numbers.as_slice())
                && let (Ok(w), Ok(h)) = (w.parse(), h.parse())
                && *k > 0.0
            {
                out.insert((w, h), Place { k: *k, left: *left, top: *top });
            }
        }
        out
    }

    fn put_list(&mut self, list: &std::collections::HashMap<(i32, i32), Place>) {
        let round = |v: f64| (v * 10000.0).round() / 10000.0;
        let list: Map<String, Value> = list.iter().map(|((w, h), p)| (format!("{w}x{h}"), json!([round(p.k), round(p.left), round(p.top)]))).collect();
        self.put(|values| {
            values.insert("list".into(), Value::Object(list.clone()));
        });
    }

    fn wanted(&self) -> Wanted {
        wanted_of(&self.values)
    }

    /// Where the place of each is kept.
    fn keys(what: What) -> (&'static str, &'static str) {
        match what {
            What::Rows => ("x", "y"),
            What::Catch => ("catch_x", "catch_y"),
            What::Others => ("others_x", "others_y"),
        }
    }

    /// Where the size of each is kept.
    fn size_key(what: What) -> &'static str {
        match what {
            What::Rows => "size",
            What::Catch => "catch_size",
            What::Others => "others_size",
        }
    }

    /// The place kept (None: back beside the game's own): into the file as it is now, so nothing else in it is lost.
    fn put_place(&mut self, what: What, at: Option<(f64, f64)>) {
        self.put(|values| place_into(values, what, at));
    }
}

/// What the player wants to see, and where they put it (None: beside the game's own).
fn wanted_of(values: &Map<String, Value>) -> Wanted {
    let share = |k: &str| values.get(k).and_then(Value::as_f64).filter(|v| v.is_finite());
    let on = |k: &str| values.get(k).and_then(Value::as_bool).unwrap_or(true);
    let at = |what| {
        let (x, y) = Settings::keys(what);
        Some((share(x)?, share(y)?))
    };
    let always = values.get("always").and_then(Value::as_bool).unwrap_or(false);
    let sizes = What::ALL.map(|what| share(Settings::size_key(what)).map_or(100, |v| (v.round() as u32).clamp(*feed::SIZES.start(), *feed::SIZES.end())));
    Wanted { rows: on("rows"), catch: on("catch"), others: on("others"), always, rows_at: at(What::Rows), catch_at: at(What::Catch), others_at: at(What::Others), sizes, motion: motion_of(values) }
}

/// How what is shown comes, stays and goes. (What is not among the ways, or no number, is as if nothing had been said.)
fn motion_of(values: &Map<String, Value>) -> Motion {
    let way = |k: &str| values.get(k).and_then(Value::as_str).and_then(|name| Way::ALL.into_iter().find(|w| w.name() == name));
    let long = |k: &str, within: &std::ops::RangeInclusive<f64>| values.get(k).and_then(Value::as_f64).filter(|v| v.is_finite() && *v > 0.0).map(|v| v.clamp(*within.start(), *within.end()));
    Motion { comes: way("comes"), goes: way("goes"), moves: long("moves", &stage::MOVES), stays: long("stays", &stage::STAYS) }
}

/// How large one of them is shown, among the settings (100, as large as the game's own: nothing is said).
fn size_into(values: &mut Map<String, Value>, what: What, size: u32) {
    match size {
        100 => drop(values.remove(Settings::size_key(what))),
        _ => drop(values.insert(Settings::size_key(what).into(), json!(size))),
    }
}

/// The place of one of the two among the settings (None: none, it stands beside the game's own).
fn place_into(values: &mut Map<String, Value>, what: What, at: Option<(f64, f64)>) {
    let (kx, ky) = Settings::keys(what);
    match at {
        Some((x, y)) => {
            values.insert(kx.into(), json!((x * 10000.0).round() / 10000.0));
            values.insert(ky.into(), json!((y * 10000.0).round() / 10000.0));
        }
        None => {
            values.remove(kx);
            values.remove(ky);
        }
    }
}

/// Writes a file whole: to `<file>.tmp`, then renamed over it, so nobody reads half a file.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    write_whole_if(path, bytes, || true)
}

/// The same, if that is still so right before the old file goes.
fn write_whole_if(path: &Path, bytes: &[u8], still: impl FnOnce() -> bool) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes)?;
    if still() { fs::rename(&tmp, path) } else { Err(std::io::ErrorKind::Other.into()) }
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return false;
        }
        let alive = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
        CloseHandle(h);
        alive
    }
}

#[cfg(not(windows))]
fn process_alive(_: u32) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// While the program runs, others can see that it does: the named event is there, and gone when it is let go.
    #[cfg(windows)]
    #[test]
    fn others_can_see_that_it_runs() {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::OpenEventW;
        let name: Vec<u16> = "Local\\AniiLogs.PickupFeed.Running".encode_utf16().chain([0]).collect();
        // (SYNCHRONIZE: all a looker needs)
        let there = || unsafe {
            let h = OpenEventW(0x0010_0000, 0, name.as_ptr());
            !h.is_null() && CloseHandle(h) != 0
        };
        let running = says_it_runs();
        assert!(there());
        drop(running);
        // (another Pickup Feed may be running on this PC while the tests run: then it is there still)
        let _ = there();
    }

    /// The page has a line for everything the program can say it is doing.
    #[test]
    fn the_page_knows_every_state() {
        let page = include_str!("../page/index.html");
        for state in State::all() {
            assert!(page.contains(&format!("\"{}\":", state.name())), "the page has no line for {}", state.name());
        }
    }

    /// How things come, stay and go, as the page writes it: every way by its name, and what is no way and no number (or null:
    /// back to standard) as if nothing had been said.
    #[test]
    fn how_they_come_stay_and_go() {
        let of = |v: Value| wanted_of(v.as_object().unwrap()).motion;
        assert_eq!(of(json!({})), Motion::UNSET);
        assert_eq!(of(json!({ "comes": null, "goes": null, "moves": null, "stays": null })), Motion::UNSET);
        assert_eq!(of(json!({ "comes": "sideways", "goes": 3, "moves": "slow", "stays": 0 })), Motion::UNSET);
        for way in Way::ALL {
            assert_eq!(of(json!({ "comes": way.name() })), Motion { comes: Some(way), ..Motion::UNSET });
            assert_eq!(of(json!({ "goes": way.name() })), Motion { goes: Some(way), ..Motion::UNSET });
        }
        assert_eq!(of(json!({ "moves": 0.35, "stays": 7.5 })), Motion { moves: Some(0.35), stays: Some(7.5), ..Motion::UNSET });
        assert_eq!(of(json!({ "moves": 9, "stays": 900 })), Motion { moves: Some(1.5), stays: Some(15.0), ..Motion::UNSET });
        assert_eq!(of(json!({ "moves": 0.01, "stays": 0.2 })), Motion { moves: Some(0.1), stays: Some(1.0), ..Motion::UNSET });
        // (and the page offers just these)
        let page = include_str!("../page/index.html");
        for id in ["comes", "goes"] {
            let list = page.split_once(&format!("<select id=\"{id}\">")).unwrap().1.split_once("</select>").unwrap().0;
            let names: Vec<&str> = list.split("value=\"").skip(1).map(|v| v.split_once('"').unwrap().0).collect();
            assert_eq!(names, [""].into_iter().chain(Way::ALL.map(Way::name)).collect::<Vec<_>>(), "{id}");
        }
        assert!(page.contains(r#"id="moves" min="0.1" max="1.5""#) && page.contains(r#"id="stays" min="0" max="29" step="1""#));
    }

    /// The page asks the status only for what this program writes into it, gives only commands it takes, and calls
    /// each of the two kinds and its place what the settings call them.
    #[test]
    fn the_page_and_the_program_speak_of_the_same() {
        let (page, program) = (include_str!("../page/index.html"), include_str!("main.rs").replace('\r', ""));
        let status = program.split("fn status(").nth(1).and_then(|t| t.split("\n}\n").next()).expect("the status");
        let words = page.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'));
        let asked: Vec<&str> = words.filter_map(|w| w.strip_prefix("s.")?.split('.').next().filter(|n| !n.is_empty())).collect();
        assert!(asked.len() > 20, "only {asked:?} found in the page");
        for name in asked {
            assert!(status.contains(&format!("\"{name}\":")), "the page asks for {name}, which is not in the status");
        }
        let given: Vec<&str> = page.split("send(\"").skip(1).filter_map(|t| t.split('"').next()).collect();
        assert_eq!(given.len(), 4, "{given:?}");
        for command in given {
            assert!(program.contains(&format!("\"{command}\" =>")), "the page gives {command}, which this program doesn't take");
        }
        for (what, kind) in What::ALL.map(|w| (w, w.name())) {
            let (x, y) = Settings::keys(what);
            assert!(page.contains(&format!("[\"{kind}\", \"{x}\", \"{y}\"]")), "{kind}");
            assert!(page.contains(&format!("{kind}: \"{}\"", Settings::size_key(what))), "the page keeps the size of {kind} under another name");
            assert_eq!(what_of(&json!({"command": "move", "what": kind})), what);
        }
    }

    /// What a player reads: aLogs' own switch for Windows 10 by its name, a window over the game's corner only where
    /// aLogs copies the screen, and where the pictures it keeps are, and for how long.
    #[test]
    fn what_a_player_reads_is_so() {
        let plain = |t: &str| t.replace("<wbr>", "").replace("<span>", "").replace("</span>", "").split_whitespace().collect::<Vec<_>>().join(" ");
        let page = plain(include_str!("../page/index.html"));
        let texts = [("the page", page.clone()), ("README.md", plain(include_str!("../README.md"))), ("CHANGELOG.md", plain(include_str!("../CHANGELOG.md"))), ("plugin.json", plain(include_str!("../plugin.json")))];
        for (name, text) in texts {
            assert!(text.contains("Capture only the game window"), "{name} doesn't name what helps on Windows 10");
        }
        assert!(page.contains("s.over_rows && s.screen_copy"));
        assert!(page.contains(r"%LOCALAPPDATA%\aLogs\plugin-data\pickup-feed\misses") && page.contains("until you delete them"));
    }

    /// Commands are taken in the order they were given and each once; one that cannot be read is thrown away.
    #[test]
    fn commands_are_taken_in_order_and_once() {
        let dir = std::env::temp_dir().join(format!("pickup-feed-cmd-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("cmd-0002.json"), r#"{"command":"move-done"}"#).unwrap();
        fs::write(dir.join("cmd-0001.json"), r#"{"command":"move","from":"page"}"#).unwrap();
        fs::write(dir.join("cmd-0003.json"), "{ not json").unwrap();
        fs::write(dir.join("other.json"), "{}").unwrap();
        let got: Vec<String> = take_commands(&dir).iter().map(|c| c["command"].as_str().unwrap_or("").to_string()).collect();
        assert_eq!(got, ["move", "move-done"]);
        assert!(take_commands(&dir).is_empty() && dir.join("other.json").exists() && !dir.join("cmd-0003.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// The files' own thread: lines into the log, a place into the settings, the page's commands and settings to the
    /// loop, and at the end no status.
    #[test]
    fn the_files_have_their_own_thread() {
        let dir = std::env::temp_dir().join(format!("pickup-feed-desk-{}", std::process::id()));
        let hosted = dir.join("hosted");
        let _ = fs::create_dir_all(&hosted);
        fs::write(dir.join("settings.json"), r#"{"catch": false}"#).unwrap();
        let settings = Settings::load(&dir);
        let mut kept = Kept { wanted: settings.wanted(), values: settings.values.clone(), puts: 0 };
        let desk = Desk::new(&dir, settings);
        desk.put(Paper::Notes(3_723_000, vec!["one".into(), "two".into()]));
        kept.place(&desk, What::Rows, Some((0.25, 0.5)));
        let there = Wanted { rows: true, catch: false, others: true, always: false, rows_at: Some((0.25, 0.5)), catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET };
        assert_eq!(kept.wanted, there);
        // (what the file was before that change is not taken any more)
        kept.read(0, Map::new());
        assert_eq!(kept.wanted, there);
        desk.put(Paper::Status("{}".into()));
        write_whole(&hosted.join("cmd-1.json"), br#"{"command": "move"}"#).unwrap();
        // (as long as it takes on a PC that is busy to the last core)
        let (mut asked, mut read, until) = (false, false, Instant::now() + Duration::from_secs(30));
        while (!asked || !read || !hosted.join("status.json").exists()) && Instant::now() < until {
            match desk.news.recv_timeout(Duration::from_millis(50)) {
                Ok(News::Command(c)) => asked |= c["command"] == "move",
                Ok(News::Settings(puts, values)) => {
                    read |= puts == 1 && wanted_of(&values) == there;
                    kept.read(puts, values);
                }
                Err(_) => {}
            }
        }
        assert!(asked && read && kept.wanted == there && hosted.join("status.json").exists(), "asked {asked}, read {read}, {:?}", kept.wanted);
        desk.put(Paper::Status("{}".into()));
        desk.leave();
        // (`leave` waits a second and a half at the most: longer where the disk is slow, as on GitHub's machines)
        while hosted.join("status.json").exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!hosted.join("status.json").exists());
        assert_eq!(fs::read_to_string(dir.join("log.txt")).unwrap(), "01:02:03 one\n01:02:03 two\n");
        assert_eq!(Settings::load(&dir).wanted(), there);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_place_is_kept_and_nothing_else_in_the_file_is_lost() {
        let dir = std::env::temp_dir().join(format!("pickup-feed-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("settings.json"), "\u{feff}{\"other\": 7}").unwrap();
        let mut s = Settings::load(&dir);
        assert_eq!(s.wanted(), Wanted { rows: true, catch: true, others: true, always: false, rows_at: None, catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET });
        s.put_place(What::Rows, Some((0.123456, 0.5)));
        s.put_place(What::Catch, Some((0.7, 0.25)));
        assert_eq!(s.wanted(), Wanted { rows: true, catch: true, others: true, always: false, rows_at: Some((0.1235, 0.5)), catch_at: Some((0.7, 0.25)), others_at: None, sizes: [100; 3], motion: Motion::UNSET });
        let again = Settings::load(&dir);
        assert_eq!((again.wanted(), again.values.get("other").and_then(Value::as_i64)), (s.wanted(), Some(7)));
        // (each goes back to its first place by itself)
        s.put_place(What::Rows, None);
        let again = Settings::load(&dir);
        assert_eq!((again.wanted().rows_at, again.wanted().catch_at, again.values.get("other").and_then(Value::as_i64)), (None, Some((0.7, 0.25)), Some(7)));
        // (switched off on the page)
        fs::write(dir.join("settings.json"), r#"{"catch": false, "always": true, "other": 7}"#).unwrap();
        assert_eq!(Settings::load(&dir).wanted(), Wanted { rows: true, catch: false, others: true, always: true, rows_at: None, catch_at: None, others_at: None, sizes: [100; 3], motion: Motion::UNSET });
        // (how large: what the page or the wheel says, within what can be shown; back at 100 nothing is said)
        fs::write(dir.join("settings.json"), r#"{"size": 80, "catch_size": 900, "others_size": "large", "other": 7}"#).unwrap();
        let mut s = Settings::load(&dir);
        assert_eq!(s.wanted().sizes, [80, 200, 100]);
        s.put(|values| size_into(values, What::Rows, 100));
        s.put(|values| size_into(values, What::Others, 65));
        let again = Settings::load(&dir);
        assert_eq!((again.wanted().sizes, again.values.contains_key("size"), again.values.get("other").and_then(Value::as_i64)), ([100, 200, 65], false, Some(7)));
        // where the list was found, by the size of the game's picture
        let (own, middle) = (Place::of(3440, 1440), Place::all(3440, 1440)[1]);
        s.put_list(&[((3840, 2160), own), ((3440, 1440), middle)].into_iter().collect());
        let again = Settings::load(&dir);
        assert!(again.list()[&(3440, 1440)].near(&middle, 0.001, 0.1) && again.list().len() == 2 && again.values.get("other").and_then(Value::as_i64) == Some(7));
        // (what an earlier build kept, a number for the place, is as if nothing had been kept)
        fs::write(dir.join("settings.json"), r#"{"list": {"1920x1080": 0, "2560x1440": [0.5333, 62.9333, 793.6]}}"#).unwrap();
        assert_eq!(Settings::load(&dir).list().keys().copied().collect::<Vec<_>>(), [(2560, 1440)]);
        let _ = fs::remove_dir_all(&dir);
    }
}

/// What was tried on the settings (an attack on commit 4513905): each test says how it should be.
#[cfg(all(test, windows))]
mod attack {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    /// Another program has the file open for a moment (one that looks for viruses), and the page's change comes in as soon as
    /// it lets go: neither the page's nor the program's change is lost.
    #[test]
    fn a_change_of_the_pages_is_not_lost_while_the_file_is_held() {
        let dir = std::env::temp_dir().join(format!("pickup-feed-held-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("settings.json");
        let (mut lost, mut ours) = (0, 0);
        for _ in 0..20 {
            fs::write(&path, r#"{"size": 80}"#).unwrap();
            let mut s = Settings::load(&dir);
            // (1: others may read it, and neither write nor replace it)
            let held = fs::OpenOptions::new().read(true).share_mode(1).open(&path).unwrap();
            let theirs = path.clone();
            let other = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(120));
                drop(held);
                // (as aLogs' `plugin_save`: read, the change put in, written whole)
                let mut values = serde_json::from_str::<Value>(&fs::read_to_string(&theirs).unwrap()).unwrap();
                values["catch_size"] = json!(150);
                let tmp = theirs.with_extension("tmp");
                fs::write(&tmp, values.to_string()).unwrap();
                fs::rename(&tmp, &theirs).is_ok()
            });
            s.put_place(What::Rows, Some((0.25, 0.5)));
            let saved = other.join().unwrap();
            let now = Settings::load(&dir).wanted();
            lost += u32::from(saved && now.sizes[1] != 150);
            ours += u32::from(saved && now.rows_at.is_none());
        }
        let _ = fs::remove_dir_all(&dir);
        println!("of 20 times the page's change was lost {lost} times, the program's {ours}");
        // (without a lock between the two programs one can always fall between the other's reading and writing: here that is a
        // moment, and what is the program's own can be written by the page's old copy, which nothing here can help)
        assert!(lost <= 5, "{lost} of 20 times");
    }
}
