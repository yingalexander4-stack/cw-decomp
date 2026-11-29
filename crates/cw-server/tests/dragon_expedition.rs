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
fn a_future_settlement_can_be_practised_then_cleared_again_normally() {
    let slot = 0;
    let mut world = World::new(SEED);
    world.has_name = true;
    world.attach_save(cw_formats::SaveDb::in_memory().unwrap());
    let site = campaign::chapters(SEED)[1].dungeons[slot];
    assert!(dungeon::guardian_open_on_arrival(1, slot, site.variant));
    let [x, y] = site.zone;
    world.generate_zone(x, y);
    let arrival = dungeon::arrival(world.zone(x, y).unwrap(), &site);
    let boss = dungeon::boss_id(1, slot);
    let guard = dungeon::guard_id(1, slot, 0, 0);
    let mut players = Players::default();
    players.arrive(&mut world, 2, 2, arrival);
    assert!(!players.alive(boss));
    players.arrive(&mut world, 1, cw_world::dragon::ENTITY, arrival);
    assert!(players.alive(guard) && players.alive(boss));
    assert!(players.strike(&mut world, 2, boss).kills.is_empty());
    assert!(players.alive(boss));
    assert!(players.strike(&mut world, boss, 2).hits.is_empty());
    let items = world.zone(x, y).unwrap().items.len();
    for id in [boss, guard] {
        let out = players.strike(&mut world, 1, id);
        assert_eq!(out.kills.len(), 1);
        assert_eq!(out.kills[0].0[0x14..0x18], [0; 4]);
        assert!(out.pickups.is_empty());
    }
    assert_eq!(world.zone(x, y).unwrap().items.len(), items);
    assert_eq!(world.progress, Default::default());
    assert_eq!(
        dungeon::defeated_sentries(world.zone(x, y).unwrap(), 1, slot),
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
    assert_eq!(world.progress.cleared, 1 << slot);
}

#[test]
fn outlying_village_watch_shares_one_visit_and_saves_in_its_home_zone() {
    let mut world = World::new(SEED);
    world.has_name = true;
    world.day = 7;
    world.attach_save(cw_formats::SaveDb::in_memory().unwrap());
    let site = campaign::chapters(SEED)[1].dungeons[0];
    let [x, y] = site.zone;
    let wing = [x + 1, y];
    world.generate_zone(wing[0], wing[1]);
    let (guard, post) = world.zone(wing[0], wing[1]).unwrap().spawns.iter()
        .find(|s| dungeon::village_district(s.id()).is_some())
        .map(|s| (s.id(), [s.x, s.y, s.z])).expect("east watch");
    let mut party = Players::default();
    party.arrive(&mut world, 2, 2, post);
    assert!(!party.alive(guard));
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, post);
    assert!(party.alive(guard));
    world.generate_zone(x, y);
    let central = world.zone(x, y).unwrap();
    let gate = dungeon::arrival(central, &site);
    assert!(central.spawns.iter().all(|s| s.id() != guard));
    let boss = dungeon::boss_id(1, 0);
    party.spawn(&mut world, site.zone);
    assert!(party.alive(boss));
    world.generate_zone(x - 1, y);
    let west = world.zone(x - 1, y).unwrap().spawns.iter()
        .find(|s| dungeon::village_district(s.id()).is_some())
        .map(|s| [s.x, s.y, s.z]).expect("west watch");
    assert!((west[0] - post[0]).abs() > 220 << 16);
    party.arrive(&mut world, 2, 2, west);
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, west);
    cw_sim::statics::despawn(&mut world, &mut party.entities, &mut party.states);
    assert!(party.alive(guard), "an active watch was discarded at the native distance cutoff");
    party.arrive(&mut world, 2, 2, post);
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, post);
    assert!(party.strike(&mut world, 2, guard).kills.is_empty());
    assert_eq!(party.strike(&mut world, 1, guard).kills.len(), 1);
    party.entities.remove(&guard);
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, gate);
    party.spawn(&mut world, wing);
    assert!(world.dragon_dungeon_defeated((1, 0), guard));
    assert!(!party.alive(guard));
    let timer = |w: &World| {
        w.zone(wing[0], wing[1]).unwrap().spawns.iter().find(|s| s.id() == guard).unwrap().f38[1]
    };
    assert_eq!(timer(&world), u32::MAX);

    // Another player is still standing in the eastern watch when the practice dragon leaves.
    world.players.retain(|p| p.id != 1);
    party.spawn(&mut world, wing);
    assert!(!world.has_dragon_dungeons());
    assert!(!party.entities.contains_key(&boss));
    world.progress.chapter = 1;
    party.spawn(&mut world, wing);
    assert!(party.alive(guard));
    let record = party.strike(&mut world, 2, guard);
    assert_eq!(record.kills.len(), 1);
    assert!(i32::from_le_bytes(record.kills[0].0[0x14..0x18].try_into().unwrap()) > 0);
    assert_eq!(timer(&world), 7);
    assert!(world.save_zone(world.zone(wing[0], wing[1]).unwrap()).unwrap());
    world.remove_zone(wing[0], wing[1]);
    world.generate_zone(wing[0], wing[1]);
    assert_eq!(timer(&world), 7);
    party.entities.remove(&guard);
    party.spawn(&mut world, wing);
    assert!(!party.alive(guard));
    party.spawn(&mut world, site.zone);
    assert!(party.alive(boss));
    assert_eq!(world.progress.cleared, 0);
}

