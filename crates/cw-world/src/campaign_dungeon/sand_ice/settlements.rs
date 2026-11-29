//! Open streets, inhabited buildings and guardians on public squares.
use super::*;

fn street_grid(links: &[([i32; 2], [i32; 2])]) -> Roads {
    Roads {
        lanes: links
            .iter()
            .map(|&([x, y], [xx, yy])| Lane::new([x, y, 0], [xx, yy, 0]))
            .collect(),
    }
}

pub(super) fn oasis(b: &mut Builder<'_>) {
    // Four market roads wind between the houses. Only the east-west bridge crosses the lake.
    let streets = street_grid(&[
        ([0, -92], [0, -58]),
        ([0, -58], [-39, -54]),
        ([0, -58], [54, -50]),
        ([-39, -54], [-64, -30]),
        ([-64, -30], [-62, 23]),
        ([-62, 23], [-32, 54]),
        ([-32, 54], [28, 54]),
        ([28, 54], [62, 30]),
        ([62, 30], [63, -27]),
        ([63, -27], [54, -50]),
        ([-63, 0], [-46, 0]),
        ([46, 0], [63, 0]),
        ([-86, -29], [-64, -30]),
        ([28, 54], [43, 78]),
        ([-32, 54], [-59, 74]),
        ([63, -27], [87, -30]),
    ]);
    b.level_water([0, 0], [53, 42]); // The spring and its timber bridge share one waterline.
    road_floor(b, 3, OASIS, &streets, SAND);
    for x in -52i32..=52 {
        for y in -42i32..=42 {
            let shore =
                (x as f32 / 47.).powi(2) + (y as f32 / 37.).powi(2) + relief(x, y) as f32 * 0.025;
            if shore >= 1.10 {
                continue;
            }
            if shore >= 1. {
                b.put(x, y, 0, SAND);
                continue;
            }
            let depth = (1. + (1. - shore) * 4.).round() as i32;
            stand(b, x, y, -depth, SAND);
            b.slab([x, y, 1 - depth], [x, y, 0], crate::zone::WATER_BLOCK);
        }
    }
    for x in -53i32..=53 {
        let z = ((53 - x.abs()) / 3).min(3);
        for y in -5i32..=5 {
            let board = shade(TIMBER, if x % 4 == 0 { 18 } else { 32 });
            b.put(x, y, z, board);
            if y.abs() == 5 && x.abs() < 49 {
                b.put(x, y, z + 3, TIMBER);
                if x % 7 == 0 {
                    b.slab([x, y, -3], [x, y, z + 4], TIMBER);
                }
            }
        }
    }
    // Brass lamps hang over the water from the bridge rails, marking the crossing at dusk.
    for x in [-15, 15] {
        for side in [-1, 1] {
            let y = side * 5;
            b.slab([x, y, 4], [x, y, 10], TIMBER);
            b.beam([x, y, 10], [x, side * 7, 10], 0, TIMBER);
            b.slab([x, side * 7, 7], [x, side * 7, 9], [186, 145, 65, 1]);
            b.put(x, side * 7, 8, b.t.light);
        }
    }
    // The spring supplied three distinct quarters: clay homes, a tent market, and boat sheds.
    for (house, (x, y, w, h, z)) in [
        (-18, -72, 7, 6, 9),
        (-61, -83, 9, 5, 11),
        (-78, -60, 7, 7, 9),
        (-95, -25, 6, 6, 10),
        (-91, 1, 7, 5, 12),
        (-90, 45, 8, 6, 10),
        (-62, 59, 6, 6, 8),
        (-14, 80, 8, 7, 10),
        (27, 80, 8, 6, 11),
        (51, 63, 7, 6, 9),
        (89, 48, 6, 7, 12),
        (88, 12, 7, 8, 9),
        (86, -61, 8, 6, 11),
        (49, -75, 7, 7, 10),
        (23, -64, 6, 5, 8),
        (-34, -34, 5, 5, 7),
        (40, 29, 5, 4, 7),
        (-51, 40, 4, 4, 7),
    ]
    .into_iter()
    .enumerate()
    {
        courtyard_house(b, x, y, w, h, z, &streets);
        super::super::furnishings::furnish_home(b, [x, y, 0], 0, 3, house);
    }
    for (x, y, tint) in [
        (-44, -36, [169, 70, 54, 1]),
        (29, 43, b.t.accent),
        (50, -24, [90, 133, 146, 1]),
        (-60, 33, b.t.accent),
    ] {
        awning(b, x, y, 6, 4, tint);
    }
    for (x, y) in [
        (-44, -19),
        (-46, 18),
        (-25, 34),
        (-11, -38),
        (17, -34),
        (43, 17),
        (23, 34),
        (-87, -78),
        (73, 70),
        (4, 83),
    ] {
        b.palm(x, y);
    }
    for (x, y) in [(-7, -82), (7, -82), (-51, -6), (51, 6)] {
        torch(b, x, y, 0);
    }
}

