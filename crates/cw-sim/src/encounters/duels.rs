//! Shared clock and collision helpers for four single-opponent practice fights.
//! Every wind-up snapshots the player's position. Only explicit transitions re-aim.
use super::*;
const FIRE: [f32; 4] = [1., 0.36, 0.04, 1.];
const ICE: [f32; 4] = [0.18, 0.9, 1., 1.];
const LILAC: [f32; 4] = [0.8, 0.43, 1., 1.];
const LIME: [f32; 4] = [0.6, 1., 0.08, 1.];
const GOLD: [f32; 4] = [1., 0.79, 0.14, 1.];
const PINK: [f32; 4] = [1., 0.32, 0.44, 1.];

pub const CHARGE: i32 = 1050;
pub const KICK: i32 = 720;
pub const IGNITE: i32 = 1060;
pub const FAN: i32 = 760;
pub const WINGS: i32 = 1210;
pub const DIVE: i32 = 840;
pub const LICK: i32 = 850;
pub const BITE: i32 = 680;
pub const SPIT: i32 = 1200;
pub const LEAP: i32 = 700;
pub const PUNCH: i32 = 920;
pub const RING: i32 = 840;
pub const ECHO: i32 = 1400;
pub const CRUSH: i32 = 1120;

// The first three unused replicated floats are the pose, its clock and reach.
#[repr(u8)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Move {
    #[default]
    Seek,
    Rest,
    Paw,
    Rush,
    Buck,
    Butt,
    Blaze,
    Dazed,
    Fan,
    Curtains,
    Fold,
    Dive,
    Flutter,
    Tongue,
    Snap,
    Spit,
    Crouch,
    Jump,
    Left,
    Right,
    Chime,
    Channel,
    Echo,
    Crush,
}
use Move::*;
const MOVES: &[Move] = &[
    Seek, Rest, Paw, Rush, Buck, Butt, Blaze, Dazed, Fan, Curtains, Fold, Dive, Flutter, Tongue, Snap, Spit, Crouch,
    Jump, Left, Right, Chime, Channel, Echo, Crush,
];
pub fn motion(e: &EntityData) -> (Move, i32, f32) {
    if !living(e) || i32_at(&e.0, 0x11c) > 0 {
        return (Dazed, 400, 0.);
    }
    (
        MOVES.get(f32_at(&e.0, 0x138) as usize).copied().unwrap_or(Seek),
        f32_at(&e.0, 0x13c) as i32,
        f32_at(&e.0, 0x140),
    )
}
#[derive(Debug, Clone, Default)]
pub(super) struct Fight {
    step: Move,
    ms: i32,
    aim: Dir,
    mark: Pos,
    start: Pos,
    reach: f32,
    spent: bool,
}
impl Fight {
    pub(super) fn interrupt(&mut self) {
        if self.step == Channel {
            self.enter(Dazed);
        }
    }
    pub(super) fn dazed(&self) -> bool {
        self.step == Dazed
    }
    pub(super) fn speed_cap(&self) -> Option<f32> {
        match self.step {
            Rush | Dive | Jump => Some(24.),
            _ => None,
        }
    }
    fn enter(&mut self, step: Move) {
        self.step = step;
        self.ms = 0;
        self.spent = false;
    }
    fn lock(&mut self, step: Move, c: &Frame) {
        if !c.visible && !matches!(step, Rest | Channel | Crush) {
            self.enter(Seek);
            return;
        }
        self.enter(step);
        self.aim = c.dir;
        self.mark = c.target;
        self.reach = if step == Tongue {
            (c.range + 0.8).min(12.)
        } else {
            c.range.min(16.)
        };
        self.start = c.base;
    }
}
struct Frame<'a, 'b> {
    e: &'a mut EntityData,
    out: &'b mut ServerUpdate,
    base: Pos,
    target: Pos,
    dir: Dir,
    range: f32,
    wall: Dir,
    grounded: bool,
    visible: bool,
    pulse: bool,
    prev: i32,
    ms: i32,
    damage: f32,
    force: Dir,
    impact: Impact,
}
fn flat(d: Dir) -> f32 {
    d[0].hypot(d[1])
}
fn dot(a: Dir, b: Dir) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn point(p: Pos, dir: Dir, r: f32, h: f32) -> Pos {
    add3(p, fix3([dir[0] * r, dir[1] * r, h]))
}
fn line(out: &mut ServerUpdate, p: Pos, d: Dir, len: f32, color: [f32; 4]) {
    for i in 1..=(len / 0.75) as i32 {
        mote(out, point(p, d, i as f32 * 0.75, 0.21), color, 0.17);
    }
}
fn near(a: Pos, b: Pos, r: f32) -> bool {
    let d = diff_blocks(a, b);
    flat(d) <= r && d[2].abs() < 2.1
}
impl Frame<'_, '_> {
    fn crosses(&self, ms: i32) -> bool {
        self.prev < ms && self.ms >= ms
    }
    fn hit(&mut self, power: f32) {
        self.damage = power;
    }
    fn once(&mut self, f: &mut Fight, power: f32) {
        if !f.spent {
            f.spent = true;
            self.hit(power);
        }
    }
    fn sound(&mut self, id: u32, pitch: f32) {
        self.out.sounds.push(sound_at(pos_blocks(self.base), id, pitch, 0.85));
    }
    fn flash(&mut self, at: Pos, color: [f32; 4]) {
        self.out
            .particles
            .push(particle(at, [0., 0., 4.], color, 0.22, 18, 0, 3.5));
    }
    fn drive(&mut self, dir: Dir, speed: f32) {
        steer(self.e, dir, dir.map(|v| v * 38.));
        wf32(&mut self.e.0, 0x24, dir[0] * speed);
        wf32(&mut self.e.0, 0x28, dir[1] * speed);
    }
    fn circle(&mut self, at: Pos, r: f32, color: [f32; 4]) {
        if self.pulse {
            circle(self.out, at, r, (r * 5.).clamp(12., 40.) as usize, color);
        }
    }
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
        Action::Duel(f) => f,
        _ => Box::default(),
    };
    let base = feet(&actors[&id]);
    let target = feet(&actors[&tid]);
    let delta = diff_blocks(target, base);
    let range = flat(delta);
    let visible = range < 16. && line_of_sight(world, pos_of(&actors[&id]), pos_of(&actors[&tid]), true, 18.);
    let e = actors.get_mut(&id).unwrap();
    if f.step == Seek && !visible {
        briarback::clear_motion(e);
        return false;
    }
    let pulse = ec.pulse == 0;
    if pulse {
        ec.pulse = 100;
    }
    let dir = if range > 0.01 {
        direction(delta)
    } else {
        rotate_z(f32_at(&e.0, 0x20), [0., 1., 0.])
    };
    let ty = kind(e);
    let prev = f.ms;
    f.ms += dt;
    let mut c = Frame {
        base,
        target,
        dir,
        range,
        wall: states[&id].wall_normal,
        grounded: u32_at(&e.0, 0x4c) & 1 != 0,
        e,
        out,
        visible,
        pulse,
        prev,
        ms: f.ms,
        damage: 0.,
        force: dir,
        impact: Impact::Physical,
    };
    stop(c.e);
    steer(c.e, f.aim, [0.; 3]);
    match f.step {
        Seek => {
            f.lock(
                match ty {
                    CINDERHORN => Paw,
                    GLASSWING => Fan,
                    MIREGULP => Tongue,
                    _ => Left,
                },
                &c,
            );
            steer(c.e, dir, [0.; 3]);
        }
        Rest | Dazed => {
            let dazed = f.step == Dazed;
            if dazed && pulse {
                circle(c.out, point(base, dir, 0., f32_at(&c.e.0, 0x78)), 0.6, 6, GOLD);
            }
            if f.ms >= if dazed { 2300 } else { 1360 } {
                f.enter(Seek);
            }
        }
        _ => match ty {
            CINDERHORN => ram(&mut f, &mut c),
            GLASSWING => moth(&mut f, &mut c),
            MIREGULP => frog(&mut f, &mut c),
            BELLWARDEN => warden(&mut f, &mut c),
            _ => unreachable!(),
        },
    }
    if f.ms == 0 {
        ec.pulse = 0;
    }
    set_vec3f(&mut c.e.0, 0x138, [f.step as u8 as f32, f.ms as f32, f.reach]);
    let Frame {
        force,
        damage,
        impact,
        out,
        ..
    } = c;
    if damage > 0. {
        strike(world, actors, states, id, tid, force, damage, impact, out, dirty);
    }
    ec.action = Action::Duel(f);
    true
}

