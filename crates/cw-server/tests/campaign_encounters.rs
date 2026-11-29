//! Exercise the actual NPC activation path for every campaign chapter.
use std::collections::BTreeMap;

use cw_server::server::spawn_creatures_with;
use cw_world::World;
use cw_world::campaign::{chapters, SEED};
use cw_world::campaign_encounter::{boss_id, hub_position, keeper_id};
use cw_world::campaign_progress::Objective;
use cw_world::world::PlayerInfo;
use cw_world::zone::{Spawn, Zone};

fn move_to(world: &mut World, [x, y]: [i32; 2]) -> (i32, i32) {
    let (zx, zy) = (x >> 8, y >> 8);
    if world.zone(zx, zy).is_none() {
        let mut zone = Zone::new(zx, zy);
        for col in &mut zone.columns {
            col.height = 10;
        }
        world.insert_zone(Box::new(zone));
    }
    world.players = vec![PlayerInfo {
        id: 1,
        level: 10,
        pos: [i64::from(x) << 16, i64::from(y) << 16, 11 << 16],
    }];
    (zx, zy)
}

#[test]
fn meetings_activate_one_boss_of_the_right_species_and_level() {
    let mut world = World::new(SEED);
    let mut entities = BTreeMap::new();
    let mut states = BTreeMap::new();
    let kinds = [0x6c, 0x6f, 0x72, 0x77, 0x56, 0x70];
    for (chapter, ch) in chapters(world.seeds.seed()).iter().enumerate() {
        let (hx, hy) = move_to(&mut world, ch.hub);
        spawn_creatures_with(&mut world, &mut entities, &mut states, hx, hy, false);
        let keeper = &entities[&keeper_id(chapter)];
        assert_eq!((keeper.0[0x50], keeper.0[0x130]), (3, 0x84));
        let (zx, zy) = move_to(&mut world, ch.arena);
        for site in 0..3 {
            assert!(world.credit_campaign_kill(Objective::Dungeon(chapter, site)));
        }
        let id = boss_id(chapter);
        spawn_creatures_with(&mut world, &mut entities, &mut states, zx, zy, false);
        assert!(!entities.contains_key(&id));
        assert!(world.visit_campaign_inn(chapter));
        spawn_creatures_with(&mut world, &mut entities, &mut states, zx, zy, false);
        let e = &entities[&id];
        assert_eq!(i32::from_le_bytes(e.0[0x54..0x58].try_into().unwrap()), kinds[chapter]);
        assert_eq!(i32::from_le_bytes(e.0[0x180..0x184].try_into().unwrap()), ch.boss_level);
        assert_eq!(u16::from_le_bytes(e.0[0x6e..0x70].try_into().unwrap()) & 0x3200, 0x200);
        assert_eq!(states[&id].boss, 0);
        assert_eq!(
            f32::from_le_bytes(e.0[0x15c..0x160].try_into().unwrap()),
            cw_sim::stats::max_hp(e)
        );
        // Repeated ticks neither duplicate the boss nor restore lost HP.
        entities.get_mut(&id).unwrap().0[0x15c..0x160].copy_from_slice(&12f32.to_le_bytes());
        spawn_creatures_with(&mut world, &mut entities, &mut states, zx, zy, false);
        assert_eq!(
            f32::from_le_bytes(entities[&id].0[0x15c..0x160].try_into().unwrap()),
            12.0
        );
        assert!(world.credit_campaign_kill(Objective::BiomeBoss(chapter)));
        entities.remove(&id);
        spawn_creatures_with(&mut world, &mut entities, &mut states, zx, zy, false);
        assert!(!entities.contains_key(&id));
    }
}

#[test]
fn prefer_the_town_innkeeper_and_leave_stock_worlds_alone() {
    let mut world = World::new(SEED);
    let ch = chapters(SEED)[0];
    let (zx, zy) = move_to(&mut world, ch.hub);
    let player_pos = world.players[0].pos;
    let keeper = Spawn {
        x: player_pos[0] + 65536,
        y: player_pos[1],
        z: player_pos[2],
        f28: 3,
        f30: 0x84,
        f38: [0, 0, 0, 0, 1434, 0],
        ..Spawn::NEW
    };
    world.zone_mut(zx, zy).unwrap().spawns.push(keeper);
    assert_eq!(hub_position(&world, 0), [ch.hub[0] + 1, ch.hub[1]]);
    let mut entities = BTreeMap::new();
    let mut states = BTreeMap::new();
    spawn_creatures_with(&mut world, &mut entities, &mut states, zx, zy, false);
    assert!(entities.contains_key(&1434));
    assert!(!entities.contains_key(&keeper_id(0)));
    let mut other = World::new(SEED);
    other.campaign_terrain = false;
    move_to(&mut other, ch.hub);
    spawn_creatures_with(&mut other, &mut entities, &mut states, zx, zy, false);
    assert!(!entities.contains_key(&keeper_id(0)));
}

#[test]
#[ignore = "generates all twelve inn and arena zones for each seed"]
fn seeded_hubs_have_a_working_keeper_and_the_boss_arenas_have_headroom() {
    use cw_world::campaign::{chapter_for_inn, inn_arrival};
    for seed in [26879, 42, -7071] {
        let mut world = World::new(seed);
        for (chapter, ch) in chapters(seed).into_iter().enumerate() {
            for (boss, pos) in [(false, ch.hub), (true, ch.arena)] {
                let [zx, zy] = pos.map(|i| i >> 8);
                world.generate_zone(zx, zy);
                let [x, y] = if boss { pos } else { hub_position(&world, chapter) };
                let zone = world.zone(zx, zy).unwrap();
                let native = zone.spawns.iter().find(|s| s.f28 == 3 && s.f30 as u8 == 0x84
                    && [s.x >> 16, s.y >> 16] == [i64::from(x), i64::from(y)]);
                let native_z = native.map(|s| s.z >> 16);
                let p = [i64::from(x) << 16, i64::from(y) << 16,
                    native_z.unwrap_or(i64::from(zone.top(x,y))) << 16];
                world.players = vec![PlayerInfo { id: 1, level: ch.boss_level, pos: p }];
                if !boss {
                    assert_eq!(chapter_for_inn(seed, p), Some(chapter));
                    assert!(inn_arrival(&world, chapter).is_some(), "{seed} {} inn arrival", ch.name);
                }
                let actor = cw_world::campaign_encounter::make_spawn(&mut world, chapter, boss);
                if native_z.is_some() && !boss {
                    assert!(actor.is_none());
                } else {
                    let actor = actor.unwrap_or_else(|| panic!("{seed} {} actor at {p:?}", ch.name));
                    let feet = (actor.z >> 16) as i32;
                    let z = world.zone(zx, zy).unwrap();
                    let clearance = if boss { 32 } else { 4 };
                    for dx in -1..=1 {
                        for dy in -1..=1 {
                            assert!(!matches!(z.block(x + dx, y + dy, feet - 1)[3] & 31, 0 | 2 | 12));
                            assert!((feet..feet + clearance).all(|h| z.block(x + dx, y + dy, h)[3] & 31 == 0),
                                    "{seed} {} at {feet}", ch.name);
                        }
                    }
                }
                world.remove_zone(zx, zy);
            }
        }
    }
}
