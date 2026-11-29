//! Alternate Grasslands landmarks. Each watch is an introduction, the forts occupy
//! working timber sites, and the two castles use an island and a hill for their defenses.
use super::{Block, Builder, Roof, shade};
mod fourth;
type Point = [i32; 3];
const TIMBER: Block = [108, 76, 48, 1];
const PLANK: Block = [160, 121, 77, 1];
const PINE: Block = [55, 102, 62, 1];
const STONE: Block = [137, 141, 144, 1];
const MORTAR: Block = [171, 169, 155, 1];
const CLAY: Block = [143, 93, 56, 1];
const GRASS: Block = [103, 141, 75, 1];

const SIGNAL: &[Point] = &[[0, -69, 0], [-45, -25, 7], [0, 22, 13], [42, 64, 18]];
const FORD: &[Point] = &[[0, -69, 0], [-52, -27, 1], [1, 15, 3], [32, 66, 4]];
// Logging streets circle a communal green. Four roads reach the green directly.
const TIMBER_VILLAGE: &[Point] = &[
    [0, -76, 0],
    [-50, -45, 0],
    [-73, 6, 0],
    [-44, 57, 0],
    [5, 80, 0],
    [63, 48, 0],
    [76, -4, 0],
    [-4, -11, 0], // Two retinue posts between the market awnings and the chief.
    [0, 0, 0],
];
const QUARRY: &[Point] = &[
    [0, -84, 0],
    [49, -78, -3],
    [79, -26, -7],
    [73, 27, -10],
    [23, 72, -13],
    [-34, 68, -17],
    [-75, 17, -19],
    [-54, -40, -23],
    [0, 2, -23],
];
// Six islands, joined by five bridges. The island ranges also define the actual shoreline.
const ISLANDS: &[Point] = &[
    [0, -89, 3],
    [-77, -89, 4],
    [-77, -35, 4],
    [-77, 30, 5],
    [-77, 84, 5],
    [-7, 84, 6],
    [71, 84, 6],
    [71, 17, 6],
    [1, 17, 7],
    [1, -39, 7],
];
const ISLAND_WARDS: [(usize, usize); 6] = [(0, 0), (1, 2), (3, 4), (5, 5), (6, 7), (8, 9)];
const HEIGHTS: &[Point] = &[
    [0, -87, 0],
    [56, -83, 4],
    [85, -31, 7],
    [39, -22, 10],
    [-11, -33, 12],
    [-66, -47, 15],
    [-75, 9, 18],
    [-59, 70, 22],
    [0, 75, 26],
    [42, 25, 30],
];

pub(super) fn rooms(site: usize, variant: usize) -> &'static [Point] {
    match (site, variant) {
        (0, 1) => SIGNAL,
        (0, 2) => FORD,
        (0, 3) => fourth::MILL,
        (1, 1) => TIMBER_VILLAGE,
        (1, 2) => QUARRY,
        (1, 3) => fourth::WORKS,
        (2, 1) => ISLANDS,
        (2, 2) => HEIGHTS,
        (2, 3) => fourth::ABBEY,
        _ => unreachable!("unknown Grasslands design"),
    }
}

/// Castles have enclosed halls and courtyards. In the forest and quarry, only
/// roofed guardhouses and stores need walls around the fighting area.
pub(super) fn enclosed(site: usize, variant: usize, room: usize) -> bool {
    match (site, variant) {
        (0, _) => matches!(room, 1 | 3),
        (1, 0) => !matches!(room, 2 | 4 | 7),
        (1, 1) => false, // Streets, yards and a central green.
        (1, 2) => matches!(room, 0 | 7 | 8),
        (1, 3) => matches!(room, 1 | 4 | 6 | 8),
        (2, _) => true,
        _ => unreachable!("unknown Grasslands design"),
    }
}

pub(super) fn open_ward(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    [cx, cy, z]: Point,
    [rx, ry]: [i32; 2],
) {
    if (site, variant) == (1, 2) {
        // Exposed strata and a heap of loose blocks at the uphill edge. The
        // flat haulage floor between the quarry faces stays entirely open.
        let side = if room % 2 == 0 { 1 } else { -1 };
        for k in 0..8 {
            let (x, y) = (cx + side * (rx - 1), cy + ry - 3 - k);
            b.slab(
                [x - 1, y, z + 1],
                [x + 1, y, z + 2 + k / 3],
                shade(STONE, (k % 3 - 1) as i16 * 5),
            );
            b.put(x + side, y, z + 3 + k / 3, CLAY);
        }
        let (x, y) = (cx - side * (rx - 4), cy - ry + 4);
        b.slab([x - 2, y - 1, z + 1], [x + 2, y + 1, z + 2], STONE);
        b.slab([x, y, z + 3], [x + 1, y + 1, z + 3], MORTAR);
    } else {
        // A timber rail at two corners marks a watch platform or stock yard.
        // Keep the approach, the opposite edges and the view into the woods free.
        for side in [-1, 1] {
            let x = cx + side * (rx - 1);
            let y = cy + side * (ry - 1);
            let toward_middle = y - side * 6;
            b.slab([x, y, z + 1], [x, y, z + 5], TIMBER);
            b.slab([x, toward_middle, z + 1], [x, toward_middle, z + 4], TIMBER);
            b.slab(
                [x, y.min(toward_middle), z + 3],
                [x, y.max(toward_middle), z + 3],
                PLANK,
            );
            if side == 1 {
                b.put(x, y, z + 6, b.t.light);
            }
        }
    }
}

