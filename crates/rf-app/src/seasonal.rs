//! The New Year's decorations (the owner, 2026-12-12: "snow on the Dock, frost on the search bars, not in the way, and a switch to turn
//! them off"): a cap of snow resting on the top edge of each Dock island's glass, and frost in the corners of the search fields.
//!
//! WHAT IT COSTS. Nothing moves: both are drawn in the frames the views draw anyway, from numbers that depend only on the shape they
//! sit on, so no frame is asked for and no timer runs. A view that grows (the middle island under the pointer) redraws its snow with
//! the same pattern, anchored at the island's centre, so the snow does not crawl while the island widens.
//!
//! WHEN. Settings > Appearance > "New Year's decorations" (`seasonal_decor`, on), and only between 10 December and 7 January
//! ([`in_season`]): outside those days the switch changes nothing, so the decorations come back by themselves next winter.

use gpui_kit::*;

use crate::settings::Settings;

/// Whether the decorations are drawn now: the switch is on and today is in the season.
pub fn on(cx: &App) -> bool {
    cx.try_global::<Settings>().is_some_and(|s| s.seasonal_decor) && {
        use chrono::Datelike;
        let today = chrono::Local::now().date_naive();
        in_season(today.month(), today.day())
    }
}

/// 10 December to 7 January, both included.
pub fn in_season(month: u32, day: u32) -> bool {
    (month == 12 && day >= 10) || (month == 1 && day <= 7)
}

// ------------------------------------------------------------------------------------------------ snow on the Dock

/// A cap of snow on the top edge of a glass. `glass`: the glass in the element's own coordinates (logical px: x, y, width, height);
/// `None`: the glass is the element itself (a side island's box, which is exactly as big as its glass). `radius`: the glass's corner
/// radius, logical px. `dark`: the glass's tone is dark (the snow's shade under it is lighter there).
pub fn snow_cap(glass: Option<[f32; 4]>, radius: f32, dark: bool) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let [gx, gy, gw, gh] = glass.unwrap_or([0.0, 0.0, f32::from(bounds.size.width), f32::from(bounds.size.height)]);
            let Some((top, bottom)) = snow_outline(gw, gh, radius) else { return };
            let at = |p: &(f32, f32), dy: f32| point(px(ox + gx + p.0), px(oy + gy + p.1 + dy));
            // the shade under the snow: the same shape a little lower, bluish grey, so the cap reads on a light glass too
            let shade: Vec<Point<Pixels>> = top.iter().map(|p| at(p, 0.0)).chain(bottom.iter().rev().map(|p| at(p, 1.3))).collect();
            let body: Vec<Point<Pixels>> = top.iter().map(|p| at(p, 0.0)).chain(bottom.iter().rev().map(|p| at(p, 0.0))).collect();
            let shade_colour = if dark { hsla(210. / 360., 0.30, 0.78, 0.32) } else { hsla(212. / 360., 0.32, 0.58, 0.38) };
            if let Some(path) = fill(&shade) {
                window.paint_path(path, shade_colour);
            }
            if let Some(path) = fill(&body) {
                window.paint_path(path, hsla(200. / 360., 0.30, 0.985, if dark { 0.90 } else { 0.96 }));
            }
            // a thin brighter line along the top: light caught by the snow's crest, only where the snow has some depth (over the thin
            // ends at the corners it read as a white outline of the glass)
            let deep = |t: &(f32, f32), b: &(f32, f32)| ((b.0 - t.0).powi(2) + (b.1 - t.1).powi(2)).sqrt() > 1.6;
            let crest: Vec<Point<Pixels>> = top.iter().zip(&bottom).filter(|(t, b)| deep(t, b)).map(|(t, _)| at(t, 0.4)).collect();
            if let Some(path) = stroke(&crest, 0.8) {
                window.paint_path(path, hsla(0., 0., 1., 0.85));
            }
        },
    )
    .absolute()
    .left(px(0.))
    .top(px(0.))
    .size_full()
    .into_any_element()
}

