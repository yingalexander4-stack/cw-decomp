//! Local geometry shared by the room triggers, map discovery, and guardian doors.
use super::{Builder, THEMES, contains, shade};
use crate::campaign::Dungeon;
use crate::zone::Zone;

pub(super) const RADIUS: i32 = 18;
pub(super) fn face(dx: i32, dy: i32) -> usize {
    if dx.abs() >= dy.abs() {
        if dx >= 0 { 0 } else { 2 }
    } else if dy >= 0 {
        1
    } else {
        3
    }
}

pub(super) const HEIGHT: i32 = 10;
const DOOR_HEIGHT: i32 = 7;

fn door_half_width(chapter: usize, slot: usize, variant: usize) -> i32 {
    // The caravanserai keeps its nine-block guardian gate.
    if (chapter, slot, variant) == (1, 0, 2) { 4 } else { 6 }
}

#[derive(Clone, Debug)]
pub struct SiteGeometry {
    pub site: (usize, usize),
    pub(super) variant: usize,
    pub(crate) native_statics: usize,
    /// Absolute world blocks, at the guardian's floor.
    pub gate_center: [i32; 3],
    rooms: Vec<[i32; 3]>,
    pub(super) radii: Vec<[i32; 2]>,
    pub(super) footprint: Vec<u64>,
    pub(super) doors: [bool; 4],
    open: bool,
    /// This shard belongs to an open settlement with a chief in the central square.
    pub village: bool,
    pub treasure_branch: Option<super::TreasureBranch>,
}

impl SiteGeometry {
    pub(crate) fn built_column(&self, index: usize) -> bool {
        self.footprint[index / 64] & (1 << (index % 64)) != 0
    }

    /// Absolute room floor center and horizontal half-extents to its enclosing walls.
    pub fn room_bounds(&self, room: usize) -> Option<([i32; 3], [i32; 2])> {
        Some((*self.rooms.get(room)?, *self.radii.get(room)?))
    }

    pub(super) fn shape(&self, room: usize) -> super::halls::RoomShape {
        super::halls::RoomShape::at(self.site.0 * 3 + self.site.1, self.variant, room)
    }

    /// Keep chests and breakables away from the mouth of wide galleries.
    pub(super) fn loot_axis_clearance(&self) -> i32 {
        let site = self.site.0 * 3 + self.site.1;
        if self.village || (site, self.variant) == (3, 2) {
            6
        } else {
            super::halls::door_radius(site, self.variant) + 3
        }
    }

    /// Includes the actual perimeter, including curved or re-entrant walls.
    pub fn room_contains_xy(&self, room: usize, x: i32, y: i32) -> bool {
        self.room_bounds(room).is_some_and(|([cx, cy, _], radii)| {
            self.shape(room).contains(radii, x - cx, y - cy)
        })
    }

    /// True only within the fighting floor, excluding walls and open cutouts.
    pub fn room_interior_xy(&self, room: usize, x: i32, y: i32) -> bool {
        self.room_bounds(room).is_some_and(|([cx, cy, _], radii)| {
            self.shape(room).interior(radii, x - cx, y - cy)
        })
    }

    pub fn protects_block(&self, x: i32, y: i32, z: i32) -> bool {
        let [cx, cy, floor] = self.gate_center;
        !self.open
            && (cx - RADIUS..=cx + RADIUS).contains(&x)
            && (cy - RADIUS..=cy + RADIUS).contains(&y)
            && (floor..=floor + HEIGHT).contains(&z)
    }
}

pub(super) fn record_outskirts(
    zone: &mut Zone,
    site: (usize, usize),
    marked: Vec<u64>,
    native_statics: usize,
) {
    if let Some(g) = zone.campaign_site.as_mut() {
        for (old, more) in g.footprint.iter_mut().zip(marked) {
            *old |= more;
        }
    } else if marked.iter().any(|&bits| bits != 0) {
        zone.campaign_site = Some(Box::new(SiteGeometry {
            site,
            native_statics,
            variant: 0,
            footprint: marked,
            doors: [true; 4],
            open: true,
            treasure_branch: None,
            village: true,
            rooms: Vec::new(),
            radii: Vec::new(),
            gate_center: [0; 3],
        }));
    }
}