pub(super) fn extent(site: usize, variant: usize) -> [i32; 2] {
    match (site, variant) {
        (0, 1) => [70, 93],
        (0, 2) => [75, 94],
        (0, 3) => [74, 92],
        (1, 1) => [105, 109],
        (1, 2) => [104, 110],
        (1, 3) => [112, 109],
        (2, 1) => [117, 118],
        (2, 2) => [116, 116],
        (2, 3) => [118, 118],
        _ => unreachable!("unknown Grasslands design"),
    }
}

fn line(a: Point, b: Point, x: i32, y: i32) -> (f32, i32) {
    let (vx, vy) = ((b[0] - a[0]) as f32, (b[1] - a[1]) as f32);
    let len = (vx * vx + vy * vy).sqrt().max(1.);
    let along = (((x - a[0]) as f32 * vx + (y - a[1]) as f32 * vy) / len).clamp(0., len);
    let frac = along / len;
    // Interpolate between the two flat muster squares, including diagonal approaches.
    let square_distance = |p: Point| ((x - p[0]).abs().max((y - p[1]).abs()) - 9).max(0) as f32;
    let (da, db) = (square_distance(a), square_distance(b));
    let rise = if da + db > 0. { da / (da + db) } else { frac };
    let dist = ((x - a[0]) as f32 - frac * vx).powi(2) + ((y - a[1]) as f32 - frac * vy).powi(2);
    (dist, a[2] + ((b[2] - a[2]) as f32 * rise).round() as i32)
}

fn ribbon(b: &mut Builder<'_>, a: Point, c: Point, r: i32, material: Block, deck: bool) {
    for y in a[1].min(c[1]) - r..=a[1].max(c[1]) + r {
        for x in a[0].min(c[0]) - r..=a[0].max(c[0]) + r {
            let (dist, z) = line(a, c, x, y);
            if dist > (r * r) as f32 {
                continue;
            }
            let color = shade(material, if (x + y).rem_euclid(6) == 0 { -12 } else { 0 });
            if deck {
                b.put(x, y, z, color);
                if dist >= ((r - 1) * (r - 1)) as f32 && (x % 8 == 0 || y % 8 == 0) {
                    let bottom = b.zone.column(b.x + x, b.y + y).height - b.floor;
                    b.slab([x, y, bottom.max(-16)], [x, y, z - 1], TIMBER);
                }
            } else {
                b.grade(x, y, b.floor + z, color);
            }
        }
    }
}

fn landing(b: &mut Builder<'_>, [cx, cy, h]: Point, r: i32, mat: Block, deck: bool) {
    for x in -r..=r {
        for y in -r..=r {
            if x.abs() + y.abs() > r * 2 - 5 {
                continue;
            }
            let c = shade(mat, if x % 5 == 0 { -8 } else { 0 });
            if deck {
                b.put(cx + x, cy + y, h, c);
                if x.abs() == r - 3 && y.abs() == r - 3 {
                    let col = b.zone.column(b.x + cx + x, b.y + cy + y);
                    let ground = col.height + (col.blocks.len() as i32) - 1 - b.floor;
                    b.slab(
                        [cx + x, cy + y, ground.min(h - 15)],
                        [cx + x, cy + y, h - 1],
                        TIMBER,
                    );
                }
            } else {
                b.grade(cx + x, cy + y, b.floor + h, c);
            }
        }
    }
}

fn path(b: &mut Builder<'_>, points: &[Point], extent: [i32; 2], mat: Block, deck: bool) {
    let mut last = [0, -extent[1], 0];
    for &p in points {
        ribbon(b, last, p, 5, mat, deck);
        last = p;
    }
    for (i, &p) in points.iter().enumerate() {
        landing(b, p, if i + 1 == points.len() { 15 } else { 11 }, mat, deck);
    }
}

fn fir(b: &mut Builder<'_>, x: i32, y: i32, z: i32, h: i32) {
    b.slab([x - 1, y - 1, z], [x + 1, y + 1, z + h - 1], TIMBER);
    for j in 0..3 {
        let radius: i32 = 8 - j * 2;
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                let r = dx.abs().max(dy.abs());
                if dx.abs() + dy.abs() > radius + radius / 2 {
                    continue;
                }
                let top = z + h - 11 + j * 5 + (radius - r);
                b.slab(
                    [x + dx, y + dy, top - 2],
                    [x + dx, y + dy, top],
                    shade(PINE, ((dx + dy).rem_euclid(4) * 2 - j * 3) as i16),
                );
            }
        }
    }
}

