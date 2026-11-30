//! Twelve Lavalands expeditions. The first slot explores inhabited volcanic terrain,
//! the second follows the workings of an industry, and the third leads to a stronghold.
mod fourth;
mod railway;
pub(super) use railway::cut_track_beds;
pub(super) use fourth::finish_aisles;

use super::{Block, Builder, shade};
use crate::zone::AIR_BLOCK;

type Point = [i32; 3];

const WATCH: [Point; 7] = [
    [0, -67, 1],
    [-30, -53, 5],
    [-54, -18, 10],
    [-37, 20, 14],
    [1, 3, 12],
    [44, 19, 16],
    [24, 55, 22],
];
const MINES: [Point; 11] = [
    [0, -82, 1],
    [-39, -59, 6],
    [-70, -24, 4],
    [-56, 17, 2],
    [-17, 8, 3],
    [20, -10, 7],
    [53, -32, 11],
    [74, 7, 16],
    [47, 43, 19],
    [10, 52, 15],
    [-44, 52, 10], // final drift beneath the ore body, due west of the sorting floor
];
const FOUNDRY_WARDS: [Point; 14] = [
    [-8, -88, 2],
    [-43, -71, 5],
    [-71, -45, 6],
    [-77, -9, 9],
    [-60, 24, 13],
    [-81, 65, 16],
    [-40, 75, 19],
    [-2, 52, 21],
    [35, 73, 20],
    [74, 49, 17],
    [71, 9, 12],
    [55, -31, 8],
    [19, -43, 13],
    [4, 4, 23],
];

pub(super) fn extent(site: usize) -> [i32; 2] {
    match site {
        15 => [93, 97],
        16 => [111, 111],
        17 => [116, 117],
        _ => unreachable!(),
    }
}

// The outer works remain accessible, while the campaign's last dungeon takes a
// shorter ascent through the industrial wards to the island crucible.
const CITADEL: [Point; 8] = [
    FOUNDRY_WARDS[0],
    FOUNDRY_WARDS[1],
    FOUNDRY_WARDS[2],
    FOUNDRY_WARDS[4],
    FOUNDRY_WARDS[6],
    FOUNDRY_WARDS[7],
    [-26, 24, 21],
    FOUNDRY_WARDS[13],
];

const HARBOUR: [Point; 7] = [
    [0, -64, 1],   // weighbridge
    [0, -34, 1],   // freight street
    [-49, -16, 2], // miners' yard
    [47, -12, 1],  // western lip of the wet dock
    [48, 43, 2],   // furnace yards
    [-46, 44, 4],  // pithead
    [0, 3, 1],     // central ore exchange
];
const PILGRIM: [Point; 7] = [
    [0, -63, 1],
    [-39, -35, 7],
    [0, -9, 12],
    [43, -31, 15],
    [49, 14, 18],
    [10, 39, 21],
    [-35, 40, 27],
];
const RAIL: [Point; 11] = [
    [0, -77, 1],
    [39, -78, 3],
    [67, -47, 5],
    [33, -26, 6],
    [-7, -39, 3],
    [-48, -62, 3],
    [-72, -18, 7],
    [-59, 26, 11],
    [-14, 24, 13],
    [36, 32, 15],
    [52, 72, 20],
];
const WELLS: [Point; 11] = [
    [0, -77, 1],
    [-49, -60, 2],
    [-65, -19, 1],
    [-30, -4, 3],
    [15, -30, 5],
    [57, -51, 8],
    [69, -7, 9],
    [48, 36, 9],
    [10, 65, 8],
    [-32, 48, 5],
    [-65, 71, 5],
];
const BASTION: [Point; 8] = [
    [0, -84, 1],
    [-47, -66, 5],
    [-68, -19, 12],
    [-18, -4, 19],
    [43, -32, 26],
    [66, 21, 32],
    [13, 43, 38],
    [-36, 66, 43],
];
const ARENA: [Point; 8] = [
    [0, -82, 1],
    [49, -61, 7],
    [76, -13, 12],
    [61, 38, 12],
    [14, 69, 11],
    [-45, 49, 8],
    [-63, -3, 5],
    [0, 10, 2],
];

pub(super) fn rooms(site: usize, variant: usize) -> &'static [Point] {
    match (site, variant) {
        (15, 0) => &WATCH,
        (15, 1) => &HARBOUR,
        (15, 2) => &PILGRIM,
        (15, 3) => &fourth::BATHS,
        (16, 0) => &MINES,
        (16, 1) => &RAIL,
        (16, 2) => &WELLS,
        (16, 3) => &fourth::GLASSWORKS,
        (17, 0) => &CITADEL,
        (17, 1) => &BASTION,
        (17, 2) => &ARENA,
        (17, 3) => &fourth::CATHEDRAL,
        _ => unreachable!(),
    }
}

const BASALT: Block = [67, 59, 63, 1];
const ASH: Block = [105, 84, 80, 1];
const IRON: Block = [54, 51, 56, 1];
const RUST: Block = [119, 70, 49, 1];
const WOOD: Block = [122, 85, 62, 1];
const BRASS: Block = [180, 127, 69, 1];

fn hot_crust(x: i32, y: i32) -> Block {
    // Most lava is dark cooling crust. Narrow fissures catch the eye and a few
    // isolated hot spots illuminate the banks without thousands of point lights.
    let seam = (x + (y / 5).rem_euclid(7) + y.div_euclid(8) * 2).rem_euclid(15);
    match seam {
        0 if y.rem_euclid(18) == 0 => [255, 170, 48, 13],
        0..=1 => [242, 109, 37, 1],
        2..=3 => [171, 62, 39, 1],
        _ => shade(
            [88, 51, 51, 1],
            ((x / 3 - y / 4).rem_euclid(5) - 2) as i16 * 3,
        ),
    }
}

/// Distance to a clipped, slightly lopsided volcanic outcrop, 1 at its lip.
fn outcrop(dx: i32, dy: i32, radius: [i32; 2]) -> f32 {
    let x = (dx as f32 + dy as f32 * 0.16) / radius[0] as f32;
    let y = dy as f32 / radius[1] as f32;
    x.abs().max(y.abs()).max((x.abs() + y.abs()) * 0.70)
}

