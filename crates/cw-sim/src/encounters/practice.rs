//! Local-only practice groups. No edits to zone spawns or player state.
use super::*;
use crate::projectile::Projectile;
use cw_world::zone::Spawn;

const HELP: &str = "/fight 1 wolves, 2 ogre, 3 slime, 4 goblins, 5 undead, 6 soldiers, 7 orcs, or /fight clear";

pub(super) fn landing(world: &World, player: &EntityData, s: &Spawn, placed: &[Pos], slot: usize) -> Option<Pos> {
    let base = feet(player);
    let yaw = f32_at(&player.0, 0x20);
    let size = s.appearance.scale;
    let radius = (size[0].max(size[1]) * 0.5).floor() as i32;
    // Fan out in front, then search other angles if the terrain is uneven or blocked.
    for distance in if player.0[0x50] == 1 {
        [3., 4., 2., 5.]
    } else if matches!(s.entity_type, 2 | 3) && s.f30 == 2 || s.entity_type == 15 {
        [11., 14., 8., 6.]
    } else {
        [8., 11., 6., 14.]
    } {
        for i in 0..24 {
            let angle_slot = if matches!(s.entity_type, 2 | 3 | 11 | 12) {
                [1, 2, 0][slot]
            } else {
                slot * 2
            };
            let step = (i + angle_slot) % 24;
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
                if placed.iter().any(|e| len_sq3(diff_blocks(*e, center)) < 6.25) {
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
        "2" | "ogre" => (&[OGRE], "Ogre - watch the swing. Longer charges hit harder."),
        "3" | "slime" => (&[0x25], "Slime - defeat it to release two smaller slimes."),
        "4" | "goblins" => (&[4, 5, 4, 5], "Goblins - each loss makes the survivors flee longer."),
        "5" | "undead" => (
            &[15, 17, 0x60, 17],
            "Undead - kill two followers. Hit the necromancer to stop the summon.",
        ),
        "6" | "soldiers" => (&[2, 3, 2], "Soldiers - flank the shields and chase the archer."),
        "7" | "orcs" => (
            &[11, 12, 11],
            "Orcs - avoid the pincer. A kill enrages the others for five seconds.",
        ),
        "0" | "clear" => (&[], "Practice cleared."),
        _ => return HELP,
    };
    let mut placed = Vec::new();
    let mut positions = Vec::new();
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
            if matches!(entity_type, 2 | 3 | 11 | 12) {
                use cw_world::inventory::Item;
                let human = matches!(entity_type, 2 | 3);
                let bow = human && slot == 2;
                let weapon = |sub_type| Item {
                    item_type: 3,
                    sub_type,
                    level: s.level as u16,
                    ..Item::NEW
                };
                s.f30 = if bow { 2 } else { 1 };
                s.equipment[7] = weapon(if bow {
                    6
                } else if human {
                    0
                } else {
                    1
                });
                s.equipment[6] = if human && !bow { weapon(0xd) } else { Item::NEW };
            }
            let Some([x, y, z]) = landing(world, hero, &s, &positions, slot) else {
                world.rng = rng;
                return "Move to open, level ground and retry. Previous encounter kept.";
            };
            (s.x, s.y, s.z) = (x, y, z);
            let mut e = crate::creature::entity_from_spawn(&s, (-1, -1), -1);
            // A fresh spawn has had no idle time to refill its shield.
            if e.0[OFFHAND] == 3 && e.0[OFFHAND + 1] == 0xd {
                wf32(&mut e.0, 0x164, 1.);
            }
            positions.push(pos_of(&e));
            placed.push(e);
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
    let group: Vec<_> = placed
        .into_iter()
        .map(|e| spawn_extra(world, actors, states, e, true, false, player))
        .collect();
    if types.first() == Some(&15) {
        undead_ai::bind(world, actors, states, group[0], &group[1..], player);
    }
    message
}
