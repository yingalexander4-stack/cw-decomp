//! The authored routes place landmarks and stairs. These plans reserve a full fighting
//! room at each retained landmark and join its actual doorways at floor height.
mod walls;

use super::{Builder, gate, guard_count, routes::{Passages, Style}, shade};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// The engine otherwise fills unflagged air at or below sea level with seawater.
const DRY_AIR: crate::surface::Block = [255, 255, 255, 0x40];
const DIRS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const BRIDGE_RADIUS: i32 = 2;
const STUB: i32 = BRIDGE_RADIUS + 2;
const LIMIT: i32 = 124;

#[derive(Clone, Copy)]
pub(super) struct Hall {
    pub center: [i32; 3],
    pub radii: [i32; 2],
    pub(super) doors: [bool; 4],
}

pub(super) fn enclosed(site: usize, variant: usize, room: usize) -> bool {
    if super::village(site / 3, site % 3, variant) {
        return false;
    }
    if room + 1 == super::room_count(site / 3, site % 3) {
        return true;
    }
    if site < 3 {
        super::grass_variants::enclosed(site, variant, room)
    } else {
        super::region_decor::enclosed(
            site,
            variant,
            super::legacy_room_index(site / 3, site % 3, room),
        )
    }
}

impl Hall {
    fn stub(self, face: usize) -> [i32; 2] {
        std::array::from_fn(|i| self.center[i] + DIRS[face][i] * (self.radii[i] + STUB))
    }

    fn overlaps(self, other: Self, site: usize) -> bool {
        // Separate stories of a galleon share a hull. Six clear air blocks fit
        // below the floor of the next deck; a locked guardian has a taller roof.
        let clearance = if site == 13 { 7 } else { 13 };
        (self.center[2] - other.center[2]).abs() < clearance
            && (0..2).all(|i| {
                (self.center[i] - other.center[i]).abs() < self.radii[i] + other.radii[i] + 7
            })
    }
}

/// The guardian chooses first, so its nearest valid room position is simply
/// its authored anchor clipped to the footprint. The map uses the same result.
pub(super) fn guardian_center([x, y, z]: [i32; 3], extent: [i32; 2]) -> [i32; 3] {
    let [w, h] = extent.map(|s| (s - gate::RADIUS - 3).max(0));
    [x.clamp(-w, w), y.clamp(-h, h), z]
}

pub(super) fn plan(
    chapter: usize,
    slot: usize,
    variant: usize,
    anchors: &[[i32; 3]],
    extent: [i32; 2],
) -> Vec<Hall> {
    let site = chapter * 3 + slot;
    let mut halls = Vec::with_capacity(anchors.len());
    // Place the guardian on its authored landmark first, then the guardrooms.
    for room in (0..anchors.len()).rev() {
        if room + 1 == anchors.len() {
            halls.push(Hall {
                center: guardian_center(anchors[room], extent),
                radii: [gate::RADIUS; 2],
                doors: [true; 4],
            });
            continue;
        }
        let radii = if chapter == 0 && slot > 0 && variant == 0 {
            [24, 23]
        } else if guard_count(chapter, slot, room) >= 8 {
            [
                19 + ((room + variant) % 3) as i32,
                18 + ((room + site) % 2) as i32,
            ]
        } else {
            [
                17 + ((room + variant) % 3) as i32,
                17 + ((room + site) % 2) as i32,
            ]
        };
        let anchor = anchors[room];
        let lim = std::array::from_fn::<_, 2, _>(|i| (extent[i] - radii[i] - 3).max(0));
        let mut best = None;
        for y in -lim[1]..=lim[1] {
            for x in -lim[0]..=lim[0] {
                let dist = (x - anchor[0]).pow(2) + (y - anchor[1]).pow(2);
                if best.as_ref().is_some_and(|(d, _)| dist >= *d) {
                    continue;
                }
                let hall = Hall {
                    center: [x, y, anchor[2]],
                    radii,
                    doors: [false; 4],
                };
                if halls.iter().all(|&other| !hall.overlaps(other, site)) {
                    best = Some((dist, hall));
                }
            }
        }
        halls.push(
            best.expect("authored dungeon must have space for every room")
                .1,
        );
    }
    halls.reverse();
    halls
}

