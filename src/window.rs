//! The window the rows are shown in: see-through, in front of the game, clicks going through it to the game, drawn
//! by the graphics card (Windows' DirectComposition) and kept out of copies of the screen.
//!
//! Why this kind of window: where aLogs has to copy the screen to see the game (Windows 10 with the game in front),
//! every ordinary see-through window on the screen is in that picture, and Windows 10 lets such a window not be kept
//! out of it. A feed that is in the picture would be read back as the game's own rows wherever the player puts it over
//! them, and would be in the way of every other reader. A window whose picture lies on the graphics card can be kept
//! out (the same way Idyll Helper draws its pins and, where it must, its map: github.com/AniiLogs/OverworldMap,
//! src/card.rs). It is also cheap: a drawing is sent to the card once and Windows puts it over the game by itself;
//! nothing is copied in the PC's own memory at every frame of the screen.
//!
//! The picture is one piece as large as the feed can get (five rows at the list's width), made once for a size of the
//! game's picture; a drawing fills its top left corner, so no picture is made anew when rows come and go. While no
//! row shows the window is hidden: a see-through window left over the game would still be put together with it at
//! every frame.

/// What the player did with the mouse on the window (screen pixels), while it takes the mouse (`takes_mouse`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mouse {
    Down(i32, i32),
    Move(i32, i32),
    Up,
    Right,
    /// The wheel was turned with the mouse on the window: how far (up: more than 0; one notch: 1), and where the mouse is.
    Wheel(f64, i32, i32),
}

/// What the mouse looks like on the window: for moving it, or for pulling one of its corners (down to the right and up to
/// the left, or the other two).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pointer {
    #[default]
    Moves,
    Falls,
    Rises,
}

/// The window, or why there is none on this PC.
pub struct Window {
    #[cfg(windows)]
    card: Result<imp::Card, String>,
    /// When making it last failed: tried again every few seconds (a graphics driver that is being replaced is back
    /// a moment later).
    failed: Option<std::time::Instant>,
}

impl Window {
    pub fn new() -> Window {
        let mut w = Window {
            #[cfg(windows)]
            card: imp::Card::new().map_err(|e| e.message()),
            failed: None,
        };
        w.failed = w.why_not().map(|_| std::time::Instant::now());
        w
    }

    /// Another one like it, drawn by the same graphics device (each device takes memory of its own).
    pub fn another(&self) -> Window {
        let mut w = Window {
            #[cfg(windows)]
            card: self.card.as_ref().map_err(String::clone).and_then(|c| c.another().map_err(|e| e.message())),
            failed: None,
        };
        w.failed = w.why_not().map(|_| std::time::Instant::now());
        w
    }

    /// None, for the tests that need no screen.
    #[cfg(test)]
    pub fn none() -> Window {
        Window {
            #[cfg(windows)]
            card: Err("a test".into()),
            failed: None,
        }
    }

    /// Where there is no window: tried again, five seconds after the last try.
    pub fn again(&mut self) {
        #[cfg(windows)]
        if self.card.is_err() && self.failed.is_none_or(|t| t.elapsed() > std::time::Duration::from_secs(5)) {
            self.card = imp::Card::new().map_err(|e| e.message());
            self.failed = self.card.is_err().then(std::time::Instant::now);
        }
    }

    /// Why nothing can be shown here (no graphics card that can, a remote desktop), or None.
    pub fn why_not(&self) -> Option<&str> {
        #[cfg(windows)]
        return self.card.as_ref().err().map(String::as_str);
        #[cfg(not(windows))]
        Some("only on Windows")
    }

    /// A drawing (red, green, blue and cover of each pixel, the colours already times the cover), `w` x `h`, shown so far
    /// right of and under the window's corner, which is at (x, y) of the screen. (While it moves, it does so on the window as
    /// long as there is room on it: Windows shows a new picture and moves a window at two moments.) `room`: how large the
    /// window is. False where it could not be shown.
    pub fn show(&mut self, rgba: &[u8], (w, h): (usize, usize), inside: (usize, usize), (x, y): (i32, i32), room: (usize, usize)) -> bool {
        #[cfg(windows)]
        if let Ok(card) = &mut self.card {
            return match card.show(rgba, (w, h), inside, (x, y), room) {
                Ok(()) => true,
                Err(e) => {
                    // (the graphics card let go of it: its driver was replaced, the card reset. A new window)
                    self.card = imp::Card::new().map_err(|again| format!("{} ({})", again.message(), e.message()));
                    self.failed = self.card.is_err().then(std::time::Instant::now);
                    false
                }
            };
        }
        let _ = (rgba, w, h, inside, x, y, room);
        false
    }

