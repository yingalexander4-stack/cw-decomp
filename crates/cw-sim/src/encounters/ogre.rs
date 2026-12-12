//! Let the native AI run between charged swings, including the complete Cyclone.
use super::*;
use crate::skills::{skill_total_time, skill_windup};

#[allow(clippy::too_many_arguments)]
pub(super) fn act(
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