// Draw the ram into terrain or move off the scorched trail before it ignites.
fn ram(f: &mut Fight, c: &mut Frame) {
    let ms = f.ms;
    match f.step {
        Paw => {
            if c.pulse {
                line(c.out, c.base, f.aim, (f.reach + 3.).min(16.), FIRE);
                c.flash(point(c.base, f.aim, 1., 0.1), FIRE);
            }
            if ms >= CHARGE {
                f.enter(Rush);
                c.sound(0x11, 0.75);
            }
        }
        Rush => {
            let run = flat(diff_blocks(c.base, f.start));
            if dot(c.wall, f.aim) < -0.35 || (ms > 300 && run < 0.9) {
                c.flash(c.base, GOLD);
                c.sound(0x0c, 0.65);
                f.enter(Dazed);
                return;
            }
            if near(c.target, c.base, 2.) {
                c.once(f, 18.);
                c.force = f.aim;
            }
            if run >= (f.reach + 2.9).min(16.) || ms >= 1040 {
                f.enter(if dot(f.aim, c.dir) < 0. { Buck } else { Butt });
            } else {
                c.drive(f.aim, 19.);
                if c.pulse {
                    c.flash(c.base, FIRE);
                }
            }
        }
        Buck | Butt => {
            let rear = f.step == Buck;
            let d = if rear { f.aim.map(|v| -v) } else { f.aim };
            if c.pulse && ms < KICK {
                for a in -4..=4 {
                    mote(c.out, point(c.base, rotate_z(a as f32 * 15., d), 4.1, 0.3), RED, 0.2);
                }
            }
            if c.crosses(KICK) {
                c.sound(0x0f, 0.9);
                if near(c.base, c.target, 4.1) && dot(c.dir, d) > 0.49 {
                    c.hit(if rear { 14. } else { 17. });
                }
            }
            if ms > KICK + 220 {
                f.enter(Blaze);
            }
        }
        Blaze => {
            let path = diff_blocks(c.base, f.start);
            let d = direction(path);
            let len = flat(path);
            if c.pulse && ms < IGNITE {
                line(c.out, f.start, d, len, FIRE);
            }
            if c.crosses(IGNITE) {
                for j in 0..=len as usize {
                    c.flash(point(f.start, d, j as f32, 0.), FIRE);
                }
                let closest = point(f.start, d, dot(diff_blocks(c.target, f.start), d).clamp(0., len), 0.);
                if near(closest, c.target, 1.35) {
                    c.hit(17.);
                    c.impact = Impact::Magic;
                }
            }
            if ms >= IGNITE + 180 {
                f.enter(Rest);
            }
        }
        _ => unreachable!(),
    }
}

