//! Watches on the market, landing, northern road and western workshops.
use super::{GROUP, NEVER_KILLED, THEMES, inhabitants, initialize_resident};
use crate::World;
use crate::campaign::{Dungeon, Foundation};
use crate::zone::{Spawn, SpawnAi, Zone};

pub(super) const PER_WARD: usize = 3;
pub(super) const SLOTS: usize = 4 * PER_WARD;
const BASE: i64 = GROUP + 0x9000;

fn id(site: usize, index: usize) -> i64 {
    BASE + (site * SLOTS + index) as i64
}

pub(super) fn member(id: i64) -> Option<(usize, usize)> {
    let offset = id.checked_sub(BASE)?;
    if !(0..(18 * SLOTS) as i64).contains(&offset) {
        return None;
    }
    let (site, index) = (offset as usize / SLOTS, offset as usize % SLOTS);
    (has_settlement(site) && index % PER_WARD < pack_size(site, index / PER_WARD))
        .then_some((site, index))
}

fn has_settlement(site: usize) -> bool {
    (0..crate::campaign::DESIGNS_PER_SLOT)
        .any(|variant| super::village(site / 3, site % 3, variant))
}

fn pack_size(site: usize, ward: usize) -> usize {
    2 + (site + ward) % 2
}

// Rotate the file with the approach road at each compass point.
fn rotate(ward: usize, [x, y]: [i32; 2]) -> [i32; 2] {
    match ward {
        0 => [x, y],
        1 => [-y, x],
        2 => [-x, -y],
        _ => [y, -x],
    }
}

fn offset(index: usize) -> [i32; 2] {
    rotate(index / PER_WARD, [[0, 0], [3, 1], [0, 4]][index % PER_WARD])
}

pub(super) fn formation_offset(site: usize, index: usize, leader: i64) -> Option<[i32; 2]> {
    let start = index - index % PER_WARD;
    (leader == id(site, start)).then(|| offset(index))
}

pub(super) fn install(world: &mut World, zone: &mut Zone, d: &Dungeon, plan: &Foundation) {
    if !super::village(d.chapter, d.slot, d.variant) {
        return;
    }
    let site = d.chapter * 3 + d.slot;
    let (species, _) = inhabitants(site, d.variant, THEMES[site]);
    let [cx, cy] = d.center();
    let previous_rng = world.rng;
    for ward in 0..4 {
        let [wx, wy] = super::district_center(d.chapter, d.slot, d.variant, ward);
        let z = i64::from(plan.floor_at(wx, wy) + 1) << 16;
        let mut corners = [[-10, -7], [7, -7], [7, 5], [-10, 5]];
        if (site + ward) % 2 == 1 {
            corners[1..].reverse();
        }
        for n in 0..pack_size(site, ward) {
            let index = ward * PER_WARD + n;
            let [dx, dy] = offset(index);
            let path: Vec<_> = corners
                .iter()
                .map(|&corner| {
                    let [x, y] = rotate(ward, corner);
                    [
                        (i64::from(cx + wx + x + dx) << 16) + 32768,
                        (i64::from(cy + wy + y + dy) << 16) + 32768,
                        z,
                    ]
                })
                .collect();
            let [x, y, z] = path[0];
            if (x >> 24, y >> 24) != (i64::from(zone.x), i64::from(zone.y)) {
                continue;
            }
            let actor = id(site, index);
            let ai = if n == 0 {
                SpawnAi::Patrol { path }
            } else {
                SpawnAi::DungeonFollower {
                    leader: id(site, ward * PER_WARD),
                    path,
                }
            };
            let mut spawn = Spawn {
                x,
                y,
                z,
                entity_type: species[(index + ward) % species.len()],
                level: d.level,
                f38: [0, NEVER_KILLED, 0, 0, actor as u32, (actor >> 32) as u32],
                ai: Some(ai),
                ..Spawn::NEW
            };
            // Generate the same watch when its home shard is loaded first or last.
            world
                .rng
                .seed((world.seeds.seed() as u32) ^ (actor as u32).wrapping_mul(0x9e37_79b9));
            initialize_resident(world, &mut spawn, d.chapter, false);
            zone.spawns.push(spawn);
        }
    }
    world.rng = previous_rng;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign_dungeon::{
        actor_site, guard_pack, is_sentry, patrol_formation_offset, village_district,
    };

    #[test]
    fn each_settlement_has_four_independently_pullable_street_watches() {
        let mut settlements = 0;
        for site in 0..18 {
            if !has_settlement(site) {
                assert_eq!(member(id(site, 0)), None);
                continue;
            }
            settlements += 1;
            let mut packs = std::collections::BTreeSet::new();
            let mut residents = 0;
            for ward in 0..4 {
                let leader = id(site, ward * PER_WARD);
                let pack = guard_pack(leader).unwrap();
                assert!(packs.insert(pack));
                for n in 0..PER_WARD {
                    let index = ward * PER_WARD + n;
                    let actor = id(site, index);
                    if n >= pack_size(site, ward) {
                        assert_eq!(member(actor), None);
                        continue;
                    }
                    assert_eq!(actor_site(actor), Some((site / 3, site % 3)));
                    assert_eq!(village_district(actor), Some(ward));
                    assert_eq!(guard_pack(actor), Some(pack));
                    assert!(is_sentry(actor));
                    assert_eq!(patrol_formation_offset(actor, leader), Some(offset(index)));
                    assert_eq!(
                        patrol_formation_offset(actor, leader + PER_WARD as i64),
                        None
                    );
                    residents += 1;
                }
            }
            assert_eq!(residents, 10);
        }
        assert_eq!(settlements, 8);
    }
}