fn rock_shelf(b: &mut Builder<'_>, [cx, cy, top]: Point, radius: [i32; 2], bottom: i32) {
    for dx in -radius[0] - 10..=radius[0] + 10 {
        for dy in -radius[1] - 4..=radius[1] + 4 {
            let r = outcrop(dx, dy, radius);
            if r > 1.12 {
                continue;
            }
            let h = if r <= 0.89 {
                top
            } else {
                top - (((r - 0.89) / 0.23 * (top - bottom) as f32) as i32).clamp(0, top - bottom)
            };
            let (x, y) = (cx + dx, cy + dy);
            let cap = shade(
                ASH,
                ((x.div_euclid(4) + y.div_euclid(3)).rem_euclid(4) as i16 - 2) * 3,
            );
            b.grade(x, y, b.floor + h, cap);
            // Exposed side courses form inclined bands rather than squared-off platforms.
            for z in (bottom + 1..h).filter(|z| (z + dx.div_euclid(8)).rem_euclid(6) == 0) {
                b.put(x, y, z, shade(BASALT, 15));
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Road {
    Trestle,
    Track,
    Freight,
    Causeway,
}

/// Rasterise both the walkable surface and its headroom together. The flat landings
/// at the ends give guards room to patrol before the slope begins.
fn way(b: &mut Builder<'_>, a: Point, end: Point, width: i32, road: Road) {
    if b.planned_routes {
        return;
    }
    let v = [(end[0] - a[0]) as f32, (end[1] - a[1]) as f32];
    let length = v[0].hypot(v[1]);
    let ux = v[0] / length;
    let uy = v[1] / length;
    let landing = 10.0_f32.min(length * 0.25);
    for x in a[0].min(end[0]) - width..=a[0].max(end[0]) + width {
        for y in a[1].min(end[1]) - width..=a[1].max(end[1]) + width {
            let dx = (x - a[0]) as f32;
            let dy = (y - a[1]) as f32;
            let along = dx * ux + dy * uy;
            let across = dx * uy - dy * ux;
            if along < -1.0 || along > length + 1.0 || across.abs() > width as f32 {
                continue;
            }
            let slope = ((along - landing) / (length - 2.0 * landing)).clamp(0.0, 1.0);
            let h = a[2] + ((end[2] - a[2]) as f32 * slope).round() as i32;
            let station = along.round() as i32;
            if !matches!(road, Road::Freight) {
                b.put(x, y, h - 1, BASALT);
            }
            let material = match road {
                Road::Trestle if station.rem_euclid(5) == 0 => shade(WOOD, -18),
                Road::Trestle => WOOD,
                Road::Freight => railway::lay_track(b, [x, y, h], across, station),
                Road::Track if (across.abs() - 2.5).abs() < 0.64 => [137, 129, 123, 1],
                Road::Track if station.rem_euclid(4) == 0 => WOOD,
                Road::Track => [88, 71, 68, 1],
                Road::Causeway if across.abs() >= width as f32 - 1.0 => RUST,
                Road::Causeway => shade(BASALT, (station.div_euclid(4).rem_euclid(2) * 6) as i16),
            };
            b.put(x, y, h, material);
            b.slab([x, y, h + 1], [x, y, h + 9], AIR_BLOCK);
        }
    }
    if matches!(road, Road::Trestle | Road::Causeway) && length > 27.0 {
        let z = (a[2] + end[2]) / 2;
        for side in [-1, 1] {
            let x = (0.5 * (a[0] + end[0]) as f32 + side as f32 * uy * (width + 1) as f32).round()
                as i32;
            let y = (0.5 * (a[1] + end[1]) as f32 - side as f32 * ux * (width + 1) as f32).round()
                as i32;
            b.slab([x - 1, y - 1, -6], [x + 1, y + 1, z + 3], IRON);
            b.put(x, y, z + 4, b.t.light);
        }
    }
}

fn basalt_spire(b: &mut Builder<'_>, [cx, cy]: [i32; 2], top: i32, radius: i32) {
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let r = outcrop(dx, dy, [radius, radius]);
            if r > 1.0 {
                continue;
            }
            let h = (top as f32 * (1.0 - 0.8 * r * r)) as i32;
            b.slab(
                [cx + dx, cy + dy, -7],
                [cx + dx, cy + dy, h],
                shade(BASALT, (dx + 2 * dy).rem_euclid(7) as i16),
            );
        }
    }
}

/// Round dry-stone signal tower with a ground-level guardroom, broad southern
/// doorway, a walkable internal stair and a brazier on the open parapet.
fn watchtower(b: &mut Builder<'_>, [cx, cy, z]: Point) {
    let radius = 15;
    let masonry = b.t.wall;
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let r2 = dx * dx + dy * dy;
            if r2 > radius * radius {
                continue;
            }
            let (x, y) = (cx + dx, cy + dy);
            if r2 > (radius - 2) * (radius - 2) {
                for k in 1..=33 {
                    if dy < 0 && dx.abs() <= 6 && k <= 10 {
                        continue;
                    }
                    if (dx.abs() < 2 || dy.abs() < 2) && (17..=22).contains(&k) {
                        continue;
                    }
                    if k > 30 && (dx + dy).rem_euclid(6) > 2 {
                        continue;
                    }
                    b.put(x, y, z + k, if k % 8 == 0 { b.t.trim } else { masonry });
                }
            }
            if !(dx > 4 && dy.abs() <= 8) {
                b.put(x, y, z + 28, b.t.trim);
            }
        }
    }
    // Two opposing flights climb around the east edge and reach a hatch at the top.
    for k in 0..14 {
        b.slab(
            [cx + 6, cy - 8 + k, z + 1],
            [cx + 8, cy - 8 + k, z + k + 1],
            masonry,
        );
        b.slab(
            [cx + 9, cy + 5 - k, z + 14],
            [cx + 11, cy + 5 - k, z + 15 + k],
            masonry,
        );
    }
    b.slab(
        [cx + 6, cy + 6, z + 14],
        [cx + 11, cy + 8, z + 14],
        b.t.trim,
    );
    b.slab([cx - 4, cy - 2, z + 29], [cx - 1, cy + 2, z + 31], IRON);
    b.slab(
        [cx - 3, cy - 1, z + 32],
        [cx - 2, cy + 1, z + 33],
        b.t.light,
    );
}