// A spread forces a sidestep, twin wings leave the middle safe, then a dive
// targets that very opening. The dive commits before the wings fold.
fn moth(f: &mut Fight, c: &mut Frame) {
    let ms = f.ms;
    c.impact = Impact::Magic;
    match f.step {
        Fan => {
            for j in -1..=1 {
                let d = rotate_z(j as f32 * 23., f.aim);
                if ms < FAN && c.pulse {
                    line(c.out, c.base, d, 9., ICE);
                }
                if ms >= FAN {
                    let r = (ms - FAN) as f32 * 0.014;
                    let orb = point(c.base, d, r, 1.);
                    mote(c.out, orb, ICE, 0.42);
                    if near(orb, point(c.target, d, 0., 1.), 1.) {
                        c.once(f, 12.);
                    }
                }
            }
            if ms > FAN + 1250 {
                f.lock(Curtains, c);
            }
        }
        Curtains => {
            if ms < WINGS && c.pulse {
                for side in [-1., 1.] {
                    for lane in [1.6, 5.6] {
                        line(
                            c.out,
                            point(c.base, rotate_z(side * 90., f.aim), lane, 0.),
                            f.aim,
                            14.,
                            LILAC,
                        );
                    }
                }
            }
            if c.crosses(WINGS) {
                c.sound(0x24, 1.45);
                for j in 1..=14 {
                    for side in [-1., 1.] {
                        c.flash(
                            point(point(c.base, f.aim, j as f32, 0.), rotate_z(90., f.aim), side * 3.6, 0.),
                            LILAC,
                        );
                    }
                }
                let v = diff_blocks(c.target, c.base);
                if (0.0..=14.).contains(&dot(v, f.aim))
                    && (1.6..=5.6).contains(&dot(v, rotate_z(90., f.aim)).abs())
                    && v[2].abs() < 3.
                {
                    c.hit(15.);
                }
            }
            if ms >= WINGS + 260 {
                f.lock(Fold, c);
            }
        }
        Fold => {
            if c.pulse {
                line(c.out, c.base, f.aim, (f.reach + 2.).min(16.), RED);
            }
            if ms >= DIVE {
                f.enter(Dive);
                c.sound(0x0f, 1.4);
            }
        }
        Dive => {
            if near(c.base, c.target, 1.8) {
                c.once(f, 17.);
            }
            if flat(diff_blocks(c.base, f.start)) >= f.reach + 2. || dot(f.aim, c.wall) < -0.35 || ms >= 860 {
                f.lock(if c.range < 4. { Flutter } else { Rest }, c);
            } else {
                c.drive(f.aim, 22.);
            }
        }
        Flutter => {
            if ms < 820 {
                c.circle(c.base, 4., ICE);
            }
            if c.crosses(820) {
                c.flash(c.base, ICE);
                if near(c.base, c.target, 4.) {
                    c.hit(9.);
                    c.force = c.dir.map(|v| v * 3.);
                }
            }
            if ms >= 980 {
                f.enter(Rest);
            }
        }
        _ => unreachable!(),
    }
}

