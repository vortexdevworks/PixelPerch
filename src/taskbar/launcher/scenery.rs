//! The desktop's picture, cut for the top of Start, and the colours of icons
//! for their tiles.

use std::time::SystemTime;

use super::account::Picture;
use crate::config::Rgba;
use crate::render::image::{accent_from_pixels, decode_pixels};
use crate::wallpaper::desk;

/// It is read this large, and cut to this shape: a wide band.
const READ_PX: u32 = 1280;
const SHAPE: f32 = 3.2;
/// Where the band is: a little above the middle, as pictures are made.
const UP: f32 = 0.42;

/// The picture last read, and when it was written.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen(String, Option<SystemTime>);

/// The desktop's picture unless it is still the one `before`. Takes a moment:
/// not on the UI thread.
pub fn look(before: Option<&Seen>) -> Option<(Seen, Picture)> {
    let path = desk::now().ok()?.into_iter().map(|s| s.path).find(|p| !p.is_empty())?;
    let seen = Seen(path.clone(), std::fs::metadata(&path).and_then(|m| m.modified()).ok());
    if before == Some(&seen) {
        return None;
    }
    let (w, h, px) = decode_pixels(&std::fs::read(&path).ok()?, READ_PX).ok()?;
    Some((seen, band(w, h, &px)))
}

/// The wide band of a picture that Start shows; a wider picture stays whole.
fn band(w: u32, h: u32, px: &[u8]) -> Picture {
    let keep = ((w as f32 / SHAPE).round() as u32).clamp(1, h);
    let from = ((h - keep) as f32 * UP) as u32;
    let row = w as usize * 4;
    (w, keep, px[from as usize * row..(from + keep) as usize * row].to_vec())
}

/// An icon's own colour, from what of it shows; none for a grey one.
pub fn shade_of(px: &[u8]) -> Option<Rgba> {
    const SHOWS: u8 = 0x80;
    let seen: Vec<u8> = px.chunks_exact(4).filter(|p| p[3] >= SHOWS).flatten().copied().collect();
    accent_from_pixels(&seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_band_is_cut_from_above_the_middle() {
        // Each row has its own number.
        let px: Vec<u8> = (0..90u8).flat_map(|y| [y; 160 * 4]).collect();
        let (w, h, cut) = band(160, 90, &px);
        assert_eq!((w, h), (160, 50));
        assert_eq!(cut.len(), 160 * 50 * 4);
        assert_eq!(cut[0], 16);
        let (_, h, all) = band(160, 20, &px[..160 * 20 * 4]);
        assert_eq!((h, all.len()), (20, 160 * 20 * 4), "wider than the band");
    }

    #[test]
    fn an_icon_has_the_colour_of_what_shows_of_it() {
        let clear = [0u8; 4 * 300];
        let red: Vec<u8> = [30, 30, 220, 255].repeat(100);
        let c = shade_of(&[clear.as_slice(), red.as_slice()].concat()).expect("mostly clear, and red");
        assert!(c.0 > 180 && c.1 < 90 && c.2 < 90, "{c:?}");
        assert_eq!(shade_of(&[120, 120, 120, 255].repeat(50)), None);
        assert_eq!(shade_of(&clear), None);
    }
}
