//! Authored routes in the Dry Lands and Snowlands. Coordinates are relative to the site;
//! heights give the walking surface. The guard roster, map gate and masonry share these plans.
use super::*;

type Point = [i32; 3];

const OASIS: &[Point] = &[
    [0, -56, 0],
    [-37, -42, 0],
    [-63, -5, 0],
    [-49, 33, 0],
    [-9, 51, 0],
    [34, 39, 0],
    [63, 6, 0],
    [45, -30, 0],
];
const CATACOMBS: &[Point] = &[
    [0, -70, 0],
    [-33, -53, 0],
    [-64, -20, 0],
    [-59, 33, 0],
    [-24, 60, 2],
    [12, 20, 1],
    [37, -35, 0],
    [64, -4, 2],
    [55, 52, 4],
];
const PYRAMID: &[Point] = &[
    [0, -96, 0],
    [-24, -73, 0],
    [-62, -58, 2],
    [-80, -20, 4],
    [-59, 19, 6],
    [-78, 55, 6],
    [-48, 80, 6],
    [-7, 75, 8],
    [40, 81, 8],
    [74, 50, 5],
    [63, 13, 5],
    [80, -32, 5],
    [44, -64, 3],
    [27, -32, 5],
    [5, 29, 9],
    [0, 0, 13],
];
const PASS: &[Point] = &[
    [0, -82, 0],
    [-26, -60, 2],
    [-34, -25, 5],
    [6, -1, 9],
    [30, 26, 12],
    [-10, 54, 14],
    [6, 80, 16],
];
const HALL: &[Point] = &[
    [0, -59, 0],
    [-39, -48, 0],
    [-55, -23, 0],
    [-61, 5, 1],
    [-39, 17, 2],
    [-6, 17, 3],
    [26, 17, 4],
    [59, 17, 5],
    [60, 50, 8],
];
const CITADEL: &[Point] = &[
    [0, -85, 0],
    [-43, -74, 3],
    [-78, -43, 6],
    [-69, -12, 8],
    [-27, 0, 9],
    [-48, 37, 13],
    [-75, 72, 12],
    [-23, 81, 14],
    [26, 60, 17],
    [67, 76, 15],
    [82, 31, 13],
    [55, -1, 13],
    [15, 22, 17],
];

// Each table orders the commissions through a different architectural plan, independent
// of the compass orientation chosen by the atlas.
const WATER_GARDENS: &[Point] = &[
    [0, -56, 0],
    [-48, -43, 0],
    [-50, 0, 0],
    [-49, 40, 0],
    [1, 46, 0],
    [44, 34, 0],
    [51, -12, 0],
    [4, -6, 0],
];
const CARAVANSERAI: &[Point] = &[
    [0, -55, 0],
    [34, -49, 0],
    [59, -16, 0],
    [18, 0, 0],
    [-31, -16, 0],
    [-55, 6, 0],
    [-50, 42, 0],
    [-7, 45, 0],
];
const QUARRY: &[Point] = &[
    [0, -68, 0],
    [-42, -57, 0],
    [-62, -17, 0],
    [-40, 18, 0],
    [-61, 52, 0],
    [-5, 56, 0],
    [48, 55, 0],
    [58, 15, 0],
    [31, -14, 0],
];
const BURIAL_STREET: &[Point] = &[
    [0, -69, 0],
    [-49, -58, 0],
    [-30, -27, 0],
    [44, -41, 0],
    [35, -3, 0],
    [-44, 4, 0],
    [-30, 40, 0],
    [42, 38, 0],
    [1, 67, 0],
];
const PROCESSION: &[Point] = &[
    [0, -95, 0],
    [3, -65, 1],
    [-40, -65, 1],
    [-76, -66, 1],
    [-73, -26, 2],
    [-34, -28, 2],
    [0, -26, 3],
    [43, -31, 3],
    [75, -60, 2],
    [77, -8, 3],
    [50, 12, 5],
    [10, 9, 6],
    [-45, 16, 6],
    [-51, 57, 8],
    [-6, 48, 10],
    [1, 84, 11],
];
const SOLAR_TOMB: &[Point] = &[
    [0, -97, 0],
    [-35, -78, 1],
    [-65, -53, 2],
    [-35, -31, 2],
    [-68, -3, 3],
    [-32, 13, 4],
    [-67, 53, 4],
    [-34, 75, 5],
    [3, 53, 6],
    [32, 73, 6],
    [64, 45, 6],
    [36, 13, 7],
    [73, -6, 5],
    [42, -35, 5],
    [58, -72, 5],
    [3, -57, 6],
];
const ICEFALL: &[Point] = &[
    [0, -80, 0],
    [28, -54, 4],
    [-14, -31, 6],
    [-40, 1, 10],
    [0, 23, 12],
    [34, 54, 16],
    [1, 80, 20],
];
const BORDER_CHAIN: &[Point] = &[
    [0, -84, 0],
    [-29, -55, 1],
    [-31, -18, 3],
    [-29, 20, 5],
    [12, 23, 5],
    [33, 48, 6],
    [32, 78, 8],
];
const TWIN_HALLS: &[Point] = &[
    [0, -53, 0],
    [-39, -42, 0],
    [-40, -13, 0],
    [-40, 22, 0],
    [-40, 51, 0],
    [-7, 48, 0],
    [38, 38, 0],
    [38, 3, 0],
    [38, -35, 0],
];
const BURNT_HALL: &[Point] = &[
    [0, -56, 0],
    [33, -41, 0],
    [52, -12, 1],
    [16, -9, 2],
    [-22, -9, 2],
    [-59, -9, 2],
    [-58, 32, 2],
    [-24, 45, 3],
    [15, 45, 4],
];
const VIADUCT: &[Point] = &[
    [0, -84, 0],
    [-46, -79, 2],
    [-72, -57, 3],
    [-68, -24, 4],
    [-26, -21, 8],
    [16, -21, 12],
    [60, -21, 15],
    [78, 8, 17],
    [55, 43, 16],
    [14, 40, 14],
    [-31, 48, 12],
    [-63, 73, 12],
    [-12, 84, 16],
];
const DOUBLE_WARD: &[Point] = &[
    [0, -83, 0],
    [42, -71, 1],
    [77, -51, 2],
    [67, -15, 3],
    [28, -11, 4],
    [-17, -24, 4],
    [-59, -32, 5],
    [-71, 4, 7],
    [-62, 42, 9],
    [-38, 75, 12],
    [3, 64, 15],
    [39, 60, 16],
    [28, 26, 18],
];
pub(super) const fn rooms(site: usize, variant: usize) -> &'static [Point] {
    let plans = match site {
        3 => [OASIS, WATER_GARDENS, CARAVANSERAI],
        4 => [CATACOMBS, QUARRY, BURIAL_STREET],
        5 => [PYRAMID, PROCESSION, SOLAR_TOMB],
        6 => [PASS, ICEFALL, BORDER_CHAIN],
        7 => [HALL, TWIN_HALLS, BURNT_HALL],
        8 => [CITADEL, VIADUCT, DOUBLE_WARD],
        _ => unreachable!(),
    };
    plans[variant]
}
pub(super) const fn extent(site: usize) -> [i32; 2] {
    match site {
        3 => [91, 75],
        4 => [91, 94],
        5 => [116, 116],
        6 => [64, 105],
        7 => [88, 76],
        8 => [109, 107],
        _ => unreachable!(),
    }
}

