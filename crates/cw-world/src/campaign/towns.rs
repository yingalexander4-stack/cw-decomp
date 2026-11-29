//! Reserve four native city quarters along the incoming road. The original cell
//! remains in the region for its independent dungeon, mission and resident data.
use super::{BIOME_WIDTH, Chapter, biome_center, biome_region_at, region};
use crate::{
    World,
    region::{Cell, Region},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FrontierTown {
    pub center: [i32; 2],
    pub cell: Cell,
}

impl FrontierTown {
    pub fn hub(self) -> [i32; 2] {
        [self.center[0] - 25, self.center[1] - 76]
    }

    pub fn covers(&self, x: i32, y: i32) -> bool {
        (x - self.center[0]).abs() < 640 && (y - self.center[1]).abs() < 640
    }

    pub fn register(self, r: &mut Region, rx: i32, ry: i32) {
        let [cx, cy] = self.center;
        if (cx + 640) >> 14 < rx
            || (cx - 640) >> 14 > rx
            || (cy + 640) >> 14 < ry
            || (cy - 640) >> 14 > ry
        {
            return;
        }
        r.frontier_towns.push(self);
        // Keep the native quarter numbering and the four existing shop specialities.
        for (sub, [dx, dy]) in [[-1, -1], [0, -1], [-1, 0], [0, 0]].into_iter().enumerate() {
            let [zx, zy] = [(cx >> 8) + dx, (cy >> 8) + dy];
            if (zx >> 6, zy >> 6) != (rx, ry) {
                continue;
            }
            let z = &mut r.zones[((zx & 63) * 64 + (zy & 63)) as usize];
            // Named worlds use the same surveyed records. An unnamed preview
            // may roll a different native landmark in this slot.
            if z.kind != 0 {
                continue;
            }
            z.kind = 1;
            z.sub = (sub + 1) as u8;
            z.level = self.cell.level;
        }
    }
}

pub(super) fn locate(
    world: &mut World,
    chapter: usize,
    itinerary: &[Chapter; 6],
) -> Option<FrontierTown> {
    let seed = world.seeds.seed();
    let center = biome_center(seed, chapter);
    let previous = biome_center(seed, chapter - 1);
    let forward: [i32; 2] = std::array::from_fn(|i| (center[i] - previous[i]).signum());
    let side = [-forward[1], forward[0]];
    let biome = region(seed, chapter);
    let prior = region(seed, chapter - 1);
    let ch = itinerary[chapter];
    let prior_hub = itinerary[chapter - 1].hub;
    let mut best = None;
    // Always choose a 256-block intersection, leaving one whole zone for each
    // quarter. Include a deeper second line for heavily occupied or warped coasts.
    for constrained in [false, true] {
        let max_depth = if constrained { 2816 } else { 2304 };
        let radius = if constrained { 256 } else { 512 };
        for depth in (512..=max_depth).step_by(256) {
            for along in (-2304..=2304).step_by(256) {
                let [x, y] = std::array::from_fn(|i| {
                    center[i] + forward[i] * (depth - BIOME_WIDTH / 2) + side[i] * along
                });
                let occupied = |[a, b]: [i32; 2]| (x - a).abs().max((y - b).abs()) < 760;
                if occupied(ch.arena)
                    || (!constrained && ch.dungeons.iter().any(|d| occupied(d.center())))
                    || chapter == 4 && {
                        let [a, b] = ch.dungeons[1].center();
                        (x - 25 - a).pow(2) + (y - 76 - b).pow(2) < 1150 * 1150
                    }
                {
                    continue;
                }
                let mut blocked = false;
                for dx in [-radius, radius] {
                    for dy in [-radius, radius] {
                        world.create_region((x + dx) >> 14, (y + dy) >> 14);
                        if world.nearest_climate_region(x + dx, y + dy) != (biome[0], biome[1]) {
                            blocked = true;
                        }
                    }
                }
                if blocked || super::siting::overlaps_canyon(world, x, y, [360, 360]) {
                    continue;
                }
                for dx in -1..=0 {
                    for dy in -1..=0 {
                        let (zx, zy) = ((x >> 8) + dx, (y >> 8) + dy);
                        let r = world.region(zx >> 6, zy >> 6).unwrap();
                        if r.zones[((zx & 63) * 64 + (zy & 63)) as usize].kind != 0 {
                            blocked = true;
                        }
                    }
                }
                // No authored or ordinary visible structure, boss or mission gets
                // displaced by a new city. A distant native feature in the same
                // 2048-block cell continues using its original generator.
                for dx in [-380, 0, 380] {
                    for dy in [-380, 0, 380] {
                        if let Some(c) = world.cell_at_block(x + dx, y + dy)
                            && c.kind != 0
                        {
                            let px = ((c.x >> 16) as i32 - x).abs();
                            let py = ((c.y >> 16) as i32 - y).abs();
                            if px.max(py)
                                < if constrained {
                                    (c.radius as i32 * 2 / 3 + 200).max(430)
                                } else {
                                    (c.radius as i32 + 300).max(640)
                                }
                            {
                                blocked = true;
                            }
                        }
                    }
                }
                if blocked {
                    continue;
                }
                let road = (0..=24)
                    .filter(|&step| {
                        let p: [i32; 2] = std::array::from_fn(|i| {
                            prior_hub[i] + ([x, y][i] - prior_hub[i]) * step / 24
                        });
                        let owner = world.nearest_climate_region(p[0], p[1]);
                        owner != (biome[0], biome[1]) && owner != (prior[0], prior[1])
                    })
                    .count();
                let mut heights = [0.0; 5];
                for (i, [a, b]) in [[0, 0], [-200, -200], [200, -200], [-200, 200], [200, 200]]
                    .into_iter()
                    .enumerate()
                {
                    heights[i] = super::siting::ground(world, x + a, y + b);
                }
                heights.sort_by(f32::total_cmp);
                let nearest = ch
                    .dungeons
                    .iter()
                    .map(|d| {
                        let [a, b] = d.center();
                        ((x - a) as f32).hypot((y - b) as f32)
                    })
                    .fold(f32::INFINITY, f32::min);
                let coastal = if chapter == 4 {
                    (heights[2] - 4.0).abs() * 2.0
                } else {
                    (4.0 - heights[0]).max(0.0) * 2.5
                };
                let score = (depth - 1024i32).abs() as f32 * 0.18
                    + along.abs() as f32 * 0.025
                    + (heights[4] - heights[0]) * 0.85
                    + coastal
                    + (1150.0 - nearest).max(0.0) * 0.22
                    + road as f32 * 10000.0;
                if best.is_none_or(|(s, _)| score < s) {
                    best = Some((score, ([x, y], heights[2])));
                }
            }
        }
        if best.is_some() {
            break;
        }
    }
    let (center, height) = best?.1;
    let cell = Cell {
        kind: 1,
        variant: chapter as i32,
        id: (super::mix(seed as u32 ^ ((chapter as u32) * 0x154a_b621)) & 0x7fff_ffff) as i32,
        x: i64::from(center[0]) << 16,
        y: i64::from(center[1]) << 16,
        height: height.max(6.0),
        radius: 345.0,
        level: ch.dungeons[0].level,
        ..Cell::EMPTY
    };
    debug_assert_eq!(biome_region_at(center[0], center[1]), biome);
    Some(FrontierTown { center, cell })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{campaign, campaign_encounter, world::PlayerInfo};

    #[test]
    fn later_cities_have_four_native_quarters_at_the_incoming_edge() {
        for seed in (-64..=64).chain([26879, i32::MIN, i32::MAX]) {
            let mut world = World::new(seed);
            let itinerary = campaign::chapters(seed);
            for chapter in 1..6 {
                let town = world.frontier_towns[chapter - 1]
                    .expect("a frontier city for every quest biome");
                let p = town.center;
                let center = biome_center(seed, chapter);
                let previous = biome_center(seed, chapter - 1);
                let axis = if previous[0] != center[0] { 0 } else { 1 };
                let incoming = (previous[axis] - center[axis]).signum();
                let edge = center[axis] + incoming * BIOME_WIDTH / 2;
                let depth = (p[axis] - edge) * -incoming;
                assert!(
                    (512..=2816).contains(&depth),
                    "wrong edge: seed {seed} chapter {chapter} depth {depth}"
                );
                for d in itinerary[chapter].dungeons {
                    let [x, y] = d.center();
                    let [hx, hy] = itinerary[chapter].hub;
                    assert!(
                        (x - hx).pow(2) + (y - hy).pow(2) >= 1150 * 1150,
                        "dungeon in frontier city on {seed}"
                    );
                }
                for (sub, [dx, dy]) in [[-1, -1], [0, -1], [-1, 0], [0, 0]].into_iter().enumerate()
                {
                    let [zx, zy] = [(p[0] >> 8) + dx, (p[1] >> 8) + dy];
                    world.create_region(zx >> 6, zy >> 6);
                    let r = world.region(zx >> 6, zy >> 6).unwrap();
                    let z = r.zones[((zx & 63) * 64 + (zy & 63)) as usize];
                    assert_eq!((z.kind, z.sub), (1, (sub + 1) as u8));
                    let bx = zx * 256 + 128;
                    let by = zy * 256 + 128;
                    assert_eq!(world.cell_at_block(bx, by).unwrap().kind, 1);
                    assert_eq!(
                        campaign::chapter_for_inn(
                            seed,
                            [i64::from(bx) << 16, i64::from(by) << 16, 0]
                        ),
                        Some(chapter)
                    );
                }
                let old = campaign::regional_hub(seed, chapter);
                assert!(
                    campaign::chapter_for_inn(
                        seed,
                        [i64::from(old[0]) << 16, i64::from(old[1]) << 16, 0]
                    )
                    .is_none()
                );
            }
        }
    }

    #[test]
    #[ignore = "builds six native campaign cities for each sampled seed"]
    fn generated_frontier_streets_and_fresh_starts_reach_a_real_keeper() {
        for seed in [26879, 1, 4, -9173] {
            let mut world = World::new(seed);
            let start = campaign::starting_position(&mut world);
            for (i, ch) in campaign::chapters(seed).iter().enumerate() {
                let [x, y] = ch.hub.map(|v| v >> 8);
                world.generate_zone(x, y);
                let keeper = campaign_encounter::hub_position(&world, i);
                let landing =
                    campaign::inn_arrival(&world, i).expect("a walkable street outside the inn");
                let p = landing.map(|v| (v >> 16) as i32);
                let dist = (p[0] - keeper[0]).abs().max((p[1] - keeper[1]).abs());
                assert!(dist <= 28, "inn too far from arrival: {seed}/{i}, {dist}");
                let z = world.zone(x, y).unwrap();
                let native = z.spawns.iter().any(|s| s.f28 == 3 && s.f30 as u8 == 0x84);
                assert!(native || z.campaign_inn.is_some());
                assert_eq!(z.block(p[0], p[1], p[2])[3] & 31, 0);
                assert_eq!(z.block(p[0], p[1], p[2] + 1)[3] & 31, 0);
                if i == 0 {
                    assert_eq!(start, landing);
                } else {
                    assert!(
                        !z.houses.is_empty(),
                        "frontier city lacks native buildings on seed {seed}/{i}"
                    );
                    assert_eq!(z.record.kind, 1);
                }
                assert_eq!(
                    campaign::chapter_for_inn(
                        seed,
                        [i64::from(keeper[0]) << 16, i64::from(keeper[1]) << 16, 0]
                    ),
                    Some(i)
                );
                if !native {
                    world.players = vec![PlayerInfo {
                        id: 1,
                        level: 1,
                        pos: landing,
                    }];
                    let spawn = campaign_encounter::make_spawn(&mut world, i, false).unwrap();
                    assert_eq!(spawn.id(), campaign_encounter::keeper_id(i));
                }
                eprintln!(
                    "city {seed}/{i}: {} {}, keeper distance {dist}, native keeper {native}",
                    ch.hub[0], ch.hub[1]
                );
            }
        }
    }
}