#[test]
fn future_dungeon_practices_the_real_gate_rules_without_saving_its_visits_or_kills() {
    let mut world = World::new(0);
    world.has_name = true;
    world.attach_save(cw_formats::SaveDb::in_memory().unwrap());
    let (c, s) = (2, 1);
    let d = campaign::chapters(0)[c].dungeons[s];
    assert!(!dungeon::guardian_open_on_arrival(c, s, d.variant));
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
    let attendant = zone.spawns.iter().find(|a|
        a.id() != boss && dungeon::guardian_room_site(a.id()) == Some((c, s))
    ).expect("Twin Lodges has retainers guarding its chief").id();
    assert!(!dungeon::is_sentry(attendant));
    let mut party = Players::default();
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, arrival);
    assert!(!party.entities.contains_key(&boss));
    assert!(!party.entities.contains_key(&attendant));
    let guards = (0..visits.len()).flat_map(|r| {
        (0..dungeon::guard_count(c, s, r)).map(move |n| dungeon::guard_id(c, s, r, n))
    });
    for id in guards.take(dungeon::sentry_count(c, s).div_ceil(2)) {
        assert_eq!(party.strike(&mut world, 1, id).kills.len(), 1);
    }
    party.spawn(&mut world, d.zone);
    assert!(!party.entities.contains_key(&boss));
    assert!(!party.entities.contains_key(&attendant));
    assert!(world.guardian_is_sealed(boss));
    assert!(world.guardian_is_sealed(attendant));
    assert!(party.strike(&mut world, 1, attendant).hits.is_empty());

    // A non-dragon standing in a future room cannot contribute its visit.
    party.arrive(&mut world, 2, 2, visits[0]);
    assert_eq!(world.visible_dungeon_access().visit_mask(c, s), 0);
    let required = cw_world::dungeon_access::required_room_visits(visits.len());
    assert!(required < visits.len());
    for (i, &pos) in visits.iter().take(required).enumerate() {
        party.arrive(&mut world, 1, cw_world::dragon::ENTITY, pos);
        assert_eq!(world.guardian_is_sealed(boss), i + 1 < required);
        assert_eq!(party.alive(boss), i + 1 == required);
        assert_eq!(party.alive(attendant), i + 1 == required);
    }
    assert!(!world.guardian_is_sealed(boss));
    assert!(!world.guardian_is_sealed(attendant));
    let takedown = party.strike(&mut world, 1, attendant);
    assert_eq!(takedown.kills.len(), 1);
    assert_eq!(takedown.kills[0].0[0x14..0x18], [0; 4]);
    assert!(takedown.pickups.is_empty());
    assert_eq!(dungeon::defeated_sentries(world.zone(x, y).unwrap(), c, s), 0);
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
    let mut normal = World::new(0);
    normal.has_name = true;
    normal.attach_save(db);
    assert_eq!(normal.progress, Default::default());
    assert_eq!(normal.visible_dungeon_access(), Default::default());
    normal.progress.chapter = c;
    normal.generate_zone(x, y);
    let mut party = Players::default();
    party.arrive(&mut normal, 2, 2, arrival);
    assert!(party.alive(dungeon::guard_id(c, s, 0, 0)));
    assert!(!party.entities.contains_key(&boss));
    assert!(!party.entities.contains_key(&attendant));
    assert!(normal.guardian_is_sealed(boss));
    assert_eq!(normal.zone(x,y).unwrap().spawns.iter().find(|a|a.id()==attendant).unwrap().f38[1], u32::MAX);
    assert_eq!(
        dungeon::defeated_sentries(normal.zone(x, y).unwrap(), c, s),
        0
    );
}

