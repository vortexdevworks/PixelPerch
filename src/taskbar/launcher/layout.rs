//! Where the pieces of glass of Start and Search are, and what is in them
//! (pure; DIP from the window's corner).
//!
//! Start is a body of islands over a bar, which is on the dock's side: the
//! picture with the time, what plays now, the pins and what was opened
//! before, over the account, the search field and the round buttons. The
//! body turns into one large island for "All apps" and for what is found, and
//! the buttons grow into their menus.

use crate::layout::RectF;

/// Room around the pieces, for their springs.
pub const MARGIN: f32 = 16.0;
pub const GAP: f32 = 12.0;
pub const BAR: f32 = 48.0;
const START_W: f32 = 780.0;
const HERO_H: f32 = 150.0;
/// The narrow islands on the right: what plays, what was opened.
const ASIDE_W: f32 = 262.0;
/// Inside an island.
pub const PAD: f32 = 14.0;
pub const HEAD_H: f32 = 40.0;
/// Under the pins: the line with the pages' names and "New page".
pub const TOOLS_H: f32 = 34.0;
pub const TILE_H: f32 = 94.0;
pub const COLS: usize = 5;
/// Search is a long bar in the middle of the screen, with round buttons
/// beside it and what it finds below.
const SPOT_W: f32 = 560.0;
pub const SPOT_H: f32 = 46.0;
const SPOT_GAP: f32 = 8.0;
/// How far down the screen it is.
const SPOT_DOWN: f32 = 0.2;
/// What was opened before, in one row under the bar.
pub const STRIP_H: f32 = 120.0;
pub const STRIP_HEAD: f32 = 28.0;
pub const STRIP_COLS: usize = 7;
const SPOT_PAD: f32 = 8.0;
const SPOT_ROWS: usize = 8;
const LEAST_ROWS: usize = 2;
const MOST_ROWS: usize = 3;
/// "Recently added", over its one row.
const NEW_HEAD: f32 = 24.0;
const MAIN_END: f32 = 10.0;
pub const RADIUS: f32 = 26.0;
/// A menu's and a card's corners.
pub const CARD_RADIUS: f32 = 22.0;

/// The pieces of glass, the last in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Hero,
    Now,
    Recent,
    Main,
    Field,
    Settings,
    Account,
    Power,
    /// The round buttons beside Search.
    Apps,
    Files,
    Pages,
    Menu,
}

pub const PARTS: usize = 12;

impl Part {
    pub const ALL: [Part; PARTS] = [Part::Hero, Part::Now, Part::Recent, Part::Main, Part::Field, Part::Settings, Part::Account, Part::Power, Part::Apps, Part::Files, Part::Pages, Part::Menu];

    pub fn index(self) -> usize {
        self as usize
    }
}

/// What the body shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// Start with its pins.
    Home,
    /// One island over all of it.
    One,
}

/// A piece's place and its corners.
pub type Place = (RectF, f32);

fn main_h(rows: usize) -> f32 {
    HEAD_H + TOOLS_H + rows as f32 * TILE_H + NEW_HEAD + MAIN_END
}

/// The size of Start's window, with `room` on the screen: three rows of apps,
/// of which the last can be what came lately.
pub fn start_size(room: (f32, f32)) -> (f32, f32) {
    let rows = MOST_ROWS;
    let whole = HERO_H + GAP + main_h(rows) + GAP + BAR;
    // On a small screen the picture goes before the pins do.
    let h = if whole <= room.1 { whole } else { (main_h(rows) + GAP + BAR).min(room.1) };
    (START_W.min(room.0) + 2.0 * MARGIN, h + 2.0 * MARGIN)
}

/// The size of Search's window on a screen this large: with room for all it
/// can find.
pub fn spot_size(screen: (f32, f32)) -> (f32, f32) {
    let rows = 2.0 * SPOT_PAD + SPOT_ROWS as f32 * crate::search::panel::DOCK_ROW_H;
    let h = (SPOT_H + SPOT_GAP + rows).min(screen.1 * (1.0 - SPOT_DOWN) - 2.0 * MARGIN);
    (SPOT_W.min(screen.0 - 4.0 * MARGIN) + 2.0 * MARGIN, h + 2.0 * MARGIN)
}

