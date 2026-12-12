//! The starting inn on the playtest seed, using the same tick path as single player.
use cw_net::ServerUpdate;
use cw_server::server::{TickCtx, world_tick_with};
use cw_sim::{combat::CreatureState, creature::entity_from_spawn, encounters::fight};
use cw_world::{World, campaign::starting_position, zone::Spawn};
use std::collections::BTreeMap;

#[test]
#[ignore = "generates the first campaign town"]
fn practice_groups_at_the_starting_inn() {
    let mut world = World::new(26879);
    world.local_player = Some(1);
    let [x, y, z] = starting_position(&mut world);
    let mut spawn = Spawn {
        x,
        y,
        z: z - 65536,
        f28: 0,
        entity_type: 2,
        ..Spawn::NEW
    };
    world.init_appearance(&mut spawn);
    let hero = entity_from_spawn(&spawn, (-1, -1), -1);
    let mut actors = BTreeMap::from([(1, hero)]);
    let mut states = BTreeMap::from([(1, CreatureState::default())]);
    let mut ctx = TickCtx {
        clock: &mut Default::default(),
        projectiles: &mut Vec::new(),
        verbose: false,
        log_regions: false,
        deferred_saves: Some(&mut Vec::new()),
    };
    let before = world.progress;
    for (arg, count) in [
        ("1", 3),
        ("2", 1),
        ("3", 1),
        ("4", 4),
        ("5", 4),
        ("6", 3),
        ("7", 3),
        ("8", 1),
        ("9", 1),
        ("10", 1),
        ("11", 1),
        ("12", 1),
        ("clear", 0),
    ] {
        let msg = fight(&mut world, &mut actors, &mut states, ctx.projectiles, 1, arg);
        assert_eq!(actors.keys().filter(|&&k| k < 0).count(), count, "/fight {arg}: {msg}");
        let mut out = ServerUpdate::default();
        for _ in 0..5 {
            world_tick_with(
                &mut ctx,
                &mut world,
                &mut actors,
                &mut states,
                20,
                vec![],
                vec![],
                vec![],
                &mut Vec::new(),
                &mut out,
                &mut |_, _, _, _| {},
            );
        }
        assert_eq!(actors.keys().filter(|&&k| k < 0).count(), count);
        assert_eq!(world.progress, before);
        if arg == "5" {
            assert!(!out.particles.is_empty(), "{arg}");
        }
    }
}
