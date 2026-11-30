//! The volcanic baths, glassworks and cathedral use different building plans:
//! a circuit of bath courts, a crooked production line and a cruciform basilica.
use super::{BASALT, BRASS, IRON, Point, RUST, Road, WOOD, furnace, route};
use crate::campaign_dungeon::{Block, Builder};
use crate::surface::Finish;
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

/// The nave climbs from the porch to the choir in broad, single-block steps.
/// Its transepts meet the two chapel landings at their existing elevations.
fn pavement_level(x: i32, y: i32) -> i32 {
    if x.abs() > 20 && (7..=50).contains(&y) {
        return 4 + if x < -44 { -1 } else { i32::from(x > 44) };
    }
    // Shallow altar steps carry the choir aisle. Their tapered sides meet the
    // transept pavement, so a procession can turn in from either chapel.
    let altar = ((y - 11).div_euclid(9)).clamp(0, 3);
    let taper = ((x.abs() - 6).max(0) + 1) / 2;
    let course = match y {
        ..=-53 => 1,
        -52..=-40 => 2,
        -39..=-26 => 3,
        -25..=45 => 4,
        46..=52 => 5,
        53..=59 => 6,
        _ => 7,
    };
    if y > 18 {
        course.max(4 + altar - taper)
    } else {
        course
    }
}

fn paving(x: i32, y: i32) -> Block {
    let (across, along) = if (7..=49).contains(&y) && x.abs() > 20 {
        (y - 28, x)
    } else {
        (x, y)
    };
    let offset = across.abs();
    // A pair of pale limestone bands flanks the processional aisle. The
    // staggered slate courses continue through the transepts to the chapel steps.
    if offset == 6 || offset == 15 {
        return Finish::Ashlar.apply([155, 145, 143, 1]);
    }
    let course = along.div_euclid(4);
    let stone = (across + (course & 1) * 4).div_euclid(8);
    let beds = if offset < 6 {
        [[106, 83, 91, 1], [119, 92, 94, 1], [111, 86, 90, 1]]
    } else {
        [[95, 90, 108, 1], [104, 100, 116, 1], [98, 95, 108, 1]]
    };
    Finish::Obsidian.apply(beds[(course + 2 * stone + stone.div_euclid(3)).rem_euclid(3) as usize])
}

fn cathedral_foundation(b: &mut Builder<'_>) {
    // The entire basilica rests on masonry. Grading its footprint before the
    // roof is built leaves the original landscape intact outside the walls.
    for y in -104i32..=91 {
        for x in -101i32..=101 {
            let nave = x.abs() <= 21;
            let transept = (-85..=87).contains(&x) && (7..=50).contains(&y);
            let porch = x.abs() <= 42 && (-94..=-68).contains(&y);
            let baptistry = (-84..=-38).contains(&x) && (-85..=-45).contains(&y);
            let dx = (x.abs() - 77).abs();
            let dy = (y - 29).abs();
            let chapel = dx <= 24 && dy <= 23 && dx + dy <= 37;
            if nave || transept || porch || baptistry || chapel {
                let level = if baptistry { 1 } else { pavement_level(x, y) };
                b.grade(x, y, b.floor + level, paving(x, y));
            }
        }
    }
}

/// A wrought candle wheel hangs from a roof rib above the open entrance aisle.
fn candle_wheel(b: &mut Builder<'_>, y: i32) {
    let level = pavement_level(0, y) + 8;
    let iron = Finish::Iron.apply(IRON);
    b.slab([0, y, level + 1], [0, y, 40], iron);
    for (dx, dy) in [(3, 0), (-3, 0), (0, 3), (0, -3)] {
        b.beam([0, y, level + 3], [dx, y + dy, level], 0, iron);
        b.put(dx, y + dy, level + 1, [233, 212, 157, 1]);
        b.put(dx, y + dy, level + 2, b.t.light);
    }
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) == 3 && dx.abs() + dy.abs() <= 5
                || dx.abs() == 2 && dy.abs() == 2
            {
                b.put(dx, y + dy, level, BRASS);
            }
        }
    }
    b.put(0, y, level, b.t.light);
    b.emitter([0, y, level], 0xd, -0.45, 0.0);
}

/// Fit the nave and transept paving between the finished encounter halls.
/// The crossing is a broad aisle on the same stepped foundation as the chapels.
pub(in crate::campaign_dungeon) fn finish_aisles(
    b: &mut Builder<'_>,
    halls: &[super::super::halls::Hall],
) {
    for y in [-52, -36, -20] {
        candle_wheel(b, y);
    }
    // Start inside the south gable: the last paving pass must not carve a
    // second portal back to the outside of the church.
    for y in -52i32..=77 {
        for x in -78i32..=78 {
            if x.abs() > 7 && (y - 28).abs() > 7 {
                continue;
            }
            let in_hall = halls.iter().any(|h| {
                (x - h.center[0]).abs() <= h.radii[0] + 1
                    && (y - h.center[1]).abs() <= h.radii[1] + 1
            });
            if !in_hall {
                let floor = pavement_level(x, y);
                b.put(x, y, floor, paving(x, y));
                for dz in 1..=7 {
                    b.put(x, y, floor + dz, crate::zone::AIR_BLOCK);
                }
            }
        }
    }
}