/// Keep copses along the perimeter of forest compounds after their courtyards
/// have been graded. Never put a trunk on a hall, an approach, or a fort roof.
pub(super) fn woodland_fringe(b: &mut Builder<'_>, slot: usize, variant: usize) {
    let woods: &[(i32, i32, i32)] = if slot == 0 {
        &[
            (-59, -53, 26),
            (-48, -76, 32),
            (-53, 45, 24),
            (49, -43, 28),
            (50, 2, 25),
            (3, 78, 30),
        ]
    } else {
        &[
            (-94, -56, 29),
            (-92, -32, 27),
            (-91, 1, 32),
            (-93, 45, 28),
            (-37, 91, 23),
            (-13, 93, 30),
            (35, 93, 33),
            (89, 39, 27),
            (92, 15, 29),
            (91, -46, 27),
            (79, -92, 31),
            (39, -93, 26),
            (-37, -93, 30),
        ]
    };
    let count = super::room_count(0, slot);
    let mut route = Vec::with_capacity(count + 1);
    route.push([0, -super::footprint(0, slot, variant)[1], 0]);
    route.extend((0..count).map(|i| super::station(0, slot, variant, i)));
    for &(x, y, h) in woods {
        if route[1..]
            .iter()
            .any(|p| (x - p[0]).abs().max((y - p[1]).abs()) < 29)
            || route.windows(2).any(|w| line(w[0], w[1], x, y).0 < 100.0)
        {
            continue;
        }
        let z = super::surface(b.zone, b.x + x, b.y + y) - b.floor;
        if (-2..=8).contains(&z) && b.zone.block(b.x + x, b.y + y, b.floor + z)[3] & 31 != 2 {
            fir(b, x, y, z, h);
        }
    }
}

