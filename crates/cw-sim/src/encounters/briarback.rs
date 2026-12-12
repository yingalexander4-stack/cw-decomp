//! A seed remembers its landing spot. The player controls the return lanes by
//! deciding where to stand during the lob and where to lead the crab afterwards.
use super::*;

const AMBER: [f32; 4] = [1., 0.64, 0.07, 1.];
const GREEN: [f32; 4] = [0.45, 1., 0.12, 1.];
const SEED_RADIUS: f32 = 1.45;
const REACH: f32 = 4.5;
const INNER: f32 = 3.1;
const OUTER: f32 = 7.;
pub const RELEASE: i32 = 540;
pub const LAND: i32 = 1480;
pub const FIRST: i32 = 640;
pub const SECOND: i32 = 940;
pub const PULL: i32 = 1120;
pub const RETURN: i32 = 880;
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
    Recall,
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
        5 => Recall,
        6 => Thump,
        7 => Rest,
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
    pulled_hit: bool,
}
impl Fight {
    fn enter(&mut self, phase: Phase, aim: Dir) {
        self.phase = phase;
        self.aim = aim;
        self.ms = 0;
        self.pulled_hit = false;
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
fn plant(world: &World, source: Pos, target: Pos, dir: Dir) -> Vec<Pos> {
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
fn thump_hit(delta: Dir) -> bool {
    (INNER..=OUTER).contains(&horizontal(delta)) && delta[2].abs() < 1.1
}
// Swept collision avoids gaps when the server takes a longer tick.
fn crosses(a: Pos, b: Pos, player: Pos) -> bool {
    let d = diff_blocks(b, a);
    let v = diff_blocks(player, a);
    let t = ((v[0] * d[0] + v[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(0.0001)).clamp(0., 1.);
    let diff = diff_blocks(player, between(a, b, t));
    horizontal(diff) < 0.95 && diff[2].abs() < 1.05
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
    let e = actors.get_mut(&id).unwrap();
    if f.phase != Scuttle {
        stop(e);
    }
    steer(e, f.aim, [0.; 3]);
    if pulse && matches!(f.phase, Scuttle | Left | Right) {
        for &seed in &f.seeds {
            mote(out, above(seed, 0.32), AMBER, 0.4);
            mote(out, above(seed, 0.62), GREEN, 0.2);
        }
    }
    match f.phase {
        Seek => {
            f.seeds = plant(world, p, player, aim);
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
                        damage = 13.;
                    }
                    burst(out, seed, GREEN);
                }
            }
            if ms >= LAND + 240 {
                f.enter(Scuttle, aim);
            }
        }
        Scuttle => {
            if visible && range < 3.7 && ms >= 280 {
                f.enter(Left, aim);
            } else if ms >= 2300 || !visible {
                f.enter(Recall, aim);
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
                    f.enter(Recall, aim);
                }
            }
        }
        Recall => {
            if before == 0 {
                f.seeds
                    .retain(|&s| line_of_sight(world, above(s, 0.55), above(base, 0.55), true, 23.));
            }
            let progress = |age: i32| ((age - PULL) as f32 / RETURN as f32).clamp(0., 1.);
            for &seed in &f.seeds {
                if pulse && ms < PULL {
                    mote(out, above(seed, 0.35), AMBER, 0.44);
                    let n = (length3(diff_blocks(seed, base)) / 0.85).ceil() as usize;
                    for i in 1..n {
                        mote(out, above(between(seed, base, i as f32 / n as f32), 0.2), GREEN, 0.15);
                    }
                }
                if ms >= PULL {
                    let a = between(seed, base, progress(before));
                    let b = between(seed, base, progress(ms));
                    mote(out, above(b, 0.35), GREEN, 0.5);
                    mote(out, above(b, 0.73), AMBER, 0.24);
                    if !f.pulled_hit && crosses(a, b, player) {
                        f.pulled_hit = true;
                        damage = 15.;
                    }
                }
            }
            if ms >= PULL + RETURN {
                f.seeds.clear();
                f.enter(if range <= OUTER + 1. && visible { Thump } else { Rest }, aim);
            }
        }
        Thump => {
            if ms < SLAM && pulse {
                circle(out, base, INNER, 20, AMBER);
                circle(out, base, OUTER, 32, AMBER);
                circle(out, base, INNER + (OUTER - INNER) * ms as f32 / SLAM as f32, 18, AMBER);
            }
            if before < SLAM && ms >= SLAM {
                out.sounds.push(sound_at(pos_blocks(p), 0x0c, 0.68, 1.));
                for j in 0..20 {
                    let v = rotate_z(j as f32 * 18., [0., 5., 0.]);
                    let at = add3(base, fix3(v));
                    out.particles.push(particle(at, [0., 0., 6.], AMBER, 0.22, 4, 0, 1.5));
                }
                if thump_hit(delta) {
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
        strike(world, actors, states, id, tid, aim, damage, false, out, dirty);
    }
    ec.action = Action::Briar(f);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claws_face_forward_while_thump_leaves_a_safe_centre() {
        let aim = [0., 1., 0.];
        assert!(claw_hit([0., 3., 0.], aim));
        assert!(!claw_hit([0., -2., 0.], aim));
        assert!(!claw_hit([0., 5., 0.], aim));
        assert!(thump_hit([0., -5., 0.]));
        assert!(!thump_hit([0., 2., 0.]));
        assert!(!thump_hit([0., 8., 0.]));
        assert!(!thump_hit([0., 5., 2.]));
    }
    #[test]
    fn recall_hits_along_the_whole_segment_but_not_beside_or_above_it() {
        let a = fix3([0., 2., 0.]);
        let b = fix3([4., 2., 0.]);
        assert!(crosses(a, b, fix3([2., 2., 0.])));
        assert!(!crosses(a, b, fix3([2., 3.5, 0.])));
        assert!(!crosses(a, b, fix3([2., 2., 1.5])));
    }
}
