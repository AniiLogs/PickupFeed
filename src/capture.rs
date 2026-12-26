//! The game's picture: aLogs captures the game once and shares it with every plug-in through the named shared memory
//! `Local\aLogs.Capture.v2` (github.com/AniiLogs/aLogs, docs/shared-capture.md). A plug-in never captures the screen
//! on its own while aLogs runs; it says `"needs": ["capture"]` in plugin.json and reads this.
//!
//! Each reader has a request slot and a picture of its own in the mapping: it says which part of the game it needs
//! and how often, and the app copies that part off the graphics card at that pace. What a look costs is mostly the
//! look itself, not its bytes: where the app has to copy the screen to see the game (Windows 10 with the game in
//! front), every look that is due is a round of its capture. So Pickup Feed asks for little and seldom: a narrow part
//! where a row's bar is, five times a second, and the rows' own part only while there are rows; nothing at all while
//! the game is not in front, or while the meter has the app copy the game's window for a result or menu screen (where
//! the app copies the screen otherwise, each reader's look would then cost the game a held frame).
//!
//! The mapping exists only while the game does: no mapping is no picture, not an error.

use crate::rows::Mat;

/// (x, y, width, height).
pub type Rect = (i32, i32, i32, i32);

/// The layout (little-endian), from docs/shared-capture.md and the top of aLogs' crates/alogs-app/src/capture.rs.
const MAGIC: u32 = 0x5043_4C41; // "ALCP"
const HEADER: usize = 4096; // the pictures' bytes begin here
const CLIENT_W: usize = 16; // u32
const CLIENT_H: usize = 20; // u32
const FLAGS: usize = 28; // u32: bit 0 a picture is there; bit 1 it is a copy of the screen (windows over the game are in it)
const WINDOW: usize = 40; // u64: the game's window
/// (FLAGS, bits 4 to 7: where the picture is from. 3 a copy of the screen; 4 the game's window alone, at the readers'
/// own pace; 1 a copy of the game's window made for a moment only.)
pub const WINDOW_CAPTURE: u32 = 4;
// (60, u32: 1 while the player has the DPS meter switched off. That is the meter's switch: every other reader goes on
// getting its pictures, and this plug-in has a switch of its own.)
const CLEAN_UNTIL: usize = 1344; // u64 unix ms: a proof picture is being taken: no aLogs window may be in a copy of the screen
const GAME_ONLY_UNTIL: usize = 1792; // u64 unix ms: the meter has the app copy the game's window alone (a result, Party or menu screen)
const HEARTBEAT: usize = 2048; // u64 unix ms: the app's capture is alive
/// Request slots, 16 bytes each: wanted until (u64 unix ms), the pace asked (u32 ms), the reader (u32). The last of
/// the sixteen is the app's own.
const SLOTS: usize = 15;
const SLOT_BASE: usize = 64;
/// Picture slots, 64 bytes each: 0 the part wanted as shares of the client area (u16 x0, y0, x1, y1 of 65535); 8 the
/// request's number (u32, the reader's); 12 the request the picture is for (u32, the app's); 16 a sequence number (u64,
/// odd while the app writes the picture, another one for other pixels); 24 when it was taken (u64 unix ms); 32 where
/// its bytes begin, from HEADER (u32); 36 bytes a row (u32; 0: the picture is in parts); 40 its place in client pixels
/// (u16 x, y, w, h); 48 flags as FLAGS; 56 the client size it was taken at (u16 w, h); 60 the shrink asked (u8); 61
/// the shrink used (u8).
const PICTURE_BASE: usize = 320;
const PICTURE: usize = 64;
/// A reader's separate parts, 120 bytes each slot, their count (u32) first: 0 for one area. Left by a slot's last
/// reader it would make the app hand the picture over in parts.
const PARTS_BASE: usize = 2056;
const PARTS: usize = 120;
/// Where the aLogs programs say their own windows over the game are (the meter, Sanctum Helper, the app's button):
/// 144 bytes each: updated (u64 unix ms), the program (u32), how many (u32), then up to 8 boxes of four i32 (left, top,
/// right, bottom on the screen). One not updated for 3 s is stale.
const OVERLAY_BASE: usize = 1352;
const OVERLAY_BLOCK: usize = 144;
const OVERLAYS: usize = 3;
/// A heartbeat older than this: the app is gone.
const STALE_MS: i64 = 5000;

pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// The mapping, open for as long as this lives.
struct View {
    #[cfg(windows)]
    handle: windows_sys::Win32::Foundation::HANDLE,
    base: *mut u8,
    /// How many bytes of it there are.
    len: usize,
}

impl View {
    #[cfg(windows)]
    fn open() -> Option<View> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Memory::{FILE_MAP_READ, FILE_MAP_WRITE, MEMORY_BASIC_INFORMATION, MapViewOfFile, OpenFileMappingW, VirtualQuery};
        let name: Vec<u16> = "Local\\aLogs.Capture.v2".encode_utf16().chain([0]).collect();
        unsafe {
            let handle = OpenFileMappingW(FILE_MAP_READ | FILE_MAP_WRITE, 0, name.as_ptr());
            if handle.is_null() {
                return None;
            }
            // (size 0: the whole mapping)
            let view = MapViewOfFile(handle, FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, 0);
            if view.Value.is_null() {
                CloseHandle(handle);
                return None;
            }
            let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            let told = VirtualQuery(view.Value, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
            let v = View { handle, base: view.Value as *mut u8, len: if told == 0 { 0 } else { info.RegionSize } };
            (v.len > HEADER && v.u32(0) == MAGIC).then_some(v)
        }
    }

    #[cfg(not(windows))]
    fn open() -> Option<View> {
        None
    }

    // (the app writes these while we read: each is read once, as it is at that moment)
    fn u8(&self, at: usize) -> u8 {
        unsafe { std::ptr::read_volatile(self.base.add(at)) }
    }
    fn u16(&self, at: usize) -> u16 {
        u16::from_le_bytes(unsafe { std::ptr::read_volatile(self.base.add(at) as *const [u8; 2]) })
    }
    fn u32(&self, at: usize) -> u32 {
        u32::from_le_bytes(unsafe { std::ptr::read_volatile(self.base.add(at) as *const [u8; 4]) })
    }
    fn u64(&self, at: usize) -> u64 {
        u64::from_le_bytes(unsafe { std::ptr::read_volatile(self.base.add(at) as *const [u8; 8]) })
    }
    fn set_u8(&self, at: usize, v: u8) {
        unsafe { std::ptr::write_volatile(self.base.add(at), v) }
    }
    fn set_u16(&self, at: usize, v: u16) {
        unsafe { std::ptr::write_volatile(self.base.add(at) as *mut [u8; 2], v.to_le_bytes()) }
    }
    fn set_u32(&self, at: usize, v: u32) {
        unsafe { std::ptr::write_volatile(self.base.add(at) as *mut [u8; 4], v.to_le_bytes()) }
    }
    fn set_u64(&self, at: usize, v: u64) {
        unsafe { std::ptr::write_volatile(self.base.add(at) as *mut [u8; 8], v.to_le_bytes()) }
    }
    /// A picture's sequence number, read between two fences: odd while the app writes the picture.
    fn seq(&self, at: usize) -> u64 {
        use std::sync::atomic::{Ordering, fence};
        fence(Ordering::SeqCst);
        let s = self.u64(at);
        fence(Ordering::SeqCst);
        s
    }
}

impl Drop for View {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::System::Memory::{MEMORY_MAPPED_VIEW_ADDRESS, UnmapViewOfFile};
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.base as _ });
            windows_sys::Win32::Foundation::CloseHandle(self.handle);
        }
    }
}

/// What the app says of the game without a picture being asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Game {
    /// The game's window, and the size of its picture (its client area, in pixels). Both nothing until the app has
    /// taken a first picture for some reader (`Reader::wake`).
    pub window: usize,
    pub size: (i32, i32),
    /// The app has a picture of it.
    pub pictured: bool,
    /// The app's newest picture is a copy of the screen: every window over the game is in it.
    pub screen_copy: bool,
    /// Where the app's newest picture is from: `WINDOW_CAPTURE`, or another of the ways it has.
    pub source: u32,
    /// A leaderboard proof is being taken: until it is done, no window of ours may be in a copy of the screen.
    pub clean: bool,
    /// The meter has the app copy the game's window alone now (a result, Party or menu screen is up). Where the app
    /// copies the screen otherwise, a look then costs the game a held frame, so nobody else looks; where it has the
    /// game's window alone at all times (Windows 11) nothing changes for the others.
    pub burst: bool,
}

