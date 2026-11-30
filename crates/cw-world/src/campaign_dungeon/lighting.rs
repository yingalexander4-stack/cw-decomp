//! Fixed fixtures have both an emissive block for the mesher's light flood and
//! an Alpha prop light for creatures, furniture and the night-time world shader.
use super::{Block, Builder, halls::{Hall, RoomShape}};
use crate::zone::Prop;

const BRONZE: Block = [99, 76, 52, 1];

impl Builder<'_> {
    fn light_material(&self, [x, y, z]: [i32; 3]) -> u8 {
        self.zone.block(self.x + x, self.y + y, self.floor + z)[3] & 31
    }

    pub(super) fn emitter(&mut self, [x, y, z]: [i32; 3], kind: u32, height: f32, angle: f32) {
        let [r, g, b, _] = self.t.light;
        self.zone.props.push(Prop {
            kind,
            x: (i64::from(self.x + x) << 16) + 32768,
            y: (i64::from(self.y + y) << 16) + 32768,
            z: (i64::from(self.floor + z) << 16) + (height * 65536.0) as i64,
            rotation: angle,
            scale: 0.0625,
            f2c: [r, g, b].map(|c| 0.36 + 0.62 * f32::from(c) / 255.0),
            flags: 1,
            ..Prop::NEW
        });
    }

    fn lit_near(&self, [x, y, z]: [i32; 3], distance: i32) -> bool {
        let [wx, wy, wz] = [self.x + x, self.y + y, self.floor + z + 2];
        self.zone.props.iter().any(|p| {
            if p.flags & 1 == 0 {
                return false;
            }
            let dx = (p.x >> 16) as i32 - wx;
            let dy = (p.y >> 16) as i32 - wy;
            let dz = (p.z >> 16) as i32 - wz;
            dx.abs() <= distance
                && dy.abs() <= distance
                && dz.abs() <= distance
                && dx * dx + dy * dy + dz * dz <= distance * distance
        })
    }

    /// A lamp suspended from a real ceiling or tie beam, clear of every walking body.
    fn pendant(&mut self, [x, y, z]: [i32; 3], min_height: i32, kind: u32) -> bool {
        let Some(roof) = (1..=19).find(|&h| !matches!(self.light_material([x, y, z + h]), 0 | 2))
        else {
            return false;
        };
        if roof <= min_height {
            return false;
        }
        let lamp = z + (roof - 1).min(min_height);
        if self.light_material([x, y, lamp]) != 0 {
            return false;
        }
        self.put(x, y, lamp, self.t.light);
        for chain in lamp + 1..z + roof {
            self.put(x, y, chain, BRONZE);
        }
        self.emitter([x, y, lamp], kind, -0.45, 0.0);
        true
    }

    pub(super) fn light_home(&mut self, hearth: [i32; 3]) {
        if !self.lit_near(hearth, 5) {
            self.pendant(hearth, 5, 0xd);
        }
    }

    /// Recessed light below a bronze grille. It keeps a stair or bridge its full
    /// walkable width, including where there is no wall for a torch.
    fn deck_lamp(&mut self, [x, y, z]: [i32; 3]) -> bool {
        if matches!(self.light_material([x, y, z]), 0 | 2)
            || self.light_material([x, y, z + 1]) != 0
        {
            return false;
        }
        self.put(x, y, z, self.t.light);
        for dx in [-1, 1] {
            if !matches!(self.light_material([x + dx, y, z]), 0 | 2)
                && self.light_material([x + dx, y, z + 1]) == 0
            {
                self.put(x + dx, y, z, BRONZE);
            }
        }
        // The visible lens is the luminous voxel; the model sits inside its frame.
        self.emitter([x, y, z], 0xd, 0.85, 0.0);
        true
    }

    /// If a real facade or post is nearby, mount the Alpha torch facing the street.
    fn sconce_near(&mut self, [x, y, z]: [i32; 3], reach: i32) -> bool {
        for r in 0..=reach {
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (lx, ly, h) = (x + dx, y + dy, z + 4);
                    if lx.abs() >= 125 || ly.abs() >= 125 || self.light_material([lx, ly, h]) != 0 {
                        continue;
                    }
                    for (side, [a, b]) in [[0, -1], [1, 0], [0, 1], [-1, 0]].into_iter().enumerate()
                    {
                        let back = [lx + a, ly + b, h];
                        // The rear and lower blocks make a real mounting surface.
                        if matches!(self.light_material(back), 0 | 2)
                            || matches!(self.light_material([back[0], back[1], h - 1]), 0 | 2)
                        {
                            continue;
                        }
                        self.put(back[0], back[1], h, self.t.light);
                        self.emitter([lx, ly, h], 0x36, 0.0, 90. * side as f32);
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn light_passage(&mut self, path: &[[i32; 2]], z0: i32, z1: i32, radius: i32) {
        let axis = super::halls::stair_axis(path, z1 - z0, radius);
        let landing = if radius == 2 { 4 } else { 1 };
        let run = path.len().saturating_sub(2 * landing + 1).max(1);
        for i in (4..path.len().saturating_sub(2)).step_by(12) {
            let [x, y] = path[i];
            let t = i.saturating_sub(landing).min(run) as f32 / run as f32;
            let z = axis.map_or_else(
                || z0 + ((z1 - z0) as f32 * t).round() as i32,
                |a| super::halls::level_tread(path, a, [x, y], z0, z1),
            );
            if self.lit_near([x, y, z], 8)
                || self.pendant([x, y, z], 7, 0xd)
                || self.sconce_near([x, y, z], 3)
            {
                continue;
            }
            // Put markers on alternate kerbs at open-air bends and gangplanks.
            let [nx, ny] = path[i + 1];
            let side = if (i / 12) % 2 == 0 { radius } else { -radius };
            if !self.deck_lamp([x + (ny - y) * side, y - (nx - x) * side, z]) {
                self.deck_lamp([x, y, z]);
            }
        }
    }

    pub(super) fn light_treasure(&mut self, [x, y, z]: [i32; 3]) {
        if self.lit_near([x, y, z], 9)
            || self.pendant([x, y, z], 7, 0xd)
            || self.sconce_near([x, y, z], 4)
        {
            return;
        }
        for [dx, dy] in [[0, -3], [3, 0], [0, 3], [-3, 0]] {
            if self.deck_lamp([x + dx, y + dy, z]) {
                return;
            }
        }
    }

    pub(super) fn light_castle_yard(&mut self, hall: &Hall, shape: RoomShape) {
        let [cx, cy, z] = hall.center;
        for (face, [nx, ny]) in [[1, 0], [0, 1], [-1, 0], [0, -1]].into_iter().enumerate() {
            let offset = (hall.radii[1 - face % 2] / 2).max(10);
            for tangent in [-offset, offset] {
                let edge = shape.wall_depth(hall.radii, face, tangent) - 1;
                let x = cx + nx * edge - ny * tangent;
                let y = cy + ny * edge + nx * tangent;
                if !self.lit_near([x, y, z], 6) {
                    self.sconce_near([x, y, z], 3);
                }
            }
        }
        // In a broad open yard, low grilles light the processional paving.
        // These sit flush with the floor, leaving the camera free above it.
        for [dx, dy] in [[-9, -7], [9, -7], [-9, 7], [9, 7]] {
            let at = [cx + dx, cy + dy, z];
            if !self.lit_near(at, 7) {
                self.deck_lamp(at);
            }
        }
    }

    pub(super) fn light_room(
        &mut self,
        hall: &Hall,
        shape: RoomShape,
        enclosed: bool,
        settlement: bool,
        room: usize,
    ) {
        let [x, y, z] = hall.center;
        let [rx, ry] = hall.radii;
        if enclosed {
            // Two banks of lanterns keep both fighting groups visible. Open
            // castle courts carry them on spans between opposing walls.
            let rows = if ry > 24 {
                fixture_positions(-ry, ry)
            } else {
                vec![-(ry / 2), ry / 2]
            };
            for dy in rows {
                let mut beam = false;
                let left = -shape.wall_depth(hall.radii, 2, -dy);
                let right = shape.wall_depth(hall.radii, 0, dy);
                let columns = if right - left > 48 {
                    fixture_positions(left, right)
                } else {
                    vec![2 * left / 3, 0, 2 * right / 3]
                };
                for dx in columns {
                    let at = [x + dx, y + dy, z];
                    if self.pendant(at, 7, 0xd) {
                        continue;
                    }
                    if !beam && right - left <= 48
                        && [left, right].into_iter().all(|end| {
                            !matches!(self.light_material([x + end, y + dy, z + 8]), 0 | 2)
                        })
                    {
                        for u in left + 1..right {
                            if self.light_material([x + u, y + dy, z + 8]) == 0 {
                                self.put(x + u, y + dy, z + 8, BRONZE);
                            }
                        }
                        beam = true;
                    }
                    if !self.pendant(at, 7, 0xd) {
                        self.deck_lamp(at);
                    }
                }
            }
            // Taller roofed halls carry the native chandelier above the central aisle.
            if !self.lit_near([x, y, z], 8) {
                self.pendant([x, y, z], 8, 0x38);
            }
            // A torch beside the door picks out otherwise identical openings.
            for sign in [-1, 1] {
                self.sconce_near([x + sign * (rx - 2), y, z], 3);
            }
        } else {
            // Pool lamplight around a work yard, pier or market crossing; leave
            // the woodland and open water around it dark.
            let side = if room % 2 == 0 { 1 } else { -1 };
            let spread = if settlement { 7 } else { 9 };
            for [dx, dy] in [[-spread, -side * 7], [spread, -side * 7], [0, side * 9]] {
                let at = [x + dx, y + dy, z];
                if self.lit_near(at, 7) || self.pendant(at, 7, 0xd) || self.sconce_near(at, 5) {
                    continue;
                }
                self.deck_lamp(at);
            }
        }
    }
}

/// Beyond the old hall sizes, continue the lantern bays along the wings. The
/// first and last bays sit within the lamp radius of their outside walls.
fn fixture_positions(lo: i32, hi: i32) -> Vec<i32> {
    let first = lo + 7;
    let last = hi - 7;
    let intervals = ((last - first + 13) / 14).max(1);
    (0..=intervals).map(|i| first + i * (last - first) / intervals).collect()
}