pub(super) fn necropolis(b: &mut Builder<'_>) {
    let roads = street_grid(&[
        ([0, -105], [0, 86]),
        ([-86, 0], [86, 0]),
        ([-74, -65], [73, -65]),
        ([-74, 65], [73, 65]),
        ([-65, -65], [-65, 65]),
        ([65, -65], [65, 65]),
        ([-44, -66], [-44, 65]),
        ([43, -65], [43, 66]),
    ]);
    road_floor(b, 4, BURIAL_STREET, &roads, shade(SHALE, 18));
    let t = b.t;
    // Independent family mausoleums flank a processional avenue. Each has an accessible
    // entry, a burial bench and sloping stone shoulders rather than a single shared roof.
    for (x, y, w, h, high) in [
        (-23, -72, 7, 8, 10),
        (24, -71, 7, 7, 11),
        (-83, -82, 7, 6, 7),
        (75, -87, 8, 5, 8),
        (-81, -49, 8, 6, 8),
        (79, -45, 9, 6, 9),
        (-33, -27, 7, 6, 12),
        (31, -27, 7, 6, 9),
        (-89, 2, 6, 6, 8),
        (89, 2, 7, 6, 8),
        (-30, 28, 7, 7, 10),
        (29, 29, 7, 7, 11),
        (-85, 48, 7, 5, 8),
        (81, 49, 6, 6, 9),
        (-16, 74, 6, 8, 12),
        (16, 74, 6, 8, 10),
        (-64, 89, 8, 5, 8),
        (58, 88, 8, 5, 8),
    ] {
        courtyard_house(b, x, y, w, h, high, &roads);
        for dz in 1..=3 {
            b.slab(
                [x - w + dz, y - h + dz, high + dz],
                [x + w - dz, y + h - dz, high + dz],
                shade(SHALE, 8 * dz as i16),
            );
        }
        b.slab([x - w + 1, y - 3, 1], [x - w + 3, y + 3, 2], t.trim);
        b.slab([x + w - 2, y - 2, 1], [x + w - 1, y + 2, 3], t.wall);
    }
    // The king's raised bier has four approaches and an open colonnade on the central square.
    b.level_lot([0, 0], [14, 13]);
    b.slab([-13, -12, 0], [13, 12, 1], t.trim);
    // Offering tables on either side of the stone bier remain accessible from the aisle.
    for x in [-8, 8] {
        b.slab([x - 1, 4, 2], [x + 1, 5, 3], SHALE);
        b.slab([x - 2, 3, 4], [x + 2, 6, 4], t.trim);
        b.slab([x, 4, 5], [x, 5, 5], [186, 145, 65, 1]);
    }
    for x in [-12i32, 12] {
        for y in [-11i32, 11] {
            b.slab([x - 2, y - 2, 2], [x + 2, y + 2, 3], t.wall);
            b.slab([x - 1, y - 1, 4], [x + 1, y + 1, 14], SHALE);
            b.slab([x - 2, y - 2, 15], [x + 2, y + 2, 16], t.trim);
            b.put(x, y, 17, t.light);
        }
    }
    for x in [-12, 12] {
        b.slab([x - 1, -11, 16], [x + 1, 11, 17], SHALE);
    }
    for y in [-11, 11] {
        b.slab([-12, y - 1, 16], [12, y + 1, 17], SHALE);
    }
    // In the outer burial gardens burial markers form ordered family plots, not rooms.
    for cx in [-89, 90] {
        for cy in [-81, 76] {
            for dx in [-3, 3] {
                for dy in [-4, 4] {
                    b.slab([cx + dx - 1, cy + dy, 1], [cx + dx + 1, cy + dy, 3], t.trim);
                    b.put(cx + dx, cy + dy, 4, t.accent);
                }
            }
        }
    }
    for side in [-1, 1] {
        b.level_lot([side * 14, -91], [4, 4]);
        for z in 0..23 {
            let width = (4 - z / 6).max(1);
            b.slab(
                [side * 14 - width, -91 - width, z],
                [side * 14 + width, -91 + width, z],
                if z == 22 {
                    t.accent
                } else {
                    shade(SHALE, (z / 5) as i16 * 3)
                },
            );
        }
    }
}