/// Use the authored market, wharf or bridge as the village heart. Retain the
/// verges and cottages outside each resident's actual standing or walking area.
pub(super) fn village_stations(
    b: &mut Builder<'_>,
    chapter: usize,
    slot: usize,
    variant: usize,
    anchors: &[[i32; 3]],
) -> Vec<Hall> {
    for (room, &[cx, cy, z]) in anchors.iter().enumerate() {
        if room + 1 == anchors.len() {
            b.floor_lane(&[[cx, cy]], z, z);
            continue;
        }
        for member in 0..guard_count(chapter, slot, room) {
            let (_, [dx, dy]) = super::formation(chapter, slot, room, member);
            let start = [cx + dx, cy + dy];
            let Some(circuit) = super::patrol_circuit(chapter, slot, variant, room, member) else {
                b.floor_lane(&[start], z, z);
                continue;
            };
            for n in 0..circuit.len() {
                let a = circuit[n];
                let c = circuit[(n + 1) % circuit.len()];
                let steps = (c[0] - a[0]).abs().max((c[1] - a[1]).abs()).max(1);
                let lane: Vec<_> = (0..=steps)
                    .map(|k| {
                        std::array::from_fn(|axis| {
                            start[axis] + a[axis]
                                + (c[axis] - a[axis]) * k / steps
                        })
                    })
                    .collect();
                b.floor_lane(&lane, z, z);
            }
        }
    }
    anchors
        .iter()
        .map(|&center| Hall {
            center,
            radii: [18, 18],
            doors: [true; 4],
        })
        .collect()
}

