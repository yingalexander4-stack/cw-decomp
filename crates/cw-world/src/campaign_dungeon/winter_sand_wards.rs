//! Streets outside the original oasis, city of tombs, and snowbound border post.
//! All buildings retain their original human scale. A pad belongs to one lot;
//! the streets and intervening countryside follow the terrain independently.
use super::{Block, outskirts::Outskirts};
use crate::zone::WATER_BLOCK;

type Point = [i32; 2];

const ADOBE: Block = [187, 131, 80, 1];
const LIME: Block = [222, 201, 152, 1];
const CLAY: Block = [161, 79, 55, 1];
const SAND: Block = [206, 176, 125, 1];
const SHALE: Block = [151, 118, 87, 1];
const BLUE: Block = [71, 110, 123, 1];
const STONE: Block = [102, 106, 112, 1];
const TIMBER: Block = [91, 66, 49, 1];
const BARK: Block = [119, 83, 52, 1];
const SNOW: Block = [218, 230, 234, 1];
const GRAVEL: Block = [152, 149, 141, 1];

fn offset([x, y]: Point, [dx, dy]: Point, n: i32) -> Point {
    [x + dx * n, y + dy * n]
}

fn lamp(b: &mut Outskirts<'_>, [x, y]: Point) {
    let z = b.ground(x, y);
    b.lamp([x, y, z]);
}

// Independent crypts have stepped stone roofs, a burial bench and offerings. The
// door and the aisle are open on the side facing the processional street.
fn tomb(b: &mut Outskirts<'_>, [x, y]: Point, [rx, ry]: Point, high: i32, door: Point) {
    let stone = crate::surface::Finish::Sandstone;
    let z = b.pad([x, y], [rx + 1, ry + 1], SHALE);
    let threshold = [x + door[0] * rx, y + door[1] * ry];
    b.front_steps(threshold, door, z, stone.apply(SHALE));
    let across = [door[1], -door[0]];
    // Carved jambs, broad lintels, and a stepped brow stand proud of the wall.
    for side in [-3, 3] {
        let p = offset(offset(threshold, door, 1), across, side);
        b.slab([p[0], p[1], z + 1], [p[0], p[1], z + 5], stone.apply(SHALE));
        let q = offset(p, across, side.signum());
        b.slab([p[0], p[1], z + 1], [q[0], q[1], z + 2], stone.apply(LIME));
    }
    for level in 0..3 {
        let radius = 4 - level;
        let a = offset(offset(threshold, door, 1), across, -radius);
        let c = offset(a, across, 2 * radius);
        b.slab(
            [a[0], a[1], z + 6 + level],
            [c[0], c[1], z + 6 + level],
            stone.apply(if level == 1 { SHALE } else { LIME }),
        );
    }
    for dx in -rx..=rx {
        for dy in -ry..=ry {
            if dx.abs() != rx && dy.abs() != ry {
                continue;
            }
            let entry = (door[0] != 0 && dx == door[0] * rx && dy.abs() <= 2)
                || (door[1] != 0 && dy == door[1] * ry && dx.abs() <= 2);
            b.slab(
                [x + dx, y + dy, z + if entry { 6 } else { 1 }],
                [x + dx, y + dy, z + high],
                stone.apply(SHALE),
            );
        }
    }
    for (step, stone) in [LIME, SHALE, LIME].into_iter().enumerate() {
        let inset = step as i32;
        b.slab(
            [x - rx + inset, y - ry + inset, z + high + inset + 1],
            [x + rx - inset, y + ry - inset, z + high + inset + 1],
            stone,
        );
    }
    let back = offset([x, y], door, -3);
    let side = [door[1].abs(), door[0].abs()];
    let a = offset(back, side, -3);
    let e = offset(back, side, 3);
    b.slab([a[0], a[1], z + 1], [e[0] + 1, e[1] + 1, z + 2], STONE);
    b.slab([a[0], a[1], z + 3], [e[0] + 1, e[1] + 1, z + 3], LIME);
    b.glow(x - rx + 1, y + ry - 1, z + 5);
    let s = offset([x, y], side, -4);
    b.fixture([s[0], s[1], z], 0x0d, 0);
    lamp(b, [x + rx + 2, y - ry]);
}

