//! A complete solo expedition through generated terrain, using the same spawn and
//! hit handlers as the live game. Opt-in surveys generate the full layout catalogue.
#[path = "biome_campaign/arrivals.rs"]
mod arrivals;
#[path = "biome_campaign/camera.rs"]
mod camera;
#[path = "biome_campaign/routes.rs"]
mod routes;
#[path = "biome_campaign/seed_sweep.rs"]
mod seed_sweep;
#[path = "biome_campaign/treasure_branches.rs"]
mod treasure_branches;

use std::collections::{BTreeMap, HashSet, VecDeque};

use cw_net::{EntityData, ServerUpdate, packet::Hit};
use cw_server::server::spawn_creatures_with;
use cw_sim::combat::{CreatureState, apply_hit};
use cw_world::{
    World,
    campaign::{SEED, chapters},
    campaign_dungeon, campaign_encounter,
    world::PlayerInfo,
};

#[derive(Default)]
struct Party {
    entities: BTreeMap<i64, EntityData>,
    states: BTreeMap<i64, CreatureState>,
}

impl Party {
    fn approach(&mut self, world: &mut World, pos: [i64; 3]) {
        let player = self
            .entities
            .entry(1)
            .or_insert_with(EntityData::constructed);
        player.0[0x50] = 0;
        player.0[0x15c..0x160].copy_from_slice(&100.0f32.to_le_bytes());
        for (i, v) in pos.iter().enumerate() {
            player.0[8 * i..8 * i + 8].copy_from_slice(&v.to_le_bytes());
        }
        world.players = vec![PlayerInfo {
            id: 1,
            level: 1,
            pos,
        }];
        spawn_creatures_with(
            world,
            &mut self.entities,
            &mut self.states,
            (pos[0] >> 24) as i32,
            (pos[1] >> 24) as i32,
            false,
        );
    }

    fn defeat(&mut self, world: &mut World, target: i64, level: i32) {
        let entity = &self.entities[&target];
        assert_eq!(
            i32::from_le_bytes(entity.0[0x180..0x184].try_into().unwrap()),
            level
        );
        if campaign_dungeon::room_of(target).is_some() {
            for (i, limit) in [3.601, 3.601, 5.401].into_iter().enumerate() {
                let start = 0x70 + i * 4;
                let size = f32::from_le_bytes(entity.0[start..start + 4].try_into().unwrap());
                assert!(
                    size > 0.0 && size <= limit,
                    "actor {target} too large for passage: {size}"
                );
            }
        }
        assert!(self.strike(world, target), "target {target} survived");
    }

    fn strike(&mut self, world: &mut World, target: i64) -> bool {
        let hp = f32::from_le_bytes(self.entities[&target].0[0x15c..0x160].try_into().unwrap());
        assert!(hp.is_finite() && hp > 0.0);
        let mut hit = Hit::default();
        hit.0[..8].copy_from_slice(&1i64.to_le_bytes());
        hit.0[8..16].copy_from_slice(&target.to_le_bytes());
        hit.0[16..20].copy_from_slice(&(hp + hp).to_le_bytes());
        let mut out = ServerUpdate::default();
        apply_hit(
            world,
            &mut self.entities,
            &mut self.states,
            &hit,
            &mut out,
            &mut Default::default(),
            false,
        );
        let defeated =
            f32::from_le_bytes(self.entities[&target].0[0x15c..0x160].try_into().unwrap()) <= 0.0;
        assert_eq!(defeated, !out.kills.is_empty());
        defeated
    }
}

/// Native furniture uses a rotated collision box independently of the terrain mesh.
fn blocking_statics(zone: &cw_world::zone::Zone) -> HashSet<[i32; 3]> {
    let mut blocked = HashSet::new();
    for s in &zone.statics {
        if matches!(s.kind, 6 | 7 | 9) || matches!(s.kind, 1 | 2 | 3 | 5 | 8) && s.b30 == 0 {
            continue;
        }
        let mut size = s.scale.map(f64::from);
        if s.rotation % 2 != 0 {
            size.swap(0, 1);
        }
        let [cx, cy, bottom] = [s.x, s.y, s.z].map(|v| v as f64 / 65536.);
        let voxel_span = |lo: f64, hi: f64| lo.floor() as i32..hi.ceil() as i32;
        for x in voxel_span(cx - size[0] / 2., cx + size[0] / 2.) {
            for y in voxel_span(cy - size[1] / 2., cy + size[1] / 2.) {
                for z in voxel_span(bottom, bottom + size[2]) {
                    blocked.insert([x, y, z]);
                }
            }
        }
    }
    blocked
}

/// Check walkable headroom through the interior, starting at the signed entrance.
fn reachable_floor(zone: &cw_world::zone::Zone, start: [i32; 3]) -> HashSet<[i32; 3]> {
    accessible_ground(zone, start, |_| true)
}

fn accessible_ground(
    zone: &cw_world::zone::Zone,
    start: [i32; 3],
    allowed: impl Fn([i32; 3]) -> bool,
) -> HashSet<[i32; 3]> {
    walk_ground(zone, start, |p, _steps| allowed(p))
}

fn walk_ground(
    zone: &cw_world::zone::Zone,
    start: [i32; 3],
    allowed: impl FnMut([i32; 3], usize) -> bool,
) -> HashSet<[i32; 3]> {
    walk_grid(
        start, |x, y| zone.contains(x, y),
        |x, y, z| zone.block(x, y, z)[3] & 31, &blocking_statics(zone), allowed,
    )
}

fn walk_grid(
    start: [i32; 3],
    contains: impl Fn(i32, i32) -> bool,
    kind_at: impl Fn(i32, i32, i32) -> u8,
    furniture: &HashSet<[i32; 3]>,
    mut allowed: impl FnMut([i32; 3], usize) -> bool,
) -> HashSet<[i32; 3]> {
    let walkable = |[x, y, z]: [i32; 3]| {
        let kind = |h| kind_at(x, y, h);
        !matches!(kind(z - 1), 0 | 2)
            && (z..z + 3).all(|h| kind(h) == 0 && !furniture.contains(&[x, y, h]))
    };
    assert!(
        walkable(start),
        "dungeon pin must be on a standable entrance: {start:?}"
    );
    let mut reached = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some(([x, y, z], steps)) = queue.pop_front() {
        for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let (xx, yy) = (x + dx, y + dy);
            if !contains(xx, yy) {
                continue;
            }
            for h in [z, z + 1, z - 1] {
                let p = [xx, yy, h];
                if !reached.contains(&p)
                    && walkable(p)
                    && (h <= z || kind_at(x, y, h + 2) == 0)
                    && (h >= z || kind_at(xx, yy, z + 2) == 0)
                    && allowed(p, steps + 1)
                {
                    reached.insert(p);
                    queue.push_back((p, steps + 1));
                }
            }
        }
    }
    reached
}