/// The snow's shape on a glass `w` x `h` with corners of `radius` (logical px, the glass's own coordinates): the top line (on the
/// glass's outline, from the left corner over the top to the right corner) and the bottom line (the same points moved inwards by the
/// snow's depth there), left to right. `None` for a glass too small to carry any.
pub fn snow_outline(w: f32, h: f32, radius: f32) -> Option<(Vec<(f32, f32)>, Vec<(f32, f32)>)> {
    if w < 24.0 || h < 12.0 {
        return None;
    }
    let r = radius.clamp(0.0, (w.min(h) / 2.0).max(0.0));
    // the depth at its fullest: about a tenth of the glass's height, never more than 5.5 px (a 48 px island carries ~4 px)
    let depth = (h * 0.09).clamp(2.5, 5.5);
    let centre = w / 2.0;
    let mut top: Vec<(f32, f32)> = Vec::new();
    let mut inward: Vec<(f32, f32)> = Vec::new();
    // The left corner from 205 degrees (a little down its side: snow slides off a steeper slope) to the top (270), the straight top, and
    // the right corner from 270 to 335. Angles in screen terms: y grows downwards.
    let corner = |cx_: f32, a0: f32, a1: f32, top: &mut Vec<(f32, f32)>, inward: &mut Vec<(f32, f32)>| {
        let steps = ((a1 - a0).abs() * r / 2.0).ceil().max(2.0) as usize;
        for k in 0..=steps {
            let a = (a0 + (a1 - a0) * k as f32 / steps as f32).to_radians();
            top.push((cx_ + r * a.cos(), r + r * a.sin()));
            inward.push((-a.cos(), -a.sin()));
        }
    };
    if r > 0.5 {
        corner(r, 205.0, 270.0, &mut top, &mut inward);
    }
    let (x0, x1) = (r, w - r);
    let mut x = x0;
    while x < x1 {
        top.push((x, 0.0));
        inward.push((0.0, 1.0));
        x += 2.0;
    }
    top.push((x1, 0.0));
    inward.push((0.0, 1.0));
    if r > 0.5 {
        corner(w - r, 270.0, 335.0, &mut top, &mut inward);
    }
    // how deep the snow is along its length: lumps measured from the centre (so a widening island keeps its pattern), a few drips, and
    // thinning out over the last stretch at both ends
    let first = top.first().map_or(0.0, |p| p.0);
    let last = top.last().map_or(w, |p| p.0);
    let span = (last - first).max(1.0);
    let bottom = top
        .iter()
        .zip(&inward)
        .map(|(&(x, y), &(nx, ny))| {
            let d = x - centre;
            let lumps = 0.78 + 0.16 * (d * 0.11 + 0.7).sin() + 0.10 * (d * 0.27 + 2.1).sin();
            let drips = drip(d);
            let u = ((x - first) / span).clamp(0.0, 1.0);
            let ends = smoothstep((u / 0.16).min((1.0 - u) / 0.16).clamp(0.0, 1.0));
            let t = (depth * lumps + drips) * ends;
            (x + nx * t, y + ny * t)
        })
        .collect();
    Some((top, bottom))
}