// Street-front houses and courts connect the old town to the boundary. Beyond the
// ring a few lanes branch a second time to a last house at the edge of the fields.
fn frontages(b: &mut Outskirts<'_>, site: usize, road: Block) {
    let ring = b.core.map(|r| 3 * r / 2);
    for (axis, normal, tangent) in [(0, [1, 0], [0, 1]), (1, [0, 1], [1, 0])] {
        for side in [-1, 1] {
            let n = [normal[0] * side, normal[1] * side];
            for (row, t) in [-82, -51, 39, 76].into_iter().enumerate() {
                let t = t + if axis == 1 { 5 } else { 0 };
                let p = offset(offset([0, 0], n, ring[axis]), tangent, t);
                let setback = if row == 1 || row == 2 { -17 } else { 17 };
                let lot = offset(p, n, setback);
                let facing = if setback > 0 { [-n[0], -n[1]] } else { n };
                let roof = if row % 2 == 0 { LIME } else { CLAY };
                b.street(&[p, lot], 2, road);
                match site {
                    3 => {
                        b.house(
                            lot,
                            [7 + (row % 2) as i32, 6],
                            8 + row as i32 % 3,
                            facing,
                            ADOBE,
                            roof,
                        );
                    }
                    4 => tomb(b, lot, [7, 6], 7 + row as i32 % 3, facing),
                    _ => {
                        b.house(lot, [8, 6], 8, facing, TIMBER, SNOW);
                    }
                }
            }
            // A narrow road at an angle reaches the very last outbuilding without
            // turning the outskirts into a second perfect grid.
            let start = offset(offset([0, 0], n, ring[axis]), tangent, -31);
            let branch = offset(offset(start, n, 24), tangent, 7);
            let end = offset(offset([0, 0], n, b.extent[axis] - 12), tangent, -32);
            b.street(&[start, branch, end], 2, road);
            let door = [-n[0], -n[1]];
            match site {
                3 => {
                    b.house(end, [7, 5], 8, door, LIME, ADOBE);
                }
                4 => tomb(b, end, [6, 6], 8, door),
                _ => {
                    b.house(end, [8, 6], 9, door, TIMBER, SNOW);
                }
            }
            lamp(b, offset(branch, tangent, 4));
        }
    }
}

fn date_palm(b: &mut Outskirts<'_>, x: i32, y: i32, z: i32) {
    b.slab([x, y, z + 1], [x, y, z + 8], BARK);
    b.slab([x + 1, y, z + 8], [x + 1, y, z + 11], BARK);
    for [dx, dy] in [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
        [1, 1],
        [-1, 1],
        [-1, -1],
        [1, -1],
    ] {
        for r in 1..=4 {
            let h = z + 12 - (r - 2i32).max(0);
            let xx = x + 1 + dx * r;
            let yy = y + dy * r;
            let leaf = if dx + dy > 0 {
                [91, 134, 66, 1]
            } else {
                [68, 111, 58, 1]
            };
            b.slab([xx, yy, h], [xx + 1, yy, h], leaf);
        }
    }
    b.put(x + 2, y, z + 9, [173, 109, 45, 1]);
}

fn oasis_court(b: &mut Outskirts<'_>, [x, y]: Point, district: usize) {
    let z = b.pad([x, y], [14, 12], SAND);
    match district {
        0 => {
            // This little orchard has two irrigation rills, not a second lake.
            for dx in [-7, 7] {
                b.slab([x + dx - 1, y - 9, z], [x + dx + 1, y + 9, z], LIME);
                b.slab([x + dx, y - 9, z], [x + dx, y + 9, z], WATER_BLOCK);
                for dy in [-7, 6] {
                    date_palm(b, x + dx - 3, y + dy, z);
                }
            }
            b.slab([x - 10, y, z], [x + 8, y + 1, z], TIMBER);
        }
        1 => {
            // Covered caravan market with striped cloth and low merchandise tables.
            for dx in [-11, 3] {
                for xx in [dx, dx + 7] {
                    for yy in [-8, 1] {
                        b.slab([x + xx, y + yy, z + 1], [x + xx, y + yy, z + 5], TIMBER);
                    }
                }
                for k in 0..=7 {
                    let cloth = if k % 4 < 2 { BLUE } else { LIME };
                    b.slab(
                        [x + dx + k, y - 8, z + 6],
                        [x + dx + k, y + 1, z + 6],
                        cloth,
                    );
                }
                b.fixture([x + dx + 3, y - 3, z], 0x15, 0);
                b.fixture([x + dx + 4, y + 6, z], 0x1b, 1);
            }
        }
        2 => {
            // Two bee-hive pottery kilns with a stoking mouth, drying rack and clay bins.
            for dx in [-7, 6] {
                for (h, r) in [(1, 4i32), (2, 4), (3, 3), (4, 3), (5, 2), (6, 1)] {
                    for xx in -r..=r {
                        for yy in -r..=r {
                            if xx * xx + yy * yy > r * r + 1 || (h <= 2 && yy >= 0 && xx.abs() <= 1)
                            {
                                continue;
                            }
                            b.put(x + dx + xx, y - 3 + yy, z + h, CLAY);
                        }
                    }
                }
                b.fixture([x + dx, y + 5, z], 0x4c, 1);
            }
            b.fixture([x + 10, y + 8, z], 0x1a, 0);
        }
        _ => {
            // A dyers' yard with tiled basins, looms and drying fabric.
            for (i, dx) in [-8, 1, 10].into_iter().enumerate() {
                b.slab(
                    [x + dx - 2, y - 7, z + 1],
                    [x + dx + 2, y - 1, z + 2],
                    ADOBE,
                );
                b.slab(
                    [x + dx - 1, y - 6, z + 2],
                    [x + dx + 1, y - 2, z + 2],
                    if i == 1 { CLAY } else { BLUE },
                );
            }
            b.fixture([x - 7, y + 6, z], 0x4a, 0);
            b.fixture([x - 3, y + 6, z], 0x49, 0);
            b.slab([x + 2, y + 6, z + 1], [x + 2, y + 6, z + 5], TIMBER);
            b.slab([x + 11, y + 6, z + 1], [x + 11, y + 6, z + 5], TIMBER);
            b.slab([x + 2, y + 6, z + 5], [x + 11, y + 6, z + 5], TIMBER);
            b.slab([x + 4, y + 6, z + 2], [x + 8, y + 6, z + 4], BLUE);
        }
    }
    lamp(b, [x - 12, y + 10]);
}

