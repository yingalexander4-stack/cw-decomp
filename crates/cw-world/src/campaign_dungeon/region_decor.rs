//! Exterior walls and overhead bays of the campaign's regional rooms. Keep the aisles
//! and the middle of each wall clear for people, doors and moving patrols.
use super::{Block, Builder, shade};

#[derive(Clone, Copy)]
enum Bay {
    Arcade,   // shaded courts and open-air shrines
    Recess,   // carved rock, quarry and tomb galleries
    Timber,   // cabins, longhouses and timber lodges
    Rampart,  // castle wards and fortified outposts
    Pier,     // colonnades and stepped sea palaces
    Ironwork, // furnace galleries, piers and mine halls
}

/// Mixed expeditions keep their outdoor landings and only enclose occupied buildings.
/// Indices are the original authored route, including the locations kept as scenery.
pub(super) fn enclosed(site: usize, variant: usize, room: usize) -> bool {
    if variant == 3 {
        return match site {
            3 => matches!(room, 2 | 4 | 5), // cliff chapels between the open ledges
            4 => false, // irregular natural burrow walls are built into the sandstone
            5 => !matches!(room, 0 | 2 | 7 | 12), // collapsed galleries on the west face
            6 => matches!(room, 2 | 4),
            7 => !matches!(room, 0 | 4),
            8 => !matches!(room, 3 | 6),
            9 => matches!(room, 2 | 5),
            10 => matches!(room, 2 | 4),
            11 => !matches!(room, 0 | 4 | 7),
            12 => room >= 3,
            13 => matches!(room, 1 | 4 | 6),
            14 => !matches!(room, 0 | 1 | 4 | 6),
            15 => matches!(room, 1 | 3 | 5),
            16 => matches!(room, 1 | 3 | 4 | 5 | 8 | 9),
            17 => room != 0,
            _ => false,
        };
    }
    match (site, variant) {
        (3, 0) => matches!(room, 1 | 4), // oasis houses between the well and palm grove
        (3, 1) => matches!(room, 3 | 6), // garden pavilions
        (3, 2) => matches!(room, 1 | 3 | 5), // merchant halls fronting the caravan yards
        (4, 1) => false,                 // open quarry with small carved niches
        (4, 2) => matches!(room, 1 | 3 | 5 | 7), // tombs along the processional street
        (4, 0) | (5, _) => true,         // catacombs and pyramid burial chambers
        (6, 0) => room == 5,             // the final guardhouse on the mountain pass
        (6, 1) => false,                 // ice river and high crossing
        (6, 2) => matches!(room, 2 | 4), // border guard posts
        (7, 0) => matches!(room, 2 | 3 | 4 | 5 | 7),
        (7, 1) => matches!(room, 1 | 2 | 4 | 5 | 7),
        (7, 2) => matches!(room, 2 | 3 | 6), // burnt hall opens into the ruined yards
        (8, _) => true,                      // glacier castles
        (9, 0) => matches!(room, 2 | 5),     // watch huts along the canopy bridges
        (9, 1) => matches!(room, 3 | 5),     // head sawyer's hut and timber store
        (9, 2) => false,                     // exposed cliffs and suspended walks
        (10, 0) => room != 0 && room != 4,
        (10, 1) => room >= 2, // galleries below the mouth of the cenote
        (10, 2) => matches!(room, 2 | 3 | 5),
        (11, 1) => matches!(room, 2 | 6 | 9), // market warehouses along the open souk
        (11, _) => true,
        (12, 0) => room == 3, // keeper's cottage on the breakwater
        (12, 1) => room == 2, // dock storehouse
        (12, 2) => false,     // sea arches
        (13, 0) => matches!(room, 2 | 3 | 4), // gun deck
        (13, 1) => matches!(room, 3 | 4), // the remaining two intact holds
        (13, 2) => matches!(room, 2 | 3 | 7), // crews' quarters of the lashed ships
        (14, 0) => !matches!(room, 0 | 5 | 7), // Palace arcades flank tidal courts
        (14, 1) => matches!(room, 3 | 6), // galleries along amphitheatre walls
        (14, 2) => matches!(room, 2 | 6), // sluice houses off the aqueduct
        (15, 0) => matches!(room, 2 | 4),
        (15, 1) => room == 3, // harbour bonded store
        (15, 2) => false,     // pilgrim path through the ash fields
        (16, 0) => matches!(room, 2 | 3 | 5 | 8),
        (16, 1) => matches!(room, 2 | 7), // loading shed and engine house
        (16, 2) => false,                 // open sulfur vents
        (17, 0 | 1) => true,
        (17, 2) => matches!(room, 2 | 5), // gladiator quarters off the open pits
        _ => false,
    }
}