fn watch(b: &mut Builder<'_>) {
    // Basalt ribs at different heights stand in an old lava trench. Bridges
    // skip between the ribs; two lean signal masts point towards the final tower.
    for x in -82..=82 {
        for y in -82..=82 {
            let r = outcrop(x, y, [78, 78]);
            if r < 1.0 {
                let top = -((1.0 - r).min(0.3) * 35.0) as i32;
                b.grade(
                    x,
                    y,
                    b.floor + top,
                    if top < -4 { hot_crust(x, y) } else { ASH },
                );
            }
        }
    }
    for (i, &p) in WATCH.iter().enumerate() {
        let radius = [
            [16, 16],
            [19, 12],
            [15, 18],
            [19, 16],
            [17, 12],
            [17, 17],
            [23, 20],
        ][i];
        rock_shelf(b, p, radius, -10);
    }
    for (p, r, h) in [
        ([-70, 15], 6, 23),
        ([-20, -21], 5, 21),
        ([16, -21], 7, 16),
        ([60, 51], 6, 28),
        ([-15, 59], 8, 22),
    ] {
        basalt_spire(b, p, h, r);
    }
    for &[x, y, z] in &[WATCH[1], WATCH[3]] {
        b.beam([x - 11, y + 4, z], [x - 9, y + 6, z + 20], 1, IRON);
        b.flag(x - 9, y + 6, z + 20, 7);
        b.slab([x + 9, y - 4, z + 1], [x + 12, y + 2, z + 2], WOOD);
    }
    watchtower(b, WATCH[6]);
    way(b, [0, -86, 0], WATCH[0], 5, Road::Trestle);
    for pair in WATCH[..6].windows(2) {
        way(b, pair[0], pair[1], 5, Road::Trestle);
    }
    way(b, WATCH[5], [24, 33, 22], 5, Road::Trestle);
    way(b, [24, 33, 22], WATCH[6], 5, Road::Trestle);
}

fn headframe(b: &mut Builder<'_>, [x, y, z]: Point) {
    // A tapered winding tower with two sheaves on a shared axle and a suspended skip.
    for sx in [-1, 1] {
        for sy in [-1, 1] {
            b.beam(
                [x + sx * 8, y + sy * 6, z],
                [x + sx * 5, y + sy * 4, z + 28],
                1,
                IRON,
            );
            b.beam(
                [x + sx * 8, y + sy * 6, z + 1],
                [x - sx * 6, y + sy * 5, z + 15],
                0,
                RUST,
            );
            b.beam(
                [x + sx * 6, y + sy * 5, z + 15],
                [x - sx * 5, y + sy * 4, z + 25],
                0,
                RUST,
            );
        }
    }
    b.slab([x - 6, y - 5, z + 24], [x + 6, y + 5, z + 25], WOOD);
    b.beam([x - 6, y, z + 29], [x + 6, y, z + 29], 1, IRON);
    for dx in [-3, 3] {
        for yy in -4i32..=4 {
            for zz in -4i32..=4 {
                if (9..=17).contains(&(yy * yy + zz * zz)) {
                    b.put(x + dx, y + yy, z + 29 + zz, BRASS);
                }
            }
        }
    }
    b.beam([x + 3, y - 4, z + 29], [x + 3, y - 4, z + 9], 0, IRON);
    b.slab([x + 1, y - 6, z + 7], [x + 5, y - 2, z + 9], RUST);
    b.flag(x - 6, y + 3, z + 27, 7);
}

fn mine_cart(b: &mut Builder<'_>, [x, y, z]: Point) {
    b.slab([x - 2, y - 3, z + 1], [x + 2, y + 3, z + 2], RUST);
    for s in [-1, 1] {
        b.slab([x + s * 2, y - 3, z + 3], [x + s * 2, y + 3, z + 4], IRON);
        b.slab([x - 2, y + s * 3, z + 3], [x + 2, y + s * 3, z + 4], IRON);
    }
    b.slab(
        [x - 1, y - 2, z + 3],
        [x + 1, y + 2, z + 4],
        shade(BASALT, -12),
    );
}

fn chamber(b: &mut Builder<'_>, [cx, cy, z]: Point, radius: [i32; 2]) {
    for dx in -radius[0] - 5..=radius[0] + 5 {
        for dy in -radius[1]..=radius[1] {
            let r = outcrop(dx, dy, radius);
            if r > 1.0 {
                continue;
            }
            let (x, y) = (cx + dx, cy + dy);
            let ceiling = z + 8 + ((1.0 - r) * 8.0) as i32;
            b.put(x, y, z - 1, BASALT);
            b.put(
                x,
                y,
                z,
                shade(
                    ASH,
                    (3 * (dx.div_euclid(7) + dy.div_euclid(4)).rem_euclid(3)) as i16,
                ),
            );
            b.slab([x, y, z + 1], [x, y, ceiling], AIR_BLOCK);
            if r > 0.90 && (dx + dy).rem_euclid(9) < 4 {
                // Leave a stripe of bright copper ore on the jagged wall.
                b.put(x, y, z + 5 + dy.rem_euclid(3), BRASS);
            }
        }
    }
}

/// Build a single folded volcanic hill. Excavations pass under the roof, open into
/// a terraced cut, then disappear back into the eastern and northern ore bodies.
fn mines(b: &mut Builder<'_>) {
    for x in -96..=96 {
        for y in -101..=101 {
            let ridge = outcrop(x - 1, y, [89, 93]);
            if ridge > 1.12 {
                continue;
            }
            let crest = 47
                + (x + 2 * y).div_euclid(20).clamp(-10, 10)
                + ((x / 8 - y / 13).rem_euclid(5) - 2);
            let mut h = ((1.12 - ridge).clamp(0.0, 0.40) * 2.5 * crest as f32).round() as i32;
            // Steep benches and a tilted face are visible from the haulage galleries.
            let pit = outcrop(x - 12, y - 22, [41, 35]);
            if pit < 1.28 {
                let bench = (pit * 4.5).floor() as i32;
                h = h.min(bench * bench * 2 - 2);
            }
            let cap = if h <= 1 && pit < 0.48 {
                hot_crust(x, y)
            } else {
                shade(
                    BASALT,
                    (9 + 4 * ((x + 2 * y).div_euclid(6) + h / 5).rem_euclid(4)) as i16,
                )
            };
            b.grade(x, y, b.floor + h, cap);
        }
    }
    for (i, &p) in MINES.iter().enumerate() {
        let r = if i == 10 {
            [21, 17]
        } else if i % 3 == 0 {
            [17, 12]
        } else {
            [14, 14]
        };
        chamber(b, p, r);
    }
    // Miners can cut back to the open pit under the headframe or explore an abandoned seam.
    for (a, c) in [
        (MINES[3], [-37, 31, 4]),
        ([-37, 31, 4], MINES[9]),
        (MINES[6], [70, -55, 13]),
        ([70, -55, 13], [62, -67, 13]),
    ] {
        way(b, a, c, 5, Road::Track);
    }
    chamber(b, [62, -67, 13], [10, 9]);
    headframe(b, [9, 26, 12]);
    mine_cart(b, [-47, -66, 6]);
    mine_cart(b, [65, -69, 13]);
    mine_cart(b, [39, 50, 19]);
    // Drift portals are trapezoids, with a lamp clear of the cart path.
    for &[x, y, z] in &[MINES[1], MINES[3], MINES[8], MINES[10]] {
        for s in [-1, 1] {
            b.beam([x + s * 11, y + 8, z], [x + s * 9, y + 8, z + 10], 1, WOOD);
        }
        b.beam([x - 10, y + 8, z + 11], [x + 10, y + 8, z + 11], 1, WOOD);
        b.put(x + 8, y + 7, z + 9, b.t.light);
    }
    way(b, [0, -103, 0], MINES[0], 5, Road::Track);
    for pair in MINES.windows(2) {
        way(b, pair[0], pair[1], 5, Road::Track);
    }
    // A skip loader and outcropping in the deepest boss gallery.
    let [x, y, z] = MINES[10];
    b.beam([x - 12, y + 6, z], [x - 12, y + 6, z + 13], 1, IRON);
    b.beam([x - 12, y + 6, z + 13], [x + 4, y + 6, z + 13], 1, IRON);
    b.beam([x + 4, y + 6, z + 13], [x + 4, y + 6, z + 7], 0, BRASS);
    b.slab([x + 2, y + 4, z + 5], [x + 6, y + 8, z + 7], RUST);
}