/// How far below the screen's top edge its window starts (DIP).
pub fn spot_down(screen_h: f32) -> f32 {
    screen_h * SPOT_DOWN - MARGIN
}

/// Search's pieces: `alone`, the bar takes all of the width (something is
/// typed, or a kind was chosen); `found` is how many results show, none for
/// what was opened before.
pub fn spot(size: (f32, f32), alone: bool, found: Option<usize>) -> Vec<(Part, Place)> {
    let all = RectF { x: MARGIN, y: MARGIN, w: size.0 - 2.0 * MARGIN, h: size.1 - 2.0 * MARGIN };
    let buttons = [Part::Apps, Part::Files, Part::Pages];
    let beside = if alone { 0.0 } else { buttons.len() as f32 * (SPOT_H + SPOT_GAP) };
    let field = RectF { w: all.w - beside, h: SPOT_H, ..all };
    let mut out = vec![(Part::Field, (field, SPOT_H / 2.0))];
    if !alone {
        for (i, part) in buttons.into_iter().enumerate() {
            let x = field.x + field.w + SPOT_GAP + i as f32 * (SPOT_H + SPOT_GAP);
            out.push((part, (RectF { x, y: all.y, w: SPOT_H, h: SPOT_H }, SPOT_H / 2.0)));
        }
    }
    let below = all.y + SPOT_H + SPOT_GAP;
    let h = match found {
        None => STRIP_H,
        // One line for the hint when nothing was found.
        Some(n) => 2.0 * SPOT_PAD + n.clamp(1, SPOT_ROWS) as f32 * crate::search::panel::DOCK_ROW_H,
    };
    let h = h.min(all.y + all.h - below);
    if h > crate::search::panel::DOCK_ROW_H {
        out.push((Part::Main, (RectF { y: below, h, ..all }, RADIUS)));
    }
    out
}

/// The rows in the island below Search.
pub fn spot_list(island: RectF) -> RectF {
    island.inset(SPOT_PAD)
}

/// The body and the bar of a window `size` large; the bar is on top for a
/// dock along the top.
pub fn split(size: (f32, f32), bar_first: bool) -> (RectF, RectF) {
    let all = RectF { x: MARGIN, y: MARGIN, w: size.0 - 2.0 * MARGIN, h: size.1 - 2.0 * MARGIN };
    let body_h = all.h - BAR - GAP;
    let (body_y, bar_y) = if bar_first { (all.y + BAR + GAP, all.y) } else { (all.y, all.y + body_h + GAP) };
    (RectF { y: body_y, h: body_h, ..all }, RectF { y: bar_y, h: BAR, ..all })
}

/// The islands of the body.
pub fn body(area: RectF, shows: Body) -> Vec<(Part, Place)> {
    if shows == Body::One {
        return vec![(Part::Main, (area, RADIUS))];
    }
    let hero = area.h >= HERO_H + GAP + main_h(LEAST_ROWS) - 1.0;
    let low = if hero { RectF { y: area.y + HERO_H + GAP, h: area.h - HERO_H - GAP, ..area } } else { area };
    let wide = area.w - ASIDE_W - GAP;
    let aside = area.x + wide + GAP;
    let mut out = Vec::new();
    if hero {
        out.push((Part::Hero, (RectF { w: wide, h: HERO_H, ..area }, RADIUS)));
        out.push((Part::Now, (RectF { x: aside, w: ASIDE_W, h: HERO_H, ..area }, RADIUS)));
    }
    out.push((Part::Recent, (RectF { x: aside, w: ASIDE_W, ..low }, RADIUS)));
    out.push((Part::Main, (RectF { w: wide, ..low }, RADIUS)));
    out
}

/// The bar of Start.
pub fn bar(area: RectF) -> Vec<(Part, Place)> {
    let round = |x: f32| (RectF { x, w: BAR, ..area }, BAR / 2.0);
    let power = area.x + area.w - BAR;
    let settings = power - GAP - BAR;
    let field = area.x + BAR + GAP;
    vec![
        (Part::Field, (RectF { x: field, w: settings - GAP - field, ..area }, BAR / 2.0)),
        (Part::Settings, round(settings)),
        (Part::Account, round(area.x)),
        (Part::Power, round(power)),
    ]
}