/// Small landmarks mark the edge of an outdoor fight without walling it in.
/// Trees, slips, water and rock faces already built by the site make its other edges.
fn outdoor(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    [x, y, z]: [i32; 3],
    [rx, ry]: [i32; 2],
) {
    let t = b.t;
    let side = if room % 2 == 0 { 1 } else { -1 };
    let (xx, yy) = (x + side * (rx - 2), y + ry - 2);
    match site {
        4 | 6 | 15 | 16 | 17 => {
            // Split rock lip, exposed sulfur vein or snowcap on one side of the trail.
            let material = match site {
                4 => [155, 124, 90, 1],
                6 => [184, 205, 216, 1],
                _ => [71, 60, 60, 1],
            };
            b.slab([xx - 2, yy - 1, z], [xx + 2, yy + 2, z + 1], material);
            b.slab([xx, yy, z + 2], [xx + 1, yy + 1, z + 3], material);
            let cap = if site == 16 && variant == 2 {
                [208, 172, 67, 1]
            } else if site == 6 {
                [230, 236, 238, 1]
            } else {
                shade(material, 12)
            };
            b.put(xx, yy, z + 4, cap);
        }
        9 | 13 => {
            // Mooring bollards on the decks; short rope posts on a canopy landing.
            for dy in [-3, 3] {
                b.slab([xx, yy - dy, z + 1], [xx + 1, yy - dy + 1, z + 3], t.wall);
                b.slab([xx, yy - dy, z + 2], [xx + 1, yy - dy + 1, z + 2], t.trim);
            }
        }
        _ => {
            // A single way lamp in the court, garden, wharf or exposed gallery.
            b.slab([xx, yy, z + 1], [xx, yy, z + 4], t.wall);
            b.put(xx, yy, z + 5, t.light);
            b.put(xx, yy, z + 6, t.trim);
        }
    }
}

