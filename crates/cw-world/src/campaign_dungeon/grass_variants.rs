//! Alternate Grasslands landmarks. Each watch is an introduction, the forts occupy
//! working timber sites, and the two castles use an island and a hill for their defenses.
use super::{Block, Builder, Roof, shade};
type Point = [i32; 3];
const TIMBER: Block = [108, 76, 48, 1];
const PLANK: Block = [160, 121, 77, 1];
const PINE: Block = [55, 102, 62, 1];
const STONE: Block = [137, 141, 144, 1];
const MORTAR: Block = [171, 169, 155, 1];
const CLAY: Block = [143, 93, 56, 1];
const GRASS: Block = [103, 141, 75, 1];

const SIGNAL: &[Point] = &[[0, -32, 0], [-26, -6, 6], [1, 21, 12], [29, 37, 16]];
const FORD: &[Point] = &[[0, -36, 0], [-26, -17, 0], [27, 2, 2], [8, 33, 3]];
const RAVINE: &[Point] = &[
    [0, -72, 0],
    [-38, -55, 5],
    [-60, -22, 7],
    [-39, 6, 9],
    [-53, 39, 9],
    [-21, 63, 12],
    [33, 55, 12],
    [48, 15, 7],
    [42, -29, 6],
];
const QUARRY: &[Point] = &[
    [0, -73, 0],
    [41, -60, -3],
    [64, -23, -7],
    [55, 29, -10],
    [19, 63, -13],
    [-30, 58, -17],
    [-57, 18, -19],
    [-27, -19, -23],
    [11, 9, -23],
];
const ISLANDS: &[Point] = &[
    [0, -96, 0],
    [-34, -81, 3],
    [-65, -70, 3],
    [-85, -41, 4],
    [-67, -10, 4],
    [-46, 7, 4],
    [-70, 32, 5],
    [-69, 63, 5],
    [-31, 76, 5],
    [-5, 54, 6],
    [28, 67, 6],
    [63, 51, 6],
    [73, 19, 6],
    [52, -7, 7],
    [25, -17, 7],
    [6, 11, 7],
];
const HEIGHTS: &[Point] = &[
    [0, -92, 0],
    [38, -81, 3],
    [69, -53, 5],
    [60, -23, 8],
    [28, -39, 10],
    [-9, -43, 12],
    [-43, -54, 12],
    [-73, -31, 15],
    [-64, 3, 16],
    [-30, 12, 18],
    [-43, 42, 21],
    [-51, 72, 23],
    [-13, 81, 24],
    [29, 64, 27],
    [49, 29, 30],
    [13, 15, 32],
];

pub(super) fn rooms(site: usize, variant: usize) -> &'static [Point] {
    match (site, variant) {
        (0, 1) => SIGNAL,
        (0, 2) => FORD,
        (1, 1) => RAVINE,
        (1, 2) => QUARRY,
        (2, 1) => ISLANDS,
        (2, 2) => HEIGHTS,
        _ => unreachable!("unknown Grasslands design"),
    }
}

