//! Three Snowlands expeditions with different silhouettes, routes and uses.
//! The sawmill follows an icy stream, the prison descends a switchback cut,
//! and the observatory climbs around a cluster of telescope domes.
use super::*;

const MILL: &[Point] = &[
    [0, -87, 0],
    [-50, -50, 1],
    [-49, 3, 2],
    [-32, 63, 4],
    [36, 71, 4],
    [50, 16, 2],
    [40, -44, 1],
];
const PRISON: &[Point] = &[
    [0, -80, 0],
    [-68, -65, -2],
    [-66, -7, -5],
    [-67, 57, -8],
    [-8, 70, -10],
    [57, 67, -12],
    [65, 9, -13],
    [22, -22, -14],
    [66, -60, -15],
];
// Source slots 2, 4, 7 and 9 remain astronomical instruments and open gardens
// when the campaign takes the shortened nine-stop route through this complex.
const OBSERVATORY: &[Point] = &[
    [-13, -85, 0],
    [-70, -71, 2],
    [-73, -43, 3],
    [-77, -10, 5],
    [-68, 19, 5],
    [-65, 60, 8],
    [-5, 78, 9],
    [29, 61, 10],
    [69, 66, 13],
    [73, 36, 14],
    [74, 2, 15],
    [53, -56, 17],
    [-2, -5, 20],
];

pub(super) const fn stations(site: usize) -> &'static [Point] {
    match site {
        6 => MILL,
        7 => PRISON,
        8 => OBSERVATORY,
        _ => unreachable!(),
    }
}

const COPPER: Block = [89, 140, 138, 1];
const GOLD: Block = [200, 163, 82, 1];
const IRON: Block = [64, 71, 84, 1];

pub(super) fn build(b: &mut Builder<'_>, site: usize) {
    let points = stations(site);
    let routes = Roads::new(site, points, &[]);
    match site {
        6 => sawmill(b),
        7 => prison(b, &routes),
        8 => summit(b, &routes),
        _ => unreachable!(),
    }
    road_floor(
        b,
        site,
        points,
        &routes,
        if site == 6 { TIMBER } else { STONE },
    );
}

fn sawmill(b: &mut Builder<'_>) {
    // A log flume meanders through the production yard, feeding the wheel and
    // two timber racks. The sled road crosses on sleepers at separate crossings.
    for y in -93..=96 {
        let x = 5 + ((y as f32 / 27.).sin() * 11.).round() as i32;
        if y % 8 == 0 {
            b.level_water([x, y], [5, 4]);
        }
        for dx in -5i32..=5 {
            let z = if dx.abs() == 5 { 0 } else { -2 };
            stand(b, x + dx, y, z, if dx.abs() == 5 { TIMBER } else { ICE });
            if dx.abs() < 5 {
                b.put(x + dx, y, -1, crate::zone::WATER_BLOCK);
            }
        }
        if y.rem_euclid(27) < 15 {
            b.slab([x - 2, y, 0], [x, y, 1], TIMBER);
        }
    }
    let [x, y] = [-15, 0];
    b.level_lot([x, y], [3, 11]);
    for sign in [-1, 1] {
        b.slab([x + sign * 3, y - 2, 0], [x + sign * 3, y + 2, 12], STONE);
    }
    // Vertical waterwheel, eight spokes and protruding paddles.
    for j in 0..32 {
        let a = j as f32 * std::f32::consts::TAU / 32.;
        let (dy, dz) = ((9. * a.cos()).round() as i32, (9. * a.sin()).round() as i32);
        b.slab(
            [x - 1, y + dy, 11 + dz],
            [x + 1, y + dy + 1, 12 + dz],
            TIMBER,
        );
        if j % 4 == 0 {
            b.beam([x, y, 11], [x, y + dy, 11 + dz], 0, TIMBER);
            b.slab([x - 3, y + dy, 11 + dz], [x + 3, y + dy, 12 + dz], IRON);
        }
    }
    for (x, y) in [(-75, 32), (71, 47), (-65, -84)] {
        b.level_lot([x, y], [7, 9]);
        for layer in 0..3 {
            for n in 0..4 - layer {
                let xx = x + n * 3 + layer;
                b.slab(
                    [xx, y - 9, 1 + layer * 2],
                    [xx + 1, y + 9, 2 + layer * 2],
                    TIMBER,
                );
            }
        }
    }
}