/// Pick the architecture of an individual wing, with the local material from the
/// site's own theme. A large site can include both covered and open rooms.
pub(super) fn dress_room(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    [x, y, z]: [i32; 3],
    [rx, ry]: [i32; 2],
) {
    if !enclosed(site, variant, room) {
        outdoor(b, site, variant, room, [x, y, z], [rx, ry]);
        return;
    }
    use Bay::*;
    let end_room = room % 3 == 2;
    let bay = match site {
        3 if variant == 2 && end_room => Rampart, // caravanserai walls and shade galleries
        3 => Arcade,
        4 | 5 => Recess,
        6 if variant == 0 || variant == 1 && end_room => Recess,
        6 if variant >= 2 => Timber,
        6 | 8 => Rampart,
        7 | 9 | 13 => Timber,
        10 if variant == 1 => Recess, // rooms lining the cenote
        10 => Pier,
        11 if variant == 1 => Arcade, // loggias off the market
        11 | 14 => Pier,
        12 if variant == 2 => Recess, // inhabited caves near the sea arch
        12 if matches!(variant, 1 | 3) => Timber,
        12 => Rampart,
        15 if variant == 1 => Ironwork,
        15 if matches!(variant, 2 | 3) => Pier,
        15 => Rampart,
        16 if variant == 0 && end_room => Recess,
        16 => Ironwork,
        17 if variant == 1 => Ironwork,
        17 if variant >= 2 => Pier,
        17 => Rampart,
        _ => return,
    };
    let t = b.t;
    let beam: Block = match bay {
        Timber if matches!(site, 6 | 7) => [88, 60, 44, 1],
        Timber if site == 9 => [94, 78, 43, 1],
        Timber => [90, 68, 48, 1],
        Ironwork => [73, 67, 69, 1],
        _ => t.trim,
    };
    let cap = match site {
        6..=8 => [221, 229, 232, 1],
        9 => [61, 105, 57, 1],
        13 => t.trim,
        _ => t.accent,
    };
    // All elevations below a fighting deck must fit entirely between decks.
    let top = if site == 13 && z < 0 { 6 } else { 8 };
    for along_x in [true, false] {
        let (span, perpendicular) = if along_x { (rx, ry) } else { (ry, rx) };
        for side in [-1, 1] {
            for u in -span..=span {
                let (xx, yy) = if along_x {
                    (x + u, y + side * perpendicular)
                } else {
                    (x + side * perpendicular, y + u)
                };
                if u.abs() <= 4 {
                    continue;
                }
                let post = (span - u.abs()) % 6 == 0;
                let stripe = if (u + room as i32).rem_euclid(5) == 0 {
                    shade(beam, -8)
                } else {
                    beam
                };
                match bay {
                    Arcade => {
                        if post {
                            b.slab([xx, yy, z + 1], [xx, yy, z + top], beam);
                        }
                        // Canvas slopes over the inside of a shaded side bay.
                        if along_x && u.abs() > 6 {
                            for inset in 0..=3 {
                                b.put(
                                    xx,
                                    yy - side * inset,
                                    z + top + 1 - inset / 2,
                                    if (u + room as i32).rem_euclid(6) < 3 {
                                        cap
                                    } else {
                                        t.trim
                                    },
                                );
                            }
                        }
                    }
                    Recess => {
                        // Pilasters and projecting capitals cut into the rock surround.
                        if post {
                            b.slab([xx, yy, z + 1], [xx, yy, z + top], shade(t.wall, -17));
                            b.put(xx, yy, z + 2, beam);
                        }
                        let inset = i32::from(post || (span - u.abs()).rem_euclid(6) == 1);
                        b.put(
                            xx - if along_x { 0 } else { side * inset },
                            yy - if along_x { side * inset } else { 0 },
                            z + top,
                            stripe,
                        );
                        if post && along_x {
                            b.put(xx, yy, z + 5, t.light);
                        }
                    }
                    Timber => {
                        if post {
                            b.slab([xx, yy, z + 1], [xx, yy, z + top], beam);
                        } else {
                            b.put(xx, yy, z + 3, stripe);
                        }
                        b.put(xx, yy, z + top, cap);
                        if along_x && u.abs() > 6 && site != 13 {
                            b.put(xx, yy - side, z + top + 1, shade(cap, -8));
                            b.put(xx, yy - 2 * side, z + top + 2, cap);
                        }
                    }
                    Rampart => {
                        b.put(xx, yy, z + top, beam);
                        if u.rem_euclid(5) < 3 {
                            b.put(xx, yy, z + top + 1, t.wall);
                            b.put(xx, yy, z + top + 2, cap);
                        }
                    }
                    Pier => {
                        if post {
                            b.slab([xx, yy, z + 1], [xx, yy, z + top], beam);
                            b.put(xx, yy, z + top - 1, cap);
                        }
                        b.put(xx, yy, z + top + 1, stripe);
                        if !post && u.rem_euclid(3) == 0 {
                            b.put(xx, yy, z + 5, cap);
                        }
                    }
                    Ironwork => {
                        if post {
                            b.slab([xx, yy, z + 1], [xx, yy, z + top + 1], beam);
                            b.put(xx, yy, z + top - 1, t.light);
                        }
                        b.put(xx, yy, z + top, stripe);
                        b.put(xx, yy, z + 3, if post { t.trim } else { beam });
                    }
                }
            }
        }
    }
}

