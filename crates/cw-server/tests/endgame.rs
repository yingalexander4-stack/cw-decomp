//! Endgame scaling through the shared solo and multiplayer activation path.
use std::collections::BTreeMap;

use cw_net::{EntityData, ServerUpdate, packet::Hit};
use cw_server::server::spawn_creatures_with;
use cw_sim::{creature::entity_from_spawn, modes::base_damage, stats::max_hp};
use cw_world::{
    World,
    appearance::Item,
    world::PlayerInfo,
    zone::{Spawn, Zone},
};

#[test]
fn outlying_residents_use_endgame_stats_gear_and_native_factions() {
    for (seed, campaign) in [(26879, true), (-7, true), (-7, false)] {
        let mut world = World::with_campaign(seed, campaign);
        // Well outside the six on every route. Use its actual climate seed point.
        let climate = world.get_or_create_climate_point(256, 256).unwrap();
        let (x, y) = (climate.x, climate.y);
        let (zx, zy) = (x >> 8, y >> 8);
        let pos = [i64::from(x) << 16, i64::from(y) << 16, 10 << 16];
        let mut zone = Zone::new(zx, zy);
        let mut raider = Spawn {
            x: pos[0],
            y: pos[1],
            z: pos[2],
            entity_type: 4,
            level: 2,
            ..Spawn::NEW
        };
        raider.equipment[7] = Item {
            item_type: 3,
            level: 2,
            ..Item::NEW
        };
        raider.inventory.add_item(
            Item {
                item_type: 4,
                level: 2,
                ..Item::NEW
            },
            -1,
        );
        let native = entity_from_spawn(&raider, (zx, zy), 0);
        for (i, (faction, species, level, flags)) in [
            (1, 4, 2, 0),
            (3, 4, 2, 0),
            (5, 4, 2, 0),
            (6, 4, 2, 0),
            (1, 0x19, 2, 0),
            (1, 4, 2, 0x200),
            (1, 4, 151, 0),
        ]
        .into_iter()
        .enumerate()
        {
            let mut s = raider.clone();
            s.f38[4] = 10 + i as u32;
            s.f28 = faction;
            s.entity_type = species;
            s.appearance.flags = flags;
            s.level = level;
            zone.spawns.push(s);
        }
        world.insert_zone(Box::new(zone));
        world.players = vec![PlayerInfo {
            id: 1,
            level: 1,
            pos,
        }];
        let mut entities = BTreeMap::new();
        let mut states = BTreeMap::new();
        spawn_creatures_with(&mut world, &mut entities, &mut states, zx, zy, false);
        let level = |id| i32::from_le_bytes(entities[&id].0[0x180..0x184].try_into().unwrap());
        for id in 11..=14 {
            assert_eq!(level(id), 2);
        }
        assert_eq!(level(16), 151);
        if campaign {
            assert!((72..=85).contains(&level(10)));
            assert!(level(15) > level(10));
            assert!(max_hp(&entities[&10]) > 3.0 * max_hp(&native));
            assert!(base_damage(&entities[&10]) > 3.0 * base_damage(&native));
            let loot = states[&10]
                .inventory
                .pages
                .iter()
                .flatten()
                .find(|s| s.count != 0)
                .unwrap();
            assert!(i32::from(loot.item.level) >= level(10) - 2);
        } else {
            assert_eq!(level(10), 2);
            assert_eq!(level(15), 2);
            assert_eq!(max_hp(&entities[&10]), max_hp(&native));
        }
        let expected_xp =
            (cw_world::generate::level_curve(level(10) as f32) * 20.0).max(1.0) as i32;
        let mut player = EntityData::constructed();
        player.0[0x50] = 0;
        entities.insert(1, player);
        let mut hit = Hit::default();
        hit.0[..8].copy_from_slice(&1i64.to_le_bytes());
        hit.0[8..16].copy_from_slice(&10i64.to_le_bytes());
        hit.0[16..20].copy_from_slice(&(max_hp(&entities[&10]) * 2.0).to_le_bytes());
        let mut out = ServerUpdate::default();
        cw_sim::combat::apply_hit(
            &mut world,
            &mut entities,
            &mut states,
            &hit,
            &mut out,
            &mut Default::default(),
            false,
        );
        assert_eq!(out.kills.len(), 1);
        assert_eq!(
            i32::from_le_bytes(out.kills[0].0[0x14..0x18].try_into().unwrap()),
            expected_xp
        );
    }
}

#[test]
fn residents_in_each_campaign_land_keep_their_native_levels() {
    let mut world = World::new(26879);
    let mut seen = [false; 6];
    for rx in 1358..1376 {
        for ry in 1358..1376 {
            let Some(chapter) = cw_world::campaign::chapter_for_region(26879, rx, ry) else {
                continue;
            };
            let p = world.get_or_create_climate_point(rx, ry).unwrap();
            assert_eq!(world.endgame_level_floor(p.x, p.y), None);
            seen[chapter] = true;
        }
    }
    assert_eq!(seen, [true; 6]);
}

#[test]
fn daily_missions_and_old_saved_targets_offer_endgame_rewards() {
    use cw_world::save::{MissionState, MonsterState, mission_key, monster_key};
    let mut world = World::new(82);
    let p = world.get_or_create_climate_point(256, 256).unwrap();
    let (zx, zy) = (p.x >> 8, p.y >> 8);
    let (cx, cy) = (zx >> 3, zy >> 3);
    let zone = MonsterState::pack_zone(zx, zy);
    let mission = MissionState {
        f34: 1,
        f3c: 3,
        f44: 4,
        f4c: zone,
        ..Default::default()
    };
    let monster = MonsterState {
        kind: 0x6c,
        level: 4,
        zone,
        ..MonsterState::EMPTY
    };
    let db = cw_formats::SaveDb::in_memory().unwrap();
    db.put(&mission_key(cx, cy), &mission.to_blob()).unwrap();
    db.put(&monster_key(cx, cy), &monster.to_blob()).unwrap();
    world.attach_save(db);
    world.create_region(cx >> 3, cy >> 3);
    let floor = world.endgame_level_floor(p.x, p.y).unwrap();
    let cell = world.cell_mut(cx, cy).unwrap();
    assert_eq!(cell.mission.f3c, floor);
    assert_eq!(cell.mission.f44, 4);
    assert_eq!(cell.monster.level, floor + 6);
    cell.kind = 0; // The native type-one mission targets the saved monster's zone.
    world.players.push(PlayerInfo {
        id: 1,
        level: 2,
        pos: [0; 3],
    });
    let mut announced = vec![];
    world.start_mission(cx, cy, &mut announced);
    assert_eq!(announced[0].words[4], floor);
}
