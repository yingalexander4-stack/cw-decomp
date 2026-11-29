//! Shallow structural relief for the surfaces that face a furnished fighting room.
//! Slits can open through freestanding ordinary walls. Guardian shells retain
//! their full backing until the door trigger fires.
use super::{Builder, DIRS, Hall};
use crate::surface::{Block, Finish};

#[derive(Clone, Copy)]
enum Frame {
    Ashlar,     // alternating stone courses, projecting arch stones and sill
    HalfTimber, // sill, uprights and diagonal braces between infill panels
    Sandstone,  // battered jambs and a stepped lintel over a blind recess
    Hull,       // frames and grown knees under a ship's deck beams
    Arcade,     // springers, arch ring and capital over a shaded recess
    Iron,       // stanchions with riveted gussets and a flanged upper girder
    Lancet,     // pointed blind arches recessed between ribbed piers
}

impl Frame {
    fn at(site: usize, variant: usize) -> Self {
        match (site, variant) {
            (13, _) => Self::Hull,
            (17, 3) | (2, 3) => Self::Lancet,
            (16, _) | (17, 0 | 1) | (15, 0 | 1) => Self::Iron,
            (0 | 1 | 7 | 9, _) | (6, 2 | 3) | (12, 1..=3) => Self::HalfTimber,
            (3..=5, _) => Self::Sandstone,
            (10 | 11 | 14, _) | (15, 2 | 3) => Self::Arcade,
            _ => Self::Ashlar,
        }
    }

    fn finish(self, site: usize) -> Finish {
        match self {
            Self::HalfTimber | Self::Hull => Finish::Planks,
            Self::Sandstone => Finish::Sandstone,
            Self::Iron => Finish::Iron,
            Self::Lancet if site == 17 => Finish::Obsidian,
            _ => Finish::Ashlar,
        }
    }
}

/// Each half-wall has one bay. Mirroring the bays puts intact piers on both
/// sides of the central opening, even on a wall as short as a ship's cabin.
struct Bay {
    offset: i32, // signed distance from the midpoint of the bay
    span: i32,   // distance from the midpoint to its jamb
    z: i32,
    high: i32,
}

/// Thickness in front of the wall face and colour of the exposed stone/timber.
fn profile(frame: Frame, bay: &Bay, wall: Block, trim: Block) -> (i32, Block) {
    let d = bay.offset.abs();
    let jamb = bay.span;
    let z = bay.z;
    let h = bay.high;
    let shade = super::super::shade;
    match frame {
        Frame::HalfTimber => {
            let wood = shade(wall, -18);
            if d == jamb || z == 1 || z == h {
                (1, wood)
            } else if (z == h - 1 && d == jamb - 1) || (z == h - 2 && d == jamb - 2) {
                (1, trim) // braces meet the posts beneath the wall plate
            } else if z == d + 2 && d < jamb {
                (1, wood)
            } else {
                (0, wall)
            }
        }
        Frame::Hull => {
            // A grown knee follows the change of direction at the deck head.
            if d == jamb && z > 1 || z == 2 || z == h {
                (1, shade(wall, -12))
            } else if d == jamb - 1 && z >= h - 1 {
                (2, trim)
            } else {
                (0, wall)
            }
        }
        Frame::Sandstone => {
            if d == jamb && (z <= 2 || z == h - 1) {
                (2, trim)
            } else if d == jamb || (d == jamb - 1 && z >= h - 2) || (d == jamb - 2 && z >= h - 1) {
                (1, shade(trim, -9))
            } else if z == h {
                (1, trim)
            } else if z == 2 && d <= jamb - 2 {
                (1, shade(wall, 12)) // shelf below the recessed stone tablet
            } else {
                (0, wall)
            }
        }
        Frame::Arcade | Frame::Ashlar | Frame::Lancet => {
            let pointed = matches!(frame, Frame::Lancet);
            let rise = if pointed {
                d + 1
            } else {
                (d * d + jamb) / (2 * jamb) + 1
            };
            let arch = (h - rise).max(3);
            let pier = d == jamb && z <= arch;
            if pier && (z == 1 || z == arch) {
                (2, trim)
            } else if pier
                || z == arch
                || (matches!(frame, Frame::Arcade) && d == jamb - 1 && z == 2)
            {
                (
                    1,
                    if d == 0 || pier {
                        trim
                    } else {
                        shade(trim, -9)
                    },
                )
            } else if z == 1 && matches!(frame, Frame::Ashlar) {
                (1, shade(wall, 3))
            } else {
                (0, wall)
            }
        }
        Frame::Iron => {
            let flange = shade(trim, -21);
            if z == h || d == jamb && (z == 1 || z == h - 1) {
                (2, flange)
            } else if d == jamb || z == h - 2 && d >= jamb - 1 || z == h - 1 && d >= jamb - 2 {
                (1, flange)
            } else if z == 2 && d >= jamb - 2 {
                (1, trim) // broad bolted footplate
            } else {
                (0, wall)
            }
        }
    }
}

