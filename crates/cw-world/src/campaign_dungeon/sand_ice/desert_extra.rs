//! The monastery climbs exposed ledges. The warrens descend through natural chambers.
//! The broken pyramid exposes a whole cross-section of its west galleries.
use super::*;

const MONASTERY: &[Point] = &[
    [-5, -65, 0],
    [-68, -51, 3],
    [-64, 5, 9],
    [-24, 48, 14],
    [21, 9, 19],
    [65, -28, 23],
    [68, 29, 26],
    [28, 64, 30],
];
const WARRENS: &[Point] = &[
    [0, -77, 0],
    [49, -55, -3],
    [67, -3, -7],
    [30, 33, -9],
    [60, 68, -12],
    [1, 65, -13],
    [-43, 39, -15],
    [-62, -15, -14],
    [-15, -12, -18],
];
const PYRAMID: &[Point] = &[
    [-8, -94, 0],
    [-24, -75, 2],
    [-61, -65, 3],
    [-77, -40, 6],
    [-77, -3, 8],
    [-62, 51, 9],
    [-31, 64, 11],
    [1, 71, 15],
    [23, 54, 19],
    [65, 64, 22],
    [74, 5, 17],
    [60, -36, 14],
    [48, -65, 13],
    [15, -47, 10],
    [10, -8, 8],
    [19, 32, 7],
];
pub(super) const fn rooms(site: usize) -> &'static [Point] {
    match site {
        3 => MONASTERY,
        4 => WARRENS,
        5 => PYRAMID,
        _ => unreachable!(),
    }
}

