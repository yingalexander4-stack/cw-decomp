//! The same phase clock drives the server hit windows and the four articulated rigs.
use super::{PartSlot as Slot, PartTransform, Pose, PoseInputs, fix2f, off, ri};
use cw_net::EntityData;
use cw_sim::encounters::duels::{self as fight, Move, Move::*};
use cw_world::challengers::{BELLWARDEN, CINDERHORN, GLASSWING, MIREGULP, Part, UNIT};
use glam::{Mat4, Vec3};

fn at(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}
fn size(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_scale(Vec3::new(x, y, z))
}
fn pitch(deg: f32) -> Mat4 {
    Mat4::from_rotation_x(deg.to_radians())
}
fn roll(deg: f32) -> Mat4 {
    Mat4::from_rotation_y(deg.to_radians())
}
fn turn(deg: f32) -> Mat4 {
    Mat4::from_rotation_z(deg.to_radians())
}

struct Rig<'a, 'b> {
    input: &'a PoseInputs<'b>,
    root: Mat4,
    parts: Vec<PartTransform>,
    step: Move,
    ms: i32,
    reach: f32,
    clock: f32,
}
impl Rig<'_, '_> {
    fn draw(&mut self, slot: Slot, id: Part, matrix: Mat4) {
        if (id as usize) < self.input.models.model_count() && self.input.hide & 8 == 0 {
            self.parts.push(PartTransform {
                slot,
                model: id as u32,
                matrix,
                color: self.input.color,
                shine: if matches!(id, Part::Clapper | Part::Forewing | Part::Hindwing | Part::Horn) {
                    1.
                } else {
                    0.
                },
                mirrored: matrix.determinant() < 0.,
            });
        }
    }
    fn ramp(&self, from: i32, to: i32) -> f32 {
        let t = ((self.ms - from) as f32 / (to - from) as f32).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
    fn arc(&self, start: i32, peak: i32, end: i32) -> f32 {
        self.ramp(start, peak) - self.ramp(peak, end)
    }
    fn ram(&mut self) {
        let walk = self.input.walk;
        let rush = self.step == Rush;
        let stride = if rush { 1. } else { (walk.blend * 5.).min(1.) };
        let gait = if rush { self.ms as f32 * 0.027 } else { walk.phase };
        let lower = match self.step {
            Paw => self.ramp(0, 350),
            Rush => 1.,
            Dazed => 1. - self.ramp(1800, 2300),
            Butt => self.arc(0, 240, fight::KICK),
            _ => 0.,
        };
        let kick = if self.step == Buck {
            self.arc(210, fight::KICK, fight::KICK + 210)
        } else {
            0.
        };
        let toss = if self.step == Butt {
            self.arc(250, fight::KICK, fight::KICK + 210)
        } else {
            0.
        };
        let body = self.root
            * at(0., 0., -0.4 + gait.sin().abs() * stride + kick * 2. - lower)
            * pitch(-8. * lower - 19. * kick + 15. * toss);
        self.draw(Slot::Body, Part::Fleece, body * at(-8.5, -11.5, -8.));
        let head = body
            * at(0., 9., 3. - lower)
            * pitch(-25. * lower + 32. * toss)
            * turn(if self.step == Dazed {
                (self.clock * 20.).sin() * 18.
            } else {
                0.
            });
        self.draw(Slot::Head, Part::RamHead, head * at(-6.5, -1., -5.5));
        for side in [-1., 1.] {
            let flank = size(side, 1., 1.);
            self.draw(Slot::Hair, Part::Horn, head * flank * at(5.8, -3., -5.));
            for end in [-1., 1.] {
                let angle = if rush {
                    end * gait.sin() * 42. + side * 10.
                } else {
                    side * end * gait.sin() * stride * 27.
                };
                let paw = if self.step == Paw && side > 0. && end > 0. {
                    (self.clock * 21.).sin().max(0.)
                } else {
                    0.
                };
                let leg = if kick > 0. && end < 0. {
                    body * at(side * 5., -6., -3.) * pitch(-kick * 68.)
                } else {
                    self.root * at(side * 5., end * 6., -2. + paw * 2.) * pitch(angle + paw * 36.)
                };
                self.draw(
                    if side > 0. { Slot::FootLeft } else { Slot::FootRight },
                    Part::Hoof,
                    leg * at(-2.5, -3., -10.),
                );
            }
        }
        for j in -1..=1 {
            let h = 0.78
                + (self.clock * 16. + j as f32).sin() * 0.15
                + if self.step == Blaze {
                    0.85 * self.arc(0, fight::IGNITE - 50, fight::IGNITE + 180)
                } else {
                    0.
                };
            self.draw(
                Slot::Tail,
                Part::Flame,
                body * at(-2.5, j as f32 * 6. - 4., 6.) * size(1., 1., h),
            );
        }
    }
    fn moth(&mut self) {
        let flap = (self.clock * 12.).sin();
        let fold = match self.step {
            Fold => self.ramp(0, fight::DIVE),
            Dive => 1.,
            Flutter => 1. - self.ramp(0, 200),
            Fan => self.arc(0, 230, fight::FAN),
            Rest => 0.35 * self.arc(0, 430, 1300),
            _ => 0.,
        };
        let spread = if self.step == Curtains {
            self.arc(0, 450, fight::WINGS + 200)
        } else {
            0.
        };
        let flutter = if self.step == Flutter {
            (self.clock * 34.).sin() * 22.
        } else {
            0.
        };
        let dip = if self.step == Dive { 3.5 } else { 0. };
        let body = self.root * at(0., 0., -1. + (self.clock * 4.).sin() - dip + 2. * spread) * pitch(12. + fold * 35.);
        self.draw(Slot::Body, Part::Thorax, body * at(-4.5, -5.5, -7.));
        let head = body * at(0., 3., 5.) * pitch(-12. - fold * 26.);
        self.draw(Slot::Head, Part::Mask, head * at(-6.5, -4.5, -4.));
        for side in [-1., 1.] {
            let mirror = size(side, 1., 1.);
            self.draw(
                Slot::Hair,
                Part::Feeler,
                head * mirror * at(2., -1., 4.) * roll(12. + flap * 6.),
            );
            let wing = body
                * mirror
                * at(2., -1., 0.)
                * turn(-28. + (1. - fold) * (flap * 32. + 17. + flutter) - fold * 46. - spread * 12.);
            let slot = if side > 0. { Slot::WingLeft } else { Slot::WingRight };
            self.draw(
                slot,
                Part::Forewing,
                wing * roll(-12. + fold * 38. - spread * 10.) * at(0., -1., -4.),
            );
            self.draw(
                slot,
                Part::Hindwing,
                wing * at(0., -1.7, -4.) * roll(18. - fold * 20.) * at(0., -1., -11.),
            );
        }
    }
    fn frog(&mut self) {
        let crouch = match self.step {
            Crouch => self.ramp(0, fight::LEAP),
            Rest => 1. - self.ramp(0, 520),
            _ => 0.,
        };
        let jump = if self.step == Jump { 1. } else { 0. };
        let puff = match self.step {
            Tongue => self.arc(0, 275, fight::LICK),
            Spit => self.arc(0, 185, 325),
            _ => 0.12 * (self.clock * 4.).sin() + 0.15,
        };
        let mouth = match self.step {
            Tongue => self.ramp(150, 325) - self.ramp(fight::LICK + 260, fight::LICK + 460),
            Snap => self.arc(0, 260, fight::BITE),
            Spit => self.arc(70, 240, 495),
            _ => 0.,
        };
        let body = self.root
            * at(0., 0., -2.6 - 1.3 * crouch)
            * pitch(jump * 12. * (1. - 2. * self.ramp(150, 720)))
            * size(1. + 0.1 * crouch, 1., 1. - 0.18 * crouch);
        self.draw(Slot::Body, Part::Belly, body * at(-11.5, -10., -6.5));
        let jaw = body * at(0., 2., 1.) * pitch(22. * mouth);
        self.draw(Slot::Head, Part::Jaw, jaw * at(-10.5, 0., 0.));
        self.draw(
            Slot::Neck,
            Part::Chin,
            body * at(0., 3., 1.)
                * pitch(-18. * mouth)
                * size(1., 1. + puff * 0.24, 1. + puff * 0.52)
                * at(-9.5, 0., -6.),
        );
        if self.step == Tongue {
            let flick = self.ramp(fight::LICK - 90, fight::LICK) - self.ramp(fight::LICK + 60, fight::LICK + 410);
            if flick > 0.01 {
                let len = (self.reach.min(fight::TONGUE_REACH) / UNIT - 8.).max(1.) * flick;
                self.draw(
                    Slot::Tail,
                    Part::Tongue,
                    body * at(0., 8., 1.) * size(1.4, len / 10., 1.4) * at(-1.5, 0., -1.5),
                );
            }
        }
        for side in [-1., 1.] {
            let side_frame = body * size(side, 1., 1.);
            self.draw(Slot::Hair, Part::Eye, jaw * at(6. * side, 5., 6.) * at(-3.5, -3., -1.5));
            self.draw(
                Slot::UpperArmLeft,
                Part::Haunch,
                side_frame * at(9., -4., -2.) * pitch(42. * jump) * at(-4., -5.5, -4.5),
            );
            for end in [-1., 1.] {
                self.draw(
                    if side > 0. { Slot::FootLeft } else { Slot::FootRight },
                    Part::Toe,
                    self.root
                        * size(side, 1., 1.)
                        * at(8.5, end * 7. - jump * 4., -8.5)
                        * pitch(jump * 38.)
                        * at(-3.5, -4.5, -1.5),
                );
            }
        }
    }
    fn bell(&mut self) {
        let sway = match self.step {
            Chime => self.arc(0, 315, fight::RING) * 26. - self.arc(315, fight::RING, fight::RING + 640) * 25.,
            Echo => (self.ms as f32 * 0.013).sin() * 27. * (1. - self.ramp(500, 1070)),
            Dazed => 17. * (1. - self.ramp(1700, 2280)),
            _ => 0.,
        };
        let channel = if self.step == Channel { self.ramp(0, 110) } else { 0. };
        let crush = if self.step == Crush {
            self.arc(0, 450, fight::CRUSH)
        } else {
            0.
        };
        let hover = (self.clock * 3.).sin() + channel * 2.5 + crush * 2. - if self.step == Dazed { 4. } else { 0. };
        let body = self.root * at(0., 0., 5. + hover) * roll(sway);
        self.draw(Slot::Body, Part::Bell, body * at(-10.5, -10.5, -11.));
        self.draw(Slot::Head, Part::Crown, body * at(-8.5, -7.5, 5.));
        self.draw(Slot::Hair, Part::Visor, body * at(-6.5, 5.7, -5.));
        let chain = body * at(0., 0., -6.) * roll(-sway * 1.9) * size(1., 1., 0.77 + channel * 0.43);
        self.draw(Slot::Neck, Part::Chain, chain * at(-2., -2., -9.));
        self.draw(
            Slot::SpinProp,
            Part::Clapper,
            chain * at(0., 0., -9.) * size(1. + channel, 1. + channel, 1.) * at(-3.5, -3.5, -3.5),
        );
        for side in [-1., 1.] {
            let left = side > 0.;
            let active = (self.step == Left && left) || (self.step == Right && !left);
            let hit = if left { fight::PUNCH } else { fight::SECOND_PUNCH };
            let arc = if active { self.arc(0, hit - 90, hit) } else { 0. };
            let travel = if active {
                self.ramp(hit - 140, hit) - self.ramp(hit + 80, hit + 320)
            } else {
                0.
            };
            let smash = if self.step == Crush {
                self.ramp(fight::CRUSH - 100, fight::CRUSH)
            } else {
                0.
            };
            let fist = self.root
                * at(
                    side * (14. + 4. * channel) * (1. - travel),
                    3. + (self.reach / UNIT - 3.) * travel + 6. * smash,
                    -1. + (hover * 0.6 + arc * 15. + 11. * crush) * (1. - travel) - 9. * (travel + smash),
                )
                * pitch(-18. * arc)
                * turn(side * (10. - 25. * channel));
            self.draw(
                if left { Slot::HandLeft } else { Slot::HandRight },
                Part::Gauntlet,
                fist * at(-5., -5.5, -6.),
            );
        }
    }
}
pub(super) fn pose(e: &EntityData, time: i32, input: &PoseInputs) -> Pose {
    let (step, ms, reach) = fight::motion(e);
    let p = input.render_pos;
    let root = at(
        fix2f(p[0].wrapping_add(input.origin[0])),
        fix2f(p[1].wrapping_add(input.origin[1])),
        fix2f(p[2]) - input.step_z,
    ) * turn(input.render_rot[2])
        * roll(input.render_rot[1])
        * pitch(input.render_rot[0])
        * size(UNIT, UNIT, UNIT);
    let mut r = Rig {
        input,
        root,
        step,
        ms,
        reach,
        clock: time as f32 * 0.001,
        parts: Vec::with_capacity(13),
    };
    match ri(e, off::TYPE) {
        CINDERHORN => r.ram(),
        GLASSWING => r.moth(),
        MIREGULP => r.frog(),
        BELLWARDEN => r.bell(),
        _ => unreachable!(),
    }
    Pose {
        parts: r.parts,
        root,
        trails: [[[0.; 3]; 16]; 4],
        walk_blend: input.walk.blend,
    }
}