/// Where the snow hangs a little lower: a soft bump every 37 to 61 px from the centre, at most 2.4 px deep.
fn drip(d: f32) -> f32 {
    const AT: [f32; 8] = [-118.0, -71.0, -34.0, 9.0, 47.0, 96.0, 141.0, 190.0];
    const DEEP: [f32; 8] = [1.6, 2.4, 1.1, 1.9, 2.2, 1.3, 2.0, 1.5];
    AT.iter().zip(DEEP).map(|(&c, deep)| deep * (-((d - c) / 3.2).powi(2)).exp()).sum()
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn fill(points: &[Point<Pixels>]) -> Option<Path<Pixels>> {
    let mut b = PathBuilder::fill();
    b.add_polygon(points, true);
    b.build().ok()
}

fn stroke(points: &[Point<Pixels>], width: f32) -> Option<Path<Pixels>> {
    if points.len() < 2 {
        return None;
    }
    let mut b = PathBuilder::stroke(px(width));
    b.add_polygon(points, false);
    b.build().ok()
}

// ------------------------------------------------------------------------------------------------ frost on the search fields

/// Frost over a search field: a cold sheen from the left and the right end and a few ice crystals in those corners. Put it as a child
/// of the field (which must be `relative()`); it takes no clicks. `radius`: the field's corner radius, logical px.
pub fn frost(radius: f32, dark: bool) -> AnyElement {
    let sheen = |angle: f32| {
        let c = if dark { hsla(200. / 360., 0.45, 0.88, 0.16) } else { hsla(200. / 360., 0.60, 0.97, 0.75) };
        div().absolute().inset_0().rounded(px(radius)).bg(linear_gradient(angle, linear_color_stop(c, 0.0), linear_color_stop(c.opacity(0.0), 0.32)))
    };
    let crystal_colour = if dark { hsla(195. / 360., 0.55, 0.92, 0.42) } else { hsla(205. / 360., 0.45, 0.62, 0.45) };
    div()
        .absolute()
        .inset_0()
        // from the left end and from the right end, as frost grows in from the frame of a cold window
        .child(sheen(90.))
        .child(sheen(270.))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    for &(fx, fy, size) in crystal_spots(w, h) {
                        let (cx_, cy_) = (ox + fx * w, oy + fy * h);
                        for k in 0..3 {
                            let a = (k as f32 * 60.0 + 15.0).to_radians();
                            let (dx, dy) = (a.cos() * size, a.sin() * size);
                            if let Some(path) = stroke(&[point(px(cx_ - dx), px(cy_ - dy)), point(px(cx_ + dx), px(cy_ + dy))], 0.8) {
                                window.paint_path(path, crystal_colour);
                            }
                        }
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
        .into_any_element()
}

/// The crystals' places (fractions of the field's width and height) and their arms' length (px): near the two ends, where the frost is,
/// and fewer on a short field.
fn crystal_spots(w: f32, h: f32) -> &'static [(f32, f32, f32)] {
    const WIDE: [(f32, f32, f32); 5] = [(0.045, 0.30, 2.6), (0.085, 0.70, 1.9), (0.955, 0.32, 2.4), (0.915, 0.72, 2.0), (0.875, 0.38, 1.5)];
    const SHORT: [(f32, f32, f32); 2] = [(0.10, 0.32, 2.0), (0.90, 0.68, 2.0)];
    if w < 60.0 || h < 16.0 { &SHORT } else { &WIDE }
}

#[cfg(test)]
mod tests {
    use super::{in_season, snow_outline};

    #[test]
    fn the_season_runs_from_the_tenth_of_december_to_the_seventh_of_january() {
        assert!(!in_season(12, 9));
        assert!(in_season(12, 10));
        assert!(in_season(12, 31));
        assert!(in_season(1, 1));
        assert!(in_season(1, 7));
        assert!(!in_season(1, 8));
        assert!(!in_season(7, 15));
    }

    #[test]
    fn the_snow_stays_inside_the_glass_and_is_thin() {
        for (w, h, r) in [(600.0, 72.0, 24.0), (300.0, 48.0, 16.0), (40.0, 48.0, 24.0), (900.0, 36.0, 0.0)] {
            let (top, bottom) = snow_outline(w, h, r).expect("a cap");
            assert_eq!(top.len(), bottom.len());
            for (t, b) in top.iter().zip(&bottom) {
                assert!(t.0 >= -0.01 && t.0 <= w + 0.01 && t.1 >= -0.01, "{t:?} outside a {w}x{h} glass");
                assert!(b.1 >= t.1 - 0.01, "the snow's bottom is below its top");
                // (measured from its own top: on the corners the top itself is a little way down the glass's side)
                assert!(((b.0 - t.0).powi(2) + (b.1 - t.1).powi(2)).sqrt() <= 8.0, "never deeper than a few px ({t:?} -> {b:?} on {w}x{h})");
                assert!(b.0 >= -0.01 && b.0 <= w + 0.01);
            }
        }
        assert!(snow_outline(10.0, 48.0, 8.0).is_none(), "a sliver carries none");
    }

    #[test]
    fn a_widening_island_keeps_its_snow_pattern_around_the_centre() {
        let depth_at_centre = |w: f32| {
            let (top, bottom) = snow_outline(w, 72.0, 24.0).unwrap();
            let i = top.iter().position(|p| (p.0 - w / 2.0).abs() < 1.01).unwrap();
            bottom[i].1 - top[i].1
        };
        assert!((depth_at_centre(600.0) - depth_at_centre(640.0)).abs() < 0.05);
    }
}
