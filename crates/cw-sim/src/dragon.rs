//! Innate abilities of the exploration dragon. The dash bar ID is a cooldown key only.
//! The actual attack uses the fire wand's existing cast mode and projectile.

use cw_net::EntityData;
use cw_world::inventory::Item;

use crate::combat::CreatureState;
use crate::util::{
    add3, f32_at, fix3, i32_at, len_sq3, normalize3, pos_at, rotate_z, set_vec3f, u16_at, vec3f_at, w16, wf32,
};

pub const MAX_HP: f32 = 10_000.0;
pub const GLIDING_LEVEL: i32 = 40;
pub const FIREBOLT: u8 = 0x26;
pub const WINDUP_MS: i32 = 60;
pub const SHOT_INTERVAL_MS: i32 = 250;
pub const DASH: u8 = 0x70;
pub const DASH_COOLDOWN: i32 = 2000;
pub const DASH_IMPULSE: f32 = 24.0;
const GLIDE_FLAG: u16 = 0x10;

/// Shared by the flight animation and the fireball muzzle, including frames off screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlightPose {
    elapsed_ms: i32,
}

impl FlightPose {
    pub const TRANSITION_MS: i32 = 450;

    pub fn advance(&mut self, open: bool, dt: i32) {
        let step = dt.clamp(0, Self::TRANSITION_MS);
        self.elapsed_ms = (self.elapsed_ms + if open { step } else { -step }).clamp(0, Self::TRANSITION_MS);
    }

    pub fn progress(self) -> f32 {
        self.elapsed_ms as f32 / Self::TRANSITION_MS as f32
    }

    pub fn blend(self) -> f32 {
        let t = self.progress();
        t * t * (3.0 - 2.0 * t)
    }
}

pub fn is_dragon(e: &EntityData) -> bool {
    i32_at(&e.0, 0x54) == cw_world::dragon::ENTITY
}

pub fn wings_open(e: &EntityData) -> bool {
    u16_at(&e.0, 0x114) & GLIDE_FLAG != 0
}

pub fn casting(e: &EntityData) -> bool {
    e.0[0x58] == FIREBOLT && is_dragon(e)
}

/// Match a level-100 fire mage with a four-star wand using the game's own power curves.
pub fn wand_power(e: &EntityData) -> f32 {
    const WAND: Item = Item { item_type: 3, sub_type: 0xb, level: 100, rarity: 4, ..Item::NEW };
    let innate = f32_at(&e.0, 0x170) * crate::stats::item_power(f32::from(WAND.level), 0);
    innate + crate::modes::item_weapon_power(&WAND.to_bytes())
}

pub fn can_dash(e: &EntityData, st: &CreatureState) -> bool {
    is_dragon(e)
        && f32_at(&e.0, 0x15c) > 0.0
        && i32_at(&e.0, 0x11c) <= 0
        && crate::util::u32_at(&e.0, 0x4c) & 2 == 0
        && st.modes.mount == 0
        && st.cooldowns.get(&DASH).copied().unwrap_or(0) <= 0
}

pub fn dash(e: &mut EntityData, st: &mut CreatureState) {
    if !can_dash(e, st) {
        return;
    }
    let flags = u16_at(&e.0, 0x114);
    w16(&mut e.0, 0x114, (flags | GLIDE_FLAG) & !1);
    // Launch from a standstill as well as from an existing glide.
    e.0[0x118..0x11c].fill(0);
    if e.0[0x58] != FIREBOLT {
        e.0[0x58] = 0;
    }
    let aim = vec3f_at(&e.0, 0x150);
    let horizontal = aim[0].hypot(aim[1]);
    let heading = if horizontal > 0.001 {
        [aim[0] / horizontal, aim[1] / horizontal]
    } else {
        let forward = rotate_z(f32_at(&e.0, 0x20), [0.0, 1.0, 0.0]);
        [forward[0], forward[1]]
    };
    wf32(&mut e.0, 0x20, (-heading[0]).atan2(heading[1]).to_degrees());
    let pitch = aim[2] / horizontal.hypot(aim[2]).max(0.001);
    // Redirect a dive as well as a climb. The glide physics damps the forward impulse.
    set_vec3f(&mut e.0, 0x24, [heading[0] * 12.0, heading[1] * 12.0, 18.0 + 8.0 * pitch]);
    set_vec3f(&mut e.0, 0x3c, [heading[0] * DASH_IMPULSE, heading[1] * DASH_IMPULSE, 0.0]);
    st.cooldowns.insert(DASH, DASH_COOLDOWN);
}