/// Inspect the generated floors on arrival and after any guardian gate opens. Returns one
/// reachable position per combat room at which a living player can discover it.
fn check_layout(
    zone: &mut cw_world::zone::Zone,
    dungeon: &cw_world::campaign::Dungeon,
) -> Result<Vec<[i64; 3]>, Vec<String>> {
    let (chapter, slot) = (dungeon.chapter, dungeon.slot);
    let ordinary_rooms = campaign_dungeon::room_count(chapter, slot) - 1;
    let mut visits = vec![None; ordinary_rooms];
    let arrival = campaign_dungeon::arrival(zone, dungeon).map(|p| (p >> 16) as i32);
    assert_eq!([arrival[0], arrival[1]], dungeon.entrance());
    let on_arrival = reachable_floor(zone, arrival);
    let village = campaign_dungeon::village(chapter, slot, dungeon.variant);
    let immediate = campaign_dungeon::guardian_open_on_arrival(chapter, slot, dungeon.variant);
    let unlocked;
    let open = if immediate {
        assert!(
            !campaign_dungeon::set_boss_gate(zone, false),
            "the guardian must stay accessible"
        );
        &on_arrival
    } else {
        assert!(campaign_dungeon::set_boss_gate(zone, true));
        unlocked = reachable_floor(zone, arrival);
        assert!(campaign_dungeon::set_boss_gate(zone, false));
        &unlocked
    };
    let [cx, cy] = dungeon.center();
    let mut faults = Vec::new();
    let mut chest_positions = Vec::new();
    for chest in zone.statics.iter().filter(|s| campaign_dungeon::treasure::ordinal(s).is_some()) {
        let pos = [chest.x, chest.y, chest.z].map(|v| (v >> 16) as i32);
        let [dx, dy] = [[0, -2], [-2, 0], [0, 2], [2, 0]][chest.rotation as usize];
        let approach = [pos[0] + dx, pos[1] + dy, pos[2]];
        if !open.contains(&approach) {
            faults.push(format!("treasure chest at {pos:?} lacks a walkable approach"));
        }
        if chest_positions.iter().any(|&other| dist2(other, pos) < 8 * 8) {
            faults.push(format!("treasure chests overlap at {pos:?}"));
        }
        chest_positions.push(pos);
        assert_eq!(chest.b30, 2);
        let loot: Vec<_> = chest.inventory.pages.iter().flatten().filter(|slot| slot.count > 0).collect();
        assert_eq!(loot.len(), 1);
        assert_eq!(loot[0].count, 1);
        assert!((3..=9).contains(&loot[0].item.item_type));
    }
    let mut ordinary = 0;
    let mut guardians = 0;
    let mut attendants = 0;
    for s in &zone.spawns {
        // The settlement sweep traverses the surrounding districts across zone seams.
        // The original room-count and inner-court checks here remain scoped to the core.
        if campaign_dungeon::village_district(s.id()).is_some() { continue; }
        let Some(room) = campaign_dungeon::room_of(s.id()) else {
            continue;
        };
        let boss = campaign_dungeon::boss_site(s.id()).is_some();
        let boss_room = campaign_dungeon::guardian_room_site(s.id()).is_some();
        if boss {
            guardians += 1
        } else if boss_room {
            attendants += 1;
            assert_eq!(s.b10e8, 0, "attendant has a boss stat boost");
            assert_eq!(s.level, dungeon.level);
        } else {
            ordinary += 1
        }
        let pos = [s.x, s.y, s.z];
        let feet = pos.map(|v| (v >> 16) as i32);
        let [x, y, z] = feet;
        let label = format!("room {room}, spawn ({}, {}, {z})", x - cx, y - cy);
        if boss_room {
            if on_arrival.contains(&feet) != immediate || !open.contains(&feet) {
                faults.push(format!(
                    "{label} guardian reachable on arrival={} opened={}",
                    on_arrival.contains(&feet),
                    open.contains(&feet)
                ));
            }
        } else if !on_arrival.contains(&feet) {
            faults.push(format!("{label} unreachable on arrival"));
        } else if campaign_dungeon::visit_room(zone, chapter, slot, pos) == Some(room) {
            visits[room] = Some(pos);
        }
        let scale = if boss { 2.0 } else { 1.0 };
        let [width, depth, height] = s.appearance.scale.map(|v| f64::from(v) * scale);
        let [sx, sy, sz] = pos.map(|v| v as f64 / 65536.0);
        'actor: for xx in (sx - 0.499 * width).floor() as i32..=(sx + 0.499 * width).floor() as i32
        {
            for yy in (sy - 0.499 * depth).floor() as i32..=(sy + 0.499 * depth).floor() as i32 {
                for zz in sz.floor() as i32..=(sz + height - 0.001).floor() as i32 {
                    if !matches!(zone.block(xx, yy, zz)[3] & 31, 0 | 2) {
                        faults.push(format!(
                            "{label} intersects block at ({}, {}, {})",
                            xx - cx,
                            yy - cy,
                            zz - z
                        ));
                        break 'actor;
                    }
                }
            }
        }
    }
    for (room, pos) in visits.iter().enumerate() {
        if pos.is_none() {
            faults.push(format!(
                "room {room} lacks an accessible visit trigger at its guards"
            ));
        }
    }
    let geom = zone.campaign_site.as_ref().unwrap();
    for room in 0..=ordinary_rooms {
        let ([cx, cy, floor], [rx, ry]) = geom.room_bounds(room).unwrap();
        let native = zone.statics.iter().any(|s| {
            let [x, y, z] = [s.x, s.y, s.z].map(|v| (v >> 16) as i32);
            geom.room_interior_xy(room, x, y)
                && if village {
                    (z - floor - 1).abs() <= 7 && !matches!(zone.block(x, y, z - 1)[3] & 31, 0 | 2)
                } else {
                    z == floor + 1
                }
        });
        // Hand-built thrones, chart tables, tool racks, mine carts and vats
        // also count: their brass or iron fittings are part of the voxel mesh.
        let built = || {
            (cx - rx + 1..cx + rx).any(|x| {
                (cy - ry + 1..cy + ry).any(|y| {
                    geom.room_interior_xy(room, x, y) && (floor + 1..=floor + 5)
                        .any(|z| matches!(zone.block(x, y, z), [186, 145, 65, 1] | [68, 71, 74, 1]))
                })
            })
        };
        if !native && !built() {
            faults.push(format!("room {room} has no furnishings at its floor"));
        }
    }
    check_encounters(zone, dungeon, &on_arrival, &mut faults);
    assert_eq!(ordinary, campaign_dungeon::sentry_count(chapter, slot));
    assert_eq!(attendants, campaign_dungeon::attendant_count(chapter, slot, dungeon.variant));
    assert_eq!(guardians, 1);
    if faults.is_empty() {
        Ok(visits.into_iter().map(Option::unwrap).collect())
    } else {
        Err(faults)
    }
}

