//! Words of our own, drawn with Windows' own font: only for the sample the player drags to where the feed is to
//! stand. (What the game says is never written by us: it is lifted from the game's picture, rows.rs.)

/// How much of each pixel the words cover (0 to 255), with the picture's width and height; the letters `tall` pixels.
/// An empty picture where Windows cannot draw them.
#[cfg(windows)]
pub fn cover(text: &str, tall: f64) -> (Vec<u8>, usize, usize) {
    use windows::Win32::Foundation::{COLORREF, SIZE};
    use windows::Win32::Graphics::Gdi::*;
    use windows::core::PCWSTR;
    let wide: Vec<u16> = text.encode_utf16().collect();
    let face: Vec<u16> = "Segoe UI".encode_utf16().chain([0]).collect();
    unsafe {
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return (vec![], 0, 0);
        }
        // (letters this tall; a little heavier than usual, as the game's are; smoothed in grey, not in colours)
        let font = CreateFontW(-(tall.round() as i32), 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, PCWSTR(face.as_ptr()));
        let old_font = SelectObject(dc, font.into());
        let mut size = SIZE::default();
        let _ = GetTextExtentPoint32W(dc, &wide, &mut size);
        let (w, h) = ((size.cx.max(1) + 2) as usize, (size.cy.max(1) + 2) as usize);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let mut out = (vec![], 0, 0);
        if let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
            && !bits.is_null()
        {
            let old_bitmap = SelectObject(dc, bitmap.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0x00FF_FFFF));
            let _ = TextOutW(dc, 1, 1, &wide);
            let _ = GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u8, w * h * 4);
            out = (px.chunks_exact(4).map(|p| p[0].max(p[1]).max(p[2])).collect(), w, h);
            SelectObject(dc, old_bitmap);
            let _ = DeleteObject(bitmap.into());
        }
        SelectObject(dc, old_font);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
        out
    }
}

/// As `cover`, but in smaller letters where the words would be wider than `room` pixels.
pub fn cover_in(text: &str, tall: f64, room: f64) -> (Vec<u8>, usize, usize) {
    let words = cover(text, tall);
    if words.1 as f64 <= room { words } else { cover(text, (tall * room / words.1 as f64 - 0.5).floor()) }
}

#[cfg(not(windows))]
pub fn cover(_: &str, _: f64) -> (Vec<u8>, usize, usize) {
    (vec![], 0, 0)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn words_are_drawn_as_tall_as_asked() {
        for tall in [18.0, 36.0] {
            let (cover, w, h) = cover("Pickup Feed", tall);
            assert!(w > (tall * 3.0) as usize && h >= tall as usize && h < (tall * 2.0) as usize, "{w} x {h} for {tall}");
            // some of it is ink, most is not
            let ink = cover.iter().filter(|c| **c > 128).count();
            assert!(ink > w * h / 40 && ink < w * h / 2, "{ink} of {}", w * h);
        }
        assert_eq!(cover("", 20.0).0.iter().filter(|c| **c > 0).count(), 0);
    }

    /// Words too long for their place come in smaller letters, whole; others stay as they are.
    #[test]
    fn long_words_are_drawn_smaller() {
        // (the second line of the catches' sample, at 720p, 1080p and 4K)
        for k in [720.0, 1080.0, 2160.0].map(|high| high / 2700.0) {
            let (tall, room) = (56.0 * 0.8 * k, crate::cards::SAMPLE_WORDS * k);
            let (cover, w, h) = cover_in("Alt + drag, right-click when done", tall, room);
            assert!(w as f64 <= room && w as f64 > room * 0.8, "{w} of {room}");
            // (the last letter is there: ink in the last twentieth)
            assert!((0..h).any(|y| cover[y * w + w * 19 / 20..(y + 1) * w].iter().any(|c| *c > 128)));
            assert_eq!(cover_in("Pickup", tall, room).1, super::cover("Pickup", tall).1);
        }
    }
}