// The sides of the approaches rise gradually. The short level landings keep each pair of
// combatants standing on the real floor, even where the road arrives at an angle.
#[derive(Clone, Copy)]
struct Lane {
    a: Point,
    b: Point,
    dx: f32,
    dy: f32,
    length: f32,
}

impl Lane {
    fn new(a: Point, b: Point) -> Self {
        let dx = (b[0] - a[0]) as f32;
        let dy = (b[1] - a[1]) as f32;
        Self {
            a,
            b,
            dx,
            dy,
            length: dx.hypot(dy),
        }
    }
    fn sample(self, x: i32, y: i32) -> (f32, i32) {
        let along = (((x - self.a[0]) as f32 * self.dx + (y - self.a[1]) as f32 * self.dy)
            / self.length)
            .clamp(0., self.length);
        let t = along / self.length;
        let d2 = (x as f32 - self.a[0] as f32 - t * self.dx).powi(2)
            + (y as f32 - self.a[1] as f32 - t * self.dy).powi(2);
        let apron = (self.length * 0.28).min(9.);
        let rise = ((along - apron) / (self.length - 2. * apron)).clamp(0., 1.);
        (
            d2,
            self.a[2] + (rise * (self.b[2] - self.a[2]) as f32).round() as i32,
        )
    }
}
struct Roads {
    lanes: Vec<Lane>,
}
impl Roads {
    fn new(site: usize, stations: &[Point], branches: &[(Point, Point)]) -> Self {
        let mut last = [0, -extent(site)[1], 0];
        let mut lanes = Vec::new();
        for &p in stations {
            lanes.push(Lane::new(last, p));
            last = p;
        }
        lanes.extend(branches.iter().map(|&(a, b)| Lane::new(a, b)));
        Self { lanes }
    }
    fn nearest(&self, x: i32, y: i32) -> (f32, i32) {
        self.lanes
            .iter()
            .map(|l| l.sample(x, y))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    }
}

const SNOW: Block = [222, 231, 235, 1];
const ICE: Block = [140, 191, 211, 1];
const STONE: Block = [94, 100, 112, 1];
const TIMBER: Block = [86, 62, 48, 1];
const SAND: Block = [208, 173, 108, 1];
const SHALE: Block = [157, 116, 77, 1];

fn relief(x: i32, y: i32) -> i32 {
    ((x as f32 * 0.079 + y as f32 * 0.041).sin() * 3.8
        + (y as f32 * 0.133 - x as f32 * 0.067).cos() * 2.9)
        .round() as i32
}

fn stand(b: &mut Builder<'_>, x: i32, y: i32, z: i32, cap: Block) {
    b.grade(x, y, b.floor + z, cap)
}
fn torch(b: &mut Builder<'_>, x: i32, y: i32, z: i32) {
    b.slab([x - 1, y - 1, z], [x + 1, y + 1, z + 1], b.t.trim);
    b.slab([x, y, z + 2], [x, y, z + 4], b.t.wall);
    b.put(x, y, z + 5, b.t.light);
}
fn road_floor(b: &mut Builder<'_>, site: usize, stations: &[Point], r: &Roads, material: Block) {
    let [w, h] = extent(site);
    for x in -w..=w {
        for y in -h..=h {
            let (d, z) = r.nearest(x, y);
            if d <= 36.
                || stations
                    .iter()
                    .any(|p| (p[0] - x).pow(2) + (p[1] - y).pow(2) <= 100)
            {
                // Preserve the inhabited storeys, roof beams and arcades over this road.
                for dz in 0..z {
                    b.put(x, y, dz, b.t.wall);
                }
                b.put(
                    x,
                    y,
                    z,
                    shade(material, (x * 3 + y * 2).rem_euclid(7) as i16 - 3),
                );
                for dz in 1..=7 {
                    b.put(x, y, z + dz, crate::zone::AIR_BLOCK);
                }
            }
        }
    }
}

