//! Future dungeons visited by the playtest dragon are live simulations; their
//! encounter records belong only to the visit, even if the world is saved midfight.
use cw_net::{EntityData, ServerUpdate, packet::Hit};
use cw_server::server::spawn_creatures_with;
use cw_sim::combat::{CreatureState, apply_hit};
use cw_world::{
    World,
    campaign::{self, SEED},
    campaign_dungeon as dungeon,
    world::PlayerInfo,
};
use std::collections::BTreeMap;

#[derive(Default)]
struct Players {
    entities: BTreeMap<i64, EntityData>,
    states: BTreeMap<i64, CreatureState>,
}

impl Players {
    fn arrive(&mut self, world: &mut World, id: i64, species: i32, pos: [i64; 3]) {
        let e = self
            .entities
            .entry(id)
            .or_insert_with(EntityData::constructed);
        e.0[0x50] = 0;
        e.0[0x54..0x58].copy_from_slice(&species.to_le_bytes());
        e.0[0x15c..0x160].copy_from_slice(&10000f32.to_le_bytes());
        for (a, n) in pos.into_iter().enumerate() {
            e.0[a * 8..a * 8 + 8].copy_from_slice(&n.to_le_bytes());
        }
        world.players.retain(|p| p.id != id);
        world.players.push(PlayerInfo { id, level: 1, pos });
        self.spawn(world, [(pos[0] >> 24) as i32, (pos[1] >> 24) as i32]);
    }

    fn spawn(&mut self, world: &mut World, [x, y]: [i32; 2]) {
        spawn_creatures_with(world, &mut self.entities, &mut self.states, x, y, false);
    }

    fn strike(&mut self, world: &mut World, from: i64, to: i64) -> ServerUpdate {
        let mut h = Hit::default();
        h.0[..8].copy_from_slice(&from.to_le_bytes());
        h.0[8..16].copy_from_slice(&to.to_le_bytes());
        h.0[16..20].copy_from_slice(&1e9f32.to_le_bytes());
        let mut out = ServerUpdate::default();
        apply_hit(
            world,
            &mut self.entities,
            &mut self.states,
            &h,
            &mut out,
            &mut Default::default(),
            false,
        );
        out
    }

    fn alive(&self, id: i64) -> bool {
        self.entities
            .get(&id)
            .is_some_and(|e| f32::from_le_bytes(e.0[0x15c..0x160].try_into().unwrap()) > 0.)
    }
}

#[test]
fn a_future_village_requires_a_live_dragon_and_can_be_cleared_again_normally() {
    let mut world = World::new(SEED);
    world.has_name = true;
    world.attach_save(cw_formats::SaveDb::in_memory().unwrap());
    let site = campaign::chapters(SEED)[1].dungeons[0];
    assert!(dungeon::village(1, 0, site.variant));
    let [x, y] = site.zone;
    world.generate_zone(x, y);
    let arrival = dungeon::arrival(world.zone(x, y).unwrap(), &site);
    let boss = dungeon::boss_id(1, 0);
    let guard = dungeon::guard_id(1, 0, 0, 0);
    let mut players = Players::default();
    players.arrive(&mut world, 2, 2, arrival);
    assert!(!players.alive(boss));
    players.arrive(&mut world, 1, cw_world::dragon::ENTITY, arrival);
    assert!(players.alive(guard) && players.alive(boss));
    assert!(players.strike(&mut world, 2, boss).kills.is_empty());
    assert!(players.alive(boss));
    assert!(players.strike(&mut world, boss, 2).hits.is_empty());
    let items = world.zone(x, y).unwrap().items.len();
    for id in [guard, boss] {
        let out = players.strike(&mut world, 1, id);
        assert_eq!(out.kills.len(), 1);
        assert_eq!(out.kills[0].0[0x14..0x18], [0; 4]);
        assert!(out.pickups.is_empty());
    }
    assert_eq!(world.zone(x, y).unwrap().items.len(), items);
    assert_eq!(world.progress, Default::default());
    assert_eq!(
        dungeon::defeated_sentries(world.zone(x, y).unwrap(), 1, 0),
        0
    );
    world.save_zone(world.zone(x, y).unwrap()).unwrap();

    // A corpse is removed by the standard simulator; practice deaths cannot return
    // in this visit, while the ordinary player who stays is still unable to start it.
    players.entities.remove(&boss);
    players.spawn(&mut world, site.zone);
    assert!(!players.alive(boss));
    world.players.retain(|p| p.id != 1);
    players.spawn(&mut world, site.zone);
    assert!(!world.has_dragon_dungeons());
    assert!(!players.entities.contains_key(&guard));
    players.arrive(&mut world, 1, cw_world::dragon::ENTITY, arrival);
    assert!(players.alive(guard) && players.alive(boss));
    // Real progress can catch up even while the dragon remains on the same square.
    players.strike(&mut world, 1, boss);
    world.progress.chapter = 1;
    players.spawn(&mut world, site.zone);
    assert!(!world.has_dragon_dungeons());
    assert!(players.alive(boss));
    assert_eq!(players.strike(&mut world, 2, boss).kills.len(), 1);
    assert_eq!(world.progress.cleared, 1);
}

