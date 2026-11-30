//! Seeded reward chests share the Alpha chest model, inventory and interaction.
use super::{Builder, furnishings};
use crate::campaign::{Dungeon, mix};
use crate::generate::{level_curve, level_curve_inv};
use crate::inventory::Item;
use crate::settlement::shops::{random_item_52c4e0, random_item_528bf0};
use crate::zone::{Static, Zone};
use cw_math::rand::MsvcRand;

const MARKER: u32 = u32::from_le_bytes(*b"QCH0");
const FOOTER: &[u8] = b"CWLOOT01";
const SCALE: [f32; 3] = [2.0, 1.5, 1.5];

/// A marked chest carries its site and ordinal through village partitioning.
/// Keeping the ordinal stable also decouples rewards from other static indices.
fn identity(s: &Static) -> Option<(usize, usize)> {
    let tag = s.tail[5].checked_sub(MARKER)? as usize;
    (s.kind == 10 && tag < 18 * 4 && tag % 4 < 3).then_some((tag / 4, tag % 4))
}

pub fn ordinal(s: &Static) -> Option<usize> {
    identity(s).map(|(_, index)| index)
}

pub fn owner(s: &Static) -> Option<(usize, usize)> {
    identity(s).map(|(site, _)| (site / 3, site % 3))
}

fn zone_site(zone: &Zone) -> Option<usize> {
    let (chapter, slot) = zone
        .campaign_site
        .as_ref()
        .map(|geom| geom.site)
        .or_else(|| zone.statics.iter().find_map(owner))
        .or_else(|| {
            zone.spawns
                .iter()
                .find_map(|s| super::pottery::site(s.id()))
        })?;
    Some(chapter * 3 + slot)
}

fn percentile(rng: &mut MsvcRand) -> i32 {
    loop {
        let n = rng.rand();
        if n < 32700 {
            return n % 100;
        }
    }
}

fn seed_for(seed: i32, site: usize) -> u32 {
    mix(seed as u32 ^ mix(site as u32 + 0x72aac191))
}

/// 55% of sites have one cache, 40% two, 5% three.
pub fn count(seed: i32, chapter: usize, slot: usize) -> usize {
    match percentile(&mut MsvcRand::new(seed_for(seed, chapter * 3 + slot))) {
        0..55 => 1,
        55..95 => 2,
        _ => 3,
    }
}

fn quality(level: i32, roll: i32) -> (i16, u8) {
    // Normal sentries typically drop common gear. A guardian's guaranteed
    // dungeon loot roll spans rarities 0–2 with average rarity approximately 1.
    // Item power uses the exponent 3 * level_curve + rarity / 4. Interpolate
    // half a rarity step for the ordinary chest band, rounding to a usable level.
    match roll {
        0..80 => {
            let mid = level_curve_inv(level_curve(level as f32) - 1.0 / 24.0);
            (mid.round().clamp(1.0, level as f32) as i16, 1)
        }
        80..95 => (level as i16, 1),
        95..99 => (level as i16, 2),
        _ => (level as i16, 4),
    }
}

fn reward(seed: u32, slot: usize, level: i32) -> Item {
    let mut rng = MsvcRand::new(mix(seed ^ mix(0x12913 + slot as u32)));
    let roll = percentile(&mut rng);
    let (level, rarity) = quality(level, roll);
    if rng.rand() % 2 == 0 {
        random_item_528bf0(&mut rng, level, rarity, -1)
    } else {
        random_item_52c4e0(&mut rng, level, rarity, -1)
    }
}

type RoomBounds = ([i32; 3], [i32; 2]);

/// From the standing tile the chest is two blocks away. A closer chair or lamp
/// would consume the client's [R] prompt, even with empty, walkable headroom.
fn open_approach(zone: &Zone, feet: [i32; 3]) -> bool {
    if !furnishings::zone_fits(zone, feet, [1., 1., 3.], 0) {
        return false;
    }
    let [x, y, z] = feet.map(|v| i64::from(v) << 16);
    const REACH: i64 = 2 << 16;
    !zone.statics.iter().any(|s| {
        let (dx, dy, dz) = (s.x - x - 32768, s.y - y - 32768, s.z - z);
        dx.abs() <= REACH
            && dy.abs() <= REACH
            && dz.abs() <= REACH
            && dx * dx + dy * dy + dz * dz <= REACH * REACH
    })
}