    /// The window as it is shown, with its corner at another place of the screen (the game's window was moved, or
    /// the player drags the feed): nothing is drawn again.
    pub fn move_to(&mut self, (x, y): (i32, i32)) {
        #[cfg(windows)]
        if let Ok(card) = &mut self.card {
            card.move_to((x, y));
        }
        let _ = (x, y);
    }

    /// Not seen, kept for the next drawing.
    pub fn hide(&mut self) {
        #[cfg(windows)]
        if let Ok(card) = &mut self.card {
            card.hide();
        }
    }

    pub fn shown(&self) -> bool {
        #[cfg(windows)]
        return self.card.as_ref().is_ok_and(|c| c.shown);
        #[cfg(not(windows))]
        false
    }

    /// Out of copies of the screen (or back in them). Whether it is out now.
    pub fn out_of_copies(&mut self, on: bool) -> bool {
        #[cfg(windows)]
        if let Ok(card) = &mut self.card {
            return card.out_of_copies(on);
        }
        let _ = on;
        false
    }

    /// The window takes the mouse (the player moves the feed), or clicks go through it to the game.
    pub fn takes_mouse(&mut self, on: bool) {
        #[cfg(windows)]
        if let Ok(card) = &mut self.card {
            card.takes_mouse(on);
        }
        let _ = on;
    }

    /// What the mouse looks like on it.
    pub fn pointer(&self, looks: Pointer) {
        #[cfg(windows)]
        imp::pointer(looks);
        #[cfg(not(windows))]
        let _ = looks;
    }

    /// The window's messages handled, and what the mouse did on it since the last call.
    pub fn pump(&mut self) -> Vec<Mouse> {
        #[cfg(windows)]
        return imp::pump();
        #[cfg(not(windows))]
        vec![]
    }
}