impl Builder<'_> {
    pub(super) fn mark(&mut self, x: i32, y: i32) {
        if let Some(bits) = self.marked.as_mut()
            && (-128..128).contains(&x)
            && (-128..128).contains(&y)
        {
            let index = ((x + 128) + (y + 128) * 256) as usize;
            bits[index / 64] |= 1 << (index % 64);
        }
    }

    /// The last room can be above a ravine, beneath a deck or in a tower.
    /// Its doors, floor, roof and walls form a continuous shell in all six directions.
    pub(super) fn guardian_chamber(
        &mut self,
        chapter: usize,
        slot: usize,
        variant: usize,
        rooms: &[[i32; 3]],
        doors: [bool; 4],
    ) {
        let half_width = door_half_width(chapter, slot, variant);
        let [cx, cy, cz] = *rooms.last().unwrap();
        let t = self.t;
        for dx in -RADIUS..=RADIUS {
            for dy in -RADIUS..=RADIUS {
                let x = cx + dx;
                let y = cy + dy;
                let along = dx.abs().min(dy.abs());
                let edge = dx.abs().max(dy.abs()) == RADIUS;
                self.put(x, y, cz, if edge { t.trim } else { t.wall });
                for dz in 1..HEIGHT {
                    let material = if !edge
                        || (doors[face(dx, dy)] && along <= half_width && dz <= DOOR_HEIGHT)
                    {
                        [255, 255, 255, 0x40]
                    } else if doors[face(dx, dy)] && along == half_width + 1 && dz == DOOR_HEIGHT {
                        t.light
                    } else if along >= RADIUS - 1 || dz == DOOR_HEIGHT + 1 {
                        t.trim
                    } else {
                        t.wall
                    };
                    self.put(x, y, cz + dz, material);
                }
                let cap = match (chapter, slot) {
                    (0, 0) | (3, 0) | (4, 1) => {
                        if dx.rem_euclid(3) == 0 {
                            t.wall
                        } else {
                            t.trim
                        }
                    }
                    (2, _) => [198, 216, 228, 1],
                    (_, 2) if along == RADIUS - 1 => t.accent,
                    _ => t.trim,
                };
                self.put(x, y, cz + HEIGHT, cap);
            }
        }
    }

    pub(super) fn finish_site(
        &mut self,
        chapter: usize,
        slot: usize,
        stations: &[[i32; 3]],
        native_statics: usize,
    ) {
        let rooms: Vec<_> = stations
            .iter()
            .map(|&[x, y, z]| [x + self.x, y + self.y, z + self.floor])
            .collect();
        self.zone.campaign_site = Some(Box::new(SiteGeometry {
            site: (chapter, slot),
            native_statics,
            variant: 0,
            gate_center: *rooms.last().unwrap(),
            radii: vec![[RADIUS; 2]; rooms.len()],
            rooms,
            footprint: self.marked.take().unwrap_or_default(),
            doors: [true; 4],
            open: true,
            treasure_branch: None,
            village: false,
        }));
    }
}

/// Only the connected door apertures change state. The underlying level geometry can
/// therefore be rebuilt from the seed with a single replicated access bit.
pub fn set_boss_gate(zone: &mut Zone, open: bool) -> bool {
    let Some(geometry) = zone.campaign_site.as_deref_mut() else {
        return false;
    };
    let (chapter, slot) = geometry.site;
    // A saved or replicated progress bit only controls progression-gated vaults.
    let open = open || super::guardian_open_on_arrival(chapter, slot, geometry.variant);
    if geometry.village || geometry.open == open {
        return false;
    }
    geometry.open = open;
    let [cx, cy, cz] = geometry.gate_center;
    let t = THEMES[geometry.site.0 * 3 + geometry.site.1];
    let half_width = door_half_width(geometry.site.0, geometry.site.1, geometry.variant);
    let doors = geometry.doors;
    for along in -half_width..=half_width {
        for dz in 1..=DOOR_HEIGHT {
            let material = if open {
                [255, 255, 255, 0x40]
            } else if dz == 2 || dz == DOOR_HEIGHT {
                t.trim
            } else if along % 3 == 0 {
                t.accent
            } else {
                shade(t.wall, -18)
            };
            for (x, y) in [
                (cx - RADIUS, cy + along),
                (cx + RADIUS, cy + along),
                (cx + along, cy - RADIUS),
                (cx + along, cy + RADIUS),
            ] {
                if !doors[face(x - cx, y - cy)] {
                    continue;
                }
                let c = zone.column_mut(x, y);
                let idx = cz + dz - c.height;
                if idx < 0 {
                    c.set_raw(idx, material);
                } else {
                    let idx = idx as usize;
                    if idx >= c.blocks.len() {
                        c.blocks.resize(idx + 1, crate::zone::AIR_BLOCK);
                    }
                    c.blocks[idx] = material;
                }
            }
        }
    }
    true
}