fn warrens(b: &mut Builder<'_>) {
    let roads = Roads::new(
        4,
        WARRENS,
        &[
            (WARRENS[1], WARRENS[8]),
            (WARRENS[3], WARRENS[5]),
            (WARRENS[6], [-75, 55, -15]),
        ],
    );
    let [w, h] = extent(4);
    let t = b.t;
    for x in -w..=w {
        for y in -h..=h {
            let (d, road) = roads.nearest(x, y);
            let egg = WARRENS
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let rx = if i % 3 == 0 { 26. } else { 22. };
                    let ry = if i % 3 == 0 { 19. } else { 24. };
                    let curve = (x - p[0]) as f32 / rx;
                    let offset = ((y + p[0] / 3) as f32 * 0.068).sin() * 0.12;
                    (
                        ((curve + offset).powi(2) + ((y - p[1]) as f32 / ry).powi(2)),
                        p[2],
                        i,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            let rim = (w - x.abs()).min(h - y.abs()).max(0);
            let surface = ((25 + relief(x, y) - (x + y / 4).abs() / 5).max(0)).min(rim / 2);
            let chamber = egg.0 <= 1.;
            let pass = !b.planned_routes && d < 48.;
            if !chamber && !pass {
                stand(b, x, y, surface, shade(SAND, (relief(x, y) * 2) as i16));
                if surface > 3 {
                    b.put(x, y, surface - 3, shade(SHALE, -5));
                }
                continue;
            }
            let floor = if pass { road } else { egg.1 };
            stand(
                b,
                x,
                y,
                floor,
                shade(SHALE, ((x * 2 + y).rem_euclid(7) * 2) as i16),
            );
            let roof = floor
                + if chamber {
                    12 + ((1. - egg.0) * 9.) as i32
                } else {
                    8
                };
            let shaft = (egg.2 % 3 == 0 && egg.0 < 0.18) || (y < -72 && x.abs() < 15);
            if !shaft && roof <= surface {
                b.slab(
                    [x, y, roof],
                    [x, y, surface],
                    shade(SHALE, relief(x, y) as i16),
                );
                b.put(x, y, surface, shade(SAND, (relief(x, y) * 2) as i16));
            }
        }
    }
    for (room, &[x, y, z]) in WARRENS.iter().enumerate().skip(1) {
        // A handful of amber brood capsules clings to the cave lip, clear of the central aisle.
        for j in 0..3i32 {
            let px = x + if room % 2 == 0 { -17 } else { 17 };
            let py = y + 9 + j * 3;
            b.slab(
                [px - 1, py - 1, z + 1],
                [px + 1, py + 1, z + 2],
                [136, 93, 54, 1],
            );
            b.put(px, py, z + 3, [214, 171, 77, 1]);
        }
    }
    // The entrance stays open beneath a broad eroded stone arch.
    for side in [-1, 1] {
        b.slab([side * 12 - 2, -82, 1], [side * 12 + 2, -80, 14], SHALE);
    }
    b.slab([-13, -82, 14], [13, -80, 17], t.wall);
}

fn shattered(b: &mut Builder<'_>) {
    let [w, h] = extent(5);
    let r = 105;
    let roads = Roads::new(
        5,
        PYRAMID,
        &[
            (PYRAMID[2], PYRAMID[6]),
            (PYRAMID[7], PYRAMID[15]),
            (PYRAMID[9], PYRAMID[11]),
        ],
    );
    let t = b.t;
    for x in -w..=w {
        for y in -h..=h {
            let ring = x.abs().max(y.abs());
            if ring > r {
                continue;
            }
            // Offset the fallen western half, opening a diagonal chasm from base to summit.
            let fault = x + (y + 15) / 3 + 11 + (y.div_euclid(8) * 3).rem_euclid(8) - 4;
            let outer = ((r - ring) / 4) * 4;
            let top = if fault < -11 {
                (outer - 26).max(0)
            } else if fault <= 7 {
                (outer - 78).max(0)
            } else {
                outer
            };
            let (d, walk) = roads.nearest(x, y);
            let chamber = super::vault(PYRAMID, x, y, true);
            if let Some((z, ceiling)) = chamber.or_else(|| (d <= 49.).then_some((walk, walk + 11)))
            {
                let floor = if d < 49. { walk } else { z };
                b.buried_cuts.push(super::super::routes::BuriedCut {
                    at: [x, y, floor],
                    top,
                    stone: t.wall,
                    surface: if fault.abs() < 12 { SHALE } else { t.trim },
                });
                stand(
                    b,
                    x,
                    y,
                    floor,
                    shade(t.trim, ((x / 5 + y / 6).rem_euclid(3) * 4 - 5) as i16),
                );
                if ceiling <= top {
                    b.slab([x, y, ceiling], [x, y, top], t.wall);
                    b.put(x, y, ceiling, shade(SHALE, -10));
                    b.put(x, y, top, if fault.abs() < 10 { SHALE } else { t.trim });
                }
            } else {
                stand(
                    b,
                    x,
                    y,
                    top,
                    if fault.abs() < 12 {
                        shade(SHALE, relief(x, y) as i16)
                    } else if ring % 4 == 0 {
                        t.trim
                    } else {
                        t.wall
                    },
                );
                if top > 4 && fault.abs() < 15 {
                    b.put(x, y, top - 3, t.accent);
                }
            }
        }
    }
    // Stone screen walls and fallen lintels mark the excavation courtyards below the break.
    for (x, y, z, tilt) in [
        (-64, -68, 4, 1),
        (-77, 14, 8, -1),
        (-24, 75, 12, 1),
        (40, -76, 13, -1),
    ] {
        b.slab([x - 6, y - 2, z], [x + 6, y + 2, z + 2], t.wall);
        b.beam(
            [x - 6 * tilt, y, z + 2],
            [x + 5 * tilt, y + 2, z + 8],
            1,
            t.trim,
        );
        b.put(x + 5 * tilt, y + 2, z + 10, t.accent);
    }
    for s in [-1, 1] {
        let x = s * 17;
        b.slab([x - 4, -97, 0], [x + 4, -91, 4], t.trim);
        for k in 0..5 {
            let d = 4 - k / 2;
            b.slab(
                [x - d, -96 + k / 2, 4 + k * 3],
                [x + d, -91 - k / 2, 6 + k * 3],
                if k == 3 { t.accent } else { t.wall },
            );
        }
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize) {
    match site {
        3 => super::monastery::landscape(b),
        4 => warrens(b),
        5 => shattered(b),
        _ => unreachable!(),
    }
}
