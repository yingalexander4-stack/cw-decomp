//! The outlying sawyers, ferrymen, traders and fishers have their own streets
//! and work yards. Distances between streets follow the size of the village;
//! buildings, boats and their fittings stay at the same scale as their owners.
use super::{Block, outskirts::Outskirts, shade};

type Point = [i32; 2];
const BARK: Block = [93, 69, 49, 1];
const WOOD: Block = [152, 111, 72, 1];
const END_GRAIN: Block = [195, 153, 92, 1];
const ROCK: Block = [133, 136, 123, 1];
const EARTH: Block = [153, 125, 92, 1];
const THATCH: Block = [177, 151, 90, 1];
const WASH: Block = [218, 209, 176, 1];
const TILE: Block = [91, 133, 141, 1];
const RED: Block = [165, 87, 71, 1];
const GOLD: Block = [206, 163, 76, 1];
const GREEN: Block = [83, 128, 88, 1];
const BLUE: Block = [84, 115, 160, 1];
const COAL: Block = [64, 67, 63, 1];
const CANVAS: Block = [225, 213, 167, 1];

#[derive(Clone, Copy)]
struct Frame {
    // Across the street and out toward the village boundary.
    origin: Point,
    across: Point,
    out: Point,
}

impl Frame {
    fn point(self, u: i32, v: i32) -> Point {
        [
            self.origin[0] + self.across[0] * u + self.out[0] * v,
            self.origin[1] + self.across[1] * u + self.out[1] * v,
        ]
    }

    fn at(self, origin: Point) -> Self {
        Self { origin, ..self }
    }

    fn slab(self, b: &mut Outskirts<'_>, lo: [i32; 3], hi: [i32; 3], material: Block) {
        let p = self.point(lo[0], lo[1]);
        let q = self.point(hi[0], hi[1]);
        b.slab(
            [p[0].min(q[0]), p[1].min(q[1]), lo[2]],
            [p[0].max(q[0]), p[1].max(q[1]), hi[2]],
            material,
        );
    }

    fn percent(self, extent: Point, u: i32, v: i32) -> Point {
        let p = self.point(u, v);
        [p[0] * extent[0] / 100, p[1] * extent[1] / 100]
    }

    fn half(self, x: i32, y: i32) -> Point {
        [
            self.across[0].abs() * x + self.out[0].abs() * y,
            self.across[1].abs() * x + self.out[1].abs() * y,
        ]
    }
}

fn road_material(site: usize) -> Block {
    match site {
        9 => [144, 127, 83, 1],
        11 => [172, 156, 120, 1],
        12 => [171, 161, 133, 1],
        _ => EARTH,
    }
}

fn lane(b: &mut Outskirts<'_>, f: Frame, line: &[Point], width: i32, site: usize) {
    let walk: Vec<_> = line
        .iter()
        .map(|&[u, v]| f.percent(b.extent, u, v))
        .collect();
    b.street(&walk, width, road_material(site));
}

