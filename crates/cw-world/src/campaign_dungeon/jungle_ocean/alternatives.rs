//! Each regional variant has its own course and landmark composition.
use super::*;

const LOG_CAMP: [Point; 8] = [
    [0, -72, 0],
    [46, -66, 1],
    [61, -31, 2],
    [52, 12, 1],
    [14, 33, 5],
    [-35, 45, 6],
    [-63, 6, 5],
    [-40, -31, 11],
];
const CENOTE: [Point; 7] = [
    [0, -67, 0],
    [44, -35, 0],
    [59, 3, -7],
    [38, 42, -14],
    [-4, 47, -19],
    [-41, 17, -24],
    [-16, -19, -27],
];
const SACBE: [Point; 7] = [
    [0, -65, 1],
    [0, -29, 5],
    [-47, -14, 8],
    [-52, 29, 7],
    [1, 32, 13],
    [47, 28, 16],
    [48, -20, 20],
];
const SKY_STAIR: [Point; 12] = [
    [0, -76, 0],
    [-39, -65, 3],
    [-69, -40, 9],
    [-34, -12, 14],
    [10, -34, 17],
    [51, -50, 21],
    [72, -10, 24],
    [34, 14, 27],
    [-9, 8, 29],
    [-48, 28, 32],
    [-19, 58, 36],
    [29, 60, 40],
];
const PIER: [Point; 6] = [
    [0, -64, 0],
    [-39, -49, 1],
    [-49, -5, 2],
    [-4, -6, 6],
    [38, 2, 5],
    [37, 42, 14],
];
const WRECK: [Point; 9] = [
    [0, -78, 0],
    [23, -34, 0],
    [-19, -45, -9],
    [-23, 0, -9],
    [22, 12, -9],
    [-14, 52, -9],
    [15, 72, 1],
    [22, 13, 2],
    [0, -61, 12],
];
const FLOTILLA: [Point; 9] = [
    [0, -84, 0],
    [-32, -41, 2],
    [-32, 4, 2],
    [-32, 48, 2],
    [-32, 89, 5],
    [32, 56, 7],
    [32, 10, 7],
    [32, -34, 7],
    [32, -77, 11],
];
const COLOSSEUM: [Point; 11] = [
    [0, -75, 1],
    [-42, -59, 6],
    [-73, -31, 11],
    [-80, 11, 16],
    [-44, 43, 20],
    [-2, 58, 24],
    [43, 46, 20],
    [69, 11, 15],
    [43, -19, 11],
    [7, -25, 6],
    [-14, 9, 2],
];
const AQUEDUCT: [Point; 11] = [
    [0, -73, 0],
    [56, -60, 4],
    [71, -18, 10],
    [15, -20, 12],
    [-37, -31, 16],
    [-71, -3, 21],
    [-44, 31, 24],
    [1, 22, 27],
    [47, 26, 25],
    [62, 62, 24],
    [7, 65, 28],
];
pub(super) fn rooms(site: usize, variant: usize) -> &'static [Point] {
    match (site, variant) {
        (9, 1) => &LOG_CAMP,
        (9, 2) => &villages::RIVER_LANDINGS,
        (10, 1) => &CENOTE,
        (10, 2) => &SACBE,
        (11, 1) => &market_city::DISTRICTS,
        (11, 2) => &SKY_STAIR,
        (12, 1) => &PIER,
        (12, 2) => &villages::FISHING_WARDS,
        (13, 1) => &WRECK,
        (13, 2) => &FLOTILLA,
        (14, 1) => &COLOSSEUM,
        (14, 2) => &AQUEDUCT,
        _ => unreachable!(),
    }
}

fn struts(b: &mut Builder<'_>, [x, y, z]: Point, rx: i32, ry: i32) {
    for sx in [-1, 1] {
        for sy in [-1, 1] {
            b.slab(
                [x + sx * rx - 1, y + sy * ry - 1, -1],
                [x + sx * rx + 1, y + sy * ry + 1, z - 1],
                TIMBER,
            );
        }
    }
}