#[test]
fn future_dungeon_practices_the_real_gate_rules_without_saving_its_visits_or_kills() {
    let mut world = World::new(SEED);
    world.has_name = true;
    world.attach_save(cw_formats::SaveDb::in_memory().unwrap());
    let (c, s) = (2, 0);
    let d = campaign::chapters(SEED)[c].dungeons[s];
    assert!(!dungeon::village(c, s, d.variant));
    let [x, y] = d.zone;
    world.generate_zone(x, y);
    let zone = world.zone(x, y).unwrap();
    let arrival = dungeon::arrival(zone, &d);
    let visits: Vec<_> = (0..dungeon::room_count(c, s) - 1)
        .map(|r| {
            let p = zone
                .spawns
                .iter()
                .find(|p| p.id() == dungeon::guard_id(c, s, r, 0))
                .unwrap();
            [p.x, p.y, p.z]
        })
        .collect();
    let boss = dungeon::boss_id(c, s);
    let mut party = Players::default();
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, arrival);
    assert!(!party.alive(boss));
    let guards = (0..visits.len()).flat_map(|r| {
        (0..dungeon::guard_count(c, s, r)).map(move |n| dungeon::guard_id(c, s, r, n))
    });
    for id in guards.take(dungeon::sentry_count(c, s).div_ceil(2)) {
        assert_eq!(party.strike(&mut world, 1, id).kills.len(), 1);
    }
    party.spawn(&mut world, d.zone);
    assert!(party.alive(boss));
    assert!(world.guardian_is_sealed(boss));

    // A non-dragon standing in a future room cannot contribute its visit.
    party.arrive(&mut world, 2, 2, visits[0]);
    assert_eq!(world.visible_dungeon_access().visit_mask(c, s), 0);
    for pos in visits {
        party.arrive(&mut world, 1, cw_world::dragon::ENTITY, pos);
    }
    assert!(!world.guardian_is_sealed(boss));
    assert!(world.visible_dungeon_access().is_open(c, s));
    assert!(world.dungeon_access_for(2).is_open(c, s));
    world.players.push(PlayerInfo {
        id: 3,
        level: 1,
        pos: [arrival[0] + (3 << 24), arrival[1], arrival[2]],
    });
    assert!(!world.dungeon_access_for(3).is_open(c, s));
    assert_eq!(world.dungeon_access, Default::default());
    assert_eq!(party.strike(&mut world, 1, boss).kills.len(), 1);
    assert_eq!(world.progress.chapter, 0);
    world.save_zone(world.zone(x, y).unwrap()).unwrap();
    let db = std::sync::Arc::try_unwrap(world.save.take().unwrap())
        .unwrap()
        .into_inner()
        .unwrap();
    drop(world);
    let mut normal = World::new(SEED);
    normal.has_name = true;
    normal.attach_save(db);
    assert_eq!(normal.progress, Default::default());
    assert_eq!(normal.visible_dungeon_access(), Default::default());
    normal.progress.chapter = c;
    normal.generate_zone(x, y);
    let mut party = Players::default();
    party.arrive(&mut normal, 2, 2, arrival);
    assert!(party.alive(dungeon::guard_id(c, s, 0, 0)));
    assert!(!party.alive(boss));
    assert!(normal.guardian_is_sealed(boss));
    assert_eq!(
        dungeon::defeated_sentries(normal.zone(x, y).unwrap(), c, s),
        0
    );
}
