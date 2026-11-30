//! A reward off the principal route. Reserve the landing and the cul-de-sac
//! against every encounter and selected passage before laying any blocks.
use super::{
    Builder,
    halls::{Hall, RoomShape},
    routes::{self, Style},
};
use crate::{campaign::Dungeon, surface::Finish};
use std::collections::HashSet;

const AXES: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const DRY: [u8; 4] = [255, 255, 255, 0x40];

#[derive(Clone, Copy, Debug)]
pub struct TreasureBranch {
    pub source_room: usize,
    /// Absolute world blocks at floor height.
    pub mouth: [i32; 3],
    pub chest: [i32; 3],
}

#[derive(Clone, Copy)]
pub(super) struct Branch {
    pub room: usize,
    mouth: [i32; 2],
    face: usize,
    length: i32,
}

impl Branch {
    fn point(self, step: i32, side: i32) -> [i32; 2] {
        let [nx, ny] = AXES[self.face];
        [
            self.mouth[0] + nx * step - ny * side,
            self.mouth[1] + ny * step + nx * side,
        ]
    }

    // A passage opens into a broader chamber with clipped back corners.
    fn radius(self, step: i32) -> i32 {
        if step < self.length / 2 {
            5
        } else {
            8 - (step - (self.length - 3)).max(0)
        }
    }

    fn projections(self, x: i32, y: i32) -> (i32, i32) {
        let [nx, ny] = AXES[self.face];
        let [dx, dy] = [x - self.mouth[0], y - self.mouth[1]];
        (nx * dx + ny * dy, nx * dy - ny * dx)
    }

    /// Keep the whole prop or composed voxel fitting clear of the entrance.
    /// Include a few open steps inside the ward for turning into the gallery.
    pub(super) fn reserves(self, [x, y]: [i32; 2], half: [i32; 2]) -> bool {
        let (step, side) = self.projections(x, y);
        let depth = half[self.face % 2];
        let width = half[1 - self.face % 2];
        step + depth >= -8
            && step - depth <= self.length
            && side.abs() <= width + self.radius(step.clamp(0, self.length)) + 1
    }

    fn fits(self, halls: &[Hall], lanes: &HashSet<[i32; 2]>, extent: [i32; 2]) -> bool {
        let bounds = [
            self.point(1, -10),
            self.point(1, 10),
            self.point(self.length + 1, -10),
            self.point(self.length + 1, 10),
        ];
        if bounds
            .iter()
            .any(|p| p[0].abs() > extent[0] || p[1].abs() > extent[1])
        {
            return false;
        }
        if halls.iter().enumerate().any(|(i, h)| {
            if i == self.room {
                return false;
            }
            let (u, v) = self.projections(h.center[0], h.center[1]);
            let reach = h.radii[self.face % 2];
            let width = h.radii[1 - self.face % 2];
            u + reach >= 0 && u - reach <= self.length + 2 && v.abs() <= width + 10
        }) {
            return false;
        }
        (0..=self.length + 1).all(|u| {
            let width = self.radius(u.clamp(0, self.length)) + 2;
            (-width..=width).all(|v| !lanes.contains(&self.point(u, v)))
        })
    }

    /// The four courses cleared behind the arch must lie inside the source
    /// ward. A flat slice at the face of an L-shaped hall can sit on a narrow
    /// projecting lip, with an exterior return wall immediately behind it.
    fn has_landing(self, hall: Hall, shape: RoomShape) -> bool {
        (-4..0).all(|step| {
            (-self.radius(step)..=self.radius(step)).all(|side| {
                let [x, y] = self.point(step, side);
                shape.interior(hall.radii, x - hall.center[0], y - hall.center[1])
            })
        })
    }

