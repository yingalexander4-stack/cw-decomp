//! Two inhabited, open settlements. Lanes and bridges follow the banks and link
//! several defended neighbourhoods to the leader's square.
use super::*;
use crate::zone::AIR_BLOCK;

pub(super) const RIVER_LANDINGS: [Point; 8] = [
    [0, -72, 2],
    [-51, -48, 2],
    [51, -43, 2],
    [-62, 4, 2],
    [61, 12, 2],
    [-39, 58, 2],
    [26, 68, 2],
    [0, 0, 2],
];
pub(super) const FISHING_WARDS: [Point; 6] = [
    [0, -63, 1],
    [-48, -30, 1],
    [47, -23, 1],
    [-44, 34, 1],
    [34, 52, 1],
    [0, 6, 1],
];

const PLANK: Block = [143, 104, 68, 1];
const WASH: Block = [217, 210, 181, 1];
const TILE: Block = [89, 129, 144, 1];
const SAND: Block = [188, 172, 132, 1];
const STONE: Block = [138, 140, 125, 1];

fn rotate(x: i32, y: i32, yaw: i32) -> [i32; 2] {
    match yaw {
        0 => [x, y],
        1 => [-y, x],
        2 => [-x, -y],
        _ => [y, -x],
    }
}

// Cottage fronts face the landing. There is room to enter, walk down the
// centre, and see the household furniture through the door and open shutters.
fn house(b: &mut Builder<'_>, station: Point, yaw: i32, site: usize, i: usize) {
    let jungle = site == 9;
    let [dx, dy] = rotate(0, 26, yaw);
    let [x, y, z] = [station[0] + dx, station[1] + dy, station[2]];
    let timber = if jungle { BARK } else { TIMBER };
    let wall = if jungle { [166, 141, 85, 1] } else { WASH };
    let roof = if jungle {
        THATCH
    } else if i % 2 == 0 {
        TILE
    } else {
        [161, 90, 68, 1]
    };
    let half = if i == 7 { 9i32 } else { 7 };
    let [lx, ly] = rotate(0, -2, yaw);
    let [rx, ry] = rotate(half + 1, 8, yaw).map(i32::abs);
    b.level_lot([x + lx, y + ly], [rx, ry]);
    let mut lay = |x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, c| {
        let [ax, ay] = rotate(x0, y0, yaw);
        let [bx, by] = rotate(x1, y1, yaw);
        b.slab(
            [x + ax.min(bx), y + ay.min(by), z + z0],
            [x + ax.max(bx), y + ay.max(by), z + z1],
            c,
        );
    };
    let pier = if jungle { BARK } else { STONE };
    for xx in [-half, half] {
        for yy in [-5, 5] {
            lay(xx, yy, -8, xx, yy, 7, pier);
        }
    }
    // The verandah joins the back edge of its public landing.
    lay(-half - 1, -10, 0, half + 1, 6, 0, PLANK);
    lay(-half, -5, 1, half, -5, 6, wall);
    lay(-2, -5, 1, 2, -5, 5, AIR_BLOCK);
    lay(-half, 5, 1, half, 5, 6, wall);
    for side in [-1, 1] {
        lay(side * half, -5, 1, side * half, 5, 6, wall);
        lay(side * half, -2, 3, side * half, 2, 5, AIR_BLOCK);
        lay(side * half, -2, 2, side * half, 2, 2, timber);
        lay(
            side * (half - 2),
            -5,
            3,
            side * (half - 2) + 1,
            -5,
            5,
            AIR_BLOCK,
        );
        lay(side * half, -9, 1, side * half, -9, 6, timber);
    }
    // Rafters run along the entire verandah, including its open-sided overhang.
    for xx in -half - 1..=half + 1 {
        let h = 7 + (half + 1 - xx.abs()) / 2;
        lay(
            xx,
            -10,
            h,
            xx,
            6,
            h + 1,
            shade(roof, if xx.rem_euclid(3) == 0 { -8 } else { 2 }),
        );
    }
    if !jungle {
        lay(-half + 2, 2, 6, -half + 3, 3, 13, STONE);
        lay(-half + 2, 2, 14, -half + 3, 3, 14, shade(STONE, -18));
    }
    // A small tide bell and flag distinguish the harbormaster's exchange.
    if !jungle && i == 5 {
        for xx in [-2, 2] {
            for yy in [-2, 2] {
                lay(xx, yy, 10, xx, yy, 17, timber);
            }
        }
        lay(-3, -3, 17, 3, 3, 18, TILE);
        lay(-1, -1, 15, 1, 1, 16, [175, 137, 64, 1]);
        lay(-2, -1, 14, 2, 1, 14, [175, 137, 64, 1]);
        lay(0, 0, 18, 0, 0, 23, TIMBER);
        lay(1, 0, 21, 5, 0, 23, WASH);
        lay(6, 0, 21, 7, 0, 22, TILE);
    }
    super::super::furnishings::furnish_home(b, [x, y, z], yaw, site, i);
}