/// Cut the final drift through the ore body between the sorting floor and the
/// vault. Continuous rock cheeks and overhead lagging keep the hillside outside.
pub(super) fn finish_mine_drift(b: &mut Builder<'_>, halls: &[super::halls::Hall]) {
    let vault = &halls[halls.len() - 1];
    let sorting = &halls[halls.len() - 2];
    let west = vault.center[0] + vault.radii[0];
    let east = sorting.center[0] - sorting.radii[0];
    let [_, cy, bottom] = vault.center;
    let rise = sorting.center[2] - bottom;
    debug_assert_eq!(cy, sorting.center[1]);
    debug_assert!(east - west >= rise.abs());
    for x in west + 1..east {
        let tread = bottom + (x - west) * rise / (east - west);
        let frame = (x - west).rem_euclid(6) == 2;
        for dy in -7i32..=7 {
            let y = cy + dy;
            b.slab([x, y, bottom - 2], [x, y, tread], BASALT);
            if dy.abs() == 7 {
                b.slab([x, y, tread + 1], [x, y, tread + 8], if frame { WOOD } else { BASALT });
                if frame && dy < 0 { b.put(x, y, tread + 5, b.t.light); }
            } else {
                b.slab([x, y, tread + 1], [x, y, tread + 7], [255, 255, 255, 0x40]);
                b.put(x, y, tread + 8, if frame { WOOD } else { BASALT });
            }
        }
    }
}

fn curtain(b: &mut Builder<'_>, a: Point, e: Point, height: i32) {
    let dx = e[0] - a[0];
    let dy = e[1] - a[1];
    let n = dx.abs().max(dy.abs());
    for k in 0..=n {
        let x = a[0] + dx * k / n;
        let y = a[1] + dy * k / n;
        let floor = a[2] + (e[2] - a[2]) * k / n;
        let h = floor + height;
        let stone = shade(b.t.wall, ((k / 6).rem_euclid(3) * 4) as i16);
        b.slab([x - 1, y - 1, -3], [x + 1, y + 1, h], stone);
        b.slab([x - 2, y - 2, h], [x + 2, y + 2, h + 1], b.t.trim);
        if k.rem_euclid(7) < 3 {
            b.slab([x - 1, y - 1, h + 2], [x + 1, y + 1, h + 4], stone);
        }
    }
}

fn furnace(b: &mut Builder<'_>, [cx, cy, z]: Point, r: i32, h: i32) {
    for k in 0..=h {
        let width = r - (k * (r - 3) / h);
        for x in -width..=width {
            for y in -width..=width {
                let d = x * x + y * y;
                if d > width * width || d < (width - 2).pow(2) {
                    continue;
                }
                let mat = if k % 8 < 2 || k + 2 > h {
                    IRON
                } else if k < 7 && y < 0 && x.abs() < 3 {
                    b.t.light
                } else {
                    RUST
                };
                b.put(cx + x, cy + y, z + k, mat);
            }
        }
    }
}

fn flying_buttress(b: &mut Builder<'_>, x: i32, y: i32, z: i32, direction: i32) {
    b.slab([x - 2, y - 2, z], [x + 2, y + 2, z + 7], IRON);
    b.beam([x, y, z + 7], [x + 10 * direction, y, z + 20], 1, b.t.trim);
}

/// An ironworks occupies a crescent of cliffs. A high aqueduct spans the inner
/// crater; the walking route crosses below it, skirts the furnaces, and enters
/// the suspended forge across a narrow viaduct.
fn citadel(b: &mut Builder<'_>) {
    for x in -108..=108 {
        for y in -108..=108 {
            let pit = outcrop(x - 4, y - 4, [45, 44]);
            let outer = outcrop(x, y, [94, 100]);
            if outer > 1.10 {
                continue;
            }
            let h = if pit < 0.88 {
                -7
            } else {
                let inner = ((pit - 0.88) * 23.0).clamp(0.0, 17.0);
                let rim = ((1.10 - outer) * 50.0).clamp(0.0, 17.0);
                (inner.min(rim) as i32 / 3) * 3
            };
            let cap = if h < 0 {
                hot_crust(x, y)
            } else {
                shade(BASALT, (3 * ((x / 5 - y / 6).rem_euclid(5))) as i16)
            };
            b.grade(x, y, b.floor + h, cap);
        }
    }
    for (i, &p) in FOUNDRY_WARDS.iter().enumerate() {
        let radius = if i == 13 {
            [20, 18]
        } else if i == 6 {
            [19, 16]
        } else {
            [16, 14]
        };
        rock_shelf(b, p, radius, -7);
    }
    let wall = [
        [-22, -100, 2],
        [-67, -82, 5],
        [-91, -44, 6],
        [-96, 12, 9],
        [-101, 68, 15],
        [-57, 98, 18],
        [-15, 91, 19],
        [26, 100, 20],
        [90, 73, 16],
        [96, 16, 12],
        [82, -47, 8],
        [37, -73, 8],
    ];
    for pair in wall.windows(2) {
        curtain(b, pair[0], pair[1], 13);
    }
    // Four industrial landmarks give the wards different functions and silhouettes.
    for (p, r, h) in [
        ([-81, -31, 8], 8, 38),
        ([-87, -11, 9], 6, 49),
        ([89, 43, 13], 6, 33),
        ([57, 61, 17], 8, 42),
    ] {
        furnace(b, p, r, h);
    }
    for (x, y, z) in [(-63, 52, 15), (-52, 64, 18), (-40, 69, 19)] {
        flying_buttress(b, x, y, z, 1);
    }
    // Open-front casting shed: a line of columns and a continuous sloping roof.
    for i in 0..28 {
        let x = -98 + i;
        let h = 36 - i / 6;
        b.slab([x, -51, h], [x, -18, h + 1], IRON);
    }
    for x in [-96, -74] {
        for y in [-48, -23] {
            b.slab([x, y, 3], [x + 1, y + 1, 34], RUST);
        }
    }
    // Elevated iron conduit hangs far above a perpendicular path and drains to the crater.
    for (x, y) in [(-62, 13), (-29, 4), (6, -5), (39, -14)] {
        b.slab([x - 2, y - 2, -6], [x + 2, y + 2, 33], b.t.wall);
    }
    b.beam([-63, 13, 34], [42, -15, 34], 2, IRON);
    b.beam([-63, 13, 37], [42, -15, 37], 1, RUST);
    // Final crucible has a ribbed iron crown around its central fighting deck.
    let [cx, cy, z] = FOUNDRY_WARDS[13];
    for (dx, dy) in [(-15, -6), (-14, 9), (0, 15), (14, 9), (15, -6)] {
        b.slab(
            [cx + dx - 1, cy + dy - 1, z],
            [cx + dx + 1, cy + dy + 1, z + 23],
            IRON,
        );
        b.beam([cx + dx, cy + dy, z + 23], [cx, cy, z + 34], 1, b.t.trim);
    }
    b.slab([cx - 3, cy - 3, z + 33], [cx + 3, cy + 3, z + 36], RUST);
    b.flag(cx, cy, z + 36, 11);
    way(b, [0, -111, 0], FOUNDRY_WARDS[0], 6, Road::Causeway);
    for pair in FOUNDRY_WARDS.windows(2) {
        way(b, pair[0], pair[1], 6, Road::Causeway);
    }
    // A wall walk connects the foundry yard to the coal quay across a little side ward.
    way(b, FOUNDRY_WARDS[2], [-52, -9, 8], 4, Road::Causeway);
    way(b, [-52, -9, 8], FOUNDRY_WARDS[4], 4, Road::Causeway);
}

