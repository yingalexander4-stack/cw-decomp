//! The fishery slopes around oyster beds, the anchorage climbs a fortified
//! offshore platform, and the temple descends from its tidal causeway.
use super::*;

const FISHERY: [Point; 6] = [
    [0, -67, 1],
    [-42, -40, 1],
    [-55, 17, 2],
    [-17, 52, 4],
    [34, 38, 7],
    [50, -12, 9],
];
const ANCHORAGE: [Point; 9] = [
    [0, -83, 1],
    [-36, -53, 2],
    [28, -44, 5],
    [35, 5, 5],
    [-30, 4, 8],
    [-34, 56, 3],
    [22, 64, 5],
    [-3, 93, 12],
    [0, 24, 24],
];
const SANCTUARY: [Point; 11] = [
    [0, -78, 3],
    [-44, -64, 6],
    [-64, -23, 1],
    [-65, 28, -5],
    [-35, 58, -8],
    [17, 64, -13],
    [55, 31, -14],
    [59, -19, -10],
    [36, -49, -7],
    [-4, -31, -16],
    [-6, 11, -20],
];

pub(super) fn rooms(site: usize) -> &'static [Point] {
    match site {
        12 => &FISHERY,
        13 => &ANCHORAGE,
        14 => &SANCTUARY,
        _ => unreachable!(),
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize) {
    match site {
        12 => pearl_fishery(b),
        13 => corsair_anchorage(b),
        14 => drowned_temple(b),
        _ => unreachable!(),
    }
}

const PLANK: Block = [147, 107, 71, 1];
const IRON: Block = [87, 93, 93, 1];
const COPPER: Block = [169, 119, 70, 1];
const MOTHER_OF_PEARL: Block = [204, 202, 182, 1];

fn pearl_fishery(b: &mut Builder<'_>) {
    let t = b.t;
    // Low stone divisions separate four submerged oyster beds. A gallery of
    // work platforms follows the west bank, while the counting house rises on land.
    for y in -61i32..=43 {
        for x in -37i32..=31 {
            if ellipse(x + 4, y + 9, 34, 49) {
                water(b, x, y, 0, 4, ROCK);
                if (y + 15).rem_euclid(21) == 0 || x == -3 {
                    b.slab([x, y, -3], [x, y, 0], shade(ROCK, 13));
                } else if (x + 1).rem_euclid(7) <= 2 && (y + 8).rem_euclid(9) <= 2 {
                    b.put(
                        x,
                        y,
                        -3,
                        shade(MOTHER_OF_PEARL, if x % 2 == 0 { 0 } else { -29 }),
                    );
                }
            }
        }
    }
    for (i, &[x, y, z]) in FISHERY.iter().enumerate() {
        if i < 3 {
            b.slab([x - 17, y - 12, z - 1], [x + 17, y + 12, z], PLANK);
            for dx in [-14, 14] {
                for dy in [-10, 10] {
                    b.slab([x + dx, y + dy, -6], [x + dx, y + dy, z - 1], TIMBER);
                }
            }
        } else {
            stepped_court(b, [x, y, z], 17, 13);
            if i != 5 {
                pavilion(
                    b,
                    [x, y, z],
                    14,
                    11,
                    if i == 3 { PLANK } else { t.accent },
                    9,
                );
            }
        }
    }
    run(b, [0, -92, 0], &FISHERY, 5, PLANK, false);
    // A hanging copper diving bell and counterweight above the rope basin.
    for x in [-41, -36] {
        b.slab([x, -11, 0], [x + 1, -10, 25], TIMBER);
        b.beam([x, -11, 17], [x + 9, -11, 23], 0, IRON);
    }
    b.slab([-42, -12, 24], [-15, -10, 25], TIMBER);
    b.beam([-17, -11, 23], [-17, -11, 11], 0, ROPE);
    for h in 0..6 {
        let r = if h < 3 { 5 } else { 7 - h };
        oval(
            b,
            [-17, -11, 5 + h],
            r,
            r,
            1,
            if h == 0 || h == 3 { IRON } else { COPPER },
        );
    }
    for (x, y) in [(-46, -10), (-35, 19), (-26, 39)] {
        b.slab([x, y, 1], [x + 2, y + 1, 3], TIMBER);
        b.slab([x - 1, y - 1, 4], [x + 3, y + 2, 4], IRON);
        b.beam([x - 6, y, 5], [x + 8, y, 5], 0, ROPE);
    }
    // Crossed oars above the counting-house gable.
    let [x, y, z] = FISHERY[5];
    b.beam([x - 10, y + 13, z + 15], [x + 7, y + 13, z + 33], 1, PLANK);
    b.beam([x + 10, y + 13, z + 15], [x - 7, y + 13, z + 33], 1, PLANK);
    for dx in [-7, 7] {
        b.slab(
            [x + dx - 2, y + 13, z + 30],
            [x + dx + 2, y + 14, z + 34],
            MOTHER_OF_PEARL,
        );
    }
}

