//! Three impact bombs, a two-beat claw combo, then a ground slam.
use super::*;

const AMBER: [f32; 4] = [1., 0.64, 0.07, 1.];
const GREEN: [f32; 4] = [0.45, 1., 0.12, 1.];
const SEED_RADIUS: f32 = 1.75;
const REACH: f32 = 4.5;
const OUTER: f32 = 7.;
pub const RELEASE: i32 = 540;
pub const LAND: i32 = 1480;
pub const FIRST: i32 = 640;
pub const SECOND: i32 = 940;
pub const SLAM: i32 = 1280;
pub const REST: i32 = 1900;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    #[default]
    Seek,
    Lob,
    Scuttle,
    Left,
    Right,
    Thump,
    Rest,
}
use Phase::*;

// Two unused, replicated creature floats carry animation and phase time. The
// creature stays in idle mode so no vanilla weapon events fire under the pose.
pub fn motion(e: &EntityData) -> (Phase, i32) {
    if i32_at(&e.0, 0x11c) > 0 || !living(e) {
        return (Rest, 600);
    }
    let phase = match f32_at(&e.0, 0x138) as u8 {
        1 => Lob,
        2 => Scuttle,
        3 => Left,
        4 => Right,
        5 => Thump,
        6 => Rest,
        _ => Seek,
    };
    (phase, f32_at(&e.0, 0x13c) as i32)
}
pub(super) fn clear_motion(e: &mut EntityData) {
    e.0[0x138..0x140].fill(0);
}