#[test]
fn castle_vases_shatter_into_coins_and_stay_broken_across_players_and_loads() {
    let castle = campaign::chapters(SEED)[0].dungeons[2];
    let [x, y] = castle.zone;
    let mut world = World::new(SEED);
    world.has_name = true;
    world.attach_save(cw_formats::SaveDb::in_memory().unwrap());
    world.generate_zone(x, y);
    let zone = world.zone(x, y).unwrap();
    let vase = zone.spawns.iter().find(|s| dungeon::pottery::site(s.id()) == Some((0, 2)))
        .expect("the occupied castle has pottery");
    let id = vase.id();
    let pos = [vase.x, vase.y, vase.z];
    assert_eq!(vase.entity_type, 0x8f);
    assert!((0x841..=0x844).contains(&vase.appearance.body_model));
    assert!(!dungeon::is_sentry(id));
    let mut party = Players::default();
    party.arrive(&mut world, 1, 2, pos);
    party.arrive(&mut world, 2, 2, pos);
    assert!(party.alive(id));
    let initial = world.zone(x, y).unwrap().items.len();
    let mut out = ServerUpdate::default();
    let mut dirty = Default::default();
    // The same weapon resolution used by a melee swing and a wand fireball.
    cw_sim::combat_ai::creature_attack(&mut world, &mut party.entities, &mut party.states,
        id, Some(1), 100.0, false, false, 0.0, 0, [0.0; 3], &mut out, &mut dirty, false, false, 0, 0, true);
    assert!(!party.alive(id));
    assert!(!out.particles.is_empty() && !out.sounds.is_empty());
    assert!(out.kills.is_empty() && out.pickups.is_empty());
    assert!(dirty.contains(&(x, y)));
    let zone = world.zone(x, y).unwrap();
    let dropped = &zone.items[initial..];
    assert!(!dropped.is_empty());
    assert!(dropped.iter().all(|drop| drop.item.item_type == 0xc && drop.item.level > 0
        && matches!(drop.item.material, 0xa..=0xc)));
    let final_items = zone.items.len();
    assert_eq!(dungeon::defeated_sentries(zone, 0, 2), 0);
    assert!(party.strike(&mut world, 2, id).hits.is_empty());
    assert_eq!(world.zone(x, y).unwrap().items.len(), final_items);
    world.save_zone(world.zone(x, y).unwrap()).unwrap();
    let db = std::sync::Arc::try_unwrap(world.save.take().unwrap()).unwrap().into_inner().unwrap();
    drop(world);
    let mut loaded = World::new(SEED);
    loaded.has_name = true;
    loaded.attach_save(db);
    loaded.day += 2;
    loaded.progress.chapter = 1;
    loaded.generate_zone(x, y);
    let mut party = Players::default();
    party.arrive(&mut loaded, 1, 2, pos);
    assert!(!party.entities.contains_key(&id));
    let zone = loaded.zone(x, y).unwrap();
    assert!(zone.spawns.iter().any(|vase| vase.id() != id && dungeon::pottery::site(vase.id()) == Some((0, 2)) && party.alive(vase.id())));
}

#[test]
fn practice_vases_give_no_loot_and_return_for_the_real_expedition() {
    let mut world = World::new(SEED);
    let oasis = campaign::chapters(SEED)[1].dungeons[0];
    let [ox, oy] = oasis.zone;
    world.generate_zone(ox, oy);
    assert!(dungeon::village(1, 0, oasis.variant));
    assert!(world.zone(ox, oy).unwrap().spawns.iter().all(|s| dungeon::pottery::site(s.id()).is_none()));
    let pyramid = campaign::chapters(SEED)[1].dungeons[2];
    let [x, y] = pyramid.zone;
    world.generate_zone(x, y);
    let zone = world.zone(x, y).unwrap();
    let vase = zone.spawns.iter().find(|s| dungeon::pottery::site(s.id()) == Some((1, 2)))
        .expect("pyramid tombs have grave goods");
    let id = vase.id();
    let pos = [vase.x, vase.y, vase.z];
    let count = zone.items.len();
    let mut party = Players::default();
    party.arrive(&mut world, 1, cw_world::dragon::ENTITY, pos);
    party.arrive(&mut world, 2, 2, pos);
    assert!(party.alive(id));
    assert!(party.strike(&mut world, 2, id).hits.is_empty());
    assert!(party.alive(id));
    let out = party.strike(&mut world, 1, id);
    assert!(!party.alive(id));
    assert!(out.kills.is_empty() && out.pickups.is_empty());
    assert!(!out.particles.is_empty());
    assert_eq!(world.zone(x, y).unwrap().items.len(), count);
    assert!(world.dragon_dungeon_defeated((1, 2), id));
    let zone = world.zone(x, y).unwrap();
    assert_eq!(zone.spawns.iter().find(|s| s.id() == id).unwrap().f38[1], u32::MAX);
    assert_eq!(dungeon::defeated_sentries(zone, 1, 2), 0);
    world.progress.chapter = 1;
    party.spawn(&mut world, [x, y]);
    assert!(party.alive(id));
}

