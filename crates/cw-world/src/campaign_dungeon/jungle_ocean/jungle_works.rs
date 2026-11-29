//! Three jungle routes built around irrigation, a cliffside rookery and a royal elephant court.
use super::*;

const LOCKS: [Point; 8] = [
    [0, -81, 0],
    [-49, -68, 1],
    [-67, -19, 4],
    [-44, 31, 4],
    [1, 66, 8],
    [48, 51, 8],
    [65, 4, 5],
    [18, -21, 4],
];
const ROOKERY: [Point; 7] = [
    [0, -79, 1],
    [49, -56, 7],
    [61, -4, 13],
    [24, 44, 19],
    [-30, 65, 22],
    [-65, 14, 26],
    [-31, -27, 32],
];
const CITADEL: [Point; 12] = [
    [0, -88, 1],
    [48, -81, 3],
    [72, -61, 3],
    [80, -29, 6],
    [51, 10, 6],
    [72, 38, 8],
    [57, 67, 10],
    [3, 78, 12],
    [-25, 82, 12],
    [-56, 55, 14],
    [-71, 5, 16],
    [-28, -25, 20],
];

pub(super) fn rooms(site: usize) -> &'static [Point] {
    match site {
        9 => &LOCKS,
        10 => &ROOKERY,
        11 => &CITADEL,
        _ => unreachable!(),
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize) {
    match site {
        9 => floodgate(b),
        10 => rookery(b),
        11 => elephant_citadel(b),
        _ => unreachable!(),
    }
}

fn floodgate(b: &mut Builder<'_>) {
    let t = b.t;
    // Three broad impoundments feed a narrow tailrace under the keepers' walks.
    for (lo, hi, half, level) in [(-91, -38, 11, -2), (-37, 15, 19, 0), (16, 84, 27, 2)] {
        for y in lo..=hi {
            for x in -half..=half {
                water(b, x, y, level, 4, ROCK);
            }
            for x in [-half - 2, half + 1] {
                b.slab([x, y, level - 3], [x + 1, y, level + 2], t.wall);
            }
        }
    }
    for (y, half, level) in [(-37, 17, 1), (16, 23, 3)] {
        // Paired timber sluice gates with lifting racks and a covered operator's deck.
        for x in -half..=half {
            b.slab(
                [x, y, level - 3],
                [x, y + 1, level + 2],
                shade(TIMBER, (x % 3) as i16 * 5),
            );
        }
        for x in [-half, 0, half] {
            b.slab(
                [x - 1, y - 3, level - 3],
                [x + 1, y + 3, level + 13],
                t.wall,
            );
            b.slab(
                [x - 2, y - 4, level + 14],
                [x + 2, y + 4, level + 15],
                t.trim,
            );
        }
        b.beam([-half, y, level + 11], [half, y, level + 11], 1, TIMBER);
        for x in [-half / 2, half / 2] {
            b.beam([x, y, level + 2], [x, y, level + 11], 0, ROPE);
        }
    }
    for (i, &p) in LOCKS.iter().enumerate() {
        let [x, y, z] = p;
        b.slab([x - 14, y - 13, -1], [x + 14, y + 13, z], t.trim);
        if matches!(i, 2 | 5) {
            pavilion(b, p, 16, 15, THATCH, 12);
        }
    }
    run(b, [0, -105, 0], &LOCKS, 5, TIMBER, false);
}