fn landing(b: &mut Builder<'_>, [x, y, z]: Point, kind: Block, board: bool) {
    for dx in -20i32..=20 {
        for dy in -20i32..=20 {
            let coast = if board {
                dx.abs() + dy.abs() > 36
            } else {
                dx * dx + dy * dy > 471 + (x + y + dx / 3 + dy / 4).rem_euclid(29)
            };
            if coast {
                continue;
            }
            let shade_by = if board {
                if dx.rem_euclid(4) == 0 {
                    -12
                } else {
                    (dy.div_euclid(8) + dx).rem_euclid(4)
                }
            } else {
                (dx * 3 + dy / 3).rem_euclid(5) - 2
            };
            b.put(x + dx, y + dy, z, shade(kind, shade_by as i16));
            if !board {
                b.slab([x + dx, y + dy, -3], [x + dx, y + dy, z - 1], STONE);
            }
        }
    }
    if board {
        for dx in [-16, 0, 16] {
            for dy in [-16, 0, 16] {
                b.slab([x + dx, y + dy, -7], [x + dx, y + dy, z - 1], TIMBER);
            }
        }
    }
}

fn boat(b: &mut Builder<'_>, x: i32, y: i32, sail: bool) {
    b.level_water([x, y], [if sail { 6 } else { 2 }, 7]);
    // A hollow pointed hull with two benches, floating on the authored channel.
    for dy in -7i32..=7 {
        let width = (8 - dy.abs()).min(3) - 1;
        for dx in -width..=width {
            b.put(x + dx, y + dy, 0, shade(BARK, -8));
            if dx.abs() == width || dy == 2 || dy == -3 {
                b.put(x + dx, y + dy, 1, PLANK);
            }
        }
    }
    if sail {
        b.slab([x, y - 1, 1], [x, y - 1, 11], TIMBER);
        for k in 1..=6 {
            b.slab([x + k, y - 1, 4], [x + k, y - 1, 11 - k], WASH);
        }
    }
}

fn net(b: &mut Builder<'_>, x: i32, y: i32, z: i32) {
    for d in [-4, 4] {
        b.slab([x + d, y, z], [x + d, y, z + 6], TIMBER);
    }
    for d in -4i32..=4 {
        let top = z + 5 + d.abs() / 3;
        b.put(x + d, y, top, ROPE);
        if d.abs() < 4 {
            for h in 1..4 {
                if (d + h).rem_euclid(3) != 0 {
                    b.put(x + d, y, top - h, [148, 158, 138, 1]);
                }
            }
        }
    }
}