/// A yard may have a locked shed, a fence or a stack of furniture beside its
/// combat floor. Verify that the proposed coffer leaves its interaction tile
/// connected to at least one of the room's actual defender positions.
fn village_bay_connected(
    zone: &Zone,
    room: usize,
    hall: RoomBounds,
    approach: [i32; 3],
    chest: [i32; 2],
) -> bool {
    use std::collections::{HashSet, VecDeque};
    let ([cx, cy, cz], [rx, ry]) = hall;
    let guards: HashSet<_> = zone
        .spawns
        .iter()
        .filter(|s| {
            super::room_of(s.id()) == Some(room) && super::village_district(s.id()).is_none()
        })
        .map(|s| [s.x, s.y, s.z].map(|v| (v >> 16) as i32))
        .collect();
    let mut queue = VecDeque::from([approach]);
    let mut seen = HashSet::from([approach]);
    while let Some([x, y, z]) = queue.pop_front() {
        if guards.contains(&[x, y, z]) {
            return true;
        }
        for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let (xx, yy) = (x + dx, y + dy);
            if (xx - cx).abs() > rx
                || (yy - cy).abs() > ry
                || ((xx - chest[0]).abs() <= 1 && (yy - chest[1]).abs() <= 1)
            {
                continue;
            }
            for h in [z, z + 1, z - 1] {
                let feet = [xx, yy, h];
                if (h - cz - 1).abs() > 5
                    || seen.contains(&feet)
                    || !furnishings::zone_fits(zone, feet, [1., 1., 3.], 0)
                {
                    continue;
                }
                if (h <= z || zone.block(x, y, h + 2)[3] & 31 == 0)
                    && (h >= z || zone.block(xx, yy, z + 2)[3] & 31 == 0)
                {
                    seen.insert(feet);
                    queue.push_back(feet);
                }
            }
        }
    }
    false
}

fn find_bay(
    b: &Builder<'_>,
    room_index: usize,
    halls: &[RoomBounds],
    start_side: i32,
) -> Option<([i32; 3], i32)> {
    let ([cx, cy, ground], radii @ [rx, ry]) = halls[room_index];
    let geometry = b.zone.campaign_site.as_ref()?;
    let shape = geometry.shape(room_index);
    let clearance = geometry.loot_axis_clearance();
    // Keep each cache on its playable floor. Empty space beneath a quay or a
    // stair landing can otherwise look like a valid bay from inside its foundation.
    let floor_offsets: &[i32] = if (geometry.site, geometry.variant) == ((1, 0), 2) {
        &[0, 1, -1, 2, -2, 3, -3, 4, -4]
    } else {
        &[0, 1, -1]
    };
    // Search from the rim toward the fighting floor, avoiding door axes. The
    // inward neighbour supplies a standing position from which to open the lid.
    for side in (0..4).map(|i| (i + start_side) % 4) {
        let (nx, ny) = [(0, 1), (1, 0), (0, -1), (-1, 0)][side as usize];
        let along = if nx == 0 { rx } else { ry };
        for depth in 2..=4 {
            for t in (clearance..=along - 2).flat_map(|i| [i, -i]) {
                let face = [1, 0, 3, 2][side as usize];
                let outer = shape.wall_depth(radii, face, -t);
                let (x, y) = (
                    cx + nx * (outer - depth) + ny * t,
                    cy + ny * (outer - depth) - nx * t,
                );
                for &dz in floor_offsets {
                    let z = ground + dz;
                    if halls.iter().any(|&([hx, hy, hz], _)| {
                        (hx - x).abs() <= 15 && (hy - y).abs() <= 14 && (hz - z).abs() < 6
                    }) {
                        continue;
                    }
                    let pos = [x - b.x, y - b.y, z - b.floor + 1];
                    if !furnishings::clear_volume(b, pos, SCALE, side) {
                        continue;
                    }
                    let approach = [pos[0] - nx * 2, pos[1] - ny * 2, pos[2]];
                    if open_approach(
                        b.zone,
                        [b.x + approach[0], b.y + approach[1], b.floor + approach[2]],
                    ) && !b.zone.spawns.iter().any(|s| {
                        (s.x / 65536 - i64::from(x)).abs() <= 2
                            && (s.y / 65536 - i64::from(y)).abs() <= 2
                            && (s.z / 65536 - i64::from(z + 1)).abs() <= 3
                    }) && (!geometry.village || village_bay_connected(
                        b.zone, room_index, halls[room_index], [x - nx * 2, y - ny * 2, z + 1], [x, y],
                    )) {
                        return Some((pos, side));
                    }
                }
            }
        }
    }
    None
}

