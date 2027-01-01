//! Colours that go over into each other, and soft round lights, without a
//! gradient of Direct2D's own for each: every one of those takes a quarter of
//! a megabyte of graphics memory, and Start alone has hundreds.
//!
//! All of them are in one small picture instead, two pixels wide: the first
//! colour, the second, and the graphics card fills in between. The round light
//! is one picture too, tinted as it is drawn.

use std::collections::HashMap;
use std::mem::ManuallyDrop;

use windows::Foundation::Numerics::{Matrix3x2, Vector2};
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_U, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_BRUSH_PROPERTIES1, D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1, D2D1_EXTEND_MODE_CLAMP, D2D1_INTERPOLATION_MODE_LINEAR, ID2D1Bitmap1, ID2D1BitmapBrush1, ID2D1DeviceContext,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM};

use crate::config::Rgba;

/// So many pairs of colours fit; then the oldest make room.
const PAIRS: u32 = 256;
/// Each pair is a few pixels high, so nothing of its neighbours shows in it.
const HIGH: u32 = 4;
/// So far (DIP) across the gradient one pixel of the picture reaches.
const ACROSS: f32 = 2000.0;
/// The round light's picture is this large.
const HALO: u32 = 128;

#[derive(Default)]
pub struct Blends {
    strip: Option<ID2D1Bitmap1>,
    rows: HashMap<(Rgba, Rgba), u32>,
    next: u32,
    halo: Option<ID2D1Bitmap1>,
}

fn bitmap(ctx: &ID2D1DeviceContext, (w, h): (u32, u32), format: DXGI_FORMAT, px: Option<&[u8]>, pitch: u32) -> Option<ID2D1Bitmap1> {
    let how = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT { format, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
        colorContext: ManuallyDrop::new(None),
    };
    unsafe { ctx.CreateBitmap(D2D_SIZE_U { width: w, height: h }, px.map(|p| p.as_ptr().cast()), pitch, &how) }.ok()
}

/// As the graphics card wants a colour: blue first, and dimmed by its alpha.
fn dimmed(c: Rgba) -> [u8; 4] {
    let d = |v: u8| ((u32::from(v) * u32::from(c.3) + 127) / 255) as u8;
    [d(c.2), d(c.1), d(c.0), c.3]
}

/// Puts row `row` of the strip so that its first colour is at `from`, its
/// second at `to`.
fn lay(row: u32, from: Vector2, to: Vector2) -> Matrix3x2 {
    let (mut dx, mut dy) = (to.x - from.x, to.y - from.y);
    let len = dx.hypot(dy);
    if len < 1e-3 {
        (dx, dy) = (1e-3, 0.0);
    }
    let len = len.max(1e-3);
    let (px, py) = (-dy / len * ACROSS, dx / len * ACROSS);
    let mid = (row * HIGH + HIGH / 2) as f32;
    // The colours are pure in the middle of their pixels.
    Matrix3x2 { m11: dx, m12: dy, m21: px, m22: py, m31: from.x - 0.5 * dx - mid * px, m32: from.y - 0.5 * dy - mid * py }
}

impl Blends {
    /// Paints from `a` at `from` to `b` at `to`, and on beyond both.
    pub fn brush(&mut self, ctx: &ID2D1DeviceContext, a: Rgba, b: Rgba, from: Vector2, to: Vector2) -> Option<ID2D1BitmapBrush1> {
        if self.strip.is_none() {
            self.strip = bitmap(ctx, (2, PAIRS * HIGH), DXGI_FORMAT_B8G8R8A8_UNORM, None, 0);
        }
        let strip = self.strip.as_ref()?;
        let row = match self.rows.get(&(a, b)) {
            Some(r) => *r,
            None => {
                let row = self.next % PAIRS;
                self.next = row + 1;
                self.rows.retain(|_, r| *r != row);
                let px: Vec<u8> = [dimmed(a), dimmed(b)].concat().repeat(HIGH as usize);
                let at = D2D_RECT_U { left: 0, top: row * HIGH, right: 2, bottom: (row + 1) * HIGH };
                unsafe { strip.CopyFromMemory(Some(&at), px.as_ptr().cast(), 8) }.ok()?;
                self.rows.insert((a, b), row);
                row
            }
        };
        let how = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR };
        unsafe {
            let brush = ctx.CreateBitmapBrush(strip, Some(&how), None).ok()?;
            brush.SetTransform(&lay(row, from, to));
            Some(brush)
        }
    }

    /// The round light: full in the middle, a third a little beyond halfway,
    /// and nothing at the edge.
    pub fn halo(&mut self, ctx: &ID2D1DeviceContext) -> Option<ID2D1Bitmap1> {
        if self.halo.is_none() {
            let half = HALO as f32 / 2.0;
            let px: Vec<u8> = (0..HALO * HALO)
                .map(|i| {
                    let (x, y) = ((i % HALO) as f32 + 0.5 - half, (i / HALO) as f32 + 0.5 - half);
                    (light_at(x.hypot(y) / half) * 255.0).round() as u8
                })
                .collect();
            self.halo = bitmap(ctx, (HALO, HALO), DXGI_FORMAT_A8_UNORM, Some(&px), HALO);
        }
        self.halo.clone()
    }
}

