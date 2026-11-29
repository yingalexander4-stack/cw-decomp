//! A complete solo expedition through generated terrain, using the same spawn and
//! hit handlers as the live game. Run explicitly because it generates 24 whole zones.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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
        let player = self.entities.entry(1).or_insert_with(EntityData::constructed);
        player.0[0x50] = 0;
        for (i, v) in pos.iter().enumerate() {
            player.0[8 * i..8 * i + 8].copy_from_slice(&v.to_le_bytes());
        }
        world.players = vec![PlayerInfo { id: 1, level: 1, pos }];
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
        assert_eq!(i32::from_le_bytes(entity.0[0x180..0x184].try_into().unwrap()), level);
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
        let hp = f32::from_le_bytes(entity.0[0x15c..0x160].try_into().unwrap());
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
        assert!(f32::from_le_bytes(self.entities[&target].0[0x15c..0x160].try_into().unwrap()) <= 0.0);
        assert!(!out.kills.is_empty());
    }
}

/// Check walkable headroom through the interior, starting at the signed entrance.
fn reachable_floor(zone: &cw_world::zone::Zone, entrance: [i32; 2], feet: i32) -> BTreeSet<[i32; 2]> {
    let walkable = |[x, y, z]: [i32; 3]| {
        let kind = |h| zone.block(x, y, h)[3] & 31;
        !matches!(kind(z - 1), 0 | 2) && (z..z + 3).all(|h| kind(h) == 0)
    };
    // A boarding plank can begin below its ship's deck. Allow one-voxel steps
    // and require three blocks of clearance throughout the approach.
    let start = (0..=8)
        .map(|d| [entrance[0], entrance[1], feet - d])
        .find(|&p| walkable(p))
        .expect("dungeon pin must be on a standable entrance");
    let mut reached = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some([x, y, z]) = queue.pop_front() {
        for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let (xx, yy) = (x + dx, y + dy);
            if !zone.contains(xx, yy) {
                continue;
            }
            for h in [z, z + 1, z - 1] {
                let p = [xx, yy, h];
                if (h - feet).abs() <= 8
                    && !reached.contains(&p)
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
        .into_iter()
        .filter(|&[_, _, h]| h == feet)
        .map(|[x, y, _]| [x, y])
        .collect()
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
            let mut party = Party::default();
            let boss = campaign_dungeon::boss_id(chapter, slot);
            let z = world.zone(x, y).unwrap();
            let guardian = z.spawns.iter().find(|s| s.id() == boss).expect(dungeon.name);
            let reachable = reachable_floor(z, dungeon.entrance(), (guardian.z >> 16) as i32);
            let rooms = campaign_dungeon::room_count(slot);
            for room in 0..rooms {
                let ids = if room + 1 == rooms {
                    vec![boss]
                } else {
                    (0..2)
                        .map(|side| campaign_dungeon::guard_id(chapter, slot, room, side))
                        .collect()
                };
                for id in ids {
                    let z = world.zone(x, y).unwrap();
                    let s = z.spawns.iter().find(|s| s.id() == id).expect(dungeon.name);
                    let pos = [s.x, s.y, s.z];
                    let xy = [(s.x >> 16) as i32, (s.y >> 16) as i32];
                    let scale = if id == boss { 2.0 } else { 1.0 };
                    let [width, depth, height] = s.appearance.scale.map(|value| f64::from(value) * scale);
                    let [sx, sy, feet] = pos.map(|v| v as f64 / 65536.0);
                    for xx in (sx - 0.499 * width).floor() as i32..=(sx + 0.499 * width).floor() as i32 {
                        for yy in (sy - 0.499 * depth).floor() as i32..=(sy + 0.499 * depth).floor() as i32 {
                            for zz in feet.floor() as i32..=(feet + height - 0.001).floor() as i32 {
                                assert!(
                                    matches!(z.block(xx, yy, zz)[3] & 31, 0 | 2),
                                    "spawn intersects masonry at {xx}, {yy}, {zz} in {} room {room}",
                                    dungeon.name
                                );
                            }
                        }
                    }
                    assert!(
                        reachable.contains(&xy),
                        "blocked footpath in {} room {room}, at {xy:?}",
                        dungeon.name
                    );
                    party.approach(&mut world, pos);
                    if room + 1 < rooms {
                        assert!(!party.entities.contains_key(&boss), "early boss in {}", dungeon.name);
                    }
                    party.defeat(&mut world, id, dungeon.level);
                    if room + 1 < rooms {
                        // A later day and an unloaded creature must not resurrect a
                        // sentry between visits, even midway through the same room.
                        world.day += 1;
                        party.entities.remove(&id);
                        party.states.remove(&id);
                        party.approach(&mut world, pos);
                        assert!(
                            !party.entities.contains_key(&id),
                            "cleared sentry respawned in {}",
                            dungeon.name
                        );
                    }
                }
            }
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