fn log_camp(b: &mut Builder<'_>) {
    let t = b.t;
    for x in -78i32..78 {
        let y = ((x as f32 * 0.04).sin() * 10.0) as i32 + 14;
        for d in -11..=11 {
            water(b, x, y + d, -1, 4, ROCK);
        }
    }
    for (i, &[x, y, z]) in LOG_CAMP.iter().enumerate() {
        b.slab([x - 14, y - 11, -1], [x + 14, y + 11, z], t.trim);
        if matches!(i, 0 | 3 | 5 | 7) {
            pavilion(b, [x, y, z], 14, 12, THATCH, 10);
        }
        for j in 0..=3 {
            b.beam(
                [x + 11 + j, y - 7, z + 1],
                [x + 11 + j, y + 7, z + 1],
                1,
                BARK,
            );
        }
        lantern(b, x - 11, y + 5, z);
    }
    run(b, [0, -93, 0], &LOG_CAMP, 5, t.trim, false);
    // Leaning log boom linking the north-bank raft yard to its log skids.
    bridge(b, LOG_CAMP[2], LOG_CAMP[4], 3, TIMBER, false);
    for (x, y, turn) in [(-60, -55, 1), (66, 38, -1), (-9, 55, 1)] {
        broadleaf(b, x, y, 23, turn);
        b.beam([x - 9, y - 6, 1], [x + 8, y - 1, 2], 2, BARK);
    }
}

fn cenote(b: &mut Builder<'_>) {
    let t = b.t;
    // A breached terrace sinks into a blue cenote. Successive burial chambers
    // descend its limestone rim beneath overhangs with stalactites and torch niches.
    for x in -70..70 {
        for y in -56..65 {
            if ellipse(x, y, 65, 56) {
                let z = -29;
                b.grade(x, y, b.floor + z, t.wall);
                if ellipse(x - 1, y, 31, 29) {
                    water(b, x, y, z + 1, 4, t.wall);
                }
            }
        }
    }
    for (i, &p) in CENOTE.iter().enumerate() {
        let [x, y, z] = p;
        for dx in -16..=16 {
            for dy in -13..=13 {
                if ellipse(dx, dy, 16, 13) {
                    b.grade(x + dx, y + dy, b.floor + z, t.trim);
                }
            }
        }
        if i >= 2 {
            oval(b, [x, y, z + 13], 18, 14, 4, t.wall);
            for side in [-1, 1] {
                b.slab(
                    [x + side * 12 - 1, y + 6, z + 1],
                    [x + side * 12 + 1, y + 8, z + 12],
                    t.wall,
                );
                b.beam(
                    [x + side * 9, y - 3, z + 12],
                    [x + side * 9, y - 3, z + 7],
                    1,
                    t.trim,
                );
                b.put(x + side * 11, y + 6, z + 5, t.light);
            }
        }
    }
    run(b, [0, -89, 0], &CENOTE, 5, t.trim, true);
    // Above the opening, a ruined gateway is visible from the far ridge.
    for x in [-14, 14] {
        b.slab([x - 2, -73, 1], [x + 2, -69, 15], t.wall);
    }
    b.slab([-17, -73, 15], [17, -69, 18], t.trim);
}

fn sacbe(b: &mut Builder<'_>) {
    let t = b.t;
    for (i, &p) in SACBE.iter().enumerate() {
        stepped_court(b, p, 16, 13);
        if matches!(i, 2 | 3 | 5 | 6) {
            pavilion(b, p, 14, 11, t.trim, 11);
            for (j, s) in [-1, 1].into_iter().enumerate() {
                b.slab(
                    [p[0] + s * 11 - 2, p[1] + 8, p[2] + 1],
                    [p[0] + s * 11 + 2, p[1] + 11, p[2] + 12 + j as i32],
                    t.wall,
                );
            }
        }
    }
    run(b, [0, -89, 0], &SACBE, 6, t.trim, true);
    bridge(b, SACBE[1], SACBE[4], 4, t.trim, true);
    // A ball court between the twin shrine staircases; raised banks bound both sides.
    for x in [-20, 20] {
        b.slab([x - 2, -1, 0], [x + 2, 28, 7], t.wall);
        b.beam([x, 0, 8], [x, 27, 8], 1, t.trim);
    }
    for x in [-65, 28] {
        broadleaf(b, x, 61, 19, 1);
    }
}