/// What a look gave.
pub enum Look {
    /// The part asked for, four bytes a pixel (blue, green, red first).
    Fresh(Mat),
    /// The very pixels of the look before, and the app has looked again since: nothing has changed in that part.
    Same,
    /// The app has not looked again since the look before: there is a picture in a moment.
    Late,
    /// No picture of that part now: just asked for, the game's window is another or has another size, the app is busy.
    None,
}

/// A part of a client area as shares of it (0 to 65535), outward: (left, top, right, bottom).
fn share(sub: Rect, cw: i32, ch: i32) -> [u16; 4] {
    let (cw, ch) = (i64::from(cw.max(1)), i64::from(ch.max(1)));
    let x0 = (i64::from(sub.0.max(0)) * 65535 / cw).min(65534);
    let y0 = (i64::from(sub.1.max(0)) * 65535 / ch).min(65534);
    // (an end of 0 would ask for the whole picture)
    let x1 = 65535.min((i64::from(sub.0 + sub.2) * 65535 + cw - 1) / cw).max(x0 + 1);
    let y1 = 65535.min((i64::from(sub.1 + sub.3) * 65535 + ch - 1) / ch).max(y0 + 1);
    [x0 as u16, y0 as u16, x1 as u16, y1 as u16]
}

fn meet(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.0.max(b.0), a.1.max(b.1));
    let (x1, y1) = ((a.0 + a.2).min(b.0 + b.2), (a.1 + a.3).min(b.1 + b.3));
    if x1 <= x0 || y1 <= y0 { (0, 0, 0, 0) } else { (x0, y0, x1 - x0, y1 - y0) }
}

/// An app made up for the tests: it serves a reader as aLogs does, in a time of its own.
#[cfg(test)]
pub trait MadeUp {
    fn read(&mut self, part: Rect, every_ms: u32, again: bool) -> Look;
    fn pace(&mut self, every_ms: u32);
    /// How long ago the picture handed over last was taken (ms).
    fn age(&self) -> u64;
}

/// This program's reader of the shared picture: one request slot, asking for one part at one pace at a time.
pub struct Reader {
    #[cfg(test)]
    pub made_up: Option<std::rc::Rc<std::cell::RefCell<dyn MadeUp>>>,
    owner: u32,
    view: Option<View>,
    next_open: i64,
    slot: Option<usize>,
    /// What is asked for now (as shares) and the request's number.
    asked: [u16; 4],
    request: u32,
    /// The picture handed over last: its slot, sequence number and part.
    had: Option<(usize, u64, Rect)>,
    /// When the app took the picture handed over last (unix ms), and when it last served this reader at all; a
    /// request that is not served is made anew.
    taken: i64,
    served: i64,
    /// A picture that is the very one of the look before is handed over all the same, once the app has looked again:
    /// a look that something new waits for (rows.rs `Rows::waits`).
    pub again: bool,
    /// The last picture read was a copy of the screen: windows over the game are in it.
    pub screen_copy: bool,
    /// The room of a picture that was looked at and given back, for the next one.
    spare: Vec<u8>,
}

impl Reader {
    pub fn new() -> Reader {
        Reader {
            #[cfg(test)]
            made_up: None,
            owner: std::process::id(), view: None, next_open: 0, slot: None, asked: [0; 4], request: 0, had: None, taken: 0, served: 0, again: false, screen_copy: false, spare: vec![] }
    }

    /// A picture that has been looked at: its room is used for the next one (a new megabyte or two from Windows at
    /// every look costs more than the copy).
    pub fn done_with(&mut self, picture: Mat) {
        self.spare = picture.data;
    }

    /// How long ago the app took the picture handed over last: it takes the next one at the pace asked for, counted from
    /// then, so a look timed by this finds it while it is new.
    pub fn age(&self) -> std::time::Duration {
        #[cfg(test)]
        if let Some(app) = &self.made_up {
            return std::time::Duration::from_millis(app.borrow().age());
        }
        std::time::Duration::from_millis((now_ms() - self.taken).max(0) as u64)
    }

