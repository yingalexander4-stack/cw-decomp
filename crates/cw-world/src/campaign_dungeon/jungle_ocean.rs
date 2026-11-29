//! The jungle route climbs through a living canopy and abandoned temple terraces.
//! At sea the architecture follows a breakwater, a ship's decks and a tidal basin.
use super::*;
mod alternatives;

type Point = [i32; 3]; // x, y, standing surface relative to the entrance landing
const TIMBER: Block = [104, 70, 45, 1];
const ROPE: Block = [157, 127, 76, 1];
const LEAF: Block = [58, 104, 60, 1];
const BARK: Block = [86, 67, 45, 1];
const THATCH: Block = [153, 125, 70, 1];
const ROCK: Block = [107, 116, 113, 1];

const VINE: [Point; 8] = [
    [0, -76, 0],
    [-39, -53, 9],
    [-58, -13, 13],
    [-10, 2, 19],
    [36, -30, 15],
    [62, 11, 17],
    [31, 54, 23],
    [-23, 60, 27],
];
const JAGUAR: [Point; 7] = [
    [0, -64, 0],
    [-48, -37, 7],
    [-62, 9, 12],
    [-36, 48, 19],
    [8, 59, 24],
    [43, 27, 27],
    [7, 8, 34],
];
const SUN: [Point; 12] = [
    [0, -77, 1],
    [-38, -59, 3],
    [-71, -32, 4],
    [-82, 15, 3],
    [-49, 32, 8],
    [-15, 10, 9],
    [21, -15, 12],
    [62, -39, 8],
    [75, 8, 7],
    [43, 41, 11],
    [12, 65, 16],
    [-24, 65, 18],
];
const GULL: [Point; 6] = [
    [0, -65, 1],
    [36, -39, 2],
    [56, -2, 4],
    [32, 36, 6],
    [-19, 44, 9],
    [-27, 13, 35],
];
const BLACKWAKE: [Point; 9] = [
    [0, -76, 0],
    [-22, -51, 0],
    [-18, -18, -9],
    [0, 17, -9],
    [15, 60, -9],
    [22, 15, 0],
    [23, -9, 0],
    [-20, 38, 0],
    [0, 69, 10],
];
const TIDES: [Point; 11] = [
    [0, -78, 0],
    [28, -59, 3],
    [68, -52, 7],
    [79, -8, 10],
    [61, 34, 13],
    [30, 61, 17],
    [-13, 70, 12],
    [-49, 52, 8],
    [-63, 10, 5],
    [-37, -14, 3],
    [0, 7, 1],
];

pub(super) fn extent(site: usize) -> [i32; 2] {
    match site {
        9 => [88, 93],
        10 => [91, 89],
        11 => [109, 98],
        12 => [78, 85],
        13 => [44, 100],
        14 => [108, 101],
        _ => unreachable!(),
    }
}

pub(super) fn rooms(site: usize, variant: usize) -> &'static [Point] {
    if variant != 0 {
        return alternatives::rooms(site, variant);
    }
    match site {
        9 => &VINE,
        10 => &JAGUAR,
        11 => &SUN,
        12 => &GULL,
        13 => &BLACKWAKE,
        14 => &TIDES,
        _ => unreachable!(),
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize, variant: usize) {
    if variant != 0 {
        alternatives::build(b, site, variant);
    } else {
        match site {
            9 => vinewatch(b),
            10 => jaguar(b),
            11 => sun_palace(b),
            12 => gullwatch(b),
            13 => blackwake(b),
            14 => tide_palace(b),
            _ => unreachable!(),
        }
    }
    muster_areas(b, site, variant);
}