#[test]
fn two_players_unlock_the_vault_and_spawn_its_household_once() {
    let mut world = World::new(0);
    let (chapter, slot) = (2, 1);
    world.progress.chapter = chapter;
    let site = campaign::chapters(0)[chapter].dungeons[slot];
    let [x, y] = site.zone;
    world.generate_zone(x, y);
    let zone = world.zone(x, y).unwrap();
    let entrance = dungeon::arrival(zone, &site);
    let household: Vec<_> = zone.spawns.iter()
        .filter(|s| dungeon::guardian_room_site(s.id()) == Some((chapter, slot)))
        .map(|s| s.id()).collect();
    assert!(household.len() >= 2);
    let ordinary = dungeon::room_count(chapter, slot) - 1;
    let needed = cw_world::dungeon_access::required_room_visits(ordinary);
    let visits: Vec<_> = (0..needed).map(|r| {
        let guard = zone.spawns.iter().find(|s| s.id() == dungeon::guard_id(chapter, slot, r, 0)).unwrap();
        [guard.x, guard.y, guard.z]
    }).collect();
    let mut party = Players::default();
    party.arrive(&mut world, 1, 2, entrance);
    party.arrive(&mut world, 2, 2, entrance);
    assert!(household.iter().all(|id| !party.entities.contains_key(id)));
    let boss = dungeon::boss_id(chapter, slot);
    let stale_hit = party.strike(&mut world, 1, boss);
    assert!(stale_hit.kills.is_empty() && stale_hit.hits.is_empty());
    assert_eq!(world.progress.cleared, 0);
    // Another player's room visits count for the same shared vault, but visits
    // alone cannot put any member of the household into the simulation.
    for (i, &pos) in visits.iter().enumerate() {
        party.arrive(&mut world, 1 + (i % 2) as i64, 2, pos);
    }
    assert_eq!(world.dungeon_access.visit_mask(chapter, slot).count_ones() as usize, needed);
    let target_count = dungeon::sentry_count(chapter, slot).div_ceil(2);
    let guards = (0..ordinary).flat_map(|r| {
        (0..dungeon::guard_count(chapter, slot, r)).map(move |n| dungeon::guard_id(chapter, slot, r, n))
    });
    for (i, guard) in guards.take(target_count).enumerate() {
        assert!(household.iter().all(|id| !party.entities.contains_key(id)));
        assert_eq!(party.strike(&mut world, 2, guard).kills.len(), 1);
        party.spawn(&mut world, site.zone);
        assert_eq!(world.dungeon_access.is_open(chapter, slot), i + 1 == target_count);
    }
    assert!(household.iter().all(|&id| party.alive(id)));
    for id in &household {
        party.entities.get_mut(id).unwrap().0[0x15c..0x160].copy_from_slice(&12f32.to_le_bytes());
    }
    party.spawn(&mut world, site.zone);
    for id in household {
        assert_eq!(f32::from_le_bytes(party.entities[&id].0[0x15c..0x160].try_into().unwrap()), 12.);
    }
}