pub(super) fn river_village(b: &mut Builder<'_>) {
    let points = &RIVER_LANDINGS;
    // The river divides around a low island bearing the chief's boardwalk.
    for y in -103i32..=101 {
        let bend = (7.0 * (y as f32 / 22.).sin()) as i32;
        for side in [-1, 1] {
            let bank = bend + side * (22 + (60 - y.abs()).max(0) / 7);
            if y.rem_euclid(4) == 0 {
                b.level_water([bank, y], [8, 2]);
            }
            for x in bank - 7..=bank + 7 {
                water(b, x, y, 0, if (x - bank).abs() > 5 { 2 } else { 5 }, ROCK);
            }
        }
    }
    let join =
        |b: &mut Builder<'_>, a: usize, c: usize| bridge(b, points[a], points[c], 4, PLANK, false);
    // Meet the broad first landing at deck height before its leading edge.
    for y in -112..=-88 {
        let z = if y < -102 {
            0
        } else if y < -97 {
            1
        } else {
            2
        };
        b.slab([-5, y, 0], [5, y, z], PLANK);
    }
    for (a, c) in [
        (0, 1),
        (1, 3),
        (3, 5),
        (5, 6),
        (6, 4),
        (4, 2),
        (2, 0),
        (1, 7),
        (2, 7),
        (5, 7),
    ] {
        join(b, a, c);
    }
    for (i, &p) in points.iter().enumerate() {
        landing(b, p, if i == 7 { shade(PLANK, 12) } else { PLANK }, true);
        house(b, p, [1, 1, 3, 1, 3, 1, 3, 0][i], 9, i);
    }
    // Side lanes to two more households leave the main approaches independent.
    for (from, anchor, yaw) in [(points[0], [22, -62, 2], 2), (points[5], [-24, 62, 2], 0)] {
        let [dx, dy] = rotate(0, 19, yaw);
        bridge(
            b,
            from,
            [anchor[0] + dx, anchor[1] + dy, 2],
            3,
            PLANK,
            false,
        );
        house(b, anchor, yaw, 9, 8 + usize::from(yaw == 0));
    }
    // Three bolts of cloth drying between the dyers' verandah and its platform.
    for (x, y) in [(52, 28), (65, 28)] {
        b.slab([x, y, 3], [x, y, 10], BARK);
    }
    b.beam([52, 28, 10], [65, 28, 10], 0, ROPE);
    for (x, c) in [
        (53, [157, 67, 57, 1]),
        (57, [85, 114, 155, 1]),
        (61, [155, 128, 57, 1]),
    ] {
        b.slab([x, 28, 6], [x + 2, 28, 9], c);
    }
    for (x, y, turn) in [
        (-79, -86, 1),
        (-75, 79, 1),
        (72, 73, -1),
        (76, -76, -1),
        (-7, 91, 1),
    ] {
        broadleaf(b, x, y, 22, turn);
    }
    boat(b, -29, -3, false);
    boat(b, 34, 5, false);
}

pub(super) fn fishing_village(b: &mut Builder<'_>) {
    let p = &FISHING_WARDS;
    // The tidal inlet widens from the north-east. Islands and shore markets keep
    // their shingle; the slips, net loft and wharf reach into water on piles.
    for y in -87i32..=96 {
        let shore = 29.0 - 0.26 * y as f32 + 11.0 * (y as f32 / 24.).sin();
        let bank = shore.ceil() as i32;
        if y.rem_euclid(4) == 0 {
            b.level_water([(92 + bank) / 2, y], [(92 - bank) / 2 + 1, 2]);
        }
        for x in -78..=92 {
            if x as f32 > shore {
                water(b, x, y, 0, if x as f32 > shore + 5. { 6 } else { 3 }, SAND);
            }
        }
    }
    run(b, [0, -98, 0], &[p[0]], 6, STONE, false);
    for (a, c) in [
        (0, 1),
        (0, 2),
        (1, 3),
        (2, 4),
        (3, 4),
        (1, 5),
        (2, 5),
        (4, 5),
    ] {
        bridge(
            b,
            p[a],
            p[c],
            if c == 5 { 5 } else { 4 },
            if matches!(a, 1 | 3) && c != 4 {
                STONE
            } else {
                PLANK
            },
            false,
        );
    }
    for (i, &pos) in p.iter().enumerate() {
        let deck = matches!(i, 2 | 4);
        landing(b, pos, if deck { PLANK } else { SAND }, deck);
        house(b, pos, [1, 1, 3, 1, 3, 0][i], 12, i);
    }
    // Shore cottages huddle beside the market and the northern smoke yard.
    for (from, anchor, yaw) in [(p[1], [-30, -37, 1], 2), (p[3], [-27, 37, 1], 0)] {
        let [dx, dy] = rotate(0, 19, yaw);
        bridge(
            b,
            from,
            [anchor[0] + dx, anchor[1] + dy, 1],
            3,
            STONE,
            false,
        );
        house(b, anchor, yaw, 12, 6 + usize::from(yaw == 0));
    }
    // The exchange overlooks both approach streets. A fish drying rack and
    // boats in the lee of the eastern docks identify the village from the water.
    net(b, 47, -5, 1);
    net(b, 34, 70, 1);
    boat(b, 57, 21, true);
    boat(b, 73, 9, false);
    boat(b, 65, 38, false);
    for y in -21..=54 {
        let x = 74;
        b.slab(
            [x - 2, y, 1],
            [x + 2, y, 1],
            shade(PLANK, if y.rem_euclid(4) == 0 { -9 } else { 1 }),
        );
        if y.rem_euclid(11) == 0 {
            b.slab([x + 2, y, -6], [x + 2, y, 2], TIMBER);
        }
    }
    for (x, y) in [(-76, 67), (-62, -62), (-20, 72), (-64, 6)] {
        b.palm(x, y);
    }
}
