//! Local-only practice groups. No edits to zone spawns or player state.
use super::*;
use crate::projectile::Projectile;
use cw_world::zone::Spawn;

const HELP: &str = "/fight 1 wolves, 2 ogre, 3 slime, 4 goblins, 5 undead, or /fight clear";

fn landing(world: &World, player: &EntityData, s: &Spawn, placed: &[EntityData], slot: usize) -> Option<Pos> {
    let base = feet(player);
    let yaw = f32_at(&player.0, 0x20);
    let size = s.appearance.scale;
    let radius = (size[0].max(size[1]) * 0.5).floor() as i32;
    // Fan out in front, then search other angles if the terrain is uneven or blocked.
    for distance in [8., 11., 6., 14.] {
        for i in 0..24 {
            let step = (i + slot * 2) % 24;
            let angle = step.div_ceil(2) as f32 * if step % 2 == 0 { 15. } else { -15. };
            let offset = rotate_z(yaw + angle, [0., distance, 0.]);
            let [x, y, z] = to_block3(add3(base, fix3(offset)));
            if x <= radius || y <= radius {
                continue;
            }
            for dz in [0, 1, -1, 2, -2, 3, -3] {
                let h = z + dz;
                if !solid(world.block(x, y, h - 1)) {
                    continue;
                }
                let p = [
                    (x as i64) * 65536 + 32768,
                    (y as i64) * 65536 + 32768,
                    (h as i64) * 65536,
                ];
                let center = add3(p, fix3([0., 0., size[2] * 0.5 + 0.1]));
                if placed.iter().any(|e| len_sq3(diff_blocks(pos_of(e), center)) < 6.25) {
                    continue;
                }
                if !(x - radius..=x + radius).all(|a| {
                    (y - radius..=y + radius).all(|b| {
                        world.column(a, b).is_some()
                            && (0..(size[2] + 0.1).ceil() as i32).all(|c| block_type(world.block(a, b, h + c)) == 0)
                    })
                }) {
                    continue;
                }
                if line_of_sight(world, pos_of(player), center, true, 18.) {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub fn fight(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    projectiles: &mut Vec<Projectile>,
    player: i64,
    arg: &str,
) -> &'static str {
    if world.is_client || world.local_player != Some(player) {
        return "Practice is available in single player only.";
    }
    let (types, message): (&[i32], _) = match arg.trim() {
        "1" | "wolves" => (&[WOLF; 3], "Wolves - sidestep the red line, then follow the retreat."),
        "2" | "ogre" => (&[OGRE], "Ogre - bait a charge into a wall. Jump the gold shockwave."),
        "3" | "slime" => (&[0x25], "Slime - defeat it to release two smaller slimes."),
        "4" | "goblins" => (
            &[4, 5, 4, 5],
            "Goblins - the gold drummer grants haste. Watch morale after a kill.",
        ),
        "5" | "undead" => (
            &[15, 16, 17, 0x60],
            "Undead - spare the violet necromancer, then hit it during the cast.",
        ),
        "0" | "clear" => (&[], "Practice cleared."),
        _ => return HELP,
    };
    let mut placed = Vec::new();
    if !types.is_empty() {
        let Some(hero) = actors.get(&player).filter(|e| living(e)) else {
            return "Respawn before starting practice.";
        };
        let rng = world.rng;
        world.rng.seed(26879);
        for (slot, &entity_type) in types.iter().enumerate() {
            let mut s = Spawn {
                entity_type,
                level: i32_at(&hero.0, 0x180).max(1),
                ..Spawn::NEW
            };
            world.init_appearance(&mut s);
            world.init_creature(&mut s);
            let Some([x, y, z]) = landing(world, hero, &s, &placed, slot) else {
                world.rng = rng;
                return "Move to open, level ground and retry. Previous encounter kept.";
            };
            (s.x, s.y, s.z) = (x, y, z);
            placed.push(crate::creature::entity_from_spawn(&s, (-1, -1), -1));
        }
        world.rng = rng;
    }
    let old: BTreeSet<i64> = states
        .iter()
        .filter_map(|(&k, s)| s.encounter.practice.then_some(k))
        .collect();
    for k in &old {
        actors.remove(k);
        states.remove(k);
        world.creature_ids.remove(k);
    }
    projectiles.retain(|p| !old.contains(&p.owner_id));
    for s in states.values_mut() {
        s.threat.retain(|k, _| !old.contains(k));
        s.hits_landed.retain(|k, _| !old.contains(k));
        if old.contains(&s.last_target) {
            s.last_target = 0;
        }
    }
    for e in placed {
        spawn_extra(world, actors, states, e, true, false, player);
    }
    message
}