fn chest(
    dungeon: Dungeon,
    site_seed: u32,
    index: usize,
    [x, y, feet]: [i32; 3],
    rotation: i32,
) -> Static {
    let mut s = Static {
        kind: 10,
        x: (i64::from(x) << 16) + 32768,
        y: (i64::from(y) << 16) + 32768,
        z: i64::from(feet) << 16,
        rotation,
        scale: SCALE,
        b30: 2,
        ..Static::NEW
    };
    s.tail[5] = MARKER + (4 * (dungeon.chapter * 3 + dungeon.slot) + index) as u32;
    s.inventory
        .add_item(reward(site_seed, index, dungeon.level), -1);
    s
}

pub(super) fn install(b: &mut Builder<'_>, seed: i32, dungeon: Dungeon) {
    let geom = b.zone.campaign_site.as_ref().unwrap();
    let halls: Vec<_> = (0..).map_while(|i| geom.room_bounds(i)).collect();
    let site_seed = seed_for(seed, dungeon.chapter * 3 + dungeon.slot);
    let mut rng = MsvcRand::new(mix(site_seed ^ 0xfa35b2d1));
    // Use distinct rooms. Prefer ordinary rooms so a cache can be discovered
    // without already beating the guardian, including on short introductory maps.
    let mut order: Vec<_> = (0..halls.len() - 1).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, rng.rand() as usize % (i + 1));
    }
    order.push(halls.len() - 1);
    let target = if geom.village {
        1
    } else {
        count(seed, dungeon.chapter, dungeon.slot)
    };
    let mut placed = 0;
    if let Some(branch) = geom.treasure_branch {
        let [x, y, z] = branch.chest;
        let rotation = match (x - branch.mouth[0], y - branch.mouth[1]) {
            (0, dy) if dy > 0 => 0,
            (dx, 0) if dx > 0 => 1,
            (0, _) => 2,
            _ => 3,
        };
        b.zone.statics.push(chest(
            dungeon, site_seed, 0, [x, y, z + 1], rotation,
        ));
        placed = 1;
        if placed == target {
            return;
        }
    }
    for room in order {
        let Some(([x, y, feet], rotation)) = find_bay(b, room, &halls, rng.rand() % 4)
        else {
            continue;
        };
        b.zone.statics.push(chest(
            dungeon,
            site_seed,
            placed,
            [b.x + x, b.y + y, b.floor + feet],
            rotation,
        ));
        b.light_treasure([x, y, feet - 1]);
        placed += 1;
        if placed == target {
            break;
        }
    }
}

