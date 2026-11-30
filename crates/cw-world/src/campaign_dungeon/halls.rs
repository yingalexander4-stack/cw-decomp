//! The authored routes place landmarks and stairs. These plans reserve a full fighting
//! room at each retained landmark and join its actual doorways at floor height.
mod walls;
mod shape;
pub(super) use shape::RoomShape;

use super::{Builder, gate, guard_count, routes::Passages, shade};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// The engine otherwise fills unflagged air at or below sea level with seawater.
const DRY_AIR: crate::surface::Block = [255, 255, 255, 0x40];
const DIRS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const BRIDGE_RADIUS: i32 = 2;
const STUB: i32 = BRIDGE_RADIUS + 2;
const LIMIT: i32 = 124;

/// Half-width of the space reserved for a doorway and its circulation apron.
/// The caravanserai uses its original gallery dimensions.
pub(super) fn door_radius(site: usize, variant: usize) -> i32 {
    match (site, variant) {
        (3, 2) => BRIDGE_RADIUS,
        (2, _) => 7,
        _ => 6,
    }
}

#[derive(Clone, Copy)]
struct Lane {
    radius: i32,
    headroom: i32,
    open_quarry: bool,
}

impl Lane {
    fn for_site(site: usize, variant: usize) -> Self {
        Self {
            radius: door_radius(site, variant),
            headroom: if site == 13 || (site, variant) == (3, 2) { 6 } else { 9 },
            open_quarry: (site, variant) == (1, 2),
        }
    }
}

/// Between facing, offset doorways a stair can have level treads all the way
/// across its width. Nearest-centre heights would twist at each small jog.
pub(super) fn stair_axis(path: &[[i32; 2]], rise: i32, radius: i32) -> Option<usize> {
    if radius <= BRIDGE_RADIUS || rise == 0 || path.len() < 3 {
        return None;
    }
    let first = path[0];
    let last = path[path.len() - 1];
    (0..2).find(|&axis| {
        let delta = last[axis] - first[axis];
        let other = 1 - axis;
        delta.abs() >= 2 * rise.abs()
            && delta.abs() > (last[other] - first[other]).abs()
            && first[other] == path[1][other]
            && last[other] == path[path.len() - 2][other]
            && path.windows(2).all(|w| (w[1][axis] - w[0][axis]) * delta >= 0)
    })
}

pub(super) fn level_tread(path: &[[i32; 2]], axis: usize, p: [i32; 2], z0: i32, z1: i32) -> i32 {
    let length = path[path.len() - 1][axis] - path[0][axis];
    let t = ((p[axis] - path[0][axis]) as f32 / length as f32).clamp(0., 1.);
    z0 + ((z1 - z0) as f32 * t).round() as i32
}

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
                // A guided vault opens only onto the galleries actually built below.
                doors: [!super::guided_route(chapter, slot, variant); 4],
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
    shape::stretch(&mut halls, site, variant, extent);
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

/// Follow the centre line of a gallery through its right-angle turns.
fn gallery(start: [i32; 2], turns: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut path = vec![start];
    let mut p = start;
    for &goal in turns {
        for axis in 0..2 {
            let step = (goal[axis] - p[axis]).signum();
            while p[axis] != goal[axis] {
                p[axis] += step;
                path.push(p);
            }
        }
    }
    path
}

/// The forest fort's eight stockyards surround the chief's hall. Adjacent
/// yards share a straight gate. An inner lane connects both final yards to
/// the chief, so following the stockade round never ends against a fence.
fn forest_fort_link(
    halls: &[Hall], entry: [i32; 3], from: Option<usize>, to: usize,
) -> (Option<usize>, usize, Vec<[i32; 2]>) {
    let Some(from) = from else {
        let threshold = halls[to].stub(3);
        return (None, 3, gallery([entry[0], entry[1]], &[threshold]));
    };
    let last_yard = halls.len() - 2;
    if from == last_yard {
        let start = halls[from].stub(2);
        let end = halls[to].stub(0);
        let west_edge = halls[0].center[0] + halls[0].radii[0];
        let east_edge = halls[from].center[0] - halls[from].radii[0];
        let lane_x = (west_edge + east_edge) / 2;
        return (Some(2), 0, gallery(start, &[[lane_x, start[1]], [lane_x, end[1]], end]));
    }
    let a = halls[from].center;
    let b = halls[to].center;
    let face = gate::face(b[0] - a[0], b[1] - a[1]);
    let opposite = (face + 2) % 4;
    (Some(face), opposite, gallery(halls[from].stub(face), &[halls[to].stub(opposite)]))
}