/// Plank seams, stairs, cellar roofs and arches all meet the combat platforms.
/// Reserve standing room around both flanks and their patrols. Where the
/// authored surface already has that level its material and pattern survive.
fn muster_areas(b: &mut Builder<'_>, site: usize, variant: usize) {
    let pads = rooms(site, variant);
    for (i, &[x, y, z]) in pads.iter().enumerate() {
        let boss = i + 1 == pads.len();
        let width = if boss { 6 } else { 9 };
        let (front, back) = if boss { (6, 6) } else { (7, 10) };
        for dx in -width..=width {
            for dy in -front..=back {
                let (xx, yy) = (x + dx, y + dy);
                if matches!(b.zone.block(b.x + xx, b.y + yy, b.floor + z)[3] & 31, 0 | 2) {
                    b.put(xx, yy, z, b.t.trim);
                }
                for h in 1..=6 {
                    if b.zone.block(b.x + xx, b.y + yy, b.floor + z + h)[3] & 31 != 0 {
                        b.put(xx, yy, z + h, crate::zone::AIR_BLOCK);
                    }
                }
            }
        }
        // Cover faces one wing of the platform, so someone coming from a side
        // bridge can engage the near group out of the other group's sightline.
        if !boss && (i + variant) % 2 == 0 {
            let sign = if i % 3 == 0 { 1 } else { -1 };
            let xx = x + sign * 11;
            let mat = if matches!(site, 9 | 13) {
                TIMBER
            } else {
                b.t.wall
            };
            // Short, irregular high screens give access from either end.
            b.slab([xx, y - 5, z + 1], [xx + 1, y + 1, z + 4], mat);
            b.slab([xx, y - 4, z + 5], [xx + 1, y - 1, z + 5], b.t.trim);
        }
    }
}

fn ellipse(dx: i32, dy: i32, rx: i32, ry: i32) -> bool {
    let (dx, dy, rx, ry) = (i64::from(dx), i64::from(dy), i64::from(rx), i64::from(ry));
    dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry
}

fn oval(b: &mut Builder<'_>, [x, y, z]: Point, rx: i32, ry: i32, thickness: i32, material: Block) {
    for dx in -rx..=rx {
        for dy in -ry..=ry {
            if ellipse(dx, dy, rx, ry) {
                b.slab(
                    [x + dx, y + dy, z - thickness + 1],
                    [x + dx, y + dy, z],
                    material,
                );
            }
        }
    }
}

/// A supported trestle or stone causeway. Straight-end landings keep the entire
/// encounter platform level. Interpolate by distance along the actual diagonal.
fn bridge(b: &mut Builder<'_>, a: Point, end: Point, w: i32, material: Block, stone: bool) {
    let vx = (end[0] - a[0]) as f32;
    let vy = (end[1] - a[1]) as f32;
    let len = vx.hypot(vy);
    if len == 0.0 {
        return;
    }
    let flat = if len >= 38.0 {
        13.0
    } else if len >= 30.0 {
        8.0
    } else {
        1.0
    };
    for x in a[0].min(end[0]) - w..=a[0].max(end[0]) + w {
        for y in a[1].min(end[1]) - w..=a[1].max(end[1]) + w {
            let dx = (x - a[0]) as f32;
            let dy = (y - a[1]) as f32;
            let along = (dx * vx + dy * vy) / len;
            let cross = (dx * vy - dy * vx) / len;
            if along < 0.0 || along > len || cross.abs() > w as f32 {
                continue;
            }
            let t = ((along - flat) / (len - 2.0 * flat).max(1.0)).clamp(0.0, 1.0);
            let z = a[2] + ((end[2] - a[2]) as f32 * t).round() as i32;
            let k = along.floor() as i32;
            if stone {
                // A graded cut also opens the stairs when they cross the next terrace.
                let color = shade(material, if k % 4 == 0 { -11 } else { 1 });
                b.grade(x, y, b.floor + z, color);
            } else {
                // Clip the lip of the next platform to the stair profile. A raised
                // landing can otherwise leave a thin overhang above the last tread.
                b.slab([x, y, z + 1], [x, y, z + 6], crate::zone::AIR_BLOCK);
                b.put(x, y, z, shade(material, if k % 3 == 0 { -13 } else { 2 }));
                if z > 2 && (k % 16 == 0 && cross.abs() > w as f32 - 1.5) {
                    b.slab([x, y, 0], [x, y, z - 1], TIMBER);
                }
            }
        }
    }
}