/// Start the bolt at the jaw and aim it back through the crosshair. Shorten the muzzle
/// offset against walls and close targets so a shot cannot start beyond them.
pub fn breath_ray(world: &cw_world::World, e: &EntityData, aim: [f32; 3], pose: FlightPose) -> ([i64; 3], [f32; 3]) {
    let pitch = (f32_at(&e.0, 0x48).clamp(-55.0, 55.0) * 0.6).to_radians();
    let (s, c) = pitch.sin_cos();
    // Between the upper and lower jaw at release, in rig voxels from the collision centre.
    let flight = pose.blend();
    let p = pose.progress();
    let dip = if wings_open(e) { (std::f32::consts::PI * p).sin() * (1.0 - p) } else { 0.0 };
    let forward = (16.5 + 8.0 * flight + 3.0 * dip) * cw_world::dragon::BLOCKS_PER_VOXEL;
    let height = (8.5 - 10.0 * flight - 10.0 * dip) * cw_world::dragon::BLOCKS_PER_VOXEL;
    let mut muzzle = rotate_z(f32_at(&e.0, 0x20), [0.0, forward * c - height * s, height * c + forward * s]);
    let reach = len_sq3(muzzle).sqrt().min(len_sq3(aim).sqrt() * 0.5);
    normalize3(&mut muzzle);
    let pos = pos_at(&e.0);
    let free = (crate::path::sweep(world, pos, muzzle, reach, false, true) - 0.05).max(0.0);
    let offset = muzzle.map(|v| v * free);
    (add3(pos, fix3(offset)), std::array::from_fn(|i| aim[i] - offset[i]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::{blocks3, wi32};

    #[test]
    fn breath_matches_a_fire_mage_with_a_level_100_four_star_wand() {
        let mut mage = EntityData::new_creature();
        mage.0[0x50] = 0;
        mage.0[0x130] = 3;
        wi32(&mut mage.0, 0x180, 100);
        let o = crate::util::WEAPON;
        let wand = Item { item_type: 3, sub_type: 0xb, level: 100, rarity: 4, ..Item::NEW };
        mage.0[o..o + Item::SIZE].copy_from_slice(&wand.to_bytes());

        let mut dragon = EntityData::new_creature();
        dragon.0[0x50] = 0;
        dragon.0[0x130] = 3;
        wi32(&mut dragon.0, 0x54, cw_world::dragon::ENTITY);
        for e in [&mut mage, &mut dragon] {
            e.0[0x58] = crate::combat_ai::basic_mode(e, 0.0, false);
            assert_eq!(e.0[0x58], FIREBOLT);
            wf32(&mut e.0, 0x150, 50.0);
            let windup = crate::skills::skill_windup(e, 0.0, false, -1);
            wi32(&mut e.0, 0x5c, windup);
        }
        let shot = |e| {
            let mut world = cw_world::World::new(17);
            world.local_player = Some(1);
            let mut entities = std::collections::BTreeMap::from([(1, e)]);
            let mut projectiles = vec![];
            let mut out = Default::default();
            crate::modes::run_mode_machine(
                &mut world,
                &mut entities,
                &mut Default::default(),
                &mut Default::default(),
                &mut projectiles,
                &mut Default::default(),
                1,
                20,
                &mut out,
            );
            assert_eq!(out.shoots.len(), 1);
            projectiles.pop().unwrap()
        };
        let wand = shot(mage);
        let breath = shot(dragon);
        assert!(wand.damage > 50.0);
        assert_eq!(breath.damage, wand.damage);
        assert!((len_sq3(breath.vel) - len_sq3(wand.vel)).abs() < 0.001);
        let muzzle = blocks3(breath.pos);
        let t = (50.0 - muzzle[0]) / breath.vel[0];
        assert!((muzzle[1] + t * breath.vel[1]).abs() < 0.001);
        assert!((muzzle[2] + t * breath.vel[2]).abs() < 0.001);
        assert_eq!((breath.kind, breath.sub, breath.radius), (wand.kind, wand.sub, wand.radius));
    }
}
