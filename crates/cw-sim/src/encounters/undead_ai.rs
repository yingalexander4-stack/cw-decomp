use super::*;
use cw_world::zone::Spawn;

const RAISE_TIME: i32 = 2400;
const HEX_TIME: i32 = 900;
const RADIUS: f32 = 1.9;

pub(super) fn form_group(world: &mut World, actors: &mut Actors, states: &mut States, id: i64, tid: i64) {
    let nearby = peers(
        world,
        actors,
        states,
        id,
        states[&id].encounter.practice,
        kind(&actors[&id]),
    );
    if nearby.is_empty() {
        return;
    }
    let mut group = vec![id];
    let mut taken = false;
    for k in nearby {
        if states[&k].encounter.role == Role::Unassigned {
            group.push(k);
        } else {
            taken = true;
        }
    }
    // A group is selected once. Losing its leader never promotes a follower.
    for k in &group {
        states.get_mut(k).unwrap().encounter.role = Role::Fighter;
    }
    if taken || group.len() < 2 {
        return;
    }
    group.sort_by_key(|k| (matches!(kind(&actors[k]), 15 | 16), is_mage(&actors[k]), *k));
    let leader = group.pop().unwrap();
    bind(world, actors, states, leader, &group[..group.len().min(3)], tid);
}

pub(super) fn bind(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    leader: i64,
    followers: &[i64],
    tid: i64,
) {
    let s = states.get_mut(&leader).unwrap();
    s.encounter.role = Role::Necromancer;
    s.threat.entry(tid).or_insert(1.);
    let e = actors.get_mut(&leader).unwrap();
    let base = feet(e);
    let height = cw_world::necromancer::HEIGHT;
    w64(&mut e.0, 16, base[2] + fix(height * 0.5));
    wf32(&mut e.0, 0x78, height);
    w16(&mut e.0, 0x7c, cw_world::necromancer::Part::Hood as u16);
    e.0[0x1158..0x1168].fill(0);
    e.0[0x1158..0x1164].copy_from_slice(b"Necromancer\0");
    stop(e);
    for (slot, &k) in followers.iter().enumerate() {
        let s = states.get_mut(&k).unwrap();
        s.encounter.role = Role::Fighter;
        s.encounter.master = Some(leader);
        s.threat.entry(tid).or_insert(1.);
        // Keep the original spawn identity, loot, HP and dungeon progress.
        let e = actors.get_mut(&k).unwrap();
        if !matches!(kind(e), 17 | 0x60) {
            let mut sp = Spawn {
                entity_type: if slot % 2 == 0 { 17 } else { 0x60 },
                ..Spawn::NEW
            };
            world.init_appearance(&mut sp);
            let flags = u16_at(&e.0, 0x6e);
            let floor = feet(e)[2];
            wi32(&mut e.0, 0x54, sp.entity_type);
            e.0[0x68..0x114].copy_from_slice(&sp.appearance.to_bytes());
            w16(&mut e.0, 0x6e, flags);
            w64(&mut e.0, 16, floor + fix(sp.appearance.scale[2] * 0.5));
        }
    }
    for _ in followers.len()..3 {
        if !summon(world, actors, states, leader, tid, states[&leader].encounter.practice) {
            break;
        }
    }
}

fn summon(world: &mut World, actors: &mut Actors, states: &mut States, id: i64, tid: i64, practice: bool) -> bool {
    let caster = &actors[&id];
    let mut sp = Spawn {
        entity_type: if world.rng.rand() % 2 == 0 { 17 } else { 0x60 },
        level: i32_at(&caster.0, 0x180),
        ..Spawn::NEW
    };
    world.init_appearance(&mut sp);
    world.init_creature(&mut sp);
    let placed: Vec<_> = states
        .iter()
        .filter(|(_, s)| s.encounter.master == Some(id))
        .filter_map(|(k, _)| actors.get(k))
        .filter(|e| living(e))
        .map(pos_of)
        .collect();
    let Some([x, y, z]) = practice::landing(world, caster, &sp, &placed, placed.len()) else {
        return false;
    };
    (sp.x, sp.y, sp.z) = (x, y, z);
    let k = spawn_extra(
        world,
        actors,
        states,
        crate::creature::entity_from_spawn(&sp, (-1, -1), -1),
        practice,
        true,
        tid,
    );
    let ec = &mut states.get_mut(&k).unwrap().encounter;
    ec.role = Role::Fighter;
    ec.master = Some(id);
    true
}