    /// The mapping, opened again every two seconds while there is none (no game, or aLogs not running).
    fn view(&mut self) -> Option<&View> {
        #[cfg(test)]
        if self.made_up.is_some() {
            return None;
        }
        let now = now_ms();
        if self.view.is_none() && now >= self.next_open {
            self.next_open = now + 2000;
            self.view = View::open();
            (self.slot, self.had) = (None, None);
        }
        // (the app is gone, its mapping still there for a moment)
        if let Some(v) = &self.view {
            let beat = v.u64(HEARTBEAT) as i64;
            if beat != 0 && now - beat > STALE_MS {
                self.view = None;
                (self.slot, self.had) = (None, None);
            }
        }
        self.view.as_ref()
    }

    /// The game as the app has it now; None while there is no shared capture.
    pub fn game(&mut self) -> Option<Game> {
        let v = self.view()?;
        let now = now_ms();
        Some(Game {
            window: v.u64(WINDOW) as usize,
            size: (v.u32(CLIENT_W) as i32, v.u32(CLIENT_H) as i32),
            pictured: v.u32(FLAGS) & 1 == 1,
            screen_copy: v.u32(FLAGS) & 2 != 0,
            source: v.u32(FLAGS) >> 4 & 15,
            clean: (v.u64(CLEAN_UNTIL) as i64) > now,
            burst: (v.u64(GAME_ONLY_UNTIL) as i64) > now,
        })
    }

    /// The slot this reader asks through: its own still, or a free one taken (and cleaned of what its last reader left).
    fn slot(&mut self) -> Option<usize> {
        let (owner, now) = (self.owner, now_ms());
        let v = self.view.as_ref()?;
        if self.slot.is_none_or(|s| v.u32(SLOT_BASE + s * 16 + 12) != owner) {
            let free = (0..SLOTS).find(|i| v.u32(SLOT_BASE + i * 16 + 12) == owner).or_else(|| (0..SLOTS).find(|i| (v.u64(SLOT_BASE + i * 16) as i64) < now))?;
            v.set_u8(PICTURE_BASE + free * PICTURE + 60, 1); // (every pixel: no shrinking)
            v.set_u32(PARTS_BASE + free * PARTS, 0); // (one area, not parts)
            v.set_u32(SLOT_BASE + free * 16 + 12, owner);
            (self.slot, self.asked, self.had) = (Some(free), [0; 4], None);
        }
        self.slot
    }

    /// Says what is wanted: the part `shares` every `every_ms`, for the next two and a half seconds.
    fn ask(&mut self, shares: [u16; 4], every_ms: u32) -> Option<usize> {
        self.view()?;
        // (Asked for a while, and nothing came: another reader took the slot for its own for a moment, or left it in
        // parts. The slot is taken anew, and the request with it.)
        let now = now_ms();
        if self.slot.is_some() && now - self.served > 3000 {
            self.served = now;
            self.rest();
        }
        if self.slot.is_none() {
            self.served = now;
        }
        let slot = self.slot()?;
        let v = self.view.as_ref()?;
        let a = SLOT_BASE + slot * 16;
        v.set_u32(a + 8, every_ms.clamp(16, 2000));
        v.set_u64(a, (now_ms() + 2500) as u64);
        let at = PICTURE_BASE + slot * PICTURE;
        if shares != self.asked || v.u32(at + 8) != self.request {
            self.asked = shares;
            self.request = self.request % (u32::MAX - 1) + 1; // (never 0: that is "no picture")
            for (n, s) in shares.into_iter().enumerate() {
                v.set_u16(at + 2 * n, s);
            }
            v.set_u32(at + 8, self.request);
        }
        Some(slot)
    }

    /// The app has not said yet where the game is and how large (it does with the first picture it takes for anyone,
    /// and this reader may be the only one): asks for a speck of the picture, so that it takes one.
    pub fn wake(&mut self) {
        // (a line along its whole top: a window may hang over the screen's left edge, and asked for a part that is not on
        // the screen the app gives nothing and goes round without a pause)
        self.ask([0, 0, 65535, 64], 500);
    }