fn dwelling(
    b: &mut Outskirts<'_>,
    site: usize,
    f: Frame,
    center: Point,
    front: i32,
    i: usize,
    larger: bool,
) {
    let wide = if larger { 8 } else { 5 + (i % 2) as i32 };
    let deep = if larger { 7 } else { 5 };
    let h = if site == 11 {
        8 + (i % 3) as i32 * 2
    } else {
        7 + (i % 2) as i32
    };
    let (wall, roofs) = match site {
        1 => (WOOD, [THATCH, shade(RED, -13), shade(GREEN, -20)]),
        9 => (
            [163, 139, 89, 1],
            [THATCH, shade(THATCH, -17), [133, 149, 93, 1]],
        ),
        11 => ([201, 185, 144, 1], [TILE, RED, GREEN]),
        _ => (WASH, [TILE, [157, 97, 75, 1], [105, 128, 126, 1]]),
    };
    let origin = center;
    let face = Frame {
        origin,
        across: f.across,
        out: f.out.map(|x| x * front),
    };
    let floor = b.house(
        origin,
        f.half(wide, deep),
        h,
        face.out,
        shade(wall, (i as i16 % 4) * 3 - 5),
        roofs[i % 3],
    );
    // Fronts can be read from the street. The porch has a full-width approach,
    // a five-block head clearance and a quarter-lamp or a sign above its door.
    let canopy = match site {
        11 => [RED, BLUE, GOLD, GREEN][i % 4],
        9 => THATCH,
        _ => roofs[i % 3],
    };
    let overhang = if site == 9 { 4 } else { 3 };
    if site != 1 || i % 2 == 0 {
        // An uphill doorstep can rise several blocks under the outer edge of
        // the canopy. Keep the full headroom through the last covered tread.
        let [tx, ty] = face.point(0, deep + 7);
        let rise = (b.ground(tx, ty) - floor).max(0);
        let cover = floor + 6 + (rise as f32 * overhang as f32 / 7.).round() as i32;
        for u in -wide + 1..wide {
            let cloth = if site == 11 && (u + wide) / 2 % 2 == 0 {
                CANVAS
            } else {
                canopy
            };
            face.slab(b, [u, deep + 1, cover], [u, deep + overhang, cover], cloth);
        }
        for u in [-wide + 1, wide - 1] {
            for v in [1, overhang] {
                face.slab(
                    b,
                    [u, deep + v, floor - v + 1],
                    [u, deep + v, cover - 1],
                    BARK,
                );
            }
        }
    }
    if site == 1 {
        // Firewood stacked outside rather than occupying the threshold.
        for u in [-wide + 1, -wide + 3] {
            face.slab(
                b,
                [u, deep + 1, floor + 1],
                [u + 1, deep + 2, floor + 1],
                END_GRAIN,
            );
            face.slab(b, [u, deep + 1, floor + 2], [u, deep + 2, floor + 2], BARK);
        }
    } else if site == 12 {
        // Rock chimney with a darker rain cap and a painted pair of shutters.
        face.slab(
            b,
            [wide - 2, -deep + 1, floor + h - 2],
            [wide - 1, -deep + 2, floor + h + 5],
            ROCK,
        );
        face.slab(
            b,
            [wide - 2, -deep + 1, floor + h + 6],
            [wide - 1, -deep + 2, floor + h + 6],
            shade(ROCK, -19),
        );
    }
}

#[derive(Clone, Copy)]
enum Yard {
    Logs,
    Charcoal,
    Carts,
    Orchard,
    Canoes,
    Dyes,
    Reeds,
    Vines,
    Kilns,
    Arcade,
    Cistern,
    Spices,
    Slipway,
    Nets,
    Salt,
    Beacon,
}

fn log(b: &mut Outskirts<'_>, f: Frame, u: i32, v: i32, z: i32, len: i32) {
    f.slab(b, [u, v, z], [u + len, v + 1, z + 1], BARK);
    for end in [u, u + len] {
        f.slab(b, [end, v, z], [end, v + 1, z + 1], END_GRAIN);
    }
}

fn mast_line(b: &mut Outskirts<'_>, f: Frame, z: i32, row: i32, colors: &[Block], net: bool) {
    for u in [-10, 10] {
        f.slab(b, [u, row, z + 1], [u, row, z + 9], BARK);
    }
    for u in -10i32..=10 {
        let top = z + 7 + u.abs() / 5;
        f.slab(b, [u, row, top], [u, row, top], THATCH);
        for k in 1..=4 {
            if net && (u + k) % 3 == 0 || !net && (u + 10) % 5 == 4 {
                continue;
            }
            let c = colors[((u + 10) as usize / 5) % colors.len()];
            f.slab(b, [u, row, top - k], [u, row, top - k], c);
        }
    }
}

