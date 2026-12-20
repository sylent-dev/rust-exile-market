//! The zone that keeps the window over the game open while the pointer goes to it: the convex
//! hull of a circle around the point where the hotkey was pressed and of the near edge of the
//! window, extended past its top and its bottom, as the safe triangle of the menus of the
//! desktops (`specs.md`, Closing by moving away; mock-up section "Closing by moving away (20c)",
//! `docs/mockups/narrow-styles/sections/move-away.js`).

use std::f64::consts::TAU;

use super::{Point, ScreenRect, Target};

/// The height of the game the sizes of the zone are given for: they scale with the height of
/// the game window.
const REFERENCE_HEIGHT: i32 = 1440;
/// The radius of the circle around the point of the hotkey, in a game [`REFERENCE_HEIGHT`] high:
/// a cell and a half of the inventory. The value of the mock-up, kept after a first try in the
/// owner's game on 2026-12-20 (two screens of 2560 × 1440, a few openings: "the feel is
/// good").
const RADIUS: i32 = 105;
/// How far past its top and its bottom the near edge of the window is extended, in a game
/// [`REFERENCE_HEIGHT`] high: a cell of the inventory. Kept after the same try.
const EXTENSION: i32 = 70;
/// How many points stand for the circle, as the mock-up draws it: they leave out less than
/// 0.5 % of its radius, half a pixel in a game [`REFERENCE_HEIGHT`] high.
const CIRCLE_POINTS: u32 = 32;

/// A point of the screen between its pixels, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vertex {
    x: f64,
    y: f64,
}

impl From<Point> for Vertex {
    fn from(point: Point) -> Self {
        Self {
            x: f64::from(point.x),
            y: f64::from(point.y),
        }
    }
}

/// Whether `pointer` is in the zone that keeps open the window the hotkey opened at `target`,
/// drawn at `window`, its outline included; in the circle alone while the window isn't drawn.
pub(super) fn holds(target: Target, window: Option<ScreenRect>, pointer: Point) -> bool {
    is_inside(&convex_hull(outline(target, window)), pointer.into())
}

/// The points the zone is the convex hull of: the circle around the point of the hotkey, and
/// both ends of the near edge of `window`, extended.
fn outline(target: Target, window: Option<ScreenRect>) -> Vec<Vertex> {
    let center = Vertex::from(target.pointer);
    let radius = scaled(RADIUS, target.game);
    let mut points: Vec<_> = (0..CIRCLE_POINTS)
        .map(|index| {
            let angle = TAU * f64::from(index) / f64::from(CIRCLE_POINTS);
            Vertex {
                x: center.x + radius * angle.cos(),
                y: center.y + radius * angle.sin(),
            }
        })
        .collect();
    if let Some(window) = window {
        let x = f64::from(near_edge(window, target.pointer));
        let extension = scaled(EXTENSION, target.game);
        points.push(Vertex {
            x,
            y: f64::from(window.y) - extension,
        });
        points.push(Vertex {
            x,
            y: f64::from(window.bottom()) + extension,
        });
    }
    points
}

/// `pixels` of a game [`REFERENCE_HEIGHT`] high, at the height of `game`.
fn scaled(pixels: i32, game: ScreenRect) -> f64 {
    f64::from(pixels) * f64::from(game.height) / f64::from(REFERENCE_HEIGHT)
}

/// The column of the edge of `window` on the side of `pointer`.
fn near_edge(window: ScreenRect, pointer: Point) -> i32 {
    if window.x + window.width / 2 < pointer.x {
        window.right()
    } else {
        window.x
    }
}

/// The convex hull of `points`, its corners in order around it (Andrew's monotone chain).
fn convex_hull(mut points: Vec<Vertex>) -> Vec<Vertex> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut hull = chain(points.iter().copied());
    let mut back = chain(points.iter().rev().copied());
    // Each chain ends where the other starts.
    hull.pop();
    back.pop();
    hull.append(&mut back);
    hull
}

/// One side of the convex hull of `points`, sorted: those a walk through them never turns back
/// at, nor goes straight through.
fn chain(points: impl Iterator<Item = Vertex>) -> Vec<Vertex> {
    let mut chain: Vec<Vertex> = Vec::new();
    for point in points {
        while let [.., before, last] = chain[..]
            && side(before, last, point) <= 0.0
        {
            chain.pop();
        }
        chain.push(point);
    }
    chain
}

/// The side of the line from `from` to `to` that `point` is on: positive on one side, negative
/// on the other, zero on the line (the cross product of the two directions).
fn side(from: Vertex, to: Vertex, point: Vertex) -> f64 {
    (to.x - from.x) * (point.y - from.y) - (to.y - from.y) * (point.x - from.x)
}