pub(super) fn dress(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    hall: &Hall,
    boss: bool,
) {
    let frame = Frame::at(site, variant);
    let shape = super::RoomShape::at(site, variant, room);
    let door_half = if boss || (site, variant) == (3, 2) {
        4
    } else {
        super::door_radius(site, variant)
    };
    let finish = frame.finish(site);
    let [cx, cy, base] = hall.center;
    // Rubble or a rising bank can put a window within jumping reach. Divide
    // guided wards' tall arrow loops with an iron tie, leaving light above and below.
    let barred = super::super::guided_route(site / 3, site % 3, variant);
    let slit = if barred { 4..=6 } else { 3..=5 };
    let alignment = super::super::furnishings::decoration_alignment(room, variant, site, b.x);
    let h = if boss {
        super::super::gate::HEIGHT - 1
    } else if site == 13 {
        6
    } else {
        8
    };
    for (face, [nx, ny]) in DIRS.into_iter().enumerate() {
        let span = hall.radii[1 - face % 2];
        // Carve two equal bays between the jamb and the corner.
        let half = (span - 5) / 2;
        let panel = super::super::furnishings::panel_center(site, room, span, alignment, face)
            .map(|u| if face % 2 == 0 { u } else { -u });
        for along in -span..=span {
            let tangent = if ny == 0 { along } else { -along };
            let r = shape.wall_depth(hall.radii, face, tangent);
            let x = cx + nx * r + ny * along;
            let y = cy + ny * r + nx * along;
            // A returning wall of an L-shaped ward can face across a door
            // several steps inside the room. A projecting pier on that return
            // steals camera space even though it belongs to a different face.
            let flush_landing = (site, variant) == (2, 3) && shape != super::RoomShape::Rectangle && {
                let (dx, dy) = (x - cx, y - cy);
                (dx.abs() <= door_half + 2 && hall.doors[if dy >= 0 { 1 } else { 3 }])
                    || (dy.abs() <= door_half + 2 && hall.doors[if dx >= 0 { 0 } else { 2 }])
            };
            let uninterrupted = b.planned_routes && !hall.doors[face];
            let signed = if uninterrupted {
                let spacing = (2 * span / 3).max(3);
                (along + spacing / 2).rem_euclid(spacing) - spacing / 2
            } else {
                along.abs() - (half + 5)
            };
            for dz in 1..=h {
                let z = base + dz;
                let block = b.zone.block(b.x + x, b.y + y, b.floor + z);
                if block[3] & 31 != 1 {
                    continue;
                } // preserve historic openings and emissive fixtures
                b.put(x, y, z, finish.apply(block));
                if flush_landing || (!uninterrupted && along.abs() <= door_half)
                    || signed.abs() > half
                    || panel.is_some_and(|at| {
                        (at - along).abs() <= 4 && dz >= 3 && dz <= if site == 13 { 6 } else { 8 }
                    })
                {
                    continue;
                }
                let bay = Bay {
                    offset: signed,
                    span: half,
                    z: dz,
                    high: h,
                };
                let (depth, material) = profile(frame, &bay, b.t.wall, b.t.trim);
                let inset = bay.offset.abs();

                if matches!(frame, Frame::Ashlar) && inset == 0 && slit.contains(&dz) {
                    // A narrow splayed arrow slit is open only in a freestanding
                    // ordinary curtain wall. In a bank or locked hall it is blind.
                    if !boss && b.zone.block(b.x + x + nx, b.y + y + ny, b.floor + z)[3] & 31 == 0 {
                        let material = if barred && dz == 5 {
                            Finish::Iron.apply([87, 82, 71, 1])
                        } else {
                            super::DRY_AIR
                        };
                        b.put(x, y, z, material);
                    } else {
                        b.put(x, y, z, finish.apply(super::super::shade(block, -26)));
                    }
                } else if matches!(frame, Frame::Lancet)
                    && inset <= 2
                    && dz >= 3
                    && dz + inset < h - 1
                {
                    // Glazing sits one block behind the tracery. Run a mullion up
                    // the centre and split it into small stone branches at the head.
                    let glass = if (along < 0) ^ (site == 17) {
                        [82, 112, 137, 1]
                    } else {
                        [141, 81, 88, 1]
                    };
                    let lead = if inset == 0 || dz + inset == h - 3 {
                        finish.apply(b.t.trim)
                    } else {
                        glass
                    };
                    b.put(x, y, z, lead);
                    if inset == 0 && dz < h - 3 {
                        b.put(x - nx, y - ny, z, finish.apply(b.t.trim));
                    }
                }
                // The lowest courses project one block at most. The second course
                // of a capital can reach farther overhead without stealing floor.
                let depth = if dz < 6 { depth.min(1) } else { depth };
                for inset in 1..=depth {
                    let (xx, yy) = (x - nx * inset, y - ny * inset);
                    let current = b.zone.block(b.x + xx, b.y + yy, b.floor + z);
                    if current[3] & 31 == 0 {
                        b.put(xx, yy, z, finish.apply(material));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{campaign_dungeon::THEMES, zone::Zone};

    #[test]
    fn raised_wall_profiles_preserve_door_clearance_guardian_shell_and_lights() {
        // Exercise each profile on both sides of the guardian trigger. A builder
        // can reach the same vocabulary from a number of chapter/variant pairs.
        for (site, variant) in [(2, 0), (7, 0), (5, 0), (13, 0), (10, 0), (16, 1), (17, 3)] {
            for boss in [false, true] {
                let mut zone = Zone::new(0, 0);
                let mut builder = Builder {
                    zone: &mut zone,
                    x: 128,
                    y: 128,
                    floor: 20,
                    t: THEMES[site],
                    marked: None,
                    buried_cuts: Vec::new(),
                    planned_routes: false,
                    lots: Vec::new(),
                };
                let hall = Hall {
                    center: [0, 0, 0],
                    radii: [18, 18],
                    doors: [true; 4],
                };
                for [nx, ny] in DIRS {
                    for u in -18i32..=18 {
                        if u.abs() <= 4 {
                            continue;
                        }
                        builder.slab(
                            [nx * 18 + ny * u, ny * 18 + nx * u, 1],
                            [nx * 18 + ny * u, ny * 18 + nx * u, 9],
                            builder.t.wall,
                        );
                    }
                }
                let lamp = builder.t.light;
                builder.put(18, 10, 4, lamp);
                dress(&mut builder, site, variant, 0, &hall, boss);
                assert_eq!(zone.block(146, 138, 24), lamp);
                if site == 2 && !boss {
                    let mut slits = 0;
                    for [nx, ny] in DIRS {
                        for u in -17i32..=17 {
                            if u.abs() <= 4 {
                                continue;
                            }
                            let x = 128 + nx * 18 + ny * u;
                            let y = 128 + ny * 18 + nx * u;
                            if zone.block(x, y, 24)[3] & 31 == 0 {
                                assert_ne!(zone.block(x, y, 23)[3] & 31, 0, "jumpable window sill");
                                assert_eq!(zone.block(x, y, 25)[3] & 31, Finish::Iron as u8, "missing crossbar");
                                assert_eq!(zone.block(x, y, 26)[3] & 31, 0, "blocked upper arrow slit");
                                slits += 1;
                            }
                        }
                    }
                    assert!(slits > 0, "the curtain wall should still admit daylight");
                }
                let mut raised = 0;
                for [nx, ny] in DIRS {
                    for u in -17i32..=17 {
                        for z in 1..=8 {
                            let voxel = |r| {
                                zone.block(128 + nx * r + ny * u, 128 + ny * r + nx * u, 20 + z)
                            };
                            if u.abs() <= 4 {
                                assert_eq!(voxel(18)[3] & 31, 0);
                                assert_eq!(voxel(17)[3] & 31, 0);
                            } else if boss {
                                assert_ne!(voxel(18)[3] & 31, 0, "opening in a guardian wall");
                            }
                            if u.abs() < 16 && z < 6 {
                                assert_eq!(
                                    voxel(16)[3] & 31,
                                    0,
                                    "low projection reaches combat aisle"
                                );
                            }
                            if u.abs() < 17 && Finish::face_slot(voxel(17)) != 0 {
                                raised += 1;
                            }
                        }
                    }
                }
                assert!(
                    raised > 65,
                    "wall profile has too little physical relief, site {site}: {raised}"
                );
            }
        }
    }
}