fn run(b: &mut Builder<'_>, from: Point, stops: &[Point], w: i32, block: Block, stone: bool) {
    let mut prev = from;
    for &p in stops {
        bridge(b, prev, p, w, block, stone);
        prev = p;
    }
}

/// Oval side chambers, open under their eaves. Columns are outside the combat square.
fn pavilion(b: &mut Builder<'_>, [x, y, z]: Point, rx: i32, ry: i32, roof: Block, height: i32) {
    let t = b.t;
    for s in [-1, 1] {
        for d in [-1, 1] {
            b.slab(
                [x + s * (rx - 3) - 1, y + d * (ry - 3) - 1, z + 1],
                [x + s * (rx - 3) + 1, y + d * (ry - 3) + 1, z + height],
                t.wall,
            );
        }
    }
    for dx in -rx..=rx {
        let h = z + height + (rx - dx.abs()) / 2;
        b.slab(
            [x + dx, y - ry, h],
            [x + dx, y + ry, h + 1],
            shade(roof, if dx % 4 == 0 { -7 } else { 0 }),
        );
    }
}

fn lantern(b: &mut Builder<'_>, x: i32, y: i32, base: i32) {
    b.slab([x, y, base], [x, y, base + 5], b.t.wall);
    b.slab([x - 1, y - 1, base + 6], [x + 1, y + 1, base + 6], b.t.trim);
    b.put(x, y, base + 7, b.t.light);
}

fn broadleaf(b: &mut Builder<'_>, x: i32, y: i32, height: i32, turn: i32) {
    b.slab([x - 2, y - 2, 0], [x + 2, y + 2, height], BARK);
    for (dx, dy, dz) in [(-11, 1, -2), (8, 7, 3), (2, -8, 6)] {
        let cx = x + dx * turn;
        let cy = y + dy;
        let z = height + dz;
        b.beam([x, y, height - 12], [cx, cy, z], 1, BARK);
        for layer in 0..4 {
            oval(
                b,
                [cx, cy, z + layer],
                10 - layer,
                8 - layer,
                1,
                shade(LEAF, (layer * 4) as i16),
            );
        }
        b.beam(
            [cx + turn * 4, cy + 3, z],
            [cx + turn * 4, cy + 3, z - 7],
            0,
            shade(LEAF, -12),
        );
    }
}

/// Lash rails between the canopy platforms, keeping the landings open for combat.
fn lash_rails(b: &mut Builder<'_>, a: Point, end: Point) {
    let vx = (end[0] - a[0]) as f32;
    let vy = (end[1] - a[1]) as f32;
    let length = vx.hypot(vy);
    for side in [-1.0, 1.0] {
        for k in 11..length as i32 - 11 {
            let d = k as f32;
            let x = a[0] + ((d * vx + side * 4.0 * vy) / length).round() as i32;
            let y = a[1] + ((d * vy - side * 4.0 * vx) / length).round() as i32;
            let z = a[2]
                + (((d - 13.0) / (length - 26.0)).clamp(0.0, 1.0) * (end[2] - a[2]) as f32).round()
                    as i32;
            let cable = z + 2 + (k % 10 - 5).abs() / 3;
            b.put(x, y, cable, ROPE);
            if k % 10 == 0 {
                b.slab([x, y, z], [x, y, cable], TIMBER);
            }
        }
    }
}