/// Whether `point` is in the convex `hull`, its outline included: on the same side of each of
/// its sides.
fn is_inside(hull: &[Vertex], point: Vertex) -> bool {
    let sides = hull
        .iter()
        .zip(hull.iter().cycle().skip(1))
        .map(|(&from, &to)| side(from, to, point));
    let (mut on_one, mut on_other) = (false, false);
    for side in sides {
        on_one |= side > 0.0;
        on_other |= side < 0.0;
    }
    !(on_one && on_other)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The owner's game on 2026-11-01: 2560 × 1440, on the second screen, right of the first.
    const GAME: ScreenRect = ScreenRect {
        x: 2560,
        y: 0,
        width: 2560,
        height: 1440,
    };

    /// The hotkey pressed at (`x`, `y`) in [`GAME`].
    fn target(x: i32, y: i32) -> Target {
        Target {
            pointer: Point { x, y },
            game: GAME,
        }
    }

    /// The hotkey on an item of the inventory, and the window left of the inventory, 300 high:
    /// its near edge is its right one, at 4232, from 966 to 1266.
    fn inventory() -> (Target, Option<ScreenRect>) {
        let target = target(4557, 966);
        (target, Some(target.place(420, 300)))
    }

    /// The hotkey on an item of the stash, and the window right of the stash, 300 high: its near
    /// edge is its left one, at 3448, from 500 to 800.
    fn stash() -> (Target, Option<ScreenRect>) {
        let target = target(2860, 500);
        (target, Some(target.place(420, 300)))
    }

    /// Whether the zone of `opening` holds the point (`x`, `y`).
    fn held((target, window): (Target, Option<ScreenRect>), x: i32, y: i32) -> bool {
        holds(target, window, Point { x, y })
    }

    #[test]
    fn holds_the_pointer_up_to_the_radius_around_the_hotkey() {
        // Away from the window, where only the circle keeps it: 105 px at 1440.
        assert!(held(inventory(), 4557 + 105, 966));
        assert!(!held(inventory(), 4557 + 106, 966));
        assert!(held(inventory(), 4557, 966 - 105));
        assert!(!held(inventory(), 4557, 966 - 106));
        assert!(held(stash(), 2860 - 105, 500));
        assert!(!held(stash(), 2860 - 106, 500));
    }

    #[test]
    fn the_radius_is_a_circle() {
        // On the diagonal, 74 px each way is 104.7 px away, and 75 px is 106.1; a square of
        // 105 px would hold both.
        assert!(held(inventory(), 4557 + 74, 966 + 74));
        assert!(!held(inventory(), 4557 + 75, 966 + 75));
    }

    #[test]
    fn holds_the_pointer_on_its_way_to_the_window() {
        // Far past the radius: halfway to the middle of the near edge, then right before it.
        assert!(held(inventory(), 4394, 1041));
        assert!(held(inventory(), 4233, 1116));
        assert!(held(stash(), 3154, 575));
        assert!(held(stash(), 3447, 650));
    }

    #[test]
    fn the_funnel_reaches_70_px_past_the_top_and_the_bottom_of_the_window() {
        // Right before the near edge of the window, whose top is at 966 and bottom at 1266.
        assert!(held(inventory(), 4233, 966 - 69));
        assert!(!held(inventory(), 4233, 966 - 71));
        assert!(held(inventory(), 4233, 1266 + 69));
        assert!(!held(inventory(), 4233, 1266 + 71));
        // And of the window right of the stash, from 500 to 800.
        assert!(held(stash(), 3447, 500 - 69));
        assert!(!held(stash(), 3447, 500 - 71));
        assert!(held(stash(), 3447, 800 + 69));
        assert!(!held(stash(), 3447, 800 + 71));
    }

    #[test]
    fn the_zone_ends_at_the_near_edge_of_the_window() {
        // Just above the window, past its near edge: the far edge would hold these.
        assert!(!held(inventory(), 4220, 960));
        assert!(!held(stash(), 3460, 495));
        // The ends of the near edge, extended, are its last points.
        assert!(held(inventory(), 4232, 966 - 70));
        assert!(held(stash(), 3448, 800 + 70));
    }

    #[test]
    fn the_sizes_scale_with_the_height_of_the_game() {
        // At 1080, three quarters of 1440: a radius of 78.75 px and an extension of 52.5 px.
        let target = Target {
            pointer: Point { x: 1500, y: 500 },
            game: ScreenRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
        };
        // Left of the inventory, 666 px wide at 1080: its near edge at 1254, from 500 to 800.
        let opening = (target, Some(target.place(420, 300)));

        assert!(held(opening, 1500 + 78, 500));
        assert!(!held(opening, 1500 + 79, 500));
        assert!(held(opening, 1255, 500 - 51));
        assert!(!held(opening, 1255, 500 - 53));
    }

    #[test]
    fn without_the_window_only_the_circle_holds_the_pointer() {
        let (target, _) = inventory();

        assert!(held((target, None), 4557 - 105, 966));
        assert!(!held((target, None), 4557 - 106, 966));
    }
}