// Upper foundry shortcut across the inner caldera.
fn inner_works(b: &mut Builder<'_>) {
    citadel(b);
    let staging = CITADEL[6];
    rock_shelf(b, staging, [18, 17], -7);
    for pair in CITADEL.windows(2) {
        way(b, pair[0], pair[1], 6, Road::Causeway);
    }
}

/// Basalt cottages with a usable doorway and shuttered windows. The broad guild
/// hall uses the same local building tradition as the cottages on either approach.
fn smith_house(b: &mut Builder<'_>, [x, y, z]: Point, [rx, ry]: [i32; 2], roof: Block) {
    b.level_lot([x, y], [rx + 2, ry + 2]);
    for dx in -rx - 1..=rx + 1 {
        for dy in -ry - 1..=ry + 1 {
            b.grade(x + dx, y + dy, b.floor + z, BASALT);
            let side = dx.abs() == rx && dy.abs() <= ry;
            let end = dy.abs() == ry && dx.abs() <= rx;
            if side || end {
                let timber = dx.abs() == rx && dy.abs() == ry;
                for h in 1..=7 {
                    if dy == -ry && dx.abs() <= 1 && h <= 5 {
                        continue;
                    }
                    let window =
                        (side && dy.abs() < 2 || end && dx.abs() == rx - 2) && (4..=5).contains(&h);
                    if !window {
                        let wall = if timber || h == 7 {
                            WOOD
                        } else {
                            shade(ASH, (h % 3 * 4) as i16)
                        };
                        b.put(x + dx, y + dy, z + h, wall);
                    }
                }
            }
            let pitch = (rx + 1 - dx.abs()) / 2;
            if end && pitch > 0 {
                b.slab(
                    [x + dx, y + dy, z + 8],
                    [x + dx, y + dy, z + 7 + pitch],
                    WOOD,
                );
            }
            b.put(
                x + dx,
                y + dy,
                z + 8 + pitch,
                shade(roof, (dy.div_euclid(3).rem_euclid(2) * 7) as i16),
            );
        }
    }
    b.slab(
        [x + rx - 2, y + ry - 2, z + 6],
        [x + rx - 1, y + ry - 1, z + 12],
        IRON,
    );
    b.put(x - 2, y - ry - 1, z + 5, b.t.light);
}

fn freight_wharf(b: &mut Builder<'_>) {
    use crate::zone::WATER_BLOCK;
    // The rectangular wet dock and its two mooring piers must share a waterline.
    b.level_water([76, -6], [17, 41]);
    for x in 63..=92 {
        for y in -46..=34 {
            let lower = ((x - 62).min(93 - x).min(y + 47).min(35 - y)).min(6);
            b.grade(x, y, b.floor - lower - 1, ASH);
            b.slab([x, y, -lower], [x, y, -1], WATER_BLOCK);
        }
    }
    for y in [-27, 14] {
        for x in 59..=83 {
            let deck = if x % 5 == 0 { shade(WOOD, -11) } else { WOOD };
            b.slab([x, y - 2, 0], [x, y + 2, 1], deck);
        }
        for x in [67, 79] {
            for side in [-2, 2] {
                b.slab([x, y + side, -7], [x, y + side, 2], IRON);
            }
        }
        // Coal barges alongside the piers. Leave a hollow hold between the gunwales.
        for dx in -8i32..=8 {
            let width = 3 - dx.abs() / 3;
            let cx = 74 + dx;
            b.slab([cx, y + 6 - width, -1], [cx, y + 6 + width, 0], WOOD);
            for side in [-1, 1] {
                b.put(cx, y + 6 + side * width, 1, RUST);
            }
        }
    }
    // Jib, diagonal brace, hoist chain and the ore sack at its end.
    b.beam([63, 4, -4], [63, 4, 19], 1, IRON);
    b.beam([63, 4, 18], [76, 3, 20], 1, WOOD);
    b.beam([63, 4, 10], [73, 3, 18], 0, BRASS);
    b.beam([75, 3, 19], [75, 3, 5], 0, IRON);
    b.slab([74, 2, 3], [76, 4, 5], RUST);
}