    /// A hanging crest makes the reward readable down the axis of the side
    /// passage. The fabric, relief and rail stand proud of the rear wall.
    fn dress_coffer(self, b: &mut Builder<'_>, chapter: usize, floor: i32, eave: i32) {
        let bronze = Finish::Iron.apply([188, 148, 84, 1]);
        let fabric = super::shade(b.t.accent, -10);
        let crest = [
            [".#.#.", ".###.", "#####", ".###.", "..#.."], // crown
            ["..#..", ".#.#.", "#...#", ".#.#.", "..#.."], // sun disk
            ["#.#.#", ".###.", "#####", ".###.", "#.#.#"], // snow crystal
            ["...##", "..###", ".###.", "#.#..", ".#..."], // leaf
            ["..#..", ".###.", "..#..", "#.#.#", ".###."], // anchor
            [".###.", "#####", "..#..", "..#..", "..#.."], // forge hammer
        ][chapter];
        let rod = eave - 1;
        // In the lowest ship cabins hang the relief against the bulkhead so
        // the bottom of the anchor stays clear of the opened chest lid.
        let backing = self.length - i32::from(eave >= 9);
        for side in -4i32..=4 {
            let [x, y] = self.point(backing, side);
            b.put(x, y, floor + rod, bronze);
            if side.abs() > 3 {
                continue;
            }
            let drop = 6 - side.abs() / 2;
            b.slab([x, y, floor + rod - drop], [x, y, floor + rod - 1], fabric);
            for (row, line) in crest.iter().enumerate() {
                if side.abs() > 2 || line.as_bytes()[(side + 2) as usize] != b'#' {
                    continue;
                }
                let [px, py] = self.point(backing - 1, side);
                b.put(px, py, floor + rod - 1 - row as i32, bronze);
            }
        }
        for sign in [-1, 1] {
            let side = 4 * sign;
            let [x, y] = self.point(self.length - 2, side);
            b.slab([x, y, floor + 2], [x, y, floor + 4], bronze);
            b.put(x, y, floor + 5, b.t.light);
            b.emitter([x, y, floor + 5], 0xd, 0.3, 0.);
        }
        for step in self.length - 7..=self.length - 1 {
            for side in -3i32..=3 {
                let [x, y] = self.point(step, side);
                let border = side.abs() == 3 || step == self.length - 7;
                b.put(x, y, floor, if border { bronze } else { fabric });
            }
        }
    }

    pub(super) fn build(
        self,
        b: &mut Builder<'_>,
        d: Dungeon,
        floor: i32,
        native_statics: usize,
        native_props: usize,
    ) -> TreasureBranch {
        let site = d.chapter * 3 + d.slot;
        let style = routes::style(site, d.variant).unwrap();
        let timber = matches!(style, Style::Timber | Style::Palisade) || site == 13;
        let finish = match style {
            _ if timber => Finish::Planks,
            Style::Rubble | Style::Sandstone => Finish::Sandstone,
            Style::Iron => Finish::Iron,
            Style::Basalt => Finish::Obsidian,
            _ => Finish::Ashlar,
        };
        let stone = finish.apply(b.t.wall);
        let trim = finish.apply(b.t.trim);
        let roof = if site == 2 {
            Finish::Ashlar.apply([88, 102, 115, 1])
        } else if timber {
            Finish::Planks.apply(super::shade(b.t.wall, -22))
        } else {
            trim
        };
        let eave = if site == 13 { 7 } else { 10 };
        // Furnishings placed before the walls may sit against the selected face.
        // Preserve the native prefix used by the save format.
        let obstructs = |x: i64, y: i64, z: i64, margin: i32| {
            let (step, side) = self.projections((x >> 16) as i32 - b.x, (y >> 16) as i32 - b.y);
            (-4 - margin..=self.length + margin).contains(&step)
                && side.abs() <= self.radius(step.clamp(0, self.length)) + margin
                && ((z >> 16) as i32 - b.floor - floor).abs() <= eave + 2
        };
        let mut i = 0;
        b.zone.statics.retain(|s| {
            let keep = i < native_statics
                || !obstructs(
                    s.x,
                    s.y,
                    s.z,
                    (s.scale[0].max(s.scale[1]) * 0.5).ceil() as i32,
                );
            i += 1;
            keep
        });
        let mut j = 0;
        b.zone.props.retain(|p| {
            let keep = j < native_props || !obstructs(p.x, p.y, p.z, 1);
            j += 1;
            keep
        });
        for step in -4..=self.length {
            let radius = self.radius(step);
            for side in -radius..=radius {
                let [x, y] = self.point(step, side);
                let jamb = side.abs() == radius
                    || (step == self.length / 2 && side.abs() > self.radius(step - 1))
                    || step == self.length;
                let pitch = (radius - side.abs()) / 3;
                let high = if timber {
                    eave + pitch
                } else {
                    eave + i32::from(pitch > 0)
                };
                // A ship carries its supplies in a tender moored alongside.
                // The boarding gangway is open to the sky; the boat's hull
                // narrows into a keel beneath the broader cabin.
                let gangway = site == 13 && (1..self.length / 2).contains(&step);
                if site == 13 && step >= self.length / 2 {
                    let keel = (radius - side.abs() + 1)
                        .min(2 * (step - self.length / 2) + 1)
                        .min(2 * (self.length - step) + 1)
                        .min(5);
                    b.slab([x, y, floor - keel], [x, y, floor - 1], roof);
                } else if step >= 0 && !gangway {
                    // Anchor on the first solid course below the new floor. Timber
                    // annexes over water stand on piles; reef and castle bays rest
                    // on masonry piers so the undercroft stays open between them.
                    let pier = side.abs() == radius && (step % 5 == 0 || step == self.length);
                    for dz in 1..=if pier { 42 } else { 2 } {
                        if !matches!(
                            b.zone.block(b.x + x, b.y + y, b.floor + floor - dz)[3] & 31,
                            0 | 2
                        ) {
                            break;
                        }
                        b.put(x, y, floor - dz, stone);
                    }
                }
                for dz in 0..=high {
                    let block = if dz == 0 {
                        if side.abs() == radius - 1 {
                            trim
                        } else {
                            stone
                        }
                    } else if step < 0 {
                        if dz > eave {
                            continue;
                        }
                        DRY
                    } else if gangway {
                        if jamb && (dz == 3 || dz <= 3 && step % 4 == 0) {
                            trim
                        } else {
                            DRY
                        }
                    } else if dz == high {
                        roof
                    } else if jamb {
                        // Projecting cross beams in timber storehouses, banded
                        // vault ribs in rock and masonry. Only the real entrance is open.
                        if dz == 1 || dz == eave || step.rem_euclid(6) == 1 && side.abs() == radius
                        {
                            trim
                        } else {
                            stone
                        }
                    } else if step <= 2 && side.abs() == radius - 1 && dz >= eave - 1 {
                        // The splayed arch frames the visible turn off the main hall.
                        trim
                    } else if step.rem_euclid(7) == 0 && dz == high - 1 {
                        trim
                    } else {
                        DRY
                    };
                    b.put(x, y, floor + dz, block);
                }
            }
        }
        for side in [-1, 1] {
            // Recesses flank the coffer. A low fitted shelf carries ingots or
            // clay jars, leaving the middle of the room clear for the lid.
            let step = self.length - 4;
            for u in step - 1..=step + 1 {
                for t in 5..=6 {
                    let [x, y] = self.point(u, t * side);
                    b.put(x, y, floor + 1, trim);
                    if t == 6 && u != step {
                        b.put(x, y, floor + 2, b.t.accent);
                    }
                }
            }
            for (step, reach) in [(0, 4), (self.length / 2 + 1, 7)] {
                let [x, y] = self.point(step, reach * side);
                b.put(x, y, floor + 5, trim);
                b.put(x, y, floor + 6, b.t.light);
                b.emitter(
                    [x, y, floor + 6],
                    0x36,
                    0.,
                    (self.face as f32 * 90.0 + side as f32 * 90.).rem_euclid(360.),
                );
            }
        }
        self.dress_coffer(b, d.chapter, floor, eave);
        let at = |[x, y]: [i32; 2]| [b.x + x, b.y + y, b.floor + floor];
        TreasureBranch {
            source_room: self.room,
            mouth: at(self.mouth),
            chest: at(self.point(self.length - 3, 0)),
        }
    }
}