fn prison(b: &mut Builder<'_>, routes: &Roads) {
    // Exposed ledges of the excavation deepen in three broad shelves. The south
    // gate, corner sentry towers and a hoist remain at the original rim height.
    for x in -94..=94 {
        for y in -90..=92 {
            let (d, z) = routes.nearest(x, y);
            let distance = d.sqrt() as i32;
            let cut = (z + ((distance - 18).max(0) / 4) * 2).min(0);
            stand(
                b,
                x,
                y,
                cut,
                if distance < 17 {
                    STONE
                } else if cut < 0 {
                    shade(STONE, 16)
                } else {
                    SNOW
                },
            );
        }
    }
    for &(x, y) in &[(-85, -87), (84, -85), (-85, 86), (87, 86)] {
        b.tower(x, y, 5, 22, Roof::Battlement);
    }
    for &(x, y) in &[(-30, -85), (31, -85)] {
        b.slab([x - 2, y - 3, 0], [x + 2, y + 3, 15], STONE);
    }
    b.slab([-32, -87, 14], [33, -84, 16], TIMBER);
    for y in [-34, 20] {
        b.slab([87, y - 2, 0], [90, y + 2, 21], TIMBER);
    }
    b.slab([88, -36, 21], [90, 22, 23], TIMBER);
    b.beam([88, 18, 22], [74, 11, 27], 1, TIMBER);
    b.slab([74, 11, 2], [74, 11, 27], IRON);
    b.slab([72, 9, 1], [76, 13, 2], TIMBER);
}

fn summit(b: &mut Builder<'_>, routes: &Roads) {
    // Stone retaining curves band the mountaintop; the radial arcades visit
    // the domes at several elevations before returning to its central instrument.
    for x in -97..=97 {
        for y in -101..=101 {
            let (d, z) = routes.nearest(x, y);
            let dist = (x as f32).hypot(y as f32 * 0.9);
            let natural = (18. - dist / 6.2).round() as i32;
            let blend = ((d.sqrt() - 9.) / 14.).clamp(0., 1.);
            let h = (z as f32 * (1. - blend) + natural as f32 * blend).round() as i32;
            stand(
                b,
                x,
                y,
                h,
                if h.rem_euclid(5) == 4 && d > 96. {
                    STONE
                } else {
                    SNOW
                },
            );
        }
    }
    // Brass meridian arc standing above a southern terrace, readable from the approach.
    for k in 0..=48 {
        let a = k as f32 * std::f32::consts::PI / 48.;
        let x = (15. * a.cos()).round() as i32;
        let z = (15. * a.sin()).round() as i32;
        b.slab(
            [x - 1, -54, 6 + z],
            [x + 1, -52, 8 + z],
            if k % 4 == 0 { GOLD } else { COPPER },
        );
    }
}

pub(in crate::campaign_dungeon) fn dress(
    b: &mut Builder<'_>,
    site: usize,
    room: usize,
    [x, y, z]: Point,
    [rx, ry]: [i32; 2],
    boss: bool,
    branch: Option<crate::campaign_dungeon::treasury::Branch>,
) {
    let legacy = legacy_room_index(site / 3, site % 3, room);
    if site == 6 && (matches!(room, 2 | 4) || boss) {
        // Snow-covered production roofs, open gables and a stack vent.
        for dy in -ry..=ry {
            let h = z + 11 + (ry - dy.abs()) / 2;
            b.slab([x - rx, y + dy, h], [x + rx, y + dy, h], SNOW);
        }
        for dx in [-rx + 1, rx - 1] {
            for dy in [-ry + 1, ry - 1] {
                b.slab(
                    [x + dx, y + dy, z + 1],
                    [x + dx + 1, y + dy + 1, z + 12],
                    TIMBER,
                );
            }
        }
        b.slab(
            [x + rx - 6, y + ry - 5, z + 11],
            [x + rx - 4, y + ry - 3, z + 22],
            STONE,
        );
    }
    if site == 7 && !matches!(room, 0 | 4) {
        // Small individual barred cells along the wall, with the main aisle
        // clear through the center of each wing.
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let (xx, yy) = (x + sx * (rx - 2), y + sy * (ry - 6));
                if branch.is_some_and(|wing| wing.reserves([xx, yy], [0, 3])) {
                    continue;
                }
                for dy in -3..=3 {
                    if dy % 2 == 0 {
                        b.slab([xx, yy + dy, z + 1], [xx, yy + dy, z + 6], IRON);
                    }
                    b.put(xx, yy + dy, z + 7, IRON);
                }
            }
        }
    }
    if site != 8 || (!matches!(legacy, 0 | 5 | 10) && !boss) {
        return;
    }
    let radius = rx.min(ry) - 2;
    let base = z + if boss {
        super::super::gate::HEIGHT + 1
    } else {
        9
    };
    // A hollow copper hemisphere with brass ribs and an observation slit.
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let rr = radius * radius - dx * dx - dy * dy;
            if rr < 0 || (dx.abs() <= 2 && dy >= -3) {
                continue;
            }
            let dz = (rr as f32).sqrt().round() as i32;
            b.put(
                x + dx,
                y + dy,
                base + dz,
                if dx.abs() <= 1 || dy.abs() <= 1 || dx.abs() == dy.abs() {
                    GOLD
                } else {
                    COPPER
                },
            );
        }
    }
    // Telescope points through the open shutter, pivoting on the central yoke.
    b.slab([x - 1, y - 1, base], [x + 1, y + 1, base + 8], IRON);
    b.beam([x, y - 4, base + 6], [x, y + 17, base + 16], 1, GOLD);
    b.slab([x - 2, y + 16, base + 14], [x + 2, y + 18, base + 18], IRON);
}