/// A dwarven freight town on the banks of a flooded quarry. The weigh road
/// passes two guarded approaches to the ore exchange. Both residential lanes,
/// the quays, and the upper mine and furnace yards can be taken independently.
fn harbour(b: &mut Builder<'_>) {
    for (room, &[cx, cy, z]) in HARBOUR.iter().enumerate() {
        let exchange = room + 1 == HARBOUR.len();
        let [rx, ry]: [i32; 2] = if exchange { [20, 15] } else { [16, 14] };
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                if dx.abs() + dy.abs() > rx + ry - 4 {
                    continue;
                }
                let paving = if exchange {
                    if dx.abs() == 11 && dy.abs() <= 11 || dy.abs() == 11 && dx.abs() <= 11 {
                        BRASS
                    } else {
                        shade(
                            BASALT,
                            (dx.div_euclid(3) + dy.div_euclid(3)).rem_euclid(2) as i16 * 5,
                        )
                    }
                } else if room == 3 {
                    shade(WOOD, (dy.div_euclid(2).rem_euclid(3) * 7) as i16)
                } else {
                    shade(
                        ASH,
                        ((dx.div_euclid(3) - dy.div_euclid(4)).rem_euclid(3) * 3) as i16,
                    )
                };
                b.grade(cx + dx, cy + dy, b.floor + z, paving);
            }
        }
    }

    // The crooked main street brushes the near sentries at the weighbridge.
    let main = [
        [0, -108, 0],
        [-6, -74, 1],
        [5, -50, 1],
        [-6, -33, 1],
        [0, -17, 1],
        HARBOUR[6],
    ];
    for section in main.windows(2) {
        way(b, section[0], section[1], 5, Road::Causeway);
    }
    for (a, end) in [
        ([-3, -81, 1], [-48, -66, 1]),
        ([-48, -66, 1], HARBOUR[2]),
        (HARBOUR[2], [-26, 2, 2]),
        ([-26, 2, 2], HARBOUR[6]),
        ([4, -77, 1], [46, -64, 1]),
        ([46, -64, 1], HARBOUR[3]),
        (HARBOUR[3], [26, 4, 1]),
        ([26, 4, 1], HARBOUR[6]),
        (HARBOUR[3], HARBOUR[4]),
        (HARBOUR[4], [2, 63, 3]),
        ([2, 63, 3], HARBOUR[5]),
        (HARBOUR[5], HARBOUR[2]),
        (HARBOUR[4], [26, 4, 1]),
        (HARBOUR[5], [-26, 2, 2]),
    ] {
        way(b, a, end, 4, Road::Track);
    }
    freight_wharf(b);

    for (house, (at, size, roof)) in [
        ([-67, -48, 1], [6, 6], RUST),
        ([-31, -47, 1], [6, 5], IRON),
        ([-67, -67, 1], [5, 6], IRON),
        ([28, -48, 1], [6, 5], RUST),
        ([60, -65, 1], [7, 6], IRON),
        ([71, -54, 1], [5, 5], RUST),
        ([-71, 11, 2], [6, 7], RUST),
        ([-19, 44, 3], [6, 5], IRON),
        ([21, 42, 2], [5, 5], RUST),
        ([57, 68, 2], [10, 6], IRON),
        ([-44, 71, 4], [8, 5], RUST),
        ([0, 30, 1], [12, 8], RUST),
    ]
    .into_iter()
    .enumerate()
    {
        smith_house(b, at, size, roof);
        super::furnishings::furnish_home(b, at, 0, 15, house);
    }
    // Covered exchange counters flank the chief, leaving three clear ways out.
    for side in [-1, 1] {
        let x = 16 * side;
        b.level_lot([x, 13], [3, 4]);
        b.slab([x - 3, 10, 2], [x + 3, 11, 3], WOOD);
        for dx in [-3, 3] {
            b.slab([x + dx, 13, 1], [x + dx, 13, 8], WOOD);
        }
        for y in 9..=15 {
            b.slab(
                [x - 3, y, 8 + (y - 9) / 3],
                [x + 3, y, 8 + (y - 9) / 3],
                RUST,
            );
        }
    }
    // A balance for weighing ore at the exchange. Two brass pans hang from its beam.
    let tool_iron = [68, 71, 74, 1];
    b.level_lot([6, 8], [4, 2]);
    b.slab([3, 7, 1], [9, 9, 2], BASALT);
    b.beam([6, 8, 2], [6, 8, 7], 0, tool_iron);
    b.beam([3, 8, 7], [9, 8, 7], 0, WOOD);
    for x in [3, 9] {
        b.beam([x, 8, 4], [x, 8, 6], 0, tool_iron);
        b.slab([x - 1, 7, 4], [x + 1, 9, 4], BRASS);
    }
    // Miners sharpen picks at a horned anvil beside the pithead.
    b.level_lot([-46, 57], [3, 2]);
    b.slab([-49, 55, 1], [-43, 59, 4], BASALT);
    b.slab([-47, 56, 5], [-45, 58, 5], WOOD);
    b.slab([-47, 57, 6], [-45, 57, 6], tool_iron);
    b.slab([-49, 56, 7], [-44, 58, 7], tool_iron);
    b.put(-43, 57, 7, tool_iron);
    b.level_lot([72, 48], [8, 9]);
    furnace(b, [72, 48, 2], 7, 24);
    b.level_lot([-66, 64], [10, 9]);
    headframe(b, [-66, 64, 4]);
    mine_cart(b, [-65, 52, 4]);
    b.level_lot([-65, 52], [3, 4]);
}

/// A walled processional path folds along overlapping ledges under carved stone
/// arches. A ring of fire bowls and the tall sanctum roof mark the high terrace.
fn pilgrim_steps(b: &mut Builder<'_>) {
    for x in -77i32..=77 {
        for y in -76i32..=76 {
            let r = outcrop(x + 2, y - 12, [69, 67]);
            if r > 1.0 {
                continue;
            }
            let h = (((1.0 - r) * 36.0) as i32 / 4) * 4;
            b.grade(x, y, b.floor + h, shade(ASH, (h / 4 % 3 * 4) as i16));
        }
    }
    for (i, &[x, y, z]) in PILGRIM.iter().enumerate() {
        rock_shelf(b, [x, y, z], [21, 19], -1);
        for dx in [-14, 14] {
            for dy in [-11, 11] {
                b.slab(
                    [x + dx - 2, y + dy - 2, z],
                    [x + dx + 2, y + dy + 2, z + 2],
                    IRON,
                );
                b.slab(
                    [x + dx - 1, y + dy - 1, z + 3],
                    [x + dx + 1, y + dy + 1, z + 4],
                    RUST,
                );
                b.put(x + dx, y + dy, z + 5, b.t.light);
            }
        }
        if i % 2 == 1 {
            for s in [-1, 1] {
                b.beam(
                    [x + s * 14, y + 10, z],
                    [x + s * 12, y + 10, z + 13],
                    1,
                    b.t.wall,
                );
                b.beam(
                    [x + s * 12, y + 10, z + 13],
                    [x + s * 7, y + 10, z + 18],
                    1,
                    b.t.trim,
                );
            }
            b.beam([x - 7, y + 10, z + 18], [x + 7, y + 10, z + 18], 1, IRON);
        }
    }
    let [x, y, z] = PILGRIM[6];
    for k in 0..=13 {
        let w = 19 - k;
        b.slab(
            [x - w, y - w, z + 19 + k],
            [x + w, y + w, z + 19 + k],
            if k % 3 == 0 { BRASS } else { BASALT },
        );
    }
    for dx in [-15, 15] {
        for dy in [-15, 15] {
            b.slab(
                [x + dx - 1, y + dy - 1, z],
                [x + dx + 1, y + dy + 1, z + 19],
                IRON,
            );
        }
    }
    route(b, [0, -86, 0], &PILGRIM, 6, Road::Causeway);
    way(b, PILGRIM[2], [-23, 15, 17], 4, Road::Causeway);
    way(b, [-23, 15, 17], PILGRIM[5], 4, Road::Causeway);
}