/// Different use, equipment and silhouette in each of the four outer corners.
fn yard(b: &mut Outskirts<'_>, f: Frame, center: Point, yard: Yard) {
    let f = f.at(f.percent(b.extent, center[0], center[1]));
    let z = b.pad(
        f.origin,
        f.half(14, 10),
        if matches!(yard, Yard::Salt | Yard::Slipway) {
            [188, 176, 139, 1]
        } else {
            EARTH
        },
    );
    let mut items = Vec::new();
    match yard {
        Yard::Logs => {
            for (u, v, z0, len) in [
                (-10, 2, 1, 17),
                (-10, 4, 1, 18),
                (-10, 6, 1, 16),
                (-9, 3, 3, 16),
                (-9, 5, 3, 14),
                (-8, 4, 5, 13),
            ] {
                log(b, f, u, v, z + z0, len);
            }
            for u in [-6, 6] {
                f.slab(b, [u, -6, z + 1], [u + 1, -3, z + 2], WOOD);
            }
            log(b, f, -9, -5, z + 3, 18);
            items.push((10, -5, 0x4b));
        }
        Yard::Charcoal => {
            for (u, v, r) in [(-6, 2, 5i32), (7, 4, 4)] {
                for x in -r..=r {
                    for y in -r..=r {
                        let dist = ((x * x + y * y) as f32).sqrt() as i32;
                        if dist <= r {
                            f.slab(
                                b,
                                [u + x, v + y, z + 1],
                                [u + x, v + y, z + 1 + (r - dist) / 2],
                                shade(COAL, ((x + 2 * y).rem_euclid(5) * 2) as i16),
                            );
                        }
                    }
                }
                f.slab(
                    b,
                    [u, v, z + 2 + r / 2],
                    [u, v, z + 4 + r / 2],
                    shade(COAL, -18),
                );
            }
            for v in [-7, -5] {
                log(b, f, -10, v, z + 1, 10);
            }
            items.extend([(7, -6, 0x1b), (10, -5, 0x1b)]);
        }
        Yard::Carts => {
            for (u, v) in [(-6, -1), (6, 3)] {
                for dx in [-3, 3] {
                    for dy in [-2, 2] {
                        f.slab(
                            b,
                            [u + dx, v + dy - 1, z + 1],
                            [u + dx, v + dy + 1, z + 3],
                            COAL,
                        );
                        f.slab(b, [u + dx, v + dy, z + 2], [u + dx, v + dy, z + 2], GOLD);
                    }
                }
                f.slab(b, [u - 2, v - 4, z + 3], [u + 2, v + 3, z + 3], WOOD);
                for dx in [-2, 2] {
                    f.slab(b, [u + dx, v - 4, z + 4], [u + dx, v + 3, z + 5], END_GRAIN);
                    f.slab(b, [u + dx, v - 8, z + 3], [u + dx, v - 5, z + 3], BARK);
                }
            }
            items.extend([(-10, 6, 0x4c), (11, -6, 0x49)]);
        }
        Yard::Orchard | Yard::Vines | Yard::Reeds => {
            for x in [-8, 0, 8] {
                for y in [-4, 4] {
                    if matches!(yard, Yard::Orchard) {
                        f.slab(b, [x, y, z + 1], [x, y, z + 5], BARK);
                        f.slab(b, [x - 2, y - 2, z + 4], [x + 2, y + 2, z + 6], GREEN);
                        f.slab(
                            b,
                            [x - 1, y - 1, z + 7],
                            [x + 1, y + 1, z + 8],
                            shade(GREEN, 12),
                        );
                        f.slab(b, [x - 2, y - 1, z + 4], [x - 2, y - 1, z + 4], RED);
                    } else if matches!(yard, Yard::Vines) {
                        f.slab(b, [x - 2, y, z + 1], [x - 2, y, z + 6], BARK);
                        f.slab(b, [x - 2, y, z + 6], [x + 3, y, z + 6], WOOD);
                        for t in -1i32..=3 {
                            f.slab(
                                b,
                                [x + t, y, z + 4 - t.rem_euclid(2)],
                                [x + t, y, z + 6],
                                shade(GREEN, (t * 4) as i16),
                            );
                        }
                    } else {
                        f.slab(
                            b,
                            [x - 2, y - 2, z + 1],
                            [x + 2, y + 2, z + 1],
                            [99, 138, 121, 1],
                        );
                        for (du, dv, h) in [(-1, -1, 5), (1, 0, 7), (0, 2, 4)] {
                            f.slab(b, [x + du, y + dv, z + 2], [x + du, y + dv, z + h], GREEN);
                            f.slab(
                                b,
                                [x + du, y + dv, z + h + 1],
                                [x + du, y + dv, z + h + 2],
                                THATCH,
                            );
                        }
                    }
                }
            }
            items.push((11, -7, 0x1a));
        }
        Yard::Canoes | Yard::Slipway => {
            // Hulls sit on cradles in the boat builders' yard. The broad sea
            // hull is still open amidships; the river pair have pointed ends.
            let sea = matches!(yard, Yard::Slipway);
            for v in if sea { &[0][..] } else { &[-4, 4][..] } {
                for u in [-6, 6] {
                    f.slab(b, [u, *v - 3, z + 1], [u + 1, *v + 3, z + 1], WOOD);
                }
                for u in -11i32..=11 {
                    let w = (11 - u.abs()).min(if sea { 4 } else { 2 });
                    f.slab(b, [u, *v - w, z + 2], [u, *v + w, z + 2], BARK);
                    for side in [-1, 1] {
                        f.slab(
                            b,
                            [u, *v + side * w, z + 3],
                            [u, *v + side * w, z + if sea { 5 } else { 3 }],
                            WOOD,
                        );
                    }
                    if u % 5 == 0 {
                        f.slab(b, [u, *v - w, z + 3], [u, *v + w, z + 3], END_GRAIN);
                    }
                }
            }
            items.extend([(-10, -8, 0x4b), (9, 8, 0x19)]);
        }
        Yard::Dyes | Yard::Nets => {
            let nets = matches!(yard, Yard::Nets);
            let colors: &[Block] = if nets {
                &[[150, 164, 142, 1], [129, 151, 134, 1]]
            } else {
                &[RED, BLUE, GOLD, GREEN]
            };
            mast_line(b, f, z, 4, colors, nets);
            if nets {
                mast_line(b, f, z, -4, &[WASH, TILE], true);
            } else {
                for (u, color) in [(-7, RED), (0, BLUE), (7, GOLD)] {
                    f.slab(b, [u - 2, -6, z + 1], [u + 2, -2, z + 3], BARK);
                    f.slab(b, [u - 1, -5, z + 3], [u + 1, -3, z + 3], color);
                }
            }
            items.push((11, -8, 0x18));
        }
        Yard::Kilns => {
            for (u, v, r) in [(-6, 2, 4i32), (6, 3, 3)] {
                for i in 0..r {
                    f.slab(
                        b,
                        [u - r + i, v - r + i, z + 1 + i * 2],
                        [u + r - i, v + r - i, z + 2 + i * 2],
                        shade(RED, (-12 + 3 * i) as i16),
                    );
                }
                f.slab(b, [u - 1, v - r, z + 1], [u + 1, v - r, z + 3], COAL);
                f.slab(b, [u, v, z + 2 * r], [u, v, z + 2 * r + 3], ROCK);
            }
            items.extend([(-8, -6, 0x4c), (8, -5, 0x1a)]);
        }
        Yard::Arcade => {
            for u in [-10, 0, 10] {
                for v in [-4, 4] {
                    f.slab(b, [u - 1, v - 1, z + 1], [u + 1, v + 1, z + 2], ROCK);
                    f.slab(b, [u, v, z + 3], [u, v, z + 12], WASH);
                    f.slab(b, [u - 1, v - 1, z + 11], [u + 1, v + 1, z + 12], GOLD);
                }
            }
            for r in 0..=5 {
                f.slab(
                    b,
                    [-13, -6 + r, z + 13 + r],
                    [13, 6 - r, z + 13 + r],
                    if r % 3 == 0 { GOLD } else { TILE },
                );
            }
            items.extend([(-6, 3, 0x12), (6, 3, 0x12)]);
        }
        Yard::Cistern => {
            for r in [7i32, 6, 5] {
                for u in -r..=r {
                    for v in -r..=r {
                        if u.abs() + v.abs() > r + 3 {
                            continue;
                        }
                        let top = if r == 7 { 1 } else { 2 };
                        f.slab(
                            b,
                            [u, v, z + top],
                            [u, v, z + top],
                            if r == 5 { [86, 152, 153, 1] } else { ROCK },
                        );
                    }
                }
            }
            f.slab(b, [-1, -1, z + 3], [1, 1, z + 8], WASH);
            f.slab(b, [-2, -2, z + 8], [2, 2, z + 8], TILE);
            f.slab(b, [0, 0, z + 9], [0, 0, z + 11], GOLD);
            items.extend([(-10, 0, 0x12), (10, 0, 0x12)]);
        }
        Yard::Spices => {
            for (u, spice) in [(-7, RED), (0, GOLD), (7, GREEN)] {
                for v in [-4, 3] {
                    f.slab(b, [u - 2, v - 1, z + 1], [u + 2, v + 2, z + 2], WOOD);
                    f.slab(b, [u - 1, v, z + 3], [u + 1, v + 1, z + 3], spice);
                }
            }
            items.extend([(-10, 7, 0x1b), (10, -7, 0x1a)]);
        }
        Yard::Salt => {
            for (u, v, i) in [(-6, -3, 0), (6, -3, 1), (-6, 5, 2), (6, 5, 3)] {
                f.slab(b, [u - 4, v - 2, z + 1], [u + 4, v + 2, z + 1], ROCK);
                f.slab(
                    b,
                    [u - 3, v - 1, z + 1],
                    [u + 3, v + 1, z + 1],
                    if i < 2 {
                        [122, 167, 159, 1]
                    } else {
                        [212, 213, 184, 1]
                    },
                );
                if i == 3 {
                    f.slab(b, [u - 1, v, z + 2], [u + 1, v + 1, z + 2], WASH);
                }
            }
            items.extend([(12, 0, 0x18), (-12, 1, 0x1b)]);
        }
        Yard::Beacon => {
            for tier in 0..4 {
                let r = 4 - tier;
                f.slab(
                    b,
                    [-r, -r, z + 1 + tier * 4],
                    [r, r, z + 4 + tier * 4],
                    if tier % 2 == 0 { WASH } else { RED },
                );
            }
            f.slab(b, [-3, -3, z + 17], [3, 3, z + 17], ROCK);
            for u in [-2, 2] {
                for v in [-2, 2] {
                    f.slab(b, [u, v, z + 18], [u, v, z + 21], BARK);
                }
            }
            b.lamp([f.origin[0], f.origin[1], z + 17]);
            f.slab(b, [-3, -3, z + 22], [3, 3, z + 22], TILE);
            f.slab(b, [-1, -1, z + 23], [1, 1, z + 24], TILE);
            items.extend([(-7, 0, 0x18), (5, 5, 0x19)]);
        }
    }
    for (u, v, kind) in items {
        let [x, y] = f.point(u, v);
        b.fixture([x, y, z], kind, 0);
    }
    let [x, y] = f.point(-12, -8);
    b.lamp([x, y, z]);
}

