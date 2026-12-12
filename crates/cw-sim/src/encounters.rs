//! Short actions layered over native target acquisition, chase, taming and combat.
//! Only the authoritative simulation runs them. All timings are in milliseconds.
use crate::combat::{CreatureState, is_hostile};
use crate::combat_ai::{creature_attack, feeding, max_threat, particle, sound_at};
use crate::path::line_of_sight;
use crate::update::set_flag;
use crate::util::*;
use cw_net::{EntityData, ServerUpdate};
use cw_world::{World, zone::SpawnAi};
use std::collections::{BTreeMap, BTreeSet};

pub mod briarback;
pub mod duels;
use cw_world::challengers::{BELLWARDEN, CINDERHORN, GLASSWING, MIREGULP};
mod ogre;
use cw_world::briarback::ENTITY as BRIARBACK;
mod practice;
mod undead_ai;
pub use practice::fight;
type Actors = BTreeMap<i64, EntityData>;
type States = BTreeMap<i64, CreatureState>;
type Pos = [i64; 3];
type Dir = [f32; 3];
const WOLF: i32 = 0x1c;
const OGRE: i32 = 0x2e;
const RAISE_COOLDOWN: i32 = 12000;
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
    pub(crate) grace_ms: i32,
    master: Option<i64>,
    charge_goal: f32,
    approach_ms: i32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Role {
    #[default]
    Unassigned,
    Fighter,
    Necromancer,
}
#[derive(Debug, Clone, Default)]
enum Action {
    #[default]
    Idle,
    Windup {
        left: i32,
        dir: Dir,
    },
    Dash {
        left: i32,
        dir: Dir,
    },
    Hex {
        left: i32,
        point: Pos,
        victim: i64,
    },
    Recover(i32),
    Raise(i32),
    Briar(Box<briarback::Fight>),
    Duel(Box<duels::Fight>),
}
impl Encounter {
    pub(crate) fn interrupt(&mut self) {
        if let Action::Duel(f) = &mut self.action {
            f.interrupt();
        }
        if matches!(self.action, Action::Raise(_)) {
            self.action = Action::Recover(450);
            self.cooldown = RAISE_COOLDOWN;
        }
    }
    pub(crate) fn stunned(&mut self) {
        self.interrupt();
        if matches!(&self.action,Action::Duel(f) if f.dazed()) {
            return;
        }
        if matches!(self.action, Action::Hex { .. } | Action::Briar(_) | Action::Duel(_)) {
            self.action = Action::Idle;
        }
        self.charge_goal = 0.;
        if matches!(self.action, Action::Windup { .. } | Action::Dash { .. }) {
            self.action = Action::Recover(300);
            self.cooldown = 1500;
        }
    }
    pub(crate) fn dash_speed(&self) -> Option<f32> {
        match &self.action {
            Action::Dash { .. } => Some(24.),
            Action::Briar(f) if f.locked.is_some() => Some(18.),
            Action::Duel(f) => f.speed_cap(),
            _ => None,
        }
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
// Short-lived markers for the wolf lunge and spell circles.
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
fn offspring(parent: &EntityData) -> EntityData {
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
    for offset in [0x70, 0x74, 0x78, 0x90] {
        wf32(&mut e.0, offset, f32_at(&parent.0, offset) * 0.64);
    }
    wf32(&mut e.0, 0x170, f32_at(&parent.0, 0x170) * 0.5);
    wf32(&mut e.0, 0x168, f32_at(&parent.0, 0x168) * 0.28);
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
            let mut child = offspring(dead);
            set_vec3f(&mut child.0, 0x24, [sign * 5., 0., 4.]);
            let child_id = spawn_extra(world, actors, states, child, practice, true, target);
            states.get_mut(&child_id).unwrap().encounter.grace_ms = 600;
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
// A close follow-up commits at the start of its wind-up. Pursue through normal
// collision so the attacker stays with a strafing or retreating target.
fn pursue(e: &mut EntityData, aim: Dir, distance: f32, stop_at: f32) {
    steer(e, aim, [0.; 3]);
    let speed = ((distance - stop_at) * 12.).clamp(0., 18.);
    wf32(&mut e.0, 0x24, aim[0] * speed);
    wf32(&mut e.0, 0x28, aim[1] * speed);
}

#[derive(Clone, Copy, PartialEq)]
enum Impact {
    Physical,
    RollOnly,
    Magic,
    Ground,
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
    impact: Impact,
    out: &mut ServerUpdate,
    dirty: &mut BTreeSet<(i32, i32)>,
) {
    let target = &actors[&k];
    let avoids = match impact {
        Impact::Ground => u32_at(&target.0, 0x4c) & 1 == 0,
        _ => i32_at(&target.0, 0x118) != 0,
    };
    if avoids || !line_of_sight(world, pos_of(&actors[&id]), pos_of(target), true, 18.) {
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
        impact == Impact::Magic,
        0,
        0,
        // Slams and locked melee have their own sounds and bypass frontal guard.
        matches!(impact, Impact::Physical | Impact::Magic),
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
    if !matches!(ty, WOLF | OGRE | BRIARBACK | CINDERHORN..=BELLWARDEN) && !undead(ty) {
        return false;
    }
    if !ordinary(me) || states[&id].boss != 0 || states[&id].encounter.secondary {
        return false;
    }
    // A threat change must never transfer a committed hit to a bystander.
    let locked = match &states[&id].encounter.action {
        Action::Briar(f) => f.locked,
        Action::Duel(f) => f.locked,
        _ => None,
    };
    let tid = locked.unwrap_or_else(|| max_threat(world, &states[&id]));
    let Some(target) = actors
        .get(&tid)
        .filter(|e| tid != 0 && living(e) && is_hostile(me, e) && !feeding(e, me) && !has_buff(&states[&id], 8))
    else {
        let ec = &mut states.get_mut(&id).unwrap().encounter;
        if matches!(ty, BRIARBACK..=BELLWARDEN) {
            briarback::clear_motion(actors.get_mut(&id).unwrap());
        }
        ec.interrupt();
        if ec.charge_goal > 0. || ec.role == Role::Necromancer {
            let e = actors.get_mut(&id).unwrap();
            if e.0[0x58] == 0x3b {
                e.0[0x58] = 0;
            }
            wf32(&mut e.0, 0x134, 0.);
            ec.charge_goal = 0.;
        }
        ec.action = Action::Idle;
        ec.approach_ms = 0;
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
    if undead(ty) && states[&id].encounter.role == Role::Unassigned {
        undead_ai::form_group(world, actors, states, id, tid);
    }
    let pack = if ty == WOLF {
        let pack = peers(world, actors, states, id, states[&id].encounter.practice, WOLF);
        if pack.is_empty() {
            // Give the last wolf back to normal AI even mid-lunge.
            let ec = &mut states.get_mut(&id).unwrap().encounter;
            if matches!(ec.action, Action::Dash { .. }) {
                stop(actors.get_mut(&id).unwrap());
            }
            ec.action = Action::Idle;
            ec.cooldown = 0;
            ec.approach_ms = 0;
            return false;
        }
        pack
    } else {
        Vec::new()
    };
    // Nested hit and aggro callbacks must still see the practice flag.
    let slot = &mut states.get_mut(&id).unwrap().encounter;
    let placeholder = Encounter {
        practice: slot.practice,
        ..Default::default()
    };
    let mut ec = std::mem::replace(slot, placeholder);
    ec.cooldown = (ec.cooldown - dt).max(0);
    ec.pulse = (ec.pulse - dt).max(0);
    let consumed = match ty {
        CINDERHORN..=BELLWARDEN => Some(duels::act(world, actors, states, id, tid, &mut ec, dt, out, dirty)),
        BRIARBACK => Some(briarback::act(world, actors, states, id, tid, &mut ec, dt, out, dirty)),
        OGRE => Some(ogre::act(world, actors, states, id, &mut ec, d, range, dt)),
        _ if ec.role == Role::Necromancer => {
            Some(undead_ai::cast(world, actors, states, id, tid, &mut ec, dt, out, dirty))
        }
        WOLF => None,
        _ => Some(false),
    };
    let handled = consumed.unwrap_or_else(|| {
        let mut handled = true;

        match std::mem::take(&mut ec.action) {
            Action::Idle => {
                handled = false;
                if range <= 16. && d[2].abs() < 4. && line_of_sight(world, p, t, true, 18.) && !rolling {
                    let mut ready = ec.cooldown == 0;
                    {
                        ec.approach_ms = ec.approach_ms.saturating_add(dt);
                        ready &= range < 7.5
                            && ec.approach_ms >= 700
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
                        let e = actors.get_mut(&id).unwrap();
                        stop(e);
                        steer(e, dir, [0.; 3]);
                        ec.action = Action::Windup { left: 360, dir };
                        ec.pulse = 0;
                        out.sounds.push(sound_at(pos_blocks(p), 0x0f, 0.7, 0.8));
                        handled = true;
                    }
                }
            }
            Action::Windup { left, dir } => {
                let e = actors.get_mut(&id).unwrap();
                stop(e);
                steer(e, dir, [0.; 3]);
                if ec.pulse == 0 {
                    ec.pulse = 140;
                    for i in 1..=4 {
                        mote(
                            out,
                            add3(ground, fix3([dir[0] * i as f32 * 1.4, dir[1] * i as f32 * 1.4, 0.25])),
                            RED,
                            0.16,
                        );
                    }
                }
                ec.action = if left > dt {
                    Action::Windup { left: left - dt, dir }
                } else {
                    Action::Dash { left: 380, dir }
                };
            }
            Action::Dash { left, dir } => {
                let wall = states[&id].wall_normal;
                let crash = wall[0] * dir[0] + wall[1] * dir[1] < -0.4;
                let struck = !crash && range < 1.9 && d[2].abs() < 3.;
                if struck {
                    strike(world, actors, states, id, tid, dir, 10., Impact::Physical, out, dirty);
                }
                let e = actors.get_mut(&id).unwrap();
                if crash || left <= dt || struck {
                    stop(e);
                    ec.action = Action::Recover(520);
                    ec.cooldown = 3200;
                } else {
                    steer(e, dir, dir.map(|v| v * 65.));
                    wf32(&mut e.0, 0x24, dir[0] * 24.);
                    wf32(&mut e.0, 0x28, dir[1] * 24.);
                    ec.action = Action::Dash { left: left - dt, dir };
                }
            }
            Action::Recover(left) => {
                let e = actors.get_mut(&id).unwrap();
                steer(e, d, dir.map(|v| -60. * v));
                if left > dt {
                    ec.action = Action::Recover(left - dt);
                }
            }
            Action::Raise(_) | Action::Hex { .. } | Action::Briar(_) | Action::Duel(_) => {
                unreachable!("only wolves reach this branch")
            }
        }
        handled
    });
    let st = states.get_mut(&id).unwrap();
    st.encounter = ec;
    if handled && !st.path_empty() {
        st.clear_path();
    }
    handled
}

#[cfg(test)]
mod tests;