fn vinewatch(b: &mut Builder<'_>) {
    let t = b.t;
    for (i, &p) in VINE.iter().enumerate() {
        let [x, y, z] = p;
        let radius = if i == 7 { 18 } else { 14 };
        oval(b, p, radius, 12, 2, t.trim);
        // Tall stilts, root buttresses and cross-ties beneath the plank islands.
        for (dx, dy) in [(-9, -6), (9, -6), (-9, 6), (9, 6)] {
            b.slab(
                [x + dx - 1, y + dy - 1, 0],
                [x + dx + 1, y + dy + 1, z],
                TIMBER,
            );
        }
        if z > 5 {
            b.beam([x - 9, y + 6, 1], [x + 9, y + 6, z - 1], 0, TIMBER);
            b.beam([x + 9, y + 6, 1], [x - 9, y + 6, z - 1], 0, TIMBER);
        }
        if matches!(i, 0 | 2 | 4 | 7) {
            pavilion(b, p, radius, 11, THATCH, 10);
        }
        lantern(b, x - 9, y + 5, z);
    }
    run(b, [0, -93, 0], &VINE, 4, t.trim, false);
    for span in VINE.windows(2) {
        lash_rails(b, span[0], span[1]);
    }
    // A descending shortcut to the fallen-log hide returns to a lower platform.
    run(b, VINE[3], &[[-43, 25, 13], VINE[2]], 3, TIMBER, false);
    for (x, y, h, s) in [
        (-22, -74, 27, 1),
        (-65, -37, 35, -1),
        (-31, 9, 39, -1),
        (21, -50, 31, 1),
        (74, 35, 38, -1),
        (4, 63, 46, 1),
        (-41, 62, 43, -1),
    ] {
        broadleaf(b, x, y, h, s);
    }
}

fn stepped_court(b: &mut Builder<'_>, [x, y, z]: Point, rx: i32, ry: i32) {
    let t = b.t;
    for h in 0..=z {
        let spread = (z - h) / 4;
        let color = if h == z || h % 4 == 0 {
            t.trim
        } else {
            shade(t.wall, -((h % 4) * 2) as i16)
        };
        // Octagonal corners, large enough for the processional stairs on either flank.
        for dx in -(rx + spread)..=rx + spread {
            let cut = (dx.abs() - rx - spread + 5).max(0);
            b.slab(
                [x + dx, y - ry - spread + cut, h],
                [x + dx, y + ry + spread - cut, h],
                color,
            );
        }
    }
}

fn jaguar(b: &mut Builder<'_>) {
    let t = b.t;
    for (i, &p) in JAGUAR.iter().enumerate() {
        stepped_court(
            b,
            p,
            if i == 6 { 19 } else { 14 },
            if i == 6 { 17 } else { 12 },
        );
    }
    run(b, [0, -89, 0], &JAGUAR, 6, t.trim, true);
    // Short, collapsed stair that rejoins the main ascent two terraces above.
    bridge(b, JAGUAR[2], JAGUAR[4], 3, t.wall, true);
    for (i, &[x, y, z]) in JAGUAR.iter().enumerate() {
        if i % 2 == 0 {
            lantern(b, x - 10, y + 5, z);
        }
        for side in [-1, 1] {
            b.slab(
                [x + side * 11 - 1, y + 8, z],
                [x + side * 11 + 1, y + 10, z + 7],
                t.wall,
            );
        }
    }
    // Feline mouth at the inner sanctuary. The last guardian stands between the paws.
    let [x, y, z] = JAGUAR[6];
    for side in [-1, 1] {
        b.slab(
            [x + side * 12 - 2, y + 8, z],
            [x + side * 12 + 2, y + 13, z + 17],
            t.wall,
        );
        b.slab(
            [x + side * 11 - 2, y + 8, z + 22],
            [x + side * 11 + 2, y + 13, z + 26],
            t.trim,
        );
        b.slab(
            [x + side * 7 - 2, y + 7, z + 19],
            [x + side * 7 + 2, y + 7, z + 20],
            t.light,
        );
        b.slab(
            [x + side * 7 - 1, y + 6, z + 12],
            [x + side * 7 + 1, y + 9, z + 16],
            t.trim,
        );
    }
    b.slab([x - 15, y + 8, z + 16], [x + 15, y + 14, z + 21], t.wall);
    for (x, y, h, s) in [
        (-73, -60, 17, 1),
        (-78, 35, 22, 1),
        (65, -17, 25, -1),
        (54, 64, 19, 1),
    ] {
        broadleaf(b, x, y, h, s);
    }
}