fn pontoon(b: &mut Builder<'_>, [x, y, z]: Point, rx: i32, ry: i32) {
    // Wide flat barges have raked noses and square sterns. Long black seams
    // on their decks run perpendicular to the protective rubbing strakes.
    for dy in -ry..=ry {
        let w = rx - (5 - (dy + ry)).max(0);
        for dx in -w..=w {
            b.put(
                x + dx,
                y + dy,
                z,
                shade(PLANK, if dx.rem_euclid(4) == 0 { -13 } else { 1 }),
            );
            if dx.abs() == w || dy.abs() == ry {
                b.slab(
                    [x + dx, y + dy, z - 6],
                    [x + dx, y + dy, z - 1],
                    shade(TIMBER, -12),
                );
                b.put(x + dx, y + dy, z - 2, IRON);
            }
        }
    }
}

fn corsair_anchorage(b: &mut Builder<'_>) {
    let t = b.t;
    // Three mud-scows and an old powder lighter form a floating breakwater.
    // The defended hub is a tall timber platform on piles rather than a ship.
    for (i, &p) in ANCHORAGE.iter().enumerate() {
        let [x, y, z] = p;
        if i == 8 {
            for dx in [-16, -10, 10, 16] {
                for dy in [-14, 14] {
                    b.slab(
                        [x + dx - 1, y + dy - 1, -12],
                        [x + dx + 1, y + dy + 1, z],
                        TIMBER,
                    );
                    b.beam([x + dx, y + dy, 3], [x - dx / 2, y + dy, z - 2], 1, PLANK);
                }
            }
            b.slab([x - 20, y - 19, z - 2], [x + 20, y + 19, z], PLANK);
            b.slab([x - 22, y - 2, z + 13], [x + 22, y + 2, z + 14], t.accent);
            for dx in [-19, 19] {
                b.slab([x + dx, y - 1, z + 1], [x + dx + 1, y + 1, z + 23], TIMBER);
                b.flag(x + dx, y, z + 22, 9);
            }
        } else {
            pontoon(
                b,
                p,
                if i % 2 == 0 { 17 } else { 20 },
                if i == 7 { 15 } else { 20 },
            );
            if matches!(i, 1 | 4 | 6) {
                pavilion(b, p, 15, 12, shade(PLANK, -25), 8);
            }
        }
    }
    // Tall capstans and the chain boom keep the entrance navigable to small craft.
    for x in [-41, 41] {
        let y = -83;
        pontoon(b, [x, y, 1], 11, 9);
        for h in 0..=12 {
            let r = if h == 3 || h == 9 { 5 } else { 3 };
            oval(
                b,
                [x, y, 2 + h],
                r,
                r,
                1,
                if h % 3 == 0 { IRON } else { TIMBER },
            );
        }
        b.beam([x - 9, y, 14], [x + 9, y, 14], 1, PLANK);
        b.beam([x, y - 8, 14], [x, y + 8, 14], 1, PLANK);
    }
    for x in -40i32..=40 {
        b.put(x, -83, 8 + x.abs() / 9, IRON);
    }
    run(b, [0, -96, 0], &ANCHORAGE, 4, PLANK, false);
    // The captain's platform has separate timber flights around its eastern face.
    let [x, y, z] = ANCHORAGE[8];
    run(
        b,
        ANCHORAGE[3],
        &[
            [43, y + 13, 7],
            [43, y + 46, 17],
            [x + 6, y + 46, z],
            ANCHORAGE[8],
        ],
        3,
        PLANK,
        false,
    );
}