fn on_lane(
    b: &mut Outskirts<'_>,
    site: usize,
    f: Frame,
    station: Point,
    bank: i32,
    index: usize,
    larger: bool,
) {
    let origin = f.percent(b.extent, station[0], station[1]);
    let front = f.at(origin);
    let depth = if larger { 7 } else { 5 };
    let center = front.point(0, bank * (depth + 7));
    // The two facing thresholds meet at the same street center. Each house
    // grades its own half; grading across the center again for the second house
    // would cut away the first home's last pair of steps.
    dwelling(b, site, f, center, -bank, index, larger);
}

fn corner(b: &mut Outskirts<'_>, site: usize, index: usize, sx: i32, sy: i32) {
    let f = Frame {
        origin: [0, 0],
        across: [sx, 0],
        out: [0, sy],
    };
    // A lane arrives at each yard from either side of the ring; the water and
    // timber villages wind around clearings, the city lays out a civic block.
    let route: &[Point] = match site {
        1 => &[
            [75, 56],
            [83, 59],
            [88, 67],
            [87, 77],
            [90, 86],
            [77, 89],
            [65, 83],
            [64, 75],
        ],
        9 => &[
            [75, 58],
            [84, 63],
            [90, 70],
            [87, 80],
            [90, 86],
            [79, 88],
            [63, 85],
            [59, 75],
        ],
        11 => &[
            [75, 61],
            [89, 61],
            [89, 75],
            [89, 86],
            [79, 86],
            [60, 86],
            [60, 75],
        ],
        _ => &[
            [75, 56],
            [84, 60],
            [87, 68],
            [90, 82],
            [90, 86],
            [81, 88],
            [70, 85],
            [61, 75],
        ],
    };
    lane(b, f, route, 3, site);
    let ward = match site {
        1 => [Yard::Logs, Yard::Charcoal, Yard::Carts, Yard::Orchard],
        9 => [Yard::Canoes, Yard::Vines, Yard::Dyes, Yard::Reeds],
        11 => [Yard::Arcade, Yard::Spices, Yard::Kilns, Yard::Cistern],
        _ => [Yard::Salt, Yard::Nets, Yard::Slipway, Yard::Beacon],
    };
    yard(b, f, [89, 92], ward[index]);
    // An inner path also crosses each quarter, making the old village and the
    // new road usable as two different ways into the same neighbourhood.
    let inner: &[Point] = if site == 11 {
        &[[75, 57], [60, 57], [60, 68], [56, 75]]
    } else {
        &[[75, 55], [67, 54], [58, 61], [55, 67], [57, 75]]
    };
    lane(b, f, inner, 3, site);
    // Keep the two buildings clear of the bends in the adjacent face streets.
    on_lane(
        b,
        site,
        f,
        [82, if site == 11 { 86 } else { 88 }],
        -1,
        index + 36,
        false,
    );
    if site == 11 {
        on_lane(b, site, f, [67, 86], -1, index + 40, false);
    }
    let [x, y] = f.percent(b.extent, route[1][0] - 2, route[1][1] - 2);
    b.lamp([x, y, b.ground(x, y)]);
}

