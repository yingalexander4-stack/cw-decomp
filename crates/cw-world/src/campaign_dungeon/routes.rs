//! Give the hall planner's chosen passages physical edges. The same network may
//! fork toward the guardian or loop through an optional wing. No wall depends on
//! the party's progress, and the approaches of open sites retain their terrain.
mod grass_desert;
mod ocean_lava;
mod snow_jungle;

use super::{Builder, halls::{Hall, door_radius}, shade};
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Copy)]
pub(super) enum Style {
    Masonry,
    Palisade,
    Rubble,
    Timber,
    Ice,
    Iron,
    Sandstone,
    Reef,
    Basalt,
}

pub(super) fn style(site: usize, variant: usize) -> Option<Style> {
    match site {
        0..=5 => grass_desert::style(site, variant),
        6..=11 => snow_jungle::style(site, variant),
        12..=17 => ocean_lava::style(site, variant),
        _ => None,
    }
}

impl Style {
    /// The ordinary courts meet at open terraces. A waist-high coping and spaced
    /// posts mark their edges; the camera can look across both adjoining wards.
    fn terrace_edge(self, b: &mut Builder<'_>, [x, y, z]: [i32; 3]) {
        let (base, coping) = match self {
            Self::Timber | Self::Palisade => ([98, 73, 48, 1], [149, 111, 72, 1]),
            Self::Ice => ([142, 180, 198, 1], [215, 232, 237, 1]),
            Self::Iron => ([65, 68, 73, 1], [112, 106, 94, 1]),
            _ => (b.t.wall, b.t.trim),
        };
        let pier = (x + y).rem_euclid(8) == 0;
        for dz in 0..=3 {
            if dz == 2 && !pier {
                continue;
            }
            if matches!(
                b.zone.block(b.x + x, b.y + y, b.floor + z + dz)[3] & 31,
                0 | 2
            ) {
                b.put(x, y, z + dz, if dz == 3 { coping } else { base });
            }
        }
    }

    /// A low edge on a bridge or stair preserves the view of the next landmark.
    /// Across an exposed encounter court the same material forms a taller ward.
    fn section(self, b: &mut Builder<'_>, [x, y, z]: [i32; 3], yard: bool, overlook: bool) {
        let t = b.t;
        let s = x + y;
        let post = s.rem_euclid(6) == 0;
        let rock = (s.div_euclid(3).rem_euclid(5) - 2).abs();
        let (high, body, cap) = match self {
            Self::Masonry => (4 + i32::from(post), t.wall, t.trim),
            Self::Palisade => (5 + s.rem_euclid(2), [100, 73, 46, 1], [145, 111, 65, 1]),
            Self::Rubble => (3 + rock, shade(t.wall, -12), t.wall),
            Self::Timber => (3 + i32::from(post), [88, 63, 43, 1], [134, 96, 61, 1]),
            Self::Ice => (3 + rock, [123, 167, 190, 1], [212, 229, 232, 1]),
            Self::Iron => (4 + i32::from(post), [68, 71, 75, 1], [108, 103, 88, 1]),
            Self::Sandstone => (
                4 + i32::from(s.rem_euclid(9) < 2),
                t.wall,
                shade(t.wall, 20),
            ),
            Self::Reef => (3 + rock, shade(t.wall, -18), shade(t.trim, 6)),
            Self::Basalt => (
                3 + s.div_euclid(2).rem_euclid(3),
                shade(t.wall, -15),
                t.trim,
            ),
        };
        let high = if overlook {
            3 + i32::from(post)
        } else {
            high + i32::from(yard && !matches!(self, Self::Timber | Self::Iron)) * 2
        };
        let empty = |b: &Builder<'_>, h: i32| {
            matches!(b.zone.block(b.x + x, b.y + y, b.floor + h)[3] & 31, 0 | 2)
        };
        // The deck edge cantilevers one block from a full-width, five-block
        // walkway. Leave navigable water and lower decks below its fascia.
        if empty(b, z) {
            b.put(x, y, z, body);
        }
        for h in 1..=high {
            // The open side of a fighting yard looks across a balustrade.
            // A continuous top rail joins spaced piers without closing its view.
            if overlook && !post && h < 3 {
                continue;
            }
            let material = match self {
                Self::Iron if !post && h != 1 && h != 4 && s.rem_euclid(2) != 0 => continue,
                Self::Timber if !post && h == 2 => continue,
                Self::Palisade if h == 2 || h == 4 => shade(body, -12),
                Self::Masonry | Self::Sandstone if h == 1 => cap,
                _ if h == high => cap,
                _ if post => shade(body, -9),
                _ => body,
            };
            if empty(b, z + h) {
                b.put(x, y, z + h, material);
            }
        }
    }
}

/// Native burial galleries offer possible courses to the route finder. Restore
/// the surrounding stratum wherever the selected floor runs elsewhere.
pub(super) struct BuriedCut {
    pub at: [i32; 3],
    pub top: i32,
    pub stone: crate::surface::Block,
    pub surface: crate::surface::Block,
}

pub(super) struct Passages {
    style: Style,
    entry: [i32; 3],
    floors: HashSet<[i32; 3]>,
}

impl Passages {
    pub(super) fn new(style: Style, entry: [i32; 3]) -> Self {
        Self {
            floors: HashSet::new(),
            style,
            entry,
        }
    }