/// Carve a controlled inlet into the existing platform. Water is explicit even
/// on high islands; the lip and floor give its basin depth on any seed.
fn water(b: &mut Builder<'_>, x: i32, y: i32, level: i32, depth: i32, bed: Block) {
    b.grade(x, y, b.floor + level - depth, bed);
    b.slab(
        [x, y, level - depth + 1],
        [x, y, level],
        crate::zone::WATER_BLOCK,
    );
}

fn sun_palace(b: &mut Builder<'_>) {
    let t = b.t;
    for y in -95i32..=93 {
        let stream = ((y as f32 / 29.0).sin() * 18.0) as i32 - 10;
        for x in stream - 10..=stream + 10 {
            water(b, x, y, -1, 4, t.wall);
        }
        for bank in [stream - 11, stream + 11] {
            b.put(bank, y, 0, shade(t.trim, -12));
        }
    }
    for (i, &p) in SUN.iter().enumerate() {
        let [x, y, z] = p;
        let rx = if i == 11 { 20 } else { 14 };
        b.slab(
            [x - rx, y - 12, 0],
            [x + rx, y + 12, z],
            if i % 3 == 0 { t.wall } else { t.trim },
        );
        if matches!(i, 1 | 3 | 7 | 9 | 11) {
            pavilion(
                b,
                p,
                rx,
                12,
                if i == 11 { t.accent } else { t.trim },
                if i == 11 { 18 } else { 12 },
            );
        }
        if i % 2 == 0 {
            lantern(b, x + 10, y - 7, z);
        }
    }
    // Raised walkways carry the king's road across the canal in three places.
    run(b, [0, -98, 0], &SUN, 5, t.trim, false);
    run(b, SUN[5], &[[-24, 45, 12], SUN[11]], 3, t.wall, false);
    // A servants' route ducks beneath the royal road beside the water.
    for y in -43i32..33 {
        let x = ((y as f32 / 29.0).sin() * 18.0) as i32 + 3;
        b.slab([x, y, 1], [x + 4, y, 1], t.wall);
    }
    for (x, y) in [(-90, -4), (-62, 55), (46, -61), (85, 44), (4, 80)] {
        b.palm(x, y);
    }
    let [x, y, z] = SUN[11];
    b.slab([x - 4, y + 5, z + 1], [x + 4, y + 5, z + 2], t.trim);
    b.slab([x - 3, y + 7, z + 1], [x + 3, y + 8, z + 7], t.accent);
}