fn route(b: &mut Builder<'_>, start: Point, rooms: &[Point], width: i32, road: Road) {
    let mut previous = start;
    for &station in rooms {
        way(b, previous, station, width, road);
        previous = station;
    }
}

/// Freight climbs out of a broad switching yard, turns under the gantries, and
/// climbs a spiral of trestles to the elevated engine shed. The sidings rejoin
/// at the loading dock; the round turntable remains a separate landmark.
fn railway(b: &mut Builder<'_>) {
    for x in -90i32..=90 {
        for y in -95i32..=91 {
            let r = outcrop(x, y, [85, 88]);
            if r > 1.0 {
                continue;
            }
            let channel = (x - y / 2 + 12).abs();
            let h = if channel < 15 {
                -7 + channel / 5
            } else {
                (r * 6.0) as i32 - 3
            };
            b.grade(
                x,
                y,
                b.floor + h,
                if channel < 13 { hot_crust(x, y) } else { ASH },
            );
        }
    }
    for &p in &RAIL {
        rock_shelf(b, p, [19, 16], -7);
    }
    for (a, e) in [
        (RAIL[0], [10, -57, 2]),
        ([10, -57, 2], RAIL[4]),
        (RAIL[2], [64, -19, 6]),
        ([64, -19, 6], RAIL[3]),
        (RAIL[5], [-76, -53, 5]),
        ([-76, -53, 5], RAIL[6]),
        (RAIL[8], [-2, 45, 16]),
        ([-2, 45, 16], RAIL[9]),
    ] {
        way(b, a, e, 4, Road::Freight);
    }
    for (x, y, z) in [(45, -68, 4), (-62, -52, 4), (9, 37, 14)] {
        for s in [-1, 1] {
            b.beam(
                [x + s * 13, y - 3, z - 2],
                [x + s * 11, y + 2, z + 14],
                1,
                IRON,
            );
            b.beam(
                [x + s * 13, y + 7, z - 2],
                [x + s * 11, y + 2, z + 14],
                1,
                IRON,
            );
        }
        b.beam([x - 13, y + 2, z + 15], [x + 13, y + 2, z + 15], 1, RUST);
        b.beam([x + 7, y + 2, z + 15], [x + 7, y + 2, z + 7], 0, IRON);
    }
    let [cx, cy, z] = RAIL[10];
    for dx in -20i32..=20 {
        for dy in -20i32..=20 {
            let d = dx * dx + dy * dy;
            if d <= 400 {
                let material = if d > 320 {
                    crate::surface::Finish::Iron.apply(IRON)
                } else {
                    crate::surface::Finish::Planks.apply(WOOD)
                };
                b.put(cx + dx, cy + dy, z, material);
            }
        }
    }
    // The repair shed has a sawtooth roof and alternating bright clerestory slits.
    for dx in -17i32..=17 {
        let roof = z + 16 + (dx + 17).rem_euclid(9);
        b.slab([cx + dx, cy - 17, roof], [cx + dx, cy + 14, roof + 1], IRON);
        if (dx + 17).rem_euclid(9) == 8 {
            for d in [-12, -3, 6] {
                b.slab(
                    [cx + dx, cy + d, roof - 7],
                    [cx + dx, cy + d + 3, roof],
                    RUST,
                );
            }
        }
    }
    for dx in [-17, 17] {
        for dy in [-14, 12] {
            b.slab(
                [cx + dx - 1, cy + dy - 1, z],
                [cx + dx + 1, cy + dy + 1, z + 20],
                IRON,
            );
        }
    }
    route(b, [0, -103, 0], &RAIL, 5, Road::Freight);
    railway::freight_yard(b);
}

/// The sulfur works extends between coloured mineral pools. Pipe bridges, boiler
/// drums and the rings of pale yellow sinter are visible from the branching dikes.
fn sulfur_wells(b: &mut Builder<'_>) {
    let sulfur = [196, 169, 76, 1];
    let sinter = [144, 137, 98, 1];
    let brine = [109, 149, 117, 1];
    for x in -94i32..=94 {
        for y in -96i32..=96 {
            let mut pool = 2.0f32;
            for (cx, cy, rx, ry) in [
                (-31, -34, 26, 27),
                (42, -5, 24, 23),
                (-15, 37, 26, 25),
                (-71, 33, 15, 14),
                (35, 73, 23, 12),
            ] {
                pool = pool.min(((x - cx) as f32 / rx as f32).hypot((y - cy) as f32 / ry as f32));
            }
            if pool > 1.26 {
                continue;
            }
            let h = (pool * 4.0) as i32 - 6;
            let cap = if pool < 0.74 {
                brine
            } else if pool < 1.04 {
                sulfur
            } else {
                sinter
            };
            b.grade(
                x,
                y,
                b.floor + h,
                shade(cap, ((x / 4 + y / 6).rem_euclid(4) * 3) as i16),
            );
            if pool < 0.73 {
                b.slab([x, y, h + 1], [x, y, -3], crate::zone::WATER_BLOCK);
            }
        }
    }
    for &p in &WELLS {
        rock_shelf(b, p, [18, 16], -6);
    }
    // Capped wellheads collect gas through low ducts. Elevated elbows pass overhead.
    for (x, y, h, r) in [
        (-31, -34, 8, 4),
        (42, -5, 10, 5),
        (-15, 37, 12, 5),
        (35, 73, 8, 4),
    ] {
        furnace(b, [x, y, -3], r, h + 3);
        b.slab(
            [x - r - 1, y - r - 1, h],
            [x + r + 1, y + r + 1, h + 1],
            sulfur,
        );
        b.beam([x, y, h + 2], [x + 13, y, h + 2], 1, BRASS);
        b.beam([x + 13, y, h + 2], [x + 13, y, -3], 1, IRON);
    }
    for (x, y, z) in [(45, -72, 1), (-57, 12, 3), (-45, 84, 4)] {
        for dx in -15i32..=15 {
            for dy in -6i32..=6 {
                for dz in -6i32..=6 {
                    if (23..=37).contains(&(dy * dy + dz * dz))
                        || dx.abs() == 15 && dy * dy + dz * dz <= 36
                    {
                        b.put(
                            x + dx,
                            y + dy,
                            z + 8 + dz,
                            if dx.rem_euclid(7) == 0 { IRON } else { RUST },
                        );
                    }
                }
            }
        }
        b.slab([x - 9, y - 3, z], [x - 7, y + 3, z + 4], BASALT);
        b.slab([x + 7, y - 3, z], [x + 9, y + 3, z + 4], BASALT);
    }
    route(b, [0, -103, 0], &WELLS, 5, Road::Trestle);
    way(b, WELLS[3], [-20, 24, 5], 4, Road::Trestle);
    way(b, [-20, 24, 5], WELLS[9], 4, Road::Trestle);
}