/// A player must enter the actual floor of a combat area. Look across the room
/// at chest height so that the opposite side of a sealed wall does not count.
pub fn visit_room(zone: &Zone, chapter: usize, slot: usize, pos: [i64; 3]) -> Option<usize> {
    let site = zone.campaign_site.as_deref()?;
    if site.site != (chapter, slot) {
        return None;
    }
    let [x, y, z] = pos.map(|v| (v >> 16) as i32);
    let visible = |tx: i32, ty: i32, floor: i32| {
        let dx = tx - x;
        let dy = ty - y;
        let steps = dx.abs().max(dy.abs()).max(1);
        (0..=steps).all(|s| {
            let bx = x + dx * s / steps;
            let by = y + dy * s / steps;
            let bz = z + 2 + (floor + 1 - z) * s / steps;
            matches!(zone.block(bx, by, bz)[3] & 31, 0 | 2)
        })
    };
    site.rooms
        .iter()
        .enumerate()
        .filter_map(|(i, &[cx, cy, floor])| {
            let dx = cx - x;
            let dy = cy - y;
            if !(floor..=floor + 6).contains(&z) || !site.room_interior_xy(i, x, y) {
                return None;
            }
            let seen = visible(cx, cy, floor);
            seen.then_some((dx * dx + dy * dy, i))
        })
        .min()
        .map(|(_, i)| i)
}

