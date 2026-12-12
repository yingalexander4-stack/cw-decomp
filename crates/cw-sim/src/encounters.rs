//! Short actions layered over native target acquisition, chase, taming and combat.
//! Only the authoritative simulation runs them. All timings are in milliseconds.
use crate::combat::{CreatureState, add_buff, is_hostile};
use crate::combat_ai::{creature_attack, feeding, max_threat, particle, sound_at};
use crate::path::line_of_sight;
use crate::update::set_flag;
use crate::util::*;
use cw_net::{EntityData, ServerUpdate};
use cw_world::{World, zone::SpawnAi};
use std::collections::{BTreeMap, BTreeSet};

mod practice;
pub use practice::fight;
type Actors = BTreeMap<i64, EntityData>;
type States = BTreeMap<i64, CreatureState>;
type Pos = [i64; 3];
type Dir = [f32; 3];
const WOLF: i32 = 0x1c;
const OGRE: i32 = 0x2e;
const GOBLIN: std::ops::RangeInclusive<i32> = 4..=5;
const GOLD: [f32; 4] = [1., 0.68, 0.08, 1.];
const VIOLET: [f32; 4] = [0.76, 0.22, 1., 1.];
const RED: [f32; 4] = [1., 0.19, 0.05, 1.];

#[derive(Debug, Clone, Default)]
pub struct Encounter {
    pub(crate) practice: bool,
    pub(crate) secondary: bool,
    role: Role,
    action: Action,
    cooldown: i32,
    pulse: i32,
    losses: i32,
    slam_next: bool,
    orbit_ms: i32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Role {
    #[default]
    Unassigned,
    Fighter,
    Drummer,
    Necromancer,
}
#[derive(Debug, Clone, Default)]
enum Action {
    #[default]
    Idle,
    Windup {
        left: i32,
        dir: Dir,
        slam: bool,
    },
    Dash {
        left: i32,
        dir: Dir,
        struck: bool,
    },
    Wave {
        age: i32,
        center: Pos,
        passed: BTreeSet<i64>,
    },
    Recover(i32),
    Flee(i32),
    Raise {
        left: i32,
        body: Box<EntityData>,
    },
}
impl Encounter {
    pub(crate) fn interrupt(&mut self) {
        if matches!(self.action, Action::Raise { .. }) {
            self.action = Action::Recover(450);
            self.cooldown = 4000;
        }
    }
    pub(crate) fn stunned(&mut self) {
        self.interrupt();
        if matches!(self.action, Action::Windup { .. } | Action::Dash { .. }) {
            self.action = Action::Recover(300);
            self.cooldown = 1500;
        }
    }
    pub(crate) fn dash_speed(&self) -> Option<f32> {
        matches!(self.action, Action::Dash { .. }).then_some(24.)
    }
}
fn kind(e: &EntityData) -> i32 {
    i32_at(&e.0, 0x54)
}
fn undead(ty: i32) -> bool {
    matches!(ty, 15..=17 | 0x60)
}
fn ordinary(e: &EntityData) -> bool {
    // 0x1000 also marks regular camp members and dungeon patrols.
    e.0[0x50] == 1 && u16_at(&e.0, 0x6e) & 0x2a00 == 0 && i64_at(&e.0, 0x188) == 0
}
fn living(e: &EntityData) -> bool {
    f32_at(&e.0, 0x15c) > 0.
}
fn feet(e: &EntityData) -> Pos {
    let mut p = pos_of(e);
    p[2] -= fix(f32_at(&e.0, 0x78) * 0.5);
    p
}
// Reserved effect kind in the existing particle packet. A short lifetime keeps
// the current wavefront distinct from the space it has already crossed.
pub const TELEGRAPH: i32 = 0x100;

fn mote(out: &mut ServerUpdate, p: Pos, color: [f32; 4], size: f32) {
    out.particles.push(particle(p, [0.; 3], color, size, 1, TELEGRAPH, 0.));
}
fn circle(out: &mut ServerUpdate, p: Pos, r: f32, n: usize, color: [f32; 4]) {
    for i in 0..n {
        let (y, x) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
        mote(out, add3(p, fix3([x * r, y * r, 0.18])), color, 0.17);
    }
}
fn peers(world: &World, actors: &Actors, states: &States, id: i64, practice: bool, ty: i32) -> Vec<i64> {
    use cw_world::campaign_dungeon::{guard_pack, guardian_room_site};
    let origin = pos_of(&actors[&id]);
    actors
        .iter()
        .filter_map(|(&k, e)| {
            let related = match ty {
                WOLF => kind(e) == WOLF,
                4 | 5 => GOBLIN.contains(&kind(e)),
                _ => undead(kind(e)),
            };
            if k == id
                || !related
                || !ordinary(e)
                || !living(e)
                || len_sq3(diff_blocks(pos_of(e), origin)) > 16. * 16.
                || guard_pack(k) != guard_pack(id)
                || guardian_room_site(k) != guardian_room_site(id)
                || world.guardian_is_sealed(k)
                || states
                    .get(&k)
                    .is_none_or(|s| s.encounter.practice != practice || s.encounter.secondary || s.boss != 0)
                || !line_of_sight(world, origin, pos_of(e), true, 16.)
            {
                return None;
            }
            Some(k)
        })
        .collect()
}

// Elect one specialist on first contact. Death must not immediately promote a replacement.
fn form_group(world: &World, actors: &mut Actors, states: &mut States, id: i64, ec: &mut Encounter, ty: i32) {
    let allies = peers(world, actors, states, id, ec.practice, ty);
    let leader = if GOBLIN.contains(&ty) {
        Role::Drummer
    } else {
        Role::Necromancer
    };
    let support = if allies.is_empty() || allies.iter().any(|k| states[k].encounter.role == leader) {
        None
    } else {
        allies
            .iter()
            .copied()
            .filter(|k| states[k].encounter.role == Role::Unassigned)
            .chain([id])
            .max_by_key(|k| (is_mage(&actors[k]), *k))
    };
    if let Some(k) = support {
        let name = &mut actors.get_mut(&k).unwrap().0[0x1158..0x1168];
        if name[0] == 0 {
            let label: &[u8] = if leader == Role::Drummer {
                b"Drummer"
            } else {
                b"Necromancer"
            };
            name.fill(0);
            name[..label.len()].copy_from_slice(label);
        }
    }
    let role = |k| if Some(k) == support { leader } else { Role::Fighter };
    ec.role = role(id);
    for k in allies {
        let other = &mut states.get_mut(&k).unwrap().encounter;
        if other.role == Role::Unassigned {
            other.role = role(k);
        }
    }
}

fn spawn_extra(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    mut e: EntityData,
    practice: bool,
    secondary: bool,
    target: i64,
) -> i64 {
    let mut id = actors.keys().next().copied().unwrap_or(0).min(0).wrapping_sub(1);
    while actors.contains_key(&id) || id == 0 {
        id = id.wrapping_sub(1);
    }
    // Dynamic ids and -1 spawn references follow the game's summoned-creature convention.
    e.0[0x1a0..0x1ac].fill(0xff);
    let mut st = CreatureState::default();
    st.encounter.practice = practice;
    st.encounter.secondary = secondary;
    st.ai_root = crate::behaviors_more::spawn_ai_behaviors(Some(&SpawnAi::Combat), &e, world.time_of_day);
    if target != 0 {
        st.threat.insert(target, 1.);
    }
    actors.insert(id, e);
    states.insert(id, st);
    world.creature_ids.insert(id);
    id
}

// Copy appearance, equipment and level, never a live mode, stun, buff, inventory or mission id.
fn offspring(parent: &EntityData, small: bool) -> EntityData {
    let mut e = EntityData::constructed();
    for range in [
        0..24,
        0x50..0x58,
        0x68..0x114,
        0x130..0x132,
        0x168..0x184,
        0x198..0x199,
        0x2f0..0x1128,
    ] {
        e.0[range.clone()].copy_from_slice(&parent.0[range]);
    }
    e.0[0x1b0..0x1c8].copy_from_slice(&parent.0[..24]);
    if small {
        for offset in [0x70, 0x74, 0x78, 0x90] {
            wf32(&mut e.0, offset, f32_at(&parent.0, offset) * 0.64);
        }
        wf32(&mut e.0, 0x170, f32_at(&parent.0, 0x170) * 0.5);
    }
    wf32(
        &mut e.0,
        0x168,
        f32_at(&parent.0, 0x168) * if small { 0.28 } else { 0.45 },
    );
    let hp = crate::stats::max_hp(&e);
    wf32(&mut e.0, 0x15c, hp);
    e
}

pub(crate) fn on_death(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    id: i64,
    dead: &EntityData,
    out: &mut ServerUpdate,
) -> bool {
    let Some(st) = states.get(&id) else { return false };
    let practice = st.encounter.practice;
    if st.encounter.secondary {
        return true;
    }
    if world.is_client || !ordinary(dead) || st.boss != 0 {
        return practice;
    }
    let ty = kind(dead);
    let target = max_threat(world, st);
    if (0x25..=0x28).contains(&ty) {
        for sign in [-1., 1.] {
            let mut child = offspring(dead, true);
            set_vec3f(&mut child.0, 0x24, [sign * 5., 0., 4.]);
            spawn_extra(world, actors, states, child, practice, true, target);
        }
        out.particles.push(particle(
            pos_of(dead),
            [0., 0., 3.],
            [0.45, 1., 0.55, 1.],
            0.15,
            12,
            0,
            3.,
        ));
    } else if GOBLIN.contains(&ty) || undead(ty) {
        let allies = peers(world, actors, states, id, practice, ty);
        for k in allies {
            let s = states.get_mut(&k).unwrap();
            let ally = &mut s.encounter;
            if GOBLIN.contains(&ty) {
                ally.losses = (ally.losses + 1).min(3);
                ally.action = Action::Flee(450 + 350 * ally.losses);
            } else if ally.role == Role::Necromancer
                && ally.cooldown == 0
                && matches!(ally.action, Action::Idle)
                && i32_at(&actors[&k].0, 0x11c) <= 0
                && !s.threat.is_empty()
            {
                ally.action = Action::Raise {
                    left: 2400,
                    body: Box::new(offspring(dead, false)),
                };
                out.sounds
                    .push(sound_at(pos_blocks(pos_of(&actors[&k])), 0x24, 0.75, 0.8));
                break;
            }
        }
    }
    practice
}

fn steer(e: &mut EntityData, aim: Dir, accel: Dir) {
    set_flag(e, 4, true);
    set_flag(e, 0x40, true);
    set_vec3f(&mut e.0, 0x150, aim);
    set_accel(e, accel);
}
fn stop(e: &mut EntityData) {
    e.0[0x58] = 0;
    set_accel(e, [0.; 3]);
    e.0[0x24..0x2c].fill(0);
}
fn direction(d: Dir) -> Dir {
    let n = d[0].hypot(d[1]).max(0.001);
    [d[0] / n, d[1] / n, 0.]
}
fn support(world: &World, actors: &Actors, states: &mut States, id: i64, ec: &mut Encounter, out: &mut ServerUpdate) {
    if ec.pulse > 0 {
        return;
    }
    let p = pos_of(&actors[&id]);
    let mut head = p;
    head[2] += fix(f32_at(&actors[&id].0, 0x78) * 0.5 + 0.45);
    let drum = ec.role == Role::Drummer;
    ec.pulse = if drum { 900 } else { 520 };
    circle(out, head, 0.42, 6, if drum { GOLD } else { VIOLET });
    if !drum || matches!(ec.action, Action::Flee(_)) {
        return;
    }
    let mut beat = [0; 24];
    beat[0] = 0xc;
    wi32(&mut beat, 8, 1050);
    w64(&mut beat, 0x10, id);
    for k in peers(world, actors, states, id, ec.practice, 4) {
        let s = states.get_mut(&k).unwrap();
        if s.threat.is_empty() {
            continue;
        }
        // Refresh just this drummer's own native haste buff.
        s.buffs.retain(|b| b[0] != 0xc || i64_at(b, 0x10) != id);
        add_buff(s, &beat);
        out.passives.push(passive_record(id, k, &beat));
        mote(out, pos_of(&actors[&k]), GOLD, 0.23);
    }
    out.sounds.push(sound_at(pos_blocks(p), 0x07, 0.55, 0.5));
    circle(out, feet(&actors[&id]), 1.2, 8, GOLD);
}

// Use the same defence, armour, death and hit effects as normal melee attacks.
#[allow(clippy::too_many_arguments)]
fn strike(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    id: i64,
    k: i64,
    dir: Dir,
    power: f32,
    out: &mut ServerUpdate,
    dirty: &mut BTreeSet<(i32, i32)>,
) {
    let target = &actors[&k];
    if i32_at(&target.0, 0x118) != 0 || !line_of_sight(world, pos_of(&actors[&id]), pos_of(target), true, 18.) {
        return;
    }
    let dmg = power * level_pow(&actors[&id]) * 2f32.powf(f32::from(actors[&id].0[0x198]) * 0.25);
    creature_attack(
        world,
        actors,
        states,
        k,
        Some(id),
        dmg,
        false,
        false,
        0.,
        0,
        dir.map(|v| v * power * 0.45),
        out,
        dirty,
        false,
        false,
        0,
        0,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn act(
    world: &mut World,
    actors: &mut Actors,
    states: &mut States,
    id: i64,
    dt: i32,
    out: &mut ServerUpdate,
    dirty: &mut BTreeSet<(i32, i32)>,
) -> bool {
    let me = &actors[&id];
    let ty = kind(me);
    if !matches!(ty, WOLF | OGRE | 4 | 5) && !undead(ty) {
        return false;
    }
    if !ordinary(me) || states[&id].boss != 0 || states[&id].encounter.secondary {
        return false;
    }
    let tid = max_threat(world, &states[&id]);
    let Some(target) = actors
        .get(&tid)
        .filter(|e| tid != 0 && living(e) && is_hostile(me, e) && !feeding(e, me) && !has_buff(&states[&id], 8))
    else {
        let ec = &mut states.get_mut(&id).unwrap().encounter;
        ec.action = Action::Idle;
        ec.losses = 0;
        ec.orbit_ms = 0;
        return false;
    };
    let dt = dt.min(100);
    let p = pos_of(me);
    let t = pos_of(target);
    let d = diff_blocks(t, p);
    let dir = direction(d);
    let range = d[0].hypot(d[1]);
    let ground = feet(me);
    let rolling = i32_at(&me.0, 0x118) != 0;
    // Nested hit and aggro callbacks must still see the practice flag.
    let slot = &mut states.get_mut(&id).unwrap().encounter;
    let placeholder = Encounter {
        practice: slot.practice,
        ..Default::default()
    };
    let mut ec = std::mem::replace(slot, placeholder);
    ec.cooldown = (ec.cooldown - dt).max(0);
    ec.pulse = (ec.pulse - dt).max(0);
    if GOBLIN.contains(&ty) || undead(ty) {
        if ec.role == Role::Unassigned {
            form_group(world, actors, states, id, &mut ec, ty);
        }
        if matches!(ec.role, Role::Drummer | Role::Necromancer) {
            support(world, actors, states, id, &mut ec, out);
        }
    }
    let mut handled = true;
    let wolf = ty == WOLF;
    match std::mem::take(&mut ec.action) {
        Action::Idle => {
            handled = false;
            if (wolf || ty == OGRE)
                && range <= 16.
                && d[2].abs() < 4.
                && line_of_sight(world, p, t, true, 18.)
                && !rolling
            {
                let mut ready = ec.cooldown == 0;
                if wolf {
                    ec.orbit_ms = ec.orbit_ms.saturating_add(dt);
                    let pack = peers(world, actors, states, id, ec.practice, WOLF);
                    ready &= range < 7.5
                        && ec.orbit_ms >= 700
                        && !pack.iter().any(|k| {
                            let st = &states[k];
                            st.threat.contains_key(&tid)
                                && matches!(
                                    st.encounter.action,
                                    Action::Windup { .. } | Action::Dash { .. } | Action::Recover(_)
                                )
                        });
                    if !ready && range <= 10. {
                        // Tangential steering, with separation to keep a pack from stacking.
                        let radial = ((range - 5.) * 20.).clamp(-60., 60.);
                        let mut accel = [dir[0] * radial - dir[1] * 32., dir[1] * radial + dir[0] * 32., 0.];
                        for k in pack {
                            let away = diff_blocks(p, pos_of(&actors[&k]));
                            let push = (3. - length3(away)).max(0.) * 35.;
                            for j in 0..2 {
                                accel[j] += direction(away)[j] * push;
                            }
                        }
                        steer(actors.get_mut(&id).unwrap(), d, accel);
                        handled = true;
                    }
                }
                if ready {
                    let slam = !wolf && (range < 4. || (ec.slam_next && range <= 10.));
                    let left = if wolf {
                        360
                    } else if slam {
                        1050
                    } else {
                        850
                    };
                    let e = actors.get_mut(&id).unwrap();
                    stop(e);
                    steer(e, dir, [0.; 3]);
                    ec.action = Action::Windup { left, dir, slam };
                    ec.pulse = 0;
                    out.sounds
                        .push(sound_at(pos_blocks(p), if wolf { 0x0f } else { 0x11 }, 0.7, 0.8));
                    handled = true;
                }
            }
        }
        Action::Windup { left, dir, slam } => {
            let e = actors.get_mut(&id).unwrap();
            stop(e);
            steer(e, dir, [0.; 3]);
            if ec.pulse == 0 {
                ec.pulse = 140;
                if slam {
                    circle(out, ground, 1.5 + left as f32 * 0.002, 14, GOLD);
                } else {
                    for i in 1..=if wolf { 4 } else { 9 } {
                        mote(
                            out,
                            add3(ground, fix3([dir[0] * i as f32 * 1.4, dir[1] * i as f32 * 1.4, 0.25])),
                            RED,
                            0.16,
                        );
                    }
                }
            }
            if left > dt {
                ec.action = Action::Windup {
                    left: left - dt,
                    dir,
                    slam,
                };
            } else if slam {
                out.sounds.push(sound_at(pos_blocks(p), 0x0c, 0.85, 1.));
                ec.action = Action::Wave {
                    age: 0,
                    center: ground,
                    passed: BTreeSet::new(),
                };
                ec.slam_next = false;
                ec.pulse = 0;
            } else {
                ec.action = Action::Dash {
                    left: if wolf { 380 } else { 760 },
                    dir,
                    struck: false,
                };
                ec.slam_next = true;
            }
        }
        Action::Dash { left, dir, mut struck } => {
            let wall = states[&id].wall_normal;
            let crash = wall[0] * dir[0] + wall[1] * dir[1] < -0.4;
            if !struck && !crash && range < if wolf { 1.9 } else { 2.6 } && d[2].abs() < 3. {
                struck = true;
                strike(
                    world,
                    actors,
                    states,
                    id,
                    tid,
                    dir,
                    if wolf { 10. } else { 21. },
                    out,
                    dirty,
                );
            }
            let e = actors.get_mut(&id).unwrap();
            if crash || left <= dt || (wolf && struck) {
                stop(e);
                if crash && !wolf {
                    wi32(&mut e.0, 0x11c, 1800);
                    out.sounds.push(sound_at(pos_blocks(p), 0x0d, 0.7, 1.));
                    circle(out, p, 1.3, 12, GOLD);
                }
                ec.action = Action::Recover(if wolf { 520 } else { 650 });
                ec.cooldown = if wolf { 3200 } else { 2450 };
            } else {
                steer(e, dir, dir.map(|v| v * 65.));
                wf32(&mut e.0, 0x24, dir[0] * 24.);
                wf32(&mut e.0, 0x28, dir[1] * 24.);
                ec.action = Action::Dash {
                    left: left - dt,
                    dir,
                    struck,
                };
            }
        }
        Action::Recover(left) => {
            let e = actors.get_mut(&id).unwrap();
            if wolf {
                steer(e, d, dir.map(|v| -60. * v));
            } else {
                stop(e);
            }
            if left > dt {
                ec.action = Action::Recover(left - dt);
            }
        }
        Action::Wave {
            age,
            center,
            mut passed,
        } => {
            let r = (age + dt) as f32 * 0.014;
            if ec.pulse == 0 {
                circle(out, center, r, ((r * 3.) as usize).max(10), GOLD);
                ec.pulse = 70;
            }
            let hits: Vec<_> = actors
                .iter()
                .filter_map(|(&k, e)| {
                    if k == id
                        || !living(e)
                        || !is_hostile(&actors[&id], e)
                        || passed.contains(&k)
                        || (ec.practice && !matches!(e.0[0x50], 0 | 5))
                    {
                        return None;
                    }
                    let delta = diff_blocks(feet(e), center);
                    let dist = delta[0].hypot(delta[1]);
                    if dist > r + 0.55 || dist < (age as f32 * 0.014 - 0.75) {
                        return None;
                    }
                    passed.insert(k);
                    (delta[2].abs() < 1.6 && u32_at(&e.0, 0x4c) & 1 != 0).then_some((k, direction(delta)))
                })
                .collect();
            for (k, away) in hits {
                strike(world, actors, states, id, k, away, 18., out, dirty);
            }
            if r < 11. {
                ec.action = Action::Wave {
                    age: age + dt,
                    center,
                    passed,
                };
            } else {
                ec.action = Action::Recover(600);
                ec.cooldown = 2350;
            }
        }
        Action::Flee(left) => {
            let e = actors.get_mut(&id).unwrap();
            if range < 12. {
                steer(e, d, dir.map(|v| -60. * v));
                if left > dt {
                    ec.action = Action::Flee(left - dt);
                }
            } else {
                handled = false;
            }
        }
        Action::Raise { left, body } => {
            let point = pos_of(&body);
            let e = actors.get_mut(&id).unwrap();
            stop(e);
            steer(e, diff_blocks(point, p), [0.; 3]);
            if !line_of_sight(world, p, point, true, 18.) {
                ec.cooldown = 4000;
            } else if left <= dt {
                spawn_extra(world, actors, states, *body, ec.practice, true, tid);
                circle(out, point, 1., 12, VIOLET);
                ec.cooldown = 7500;
            } else {
                if left / 120 != (left - dt) / 120 {
                    circle(out, feet(&body), 0.95, 8, VIOLET);
                    mote(
                        out,
                        add3(p, fix3(diff_blocks(point, p).map(|v| v * (1. - left as f32 / 2400.)))),
                        VIOLET,
                        0.25,
                    );
                }
                ec.action = Action::Raise { left: left - dt, body };
            }
        }
    }
    let st = states.get_mut(&id).unwrap();
    st.encounter = ec;
    if handled && !st.path_empty() {
        st.clear_path();
    }
    handled
}

#[cfg(test)]
mod tests;