    /// The part asked for is wanted at another pace from now on.
    pub fn pace(&mut self, every_ms: u32) {
        #[cfg(test)]
        if let Some(app) = &self.made_up {
            app.borrow_mut().pace(every_ms);
        }
        if let (Some(v), Some(slot)) = (&self.view, self.slot)
            && v.u32(SLOT_BASE + slot * 16 + 12) == self.owner
        {
            v.set_u32(SLOT_BASE + slot * 16 + 8, every_ms.clamp(16, 2000));
        }
    }

    /// Nothing is wanted for now: the slot is given back at once, and with nobody asking the app stops capturing.
    pub fn rest(&mut self) {
        let owner = self.owner;
        if let (Some(v), Some(slot)) = (&self.view, self.slot.take())
            && v.u32(SLOT_BASE + slot * 16 + 12) == owner
        {
            v.set_u64(SLOT_BASE + slot * 16, 0);
        }
        (self.asked, self.had) = ([0; 4], None);
    }

    /// The processes of the DPS meter and of Sanctum Helper, as they stand beside those places (0: not known).
    pub fn owners(&mut self) -> (u32, u32) {
        let of = |v: &View, owner: usize| v.u32(OVERLAY_BASE + owner * OVERLAY_BLOCK + 8);
        self.view().map_or((0, 0), |v| (of(v, 0), of(v, 1)))
    }

    /// Where other aLogs windows over the game are now (screen pixels): in a copy of the screen they are in the
    /// picture, and what is under them is not the game.
    pub fn overlays(&mut self) -> Vec<Rect> {
        let now = now_ms();
        let Some(v) = self.view() else { return vec![] };
        let mut all = vec![];
        for owner in 0..OVERLAYS {
            let at = OVERLAY_BASE + owner * OVERLAY_BLOCK;
            if now - v.u64(at) as i64 > 3000 {
                continue;
            }
            for n in 0..(v.u32(at + 12) as usize).min(8) {
                let b: [i32; 4] = std::array::from_fn(|i| v.u32(at + 16 + 16 * n + 4 * i) as i32);
                if b[2] > b[0] && b[3] > b[1] {
                    all.push((b[0], b[1], b[2] - b[0], b[3] - b[1]));
                }
            }
        }
        all
    }

