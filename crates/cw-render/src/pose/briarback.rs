//! Six feet move in opposing tripods. Each claw has its own shoulder, wrist and
//! moving finger. Timings come from the same clock as the server's hit tests.
use super::{PartSlot as Slot, PartTransform, Pose, PoseInputs, fix2f};
use cw_net::EntityData;
use cw_sim::encounters::briarback::{self as fight, Phase::*};
use cw_world::briarback::{Part, UNIT};
use glam::{Mat4, Vec3};

fn at(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}
fn size(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_scale(Vec3::new(x, y, z))
}
fn pitch(angle: f32) -> Mat4 {
    Mat4::from_rotation_x(angle.to_radians())
}
fn turn(angle: f32) -> Mat4 {
    Mat4::from_rotation_z(angle.to_radians())
}

pub(super) fn pose(e: &EntityData, time: i32, input: &PoseInputs) -> Pose {
    let (phase, ms) = fight::motion(e);
    let ramp = |from: i32, to: i32| {
        let t = ((ms - from) as f32 / (to - from) as f32).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let wave = (time as f32 * 0.004).sin();
    let stride = if phase == Scuttle {
        1.
    } else {
        (input.walk.blend * 5.).min(1.)
    };
    let gait = if phase == Scuttle {
        ms as f32 * 0.019
    } else {
        input.walk.phase
    };
    let (step, lift) = gait.sin_cos();
    let compress = match phase {
        Lob => ramp(0, 360) - ramp(360, fight::RELEASE),
        Recall => ramp(0, fight::PULL) - ramp(fight::PULL, fight::PULL + 220),
        Rest => 1. - ramp(fight::REST - 440, fight::REST),
        _ => 0.,
    };
    let recoil = if phase == Lob {
        ramp(360, fight::RELEASE) - ramp(fight::RELEASE, 950)
    } else {
        0.
    };
    let (rear, drop) = if phase == Thump {
        (
            ramp(0, 940) - ramp(fight::SLAM - 180, fight::SLAM),
            ramp(fight::SLAM - 160, fight::SLAM),
        )
    } else {
        (0., 0.)
    };
    let sweep_hit = if phase == Left { fight::FIRST } else { fight::SECOND };
    let (cock, snap) = if matches!(phase, Left | Right) {
        let impact = ramp(sweep_hit - 170, sweep_hit + 20);
        (
            ramp(0, sweep_hit - 190) - impact,
            impact - ramp(sweep_hit + 40, sweep_hit + 280),
        )
    } else {
        (0., 0.)
    };
    let twist = if phase == Left { 1. } else { -1. } * (snap * 28. - cock * 17.);
    let p = input.render_pos;
    let root = at(
        fix2f(p[0].wrapping_add(input.origin[0])),
        fix2f(p[1].wrapping_add(input.origin[1])),
        fix2f(p[2]) - input.step_z,
    ) * turn(input.render_rot[2])
        * Mat4::from_rotation_y(input.render_rot[1].to_radians())
        * pitch(input.render_rot[0])
        * size(UNIT, UNIT, UNIT);
    let height = 0.32 * wave + stride * step.abs() - 2.4 * (compress + drop) + 2.2 * rear + 2.8 * recoil;
    let body =
        root * at(0., 3. * snap - rear, -6. + height) * turn(twist) * pitch(16. * rear - 8. * drop - 9. * recoil);
    let mut parts = Vec::with_capacity(26);
    let mut draw = |slot, part: Part, matrix: Mat4| {
        if (part as usize) < input.models.model_count() && input.hide & 8 == 0 {
            parts.push(PartTransform {
                slot,
                model: part as u32,
                matrix,
                color: input.color,
                shine: if part == Part::Pod { 1. } else { 0. },
                mirrored: matrix.determinant() < 0.,
            });
        }
    };
    draw(Slot::Body, Part::Shell, body * at(-11.5, -9.5, -5.));
    let stump = body * at(0., -1.5, 4.) * pitch(14. * compress - 19. * recoil);
    draw(Slot::BackItem, Part::Stump, stump * at(-10.5, -9.5, 0.));
    let fruit = match phase {
        Lob => 1. - ramp(fight::RELEASE - 90, fight::RELEASE),
        Left | Right | Scuttle => 0.,
        Recall => ramp(fight::PULL + fight::RETURN - 240, fight::PULL + fight::RETURN),
        _ => 1.,
    };
    for j in 0..3 {
        let branch = stump * turn(j as f32 * 120. + 25.);
        draw(
            Slot::Hair,
            Part::Leaf,
            branch * at(4., -3.5, 10.) * Mat4::from_rotation_y((wave * 0.08) - 0.22 * fruit),
        );
        if fruit > 0.01 {
            draw(
                Slot::SpinProp,
                Part::Pod,
                branch * at(5.2, 0., 11. + 0.6 * wave) * size(fruit, fruit, fruit) * at(-3., -3., -0.5),
            );
        }
    }
    for side in [-1., 1.] {
        let left = side > 0.;
        let mirror = size(side, 1., 1.);
        let flank = body * mirror;
        draw(
            Slot::Head,
            Part::Eye,
            flank * at(4.5, 8., 2. - 1.5 * compress) * pitch(-10. * rear) * at(-2.5, -2.5, -1.5),
        );
        for j in -1i32..=1 {
            let gait_side = if j == 0 { side } else { -side };
            let up = (lift * gait_side).max(0.) * stride;
            let hip = root
                * mirror
                * at(7., j as f32 * 5. + step * stride * gait_side * 1.5, -16. + up * 2.2)
                * turn(j as f32 * 29. - stride * step * gait_side * 12.);
            draw(
                if left { Slot::FootLeft } else { Slot::FootRight },
                Part::Leg,
                hip * at(0., -2., 0.),
            );
        }
        let active = (left && phase == Left) || (!left && phase == Right);
        let (wind, swipe) = if active { (cock, snap) } else { (0., 0.) };
        let lift = rear * 39. + wind * 29. - drop * 4. - compress * 10.;
        let arm = flank
            * at(8., 3., -1.)
            * turn(-25. - wind * 46. + swipe * 58. - rear * 17. - (snap - swipe) * 36.)
            * pitch(lift);
        let reach = 1. + 0.65 * swipe;
        draw(
            if left { Slot::UpperArmLeft } else { Slot::UpperArmRight },
            Part::Arm,
            arm * size(1., reach, 1.) * at(-2.5, 0., -2.5),
        );
        let claw =
            arm * at(0., 9. * reach, 0.) * turn(27. + 12. * wind - 16. * swipe - 22. * rear) * pitch(-lift * 0.55);
        draw(
            if left { Slot::HandLeft } else { Slot::HandRight },
            Part::Pincer,
            claw * at(-4.5, -1., -4.),
        );
        let gape = 19. + 4. * wave + wind * 30. + rear * 10. - swipe * 25.;
        draw(
            if left { Slot::WeaponLeft } else { Slot::WeaponRight },
            Part::Finger,
            claw * at(-3., 3., 0.) * turn(gape) * at(-2., 0., -2.5),
        );
    }
    Pose {
        parts,
        root,
        trails: [[[0.; 3]; 16]; 4],
        walk_blend: input.walk.blend,
    }
}