pub(super) fn border_village(b: &mut Builder<'_>) {
    let roads = street_grid(&[
        ([0, -112], [0, -40]),
        ([0, -40], [2, 6]),
        ([2, 6], [-4, 87]),
        ([-64, -60], [53, -64]),
        ([-64, -60], [-49, -8]),
        ([-49, -8], [-44, 56]),
        ([-44, 56], [38, 62]),
        ([38, 62], [51, 5]),
        ([51, 5], [53, -64]),
        ([-49, -8], [2, 6]),
        ([2, 6], [51, 5]),
        ([-49, -8], [-68, 11]),
        ([38, 62], [56, 87]),
    ]);
    road_floor(b, 6, BORDER_CHAIN, &roads, [169, 169, 163, 1]);
    for (house, (x, y, half, width)) in [
        (-45, -84, 11, 6),
        (38, -94, 13, 6),
        (-70, -40, 10, 6),
        (65, -36, 9, 5),
        (-28, -36, 10, 5),
        (25, -35, 9, 5),
        (-74, 19, 8, 6),
        (69, 26, 10, 6),
        (-19, 33, 9, 5),
        (18, 34, 8, 5),
        (-46, 81, 13, 7),
        (28, 84, 11, 6),
    ]
    .into_iter()
    .enumerate()
    {
        longhouse(b, x, y, half, width, 0, true);
        super::super::furnishings::furnish_home(b, [x, y, 0], 0, 6, house);
    }
    // The square around the old signal fire is also the primary pass road. The beacon and
    // meeting hall face one another across the square, leaving the central guardian visible.
    b.level_lot([0, 5], [13, 13]);
    for x in [-12, 12] {
        for y in [-12, 12] {
            b.slab([x - 1, y + 5, 1], [x + 1, y + 5, 3], STONE);
            b.slab([x, y + 5, 4], [x, y + 5, 6], TIMBER);
            b.put(x, y + 5, 7, b.t.light);
        }
    }
    for &(x, y) in &[(-21, 3), (22, 8)] {
        for z in 1..=4 {
            let half = 6 - z;
            b.slab(
                [x - half, y - half, z],
                [x + half, y + half, z],
                if z % 2 == 0 { STONE } else { TIMBER },
            );
        }
        b.slab([x - 1, y - 1, 5], [x + 1, y + 1, 6], b.t.accent);
        b.put(x, y, 7, b.t.light);
    }
    for y in [-81, -46, 47, 83] {
        for side in [-1, 1] {
            let x = side * 80;
            for dx in 0..=6 {
                b.slab([x + dx, y, 1], [x + dx, y, 5 + dx % 2], TIMBER);
            }
            b.slab([x, y, 6], [x + 6, y, 6], SNOW);
        }
    }
    b.flag(-10, -90, 0, 16);
    b.flag(10, -90, 0, 16);
}
