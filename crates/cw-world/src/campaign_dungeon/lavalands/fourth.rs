//! The volcanic baths, glassworks and cathedral use different building plans:
//! a circuit of bath courts, a crooked production line and a cruciform basilica.
use super::{BASALT, BRASS, IRON, Point, RUST, Road, WOOD, furnace, route};
use crate::campaign_dungeon::{Block, Builder};
use crate::zone::WATER_BLOCK;

pub(super) const BATHS: [Point; 7] = [
    [0, -71, 0],
    [-59, -45, 2],
    [-56, 7, 3],
    [-43, 61, 5],
    [13, 59, 4],
    [63, 7, 3],
    [13, -7, 3],
];
pub(super) const GLASSWORKS: [Point; 11] = [
    [0, -87, 0],
    [-54, -76, 1],
    [-80, -30, 2],
    [-67, 20, 4],
    [-68, 70, 4],
    [-12, 80, 3],
    [35, 49, 2],
    [80, 74, 1],
    [78, 15, 1],
    [42, -35, 3],
    [-9, -9, 4],
];
// The porch, baptistry and west transept lead to the crossing, east transept and apse.
// Two side chapels also stand in the fabric of the basilica, outside its main encounters.
pub(super) const CATHEDRAL: [Point; 8] = [
    [0, -85, 1],
    [-61, -65, 1],
    [-82, -20, 2],
    [-69, 27, 3],
    [0, -9, 4],
    [75, -28, 3],
    [66, 31, 5],
    [0, 72, 7],
];

fn bath_pool(b: &mut Builder<'_>, [cx, cy, z]: Point, [rx, ry]: [i32; 2]) {
    let tufa = [171, 151, 115, 1];
    b.level_water([cx, cy], [rx + 1, ry + 1]);
    // Four clipped corners leave enough room on the rim to walk by the bathers.
    for dx in -rx..=rx {
        for dy in -ry..=ry {
            let side = (rx - dx.abs())
                .min(ry - dy.abs())
                .min((rx + ry - 4 - dx.abs() - dy.abs()) / 2);
            if side < 0 {
                continue;
            }
            let colour = if side == 0 { tufa } else { [104, 128, 120, 1] };
            let bottom = z - side.min(4);
            b.grade(cx + dx, cy + dy, b.floor + bottom, colour);
            if side > 0 {
                b.slab(
                    [cx + dx, cy + dy, bottom + 1],
                    [cx + dx, cy + dy, z],
                    WATER_BLOCK,
                );
            }
        }
    }
}

pub(super) fn baths(b: &mut Builder<'_>) {
    for (p, r) in [
        ([31, -57, 0], [14, 11]),
        ([-6, 25, 2], [16, 12]),
        ([62, 57, 3], [15, 11]),
    ] {
        bath_pool(b, p, r);
    }
    // Sinter-stained feeder channel on high arches along the west face. The
    // arches carry water south to north while bathers walk below the conduit.
    let limestone = [170, 150, 115, 1];
    for y in -66i32..=64 {
        let distance = (y + 66).rem_euclid(16);
        let pier = distance.min(16 - distance);
        let spring = if pier <= 2 {
            0
        } else {
            7 + ((pier - 2) * 2).min(9)
        };
        for x in -85..=-81 {
            b.slab([x, y, spring], [x, y, 20], limestone);
            b.put(x, y, 21, if x == -83 { WATER_BLOCK } else { BASALT });
        }
    }
    for &(x, y) in &[(-13, 45), (30, 8), (48, -22)] {
        for side in [-1, 1] {
            b.slab(
                [x + side * 6 - 1, y - 1, 0],
                [x + side * 6 + 1, y + 1, 9],
                limestone,
            );
            b.slab(
                [x + side * 6 - 2, y - 2, 10],
                [x + side * 6 + 2, y + 2, 11],
                RUST,
            );
        }
        b.beam([x - 7, y, 12], [x + 7, y, 12], 1, limestone);
    }
    route(b, [0, -104, 0], &BATHS, 5, Road::Causeway);
}

const GLASS: [Block; 4] = [
    [78, 143, 152, 1],
    [176, 96, 67, 1],
    [104, 152, 110, 1],
    [135, 106, 156, 1],
];

