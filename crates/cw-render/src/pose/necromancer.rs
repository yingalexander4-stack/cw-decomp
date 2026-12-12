//! Floating robe, articulated casting hands and a suspended amethyst.
use super::{PartSlot, PartTransform, Pose, PoseInputs, fix2f, rf};
use cw_net::EntityData;
use cw_world::necromancer::{HEIGHT, Part};
use glam::{Mat4, Vec3};

fn offset(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}

pub(super) fn pose(e: &EntityData, time: i32, input: &PoseInputs) -> Pose {
    let phase = time as f32 * 0.003;
    let wave = phase.sin();
    let cast = if e.0[0x58] == 0 { rf(e, 0x134).clamp(0., 1.) } else { 0. };
    let lift = (cast * std::f32::consts::FRAC_PI_2).sin();
    let p = input.render_pos;
    let root = offset(
        fix2f(p[0].wrapping_add(input.origin[0])),
        fix2f(p[1].wrapping_add(input.origin[1])),
        fix2f(p[2]) - input.step_z,
    ) * Mat4::from_rotation_z(input.render_rot[2].to_radians())
        * Mat4::from_rotation_y(input.render_rot[1].to_radians())
        * Mat4::from_rotation_x(input.render_rot[0].to_radians())
        * Mat4::from_scale(Vec3::splat(HEIGHT / 36.))
        * offset(0., 0., 0.65 * wave);
    let mut parts = Vec::with_capacity(6);
    let mut draw = |slot, part: Part, matrix, mask| {
        if (part as usize) < input.models.model_count() && input.hide & mask == 0 {
            parts.push(PartTransform {
                slot,
                model: part as u32,
                matrix,
                color: input.color,
                shine: if matches!(part, Part::Gem) { 1. } else { 0. },
                mirrored: false,
            });
        }
    };
    let sway = input.walk.blend.min(0.3) * input.walk.phase.sin();
    draw(
        PartSlot::Body,
        Part::Robe,
        root * Mat4::from_rotation_y(0.22 * sway) * offset(-8.5, -6.5, -16.),
        8,
    );
    draw(
        PartSlot::Head,
        Part::Hood,
        root * offset(0., 0., 3.) * Mat4::from_rotation_x(0.18 * lift - 0.06) * offset(-7.5, -7., 0.),
        1,
    );
    let staff = root * offset(-10., 5., -1. + 8. * lift) * Mat4::from_rotation_y(-0.23 + 0.2 * lift);
    draw(PartSlot::HandRight, Part::Hand, staff * offset(-2.5, -3., -2.5), 8);
    draw(PartSlot::WeaponRight, Part::Staff, staff * offset(-4.5, -1.5, -13.), 8);
    draw(
        PartSlot::SpinProp,
        Part::Gem,
        staff
            * offset(0., 0., 17.5 + 0.55 * wave + 2. * lift)
            * Mat4::from_rotation_z(phase + cast * 5.)
            * offset(-2.5, -2.5, -3.5),
        8,
    );
    draw(
        PartSlot::HandLeft,
        Part::Hand,
        root * offset(9., 5. + 5. * lift, -2. + 10. * lift)
            * Mat4::from_rotation_x(lift - 0.45)
            * offset(-2.5, -3., -2.5),
        8,
    );
    Pose {
        parts,
        root,
        trails: [[[0.; 3]; 16]; 4],
        walk_blend: input.walk.blend,
    }
}