fn courtyard_house(b: &mut Builder<'_>, cx: i32, cy: i32, w: i32, h: i32, high: i32, road: &Roads) {
    let t = b.t;
    for x in -w..=w {
        for y in -h..=h {
            let bx = cx + x;
            let by = cy + y;
            let side = x.abs() == w || y.abs() == h;
            let door = road.nearest(bx, by).0 < 42. || (x.abs() < 3 && y.abs() == h);
            if side {
                for z in 1..=high + 2 {
                    if (door && z < 8) || (z == high - 2 && (x + 2 * y).rem_euclid(9) < 3) {
                        continue;
                    }
                    b.put(
                        bx,
                        by,
                        z,
                        if z >= high {
                            t.trim
                        } else {
                            shade(t.wall, ((x + y + z / 3).rem_euclid(5) * 2) as i16)
                        },
                    );
                }
            }
            b.put(bx, by, high, t.trim);
        }
    }
    b.slab(
        [cx - w + 2, cy + h - 2, high + 1],
        [cx - w + 4, cy + h - 1, high + 5],
        t.wall,
    );
}
fn awning(b: &mut Builder<'_>, x: i32, y: i32, w: i32, h: i32, color: Block) {
    for xx in -w..=w {
        for yy in -h..=h {
            let z = 9 - (w - xx.abs()) / 5;
            b.put(
                x + xx,
                y + yy,
                z,
                if xx.rem_euclid(6) < 3 {
                    color
                } else {
                    b.t.trim
                },
            );
            if xx.abs() == w && yy.abs() == h {
                b.slab([x + xx, y + yy, 1], [x + xx, y + yy, 9], TIMBER);
            }
        }
    }
}
fn oasis(b: &mut Builder<'_>) {
    let r = Roads::new(3, OASIS, &[(OASIS[2], OASIS[6]), (OASIS[0], OASIS[7])]);
    let t = b.t;
    // A market street forks around a spring. A timber footbridge reconnects the two banks.
    for x in -42i32..=39 {
        for y in -32i32..=35 {
            let shore =
                (x as f32 / 35.).powi(2) + (y as f32 / 29.).powi(2) + (relief(x, y) as f32) * 0.05;
            if shore < 1.18 {
                b.put(
                    x,
                    y,
                    0,
                    if shore < 0.97 {
                        crate::zone::WATER_BLOCK
                    } else {
                        SAND
                    },
                );
            }
        }
    }
    road_floor(b, 3, OASIS, &r, SAND);
    for x in -47..=47 {
        let y = -5 + (x + 63) * 11 / 126;
        b.slab(
            [x, y - 4, 0],
            [x, y + 4, 0],
            shade(TIMBER, if x % 3 == 0 { 15 } else { 30 }),
        );
        if x % 12 == 0 {
            for side in [-1, 1] {
                b.slab([x, y + side * 5, 0], [x, y + side * 5, 3], TIMBER)
            }
        }
    }
    for (x, y, w, h, z) in [
        (-17, -63, 8, 5, 9),
        (-38, -61, 7, 6, 11),
        (-64, -41, 9, 7, 10),
        (-81, -22, 6, 6, 9),
        (-79, 12, 8, 6, 13),
        (-64, 48, 9, 6, 10),
        (-41, 52, 7, 7, 12),
        (-18, 65, 8, 6, 10),
        (16, 56, 8, 8, 11),
        (43, 56, 9, 6, 10),
        (69, 34, 8, 8, 13),
        (78, 12, 7, 7, 10),
        (74, -14, 8, 6, 12),
        (56, -46, 9, 6, 12),
        (37, -52, 7, 7, 10),
    ] {
        courtyard_house(b, x, y, w, h, z, &r)
    }
    for (x, y, c) in [
        (-50, -27, [173, 79, 52, 1]),
        (-33, 39, t.accent),
        (61, 20, [175, 82, 51, 1]),
        (45, -16, t.accent),
    ] {
        awning(b, x, y, 7, 4, c);
    }
    for (x, y) in [
        (-27, -24),
        (-42, 10),
        (-51, 22),
        (-21, 31),
        (10, 32),
        (35, 18),
        (34, -16),
        (8, -33),
        (-73, -54),
        (24, 62),
    ] {
        b.palm(x, y);
    }
    for (x, y) in [(-7, -67), (8, -67), (35, -40), (60, -35)] {
        torch(b, x, y, 0);
    }
}