// A landed tongue pulls by impulse through normal terrain collision. A miss
// changes the follow-up from a bite to a lob of swamp muck.
fn frog(f: &mut Fight, c: &mut Frame) {
    let ms = f.ms;
    match f.step {
        Tongue => {
            if c.pulse && ms < LICK {
                line(c.out, c.base, f.aim, f.reach, PINK);
            }
            if c.crosses(LICK) {
                let along = dot(diff_blocks(c.target, c.base), f.aim);
                c.sound(0x0f, 1.25);
                if along > 0. && along <= f.reach && near(point(c.base, f.aim, along, 0.), c.target, 1.15) {
                    c.hit(8.);
                    c.force = c.dir.map(|v| -v * ((c.range - 1.9) * 1.5).clamp(0., 15.));
                }
            }
            if ms >= LICK + 470 {
                f.lock(if c.range <= 4. { Snap } else { Spit }, c);
            }
        }
        Snap => {
            if ms < BITE {
                if c.pulse {
                    for n in -6..=6 {
                        mote(
                            c.out,
                            point(c.base, rotate_z(n as f32 * 15., f.aim), 4., 0.21),
                            PINK,
                            0.19,
                        );
                    }
                }
            }
            if c.crosses(BITE) {
                c.sound(0x0f, 0.7);
                if near(c.base, c.target, 4.) && dot(c.dir, f.aim) > 0. {
                    c.hit(18.);
                }
            }
            if ms >= BITE + 300 {
                f.lock(Crouch, c);
            }
        }
        Spit => {
            if ms < SPIT {
                c.circle(f.mark, 2.25, LIME);
                let t = (ms as f32 / SPIT as f32).powf(1.5);
                let v = diff_blocks(f.mark, c.base);
                let orb = add3(c.base, fix3([v[0] * t, v[1] * t, 1. + v[2] * t + 10. * t * (1. - t)]));
                mote(c.out, orb, LIME, 0.5);
            }
            if c.crosses(SPIT) {
                c.flash(f.mark, LIME);
                if near(f.mark, c.target, 2.25) {
                    c.hit(13.);
                    c.impact = Impact::Magic;
                }
            }
            if ms > SPIT + 280 {
                f.lock(Crouch, c);
            }
        }
        Crouch => {
            f.reach = f.reach.min(12.);
            c.circle(point(f.start, f.aim, f.reach, 0.), 3., LIME);
            if ms >= LEAP {
                f.enter(Jump);
                wf32(&mut c.e.0, 0x2c, 12.3);
                c.sound(0x0f, 0.75);
            }
        }
        Jump => {
            if ms > 120 && c.grounded || ms > 1700 {
                c.flash(c.base, LIME);
                c.sound(0x0c, 0.78);
                if c.grounded && near(c.target, c.base, 3.) {
                    c.hit(20.);
                }
                f.enter(Rest);
            } else {
                c.circle(point(f.start, f.aim, f.reach, 0.), 3., LIME);
                let left = (f.reach - flat(diff_blocks(c.base, f.start))).max(0.);
                c.drive(f.aim, (left / ((830 - ms) as f32 * 0.001).max(0.1)).min(18.));
            }
        }
        _ => unreachable!(),
    }
}