/// Short landing stages reach into still reed pools in the river wards and
/// saltwater coves in the harbour. Roads laid afterwards cross as dry banks.
/// Each basin has its own elevation; surrounding yards keep the native slope.
fn outer_water(b: &mut Outskirts<'_>, site: usize) {
    let ponds = match site {
        9 => [
            ([-61, -60], [14, 11]),
            ([60, 60], [15, 12]),
            ([88, 54], [11, 16]),
            ([-62, 92], [14, 9]),
        ],
        12 => [
            ([60, 59], [16, 11]),
            ([90, -60], [11, 17]),
            ([89, 54], [12, 16]),
            ([-53, 91], [16, 9]),
        ],
        _ => return,
    };
    let reed = site == 9;
    for (index, ([u, v], [rx, ry])) in ponds.into_iter().enumerate() {
        let [x, y] = [u * b.extent[0] / 100, v * b.extent[1] / 100];
        let bank = if reed {
            [116, 135, 89, 1]
        } else {
            [185, 177, 148, 1]
        };
        let floor = b.pad([x, y], [rx, ry], bank);
        for dy in -ry..=ry {
            let bend = if reed {
                (dy as f32 * 0.19).sin() * 0.13
            } else {
                0.
            };
            for dx in -rx..=rx {
                let dist =
                    (dx as f32 / (rx as f32) + bend).powi(2) + (dy as f32 / (ry as f32)).powi(2);
                if dist > 0.95 {
                    continue;
                }
                let bottom = floor
                    - if dist > 0.69 {
                        1
                    } else if dist > 0.42 {
                        2
                    } else {
                        3
                    };
                b.put(
                    x + dx,
                    y + dy,
                    bottom,
                    if reed {
                        [104, 90, 68, 1]
                    } else {
                        [177, 164, 127, 1]
                    },
                );
                b.slab(
                    [x + dx, y + dy, bottom + 1],
                    [x + dx, y + dy, floor],
                    crate::zone::WATER_BLOCK,
                );
                if reed && dist > 0.75 && (dx * 5 + dy).rem_euclid(13) == 0 {
                    b.slab(
                        [x + dx, y + dy, floor + 1],
                        [x + dx, y + dy, floor + 3],
                        GREEN,
                    );
                    b.put(x + dx, y + dy, floor + 4, THATCH);
                }
            }
        }
        let side = if index % 2 == 0 { 1 } else { -1 };
        for n in 1..=rx + 1 {
            let xx = x + n * side;
            let color = shade(WOOD, if n % 4 == 0 { -13 } else { 0 });
            b.slab([xx, y - 1, floor + 1], [xx, y + 1, floor + 1], color);
            if n % 6 == 2 {
                for yy in [y - 1, y + 1] {
                    b.slab([xx, yy, floor - 3], [xx, yy, floor], BARK);
                }
            }
        }
        if !reed {
            // A green or red marker buoy and its cork float sit off the quay.
            b.put(x - side * 4, y - 3, floor + 1, WASH);
            b.put(
                x - side * 4,
                y - 3,
                floor + 2,
                if index % 2 == 0 { RED } else { GREEN },
            );
        }
    }
}

