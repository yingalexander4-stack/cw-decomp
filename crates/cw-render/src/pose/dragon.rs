//! A two-legged ground gait and an articulated transition to the dragon's prone flight rig.
use std::f32::consts::{PI, TAU};

use cw_net::EntityData;
use cw_sim::dragon::{DASH_IMPULSE, SHOT_INTERVAL_MS, WINDUP_MS, casting, wings_open};
use cw_world::dragon::{BLOCKS_PER_VOXEL, Part};
use glam::{Mat4, Vec3};

use super::{PartSlot, PartTransform, Pose, PoseInputs, fix2f, off, rf};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Motion {
    phase: f32,
}

fn offset(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}
fn pitch(deg: f32) -> Mat4 {
    Mat4::from_rotation_x(deg.to_radians())
}
fn bank(deg: f32) -> Mat4 {
    Mat4::from_rotation_y(deg.to_radians())
}
fn turn(deg: f32) -> Mat4 {
    Mat4::from_rotation_z(deg.to_radians())
}
fn scale(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_scale(Vec3::new(x, y, z))
}

pub(super) fn pose(e: &EntityData, time: i32, input: &PoseInputs, motion: &mut Motion) -> Pose {
    let dt = input.dt_ms.max(0) as f32 * 0.001;
    motion.phase = (motion.phase + dt * 3.0) % TAU;
    let wave = motion.phase.sin();
    let p = input.dragon_flight.progress();
    let flight = input.dragon_flight.blend();
    let ground = 1.0 - flight;
    // The wings fan out before the body levels. Only takeoff has the initial dip and sweep.
    let extension = (p * 1.5).min(1.0);
    let spread = extension * extension * (3.0 - 2.0 * extension);
    let spring = if wings_open(e) {
        (PI * p).sin().max(0.0) * (1.0 - p) * 2.0
    } else {
        0.0
    };
    let burst = if wings_open(e) {
        (rf(e, 0x3c).hypot(rf(e, 0x40)).hypot(rf(e, 0x44)) / DASH_IMPULSE).clamp(0.0, 1.0) * spread
    } else {
        0.0
    };
    let stroke = burst * ((1.0 - burst) * TAU).sin();
    let bite = if casting(e) && (0..SHOT_INTERVAL_MS).contains(&time) {
        let open = time as f32 / WINDUP_MS as f32;
        let close = (SHOT_INTERVAL_MS - time) as f32 / (SHOT_INTERVAL_MS - WINDUP_MS) as f32;
        open.min(close)
    } else {
        0.0
    };
    // The native walk blend settles near 0.2 at full speed.
    let stride = (input.walk.blend * 5.0).clamp(0.0, 1.0) * ground;
    let (step, lift) = input.walk.phase.sin_cos();
    let gait = step * stride;
    let pos = input.render_pos;
    let root = offset(
        fix2f(pos[0].wrapping_add(input.origin[0])),
        fix2f(pos[1].wrapping_add(input.origin[1])),
        fix2f(pos[2]) - input.step_z,
    ) * turn(input.render_rot[2])
        * bank(input.render_rot[1])
        * pitch(input.render_rot[0])
        * Mat4::from_scale(Vec3::splat(BLOCKS_PER_VOXEL));

    let upright = 69.0 * ground - 3.0 * flight + 8.0 * burst - 15.0 * spring;
    let torso = offset(
        0.48 * gait,
        -0.8 * ground,
        wave * 0.14 + gait.abs() * 0.55 - 2.0 * spring,
    ) * pitch(upright);
    let body = root * torso;
    let mut parts = Vec::with_capacity(18);
    let mut draw = |slot, part: Part, matrix: Mat4, mirrored, hide_mask| {
        if (part as usize) < input.models.model_count() && input.hide & hide_mask == 0 {
            parts.push(PartTransform {
                slot,
                model: part as u32,
                matrix,
                color: input.color,
                shine: 0.0,
                mirrored,
            });
        }
    };
    draw(PartSlot::Body, Part::Body, body * offset(-6.5, -10.0, -5.5), false, 8);
    let aim = rf(e, off::LOOK_PITCH).clamp(-55.0, 55.0);
    let neck =
        body * offset(0.0, 5.2, 0.2) * pitch(-44.0 * ground - 9.0 * flight + wave * 2.0 + aim * 0.38 - bite * 7.0);
    let head = neck
        * offset(0.0, 6.2 + 1.8 * flight, 2.4 + 1.4 * flight)
        * pitch(-24.0 * ground + aim * 0.48 + bite * 9.0)
        * Mat4::from_scale(Vec3::splat(0.9));
    draw(
        PartSlot::DragonNeck,
        Part::Neck,
        neck * offset(-4.5, -1.0, -3.5),
        false,
        8,
    );
    draw(PartSlot::Head, Part::Head, head * offset(-7.5, -4.0, -4.0), false, 1);
    let jaw = head * offset(0.0, 1.7, 0.25) * pitch(-4.0 - bite * 28.0);
    draw(PartSlot::DragonJaw, Part::Jaw, jaw * offset(-4.5, 0.0, -2.5), false, 1);

    let tail = body
        * offset(0.0, -7.5, -0.8)
        * pitch(-upright * ground + 12.0 * ground + 4.0 * flight)
        * turn(wave * 7.0 - gait * 6.0);
    let end =
        tail * offset(0.0, -12.5, 0.0) * pitch(-15.0 * ground) * turn((motion.phase - 0.6).sin() * 12.0 - gait * 7.0);
    draw(PartSlot::Tail, Part::Tail, tail * offset(-4.5, -14.0, -4.0), false, 8);
    draw(
        PartSlot::DragonTailTip,
        Part::TailTip,
        end * offset(-4.5, -14.0, -3.5),
        false,
        8,
    );

    use PartSlot::*;
    for (side, upper, hand, thigh, shin, foot, wing, arm_mask, leg_mask) in [
        (
            1.0,
            UpperArmRight,
            HandRight,
            DragonThighRight,
            DragonShinRight,
            FootRight,
            WingRight,
            32,
            256,
        ),
        (
            -1.0,
            UpperArmLeft,
            HandLeft,
            DragonThighLeft,
            DragonShinLeft,
            FootLeft,
            WingLeft,
            16,
            128,
        ),
    ] {
        let arm = body
            * offset(side * (4.7 + ground), 4.8, -0.4)
            * pitch(-upright)
            * bank(-side * 8.0 * ground)
            * pitch(-side * gait * 37.0 - 9.0 * ground - 51.0 * flight + 19.0 * spring);
        let elbow = arm * offset(0.0, 0.0, -4.8) * pitch(26.0 * ground - 4.0 * flight + 10.0 * spring);
        draw(upper, Part::UpperLimb, arm * offset(-3.0, -3.0, -6.0), false, arm_mask);
        draw(hand, Part::Claw, elbow * offset(-2.5, -2.5, -5.5), false, arm_mask);

        // Two equal links reach a planted ankle. Only the returning leg lifts, and the toe
        // stays level during stance. In flight the knees and feet swing back under the tail.
        let hip_pos = torso.transform_point3(Vec3::new(side * 3.9, -5.4, -0.8));
        let fore = side * gait * 4.1 + 0.4;
        let drop = hip_pos.z + cw_world::dragon::STANDING_HEIGHT * 0.5 / BLOCKS_PER_VOXEL
            - 2.1
            - (side * lift).max(0.0).powi(2) * stride * 3.3;
        const LEG: f32 = 6.4;
        let target = fore.atan2(drop).to_degrees();
        let bend = (fore.hypot(drop) / (2.0 * LEG)).clamp(0.0, 1.0).acos().to_degrees();
        let hip_angle = (target + bend) * ground - 54.0 * flight;
        let shin_angle = (target - bend) * ground - 69.0 * flight;
        let hip = root * Mat4::from_translation(hip_pos) * pitch(hip_angle);
        let knee = hip * offset(0.0, 0.0, -LEG) * pitch(shin_angle - hip_angle);
        let ankle = knee * offset(0.0, 0.0, -LEG) * pitch(-shin_angle - 60.0 * flight);
        draw(thigh, Part::UpperLimb, hip * offset(-3.0, -3.0, -7.0), false, leg_mask);
        draw(shin, Part::Leg, knee * offset(-2.5, -2.5, -6.6), false, leg_mask);
        draw(foot, Part::Foot, ankle * offset(-2.5, -2.4, -2.1), false, leg_mask);

        let shoulder = body * offset(side * 4.8, 4.2, 3.5) * pitch(-upright * ground) * scale(side, 1.0, 1.0);
        let fold = 1.0 - spread;
        let wing_frame = shoulder
            * turn(-76.0 * fold - 5.0 * spread - 10.0 * burst)
            * bank(55.0 * fold - (10.0 + 5.0 * wave) * spread - 36.0 * spring - 30.0 * burst + 68.0 * stroke)
            * pitch(18.0 * fold + 5.0 * spread)
            * scale(0.60 + 0.58 * spread, 0.70 + 0.30 * spread, 1.0);
        draw(wing, Part::Wing, wing_frame * offset(0.0, -14.0, -3.0), side < 0.0, 8);
    }
    Pose {
        parts,
        root,
        trails: [[[0.0; 3]; 16]; 4],
        walk_blend: input.walk.blend,
    }
}
