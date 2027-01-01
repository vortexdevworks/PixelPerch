//! Many small pictures on one. A picture of its own takes at least 64 KB of
//! graphics memory, however small it is: the icons of all apps took 19 MB,
//! together they take 4.
//!
//! A sheet is made once, with all that goes on it, and never changed: while
//! something is drawn from it the driver would have to copy all of it for each
//! picture that is added.

use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::core::Result;

use super::device::RenderDevice;
use super::image::upload_pbgra;
use crate::layout::RectF;

/// Clear pixels around each picture, or its neighbours show at its edges.
const EDGE: u32 = 1;

/// A picture on a sheet, or one of its own. The sheet goes with the last of
/// its pictures.
#[derive(Clone)]
pub struct Picture {
    pub on: ID2D1Bitmap1,
    /// Where on it (px); all of it when `None`.
    pub at: Option<RectF>,
}

impl From<ID2D1Bitmap1> for Picture {
    fn from(on: ID2D1Bitmap1) -> Picture {
        Picture { on, at: None }
    }
}

/// Width, height and pixels (premultiplied BGRA).
pub type Pixels<'a> = (u32, u32, &'a [u8]);

/// Where each picture goes, and how large the sheet is (px).
fn places(all: &[Pixels]) -> (Vec<(u32, u32)>, (u32, u32)) {
    let step = all.iter().map(|(w, h, _)| *w.max(h)).max().unwrap_or(0) + 2 * EDGE;
    let n = all.len() as u32;
    let across = (1..=n).find(|a| a * a >= n).unwrap_or(1);
    let at = (0..n).map(|i| (i % across * step + EDGE, i / across * step + EDGE)).collect();
    (at, (across * step, n.div_ceil(across) * step))
}

fn drawn_together(all: &[Pixels], at: &[(u32, u32)], (w, h): (u32, u32)) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    for ((pw, _, px), (x, y)) in all.iter().zip(at) {
        for (row, line) in px.chunks_exact((pw * 4) as usize).enumerate() {
            let to = (((y + row as u32) * w + x) * 4) as usize;
            out[to..to + line.len()].copy_from_slice(line);
        }
    }
    out
}

/// Puts these on one sheet. Each must have as many pixels as it says.
pub fn together(dev: &RenderDevice, all: &[Pixels]) -> Result<Vec<Picture>> {
    if all.is_empty() || all.iter().any(|(w, h, px)| w * h == 0 || px.len() != (w * h * 4) as usize) {
        return Err(windows::Win32::Foundation::E_INVALIDARG.into());
    }
    let (at, size) = places(all);
    let on = upload_pbgra(dev, size.0, size.1, &drawn_together(all, &at, size))?;
    let on_it = |(p, (x, y)): (&Pixels, &(u32, u32))| Picture { on: on.clone(), at: Some(RectF { x: *x as f32, y: *y as f32, w: p.0 as f32, h: p.1 as f32 }) };
    Ok(all.iter().zip(&at).map(on_it).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_picture_is_whole_and_has_clear_pixels_around_it() {
        let (a, b, c) = ([1u8; 2 * 2 * 4], [2u8; 2 * 2 * 4], [3u8; 2 * 4]);
        let all: [Pixels; 3] = [(2, 2, &a), (2, 2, &b), (2, 1, &c)];
        let (at, size) = places(&all);
        assert_eq!((at.as_slice(), size), ([(1, 1), (5, 1), (1, 5)].as_slice(), (8, 8)));
        let out = drawn_together(&all, &at, size);
        let row = |y: usize| (0..8).map(|x| out[(y * 8 + x) * 4]).collect::<Vec<_>>();
        assert_eq!(row(0), [0; 8]);
        assert_eq!(row(1), [0, 1, 1, 0, 0, 2, 2, 0]);
        assert_eq!(row(5), [0, 3, 3, 0, 0, 0, 0, 0]);
        assert_eq!(row(6), [0; 8]);
    }

    #[test]
    fn a_sheet_is_no_larger_than_it_has_to_be() {
        let px = [0u8; 4];
        let sizes = [(1, (3, 3)), (2, (6, 3)), (5, (9, 6)), (32, (18, 18))];
        for (n, want) in sizes {
            assert_eq!(places(&vec![(1, 1, px.as_slice()); n]).1, want, "{n}");
        }
    }

    #[test]
    fn a_picture_that_is_not_whole_goes_on_no_sheet() {
        let _queue = crate::ui_thread().unwrap();
        let dev = RenderDevice::new().unwrap();
        assert!(together(&dev, &[]).is_err() && together(&dev, &[(2, 2, &[0; 4])]).is_err() && together(&dev, &[(0, 2, &[])]).is_err());
        let all = together(&dev, &[(1, 1, &[9; 4]), (1, 1, &[8; 4])]).unwrap();
        assert!(all.len() == 2 && all[0].on == all[1].on && all[0].at != all[1].at);
    }
}