fn idx([x, y]: [i32; 2]) -> usize {
    ((y + 128) * 256 + x + 128) as usize
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PassageSearch {
    Disjoint,
    FreshExit,
    Shared,
}

/// A path passes between closed walls, never through an adjoining room. Prefer paths
/// close to the existing floors so that the landing meets the local bridge or street.
fn connect(
    b: &Builder<'_>,
    halls: &[Hall],
    from: Option<usize>,
    to: usize,
    entry: [i32; 3],
    reserved: &[bool],
    search: PassageSearch,
) -> Option<(Option<usize>, usize, Vec<[i32; 2]>)> {
    let avoid = search == PassageSearch::Disjoint;
    let end = halls[to];
    let start = from.map(|i| halls[i]);
    let z0 = start.map_or(entry[2], |h| h.center[2]);
    let z1 = end.center[2];
    let ends: Vec<_> = (0..4).map(|face| (end.stub(face), face)).collect();
    let starts: Vec<_> = if let Some(h) = start {
        (0..4).map(|face| (h.stub(face), Some(face))).collect()
    } else {
        vec![([entry[0], entry[1]], None)]
    };
    let mut best: Option<(i32, Option<usize>, usize, Vec<[i32; 2]>)> = None;
    for &(a, source_face) in &starts {
        if search == PassageSearch::FreshExit && start.zip(source_face).is_some_and(|(hall, face)| hall.doors[face]) {
            continue;
        }
        if a.iter().any(|&v| v.abs() > LIMIT) || (avoid && reserved[idx(a)]) {
            continue;
        }
        let mut dist = vec![i32::MAX; 65536];
        let mut prev = vec![u16::MAX; 65536];
        let heuristic = |p: [i32; 2]| {
            ends.iter()
                .map(|(q, _)| (q[0] - p[0]).abs() + (q[1] - p[1]).abs())
                .min()
                .unwrap()
        };
        let mut heap = BinaryHeap::from([Reverse((heuristic(a) * 10, 0i32, a))]);
        dist[idx(a)] = 0;
        while let Some(Reverse((f, cost, p))) = heap.pop() {
            if cost != dist[idx(p)] {
                continue;
            }
            if best.as_ref().is_some_and(|(v, _, _, _)| f >= *v) {
                break;
            }
            if let Some(&(_, face)) = ends.iter().find(|(point, _)| *point == p) {
                let mut route = vec![p];
                while *route.last().unwrap() != a {
                    let n = usize::from(prev[idx(*route.last().unwrap())]);
                    route.push([(n % 256) as i32 - 128, (n / 256) as i32 - 128]);
                }
                route.reverse();
                let rise = (z1 - z0).abs();
                // A wide, flat landing projects into the link from either side.
                // Keep the first and last stair treads beyond those shared cells.
                if rise == 0
                    || (route.len() as i32 > rise + 10
                        && (p[0] - a[0]).abs() + (p[1] - a[1]).abs() >= rise + 8)
                {
                    best = Some((cost, source_face, face, route));
                    break;
                }
            }
            for d in DIRS {
                let q = [p[0] + d[0], p[1] + d[1]];
                if q.iter().any(|v| v.abs() > LIMIT) || (avoid && reserved[idx(q)]) {
                    continue;
                }
                let travelled = (q[0] - a[0]).abs() + (q[1] - a[1]).abs();
                let remaining = heuristic(q);
                let z = z0 + (z1 - z0) * travelled / (travelled + remaining).max(1);
                if halls.iter().enumerate().any(|(i, h)| {
                    // The corridor may run above or below an unrelated storey.
                    (Some(i) == from || i == to || (z - h.center[2]).abs() < 8)
                        && (0..2).all(|axis| {
                            (q[axis] - h.center[axis]).abs() <= h.radii[axis] + BRIDGE_RADIUS
                        })
                }) {
                    continue;
                }
                let voxel = |dz| b.zone.block(b.x + q[0], b.y + q[1], b.floor + z + dz)[3] & 31;
                let water_or_air = matches!(voxel(0), 0 | 2);
                let cost2 = cost
                    + 10
                    + i32::from(reserved[idx(q)]) * 25
                    + i32::from(water_or_air) * 2
                    + i32::from(!matches!(voxel(2), 0 | 2)) * 6;
                let index = idx(q);
                if cost2 < dist[index] {
                    dist[index] = cost2;
                    prev[index] = idx(p) as u16;
                    heap.push(Reverse((cost2 + remaining * 10, cost2, q)));
                }
            }
        }
    }
    let (_, source, destination, path) = best?;
    Some((source, destination, path))
}

impl Builder<'_> {
    pub(super) fn floor_lane(&mut self, path: &[[i32; 2]], z0: i32, z1: i32) {
        self.floor_lane_recorded(path, z0, z1, None);
    }

    fn floor_lane_recorded(
        &mut self, path: &[[i32; 2]], z0: i32, z1: i32, mut passage: Option<&mut Passages>,
    ) {
        // Assign each floor cell to its nearest section. Repeatedly stamping squares
        // on a bend leaves extra stair treads suspended above the inner corner.
        let mut cells = HashMap::new();
        for (j, &[x, y]) in path.iter().enumerate() {
            let run = path.len().saturating_sub(9).max(1);
            let tread = j.saturating_sub(4).min(run);
            let z = z0 + ((z1 - z0) as f32 * tread as f32 / run as f32).round() as i32;
            for dx in -BRIDGE_RADIUS..=BRIDGE_RADIUS {
                for dy in -BRIDGE_RADIUS..=BRIDGE_RADIUS {
                    let distance = dx * dx + dy * dy;
                    let entry = cells.entry([x + dx, y + dy]).or_insert((i32::MAX, z));
                    if distance < entry.0 {
                        *entry = (distance, z);
                    }
                }
            }
        }
        for ([x, y], (_, z)) in cells {
            if let Some(plan) = passage.as_deref_mut() {
                plan.record(x, y, z);
            }
            if matches!(
                self.zone.block(self.x + x, self.y + y, self.floor + z)[3] & 31,
                0 | 2
            ) {
                self.put(x, y, z, self.t.trim);
            }
            for dz in 1..=6 {
                self.put(x, y, z + dz, DRY_AIR);
            }
        }
    }

    fn lay_hall_link(
        &mut self, halls: &mut [Hall], from: Option<usize>, to: usize, entry_z: i32,
        (source, destination, route): (Option<usize>, usize, Vec<[i32; 2]>), used: &mut [bool],
        mut passage: Option<&mut Passages>,
    ) -> Vec<[i32; 2]> {
        let reserve = |used: &mut [bool], path: &[[i32; 2]]| {
            for &[x, y] in path {
                for dx in -5..=5 {
                    for dy in -5..=5 {
                        let q = [x + dx, y + dy];
                        if q.iter().all(|v| (-128..128).contains(v)) {
                            used[idx(q)] = true;
                        }
                    }
                }
            }
        };
        let z0 = from.map_or(entry_z, |j| halls[j].center[2]);
        let z1 = halls[to].center[2];
        self.floor_lane_recorded(&route, z0, z1, passage.as_deref_mut());
        self.light_passage(&route, z0, z1);
        reserve(used, &route);
        let mut open_door = |room: usize, face: usize| {
            halls[room].doors[face] = true;
            let [x, y] = halls[room].stub(face);
            let [dx, dy] = DIRS[face];
            let landing: Vec<_> = (0..=STUB + 1).map(|k| [x - k * dx, y - k * dy]).collect();
            self.floor_lane_recorded(&landing, halls[room].center[2], halls[room].center[2], passage.as_deref_mut());
            reserve(used, &landing);
            landing
        };
        if let (Some(room), Some(face)) = (from, source) {
            open_door(room, face);
        }
        let landing = open_door(to, destination);
        if from.is_none() {
            let mut entry_route = route;
            entry_route.extend(landing.into_iter().skip(1));
            return entry_route;
        }
        Vec::new()
    }

    pub(super) fn link_halls(
        &mut self, halls: &mut [Hall], entry: [i32; 3], style: Option<Style>,
    ) -> (Vec<[i32; 2]>, Option<Passages>) {
        let mut passage = style.map(|s| Passages::new(s, entry));
        let mut used = vec![false; 65536];
        let mut entrance_path = Vec::new();
        let boss = halls.len() - 1;
        let junction = crate::dungeon_access::required_room_visits(boss).saturating_sub(1);
        for i in 0..halls.len() {
            let previous = i.checked_sub(1);
            // At a suitable junction the remaining wing becomes an optional detour.
            if i == boss && junction + 1 < boss
                && let Some(link) = connect(self, halls, Some(junction), i, entry, &used, PassageSearch::Disjoint)
            {
                self.lay_hall_link(halls, Some(junction), i, entry[2], link, &mut used, passage.as_mut());
                if let Some(link) = connect(self, halls, previous, i, entry, &used, PassageSearch::Disjoint) {
                    self.lay_hall_link(halls, previous, i, entry[2], link, &mut used, passage.as_mut());
                }
            } else {
                // When a shared junction is unavoidable, try a second face
                // of the previous room before reusing its incoming doorway.
                let link = connect(self, halls, previous, i, entry, &used, PassageSearch::Disjoint)
                    .or_else(|| style.and_then(|_| connect(self, halls, previous, i, entry, &used, PassageSearch::FreshExit)))
                    .or_else(|| connect(self, halls, previous, i, entry, &used, PassageSearch::Shared))
                    .expect("authored room must have an accessible door");
                let path = self.lay_hall_link(halls, previous, i, entry[2], link, &mut used, passage.as_mut());
                if i == 0 { entrance_path = path; }
            }
        }
        (entrance_path, passage)
    }

    pub(super) fn ordinary_hall(&mut self, site: usize, variant: usize, room: usize, hall: &Hall) {
        let [cx, cy, z] = hall.center;
        let [rx, ry] = hall.radii;
        let t = self.t;
        let high = if site == 13 { 6 } else { 8 };
        let closed = enclosed(site, variant, room);
        let timber = matches!(site, 0 | 1 | 7 | 9 | 13);
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                let (x, y) = (cx + dx, cy + dy);
                let outer = dx.abs() == rx || dy.abs() == ry;
                // Natural chambers meet the surrounding landscape in an uneven apron.
                // The central floor remains clear for a full patrol circuit.
                if !closed
                    && dx.abs() > rx - 5
                    && dy.abs() > ry - 5
                    && dx.abs() + dy.abs() > rx + ry - 5
                {
                    continue;
                }
                let base = self.zone.block(self.x + x, self.y + y, self.floor + z);
                // Retain the carved stone bands, plank seams and tile colors whenever
                // the battle floor already exists. Extend the pattern on new ground.
                if matches!(base[3] & 31, 0 | 2) {
                    let seam = if timber {
                        dy.rem_euclid(5) == 0
                    } else {
                        (dx + dy).rem_euclid(12) == 0
                    };
                    self.put(x, y, z, if seam { t.trim } else { shade(t.wall, 6) });
                }
                let side = if dx == rx {
                    0
                } else if dy == ry {
                    1
                } else if dx == -rx {
                    2
                } else {
                    3
                };
                let along = if side % 2 == 0 { dy } else { dx };
                let door = outer && hall.doors[side] && along.abs() <= 4;
                for dz in 1..=high {
                    let mat = if !closed || !outer || door {
                        DRY_AIR
                    } else if dz == high || dz == 1 || (timber && along.rem_euclid(6) == 0) {
                        t.trim
                    } else if along.abs() == 5 && dz == high - 1 {
                        t.light
                    } else {
                        shade(
                            t.wall,
                            if timber {
                                (along.rem_euclid(4) * 3) as i16
                            } else {
                                ((along.div_euclid(4) + dz / 3).rem_euclid(3) * 3) as i16
                            },
                        )
                    };
                    self.put(x, y, z + dz, mat);
                }
            }
        }
        if site >= 3 {
            super::region_decor::dress_room(
                self,
                site,
                variant,
                super::legacy_room_index(site / 3, site % 3, room),
                hall.center,
                hall.radii,
            );
        }
        if !closed {
            if site < 3 {
                super::grass_variants::open_ward(
                    self,
                    site,
                    variant,
                    room,
                    hall.center,
                    hall.radii,
                );
            }
            return;
        }
        // Drilled after the dress pass, including the exterior jamb in older masonry.
        for (face, &open) in hall.doors.iter().enumerate() {
            if !open {
                continue;
            }
            let n = DIRS[face];
            let r = if n[0] == 0 { ry } else { rx };
            for step in r - 1..=r + 2 {
                for w in -3..=3 {
                    let (x, y) = (cx + n[0] * step + n[1] * w, cy + n[1] * step + n[0] * w);
                    self.put(x, y, z, t.trim);
                    for dz in 1..=6 {
                        self.put(x, y, z + dz, DRY_AIR);
                    }
                }
            }
        }
    }

    pub(super) fn furnish_hall(
        &mut self,
        site: usize,
        variant: usize,
        room: usize,
        hall: &Hall,
        boss: bool,
    ) {
        if variant == 3 && (6..=8).contains(&site) {
            super::sand_ice::snow_extra::dress(self, site, room, hall.center, hall.radii, boss);
        }
        if site == 2 && variant != 0 {
            super::grass_variants::castle_finish(
                self,
                variant,
                room,
                hall.center,
                hall.radii,
                boss,
            );
        }
        if enclosed(site, variant, room) {
            walls::dress(self, site, variant, room, hall, boss);
        }
        super::furnishings::furnish(
            self,
            site,
            variant,
            room,
            hall.center,
            hall.radii,
            hall.doors,
            boss,
        );
        self.light_room(hall, enclosed(site, variant, room), super::village(site / 3, site % 3, variant), room);
    }
}