fn timber_pavilion(b: &mut Builder<'_>, p: Point, r: i32, h: i32) {
    let [x, y, z] = p;
    b.level_lot([x, y], [r + 2, r + 2]);
    for dx in [-r, r] {
        for dy in [-r, r] {
            b.slab(
                [x + dx - 1, y + dy - 1, z],
                [x + dx + 1, y + dy + 1, z + h],
                TIMBER,
            );
        }
    }
    for dx in -r - 2..=r + 2 {
        for dy in -r - 2..=r + 2 {
            let top = z + h + 1 + (r + 2 - dx.abs());
            b.slab(
                [x + dx, y + dy, top - 1],
                [x + dx, y + dy, top],
                shade(PINE, ((dx + dy).rem_euclid(4) * 3) as i16),
            );
        }
    }
}
fn signal(b: &mut Builder<'_>) {
    for (x, y, h) in [
        (-37, -23, 27),
        (-35, 24, 32),
        (10, 1, 28),
        (31, -17, 24),
        (-4, 37, 37),
    ] {
        fir(b, x, y, 0, h);
    }
    path(b, SIGNAL, extent(0, 1), PLANK, true);
    for &p in &SIGNAL[1..3] {
        timber_pavilion(b, p, 17, 14);
    }
    // The lookout is visible above the gatehouse of the upper platform.
    timber_pavilion(b, SIGNAL[3], 18, 31);
}
fn stream(y: i32) -> i32 {
    (5. + 13. * (y as f32 * 0.042).sin()) as i32
}
fn ford(b: &mut Builder<'_>) {
    for y in -86..=85 {
        let cx = stream(y);
        if (y + 86) % 10 == 0 {
            b.level_water([stream(y + 4), y + 4], [12, 5]);
        }
        for dx in -9i32..=9 {
            b.grade(
                cx + dx,
                y,
                b.floor - 1,
                if dx.abs() <= 7 {
                    crate::zone::WATER_BLOCK
                } else {
                    STONE
                },
            );
        }
    }
    for (x, y, h) in [(-33, 9, 24), (-20, 30, 23), (21, -42, 19), (38, 23, 29)] {
        fir(b, x, y, 0, h);
    }
    path(b, FORD, extent(0, 2), PLANK, true);
    // One roofed river crossing links two open courtyards. Side rails follow the ford.
    timber_pavilion(b, [-22, -3, 2], 9, 12);
    for &(x, y) in &[(-27, -39), (24, 35)] {
        b.tower(x, y, 6, 23, Roof::Gable);
    }
}
fn palisade(b: &mut Builder<'_>, a: Point, c: Point) {
    let n = (c[0] - a[0]).abs().max((c[1] - a[1]).abs()).max(1);
    for s in (0..=n).step_by(2) {
        let x = a[0] + (c[0] - a[0]) * s / n;
        let y = a[1] + (c[1] - a[1]) * s / n;
        let z = a[2] + (c[2] - a[2]) * s / n;
        let h = 9 + (s + x).rem_euclid(4);
        b.slab([x - 1, y - 1, z], [x + 1, y + 1, z + h], TIMBER);
        b.put(x, y, z + h + 1, PLANK);
    }
}
/// Hewn-log cottages and a communal hall. The door, gable windows, bunk and
/// hearth are rotated together toward the lane serving that particular house.
fn cottage(b: &mut Builder<'_>, [cx, cy]: [i32; 2], [rx, ry]: [i32; 2], turn: i32, roof: Block) {
    let coord = |u: i32, v: i32| match turn {
        0 => (cx + u, cy + v),
        1 => (cx - v, cy + u),
        2 => (cx - u, cy - v),
        _ => (cx + v, cy - u),
    };
    let radius = if turn % 2 == 0 {
        [rx + 1, ry + 1]
    } else {
        [ry + 1, rx + 1]
    };
    b.level_lot([cx, cy], radius);
    let eaves = if rx >= 12 { 13 } else { 10 };
    for u in -rx - 1..=rx + 1 {
        for v in -ry - 1..=ry + 1 {
            let (x, y) = coord(u, v);
            let top = eaves + 1 + (rx + 1 - u.abs()) * 2 / 3;
            b.put(
                x,
                y,
                top,
                shade(roof, ((v.div_euclid(3) + u).rem_euclid(3) * 4) as i16),
            );
            if u.abs() > rx || v.abs() > ry {
                continue;
            }
            b.put(
                x,
                y,
                0,
                shade(PLANK, if u.rem_euclid(5) == 0 { -15 } else { 0 }),
            );
            let side = u.abs() == rx;
            let end = v.abs() == ry;
            if !(side || end) {
                continue;
            }
            let wall_high = if end { top } else { eaves };
            for z in 1..=wall_high {
                if v == -ry && u.abs() <= 2 && z <= 7 {
                    continue;
                }
                if side && v.abs() <= 2 && (4..=7).contains(&z) {
                    continue;
                }
                let wood =
                    u.abs() == rx && v.abs() == ry || z % 4 == 1 || (v == -ry && u.abs() == 3);
                let mat = if wood {
                    TIMBER
                } else {
                    shade(CLAY, if z % 2 == 1 { 6 } else { 0 })
                };
                b.put(x, y, z, mat);
            }
        }
    }
    // A raised bunk and a chimney give the cottages usable interiors.
    for u in rx - 4..rx - 1 {
        for v in ry - 6..ry - 1 {
            let (x, y) = coord(u, v);
            b.slab([x, y, 1], [x, y, 2], if v == ry - 2 { PLANK } else { PINE });
        }
    }
    let (x, y) = coord(-rx + 2, ry - 3);
    b.slab([x - 1, y - 1, 1], [x + 1, y + 1, eaves + 6], STONE);
    let (x, y) = coord(0, -ry - 1);
    b.put(x, y, eaves, b.t.light);
    b.light_home([cx, cy, 0]);
}