/// Inside a burial chamber the ceiling recedes into an elliptical vault. Corridors
/// and widened chambers are carved from one mass, so every junction opens into its neighbour.
fn vault(rooms: &[Point], x: i32, y: i32, pyramid: bool) -> Option<(i32, i32)> {
    rooms.iter().enumerate().find_map(|(i, &[cx, cy, z])| {
        let (w, h) = if i + 1 == rooms.len() {
            (17, 16)
        } else if i % 3 == 0 {
            (18, 13)
        } else {
            (12, 15)
        };
        let dx = (x - cx).abs() as f32 / w as f32;
        let dy = (y - cy).abs() as f32 / h as f32;
        let edge = if pyramid { dx.max(dy) } else { dx.hypot(dy) };
        (edge <= 1.).then(|| {
            (
                z,
                z + 10 + ((1. - edge) * (if pyramid { 10. } else { 5. })) as i32,
            )
        })
    })
}
fn tombs(b: &mut Builder<'_>, pyramid: bool, variant: usize) {
    let site = if pyramid { 5 } else { 4 };
    let centers = rooms(site, variant);
    let [w, h] = extent(site);
    let t = b.t;
    let branches = if variant == 0 && pyramid {
        vec![
            (PYRAMID[0], PYRAMID[12]),
            (PYRAMID[4], [-23, 26, 8]),
            ([-23, 26, 8], PYRAMID[14]),
            (PYRAMID[7], [2, 94, 9]),
        ]
    } else if variant == 0 {
        vec![
            (CATACOMBS[2], [-28, -10, 0]),
            ([-28, -10, 0], CATACOMBS[5]),
            (CATACOMBS[3], [-78, 57, 1]),
            (CATACOMBS[7], [78, -26, 2]),
        ]
    } else {
        match (pyramid, variant) {
            (false, 1) => vec![(centers[0], centers[8]), (centers[3], centers[5])],
            (false, 2) => vec![(centers[0], centers[4]), (centers[4], centers[8])],
            (true, 1) => vec![
                (centers[1], centers[6]),
                (centers[6], centers[11]),
                (centers[11], centers[15]),
            ],
            _ => vec![
                (centers[2], centers[4]),
                (centers[4], centers[6]),
                (centers[9], centers[11]),
                (centers[11], centers[13]),
            ],
        }
    };
    let roads = Roads::new(site, centers, &branches);
    for x in -w..=w {
        for y in -h..=h {
            let (d, path_z) = roads.nearest(x, y);
            let inside = vault(centers, x, y, pyramid)
                .map(|(z, roof)| (if d < 30. { path_z } else { z }, roof))
                .or_else(|| {
                    (d < 43.).then_some((path_z, path_z + 9 + (2. - d.sqrt() / 3.).max(0.) as i32))
                });
            let dist =
                (x as f32 / (w as f32 - 4.)).powi(2) + ((y - 1) as f32 / (h as f32 - 3.)).powi(4);
            let top = if pyramid {
                // Masonry occupies only the playable level; the monumental stepped shell covers it.
                (10 + (w - x.abs().max(y.abs()))).min(36)
            } else {
                ((1.17 - dist) * 49.).clamp(0., 47.) as i32 + relief(x, y)
            };
            if let Some((z, roof)) = inside {
                stand(
                    b,
                    x,
                    y,
                    z,
                    shade(t.trim, ((x / 6 + y / 7).rem_euclid(4) * 2 - 8) as i16),
                );
                // The weathered hill has two collapsed light wells. Rock shelves hold burial niches.
                let well = !pyramid
                    && variant == 0
                    && ((x + 59).pow(2) + (y - 33).pow(2) < 40
                        || (x - 55).pow(2) + (y - 52).pow(2) < 28);
                let excavated = !pyramid
                    && match variant {
                        // A continuous open excavation links the quarry's burial portals.
                        1 => {
                            ((y - 53).abs() < 13 && x.abs() < 68)
                                || ((x + 56).abs() < 12 && y > -44)
                        }
                        // A procession down the open central burial street looks into side vaults.
                        2 => x.abs() < 12 && y > -74 && y < 62,
                        _ => false,
                    };
                if !excavated && !well && top > roof && (!pyramid || y > -104) {
                    b.slab(
                        [x, y, roof],
                        [x, y, top],
                        if pyramid { t.wall } else { SHALE },
                    );
                    b.put(x, y, roof, shade(t.trim, -24));
                    if !pyramid {
                        b.put(x, y, top, shade(SAND, (relief(x, y) * 2) as i16));
                    }
                }
            } else if top > 0 {
                stand(
                    b,
                    x,
                    y,
                    top,
                    if pyramid {
                        t.wall
                    } else {
                        shade(SAND, (relief(x, y) * 2) as i16)
                    },
                );
                if !pyramid && top > 6 {
                    b.put(x, y, top - 3, SHALE);
                }
            }
        }
    }
    if pyramid {
        b.pyramid();
        if variant == 1 {
            // A central sunken procession, visible in the cutaway, leads past pairs
            // of sphinx plinths rather than into the spiral of the original tomb.
            for y in [-82, -48, -5, 28, 65] {
                for side in [-1, 1] {
                    let x = side * 13;
                    b.slab([x - 3, y - 5, 8], [x + 3, y + 4, 10], t.wall);
                    b.slab([x - 2, y + 1, 11], [x + 2, y + 4, 14], t.accent);
                    b.slab([x - 3, y + 3, 15], [x + 3, y + 5, 16], t.trim);
                }
            }
            for side in [-1, 1] {
                for z in 0..29 {
                    let w = 3 - z / 10;
                    b.slab(
                        [side * 23 - w, -109 - w, z],
                        [side * 23 + w, -109 + w, z],
                        t.accent,
                    );
                }
            }
        } else if variant == 2 {
            // Twin solar shrines crown the western and eastern ritual wings.
            for (cx, cy) in [(-57, 9), (58, 7)] {
                for z in 0..19 {
                    let r = 22 - z;
                    b.slab(
                        [cx - r, cy - r, 50 + z],
                        [cx + r, cy + r, 50 + z],
                        if z % 4 == 0 { t.accent } else { t.trim },
                    );
                }
                b.slab([cx - 4, cy - 4, 69], [cx + 4, cy + 4, 80], t.accent);
            }
        }
        for (i, &[x, y, z]) in centers.iter().enumerate() {
            // Free-standing pylons flank the processional way; coloured collars show the route inside.
            if i % 2 == 0 || i + 1 == centers.len() {
                for dir in [-1, 1] {
                    let xx = x + dir * 11;
                    b.slab([xx - 1, y - 1, z + 1], [xx + 1, y + 1, z + 10], t.wall);
                    b.slab([xx - 2, y - 2, z + 10], [xx + 2, y + 2, z + 11], t.accent);
                    b.put(xx - dir * 2, y, z + 9, t.light);
                }
            }
        }
        let [x, y, z] = centers[15];
        // Keep the royal offerings in the corners, clear of the four guardian doors.
        for side in [-1, 1] {
            let xx = x + side * 12;
            b.slab([xx - 2, y + 11, z + 1], [xx + 2, y + 14, z + 3], t.accent);
            b.slab([xx - 1, y + 12, z + 4], [xx + 1, y + 13, z + 6], t.trim);
        }
        if variant == 0 {
            // The spiral reaches the high north door from the lower penultimate hall.
            // Four shallow steps meet the sill before the great doors can swing open.
            for yy in 8..=25 {
                let step = 9 + ((21 - yy).max(0) / 2).min(4);
                for xx in -4..=4 {
                    b.put(xx, yy, step, t.trim);
                    for dh in 1..=8 {
                        b.put(xx, yy, step + dh, crate::zone::AIR_BLOCK);
                    }
                }
            }
        }
    } else {
        // Cut stone facades and biers protrude from the chamber sides, leaving the centre open.
        for (i, &[x, y, z]) in centers.iter().enumerate() {
            for dir in [-1, 1] {
                let xx = x + dir * 10;
                b.slab([xx - 1, y - 2, z + 1], [xx + 1, y + 3, z + 2], SHALE);
                b.slab([xx - 1, y - 1, z + 3], [xx + 1, y + 2, z + 3], t.trim);
            }
            torch(b, x - 8, y - 7, z);
            if i % 2 == 0 {
                b.put(x + 8, y + 6, z + 4, t.light);
            }
        }
        // A battered pylon stands on either side of the rock-cut entrance.
        for side in [-1i32, 1] {
            for z in 1..=21 {
                let taper = z / 6;
                b.slab(
                    [side * 14 - 7 + taper, -88 + taper, z],
                    [side * 14 + 7 - taper, -77, z],
                    if z % 6 == 0 { t.trim } else { SHALE },
                );
            }
        }
        b.slab([-17, -88, 15], [17, -79, 18], t.trim);
        b.slab([-19, -89, 19], [19, -78, 20], t.wall);
        for (x, y) in [(-7, -85), (7, -85)] {
            b.slab([x - 1, y - 1, 1], [x + 1, y + 1, 9], t.trim);
            b.put(x, y, 10, t.accent);
        }
    }
}

