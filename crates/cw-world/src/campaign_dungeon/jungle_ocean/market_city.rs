//! An inhabited trading city. The dyers, market guilds, residential lanes and
//! temple school share an open civic square. All four city roads lead to it.
use super::*;

const PAVING: Block = [164, 149, 117, 1];
const EARTH: Block = [150, 120, 85, 1];
const STUCCO: Block = [201, 186, 138, 1];
const TEAL: Block = [68, 119, 108, 1];
const OCHRE: Block = [188, 137, 67, 1];
const RED: Block = [158, 84, 72, 1];
const BLUE: Block = [77, 112, 146, 1];
const INK: Block = [64, 72, 86, 1];
const GOLD: Block = [207, 166, 73, 1];

// Retain the old room indices for characters who have visited the previous
// bazaar. The retired stations mark businesses, rather than extra guard posts.
pub(super) const DISTRICTS: [Point; 12] = [
    [0, -88, 0],   // Southern caravan entry.
    [-70, -58, 0], // Dyers' yard.
    [-87, -84, 0], // Dye house.
    [62, -62, 0],  // Spice exchange.
    [-85, 0, 0],   // Western toll street.
    [-56, 33, 0],  // Townhouse.
    [84, 0, 0],    // Eastern trades.
    [-58, 62, 0],  // Craftsmen's court.
    [85, 95, 0],   // School.
    [48, 77, 0],   // Gardens.
    [-4, -12, 0],  // Ruler's escort.
    [0, 0, 0],     // Public audience.
];