/// The first cache stays in the old quarter. Additional caches belong to
/// separate outer plazas and save with their physical shard, even when the plaza
/// crosses a zone seam. Generation order never changes that ownership.
pub(super) fn install_district(
    b: &mut super::outskirts::Outskirts<'_>,
    dungeon: &Dungeon,
    seed: i32,
) {
    let target = count(seed, dungeon.chapter, dungeon.slot);
    let site_seed = seed_for(seed, dungeon.chapter * 3 + dungeon.slot);
    for index in 1..target {
        let [cx, cy] = super::district_center(
            dungeon.chapter,
            dungeon.slot,
            dungeon.variant,
            2 * index - 1,
        );
        // Select the shard using the preferred bay, even if most of this plaza
        // or its anchor is across the boundary. Every fallback must stay there.
        if !b.owns(cx + 13, cy + 13) {
            continue;
        }
        let floor = b.ground(cx, cy);
        // Every preferred corner lies outside the patrol square, with a
        // block of spare width beyond the chest for circulation.
        'bay: for inset in [13, 14, 12] {
            for t in [13, -13, 14, -14, 12, -12] {
                for (rotation, (nx, ny)) in
                    [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate()
                {
                    let x = cx + nx * inset + ny * t;
                    let y = cy + ny * inset - nx * t;
                    let [ax, ay] = [b.origin[0] + x, b.origin[1] + y];
                    let approach = [ax - 2 * nx, ay - 2 * ny, floor + 1];
                    let pos = [ax, ay, floor + 1];
                    if !furnishings::zone_fits(b.zone, pos, SCALE, rotation as i32)
                        || !open_approach(b.zone, approach)
                        || b.zone.spawns.iter().any(|s| {
                            (s.x / 65536 - i64::from(ax)).abs() <= 2
                                && (s.y / 65536 - i64::from(ay)).abs() <= 2
                                && (s.z / 65536 - i64::from(floor + 1)).abs() <= 3
                        })
                    {
                        continue;
                    }
                    b.zone
                        .statics
                        .push(chest(*dungeon, site_seed, index, pos, rotation as i32));
                    // Both potential lamp feet are on the plaza's graded rim.
                    // Keep the post in the same shard as the chest near a seam.
                    for [lx, ly] in [
                        [x - 5 * t.signum() * ny, y + 5 * t.signum() * nx],
                        [x - 5 * nx, y - 5 * ny],
                    ] {
                        let feet = [b.origin[0] + lx, b.origin[1] + ly, floor + 1];
                        if b.owns(lx, ly) && furnishings::zone_fits(b.zone, feet, [1., 1., 6.], 0) {
                            b.lamp([lx, ly, floor]);
                            break;
                        }
                    }
                    break 'bay;
                }
            }
        }
    }
}

pub(crate) fn save_site(zone: &Zone, out: &mut Vec<u8>) {
    let Some(site) = zone_site(zone) else { return };
    let claimed = zone
        .statics
        .iter()
        .filter(|s| s.b30 != 2)
        .filter_map(ordinal)
        .fold(0u8, |mask, i| mask | 1 << i);
    out.push(site as u8);
    out.push(claimed);
    out.extend_from_slice(&super::pottery::broken_mask(zone).to_le_bytes());
    out.extend_from_slice(FOOTER);
}

pub(super) fn loot_trailer(prefix: &[u8], site: usize) -> Option<&[u8]> {
    let record = prefix.get(prefix.len().checked_sub(6 + FOOTER.len())?..)?;
    (usize::from(record[0]) == site && record.ends_with(FOOTER)).then_some(record)
}

