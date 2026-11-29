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

fn monastery(b: &mut Builder<'_>) {
    let roads = Roads::new(
        3,
        MONASTERY,
        &[
            (MONASTERY[1], [-26, -6, 5]),
            ([-26, -6, 5], MONASTERY[3]),
            (MONASTERY[4], MONASTERY[6]),
        ],
    );
    let [w, h] = extent(3);
    let t = b.t;
    for x in -w..=w {
        for y in -h..=h {
            let (d, walk) = roads.nearest(x, y);
            // A dry river cuts below the sandstone stands; the east/south bank rises in strata.
            let river = (x + 7 + y / 4 + (y as f32 * 0.064).sin().mul_add(8., 0.) as i32).abs();
            let cliff = (14 + (x + 19).div_euclid(3) + (y + 20).div_euclid(5)).clamp(0, 38);
            let natural = if river < 9 {
                -5 + river / 3
            } else {
                (cliff + relief(x, y) / 2) / 3 * 3
            };
            let transition = ((d.sqrt() - 15.) / 10.).clamp(0., 1.);
            let height =
                (walk as f32 * (1. - transition) + natural as f32 * transition).round() as i32;
            stand(
                b,
                x,
                y,
                height,
                if d < 42. {
                    t.trim
                } else if river < 7 {
                    SHALE
                } else {
                    shade(SAND, (height % 6 * 2) as i16)
                },
            );
            if height > 8 && d > 300. && (height + 1).rem_euclid(6) < 3 {
                b.put(x, y, height - 2, SHALE);
            }
        }
    }
    for (x, y, w, h, z) in [
        (-73, -7, 14, 12, 9),
        (-16, 69, 13, 8, 14),
        (31, -5, 13, 9, 19),
        (72, -47, 12, 8, 23),
        (67, 52, 11, 8, 26),
    ] {
        // Carved facade behind the worshippers' court, with three shadowed arch mouths.
        b.level_lot([x, y], [w + 1, h + 1]);
        b.slab([x - w, y - h, z], [x + w, y + h, z], t.trim);
        for xx in -w..=w {
            for yy in -h..=h {
                let depth = yy + h;
                let arch = [-w / 2, 0, w / 2].iter().any(|c| (xx - c).abs() <= 2);
                let edge = xx.abs() == w || yy == h || yy == -h;
                if edge {
                    for dz in 1..14 {
                        if !(depth == 0 && arch && dz < 9) {
                            b.put(
                                x + xx,
                                y + yy,
                                z + dz,
                                if dz % 5 == 0 { t.trim } else { SHALE },
                            );
                        }
                    }
                }
                b.put(
                    x + xx,
                    y + yy,
                    z + 14,
                    shade(t.wall, ((xx + yy) % 3) as i16 * 3),
                );
            }
        }
        for xx in [-w + 1, w - 1] {
            b.slab(
                [x + xx - 1, y - h - 1, z + 1],
                [x + xx + 1, y - h, z + 15],
                t.trim,
            );
        }
    }
    for (x, y, z) in [(-43, -36, 5), (-47, 34, 12), (45, 14, 22), (50, 57, 27)] {
        for k in 0..5 {
            let r = 4 - k;
            b.slab(
                [x - r, y - r, z + 2 * k],
                [x + r, y + r, z + 2 * k + 1],
                shade(SHALE, (k * 3) as i16),
            );
        }
        b.put(x, y, z + 10, t.light);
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
            let pass = d < 48.;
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
        3 => monastery(b),
        4 => warrens(b),
        5 => shattered(b),
        _ => unreachable!(),
    }
}