fn drowned_temple(b: &mut Builder<'_>) {
    let t = b.t;
    // Below the causeway, a sunken tidal precinct is cut into the island. Its
    // exposed sea-green masonry steps downward to the original sanctuary.
    for y in -89i32..=83 {
        for x in -89i32..=85 {
            if ellipse(x + 3, y + 1, 83, 75) {
                let radius = ((x as f32 / 82.).powi(2) + (y as f32 / 74.).powi(2)).sqrt();
                let rim = (radius * 8.).floor() as i32;
                let z = -24 + rim * 3;
                b.grade(
                    x,
                    y,
                    b.floor + z,
                    shade(t.wall, if rim % 2 == 0 { -6 } else { 7 }),
                );
                if radius < 0.49 || x > -68 && x < -51 && (-49..23).contains(&y) {
                    b.slab([x, y, z + 1], [x, y, -11], crate::zone::WATER_BLOCK);
                }
            }
        }
    }
    // A ring of carved arches once carried the walkway above the water;
    // a few lintels are missing, showing the room courtyards between them.
    for (x, y) in [
        (-56, -54),
        (-81, -5),
        (-52, 50),
        (3, 75),
        (69, 42),
        (76, -24),
        (26, -66),
    ] {
        for dx in [-7, 7] {
            b.slab([x + dx - 2, y - 2, -11], [x + dx + 2, y + 2, 12], t.wall);
            b.slab(
                [x + dx - 3, y - 3, 10],
                [x + dx + 3, y + 3, 13],
                shade(t.trim, -5),
            );
        }
        if x % 2 != 0 || y < 0 {
            b.slab([x - 10, y - 2, 14], [x + 10, y + 2, 17], t.trim);
            b.put(x, y - 3, 15, MOTHER_OF_PEARL);
        }
    }
    for (i, &p) in SANCTUARY.iter().enumerate() {
        let [x, y, z] = p;
        for dx in -18i32..=18 {
            for dy in -15i32..=15 {
                if dx.abs() + dy.abs() < 30 {
                    b.grade(
                        x + dx,
                        y + dy,
                        b.floor + z,
                        shade(t.trim, (dy.div_euclid(3) % 3) as i16),
                    );
                }
            }
        }
        if matches!(i, 2 | 3 | 5 | 7 | 8 | 9) {
            for side in [-1, 1] {
                b.slab(
                    [x + side * 14 - 1, y - 8, z + 1],
                    [x + side * 14 + 1, y + 8, z + 12],
                    t.wall,
                );
            }
            b.slab(
                [x - 16, y + 9, z + 12],
                [x + 16, y + 12, z + 14],
                MOTHER_OF_PEARL,
            );
        }
    }
    run(b, [0, -100, 0], &SANCTUARY, 5, t.trim, true);
    // Finials rise above the final sanctuary. A shell and pearl on its pediment
    // mark the bottom of the processional stair, visible from the causeway.
    let [x, y, z] = SANCTUARY[10];
    for side in [-1, 1] {
        b.slab(
            [x + side * 19 - 2, y + 13, z],
            [x + side * 19 + 2, y + 16, z + 33],
            t.wall,
        );
        for k in 0..4 {
            let r = 4 - k;
            oval(
                b,
                [x + side * 19, y + 14, z + 33 + k],
                r.max(1),
                r.max(1),
                1,
                t.trim,
            );
        }
    }
    b.beam([x - 14, y + 14, z + 14], [x, y + 14, z + 24], 1, t.trim);
    b.beam([x + 14, y + 14, z + 14], [x, y + 14, z + 24], 1, t.trim);
    oval(b, [x, y + 14, z + 20], 3, 2, 3, MOTHER_OF_PEARL);
}