/// Sample every voxel crossed by a patrol leg, including its final return to the first waypoint.
fn leg(from: [i32; 3], to: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    let delta: [i32; 3] = std::array::from_fn(|k| to[k] - from[k]);
    let length = delta.iter().copied().map(i32::abs).max().unwrap().max(1);
    (0..=length).map(move |n| {
        std::array::from_fn(|k| {
            from[k] + (delta[k] * n + delta[k].signum() * (length / 2)) / length
        })
    })
}

fn dist2(a: [i32; 3], b: [i32; 3]) -> i32 {
    (0..3).map(|i| (a[i] - b[i]).pow(2)).sum()
}

fn visible(zone: &cw_world::zone::Zone, mut from: [i32; 3], mut to: [i32; 3]) -> bool {
    from[2] += 2;
    to[2] += 2;
    leg(from, to).all(|[x, y, z]| matches!(zone.block(x, y, z)[3] & 31, 0 | 2))
}

#[derive(Default)]
struct Patrol {
    members: Vec<[i32; 3]>,
    path: HashSet<[i32; 3]>,
    moving: bool,
}

/// Find a standable place to engage one group by sight or by an aimed ranged hit.
/// Avoid all other patrol circuits' 20-block sight radii, including adjoining rooms.
fn can_pull(
    zone: &cw_world::zone::Zone,
    reached: &HashSet<[i32; 3]>,
    target: &(usize, usize, usize),
    groups: &BTreeMap<(usize, usize, usize), Patrol>,
) -> bool {
    const SIGHT: i32 = 20;
    const SHOT: i32 = 28;
    for &member in &groups[target].members {
        let nearby: Vec<_> = groups
            .iter()
            .filter(|(key, _)| *key != target)
            .flat_map(|(_, group)| group.path.iter().copied())
            .filter(|&q| dist2(q, member) <= (SIGHT + SHOT).pow(2))
            .collect();
        for dx in -SHOT..=SHOT {
            for dy in -SHOT..=SHOT {
                for dz in -4..=4 {
                    let p = [member[0] + dx, member[1] + dy, member[2] + dz];
                    if (4 * 4..=SHOT * SHOT).contains(&dist2(member, p))
                        && reached.contains(&p)
                        && visible(zone, member, p)
                        && nearby.iter().all(|&q| dist2(q, p) >= SIGHT * SIGHT || !visible(zone, q, p))
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// On a graded street, test whether someone on foot can cross the edge, with
/// clearance for their head on each one-block step both into and out of the lot.
fn crosses_plaza_edge(zone: &cw_world::zone::Zone, reached: &HashSet<[i32; 3]>, [x,y,z]: [i32;3], dx: i32, dy: i32) -> bool {
    let mut heights: Vec<_> = (z-12..=z+12).filter(|&h| reached.contains(&[x-2*dx, y-2*dy, h])).collect();
    for step in -1..=2 {
        let (xx, yy) = (x+step*dx, y+step*dy);
        let mut next = Vec::new();
        for &from in &heights {
            for h in [from, from+1, from-1] {
                if !next.contains(&h) && reached.contains(&[xx,yy,h])
                    && (h <= from || zone.block(xx-dx, yy-dy, h+2)[3]&31 == 0)
                    && (h >= from || zone.block(xx, yy, from+2)[3]&31 == 0) { next.push(h); }
            }
        }
        if next.is_empty() { return false; }
        heights = next;
    }
    true
}

/// Trace each patrol leg with the actual defender's collision volume and the native furniture.
fn check_patrol_circuits(
    zone: &cw_world::zone::Zone,
    can_stand: impl Fn([i32; 3]) -> bool,
    faults: &mut Vec<String>,
) -> BTreeMap<(usize, usize, usize), Patrol> {
    let mut groups = BTreeMap::<_, Patrol>::new();
    let furniture = blocking_statics(zone);
    for spawn in &zone.spawns {
        if campaign_dungeon::village_district(spawn.id()).is_some() { continue; }
        let Some(pack) = campaign_dungeon::guard_pack(spawn.id()) else {
            continue;
        };
        let home = [spawn.x, spawn.y, spawn.z].map(|v| (v >> 16) as i32);
        let waypoints = spawn
            .ai
            .as_ref()
            .and_then(|ai| ai.walk_path())
            .expect("each patrol has a post or a circuit");
        let group = groups.entry(pack).or_default();
        group.members.push(home);
        let [w, d, h] = spawn.appearance.scale;
        let body_fits = |[x, y, z]: [i32; 3]| {
            let half_w = ((w + 0.998) * 0.5).floor() as i32;
            let half_d = ((d + 0.998) * 0.5).floor() as i32;
            (x - half_w..=x + half_w).all(|xx| {
                (y - half_d..=y + half_d).all(|yy| {
                    (z..z + h.ceil() as i32).all(|zz| {
                        matches!(zone.block(xx, yy, zz)[3] & 31, 0 | 2)
                            && !furniture.contains(&[xx, yy, zz])
                    })
                })
            })
        };
        let mut prev = home;
        group.path.insert(home);
        let moving = waypoints.len() > 1;
        group.moving |= moving;
        if moving && (waypoints.len() < 4 || waypoints.iter().collect::<HashSet<_>>().len() < 4) {
            faults.push(format!(
                "room {} pack {} lacks a complete circuit",
                pack.1, pack.2
            ));
        }
        for &p in waypoints.iter().chain(waypoints.first()) {
            let p = p.map(|v| (v >> 16) as i32);
            for q in leg(prev, p) {
                group.path.insert(q);
                if !can_stand(q) || !body_fits(q) {
                    faults.push(format!(
                        "room {} pack {} patrol obstructed at {q:?}",
                        pack.1, pack.2
                    ));
                    break;
                }
            }
            prev = p;
        }
    }
    groups
}

fn check_encounters(
    zone: &cw_world::zone::Zone,
    dungeon: &cw_world::campaign::Dungeon,
    reached: &HashSet<[i32; 3]>,
    faults: &mut Vec<String>,
) {
    let rooms = campaign_dungeon::room_count(dungeon.chapter, dungeon.slot);
    let geom = zone.campaign_site.as_ref().unwrap();
    let groups = check_patrol_circuits(zone, |p| reached.contains(&p), faults);
    if campaign_dungeon::village(dungeon.chapter, dungeon.slot, dungeon.variant) {
        let total_guards: usize = groups.values().map(|g| g.members.len()).sum();
        let mobile: usize = groups.values().filter(|g| g.moving).map(|g| g.members.len()).sum();
        if mobile * 2 < total_guards + 1 {
            faults.push(format!("only {mobile} of {} village residents patrol", total_guards + 1));
        }
        let arrival = campaign_dungeon::arrival(zone, dungeon).map(|v| (v >> 16) as i32);
        let [x, y, z] = geom.gate_center;
        let boss = [x, y, z + 1];
        let [cx, cy] = dungeon.center();
        if (x - cx).abs() > 17 || (y - cy).abs() > 17 {
            faults.push("village guardian is outside the central square".into());
        }
        if geom.protects_block(x, y, z) {
            faults.push("village guardian still has a protected vault".into());
        }
        // Keep the main road inhabited. A player approaching the square takes some fights,
        // while most of the settlement can be explored or bypassed at their discretion.
        let main_road: HashSet<_> = leg(arrival, boss)
            .flat_map(|p| (-2..=2).map(move |dx| (p[0] + dx, p[1])))
            .collect();
        let approach: Vec<_> = reached
            .iter()
            .filter(|p| main_road.contains(&(p[0], p[1])))
            .copied()
            .collect();
        let threatens = |group: &Patrol, p: [i32; 3]| {
            group
                .path
                .iter()
                .any(|&q| dist2(q, p) < 81 && visible(zone, q, p))
        };
        if !groups
            .values()
            .any(|group| approach.iter().any(|&p| threatens(group, p)))
        {
            faults.push("no patrol can see the main approach to the village square".into());
        }
        // Allow the guards nearest the direct approach. Prove the rest can all be skipped
        // simultaneously, including every point of their moving patrols.
        let mut by_road: Vec<_> = groups
            .values()
            .map(|group| {
                let nearest = approach
                    .iter()
                    .flat_map(|&p| group.path.iter().map(move |&q| dist2(p, q)))
                    .min()
                    .unwrap_or(i32::MAX);
                (nearest, group)
            })
            .collect();
        by_road.sort_by_key(|&(nearest, _)| nearest);
        let permitted = (by_road.len() - 1) / 2;
        let mut dangerous = BTreeMap::<(i32, i32), Vec<i32>>::new();
        for p in by_road
            .into_iter()
            .skip(permitted)
            .flat_map(|(_, group)| &group.path)
            .copied()
        {
            for dx in -8i32..=8 {
                for dy in -8i32..=8 {
                    if dx * dx + dy * dy >= 81 {
                        continue;
                    }
                    let heights = dangerous.entry((p[0] + dx, p[1] + dy)).or_default();
                    if !heights.contains(&p[2]) {
                        heights.push(p[2]);
                    }
                }
            }
        }
        let safe = |[x, y, z]: [i32; 3]| {
            dangerous
                .get(&(x, y))
                .is_none_or(|levels| levels.iter().all(|&h| (h - z).abs() >= 9))
        };
        if !safe(arrival) || !accessible_ground(zone, arrival, safe).contains(&boss) {
            faults
                .push("no walk to the village guardian bypasses most of the street guards".into());
        }
        if (dungeon.chapter, dungeon.slot, dungeon.variant) == (1, 0, 0) {
            let bridge = (cx + 32..=cx + 53).flat_map(|x| {
                (-3..=3).flat_map(move |dy| (z - 4..=z + 1).map(move |h| [x, cy + dy, h]))
            });
            if !bridge
                .filter(|p| reached.contains(p))
                .any(|p| groups.values().any(|group| threatens(group, p)))
            {
                faults.push("the oasis bridge landing is undefended".into());
            }
        }
    }
    for room in 0..rooms - 1 {
        let (center, [rx, ry]) = geom.room_bounds(room).unwrap();
        let [cx, cy, z] = center;
        if rx < 15 || ry < 14 {
            faults.push(format!("room {room} too narrow ({rx},{ry})"));
        }
        let enclosed = campaign_dungeon::room_is_enclosed(
            dungeon.chapter,
            dungeon.slot,
            dungeon.variant,
            room,
        );
        let mut open_sides = 0;
        for axis in 0..2 {
            let (radius, span) = if axis == 0 { (rx, ry) } else { (ry, rx) };
            for side in [-1, 1] {
                // Follow the perimeter itself. A rotunda's western wall, for
                // example, moves east as each cross-section nears its ends.
                let edge: Vec<_> = (-span..=span)
                    .filter_map(|n| {
                        (-radius..=radius).rev().map(|r| {
                            if axis == 0 {
                                (cx + side * r, cy + n)
                            } else {
                                (cx + n, cy + side * r)
                            }
                        }).find(|&(x, y)| geom.room_contains_xy(room, x, y))
                    })
                    .collect();
                let wall = |&(x, y): &(i32, i32)| !matches!(zone.block(x, y, z + 2)[3] & 31, 0 | 2);
                let solid = edge.iter().filter(|p| wall(p)).count();
                if !enclosed && geom.village {
                    let (dx, dy) = if axis == 0 { (side, 0) } else { (0, side) };
                    let lanes = (-span..=span).filter(|&n| {
                        let (x, y) = (cx + dx * radius + dy * n, cy + dy * radius + dx * n);
                        crosses_plaza_edge(zone, reached, [x, y, z + 1], dx, dy)
                    }).count() as i32;
                    if 2 * lanes >= 2 * span + 1 { open_sides += 1; }
                } else if 2 * solid < edge.len() {
                    open_sides += 1;
                }
                if enclosed && 2 * solid < edge.len() {
                    // A broad centered portal can take up half the short end of
                    // a rectangular room. Its shoulders must still be walled on
                    // both sides, and the center must really be a doorway.
                    let tangent = |&(x, y): &(i32, i32)| if axis == 0 { y - cy } else { x - cx };
                    let open_center = edge.iter().filter(|p| tangent(p).abs() <= 2).all(|p| !wall(p));
                    let framed = [-1, 1].into_iter().all(|sign| {
                        let wing: Vec<_> = edge.iter().filter(|p| sign * tangent(p) > 8).collect();
                        let masonry = wing.iter().filter(|p| wall(p)).count();
                        wing.len() >= 4 && 4 * masonry >= 3 * wing.len()
                    });
                    if !open_center || !framed {
                        faults.push(format!("room {room} lacks a framed exit or closed wall on axis {axis} towards {side} ({solid} wall blocks)"));
                    }
                }
            }
        }
        if !enclosed && open_sides == 0 {
            faults.push(format!("outdoor encounter {room} has no open edge"));
        }
        let street = campaign_dungeon::village(dungeon.chapter, dungeon.slot, dungeon.variant);
        let inside = (cx - rx + 1..cx + rx)
            .map(|x| {
                (cy - ry + 1..cy + ry)
                    .filter(|&y| {
                        if !geom.room_interior_xy(room, x, y) {
                            return false;
                        }
                        if street {
                            (-8..=8).any(|dz| reached.contains(&[x, y, z + 1 + dz]))
                        } else {
                            reached.contains(&[x, y, z + 1])
                        }
                    })
                    .count()
            })
            .sum::<usize>();
        let area = (cx - rx..=cx + rx).map(|x| {
            (cy - ry..=cy + ry).filter(|&y| geom.room_interior_xy(room, x, y)).count()
        }).sum::<usize>();
        if inside * 2 < area || inside < 400 {
            faults.push(format!(
                "room {room} only has {inside} reachable floor blocks"
            ));
        }
        let room_groups: Vec<_> = groups.iter().filter(|(id, _)| id.1 == room).collect();
        let inhabitants: usize = room_groups
            .iter()
            .map(|(_, group)| group.members.len())
            .sum();
        let circuits = room_groups.iter().filter(|(_, group)| group.moving).count();
        if inhabitants >= 8 && (!(1..=2).contains(&circuits) || room_groups.len() != 3) {
            faults.push(format!(
                "large room {room} has {} packs and {circuits} circuits",
                room_groups.len()
            ));
        }
        for (key, group) in room_groups {
            if group.members.len() > 4 || !can_pull(zone, reached, key, &groups) {
                faults.push(format!(
                    "room {room} pack {} (size {}) cannot be engaged separately",
                    key.2,
                    group.members.len()
                ));
            }
        }
    }
    // Main entrances on land should be approachable on foot from the surrounding terrain,
    // including towers on hills. Ocean landmarks can instead be approached by water.
    if dungeon.chapter != 4 {
        let south = zone.y * 256;
        if !reached.iter().any(|p| p[1] == south) {
            faults.push("entrance is cut off from the surrounding southern terrain".to_string());
        }
    }
}

/// An outer route may cross a native zone seam. Check the full creature hull on both sides.
fn check_district_circuit(
    world: &World,
    dungeon: &cw_world::campaign::Dungeon,
    guard: &cw_world::zone::Spawn,
    ward: usize,
    furniture: &HashSet<[i32; 3]>,
) {
    let [width, depth, height] = guard.appearance.scale;
    let rx = ((width + 0.998) * 0.5).floor() as i32;
    let ry = ((depth + 0.998) * 0.5).floor() as i32;
    let path = guard.ai.as_ref().unwrap().walk_path().unwrap();
    assert!(path.len() >= 4);
    for (a, b) in path.iter().zip(path.iter().cycle().skip(1)) {
        let a = a.map(|p| (p >> 16) as i32);
        let b = b.map(|p| (p >> 16) as i32);
        for [x, y, z] in leg(a, b) {
            for xx in x - rx..=x + rx {
                for yy in y - ry..=y + ry {
                    let tile = world.zone(xx.div_euclid(256), yy.div_euclid(256)).unwrap();
                    assert!(!matches!(tile.block(xx, yy, z - 1)[3] & 31, 0 | 2),
                        "{} ward {ward} missing road surface {xx},{yy},{}", dungeon.name, z - 1);
                    assert!((z..z + height.ceil() as i32).all(|zz|
                        matches!(tile.block(xx, yy, zz)[3] & 31, 0 | 2)
                        && !furniture.contains(&[xx, yy, zz])),
                        "{} ward {ward} obstructed patrol at {xx},{yy},{z}", dungeon.name);
                }
            }
        }
    }
}

/// Walk through native zone boundaries and check the farthest streets and loot from the
/// actual teleport arrival, including collisions with native furniture and ceiling height.
#[test]
#[ignore = "generates every settlement district in nine native zones"]
fn enlarged_settlements_connect_all_four_wards_to_the_gate() {
    let seeds = layout_seeds();
    for (site, variants) in seeds.iter().enumerate() {
        let (chapter, slot) = (site / 3, site % 3);
        for (variant, &seed) in variants.iter().enumerate() {
            if !campaign_dungeon::village(chapter, slot, variant) {
                continue;
            }
            let mut world = World::new(seed);
            let d = chapters(seed)[chapter].dungeons[slot];
            let [cx, cy] = d.center();
            let [w, h] = campaign_dungeon::footprint(chapter, slot, variant);
            assert_eq!(
                [w, h],
                campaign_dungeon::core_footprint(chapter, slot, variant).map(|r| r * 2)
            );
            let mut furniture = HashSet::new();
            let mut goals = Vec::new();
            let mut city_zones = 0;
            for zx in (cx - w) >> 8..=(cx + w) >> 8 {
                for zy in (cy - h) >> 8..=(cy + h) >> 8 {
                    world.generate_zone(zx, zy);
                    let z = world.zone(zx, zy).unwrap();
                    city_zones += 1;
                    assert_eq!(
                        cw_world::campaign::village_shard_at(seed, zx, zy),
                        Some((chapter, slot))
                    );
                    assert_eq!(
                        z.campaign_site.as_ref().map(|g| g.site),
                        Some((chapter, slot))
                    );
                    furniture.extend(blocking_statics(z));
                    for chest in z
                        .statics
                        .iter()
                        .filter(|s| campaign_dungeon::treasure::ordinal(s).is_some())
                    {
                        let [dx, dy] = [[0, -2], [-2, 0], [0, 2], [2, 0]][chest.rotation as usize];
                        goals.push([
                            ((chest.x >> 16) as i32) + dx,
                            ((chest.y >> 16) as i32) + dy,
                            (chest.z >> 16) as i32,
                        ]);
                    }
                }
            }
            assert!(city_zones > 1);
            assert_eq!(
                goals.len(),
                campaign_dungeon::treasure::count(seed, chapter, slot)
            );
            for ward in 0..4 {
                let [x, y] = campaign_dungeon::district_center(chapter, slot, variant, ward);
                let edge = [[0, -h + 3], [w - 3, 0], [0, h - 3], [-w + 3, 0]][ward];
                for [x, y] in [[x, y], edge] {
                    let (x, y) = (cx + x, cy + y);
                    let z = world.zone(x >> 8, y >> 8).unwrap();
                    assert!(campaign_dungeon::discovered_at(Some(z), &d, x, y));
                    goals.push([x, y, z.top(x, y)]);
                }
            }
            let start = campaign_dungeon::arrival(world.zone(d.zone[0], d.zone[1]).unwrap(), &d)
                .map(|p| (p >> 16) as i32);
            let mut unseen: HashSet<_> = goals.into_iter().collect();
            let mut seen = HashSet::from([start]);
            let mut queue = VecDeque::from([start]);
            while let Some(p @ [x, y, z]) = queue.pop_front() {
                unseen.remove(&p);
                if unseen.is_empty() {
                    break;
                }
                for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                    let (xx, yy) = (x + dx, y + dy);
                    if (xx - cx).abs() > w || (yy - cy).abs() > h {
                        continue;
                    }
                    let zone = world.zone(xx >> 8, yy >> 8).unwrap();
                    let col = zone.column(xx, yy);
                    let kind = |h| col.block_at(h - col.height)[3] & 31;
                    for zz in [z, z + 1, z - 1] {
                        let at = [xx, yy, zz];
                        if seen.contains(&at)
                            || matches!(kind(zz - 1), 0 | 2)
                            || !(zz..zz + 3)
                                .all(|k| kind(k) == 0 && !furniture.contains(&[xx, yy, k]))
                            || zz < z && kind(z + 2) != 0
                            || zz > z && world.block(x, y, zz + 2)[3] & 31 != 0
                        {
                            continue;
                        }
                        seen.insert(at);
                        queue.push_back(at);
                    }
                }
            }
            assert!(
                unseen.is_empty(),
                "{} seed {seed}, {} inaccessible destinations: {:?}",
                d.name,
                unseen.len(),
                unseen
                    .iter()
                    .map(|p| [p[0] - cx, p[1] - cy, p[2]])
                    .collect::<Vec<_>>()
            );
        }
    }
}

/// Exercise the same AI, path search and physics as an unattended live settlement.
#[test]
#[ignore = "simulates patrols at all eight settlement layouts"]
fn village_residents_actually_walk_their_rounds() {
    let seeds = layout_seeds();
    for (site, variants) in seeds.iter().enumerate() {
        let (chapter, slot) = (site / 3, site % 3);
        for (variant, &seed) in variants.iter().enumerate() {
            if !campaign_dungeon::village(chapter, slot, variant) {
                continue;
            }
            let mut world = World::new(seed);
            let dest = chapters(seed)[chapter].dungeons[slot];
            let [cx, cy] = dest.center();
            let [w, h] = campaign_dungeon::footprint(chapter, slot, variant);
            let mut shards = Vec::new();
            let mut furniture = HashSet::new();
            for zx in (cx - w).div_euclid(256)..=(cx + w).div_euclid(256) {
                for zy in (cy - h).div_euclid(256)..=(cy + h).div_euclid(256) {
                    world.generate_zone(zx, zy);
                    furniture.extend(blocking_statics(world.zone(zx, zy).unwrap()));
                    shards.push((zx, zy));
                }
            }
            world.progress.chapter = chapter;
            let mut party = Party::default();
            let mut homes = BTreeMap::new();
            let mut district_members = HashSet::new();
            let mut watches = [0usize; 4];
            for (zx, zy) in shards {
                let zone = world.zone(zx, zy).unwrap();
                let mut visitor = None;
                for s in &zone.spawns {
                    if campaign_dungeon::guard_pack(s.id()).is_none() {
                        continue;
                    }
                    let path = s.ai.as_ref().unwrap().walk_path().unwrap();
                    visitor = Some([s.x, s.y, s.z]);
                    assert!(homes.insert(s.id(), ([s.x, s.y], path.len() > 1)).is_none(),
                        "guard {} appears in two shards of {}", s.id(), dest.name);
                    let Some(ward) = campaign_dungeon::village_district(s.id()) else { continue };
                    assert_eq!(s.level, dest.level);
                    assert_eq!(s.b10e8, 0);
                    watches[ward] += 1;
                    district_members.insert(s.id());
                    check_district_circuit(&world, &dest, s, ward, &furniture);
                }
                if let Some(pos) = visitor {
                    party.approach(&mut world, pos);
                }
            }
            assert!(watches.iter().all(|n| (2..=3).contains(n)), "{} {watches:?}", dest.name);
            assert_eq!(homes.len(), campaign_dungeon::sentry_count(chapter, slot) + 10);
            // Only the authored residents stay in the simulation during a quiet round.
            party.entities.retain(|id, _| homes.contains_key(id));
            party.states.retain(|id, _| homes.contains_key(id));
            world.players.clear();
            let mut moved = HashSet::new();
            let mut projectiles = Vec::new();
            let mut dirty = Default::default();
            for _ in 0..400 {
                let mut out = ServerUpdate::default();
                for (&id, &(home, mobile)) in &homes {
                    if cw_sim::update::update_creature(
                        &mut world,
                        &mut party.entities,
                        &mut party.states,
                        &mut projectiles,
                        &mut dirty,
                        id,
                        50,
                        &mut out,
                    ) {
                        cw_sim::physics::move_creature(
                            &mut world,
                            &mut party.entities,
                            &mut party.states,
                            id,
                            50,
                            &mut out,
                        );
                    }
                    let e = &party.entities[&id].0;
                    let pos: [i64; 2] = std::array::from_fn(|axis| {
                        i64::from_le_bytes(e[axis * 8..axis * 8 + 8].try_into().unwrap())
                    });
                    if mobile && (pos[0] - home[0]).abs().max((pos[1] - home[1]).abs()) >= 3 << 16 {
                        moved.insert(id);
                    }
                }
            }
            assert!(district_members.is_subset(&moved), "{} outer guards stayed at their posts: {:?}",
                dest.name, district_members.difference(&moved).collect::<Vec<_>>());
            assert!(
                2 * moved.len() >= homes.len() + 1,
                "{}: {} of {} residents travelled at least three blocks",
                dest.name,
                moved.len(),
                homes.len() + 1
            );
        }
    }
}

/// Seed selection exercises each of the four authored choices at every slot.
fn layout_seeds() -> [[i32; cw_world::campaign::DESIGNS_PER_SLOT]; 18] {
    let mut selected = [[None; cw_world::campaign::DESIGNS_PER_SLOT]; 18];
    for seed in [SEED, -9173].into_iter().chain(0..256) {
        for (site, variants) in selected.iter_mut().enumerate() {
            let variant = cw_world::campaign::layout_variant(seed, site / 3, site % 3);
            variants[variant].get_or_insert(seed);
        }
        if selected.iter().flatten().all(Option::is_some) {
            break;
        }
    }
    selected.map(|variants| variants.map(|seed| seed.expect("four reachable layouts per slot")))
}

fn check_seeded_chests(world: &mut World, seed: i32, dungeon: &cw_world::campaign::Dungeon) {
    let [x, y] = dungeon.zone;
    let mut treasure_ids = Vec::new();
    let radius = i32::from(campaign_dungeon::village(
        dungeon.chapter,
        dungeon.slot,
        dungeon.variant,
    ));
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let (zx, zy) = (x + dx, y + dy);
            world.generate_zone(zx, zy);
            let zone = world.zone(zx, zy).unwrap();
            for (index, chest) in zone.statics.iter().enumerate().filter(|(_, s)| {
                campaign_dungeon::treasure::owner(s) == Some((dungeon.chapter, dungeon.slot))
            }) {
                treasure_ids.push(campaign_dungeon::treasure::ordinal(chest).unwrap());
                let [px, py, pz] = [chest.x, chest.y, chest.z].map(|v| (v >> 16) as i32);
                assert!(zone.contains(px, py));
                let [nx, ny] = [[0, -2], [-2, 0], [0, 2], [2, 0]][chest.rotation as usize];
                assert!(zone.contains(px + nx, py + ny));
                let aim = [
                    chest.x + (i64::from(nx) << 16),
                    chest.y + (i64::from(ny) << 16),
                    chest.z,
                ];
                assert_eq!(
                    cw_sim::client::nearest_static(world, aim),
                    (zx, zy, index as i32),
                    "treasure interaction prompt in {}",
                    dungeon.name
                );
                assert!(!matches!(
                    zone.block(px + nx, py + ny, pz - 1)[3] & 31,
                    0 | 2
                ));
                assert!((pz..pz + 3).all(|h| zone.block(px + nx, py + ny, h)[3] & 31 == 0));
            }
        }
    }
    treasure_ids.sort_unstable();
    let count = campaign_dungeon::treasure::count(seed, dungeon.chapter, dungeon.slot);
    assert_eq!(
        treasure_ids,
        (0..count).collect::<Vec<_>>(),
        "{}",
        dungeon.name
    );
}

#[test]
#[ignore = "generates and traverses all 72 seeded dungeon layouts"]
fn all_authored_layouts_have_walkable_encounters_and_their_intended_guardian_access() {
    let mut failures = Vec::new();
    for (site, variants) in layout_seeds().into_iter().enumerate() {
        for (variant, seed) in variants.into_iter().enumerate() {
            let mut world = World::new(seed);
            let dungeon = chapters(seed)[site / 3].dungeons[site % 3];
            assert_eq!(dungeon.variant, variant);
            let [x, y] = dungeon.zone;
            world.generate_zone(x, y);
            check_seeded_chests(&mut world, seed, &dungeon);
            if let Err(errors) = check_layout(world.zone_mut(x, y).unwrap(), &dungeon) {
                failures.push(format!(
                    "{} variant {variant} seed {seed}: {}",
                    dungeon.name,
                    errors.join("\n")
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "generates and traverses all 24 campaign encounters"]
fn six_biomes_from_the_first_briefing_to_the_last_boss() {
    run_campaign(SEED);
}

#[test]
#[ignore = "generates all 24 encounters on a second atlas"]
fn six_biomes_in_a_different_seed() {
    run_campaign(-9173);
}

fn run_campaign(seed: i32) {
    let mut world = World::new(seed);
    world.local_player = Some(1);
    for (chapter, region) in chapters(seed).iter().enumerate() {
        assert!(world.visit_campaign_inn(chapter));
        for (slot, dungeon) in region.dungeons.iter().enumerate() {
            let [x, y] = dungeon.zone;
            world.generate_zone(x, y);
            let z = world.zone_mut(x, y).unwrap();
            let arrival = campaign_dungeon::arrival(z, dungeon);
            let visits = check_layout(z, dungeon)
                .unwrap_or_else(|e| panic!("{} on seed {seed}: {}", dungeon.name, e.join("\n")));
            let mut party = Party::default();
            party.approach(&mut world, arrival);
            let boss = campaign_dungeon::boss_id(chapter, slot);
            let threshold = campaign_dungeon::sentry_count(chapter, slot).div_ceil(2);
            let ids = |room| {
                (0..campaign_dungeon::guard_count(chapter, slot, room))
                    .map(move |member| campaign_dungeon::guard_id(chapter, slot, room, member))
            };
            let immediate = campaign_dungeon::guardian_open_on_arrival(chapter, slot, dungeon.variant);
            assert_eq!(party.entities.contains_key(&boss), immediate);
            assert_eq!(world.guardian_is_sealed(boss), !immediate);
            for room in 0..visits.len() {
                assert!(
                    ids(room).all(|id| party.entities.contains_key(&id)),
                    "absent guards in {} room {room}",
                    dungeon.name
                );
            }
            if immediate {
                assert_eq!(
                    campaign_dungeon::defeated_sentries(world.zone(x, y).unwrap(), chapter, slot),
                    0
                );
            } else {
                let mut killed = 0;
                // Leave a wing unexplored. Visit the most heavily defended rooms first
                // so the party can reach the guard requirement without that detour.
                let required = cw_world::dungeon_access::required_room_visits(visits.len());
                let mut order: Vec<_> = (0..visits.len()).rev().collect();
                order.sort_by_key(|&r| std::cmp::Reverse(campaign_dungeon::guard_count(chapter, slot, r)));
                for &room in order.iter().take(required) {
                    let pos = visits[room];
                    party.approach(&mut world, pos);
                    assert_ne!(
                        world.dungeon_access.visit_mask(chapter, slot) & (1 << room),
                        0
                    );
                    for id in ids(room) {
                        if killed == threshold {
                            break;
                        }
                        party.defeat(&mut world, id, dungeon.level);
                        killed += 1;
                        world.day += 1;
                        party.entities.remove(&id);
                        party.states.remove(&id);
                        party.approach(&mut world, pos);
                        assert!(
                            !party.entities.contains_key(&id),
                            "defeated guard came back in {}",
                            dungeon.name
                        );
                        assert_eq!(
                            campaign_dungeon::defeated_sentries(
                                world.zone(x, y).unwrap(),
                                chapter,
                                slot
                            ),
                            killed
                        );
                        assert_eq!(party.entities.contains_key(&boss), world.dungeon_access.is_open(chapter, slot));
                        if killed == threshold {
                            let visited = world.dungeon_access.visit_mask(chapter, slot).count_ones() as usize;
                            assert_eq!(world.guardian_is_sealed(boss), visited < required);
                        }
                    }
                    assert_eq!(
                        world.dungeon_access.is_open(chapter, slot),
                        world.dungeon_access.visit_mask(chapter, slot).count_ones() as usize >= required
                            && killed == threshold
                    );
                }
                assert_eq!(killed, threshold);
                assert!((world.dungeon_access.visit_mask(chapter, slot).count_ones() as usize) < visits.len());
            }
            assert!(!world.guardian_is_sealed(boss));
            let z = world.zone(x, y).unwrap();
            let guardian = z.spawns.iter().find(|s| s.id() == boss).unwrap();
            let boss_pos = [guardian.x, guardian.y, guardian.z];
            assert!(
                reachable_floor(z, arrival.map(|p| (p >> 16) as i32))
                    .contains(&boss_pos.map(|p| (p >> 16) as i32))
            );
            party.approach(&mut world, boss_pos);
            party.defeat(&mut world, boss, dungeon.level);
            assert_eq!(world.progress.cleared, (1 << (slot + 1)) - 1);
            world.remove_zone(x, y);
        }
        let [ax, ay] = region.arena;
        world.generate_zone(ax >> 8, ay >> 8);
        let floor = world.zone(ax >> 8, ay >> 8).unwrap().top(ax, ay);
        let arena_pos = [ax, ay, floor + 2].map(|v| i64::from(v) << 16);
        let mut party = Party::default();
        party.approach(&mut world, arena_pos);
        let boss = campaign_encounter::boss_id(chapter);
        assert!(!party.entities.contains_key(&boss));
        assert!(world.visit_campaign_inn(chapter));
        party.approach(&mut world, arena_pos);
        party.defeat(&mut world, boss, region.boss_level);
        assert_eq!(world.progress.chapter, chapter + 1);
        world.remove_zone(ax >> 8, ay >> 8);
    }
    assert_eq!(world.progress.chapter, chapters(seed).len());
}

#[test]
#[ignore = "generates the same saved expedition before and after restarting the server"]
fn restart_with_every_room_visited_still_requires_half_the_guards() {
    let db = cw_formats::SaveDb::in_memory().unwrap();
    let make_world = |db| {
        let mut world = World::new(SEED);
        world.local_player = Some(1);
        world.has_name = true;
        world.attach_save(db);
        world
    };
    let mut world = make_world(db);
    let dungeon = chapters(SEED)[0].dungeons[0];
    let [x, y] = dungeon.zone;
    let boss = campaign_dungeon::boss_id(0, 0);
    let threshold = campaign_dungeon::sentry_count(0, 0).div_ceil(2);
    world.generate_zone(x, y);
    let visits = check_layout(world.zone_mut(x, y).unwrap(), &dungeon).unwrap();
    let full_mask = (1 << visits.len()) - 1;
    let mut party = Party::default();
    for &pos in &visits {
        party.approach(&mut world, pos);
    }
    assert_eq!(world.dungeon_access.visit_mask(0, 0), full_mask);
    assert!(!world.dungeon_access.is_open(0, 0));
    assert!(!party.entities.contains_key(&boss));

    let mut ids = (0..visits.len()).flat_map(|room| {
        (0..campaign_dungeon::guard_count(0, 0, room))
            .map(move |member| campaign_dungeon::guard_id(0, 0, room, member))
    });
    let killed = ids.next().unwrap();
    party.defeat(&mut world, killed, dungeon.level);
    assert!(world.save_zone(world.zone(x, y).unwrap()).unwrap());
    let db = std::sync::Arc::try_unwrap(world.save.take().unwrap())
        .unwrap()
        .into_inner()
        .unwrap();
    drop(world);
    let mut world = make_world(db);
    world.generate_zone(x, y);
    let mut party = Party::default();
    party.approach(&mut world, visits[0]);
    assert_eq!(world.dungeon_access.visit_mask(0, 0), full_mask);
    assert_eq!(
        campaign_dungeon::defeated_sentries(world.zone(x, y).unwrap(), 0, 0),
        1
    );
    assert!(!party.entities.contains_key(&killed));
    for count in 2..=threshold {
        let target = ids.next().unwrap();
        let room = campaign_dungeon::room_of(target).unwrap();
        party.approach(&mut world, visits[room]);
        party.defeat(&mut world, target, dungeon.level);
        party.approach(&mut world, visits[room]);
        assert_eq!(party.entities.contains_key(&boss), count == threshold);
        assert_eq!(world.dungeon_access.is_open(0, 0), count == threshold);
    }
}

#[test]
fn the_oasis_bridge_guardian_is_a_checkpoint_from_the_first_visit() {
    let mut world = World::new(SEED);
    world.local_player = Some(1);
    world.progress.chapter = 1;
    world.progress.revealed = true;
    let oasis = chapters(SEED)[1].dungeons[0];
    assert!(campaign_dungeon::village(1, 0, oasis.variant));
    let [zx, zy] = oasis.zone;
    world.generate_zone(zx, zy);
    let zone = world.zone(zx, zy).unwrap();
    let guardian = campaign_dungeon::boss_id(1, 0);
    let spawn = zone.spawns.iter().find(|s| s.id() == guardian).unwrap();
    let centre = [spawn.x, spawn.y, spawn.z];
    let entrance = campaign_dungeon::arrival(zone, &oasis);
    let mut party = Party::default();
    party.approach(&mut world, entrance);
    assert!(party.entities.contains_key(&guardian));
    assert!(!world.guardian_is_sealed(guardian));
    assert_eq!(
        campaign_dungeon::defeated_sentries(world.zone(zx, zy).unwrap(), 1, 0),
        0
    );
    assert_eq!(world.progress.cleared, 0);
    party.approach(&mut world, centre);
    party.defeat(&mut world, guardian, oasis.level);
    assert_eq!(world.progress.cleared, 1);
    assert_eq!(
        campaign_dungeon::defeated_sentries(world.zone(zx, zy).unwrap(), 1, 0),
        0
    );
    // The adjacent guided pyramid requires its own encounters.
    let pyramid = campaign_dungeon::boss_id(1, 2);
    assert!(world.guardian_is_sealed(pyramid));
}