/// A round button of the bar grown into a card `size` large: into the body,
/// from its own corner. `right`: it is at the right end.
pub fn grown(area: RectF, size: (f32, f32), right: bool, bar_first: bool) -> RectF {
    let x = if right { area.x + area.w - size.0 } else { area.x };
    let y = if bar_first { area.y } else { area.y + area.h - size.1 };
    RectF { x, y, w: size.0, h: size.1 }
}

/// The part of an island below its heading, inside its padding.
pub fn below_head(island: RectF) -> RectF {
    RectF { x: island.x + PAD, y: island.y + HEAD_H, w: island.w - 2.0 * PAD, h: island.h - HEAD_H - MAIN_END }
}

/// The room of the pins, between the heading and their pages.
fn below_tools(island: RectF) -> RectF {
    let r = below_head(island);
    RectF { h: r.h - TOOLS_H, ..r }
}

/// The line of the pages, at the foot of the island.
pub fn pages_row(island: RectF) -> RectF {
    RectF { x: island.x + PAD, y: island.y + island.h - MAIN_END - TOOLS_H + 6.0, w: island.w - 2.0 * PAD, h: 26.0 }
}

/// The pins on view: whole rows only.
pub fn grid(island: RectF) -> RectF {
    let r = below_tools(island);
    RectF { h: ((r.h + 0.5) / TILE_H).floor().max(1.0) * TILE_H, ..r }
}

/// Room for what came lately under so many pins: its heading and its row;
/// none where the pins fill the island.
pub fn new_row(island: RectF, pins: usize) -> Option<(RectF, RectF)> {
    let r = below_tools(island);
    let y = r.y + pins.div_ceil(COLS).max(1) as f32 * TILE_H;
    let row = RectF { y: y + NEW_HEAD, h: TILE_H, ..r };
    (row.y + row.h <= r.y + r.h + 0.5).then_some((RectF { y, h: NEW_HEAD, ..r }, row))
}

/// The place of pin `i` in the whole grid of `cols`, before it is scrolled.
pub fn tile(grid: RectF, i: usize, cols: usize) -> RectF {
    let w = grid.w / cols as f32;
    RectF { x: grid.x + (i % cols) as f32 * w, y: grid.y + (i / cols) as f32 * TILE_H, w, h: TILE_H }
}

/// How tall all the pins are.
pub fn grid_content(pins: usize) -> f32 {
    pins.div_ceil(COLS) as f32 * TILE_H
}

/// Which place in the grid a pin dragged to (`x`, `y`) takes, of `n`.
pub fn slot_at(grid: RectF, scroll: f32, x: f32, y: f32, n: usize) -> usize {
    let w = grid.w / COLS as f32;
    let col = (((x - grid.x) / w).floor().max(0.0) as usize).min(COLS - 1);
    let row = ((y - grid.y + scroll) / TILE_H).floor().max(0.0) as usize;
    (row * COLS + col).min(n.saturating_sub(1))
}