pub(crate) fn load_site(zone: &mut Zone, blob: &[u8], seed: i32) {
    let Some(site) = zone_site(zone) else { return };
    // A village shard may hold a chest but no guards, and thus no roster.
    let data = super::room_record(blob, site)
        .map_or(blob, |(roster, _)| &blob[..blob.len() - roster.len()]);
    let record = loot_trailer(data, site);
    let claimed = record.map_or(0, |rec| rec[1]);
    for s in &mut zone.statics {
        if let Some(i) = ordinal(s) {
            if claimed & (1 << i) != 0 {
                s.b30 = 0;
                s.inventory = Default::default();
            } else {
                // Positional static bytes from previous versions can belong to
                // different furniture. Only the stable mask claims a new chest.
                s.b30 = 2;
                if !s
                    .inventory
                    .pages
                    .iter()
                    .flatten()
                    .any(|slot| slot.count > 0)
                {
                    let level = crate::campaign::chapters(seed)[site / 3].dungeons[site % 3].level;
                    s.inventory
                        .add_item(reward(seed_for(seed, site), i, level), -1);
                }
            }
        }
    }
    if let Some(rec) = record {
        super::pottery::restore(zone, u32::from_le_bytes(rec[2..6].try_into().unwrap()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "generates all nine physical shards of each settlement with a rare three-cache roll"]
    fn every_large_village_supports_both_district_rewards_and_a_central_chest() {
        for chapter in 0..6 {
            for slot in 0..3 {
                for variant in 0..crate::campaign::DESIGNS_PER_SLOT {
                    if !super::super::village(chapter, slot, variant) {
                        continue;
                    }
                    let seed = (0..4096)
                        .find(|&seed| {
                            crate::campaign::layout_variant(seed, chapter, slot) == variant
                                && count(seed, chapter, slot) == 3
                        })
                        .unwrap();
                    let mut world = crate::World::new(seed);
                    let dungeon = crate::campaign::chapters(seed)[chapter].dungeons[slot];
                    let [zx, zy] = dungeon.zone;
                    let mut chests = Vec::new();
                    let mut positions = Vec::new();
                    for dx in [-1, 0, 1] {
                        for dy in [1, 0, -1] {
                            world.generate_zone(zx + dx, zy + dy);
                            let z = world.zone(zx + dx, zy + dy).unwrap();
                            for s in z
                                .statics
                                .iter()
                                .filter(|s| owner(s) == Some((chapter, slot)))
                            {
                                let index = ordinal(s).unwrap();
                                let [x, y, feet] = [s.x, s.y, s.z].map(|v| (v >> 16) as i32);
                                assert!(z.contains(x, y));
                                let [ax, ay] =
                                    [[0, -2], [-2, 0], [0, 2], [2, 0]][s.rotation as usize];
                                assert!(furnishings::zone_fits(
                                    z,
                                    [x + ax, y + ay, feet],
                                    [1., 1., 3.],
                                    0
                                ));
                                positions.push([x, y]);
                                let item = s
                                    .inventory
                                    .pages
                                    .iter()
                                    .flatten()
                                    .find(|v| v.count == 1)
                                    .unwrap()
                                    .item;
                                assert_eq!(
                                    item,
                                    reward(
                                        seed_for(seed, chapter * 3 + slot),
                                        index,
                                        dungeon.level
                                    )
                                );
                                chests.push(index);
                            }
                        }
                    }
                    chests.sort_unstable();
                    assert_eq!(chests, [0, 1, 2], "{} seed {}", dungeon.name, seed);
                    for (i, [x, y]) in positions.iter().enumerate() {
                        assert!(
                            positions[..i]
                                .iter()
                                .all(|[ox, oy]| (ox - x).abs().max((oy - y).abs()) >= 20)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn seeded_contents_average_between_native_sentry_and_guardian_gear() {
        let mut world = crate::World::new(26879);
        let power = |item: Item| {
            2.0f64.powf(
                3.0 * f64::from(level_curve(f32::from(item.level))) + f64::from(item.rarity) / 4.0,
            )
        };
        for chapter in crate::campaign::chapters(26879) {
            for dungeon in chapter.dungeons {
                let level = dungeon.level;
                let site = dungeon.chapter * 3 + dungeon.slot;
                let (mut normal, mut chest, mut boss) = (0., 0., 0.);
                for seed in 0..4096 {
                    // Same level window, native rarity roll and level adjustment
                    // as combat::drop_loot's random equipment for a power-0 sentry.
                    let lvl = (level - 1 + world.rng.rand() % 2).max(1);
                    let rarity = world.rarity_roll(0, false) as u8;
                    let mut gear = random_item_528bf0(&mut world.rng, lvl as i16, rarity, -1);
                    world.adjust_item_level(&mut gear, 0.05, true);
                    normal += power(gear);
                    let gear = reward(seed_for(seed, site), 0, level);
                    assert!((3..=9).contains(&gear.item_type));
                    chest += power(gear);
                    boss += power(crate::dungeon::loot_item(&mut world.rng, level, 2));
                }
                assert!(
                    normal < chest && chest < boss,
                    "level {level}, mean powers {:.3}/{:.3}/{:.3}",
                    normal / 4096.,
                    chest / 4096.,
                    boss / 4096.
                );
            }
        }
    }

    #[test]
    fn gear_quality_tracks_the_actual_item_power_curve_at_each_checkpoint() {
        for chapter in crate::campaign::chapters(26879) {
            for dungeon in chapter.dungeons {
                let l = dungeon.level;
                let power = |level: i16, rarity: u8| {
                    3.0 * level_curve(f32::from(level)) + f32::from(rarity) / 4.
                };
                let normal = power(l as i16, 0);
                let boss = power(l as i16, 1);
                let counts = (0..100).fold([0; 4], |mut totals, roll| {
                    let (level, rarity) = quality(l, roll);
                    let p = power(level, rarity);
                    assert!(p > normal);
                    let index = if p < boss {
                        0
                    } else if p == boss {
                        1
                    } else if rarity == 2 {
                        2
                    } else {
                        3
                    };
                    totals[index] += 1;
                    totals
                });
                assert_eq!(counts, [80, 15, 4, 1]);
            }
        }
    }
}