// Alternating fists mark two different spots. Close in through the first
// moving ring to silence the echo with one damaging hit.
fn warden(f: &mut Fight, c: &mut Frame) {
    let ms = f.ms;
    match f.step {
        Left | Right => {
            let impact = if f.step == Left { PUNCH } else { PUNCH - 210 };
            if ms < impact {
                c.circle(f.mark, 2., GOLD);
            }
            if c.crosses(impact) {
                c.flash(f.mark, GOLD);
                c.sound(0x0c, 0.9);
                if near(c.target, f.mark, 2.) {
                    c.hit(13.);
                }
            }
            if ms >= impact + 320 {
                f.lock(if f.step == Left { Right } else { Chime }, c);
            }
        }
        Chime | Echo => {
            let echo = f.step == Echo;
            let delay = if echo { 0 } else { RING };
            if c.crosses(delay.max(1)) {
                c.sound(0x24, if echo { 0.72 } else { 1.1 });
            }
            if ms >= delay {
                let r = (ms - delay) as f32 * if echo { 0.014 } else { 0.010 };
                circle(
                    c.out,
                    c.base,
                    r,
                    (r * 4.).clamp(10., 44.) as usize,
                    if echo { GOLD } else { ICE },
                );
                if (c.range - r).abs() < 0.92 && (c.target[2] - c.base[2]).abs() < fix(1.35) {
                    c.impact = Impact::Magic;
                    c.once(f, if echo { 19. } else { 12. });
                }
                if r > 15. {
                    f.lock(if echo { Crush } else { Channel }, c);
                }
            }
        }
        Channel => {
            if c.pulse {
                circle(c.out, point(c.base, f.aim, 0., 2.), 1.4, 13, ICE);
                c.flash(point(c.base, f.aim, 0., 1.), ICE);
            }
            if ms >= ECHO {
                f.enter(Echo);
            }
        }
        Crush => {
            if ms < CRUSH {
                c.circle(c.base, 5., GOLD);
            }
            if c.crosses(CRUSH) {
                c.sound(0x0c, 0.6);
                c.flash(c.base, GOLD);
                if near(c.base, c.target, 5.) {
                    c.hit(21.);
                }
            }
            if ms >= CRUSH + 200 {
                f.enter(Rest);
            }
        }
        _ => unreachable!(),
    }
}