/// How much light there is `r` (0 to 1) from the middle.
fn light_at(r: f32) -> f32 {
    const HALFWAY: f32 = 0.55;
    const THERE: f32 = 1.0 / 3.0;
    if r < HALFWAY { 1.0 - (1.0 - THERE) * r / HALFWAY } else { (THERE * (1.0 - r) / (1.0 - HALFWAY)).max(0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::RectF;
    use crate::ui::painter::shot;

    const CLEAR: Rgba = Rgba(0, 0, 0, 0);

    #[test]
    fn colours_go_over_evenly_also_after_very_many_of_them() {
        let dev = shot::device();
        let (a, b) = (Rgba(250, 0, 40, 255), Rgba(0, 200, 40, 255));
        let all = RectF { x: 0.0, y: 0.0, w: 120.0, h: 40.0 };
        let px = shot::drawn(&dev, (120, 60), 1.0, (7, 5), CLEAR, |p| {
            // More than there is room for: the first are gone again.
            for i in 0..600u32 {
                let c = Rgba(i as u8, (i >> 8) as u8, 77, 255);
                p.blend_rect(RectF { x: (i % 60) as f32 * 2.0, y: 40.0 + (i / 60) as f32 * 2.0, w: 2.0, h: 2.0 }, 0.0, c, c);
            }
            p.wash(all, 0.0, a, b, (20.0, 0.0), (100.0, 0.0));
        });
        let at = |x: usize, y: usize| [px[(y * 120 + x) * 4 + 2], px[(y * 120 + x) * 4 + 1], px[(y * 120 + x) * 4]].map(i32::from);
        // Each was drawn in its own colour, also those whose place was needed again.
        for i in 0..600usize {
            let got = at(i % 60 * 2, 40 + i / 60 * 2);
            assert_eq!(got, [(i & 0xFF) as i32, (i >> 8) as i32, 77], "number {i}");
        }
        for x in [2, 19, 40, 60, 80, 101, 118] {
            let t = ((x as f32 + 0.5 - 20.0) / 80.0).clamp(0.0, 1.0);
            let want = [250.0 * (1.0 - t), 200.0 * t, 40.0];
            for y in [1, 20, 38] {
                let got = at(x, y);
                assert!(got.iter().zip(want).all(|(g, w)| (*g as f32 - w).abs() <= 3.0), "at {x},{y}: {got:?}, not {want:?}");
            }
        }
    }

    #[test]
    fn a_slanted_one_and_a_faint_one_are_right_too() {
        let dev = shot::device();
        let all = RectF { x: 0.0, y: 0.0, w: 80.0, h: 80.0 };
        let px = shot::drawn(&dev, (80, 80), 1.0, (0, 0), CLEAR, |p| p.blend_rect(all, 0.0, Rgba(255, 255, 255, 200), Rgba(255, 255, 255, 0)));
        for (x, y) in [(5, 5), (40, 40), (70, 10), (10, 70), (75, 75)] {
            let t = (x as f32 + y as f32 + 1.0) / 160.0;
            let (got, want) = (f32::from(px[(y * 80 + x) * 4 + 3]), 200.0 * (1.0 - t));
            assert!((got - want).abs() <= 3.0, "at {x},{y}: {got}, not {want}");
        }
    }

    #[test]
    fn a_light_is_full_in_the_middle_and_gone_at_its_edge() {
        let dev = shot::device();
        let px = shot::drawn(&dev, (100, 100), 1.0, (3, 3), CLEAR, |p| p.glow(50.0, 50.0, 40.0, Rgba(0, 0, 255, 200)));
        let alpha = |x: usize, y: usize| f32::from(px[(y * 100 + x) * 4 + 3]);
        assert!((alpha(50, 50) - 200.0).abs() <= 6.0, "{}", alpha(50, 50));
        assert!((alpha(72, 50) - 200.0 / 3.0).abs() <= 6.0, "{}", alpha(72, 50));
        assert!(alpha(89, 50) <= 6.0 && alpha(95, 50) == 0.0 && alpha(12, 12) == 0.0);
    }
}
