//! Four-legged dragon rig, shared by the character previews and the in-world draw.
use std::f32::consts::TAU;

use cw_net::EntityData;
use cw_sim::dragon::{DASH_IMPULSE, SHOT_INTERVAL_MS, WINDUP_MS, casting, wings_open};
use cw_world::dragon::{BLOCKS_PER_VOXEL, Part};
use glam::{Mat4, Vec3};

use super::{PartSlot, PartTransform, Pose, PoseInputs, fix2f, off, rf};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Motion {
    phase: f32,
    spread: f32,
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

pub(super) fn pose(e: &EntityData, time: i32, input: &PoseInputs, motion: &mut Motion) -> Pose {
    let dt = input.dt_ms.max(0) as f32 * 0.001;
    motion.phase = (motion.phase + dt * 3.0) % TAU;
    let extended = if wings_open(e) { 1.0 } else { 0.0 };
    motion.spread += (extended - motion.spread) * (1.0 - (-dt * 10.0).exp());
    let spread = motion.spread;
    let wave = motion.phase.sin();
    // The dash impulse is replicated with movement. Both the pilot and observers see the
    // downstroke, the tucked legs and the wings catching air again as the impulse decays.
    let burst = extended * (rf(e, 0x3c).hypot(rf(e, 0x40)) / DASH_IMPULSE).clamp(0.0, 1.0);
    let stroke = burst * ((1.0 - burst) * TAU).sin();
    let bite = if casting(e) && (0..SHOT_INTERVAL_MS).contains(&time) {
        // Open on the wand wind-up, snap back into place after the bolt leaves the mouth.
        let open = time as f32 / WINDUP_MS as f32;
        let close = (SHOT_INTERVAL_MS - time) as f32 / (SHOT_INTERVAL_MS - WINDUP_MS) as f32;
        open.min(close)
    } else {
        0.0
    };
    let gait = input.walk.phase.sin() * input.walk.blend * (1.0 - spread);
    let pos = input.render_pos;
    let root = offset(
        fix2f(pos[0].wrapping_add(input.origin[0])),
        fix2f(pos[1].wrapping_add(input.origin[1])),
        fix2f(pos[2]) - input.step_z,
    ) * turn(input.render_rot[2])
        * bank(input.render_rot[1])
        * pitch(input.render_rot[0])
        * Mat4::from_scale(Vec3::splat(BLOCKS_PER_VOXEL));
    let body = root * offset(0.0, 0.0, gait.abs() * 0.6 + wave * 0.18) * pitch(8.0 * burst - 3.0 * spread);
    let mut parts = Vec::with_capacity(12);
    let mut draw = |slot, part: Part, matrix: Mat4, mirrored, hide_mask| {
        if (part as usize) < input.models.model_count() && input.hide & hide_mask == 0 {
            parts.push(PartTransform { slot, model: part as u32, matrix, color: input.color, shine: 0.0, mirrored });
        }
    };
    draw(PartSlot::Body, Part::Body, body * offset(-6.5, -10.0, -5.5), false, 8);

    let aim = rf(e, off::LOOK_PITCH).clamp(-55.0, 55.0);
    let neck = body * offset(0.0, 5.2, 0.2) * pitch(wave * 2.0 - spread * 9.0 + aim * 0.38 - bite * 7.0);
    let head = neck * offset(0.0, 8.0, 3.8) * pitch(aim * 0.48 + bite * 9.0);
    draw(PartSlot::DragonNeck, Part::Neck, neck * offset(-4.5, -1.0, -3.5), false, 8);
    draw(PartSlot::Head, Part::Head, head * offset(-7.5, -4.0, -4.0), false, 1);
    let jaw = head * offset(0.0, 1.7, 0.25) * pitch(-4.0 - bite * 28.0);
    draw(PartSlot::DragonJaw, Part::Jaw, jaw * offset(-4.5, 0.0, -2.5), false, 1);

    let tail = body * offset(0.0, -7.5, -0.8) * turn(wave * 7.0 + gait * 6.0) * pitch(4.0 * spread);
    let end = tail * offset(0.0, -12.5, 0.0) * turn((motion.phase - 0.6).sin() * 12.0 + gait * 7.0);
    draw(PartSlot::Tail, Part::Tail, tail * offset(-4.5, -14.0, -4.0), false, 8);
    draw(PartSlot::DragonTailTip, Part::TailTip, end * offset(-4.5, -14.0, -3.5), false, 8);

    for (side, front, rear, wing, front_mask, rear_mask) in [
        (1.0, PartSlot::HandRight, PartSlot::FootRight, PartSlot::WingRight, 32, 256),
        (-1.0, PartSlot::HandLeft, PartSlot::FootLeft, PartSlot::WingLeft, 16, 128),
    ] {
        let shoulder = body * offset(side * 4.5, 4.8, -0.6);
        let hip = body * offset(side * 4.6, -5.4, -0.8);
        draw(
            front,
            Part::Leg,
            shoulder * pitch(gait * side * 28.0 - spread * 48.0) * offset(-2.5, -4.5, -9.0),
            false,
            front_mask,
        );
        draw(
            rear,
            Part::Leg,
            hip * pitch(-gait * side * 28.0 - spread * 62.0) * offset(-2.5, -4.5, -9.0),
            false,
            rear_mask,
        );
        let shoulder = body * offset(side * 4.8, 4.2, 3.5) * Mat4::from_scale(Vec3::new(side, 1.0, 1.0));
        let fold = 1.0 - spread;
        let wing_frame = shoulder
            * turn(-62.0 * fold - 5.0 * spread - 10.0 * burst)
            * bank(-22.0 * fold - (10.0 + 5.0 * wave) * spread - 30.0 * burst + 68.0 * stroke)
            * pitch(52.0 * fold + 5.0 * spread)
            * Mat4::from_scale(Vec3::new(1.0 + 0.18 * spread, 1.0, 1.0));
        draw(wing, Part::Wing, wing_frame * offset(0.0, -14.0, -3.0), side < 0.0, 8);
    }
    Pose { parts, root, trails: [[[0.0; 3]; 16]; 4], walk_blend: input.walk.blend }
}