fn northpass(b: &mut Builder<'_>) {
    let r = Roads::new(
        6,
        PASS,
        &[(PASS[2], [-51, -2, 6]), ([-51, -2, 6], [-25, 17, 8])],
    );
    let [w, h] = extent(6);
    for x in -w..=w {
        for y in -h..=h {
            let (d, z) = r.nearest(x, y);
            let shoulder = (d.sqrt() - 13.).max(0.);
            let rim = (w - x.abs()).min(h - y.abs()).max(0);
            let bump = relief(x, y);
            let height = (shoulder * 1.27 + bump as f32 * (shoulder / 6.).min(1.))
                .max(0.)
                .min((rim * 3) as f32);
            let snowtop = if shoulder < 3. {
                SNOW
            } else if (x * 2 + y * 3 + bump).rem_euclid(19) > 3 {
                SNOW
            } else {
                [161, 170, 178, 1]
            };
            let surface = z + (height * 0.25).floor() as i32 * 4;
            stand(
                b,
                x,
                y,
                surface,
                if d < 29. {
                    shade(b.t.trim, bump as i16)
                } else {
                    snowtop
                },
            );
            if height > 5. {
                b.put(x, y, surface - 2, STONE);
            }
        }
    }
    // Rock cutting, snow fences and avalanche galleries. The last shelter doubles as a gate.
    for (x, y, z) in [
        (-32, -42, 4),
        (-17, -11, 7),
        (20, 13, 10),
        (8, 40, 13),
        (2, 73, 16),
    ] {
        for s in [-1, 1] {
            b.slab(
                [x + s * 10 - 1, y - 1, z],
                [x + s * 10 + 1, y + 1, z + 13],
                TIMBER,
            );
            b.beam([x + s * 10, y, z + 7], [x + s * 5, y, z + 13], 1, TIMBER);
        }
        b.slab([x - 12, y - 2, z + 13], [x + 12, y + 2, z + 14], TIMBER);
        b.slab([x - 12, y - 2, z + 15], [x + 12, y + 2, z + 15], SNOW);
    }
    // A side spur terminates at a cairn above the cut.
    for level in 0..4 {
        let k = 4 - level;
        b.slab(
            [-25 - k, 17 - k, 8 + 2 * level],
            [-25 + k, 17 + k, 9 + 2 * level],
            STONE,
        );
    }
    b.flag(18, 84, 17, 18);
}

/// A longhouse seen broadside. Pairs of timber crucks rise over the whole feasting hall;
/// the roof has a working smoke opening above the central hearth.
fn longhouse(
    b: &mut Builder<'_>,
    cx: i32,
    cy: i32,
    half: i32,
    width: i32,
    base: i32,
    open_side: bool,
) {
    for x in -half - 2..=half + 2 {
        for y in -width - 2..=width + 2 {
            let rise = 8 + width + 2 - y.abs();
            let sidewall = y.abs() == width && x.abs() <= half;
            let gable = x.abs() == half && y.abs() <= width;
            if sidewall || gable {
                let top = if sidewall { 9 } else { rise - 1 };
                for z in 1..=top {
                    let entrance = (gable && y.abs() <= 6)
                        || (open_side && sidewall && (x.abs() <= 6 || (x - half + 7).abs() <= 6));
                    if entrance && z <= 9 {
                        continue;
                    }
                    b.put(
                        cx + x,
                        cy + y,
                        base + z,
                        if x.rem_euclid(10) == 0 || z == 8 {
                            TIMBER
                        } else {
                            shade(b.t.wall, ((z % 3) * 5) as i16)
                        },
                    );
                }
            }
            if !(x.abs() < 8 && y.abs() < 3) {
                b.put(
                    cx + x,
                    cy + y,
                    base + rise,
                    if x.rem_euclid(10) == 0 {
                        TIMBER
                    } else {
                        shade(SNOW, (x % 3) as i16 * 3)
                    },
                );
            }
        }
    }
    for x in (-half + 6..half).step_by(12) {
        for s in [-1, 1] {
            b.beam(
                [cx + x, cy + s * (width - 1), base + 5],
                [cx + x, cy + s * 2, base + width + 7],
                1,
                TIMBER,
            );
        }
    }
    for x in [-half - 1, half + 1] {
        b.beam(
            [cx + x, cy, base + width + 9],
            [cx + x + x.signum() * 5, cy, base + width + 13],
            1,
            TIMBER,
        );
    }
}

fn frostwolf(b: &mut Builder<'_>) {
    let roads = Roads::new(
        7,
        HALL,
        &[
            (HALL[1], [-60, -46, 0]),
            (HALL[0], [27, -55, 0]),
            ([27, -55, 0], [42, -14, 1]),
            ([42, -14, 1], HALL[6]),
        ],
    );
    // Set each building on a plinth; keep the path climbing gradually through it.
    for (cx, cy, w, h, base) in [
        (-33, -26, 15, 7, 0),
        (20, -47, 12, 7, 0),
        (1, 17, 55, 13, 3),
        (60, 52, 19, 12, 8),
    ] {
        for x in cx - w..=cx + w {
            for y in cy - h..=cy + h {
                let (d, z) = roads.nearest(x, y);
                stand(b, x, y, if d < 110. { z } else { base }, b.t.trim);
            }
        }
    }
    road_floor(b, 7, HALL, &roads, b.t.trim);
    // Winter camp, skin-drying racks and side barns lead to one large timber interior.
    longhouse(b, -33, -26, 15, 7, 0, true);
    longhouse(b, 20, -47, 12, 7, 0, true);
    longhouse(b, 1, 17, 55, 13, 3, true);
    longhouse(b, 60, 52, 19, 12, 8, true);
    // Timber platforms and side steps connect to the raised dais even outside the road.
    // Long central benches face the low fire trench under the smoke hole.
    for s in [-1, 1] {
        for shift in [-35, -9, 26] {
            b.slab([shift, s * 9 + 17, 4], [shift + 16, s * 9 + 19, 5], TIMBER);
        }
        b.slab([s * 5, 20, 4], [s * 5, 25, 5], STONE);
    }
    b.slab([-3, 22, 4], [4, 24, 4], b.t.accent);
    b.put(0, 24, 5, b.t.light);
    for (x, y) in [(-70, -37), (-72, -12), (37, -32)] {
        b.beam([x - 3, y, 1], [x, y, 8], 1, TIMBER);
        b.beam([x + 3, y + 5, 1], [x, y + 5, 8], 1, TIMBER);
        b.slab([x, y, 8], [x, y + 5, 8], TIMBER);
        b.slab([x, y + 1, 4], [x, y + 4, 7], [155, 142, 124, 1]);
    }
}