/// A menu `size` large with its corner near `at`, kept inside the window.
pub fn menu_at(at: (f32, f32), size: (f32, f32), whole: (f32, f32)) -> RectF {
    let place = |at: f32, size: f32, whole: f32| at.min(whole - MARGIN - size).max(MARGIN);
    RectF { x: place(at.0, size.0, whole.0), y: place(at.1, size.1, whole.1), w: size.0, h: size.1 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// What an arrow key goes to from `from`: the closest row that way, and in it
/// what is straightest ahead. Sideways only within the same row.
pub fn nearest(rects: &[RectF], from: RectF, way: Way) -> Option<usize> {
    /// Rows this close together count as one.
    const SAME_ROW: f32 = 20.0;
    let middle = |r: &RectF| (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let here = middle(&from);
    let look = |r: &RectF| {
        let there = middle(r);
        let (along, across) = match way {
            Way::Up => (from.y - (r.y + r.h), (there.0 - here.0).abs()),
            Way::Down => (r.y - (from.y + from.h), (there.0 - here.0).abs()),
            Way::Left => (from.x - (r.x + r.w), (there.1 - here.1).abs()),
            Way::Right => (r.x - (from.x + from.w), (there.1 - here.1).abs()),
        };
        let aside = matches!(way, Way::Left | Way::Right) && across >= (r.h + from.h) / 2.0;
        // Touching edges may overlap by a rounding.
        (along > -1.0 && !aside).then_some((along.max(0.0), across))
    };
    let all: Vec<(usize, (f32, f32))> = rects.iter().enumerate().filter_map(|(i, r)| Some((i, look(r)?))).collect();
    let closest = all.iter().map(|(_, (along, _))| *along).min_by(f32::total_cmp)?;
    all.iter().filter(|(_, (along, _))| *along <= closest + SAME_ROW).min_by(|a, b| a.1.1.total_cmp(&b.1.1)).map(|(i, _)| *i)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: (f32, f32) = (1500.0, 900.0);

    fn inside(r: RectF, outer: RectF) -> bool {
        r.x >= outer.x - 0.01 && r.y >= outer.y - 0.01 && r.x + r.w <= outer.x + outer.w + 0.01 && r.y + r.h <= outer.y + outer.h + 0.01
    }

    fn apart(all: &[(Part, Place)]) -> bool {
        let touch = |a: RectF, b: RectF| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
        all.iter().enumerate().all(|(i, a)| all[i + 1..].iter().all(|b| !touch(a.1.0, b.1.0)))
    }

    #[test]
    fn the_islands_stand_apart_and_inside_on_every_side_of_the_screen() {
        for bar_first in [false, true] {
            let size = start_size(ROOM);
            let (b, line) = split(size, bar_first);
            let whole = RectF { x: MARGIN, y: MARGIN, w: size.0 - 2.0 * MARGIN, h: size.1 - 2.0 * MARGIN };
            let mut all = body(b, Body::Home);
            all.extend(bar(line));
            assert_eq!(all.len(), 8);
            assert!(apart(&all), "{all:?}");
            assert!(all.iter().all(|(_, (r, _))| inside(*r, whole)));
            // The bar is on the dock's side.
            assert_eq!(line.y < b.y, bar_first);
            assert_eq!(body(b, Body::One), [(Part::Main, (b, RADIUS))]);
        }
        assert_eq!(Part::ALL.iter().map(|p| p.index()).collect::<Vec<_>>(), (0..PARTS).collect::<Vec<_>>());
    }

    #[test]
    fn the_search_bar_grows_over_its_buttons_and_with_what_it_finds() {
        let size = spot_size((1707.0, 1067.0));
        let at = |all: &[(Part, Place)], p: Part| all.iter().find(|(q, _)| *q == p).map(|(_, (r, _))| *r);
        let idle = spot(size, false, None);
        let typed = spot(size, true, Some(3));
        assert!(apart(&idle) && apart(&typed));
        assert!(at(&idle, Part::Files).is_some() && at(&typed, Part::Files).is_none());
        assert_eq!(at(&typed, Part::Field).unwrap().w, SPOT_W);
        assert!(at(&idle, Part::Field).unwrap().w < SPOT_W - 2.0 * SPOT_H);
        let h = |n| at(&spot(size, true, Some(n)), Part::Main).unwrap().h;
        assert!(h(5) > h(3) && h(8) == h(14), "more than eight scroll");
        let main = at(&spot(size, true, Some(20)), Part::Main).unwrap();
        assert!(main.y + main.h <= size.1 - MARGIN + 0.01);
        // A small screen: 768 px high at 150 %.
        let small = spot_size((910.0, 512.0));
        assert!(small.1 + spot_down(512.0) <= 512.0, "{small:?}");
    }

    #[test]
    fn three_rows_of_pins_fit_and_more_scroll() {
        let size = start_size(ROOM);
        let main = body(split(size, false).0, Body::Home).iter().find(|(p, _)| *p == Part::Main).unwrap().1.0;
        assert_eq!(grid(main).h, 3.0 * TILE_H);
        assert!(grid_content(60) > grid(main).h);
        // The pages are below the pins, inside the island.
        let bar = pages_row(main);
        assert!(grid(main).y + grid(main).h <= bar.y && bar.y + bar.h <= main.y + main.h);
        // Under two rows of pins is room for what came lately, not under three.
        let (head, row) = new_row(main, 10).unwrap();
        assert_eq!(head.y, grid(main).y + 2.0 * TILE_H);
        assert!(row.y + row.h <= main.y + main.h);
        assert!(new_row(main, 2).unwrap().1.y < row.y && new_row(main, 11).is_none());
    }

    #[test]
    fn on_a_small_screen_the_picture_goes_and_the_pins_stay() {
        // 768 px high at 150 %.
        let room = (1366.0 / 1.5 - 24.0, 768.0 / 1.5 - 80.0);
        let size = start_size(room);
        assert!(size.1 <= room.1 + 2.0 * MARGIN && size.0 <= room.0 + 2.0 * MARGIN);
        let all = body(split(size, false).0, Body::Home);
        assert!(all.iter().all(|(p, _)| *p != Part::Hero));
        let main = all.iter().find(|(p, _)| *p == Part::Main).unwrap().1.0;
        assert!(grid(main).h >= 2.0 * TILE_H);
    }

    #[test]
    fn a_button_grows_into_the_body_from_its_own_corner() {
        let (_, line) = split(start_size(ROOM), false);
        let r = grown(line, (300.0, 400.0), true, false);
        assert_eq!((r.x + r.w, r.y + r.h), (line.x + line.w, line.y + line.h));
        let r = grown(line, (300.0, 400.0), false, true);
        assert_eq!((r.x, r.y), (line.x, line.y));
    }

    #[test]
    fn a_dragged_pin_takes_the_place_it_is_over() {
        let grid = RectF { x: 20.0, y: 100.0, w: 500.0, h: 3.0 * TILE_H };
        assert_eq!(slot_at(grid, 0.0, 25.0, 110.0, 10), 0);
        assert_eq!(slot_at(grid, 0.0, 325.0, 200.0, 10), 8);
        assert_eq!(slot_at(grid, 0.0, 500.0, 340.0, 10), 9, "after the last is the last");
        assert_eq!(slot_at(grid, TILE_H, 25.0, 110.0, 30), 5, "scrolled by a row");
        assert_eq!(slot_at(grid, 0.0, -50.0, 20.0, 10), 0);
    }

    #[test]
    fn a_menu_stays_inside() {
        let whole = (640.0, 500.0);
        assert_eq!(menu_at((100.0, 100.0), (220.0, 200.0), whole), RectF { x: 100.0, y: 100.0, w: 220.0, h: 200.0 });
        assert_eq!(menu_at((600.0, 480.0), (220.0, 200.0), whole), RectF { x: 404.0, y: 284.0, w: 220.0, h: 200.0 });
        assert_eq!(menu_at((-5.0, 2.0), (220.0, 200.0), whole), RectF { x: MARGIN, y: MARGIN, w: 220.0, h: 200.0 });
    }

    #[test]
    fn arrows_go_to_the_nearest_that_way() {
        let grid = RectF { x: 20.0, y: 100.0, w: 500.0, h: 3.0 * TILE_H };
        let mut all: Vec<RectF> = (0..8).map(|i| tile(grid, i, COLS)).collect();
        // A wide row below the pins, and a button at the right end.
        all.push(RectF { x: 20.0, y: 320.0, w: 290.0, h: 34.0 });
        all.push(RectF { x: 460.0, y: 420.0, w: 40.0, h: 40.0 });
        let go = |from: usize, way| nearest(&all, all[from], way);
        assert_eq!(go(0, Way::Right), Some(1));
        assert_eq!(go(1, Way::Down), Some(6));
        assert_eq!(go(6, Way::Up), Some(1));
        assert_eq!(go(6, Way::Down), Some(8));
        assert_eq!(go(0, Way::Up), None);
        assert_eq!(go(0, Way::Left), None);
        assert_eq!(go(4, Way::Right), None, "not down to what is further right");
        assert_eq!(go(4, Way::Down), Some(7), "nothing right below: the closest one");
        assert_eq!(go(8, Way::Down), Some(9));
    }
}