#[test]
fn stale_vault_entities_and_projectiles_respect_a_closed_door() {
    use cw_sim::{combat::apply_passives, combat_ai::creature_attack, update::update_creature};
    use std::collections::BTreeSet;

    let hp = |actor: &EntityData| f32::from_le_bytes(actor.0[0x15c..0x160].try_into().unwrap());
    let position = |actor: &EntityData| -> [i64; 3] {
        std::array::from_fn(|i| i64::from_le_bytes(actor.0[i * 8..i * 8 + 8].try_into().unwrap()))
    };

    let mut world = World::new(0);
    let (chapter, slot) = (2, 1);
    world.progress.chapter = chapter;
    let dungeon = campaign::chapters(0)[chapter].dungeons[slot];
    let [x, y] = dungeon.zone;
    world.generate_zone(x, y);
    let zone = world.zone(x, y).unwrap();
    let entrance = dungeon::arrival(zone, &dungeon);
    let vault: Vec<_> = zone
        .spawns
        .iter()
        .enumerate()
        .filter(|(_, s)| dungeon::guardian_room_site(s.id()) == Some((chapter, slot)))
        .map(|(k, s)| {
            let at_post = cw_sim::creature::entity_from_spawn(s, (x, y), k as i32);
            (s.id(), position(&at_post))
        })
        .collect();
    assert!(vault.len() >= 2);
    // Model an actor snapshot or projectile arriving after access was reset.
    // The normal spawn path no longer creates any actor while the vault is sealed.
    world.dungeon_access.opened |= 1 << (chapter * 3 + slot);
    let mut party = Players::default();
    party.arrive(&mut world, 1, 2, entrance);
    world.dungeon_access.opened = 0;
    dungeon::set_boss_gate(world.zone_mut(x, y).unwrap(), false);
    let mut out = ServerUpdate::default();
    let mut dirty = BTreeSet::new();
    let mut shots = Vec::new();
    for &(id, post) in &vault {
        assert!(party.alive(id));
        assert!(world.guardian_is_sealed(id));
        let health = hp(&party.entities[&id]);
        assert_eq!(position(&party.entities[&id]), post);
        let hits = party.strike(&mut world, 1, id);
        assert!(hits.kills.is_empty() && hits.hits.is_empty() && hits.pickups.is_empty());
        assert!(party.strike(&mut world, id, 1).hits.is_empty());
        assert!(!creature_attack(
            &mut world,
            &mut party.entities,
            &mut party.states,
            id,
            Some(1),
            health * 2.,
            false,
            true,
            1.,
            0,
            [1., 0., 0.],
            &mut out,
            &mut dirty,
            false,
            true,
            0,
            0,
            true
        ));
        let mut poison = cw_net::packet::Passive::default();
        poison.0[..8].copy_from_slice(&1i64.to_le_bytes());
        poison.0[8..16].copy_from_slice(&id.to_le_bytes());
        poison.0[16] = 1;
        apply_passives(&world, &party.entities, &mut party.states, &[poison]);
        assert!(party.states[&id].buffs.is_empty());
        shots.push(cw_sim::projectile::Projectile {
            owner_id: id,
            pos: post,
            ..Default::default()
        });
        cw_sim::projectile::update_projectiles(
            &mut world,
            &mut party.entities,
            &mut party.states,
            &mut shots,
            32,
            &mut out,
            &mut dirty,
        );
        assert!(shots.is_empty());
        assert!(!update_creature(
            &mut world,
            &mut party.entities,
            &mut party.states,
            &mut shots,
            &mut dirty,
            id,
            1000,
            &mut out
        ));
        assert!(party.states[&id].threat.is_empty());
        assert_eq!(hp(&party.entities[&id]), health);
        assert_eq!(position(&party.entities[&id]), post);
        // Force the distance rule to run even on this moderately sized layout.
        party.states.get_mut(&id).unwrap().extra.spawn_radius = 0.;
    }
    cw_sim::statics::despawn(&mut world, &mut party.entities, &mut party.states);
    party.spawn(&mut world, dungeon.zone);
    for &(id, _) in &vault {
        assert!(party.alive(id));
        assert_eq!(
            party.states[&id].extra.spawn_radius, 0.,
            "resident was replaced"
        );
    }
    assert_eq!(world.progress.cleared, 0);
    assert!(shots.is_empty() && out.hits.is_empty() && out.kills.is_empty());
}

#[test]
fn old_ikoden_victories_open_the_gate_before_streaming_and_keep_the_guardian_defeated() {
    for record in [[0, 4, 1, 0], [1, 0, 0, 0]] {
        let db = cw_formats::SaveDb::in_memory().unwrap();
        db.put("expedition_v2", &record).unwrap();
        db.put("expedition_room_visits_v2", &[0; 76]).unwrap();
        let mut world = World::new(SEED);
        world.has_name = true;
        world.attach_save(db);
        let site = campaign::chapters(SEED)[0].dungeons[2];
        let [x, y] = site.zone;
        let boss = dungeon::boss_id(0, 2);
        assert!(!world.guardian_is_sealed(boss));
        assert!(world.visible_dungeon_access().is_open(0, 2));
        let wire = world.dungeon_access_for(1).encode_for_client(SEED);
        assert!(cw_world::dungeon_access::DungeonAccess::decode(&wire).unwrap().is_open(0, 2));
        world.generate_zone(x, y);
        let zone = world.zone_mut(x, y).unwrap();
        assert!(!dungeon::set_boss_gate(zone, true));
        let arrival = dungeon::arrival(zone, &site);
        let mut party = Players::default();
        for day in [1, 50] {
            world.day = day;
            party.arrive(&mut world, 1, 2, arrival);
            assert!(!party.entities.contains_key(&boss));
            assert!(party.alive(dungeon::guard_id(0, 2, 0, 0)));
        }
    }
}