// Idle mode has no native attack. Replicate the staff lift through its unused charge meter.
fn lift(e: &mut EntityData, progress: f32) {
    wf32(&mut e.0, 0x160, 1.);
    wf32(&mut e.0, 0x134, progress);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn cast(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    id: i64,
    tid: i64,
    ec: &mut Encounter,
    dt: i32,
    out: &mut ServerUpdate,
    dirty: &mut BTreeSet<(i32, i32)>,
) -> bool {
    let p = pos_of(&actors[&id]);
    let t = pos_of(&actors[&tid]);
    let d = diff_blocks(t, p);
    let dist = length3(d);
    let ground = feet(&actors[&id]);
    let visible = dist <= 17. && line_of_sight(world, p, t, true, 18.);
    let e = actors.get_mut(&id).unwrap();
    wf32(&mut e.0, 0x134, 0.);
    if matches!(ec.action, Action::Idle) {
        if !visible {
            // Close the gap without switching to the original creature's ranged spells.
            if dist > 17. && line_of_sight(world, p, t, true, 40.) {
                e.0[0x58] = 0;
                steer(e, d, direction(d).map(|v| v * 45.));
                return true;
            }
            return false;
        }
        let survivors = || {
            states
                .iter()
                .filter(|(k, s)| s.encounter.master == Some(id) && actors.get(k).is_some_and(living))
                .take(2)
                .count()
        };
        if ec.cooldown == 0 && survivors() <= 1 {
            ec.action = Action::Raise(RAISE_TIME);
            out.sounds.push(sound_at(pos_blocks(p), 0x24, 0.75, 0.8));
        } else {
            ec.action = Action::Hex {
                left: HEX_TIME,
                point: feet(&actors[&tid]),
                victim: tid,
            };
        }
        ec.pulse = 0;
    }
    let e = actors.get_mut(&id).unwrap();
    if !matches!(ec.action, Action::Recover(_)) {
        stop(e);
    }
    steer(e, d, [0.; 3]);
    match std::mem::take(&mut ec.action) {
        Action::Raise(left) => {
            lift(e, 1. - left as f32 / RAISE_TIME as f32);
            if ec.pulse == 0 {
                ec.pulse = 120;
                circle(out, ground, 1.1, 12, VIOLET);
                circle(out, add3(p, fix3([0., 0., 1.8 - left as f32 * 0.001])), 0.65, 7, VIOLET);
            }
            if left <= dt {
                summon(world, actors, states, id, tid, ec.practice);
                ec.cooldown = RAISE_COOLDOWN;
                ec.action = Action::Recover(700);
            } else {
                ec.action = Action::Raise(left - dt);
            }
        }
        Action::Hex { left, point, victim } => {
            lift(e, 1. - left as f32 / HEX_TIME as f32);
            steer(e, diff_blocks(point, p), [0.; 3]);
            if ec.pulse == 0 {
                ec.pulse = 100;
                circle(out, point, RADIUS, 14, VIOLET);
            }
            if left <= dt {
                out.particles
                    .push(particle(point, [0., 0., 5.], VIOLET, 0.24, 30, 0, 2.));
                out.sounds.push(sound_at(pos_blocks(point), 0x24, 1.2, 0.65));
                if actors.get(&victim).is_some_and(|v| {
                    let delta = diff_blocks(feet(v), point);
                    living(v)
                        && is_hostile(&actors[&id], v)
                        && delta[0].hypot(delta[1]) <= RADIUS
                        && delta[2].abs() < 2.
                }) {
                    strike(
                        world,
                        actors,
                        states,
                        id,
                        victim,
                        direction(d),
                        12.,
                        Impact::Magic,
                        out,
                        dirty,
                    );
                }
                ec.action = Action::Recover(1150);
            } else {
                ec.action = Action::Hex {
                    left: left - dt,
                    point,
                    victim,
                };
            }
        }
        Action::Recover(left) => {
            if dist < 6. {
                steer(e, d, direction(d).map(|v| -38. * v));
            }
            if left > dt {
                ec.action = Action::Recover(left - dt);
            }
        }
        _ => {}
    }
    true
}
