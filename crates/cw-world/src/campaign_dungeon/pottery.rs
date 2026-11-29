//! Breakable vessels occupy sheltered room edges, outside encounter and doorway traffic.
//! A fixed pair of slots per room keeps broken vessels identifiable across zone loads.
use super::{Builder, NEVER_KILLED, furnishings, halls, room_count, village};
use crate::{
    World,
    campaign::Dungeon,
    zone::{Spawn, Zone},
};
use cw_math::MsvcRand;

const BASE: i64 = 0x4357_5653_0000_0000;
const PER_SITE: i64 = 32;
const SIZE: [f32; 3] = [1.5, 1.5, 1.25];

pub fn site(id: i64) -> Option<(usize, usize)> {
    if !(BASE..BASE + 18 * PER_SITE).contains(&id) {
        return None;
    }
    let index = ((id - BASE) / PER_SITE) as usize;
    Some((index / 3, index % 3))
}

fn bit(id: i64) -> u32 {
    1 << ((id - BASE) % PER_SITE)
}

pub(crate) fn broken_mask(zone: &Zone) -> u32 {
    zone.spawns
        .iter()
        .filter(|s| site(s.id()).is_some() && s.f38[1] != NEVER_KILLED)
        .fold(0, |mask, s| mask | bit(s.id()))
}

pub(crate) fn restore(zone: &mut Zone, mask: u32) {
    for s in &mut zone.spawns {
        if site(s.id()).is_some() && mask & bit(s.id()) != 0 {
            s.f38[1] = 0;
        }
    }
}

fn position(b: &Builder<'_>, room: usize, rng: &mut MsvcRand) -> Option<[i64; 3]> {
    let geometry = b.zone.campaign_site.as_ref()?;
    let ([cx, cy, floor], radii @ [rx, ry]) = geometry.room_bounds(room)?;
    let shape = geometry.shape(room);
    let start = rng.rand() % 4;
    let sign = if rng.rand() % 2 == 0 { 1 } else { -1 };
    for distance in [3, 5, 2] {
        for edge in 0..4 {
            let side = (start + edge) % 4;
            let along = if side % 2 == 0 { ry } else { rx };
            if along < 11 {
                continue;
            }
            let t = 8 + rng.rand() % (along - 10);
            if t < geometry.loot_axis_clearance() {
                continue;
            }
            for tangent in [sign * t, -sign * t] {
                let along = if side == 1 || side == 2 { -tangent } else { tangent };
                let wall = shape.wall_depth(radii, side as usize, along);
                let (dx, dy, inward) = match side {
                    0 => (wall - distance, tangent, [-1, 0]),
                    1 => (tangent, wall - distance, [0, -1]),
                    2 => (distance - wall, tangent, [1, 0]),
                    _ => (tangent, distance - wall, [0, 1]),
                };
                if dx.abs() <= 15 && dy.abs() <= 14 {
                    continue;
                }
                let local = [cx + dx - b.x, cy + dy - b.y, floor + 1 - b.floor];
                if !furnishings::clear_volume(b, local, SIZE, 0) {
                    continue;
                }
                let [lx, ly, lz] = local;
                if !furnishings::clear_volume(
                    b,
                    [lx + 2 * inward[0], ly + 2 * inward[1], lz],
                    [1.4, 1.4, 2.3],
                    0,
                ) {
                    continue;
                }
                let x = (i64::from(cx + dx) << 16) + 32768;
                let y = (i64::from(cy + dy) << 16) + 32768;
                let z = i64::from(floor + 1) << 16;
                let overlaps = |px: i64, py: i64, pz: i64| {
                    px.abs_diff(x) < 2 * 65536
                        && py.abs_diff(y) < 2 * 65536
                        && pz.abs_diff(z) < 3 * 65536
                };
                if b.zone.spawns.iter().any(|s| overlaps(s.x, s.y, s.z))
                    || b.zone.props.iter().any(|p| overlaps(p.x, p.y, p.z))
                {
                    continue;
                }
                return Some([x, y, z]);
            }
        }
    }
    None
}

pub(super) fn install(world: &mut World, b: &mut Builder<'_>, dungeon: Dungeon) {
    let Dungeon {
        chapter,
        slot,
        variant,
        level,
        ..
    } = dungeon;
    let index = chapter * 3 + slot;
    // Open quarries, ice crossings, sea arches, cliff walks and sulphur wells have no pottery stores.
    if village(chapter, slot, variant) || matches!((index, variant), (4 | 6, 1) | (9 | 12 | 16, 2))
    {
        return;
    }
    let mut rng =
        MsvcRand::new(world.seeds.seed() as u32 ^ (index as u32 + 1).wrapping_mul(0x9e37_79b9));
    let mut placed = false;
    for room in 0..room_count(chapter, slot) {
        if !halls::enclosed(index, variant, room) || (placed && rng.rand() % 3 == 0) {
            continue;
        }
        let count = 1 + usize::from(rng.rand() % 3 == 0);
        for ordinal in 0..count {
            let Some([x, y, z]) = position(b, room, &mut rng) else {
                break;
            };
            let id = BASE + index as i64 * PER_SITE + (room * 2 + ordinal) as i64;
            let mut vase = Spawn {
                x,
                y,
                z,
                entity_type: 0x8f,
                f28: 6,
                level,
                f_f58: 3.0,
                rotation: (rng.rand() % 360) as f32,
                f38: [0, NEVER_KILLED, 0, 0, id as u32, (id >> 32) as u32],
                ..Spawn::NEW
            };
            world.init_appearance(&mut vase);
            b.zone.spawns.push(vase);
            placed = true;
        }
    }
}