pub(super) fn plan(
    dungeon: Dungeon,
    halls: &[Hall],
    lanes: &HashSet<[i32; 2]>,
    extent: [i32; 2],
) -> Option<Branch> {
    let site = dungeon.chapter * 3 + dungeon.slot;
    let variant = dungeon.variant;
    let n = halls.len() - 1;
    // Prefer a junction partway along the expedition. Shorter annexes fit
    // alongside crowded courtyards or the lower decks of a ship.
    for length in [24, 18, 14] {
        let rooms = (0..n).map(|i| (n / 2 + variant + i) % n);
        for room in rooms.filter(|&room| room != 0).chain(std::iter::once(0)) {
            let h = halls[room];
            let shape = RoomShape::at(site, variant, room);
            for j in 0..4 {
                let face = (site + room + j) % 4;
                if h.doors[face] {
                    continue;
                }
                let [nx, ny] = AXES[face];
                for t in [0i32, -6, 6, -12, 12] {
                    if t.abs() + 6 >= h.radii[1 - face % 2] {
                        continue;
                    }
                    let edge = shape.wall_depth(h.radii, face, t);
                    // A real straight face must back the full-width landing.
                    if (t - 5..=t + 5).any(|a| shape.wall_depth(h.radii, face, a) != edge) {
                        continue;
                    }
                    let mouth = [
                        h.center[0] + nx * edge - ny * t,
                        h.center[1] + ny * edge + nx * t,
                    ];
                    let branch = Branch {
                        room,
                        mouth,
                        face,
                        length,
                    };
                    if branch.has_landing(h, shape) && branch.fits(halls, lanes, extent) {
                        return Some(branch);
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_entire_rotated_fitting_at_each_treasure_entrance() {
        for face in 0..4 {
            let wing = Branch {
                room: 2,
                mouth: [33, -15],
                face,
                length: 24,
            };
            // A fifteen-block table sits along the source wall. Its centre
            // misses the door completely but its nearest seat clips the apron.
            let mut half = [2, 7];
            if face % 2 == 1 {
                half.swap(0, 1);
            }
            assert!(wing.reserves(wing.point(-4, 12), half));
            assert!(!wing.reserves(wing.point(-4, 15), half));
            assert!(!wing.reserves(wing.point(-12, 0), half));
        }
    }
}