/// A name appears when stepping onto authored terrain, or on reaching its pin.
pub fn discovered_at(zone: Option<&Zone>, dungeon: &Dungeon, x: i32, y: i32) -> bool {
    let ch = dungeon.chapter;
    let slot = dungeon.slot;
    if !contains(dungeon, ch, slot, x, y) {
        return false;
    }
    let [px, py] = dungeon.entrance();
    if (x - px).abs() <= 5 && (y - py).abs() <= 4 {
        return true;
    }
    if ch == 0 && dungeon.variant == 0 {
        return true;
    }
    let Some(zone) = zone else {
        return false;
    };
    let Some(site) = zone.campaign_site.as_deref() else {
        return false;
    };
    if site.site != (ch, slot) {
        return false;
    }
    let index = (x.rem_euclid(256) + y.rem_euclid(256) * 256) as usize;
    if !site.built_column(index) {
        return false;
    }
    let col = zone.column(x, y);
    col.blocks
        .iter()
        .rev()
        .find(|b| b[3] & 31 != 0)
        .is_some_and(|b| b[3] & 31 != 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::WATER_BLOCK;

    #[test]
    fn sealed_room_blocks_all_sides_even_underground_and_opens_only_its_doors() {
        let mut zone = Zone::new(0, 0);
        let stations = [[-33, -7, -5], [12, 8, -12]];
        let mut builder = Builder {
            zone: &mut zone,
            x: 128,
            y: 128,
            floor: 10,
            t: THEMES[13],
            marked: Some(vec![0; 1024]),
            buried_cuts: Vec::new(),
            planned_routes: false,
            lots: Vec::new(),
        };
        let doors = [true, false, false, true];
        builder.guardian_chamber(4, 1, 1, &stations, doors);
        builder.finish_site(4, 1, &stations, 0);
        let geometry = builder.zone.campaign_site.as_mut().unwrap();
        geometry.variant = 1;
        geometry.doors = doors;
        assert!(set_boss_gate(&mut zone, false));
        assert!(!set_boss_gate(&mut zone, false));
        let [cx, cy, z] = zone.campaign_site.as_ref().unwrap().gate_center;
        let solid = |zone: &Zone, x, y, z| !matches!(zone.block(x, y, z)[3] & 31, 0 | 2);
        for x in cx - RADIUS..=cx + RADIUS {
            for y in cy - RADIUS..=cy + RADIUS {
                assert!(solid(&zone, x, y, z));
                assert!(solid(&zone, x, y, z + HEIGHT));
                for dz in 1..HEIGHT {
                    let wall = (x - cx).abs().max((y - cy).abs()) == RADIUS;
                    assert_eq!(solid(&zone, x, y, z + dz), wall);
                }
            }
        }
        assert!(
            zone.campaign_site
                .as_ref()
                .unwrap()
                .protects_block(cx, cy, z)
        );
        assert!(set_boss_gate(&mut zone, true));
        assert!(!set_boss_gate(&mut zone, true));
        for along in -RADIUS..=RADIUS {
            for dz in 1..=HEIGHT {
                for (x, y) in [
                    (cx - RADIUS, cy + along),
                    (cx + RADIUS, cy + along),
                    (cx + along, cy - RADIUS),
                    (cx + along, cy + RADIUS),
                ] {
                    assert_eq!(
                        solid(&zone, x, y, z + dz),
                        !doors[face(x - cx, y - cy)] || along.abs() > 6 || dz > DOOR_HEIGHT
                    );
                }
            }
        }
        assert!(
            !zone
                .campaign_site
                .as_ref()
                .unwrap()
                .protects_block(cx, cy, z)
        );
        assert!(set_boss_gate(&mut zone, false));
        assert!(solid(&zone, cx + RADIUS, cy, z + 3));
    }

    #[test]
    fn offshore_water_and_flat_unbuilt_apron_do_not_discover_an_ocean_site() {
        let mut dungeon = crate::campaign::chapters(42)[4].dungeons[0];
        dungeon.zone = [0, 0];
        let mut zone = Zone::new(0, 0);
        let mut b = Builder {
            zone: &mut zone,
            x: 128,
            y: 128,
            floor: 10,
            t: THEMES[12],
            marked: Some(vec![0; 1024]),
            buried_cuts: Vec::new(),
            planned_routes: false,
            lots: Vec::new(),
        };
        b.put(2, 3, 1, WATER_BLOCK);
        b.put(2, 4, 1, b.t.trim);
        b.finish_site(4, 0, &[[0, 0, 0]], 0);
        assert!(!discovered_at(Some(&zone), &dungeon, 130, 131));
        assert!(!discovered_at(Some(&zone), &dungeon, 131, 132));
        assert!(discovered_at(Some(&zone), &dungeon, 130, 132));
        let [x, y] = dungeon.entrance();
        assert!(discovered_at(None, &dungeon, x, y));
    }

    #[test]
    fn a_different_storey_or_the_far_side_of_a_solid_wall_cannot_visit_a_room() {
        let mut zone = Zone::new(0, 0);
        let mut b = Builder {
            zone: &mut zone,
            x: 128,
            y: 128,
            floor: 20,
            t: THEMES[9],
            marked: Some(vec![0; 1024]),
            buried_cuts: Vec::new(),
            planned_routes: false,
            lots: Vec::new(),
        };
        b.slab([-10, -15, 0], [-10, 16, 10], b.t.wall);
        b.finish_site(3, 0, &[[0, 0, 0], [0, 0, 20]], 0);
        let position = |x: i64, y: i64, z: i64| [x << 16, y << 16, z << 16];
        assert_eq!(visit_room(&zone, 3, 0, position(123, 128, 21)), Some(0));
        assert_eq!(visit_room(&zone, 3, 0, position(116, 128, 21)), None);
        assert_eq!(visit_room(&zone, 3, 0, position(128, 128, 29)), None);
        assert_eq!(visit_room(&zone, 3, 0, position(128, 128, 41)), Some(1));
    }
}
