//! A complete solo expedition through generated terrain, using the same spawn and
//! hit handlers as the live game. Run explicitly because it generates 24 whole zones.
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

/// Check walkable headroom through the interior, starting at the signed entrance.
fn reachable_floor(zone: &cw_world::zone::Zone, start: [i32; 3]) -> HashSet<[i32; 3]> {
    let walkable = |[x, y, z]: [i32; 3]| {
        let kind = |h| zone.block(x, y, h)[3] & 31;
        !matches!(kind(z - 1), 0 | 2) && (z..z + 3).all(|h| kind(h) == 0)
    };
    assert!(
        walkable(start),
        "dungeon pin must be on a standable entrance: {start:?}"
    );
    let mut reached = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some([x, y, z]) = queue.pop_front() {
        for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let (xx, yy) = (x + dx, y + dy);
            if !zone.contains(xx, yy) {
                continue;
            }
            for h in [z, z + 1, z - 1] {
                let p = [xx, yy, h];
                if !reached.contains(&p)
                    && walkable(p)
                    && (h <= z || zone.block(x, y, h + 2)[3] & 31 == 0)
                    && (h >= z || zone.block(xx, yy, z + 2)[3] & 31 == 0)
                {
                    reached.insert(p);
                    queue.push_back(p);
                }
            }
        }
    }
    reached
}

/// Inspect actual generated voxels with the doors closed and open. Returns one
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
    let closed = reachable_floor(zone, arrival);
    assert!(campaign_dungeon::set_boss_gate(zone, true));
    let open = reachable_floor(zone, arrival);
    assert!(campaign_dungeon::set_boss_gate(zone, false));
    let [cx, cy] = dungeon.center();
    let mut faults = Vec::new();
    let mut ordinary = 0;
    let mut guardians = 0;
    for s in &zone.spawns {
        let Some(room) = campaign_dungeon::room_of(s.id()) else {
            continue;
        };
        let boss = campaign_dungeon::boss_site(s.id()).is_some();
        if boss {
            guardians += 1
        } else {
            ordinary += 1
        }
        let pos = [s.x, s.y, s.z];
        let feet = pos.map(|v| (v >> 16) as i32);
        let [x, y, z] = feet;
        let label = format!("room {room}, spawn ({}, {}, {z})", x - cx, y - cy);
        if boss {
            if closed.contains(&feet) || !open.contains(&feet) {
                faults.push(format!(
                    "{label} guardian reachable closed={} opened={}",
                    closed.contains(&feet),
                    open.contains(&feet)
                ));
            }
        } else if !closed.contains(&feet) {
            faults.push(format!("{label} unreachable with doors closed"));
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
    assert_eq!(ordinary, campaign_dungeon::sentry_count(chapter, slot));
    assert_eq!(guardians, 1);
    if faults.is_empty() {
        Ok(visits.into_iter().map(Option::unwrap).collect())
    } else {
        Err(faults)
    }
}

/// Seed selection exercises each of the three authored choices at every slot.
fn layout_seeds() -> [[i32; 3]; 18] {
    let mut selected = [[None; 3]; 18];
    for seed in [SEED, -9173].into_iter().chain(0..256) {
        for chapter in chapters(seed) {
            for dungeon in chapter.dungeons {
                selected[dungeon.chapter * 3 + dungeon.slot][dungeon.variant].get_or_insert(seed);
            }
        }
        if selected.iter().flatten().all(Option::is_some) {
            break;
        }
    }
    selected.map(|variants| variants.map(|seed| seed.expect("three reachable layouts per slot")))
}

#[test]
#[ignore = "generates and traverses all 54 seeded dungeon layouts"]
fn all_authored_layouts_have_a_walkable_route_and_a_sealed_guardian() {
    let mut failures = Vec::new();
    for (site, variants) in layout_seeds().into_iter().enumerate() {
        for (variant, seed) in variants.into_iter().enumerate() {
            let mut world = World::new(seed);
            let dungeon = chapters(seed)[site / 3].dungeons[site % 3];
            assert_eq!(dungeon.variant, variant);
            let [x, y] = dungeon.zone;
            world.generate_zone(x, y);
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
            assert!(!party.entities.contains_key(&boss));
            for room in 0..visits.len() {
                assert!(
                    ids(room).all(|id| party.entities.contains_key(&id)),
                    "absent guards in {} room {room}",
                    dungeon.name
                );
            }
            let mut killed = 0;
            // Explore from the far end to exercise the freedom to choose a route.
            // Leave the first room until last and stop fighting at the threshold.
            // Even a three-room site then has a sealed, populated boss chamber.
            let mut order: Vec<_> = (0..visits.len()).rev().collect();
            let unvisited = order
                .iter()
                .rposition(|&r| world.dungeon_access.visit_mask(chapter, slot) & (1 << r) == 0)
                .unwrap();
            let last = order.len() - 1;
            order.swap(last, unvisited);
            for (n, &room) in order.iter().enumerate() {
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
                    assert_eq!(party.entities.contains_key(&boss), killed == threshold);
                    if killed == threshold {
                        assert!(n < last);
                        assert!(world.guardian_is_sealed(boss));
                        assert!(!party.strike(&mut world, boss));
                    }
                }
                assert_eq!(
                    world.dungeon_access.is_open(chapter, slot),
                    n == last && killed == threshold
                );
            }
            assert_eq!(killed, threshold);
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