fn rookery(b: &mut Builder<'_>) {
    for (i, &[x, y, z]) in ROOKERY.iter().enumerate() {
        // Stand the tree and bird shelters to one side of the combat landing.
        let side = if x < 0 { -1 } else { 1 };
        let trunk = x + 17 * side;
        broadleaf(b, trunk, y, z + 17, side);
        oval(b, [x, y, z], 20, 18, 2, TIMBER);
        for offset in [-11, 0, 11] {
            let bx = trunk + offset;
            b.beam([trunk, y, z - 7], [bx, y + 9, z + 3], 1, BARK);
            b.slab([bx - 2, y + 8, z + 3], [bx + 2, y + 11, z + 5], THATCH);
            b.put(bx, y + 9, z + 6, [225, 215, 185, 1]);
        }
        if matches!(i, 2 | 4) {
            pavilion(b, [x, y, z], 16, 15, THATCH, 11);
        }
        // Tall roost frames and transverse perches above the eaves.
        b.beam([x - 11, y + 15, z], [x - 11, y + 15, z + 18], 1, TIMBER);
        b.beam([x + 11, y + 15, z], [x + 11, y + 15, z + 18], 1, TIMBER);
        b.beam([x - 15, y + 15, z + 16], [x + 15, y + 15, z + 16], 0, ROPE);
    }
    run(b, [0, -105, 0], &ROOKERY, 4, TIMBER, false);
}

fn elephant(b: &mut Builder<'_>, x: i32, y: i32, base: i32, facing: i32) {
    let stone = [134, 139, 124, 1];
    let carved = [102, 111, 100, 1];
    let tusk = [221, 211, 171, 1];
    b.slab([x - 6, y - 9, base], [x + 6, y + 9, base + 2], b.t.wall);
    for dx in [-3, 3] {
        for dy in [-5, 5] {
            b.slab(
                [x + dx - 1, y + dy - 1, base + 3],
                [x + dx + 1, y + dy + 1, base + 8],
                carved,
            );
        }
    }
    b.slab([x - 4, y - 7, base + 8], [x + 4, y + 7, base + 14], stone);
    let head = y + 7 * facing;
    b.slab(
        [x - 3, head - 2, base + 9],
        [x + 3, head + 2, base + 15],
        stone,
    );
    for s in [-1, 1] {
        b.slab(
            [x + 4 * s - 1, head - 2, base + 10],
            [x + 4 * s + 1, head + 2, base + 14],
            carved,
        );
        b.beam(
            [x + 2 * s, head, base + 9],
            [x + 3 * s, head + 5 * facing, base + 11],
            0,
            tusk,
        );
    }
    b.beam(
        [x, head + facing, base + 10],
        [x, head + 4 * facing, base + 5],
        1,
        carved,
    );
    b.beam(
        [x, head + 4 * facing, base + 5],
        [x, head + 6 * facing, base + 6],
        1,
        carved,
    );
}

fn elephant_citadel(b: &mut Builder<'_>) {
    let t = b.t;
    for &p in &CITADEL {
        let [x, y, z] = p;
        b.slab([x - 19, y - 17, -1], [x + 19, y + 17, z - 1], t.wall);
        b.slab([x - 20, y - 18, z], [x + 20, y + 18, z], t.trim);
    }
    for (x, y, z, facing) in [
        (-22, -78, 1, -1),
        (24, -82, 1, -1),
        (28, 14, 6, -1),
        (73, 22, 7, 1),
        (-15, 68, 12, 1),
        (-73, 29, 14, -1),
    ] {
        elephant(b, x, y, z, facing);
    }
    // The gate lintel, side bastions and keep silhouette remain above the roofless courts.
    for x in [-31, 31] {
        b.slab([x - 7, -98, 0], [x + 7, -85, 24], t.wall);
        for rise in 0..5 {
            b.slab(
                [x - 8 + rise, -99 + rise, 25 + 2 * rise],
                [x + 8 - rise, -84 - rise, 26 + 2 * rise],
                t.trim,
            );
        }
    }
    b.slab([-31, -94, 20], [31, -89, 24], t.wall);
    b.slab([-33, -95, 25], [33, -88, 26], t.trim);
    let [x, y, z] = CITADEL[11];
    for tier in 0..5 {
        let r = 28 - 4 * tier;
        let bottom = z + 4 * tier;
        b.slab(
            [x - r, y - r, bottom],
            [x + r, y + r, bottom + 3],
            shade(t.wall, 4 * tier as i16),
        );
    }
    pavilion(b, [x, y, z + 20], 13, 12, t.trim, 12);
    run(b, [0, -118, 0], &CITADEL, 5, t.trim, true);
}