#[cfg(windows)]
mod imp {
    use super::{Mouse, Pointer};
    use std::cell::{Cell, RefCell};
    use windows::Win32::Foundation::{COLORREF, HINSTANCE, HMODULE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
    use windows::Win32::Graphics::Direct3D11::*;
    use windows::Win32::Graphics::DirectComposition::*;
    use windows::Win32::Graphics::Dxgi::Common::*;
    use windows::Win32::Graphics::Dxgi::*;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{BOOL, Interface, Result, w};

    thread_local! {
        /// What the mouse did on the window, until `pump` hands it over.
        static MOUSE: RefCell<Vec<Mouse>> = const { RefCell::new(Vec::new()) };
        /// What it looks like there.
        static LOOKS: Cell<Pointer> = const { Cell::new(Pointer::Moves) };
    }

    fn look() {
        let id = match LOOKS.get() {
            Pointer::Moves => IDC_SIZEALL,
            Pointer::Falls => IDC_SIZENWSE,
            Pointer::Rises => IDC_SIZENESW,
        };
        unsafe {
            if let Ok(c) = LoadCursorW(None, id) {
                SetCursor(Some(c));
            }
        }
    }

    pub fn pointer(looks: Pointer) {
        if LOOKS.replace(looks) != looks {
            look();
        }
    }

    /// What windows are drawn with: the graphics card, and Windows' putting together of what is on the screen.
    #[derive(Clone)]
    struct Drawer {
        dev: ID3D11Device,
        ctx: ID3D11DeviceContext,
        dx: IDXGIDevice1,
        factory: IDXGIFactory2,
        dc: IDCompositionDevice,
    }

    pub struct Card {
        hwnd: HWND,
        by: Drawer,
        _target: IDCompositionTarget,
        root: IDCompositionVisual,
        /// The picture on the card and its size.
        chain: Option<(IDXGISwapChain1, (usize, usize))>,
        /// Where the window is and how large; whether it is seen; out of copies of the screen; taking the mouse.
        place: (i32, i32, i32, i32),
        pub shown: bool,
        unseen: Option<bool>,
        asked: Option<std::time::Instant>,
        mouse: bool,
    }

    fn device(kind: D3D_DRIVER_TYPE) -> Result<(ID3D11Device, ID3D11DeviceContext)> {
        let (mut dev, mut ctx) = (None, None);
        unsafe { D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))? };
        Ok((dev.ok_or_else(windows::core::Error::empty)?, ctx.ok_or_else(windows::core::Error::empty)?))
    }

    fn screen_point(hwnd: HWND, l: LPARAM) -> (i32, i32) {
        // (the low and high words, signed: left of or above the window while the mouse is held)
        let mut p = POINT { x: i32::from(l.0 as i16), y: i32::from((l.0 >> 16) as i16) };
        unsafe {
            let _ = ClientToScreen(hwnd, &mut p);
        }
        (p.x, p.y)
    }

    unsafe extern "system" fn proc_(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
        let put = |e: Mouse| MOUSE.with(|q| q.borrow_mut().push(e));
        match m {
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(h) };
                let (x, y) = screen_point(h, l);
                put(Mouse::Down(x, y));
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                // (the button was let go where no message of it came: after Alt+Tab, a system dialog)
                if wp.0 & 0x0001 == 0 {
                    put(Mouse::Up);
                }
                let (x, y) = screen_point(h, l);
                put(Mouse::Move(x, y));
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                put(Mouse::Up);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                unsafe {
                    let _ = ReleaseCapture();
                }
                put(Mouse::Up);
                LRESULT(0)
            }
            // (the right click counts when the button comes up, over this window still: what lies under it never
            // gets half a click)
            WM_RBUTTONDOWN => {
                unsafe { SetCapture(h) };
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                unsafe {
                    let _ = ReleaseCapture();
                }
                put(Mouse::Right);
                LRESULT(0)
            }
            WM_SETCURSOR => {
                look();
                LRESULT(1)
            }
            // (where the mouse is comes in the screen's own pixels here)
            WM_MOUSEWHEEL => {
                put(Mouse::Wheel(f64::from((wp.0 >> 16) as i16) / 120.0, i32::from(l.0 as i16), i32::from((l.0 >> 16) as i16)));
                LRESULT(0)
            }
            // (nobody closes it but this program)
            WM_CLOSE => LRESULT(0),
            // (never the window in front: the game keeps the keyboard)
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            _ => unsafe { DefWindowProcW(h, m, wp, l) },
        }
    }

    /// This thread's window messages handled; what the mouse did on the window.
    pub fn pump() -> Vec<Mouse> {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        MOUSE.with(|q| std::mem::take(&mut *q.borrow_mut()))
    }

    impl Drawer {
        /// The graphics card; where there is none that can, Windows' own drawing in its place.
        fn new() -> Result<Drawer> {
            let (dev, ctx) = device(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| device(D3D_DRIVER_TYPE_WARP))?;
            let dx: IDXGIDevice1 = dev.cast()?;
            unsafe {
                let factory: IDXGIFactory2 = dx.GetAdapter()?.GetParent()?;
                let dc: IDCompositionDevice = DCompositionCreateDevice(&dx)?;
                Ok(Drawer { dev, ctx, dx, factory, dc })
            }
        }
    }

    impl Card {
        pub fn new() -> Result<Card> {
            Card::drawn(Drawer::new()?)
        }

        /// Another window, by the same drawer.
        pub fn another(&self) -> Result<Card> {
            Card::drawn(self.by.clone())
        }

        fn drawn(by: Drawer) -> Result<Card> {
            unsafe {
                let module: HINSTANCE = GetModuleHandleW(None)?.into();
                let class = w!("PickupFeedWindow");
                let wc = WNDCLASSW { lpfnWndProc: Some(proc_), hInstance: module, hCursor: LoadCursorW(None, IDC_SIZEALL)?, lpszClassName: class, ..Default::default() };
                RegisterClassW(&wc); // (registered already: fine)
                let hwnd = CreateWindowExW(
                    WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                    class, w!("Pickup Feed"), WS_POPUP, -32000, -32000, 1, 1, None, None, Some(module), None,
                )?;
                let made = (|| -> Result<(IDCompositionTarget, IDCompositionVisual)> {
                    SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;
                    let target = by.dc.CreateTargetForHwnd(hwnd, true)?;
                    let root = by.dc.CreateVisual()?;
                    target.SetRoot(&root)?;
                    by.dc.Commit()?;
                    Ok((target, root))
                })();
                match made {
                    Ok((target, root)) => Ok(Card { hwnd, by, _target: target, root, chain: None, place: (0, 0, 0, 0), shown: false, unseen: None, asked: None, mouse: false }),
                    Err(e) => {
                        let _ = DestroyWindow(hwnd);
                        Err(e)
                    }
                }
            }
        }

        pub fn show(&mut self, rgba: &[u8], (w, h): (usize, usize), (right, down): (usize, usize), (x, y): (i32, i32), room: (usize, usize)) -> Result<()> {
            let room = (room.0.max(right + w).max(1), room.1.max(down + h).max(1));
            if w == 0 || h == 0 || rgba.len() < w * h * 4 {
                return Ok(());
            }
            unsafe {
                // the picture on the card: made once for this size (and put into the window with the drawing already on it)
                let new = self.chain.as_ref().is_none_or(|c| c.1 != room);
                if new {
                    let desc = DXGI_SWAP_CHAIN_DESC1 {
                        Width: room.0 as u32,
                        Height: room.1 as u32,
                        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                        BufferCount: 2,
                        Scaling: DXGI_SCALING_STRETCH,
                        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                        AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                        ..Default::default()
                    };
                    self.chain = Some((self.by.factory.CreateSwapChainForComposition(&self.by.dx, &desc, None)?, room));
                }
                let Some((chain, _)) = &self.chain else { return Ok(()) };
                // rubbed out, the drawing sent, shown
                let to: ID3D11Texture2D = chain.GetBuffer(0)?;
                let mut view = None;
                self.by.dev.CreateRenderTargetView(&to, None, Some(&mut view))?;
                if let Some(view) = &view {
                    self.by.ctx.ClearRenderTargetView(view, &[0.0; 4]);
                }
                let area = D3D11_BOX { left: right as u32, top: down as u32, front: 0, right: (right + w) as u32, bottom: (down + h) as u32, back: 1 };
                self.by.ctx.UpdateSubresource(&to, 0, Some(&area), rgba.as_ptr().cast(), (w * 4) as u32, 0);
                chain.Present(0, DXGI_PRESENT(0)).ok()?;
                self.by.dev.GetDeviceRemovedReason()?;
                if new {
                    self.root.SetContent(chain)?;
                    self.by.dc.Commit()?;
                }
                // (only as large as what is on it while it takes the mouse: around that the mouse is on the game)
                let place = if self.mouse { (x, y, w as i32, h as i32) } else { (x, y, room.0 as i32, room.1 as i32) };
                if place != self.place || !self.shown {
                    if self.mouse && self.shown {
                        self.picture_is_there();
                    }
                    // (in front of the others again, without taking the keyboard from the game)
                    SetWindowPos(self.hwnd, Some(HWND_TOPMOST), place.0, place.1, place.2, place.3, SWP_NOACTIVATE)?;
                    self.place = place;
                }
                if !self.shown {
                    let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                    self.shown = true;
                }
            }
            Ok(())
        }

        /// Till the graphics card is done with the picture it was sent, a few milliseconds at the most. A window that is moved
        /// right after that has the picture on it from its first frame there on: the sample pulled by its upper left corner
        /// would else be seen at the new place as it was before, now and then, and its lower right corner would shake.
        fn picture_is_there(&self) {
            let (mut query, mut done) = (None, BOOL(0));
            let since = std::time::Instant::now();
            unsafe {
                let asks = D3D11_QUERY_DESC { Query: D3D11_QUERY_EVENT, MiscFlags: 0 };
                if self.by.dev.CreateQuery(&asks, Some(&mut query)).is_err() {
                    return;
                }
                let Some(query) = query else { return };
                self.by.ctx.End(&query);
                self.by.ctx.Flush();
                while !done.as_bool() && since.elapsed() < std::time::Duration::from_millis(5) {
                    if self.by.ctx.GetData(&query, Some((&raw mut done).cast()), size_of::<BOOL>() as u32, 0).is_err() {
                        return;
                    }
                    std::thread::yield_now();
                }
            }
        }

        pub fn move_to(&mut self, (x, y): (i32, i32)) {
            if self.shown && (x, y) != (self.place.0, self.place.1) {
                unsafe {
                    let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), x, y, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE);
                }
                (self.place.0, self.place.1) = (x, y);
            }
        }

        pub fn hide(&mut self) {
            if self.shown {
                unsafe {
                    let _ = ShowWindow(self.hwnd, SW_HIDE);
                    // (and nothing left on it: what it showed last must not be there for a frame when it comes back)
                    if let Some((chain, _)) = &self.chain
                        && let Ok(to) = chain.GetBuffer::<ID3D11Texture2D>(0)
                    {
                        let mut view = None;
                        if self.by.dev.CreateRenderTargetView(&to, None, Some(&mut view)).is_ok()
                            && let Some(view) = &view
                        {
                            self.by.ctx.ClearRenderTargetView(view, &[0.0; 4]);
                            let _ = chain.Present(0, DXGI_PRESENT(0));
                        }
                    }
                }
                self.shown = false;
            }
        }

        pub fn out_of_copies(&mut self, on: bool) -> bool {
            unsafe {
                // (asked again where Windows said no, but no more than once a second)
                if self.unseen != Some(on) && self.asked.is_none_or(|t| t.elapsed() > std::time::Duration::from_secs(1)) {
                    let said = SetWindowDisplayAffinity(self.hwnd, if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
                    (self.unseen, self.asked) = if said.is_ok() { (Some(on), None) } else { (None, Some(std::time::Instant::now())) };
                }
                let mut now = 0u32;
                GetWindowDisplayAffinity(self.hwnd, &mut now).is_ok() && now == WDA_EXCLUDEFROMCAPTURE.0
            }
        }

        pub fn takes_mouse(&mut self, on: bool) {
            if self.mouse == on {
                return;
            }
            self.mouse = on;
            unsafe {
                let style = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
                let style = if on { style & !WS_EX_TRANSPARENT.0 } else { style | WS_EX_TRANSPARENT.0 };
                SetWindowLongW(self.hwnd, GWL_EXSTYLE, style as i32);
                if !on {
                    let _ = ReleaseCapture();
                }
            }
        }
    }

    impl Drop for Card {
        fn drop(&mut self) {
            unsafe {
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowThreadProcessId, WindowFromPoint};

    /// A part of the screen as it is shown now (red, green, blue of each pixel). Only for the by-hand test below: the
    /// plug-in itself never copies the screen.
    fn screen(x: i32, y: i32, w: i32, h: i32) -> Vec<[u8; 3]> {
        unsafe {
            let all = GetDC(None);
            let dc = CreateCompatibleDC(Some(all));
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
            let old = SelectObject(dc, bitmap.into());
            BitBlt(dc, 0, 0, w, h, Some(all), x, y, SRCCOPY | CAPTUREBLT).unwrap();
            let _ = GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
            let out = px.chunks_exact(4).map(|p| [p[2], p[1], p[0]]).collect();
            SelectObject(dc, old);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            ReleaseDC(None, all);
            out
        }
    }

    fn settle(w: &mut Window) {
        for _ in 0..12 {
            w.pump();
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// By hand, on a real screen (a square of colour shows near its top left corner for two seconds): the window is seen
    /// with its see-through part see-through, leaves a copy of the screen when told to, takes the mouse only while
    /// told to, and how long putting a drawing on it takes.
    #[test]
    #[ignore]
    fn on_the_screen_by_hand() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let mut win = Window::new();
        assert_eq!(win.why_not(), None);
        let (x, y, w, h) = (64, 64, 240usize, 120usize);
        // the left half covers what is under it; the right half is green laid half over it
        let mut rgba = vec![0u8; w * h * 4];
        for (i, p) in rgba.chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(if i % w < w / 2 { &[200, 40, 40, 255] } else { &[0, 100, 0, 128] });
        }
        let before = screen(x, y, w as i32, h as i32);
        assert!(!win.out_of_copies(false));
        assert!(win.show(&rgba, (w, h), (0, 0), (x, y), (w, h)));
        settle(&mut win);
        let shown = screen(x, y, w as i32, h as i32);
        let off = |a: &[[u8; 3]], want: &dyn Fn(usize) -> [f32; 3]| a.iter().enumerate().map(|(i, c)| (0..3).map(|k| (f32::from(c[k]) - want(i)[k]).abs()).sum::<f32>() / 3.0).sum::<f32>() / a.len() as f32;
        let want = |i: usize| if i % w < w / 2 { [200.0, 40.0, 40.0] } else { std::array::from_fn(|k| f32::from(before[i][k]) * (1.0 - 128.0 / 255.0) + [0.0, 100.0, 0.0][k]) };
        let seen = off(&shown, &want);
        println!("shown: {seen:.1} levels from what was drawn over what was there; {:.1} from what was there", off(&shown, &|i| before[i].map(f32::from)));
        // out of copies of the screen: the copy shows what is under it
        let out = win.out_of_copies(true);
        settle(&mut win);
        let hidden = off(&screen(x, y, w as i32, h as i32), &|i| before[i].map(f32::from));
        println!("kept out of copies: Windows says {out}; the copy is {hidden:.1} levels from the screen without the window");
        // the mouse: through it, until it is to take it
        let whose = || unsafe {
            let at = WindowFromPoint(POINT { x: x + w as i32 / 4, y: y + h as i32 / 2 });
            let mut pid = 0u32;
            GetWindowThreadProcessId(at, Some(&mut pid));
            pid == std::process::id()
        };
        let through = !whose();
        win.takes_mouse(true);
        settle(&mut win);
        let taken = whose();
        win.takes_mouse(false);
        settle(&mut win);
        println!("the mouse goes through it: {through}; it takes the mouse when told to: {taken}; and lets it through again: {}", !whose());
        // a drawing as large as the feed gets on a 4K picture, put on 200 times
        let (bw, bh) = (1060usize, 640usize);
        let big: Vec<u8> = (0..bw * bh * 4).map(|i| if i % 4 == 3 { 90 } else { (i % 90) as u8 }).collect();
        let t = Instant::now();
        let mut longest = Duration::ZERO;
        for n in 0..200 {
            let one = Instant::now();
            assert!(win.show(&big, (bw, bh), (0, 0), (x, y + (n % 2)), (bw, bh)));
            longest = longest.max(one.elapsed());
            win.pump();
        }
        println!("a drawing {bw} x {bh} put on the window: {:.2} ms each over 200, {:.2} ms at the longest", t.elapsed().as_secs_f64() * 5.0, longest.as_secs_f64() * 1000.0);
        // the second window, beside the first and by the same drawer: both are seen, each goes by itself
        let began = Instant::now();
        let mut other = win.another();
        assert_eq!(other.why_not(), None);
        println!("a second window made in {:.1} ms", began.elapsed().as_secs_f64() * 1000.0);
        win.out_of_copies(false);
        other.out_of_copies(false);
        win.hide();
        settle(&mut win);
        let far = x + w as i32 + 20;
        let bare = [x, far].map(|x| screen(x, y, w as i32, h as i32));
        let half = |under: &[[u8; 3]], seen: &[[u8; 3]]| {
            off(seen, &|i| if i % w < w / 2 { [200.0, 40.0, 40.0] } else { std::array::from_fn(|k| f32::from(under[i][k]) * (1.0 - 128.0 / 255.0) + [0.0, 100.0, 0.0][k]) })
        };
        assert!(win.show(&rgba, (w, h), (0, 0), (x, y), (bw, bh)) && other.show(&rgba, (w, h), (0, 0), (far, y), (w, h)));
        settle(&mut win);
        let two = [(x, &bare[0]), (far, &bare[1])].map(|(x, under)| half(under, &screen(x, y, w as i32, h as i32)));
        win.hide();
        settle(&mut win);
        let left = [off(&screen(x, y, w as i32, h as i32), &|i| bare[0][i].map(f32::from)), half(&bare[1], &screen(far, y, w as i32, h as i32))];
        println!("two at once: {:.1} and {:.1} levels from what was drawn; with the first put away {:.1} from what was there, and the second still {:.1} from what was drawn", two[0], two[1], left[0], left[1]);
        other.hide();
        settle(&mut win);
        assert!(two.iter().chain(&left).all(|o| *o < 12.0), "two windows: {two:?} {left:?}");
        assert!(seen < 12.0, "the window is not seen as drawn: {seen}");
        assert!(out && hidden < 12.0, "the window is in a copy of the screen: {out}, {hidden}");
        assert!(through && taken, "the mouse: through {through}, taken {taken}");
    }
}