fn ice_spire(b: &mut Builder<'_>, x: i32, y: i32, r: i32, height: i32) {
    for dx in -r..=r {
        for dy in -r..=r {
            let distance = dx.abs().max(dy.abs()) + (dx.abs().min(dy.abs()) / 2);
            if distance > r {
                continue;
            }
            let top = height * (r + 1 - distance) / (r + 1);
            b.slab(
                [x + dx, y + dy, 1],
                [x + dx, y + dy, top],
                shade(ICE, (dx - dy) as i16),
            );
            b.put(x + dx, y + dy, top, SNOW);
        }
    }
}
fn wintercrown(b: &mut Builder<'_>, variant: usize) {
    let stations = rooms(8, variant);
    let t = b.t;
    let [w, h] = extent(8);
    let shortcuts = match variant {
        0 => vec![(stations[4], stations[12]), (stations[8], stations[12])],
        1 => vec![
            (stations[1], stations[4]),
            (stations[3], stations[10]),
            (stations[7], stations[9]),
        ],
        _ => vec![
            (stations[2], stations[4]),
            (stations[6], stations[8]),
            (stations[8], stations[12]),
        ],
    };
    let roads = Roads::new(8, stations, &shortcuts);
    // A cracked glacier underlies a necklace of raised bastions. Isolated rock shelves
    // carry the courts, with real space under the masonry spans connecting them.
    for x in -w..=w {
        for y in -h..=h {
            let crack = (x * 3 / 2 + y + relief(x, y) * 2).rem_euclid(37) < 3;
            stand(
                b,
                x,
                y,
                0,
                if crack {
                    shade(ICE, -25)
                } else {
                    shade(ICE, relief(x, y) as i16)
                },
            );
            let (d, z) = roads.nearest(x, y);
            let terrace = stations.iter().enumerate().find(|(i, p)| {
                let dx = (x - p[0]).abs();
                let dy = (y - p[1]).abs();
                let radius = if *i == 12 {
                    19
                } else if i % 3 == 0 {
                    17
                } else {
                    13
                };
                dx.max(dy) + dx.min(dy) / 2 <= radius
            });
            if let Some((_, p)) = terrace {
                let floor = if d <= 36. { z } else { p[2] };
                stand(
                    b,
                    x,
                    y,
                    floor,
                    shade(t.trim, ((x + y).rem_euclid(11) - 5) as i16),
                );
                if floor > 3 {
                    b.put(x, y, floor - 2, t.accent);
                }
            } else if d <= 37. {
                b.put(x, y, z, if d < 23. { t.trim } else { t.accent });
                if z > 1 {
                    b.put(x, y, z - 1, t.wall);
                    if (x + 2 * y).div_euclid(17).rem_euclid(3) == 1 && d >= 19. {
                        b.slab([x, y, 1], [x, y, z], t.wall);
                    }
                }
            }
        }
    }
    // Broken wall arcs defend the shelf edges. Gaps follow the bridges rather than
    // compass directions; buttresses and blue glass pinnacles stand on the outside.
    for (i, &[cx, cy, z]) in stations.iter().enumerate() {
        let radius = if i == 12 {
            18i32
        } else if i % 3 == 0 {
            16
        } else {
            12
        };
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                let oct = dx.abs().max(dy.abs()) + dx.abs().min(dy.abs()) / 2;
                let x = cx + dx;
                let y = cy + dy;
                if !(radius - 1..=radius).contains(&oct)
                    || roads.nearest(x, y).0 < 72.
                    || (dx + 2 * dy + i as i32 * 7).rem_euclid(39) < 8
                {
                    continue;
                }
                let wall = if i == 12 { 13 } else { 5 };
                let merlon = i32::from((dx + dy).rem_euclid(6) < 3) * 2;
                b.slab([x, y, z + 1], [x, y, z + wall + merlon], t.wall);
                b.put(x, y, z + wall + merlon, SNOW);
            }
        }
        if i % 3 == 0 || i == 11 {
            let side = if i % 2 == 0 { -1 } else { 1 };
            let x = cx + side * (radius + 4);
            ice_spire(b, x, cy + 4, 4, 30 + z);
        }
    }
    if variant == 1 {
        // The ice road hangs between two long straight aqueducts and their tall end piers.
        for y in [-32, -12] {
            for x in -71..=77 {
                let z = 22 + (x + 71) / 14;
                b.slab([x, y, z], [x, y + 1, z + 1], t.trim);
                if (x as i32).rem_euclid(16) < 3 && roads.nearest(x, y).0 > 83. {
                    b.slab([x - 1, y - 1, 1], [x + 1, y + 2, z], t.wall);
                }
            }
        }
        for (x, y) in [(-78, -24), (82, -18)] {
            b.tower(x, y, 4, 38, Roof::Battlement);
        }
    } else if variant == 2 {
        // A notch between two separate enclosures leads from the low blue ward to
        // the high white one. Gates open wherever the authored road crosses the walls.
        for chain in [
            vec![
                [-24, -87],
                [48, -90],
                [92, -54],
                [84, 1],
                [25, 3],
                [-24, -33],
                [-24, -87],
            ],
            vec![
                [-85, -44],
                [-28, -40],
                [1, 7],
                [57, 17],
                [51, 79],
                [-37, 95],
                [-85, 56],
                [-85, -44],
            ],
        ] {
            for path in chain.windows(2) {
                curtain(b, &roads, path[0], path[1], 28, t.wall, SNOW);
            }
        }
    }
    // A roofless audience chamber crowns the highest shelf. Two arches frame the throne.
    let [x, y, z] = stations[12];
    for offset in [-11, 11] {
        for side in [-1, 1] {
            b.slab(
                [x + side * 12 - 1, y + offset - 1, z],
                [x + side * 12 + 1, y + offset + 1, z + 16],
                t.accent,
            );
            b.beam(
                [x + side * 12, y + offset, z + 16],
                [x, y + offset, z + 24],
                1,
                t.trim,
            );
        }
    }
    // Successive tiers of a broken ice crown rise behind the open-air throne.
    for (dx, dy, height) in [
        (-16, 9, 28),
        (-11, 17, 34),
        (-5, 20, 39),
        (2, 21, 43),
        (8, 19, 39),
        (14, 15, 32),
        (18, 9, 29),
    ] {
        b.slab(
            [x + dx - 2, y + dy - 2, z],
            [x + dx + 2, y + dy + 2, z + height - 9],
            t.accent,
        );
        for k in 0..9 {
            let w = if k < 3 {
                2
            } else if k < 6 {
                1
            } else {
                0
            };
            b.slab(
                [x + dx - w, y + dy - w, z + height - 8 + k],
                [x + dx + w, y + dy + w, z + height - 8 + k],
                ICE,
            );
        }
    }
    for (x, y, r, h) in [
        (-95, -7, 6, 39),
        (-7, 48, 5, 27),
        (78, -29, 7, 44),
        (12, -47, 5, 30),
        (-90, 87, 6, 46),
        (52, 92, 7, 55),
    ] {
        ice_spire(b, x, y, r, h);
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize, variant: usize) {
    match site {
        3 if variant == 0 => oasis(b),
        3 => oasis_wings(b, variant),
        4 => tombs(b, false, variant),
        5 => tombs(b, true, variant),
        6 if variant == 0 => northpass(b),
        6 => mountain_fort(b, variant),
        7 if variant == 0 => frostwolf(b),
        7 => winter_halls(b, variant),
        8 => wintercrown(b, variant),
        _ => unreachable!(),
    }
    stage_encounters(b, site, variant);
}