/// In an outdoor expedition the locked room is part of the landmark itself: an ore
/// grotto at the bottom of a quarry, a vent chamber in the sulfur works, a beacon or
/// a shrine. Dress the actual seal without changing its doors or the reserve aisle.
pub(super) fn guardian_facade(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    [cx, cy, floor]: [i32; 3],
    radius: i32,
    doors: [bool; 4],
) {
    if site == 13 {
        return;
    } // The captain's cabin fits under the ship's upperworks.
    let natural = matches!(
        (site, variant),
        (3, 0 | 1 | 3)
            | (4, 1 | 3)
            | (6, 0 | 1)
            | (9, 2)
            | (10, 1)
            | (12, 2)
            | (15, 2)
            | (16, 0 | 2)
    );
    let beacon = site == 12 && variant != 2;
    let shrine = matches!((site, variant), (9, _) | (10, _) | (15, 2));
    if !natural && !beacon && !shrine {
        return;
    }
    let t = b.t;
    let material = match (site, variant) {
        (3 | 4, _) => [171, 136, 85, 1],
        (6, _) => [149, 165, 177, 1],
        (9, _) => [80, 105, 69, 1],
        (10, _) => [138, 129, 94, 1],
        (12, 2) => [107, 114, 109, 1],
        (15 | 16, _) => [75, 67, 61, 1],
        _ => t.wall,
    };
    let height = super::gate::HEIGHT;
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let edge = dx.abs().max(dy.abs());
            let along = dx.abs().min(dy.abs());
            let (x, y) = (cx + dx, cy + dy);
            let doorway = doors[super::gate::face(dx, dy)];
            if natural {
                // Three intersecting mineral outcrops crown the vault at irregular heights.
                // A shallow crest and weathered outer corners soften the rectangular base.
                let seam = (3 * dx + 2 * dy + variant as i32)
                    .div_euclid(7)
                    .rem_euclid(4);
                let crest = if edge >= radius - 2 {
                    0
                } else {
                    [
                        (dx + radius / 3, dy - radius / 4),
                        (dx - radius / 2, dy + radius / 3),
                        (dx + 2, dy + 2),
                    ]
                    .into_iter()
                    .map(|(px, py)| (4 - px.abs().max(py.abs()) / 3).clamp(0, 3))
                    .max()
                    .unwrap()
                };
                let cap = match (site, variant, seam) {
                    (6, _, _) => [220, 232, 237, 1],
                    (16, 2, 0) => [195, 169, 65, 1],
                    _ => shade(material, (seam * 4 - 4) as i16),
                };
                b.slab([x, y, floor + height], [x, y, floor + height + crest], cap);
                if edge == radius && (!doorway || along > 6) {
                    for dz in 1..height {
                        let course = (2 * dx + dy + 3 * dz).div_euclid(8).rem_euclid(5);
                        b.put(x, y, floor + dz, shade(material, (3 * course - 6) as i16));
                    }
                }
            } else if beacon {
                // Whitewashed bands and lantern glass around the keeper's tower base.
                if edge == radius && (!doorway || along > 6) {
                    for dz in 1..height {
                        let mat = if dz == height - 2 && along % 6 == 1 {
                            t.light
                        } else if dz % 5 < 2 {
                            t.accent
                        } else {
                            t.trim
                        };
                        b.put(x, y, floor + dz, mat);
                    }
                }
                if edge < radius && edge >= radius - 3 {
                    b.put(x, y, floor + height + 1, t.trim);
                }
            } else if shrine && edge >= radius - 3 && (!doorway || along > 5) {
                b.put(x, y, floor + height + 1, t.trim);
                if edge < radius && edge >= radius - 2 {
                    b.put(x, y, floor + height + 2, t.accent);
                }
            }
        }
    }
}