fn timber_village(b: &mut Builder<'_>) {
    let [w, h] = extent(1, 1);
    let channel = |y: i32| -94 + (4. * (y as f32 * 0.05).sin()) as i32;
    for y in -h..=h {
        if (y + h) % 12 == 0 {
            b.level_water([channel(y + 5), y + 5], [8, 6]);
        }
        for dx in -6i32..=6 {
            let x = channel(y) + dx;
            let depth = if dx.abs() <= 4 { 3 } else { 6 - dx.abs() };
            b.grade(x, y, b.floor - depth, if depth == 0 { GRASS } else { CLAY });
            if depth > 1 {
                b.slab([x, y, 1 - depth], [x, y, -1], crate::zone::WATER_BLOCK);
            }
        }
    }

    // A ring lane connects work yards, cottages and the market. The four spokes
    // and the sawmill footbridge each lead to the chieftain without a detour.
    for lane in TIMBER_VILLAGE[..7].windows(2) {
        ribbon(b, lane[0], lane[1], 4, CLAY, false);
    }
    let crossroad = [48, -57, 0];
    ribbon(b, TIMBER_VILLAGE[6], crossroad, 4, CLAY, false);
    ribbon(b, crossroad, TIMBER_VILLAGE[0], 4, CLAY, false);
    for (outer, inner) in [
        ([0, -h, 0], [0, -76, 0]),
        ([0, h, 0], [5, 80, 0]),
        ([w, 0, 0], [76, -4, 0]),
        ([-82, 7, 0], [-73, 6, 0]),
    ] {
        ribbon(b, outer, inner, 4, CLAY, false);
        ribbon(b, inner, [0, 0, 0], 5, CLAY, false);
    }
    b.level_water([-93, 6], [12, 5]);
    ribbon(b, [-w, 6, 0], [-81, 6, 0], 4, PLANK, true);
    landing(b, [0, 0, 0], 17, STONE, false);

    let red = [130, 66, 48, 1];
    let straw = [175, 147, 86, 1];
    let green = [74, 95, 59, 1];
    for (at, half, face, roof) in [
        ([-27, -78], [7, 9], 1, straw),
        ([24, -80], [7, 9], 3, red),
        ([-72, -65], [8, 10], 1, green),
        ([-66, -20], [7, 10], 1, straw),
        ([-72, 33], [8, 8], 1, red),
        ([-66, 82], [8, 10], 1, green),
        ([31, 81], [8, 9], 3, straw),
        ([82, 68], [7, 9], 3, red),
        ([76, 19], [8, 8], 3, green),
        ([70, -33], [8, 9], 3, red),
        ([48, -86], [8, 9], 2, straw),
        ([-30, 27], [7, 8], 0, green),
    ] {
        cottage(b, at, half, face, roof);
    }
    // The chief's lodge overlooks the square. The chief meets intruders outside.
    cottage(b, [27, 23], [13, 10], 3, red);
    for x in [-18, 19] {
        timber_pavilion(b, [x, -19, 0], 5, 8);
        b.slab([x - 3, -22, 1], [x + 3, -20, 3], PLANK);
    }
    // The sawmill and its stock stand on the eastern bank of the brook.
    timber_pavilion(b, [-84, -18, 0], 6, 11);
    for k in 0..3 {
        b.slab([-88, -34 + k * 3, 1], [-76, -33 + k * 3, 2], TIMBER);
        b.put(-76, -33 + k * 3, 2, PLANK);
    }
    for x in [-11, 11] {
        b.slab([x - 1, -97, 0], [x + 1, -95, 13], TIMBER);
        b.flag(x, -96, 13, 7);
    }
    for (x, y, z) in [
        (-40, -96, 24),
        (-82, -85, 27),
        (87, 84, 29),
        (28, 98, 30),
        (-19, 84, 26),
        (85, -76, 29),
        (-86, 50, 25),
        (54, 86, 25),
    ] {
        fir(b, x, y, 0, z);
    }
}

fn quarry(b: &mut Builder<'_>) {
    for x in -88i32..=88 {
        for y in -84i32..=84 {
            let d = ((x as f32 / 82.).powi(2) + (y as f32 / 79.).powi(2)).sqrt();
            if d > 1.08 {
                continue;
            }
            let z = ((d * 5.).floor() as i32 - 5).min(0) * 5;
            let mat = if d < 0.40 {
                CLAY
            } else {
                shade(STONE, (z / 2) as i16)
            };
            b.grade(x, y, b.floor + z, mat);
        }
    }
    for (x, y, z) in [(48, -30, -4), (-57, 44, -6), (17, 46, -15)] {
        b.level_lot([x + 6, y - 2], [9, 5]);
        b.slab([x - 2, y - 2, z], [x + 2, y + 2, z + 23], TIMBER);
        b.beam([x, y, z + 17], [x + 14, y - 5, z + 23], 1, PLANK);
        b.slab([x + 14, y - 5, z + 8], [x + 14, y - 5, z + 22], TIMBER);
    }
    palisade(b, [-83, -68, 1], [-28, -80, 1]);
    palisade(b, [24, -82, 1], [71, -70, 1]);
    path(b, QUARRY, extent(1, 2), CLAY, false);
    // The open quarry has a wagon track linking two distant benches.
    ribbon(b, QUARRY[1], QUARRY[7], 3, PLANK, false);
    for &p in QUARRY {
        landing(b, p, if p == QUARRY[8] { 15 } else { 11 }, CLAY, false);
    }
}
fn stone_wall(b: &mut Builder<'_>, a: Point, c: Point, h: i32) {
    use crate::surface::Finish;
    let stone = Finish::Ashlar.apply(STONE);
    let coping = Finish::Ashlar.apply(MORTAR);
    let len = (c[0] - a[0]).abs().max((c[1] - a[1]).abs()).max(1);
    for j in 0..=len {
        let x = a[0] + (c[0] - a[0]) * j / len;
        let y = a[1] + (c[1] - a[1]) * j / len;
        let z = a[2] + (c[2] - a[2]) * j / len;
        b.slab([x - 1, y - 1, z], [x + 1, y + 1, z + h], stone);
        if j % 8 < 4 {
            b.slab([x - 1, y - 1, z + h + 1], [x + 1, y + 1, z + h + 3], coping);
        }
        // The stepped feet visibly anchor the curtain to its hillside. Keep the
        // ends clear where the lane rounds a tower or passes between two walls.
        if j >= 8 && j + 8 <= len && j % 18 == 9 {
            b.slab([x - 3, y - 3, z - 3], [x + 3, y + 3, z + 2], stone);
            b.slab([x - 3, y - 3, z + 3], [x + 3, y + 3, z + 3], coping);
            b.slab([x - 2, y - 2, z + 4], [x + 2, y + 2, z + h - 2], stone);
            b.slab([x - 2, y - 2, z + h - 1], [x + 2, y + 2, z + h - 1], coping);
        }
    }
}
// Distance from a rounded island, zero at its stone quay. Long islands contain
// two halls and a dry lane. Narrow channels separate adjacent islands.
fn shore(x: i32, y: i32, a: Point, b: Point) -> i32 {
    let outside = |v: i32, low: i32, high: i32| (low - v).max(v - high).max(0);
    let dx = outside(x, a[0].min(b[0]) - 15, a[0].max(b[0]) + 15);
    let dy = outside(y, a[1].min(b[1]) - 15, a[1].max(b[1]) + 15);
    ((dx * dx + dy * dy) as f32).sqrt() as i32 - 8
}