/// Reserve level fighting floors while retaining occupied upper storeys, crypt roofs and
/// gallery headroom. Approach screens flank the two outer packs without cutting off a door.
fn stage_encounters(b: &mut Builder<'_>, site: usize, variant: usize) {
    let stations = rooms(site, variant);
    for (i, &[cx, cy, z]) in stations.iter().enumerate() {
        let boss = i + 1 == stations.len();
        let r = if boss { 7 } else { 9 };
        for dx in -r..=r {
            for dy in -r..=if boss { 7 } else { 11 } {
                let x = cx + dx;
                let y = cy + dy;
                let existing = b.zone.block(b.x + x, b.y + y, b.floor + z);
                let cap = if matches!(existing[3] & 31, 0 | 2) {
                    b.t.trim
                } else {
                    existing
                };
                b.put(x, y, z, cap);
                for dz in 1..=7 {
                    b.put(x, y, z + dz, crate::zone::AIR_BLOCK);
                }
            }
        }
        if !boss && i % 3 != 1 {
            let side = if i % 2 == 0 { -1 } else { 1 };
            let x = cx + side * 11;
            let y = cy - 10;
            let (material, h) = match site {
                3 => (b.t.wall, 5),
                4 | 5 => (SHALE, 6),
                6 => (STONE, 6),
                7 => (TIMBER, 5),
                _ => (ICE, 6),
            };
            b.slab([x - 2, y - 1, z + 1], [x + 2, y + 1, z + h], material);
            b.slab(
                [x - 3, y - 1, z + h + 1],
                [x + 3, y + 1, z + h + 1],
                b.t.trim,
            );
        }
    }
}

