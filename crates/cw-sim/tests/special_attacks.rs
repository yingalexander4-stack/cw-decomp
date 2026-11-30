//! A creature made from a zone spawn keeps the spawn's special attacks, summon look and summon
//! types (`World::tick` 0x0053613d..0x00536161), so a djinn casts its 0x57 and 0x5c.

use cw_sim::combat::CreatureState;
use cw_world::World;
use cw_world::zone::Spawn;

#[test]
fn a_djinn_keeps_its_special_attacks() {
    let mut world = World::new(1);
    let mut s = Spawn::NEW;
    s.entity_type = 0x51;
    world.init_creature(&mut s);
    assert_eq!(s.v10ac, vec![0x57, 0x5c]);
    let st = CreatureState::from_spawn(&s);
    assert_eq!(st.ai.special_modes, vec![0x57, 0x5c]);
}

#[test]
fn a_creature_keeps_its_summon_setup() {
    let mut s = Spawn::NEW;
    s.f10b8 = 2;
    s.v10bc = vec![0x11, 0x60];
    let st = CreatureState::from_spawn(&s);
    assert_eq!(st.modes.summon_look, 2);
    assert_eq!(st.modes.summon_types, vec![0x11, 0x60]);
}

#[test]
fn a_main_guardian_uses_native_specials_earlier_in_live_combat() {
    use std::collections::BTreeMap;
    use cw_net::{EntityData, ServerUpdate};
    use cw_sim::{
        behavior::Behavior, behaviors_more::{AiNode, behaviors_for_spawn},
        combat_ai::combat_update, creature::entity_from_spawn,
    };
    use cw_world::{campaign_dungeon, zone::SpawnAi};

    let mut world = World::new(26879);
    let guardian = campaign_dungeon::boss_id(0, 2);
    world.dungeon_access.opened |= 1 << 2;
    for (id, first, repeat) in [(guardian, 4000, 12000), (123, 20000, 20000)] {
        let spawn = Spawn {
            f38: [0, u32::MAX, 0, 0, id as u32, (id >> 32) as u32],
            b10e8: 1,
            ai: Some(SpawnAi::Combat),
            v10ac: vec![0x56],
            ..Spawn::NEW
        };
        let entity = entity_from_spawn(&spawn, (0, 0), 0);
        let Some(AiNode::Base(Behavior::Combat(mut combat))) =
            behaviors_for_spawn(&spawn, &entity, 0) else { panic!("expected combat AI") };
        let mut state = CreatureState::from_spawn(&spawn);
        state.threat.insert(1, 100.0);
        let mut ai = std::mem::take(&mut state.ai);
        let mut states = BTreeMap::from([(id, state)]);
        // The constructor lifts the actor to its scaled center. Place the target
        // at that same height, already in melee range with clear line of sight.
        let mut target = EntityData::constructed();
        target.0[..24].copy_from_slice(&entity.0[..24]);
        target.0[0x50] = 0;
        let mut entities = BTreeMap::from([(id, entity), (1, target)]);
        assert_eq!(combat.timer, first);
        for elapsed in [first, repeat] {
            assert!(combat_update(&mut world, &mut entities, &mut states, &mut ai,
                &mut Default::default(), id, elapsed, &mut combat, &mut ServerUpdate::default()));
            assert_eq!(entities[&id].0[0x58], 0x56, "cyclone should start when eligible");
            assert_eq!(combat.timer, repeat);
        }
    }
}