fn islands(b: &mut Builder<'_>) {
    let [w, h] = extent(2, 1);
    for x in -w..=w {
        for y in -h..=h {
            let (edge, top) = ISLAND_WARDS
                .iter()
                .map(|&(first, last)| {
                    let a = ISLANDS[first];
                    (shore(x, y, a, ISLANDS[last]), a[2])
                })
                .min_by_key(|p| p.0)
                .unwrap();
            let outer_bank = (w - x.abs()).min(h - y.abs());
            let inlet = 24
                + (3.0 * (x as f32 * 0.066).sin() + 2.0 * (y as f32 * 0.091).cos()).round() as i32;
            if edge <= 0 {
                b.grade(x, y, b.floor + top, if edge >= -1 { STONE } else { GRASS });
            } else if edge <= 2 {
                b.grade(x, y, b.floor + top - edge * 2, STONE);
            } else if edge >= inlet {
                let slope = (edge - inlet - 2).clamp(-2, 2).min(outer_bank / 3);
                let cap = if slope <= 0 { CLAY } else { GRASS };
                b.grade(x, y, b.floor + slope, cap);
            } else if outer_bank > 4 {
                b.grade(x, y, b.floor - 4, CLAY);
                b.slab([x, y, -3], [x, y, -1], crate::zone::WATER_BLOCK);
            } else {
                b.grade(
                    x,
                    y,
                    b.floor - outer_bank.min(3),
                    if outer_bank == 0 { GRASS } else { STONE },
                );
            }
        }
    }
    // A copse and low rushes mark the sheltered shore beyond the southern ward.
    for (x, y, height) in [(57, -87, 18), (77, -98, 23), (87, -68, 20), (103, -44, 16)] {
        let z = super::surface(b.zone, b.x + x, b.y + y) - b.floor;
        fir(b, x, y, z, height);
    }
    for x in (46i32..104).step_by(7) {
        for y in (-105i32..-27).step_by(9) {
            let (xx, yy) = (x + y.rem_euclid(3), y + x.rem_euclid(4));
            if b.zone.block(b.x + xx, b.y + yy, b.floor - 1)[3] & 31 == 2
                && [(-3, 0), (3, 0), (0, -3), (0, 3)].iter().any(|&(dx, dy)| {
                    !matches!(
                        b.zone.block(b.x + xx + dx, b.y + yy + dy, b.floor - 1)[3] & 31,
                        0 | 2
                    )
                })
            {
                b.slab([xx, yy, -1], [xx, yy, 2], PINE);
                b.slab([xx + 1, yy, -1], [xx + 1, yy, 1], GRASS);
            }
        }
    }
    path(b, ISLANDS, [w, h], MORTAR, true);

    // Stone abutments, an arched span and parapets distinguish bridges from the
    // straight lanes inside the wards. Leave the middle of each span over water.
    for pair in ISLAND_WARDS.windows(2) {
        let a = ISLANDS[pair[0].1];
        let c = ISLANDS[pair[1].0];
        let (dx, dy) = ((c[0] - a[0]).signum(), (c[1] - a[1]).signum());
        let distance = (c[0] - a[0]).abs() + (c[1] - a[1]).abs();
        let span = distance - 46;
        for along in 0..=span {
            let s = 23 + along;
            let z = line(a, c, a[0] + dx * s, a[1] + dy * s).1;
            let edge = along.min(span - along);
            for side in -5i32..=5 {
                let x = a[0] + dx * s - dy * side;
                let y = a[1] + dy * s + dx * side;
                let arch = (z - 1) - (5 - edge).max(0);
                b.slab(
                    [x, y, arch],
                    [x, y, z],
                    if side.abs() == 5 { STONE } else { MORTAR },
                );
                if side.abs() == 5 {
                    b.slab(
                        [x, y, z + 1],
                        [x, y, z + if along % 6 < 2 { 4 } else { 2 }],
                        STONE,
                    );
                    if along == 1 || along == span - 1 {
                        b.put(x, y, z + 5, b.t.light);
                    }
                }
            }
        }
    }
    // Turrets stand to the sides of the halls, leaving the ward gates and bridge
    // approaches free. The tall pair marks the keep from across the moat.
    for (x, y, h) in [
        (-97, -106, 25),
        (-98, 98, 28),
        (90, 100, 28),
        (90, 0, 23),
        (-17, -59, 35),
        (19, -59, 35),
    ] {
        b.tower(x, y, 4, h, Roof::Battlement);
    }
}
/// Pave the full interior all the way to the walls. In the larger wards, a
/// pitched slate roof covers the armory, gallery or feasting hall; the exercise
/// courts and their long views across the water stay open to the sky.
pub(super) fn castle_finish(
    b: &mut Builder<'_>,
    variant: usize,
    room: usize,
    [cx, cy, z]: Point,
    [rx, ry]: [i32; 2],
    boss: bool,
) {
    let court = if variant == 3 {
        !(boss || matches!(room, 1 | 3 | 4 | 6 | 7))
    } else if variant == 1 {
        !(boss || matches!(room, 2 | 4 | 6))
    } else {
        !(boss || matches!(room, 1 | 5 | 7))
    };
    let roof = if variant == 3 {
        [83, 105, 114, 1]
    } else if variant == 1 {
        [64, 87, 120, 1]
    } else {
        [118, 77, 66, 1]
    };
    let eave = if variant == 3 && boss {
        19
    } else if boss {
        15
    } else {
        12
    };
    for dx in -rx..=rx {
        for dy in -ry..=ry {
            let (x, y) = (cx + dx, cy + dy);
            let side = dx.abs() == rx;
            let end = dy.abs() == ry;
            let rim = (rx - dx.abs()).min(ry - dy.abs());
            let tile = if rim == 2 || (boss && rim == 5) {
                b.t.accent
            } else if (dx + (dy.div_euclid(4).rem_euclid(2)) * 3).rem_euclid(6) == 0
                || dy.rem_euclid(4) == 0
            {
                shade(STONE, -14)
            } else if court {
                shade(
                    STONE,
                    (dx.div_euclid(3) + dy.div_euclid(4)).rem_euclid(4) as i16 * 2,
                )
            } else {
                MORTAR
            };
            b.put(x, y, z, tile);
            if court {
                continue;
            }
            let rise = if room % 2 == 0 {
                rx - dx.abs()
            } else {
                ry - dy.abs()
            };
            let top = eave + rise / 2;
            if side || end {
                let along = if side { dy } else { dx };
                for k in 8..top {
                    if k == 8 || k >= 12 || along.rem_euclid(8) > 2 {
                        b.put(x, y, z + k, if k == eave - 1 { MORTAR } else { STONE });
                    }
                }
            }
            b.put(
                x,
                y,
                z + top,
                shade(roof, ((dx - dy).div_euclid(3).rem_euclid(3) * 4) as i16),
            );
        }
    }
    if boss {
        let ridge = (if room % 2 == 0 { rx } else { ry }) / 2;
        b.flag(cx, cy, z + eave + ridge + 1, 11);
    }
}