pub(super) fn build(b: &mut Outskirts<'_>, site: usize) {
    // Each half of each face gets a different pair of lanes with houses on
    // either side. No lot crosses the ring, a compass road or a guard landing.
    outer_water(b, site);
    let core = b.core;
    debug_assert_eq!(b.extent, core.map(|v| v * 2));
    for (face, (across, out)) in [
        ([1, 0], [0, -1]),
        ([0, 1], [1, 0]),
        ([-1, 0], [0, 1]),
        ([0, -1], [-1, 0]),
    ]
    .into_iter()
    .enumerate()
    {
        for (half, turn) in [-1, 1].into_iter().enumerate() {
            let i = 2 * face + half;
            let f = Frame {
                origin: [0, 0],
                across: across.map(|u| u * turn),
                out,
            };
            let drift = match site {
                1 => [0, 2, -1, 1][face],
                9 => [-2, 1, 2, 0][face],
                11 => 0,
                _ => [1, -1, 0, 2][face],
            };
            let inner = [
                [0, 62],
                [14, 62 + drift],
                [29, 62 - drift / 2],
                [43, 62 + drift],
                [51, 65],
                [53, 75],
            ];
            let outer = [
                [0, 85],
                [13, 85],
                [27, 87 + drift],
                [41, 85],
                [48, 83],
                [53, 75],
            ];
            lane(b, f, &inner, if site == 11 { 4 } else { 3 }, site);
            lane(b, f, &outer, 3, site);
            for j in 1..=3 {
                let sign = if (i + j) % 2 == 0 { 1 } else { -1 };
                on_lane(b, site, f, inner[j], sign, 7 * i + j, j == 2);
                if site == 11 {
                    on_lane(b, site, f, inner[j], -sign, 7 * i + j + 63, false);
                }
            }
            for j in 1..=3 {
                // Shops around the city line both banks of the outer street.
                // Working villages leave plots between the houses for yards.
                if j == 2 && site != 11 {
                    continue;
                }
                on_lane(b, site, f, outer[j], 1, 7 * i + j + 3, j == 2);
                if site == 11 {
                    on_lane(b, site, f, outer[j], -1, 7 * i + j + 70, false);
                }
            }
            if site != 11 {
                let workshop = match (site, i % 4) {
                    (1, 0 | 3) => Yard::Logs,
                    (1, 1) => Yard::Orchard,
                    (1, _) => Yard::Carts,
                    (9, 0) => Yard::Canoes,
                    (9, 1) => Yard::Reeds,
                    (9, 2) => Yard::Vines,
                    (9, _) => Yard::Dyes,
                    (_, 0) => Yard::Salt,
                    (_, 1) => Yard::Canoes,
                    (_, 2) => Yard::Nets,
                    (_, _) => Yard::Slipway,
                };
                lane(b, f, &[outer[2], [27, 92]], 2, site);
                yard(b, f, [27, 94], workshop);
            }
        }
    }
    for (i, [sx, sy]) in [[-1, -1], [-1, 1], [1, -1], [1, 1]].into_iter().enumerate() {
        corner(b, site, i, sx, sy);
    }
}
