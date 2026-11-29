//! A complete solo expedition through generated terrain, using the same spawn and
//! hit handlers as the live game. Run explicitly because it generates 24 whole zones.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use cw_net::{EntityData, ServerUpdate, packet::Hit};
use cw_server::server::spawn_creatures_with;
use cw_sim::combat::{CreatureState, apply_hit};
use cw_world::{
    World,
    campaign::{CHAPTERS, SEED},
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
                assert!(size > 0.0 && size <= limit, "actor {target} too large for passage: {size}");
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
    let mut reached = BTreeSet::from([entrance]);
    let mut queue = VecDeque::from([entrance]);
    while let Some([x, y]) = queue.pop_front() {
        for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let p = [x + dx, y + dy];
            if (p[0] - entrance[0]).abs() > 14 || !(0..85).contains(&(p[1] - entrance[1])) || reached.contains(&p) {
                continue;
            }
            let kind = |z| zone.block(p[0], p[1], z)[3] & 31;
            if !matches!(kind(feet - 1), 0 | 2) && kind(feet) == 0 && kind(feet + 1) == 0 && kind(feet + 2) == 0 {
                reached.insert(p);
                queue.push_back(p);
            }
        }
    }
    reached
}

#[test]
#[ignore = "generates and traverses all 24 campaign encounters"]
fn six_biomes_from_the_first_briefing_to_the_last_boss() {
    let mut world = World::new(SEED);
    world.local_player = Some(1);
    for (chapter, region) in CHAPTERS.iter().enumerate() {
        assert!(world.visit_campaign_inn(chapter));
        for (slot, dungeon) in region.dungeons.iter().enumerate() {
            let [x, y] = dungeon.zone;
            world.generate_zone(x, y);
            let mut party = Party::default();
            let boss = campaign_dungeon::boss_id(chapter, slot);
            let z = world.zone(x, y).unwrap();
            let guardian = z.spawns.iter().find(|s| s.id() == boss).expect(dungeon.name);
            let reachable = reachable_floor(z, dungeon.entrance(), (guardian.z >> 16) as i32);
            for room in 0..4 {
                let ids = if room == 3 {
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
                    assert!(
                        reachable.contains(&xy),
                        "blocked footpath in {} room {room}, at {xy:?}",
                        dungeon.name
                    );
                    party.approach(&mut world, pos);
                    if room < 3 {
                        assert!(!party.entities.contains_key(&boss), "early boss in {}", dungeon.name);
                    }
                    party.defeat(&mut world, id, dungeon.level);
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
    assert_eq!(world.progress.chapter, CHAPTERS.len());
}