    pub(super) fn footprint(&self) -> HashSet<[i32; 2]> {
        self.floors.iter().map(|&[x, y, _]| [x, y]).collect()
    }

    pub(super) fn record(&mut self, x: i32, y: i32, z: i32) {
        self.floors.insert([x, y, z]);
    }

    /// Border the union of the actual floors. At bends, door landings and
    /// optional junctions, adjoining treads share clear space. Where decks
    /// cross at different heights, reserve the full six blocks of headroom.
    pub(super) fn finish(self, b: &mut Builder<'_>, halls: &[Hall], site: usize, variant: usize) {
        let mut gallery = HashSet::new();
        if !b.buried_cuts.is_empty() {
            gallery.extend(self.floors.iter().map(|&[x, y, _]| [x, y]));
        }
        for cut in std::mem::take(&mut b.buried_cuts) {
            let [x, y, base] = cut.at;
            if gallery.contains(&[x, y])
                || halls.iter().any(|h| {
                    (x - h.center[0]).abs() <= h.radii[0] + 1
                        && (y - h.center[1]).abs() <= h.radii[1] + 1
                })
            {
                continue;
            }
            if base <= cut.top {
                b.slab([x, y, base], [x, y, cut.top], cut.stone);
                b.put(x, y, cut.top, cut.surface);
            } else {
                b.slab([x, y, cut.top + 1], [x, y, base], crate::zone::AIR_BLOCK);
                b.put(x, y, cut.top, cut.surface);
            }
        }
        let entry = self.entry;
        let style = self.style;
        // The original grassland gatehouses span a nine-block carriageway.
        // Begin their wing walls beyond the inner arch.
        let (half_width, throat) = if matches!((site, variant), (1 | 2, 0)) {
            (4, 5)
        } else {
            (3, 1)
        };
        let mut rim = BTreeSet::new();
        for &[x, y, z] in &self.floors {
            for [dx, dy] in [[0, 1], [0, -1], [-1, 0], [1, 0]] {
                let (nx, ny) = (x + dx, y + dy);
                if (nx - entry[0]).abs() <= half_width && ny <= entry[1] + throat {
                    continue;
                }
                if halls.iter().any(|h| {
                    (h.center[2] - z).abs() < 8
                        && (nx - h.center[0]).abs() <= h.radii[0]
                        && (ny - h.center[1]).abs() <= h.radii[1]
                }) {
                    continue;
                }
                if (-6..=6).any(|dz| self.floors.contains(&[nx, ny, z + dz])) {
                    continue;
                }
                rim.insert([nx, ny, z]);
            }
        }
        for p in rim {
            if (site, variant) == (3, 2) {
                style.section(b, p, false, false);
            } else {
                style.terrace_edge(b, p);
            }
        }
        wards(b, halls, site, variant, style);
    }
}

/// Existing closed halls already have full walls and genuine door openings.
/// Open fort yards, piers and cut-rock courts instead enclose their fighting
/// space up to each planned doorway, without roofing it or filling its centre.
fn wards(b: &mut Builder<'_>, halls: &[Hall], site: usize, variant: usize, style: Style) {
    for (room, hall) in halls[..halls.len() - 1].iter().enumerate() {
        let enclosed = super::halls::enclosed(site, variant, room);
        let [cx, cy, z] = hall.center;
        let faces = [[1, 0], [0, 1], [-1, 0], [0, -1]];
        // Put the overlook on the face with the broadest original view.
        let overlook = if enclosed {
            None
        } else {
            (0..4).filter(|&face| {
                // The firing step looks over the working yards. The outward
                // face needs a full stockade, even if a wooded bank rises to it.
                let [nx, ny] = faces[face];
                !(site == 1 && matches!(style, Style::Palisade)) || cx * nx + cy * ny <= 0
            }).min_by_key(|&face| {
                let [nx, ny] = faces[face];
                let radius = hall.radii[face % 2];
                let end = hall.radii[(face + 1) % 2];
                (-end..=end)
                    .filter(|&offset| {
                        let x = b.x + cx + nx * radius + ny * offset;
                        let y = b.y + cy + ny * radius + nx * offset;
                        !matches!(b.zone.block(x, y, b.floor + z + 2)[3] & 31, 0 | 2)
                    })
                    .count()
            })
        };
        for (face, [nx, ny]) in faces.into_iter().enumerate() {
            let radius = hall.radii[face % 2];
            let end = hall.radii[(face + 1) % 2];
            for offset in -end..=end {
                if (site, variant) == (3, 2) && hall.doors[face] && (3..=4).contains(&offset.abs()) {
                    // The native arch spans nine blocks; the approach spans five.
                    // Mate the arch cheeks to the edging without a walk-through
                    // slit between the room wall and the flank of the passage.
                    let px = cx + nx * radius + ny * offset;
                    let py = cy + ny * radius + nx * offset;
                    b.slab([px, py, z + 1], [px, py, z + 5], b.t.trim);
                    continue;
                }
                if enclosed || (hall.doors[face] && offset.abs() <= door_radius(site, variant)) {
                    continue;
                }
                style.section(
                    b,
                    [
                        cx + nx * radius + ny * offset,
                        cy + ny * radius + nx * offset,
                        z,
                    ],
                    true,
                    Some(face) == overlook,
                );
            }
        }
    }
}