fn sky_stair(b: &mut Builder<'_>) {
    let t = b.t;
    for (i, &p) in SKY_STAIR.iter().enumerate() {
        let [x, y, z] = p;
        stepped_court(b, p, 15, 13);
        if i % 3 == 2 {
            pavilion(b, p, 14, 12, t.accent, 12);
            b.flag(x + 12, y + 8, z + 10, 9);
        }
    }
    run(b, [0, -98, 0], &SKY_STAIR, 6, t.trim, true);
    // Aquaduct arches and a long empty throne gallery emphasize the height of
    // the last three terraces, unlike the low bazaar elsewhere in the palace.
    for (x, y) in [(-68, -1), (10, 42), (69, -37)] {
        for s in [-1, 1] {
            b.slab(
                [x + s * 8 - 1, y - 1, 0],
                [x + s * 8 + 1, y + 1, 18],
                t.wall,
            );
            b.beam([x + s * 8, y, 18], [x, y, 25], 1, t.trim);
        }
    }
    for x in [-88, 76] {
        b.palm(x, 61);
    }
}

fn pier(b: &mut Builder<'_>) {
    let t = b.t;
    for x in -70..=69 {
        for y in -66..=68 {
            if ellipse(x + 4, y + 1, 63, 61) {
                water(b, x, y, 0, 5, ROCK);
            }
        }
    }
    for (i, &p) in PIER.iter().enumerate() {
        oval(b, p, 15, 13, 2, t.trim);
        struts(b, p, 10, 8);
        if i < 5 {
            pavilion(b, p, 13, 11, if i % 2 == 1 { t.accent } else { TIMBER }, 10);
        }
        for side in [-1, 1] {
            b.slab(
                [p[0] + side * 12, p[1] + 7, p[2]],
                [p[0] + side * 12, p[1] + 7, p[2] + 9],
                TIMBER,
            );
        }
    }
    run(b, [0, -85, 0], &PIER, 5, t.trim, false);
    let [x, y, z] = PIER[5];
    // Squat square harbour light over the keeper's warehouse.
    for s in [-1, 1] {
        b.slab(
            [x + s * 13 - 1, y - 10, z + 1],
            [x + s * 13 + 1, y + 11, z + 22],
            t.wall,
        );
    }
    b.slab([x - 15, y - 13, z + 22], [x + 15, y + 13, z + 24], t.trim);
    oval(b, [x, y, z + 29], 7, 7, 4, t.light);
    for j in 0..7 {
        oval(b, [x, y, z + 31 + j], 10 - j, 10 - j, 1, t.accent);
    }
    bridge(b, PIER[2], PIER[5], 3, TIMBER, false);
}

fn mast(b: &mut Builder<'_>, x: i32, y: i32, deck: i32, height: i32, width: i32, ragged: bool) {
    let t = b.t;
    b.slab([x - 1, y - 1, deck], [x + 1, y + 1, deck + height], TIMBER);
    for (top, w) in [(height - 8, width), (height - 20, width + 2)] {
        b.beam([x - w, y, deck + top], [x + w, y, deck + top], 1, t.trim);
        for dx in -w..=w {
            let lower = if ragged {
                (dx * dx + 3 * dx + 7).rem_euclid(6)
            } else {
                0
            };
            for dz in 1..=(10 - lower) {
                b.put(
                    x + dx,
                    y - 1 - (dz % 8) / 3,
                    deck + top - dz,
                    if dx % 9 == 0 { t.trim } else { t.accent },
                );
            }
        }
    }
    b.flag(x, y, deck + height, 6);
}

