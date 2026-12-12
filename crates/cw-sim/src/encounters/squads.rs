//! Tactical movement hands control back to the original AI for attacks and pathfinding.
use super::*;
use crate::skills::{skill_total_time, skill_windup};

#[allow(clippy::too_many_arguments)]
pub(super) fn ogre(
    world: &mut World,
    actors: &mut Actors,
    states: &States,
    id: i64,
    ec: &mut Encounter,
    d: Dir,
    range: f32,
    dt: i32,
) -> bool {
    let (guard, haste) = guard_haste(states, id);
    let e = actors.get_mut(&id).unwrap();
    let mode = e.0[0x58];
    let charging = mode == 0x3b;
    if !charging {
        ec.charge_goal = 0.;
        if range > 4.2 || d[2].abs() > 3. || i32_at(&e.0, 0x118) != 0 || ec.cooldown > 0 {
            return false;
        }
        ec.approach_ms += dt;
        if ec.approach_ms < 1000
            || (mode != 0 && i32_at(&e.0, 0x5c) < skill_total_time(e, guard, haste))
            || !line_of_sight(world, pos_of(e), add3(pos_of(e), fix3(d)), true, 8.)
        {
            return false;
        }
    }
    if ec.charge_goal == 0. {
        ec.charge_goal = 0.25 + (world.rng.rand() % 71) as f32 * 0.01;
        e.0[0x58] = 0x3b;
        wi32(&mut e.0, 0x5c, 0);
        wf32(&mut e.0, 0x134, 0.);
        wf32(&mut e.0, 0x160, 1.);
    }
    // The warrior charge meter drives the native swing, including its damage curve.
    // Commit the last part of the wind-up even if the target steps out of reach.
    let charge = f32_at(&e.0, 0x134);
    if charge < ec.charge_goal - 0.14 {
        steer(e, d, [0.; 3]);
    } else {
        set_accel(e, [0.; 3]);
    }
    if charge >= ec.charge_goal {
        e.0[0x58] = 0x3c;
        let start = skill_windup(e, guard, haste, -1);
        wi32(&mut e.0, 0x5c, start);
        ec.cooldown = 3800;
        ec.approach_ms = 0;
        ec.charge_goal = 0.;
    }
    true
}

pub(super) fn enrage(e: &mut EntityData, s: &mut CreatureState, id: i64, out: &mut ServerUpdate) {
    const DURATION: i32 = 5000;
    if s.encounter.rage_ms == 0 {
        out.sounds.push(sound_at(pos_blocks(pos_of(e)), 0x11, 0.7, 1.));
        circle(out, feet(e), 1., 10, RED);
    }
    s.encounter.rage_ms = DURATION;
    let speed = i32_at(&e.0, 0x128).max(DURATION);
    wi32(&mut e.0, 0x128, speed);
    let mut rage = [0; 24];
    rage[0] = 0xc;
    wi32(&mut rage, 8, DURATION);
    w64(&mut rage, 0x10, id);
    s.buffs.retain(|b| b[0] != 0xc || i64_at(b, 0x10) != id);
    add_buff(s, &rage);
    out.passives.push(passive_record(id, id, &rage));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn formation(
    world: &World,
    actors: &mut Actors,
    states: &States,
    id: i64,
    tid: i64,
    ec: &mut Encounter,
    dt: i32,
    out: &mut ServerUpdate,
) -> bool {
    let e = &actors[&id];
    let p = pos_of(e);
    let target = pos_of(&actors[&tid]);
    let d = diff_blocks(target, p);
    let range = d[0].hypot(d[1]);
    let ty = kind(e);
    let orc = ORC.contains(&ty);
    if ec.rage_ms > 0 {
        if ec.pulse == 0 {
            ec.pulse = 200;
            out.particles.push(particle(p, [0., 0., 2.], RED, 0.13, 5, 0, 1.));
        }
        return false;
    }
    let guarding = ec.guard && e.0[0x58] == 0x62;
    ec.guard = false;
    if guarding {
        actors.get_mut(&id).unwrap().0[0x58] = 0;
    }
    let e = &actors[&id];
    if range > 15.
        || (!is_ranged(e) && range < 2.6)
        || d[2].abs() > 2.5
        || i32_at(&e.0, 0x118) != 0
        || !line_of_sight(world, p, target, true, 16.)
    {
        return false;
    }
    let (guard, haste) = guard_haste(states, id);
    if e.0[0x58] != 0 && i32_at(&e.0, 0x5c) < skill_total_time(e, guard, haste) {
        return false;
    }
    let mut group = peers(world, actors, states, id, ec.practice, ty);
    group.retain(|k| states[k].threat.contains_key(&tid));
    group.push(id);
    group.sort_unstable();
    let front: Vec<_> = group.iter().copied().filter(|k| !is_ranged(&actors[k])).collect();
    if front.is_empty() {
        return false;
    }
    let ranged = is_ranged(e);
    let forward = direction(d);
    let (move_dir, speed) = if orc {
        // The first rushes straight in. The next two curl around opposite sides.
        if ranged || id == front[0] || range < 3.5 {
            return false;
        }
        let sign = if front.iter().position(|&k| k == id).unwrap() % 2 == 0 {
            1.
        } else {
            -1.
        };
        let side = sign * ((range - 3.5) * 0.42).min(1.35);
        (
            direction([forward[0] - side * forward[1], forward[1] + side * forward[0], 0.]),
            62.,
        )
    } else if ranged {
        // When outflanked, retreat behind the nearest escort before firing again.
        if range >= 6. || ec.cooldown > 0 {
            return false;
        }
        let anchor = front
            .iter()
            .map(|k| pos_of(&actors[k]))
            .min_by_key(|q| len_sq3(diff_blocks(*q, p)) as i32)
            .unwrap();
        let away = direction(diff_blocks(anchor, target));
        let goal = add3(anchor, fix3(away.map(|v| v * 4.)));
        if len_sq3(diff_blocks(goal, p)) < 1. || !line_of_sight(world, p, goal, true, 16.) {
            return false;
        }
        ec.approach_ms += dt;
        if ec.approach_ms >= 800 {
            ec.approach_ms = 0;
            ec.cooldown = 2200;
        }
        (direction(diff_blocks(goal, p)), 56.)
    } else {
        let Some(archer) = group.iter().find(|k| is_ranged(&actors[k])) else {
            return false;
        };
        let anchor = pos_of(&actors[archer]);
        let axis = direction(diff_blocks(target, anchor));
        let rank = front.iter().position(|&k| k == id).unwrap() as f32;
        let lane = ((rank - (front.len() - 1) as f32 * 0.5) * 2.25).clamp(-1.7, 1.7);
        let goal = add3(
            target,
            fix3([-axis[0] * 1.7 - axis[1] * lane, -axis[1] * 1.7 + axis[0] * lane, 0.]),
        );
        if !line_of_sight(world, p, goal, true, 18.) {
            return false;
        }
        ec.guard = e.0[OFFHAND] == 3
            && e.0[OFFHAND + 1] == 0xd
            && range < 9.
            && f32_at(&e.0, 0x164) > if guarding { 0. } else { 0.45 };
        (direction(diff_blocks(goal, p)), 42.)
    };
    let e = actors.get_mut(&id).unwrap();
    if ec.guard {
        e.0[0x58] = 0x62;
        if !guarding {
            wi32(&mut e.0, 0x5c, 0);
        }
    }
    steer(e, d, move_dir.map(|v| v * speed));
    true
}