pub(super) fn cathedral(b: &mut Builder<'_>) {
    // The outcrop grading predates the walls; doing it afterwards used to
    // shear the roof and piers off the last bay of each transept.
    for s in [-1, 1] {
        super::rock_shelf(b, [s * 77, 29, 3], [24, 23], 0);
    }
    cathedral_foundation(b);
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
                    let ground = pavement_level(x, y);
                    let [px, py] = xy(along, 18 * side);
                    b.slab(
                        [px - 1, py - 1, ground],
                        [px + 1, py + 1, ground + 2],
                        BASALT,
                    );
                    b.slab([x, y, ground], [x, y, level + 27], IRON);
                    // A projecting capital carries each diagonal springer. A
                    // rib meets its partner beneath the ridge of the slate roof.
                    let [ix, iy] = xy(along, 17 * side);
                    b.slab([ix, iy, level + 22], [ix, iy, level + 25], BASALT);
                    if rib == 1 {
                        let mut last_rise = 0;
                        for inset in 0..=18 {
                            let [xx, yy] = xy(along, (18 - inset) * side);
                            let rise = ((inset as f32 / 18.0).sqrt() * 13.0).round() as i32;
                            b.slab(
                                [xx, yy, level + 23 + last_rise],
                                [xx, yy, level + 24 + rise],
                                Finish::Ashlar.apply(IRON),
                            );
                            last_rise = rise;
                        }
                    }
                } else {
                    // A tall open arcade supports each pointed clerestory window.
                    // The sill, stone jambs and central mullion connect the coloured
                    // glass to the fabric of the building on all four sides.
                    let from_center = (rib - 9).abs();
                    let arch = level + 10 + (6 - from_center) * 2 / 3;
                    b.slab(
                        [x, y, arch],
                        [x, y, level + 15],
                        Finish::Ashlar.apply(BASALT),
                    );
                    let [sx, sy] = xy(along, 20 * side);
                    b.put(sx, sy, level + 15, IRON);
                    for pane in 0..=9 {
                        let half = if pane < 5 { 5 } else { 10 - pane };
                        let border = from_center >= half || rib == 9 && pane < 8;
                        let colour = if border {
                            Finish::Ashlar.apply(IRON)
                        } else if pane == 2 || from_center == 2 || pane == 6 && from_center <= 3 {
                            GLASS[(along - lo).div_euclid(16) as usize % GLASS.len()]
                        } else {
                            continue;
                        };
                        b.put(x, y, level + 16 + pane, colour);
                    }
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
    route(b, [0, -118, 0], &CATHEDRAL, 6, Road::Causeway);

    // The clerestory stands on an enclosed nave and transepts. On a shallow
    // bank, the gaps between bare piers used to admit a walker to the choir
    // behind the early chapels. Build the lower wall before the encounter rooms
    // and their actual doorways are cut into the basilica.
    let inside = |x: i32, y: i32| {
        x.abs() <= 19 && (-53..=87).contains(&y)
            || (-81..=83).contains(&x) && (9..=47).contains(&y)
    };
    for y in -53..=87 {
        for x in -81..=83 {
            if !inside(x, y)
                || [[1, 0], [-1, 0], [0, 1], [0, -1]].into_iter()
                    .all(|[dx, dy]| inside(x + dx, y + dy))
            {
                continue;
            }
            let floor = pavement_level(x, y);
            b.slab([x, y, 0], [x, y, floor + 7], Finish::Obsidian.apply(BASALT));
            b.put(x, y, floor + 2, Finish::Ashlar.apply(IRON));
            b.put(x, y, floor + 8, Finish::Ashlar.apply(BASALT));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Finish;
    use crate::{World, campaign::chapters};

    #[test]
    fn seed_zero_cathedral_has_a_floor_under_each_arm_and_a_roof_over_its_chapels() {
        let mut world = World::new(0);
        let site = chapters(0)[5].dungeons[2];
        assert_eq!(site.variant, 3);
        let [zx, zy] = site.zone;
        let [cx, cy] = site.center();
        world.generate_zone(zx, zy);
        let zone = world.zone(zx, zy).unwrap();
        let geometry = zone.campaign_site.as_ref().unwrap();
        let datum = geometry.room_bounds(0).unwrap().0[2] - 1;
        let block = |x, y, z| zone.block(cx + x, cy + y, datum + z);
        for y in -53i32..=87 {
            for x in -81i32..=83 {
                if x.abs() > 18 && (y - 28).abs() > 18 {
                    continue;
                }
                assert!(
                    !matches!(block(x, y, 1)[3] & 31, 0 | 2),
                    "unsupported nave or transept at {x},{y}"
                );
            }
        }
        // Walk between the encounter areas over actual fitted paving, including
        // the two ends of the cross that formerly showed black native terrain.
        for (x, y) in [(0, -43), (-40, 30), (35, 24)] {
            let h = super::pavement_level(x, y);
            assert_eq!(block(x, y, h)[3] & 31, Finish::Obsidian as u8);
            for dz in 1..=4 {
                assert_eq!(block(x, y, h + dz)[3] & 31, 0, "blocked aisle at {x},{y}");
            }
        }
        for y in [-52, -36, -20] {
            let candle_height = super::pavement_level(0, y) + 10;
            for x in [-3, 3] {
                assert_eq!(block(x, y, candle_height)[3] & 31, 13);
            }
        }
        for x in [-77, 77] {
            let h = 4 + 28 + 20 / 2;
            assert!(
                !matches!(block(x, 28, h)[3] & 31, 0 | 2),
                "missing transept roof over the chapel at {x},28"
            );
        }
    }
}