fn wreck(b: &mut Builder<'_>) {
    let t = b.t;
    // The bow survived on a reef. Midships a broad section is torn away down to
    // the keel; exposed ribs and hanging rigging frame the fighting route below.
    for y in -105..=104 {
        let w = hull_width(y);
        for x in -w..=w {
            let low = (-66..=88).contains(&y) && x.abs() < w - 5;
            let z = if low { -9 } else { 0 };
            b.put(x, y, z, shade(t.trim, if x % 4 == 0 { -12 } else { 0 }));
            if x.abs() >= w - 3 {
                b.slab(
                    [x, y, -8],
                    [x, y, if y % 13 < 7 { 4 } else { 2 }],
                    shade(TIMBER, -8),
                );
            }
        }
        if y.rem_euclid(13) == 0 && (-64..=80).contains(&y) {
            for side in [-1, 1] {
                b.beam([side * (w - 13), y, -7], [side * (w - 2), y, 6], 1, TIMBER);
            }
        }
    }
    for (i, &p) in WRECK.iter().enumerate() {
        b.slab(
            [p[0] - 11, p[1] - 10, p[2] - 1],
            [p[0] + 11, p[1] + 10, p[2]],
            t.trim,
        );
        if matches!(i, 1 | 4 | 6) {
            b.slab(
                [p[0] - 11, p[1] + 6, p[2] + 1],
                [p[0] - 9, p[1] + 9, p[2] + 4],
                TIMBER,
            );
        }
    }
    mast(b, 0, 3, -7, 46, 12, true);
    // Broken mizzen leaned over the surviving rail, well above the mob decks.
    b.beam([-30, 24, -4], [-22, 63, 23], 2, TIMBER);
    for x in [-11, 11] {
        b.slab([x - 1, -39, -7], [x + 1, -25, 11], TIMBER);
    }
    run(b, [0, -91, 0], &WRECK[..6], 4, t.trim, false);
    // A companionway turns around the aft powder hold. The level landing at
    // its head clears the broad muster area on the surviving starboard walk.
    let aft_stairs = [
        [-15, 85, -9],
        [-8, 91, -9],
        [19, 91, 1],
        [19, 79, 1],
        WRECK[6],
    ];
    run(b, WRECK[5], &aft_stairs, 4, t.trim, false);
    run(b, WRECK[6], &WRECK[7..], 4, t.trim, false);
    // Board the forecastle from the raised starboard walk.
    for s in [-1, 1] {
        b.slab([s * 13, -42, 13], [s * 13, -29, 17], t.wall);
    }
    lantern(b, -10, -68, 0);
}

fn flotilla(b: &mut Builder<'_>) {
    let t = b.t;
    // Two raiders are lashed side by side. The lower, longer cutter lies port,
    // opposite the deeper brig. They share a gangway but have separate keels.
    for (side, deck, bow, stern) in [(-1, 2, -96, 110), (1, 7, -104, 92)] {
        for y in bow..=stern {
            let w = 27i32.min(4 + y - bow).min(7 + stern - y);
            let cx = side * 32;
            for dx in -w..=w {
                b.put(
                    cx + dx,
                    y,
                    deck,
                    shade(t.trim, if dx % 3 == 0 { -12 } else { 2 }),
                );
                if dx.abs() == w {
                    b.slab([cx + dx, y, -5], [cx + dx, y, deck + 2], t.wall);
                }
            }
        }
    }
    for (x, y, z, h, w) in [
        (-32, -18, 2, 45, 19),
        (-32, 67, 2, 38, 17),
        (32, -12, 7, 55, 21),
        (32, 34, 7, 43, 18),
    ] {
        mast(b, x, y, z, h, w, false);
    }
    for y in [-29, 0, 30] {
        b.beam([-12, y, 3], [12, y + 3, 8], 0, ROPE);
    }
    for &p in &FLOTILLA {
        b.slab(
            [p[0] - 10, p[1] - 9, p[2] - 1],
            [p[0] + 10, p[1] + 9, p[2]],
            t.trim,
        );
    }
    run(b, [0, -91, 0], &FLOTILLA, 4, t.trim, false);
    bridge(b, FLOTILLA[2], FLOTILLA[7], 3, t.trim, false);
    let [x, y, z] = FLOTILLA[8];
    pavilion(b, [x, y, z], 12, 11, t.wall, 12);
}