fn gullwatch(b: &mut Builder<'_>) {
    let t = b.t;
    // The stations stand on a hooked rubble breakwater. Excavating the two bays
    // makes the spit readable even when the native lighthouse island is broad.
    for x in -74..=76 {
        for y in -82..=78 {
            if ellipse(x + 2, y + 6, 34, 37) || ellipse(x + 57, y + 46, 30, 42) {
                water(b, x, y, -1, 5, ROCK);
            }
        }
    }
    for (i, &p) in GULL[..5].iter().enumerate() {
        let [x, y, z] = p;
        oval(b, p, if i == 2 { 18 } else { 14 }, 12, z + 4, ROCK);
        oval(b, p, 13, 10, 1, t.trim);
        if i == 1 || i == 3 {
            pavilion(b, p, 13, 10, t.accent, 10);
        }
        lantern(b, x - 10, y + 4, z);
    }
    run(b, [0, -85, 0], &GULL[..5], 6, t.trim, true);
    // Lightkeeper's rest, the seawall bypass and a wrecked mast in the inlet.
    run(b, GULL[1], &[[22, -1, 2], GULL[3]], 3, TIMBER, false);
    b.beam([-8, -8, 0], [0, -3, 12], 1, TIMBER);
    b.beam([-6, -6, 6], [5, -8, 6], 0, TIMBER);

    let [cx, cy, summit] = GULL[5];
    // The spiral stair wraps the striped masonry. Place its outer rim well
    // beyond the tower wall so that no part of a tread narrows at the corners.
    for z in 0..summit {
        let r = 14 - z / 14;
        for x in -r..=r {
            for y in -r..=r {
                if x * x + y * y <= r * r {
                    b.put(
                        cx + x,
                        cy + y,
                        z,
                        if (z / 6) % 2 == 0 { t.trim } else { t.wall },
                    );
                }
            }
        }
    }
    let stairs = [
        [-27, 35, 9],
        [-44, 29, 12],
        [-50, 13, 15],
        [-43, -4, 18],
        [-27, -10, 21],
        [-10, -3, 24],
        [-4, 13, 27],
        [-11, 30, 30],
        [-27, 36, 33],
        [cx, cy, summit],
    ];
    run(b, GULL[4], &stairs, 4, t.trim, false);
    oval(b, [cx, cy, summit], 15, 14, 2, t.trim);
    for (dx, dy) in [(-11, -7), (-11, 7), (11, -7), (11, 7)] {
        b.slab(
            [cx + dx - 1, cy + dy - 1, summit + 1],
            [cx + dx + 1, cy + dy + 1, summit + 16],
            t.accent,
        );
    }
    // Raised optic, visible inland and kept above the accessible lantern floor.
    oval(b, [cx, cy, summit + 15], 6, 6, 3, t.light);
    for dz in 0..8 {
        oval(b, [cx, cy, summit + 17 + dz], 15 - dz, 14 - dz, 1, t.wall);
    }
    b.flag(cx, cy + 1, summit + 24, 6);
}

fn blackwake(b: &mut Builder<'_>) {
    b.galleon();
    let t = b.t;
    let air = crate::zone::AIR_BLOCK;
    // Open the old lengthwise deck stalls. Broadside guns face outwards. A player
    // returning from the hold can see the quarterdeck stair from the main hatch.
    for x in [-11, 11] {
        b.slab([x, -68, 1], [x, 53, 3], air);
    }
    // The port companionway feeds the crew's berths, then the powder room.
    // Transverse bulkheads have offset doorways with lamps over the lintels.
    for (y, door) in [(-7, -7), (39, 8)] {
        let r = hull_width(y) - 6;
        for x in -r..=r {
            if (x - door).abs() > 5 {
                b.slab([x, y, -8], [x, y, -1], t.wall);
            }
        }
        b.put(door, y, -1, t.light);
    }
    for y in [-48, 1, 48] {
        let r = hull_width(y) - 8;
        for s in [-1, 1] {
            let x = s * r;
            b.slab([x - 1, y - 1, -8], [x + 1, y + 1, -5], t.wall);
            b.slab([x - 1, y - 1, -7], [x + 1, y + 1, -7], t.trim);
        }
    }
    // High stern with captain's chart room above the main deck. Keep the
    // starboard stair inside the rail and away from the mizzen mast at x=0.
    for y in 44i32..=64 {
        let z = ((y - 44) * 10 / 18).min(10);
        b.slab([5, y, 0], [11, y, z], t.trim);
        b.put(12, y, z + 2, t.wall);
    }
    b.slab([-14, 62, 9], [14, 82, 10], t.trim);
    for x in [-13, 13] {
        b.slab([x, 69, 11], [x, 81, 21], t.wall);
        b.slab([x, 72, 15], [x, 76, 18], air);
    }
    b.slab([-13, 81, 11], [13, 81, 21], t.wall);
    for x in [-8, 0, 8] {
        b.slab([x - 1, 81, 14], [x + 1, 81, 18], air);
    }
    b.slab([-14, 68, 22], [14, 82, 23], t.accent);
    // Painted arrows and brass lamps mark each companionway. The two hatches
    // stay open from both ends; no progression wave can seal a player below.
    for side in [-1, 1] {
        let x = side * 20;
        let y = side * 34;
        lantern(b, x - 4, y - 1, 0);
        for k in 1..=8 {
            b.put(x - 3, y + k, -k, t.light);
        }
    }
}