fn suspension(b: &mut Builder<'_>, a: Point, e: Point) {
    if b.planned_routes {
        return;
    }
    let len = ((e[0] - a[0]) as f32).hypot((e[1] - a[1]) as f32);
    let normal = [(e[1] - a[1]) as f32 / len, (a[0] - e[0]) as f32 / len];
    for side in [-1, 1] {
        let at = |f: f32, lift: i32| -> Point {
            [
                (a[0] as f32 + (e[0] - a[0]) as f32 * f + normal[0] * 7.5 * side as f32).round()
                    as i32,
                (a[1] as f32 + (e[1] - a[1]) as f32 * f + normal[1] * 7.5 * side as f32).round()
                    as i32,
                (a[2] as f32 + (e[2] - a[2]) as f32 * f).round() as i32 + lift,
            ]
        };
        let mut last = at(0.2, 18);
        for i in 2..=8 {
            let t = i as f32 / 10.0;
            let depth = 5 + ((t - 0.5).powi(2) * 144.0) as i32;
            let p = at(t, depth);
            b.beam(last, p, 0, IRON);
            b.beam(at(t, 0), p, 0, RUST);
            if i == 2 || i == 8 {
                b.beam(at(t, -7), p, 1, BASALT);
            }
            last = p;
        }
    }
}

/// Chain spans over a deep rift make a rising zigzag between the bastion's
/// separate cliff keeps. The route is far above the basalt river by its crown.
fn chainbridge(b: &mut Builder<'_>) {
    for x in -104i32..=104 {
        for y in -103i32..=103 {
            let cleft = (x - y / 3).abs();
            let r = outcrop(x, y, [96, 99]);
            if r > 1.0 {
                continue;
            }
            let h = if cleft < 38 {
                -12 + (cleft / 8)
            } else {
                ((cleft - 38) / 4).min(13)
            };
            b.grade(
                x,
                y,
                b.floor + h,
                if h < -9 { hot_crust(x, y) } else { BASALT },
            );
        }
    }
    for (i, &[x, y, z]) in BASTION.iter().enumerate() {
        rock_shelf(b, [x, y, z], [21, 18], -12);
        if i % 2 == 0 {
            for dx in [-16, 16] {
                let sy = if i % 4 == 0 { 13 } else { -13 };
                let base = [x + dx, y + sy, z];
                b.slab(
                    [base[0] - 3, base[1] - 3, z],
                    [base[0] + 3, base[1] + 3, z + 23],
                    b.t.wall,
                );
                b.slab(
                    [base[0] - 4, base[1] - 4, z + 22],
                    [base[0] + 4, base[1] + 4, z + 24],
                    b.t.trim,
                );
                b.flag(base[0], base[1], z + 24, 8);
            }
        }
    }
    route(b, [0, -111, 0], &BASTION, 5, Road::Trestle);
    for p in BASTION.windows(2) {
        suspension(b, p[0], p[1]);
    }
}

/// The arena is cut into a crater, with an arcaded exterior and six banks of
/// stepped seating. Traverse the spectator galleries, then enter the low arena
/// through the west competitors' tunnel.
fn arena(b: &mut Builder<'_>) {
    for x in -97i32..=97 {
        for y in -99i32..=99 {
            let r = (x as f32 / 88.0).hypot((y - 4) as f32 / 83.0);
            if r > 1.12 {
                continue;
            }
            let h = if r < 0.38 {
                0
            } else if r <= 0.80 {
                2 + 2 * ((r - 0.38) * 16.0) as i32
            } else {
                12
            };
            let stone = if r < 0.38 {
                ASH
            } else if h % 4 == 0 {
                shade(BASALT, 19)
            } else {
                BASALT
            };
            b.grade(x, y, b.floor + h, stone);
            if (0.395..0.415).contains(&r) && (y - 4).abs() > 8 {
                b.slab([x, y, h], [x, y, h + 4], IRON);
            }
            if (1.026..1.07).contains(&r) {
                let phi = (y as f32 - 4.0).atan2(x as f32);
                let arcade = (phi * 12.0).sin().abs();
                let spring = if arcade > 0.78 {
                    h + 1
                } else {
                    h + 6 + (5.0 * (1.0 - arcade)) as i32
                };
                b.slab([x, y, spring], [x, y, h + 15], b.t.wall);
                b.put(x, y, h + 16, b.t.trim);
            }
        }
    }
    let [cx, cy, z] = ARENA[7];
    for k in -27i32..=27 {
        // Pale starting lines and two burned victory pyres identify the pit.
        b.put(cx + k, cy - 19, z - 1, BRASS);
        b.put(cx + k, cy + 19, z - 1, BRASS);
    }
    for dx in [-23, 23] {
        furnace(b, [cx + dx, cy + 12, 0], 5, 12);
    }
    for &p in &ARENA {
        chamber(b, p, [21, 17]);
    }
    route(b, [0, -111, 0], &ARENA, 6, Road::Causeway);
    // A barrel-vaulted access tunnel carries challengers underneath the west seats.
    for x in -46..=-32 {
        for y in -4i32..=10 {
            let h = 12 + (7 - (y - 3).abs()) / 2;
            b.put(x, y, h, IRON);
        }
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize, variant: usize) {
    match (site, variant) {
        (15, 0) => watch(b),
        (15, 1) => harbour(b),
        (15, 2) => pilgrim_steps(b),
        (15, 3) => fourth::baths(b),
        (16, 0) => mines(b),
        (16, 1) => railway(b),
        (16, 2) => sulfur_wells(b),
        (16, 3) => fourth::glassworks(b),
        (17, 0) => inner_works(b),
        (17, 1) => chainbridge(b),
        (17, 2) => arena(b),
        (17, 3) => fourth::cathedral(b),
        _ => unreachable!(),
    }
}