    /// The part `sub` (client pixels) of the app's picture of the game `cw` x `ch`, asked for every `every_ms`.
    /// `Look::None` right after another part or pace was asked for (the app has it a moment later).
    pub fn read(&mut self, window: usize, (cw, ch): (i32, i32), sub: Rect, every_ms: u32) -> Look {
        let sub = meet(sub, (0, 0, cw, ch));
        if sub.2 <= 0 || sub.3 <= 0 {
            return Look::None;
        }
        #[cfg(test)]
        if let Some(app) = &self.made_up {
            return app.borrow_mut().read(sub, every_ms, self.again);
        }
        let Some(slot) = self.ask(share(sub, cw, ch), every_ms) else { return Look::None };
        let (request, had) = (self.request, self.had);
        let Some(v) = self.view.as_ref() else { return Look::None };
        if v.u64(WINDOW) != window as u64 {
            return Look::None;
        }
        let at = PICTURE_BASE + slot * PICTURE;
        let now = now_ms();
        for tries in 0..4 {
            let sq = v.seq(at + 16);
            if sq & 1 != 0 {
                // (the app is writing it: done within a millisecond)
                if tries < 3 {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                continue;
            }
            let flags = v.u32(at + 48);
            // (served for what is asked now; a picture of this window at this size, every pixel, in one piece; fresh)
            if v.u32(at + 12) != request || flags & 1 == 0 || i32::from(v.u16(at + 56)) != cw || i32::from(v.u16(at + 58)) != ch || v.u8(at + 61) > 1 {
                return Look::None;
            }
            if (now - v.u64(at + 24) as i64) as f64 > 150f64.max(2.0 * f64::from(every_ms)) {
                return Look::None;
            }
            let (offset, stride) = (v.u32(at + 32) as usize, v.u32(at + 36) as usize);
            let pic = (i32::from(v.u16(at + 40)), i32::from(v.u16(at + 42)), i32::from(v.u16(at + 44)), i32::from(v.u16(at + 46)));
            // (What the app has of the part: all of it, but for a game window that hangs off its screen where the app
            // copies the screen: what is on the screen then, and the rest is handed over black.)
            let have = meet(pic, sub);
            if have.2 <= 0 || stride < pic.2 as usize * 4 {
                return Look::None; // (a picture of another box, or one in parts)
            }
            // (the very picture handed over last time: nothing to look at again)
            if had == Some((slot, sq, sub)) {
                let taken = v.u64(at + 24) as i64;
                if v.seq(at + 16) != sq {
                    return Look::None;
                }
                let newer = taken > self.taken;
                if !newer || !self.again {
                    (self.taken, self.served) = (taken, now);
                    return if newer { Look::Same } else { Look::Late };
                }
            }
            let (w, h) = (sub.2 as usize, sub.3 as usize);
            let (hw, hh) = (have.2 as usize, have.3 as usize);
            let first = HEADER + offset + (have.1 - pic.1) as usize * stride + (have.0 - pic.0) as usize * 4;
            if first + (hh - 1) * stride + hw * 4 > v.len {
                return Look::None; // (never past the mapping, whatever was read half-written)
            }
            let mut room = std::mem::take(&mut self.spare);
            room.clear();
            if have == sub {
                room.reserve(w * h * 4);
                unsafe {
                    let base = v.base.add(first);
                    for y in 0..h {
                        std::ptr::copy_nonoverlapping(base.add(y * stride), room.as_mut_ptr().add(y * w * 4), w * 4);
                    }
                    // (every byte of it has just been written)
                    room.set_len(w * h * 4);
                }
            } else {
                room.resize(w * h * 4, 0);
                let (dx, dy) = ((have.0 - sub.0) as usize, (have.1 - sub.1) as usize);
                unsafe {
                    let base = v.base.add(first);
                    for y in 0..hh {
                        std::ptr::copy_nonoverlapping(base.add(y * stride), room.as_mut_ptr().add(((dy + y) * w + dx) * 4), hw * 4);
                    }
                }
            }
            // (a picture the app wrote meanwhile is thrown away)
            let taken = v.u64(at + 24) as i64;
            if v.seq(at + 16) == sq {
                self.screen_copy = flags & 2 != 0;
                (self.taken, self.served) = (taken, now);
                self.had = Some((slot, sq, sub));
                return Look::Fresh(Mat { w, h, c: 4, data: room });
            }
            self.spare = room;
        }
        Look::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_asked_for_as_shares_that_hold_it() {
        assert_eq!(share((0, 0, 1920, 1080), 1920, 1080), [0, 0, 65535, 65535]);
        // outward: what comes back holds every pixel asked for, at any size of the game's picture
        for (cw, ch) in [(3840, 2160), (1920, 1080), (2560, 1440), (1366, 768), (1287, 731), (3440, 1440), (1024, 768)] {
            for sub in [(20, ch / 2, 106, ch / 3), (9, ch - 300, 53, 300), (cw / 4, 50, cw / 5, 200), (0, 0, 1, 1), (cw - 1, ch - 1, 1, 1)] {
                let s = share(sub, cw, ch).map(i64::from);
                let (x0, x1) = (s[0] * i64::from(cw) / 65535, (s[2] * i64::from(cw) + 65534) / 65535);
                let (y0, y1) = (s[1] * i64::from(ch) / 65535, (s[3] * i64::from(ch) + 65534) / 65535);
                assert!(x0 <= i64::from(sub.0) && x1 >= i64::from(sub.0 + sub.2) && y0 <= i64::from(sub.1) && y1 >= i64::from(sub.1 + sub.3), "{sub:?} of {cw}x{ch}: {s:?}");
                // and never the whole picture by mistake (an end of 0 means that)
                assert!(s[2] > s[0] && s[3] > s[1]);
            }
        }
        assert_eq!(meet((0, 0, 10, 10), (5, 5, 10, 10)), (5, 5, 5, 5));
        assert_eq!(meet((0, 0, 10, 10), (20, 5, 10, 10)), (0, 0, 0, 0));
    }

    /// By hand, with aLogs and the game running: the narrow part read eight times a second for `FEED_SECONDS` (5), then
    /// the part with two rows twenty times a second: how many pictures came, how many of them new ones, how long a
    /// read and the search for bars take, and whether the picture is a copy of the screen. Nothing is shown or kept.
    #[test]
    #[ignore]
    fn the_live_picture_by_hand() {
        use crate::rows::{self, Place};
        use std::time::{Duration, Instant};
        let mut r = Reader::new();
        let mut game = r.game();
        for _ in 0..20 {
            if game.is_none_or(|g| g.window != 0) {
                break;
            }
            r.wake();
            std::thread::sleep(Duration::from_millis(100));
            game = r.game();
        }
        let Some(game) = game.filter(|g| g.window != 0) else { return println!("no shared picture (aLogs or the game is not running)") };
        let places = Place::all(game.size.0, game.size.1);
        let p = places[0];
        let seconds: u64 = std::env::var("FEED_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
        println!("the game's picture {}x{} (pictured: {}, copies of the screen: {}, a burst: {}); other aLogs windows over it: {}; places the list may be at: {}", game.size.0, game.size.1, game.pictured, game.screen_copy, game.burst, r.overlays().len(), places.len());
        // (the box around every place's narrow part, as the feed looks while no row is there)
        let columns: Vec<Rect> = places.iter().map(Place::column).collect();
        let (x0, y0) = (columns.iter().map(|c| c.0).min().unwrap().max(0), columns.iter().map(|c| c.1).min().unwrap().max(0));
        let (x1, y1) = (columns.iter().map(|c| c.0 + c.2).max().unwrap().min(game.size.0), columns.iter().map(|c| c.1 + c.3).max().unwrap().min(game.size.1));
        for (what, part, every) in [("the narrow parts, 8 a second", (x0, y0, x1 - x0, y1 - y0), 125u32), ("two rows, 20 a second", p.band(2.0 * 136.0), 50)] {
            let (began, mut asked, mut fresh, mut same, mut read_ms, mut find_ms, mut bars, mut copies) = (Instant::now(), 0u32, 0u32, 0u32, vec![], vec![], 0usize, 0u32);
            while began.elapsed() < Duration::from_secs(seconds) {
                let turn = Instant::now();
                asked += 1;
                let t = Instant::now();
                match r.read(game.window, game.size, part, every) {
                    Look::Fresh(m) => {
                        read_ms.push(t.elapsed().as_secs_f64() * 1e3);
                        fresh += 1;
                        copies += u32::from(r.screen_copy);
                        let t = Instant::now();
                        let at = (part.0.max(0), part.1.max(0));
                        bars += if every == 125 { rows::spot(&m, at, &places).map_or(0, |s| s.1.len()) } else { rows::bars(&m, at, &p).len() };
                        find_ms.push(t.elapsed().as_secs_f64() * 1e3);
                    }
                    Look::Same => same += 1,
                    Look::Late | Look::None => {}
                }
                std::thread::sleep(Duration::from_millis(u64::from(every)).saturating_sub(turn.elapsed()));
            }
            read_ms.sort_by(f64::total_cmp);
            find_ms.sort_by(f64::total_cmp);
            let mid = |v: &[f64]| v.get(v.len() / 2).copied().unwrap_or(0.0);
            println!(
                "{what} ({:?}): of {asked} looks {fresh} got a new picture ({copies} of them copies of the screen), {same} the same one again; a read {:.3} ms in the middle, {:.3} at the longest; the search for bars {:.3} ms in the middle, {:.3} at the longest; bars found: {bars}",
                part, mid(&read_ms), read_ms.last().copied().unwrap_or(0.0), mid(&find_ms), find_ms.last().copied().unwrap_or(0.0)
            );
        }
        r.rest();
    }

    /// With no aLogs and no game there is no picture, and asking costs nothing.
    #[test]
    fn no_mapping_is_no_picture() {
        let mut r = Reader::new();
        if r.game().is_none() {
            assert!(matches!(r.read(1, (1920, 1080), (0, 0, 10, 10), 125), Look::None));
            r.wake();
            r.rest();
        }
    }
}