fn lane(b: &mut Builder<'_>, line: &[[i32; 2]], width: i32, color: Block) {
    for pair in line.windows(2) {
        let [[ax, ay], [bx, by]] = [pair[0], pair[1]];
        let steps = (ax - bx).abs().max((ay - by).abs()).max(1);
        for i in 0..=steps {
            let (x, y) = (ax + (bx - ax) * i / steps, ay + (by - ay) * i / steps);
            for dx in -width..=width {
                for dy in -width..=width {
                    let (px, py) = (x + dx, y + dy);
                    let paver = (px.div_euclid(3) * 7 + py.div_euclid(4) * 3).rem_euclid(8);
                    b.put(px, py, 0, shade(color, (paver - 3) as i16));
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum District {
    Dye,
    Market,
    Homes,
    School,
}

/// An open door and furnished street-level interior in every house. Textile
/// workshops have open drying terraces; shops have cloth awnings over counters.
fn building(
    b: &mut Builder<'_>,
    [cx, cy]: [i32; 2],
    [rx, ry]: [i32; 2],
    facing: i32,
    district: District,
    index: usize,
) {
    let turn = |x: i32, y: i32| match facing {
        0 => [cx + x, cy + y],
        1 => [cx - y, cy + x],
        2 => [cx - x, cy - y],
        _ => [cx + y, cy - x],
    };
    let radius = if facing % 2 == 0 {
        [rx + 2, ry + 4]
    } else {
        [ry + 4, rx + 2]
    };
    b.level_lot([cx, cy], radius);
    let textile = [RED, BLUE, OCHRE, TEAL][index % 4];
    let (wall, roof, h) = match district {
        District::Dye => (shade(STUCCO, -13), textile, 9),
        District::Market => (shade(STUCCO, 5), RED, 11),
        District::Homes => (
            shade(STUCCO, -5),
            if index % 2 == 0 { THATCH } else { RED },
            8 + 2 * (index % 3) as i32,
        ),
        District::School => (shade(STUCCO, 8), TEAL, 11 + (index % 2) as i32 * 3),
    };
    let mut slab = |ax, ay, az, bx, by, bz, c| {
        let [x0, y0] = turn(ax, ay);
        let [x1, y1] = turn(bx, by);
        b.slab(
            [x0.min(x1), y0.min(y1), az],
            [x0.max(x1), y0.max(y1), bz],
            c,
        );
    };
    slab(-rx, -ry - 2, 0, rx, ry, 0, PAVING);
    for side in [-1, 1] {
        slab(-rx, side * ry, 1, rx, side * ry, h, wall);
        slab(side * rx, -ry, 1, side * rx, ry, h, wall);
        slab(side * rx, -2, 4, side * rx, 2, 7, crate::zone::AIR_BLOCK);
        slab(side * rx, -2, 3, side * rx, 2, 3, TIMBER);
        slab(side * rx, -ry, 1, side * rx, -ry, h + 1, TIMBER);
        slab(side * rx, ry, 1, side * rx, ry, h + 1, TIMBER);
    }
    slab(-2, -ry, 1, 2, -ry, 7, crate::zone::AIR_BLOCK);
    slab(-3, -ry, 8, 3, -ry, 8, TIMBER);
    if matches!(district, District::Dye) {
        // Walkable flat roof, low parapet, and cloth over the front half.
        slab(-rx - 1, -ry - 1, h, rx + 1, ry + 1, h, shade(PAVING, -12));
        slab(-rx, ry, h + 1, rx, ry, h + 2, wall);
        for u in [-rx + 1, rx - 1] {
            slab(u, -ry, h + 1, u, -ry, h + 5, TIMBER);
            slab(u, 0, h + 1, u, 0, h + 5, TIMBER);
        }
        slab(-rx, -ry - 1, h + 6, rx, 0, h + 6, roof);
    } else {
        let peak = if matches!(district, District::School) {
            3
        } else {
            2
        };
        for u in -rx - 1..=rx + 1 {
            let z = h + (rx + 1 - u.abs()) * peak / 4;
            slab(
                u,
                -ry - 1,
                z,
                u,
                ry + 1,
                z + 1,
                shade(roof, if u % 4 == 0 { -11 } else { 0 }),
            );
        }
    }
    if matches!(district, District::Market) {
        for u in -rx..=rx {
            slab(
                u,
                -ry - 4,
                7,
                u,
                -ry,
                7,
                if (u + rx) / 3 % 2 == 0 {
                    textile
                } else {
                    STUCCO
                },
            );
        }
        for u in [-rx + 1, rx - 1] {
            slab(u, -ry - 4, 1, u, -ry - 4, 6, TIMBER);
        }
        slab(3, -ry - 3, 1, rx, -ry - 2, 2, TIMBER);
    }
    if matches!(district, District::School) {
        for u in [-rx + 1, rx - 1] {
            slab(u, -ry - 2, 1, u, -ry - 2, h, shade(PAVING, 18));
        }
        slab(-rx, -ry - 2, h, rx, -ry - 2, h + 1, GOLD);
    }
    let [x, y] = turn(0, -ry - 2);
    b.put(x, y, 8, b.t.light);
    super::super::furnishings::furnish_home(
        b,
        [cx, cy, 0],
        facing,
        if matches!(district, District::Dye) {
            9
        } else {
            11
        },
        index,
    );
}

fn dye_yard(b: &mut Builder<'_>) {
    // Vats of pigment and three bolts on a drying line outside the workshops.
    for (x, y, c) in [(-88, -84, BLUE), (-78, -84, RED), (-90, -27, OCHRE)] {
        b.level_lot([x, y], [3, 3]);
        b.slab([x - 3, y - 3, 1], [x + 3, y + 3, 3], TIMBER);
        b.slab([x - 2, y - 2, 3], [x + 2, y + 2, 3], shade(c, -25));
    }
    b.level_lot([-51, -90], [8, 2]);
    for x in [-59, -43] {
        b.slab([x, -90, 1], [x, -90, 10], BARK);
    }
    b.slab([-59, -90, 10], [-43, -90, 10], ROPE);
    for (x, c) in [(-58, BLUE), (-53, RED), (-48, OCHRE)] {
        b.slab([x, -90, 5], [x + 3, -90, 9], c);
    }
}

fn temple_gate(b: &mut Builder<'_>) {
    // Twin high tile roofs crown the public arcade behind the ruler. Keep the
    // northern avenue open at ground level beneath its cloth and stone lintel.
    b.level_lot([0, 31], [29, 11]);
    for side in [-1, 1] {
        let x = side * 20;
        for tier in 0..3 {
            let r = 8 - tier;
            let z = 1 + tier * 6;
            b.slab(
                [x - r, 31 - r, z],
                [x + r, 31 + r, z + 5],
                shade(STUCCO, (tier * 4) as i16),
            );
            b.slab([x - r - 1, 30 - r, z + 5], [x + r + 1, 32 + r, z + 5], TEAL);
            if tier > 0 {
                b.slab([x - 2, 31 - r, z + 1], [x + 2, 31 - r, z + 4], INK);
            }
        }
        for r in (0..=8).rev() {
            let z = 19 + (8 - r) * 2;
            b.slab(
                [x - r, 31 - r, z],
                [x + r, 31 + r, z + 1],
                if r % 3 == 0 { GOLD } else { TEAL },
            );
        }
        b.slab([x, 31, 36], [x, 31, 39], GOLD);
        for dx in [-6, 6] {
            b.slab([x + dx, 20, 0], [x + dx, 22, 14], PAVING);
        }
    }
    b.slab([-20, 21, 14], [20, 23, 16], shade(PAVING, 14));
    b.slab([-20, 21, 17], [20, 23, 17], GOLD);
    for x in [-10, -5, 0, 5, 10] {
        b.slab(
            [x - 1, 21, 11],
            [x + 1, 21, 13],
            if x == 0 { GOLD } else { RED },
        );
    }
}

pub(super) fn build(b: &mut Builder<'_>) {
    // Formal approaches meet at the audience mosaic. The lanes in each quarter
    // take shorter paths between trades, with multiple exits to the avenues.
    for road in [&[[0, -120], [0, 120]][..], &[[-120, 0], [120, 0]]] {
        lane(b, road, 5, PAVING);
    }
    for street in [
        &[
            [-108, -99],
            [-105, -56],
            [-89, -57],
            [-70, -58],
            [-17, -59],
            [0, -59],
        ][..],
        &[[-108, -99], [-67, -98], [-67, -56], [-64, -20], [-70, 0]],
        &[[-105, -58], [-105, -20], [-66, -20], [-30, -24], [-25, 0]],
        &[[-32, -97], [-31, -57], [-30, -24]],
        &[
            [0, -86],
            [34, -86],
            [69, -86],
            [98, -76],
            [107, -72],
            [107, -17],
            [107, 0],
        ],
        &[[0, -58], [30, -58], [62, -62], [104, -58]],
        &[[0, -24], [33, -25], [69, -30], [107, -26]],
        &[[37, -86], [37, -26], [30, 0]],
        &[[69, -86], [71, -27], [71, 0]],
        &[
            [-100, 0],
            [-100, 35],
            [-99, 74],
            [-105, 100],
            [-61, 101],
            [-23, 87],
            [0, 87],
        ],
        &[[-99, 35], [-65, 37], [-31, 33], [0, 35]],
        &[[-99, 72], [-58, 62], [-29, 67], [0, 64]],
        &[[-63, 0], [-65, 37], [-58, 62], [-61, 101]],
        &[[-31, 33], [-29, 67], [-24, 87]],
        &[
            [0, 55],
            [48, 55],
            [90, 49],
            [107, 48],
            [107, 91],
            [100, 106],
        ],
        &[[0, 78], [48, 77], [78, 76], [107, 84]],
        &[[50, 0], [48, 55], [48, 77], [52, 108]],
        &[[78, 0], [81, 30], [79, 52], [78, 76], [80, 109]],
        &[[0, 100], [50, 98], [80, 107], [100, 106]],
    ] {
        lane(b, street, 3, EARTH);
    }
    for &[x, y, _] in &DISTRICTS {
        for dx in -15i32..=15 {
            for dy in -13i32..=13 {
                if dx.abs() + dy.abs() <= 24 {
                    let color = if dx.abs() == 14 || dy.abs() == 12 {
                        shade(PAVING, -13)
                    } else {
                        PAVING
                    };
                    b.put(x + dx, y + dy, 0, color);
                }
            }
        }
    }
    // Shopfronts close in on the alleys, while each defended square keeps its
    // sight lines. Side streets give each quarter an exit behind the patrols.
    for (district, plots) in [
        (
            District::Dye,
            &[
                (-91, -101, 8, 8, 2),
                (-50, -107, 8, 6, 2),
                (-22, -86, 7, 9, 1),
                (-88, -40, 7, 7, 2),
                (-50, -36, 8, 8, 2),
                (-44, -11, 7, 6, 2),
                (-76, -39, 5, 6, 1),
                (-17, -43, 7, 8, 3),
            ][..],
        ),
        (
            District::Market,
            &[
                (20, -105, 9, 7, 2),
                (57, -103, 8, 7, 2),
                (86, -96, 9, 8, 2),
                (19, -73, 7, 7, 2),
                (49, -78, 6, 7, 1),
                (90, -73, 7, 6, 2),
                (20, -41, 7, 8, 2),
                (50, -40, 7, 7, 2),
                (91, -42, 8, 6, 0),
                (48, -13, 7, 5, 2),
                (105, -10, 7, 5, 3),
            ],
        ),
        (
            District::Homes,
            &[
                (-82, 18, 9, 7, 2),
                (-49, 17, 9, 7, 2),
                (-21, 14, 6, 7, 1),
                (-85, 51, 8, 7, 0),
                (-44, 45, 7, 7, 3),
                (-18, 47, 6, 8, 3),
                (-83, 86, 8, 7, 0),
                (-44, 85, 8, 8, 3),
                (-13, 103, 7, 8, 3),
                (-80, 109, 7, 6, 0),
            ],
        ),
        (
            District::School,
            &[
                (35, 17, 8, 7, 1),
                (63, 19, 7, 7, 1),
                (98, 24, 7, 9, 3),
                (34, 43, 7, 7, 2),
                (63, 41, 8, 7, 2),
                (98, 64, 7, 7, 0),
                (26, 67, 8, 5, 0),
                (17, 93, 7, 7, 2),
                (65, 94, 7, 7, 2),
                (92, 92, 6, 7, 2),
            ],
        ),
    ] {
        for (index, &(x, y, rx, ry, facing)) in plots.iter().enumerate() {
            building(b, [x, y], [rx, ry], facing, district, index);
        }
    }
    dye_yard(b);
    temple_gate(b);
    // From the hill road, gold and teal towers frame the empty centre of the mosaic.
    for x in -16i32..=16 {
        for y in -15i32..=15 {
            let d = x.abs() + y.abs();
            b.put(
                x,
                y,
                0,
                match d {
                    4 | 13 => GOLD,
                    5 | 12 => TEAL,
                    0..=12 => shade(STUCCO, 5),
                    _ => PAVING,
                },
            );
        }
    }
    for (x, y) in [
        (-108, 16),
        (-109, 88),
        (-11, 71),
        (109, -106),
        (109, 105),
        (65, 110),
        (-111, -78),
        (-34, 111),
    ] {
        b.palm(x, y);
    }
}
