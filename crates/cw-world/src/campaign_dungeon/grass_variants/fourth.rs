//! The windmill signal post and field siege works.
use super::*;
const SAIL: Block = [218, 206, 168, 1];
const SLATE: Block = [83, 105, 114, 1];
const BRICK: Block = [151, 83, 61, 1];

pub(super) const MILL: &[Point] = &[[0, -69, 0], [-43, -25, 2], [10, 15, 5], [0, 60, 8]];
pub(super) const WORKS: &[Point] = &[
    [0, -83, 0],
    [-58, -70, 0],
    [-78, -10, 0],
    [-59, 52, 0],
    [-9, 70, 0],
    [48, 76, 0],
    [75, 21, 0],
    [55, -36, 0],
    [3, -7, 0],
];

fn windmill(b: &mut Builder<'_>) {
    // The berm rises to the mill. Four fields follow its foot; active guard
    // areas occupy three terraces and the mill yard beneath the upper spindle.
    for x in -61i32..=61 {
        for y in -9..=84 {
            let distance = x.abs().max((y - 60i32).abs());
            let h = (8 - distance / 9).max(0);
            if h > 0 {
                b.grade(x, y, b.floor + h, GRASS);
            }
        }
    }
    for (x, y, rx, ry) in [
        (-47, 22, 13, 16),
        (44, -25, 13, 20),
        (39, 55, 11, 18),
        (-29, -64, 12, 14),
    ] {
        for xx in x - rx..=x + rx {
            for yy in y - ry..=y + ry {
                if (xx - x + rx) % 4 == 0 {
                    b.put(xx, yy, 1, shade([169, 153, 74, 1], ((xx + yy) % 4) as i16));
                }
            }
        }
        for dx in [-rx - 1, rx + 1] {
            for yy in (y - ry..=y + ry).step_by(6) {
                b.slab([x + dx, yy, 0], [x + dx, yy, 3], TIMBER);
            }
            b.slab([x + dx, y - ry, 2], [x + dx, y + ry, 2], PLANK);
        }
    }
    path(b, MILL, extent(0, 3), MORTAR, false);
    timber_pavilion(b, MILL[1], 16, 11);
    let [x, y, z] = MILL[3];
    b.level_lot([x, y], [19, 18]);
    // The lower watchroom sits below the windmill roof. The sails stand clear
    // of its entrance and turn around a high axle facing the approach road.
    for h in super::super::gate::HEIGHT..=38 {
        let r = 12 - (h - 15).max(0) / 6;
        for dx in -r..=r {
            for dy in -r..=r {
                let edge = dx.abs().max(dy.abs());
                if edge == r
                    && dx.abs() + dy.abs() < 2 * r - 1
                    && !(h % 11 > 7 && (dx == 0 || dy == 0))
                {
                    b.put(
                        x + dx,
                        y + dy,
                        z + h,
                        if h % 7 == 0 { TIMBER } else { MORTAR },
                    );
                }
            }
        }
    }
    for r in (0..=11).rev() {
        let h = z + 39 + (11 - r);
        b.slab([x - r, y - r, h], [x + r, y + r, h], SLATE);
    }
    let hub = [x, y - 15, z + 36];
    b.slab(
        [x - 1, y - 16, hub[2] - 1],
        [x + 1, y - 7, hub[2] + 1],
        TIMBER,
    );
    for (vx, vz) in [(1, 1), (-1, 1), (-1, -1), (1, -1)] {
        for d in 1..=13 {
            let px = x + vx * d;
            let pz = hub[2] + vz * d;
            b.slab([px - 1, hub[1], pz], [px + 1, hub[1], pz], TIMBER);
            if d >= 4 {
                for k in 1..=4 {
                    b.put(
                        px - vz * k,
                        hub[1],
                        pz + vx * k,
                        if d % 4 == 0 || k == 4 { PLANK } else { SAIL },
                    );
                }
            }
        }
    }
}