fn memorial(b: &mut Outskirts<'_>, [x, y]: Point, district: usize) {
    let z = b.pad([x, y], [14, 12], SAND);
    match district {
        0 => {
            // A king's cenotaph on a three-step plinth, with a processional aisle.
            for h in 0..3 {
                b.slab(
                    [x - 8 + h, y - 6 + h, z + h + 1],
                    [x + 8 - h, y + 4 - h, z + h + 1],
                    SHALE,
                );
            }
            for h in 0..15 {
                let r = (3 - h / 4).max(0);
                b.slab(
                    [x - r, y - 1 - r, z + h + 4],
                    [x + r, y - 1 + r, z + h + 4],
                    LIME,
                );
            }
            for dx in [-11, 11] {
                b.fixture([x + dx, y + 4, z], 0x0d, 0);
            }
        }
        1 => {
            // Rows of small family burial plots are separated by walking aisles.
            for dx in [-10, -3, 6] {
                for dy in [-7, 4] {
                    b.slab(
                        [x + dx - 1, y + dy, z + 1],
                        [x + dx + 2, y + dy + 4, z + 1],
                        SHALE,
                    );
                    b.slab(
                        [x + dx - 1, y + dy, z + 2],
                        [x + dx + 2, y + dy, z + 3],
                        LIME,
                    );
                    b.put(x + dx, y + dy, z + 4, BLUE);
                }
            }
        }
        2 => {
            // The embalmer's court has worktables and a shaded colonnade.
            for dx in [-10, -3, 4, 11] {
                for dy in [-8, 0] {
                    b.slab(
                        [x + dx - 1, y + dy - 1, z + 1],
                        [x + dx + 1, y + dy + 1, z + 1],
                        SHALE,
                    );
                    b.slab([x + dx, y + dy, z + 2], [x + dx, y + dy, z + 6], LIME);
                }
            }
            b.slab([x - 12, y - 9, z + 7], [x + 12, y + 1, z + 7], SHALE);
            for dx in [-7, 7] {
                b.fixture([x + dx, y - 4, z], 0x0c, 0);
                b.fixture([x + dx, y + 5, z], 0x18, 0);
            }
        }
        _ => {
            // A broken mortuary gate, its fallen lintel still resting on one pier.
            for dx in [-8, 8] {
                for dy in [-5, 5] {
                    let high = if dx == 8 && dy == 5 { 3 } else { 9 };
                    b.slab(
                        [x + dx - 2, y + dy - 2, z + 1],
                        [x + dx + 2, y + dy + 2, z + 2],
                        SHALE,
                    );
                    b.slab(
                        [x + dx - 1, y + dy - 1, z + 3],
                        [x + dx + 1, y + dy + 1, z + high],
                        LIME,
                    );
                }
            }
            b.slab([x - 9, y - 6, z + 10], [x + 9, y - 4, z + 11], SHALE);
            for step in 0..=6 {
                b.slab(
                    [x - 7 + 2 * step, y + 4, z + 8 - step],
                    [x - 6 + 2 * step, y + 6, z + 9 - step],
                    SHALE,
                );
            }
        }
    }
    lamp(b, [x - 12, y + 9]);
}

