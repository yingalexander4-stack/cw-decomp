//! Combat-floor outlines. All retain broad cardinal landings for passages.
use super::{DIRS, Hall, enclosed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::campaign_dungeon) enum RoomShape {
    Rectangle,
    Ellipse,
    Elbow { toward: [i32; 2], shoulder: i32 },
}

impl RoomShape {
    pub(in crate::campaign_dungeon) fn at(site: usize, variant: usize, room: usize) -> Self {
        use RoomShape::*;
        let (chapter, slot) = (site / 3, site % 3);
        if super::super::village(chapter, slot, variant)
            || (site, variant) == (3, 2)
            || room + 1 >= super::super::room_count(chapter, slot)
        {
            return Rectangle;
        }
        // Small-room patrols run along opposite diagonals, with clear floor at
        // the back right or front left. A full garrison marches across the
        // back aisle, so its returned wall always faces the front right instead.
        let elbow = || {
            if super::super::guard_count(chapter, slot, room) >= 8 {
                Elbow {
                    toward: [1, -1],
                    shoulder: 10,
                }
            } else {
                let direction = if (site + variant + room) % 2 == 0 {
                    -1
                } else {
                    1
                };
                Elbow {
                    toward: [direction; 2],
                    shoulder: 8,
                }
            }
        };
        if site == 2 {
            return match (variant, room) {
                (0, 3) | (1, 5) | (2, 4) | (3, 6) => Ellipse,
                (0, 7) | (1, 2) | (2, 7) | (3, 3) => elbow(),
                _ => Rectangle,
            };
        }

        let closed = enclosed(site, variant, room);
        if !closed && super::super::guided_route(chapter, slot, variant) {
            return Rectangle;
        }
        match (site, (room + variant) % 4) {
            // The front of a watch house and the basin of an excavation are rounded.
            (0 | 4 | 6 | 10 | 12 | 14 | 15 | 16, 0) => Ellipse,
            // Rotundas punctuate ceremonial routes, with flanking L-shaped galleries.
            (5 | 8 | 11 | 17, 2) => Ellipse,
            // An elbow turns from the long wing into a new court. Timber lodges,
            // shipboard holds and workshops keep their straight transverse walls.
            (_, 1) if site != 13 => elbow(),
            _ => Rectangle,
        }
    }

    pub(in crate::campaign_dungeon) fn contains(
        self,
        [rx, ry]: [i32; 2],
        dx: i32,
        dy: i32,
    ) -> bool {
        if dx.abs() > rx || dy.abs() > ry {
            return false;
        }
        match self {
            Self::Rectangle => true,
            // A broad landing cuts the arc at each cardinal doorway.
            Self::Ellipse => {
                dx.abs() <= 7
                    || dy.abs() <= 7
                    || (dx * ry).pow(2) + (dy * rx).pow(2) <= (rx * ry).pow(2)
            }
            Self::Elbow { toward, shoulder } => {
                // Cut the short wing all the way back to the centreline. The
                // last few stones splay out at the doorway to keep its landing
                // at full width, even when the outer gallery turns a corner.
                let x = toward[0] * dx;
                let y = toward[1] * dy;
                let jamb = (7 - (ry - y)).max(0);
                x <= jamb || y <= shoulder
            }
        }
    }

    pub(in crate::campaign_dungeon) fn interior(self, radii: [i32; 2], dx: i32, dy: i32) -> bool {
        self.contains(radii, dx, dy)
            && DIRS
                .into_iter()
                .all(|[ax, ay]| self.contains(radii, dx + ax, dy + ay))
    }

    /// Outermost floor on this ray; tangent increases clockwise on each face.
    pub(in crate::campaign_dungeon) fn wall_depth(
        self,
        radii: [i32; 2],
        side: usize,
        tangent: i32,
    ) -> i32 {
        let [nx, ny] = DIRS[side];
        (0..=radii[side % 2])
            .rev()
            .find(|r| self.contains(radii, nx * r - ny * tangent, ny * r + nx * tangent))
            .unwrap_or(0)
    }
}

/// Stretch wings into free space after the older anchors have been placed.
/// The original room widths protect the patrols. Preserve an outside approach
/// between floors on the same storey and keep all four landings inside terrain.
pub(super) fn stretch(halls: &mut [Hall], site: usize, variant: usize, extent: [i32; 2]) {
    if site == 2 || (site, variant) == (3, 2) || site == 13 {
        return;
    }
    for room in 0..halls.len() - 1 {
        if (room + variant) % 3 == 0 || RoomShape::at(site, variant, room) == RoomShape::Ellipse {
            continue;
        }
        let h = halls[room];
        let mut best = h.radii;
        let mut gain = 0;
        for axis in [(room + variant) % 2, (room + variant + 1) % 2] {
            for extra in 1..=12 {
                let mut radii = h.radii;
                radii[axis] += extra;
                if h.center[axis].abs() + radii[axis] + 4 > extent[axis]
                    || halls.iter().enumerate().any(|(i, other)| {
                        i != room
                            && (other.center[2] - h.center[2]).abs() < 13
                            && (0..2).all(|j| {
                                (other.center[j] - h.center[j]).abs()
                                    < radii[j] + other.radii[j] + 13
                            })
                    })
                {
                    break;
                }
                if extra > gain {
                    best = radii;
                    gain = extra;
                }
            }
        }
        halls[room].radii = best;
    }
}

#[cfg(test)]
mod tests {
    use super::{DIRS, RoomShape};
    use crate::campaign_dungeon::{layout_guard_offset, guard_count, patrol_circuit, room_count};

    #[test]
    fn encounter_contours_leave_wide_landings_and_room_for_the_patrols() {
        for site in 0..18 {
            let (chapter, slot) = (site / 3, site % 3);
            for variant in 0..4 {
                for room in 0..room_count(chapter, slot) - 1 {
                    let shape = RoomShape::at(site, variant, room);
                    if shape == RoomShape::Rectangle {
                        continue;
                    }
                    let count = guard_count(chapter, slot, room);
                    let radii = if count >= 8 { [19, 18] } else { [17, 17] };
                    for (side, [nx, ny]) in DIRS.into_iter().enumerate() {
                        for tangent in -7..=7 {
                            let r = radii[side % 2];
                            assert!(shape.contains(
                                radii,
                                nx * r - ny * tangent,
                                ny * r + nx * tangent
                            ));
                        }
                    }
                    for member in 0..count {
                        let [x, y] = layout_guard_offset(chapter, slot, variant, room, member);
                        let circuit = patrol_circuit(chapter, slot, variant, room, member)
                            .unwrap_or([[0, 0]; 4]);
                        for [dx, dy] in circuit {
                            for px in -1..=1 {
                                for py in -1..=1 {
                                    assert!(
                                        shape.interior(radii, x + dx + px, y + dy + py),
                                        "{site}/{variant} room {room} clips guard {member}'s patrol"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