/// A wall can be crossed only where an authored route meets it. The lintel and cap
/// remain over each opening, making onward passages visible from the room.
fn curtain(
    b: &mut Builder<'_>,
    r: &Roads,
    a: [i32; 2],
    end: [i32; 2],
    height: i32,
    base: Block,
    cap: Block,
) {
    let [dx, dy] = [end[0] - a[0], end[1] - a[1]];
    let length = dx.abs().max(dy.abs()).max(1);
    for i in 0..=length {
        let (x, y) = (a[0] + dx * i / length, a[1] + dy * i / length);
        let (d, z) = r.nearest(x, y);
        let bottom = if d < 64. { z + 10 } else { 1 };
        if bottom < height {
            b.slab([x - 1, y - 1, bottom], [x + 1, y + 1, height], base);
        }
        b.slab(
            [x - 1, y - 1, height.max(bottom)],
            [x + 1, y + 1, height.max(bottom)],
            cap,
        );
    }
}
fn oasis_wings(b: &mut Builder<'_>, variant: usize) {
    let stations = rooms(3, variant);
    let branches = if variant == 1 {
        vec![
            (stations[2], stations[7]),
            (stations[7], stations[5]),
            (stations[0], stations[7]),
        ]
    } else {
        vec![
            (stations[1], stations[3]),
            (stations[3], stations[7]),
            (stations[3], stations[5]),
        ]
    };
    let roads = Roads::new(3, stations, &branches);
    let t = b.t;
    if variant == 1 {
        // Raised irrigation flumes feed four fruit plots either side of a mosaic walk.
        for cx in [-25, 25] {
            for cy in [-23, 23] {
                for dx in -17i32..=17 {
                    for dy in -11i32..=11 {
                        let block = if dx.abs() == 17 || dy.abs() == 11 {
                            t.trim
                        } else if dx.abs() > 14 || dy.abs() > 8 {
                            crate::zone::WATER_BLOCK
                        } else {
                            [125, 150 + (dx + dy).rem_euclid(8) as u8, 69, 1]
                        };
                        b.put(cx + dx, cy + dy, 0, block);
                    }
                }
                for offs in [-7, 7] {
                    b.palm(cx + offs, cy);
                }
            }
        }
        for x in -79..=79 {
            for z in [12, 13] {
                b.slab([x, 57, z], [x, 60, z], t.wall);
            }
            b.put(x, 58, 14, crate::zone::WATER_BLOCK);
            if x.rem_euclid(16) <= 2 {
                b.slab([x, 57, 1], [x, 60, 12], t.wall);
            }
        }
        for (x, y) in [(-72, -28), (-70, 22), (66, -30), (64, 18)] {
            courtyard_house(b, x, y, 7, 9, 11, &roads);
        }
        for x in [-13, 13] {
            b.tower(x, -9, 3, 16, Roof::Gable);
        }
    } else {
        // A defensible trading lodge has three adjoining yards; the west one is a camel
        // stable with open stalls. Every flight to the next court passes through an arcade.
        for (a, z) in [
            ([-72, -61], [70, -61]),
            ([70, -61], [70, 57]),
            ([70, 57], [-72, 57]),
            ([-72, 57], [-72, -61]),
            ([-11, -61], [-11, 23]),
            ([-72, 23], [70, 23]),
            ([5, -46], [70, -46]),
        ] {
            curtain(b, &roads, a, z, 14, t.wall, t.trim);
        }
        for x in [-61, -43, -25, -3, 18, 40, 60] {
            for y in [-58, 54] {
                b.slab([x - 3, y - 3, 13], [x + 3, y + 3, 15], t.trim);
                b.slab([x - 2, y - 2, 16], [x + 2, y + 2, 17], t.accent);
            }
        }
        for y in [-41, -21, -1, 38] {
            for side in [-1, 1] {
                let x = side * 63;
                awning(
                    b,
                    x,
                    y,
                    6,
                    6,
                    if side < 0 { [165, 84, 49, 1] } else { t.accent },
                );
            }
        }
        for (x, y) in [(-57, 46), (33, -58), (40, 48), (10, -33)] {
            b.palm(x, y);
        }
        for x in -8..=8 {
            for y in -7..=7 {
                if 49 * x * x + 64 * y * y <= 64 * 49 {
                    b.put(x, 8 + y, 0, crate::zone::WATER_BLOCK);
                }
            }
        }
    }
    road_floor(b, 3, stations, &roads, SAND);
}
fn mountain_fort(b: &mut Builder<'_>, variant: usize) {
    let stations = rooms(6, variant);
    let branches = if variant == 1 {
        vec![(stations[2], [4, -2, 8]), ([4, -2, 8], stations[4])]
    } else {
        vec![
            (stations[1], [16, -52, 1]),
            ([16, -52, 1], stations[4]),
            (stations[4], stations[6]),
        ]
    };
    let roads = Roads::new(6, stations, &branches);
    let [w, h] = extent(6);
    let t = b.t;
    if variant == 1 {
        // The old glacier road has broken into terraces with braided meltwater between
        // them. Three wooden spans carry foot traffic across the exposed bedrock.
        for x in -w..=w {
            for y in -h..=h {
                let (d, z) = roads.nearest(x, y);
                let shelf = stations
                    .iter()
                    .find(|p| (x - p[0]).abs() + ((y - p[1]).abs() * 2 / 3) < 18);
                let gorge = (y + 4 + (x as f32 * 0.051).sin().mul_add(16., 0.) as i32).abs() < 12
                    || (y - 56 + x / 3).abs() < 7;
                if let Some(p) = shelf {
                    stand(b, x, y, if d < 56. { z } else { p[2] }, SNOW);
                } else if gorge {
                    stand(b, x, y, 0, shade(ICE, relief(x, y) as i16));
                    if d < 43. {
                        b.put(
                            x,
                            y,
                            z,
                            shade(TIMBER, if (x + y) % 3 == 0 { 21 } else { 8 }),
                        );
                        if d > 26. && (y + x).rem_euclid(7) == 0 {
                            b.slab([x, y, 1], [x, y, z + 2], TIMBER);
                        }
                    }
                } else {
                    let rim = (w - x.abs()).min(h - y.abs());
                    let rise = ((d.sqrt() - 10.).max(0.) * 0.64)
                        .min(28.)
                        .min((rim * 3) as f32);
                    let top = z + rise as i32;
                    stand(b, x, y, top, if d < 37. { t.trim } else { SNOW });
                    if top > 5 && d > 80. {
                        b.put(x, y, top - 2, ICE);
                    }
                }
            }
        }
        for (x, y, r, h) in [
            (-52, -55, 5, 36),
            (49, -11, 7, 51),
            (-58, 30, 6, 41),
            (-40, 62, 7, 46),
            (43, 83, 5, 44),
        ] {
            ice_spire(b, x, y, r, h);
        }
        b.flag(13, 81, 19, 14);
    } else {
        // Stockades divide a long supply road into individually defensible yards;
        // guards can be approached from either bank of the parallel eastern track.
        for x in -w..=w {
            for y in -h..=h {
                let (d, z) = roads.nearest(x, y);
                let top = if d < 120. {
                    z
                } else {
                    z + ((x + 31).abs() / 15).min(6)
                };
                stand(
                    b,
                    x,
                    y,
                    top,
                    if d < 36. {
                        t.wall
                    } else {
                        shade(SNOW, relief(x, y) as i16)
                    },
                );
            }
        }
        for (a, end) in [
            ([-53, -68], [9, -68]),
            ([-52, -68], [-52, 31]),
            ([-52, 31], [9, 31]),
            ([9, 31], [9, -68]),
            ([-52, -38], [9, -38]),
            ([0, 3], [52, 3]),
            ([52, 3], [52, 91]),
            ([52, 91], [9, 91]),
            ([9, 91], [9, 32]),
        ] {
            curtain(b, &roads, a, end, 16, TIMBER, SNOW);
        }
        for (x, y) in [(-52, -65), (-52, 29), (51, 5), (51, 88)] {
            b.tower(x, y, 4, 20, Roof::Gable);
        }
    }
}
fn winter_halls(b: &mut Builder<'_>, variant: usize) {
    let p = rooms(7, variant);
    let t = b.t;
    let branches = if variant == 1 {
        vec![(p[2], p[7]), (p[1], p[8])]
    } else {
        vec![(p[1], p[3]), (p[5], p[7])]
    };
    let roads = Roads::new(7, p, &branches);
    if variant == 1 {
        // Parallel north/south lodges face one another across a judging ring and a
        // covered transverse walk. Their ridge beams run along the length of the village.
        for cx in [-40, 38] {
            for x in -16i32..=16 {
                for y in -57i32..=57 {
                    let wall = x.abs() == 14 || y.abs() == 54;
                    if wall {
                        let (d, _) = roads.nearest(cx + x, y);
                        let bottom = if d < 74. { 10 } else { 1 };
                        b.slab([cx + x, y, bottom], [cx + x, y, 11], TIMBER);
                    }
                    if !(x.abs() < 3 && y.abs() < 9) {
                        b.put(
                            cx + x,
                            y,
                            12 + 16 - x.abs(),
                            if y.rem_euclid(13) == 0 { TIMBER } else { SNOW },
                        );
                    }
                }
            }
            for side in [-1, 1] {
                b.beam([cx, side * 55, 28], [cx, side * 62, 35], 1, TIMBER);
            }
        }
        for x in -23..=22 {
            b.slab([x, -7, 12], [x, -1, 13], TIMBER);
            if x % 10 == 0 {
                for y in [-7, -1] {
                    b.slab([x, y, 1], [x, y, 11], TIMBER);
                }
            }
        }
        for x in [-18, 18] {
            torch(b, x, 22, 0);
        }
    } else {
        // The ruined mead hall has lost most of the southern roof; the route weaves
        // between surviving hearth walls into the new hall beyond the scorched yard.
        for x in -72..=67 {
            for y in -29..=9 {
                let (d, _) = roads.nearest(x, y);
                if (y == -29 || y == 9 || x == -72 || x == 67) && d > 72. {
                    let h = (12 + relief(x, y)).max(4);
                    b.slab([x, y, 1], [x, y, h], shade(TIMBER, -24));
                }
                if x.rem_euclid(23) < 2 && x < 29 {
                    let z = 14 + (18 - (y + 10).abs()).max(0);
                    b.put(x, y, z, shade(TIMBER, -28));
                    if x < -23 && y < -16 {
                        b.put(x, y, z + 1, SNOW);
                    }
                }
            }
        }
        for (x, y) in [(-43, -17), (4, -17), (39, -17)] {
            b.slab([x - 4, y - 2, 1], [x + 4, y + 2, 3], STONE);
        }
        longhouse(b, -23, 45, 48, 12, 4, true);
        for side in [-1, 1] {
            b.flag(24, 45 + side * 10, 4, 13);
        }
    }
    road_floor(b, 7, p, &roads, t.trim);
}