fn colosseum(b: &mut Builder<'_>) {
    let t = b.t;
    // A shallow arena ring and its disused flooded pits. Concentric tiers are
    // visible from the entrance. Three stair landings cut gaps in the flank.
    for x in -88..=89 {
        for y in -74..=81 {
            let d = (x as f64 / 83.).hypot((y - 4) as f64 / 70.);
            if d < 0.60 {
                water(b, x, y, -1, 4, t.wall);
            } else if d < 1.09 {
                let z = ((d - 0.60) * 54.0) as i32 / 3 * 3;
                b.grade(x, y, b.floor + z, if z % 6 == 0 { t.trim } else { t.wall });
            }
        }
    }
    for (i, &p) in COLOSSEUM.iter().enumerate() {
        let [x, y, z] = p;
        for dx in -15..=15 {
            for dy in -12..=12 {
                if ellipse(dx, dy, 15, 12) {
                    b.grade(x + dx, y + dy, b.floor + z, t.trim);
                }
            }
        }
        if matches!(i, 2 | 4 | 6) {
            shell(b, p, 15, 12, 10);
        }
        if i == 10 {
            pavilion(b, p, 17, 13, t.wall, 14);
        }
    }
    run(b, [0, -101, 0], &COLOSSEUM, 6, t.trim, true);
    for (x, y) in [(-33, 79), (28, 79), (80, 42)] {
        for s in [-1, 1] {
            b.slab([x + s * 5 - 1, y, 1], [x + s * 5 + 1, y + 2, 25], t.wall);
            b.beam([x + s * 5, y + 1, 25], [x, y + 1, 32], 1, t.trim);
        }
    }
}

fn aqueduct(b: &mut Builder<'_>) {
    let t = b.t;
    for x in -90..=94 {
        let cy = (x as f32 * 0.23).round() as i32 + 8;
        for dy in -14..=14 {
            water(b, x, cy + dy, 0, 5, t.wall);
        }
    }
    for (i, &p) in AQUEDUCT.iter().enumerate() {
        let [x, y, z] = p;
        b.slab([x - 15, y - 11, z - 2], [x + 15, y + 11, z], t.trim);
        for dx in [-12, 12] {
            for dy in [-8, 8] {
                b.slab(
                    [x + dx - 2, y + dy - 1, -3],
                    [x + dx + 2, y + dy + 1, z - 1],
                    t.wall,
                );
            }
        }
        if matches!(i, 0 | 5 | 8 | 10) {
            shell(b, p, 15, 13, 15);
        } else {
            lantern(b, x - 11, y + 6, z);
        }
    }
    // Arched piers carry each span above the floodplain; the lower towpath
    // crosses them along the river. Show small spillways under the gate towers.
    for span in AQUEDUCT.windows(2) {
        let (a, e) = (span[0], span[1]);
        let midpoint = std::array::from_fn::<_, 3, _>(|k| (a[k] + e[k]) / 2);
        let [x, y, z] = midpoint;
        b.slab([x - 2, y - 2, -3], [x + 2, y + 2, z - 5], t.wall);
        for s in [-1, 1] {
            let xoff = s * (a[0] - e[0]) / 5;
            let yoff = s * (a[1] - e[1]) / 5;
            b.beam([x, y, z - 6], [x + xoff, y + yoff, z - 2], 2, t.wall);
        }
    }
    run(b, [0, -101, 0], &AQUEDUCT, 6, t.trim, false);
    run(
        b,
        AQUEDUCT[1],
        &[[22, -43, 7], AQUEDUCT[3]],
        3,
        t.trim,
        false,
    );
    for (x, y, h) in [(-52, -53, 13), (26, 56, 18), (85, 24, 23)] {
        for s in [-1, 1] {
            b.slab([x + s * 7 - 1, y - 1, 0], [x + s * 7 + 1, y + 1, h], t.wall);
        }
        b.beam([x - 8, y, h], [x + 8, y, h], 1, t.trim);
        b.slab(
            [x - 1, y, h - 9],
            [x + 1, y + 1, h - 1],
            crate::zone::WATER_BLOCK,
        );
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize, variant: usize) {
    match (site, variant) {
        (9, 1) => log_camp(b),
        (9, 2) => villages::river_village(b),
        (10, 1) => cenote(b),
        (10, 2) => sacbe(b),
        (11, 1) => market_city::build(b),
        (11, 2) => sky_stair(b),
        (12, 1) => pier(b),
        (12, 2) => villages::fishing_village(b),
        (13, 1) => wreck(b),
        (13, 2) => flotilla(b),
        (14, 1) => colosseum(b),
        (14, 2) => aqueduct(b),
        _ => unreachable!(),
    }
}