fn heights(b: &mut Builder<'_>) {
    for x in -102i32..=99 {
        for y in -105i32..=96 {
            let ridge = ((x as f32 + 4.) / 101.).powi(2) + ((y as f32 - 26.) / 115.).powi(2);
            if ridge >= 1. {
                continue;
            }
            let z = (((1. - ridge) * 7.) as i32) * 5;
            b.grade(x, y, b.floor + z, if z % 10 == 0 { GRASS } else { CLAY });
        }
    }
    for (a, c) in [
        ([-91, -43, 6], [-84, 28, 13]),
        ([-84, 28, 13], [-71, 76, 18]),
        ([-69, 85, 19], [2, 96, 23]),
        ([2, 96, 23], [59, 79, 25]),
        ([85, 48, 18], [83, -16, 14]),
        ([83, -16, 14], [77, -52, 8]),
        ([-28, -4, 22], [-27, 46, 27]),
    ] {
        stone_wall(b, a, c, 13);
    }
    for (x, y, h) in [
        (-80, -8, 26),
        (-76, 64, 37),
        (16, 84, 41),
        (70, 59, 45),
        (80, -29, 29),
    ] {
        b.tower(x, y, 6, h, Roof::Battlement);
    }
    path(b, HEIGHTS, extent(2, 2), MORTAR, false);
    for (x, y, w, h) in [
        (-68, 27, 7, 10),
        (-13, 73, 9, 12),
        (47, -14, 7, 8),
        (29, 30, 8, 13),
    ] {
        timber_pavilion(b, [x, y, 13], w, h);
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize, variant: usize) {
    match (site, variant) {
        (_, 3) => fourth::build(b, site),
        (0, 1) => signal(b),
        (0, 2) => ford(b),
        (1, 1) => {
            timber_village(b);
            return;
        }
        (1, 2) => quarry(b),
        (2, 1) => islands(b),
        (2, 2) => heights(b),
        _ => unreachable!("unknown Grasslands design"),
    }
    if site == 1 {
        woodland_fringe(b, site, variant);
    }
    // Finish the central walking lane after the joinery. This also cuts a
    // head-height opening where stairs rise through a deck or cross a hillside.
    let (w, h) = (extent(site, variant)[0], extent(site, variant)[1]);
    let stations = rooms(site, variant);
    let mut lanes = vec![];
    let mut prev = [0, -h, 0];
    for &next in stations {
        lanes.push((prev, next));
        prev = next;
    }
    let mat = match site {
        0 => PLANK,
        1 if variant == 2 => CLAY,
        1 => PLANK,
        _ => MORTAR,
    };
    for x in -w..=w {
        for y in -h..=h {
            let closest = lanes
                .iter()
                .map(|&(a, c)| line(a, c, x, y))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            let pad = stations
                .iter()
                .find(|p| (x - p[0]).abs().max((y - p[1]).abs()) <= 9);
            if let Some(z) = pad
                .map(|p| p[2])
                .or_else(|| (closest.0 <= 12.25).then_some(closest.1))
            {
                b.put(x, y, z, mat);
                b.slab([x, y, z + 1], [x, y, z + 7], crate::zone::AIR_BLOCK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Zone;
    use std::collections::{BTreeSet, VecDeque};

    #[test]
    fn grasslands_alternatives_have_walkable_routes_to_every_landing() {
        for site in 0..3 {
            for variant in 1..=3 {
                let mut zone = Zone::new(0, 0);
                let center = 128;
                let floor = 40;
                let mut b = Builder {
                    zone: &mut zone,
                    x: center,
                    y: center,
                    floor,
                    t: super::super::THEMES[site],
                    marked: None,
                    lots: Vec::new(),
                };
                let [w, h] = extent(site, variant);
                for x in -w..=w {
                    for y in -h..=h {
                        b.grade(x, y, floor, GRASS);
                    }
                }
                build(&mut b, site, variant);
                let solid = |x, y, z| {
                    !matches!(
                        b.zone.block(center + x, center + y, floor + z)[3] & 31,
                        0 | 2
                    )
                };
                let can_stand =
                    |[x, y, z]: Point| solid(x, y, z) && (1..=3).all(|dz| !solid(x, y, z + dz));
                let start = [0, -h, 0];
                let mut reached = BTreeSet::from([start]);
                let mut q = VecDeque::from([start]);
                while let Some([x, y, z]) = q.pop_front() {
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        if (x + dx).abs() > w || (y + dy).abs() > h {
                            continue;
                        }
                        for dz in [0, 1, -1] {
                            let n = [x + dx, y + dy, z + dz];
                            if !reached.contains(&n) && can_stand(n) {
                                reached.insert(n);
                                q.push_back(n);
                            }
                        }
                    }
                }
                if (site, variant) == (1, 1) {
                    // Each road really reaches the communal square. A party can
                    // skip the houses or enter the larger lodge and cottages.
                    for v in -h..=h {
                        assert!(can_stand([0, v, 0]), "north/south road blocked at {v}");
                    }
                    for v in -w..=w {
                        let bend = if v < 0 { ((-v * 6) / 73).min(6) } else { 0 };
                        assert!(
                            can_stand([v, bend, 0]),
                            "east/west road blocked at {v},{bend}"
                        );
                    }
                    for [x, y] in [[-27, -78], [24, -80], [-72, -65], [-30, 27], [27, 23]] {
                        assert!(
                            reached.contains(&[x, y, 0]),
                            "house at {x},{y} cannot be entered"
                        );
                    }
                }
                if (site, variant) == (2, 1) {
                    // Every inter-island link crosses the moat, with water and free
                    // air beneath the central arch rather than a raised earth causeway.
                    for pair in ISLAND_WARDS.windows(2) {
                        let a = ISLANDS[pair[0].1];
                        let c = ISLANDS[pair[1].0];
                        let (x, y) = ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2);
                        let z = line(a, c, x, y).1;
                        assert_eq!(b.zone.block(center + x, center + y, floor - 1)[3] & 31, 2);
                        assert!(!solid(x, y, z - 2));
                        assert!(reached.contains(&[x, y, z]));
                    }
                }
                for &[x, y, z] in rooms(site, variant) {
                    for dx in [-6, 0, 6] {
                        for dy in [-5, 0, 7] {
                            assert!(
                                reached.contains(&[x + dx, y + dy, z]),
                                "site {site} variant {variant} landing [{x},{y},{z}] offset {dx},{dy}"
                            );
                        }
                    }
                }
            }
        }
    }
}