fn engine(b: &mut Builder<'_>, [x, y]: [i32; 2], facing: i32) {
    b.level_lot([x, y], [7, 12]);
    // A wheeled counterweight engine. The long angled beam balances its stone
    // box and sling on an A-frame axle; its footprint lies outside the street.
    for dx in [-4, 4] {
        b.slab([x + dx - 1, y - 8, 2], [x + dx + 1, y + 8, 3], TIMBER);
        for dy in [-6, 6] {
            b.slab(
                [x + dx - 1, y + dy - 1, 0],
                [x + dx + 1, y + dy + 1, 2],
                shade(TIMBER, -17),
            );
            b.beam([x + dx, y + dy, 3], [x + dx, y, 14], 1, PLANK);
        }
    }
    b.slab([x - 5, y - 1, 14], [x + 5, y + 1, 15], TIMBER);
    b.beam([x, y - facing * 7, 7], [x, y + facing * 10, 24], 1, TIMBER);
    b.slab(
        [x - 2, y - facing * 7 - 2, 4],
        [x + 2, y - facing * 7 + 2, 8],
        STONE,
    );
    b.slab([x, y + facing * 10, 13], [x, y + facing * 10, 24], PLANK);
    b.slab(
        [x - 1, y + facing * 10 - 1, 12],
        [x + 1, y + facing * 10 + 1, 13],
        CLAY,
    );
}

fn works(b: &mut Builder<'_>) {
    let [w, h] = extent(1, 3);
    path(b, WORKS, [w, h], CLAY, false);
    for [a, c] in [
        [[-96, -87, 0], [-74, -99, 0]],
        [[26, -95, 0], [68, -89, 0]],
        [[-101, 38, 0], [-100, 86, 0]],
        // Screen the artillery park from beyond its northeast corner. A
        // diagonal stockade through the yard was cropped into stepping stones.
        [[30, 105, 0], [74, 105, 0]],
        [[74, 105, 0], [96, 84, 0]],
    ] {
        palisade(b, a, c);
    }
    for i in [1, 4, 6] {
        timber_pavilion(b, WORKS[i], 17, 14);
    }
    for (pos, facing) in [([-98, 25], 1), ([-31, 31], 1), ([96, -33], -1)] {
        engine(b, pos, facing);
    }
    // Shielded battering ram with a suspended log and covered head.
    b.level_lot([32, 13], [8, 13]);
    for x in [27, 37] {
        b.slab([x - 1, 1, 2], [x + 1, 24, 3], TIMBER);
        for y in [4, 21] {
            b.slab([x - 1, y - 1, 0], [x + 1, y + 1, 2], TIMBER);
            b.slab([x, y, 3], [x, y, 9], PLANK);
        }
    }
    for dx in -7i32..=7 {
        let h = 10 + (7 - dx.abs()) / 2;
        b.slab(
            [32 + dx, 1, h],
            [32 + dx, 24, h],
            shade(BRICK, if dx % 3 == 0 { -8 } else { 0 }),
        );
    }
    for y in [4, 20] {
        b.slab([32, y, 6], [32, y, 12], TIMBER);
    }
    b.slab([31, -1, 4], [33, 24, 6], TIMBER);
    b.slab([31, -2, 4], [33, 0, 6], STONE);
    for (x, y) in [(-93, 72), (-98, -59), (92, 57)] {
        b.level_lot([x, y], [7, 10]);
        for dx in -7i32..=7 {
            let z = 2 + (7 - dx.abs()) * 2;
            b.slab(
                [x + dx, y - 9, z],
                [x + dx, y + 9, z],
                shade(SAIL, if dx % 4 == 0 { -20 } else { 0 }),
            );
        }
        for dy in [-9, 9] {
            b.slab([x, y + dy, 0], [x, y + dy, 16], TIMBER);
        }
    }
}

pub(super) fn build(b: &mut Builder<'_>, site: usize) {
    match site {
        0 => windmill(b),
        1 => works(b),
        _ => unreachable!(),
    }
}