pub(super) fn glassworks(b: &mut Builder<'_>) {
    // Melting furnaces share a stoke yard. Their different heights and iron bands
    // break up the skyline beside the low, long annealing tunnel.
    for (x, y, r, h) in [(-32, -29, 7, 26), (-35, 7, 9, 33), (-33, 45, 6, 19)] {
        b.level_lot([x, y], [r + 1, r + 1]);
        furnace(b, [x, y, 2], r, h);
    }
    b.level_lot([28, 9], [11, 8]);
    for x in 18..=38 {
        for dy in -6i32..=6 {
            let top = 10 - dy.abs() / 2;
            b.slab(
                [x, 9 + dy, top],
                [x, 9 + dy, top + 1],
                if x % 6 == 0 { IRON } else { RUST },
            );
            if dy.abs() == 6 {
                b.slab([x, 9 + dy, 1], [x, 9 + dy, top], RUST);
            }
        }
    }
    // Stock racks hold several sheets on edge; the unfilled slots between the
    // sheets show the sawtooth profile from the production floor.
    for (x, y) in [(-2, -47), (72, -56), (39, 84)] {
        b.level_lot([x, y], [8, 6]);
        b.slab([x - 8, y - 6, 0], [x + 8, y + 6, 1], WOOD);
        for n in 0..4 {
            let yy = y - 5 + n * 3;
            b.slab([x - 7, yy, 2], [x + 7, yy, 8 + n % 2], GLASS[n as usize]);
            for dx in [-8, 8] {
                b.beam([x + dx, yy - 1, 1], [x + dx, yy + 1, 10], 0, IRON);
            }
        }
    }
    route(b, [0, -117, 0], &GLASSWORKS, 5, Road::Track);
}

fn belfry(b: &mut Builder<'_>, x: i32, y: i32, height: i32) {
    let slate = [51, 50, 67, 1];
    b.level_lot([x, y], [10, 10]);
    for dx in -9i32..=9 {
        for dy in -9i32..=9 {
            let edge = dx.abs().max(dy.abs());
            let offset = dx.abs().min(dy.abs());
            if edge >= 7 {
                for h in 1..=height {
                    let lancet = offset < 4
                        && (8..height - 5).contains(&h)
                        && h % 17 >= 3
                        && offset + (h % 17) < 16;
                    let open_bell = h > height - 13 && h < height - 2 && offset < 5;
                    if !lancet && !open_bell {
                        b.put(x + dx, y + dy, h, if h % 15 < 2 { IRON } else { BASALT });
                    }
                }
            }
            let pyramid = (10 - edge) * 2;
            b.slab(
                [x + dx, y + dy, height + pyramid],
                [x + dx, y + dy, height + pyramid + 1],
                slate,
            );
        }
    }
    // Hollow bronze bell visible between the four open belfry windows.
    b.beam([x - 7, y, height - 2], [x + 7, y, height - 2], 1, WOOD);
    for h in 0..7 {
        let r = if h < 2 { 5 } else { 4 - (h - 2) / 2 };
        for dx in -r..=r {
            for dy in -r..=r {
                let ring = dx * dx + dy * dy;
                if ring <= r * r && ring >= (r - 1) * (r - 1) {
                    b.put(x + dx, y + dy, height - 9 + h, BRASS);
                }
            }
        }
    }
    b.beam([x, y, height + 19], [x, y, height + 26], 0, BRASS);
}

pub(super) fn cathedral(b: &mut Builder<'_>) {
    belfry(b, -31, -81, 40);
    belfry(b, 31, -81, 46);
    // Tall clerestory over a nave and two transepts; the glass lights sit in
    // window mullions with openings between, above the encounter masonry.
    for (longitudinal, lo, hi, across, level) in [(true, -53i32, 87, 0, 4), (false, -81, 83, 28, 4)]
    {
        let xy = |along, side| {
            if longitudinal {
                [side + across, along]
            } else {
                [along, side + across]
            }
        };
        for along in lo..=hi {
            let rib = (along - lo).rem_euclid(16);
            for side in [-1, 1] {
                let [x, y] = xy(along, 19 * side);
                if rib < 3 {
                    b.slab([x, y, level], [x, y, level + 27], IRON);
                } else if !(7..=11).contains(&rib) || rib == 9 {
                    let colour = if rib % 3 == 0 {
                        GLASS[(along - lo).div_euclid(16) as usize % 4]
                    } else {
                        BASALT
                    };
                    b.slab([x, y, level + 16], [x, y, level + 25], colour);
                }
                b.slab([x, y, level + 26], [x, y, level + 27], BASALT);
            }
            for s in -20i32..=20 {
                let [x, y] = xy(along, s);
                let h = level + 28 + (20 - s.abs()) / 2;
                b.put(x, y, h, if rib == 0 { IRON } else { [59, 53, 65, 1] });
            }
        }
    }
    for s in [-1, 1] {
        // The west and east transepts end in octagonal devotional chapels.
        super::rock_shelf(b, [s * 77, 29, 3], [24, 23], 0);
    }
    route(b, [0, -118, 0], &CATHEDRAL, 6, Road::Causeway);
}