fn shell(b: &mut Builder<'_>, [x, y, z]: Point, rx: i32, ry: i32, high: i32) {
    let t = b.t;
    // Half-domes over the outer side of the gallery. A fan of pearly ribs is
    // visible from across the water; the side facing the lagoon remains open.
    for dx in -rx..=rx {
        for dy in -3..=ry {
            if !ellipse(dx, dy, rx, ry) {
                continue;
            }
            let u = dx as f32 / rx as f32;
            let v = dy as f32 / ry as f32;
            let h = z + 9 + ((1.0 - u * u - v * v).max(0.0).sqrt() * high as f32).round() as i32;
            let angle = (dx as f32).atan2((dy + 4) as f32);
            let rib = (angle * 4.0).sin().abs() < 0.15;
            b.slab(
                [x + dx, y + dy, h],
                [x + dx, y + dy, h + 1],
                if rib { t.trim } else { t.wall },
            );
        }
    }
    for (dx, dy) in [(-rx + 2, 0), (rx - 2, 0), (0, ry - 1)] {
        b.slab(
            [x + dx - 1, y + dy - 1, z + 1],
            [x + dx + 1, y + dy + 1, z + 13],
            t.trim,
        );
    }
}

fn tide_palace(b: &mut Builder<'_>) {
    let t = b.t;
    // The old tidal gardens occupy most of the palace. Galleries enclose the
    // lagoon in a broken crescent; only their piers, bridges and throne are dry.
    for x in -91..=90 {
        for y in -78..=88 {
            if ellipse(x - 3, y - 2, 76, 65) || ellipse(x + 41, y + 12, 43, 43) {
                water(b, x, y, 0, 5, shade(t.wall, -19));
            }
        }
    }
    for (i, &p) in TIDES.iter().enumerate() {
        let [x, y, z] = p;
        let rx = if i == 10 { 20 } else { 15 };
        oval(b, p, rx, 13, 2, t.trim);
        for (dx, dy) in [(-9, 6), (9, 6), (-9, -6), (9, -6)] {
            b.slab(
                [x + dx - 1, y + dy - 1, -5],
                [x + dx + 1, y + dy + 1, z - 1],
                t.wall,
            );
        }
        if matches!(i, 2 | 5 | 7 | 10) {
            shell(b, p, rx, 13, if i == 10 { 24 } else { 14 });
        } else {
            for s in [-1, 1] {
                b.slab(
                    [x + s * 10 - 1, y + 7, z + 1],
                    [x + s * 10 + 1, y + 9, z + 10],
                    t.trim,
                );
                b.slab(
                    [x + s * 10 - 2, y + 6, z + 11],
                    [x + s * 10 + 2, y + 10, z + 12],
                    t.wall,
                );
            }
        }
    }
    run(b, [0, -101, 0], &TIDES, 5, t.trim, false);
    // An arcade cuts back across the open pool between the east and north wings.
    let arcade = [[44, 10, 10], [20, 30, 12], [0, 48, 12], TIDES[6]];
    run(b, TIDES[3], &arcade, 3, t.wall, false);
    for &[x, y, z] in &arcade[..3] {
        for s in [-1, 1] {
            b.slab(
                [x + s * 6 - 1, y - 1, -5],
                [x + s * 6 + 1, y + 1, z + 9],
                t.wall,
            );
            b.beam([x + s * 6, y, z + 9], [x + s * 2, y, z + 14], 1, t.trim);
        }
        b.slab([x - 2, y - 1, z + 14], [x + 2, y + 1, z + 16], t.trim);
    }
    for (x, y, h) in [
        (-42, 38, 13),
        (-31, 36, 9),
        (-67, -26, 15),
        (45, -66, 9),
        (56, 58, 16),
    ] {
        b.slab([x - 2, y - 2, 0], [x + 2, y + 2, h], t.wall);
        oval(b, [x, y, h + 1], 4, 4, 2, t.trim);
    }
}