/// The bow hold lies beneath the fighting deck. A companionway drops along
/// starboard, then turns into the hold from the forepeak. Planning independently
/// in a 2-D footprint would send this stair round the outside of the entire ship.
fn fore_companionway(halls: &[Hall]) -> (Option<usize>, usize, Vec<[i32; 2]>) {
    let top = halls[1].stub(0);
    let bottom = halls[2].stub(3);
    let starboard = halls[2].center[0] + halls[2].radii[0] + 11;
    (Some(0), 3, gallery(top, &[[starboard, top[1]], [starboard, bottom[1]], bottom]))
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
    lane: Lane,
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
                    // A broad stair flanked by a ninety-degree turn needs more
                    // run than a steep service stair. Prefer two treads per rise
                    // when the surrounding galleries allow a second doorway.
                    let shortfall = if lane.radius > BRIDGE_RADIUS {
                        (rise * 2 + 9 - route.len() as i32).max(0) * i32::from(rise != 0)
                    } else {
                        0
                    };
                    let score = cost + shortfall * 80;
                    if best.as_ref().is_none_or(|(prior, _, _, _)| score < *prior) {
                        best = Some((score, source_face, face, route));
                    }
                    if shortfall == 0 { break; }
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
                // In dense fortresses the shoulder can meet an existing wall. Route
                // the centre away from that wall wherever a full-width alternative fits.
                let clearance = halls.iter().enumerate().filter(|(i, h)| {
                    Some(*i) == from || *i == to || (z - h.center[2]).abs() < 8
                }).map(|(_, h)| {
                    ((q[0] - h.center[0]).abs() - h.radii[0])
                        .max((q[1] - h.center[1]).abs() - h.radii[1])
                }).min().unwrap_or(i32::MAX);
                if clearance <= BRIDGE_RADIUS {
                    continue;
                }
                let voxel = |dz| b.zone.block(b.x + q[0], b.y + q[1], b.floor + z + dz)[3] & 31;
                let water_or_air = matches!(voxel(0), 0 | 2);
                let cost2 = cost
                    + 10
                    + (lane.radius - clearance + 1).max(0) * 6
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
        self.floor_lane_recorded(
            path,
            z0,
            z1,
            Lane {
                radius: 2,
                headroom: 6,
                open_quarry: false,
            },
            &[],
            None,
        );
    }

    pub(super) fn refit_entrance_lane(
        &mut self,
        path: &[[i32; 2]],
        z0: i32,
        z1: i32,
        site: usize,
        variant: usize,
    ) {
        self.floor_lane_recorded(path, z0, z1, Lane::for_site(site, variant), &[], None);
    }

    fn floor_lane_recorded(
        &mut self,
        path: &[[i32; 2]],
        z0: i32,
        z1: i32,
        lane: Lane,
        halls: &[Hall],
        mut passage: Option<&mut Passages>,
    ) {
        // Assign each floor cell to its nearest section. Repeatedly stamping squares
        // on a bend leaves extra stair treads suspended above the inner corner.
        let mut cells = HashMap::new();
        for (j, &[x, y]) in path.iter().enumerate() {
            // The already paved broad landings reach to both ends of the
            // stair. Use the full intervening run for shallow camera-friendly treads.
            let landing = if lane.radius == BRIDGE_RADIUS { 4 } else { 1 };
            let run = path.len().saturating_sub(2 * landing + 1).max(1);
            let tread = j.saturating_sub(landing).min(run);
            let z = z0 + ((z1 - z0) as f32 * tread as f32 / run as f32).round() as i32;
            for dx in -lane.radius..=lane.radius {
                for dy in -lane.radius..=lane.radius {
                    let distance = dx * dx + dy * dy;
                    let entry = cells.entry([x + dx, y + dy]).or_insert((i32::MAX, z));
                    if distance < entry.0 {
                        *entry = (distance, z);
                    }
                }
            }
        }
        let axis = stair_axis(path, z1 - z0, lane.radius);
        for ([x, y], (distance, nearest_z)) in cells {
            let z = axis.map_or(nearest_z, |a| level_tread(path, a, [x, y], z0, z1));
            if !(-127..=127).contains(&x) || !(-127..=127).contains(&y) {
                continue;
            }
            // Let a close room provide its own outer wall. Widening a stair
            // must not cut an extra door in a neighbouring hall or the deck above.
            let mut headroom = lane.headroom;
            if lane.radius > BRIDGE_RADIUS {
                for h in halls {
                    if (x - h.center[0]).abs() > h.radii[0] || (y - h.center[1]).abs() > h.radii[1]
                    {
                        continue;
                    }
                    let dz = h.center[2] - z;
                    if dz > 0 {
                        headroom = headroom.min(dz - 1);
                    }
                    if distance > 2 * BRIDGE_RADIUS.pow(2) && dz > -8 && dz <= 0 {
                        headroom = 0;
                    }
                }
            }
            if headroom == 0 {
                continue;
            }
            if let Some(plan) = passage.as_deref_mut() {
                plan.record(x, y, z);
            }
            if lane.open_quarry {
                super::grass_variants::cut_quarry_bench(self, x, y, z);
            }
            if matches!(
                self.zone.block(self.x + x, self.y + y, self.floor + z)[3] & 31,
                0 | 2
            ) {
                self.put(x, y, z, self.t.trim);
            }
            for dz in 1..=headroom {
                self.put(x, y, z + dz, DRY_AIR);
            }
        }
    }

    fn lay_hall_link(
        &mut self,
        halls: &mut [Hall],
        from: Option<usize>,
        to: usize,
        entry_z: i32,
        (source, destination, route): (Option<usize>, usize, Vec<[i32; 2]>),
        used: &mut [bool],
        lane: Lane,
        mut passage: Option<&mut Passages>,
    ) -> Vec<[i32; 2]> {
        let reserve = |used: &mut [bool], path: &[[i32; 2]]| {
            for &[x, y] in path {
                let clearance = lane.radius * 2 + 1;
                for dx in -clearance..=clearance {
                    for dy in -clearance..=clearance {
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
        if lane.radius == BRIDGE_RADIUS {
            self.floor_lane_recorded(&route, z0, z1, lane, halls, passage.as_deref_mut());
            self.light_passage(&route, z0, z1, lane.radius);
        }
        reserve(used, &route);
        let mut open_door = |room: usize, face: usize| {
            halls[room].doors[face] = true;
            let [x, y] = halls[room].stub(face);
            let [dx, dy] = DIRS[face];
            let landing: Vec<_> = (0..=STUB + 1).map(|k| [x - k * dx, y - k * dy]).collect();
            self.floor_lane_recorded(
                &landing,
                halls[room].center[2],
                halls[room].center[2],
                lane,
                halls,
                passage.as_deref_mut(),
            );
            reserve(used, &landing);
            landing
        };
        if let (Some(room), Some(face)) = (from, source) {
            open_door(room, face);
        }
        let landing = open_door(to, destination);
        if lane.radius > BRIDGE_RADIUS {
            // Stamp stair treads last: a broad flat landing splays into the bend
            // and would otherwise overwrite its first or last several risers.
            self.floor_lane_recorded(&route, z0, z1, lane, halls, passage.as_deref_mut());
            self.light_passage(&route, z0, z1, lane.radius);
        }
        if from.is_none() {
            let mut entry_route = route;
            entry_route.extend(landing.into_iter().skip(1));
            return entry_route;
        }
        Vec::new()
    }

    pub(super) fn link_halls(
        &mut self, halls: &mut [Hall], entry: [i32; 3], site: usize, variant: usize,
    ) -> (Vec<[i32; 2]>, Option<Passages>) {
        let lane = Lane::for_site(site, variant);
        let style = super::routes::style(site, variant);
        let mut passage = style.map(|s| Passages::new(s, entry));
        let mut used = vec![false; 65536];
        let mut entrance_path = Vec::new();
        let boss = halls.len() - 1;
        let junction = crate::dungeon_access::required_room_visits(boss).saturating_sub(1);
        for i in 0..halls.len() {
            let previous = i.checked_sub(1);
            if (site, variant) == (16, 0) && i == boss {
                // The sorting floor meets the vault through a timbered rock drift.
                // Its two mouths belong to the same narrow seam under the hillside.
                halls[boss - 1].doors[2] = true;
                halls[boss].doors[0] = true;
                continue;
            }
            if (site, variant) == (1, 0) {
                let link = forest_fort_link(halls, entry, previous, i);
                let path = self.lay_hall_link(halls, previous, i, entry[2], link, &mut used, lane, passage.as_mut());
                if i == 0 { entrance_path = path; }
                if i == boss {
                    let first_inner_gate = Some(boss - 2);
                    let link = forest_fort_link(halls, entry, first_inner_gate, boss);
                    self.lay_hall_link(halls, first_inner_gate, boss, entry[2], link, &mut used, lane, passage.as_mut());
                }
                continue;
            }
            // At a suitable junction the remaining wing becomes an optional detour.
            if i == boss && junction + 1 < boss
                && let Some(link) = connect(self, halls, Some(junction), i, entry, &used, PassageSearch::Disjoint, lane)
            {
                self.lay_hall_link(halls, Some(junction), i, entry[2], link, &mut used, lane, passage.as_mut());
                // On tightly packed decks and terraces there may be no room
                // for a second disjoint gallery. Let the last ward join the
                // existing guardian approach through a fresh door there.
                let onward = connect(self, halls, previous, i, entry, &used, PassageSearch::Disjoint, lane)
                    .or_else(|| match (site, variant) {
                        (4, 3) | (6, 0) | (13, 2 | 3) => {
                            connect(self, halls, previous, i, entry, &used, PassageSearch::FreshExit, lane)
                        }
                        _ => None,
                    });
                if let Some(link) = onward {
                    self.lay_hall_link(halls, previous, i, entry[2], link, &mut used, lane, passage.as_mut());
                }
            } else {
                // When a shared junction is unavoidable, try a second face
                // of the previous room before reusing its incoming doorway.
                let link = ((site, variant, i) == (13, 0, 2)).then(|| fore_companionway(halls))
                    .or_else(|| connect(self, halls, previous, i, entry, &used, PassageSearch::Disjoint, lane))
                    .or_else(|| style.and_then(|_| connect(self, halls, previous, i, entry, &used, PassageSearch::FreshExit, lane)))
                    .or_else(|| connect(self, halls, previous, i, entry, &used, PassageSearch::Shared, lane))
                    .expect("authored room must have an accessible door");
                let path = self.lay_hall_link(halls, previous, i, entry[2], link, &mut used, lane, passage.as_mut());
                if i == 0 { entrance_path = path; }
            }
        }
        (entrance_path, passage)
    }

    /// Cut the complete portal after architectural trim and room dressings have
    /// been placed. Keep the full landing through both faces of a thick doorway.
    pub(super) fn clear_hall_thresholds(&mut self, site: usize, variant: usize, halls: &[Hall]) {
        if (site, variant) == (3, 2) {
            return;
        }
        let lane = Lane::for_site(site, variant);
        for (room, h) in halls[..halls.len() - 1].iter().enumerate() {
            let shape = RoomShape::at(site, variant, room);
            let [cx, cy, z] = h.center;
            for (face, [nx, ny]) in DIRS.into_iter().enumerate() {
                if !h.doors[face] {
                    continue;
                }
                let r = h.radii[face % 2];
                // Give the camera and player space to turn immediately inside
                // the hall. A timber frame or a shrine pier set right behind a
                // wide arch is otherwise just as restrictive as a narrow door.
                for step in r - 10..=r + 2 {
                    let apron = lane.radius + i32::from(step <= r - 3) * 2;
                    for w in -apron..=apron {
                        let x = cx + nx * step + ny * w;
                        let y = cy + ny * step + nx * w;
                        // The wider turn is inside the room. On an L-shaped
                        // landing the return wall can run beside that turn.
                        if step < r && !shape.interior(h.radii, x - cx, y - cy) {
                            continue;
                        }
                        let high = halls
                            .iter()
                            .filter(|other| {
                                other.center[2] > z
                                    && (x - other.center[0]).abs() <= other.radii[0]
                                    && (y - other.center[1]).abs() <= other.radii[1]
                            })
                            .map(|other| other.center[2] - z - 1)
                            .min()
                            .unwrap_or(lane.headroom)
                            .min(lane.headroom);
                        // Only the above-floor opening: stairs may already start
                        // beyond the arch, and their exact treads are preserved.
                        let first = if step > r { 2 } else { 1 };
                        if step <= r
                            && matches!(
                                self.zone.block(self.x + x, self.y + y, self.floor + z)[3] & 31,
                                0 | 2
                            )
                        {
                            self.put(x, y, z, self.t.trim);
                        }
                        for dz in first..=high {
                            self.put(x, y, z + dz, DRY_AIR);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn ordinary_hall(&mut self, site: usize, variant: usize, room: usize, hall: &Hall) {
        let [cx, cy, z] = hall.center;
        let [rx, ry] = hall.radii;
        let t = self.t;
        let high = if site == 13 { 6 } else { 8 };
        let closed = enclosed(site, variant, room);
        let timber = matches!(site, 0 | 1 | 7 | 9 | 13);
        let shape = RoomShape::at(site, variant, room);
        let doorway = if (site, variant) == (3, 2) { 4 } else { door_radius(site, variant) };
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                let (x, y) = (cx + dx, cy + dy);
                if !shape.contains(hall.radii, dx, dy) { continue; }
                let outer = !shape.interior(hall.radii, dx, dy);
                // Natural chambers meet the surrounding landscape in an uneven apron.
                // The central floor remains clear for a full patrol circuit.
                if !closed && shape == RoomShape::Rectangle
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
                let door = outer && (dx.abs() == rx || dy.abs() == ry) && hall.doors[side] && along.abs() <= doorway;
                // A low retaining course marks two arcs of an open terrace.
                // Its remaining approaches stay flush with the landscape.
                let curb = !closed && site != 2 && shape != RoomShape::Rectangle && outer && !door
                    && (dx > doorway && dy > 3 || dy < -doorway && dx < -3);
                for dz in 1..=high {
                    let mat = if curb && dz == 1 {
                        t.trim
                    } else if !closed || !outer || door {
                        DRY_AIR
                    } else if dz == high || dz == 1 || (timber && along.rem_euclid(6) == 0) {
                        t.trim
                    } else if (!self.planned_routes || hall.doors[side])
                        && along.abs() == 5
                        && dz == high - 1
                    {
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
        if site >= 3 && shape == RoomShape::Rectangle {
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
            let half = if (site, variant) == (3, 2) { 3 } else { doorway };
            for step in r - 1..=r + 2 {
                for w in -half..=half {
                    let (x, y) = (cx + n[0] * step + n[1] * w, cy + n[1] * step + n[0] * w);
                    self.put(x, y, z, t.trim);
                    let clearance = if (site, variant) == (3, 2) || site == 13 { 6 } else { 8 };
                    for dz in 1..=clearance {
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
        branch: Option<super::treasury::Branch>,
    ) {
        if variant == 3 && (6..=8).contains(&site) {
            super::sand_ice::snow_extra::dress(self, site, room, hall.center, hall.radii, boss, branch);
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
            branch,
        );
        let shape = RoomShape::at(site, variant, room);
        if site == 2 && !super::castle_plan::covered(variant, room) {
            self.light_castle_yard(hall, shape);
        } else {
            self.light_room(hall, shape, enclosed(site, variant, room), super::village(site / 3, site % 3, variant), room);
        }
    }
}