fn snow_yard(b: &mut Outskirts<'_>, [x, y]: Point, district: usize) {
    let z = b.pad([x, y], [14, 12], if district == 0 { SNOW } else { GRAVEL });
    match district {
        0 => {
            // Drovers' paddock. A broad opening faces the road beside the feed trough.
            for dx in -11i32..=11 {
                for dy in [-8, 8] {
                    if dy == 8 && dx.abs() < 4 {
                        continue;
                    }
                    if (dx + 11) % 5 == 0 || dx == 11 || dx.abs() == 4 {
                        b.slab([x + dx, y + dy, z + 1], [x + dx, y + dy, z + 4], BARK);
                    }
                    b.put(x + dx, y + dy, z + 2, TIMBER);
                }
            }
            for dx in [-11, 11] {
                for dy in -8..=8 {
                    if (dy + 8) % 4 == 0 {
                        b.slab([x + dx, y + dy, z + 1], [x + dx, y + dy, z + 4], BARK);
                    }
                    b.put(x + dx, y + dy, z + 2, TIMBER);
                }
            }
            b.slab([x - 8, y - 5, z + 1], [x - 5, y + 1, z + 2], BARK);
            b.slab([x - 7, y - 4, z + 2], [x - 6, y, z + 2], [179, 155, 93, 1]);
        }
        1 => {
            // The saw pit has stacked bark-on logs and a pair of sawing benches.
            for i in 0..5 {
                let dx = x - 10 + 3 * i;
                b.slab([dx, y - 8, z + 1], [dx + 1, y + 2, z + 2], BARK);
                b.slab(
                    [dx, y + 2, z + 1],
                    [dx + 1, y + 2, z + 2],
                    [174, 139, 92, 1],
                );
                if i < 4 {
                    b.slab([dx + 2, y - 7, z + 3], [dx + 3, y + 1, z + 4], BARK);
                }
            }
            b.fixture([x + 7, y - 3, z], 0x4b, 0);
            b.fixture([x + 8, y + 3, z], 0x4c, 1);
        }
        2 => {
            // Customs scales and paired sledges await traders at the pass.
            for dx in [-7, 6] {
                for u in [-2, 2] {
                    b.slab(
                        [x + dx + u, y - 6, z + 1],
                        [x + dx + u, y + 4, z + 1],
                        STONE,
                    );
                }
                b.slab([x + dx - 2, y - 4, z + 2], [x + dx + 2, y + 3, z + 2], BARK);
                b.fixture([x + dx, y - 1, z + 2], 0x19, 0);
            }
            b.fixture([x + 9, y + 7, z], 0x1e, 1);
        }
        _ => {
            // Fish and hides hang under a snow-capped curing rack.
            for dx in [-10, 9] {
                for dy in [-6, 2] {
                    b.slab([x + dx, y + dy, z + 1], [x + dx, y + dy, z + 6], TIMBER);
                }
            }
            b.slab([x - 11, y - 7, z + 7], [x + 10, y + 3, z + 7], TIMBER);
            b.slab([x - 11, y - 7, z + 8], [x + 10, y + 3, z + 8], SNOW);
            for dx in [-7, -3, 1, 5] {
                b.slab([x + dx, y - 4, z + 3], [x + dx + 1, y - 4, z + 6], BARK);
            }
            b.fixture([x + 5, y + 7, z], 0x18, 0);
            b.fixture([x + 8, y + 7, z], 0x18, 0);
        }
    }
    lamp(b, [x + 12, y + 9]);
}

pub(super) fn build(b: &mut Outskirts<'_>, site: usize) {
    let road = match site {
        3 => SAND,
        4 => SHALE,
        6 => GRAVEL,
        _ => unreachable!(),
    };
    frontages(b, site, road);
    let [rx, ry] = b.core.map(|r| 3 * r / 2);
    for (district, [sx, sy]) in [[-1, -1], [1, -1], [1, 1], [-1, 1]].into_iter().enumerate() {
        let yard = [sx * (rx - 25), sy * (ry - 23)];
        b.street(
            &[[sx * rx, yard[1]], [yard[0], yard[1]], [yard[0], sy * ry]],
            2,
            road,
        );
        match site {
            3 => oasis_court(b, yard, district),
            4 => memorial(b, yard, district),
            _ => snow_yard(b, yard, district),
        }
        // The diagonal lanes continue past the ring to smallholdings, family
        // mausoleums, and hunters' lodges on the rim of the valley.
        let spur = [sx * (rx + 20), sy * (ry + 21)];
        let outer = [sx * (b.extent[0] - 13), sy * (b.extent[1] - 14)];
        b.street(
            &[[sx * rx, sy * (ry - 9)], spur, [outer[0], spur[1]], outer],
            2,
            road,
        );
        let door = [0, -sy];
        match site {
            3 => {
                b.house(outer, [8, 6], 9, door, ADOBE, LIME);
                let p = offset(spur, [sx, 0], 7);
                let z = b.ground(p[0], p[1]);
                date_palm(b, p[0], p[1], z);
            }
            4 => tomb(b, outer, [8, 7], 10, door),
            _ => {
                b.house(outer, [9, 6], 8, door, TIMBER, SNOW);
            }
        }
        lamp(b, [spur[0] - 4 * sx, spur[1] + 4 * sy]);
    }
}