#[derive(Debug, Clone, Default)]
pub(super) struct Fight {
    phase: Phase,
    ms: i32,
    aim: Dir,
    pub(super) seeds: Vec<Pos>,
}
impl Fight {
    fn enter(&mut self, phase: Phase, aim: Dir) {
        self.phase = phase;
        self.aim = aim;
        self.ms = 0;
    }
}
fn above(p: Pos, z: f32) -> Pos {
    add3(p, fix3([0., 0., z]))
}
fn between(a: Pos, b: Pos, t: f32) -> Pos {
    add3(a, fix3(diff_blocks(b, a).map(|v| v * t)))
}
fn horizontal(d: Dir) -> f32 {
    d[0].hypot(d[1])
}
fn ground(world: &World, point: Pos) -> Option<Pos> {
    let [x, y, z] = to_block3(point);
    world.column(x, y)?;
    for dz in [0, 1, -1, 2, -2, -3, -4] {
        let h = z + dz;
        if solid(world.block(x, y, h - 1)) && block_type(world.block(x, y, h)) == 0 {
            return Some([point[0], point[1], i64::from(h) * 65536]);
        }
    }
    None
}
fn bomb_targets(world: &World, source: Pos, target: Pos, dir: Dir) -> Vec<Pos> {
    // The centre seed lands at the position marked at takeoff. The other two
    // go wide and slightly beyond it, leaving gaps between the impact circles.
    [0., -3.8, 3.8]
        .into_iter()
        .filter_map(|side: f32| {
            let depth = side.abs() * 0.46;
            let p = ground(
                world,
                add3(
                    target,
                    fix3([depth * dir[0] - side * dir[1], depth * dir[1] + side * dir[0], 0.]),
                ),
            )?;
            line_of_sight(world, source, above(p, 0.45), true, 21.).then_some(p)
        })
        .collect()
}
fn claw_hit(delta: Dir, aim: Dir) -> bool {
    let r = horizontal(delta);
    r <= REACH && delta[2].abs() < 2.2 && delta[0] * aim[0] + delta[1] * aim[1] >= r * 0.42
}
fn burst(out: &mut ServerUpdate, p: Pos, color: [f32; 4]) {
    out.particles
        .push(particle(above(p, 0.2), [0., 0., 4.], color, 0.18, 12, 0, 2.5));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn act(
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
    let mut f = match std::mem::take(&mut ec.action) {
        Action::Briar(f) => f,
        _ => Box::default(),
    };
    let p = pos_of(&actors[&id]);
    let base = feet(&actors[&id]);
    let player = feet(&actors[&tid]);
    let delta = diff_blocks(player, base);
    let aim = direction(delta);
    let range = horizontal(delta);
    let visible = range < 16. && line_of_sight(world, p, pos_of(&actors[&tid]), true, 18.);
    // Let native navigation close long distances and go around walls.
    if f.phase == Seek && !visible {
        clear_motion(actors.get_mut(&id).unwrap());
        ec.action = Action::Briar(f);
        return false;
    }
    let pulse = ec.pulse == 0;
    if pulse {
        ec.pulse = 110;
    }
    let before = f.ms;
    f.ms += dt;
    let ms = f.ms;
    let mut damage = 0.;
    let mut impact = Impact::Physical;
    let e = actors.get_mut(&id).unwrap();
    if f.phase != Scuttle {
        stop(e);
    }
    steer(e, f.aim, [0.; 3]);
    match f.phase {
        Seek => {
            f.seeds = bomb_targets(world, p, player, aim);
            steer(e, aim, [0.; 3]);
            f.enter(Lob, aim);
            ec.pulse = 0;
        }
        Lob => {
            if before < RELEASE && ms >= RELEASE {
                out.sounds.push(sound_at(pos_blocks(p), 0x24, 0.8, 0.8));
            }
            let t = ((ms - RELEASE) as f32 / (LAND - RELEASE) as f32).clamp(0., 1.);
            for &seed in &f.seeds {
                if pulse {
                    circle(out, seed, SEED_RADIUS, 11, AMBER);
                }
                if ms >= RELEASE && ms < LAND {
                    let orb = above(between(above(base, 3.), seed, t), 10. * t * (1. - t));
                    mote(out, orb, AMBER, 0.38);
                }
                if before < LAND && ms >= LAND {
                    let d = diff_blocks(player, seed);
                    if horizontal(d) <= SEED_RADIUS && d[2].abs() < 1.5 {
                        damage = 16.;
                    }
                    burst(out, seed, GREEN);
                    out.particles
                        .push(particle(above(seed, 0.3), [0., 0., 3.], AMBER, 0.28, 18, 0, 4.));
                }
            }
            if before < LAND && ms >= LAND {
                out.sounds.push(sound_at(pos_blocks(player), 0x0c, 1.45, 0.75));
                f.seeds.clear();
            }
            if ms >= LAND + 240 {
                f.enter(Scuttle, aim);
            }
        }
        Scuttle => {
            if visible && range < 3.7 && ms >= 280 {
                f.enter(Left, aim);
            } else if ms >= 2300 || !visible {
                f.enter(if range <= OUTER + 1. && visible { Thump } else { Rest }, aim);
            } else {
                steer(e, aim, aim.map(|v| v * 45.));
            }
        }
        Left | Right => {
            let hit = if f.phase == Left { FIRST } else { SECOND };
            if ms < hit && pulse {
                for j in -5..=5 {
                    let d = rotate_z(j as f32 * 13., f.aim);
                    mote(out, above(add3(base, fix3(d.map(|v| v * REACH))), 0.25), RED, 0.17);
                }
            }
            if before < hit && ms >= hit {
                out.sounds.push(sound_at(
                    pos_blocks(p),
                    0x0f,
                    if f.phase == Left { 1.2 } else { 0.8 },
                    0.8,
                ));
                if claw_hit(delta, f.aim) {
                    damage = if f.phase == Left { 10. } else { 16. };
                }
            }
            if ms >= hit + 280 {
                // Re-aim once between swipes. Escaping the first can skip the second.
                if f.phase == Left && range <= REACH + 0.5 && visible {
                    f.enter(Right, aim);
                } else {
                    f.enter(if range <= OUTER + 1. && visible { Thump } else { Rest }, aim);
                }
            }
        }
        Thump => {
            if ms < SLAM && pulse {
                circle(out, base, OUTER, 36, AMBER);
                circle(out, base, OUTER * ms as f32 / SLAM as f32, 22, AMBER);
            }
            if before < SLAM && ms >= SLAM {
                out.sounds.push(sound_at(pos_blocks(p), 0x0c, 0.68, 1.));
                for j in 0..20 {
                    let v = rotate_z(j as f32 * 18., [0., 5., 0.]);
                    let at = add3(base, fix3(v));
                    out.particles.push(particle(at, [0., 0., 6.], AMBER, 0.22, 4, 0, 1.5));
                }
                if range <= OUTER {
                    impact = Impact::Ground;
                    damage = 21.;
                }
            }
            if ms >= SLAM + 220 {
                f.enter(Rest, aim);
            }
        }
        Rest => {
            if ms >= REST {
                f.enter(Seek, aim);
            }
        }
    }
    wf32(&mut e.0, 0x138, f.phase as u8 as f32);
    wf32(&mut e.0, 0x13c, f.ms as f32);
    if damage > 0. {
        strike(world, actors, states, id, tid, aim, damage, impact, out, dirty);
    }
    ec.action = Action::Briar(f);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claws_face_forward() {
        let aim = [0., 1., 0.];
        assert!(claw_hit([0., 3., 0.], aim));
        assert!(!claw_hit([0., -2., 0.], aim));
        assert!(!claw_hit([0., 5., 0.], aim));
    }
}