pub(super) fn extent(site: usize, variant: usize) -> [i32; 2] {
    match (site, variant) {
        (0, 1) => [48, 57],
        (0, 2) => [48, 58],
        (1, 1) => [95, 103],
        (1, 2) => [103, 98],
        (2, 1) => [117, 118],
        (2, 2) => [116, 116],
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

fn timber_pavilion(b: &mut Builder<'_>, p: Point, r: i32, h: i32) {
    let [x, y, z] = p;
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
        timber_pavilion(b, p, 11, 11);
    }
    // The lookout is visible above the gatehouse of the upper platform.
    timber_pavilion(b, SIGNAL[3], 15, 27);
}
fn stream(y: i32) -> i32 {
    (5. + 13. * (y as f32 * 0.042).sin()) as i32
}
fn ford(b: &mut Builder<'_>) {
    for y in -52..=52 {
        let cx = stream(y);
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
    timber_pavilion(b, [-1, -8, 1], 9, 10);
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
fn ravine_center(y: i32) -> i32 {
    (12. * (y as f32 * 0.04).sin() - 2.) as i32
}
fn ravine(b: &mut Builder<'_>) {
    for y in -85i32..=88 {
        for x in -80i32..=80 {
            let d = (x - ravine_center(y)).abs();
            let z = if d < 12 {
                -13
            } else {
                (-13 + (d - 12) * 2).min(7)
            };
            let mat = if d < 10 {
                crate::zone::WATER_BLOCK
            } else if d < 24 {
                STONE
            } else {
                GRASS
            };
            b.grade(x, y, b.floor + z, mat);
        }
    }
    for pts in [
        [
            [-17, -79, 5],
            [-69, -69, 7],
            [-78, -11, 7],
            [-70, 45, 7],
            [-16, 81, 7],
        ],
        [
            [18, 83, 7],
            [66, 72, 7],
            [78, 11, 7],
            [61, -49, 7],
            [16, -62, 7],
        ],
    ] {
        for w in pts.windows(2) {
            palisade(b, w[0], w[1]);
        }
    }
    for (x, y) in [(-66, -52), (-72, 30), (60, 64), (63, -22)] {
        timber_pavilion(b, [x, y, 7], 7, 11);
    }
    for (&a, &c) in RAVINE.iter().zip(&RAVINE[1..]) {
        ribbon(b, a, c, 6, PLANK, true);
        if a[0].signum() != c[0].signum() {
            for x in [a[0], c[0]] {
                b.slab([x, a[1] + 8, 2], [x + 1, a[1] + 9, 19], TIMBER);
            }
        }
    }
    path(b, RAVINE, extent(1, 1), PLANK, false);
    // Restore the suspended span above the stream. Bank-side guard rooms stay on soil.
    let (a, c) = (RAVINE[5], RAVINE[6]);
    for x in -14..=13 {
        for y in 39..72 {
            let (dist, z) = line(a, c, x, y);
            if dist <= 36. {
                b.grade(x, y, b.floor - 12, crate::zone::WATER_BLOCK);
                b.put(x, y, z, PLANK);
            }
        }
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
    let len = (c[0] - a[0]).abs().max((c[1] - a[1]).abs()).max(1);
    for j in 0..=len {
        let x = a[0] + (c[0] - a[0]) * j / len;
        let y = a[1] + (c[1] - a[1]) * j / len;
        let z = a[2] + (c[2] - a[2]) * j / len;
        b.slab([x - 1, y - 1, z], [x + 1, y + 1, z + h], STONE);
        if j % 8 < 4 {
            b.slab([x - 1, y - 1, z + h + 1], [x + 1, y + 1, z + h + 3], MORTAR);
        }
    }
}
fn islet(px: i32, py: i32, x: i32, y: i32, rx: i32, ry: i32) -> f32 {
    ((x - px) as f32 / rx as f32).powi(2) + ((y - py) as f32 / ry as f32).powi(2)
}
fn islands(b: &mut Builder<'_>) {
    for x in -105i32..=105 {
        for y in -105i32..=101 {
            let inside = islet(-63, -33, x, y, 35, 56)
                .min(islet(-60, 55, x, y, 32, 30))
                .min(islet(50, 42, x, y, 40, 44))
                .min(islet(9, -2, x, y, 39, 35))
                .min(islet(-12, -91, x, y, 44, 23));
            let (z, cap) = if inside > 1.14 {
                (-2, crate::zone::WATER_BLOCK)
            } else if inside > 0.9 {
                (0, STONE)
            } else {
                (2, GRASS)
            };
            b.grade(x, y, b.floor + z, cap);
        }
    }
    for (a, c) in [
        ([-90, -63, 2], [-97, -24, 2]),
        ([-97, -24, 2], [-85, -2, 2]),
        ([-84, 45, 2], [-80, 73, 2]),
        ([-80, 73, 2], [-45, 76, 2]),
        ([54, 76, 2], [78, 53, 2]),
        ([78, 53, 2], [87, 12, 2]),
        ([87, 12, 2], [69, -6, 2]),
    ] {
        stone_wall(b, a, c, 11);
    }
    for (x, y) in [
        (-91, -55),
        (-91, -12),
        (-81, 68),
        (-49, 78),
        (72, 65),
        (86, 17),
        (-15, -9),
        (22, 23),
    ] {
        b.tower(
            x,
            y,
            6,
            if x.abs() < 30 { 34 } else { 21 },
            Roof::Battlement,
        );
    }
    path(b, ISLANDS, extent(2, 1), MORTAR, true);
    ribbon(b, ISLANDS[5], ISLANDS[15], 4, PLANK, true);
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
        (0, 1) => signal(b),
        (0, 2) => ford(b),
        (1, 1) => ravine(b),
        (1, 2) => quarry(b),
        (2, 1) => islands(b),
        (2, 2) => heights(b),
        _ => unreachable!("unknown Grasslands design"),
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
            for variant in 1..=2 {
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
